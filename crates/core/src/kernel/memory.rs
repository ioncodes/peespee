use std::collections::BTreeMap;

use crate::mmio::addr::Address;

const PARTITION_USER_START: Address = Address(0x0880_0000);
const PARTITION_USER_END: Address = Address(0x0A00_0000);
const USERSYSTEMLIB_SIZE: usize = 0x4000;
const BLOCK_ALIGNMENT: usize = 0x100;

pub(crate) struct MemoryManager {
    blocks: BTreeMap<u32, Address>,
    next_address: Address,
    remaining: usize,
}

impl MemoryManager {
    pub(crate) fn new() -> Self {
        let next_address = PARTITION_USER_START.wrapping_add(USERSYSTEMLIB_SIZE);
        Self {
            blocks: BTreeMap::new(),
            next_address,
            remaining: (PARTITION_USER_END.0 - next_address.0) as usize,
        }
    }

    pub(crate) fn alloc(&mut self, handle: u32, size: usize, name: &str) -> Address {
        let aligned_size = size.next_multiple_of(BLOCK_ALIGNMENT);
        assert!(
            aligned_size <= self.remaining,
            "out of user memory allocating {size:#X} bytes for {name:?} ({:#X} remaining)",
            self.remaining
        );

        let addr = self.next_address;
        tracing::info!(handle, %addr, size = format_args!("{size:08X}"), name, "allocating block");

        self.blocks.insert(handle, addr);
        self.next_address = addr.wrapping_add(aligned_size);
        self.remaining -= aligned_size;
        addr
    }

    pub(crate) fn alloc_at(
        &mut self,
        handle: u32,
        addr: Address,
        size: usize,
        name: &str,
    ) -> Address {
        let end = Address(
            addr.0
                .wrapping_add(size as u32)
                .next_multiple_of(BLOCK_ALIGNMENT as u32),
        );
        assert!(
            addr.0 >= self.next_address.0 && end.0 <= PARTITION_USER_END.0,
            "cannot allocate fixed block {name:?} at {addr}..{end} (available {}..{PARTITION_USER_END})",
            self.next_address
        );

        tracing::info!(handle, %addr, size = format_args!("{size:08X}"), name, "allocating block");

        self.blocks.insert(handle, addr);
        self.next_address = end;
        self.remaining = (PARTITION_USER_END.0 - end.0) as usize;
        addr
    }

    pub(crate) fn free(&mut self, handle: u32) {
        self.remaining += self.blocks[&handle].0.wrapping_sub(PARTITION_USER_START.0) as usize;
        self.blocks.remove(&handle);
    }

    pub(crate) fn address_of(&self, handle: u32) -> Address {
        self.blocks[&handle]
    }

    // TODO: this really should return contiguous size?
    pub(crate) fn available(&self) -> usize {
        self.remaining
    }
}
