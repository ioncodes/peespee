use crate::kernel::Handle;
use crate::{Address, Memory, Psp};

const SCE_KERNEL_ERROR_NO_MEMORY: u32 = 0x80020190;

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

pub fn create_vpl(
    psp: &mut Psp,
    name: String,
    _partition: u32,
    _attr: u32,
    size: u32,
    _opt_param: Address,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    psp.kernel.memory.create_variable_pool(handle, &name, size);
    handle
}

pub fn allocate_vpl(
    psp: &mut Psp,
    pool: Handle,
    size: u32,
    pointer: Address,
    _timeout: Address,
) -> u32 {
    let Some(block) = psp.kernel.memory.alloc_variable(pool, size) else {
        let name = psp.kernel.memory.name_of(pool);
        unimplemented!("waiting for {size:08X} bytes in full variable pool {name}");
    };
    psp.mmio.write32(pointer, block.into());
    0
}

pub fn try_allocate_vpl(psp: &mut Psp, pool: Handle, size: u32, pointer: Address) -> u32 {
    let Some(block) = psp.kernel.memory.alloc_variable(pool, size) else {
        return SCE_KERNEL_ERROR_NO_MEMORY;
    };
    psp.mmio.write32(pointer, block.into());
    0
}

pub fn free_vpl(psp: &mut Psp, pool: Handle, block: Address) -> u32 {
    psp.kernel.memory.free_variable(pool, block);
    0
}

pub fn create_fpl(
    psp: &mut Psp,
    name: String,
    _partition: u32,
    _attr: u32,
    block_size: u32,
    block_count: u32,
    _opt_param: Address,
) -> Handle {
    let handle = psp.kernel.allocate_handle();
    psp.kernel
        .memory
        .create_fixed_pool(handle, &name, block_size, block_count);
    handle
}

pub fn allocate_fpl(psp: &mut Psp, pool: Handle, pointer: Address, _timeout: Address) -> u32 {
    let Some(block) = psp.kernel.memory.alloc_fixed(pool) else {
        let name = psp.kernel.memory.name_of(pool);
        unimplemented!("waiting for a block in full fixed pool {name}");
    };
    psp.mmio.write32(pointer, block.into());
    0
}

pub fn try_allocate_fpl(psp: &mut Psp, pool: Handle, pointer: Address) -> u32 {
    let Some(block) = psp.kernel.memory.alloc_fixed(pool) else {
        return SCE_KERNEL_ERROR_NO_MEMORY;
    };
    psp.mmio.write32(pointer, block.into());
    0
}

pub fn free_fpl(psp: &mut Psp, pool: Handle, block: Address) -> u32 {
    psp.kernel.memory.free_fixed(pool, block);
    0
}
