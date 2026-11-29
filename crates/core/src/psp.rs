use std::path::Path;

use crate::audio::AudioOutput;
use crate::cpu::Outcome;
use crate::display::FRAME_DURATION;
use crate::ge::render::Renderer;
use crate::input::{Button, Controller};
use crate::kernel::{
    self, INTERRUPT_RETURN_STUB, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_STUB,
    MODULE_RETURN_SYSCALL, SYSCALL,
};
use crate::{Audio, Cpu, Display, GraphicsEngine, Memory, Mmio, format};

const INSTRUCTIONS_PER_FRAME: u32 =
    (333_000_000 * FRAME_DURATION.as_nanos() / 1_000_000_000) as u32;

pub struct Psp {
    pub(crate) mmio: Mmio,
    pub(crate) cpu: Cpu,
    pub(crate) kernel: Kernel,
    pub(crate) display: Display,
    pub(crate) ge: GraphicsEngine,
    pub(crate) input: Controller,
    pub(crate) audio: Audio,
    pub(crate) title: Option<String>,
}

impl Psp {
    pub fn new(buffer: &[u8], path: &Path) -> Self {
        let mut mmio = Mmio::new();
        let mut kernel = Kernel::new();
        let mut module_path = kernel.insert_game(path, buffer);

        let executable = format::Executable::parse(buffer);
        if matches!(executable, format::Executable::Iso(_)) {
            module_path = String::from("disc0:/PSP_GAME/SYSDIR/EBOOT.BIN");
        }

        let title = executable.title().map(str::to_owned);
        kernel.load_module(&executable.executable(), &module_path, &mut mmio);

        // Return from the module entry point through an internal kernel syscall.
        mmio.write32(MODULE_RETURN_STUB, (MODULE_RETURN_SYSCALL << 6) | SYSCALL);
        // Return from interrupt handlers such as GE callbacks the same way.
        mmio.write32(
            INTERRUPT_RETURN_STUB,
            (INTERRUPT_RETURN_SYSCALL << 6) | SYSCALL,
        );

        let mut cpu = Cpu::new(0);
        kernel.reschedule(&mut cpu);

        Self {
            mmio,
            cpu,
            kernel,
            display: Display::new(),
            ge: GraphicsEngine::new(),
            input: Controller::new(),
            audio: Audio::new(),
            title,
        }
    }

    pub fn run_frame(&mut self, renderer: &mut impl Renderer, audio: &mut impl AudioOutput) {
        self.kernel.start_vblank(&mut self.cpu);

        if self.kernel.threads.has_active_threads() {
            for _ in 0..INSTRUCTIONS_PER_FRAME {
                self.kernel.check_interrupt(&mut self.cpu);

                match self.cpu.step(&mut self.mmio) {
                    Outcome::Continue => {}
                    Outcome::Syscall(code) => {
                        kernel::dispatch(self, code);
                        self.ge.flush(&self.mmio, renderer);
                        if !self.kernel.threads.has_active_threads() {
                            break;
                        }
                    }
                }
            }
        }

        // woken threads are scheduled by start_vblank at the beginning of the next frame
        self.audio.mix_frame(audio);
        for channel in self.audio.idle_channels() {
            self.kernel.wake_audio(channel);
        }

        renderer.present(&self.mmio, &self.display.framebuffer);
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.input.set_button(button, pressed);
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
}
