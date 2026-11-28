use std::path::Path;

use crate::cpu::Outcome;
use crate::display::FRAME_DURATION;
use crate::ge::render::Renderer;
use crate::input::{Button, Controller};
use crate::kernel::{
    INTERRUPT_RETURN_STUB, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_STUB,
    MODULE_RETURN_SYSCALL, SYSCALL, Syscall,
};
use crate::{Cpu, Display, GraphicsEngine, Memory, Mmio, format};

const INSTRUCTIONS_PER_FRAME: u32 =
    (333_000_000 * FRAME_DURATION.as_nanos() / 1_000_000_000) as u32;

pub struct Psp {
    mmio: Mmio,
    cpu: Cpu,
    kernel: Kernel,
    display: Display,
    ge: GraphicsEngine,
    input: Controller,
}

impl Psp {
    pub fn new(buffer: &[u8], path: &Path) -> Self {
        let mut mmio = Mmio::new();
        let mut kernel = Kernel::new();
        let module_path = kernel.insert_game(path);

        let prx = format::executable(buffer);
        kernel.load_module(&prx, &module_path, &mut mmio);

        // Return from the module entry point through an internal kernel syscall.
        mmio.write32(MODULE_RETURN_STUB, (MODULE_RETURN_SYSCALL << 6) | SYSCALL);
        // Return from interrupt handlers such as GE callbacks the same way.
        mmio.write32(
            INTERRUPT_RETURN_STUB,
            (INTERRUPT_RETURN_SYSCALL << 6) | SYSCALL,
        );

        let mut cpu = Cpu::new(0);
        kernel.threads.schedule_next(&mut cpu);

        Self {
            mmio,
            cpu,
            kernel,
            display: Display::new(),
            ge: GraphicsEngine::new(),
            input: Controller::new(),
        }
    }

    pub fn run_frame(&mut self, renderer: &mut impl Renderer) {
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            if !self.kernel.threads.has_active_threads() {
                break;
            }

            self.kernel.check_interrupt(&mut self.cpu);

            match self.cpu.step(&mut self.mmio) {
                Outcome::Continue => {}
                Outcome::Syscall(code) => {
                    Syscall {
                        kernel: &mut self.kernel,
                        cpu: &mut self.cpu,
                        mmio: &mut self.mmio,
                        display: &mut self.display,
                        ge: &mut self.ge,
                        input: &mut self.input,
                    }
                    .dispatch(code);
                    self.ge.flush(&self.mmio, renderer);
                    if std::mem::take(&mut self.kernel.vblank_wait) {
                        break;
                    }
                }
            }
        }

        renderer.present(&self.mmio, &self.display.framebuffer);
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.input.set_button(button, pressed);
    }
}
