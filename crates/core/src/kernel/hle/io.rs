use crate::Memory;
use crate::kernel::Syscall;

pub const SCE_ERROR_ERRNO_ENOENT: u32 = 0x80010002;
pub const SCE_KERNEL_ERROR_BADF: u32 = 0x80020323;

impl<M: Memory> Syscall<'_, M> {
    pub fn open_io(&mut self) {
        let path = self.arg_as_cstr(0);
        let fd = self.kernel.vfs.open(&path, self.arg(1)); // fd or error code
        self.set_result(fd);
    }

    pub fn open_directory(&mut self) {
        let path = self.arg_as_cstr(0);
        let fd = self.kernel.vfs.open_directory(&path);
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

    pub fn change_directory(&mut self) {
        let path = self.arg_as_cstr(0);
        let result = self.kernel.vfs.cwd(&path);
        self.set_result(result);
    }

    pub fn close_io(&mut self) {
        let fd = self.arg(0);
        let result = self.kernel.vfs.close(fd);
        self.set_result(result);
    }

    pub fn seek_io(&mut self) {
        let result = self
            .kernel
            .vfs
            .seek(self.arg(0), self.arg(1) as i32, self.arg(2));
        self.set_result(result);
    }
}
