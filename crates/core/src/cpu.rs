pub mod decoder;
mod fpu;
mod interpreter;

use crate::cpu::interpreter::Interpreter;

pub const REG_V0: u8 = 2;
pub const REG_V1: u8 = 3;
pub const REG_A0: u8 = 4;
pub const REG_A1: u8 = 5;
pub const REG_K0: u8 = 26;
pub const REG_GP: u8 = 28;
pub const REG_SP: u8 = 29;
pub const REG_RA: u8 = 31;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Outcome {
    Continue,
    Syscall(u32),
}

#[derive(Clone)]
pub struct Cpu {
    gprs: [u32; 32],
    hi: u32,
    lo: u32,
    pc: u32,
    ll_bit: bool, // for LL and SC
    interrupt_enable: bool,

    fpu: fpu::Fpu,

    pub(crate) next_pc: u32,
}

impl Cpu {
    pub fn new(pc: u32) -> Self {
        Self {
            gprs: [0; 32],
            pc,
            hi: 0,
            lo: 0,
            ll_bit: false,
            interrupt_enable: false,
            fpu: fpu::Fpu::new(),
            next_pc: pc.wrapping_add(4),
        }
    }

    #[inline(always)]
    pub fn step(&mut self, memory: &mut impl crate::Memory) -> Outcome {
        let instr_pc = self.pc;
        let instr = memory.read32(instr_pc);
        //println!("[{:08x}] {}", self.pc, Instruction(instr));

        self.pc = self.next_pc;
        self.next_pc = self.next_pc.wrapping_add(4);

        let mut interpreter = Interpreter {
            cpu: self,
            mmio: memory,
            instr_pc,
            outcome: Outcome::Continue,
        };
        decoder::run_ops(&mut interpreter, instr);
        interpreter.outcome
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn set_pc(&mut self, pc: u32) {
        self.pc = pc;
        self.next_pc = pc.wrapping_add(4);
    }

    pub fn gpr(&self, index: u8) -> u32 {
        self.gprs[index as usize]
    }

    pub fn set_gpr(&mut self, index: u8, value: u32) {
        if index != 0 {
            self.gprs[index as usize] = value;
        }
    }

    pub fn fpr(&self, index: u8) -> u32 {
        self.fpu.fprs[index as usize]
    }

    pub fn set_fpr(&mut self, index: u8, value: u32) {
        self.fpu.fprs[index as usize] = value;
    }
}
