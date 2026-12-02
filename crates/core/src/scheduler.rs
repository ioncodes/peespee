use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::kernel::Handle;

pub(crate) struct Scheduler {
    pub(crate) cycles: u64,
    events: BinaryHeap<Reverse<(u64, Event)>>,
}

impl Scheduler {
    pub(crate) fn new() -> Self {
        Self {
            cycles: 0,
            events: BinaryHeap::new(),
        }
    }

    pub(crate) fn schedule(&mut self, cycle: u64, event: Event) {
        self.events.push(Reverse((cycle, event)));
    }

    pub(crate) fn next_cycle(&self) -> u64 {
        let Reverse((cycle, _)) = self.events.peek().unwrap();
        *cycle
    }

    pub(crate) fn pop_due(&mut self) -> Option<(u64, Event)> {
        if self.next_cycle() > self.cycles {
            return None;
        }

        let Reverse(event) = self.events.pop().unwrap();
        Some(event)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Event {
    Vblank,
    AudioBlock,
    WakeThread(Handle),
    AsyncIo(u32),
}
