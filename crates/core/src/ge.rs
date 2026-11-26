mod cmd;

use std::collections::BTreeMap;

use crate::{
    Address, Memory,
    ge::cmd::{Command, Opcode},
};

struct DisplayList {
    current: Address,
    start_address: Address,
    stall_address: Address,
}

pub struct GraphicsEngine {
    display_lists: BTreeMap<u32, DisplayList>,
    next_id: u32,
}

impl GraphicsEngine {
    pub fn new() -> Self {
        Self {
            display_lists: BTreeMap::new(),
            next_id: 0,
        }
    }

    pub fn queue_display_list(
        &mut self,
        memory: &impl Memory,
        address: impl Into<Address>,
        stall_address: impl Into<Address>,
    ) -> u32 {
        let address = address.into();
        let stall_address = stall_address.into();

        let handle = self.next_id;
        self.next_id += 1;

        tracing::debug!("Queued display list: {}", address);
        debug_assert!(self.display_lists.len() < 64);

        self.display_lists.insert(
            handle,
            DisplayList {
                current: address,
                start_address: address,
                stall_address,
            },
        );
        self.execute_display_list(memory, handle); // TODO: schedule this?

        handle
    }

    pub fn update_stall_address(
        &mut self,
        memory: &impl Memory,
        handle: u32,
        stall_address: impl Into<Address>,
    ) {
        let Some(list) = self.display_lists.get_mut(&handle) else {
            tracing::warn!("Display list not found: {:08X}", handle);
            return;
        };

        list.stall_address = stall_address.into();
        self.execute_display_list(memory, handle);
    }

    fn execute_display_list(&mut self, memory: &impl Memory, handle: u32) {
        let Some(list) = self.display_lists.get_mut(&handle) else {
            tracing::warn!("Display list not found: {:08X}", handle);
            return;
        };

        while list.stall_address == Address::NULL || list.current != list.stall_address {
            let cmd = Command::from(memory.read32(list.current));
            tracing::debug!("Executing command: {:?}", cmd);

            if matches!(cmd.opcode(), Opcode::EndReading) {
                break;
            }

            list.current = list.current + 4;
        }
    }
}
