use crate::format::Pgf;
use crate::kernel::Handle;
use crate::{Address, Memory, Psp};

pub fn new_library(psp: &mut Psp, _init_param: Address, error: Address) -> Handle {
    psp.mmio.write32(error, 0x0);
    psp.kernel.allocate_handle()
}

pub fn open_user_memory(
    psp: &mut Psp,
    _handle: Handle,
    font_data: Address,
    size: u32,
    error: Address,
) -> Handle {
    psp.mmio.write32(error, 0x0);

    let handle = psp.kernel.allocate_handle();
    let mut buffer = vec![0u8; size as usize];
    psp.mmio.read(font_data, &mut buffer);

    psp.kernel.fonts.insert(handle, Pgf::new(buffer, size));

    handle
}
