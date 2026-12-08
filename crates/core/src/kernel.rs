mod event;
mod handle;
pub(crate) mod hle;
mod memory;
mod nids;
mod sema;
mod syscalls;
mod threads;
mod vfs;

use std::collections::{BTreeMap, VecDeque};
use crate::format::Pgf;
use std::path::Path;

use event::Event;
pub(crate) use handle::Handle;
use memory::MemoryManager;
use sema::Semaphore;
pub(crate) use syscalls::dispatch;
pub(crate) use threads::WaitType;
use threads::{Callback, ROOT_STACK, ROOT_THREAD, ThreadManager};
use vfs::Vfs;

use crate::cpu::{REG_A0, REG_GP, REG_RA};
use crate::format::{Iso, Prx};
use crate::kernel::hle::intr::InterruptSource;
use crate::{Address, Cpu, Memory};

const ROOT_STACK_SIZE: u32 = 0x4_0000;

pub(crate) const MODULE_RETURN_STUB: u32 = 0x0800_0000;
pub(crate) const MODULE_RETURN_SYSCALL: u32 = 0x6767;
pub(crate) const INTERRUPT_RETURN_STUB: u32 = MODULE_RETURN_STUB + 4;
pub(crate) const INTERRUPT_RETURN_SYSCALL: u32 = MODULE_RETURN_SYSCALL + 1;
const IMPORT_SYSCALL_BASE: u32 = INTERRUPT_RETURN_SYSCALL + 1;

pub(crate) const SYSCALL: u32 = 0x0000_000C;

pub(crate) struct Kernel {
    pub(crate) threads: ThreadManager,
    memory: MemoryManager,
    vfs: Vfs,

    callbacks: BTreeMap<Handle, Callback>,
    semaphores: BTreeMap<Handle, Semaphore>,
    events: BTreeMap<Handle, Event>,

    fonts: BTreeMap<Handle, Pgf>,

    interrupts: VecDeque<Interrupt>,
    sub_interrupts: BTreeMap<InterruptSource, SubInterrupt>,

    exit_callback: Option<Handle>,
    ge_callbacks: Vec<GeCallback>,
    interrupted: Option<Cpu>,
    imports: Vec<u32>,
    next_handle: u32,

    pub(crate) controller_sampled: bool,
}

impl Kernel {
    pub(crate) fn new() -> Self {
        let mut memory = MemoryManager::new();
        let root_stack_bottom = memory.alloc_high(ROOT_STACK, ROOT_STACK_SIZE, "kernel");

        Self {
            threads: ThreadManager::new(ROOT_STACK, root_stack_bottom.into()),
            memory,
            vfs: Vfs::new(),
            callbacks: BTreeMap::new(),
            semaphores: BTreeMap::new(),
            events: BTreeMap::new(),
            interrupts: VecDeque::new(),
            sub_interrupts: BTreeMap::new(),
            exit_callback: None,
            ge_callbacks: Vec::new(),
            fonts: BTreeMap::new(),
            interrupted: None,
            imports: Vec::new(),
            next_handle: ROOT_STACK.0 + 1,
            controller_sampled: false,
        }
    }

    pub(crate) fn load_module(&mut self, prx: &Prx, path: &str, memory: &mut impl Memory) {
        let handle = self.allocate_handle();
        let (start, size) = prx.memory_range();
        let base = if prx.relocatable {
            self.memory
                .alloc(handle, u32::from(start) + size, &prx.name)
        } else {
            self.memory.alloc_at(handle, start, size, &prx.name);
            Address::NULL
        };

        let pc = prx.load_into(memory, base);
        let gp = base + prx.gp;
        self.link_imports(prx, base, memory);

        let root_thread = &mut self.threads[ROOT_THREAD];
        root_thread.context.set_pc(pc.into());
        root_thread.context.set_gpr(REG_GP, gp.into());

        memory.fill(root_thread.stack_bottom, ROOT_STACK_SIZE as usize, 0xFF);
        root_thread.init_thread_local_area(memory);
        let argument = format!("{path}\0");
        root_thread.push_arguments(argument.as_bytes(), memory);
    }

    pub(crate) fn insert_game(&mut self, path: &Path, buffer: &[u8]) -> String {
        let path = std::path::absolute(path).unwrap();
        let game_folder = self.vfs.mount_game_folder(&path, buffer);
        format!(
            "{game_folder}/{}",
            path.file_name().unwrap().to_str().unwrap()
        )
    }

    pub(crate) fn insert_disc(&mut self, iso: Iso) -> String {
        self.vfs.mount_disc(iso);
        String::from("disc0:/PSP_GAME/SYSDIR/EBOOT.BIN")
    }

    pub(crate) fn wake_audio(&mut self, channel: usize) {
        self.threads.wake(WaitType::Audio(channel));
    }

    pub(crate) fn start_vblank(&mut self) {
        self.raise_interrupt(InterruptSource::VblankStart);
        self.threads.wake(WaitType::Vblank);
        self.controller_sampled = !self.threads.wake(WaitType::ControllerSample);
    }

    pub(crate) fn reschedule(&mut self, cpu: &mut Cpu) {
        // keep the interrupted thread's context while an interrupt is being handled
        if self.interrupted.is_none() {
            self.threads.reschedule(cpu);
        }
    }

    #[inline(always)]
    pub(crate) fn check_interrupt(&mut self, cpu: &mut Cpu) {
        if self.interrupted.is_some() {
            return;
        }

        let Some(interrupt) = self.interrupts.pop_front() else {
            return;
        };

        tracing::trace!(entry = %interrupt.entry, arguments = ?interrupt.arguments, "entering interrupt handler");
        self.interrupted = Some(cpu.clone());
        for (index, argument) in interrupt.arguments.into_iter().enumerate() {
            cpu.set_gpr(REG_A0 + index as u8, argument);
        }
        cpu.set_gpr(REG_RA, INTERRUPT_RETURN_STUB);
        cpu.set_pc(interrupt.entry.into());
    }

    pub(crate) fn register_interrupt_handler(
        &mut self,
        source: InterruptSource,
        handler: Address,
        arg: u32,
    ) {
        self.sub_interrupts.insert(
            source,
            SubInterrupt {
                handler,
                arg,
                enabled: false,
            },
        );
    }

    fn raise_interrupt(&mut self, source: InterruptSource) {
        if let Some(handler) = self.sub_interrupts.get(&source)
            && handler.enabled
        {
            self.interrupts.push_back(Interrupt {
                entry: handler.handler,
                arguments: [source.sub_code(), handler.arg, 0],
            });
        }
    }

    pub(crate) fn enable_interrupt(&mut self, source: InterruptSource) {
        if let Some(subintr) = self.sub_interrupts.get_mut(&source) {
            subintr.enabled = true;
        } else {
            tracing::error!(?source, "attempted to enable unknown interrupt source");
        }
    }

    fn allocate_handle(&mut self) -> Handle {
        let handle = Handle(self.next_handle);
        self.next_handle += 1;
        handle
    }
}

struct GeCallback {
    finish: Address,
    finish_cookie: u32,
}

struct Interrupt {
    entry: Address,
    arguments: [u32; 3],
}

struct SubInterrupt {
    handler: Address,
    arg: u32,
    enabled: bool,
}
