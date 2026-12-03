pub mod decoder;
mod fpu;
mod interpreter;
mod vfpu;

use std::fmt;
use std::time::Duration;

use crate::cpu::interpreter::Interpreter;

pub const CLOCK_FREQUENCY: u64 = 333_000_000;

pub const REG_V0: u8 = 2;
pub const REG_V1: u8 = 3;
pub const REG_A0: u8 = 4;
pub const REG_A1: u8 = 5;
pub const REG_K0: u8 = 26;
pub const REG_GP: u8 = 28;
pub const REG_SP: u8 = 29;
pub const REG_RA: u8 = 31;

const GPR_NAMES: [&str; 32] = [
    "zero", "at", "v0", "v1", "a0", "a1", "a2", "a3", "t0", "t1", "t2", "t3", "t4", "t5", "t6",
    "t7", "s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "t8", "t9", "k0", "k1", "gp", "sp", "fp",
    "ra",
];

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
    current_pc: u32,
    ll_bit: bool, // for LL and SC
    interrupt_enable: bool,

    fpu: fpu::Fpu,
    vfpu: vfpu::Vfpu,

    pub(crate) next_pc: u32,
}

impl Cpu {
    pub fn new(pc: u32) -> Self {
        Self {
            gprs: [0; 32],
            pc,
            current_pc: pc,
            hi: 0,
            lo: 0,
            ll_bit: false,
            interrupt_enable: false,
            fpu: fpu::Fpu::new(),
            vfpu: vfpu::Vfpu::new(),
            next_pc: pc.wrapping_add(4),
        }
    }

    #[inline(always)]
    pub fn step(&mut self, memory: &mut impl crate::Memory) -> Outcome {
        let instr_pc = self.pc;
        self.current_pc = instr_pc;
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

impl fmt::Display for Cpu {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(
            f,
            "pc={:08x} next_pc={:08x} hi={:08x} lo={:08x}",
            self.current_pc, self.pc, self.hi, self.lo
        )?;
        for (index, (name, value)) in GPR_NAMES.iter().zip(self.gprs).enumerate() {
            let separator = if index % 4 == 3 { "\n" } else { "  " };
            write!(f, "{name:>4}={value:08x}{separator}")?;
        }
        Ok(())
    }
}

pub const fn cycles(duration: Duration) -> u64 {
    (CLOCK_FREQUENCY as u128 * duration.as_nanos() / 1_000_000_000) as u64
}
