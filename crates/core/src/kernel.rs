mod hle;
mod memory;
mod nids;
mod syscalls;
mod threads;
mod vfs;

use std::collections::BTreeMap;
use std::path::Path;

use crate::Memory;
use crate::cpu::REG_GP;
use crate::format::Prx;
use crate::mmio::addr::Address;

pub(crate) use syscalls::Syscall;

use memory::MemoryManager;
use threads::{Callback, ROOT_THREAD, ThreadManager};
use vfs::Vfs;

const ROOT_STACK_SIZE: u32 = 0x4_0000;

pub(crate) const MODULE_RETURN_STUB: u32 = 0x0800_0000;
pub(crate) const MODULE_RETURN_SYSCALL: u32 = 0x6767;
const IMPORT_SYSCALL_BASE: u32 = MODULE_RETURN_SYSCALL + 1;

pub(crate) const SYSCALL: u32 = 0x0000_000C;

pub(crate) struct Kernel {
    pub(crate) threads: ThreadManager,
    memory: MemoryManager,
    vfs: Vfs,

    callbacks: BTreeMap<u32, Callback>,
    exit_callback: Option<u32>,
    imports: Vec<u32>,
    next_handle: u32,
}

impl Kernel {
    pub(crate) fn new() -> Self {
        let mut memory = MemoryManager::new();
        let root_stack = ROOT_THREAD + 1;
        let root_stack_top =
            memory.alloc_high(root_stack, ROOT_STACK_SIZE, "kernel") + ROOT_STACK_SIZE;

        Self {
            threads: ThreadManager::new(root_stack, root_stack_top.into()),
            memory,
            vfs: Vfs::new(),
            callbacks: BTreeMap::new(),
            exit_callback: None,
            imports: Vec::new(),
            next_handle: root_stack + 1,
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
        root_thread.context.pc = pc.into();
        root_thread.context.registers[REG_GP as usize] = gp.into();

        let argument = format!("{path}\0");
        root_thread.push_arguments(argument.as_bytes(), memory);
    }

    pub(crate) fn insert_game(&mut self, path: &Path) -> String {
        let path = std::path::absolute(path).unwrap();
        let game_folder = self
            .vfs
            .mount_game_folder(path.parent().unwrap().to_path_buf());
        format!(
            "{game_folder}/{}",
            path.file_name().unwrap().to_str().unwrap()
        )
    }

    fn allocate_handle(&mut self) -> u32 {
        let handle = self.next_handle;
        self.next_handle += 1;
        handle
    }
}
