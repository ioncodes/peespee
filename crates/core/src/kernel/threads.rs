use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

use super::{Handle, MODULE_RETURN_STUB};
use crate::cpu::{REG_A0, REG_A1, REG_GP, REG_K0, REG_RA, REG_SP};
use crate::kernel::ROOT_STACK_SIZE;
use crate::kernel::event::WaitMode;
use crate::{Address, Cpu, Memory};

pub(super) const ROOT_THREAD: Handle = Handle(0);
pub(super) const ROOT_STACK: Handle = Handle(1);
const STACK_ALIGNMENT: u32 = 16;
const THREAD_LOCAL_AREA_SIZE: u32 = 256;
const THREAD_LOCAL_AREA_THREAD_ID: u32 = 0xC0;
const THREAD_LOCAL_AREA_STACK_BOTTOM: u32 = 0xC8;

pub(crate) struct ThreadManager {
    threads: BTreeMap<Handle, Thread>,
    pub(super) current: Option<Handle>,
}

impl ThreadManager {
    pub(crate) fn new(root_stack: Handle, root_stack_bottom: u32) -> Self {
        let mut root_thread = Thread::new(
            ROOT_THREAD,
            "kernel".to_string(),
            0,
            0,
            root_stack,
            root_stack_bottom,
            ROOT_STACK_SIZE,
            false,
        );
        root_thread.state = ThreadState::Ready;

        Self {
            threads: BTreeMap::from([(ROOT_THREAD, root_thread)]),
            current: None,
        }
    }

    pub(crate) fn create_thread(&mut self, mut thread: Thread, gp: u32) {
        thread.context.set_gpr(REG_GP, gp);
        self.threads.insert(thread.handle, thread);
    }

    pub(crate) fn exit_current(&mut self, status: i32) {
        let current = self.current.unwrap();
        let thread = &mut self[current];
        thread.state = ThreadState::Dormant;
        thread.exit_status = status;
    }

    pub(crate) fn delete(&mut self, handle: Handle) -> Thread {
        self.threads.remove(&handle).unwrap()
    }

    pub(crate) fn wait_current(&mut self, wait_type: WaitType) {
        let current = self.current.unwrap();
        self[current].state = ThreadState::Waiting(wait_type);
    }

    pub(crate) fn wake(&mut self, wait_type: WaitType) -> bool {
        let mut woken = false;
        for thread in self.threads.values_mut() {
            if thread.state == ThreadState::Waiting(wait_type) {
                thread.state = ThreadState::Ready;
                woken = true;
            }
        }
        woken
    }

    pub(crate) fn wake_one(&mut self, wait_type: WaitType) -> bool {
        let Some(thread) = self
            .threads
            .values_mut()
            .find(|thread| thread.state == ThreadState::Waiting(wait_type))
        else {
            return false;
        };
        thread.state = ThreadState::Ready;
        true
    }

    pub(crate) fn wake_thread(&mut self, handle: Handle, wait_type: WaitType) {
        if let Some(thread) = self.threads.get_mut(&handle)
            && thread.state == ThreadState::Waiting(wait_type)
        {
            thread.state = ThreadState::Ready;
        }
    }

    pub(crate) fn wake_where(&mut self, mut condition: impl FnMut(WaitType) -> bool) {
        for thread in self.threads.values_mut() {
            if let ThreadState::Waiting(wait_type) = thread.state
                && condition(wait_type)
            {
                thread.state = ThreadState::Ready;
            }
        }
    }

    pub(crate) fn lookup_thread(&self, handle: Handle) -> Option<&Thread> {
        self.threads.get(&handle)
    }

    pub(crate) fn lookup_thread_mut(&mut self, handle: Handle) -> Option<&mut Thread> {
        self.threads.get_mut(&handle)
    }

    pub(crate) fn reschedule(&mut self, cpu: &mut Cpu) {
        let best = self
            .threads
            .values()
            .filter(|thread| thread.state == ThreadState::Ready)
            .min_by_key(|thread| thread.priority);
        let current = self
            .current
            .and_then(|handle| self.threads.get(&handle))
            .filter(|thread| thread.state == ThreadState::Ready);

        // the running thread keeps the cpu unless a ready thread has a strictly higher priority
        let next = match (current, best) {
            (Some(current), Some(best)) if current.priority <= best.priority => Some(current),
            _ => best,
        }
        .map(|thread| thread.handle);
        if next == self.current {
            return;
        }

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

    pub(crate) fn current(&self) -> Option<&Thread> {
        self.current.map(|handle| &self[handle])
    }

    pub(crate) fn current_mut(&mut self) -> Option<&mut Thread> {
        self.current.map(move |handle| &mut self[handle])
    }

    pub(crate) fn has_active_threads(&self) -> bool {
        self.threads
            .values()
            .any(|thread| thread.state == ThreadState::Ready)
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
    pub state: ThreadState,
    pub stack: Handle,
    pub stack_bottom: u32,
    pub stack_size: u32,
    pub exit_status: i32,
    pub clear_stack: bool, // relevant when deleting!!
    pub wakeup_count: u32,
}

impl Thread {
    pub fn new(
        handle: Handle,
        name: String,
        addr: u32,
        priority: u8,
        stack: Handle,
        stack_bottom: u32,
        stack_size: u32,
        clear_stack: bool,
    ) -> Self {
        tracing::info!(name = %name, addr = format_args!("{:08x}", addr), priority, "thread created");

        let thread_local_area = stack_bottom + stack_size - THREAD_LOCAL_AREA_SIZE;
        let mut context = Cpu::new(addr);
        context.set_gpr(REG_K0, thread_local_area);
        context.set_gpr(REG_SP, thread_local_area);
        context.set_gpr(REG_RA, MODULE_RETURN_STUB);

        Self {
            handle,
            name,
            priority,
            context,
            state: ThreadState::Dormant,
            stack,
            stack_bottom,
            stack_size,
            exit_status: 0,
            clear_stack,
            wakeup_count: 0,
        }
    }

    pub fn init_thread_local_area(&self, memory: &mut impl Memory) {
        let addr = self.context.gpr(REG_K0);
        memory.fill(addr, THREAD_LOCAL_AREA_SIZE as usize, 0);
        memory.write32(addr + THREAD_LOCAL_AREA_THREAD_ID, self.handle.into());
        memory.write32(addr + THREAD_LOCAL_AREA_STACK_BOTTOM, self.stack_bottom);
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    Dormant,
    Ready,
    Waiting(WaitType),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WaitType {
    SleepCallback,
    Sleep,
    Vblank,
    ControllerSample,
    Audio(usize),
    Delay(u64),
    AsyncIo(u32),
    Semaphore(Handle),
    Event {
        handle: Handle,
        pattern: u32,
        wait_mode: WaitMode,
        result: Address,
    },
}
