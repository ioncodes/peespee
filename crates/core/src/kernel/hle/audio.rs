use crate::audio::AudioFormat;
use crate::kernel::threads::WaitType;
use crate::{Address, Memory, Psp};

const PSP_AUDIO_NEXT_CHANNEL: i32 = -1;

pub fn reserve_channel(psp: &mut Psp, channel: i32, sample_count: u32, format: AudioFormat) -> u32 {
    let desired_channel = (channel != PSP_AUDIO_NEXT_CHANNEL).then_some(channel as usize);
    psp.audio
        .reserve_channel(desired_channel, sample_count, format)
        .unwrap_or(u32::MAX)
}

pub fn output_panned_blocking(
    psp: &mut Psp,
    channel_id: u32,
    left_volume: u32,
    right_volume: u32,
    buffer: Address,
) -> u32 {
    let Some(channel) = psp.audio.channel_mut(channel_id) else {
        return u32::MAX;
    };

    if buffer == Address::NULL {
        return 0;
    }

    let mut samples = vec![0i16; channel.buffer_len()];
    psp.mmio
        .read(buffer, bytemuck::cast_slice_mut(&mut samples));
    channel.queue_samples(&samples, left_volume, right_volume);
    if channel.is_busy() {
        psp.kernel
            .threads
            .wait_current(WaitType::Audio(channel_id as usize));
    }

    0
}

pub fn output_blocking(psp: &mut Psp, channel_id: u32, volume: u32, buffer: Address) -> u32 {
    self::output_panned_blocking(psp, channel_id, volume, volume, buffer)
}
