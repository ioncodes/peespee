use super::Interpreter;
use crate::cpu::decoder::{Instruction, VfpuAluKind, VfpuMiscKind};
use crate::cpu::vfpu::math::{Matrix, RotationControl, Vector};
use crate::cpu::vfpu::{Condition, Register};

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

            VfpuAluKind::VidtQ => {
                vfpu.write_destination(vd, Vector::<4>::unit(vd.index() as usize))
            }
            VfpuAluKind::VoneQ => vfpu.write_destination(vd, Vector::<4>::ONE),
            VfpuAluKind::VzeroQ => vfpu.write_destination(vd, Vector::<4>::ZERO),
            VfpuAluKind::VoneT => vfpu.write_destination(vd, Vector::<3>::ONE),
            VfpuAluKind::VzeroT => vfpu.write_destination(vd, Vector::<3>::ZERO),
            VfpuAluKind::VidtP => {
                vfpu.write_destination(vd, Vector::<2>::unit(vd.index() as usize % 2))
            }
            VfpuAluKind::VoneP => vfpu.write_destination(vd, Vector::<2>::ONE),
            VfpuAluKind::VzeroP => vfpu.write_destination(vd, Vector::<2>::ZERO),

            VfpuAluKind::VoneS => vfpu.write_destination(vd, Vector::<1>::ONE),
            VfpuAluKind::VzeroS => vfpu.write_destination(vd, Vector::<1>::ZERO),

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
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target(vt);
                vfpu.write_destination(vd, vs.mul(vt))
            }
            VfpuAluKind::VmulP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target(vt);
                vfpu.write_destination(vd, vs.mul(vt))
            }
            VfpuAluKind::VmulT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target(vt);
                vfpu.write_destination(vd, vs.mul(vt))
            }
            VfpuAluKind::VmulQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target(vt);
                vfpu.write_destination(vd, vs.mul(vt))
            }

            VfpuAluKind::VsclP => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, vs.scale(factor))
            }
            VfpuAluKind::VsclT => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, vs.scale(factor))
            }
            VfpuAluKind::VsclQ => {
                let factor = vfpu.read_vector::<1>(vt).0[0];
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, vs.scale(factor))
            }

            VfpuAluKind::VdotP => {
                let vs = vfpu.read_source::<2>(vs);
                let product = vs.dot(vfpu.read_target(vt));
                vfpu.write_destination(vd, Vector([product]))
            }
            VfpuAluKind::VdotT => {
                let vs = vfpu.read_source::<3>(vs);
                let product = vs.dot(vfpu.read_target(vt));
                vfpu.write_destination(vd, Vector([product]))
            }
            VfpuAluKind::VdotQ => {
                let vs = vfpu.read_source::<4>(vs);
                let product = vs.dot(vfpu.read_target(vt));
                vfpu.write_destination(vd, Vector([product]))
            }

            VfpuAluKind::VnegS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.neg())
            }
            VfpuAluKind::VnegP => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, vs.neg())
            }
            VfpuAluKind::VnegT => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, vs.neg())
            }
            VfpuAluKind::VnegQ => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, vs.neg())
            }

            VfpuAluKind::VminS => {
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target::<1>(vt);
                vfpu.write_destination(vd, vs.min(vt))
            }
            VfpuAluKind::VminP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target::<2>(vt);
                vfpu.write_destination(vd, vs.min(vt))
            }
            VfpuAluKind::VminT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target::<3>(vt);
                vfpu.write_destination(vd, vs.min(vt))
            }
            VfpuAluKind::VminQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target::<4>(vt);
                vfpu.write_destination(vd, vs.min(vt))
            }

            VfpuAluKind::VmaxS => {
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target::<1>(vt);
                vfpu.write_destination(vd, vs.max(vt))
            }
            VfpuAluKind::VmaxP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target::<2>(vt);
                vfpu.write_destination(vd, vs.max(vt))
            }
            VfpuAluKind::VmaxT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target::<3>(vt);
                vfpu.write_destination(vd, vs.max(vt))
            }
            VfpuAluKind::VmaxQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target::<4>(vt);
                vfpu.write_destination(vd, vs.max(vt))
            }

            VfpuAluKind::VabsS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.abs())
            }
            VfpuAluKind::VabsP => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, vs.abs())
            }
            VfpuAluKind::VabsT => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, vs.abs())
            }
            VfpuAluKind::VabsQ => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, vs.abs())
            }

            VfpuAluKind::Vsat0S => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_vector(vd, vs.saturate(0.0, 1.0))
            }
            VfpuAluKind::Vsat1S => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_vector(vd, vs.saturate(-1.0, 1.0))
            }
            VfpuAluKind::Vsat0P => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_vector(vd, vs.saturate(0.0, 1.0))
            }
            VfpuAluKind::Vsat1P => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_vector(vd, vs.saturate(-1.0, 1.0))
            }
            VfpuAluKind::Vsat0T => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_vector(vd, vs.saturate(0.0, 1.0))
            }
            VfpuAluKind::Vsat1T => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_vector(vd, vs.saturate(-1.0, 1.0))
            }
            VfpuAluKind::Vsat0Q => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_vector(vd, vs.saturate(0.0, 1.0))
            }
            VfpuAluKind::Vsat1Q => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_vector(vd, vs.saturate(-1.0, 1.0))
            }

            VfpuAluKind::VocpS => {
                let vs = vfpu.read_vector::<1>(vs);
                vfpu.write_destination(vd, vs.one_minus())
            }
            VfpuAluKind::VocpP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_destination(vd, vs.one_minus())
            }
            VfpuAluKind::VocpT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_destination(vd, vs.one_minus())
            }
            VfpuAluKind::VocpQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_destination(vd, vs.one_minus())
            }

            VfpuAluKind::VcrspT => {
                let vs = vfpu.read_vector::<3>(vs);
                let vt = vfpu.read_vector::<3>(vt);
                vfpu.write_vector(vd, vs.cross(vt));
            }

            VfpuAluKind::VcmpS => vfpu.compare::<1>(condition, vs, vt),
            VfpuAluKind::VcmpP => vfpu.compare::<2>(condition, vs, vt),
            VfpuAluKind::VcmpT => vfpu.compare::<3>(condition, vs, vt),
            VfpuAluKind::VcmpQ => vfpu.compare::<4>(condition, vs, vt),

            VfpuAluKind::VscmpS => {
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target::<1>(vt);
                vfpu.write_destination(vd, vs.sign_compare(vt))
            }
            VfpuAluKind::VscmpP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target::<2>(vt);
                vfpu.write_destination(vd, vs.sign_compare(vt))
            }
            VfpuAluKind::VscmpT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target::<3>(vt);
                vfpu.write_destination(vd, vs.sign_compare(vt))
            }
            VfpuAluKind::VscmpQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target::<4>(vt);
                vfpu.write_destination(vd, vs.sign_compare(vt))
            }

            VfpuAluKind::VrsqS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, vs.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, vs.sqrt_reciprocal())
            }
            VfpuAluKind::VrsqQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, vs.sqrt_reciprocal())
            }

            VfpuAluKind::VsqrtS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.sqrt())
            }
            VfpuAluKind::VsqrtP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, vs.sqrt())
            }
            VfpuAluKind::VsqrtT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, vs.sqrt())
            }
            VfpuAluKind::VsqrtQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, vs.sqrt())
            }

            VfpuAluKind::VcmovtS => vfpu.conditional_move::<1>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtP => vfpu.conditional_move::<2>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtT => vfpu.conditional_move::<3>(vd, vs, instr.cc(), true),
            VfpuAluKind::VcmovtQ => vfpu.conditional_move::<4>(vd, vs, instr.cc(), true),

            VfpuAluKind::VcmovfS => vfpu.conditional_move::<1>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfP => vfpu.conditional_move::<2>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfT => vfpu.conditional_move::<3>(vd, vs, instr.cc(), false),
            VfpuAluKind::VcmovfQ => vfpu.conditional_move::<4>(vd, vs, instr.cc(), false),

            VfpuAluKind::VmovS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs)
            }
            VfpuAluKind::VmovP => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, vs)
            }
            VfpuAluKind::VmovT => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, vs)
            }
            VfpuAluKind::VmovQ => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, vs)
            }

            VfpuAluKind::VmmovP => {
                let vs = vfpu.read_matrix::<2>(vs);
                vfpu.write_matrix(vd, vs);
            }
            VfpuAluKind::VmmovT => {
                let vs = vfpu.read_matrix::<3>(vs);
                vfpu.write_matrix(vd, vs);
            }
            VfpuAluKind::VmmovQ => {
                let vs = vfpu.read_matrix::<4>(vs);
                vfpu.write_matrix(vd, vs);
            }

            VfpuAluKind::Vhtfm2P => {
                let vt = vfpu.read_vector::<1>(vt);
                let vs = vfpu.read_matrix::<2>(vs);
                vfpu.write_vector(vd, vs.homogeneous_transform(vt));
            }
            VfpuAluKind::Vhtfm3T => {
                let vt = vfpu.read_vector::<2>(vt);
                let vs = vfpu.read_matrix::<3>(vs);
                vfpu.write_vector(vd, vs.homogeneous_transform(vt));
            }
            VfpuAluKind::Vhtfm4Q => {
                let vt = vfpu.read_vector::<3>(vt);
                let vs = vfpu.read_matrix::<4>(vs);
                vfpu.write_vector(vd, vs.homogeneous_transform(vt));
            }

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

            VfpuAluKind::VsubS => {
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target::<1>(vt);
                vfpu.write_destination(vd, vs.sub(vt));
            }
            VfpuAluKind::VsubP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target::<2>(vt);
                vfpu.write_destination(vd, vs.sub(vt));
            }
            VfpuAluKind::VsubT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target::<3>(vt);
                vfpu.write_destination(vd, vs.sub(vt));
            }
            VfpuAluKind::VsubQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target::<4>(vt);
                vfpu.write_destination(vd, vs.sub(vt));
            }

            VfpuAluKind::VaddS => {
                let vs = vfpu.read_source::<1>(vs);
                let vt = vfpu.read_target::<1>(vt);
                vfpu.write_destination(vd, vs.add(vt));
            }
            VfpuAluKind::VaddP => {
                let vs = vfpu.read_source::<2>(vs);
                let vt = vfpu.read_target::<2>(vt);
                vfpu.write_destination(vd, vs.add(vt));
            }
            VfpuAluKind::VaddT => {
                let vs = vfpu.read_source::<3>(vs);
                let vt = vfpu.read_target::<3>(vt);
                vfpu.write_destination(vd, vs.add(vt));
            }
            VfpuAluKind::VaddQ => {
                let vs = vfpu.read_source::<4>(vs);
                let vt = vfpu.read_target::<4>(vt);
                vfpu.write_destination(vd, vs.add(vt));
            }

            VfpuAluKind::VfadP => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, Vector([vs.sum()]));
            }
            VfpuAluKind::VfadT => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, Vector([vs.sum()]));
            }
            VfpuAluKind::VfadQ => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, Vector([vs.sum()]));
            }

            VfpuAluKind::VsinS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.sin())
            }
            VfpuAluKind::VsinP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, vs.sin())
            }
            VfpuAluKind::VsinT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, vs.sin())
            }
            VfpuAluKind::VsinQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, vs.sin())
            }

            VfpuAluKind::VasinS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.asin());
            }
            VfpuAluKind::VasinP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, vs.asin());
            }
            VfpuAluKind::VasinT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, vs.asin());
            }
            VfpuAluKind::VasinQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, vs.asin());
            }

            VfpuAluKind::VavgP => {
                let vs = vfpu.read_source::<2>(vs);
                vfpu.write_destination(vd, Vector([vs.avg()]));
            }
            VfpuAluKind::VavgT => {
                let vs = vfpu.read_source::<3>(vs);
                vfpu.write_destination(vd, Vector([vs.avg()]));
            }
            VfpuAluKind::VavgQ => {
                let vs = vfpu.read_source::<4>(vs);
                vfpu.write_destination(vd, Vector([vs.avg()]));
            }

            VfpuAluKind::VrcpS => {
                let vs = vfpu.read_source::<1>(vs);
                vfpu.write_destination(vd, vs.reciprocal())
            }
            VfpuAluKind::VrcpP => {
                let vs = vfpu.read_vector::<2>(vs);
                vfpu.write_vector(vd, vs.reciprocal())
            }
            VfpuAluKind::VrcpT => {
                let vs = vfpu.read_vector::<3>(vs);
                vfpu.write_vector(vd, vs.reciprocal())
            }
            VfpuAluKind::VrcpQ => {
                let vs = vfpu.read_vector::<4>(vs);
                vfpu.write_vector(vd, vs.reciprocal())
            }

            VfpuAluKind::VcstS => {
                vfpu.write_destination(vd, Vector([lookup_constant(instr.constant()); 1]))
            }
            VfpuAluKind::VcstP => {
                vfpu.write_destination(vd, Vector([lookup_constant(instr.constant()); 2]))
            }
            VfpuAluKind::VcstT => {
                vfpu.write_destination(vd, Vector([lookup_constant(instr.constant()); 3]))
            }
            VfpuAluKind::VcstQ => {
                vfpu.write_destination(vd, Vector([lookup_constant(instr.constant()); 4]))
            }

            VfpuAluKind::Vf2izS => {
                let result = vfpu
                    .read_source::<1>(vs)
                    .float_to_int(instr.scale(), f32::trunc);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2izP => {
                let result = vfpu
                    .read_source::<2>(vs)
                    .float_to_int(instr.scale(), f32::trunc);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2izT => {
                let result = vfpu
                    .read_source::<3>(vs)
                    .float_to_int(instr.scale(), f32::trunc);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2izQ => {
                let result = vfpu
                    .read_source::<4>(vs)
                    .float_to_int(instr.scale(), f32::trunc);
                vfpu.write_destination(vd, result);
            }

            VfpuAluKind::Vi2ucQ => {
                let vs = vfpu.read_source::<4>(vs);
                let mut packed: u32 = 0;
                for i in 0..4 {
                    let value = vs.0[i].to_bits() as i32;
                    let byte = if value < 0 { 0 } else { (value >> 23) as u32 };
                    packed |= byte << (i * 8);
                }
                vfpu.write_destination(vd, Vector([f32::from_bits(packed)]));
            }

            VfpuAluKind::Vi2usP => {
                let vs = vfpu.read_source::<2>(vs);
                let mut packed: u32 = 0;
                for i in 0..2 {
                    packed |= (vs.0[i] as u32) << (i * 16);
                }
                vfpu.write_destination(vd, Vector([packed as f32]));
            }
            VfpuAluKind::Vi2usQ => {
                let vs = vfpu.read_source::<4>(vs);
                let mut packed: u32 = 0;
                for i in 0..4 {
                    packed |= (vs.0[i] as u32) << (i * 8);
                }
                vfpu.write_destination(vd, Vector([packed as f32]));
            }

            VfpuAluKind::Vi2fS => {
                let result = vfpu.read_source::<1>(vs).int_to_float(instr.scale());
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vi2fP => {
                let result = vfpu.read_source::<2>(vs).int_to_float(instr.scale());
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vi2fT => {
                let result = vfpu.read_source::<3>(vs).int_to_float(instr.scale());
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vi2fQ => {
                let result = vfpu.read_source::<4>(vs).int_to_float(instr.scale());
                vfpu.write_destination(vd, result);
            }

            VfpuAluKind::Vf2iuS => {
                let result = vfpu
                    .read_source::<1>(vs)
                    .float_to_int(instr.scale(), f32::ceil);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2iuP => {
                let result = vfpu
                    .read_source::<2>(vs)
                    .float_to_int(instr.scale(), f32::ceil);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2iuT => {
                let result = vfpu
                    .read_source::<3>(vs)
                    .float_to_int(instr.scale(), f32::ceil);
                vfpu.write_destination(vd, result);
            }
            VfpuAluKind::Vf2iuQ => {
                let result = vfpu
                    .read_source::<4>(vs)
                    .float_to_int(instr.scale(), f32::ceil);
                vfpu.write_destination(vd, result);
            }

            VfpuAluKind::VrotP => {
                let angle = vfpu.read_vector::<1>(vs).0[0];
                vfpu.write_vector(
                    vd,
                    Vector::<2>::rotation(angle, RotationControl::from(instr.rotation())),
                )
            }
            VfpuAluKind::VrotT => {
                let angle = vfpu.read_vector::<1>(vs).0[0];
                vfpu.write_vector(
                    vd,
                    Vector::<3>::rotation(angle, RotationControl::from(instr.rotation())),
                )
            }
            VfpuAluKind::VrotQ => {
                let angle = vfpu.read_vector::<1>(vs).0[0];
                vfpu.write_vector(
                    vd,
                    Vector::<4>::rotation(angle, RotationControl::from(instr.rotation())),
                )
            }

            _ => tracing::error!("Unhandled VFPU ALU operation: {:?}", op),
        }
    }

    pub(super) fn execute_vfpu_misc(&mut self, op: VfpuMiscKind, instr: Instruction) {
        use crate::cpu::vfpu::*;

        match op {
            VfpuMiscKind::SvS => {
                let vector: Vector<1> = self.cpu.vfpu.read_vector(Register::from(instr.vt_s()));
                let addr = self
                    .cpu
                    .gpr(instr.base())
                    .wrapping_add_signed(instr.vdisp());
                self.mmio.write(addr, vector.as_bytes());
            }
            VfpuMiscKind::SvQ | VfpuMiscKind::SvlQ | VfpuMiscKind::SvrQ => {
                let vector: Vector<4> = self.cpu.vfpu.read_vector(Register::from(instr.vt_q()));
                let addr = self
                    .cpu
                    .gpr(instr.base())
                    .wrapping_add_signed(instr.vdisp());
                self.mmio.write(addr, vector.as_bytes());
            }
            VfpuMiscKind::LvS => {
                let addr = self
                    .cpu
                    .gpr(instr.base())
                    .wrapping_add_signed(instr.vdisp());
                let mut vector = Vector::<1>::ZERO;

                self.mmio
                    .read(addr, bytemuck::cast_slice_mut(&mut vector.0));

                self.cpu
                    .vfpu
                    .write_vector(Register::from(instr.vt_s()), vector);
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

            VfpuMiscKind::Vpfxs => self.cpu.vfpu.cr[VFPU_PFXS] = instr.imm24(),
            VfpuMiscKind::Vpfxt => self.cpu.vfpu.cr[VFPU_PFXT] = instr.imm24(),
            VfpuMiscKind::Vpfxd => self.cpu.vfpu.cr[VFPU_PFXD] = instr.imm24(),

            VfpuMiscKind::Mtv => {
                let value = f32::from_bits(self.cpu.gpr(instr.rt()));
                self.cpu
                    .vfpu
                    .write_vector(Register::from(instr.vd()), Vector([value]))
            }
            VfpuMiscKind::Mfv => {
                let value = self.cpu.vfpu.read_vector::<1>(Register::from(instr.vd())).0[0];
                self.cpu.set_gpr(instr.rt(), value.to_bits())
            }

            VfpuMiscKind::Bvf | VfpuMiscKind::Bvfl if !self.cpu.vfpu.condition(instr.vcc()) => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()))
            }
            VfpuMiscKind::Bvt | VfpuMiscKind::Bvtl if self.cpu.vfpu.condition(instr.vcc()) => {
                self.jump(self.cpu.pc.wrapping_add_signed(instr.offset()))
            }
            VfpuMiscKind::Bvfl | VfpuMiscKind::Bvtl => self.skip_delay_slot(),
            VfpuMiscKind::Bvf | VfpuMiscKind::Bvt => {}

            VfpuMiscKind::ViimS => self.cpu.vfpu.write_destination(
                Register::from(instr.vt()),
                Vector([instr.imm16() as f32; 1]),
            ),
            VfpuMiscKind::VfimS => self.cpu.vfpu.write_destination(
                Register::from(instr.vt()),
                Vector([half::f16::from_bits(instr.uimm()).to_f32()]),
            ),

            _ => tracing::error!("Unhandled VFPU MISC operation: {:?}", op),
        }
    }
}

fn lookup_constant(code: u8) -> f32 {
    use std::f32::consts;

    match code {
        1 => f32::MAX,               // VFPU_HUGE
        2 => consts::SQRT_2,         // VFPU_SQRT2
        3 => consts::FRAC_1_SQRT_2,  // VFPU_SQRT1_2
        4 => consts::FRAC_2_SQRT_PI, // VFPU_2_SQRTPI
        5 => consts::FRAC_2_PI,      // VFPU_2_PI
        6 => consts::FRAC_1_PI,      // VFPU_1_PI
        7 => consts::FRAC_PI_4,      // VFPU_PI_4
        8 => consts::FRAC_PI_2,      // VFPU_PI_2
        9 => consts::PI,             // VFPU_PI
        10 => consts::E,             // VFPU_E
        11 => consts::LOG2_E,        // VFPU_LOG2E
        12 => consts::LOG10_E,       // VFPU_LOG10E
        13 => consts::LN_2,          // VFPU_LN2
        14 => consts::LN_10,         // VFPU_LN10
        15 => consts::TAU,           // VFPU_2PI
        16 => consts::FRAC_PI_6,     // VFPU_PI_6
        17 => consts::LOG10_2,       // VFPU_LOG10TWO
        18 => consts::LOG2_10,       // VFPU_LOG2TEN
        19 => 3.0f32.sqrt() / 2.0,   // VFPU_SQRT3_2
        _ => {
            tracing::error!(code, "undefined VFPU constant");
            0.0
        }
    }
}
