mod cmd;
pub mod render;
mod state;
mod vtx;

use std::collections::{BTreeMap, VecDeque};

use crate::ge::cmd::{Command, Opcode};
use crate::ge::render::Renderer;
use crate::ge::state::State;
use crate::{Address, Memory, Mmio};

struct DisplayList {
    address: Address,
    stall_address: Address,
    call_stack: Vec<Address>,
    callback_id: Option<u32>,
}

pub struct GraphicsEngine {
    display_lists: BTreeMap<u32, DisplayList>,
    finished: VecDeque<Finish>,
    state: State,
    next_id: u32,
}

impl GraphicsEngine {
    pub fn new() -> Self {
        Self {
            display_lists: BTreeMap::new(),
            finished: VecDeque::new(),
            state: State::new(),
            next_id: 0,
        }
    }

    pub fn queue_display_list(
        &mut self,
        memory: &impl Memory,
        address: impl Into<Address>,
        stall_address: impl Into<Address>,
        callback_id: Option<u32>,
    ) -> u32 {
        let address = address.into().physical();
        let stall_address = stall_address.into().physical();

        let handle = self.next_id;
        self.next_id += 1;

        tracing::trace!("Queued display list: {}", address);

        self.display_lists.insert(
            handle,
            DisplayList {
                address,
                call_stack: Vec::new(),
                stall_address,
                callback_id,
            },
        );
        self.execute_display_list(memory, handle); // TODO: schedule this?

        handle
    }

    pub(crate) fn flush(&mut self, memory: &Mmio, renderer: &mut impl Renderer) {
        if self.state.render_commands.is_empty() {
            return;
        }

        renderer.submit(memory, &self.state.render_commands);
        self.state.render_commands.clear();
    }

    pub(crate) fn next_finish(&mut self) -> Option<Finish> {
        self.finished.pop_front()
    }

    pub(crate) fn queue_len(&self) -> usize {
        self.display_lists.len()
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

        list.stall_address = stall_address.into().physical();
        self.execute_display_list(memory, handle);
    }

    fn execute_display_list(&mut self, memory: &impl Memory, handle: u32) {
        let Some(list) = self.display_lists.get_mut(&handle) else {
            tracing::warn!("Display list not found: {:08X}", handle);
            return;
        };

        while list.stall_address == Address::NULL || list.address != list.stall_address {
            let cmd = Command::from(memory.read32(list.address));
            tracing::trace!("Executing command: {:?}", cmd);

            if matches!(cmd.opcode(), Opcode::EndReading) {
                self.display_lists.remove(&handle);
                return;
            }

            let command_address = list.address;
            list.address += 4;

            match cmd.opcode() {
                Opcode::Jump => list.address = self.state.relative_address(cmd.addr()),
                Opcode::ConditionalJump => {
                    if !self.state.bounding_box_visible {
                        list.address = self.state.relative_address(cmd.addr());
                    }
                }
                Opcode::ListCall => {
                    list.call_stack.push(list.address);
                    list.address = self.state.relative_address(cmd.addr());
                }
                Opcode::ListReturn => {
                    if let Some(return_address) = list.call_stack.pop() {
                        list.address = return_address;
                    } else {
                        tracing::error!("Call stack underflow at {}", command_address);
                    }
                }
                Opcode::FinishDrawing => {
                    if let Some(callback_id) = list.callback_id {
                        self.finished.push_back(Finish {
                            callback_id,
                            label: cmd.label(),
                            address: list.address,
                        });
                    }
                }
                Opcode::SignalInterrupt | Opcode::SetOriginAddress => {
                    unimplemented!("{:?} at {}", cmd, command_address)
                }
                _ => self.state.process_command(memory, cmd),
            }
        }
    }
}

pub(crate) struct Finish {
    pub(crate) callback_id: u32,
    pub(crate) label: u32,
    pub(crate) address: Address,
}
