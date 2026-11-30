use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, OutputCallbackInfo, Sample, Stream, StreamConfig};
use psp_core::audio::{AudioOutput, SAMPLE_RATE};

pub struct CpalAudio {
    buffer: Arc<Mutex<VecDeque<[i16; 2]>>>,
    _stream: Stream,
}

impl CpalAudio {
    pub fn new() -> Self {
        let device = cpal::default_host()
            .default_output_device()
            .expect("No audio output device");
        let config = StreamConfig {
            channels: 2,
            sample_rate: SAMPLE_RATE,
            buffer_size: BufferSize::Default,
        };

        let buffer = Arc::new(Mutex::new(VecDeque::<[i16; 2]>::new()));
        let source = buffer.clone();
        let stream = device
            .build_output_stream(
                config,
                move |data: &mut [f32], _: &OutputCallbackInfo| {
                    let mut source = source.lock().unwrap();
                    for frame in data.chunks_exact_mut(2) {
                        let [left, right] = source.pop_front().unwrap_or_default();
                        frame[0] = left.to_sample();
                        frame[1] = right.to_sample();
                    }
                },
                |error| tracing::error!(%error, "audio stream error"),
                None,
            )
            .expect("Failed to open a 44.1 kHz stereo audio stream");
        stream.play().expect("Failed to start audio stream");

        Self {
            buffer,
            _stream: stream,
        }
    }
}

impl AudioOutput for CpalAudio {
    fn queue(&mut self, samples: &[[i16; 2]]) {
        self.buffer.lock().unwrap().extend(samples);
    }
}
