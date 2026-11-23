use crate::{Memory, kernel::Syscall};

pub const SCE_ERROR_ERRNO_ENOENT: u32 = 0x80010002;

impl<M: Memory> Syscall<'_, M> {
    pub fn open_io(&mut self) {
        let path = self.arg_as_cstr(0);
        let fd = self.kernel.vfs.open(&path, self.arg(1)); // fd or error code
        self.set_result(fd);
    }

    pub fn write_io(&mut self) {
        if self.arg(0) == 1 || self.arg(0) == 2 {
            tracing::info!("{}", self.arg_as_str(1, self.arg(2) as usize));
            self.set_result(self.arg(2));
            return;
        }

        let data = self.arg_as_bytes(1, self.arg(2) as usize);
        let size = self.kernel.vfs.write(self.arg(0), &data);
        self.set_result(size as u32);
    }

    pub fn read_io(&mut self) {
        let mut buffer = vec![0; self.arg(2) as usize];
        let size = self.kernel.vfs.read(self.arg(0), &mut buffer);
        self.mmio.write(self.arg(1), &buffer[..size]);
        self.set_result(size as u32);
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
