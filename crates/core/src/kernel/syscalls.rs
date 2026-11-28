use super::nids::{self, *};
use super::{
    IMPORT_SYSCALL_BASE, INTERRUPT_RETURN_SYSCALL, Kernel, MODULE_RETURN_SYSCALL, SYSCALL,
};
use crate::format::Prx;
use crate::input::Controller;
use crate::{Address, Cpu, Display, GraphicsEngine, Memory};

const JR_RA: u32 = 0x03E0_0008;

pub(crate) struct Syscall<'a, M: Memory> {
    pub kernel: &'a mut Kernel,
    pub cpu: &'a mut Cpu,
    pub mmio: &'a mut M,
    pub display: &'a mut Display,
    pub ge: &'a mut GraphicsEngine,
    pub input: &'a mut Controller,
}

impl<M: Memory> Syscall<'_, M> {
    pub fn arg(&self, index: u8) -> u32 {
        self.cpu.gpr(4 + index)
    }

    pub fn arg_as_cstr(&self, index: u8) -> String {
        let mut addr = Address(self.arg(index));
        let mut bytes = Vec::new();

        loop {
            let byte = self.mmio.read8(addr);
            if byte == 0 {
                break;
            }

            bytes.push(byte);
            addr = addr.wrapping_add(1);
        }

        String::from_utf8_lossy(&bytes).into_owned()
    }

    pub fn arg_as_str(&self, index: u8, len: usize) -> String {
        let mut buffer = vec![0u8; len];
        self.mmio.read(self.arg(index), &mut buffer);
        String::from_utf8_lossy(&buffer).into_owned()
    }

    pub fn arg_as_bytes(&self, index: u8, len: usize) -> Vec<u8> {
        let mut buffer = vec![0u8; len];
        self.mmio.read(self.arg(index), &mut buffer);
        buffer
    }

    pub fn set_result(&mut self, value: u32) {
        self.cpu.set_gpr(2, value);
    }

    pub(crate) fn dispatch(&mut self, code: u32) {
        if code == MODULE_RETURN_SYSCALL {
            self.return_from_module();
            return;
        }

        if code == INTERRUPT_RETURN_SYSCALL {
            *self.cpu = self.kernel.interrupted.take().unwrap();
            return;
        }

        let nid = self.kernel.imports[(code - IMPORT_SYSCALL_BASE) as usize];
        match nid {
            // threading
            SCE_KERNEL_CREATE_THREAD => self.create_thread(),
            SCE_KERNEL_START_THREAD => self.start_thread(),
            SCE_KERNEL_EXIT_DELETE_THREAD => self.exit_delete_thread(),
            SCE_KERNEL_SLEEP_THREAD_CB => self.kernel_sleep_thread_callback(),
            SCE_KERNEL_GET_THREAD_ID => self.get_thread_id(),
            SCE_KERNEL_REFER_THREAD_STATUS => self.refer_thread_status(),

            // callbacks
            SCE_KERNEL_CREATE_CALLBACK => self.create_callback(),
            SCE_KERNEL_REGISTER_EXIT_CALLBACK => self.register_exit_callback(),

            // alloc
            SCE_KERNEL_ALLOC_PARTITION_MEMORY => self.alloc_partition_memory(),
            SCE_KERNEL_FREE_PARTITION_MEMORY => self.free_partition_memory(),
            SCE_KERNEL_GET_BLOCK_HEAD_ADDR => self.get_block_address(),
            SCE_KERNEL_MAX_FREE_MEM_SIZE => self.max_free_partition_memory(),

            // mutex
            SCE_KERNEL_CREATE_LW_MUTEX => self.create_user_mutex(),
            SCE_KERNEL_LOCK_LW_MUTEX => self.lock_user_mutex(),
            SCE_KERNEL_UNLOCK_LW_MUTEX => self.unlock_user_mutex(),
            SCE_KERNEL_DELETE_LW_MUTEX => self.delete_user_mutex(),
            SCE_KERNEL_CREATE_SEMA => self.create_semaphore(),
            SCE_KERNEL_WAIT_SEMA => self.wait_semaphore(),
            SCE_KERNEL_SIGNAL_SEMA => self.signal_semaphore(),

            // stdio
            SCE_KERNEL_STDIN => self.stdin(),
            SCE_KERNEL_STDOUT => self.stdout(),
            SCE_KERNEL_STDERR => self.stderr(),

            // io
            SCE_IO_WRITE => self.write_io(),
            SCE_IO_READ => self.read_io(),
            SCE_IO_OPEN => self.open_io(),
            SCE_IO_DOPEN => self.open_directory(),
            SCE_IO_CLOSE => self.close_io(),
            SCE_IO_DCLOSE => self.close_io(),
            SCE_IO_DEVCTL => self.device_control(),
            SCE_IO_CHDIR => self.change_directory(),
            SCE_IO_LSEEK32 => self.seek_io(),

            // ge
            SCE_GE_EDRAM_GET_ADDR => self.get_edram_addr(),
            SCE_GE_LIST_EN_QUEUE => self.enqueue_display_list(),
            SCE_GE_LIST_UPDATE_STALL_ADDR => self.update_stall_address(),
            SCE_GE_SET_CALLBACK => self.set_ge_callback(),

            // display
            SCE_DISPLAY_SET_MODE => self.set_display_mode(),
            SCE_DISPLAY_SET_FRAME_BUF => self.set_frame_buffer(),
            SCE_DISPLAY_WAIT_VBLANK_START => self.wait_for_vblank(),

            // util
            SCE_UTILITY_GET_SYSTEM_PARAM_INT => self.get_system_parameter(),

            // libc
            SCE_KERNEL_LIBC_GETTIMEOFDAY => self.get_time_of_day(),

            // input
            SCE_CTRL_READ_BUFFER_POSITIVE => self.read_buffer_positive(),

            nid => {
                let name = nids::name(nid).unwrap_or("???");
                tracing::error!("Unimplemented import {nid:08X} [{name}]");
                self.set_result(0);
            }
        }
    }

    fn return_from_module(&mut self) {
        // The module entry point returns its status in $v0.
        let thread = self
            .kernel
            .threads
            .exit_current(self.cpu.gpr(2) as i32, self.cpu);
        self.kernel.memory.free(thread.stack);
    }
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
