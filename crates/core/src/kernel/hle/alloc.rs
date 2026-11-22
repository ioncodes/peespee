use crate::{Memory, kernel::Syscall};

impl<M: Memory> Syscall<'_, M> {
    pub fn alloc_partition_memory(&mut self) {
        let handle = self.kernel.allocate_handle();
        self.kernel
            .memory
            .alloc(handle, self.arg(3) as usize, &self.arg_as_cstr(1));
        self.set_result(handle);
    }

    pub fn free_partition_memory(&mut self) {
        let handle = self.arg(0);
        self.kernel.memory.free(handle);
        self.set_result(0);
    }

    pub fn get_block_address(&mut self) {
        let addr = self.kernel.memory.address_of(self.arg(0));
        self.set_result(addr.into());
    }

    // TODO: user partition specifically, should return contig. memory?
    pub fn max_free_partition_memory(&mut self) {
        let size = self.kernel.memory.available();
        self.set_result(size as u32);
    }
}
