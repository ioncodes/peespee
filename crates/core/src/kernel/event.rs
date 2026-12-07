pub struct Event {
    name: String,
    pub pattern: u32,
}

impl Event {
    pub fn new(name: String, pattern: u32) -> Self {
        tracing::debug!(name, pattern, "Creating new event");
        Self { name, pattern }
    }

    pub fn poll(&mut self, pattern: u32, wait_mode: WaitMode) -> Option<u32> {
        tracing::trace!(
            name = self.name,
            current = self.pattern,
            pattern,
            "polling event"
        );
        let satisfied = if wait_mode.any() {
            self.pattern & pattern != 0
        } else {
            self.pattern & pattern == pattern
        };
        if !satisfied {
            return None;
        }

        let previous = self.pattern;
        if wait_mode.clear_all() {
            self.pattern = 0;
        } else if wait_mode.clear_pattern() {
            self.pattern &= !pattern;
        }
        Some(previous)
    }
}

#[chapa::bitfield(u32, order = lsb0)]
#[derive(PartialEq, Eq)]
pub struct WaitMode {
    #[bits(0)]
    pub any: bool,
    #[bits(4)]
    pub clear_all: bool,
    #[bits(5)]
    pub clear_pattern: bool,
}
