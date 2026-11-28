use crate::{Address, Psp};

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

pub fn create_semaphore(_psp: &mut Psp, name: String) -> u32 {
    tracing::error!(name, "creating semaphore");
    0
}

pub fn wait_semaphore(_psp: &mut Psp, id: u32, count: u32) -> u32 {
    tracing::error!(id, count, "waiting on semaphore");
    0
}

pub fn signal_semaphore(_psp: &mut Psp, id: u32, count: u32) -> u32 {
    tracing::error!(id, count, "signaling semaphore");
    0
}
