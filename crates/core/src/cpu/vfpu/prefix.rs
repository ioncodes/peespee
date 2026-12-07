use crate::cpu::vfpu::math::Vector;

#[rustfmt::skip]
pub fn process_source_target<const N: usize>(
    mut vector: Vector<N>,
    prefix: SourceTargetPrefix,
) -> Vector<N> {
    const VFPU_CST: [f32; 8] = [
        0.0,
        1.0,
        2.0,
        1.0 / 2.0,
        3.0,
        1.0 / 3.0,
        1.0 / 4.0,
        1.0 / 6.0,
    ];

    let lane = |constant: bool, swizzle: u8| if constant { 0 } else { swizzle };
    vector = vector.swizzle([
        lane(prefix.constant_x(), prefix.swizzle_x()),
        lane(prefix.constant_y(), prefix.swizzle_y()),
        lane(prefix.constant_z(), prefix.swizzle_z()),
        lane(prefix.constant_w(), prefix.swizzle_w()),
    ]);
    
    if N > 0 && prefix.abs_x() { vector[0] = vector[0].abs(); }
    if N > 1 && prefix.abs_y() { vector[1] = vector[1].abs(); }
    if N > 2 && prefix.abs_z() { vector[2] = vector[2].abs(); }
    if N > 3 && prefix.abs_w() { vector[3] = vector[3].abs(); }

    if N > 0 && prefix.constant_x() { vector[0] = VFPU_CST[prefix.constant_index_x() as usize] }
    if N > 1 && prefix.constant_y() { vector[1] = VFPU_CST[prefix.constant_index_y() as usize] }
    if N > 2 && prefix.constant_z() { vector[2] = VFPU_CST[prefix.constant_index_z() as usize] }
    if N > 3 && prefix.constant_w() { vector[3] = VFPU_CST[prefix.constant_index_w() as usize] }

    if N > 0 && prefix.negate_x() { vector[0] = -vector[0]; }
    if N > 1 && prefix.negate_y() { vector[1] = -vector[1]; }
    if N > 2 && prefix.negate_z() { vector[2] = -vector[2]; }
    if N > 3 && prefix.negate_w() { vector[3] = -vector[3]; }

    vector
}

#[rustfmt::skip]
pub fn process_destination<const N: usize>(
    mut vector: Vector<N>,
    previous: Vector<N>,
    prefix: DestinationPrefix,
) -> Vector<N> {
    if N > 0 && prefix.saturation_x() == Saturation::Signed { vector[0] = vector[0].clamp(-1.0, 1.0); }
    if N > 1 && prefix.saturation_y() == Saturation::Signed { vector[1] = vector[1].clamp(-1.0, 1.0); }
    if N > 2 && prefix.saturation_z() == Saturation::Signed { vector[2] = vector[2].clamp(-1.0, 1.0); }
    if N > 3 && prefix.saturation_w() == Saturation::Signed { vector[3] = vector[3].clamp(-1.0, 1.0); }

    if N > 0 && prefix.saturation_x() == Saturation::Unsigned { vector[0] = vector[0].clamp(0.0, 1.0); }
    if N > 1 && prefix.saturation_y() == Saturation::Unsigned { vector[1] = vector[1].clamp(0.0, 1.0); }
    if N > 2 && prefix.saturation_z() == Saturation::Unsigned { vector[2] = vector[2].clamp(0.0, 1.0); }
    if N > 3 && prefix.saturation_w() == Saturation::Unsigned { vector[3] = vector[3].clamp(0.0, 1.0); }

    if N > 0 && prefix.mask_x() { vector[0] = previous[0]; }
    if N > 1 && prefix.mask_y() { vector[1] = previous[1]; }
    if N > 2 && prefix.mask_z() { vector[2] = previous[2]; }
    if N > 3 && prefix.mask_w() { vector[3] = previous[3]; }

    vector
}

#[chapa::bitfield(u32, order = lsb0)]
pub struct SourceTargetPrefix {
    #[bits(1..=0, overlay = "source")]
    pub swizzle_x: u8,
    #[bits(3..=2, overlay = "source")]
    pub swizzle_y: u8,
    #[bits(5..=4, overlay = "source")]
    pub swizzle_z: u8,
    #[bits(7..=6, overlay = "source")]
    pub swizzle_w: u8,

    #[bits(8, overlay = "source")]
    pub abs_x: bool,
    #[bits(9, overlay = "source")]
    pub abs_y: bool,
    #[bits(10, overlay = "source")]
    pub abs_z: bool,
    #[bits(11, overlay = "source")]
    pub abs_w: bool,

    #[bits(8, 1..=0, overlay = "constant")]
    pub constant_index_x: u8,
    #[bits(9, 3..=2, overlay = "constant")]
    pub constant_index_y: u8,
    #[bits(10, 5..=4, overlay = "constant")]
    pub constant_index_z: u8,
    #[bits(11, 7..=6, overlay = "constant")]
    pub constant_index_w: u8,

    #[bits(12)]
    pub constant_x: bool,
    #[bits(13)]
    pub constant_y: bool,
    #[bits(14)]
    pub constant_z: bool,
    #[bits(15)]
    pub constant_w: bool,

    #[bits(16)]
    pub negate_x: bool,
    #[bits(17)]
    pub negate_y: bool,
    #[bits(18)]
    pub negate_z: bool,
    #[bits(19)]
    pub negate_w: bool,
}

#[chapa::bitfield(u32, order = lsb0)]
pub struct DestinationPrefix {
    #[bits(1..=0)]
    pub saturation_x: Saturation,
    #[bits(3..=2)]
    pub saturation_y: Saturation,
    #[bits(5..=4)]
    pub saturation_z: Saturation,
    #[bits(7..=6)]
    pub saturation_w: Saturation,

    #[bits(8)]
    pub mask_x: bool,
    #[bits(9)]
    pub mask_y: bool,
    #[bits(10)]
    pub mask_z: bool,
    #[bits(11)]
    pub mask_w: bool,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum Saturation {
    None = 0,
    Unsigned = 1,
    #[fallback]
    Invalid = 2,
    Signed = 3,
}
