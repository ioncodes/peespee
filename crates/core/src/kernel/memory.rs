use std::collections::BTreeMap;
use std::ops::Range;

use super::Handle;
use crate::Address;

const PARTITION_USER_START: Address = Address(0x0880_0000);
const PARTITION_USER_END: Address = Address(0x0A00_0000);
const USERSYSTEMLIB_SIZE: u32 = 0x4000;
const BLOCK_ALIGNMENT: u32 = 0x100;

pub(crate) struct MemoryManager {
    user: Partition,
    handles: BTreeMap<Handle, Address>,
}

impl MemoryManager {
    pub(crate) fn new() -> Self {
        let mut user = Partition {
            start: PARTITION_USER_START,
            end: PARTITION_USER_END,
            blocks: BTreeMap::new(),
        };

        user.blocks.insert(
            PARTITION_USER_START,
            Block {
                size: USERSYSTEMLIB_SIZE,
                name: "usersystemlib".to_string(),
            },
        );

        Self {
            user,
            handles: BTreeMap::new(),
        }
    }

    pub(crate) fn alloc(&mut self, handle: Handle, size: u32, name: &str) -> Address {
        let addr = self
            .user
            .gaps_fitting(size)
            .next()
            .unwrap_or_else(|| panic!("out of user memory allocating {size:08X} bytes for {name}"))
            .start;

        self.alloc_at(handle, addr, size, name);
        addr
    }

    pub(crate) fn alloc_high(&mut self, handle: Handle, size: u32, name: &str) -> Address {
        let gap =
            self.user.gaps_fitting(size).last().unwrap_or_else(|| {
                panic!("out of user memory allocating {size:08X} bytes for {name}")
            });
        let addr = gap.end - size.next_multiple_of(BLOCK_ALIGNMENT);

        self.alloc_at(handle, addr, size, name);
        addr
    }

    pub(crate) fn alloc_at(&mut self, handle: Handle, addr: Address, size: u32, name: &str) {
        let start = addr.align_down(BLOCK_ALIGNMENT);
        let end = (addr + size).align_up(BLOCK_ALIGNMENT);
        assert!(
            self.user
                .gaps()
                .any(|gap| gap.start <= start && end <= gap.end),
            "cannot allocate block {name} at {start}..{end}, range is not free"
        );

        tracing::debug!(%handle, %addr, size = format_args!("{size:08X}"), name, "allocating block");

        self.handles.insert(handle, start);
        self.user.blocks.insert(
            start,
            Block {
                size: end - start,
                name: name.to_string(),
            },
        );
    }

    pub(crate) fn free(&mut self, handle: Handle) {
        let addr = self
            .handles
            .remove(&handle)
            .expect("unknown memory block handle");
        tracing::debug!(%handle, %addr, name = self.user.blocks[&addr].name, "freeing block");
        self.user.blocks.remove(&addr);
    }

    pub(crate) fn address_of(&self, handle: Handle) -> Address {
        self.handles[&handle]
    }

    pub(crate) fn largest_available_chunk(&self) -> u32 {
        self.user
            .gaps()
            .map(|gap| gap.end - gap.start)
            .max()
            .unwrap_or(0)
    }
}

struct Partition {
    start: Address,
    end: Address,
    blocks: BTreeMap<Address, Block>,
}

impl Partition {
    fn gaps(&self) -> impl Iterator<Item = Range<Address>> + '_ {
        let mut cursor = self.start;
        self.blocks
            .iter()
            .map(|(&addr, block)| (addr, addr + block.size))
            .chain([(self.end, self.end)])
            .filter_map(move |(start, end)| {
                let gap = cursor..start;
                cursor = end;
                (!gap.is_empty()).then_some(gap)
            })
    }

    fn gaps_fitting(&self, size: u32) -> impl Iterator<Item = Range<Address>> + '_ {
        let aligned_size = size.next_multiple_of(BLOCK_ALIGNMENT);
        self.gaps()
            .filter(move |gap| gap.end - gap.start >= aligned_size)
    }
}

struct Block {
    size: u32,
    name: String,
}
