use crate::Address;
use crate::ge::cmd::{Command, Opcode};

pub(super) struct State {
    registers: [Command; 256],
}

impl State {
    pub(super) fn new() -> Self {
        Self {
            registers: [Command::from(0); 256],
        }
    }

    pub(super) fn process_command(&mut self, cmd: Command) {
        self.registers[cmd.opcode() as usize] = cmd;

        match cmd.opcode() {
            Opcode::DrawPrimitive => todo!("{:?}", cmd),
            _ => {}
        }
    }

    pub(super) fn relative_address(&self, address: u32) -> Address {
        let base = self.registers[Opcode::SetAddressBase as usize].base() as u32;
        let offset = self.registers[Opcode::SetOffsetAddress as usize].addr();
        Address(((base << 24) | address) + (offset << 8))
    }
}
