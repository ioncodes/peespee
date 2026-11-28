use std::collections::VecDeque;

const CHANNEL_COUNT: usize = 8;
const SAMPLE_ALIGNMENT: u32 = 64;

pub struct Audio {
    channels: [Channel; CHANNEL_COUNT],
}

impl Audio {
    pub fn new() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
        }
    }

    pub(crate) fn reserve_channel(
        &mut self,
        desired_channel: Option<usize>,
        sample_count: u32,
        format: AudioFormat,
    ) -> Option<u32> {
        debug_assert!(sample_count.is_multiple_of(SAMPLE_ALIGNMENT));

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
}

#[derive(Default, Clone)]
pub struct Channel {
    pub(crate) reserved: bool,
    pub(crate) sample_count: u32,
    pub(crate) format: AudioFormat,
    pub(crate) samples: VecDeque<i16>,
    pub(crate) volume: (u32, u32),
}

impl Channel {
    pub(crate) fn queue_samples(&mut self, samples: Vec<i16>, left_volume: u32, right_volume: u32) {
        self.samples.extend(samples);
        self.volume = (left_volume, right_volume);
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
