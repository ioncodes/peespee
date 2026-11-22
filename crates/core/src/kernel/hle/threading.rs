use crate::Memory;
use crate::cpu::{REG_A0, REG_A1, REG_GP, REG_SP};
use crate::kernel::Syscall;
use crate::kernel::threads::Thread;

const STACK_ALIGNMENT: u32 = 16;

impl<M: Memory> Syscall<'_, M> {
    pub fn create_thread(&mut self) {
        let handle = self.kernel.allocate_handle();
        let stack = self.kernel.allocate_handle();
        let name = self.arg_as_cstr(0);
        let stack_size = self.arg(3);
        let stack_top = self.kernel.memory.alloc_high(stack, stack_size, &name) + stack_size;

        let thread = Thread::new(
            handle,
            name,
            self.arg(1),
            self.arg(2) as u8,
            stack,
            stack_top.into(),
        );
        self.kernel
            .threads
            .create_thread(thread, self.cpu.gpr(REG_GP));
        self.set_result(handle);
    }

    pub fn start_thread(&mut self) {
        let handle = self.arg(0);
        let arg_size = self.arg(1);
        let arg_addr = self.arg(2);

        let mut arguments = vec![0; arg_size as usize];
        self.mmio.read(arg_addr, &mut arguments);

        let thread = &mut self.kernel.threads[handle];
        let sp = (thread.context.registers[REG_SP as usize] - arg_size) & !(STACK_ALIGNMENT - 1);
        self.mmio.write(sp, &arguments);

        thread.context.registers[REG_A0 as usize] = arg_size;
        thread.context.registers[REG_A1 as usize] = sp;
        thread.context.registers[REG_SP as usize] = sp;
        thread.ready = true;
        tracing::info!(thread = %thread.name, "thread started");

        self.set_result(0);
    }

    pub fn exit_delete_thread(&mut self) {
        let thread = self
            .kernel
            .threads
            .exit_current(self.arg(0) as i32, self.cpu);
        self.kernel.memory.free(thread.stack);
        self.set_result(0);
    }

    pub fn kernel_sleep_thread_callback(&mut self) {
        self.set_result(0);

        let handle = self.kernel.threads.current_thread;
        let thread = &mut self.kernel.threads[handle];
        thread.context.save(self.cpu);
        thread.ready = false;

        self.kernel.threads.schedule_next(self.cpu);
    }

    pub fn get_thread_id(&mut self) {
        self.set_result(self.kernel.threads.current_thread);
    }

    pub fn refer_thread_status(&mut self) {
        // TODO: write SceKernelThreadInfo of thread arg0 to arg1
        self.set_result(0);
    }
}
