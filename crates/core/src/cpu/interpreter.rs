use super::decoder::{
    ArithKind, BitfieldKind, BranchKind, DebugKind, FpuKind, Instruction, LoadStoreKind, LogicKind,
    MuldivKind, Ops, ShiftKind, SystemKind, VfpuAluKind, VfpuMiscKind,
};
use crate::cpu::REG_RA;
use crate::cpu::fpu::Fpu;

pub(super) struct Interpreter<'a, M: crate::Memory> {
    pub(super) cpu: &'a mut super::Cpu,
    pub(super) mmio: &'a mut M,
    pub(super) instr_pc: u32,
    pub(super) outcome: super::Outcome,
}

impl<M: crate::Memory> Interpreter<'_, M> {
    fn overflow_exception(&mut self, instr: Instruction) {
        self.cpu.ll_bit = false;
        tracing::warn!(
            "integer overflow exception shit for {instr} at {:08x}",
            self.instr_pc
        );
    }

    fn jump(&mut self, target: u32) {
        self.cpu.next_pc = target;
    }

    // a branch likely that is not taken nullifies its delay slot
    fn skip_delay_slot(&mut self) {
        self.cpu.pc = self.cpu.next_pc;
        self.cpu.next_pc = self.cpu.next_pc.wrapping_add(4);
    }
}

impl<M: crate::Memory> Ops for Interpreter<'_, M> {
    fn shift(&mut self, op: ShiftKind, instr: Instruction) {
        let rt = self.cpu.gpr(instr.rt());
        let rs = self.cpu.gpr(instr.rs());

        match op {
            ShiftKind::Sll => self.cpu.set_gpr(instr.rd(), rt << instr.sa()),
            ShiftKind::Srl => self.cpu.set_gpr(instr.rd(), rt >> instr.sa()),
            ShiftKind::Sllv => self.cpu.set_gpr(instr.rd(), rt << (rs & 0x1F)),
            ShiftKind::Srlv => self.cpu.set_gpr(instr.rd(), rt >> (rs & 0x1F)),
            ShiftKind::Rotr => self
                .cpu
                .set_gpr(instr.rd(), rt.rotate_right(instr.sa() as u32)),
            ShiftKind::Sra => self
                .cpu
                .set_gpr(instr.rd(), ((rt as i32) >> instr.sa()) as u32),
            ShiftKind::Rotrv => self.cpu.set_gpr(instr.rd(), rt.rotate_right(rs & 0x1F)),
            ShiftKind::Srav => self
                .cpu
                .set_gpr(instr.rd(), ((rt as i32) >> (rs & 0x1F)) as u32),
        }
    }

    fn arith(&mut self, op: ArithKind, instr: Instruction) {
        let rs = self.cpu.gpr(instr.rs());
        let rt = self.cpu.gpr(instr.rt());

        match op {
            ArithKind::Add => {
                let (value, overflow) = (rs as i32).overflowing_add(rt as i32);
                if overflow {
                    self.overflow_exception(instr);
                }
                self.cpu.set_gpr(instr.rd(), value as u32)
            }
            ArithKind::Addi => {
                let (value, overflow) = (rs as i32).overflowing_add(instr.imm16());
                if overflow {
                    self.overflow_exception(instr);
                }
                self.cpu.set_gpr(instr.rt(), value as u32)
            }
            ArithKind::Addu => self.cpu.set_gpr(instr.rd(), rs.wrapping_add(rt)),
            ArithKind::Addiu => self
                .cpu
                .set_gpr(instr.rt(), rs.wrapping_add(instr.imm16() as u32)),
            ArithKind::Sub => {
                let (value, overflow) = (rs as i32).overflowing_sub(rt as i32);
                if overflow {
                    self.overflow_exception(instr);
                }
                self.cpu.set_gpr(instr.rd(), value as u32)
            }
            ArithKind::Subu => self.cpu.set_gpr(instr.rd(), rs.wrapping_sub(rt)),
            ArithKind::Slt => self
                .cpu
                .set_gpr(instr.rd(), u32::from((rs as i32) < (rt as i32))),
            ArithKind::Slti => self
                .cpu
                .set_gpr(instr.rt(), u32::from((rs as i32) < instr.imm16())),
            ArithKind::Sltu => self.cpu.set_gpr(instr.rd(), u32::from(rs < rt)),
            ArithKind::Sltiu => self
                .cpu
                .set_gpr(instr.rt(), u32::from(rs < instr.imm16() as u32)),
            ArithKind::Max => self
                .cpu
                .set_gpr(instr.rd(), (rs as i32).max(rt as i32) as u32),
            ArithKind::Min => self
                .cpu
                .set_gpr(instr.rd(), (rs as i32).min(rt as i32) as u32),
            ArithKind::Movz if rt == 0 => self.cpu.set_gpr(instr.rd(), rs),
            ArithKind::Movn if rt != 0 => self.cpu.set_gpr(instr.rd(), rs),
            ArithKind::Movz | ArithKind::Movn => {}
            ArithKind::Clz => self.cpu.set_gpr(instr.rd(), rs.leading_zeros()),
            ArithKind::Clo => self.cpu.set_gpr(instr.rd(), rs.leading_ones()),
        }
    }

    fn logic(&mut self, op: LogicKind, instr: Instruction) {
        let rs = self.cpu.gpr(instr.rs());
        let rt = self.cpu.gpr(instr.rt());
        let uimm = instr.uimm() as u32;

        match op {
            LogicKind::Lui => self.cpu.set_gpr(instr.rt(), instr.upper()),
            LogicKind::And => self.cpu.set_gpr(instr.rd(), rs & rt),
            LogicKind::Or => self.cpu.set_gpr(instr.rd(), rs | rt),
            LogicKind::Xor => self.cpu.set_gpr(instr.rd(), rs ^ rt),
            LogicKind::Nor => self.cpu.set_gpr(instr.rd(), !(rs | rt)),
            LogicKind::Andi => self.cpu.set_gpr(instr.rt(), rs & uimm),
            LogicKind::Ori => self.cpu.set_gpr(instr.rt(), rs | uimm),
            LogicKind::Xori => self.cpu.set_gpr(instr.rt(), rs ^ uimm),
        }
    }

    fn muldiv(&mut self, op: MuldivKind, instr: Instruction) {
        let rs = self.cpu.gpr(instr.rs());
        let rt = self.cpu.gpr(instr.rt());

        match op {
            MuldivKind::Mult => {
                let result = (rs as i32 as i64 * rt as i32 as i64) as u64;
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Multu => {
                let result = rs as u64 * rt as u64;
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Div => {
                if rt != 0 {
                    self.cpu.lo = (rs as i32).wrapping_div(rt as i32) as u32;
                    self.cpu.hi = (rs as i32).wrapping_rem(rt as i32) as u32;
                }
            }
            MuldivKind::Divu => {
                if rt != 0 {
                    self.cpu.lo = rs / rt;
                    self.cpu.hi = rs % rt;
                }
            }
            MuldivKind::Madd => {
                let result = (self.cpu.hi as u64) << 32 | self.cpu.lo as u64;
                let addend = (rs as i32 as i64 * rt as i32 as i64) as u64;
                let result = result.wrapping_add(addend);
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Maddu => {
                let result = (self.cpu.hi as u64) << 32 | self.cpu.lo as u64;
                let addend = rs as u64 * rt as u64;
                let result = result.wrapping_add(addend);
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Msub => {
                let result = (self.cpu.hi as u64) << 32 | self.cpu.lo as u64;
                let subtrahend = (rs as i32 as i64 * rt as i32 as i64) as u64;
                let result = result.wrapping_sub(subtrahend);
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Msubu => {
                let result = (self.cpu.hi as u64) << 32 | self.cpu.lo as u64;
                let subtrahend = rs as u64 * rt as u64;
                let result = result.wrapping_sub(subtrahend);
                self.cpu.hi = (result >> 32) as u32;
                self.cpu.lo = result as u32;
            }
            MuldivKind::Mfhi => self.cpu.set_gpr(instr.rd(), self.cpu.hi),
            MuldivKind::Mthi => self.cpu.hi = self.cpu.gpr(instr.rs()),
            MuldivKind::Mflo => self.cpu.set_gpr(instr.rd(), self.cpu.lo),
            MuldivKind::Mtlo => self.cpu.lo = self.cpu.gpr(instr.rs()),
        }
    }

    fn branch(&mut self, op: BranchKind, instr: Instruction) {
        let rs = self.cpu.gpr(instr.rs());
        let rt = self.cpu.gpr(instr.rt());

        if matches!(
            op,
            BranchKind::Bltzal | BranchKind::Bgezal | BranchKind::Bltzall | BranchKind::Bgezall
        ) {
            self.cpu.set_gpr(REG_RA, self.cpu.pc.wrapping_add(4));
        }

        match op {
            BranchKind::Jr => self.jump(self.cpu.gpr(instr.rs())),
            BranchKind::Jalr => {
                let target = self.cpu.gpr(instr.rs());
                self.cpu.set_gpr(instr.rd(), self.cpu.pc.wrapping_add(4));
                self.jump(target);
            }
            BranchKind::J => self.jump((self.cpu.pc & 0xF0000000) | instr.target()),
            BranchKind::Jal => {
                self.cpu.set_gpr(REG_RA, self.cpu.pc.wrapping_add(4));
                self.jump((self.cpu.pc & 0xF0000000) | instr.target());
            }
            BranchKind::Beq | BranchKind::Beql if rs == rt => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bne | BranchKind::Bnel if rs != rt => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Blez | BranchKind::Blezl if (rs as i32) <= 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bgtz | BranchKind::Bgtzl if (rs as i32) > 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bltz | BranchKind::Bltzl if (rs as i32) < 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bgez | BranchKind::Bgezl if (rs as i32) >= 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bltzal | BranchKind::Bltzall if (rs as i32) < 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Bgezal | BranchKind::Bgezall if (rs as i32) >= 0 => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            BranchKind::Beql
            | BranchKind::Bnel
            | BranchKind::Blezl
            | BranchKind::Bgtzl
            | BranchKind::Bltzl
            | BranchKind::Bgezl
            | BranchKind::Bltzall
            | BranchKind::Bgezall => self.skip_delay_slot(),
            _ => {}
        }
    }

    fn system(&mut self, op: SystemKind, instr: Instruction) {
        match op {
            SystemKind::Syscall => self.outcome = super::Outcome::Syscall(instr.code()),
            SystemKind::Mtic => self.cpu.interrupt_enable = self.cpu.gpr(instr.rt()) & 1 != 0,
            SystemKind::Mfic => self
                .cpu
                .set_gpr(instr.rt(), self.cpu.interrupt_enable as u32),
            _ => todo!("{op:?} ({:08x})", instr.0),
        }
    }

    fn load_store(&mut self, op: LoadStoreKind, instr: Instruction) {
        let va = self.cpu.gpr(instr.rs()).wrapping_add_signed(instr.disp());
        let rt = self.cpu.gpr(instr.rt());

        match op {
            LoadStoreKind::Sb => self.mmio.write8(va, self.cpu.gpr(instr.rt()) as u8),
            LoadStoreKind::Sh => self.mmio.write16(va, self.cpu.gpr(instr.rt()) as u16),
            LoadStoreKind::Sw => self.mmio.write32(va, self.cpu.gpr(instr.rt())),
            LoadStoreKind::Lb => self
                .cpu
                .set_gpr(instr.rt(), self.mmio.read8(va) as i8 as i32 as u32),
            LoadStoreKind::Lh => self
                .cpu
                .set_gpr(instr.rt(), self.mmio.read16(va) as i16 as i32 as u32),
            LoadStoreKind::Lw => self.cpu.set_gpr(instr.rt(), self.mmio.read32(va) as u32),
            LoadStoreKind::Lwl => {
                let count = (va & 3) as usize + 1;
                let mut bytes = rt.to_le_bytes();
                self.mmio.read(va & !3, &mut bytes[4 - count..]);
                self.cpu.set_gpr(instr.rt(), u32::from_le_bytes(bytes));
            }
            LoadStoreKind::Lbu => self.cpu.set_gpr(instr.rt(), u32::from(self.mmio.read8(va))),
            LoadStoreKind::Lhu => self
                .cpu
                .set_gpr(instr.rt(), u32::from(self.mmio.read16(va))),
            LoadStoreKind::Lwr => {
                let count = 4 - (va & 3) as usize;
                let mut bytes = rt.to_le_bytes();
                self.mmio.read(va, &mut bytes[..count]);
                self.cpu.set_gpr(instr.rt(), u32::from_le_bytes(bytes));
            }
            LoadStoreKind::Swl => {
                let count = (va & 3) as usize + 1;
                self.mmio.write(va & !3, &rt.to_le_bytes()[4 - count..]);
            }
            LoadStoreKind::Swr => {
                let count = 4 - (va & 3) as usize;
                self.mmio.write(va, &rt.to_le_bytes()[..count]);
            }
            LoadStoreKind::Ll => {
                let value = self.mmio.read32(va);
                self.cpu.set_gpr(instr.rt(), value);
                self.cpu.ll_bit = true;
            }
            LoadStoreKind::Sc => {
                if self.cpu.ll_bit {
                    self.mmio.write32(va, rt);
                }
                self.cpu.set_gpr(instr.rt(), self.cpu.ll_bit as u32);
            }
        }
    }

    fn bitfield(&mut self, op: BitfieldKind, instr: Instruction) {
        match op {
            BitfieldKind::Ext => {
                let value = self.cpu.gpr(instr.rs());
                self.cpu
                    .set_gpr(instr.rt(), (value >> instr.pos()) & instr.ext_mask())
            }
            BitfieldKind::Ins => {
                let value = self.cpu.gpr(instr.rs());
                let target = self.cpu.gpr(instr.rt());
                let mask = instr.ins_mask();
                self.cpu.set_gpr(
                    instr.rt(),
                    (target & !mask) | ((value << instr.pos()) & mask),
                )
            }
            BitfieldKind::Seb => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_gpr(instr.rd(), value as i8 as i32 as u32)
            }
            BitfieldKind::Seh => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_gpr(instr.rd(), value as i16 as i32 as u32)
            }
            BitfieldKind::Wsbh => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_gpr(
                    instr.rd(),
                    ((value & 0x00FF_00FF) << 8) | ((value >> 8) & 0x00FF_00FF),
                )
            }
            BitfieldKind::Wsbw => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_gpr(instr.rd(), value.swap_bytes())
            }
            BitfieldKind::Bitrev => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_gpr(instr.rd(), value.reverse_bits())
            }
        }
    }

    fn fpu(&mut self, op: FpuKind, instr: Instruction) {
        match op {
            FpuKind::Swc1 => {
                let addr = self.cpu.gpr(instr.rs()).wrapping_add_signed(instr.disp());
                self.mmio.write32(addr, self.cpu.fpr(instr.ft()));
            }
            FpuKind::Lwc1 => {
                let addr = self.cpu.gpr(instr.rs()).wrapping_add_signed(instr.disp());
                self.cpu.set_fpr(instr.ft(), self.mmio.read32(addr));
            }
            FpuKind::Mfc1 => {
                let value = self.cpu.fpr(instr.fs());
                self.cpu.set_gpr(instr.rt(), value);
            }
            FpuKind::Mtc1 => {
                let value = self.cpu.gpr(instr.rt());
                self.cpu.set_fpr(instr.fs(), value);
            }
            FpuKind::MovS => {
                let value = self.cpu.fpr(instr.fs());
                self.cpu.set_fpr(instr.fd(), value);
            }
            FpuKind::SubS => {
                let fs = f32::from_bits(self.cpu.fpr(instr.fs()));
                let ft = f32::from_bits(self.cpu.fpr(instr.ft()));
                self.cpu.set_fpr(instr.fd(), (fs - ft).to_bits());
            }
            FpuKind::AddS => {
                let fs = f32::from_bits(self.cpu.fpr(instr.fs()));
                let ft = f32::from_bits(self.cpu.fpr(instr.ft()));
                self.cpu.set_fpr(instr.fd(), (fs + ft).to_bits());
            }
            FpuKind::MulS => {
                let fs = f32::from_bits(self.cpu.fpr(instr.fs()));
                let ft = f32::from_bits(self.cpu.fpr(instr.ft()));
                self.cpu.set_fpr(instr.fd(), (fs * ft).to_bits());
            }
            FpuKind::DivS => {
                let fs = f32::from_bits(self.cpu.fpr(instr.fs()));
                let ft = f32::from_bits(self.cpu.fpr(instr.ft()));
                self.cpu.set_fpr(instr.fd(), (fs / ft).to_bits());
            }
            FpuKind::SqrtS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).sqrt();
                self.cpu.set_fpr(instr.fd(), value.to_bits());
            }
            FpuKind::AbsS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).abs();
                self.cpu.set_fpr(instr.fd(), value.to_bits());
            }
            FpuKind::NegS => {
                let value = -f32::from_bits(self.cpu.fpr(instr.fs()));
                self.cpu.set_fpr(instr.fd(), value.to_bits());
            }
            FpuKind::CvtSW => {
                let value = self.cpu.fpr(instr.fs()) as i32 as f32;
                self.cpu.set_fpr(instr.fd(), value.to_bits());
            }
            FpuKind::RoundWS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).round_ties_even();
                self.cpu.set_fpr(instr.fd(), value as i32 as u32);
            }
            FpuKind::TruncWS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).trunc();
                self.cpu.set_fpr(instr.fd(), value as i32 as u32);
            }
            FpuKind::CeilWS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).ceil();
                self.cpu.set_fpr(instr.fd(), value as i32 as u32);
            }
            FpuKind::FloorWS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).floor();
                self.cpu.set_fpr(instr.fd(), value as i32 as u32);
            }
            FpuKind::CvtWS => {
                let value = f32::from_bits(self.cpu.fpr(instr.fs())).round_ties_even();
                self.cpu.set_fpr(instr.fd(), value as i32 as u32);
            }
            FpuKind::CFS
            | FpuKind::CUnS
            | FpuKind::CEqS
            | FpuKind::CUeqS
            | FpuKind::COltS
            | FpuKind::CUltS
            | FpuKind::COleS
            | FpuKind::CUleS
            | FpuKind::CSfS
            | FpuKind::CNgleS
            | FpuKind::CSeqS
            | FpuKind::CNglS
            | FpuKind::CLtS
            | FpuKind::CNgeS
            | FpuKind::CLeS
            | FpuKind::CNgtS => {
                let fs = f32::from_bits(self.cpu.fpr(instr.fs()));
                let ft = f32::from_bits(self.cpu.fpr(instr.ft()));
                let unordered = fs.is_nan() || ft.is_nan();

                let condition = match op {
                    FpuKind::CFS | FpuKind::CSfS => false,
                    FpuKind::CUnS | FpuKind::CNgleS => unordered,
                    FpuKind::CEqS | FpuKind::CSeqS => fs == ft,
                    FpuKind::CUeqS | FpuKind::CNglS => unordered || fs == ft,
                    FpuKind::COltS | FpuKind::CLtS => fs < ft,
                    FpuKind::CUltS | FpuKind::CNgeS => unordered || fs < ft,
                    FpuKind::COleS | FpuKind::CLeS => fs <= ft,
                    FpuKind::CUleS | FpuKind::CNgtS => unordered || fs <= ft,
                    _ => unreachable!(),
                };
                self.cpu.fpu.set_condition(condition);
            }
            FpuKind::Bc1t | FpuKind::Bc1tl if self.cpu.fpu.condition() => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            FpuKind::Bc1f | FpuKind::Bc1fl if !self.cpu.fpu.condition() => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()));
            }
            FpuKind::Bc1fl | FpuKind::Bc1tl => self.skip_delay_slot(),
            FpuKind::Bc1f | FpuKind::Bc1t => {}
            FpuKind::Cfc1 => todo!(),
            FpuKind::Ctc1 => todo!(),
            _ => todo!("{op:?} ({:08x})", instr.0),
        }
    }

    fn debug(&mut self, op: DebugKind, instr: Instruction) {
        todo!("{op:?} ({:08x})", instr.0)
    }

    fn vfpu_alu(&mut self, op: VfpuAluKind, instr: Instruction) {
        todo!("{op:?} ({:08x})", instr.0)
    }

    fn vfpu_misc(&mut self, op: VfpuMiscKind, instr: Instruction) {
        todo!("{op:?} ({:08x})", instr.0)
    }

    fn on_invalid(&mut self, instr: Instruction) {
        panic!("invalid instruction {:08x}", instr.0)
    }
}
