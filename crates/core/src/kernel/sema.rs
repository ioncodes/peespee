pub struct Semaphore {
    name: String,
    pub count: u32,
    max_count: u32,
}

impl Semaphore {
    pub fn new(name: String, count: u32, max_count: u32) -> Self {
        tracing::debug!(name, count, max_count, "creating semaphore");
        Self {
            name,
            count,
            max_count,
        }
    }

    pub fn release(&mut self, count: u32) -> bool {
        tracing::trace!(
            name = self.name,
            count = self.count,
            max_count = self.max_count,
            "releasing semaphore"
        );
        if self.count + count > self.max_count {
            return false;
        }

        self.count += count;
        true
    }

    pub fn acquire(&mut self, count: u32) -> bool {
        tracing::trace!(
            name = self.name,
            count = self.count,
            max_count = self.max_count,
            "acquiring semaphore"
        );
        if self.count < count {
            return false;
        }

        self.count -= count;
        true
    }
}
