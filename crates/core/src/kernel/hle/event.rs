use crate::kernel::event::WaitMode;
use crate::kernel::{Event, Handle, WaitType};
use crate::{Address, Memory, Psp};

const SCE_KERNEL_ERROR_UNKNOWN_EVFID: u32 = 0x8002019a;
const SCE_KERNEL_ERROR_EVF_COND: u32 = 0x800201AF;

pub fn create_event_flag(
    psp: &mut Psp,
    name: String,
    _attr: u32,
    init_pattern: u32,
    _opt_param: Address,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    psp.kernel
        .events
        .insert(handle, Event::new(name, init_pattern));
    handle
}

pub fn set_event_flag(psp: &mut Psp, handle: Handle, pattern: u32) -> u32 {
    let Some(event) = psp.kernel.events.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_EVFID;
    };

    event.pattern |= pattern;

    psp.kernel.threads.wake_where(|wait_type| {
        let WaitType::Event {
            handle: waited_handle,
            pattern: waited_pattern,
            wait_mode,
            result,
        } = wait_type
        else {
            return false;
        };
        if waited_handle != handle {
            return false;
        }
        let Some(previous) = event.poll(waited_pattern, wait_mode) else {
            return false;
        };

        if result != Address::NULL {
            psp.mmio.write32(result, previous);
        }
        true
    });

    0
}

pub fn clear_event_flag(psp: &mut Psp, handle: Handle, pattern: u32) -> u32 {
    let Some(event) = psp.kernel.events.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_EVFID;
    };

    event.pattern &= pattern;
    0
}

pub fn wait_event_flag(
    psp: &mut Psp,
    handle: Handle,
    pattern: u32,
    wait_mode: WaitMode,
    result: Address,
    _timeout: Address,
) -> u32 {
    let Some(event) = psp.kernel.events.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_EVFID;
    };

    match event.poll(pattern, wait_mode) {
        Some(previous) => {
            if result != Address::NULL {
                psp.mmio.write32(result, previous);
            }
        }
        None => psp.kernel.threads.wait_current(WaitType::Event {
            handle,
            pattern,
            wait_mode,
            result,
        }),
    }
    0
}

pub fn wait_event_flag_callback(
    psp: &mut Psp,
    handle: Handle,
    pattern: u32,
    wait_mode: WaitMode,
    result: Address,
    timeout: Address,
) -> u32 {
    wait_event_flag(psp, handle, pattern, wait_mode, result, timeout)
}

pub fn poll_event_flag(
    psp: &mut Psp,
    handle: Handle,
    pattern: u32,
    wait_mode: WaitMode,
    result: Address,
) -> u32 {
    let Some(event) = psp.kernel.events.get_mut(&handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_EVFID;
    };

    let (value, status) = match event.poll(pattern, wait_mode) {
        Some(previous) => (previous, 0),
        None => (event.pattern, SCE_KERNEL_ERROR_EVF_COND),
    };
    if result != Address::NULL {
        psp.mmio.write32(result, value);
    }
    status
}

pub fn delete_event_flag(psp: &mut Psp, handle: Handle) -> u32 {
    if psp.kernel.events.remove(&handle).is_none() {
        return SCE_KERNEL_ERROR_UNKNOWN_EVFID;
    }
    0
}
