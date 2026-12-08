use super::event::WaitMode;
use super::handle::Handle;
use super::hle::{
    alloc, audio, callbacks, display, ge, input, io, libc, stdio, sync, threading, util,
};
use super::nids::{self, *};
use super::{
    IMPORT_SYSCALL_BASE, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_SYSCALL, SYSCALL,
};
use crate::audio::AudioFormat;
use crate::cpu::{REG_A0, REG_V0, REG_V1};
use crate::format::Prx;
use crate::kernel::hle::{atrac, dma, event, font, intr, mpeg, umd};
use crate::{Address, Cpu, Memory, Psp};

const JR_RA: u32 = 0x03E0_0008;

pub(crate) fn dispatch(psp: &mut Psp, code: u32) {
    if code == MODULE_RETURN_SYSCALL {
        return_from_module(psp);
        return;
    }

    if code == INTERRUPT_RETURN_SYSCALL {
        psp.cpu = psp.kernel.interrupted.take().unwrap();
        psp.kernel.reschedule(&mut psp.cpu);
        return;
    }

    let nid = psp.kernel.imports[(code - IMPORT_SYSCALL_BASE) as usize];
    match nid {
        // threading
        SCE_KERNEL_CREATE_THREAD => threading::create_thread.invoke(psp),
        SCE_KERNEL_START_THREAD => threading::start_thread.invoke(psp),
        SCE_KERNEL_EXIT_DELETE_THREAD => threading::exit_delete_thread.invoke(psp),
        SCE_KERNEL_EXIT_THREAD => threading::exit_thread.invoke(psp),
        SCE_KERNEL_SLEEP_THREAD_CB => threading::sleep_thread_callback.invoke(psp),
        SCE_KERNEL_DELAY_THREAD => threading::delay_thread.invoke(psp),
        SCE_KERNEL_DELAY_THREAD_CB => threading::delay_thread_callback.invoke(psp),
        SCE_KERNEL_GET_THREAD_ID => threading::get_thread_id.invoke(psp),
        SCE_KERNEL_REFER_THREAD_STATUS => threading::refer_thread_status.invoke(psp),
        SCE_KERNEL_GET_THREAD_EXIT_STATUS => threading::get_thread_exit_status.invoke(psp),
        SCE_KERNEL_DELETE_THREAD => threading::delete_thread.invoke(psp),
        SCE_KERNEL_SLEEP_THREAD => threading::sleep_thread.invoke(psp),
        SCE_KERNEL_WAKEUP_THREAD => threading::wake_thread.invoke(psp),
        SCE_KERNEL_CANCEL_WAKEUP_THREAD => threading::cancel_wake_thread.invoke(psp),
        SCE_KERNEL_TERMINATE_THREAD => threading::terminate_thread.invoke(psp),
        SCE_KERNEL_TERMINATE_DELETE_THREAD => threading::terminate_delete_thread.invoke(psp),
        SCE_KERNEL_CHANGE_THREAD_PRIORITY => threading::change_thread_priority.invoke(psp),

        // callbacks
        SCE_KERNEL_CREATE_CALLBACK => callbacks::create_callback.invoke(psp),
        SCE_KERNEL_REGISTER_EXIT_CALLBACK => callbacks::register_exit_callback.invoke(psp),

        // alloc
        SCE_KERNEL_ALLOC_PARTITION_MEMORY => alloc::alloc_partition_memory.invoke(psp),
        SCE_KERNEL_FREE_PARTITION_MEMORY => alloc::free_partition_memory.invoke(psp),
        SCE_KERNEL_GET_BLOCK_HEAD_ADDR => alloc::get_block_address.invoke(psp),
        SCE_KERNEL_MAX_FREE_MEM_SIZE => alloc::max_free_partition_memory.invoke(psp),
        SCE_KERNEL_CREATE_VPL => alloc::create_vpl.invoke(psp),
        SCE_KERNEL_ALLOCATE_VPL => alloc::allocate_vpl.invoke(psp),
        SCE_KERNEL_TRY_ALLOCATE_VPL => alloc::try_allocate_vpl.invoke(psp),
        SCE_KERNEL_FREE_VPL => alloc::free_vpl.invoke(psp),
        SCE_KERNEL_CREATE_FPL => alloc::create_fpl.invoke(psp),
        SCE_KERNEL_ALLOCATE_FPL => alloc::allocate_fpl.invoke(psp),
        SCE_KERNEL_TRY_ALLOCATE_FPL => alloc::try_allocate_fpl.invoke(psp),
        SCE_KERNEL_FREE_FPL => alloc::free_fpl.invoke(psp),

        // mutex
        SCE_KERNEL_CREATE_LW_MUTEX => sync::create_user_mutex.invoke(psp),
        SCE_KERNEL_LOCK_LW_MUTEX => sync::lock_user_mutex.invoke(psp),
        SCE_KERNEL_UNLOCK_LW_MUTEX => sync::unlock_user_mutex.invoke(psp),
        SCE_KERNEL_DELETE_LW_MUTEX => sync::delete_user_mutex.invoke(psp),
        SCE_KERNEL_CREATE_SEMA => sync::create_semaphore.invoke(psp),
        SCE_KERNEL_WAIT_SEMA => sync::wait_semaphore.invoke(psp),
        SCE_KERNEL_WAIT_SEMA_CB => sync::wait_semaphore_callback.invoke(psp),
        SCE_KERNEL_SIGNAL_SEMA => sync::signal_semaphore.invoke(psp),

        // event
        SCE_KERNEL_CREATE_EVENT_FLAG => event::create_event_flag.invoke(psp),
        SCE_KERNEL_SET_EVENT_FLAG => event::set_event_flag.invoke(psp),
        SCE_KERNEL_CLEAR_EVENT_FLAG => event::clear_event_flag.invoke(psp),
        SCE_KERNEL_WAIT_EVENT_FLAG => event::wait_event_flag.invoke(psp),
        SCE_KERNEL_WAIT_EVENT_FLAG_CB => event::wait_event_flag_callback.invoke(psp),
        SCE_KERNEL_POLL_EVENT_FLAG => event::poll_event_flag.invoke(psp),
        SCE_KERNEL_DELETE_EVENT_FLAG => event::delete_event_flag.invoke(psp),

        // stdio
        SCE_KERNEL_STDIN => stdio::stdin.invoke(psp),
        SCE_KERNEL_STDOUT => stdio::stdout.invoke(psp),
        SCE_KERNEL_STDERR => stdio::stderr.invoke(psp),

        // io
        SCE_IO_WRITE => io::write.invoke(psp),
        SCE_IO_READ => io::read.invoke(psp),
        SCE_IO_OPEN => io::open.invoke(psp),
        SCE_IO_DOPEN => io::open_dir.invoke(psp),
        SCE_IO_CLOSE => io::close.invoke(psp),
        SCE_IO_DCLOSE => io::close.invoke(psp),
        SCE_IO_DEVCTL => io::device_control.invoke(psp),
        SCE_IO_CHDIR => io::change_directory.invoke(psp),
        SCE_IO_LSEEK => io::seek64.invoke(psp),
        SCE_IO_LSEEK32 => io::seek32.invoke(psp),
        SCE_IO_LSEEK_ASYNC => io::seek64_async.invoke(psp),
        SCE_IO_LSEEK32_ASYNC => io::seek32_async.invoke(psp),
        SCE_IO_GETSTAT => io::get_status.invoke(psp),
        SCE_IO_OPEN_ASYNC => io::open_async.invoke(psp),
        SCE_IO_CLOSE_ASYNC => io::close_async.invoke(psp),
        SCE_IO_WRITE_ASYNC => io::write_async.invoke(psp),
        SCE_IO_READ_ASYNC => io::read_async.invoke(psp),
        SCE_IO_POLL_ASYNC => io::poll_async.invoke(psp),
        SCE_IO_WAIT_ASYNC => io::wait_async.invoke(psp),
        SCE_IO_WAIT_ASYNC_CB => io::wait_async_callback.invoke(psp),

        // ge
        SCE_GE_EDRAM_GET_ADDR => ge::get_edram_addr.invoke(psp),
        SCE_GE_LIST_EN_QUEUE => ge::enqueue_display_list.invoke(psp),
        SCE_GE_LIST_UPDATE_STALL_ADDR => ge::update_stall_address.invoke(psp),
        SCE_GE_SET_CALLBACK => ge::set_callback.invoke(psp),

        // display
        SCE_DISPLAY_SET_MODE => display::set_display_mode.invoke(psp),
        SCE_DISPLAY_SET_FRAME_BUF => display::set_frame_buffer.invoke(psp),
        SCE_DISPLAY_WAIT_VBLANK_START => display::wait_for_vblank.invoke(psp),
        SCE_DISPLAY_WAIT_VBLANK_START_CB => display::wait_for_vblank_callback.invoke(psp),
        SCE_DISPLAY_GET_VCOUNT => display::get_vcount.invoke(psp),

        // util
        SCE_UTILITY_GET_SYSTEM_PARAM_INT => util::get_system_parameter.invoke(psp),

        // libc
        SCE_KERNEL_LIBC_GETTIMEOFDAY => libc::get_time_of_day.invoke(psp),

        // input
        SCE_CTRL_SET_SAMPLING_CYCLE => input::set_sampling_cycle.invoke(psp),
        SCE_CTRL_READ_BUFFER_POSITIVE => input::read_buffer_positive.invoke(psp),
        SCE_CTRL_PEEK_BUFFER_POSITIVE => input::peek_buffer_positive.invoke(psp),

        // audio
        SCE_AUDIO_CH_RESERVE => audio::reserve_channel.invoke(psp),
        SCE_AUDIO_OUTPUT_PANNED_BLOCKING => audio::output_panned_blocking.invoke(psp),
        SCE_AUDIO_OUTPUT_BLOCKING => audio::output_blocking.invoke(psp),

        // umd
        SCE_UMD_ACTIVATE => umd::activate.invoke(psp),
        SCE_UMD_GET_DRIVE_STAT => umd::drive_status.invoke(psp),
        SCE_UMD_WAIT_DRIVE_STAT => umd::wait_drive_status.invoke(psp),
        SCE_UMD_WAIT_DRIVE_STAT_CB => umd::wait_drive_status_callback.invoke(psp),
        SCE_UMD_CHECK_MEDIUM => umd::check_medium.invoke(psp),

        // dmac
        SCE_DMAC_MEMCPY => dma::memcpy.invoke(psp),

        // mpeg
        SCE_MPEG_RINGBUFFER_CONSTRUCT => mpeg::create_ringbuffer.invoke(psp),
        SCE_MPEG_RINGBUFFER_AVAILABLE_SIZE => mpeg::ringbuffer_available_size.invoke(psp),
        SCE_PSMF_PLAYER_CREATE => mpeg::create_psmf_player.invoke(psp),

        // atrac
        SCE_ATRAC_GET_REMAIN_FRAME => atrac::get_remain_frame.invoke(psp),
        SCE_ATRAC_DECODE_DATA => atrac::decode_data.invoke(psp),

        // interrupts
        SCE_KERNEL_REGISTER_SUB_INTR_HANDLER => intr::register_interrupt_handler.invoke(psp),
        SCE_KERNEL_ENABLE_SUB_INTR => intr::enable_interrupt.invoke(psp),

        // font
        SCE_FONT_NEW_LIB => font::new_library.invoke(psp),
        SCE_FONT_OPEN_USER_MEMORY => font::open_user_memory.invoke(psp),

        nid => {
            let name = nids::name(nid).unwrap_or("???");
            tracing::error!("Unimplemented import {nid:08X} [{name}]");
            psp.cpu.set_gpr(REG_V0, 0);
        }
    }

    psp.kernel.reschedule(&mut psp.cpu);
}

fn return_from_module(psp: &mut Psp) {
    // The module entry point returns its status in $v0. Its thread is deleted, which frees the
    // stack for the threads the module creates later.
    threading::exit_delete_thread(psp, psp.cpu.gpr(REG_V0) as i32);
    psp.kernel.reschedule(&mut psp.cpu);
}

impl Kernel {
    pub(crate) fn link_imports(
        &mut self,
        prx: &Prx,
        base: impl Into<Address>,
        memory: &mut impl Memory,
    ) {
        let base = base.into();
        for import in &prx.imports {
            for function in &import.functions {
                let code = IMPORT_SYSCALL_BASE + self.imports.len() as u32;
                self.imports.push(function.nid);

                let stub = base + function.stub;
                memory.write32(stub, JR_RA);
                memory.write32(stub.wrapping_add(4), (code << 6) | SYSCALL);
            }
        }
    }
}

pub(crate) trait Handler<Args> {
    fn invoke(self, psp: &mut Psp);
}

macro_rules! impl_handler {
    ($($argument:ident: $Argument:ident),*) => {
        impl<Function, Output, $($Argument: SyscallArg),*> Handler<($($Argument,)*)> for Function
        where
            Function: FnOnce(&mut Psp, $($Argument),*) -> Output,
            Output: SyscallOutput,
        {
            #[allow(unused_mut, unused_variables)]
            fn invoke(self, psp: &mut Psp) {
                let mut register = REG_A0;
                $(let $argument = $Argument::decode(psp, &mut register);)*
                self(psp, $($argument),*).encode(&mut psp.cpu);
            }
        }
    };
}

impl_handler!();
impl_handler!(a0: A0);
impl_handler!(a0: A0, a1: A1);
impl_handler!(a0: A0, a1: A1, a2: A2);
impl_handler!(a0: A0, a1: A1, a2: A2, a3: A3);
impl_handler!(a0: A0, a1: A1, a2: A2, a3: A3, t0: T0);
impl_handler!(a0: A0, a1: A1, a2: A2, a3: A3, t0: T0, t1: T1);

pub(crate) trait SyscallArg: Sized {
    fn decode(psp: &Psp, register: &mut u8) -> Self;
}

impl SyscallArg for u32 {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        let value = psp.cpu.gpr(*register);
        *register += 1;
        value
    }
}

impl SyscallArg for i32 {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        u32::decode(psp, register) as i32
    }
}

// a 64 bit argument occupies an aligned register pair with the low word first
impl SyscallArg for i64 {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        *register = register.next_multiple_of(2);
        let low = u32::decode(psp, register) as u64;
        let high = u32::decode(psp, register) as u64;
        ((high << 32) | low) as i64
    }
}

impl SyscallArg for Address {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        u32::decode(psp, register).into()
    }
}

impl SyscallArg for Handle {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        u32::decode(psp, register).into()
    }
}

impl SyscallArg for AudioFormat {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        u32::decode(psp, register).into()
    }
}

impl SyscallArg for WaitMode {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        u32::decode(psp, register).into()
    }
}

impl SyscallArg for String {
    fn decode(psp: &Psp, register: &mut u8) -> Self {
        let mut address = Address::decode(psp, register);
        let mut bytes = Vec::new();

        loop {
            let byte = psp.mmio.read8(address);
            if byte == 0 {
                break;
            }

            bytes.push(byte);
            address = address.wrapping_add(1);
        }

        String::from_utf8_lossy(&bytes).into_owned()
    }
}

pub(crate) trait SyscallOutput {
    fn encode(self, cpu: &mut Cpu);
}

impl SyscallOutput for () {
    fn encode(self, _cpu: &mut Cpu) {}
}

impl SyscallOutput for u32 {
    fn encode(self, cpu: &mut Cpu) {
        cpu.set_gpr(REG_V0, self);
    }
}

impl SyscallOutput for u64 {
    fn encode(self, cpu: &mut Cpu) {
        cpu.set_gpr(REG_V0, self as u32);
        cpu.set_gpr(REG_V1, (self >> 32) as u32);
    }
}

impl SyscallOutput for Address {
    fn encode(self, cpu: &mut Cpu) {
        u32::from(self).encode(cpu);
    }
}

impl SyscallOutput for Handle {
    fn encode(self, cpu: &mut Cpu) {
        u32::from(self).encode(cpu);
    }
}
