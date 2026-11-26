use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

use crate::cpu::{REG_A0, REG_A1, REG_GP, REG_RA, REG_SP};
use crate::{Cpu, Memory};

use super::{Handle, MODULE_RETURN_STUB};

pub(super) const ROOT_THREAD: Handle = Handle(0);
pub(super) const ROOT_STACK: Handle = Handle(1);
const STACK_ALIGNMENT: u32 = 16;

pub(crate) struct ThreadManager {
    threads: BTreeMap<Handle, Thread>,
    pub(super) current_thread: Handle,
}

impl ThreadManager {
    pub(crate) fn new(root_stack: Handle, root_stack_top: u32) -> Self {
        let mut root_thread = Thread::new(
            ROOT_THREAD,
            "kernel".to_string(),
            0,
            0,
            root_stack,
            root_stack_top,
        );
        root_thread.ready = true;

        Self {
            threads: BTreeMap::from([(ROOT_THREAD, root_thread)]),
            current_thread: ROOT_THREAD,
        }
    }

    pub(crate) fn create_thread(&mut self, mut thread: Thread, gp: u32) {
        thread.context.registers[REG_GP as usize] = gp;
        self.threads.insert(thread.handle, thread);
    }

    pub(crate) fn exit_current(&mut self, status: i32, cpu: &mut Cpu) -> Thread {
        let thread = self.threads.remove(&self.current_thread).unwrap();
        tracing::info!(status, thread = %thread.name, "thread exited");
        self.schedule_next(cpu);
        thread
    }

    pub(crate) fn schedule_next(&mut self, cpu: &mut Cpu) {
        let ready_threads = self.threads.values().filter(|t| t.ready);
        if let Some(next_thread) = ready_threads.min_by_key(|t| t.priority) {
            next_thread.context.restore(cpu);

            self.current_thread = next_thread.handle;
            tracing::info!(thread = %next_thread.name, "scheduled next thread");
        }
    }

    pub(crate) fn has_active_threads(&self) -> bool {
        self.threads.values().any(|t| t.ready)
    }
}

impl Index<Handle> for ThreadManager {
    type Output = Thread;

    fn index(&self, handle: Handle) -> &Thread {
        &self.threads[&handle]
    }
}

impl IndexMut<Handle> for ThreadManager {
    fn index_mut(&mut self, handle: Handle) -> &mut Thread {
        self.threads.get_mut(&handle).unwrap()
    }
}

pub struct Thread {
    pub handle: Handle,
    pub name: String,
    pub context: ThreadContext,
    pub priority: u8,
    pub ready: bool,
    pub stack: Handle,
}

impl Thread {
    pub fn new(
        handle: Handle,
        name: String,
        addr: u32,
        priority: u8,
        stack: Handle,
        stack_top: u32,
    ) -> Self {
        tracing::info!(name = %name, addr = format_args!("{:08x}", addr), priority, "thread created");

        let mut context = ThreadContext::new(addr);
        context.registers[REG_SP as usize] = stack_top;
        context.registers[REG_RA as usize] = MODULE_RETURN_STUB;

        Self {
            handle,
            name,
            priority,
            context,
            ready: false,
            stack,
        }
    }

    pub fn push_arguments(&mut self, arguments: &[u8], memory: &mut impl Memory) {
        let arg_size = arguments.len() as u32;
        let sp = (self.context.registers[REG_SP as usize] - arg_size) & !(STACK_ALIGNMENT - 1);
        memory.write(sp, arguments);

        self.context.registers[REG_A0 as usize] = arg_size;
        self.context.registers[REG_A1 as usize] = sp;
        self.context.registers[REG_SP as usize] = sp;
    }
}

pub struct ThreadContext {
    pub registers: [u32; 32],
    pub pc: u32,
}

impl ThreadContext {
    pub fn new(pc: u32) -> Self {
        Self {
            registers: [0; 32],
            pc,
        }
    }

    pub fn restore(&self, cpu: &mut Cpu) {
        for (index, value) in self.registers.iter().enumerate() {
            cpu.set_gpr(index as u8, *value);
        }
        cpu.set_pc(self.pc);
    }

    pub fn save(&mut self, cpu: &Cpu) {
        for (index, value) in self.registers.iter_mut().enumerate() {
            *value = cpu.gpr(index as u8);
        }
        self.pc = cpu.pc();
    }
}

pub struct Callback {
    pub owner: Handle,
    pub entry: u32,
    pub common: u32,
}
