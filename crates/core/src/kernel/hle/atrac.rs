use crate::{Address, Memory, Psp};

const SCE_ATRAC_ALLDATA_IS_ON_MEMORY: i32 = -1;

pub fn get_remain_frame(psp: &mut Psp, _id: u32, remain_frame: Address) -> u32 {
    psp.mmio
        .write32(remain_frame, SCE_ATRAC_ALLDATA_IS_ON_MEMORY as u32);
    0
}

pub fn decode_data(
    psp: &mut Psp,
    _id: u32,
    _output: Address,
    samples: Address,
    finished: Address,
    remain_frame: Address,
) -> u32 {
    tracing::error!("ATRAC decoding skipped");
    psp.mmio.write32(samples, 0);
    psp.mmio.write32(finished, 1);
    psp.mmio
        .write32(remain_frame, SCE_ATRAC_ALLDATA_IS_ON_MEMORY as u32);
    0
}
