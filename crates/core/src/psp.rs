use std::path::Path;
use std::sync::Arc;

use crate::audio::{AudioOutput, BLOCK_SAMPLES, SAMPLE_RATE};
use crate::cpu::{self, CLOCK_FREQUENCY, Outcome};
use crate::display::FRAME_DURATION;
use crate::format::Executable;
use crate::ge::render::Renderer;
use crate::input::{Button, Controller};
use crate::kernel::hle::io;
use crate::kernel::{
    self, INTERRUPT_RETURN_STUB, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_STUB,
    MODULE_RETURN_SYSCALL, SYSCALL, WaitType,
};
use crate::scheduler::{Event, Scheduler};
use crate::{Audio, Cpu, Display, GraphicsEngine, Memory, Mmio, Mpeg};

const CYCLES_PER_FRAME: u64 = cpu::cycles(FRAME_DURATION);
const CYCLES_PER_AUDIO_BLOCK: u64 = CLOCK_FREQUENCY * BLOCK_SAMPLES as u64 / SAMPLE_RATE as u64;

pub struct Psp {
    pub(crate) mmio: Mmio,
    pub(crate) cpu: Cpu,
    pub(crate) kernel: Kernel,
    pub(crate) scheduler: Scheduler,
    pub(crate) display: Display,
    pub(crate) ge: GraphicsEngine,
    pub(crate) mpeg: Mpeg,
    pub(crate) input: Controller,
    pub(crate) audio: Audio,
    pub(crate) title: Option<String>,
}

impl Psp {
    pub fn new(buffer: Vec<u8>, path: &Path) -> Self {
        let mut mmio = Mmio::new();
        let mut kernel = Kernel::new();

        let buffer = Arc::new(buffer);
        let game_path = kernel.insert_game(path, &buffer);

        let executable = Executable::parse(&buffer);
        let title = executable.title().map(str::to_owned);
        let (prx, module_path) = match executable {
            Executable::Iso(iso) => (iso.prx(), kernel.insert_disc(iso)),
            executable => (executable.executable(), game_path),
        };
        kernel.load_module(&prx, &module_path, &mut mmio);

        // Return from the module entry point through an internal kernel syscall.
        mmio.write32(MODULE_RETURN_STUB, (MODULE_RETURN_SYSCALL << 6) | SYSCALL);
        // Return from interrupt handlers such as GE callbacks the same way.
        mmio.write32(
            INTERRUPT_RETURN_STUB,
            (INTERRUPT_RETURN_SYSCALL << 6) | SYSCALL,
        );

        let mut cpu = Cpu::new(0);
        kernel.reschedule(&mut cpu);

        let mut scheduler = Scheduler::new();
        scheduler.schedule(CYCLES_PER_FRAME, Event::Vblank);
        scheduler.schedule(CYCLES_PER_AUDIO_BLOCK, Event::AudioBlock);

        Self {
            mmio,
            cpu,
            kernel,
            scheduler,
            display: Display::new(),
            ge: GraphicsEngine::new(),
            input: Controller::new(),
            mpeg: Mpeg::new(),
            audio: Audio::new(),
            title,
        }
    }

    pub fn run_frame(&mut self, renderer: &mut impl Renderer, audio: &mut impl AudioOutput) {
        loop {
            let mut vblank = false;
            while let Some((cycle, event)) = self.scheduler.pop_due() {
                match event {
                    Event::Vblank => {
                        self.kernel.start_vblank();
                        self.scheduler
                            .schedule(cycle + CYCLES_PER_FRAME, Event::Vblank);
                        vblank = true;
                        self.display.vcount += 1;
                    }
                    Event::AudioBlock => {
                        self.audio.mix_block(audio);
                        for channel in self.audio.idle_channels() {
                            self.kernel.wake_audio(channel);
                        }
                        self.scheduler
                            .schedule(cycle + CYCLES_PER_AUDIO_BLOCK, Event::AudioBlock);
                    }
                    Event::WakeThread(thread) => self
                        .kernel
                        .threads
                        .wake_thread(thread, WaitType::Delay(cycle)),
                    Event::AsyncIo(fd) => io::complete_async(self, fd),
                }
            }
            self.kernel.reschedule(&mut self.cpu);

            if vblank {
                break;
            }

            self.run_until_next_event(renderer);
        }

        renderer.present(&self.mmio, &self.display.framebuffer);
    }

    fn run_until_next_event(&mut self, renderer: &mut impl Renderer) {
        let mut next_cycle = self.scheduler.next_cycle();
        if !self.kernel.threads.has_active_threads() {
            self.scheduler.cycles = next_cycle;
            return;
        }

        while self.scheduler.cycles < next_cycle {
            self.kernel.check_interrupt(&mut self.cpu);
            let outcome = self.cpu.step(&mut self.mmio);
            self.scheduler.cycles += 1;

            if let Outcome::Syscall(code) = outcome {
                kernel::dispatch(self, code);
                self.ge.flush(&self.mmio, renderer);
                if !self.kernel.threads.has_active_threads() {
                    return;
                }
                // the syscall may have scheduled an earlier event
                next_cycle = self.scheduler.next_cycle();
            }
        }
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.input.set_button(button, pressed);
    }

    pub fn set_analog(&mut self, x: f32, y: f32) {
        self.input.set_analog(x, y);
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn crash_report(&self) -> String {
        let thread = match self.kernel.threads.current() {
            Some(thread) => format!("{} ({})", thread.name, thread.handle),
            None => "none".to_string(),
        };
        format!("thread {thread}\n{}", self.cpu)
    }
}
