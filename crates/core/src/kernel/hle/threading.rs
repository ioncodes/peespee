use std::time::Duration;

use crate::cpu::{self, REG_GP};
use crate::kernel::Handle;
use crate::kernel::threads::{Thread, ThreadState, WaitType};
use crate::scheduler::Event;
use crate::{Address, Memory, Psp};

const SCE_KERNEL_ERROR_NOT_DORMANT: u32 = 0x800201a4;
const SCE_KERNEL_TH_NO_FILLSTACK: u32 = 0x00100000;
const SCE_KERNEL_TH_CLEAR_STACK: u32 = 0x00200000;
const SCE_KERNEL_ERROR_UNKNOWN_THID: u32 = 0x80020198;
const SCE_KERNEL_TH_SELF: Handle = Handle(0);

pub fn create_thread(
    psp: &mut Psp,
    name: String,
    entry: Address,
    priority: u32,
    stack_size: u32,
    attr: u32,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    let stack = psp.kernel.allocate_handle();
    let stack_bottom = psp.kernel.memory.alloc_high(stack, stack_size, &name);

    if attr & SCE_KERNEL_TH_NO_FILLSTACK == 0 {
        psp.mmio.fill(stack_bottom, stack_size as usize, 0xFF);
    }

    let thread = Thread::new(
        handle,
        name,
        entry.into(),
        priority as u8,
        stack,
        stack_bottom.into(),
        stack_size,
        attr & SCE_KERNEL_TH_CLEAR_STACK != 0,
    );
    psp.kernel
        .threads
        .create_thread(thread, psp.cpu.gpr(REG_GP));
    handle
}

pub fn start_thread(psp: &mut Psp, handle: Handle, arg_size: u32, arg_addr: Address) -> u32 {
    let mut arguments = vec![0; arg_size as usize];
    psp.mmio.read(arg_addr, &mut arguments);

    let Some(thread) = psp.kernel.threads.lookup_thread_mut(handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_THID;
    };
    thread.init_thread_local_area(&mut psp.mmio);
    thread.push_arguments(&arguments, &mut psp.mmio);
    thread.state = ThreadState::Ready;
    thread.wakeup_count = 0;
    tracing::info!(thread = %thread.name, "thread started");

    0
}

pub fn exit_delete_thread(psp: &mut Psp, status: i32) {
    let current = psp.kernel.threads.current.unwrap();
    psp.kernel.threads.exit_current(status);
    let thread = psp.kernel.threads.delete(current);
    if thread.clear_stack {
        psp.mmio
            .fill(thread.stack_bottom, thread.stack_size as usize, 0);
    }
    psp.kernel.memory.free(thread.stack);
}

pub fn exit_thread(psp: &mut Psp, status: i32) {
    psp.kernel.threads.exit_current(status);
}

pub fn delete_thread(psp: &mut Psp, handle: Handle) -> u32 {
    let Some(thread) = psp.kernel.threads.lookup_thread(handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_THID;
    };

    if thread.state != ThreadState::Dormant {
        return SCE_KERNEL_ERROR_NOT_DORMANT;
    }

    let thread = psp.kernel.threads.delete(handle);
    if thread.clear_stack {
        psp.mmio
            .fill(thread.stack_bottom, thread.stack_size as usize, 0);
    }
    psp.kernel.memory.free(thread.stack);
    0
}

pub fn get_thread_exit_status(psp: &mut Psp, handle: Handle) -> u32 {
    let thread = &psp.kernel.threads[handle];
    if thread.state != ThreadState::Dormant {
        return SCE_KERNEL_ERROR_NOT_DORMANT;
    }
    thread.exit_status as u32
}

pub fn delay_thread(psp: &mut Psp, microseconds: u32) -> u32 {
    let delay = Duration::from_micros(microseconds.max(100) as u64);
    let wake_cycle = psp.scheduler.cycles + cpu::cycles(delay);
    let thread = psp.kernel.threads.current.unwrap();
    psp.kernel.threads.wait_current(WaitType::Delay(wake_cycle));
    psp.scheduler
        .schedule(wake_cycle, Event::WakeThread(thread));
    0
}

pub fn delay_thread_callback(psp: &mut Psp, microseconds: u32) -> u32 {
    self::delay_thread(psp, microseconds)
}

pub fn get_thread_id(psp: &mut Psp) -> Handle {
    psp.kernel.threads.current.unwrap()
}

pub fn refer_thread_status(_psp: &mut Psp) -> u32 {
    // TODO: write SceKernelThreadInfo of thread arg0 to arg1
    0
}

pub fn sleep_thread(psp: &mut Psp) -> u32 {
    if let Some(thread) = psp.kernel.threads.current_mut() {
        if thread.wakeup_count > 0 {
            thread.wakeup_count -= 1;
            return 0;
        }
    }

    psp.kernel.threads.wait_current(WaitType::Sleep);
    0
}

pub fn sleep_thread_callback(psp: &mut Psp) -> u32 {
    if let Some(thread) = psp.kernel.threads.current_mut() {
        if thread.wakeup_count > 0 {
            thread.wakeup_count -= 1;
            return 0;
        }
    }

    psp.kernel.threads.wait_current(WaitType::SleepCallback);
    0
}

pub fn wake_thread(psp: &mut Psp, handle: Handle) -> u32 {
    let Some(thread) = psp.kernel.threads.lookup_thread_mut(handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_THID;
    };

    match thread.state {
        ThreadState::Waiting(WaitType::Sleep | WaitType::SleepCallback) => {
            thread.state = ThreadState::Ready;
        }
        _ => thread.wakeup_count += 1,
    }
    0
}

pub fn cancel_wake_thread(psp: &mut Psp, handle: Handle) -> u32 {
    let handle = if handle == SCE_KERNEL_TH_SELF {
        psp.kernel.threads.current.unwrap()
    } else {
        handle
    };
    std::mem::take(&mut psp.kernel.threads[handle].wakeup_count)
}

pub fn terminate_thread(psp: &mut Psp, handle: Handle) -> u32 {
    let Some(thread) = psp.kernel.threads.lookup_thread_mut(handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_THID;
    };
    thread.state = ThreadState::Dormant;
    0
}

pub fn terminate_delete_thread(psp: &mut Psp, handle: Handle) -> u32 {
    terminate_thread(psp, handle);
    delete_thread(psp, handle)
}

pub fn change_thread_priority(psp: &mut Psp, handle: Handle, priority: u32) -> u32 {
    let handle = if handle == SCE_KERNEL_TH_SELF {
        psp.kernel.threads.current.unwrap()
    } else {
        handle
    };
    let Some(thread) = psp.kernel.threads.lookup_thread_mut(handle) else {
        return SCE_KERNEL_ERROR_UNKNOWN_THID;
    };

    thread.priority = priority as u8;
    0
}
