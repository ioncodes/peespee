use crate::kernel::WaitType;
use crate::kernel::vfs::AsyncOperation;
use crate::{Address, Memory, Psp};

pub const SCE_ERROR_ERRNO_ENOENT: u32 = 0x80010002;
pub const SCE_KERNEL_ERROR_BADF: u32 = 0x80020323;
pub const SCE_KERNEL_ERROR_NOASYNC: u32 = 0x8002032A;
const SCE_STM_FDIR: u32 = 0x1000;
const SCE_STM_FREG: u32 = 0x2000;

const ASYNC_CYCLES: u64 = 1000;

pub fn open(psp: &mut Psp, path: String, flags: u32) -> u32 {
    // fd or error code
    psp.kernel.vfs.open(&path, flags)
}

pub fn open_async(psp: &mut Psp, path: String, flags: u32) -> u32 {
    let fd = psp.kernel.vfs.open(&path, flags);
    psp.kernel.vfs.begin_async(fd, AsyncOperation::Open);
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    fd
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

pub fn write_async(psp: &mut Psp, fd: u32, data: Address, size: u32) -> u32 {
    psp.kernel
        .vfs
        .begin_async(fd, AsyncOperation::Write { data, size });
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    0
}

pub fn read(psp: &mut Psp, fd: u32, data: Address, size: u32) -> u32 {
    let mut buffer = vec![0; size as usize];
    let size = psp.kernel.vfs.read(fd, &mut buffer);
    psp.mmio.write(data, &buffer[..size]);
    size as u32
}

pub fn read_async(psp: &mut Psp, fd: u32, data: Address, size: u32) -> u32 {
    psp.kernel
        .vfs
        .begin_async(fd, AsyncOperation::Read { data, size });
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    0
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

pub fn close_async(psp: &mut Psp, fd: u32) -> u32 {
    psp.kernel.vfs.begin_async(fd, AsyncOperation::Close);
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    0
}

pub fn seek32(psp: &mut Psp, fd: u32, offset: i32, whence: u32) -> u32 {
    psp.kernel.vfs.seek(fd, offset as i64, whence) as u32
}

pub fn seek32_async(psp: &mut Psp, fd: u32, offset: i32, whence: u32) -> u32 {
    psp.kernel.vfs.begin_async(
        fd,
        AsyncOperation::Seek {
            offset: offset as i64,
            whence,
        },
    );
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    0
}

pub fn seek64(psp: &mut Psp, fd: u32, offset: i64, whence: u32) -> u64 {
    psp.kernel.vfs.seek(fd, offset, whence)
}

pub fn seek64_async(psp: &mut Psp, fd: u32, offset: i64, whence: u32) -> u32 {
    psp.kernel
        .vfs
        .begin_async(fd, AsyncOperation::Seek { offset, whence });
    psp.scheduler.schedule(
        psp.scheduler.cycles + ASYNC_CYCLES,
        crate::scheduler::Event::AsyncIo(fd),
    );
    0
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

pub fn poll_async(psp: &mut Psp, fd: u32, addr: Address) -> u32 {
    if !psp.kernel.vfs.fd_exists(fd) {
        return SCE_KERNEL_ERROR_BADF;
    }

    let Some(async_result) = psp.kernel.vfs.async_request(fd) else {
        return SCE_KERNEL_ERROR_NOASYNC;
    };

    if async_result.running {
        return 1;
    }

    psp.mmio.write(addr, &async_result.result.to_le_bytes());
    psp.kernel.vfs.collect_async(fd);

    0
}

pub fn wait_async(psp: &mut Psp, fd: u32, addr: Address) -> u32 {
    if !psp.kernel.vfs.fd_exists(fd) {
        return SCE_KERNEL_ERROR_BADF;
    }

    let Some(async_request) = psp.kernel.vfs.async_request_mut(fd) else {
        return SCE_KERNEL_ERROR_NOASYNC;
    };

    if async_request.running {
        async_request.address = Some(addr);
        psp.kernel.threads.wait_current(WaitType::AsyncIo(fd));
    } else {
        psp.mmio.write(addr, &async_request.result.to_le_bytes());
        psp.kernel.vfs.collect_async(fd);
    }

    0
}

pub fn wait_async_callback(psp: &mut Psp, fd: u32, addr: Address) -> u32 {
    self::wait_async(psp, fd, addr)
}

pub(crate) fn complete_async(psp: &mut Psp, fd: u32) {
    let Some(async_request) = psp.kernel.vfs.async_request(fd) else {
        tracing::error!(fd, "no async request found for completion");
        return;
    };
    let address = async_request.address;

    let result = match async_request.operation {
        AsyncOperation::Open => fd as i64,
        AsyncOperation::Read { data, size } => self::read(psp, fd, data, size) as i32 as i64,
        AsyncOperation::Write { data, size } => self::write(psp, fd, data, size) as i32 as i64,
        AsyncOperation::Seek { offset, whence } => self::seek64(psp, fd, offset, whence) as i64,
        AsyncOperation::Close => 0,
    };
    psp.kernel.vfs.finish_async(fd, result);

    if let Some(address) = address {
        psp.mmio.write(address, &result.to_le_bytes());
        psp.kernel.vfs.collect_async(fd);
        psp.kernel.threads.wake(WaitType::AsyncIo(fd));
    }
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
