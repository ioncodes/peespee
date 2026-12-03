use std::collections::BTreeMap;
use std::ops::Range;

use super::Handle;
use crate::Address;

const PARTITION_USER_START: Address = Address(0x0880_0000);
const PARTITION_USER_END: Address = Address(0x0A00_0000);
const USERSYSTEMLIB_SIZE: u32 = 0x4000;
const BLOCK_ALIGNMENT: u32 = 0x100;
const VARIABLE_POOL_ALIGNMENT: u32 = 8;

pub(crate) struct MemoryManager {
    user: Partition,
    blocks: BTreeMap<Handle, Block>,
}

impl MemoryManager {
    pub(crate) fn new() -> Self {
        let mut user = Partition::new(PARTITION_USER_START, PARTITION_USER_END, BLOCK_ALIGNMENT);
        user.insert(PARTITION_USER_START, USERSYSTEMLIB_SIZE);

        Self {
            user,
            blocks: BTreeMap::new(),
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
        tracing::debug!(%handle, %addr, size = format_args!("{size:08X}"), name, "allocating block");

        let address = self.user.insert(addr, size);
        self.blocks.insert(
            handle,
            Block {
                address,
                name: name.to_string(),
                kind: BlockKind::Plain,
            },
        );
    }

    pub(crate) fn free(&mut self, handle: Handle) {
        let block = self
            .blocks
            .remove(&handle)
            .expect("unknown memory block handle");
        tracing::debug!(%handle, addr = %block.address, name = block.name, "freeing block");
        self.user.remove(block.address);
    }

    pub(crate) fn address_of(&self, handle: Handle) -> Address {
        self.blocks[&handle].address
    }

    pub(crate) fn largest_available_chunk(&self) -> u32 {
        self.user
            .gaps()
            .map(|gap| gap.end - gap.start)
            .max()
            .unwrap_or(0)
    }

    pub(crate) fn create_fixed_pool(
        &mut self,
        handle: Handle,
        name: &str,
        block_size: u32,
        block_count: u32,
    ) {
        self.alloc(handle, block_size * block_count, name);
        self.blocks.get_mut(&handle).unwrap().kind = BlockKind::Fixed {
            block_size,
            used: vec![false; block_count as usize],
        };
    }

    pub(crate) fn create_variable_pool(&mut self, handle: Handle, name: &str, size: u32) {
        let start = self.alloc(handle, size, name);
        self.blocks.get_mut(&handle).unwrap().kind =
            BlockKind::Variable(Partition::new(start, start + size, VARIABLE_POOL_ALIGNMENT));
    }

    pub(crate) fn alloc_fixed(&mut self, handle: Handle) -> Option<Address> {
        let block = self.blocks.get_mut(&handle).unwrap();
        let BlockKind::Fixed { block_size, used } = &mut block.kind else {
            panic!("block {} is not a fixed pool", block.name);
        };

        let index = used.iter().position(|used| !used)?;
        used[index] = true;
        Some(block.address + index as u32 * *block_size)
    }

    pub(crate) fn free_fixed(&mut self, handle: Handle, addr: Address) {
        let block = self.blocks.get_mut(&handle).unwrap();
        let BlockKind::Fixed { block_size, used } = &mut block.kind else {
            panic!("block {} is not a fixed pool", block.name);
        };

        used[((addr - block.address) / *block_size) as usize] = false;
    }

    pub(crate) fn alloc_variable(&mut self, handle: Handle, size: u32) -> Option<Address> {
        let block = self.blocks.get_mut(&handle).unwrap();
        let BlockKind::Variable(pool) = &mut block.kind else {
            panic!("block {} is not a variable pool", block.name);
        };

        let addr = pool.gaps_fitting(size).next()?.start;
        Some(pool.insert(addr, size))
    }

    pub(crate) fn free_variable(&mut self, handle: Handle, addr: Address) {
        let block = self.blocks.get_mut(&handle).unwrap();
        let BlockKind::Variable(pool) = &mut block.kind else {
            panic!("block {} is not a variable pool", block.name);
        };

        pool.remove(addr);
    }

    pub(crate) fn name_of(&self, handle: Handle) -> &str {
        &self.blocks[&handle].name
    }
}

struct Block {
    address: Address,
    name: String,
    kind: BlockKind,
}

enum BlockKind {
    Plain,
    Fixed { block_size: u32, used: Vec<bool> },
    Variable(Partition),
}

struct Partition {
    start: Address,
    end: Address,
    alignment: u32,
    blocks: BTreeMap<Address, u32>,
}

impl Partition {
    fn new(start: Address, end: Address, alignment: u32) -> Self {
        Self {
            start,
            end,
            alignment,
            blocks: BTreeMap::new(),
        }
    }

    fn gaps(&self) -> impl Iterator<Item = Range<Address>> + '_ {
        let mut cursor = self.start;
        self.blocks
            .iter()
            .map(|(&addr, &size)| (addr, addr + size))
            .chain([(self.end, self.end)])
            .filter_map(move |(start, end)| {
                let gap = cursor..start;
                cursor = end;
                (!gap.is_empty()).then_some(gap)
            })
    }

    fn gaps_fitting(&self, size: u32) -> impl Iterator<Item = Range<Address>> + '_ {
        let aligned_size = size.next_multiple_of(self.alignment);
        self.gaps()
            .filter(move |gap| gap.end - gap.start >= aligned_size)
    }

    fn insert(&mut self, addr: Address, size: u32) -> Address {
        let start = addr.align_down(self.alignment);
        let end = (addr + size).align_up(self.alignment);
        assert!(
            self.gaps().any(|gap| gap.start <= start && end <= gap.end),
            "cannot allocate {start}..{end}, range is not free"
        );

        self.blocks.insert(start, end - start);
        start
    }

    fn remove(&mut self, addr: Address) {
        self.blocks.remove(&addr).expect("unknown memory block");
    }
}
