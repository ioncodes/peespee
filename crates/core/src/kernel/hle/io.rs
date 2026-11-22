use crate::{Memory, kernel::Syscall};

impl<M: Memory> Syscall<'_, M> {
    pub fn open_io(&mut self) {
        tracing::error!(
            path = self.arg_as_cstr(0),
            flags = format_args!("{:08X}", self.arg(1)),
            "sceIoOpen called"
        );
        self.set_result(0);
    }

    pub fn write_io(&mut self) {
        if self.arg(0) == 1 || self.arg(0) == 2 {
            tracing::info!("{}", self.arg_as_str(1, self.arg(2) as usize));
            self.set_result(self.arg(2));
            return;
        }
        
        tracing::error!(
            handle = self.arg(0),
            data = format_args!("{:08X}", self.arg(1)),
            size = self.arg(2),
            "sceIoWrite called"
        );

        self.set_result(self.arg(2));
    }

    pub fn device_control(&mut self) {
        let device = self.arg_as_cstr(0);
        tracing::error!(
            device,
            command = format_args!("{:08X}", self.arg(1)),
            "devctl called"
        );

        // TODO: This is pspautotests stuff
        if device == "emulator:" && self.arg(1) == 2 {
            print!("{}", self.arg_as_str(2, self.arg(3) as usize));
        }

        self.set_result(0);
    }
}
