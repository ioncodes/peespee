use crate::kernel::sema::Semaphore;
use crate::kernel::{Handle, WaitType};
use crate::{Address, Psp};

const SCE_KERNEL_ERROR_UNKNOWN_SEMID: u32 = 0x80020199;
const SCE_KERNEL_ERROR_SEMA_OVF: u32 = 0x800201AE;

// sceKernelCreateLwMutex => Lw = Lightweight = User
pub fn create_user_mutex(_psp: &mut Psp, _work_area: Address, name: String) -> u32 {
    tracing::error!(name, "creating user mutex");
    0
}

pub fn lock_user_mutex(_psp: &mut Psp, work_area: Address, count: u32) -> u32 {
    tracing::error!(%work_area, count, "locking user mutex");
    0
}

pub fn unlock_user_mutex(_psp: &mut Psp, work_area: Address, count: u32) -> u32 {
    tracing::error!(%work_area, count, "unlocking user mutex");
    0
}

pub fn delete_user_mutex(_psp: &mut Psp, work_area: Address) -> u32 {
    tracing::error!(%work_area, "deleting user mutex");
    0
}

pub fn create_semaphore(
    psp: &mut Psp,
    name: String,
    _attr: u32,
    initial_count: u32,
    max_count: u32,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    psp.kernel
        .semaphores
        .insert(handle, Semaphore::new(name, initial_count, max_count));
    handle
}

pub fn wait_semaphore(psp: &mut Psp, handle: Handle, count: u32) -> u32 {
    let Some(sema) = psp.kernel.semaphores.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_SEMID;
    };

    if !sema.acquire(count) {
        psp.kernel.threads.wait_current(WaitType::Semaphore(handle));
    }

    0
}

pub fn wait_semaphore_callback(psp: &mut Psp, handle: Handle, count: u32) -> u32 {
    wait_semaphore(psp, handle, count)
}

pub fn signal_semaphore(psp: &mut Psp, handle: Handle, count: u32) -> u32 {
    let Some(sema) = psp.kernel.semaphores.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_SEMID;
    };
    if !sema.release(count) {
        return SCE_KERNEL_ERROR_SEMA_OVF;
    }

    while sema.count > 0 && psp.kernel.threads.wake_one(WaitType::Semaphore(handle)) {
        sema.count -= 1;
    }

    0
}
