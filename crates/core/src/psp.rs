use std::path::Path;

use crate::cpu::Outcome;
use crate::ge::render::Renderer;
use crate::kernel::{
    INTERRUPT_RETURN_STUB, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_STUB,
    MODULE_RETURN_SYSCALL, SYSCALL, Syscall,
};
use crate::{Cpu, Display, GraphicsEngine, Memory, Mmio, format};

const INSTRUCTIONS_PER_FRAME: u32 = 333_000_000 / 60;

pub struct Psp {
    mmio: Mmio,
    cpu: Cpu,
    kernel: Kernel,
    display: Display,
    ge: GraphicsEngine,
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
                    }
                    .dispatch(code);
                    self.ge.flush(&self.mmio, renderer);
                }
            }
        }

        renderer.present(&self.mmio, &self.display.framebuffer);
    }
}
