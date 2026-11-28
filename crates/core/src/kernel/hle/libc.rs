use std::time::SystemTime;

use crate::{Address, Memory, Psp};

pub fn get_time_of_day(psp: &mut Psp, time: Address) -> u32 {
    // TODO: handle timezone?
    let since_epoch = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    psp.mmio.write32(time, since_epoch.as_secs() as u32);
    psp.mmio.write32(time + 4, since_epoch.subsec_micros());
    0
}
