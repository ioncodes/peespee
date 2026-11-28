use crate::kernel::Handle;
use crate::{Address, Psp};

pub fn alloc_partition_memory(
    psp: &mut Psp,
    _partition: u32,
    name: String,
    _kind: u32,
    size: u32,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    psp.kernel.memory.alloc(handle, size, &name);
    handle
}

pub fn free_partition_memory(psp: &mut Psp, block: Handle) -> u32 {
    psp.kernel.memory.free(block);
    0
}

pub fn get_block_address(psp: &mut Psp, block: Handle) -> Address {
    psp.kernel.memory.address_of(block)
}

pub fn max_free_partition_memory(psp: &mut Psp) -> u32 {
    psp.kernel.memory.largest_available_chunk()
}
