use std::collections::VecDeque;

use crate::display::FRAME_DURATION;

pub const SAMPLE_RATE: u32 = 44_100;
pub const BLOCK_SAMPLES: u32 = 64;

const CHANNEL_COUNT: usize = 8;
const NANOS_PER_SECOND: u64 = 1_000_000_000;
const SCE_WAVE_AUDIO_VOL_MAX: u32 = 0x8000;

pub struct Audio {
    channels: [Channel; CHANNEL_COUNT],
    // emulated samples owed to the output, scaled by NANOS_PER_SECOND to keep the fraction per frame
    sample_clock: u64,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
            sample_clock: 0,
        }
    }

    pub(crate) fn reserve_channel(
        &mut self,
        desired_channel: Option<usize>,
        sample_count: u32,
        format: AudioFormat,
    ) -> Option<u32> {
        debug_assert!(sample_count.is_multiple_of(BLOCK_SAMPLES));

        let index = match desired_channel {
            Some(index) => index,
            None => self.channels.iter().position(|channel| !channel.reserved)?,
        };

        let channel = &mut self.channels[index];
        if channel.reserved {
            return None;
        }

        channel.reserved = true;
        channel.sample_count = sample_count;
        channel.format = format;
        tracing::debug!(index, sample_count, ?format, "audio channel reserved");

        Some(index as u32)
    }

    pub(crate) fn channel_mut(&mut self, channel: u32) -> Option<&mut Channel> {
        let index = channel as usize;
        if index >= CHANNEL_COUNT {
            return None;
        }

        let channel = &mut self.channels[index];
        if !channel.reserved {
            return None;
        }

        Some(channel)
    }

    pub(crate) fn idle_channels(&self) -> impl Iterator<Item = usize> {
        (0..CHANNEL_COUNT).filter(|&index| !self.channels[index].is_busy())
    }

    pub(crate) fn mix_frame(&mut self, output: &mut impl AudioOutput) {
        self.sample_clock += SAMPLE_RATE as u64 * FRAME_DURATION.as_nanos() as u64;

        let block = BLOCK_SAMPLES as u64 * NANOS_PER_SECOND;
        while self.sample_clock >= block {
            self.mix_block(output);
            self.sample_clock -= block;
        }
    }

    fn mix_block(&mut self, output: &mut impl AudioOutput) {
        let mut mix = [[0i32; 2]; BLOCK_SAMPLES as usize];

        for channel in &mut self.channels {
            for frame in &mut mix {
                let Some([left, right]) = channel.samples.pop_front() else {
                    break;
                };

                frame[0] +=
                    (left as i32 * channel.volume.0 as i32) >> SCE_WAVE_AUDIO_VOL_MAX.ilog2();
                frame[1] +=
                    (right as i32 * channel.volume.1 as i32) >> SCE_WAVE_AUDIO_VOL_MAX.ilog2();
            }
        }

        let mix = mix
            .map(|frame| frame.map(|sample| sample.clamp(i16::MIN as i32, i16::MAX as i32) as i16));
        output.queue(&mix);
    }
}

#[derive(Default, Clone)]
pub struct Channel {
    pub(crate) reserved: bool,
    pub(crate) sample_count: u32,
    pub(crate) format: AudioFormat,
    pub(crate) samples: VecDeque<[i16; 2]>, // TODO: could just be an address?
    pub(crate) volume: (u32, u32),
}

impl Channel {
    pub(crate) fn queue_samples(&mut self, samples: &[i16], left_volume: u32, right_volume: u32) {
        match self.format {
            AudioFormat::Stereo => self.samples.extend(samples.as_chunks::<2>().0),
            AudioFormat::Mono => self
                .samples
                .extend(samples.iter().map(|&sample| [sample, sample])),
        }
        self.volume = (left_volume, right_volume);
    }

    // a channel holds the playing buffer plus 1 registered behind it, further output has to wait
    pub(crate) fn is_busy(&self) -> bool {
        self.samples.len() > self.sample_count as usize
    }

    pub(crate) fn buffer_len(&self) -> usize {
        match self.format {
            AudioFormat::Stereo => (self.sample_count * 2) as usize,
            AudioFormat::Mono => self.sample_count as usize,
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub(crate) enum AudioFormat {
    #[default]
    Stereo,
    Mono,
}

impl From<u32> for AudioFormat {
    fn from(value: u32) -> Self {
        match value {
            0 => AudioFormat::Stereo,
            1 => AudioFormat::Mono,
            _ => unreachable!("invalid audio format {value}"),
        }
    }
}

pub trait AudioOutput {
    fn queue(&mut self, samples: &[[i16; 2]]);
}
