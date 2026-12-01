use crate::kernel::{GeCallback, Interrupt};
use crate::mmio::VRAM_ADDR;
use crate::{Address, Memory, Psp};

const SCE_KERNEL_ERROR_OUT_OF_MEMORY: u32 = 0x80000022;

pub fn get_edram_addr(_psp: &mut Psp) -> u32 {
    VRAM_ADDR
}

pub fn enqueue_display_list(
    psp: &mut Psp,
    list: Address,
    stall_address: Address,
    callback_id: i32,
) -> u32 {
    if psp.ge.queue_len() >= 64 {
        tracing::warn!("GE queue is full");
        return SCE_KERNEL_ERROR_OUT_OF_MEMORY;
    }

    let callback_id = (callback_id >= 0).then_some(callback_id as u32);
    let id = psp
        .ge
        .queue_display_list(&psp.mmio, list, stall_address, callback_id);
    raise_finish_interrupts(psp);
    id
}

pub fn set_callback(psp: &mut Psp, param: Address) -> u32 {
    let finish = psp.mmio.read32(param + 8);
    let finish_cookie = psp.mmio.read32(param + 12);

    debug_assert!(psp.kernel.ge_callbacks.len() < 16);
    psp.kernel.ge_callbacks.push(GeCallback {
        finish: finish.into(),
        finish_cookie,
    });
    psp.kernel.ge_callbacks.len() as u32 - 1
}

pub fn update_stall_address(psp: &mut Psp, handle: u32, stall_address: Address) -> u32 {
    psp.ge
        .update_stall_address(&psp.mmio, handle, stall_address);
    raise_finish_interrupts(psp);
    0
}

fn raise_finish_interrupts(psp: &mut Psp) {
    while let Some(finish) = psp.ge.next_finish() {
        let callback = &psp.kernel.ge_callbacks[finish.callback_id as usize];
        if callback.finish != Address::NULL {
            psp.kernel.interrupts.push_back(Interrupt {
                entry: callback.finish,
                arguments: [
                    finish.label as u16 as u32,
                    callback.finish_cookie,
                    finish.address.into(),
                ],
            });
        }
    }
}
