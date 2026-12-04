use super::Interpreter;
use crate::cpu::decoder::{Instruction, VfpuAluKind, VfpuMiscKind};
use crate::cpu::vfpu::{Condition, Matrix, Register, Vector};

impl<M: crate::Memory> Interpreter<'_, M> {
    pub(super) fn execute_vfpu_alu(&mut self, op: VfpuAluKind, instr: Instruction) {
        let vfpu = &mut self.cpu.vfpu;

        let vd = Register::from(instr.vd());
        let vs = Register::from(instr.vs());
        let vt = Register::from(instr.vt());
        let condition = Condition::from(instr.cond());

        match op {
            VfpuAluKind::VmidtQ => vfpu.write_matrix(vd, Matrix::<4>::IDENTITY),
            VfpuAluKind::VmoneQ => vfpu.write_matrix(vd, Matrix::<4>::ONE),
            VfpuAluKind::VmzeroQ => vfpu.write_matrix(vd, Matrix::<4>::ZERO),
            VfpuAluKind::VmidtT => vfpu.write_matrix(vd, Matrix::<3>::IDENTITY),
            VfpuAluKind::VmoneT => vfpu.write_matrix(vd, Matrix::<3>::ONE),
            VfpuAluKind::VmzeroT => vfpu.write_matrix(vd, Matrix::<3>::ZERO),
            VfpuAluKind::VmidtP => vfpu.write_matrix(vd, Matrix::<2>::IDENTITY),
            VfpuAluKind::VmoneP => vfpu.write_matrix(vd, Matrix::<2>::ONE),
            VfpuAluKind::VmzeroP => vfpu.write_matrix(vd, Matrix::<2>::ZERO),

            VfpuAluKind::VidtQ => vfpu.write_vector(vd, Vector::<4>::unit(vd.index() as usize)),
            VfpuAluKind::VoneQ => vfpu.write_vector(vd, Vector::<4>::ONE),
            VfpuAluKind::VzeroQ => vfpu.write_vector(vd, Vector::<4>::ZERO),
            VfpuAluKind::VoneT => vfpu.write_vector(vd, Vector::<3>::ONE),
            VfpuAluKind::VzeroT => vfpu.write_vector(vd, Vector::<3>::ZERO),
            VfpuAluKind::VidtP => vfpu.write_vector(vd, Vector::<2>::unit(vd.index() as usize % 2)),
            VfpuAluKind::VoneP => vfpu.write_vector(vd, Vector::<2>::ONE),
            VfpuAluKind::VzeroP => vfpu.write_vector(vd, Vector::<2>::ZERO),

            VfpuAluKind::VoneS => vfpu.write_vector(vd, Vector::<1>::ONE),
            VfpuAluKind::VzeroS => vfpu.write_vector(vd, Vector::<1>::ZERO),

            VfpuAluKind::VmmulP => {
                let vt = vfpu.read_matrix::<2>(vt);
                let vs = vfpu.read_matrix::<2>(Register::from(instr.vs_tr()));
                vfpu.write_matrix(vd, vs.mul(vt));
            }
            VfpuAluKind::VmmulT => {
                let vt = vfpu.read_matrix::<3>(vt);
                let vs = vfpu.read_matrix::<3>(Register::from(instr.vs_tr()));
                vfpu.write_matrix(vd, vs.mul(vt));
            }
            VfpuAluKind::VmmulQ => {
                let vt = vfpu.read_matrix::<4>(vt);
                let vs = vfpu.read_matrix::<4>(Register::from(instr.vs_tr()));
                vfpu.write_matrix(vd, vs.mul(vt));
            }

            VfpuAluKind::VmulS => {
                let s = vfpu.read_vector::<1>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.mul(t))
            }
            VfpuAluKind::VmulP => {
                let s = vfpu.read_vector::<2>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.mul(t))
            }
            VfpuAluKind::VmulT => {
                let s = vfpu.read_vector::<3>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.mul(t))
            }
            VfpuAluKind::VmulQ => {
                let s = vfpu.read_vector::<4>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.mul(t))
            }

            VfpuAluKind::VsclP => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                vfpu.write_vector(vd, vfpu.read_vector::<2>(vs).scale(factor))
            }
            VfpuAluKind::VsclT => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                vfpu.write_vector(vd, vfpu.read_vector::<3>(vs).scale(factor))
            }
            VfpuAluKind::VsclQ => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                vfpu.write_vector(vd, vfpu.read_vector::<4>(vs).scale(factor))
            }

            VfpuAluKind::VdotP => {
                let product = vfpu.read_vector::<2>(vs).dot(vfpu.read_vector(vt));
                vfpu.write_vector(vd, Vector([product]))
            }
            VfpuAluKind::VdotT => {
                let product = vfpu.read_vector::<3>(vs).dot(vfpu.read_vector(vt));
                vfpu.write_vector(vd, Vector([product]))
            }
            VfpuAluKind::VdotQ => {
                let product = vfpu.read_vector::<4>(vs).dot(vfpu.read_vector(vt));
                vfpu.write_vector(vd, Vector([product]))
            }

            VfpuAluKind::VcrspT => {
                let s = vfpu.read_vector::<3>(vs);
                let t = vfpu.read_vector::<3>(vt);
                vfpu.write_vector(vd, s.cross(t));
            }

            VfpuAluKind::VcmpS => vfpu.compare::<1>(condition, vs, vt),
            VfpuAluKind::VcmpP => vfpu.compare::<2>(condition, vs, vt),
            VfpuAluKind::VcmpT => vfpu.compare::<3>(condition, vs, vt),
            VfpuAluKind::VcmpQ => vfpu.compare::<4>(condition, vs, vt),

            VfpuAluKind::VscmpS => {
                let s = vfpu.read_vector::<1>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.sign_compare(t))
            }
            VfpuAluKind::VscmpP => {
                let s = vfpu.read_vector::<2>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.sign_compare(t))
            }
            VfpuAluKind::VscmpT => {
                let s = vfpu.read_vector::<3>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.sign_compare(t))
            }
            VfpuAluKind::VscmpQ => {
                let s = vfpu.read_vector::<4>(vs);
                let t = vfpu.read_vector(vt);
                vfpu.write_vector(vd, s.sign_compare(t))
            }

            VfpuAluKind::VrsqS => {
                let s = vfpu.read_vector::<1>(vs);
                vfpu.write_vector(vd, s.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqP => {
                let s = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, s.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqT => {
                let s = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, s.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqQ => {
                let s = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, s.sqrt_reciprocal())
            }

            VfpuAluKind::VcmovtS => vfpu.conditional_move::<1>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtP => vfpu.conditional_move::<2>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtT => vfpu.conditional_move::<3>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtQ => vfpu.conditional_move::<4>(vd, vs, instr.cc(), true),

            VfpuAluKind::VcmovfS => vfpu.conditional_move::<1>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfP => vfpu.conditional_move::<2>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfT => vfpu.conditional_move::<3>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfQ => vfpu.conditional_move::<4>(vd, vs, instr.cc(), false),

            VfpuAluKind::Vtfm2P => {
                let vt = vfpu.read_vector::<2>(vt);
                let vs = vfpu.read_matrix::<2>(vs);
                vfpu.write_vector(vd, vs.transform(vt));
            }
            VfpuAluKind::Vtfm3T => {
                let vt = vfpu.read_vector::<3>(vt);
                let vs = vfpu.read_matrix::<3>(vs);
                vfpu.write_vector(vd, vs.transform(vt));
            }
            VfpuAluKind::Vtfm4Q => {
                let vt = vfpu.read_vector::<4>(vt);
                let vs = vfpu.read_matrix::<4>(vs);
                vfpu.write_vector(vd, vs.transform(vt));
            }

            _ => todo!("Unhandled VFPU ALU operation: {:?}", op),
        }
    }

    pub(super) fn execute_vfpu_misc(&mut self, op: VfpuMiscKind, instr: Instruction) {
        match op {
            VfpuMiscKind::SvQ | VfpuMiscKind::SvlQ | VfpuMiscKind::SvrQ => {
                let vector: Vector<4> = self.cpu.vfpu.read_vector(Register::from(instr.vt_q()));
                let addr = self
                    .cpu
                    .gpr(instr.base())
                    .wrapping_add_signed(instr.vdisp());
                self.mmio.write(addr, vector.as_bytes());
            }
            VfpuMiscKind::LvQ | VfpuMiscKind::LvlQ | VfpuMiscKind::LvrQ => {
                let addr = self
                    .cpu
                    .gpr(instr.base())
                    .wrapping_add_signed(instr.vdisp());
                let mut vector = Vector::<4>::ZERO;

                self.mmio
                    .read(addr, bytemuck::cast_slice_mut(&mut vector.0));

                self.cpu
                    .vfpu
                    .write_vector(Register::from(instr.vt_q()), vector);
            }
            _ => todo!("Unhandled VFPU MISC operation: {:?}", op),
        }
    }
}
