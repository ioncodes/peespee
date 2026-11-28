use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

use super::{Handle, MODULE_RETURN_STUB};
use crate::cpu::{REG_A0, REG_A1, REG_GP, REG_RA, REG_SP};
use crate::{Cpu, Memory};

pub(super) const ROOT_THREAD: Handle = Handle(0);
pub(super) const ROOT_STACK: Handle = Handle(1);
const STACK_ALIGNMENT: u32 = 16;

pub(crate) struct ThreadManager {
    threads: BTreeMap<Handle, Thread>,
    pub(super) current: Option<Handle>,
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
            current: None,
        }
    }

    pub(crate) fn create_thread(&mut self, mut thread: Thread, gp: u32) {
        thread.context.set_gpr(REG_GP, gp);
        self.threads.insert(thread.handle, thread);
    }

    pub(crate) fn exit_current(&mut self, status: i32) -> Thread {
        let thread = self.threads.remove(&self.current.unwrap()).unwrap();
        tracing::info!(status, thread = %thread.name, "thread exited");
        thread
    }

    pub(crate) fn sleep_current(&mut self) {
        let current = self.current.unwrap();
        self[current].ready = false;
    }

    pub(crate) fn reschedule(&mut self, cpu: &mut Cpu) {
        let running = self
            .current
            .and_then(|handle| self.threads.get(&handle))
            .is_some_and(|thread| thread.ready);
        if running {
            return;
        }

        let next = self
            .threads
            .values()
            .filter(|thread| thread.ready)
            .min_by_key(|thread| thread.priority)
            .map(|thread| thread.handle);
        if let Some(current) = self.current
            && let Some(thread) = self.threads.get_mut(&current)
        {
            thread.save_context(cpu);
        }

        if let Some(next) = next {
            let thread = &self[next];
            thread.restore_context(cpu);
            tracing::debug!(thread = %thread.name, "scheduled next thread");
        }
        self.current = next;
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
    pub context: Cpu,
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

        let mut context = Cpu::new(addr);
        context.set_gpr(REG_SP, stack_top);
        context.set_gpr(REG_RA, MODULE_RETURN_STUB);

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
        let sp = (self.context.gpr(REG_SP) - arg_size) & !(STACK_ALIGNMENT - 1);
        memory.write(sp, arguments);

        self.context.set_gpr(REG_A0, arg_size);
        self.context.set_gpr(REG_A1, sp);
        self.context.set_gpr(REG_SP, sp);
    }

    pub fn save_context(&mut self, cpu: &Cpu) {
        self.context = cpu.clone();
    }

    pub fn restore_context(&self, cpu: &mut Cpu) {
        cpu.clone_from(&self.context);
    }
}

pub struct Callback {
    pub owner: Handle,
    pub entry: u32,
    pub common: u32,
}
