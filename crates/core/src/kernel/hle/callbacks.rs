use crate::kernel::{Callback, Handle};
use crate::{Address, Psp};

pub fn create_callback(psp: &mut Psp, _name: Address, entry: u32, common: u32) -> Handle {
    let handle = psp.kernel.allocate_handle();
    let callback = Callback {
        owner: psp.kernel.threads.current.unwrap(),
        entry,
        common,
    };

    psp.kernel.callbacks.insert(handle, callback);
    handle
}

pub fn register_exit_callback(psp: &mut Psp, callback: Handle) -> u32 {
    psp.kernel.exit_callback = Some(callback);
    0
}
