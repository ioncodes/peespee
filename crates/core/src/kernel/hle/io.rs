use crate::{Address, Memory, Psp};

pub const SCE_ERROR_ERRNO_ENOENT: u32 = 0x80010002;
pub const SCE_KERNEL_ERROR_BADF: u32 = 0x80020323;
const SCE_STM_FDIR: u32 = 0x1000;
const SCE_STM_FREG: u32 = 0x2000;

pub fn open(psp: &mut Psp, path: String, flags: u32) -> u32 {
    // fd or error code
    psp.kernel.vfs.open(&path, flags)
}

pub fn open_dir(psp: &mut Psp, path: String) -> u32 {
    psp.kernel.vfs.open_directory(&path)
}

pub fn write(psp: &mut Psp, fd: u32, data: Address, size: u32) -> u32 {
    let mut buffer = vec![0; size as usize];
    psp.mmio.read(data, &mut buffer);

    if fd == 1 || fd == 2 {
        tracing::info!("{}", String::from_utf8_lossy(&buffer).trim());
        return size;
    }

    psp.kernel.vfs.write(fd, &buffer) as u32
}

pub fn read(psp: &mut Psp, fd: u32, data: Address, size: u32) -> u32 {
    let mut buffer = vec![0; size as usize];
    let size = psp.kernel.vfs.read(fd, &mut buffer);
    psp.mmio.write(data, &buffer[..size]);
    size as u32
}

pub fn device_control(
    psp: &mut Psp,
    device: String,
    command: u32,
    input: Address,
    input_size: u32,
) -> u32 {
    tracing::error!(
        device,
        command = format_args!("{:08X}", command),
        "devctl called"
    );

    // TODO: This is pspautotests stuff
    if device == "emulator:" && command == 2 {
        let mut buffer = vec![0; input_size as usize];
        psp.mmio.read(input, &mut buffer);
        print!("{}", String::from_utf8_lossy(&buffer));
    }

    0
}

pub fn change_directory(psp: &mut Psp, path: String) -> u32 {
    psp.kernel.vfs.cwd(&path)
}

pub fn close(psp: &mut Psp, fd: u32) -> u32 {
    psp.kernel.vfs.close(fd)
}

pub fn seek32(psp: &mut Psp, fd: u32, offset: i32, whence: u32) -> u32 {
    psp.kernel.vfs.seek(fd, offset as i64, whence) as u32
}

pub fn seek64(psp: &mut Psp, fd: u32, offset: i64, whence: u32) -> u64 {
    psp.kernel.vfs.seek(fd, offset, whence)
}

pub fn get_status(psp: &mut Psp, path: String, output: Address) -> u32 {
    let Some(file) = psp.kernel.vfs.status(&path) else {
        tracing::debug!(path, "sceIoGetstat on a missing file");
        return SCE_ERROR_ERRNO_ENOENT;
    };

    let status = IoStatus {
        mode: if file.directory {
            SCE_STM_FDIR
        } else {
            SCE_STM_FREG
        },
        size: file.size,
        private: [file.sector, 0, 0, 0, 0, 0],
        ..Default::default()
    };
    psp.mmio.write(output, bytemuck::bytes_of(&status));

    0
}

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct IoStatus {
    mode: u32,
    attributes: u32,
    size: u64,
    creation_time: [u32; 4],
    access_time: [u32; 4],
    modification_time: [u32; 4],
    private: [u32; 6],
}
