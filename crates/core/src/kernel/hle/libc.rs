use std::time::SystemTime;

use crate::Memory;
use crate::kernel::Syscall;

impl<M: Memory> Syscall<'_, M> {
    pub fn get_time_of_day(&mut self) {
        // TODO: handle timezone?
        let since_epoch = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        self.mmio.write32(self.arg(0), since_epoch.as_secs() as u32);
        self.mmio
            .write32(self.arg(0) + 4, since_epoch.subsec_micros());
        self.set_result(0);
    }
}
