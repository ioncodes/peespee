const MATRIX_COUNT: usize = 8;
const MATRIX_SIZE: usize = 4;

pub(crate) const VFPU_PFXS: usize = 0;
pub(crate) const VFPU_PFXT: usize = 1;
pub(crate) const VFPU_PFXD: usize = 2;
pub(crate) const VFPU_CC: usize = 3;
pub(crate) const VFPU_INF4: usize = 4;
pub(crate) const VFPU_RSV5: usize = 5; // unused
pub(crate) const VFPU_RSV6: usize = 6; // unused
pub(crate) const VFPU_REV: usize = 7;
pub(crate) const VFPU_RCX0: usize = 8;
pub(crate) const VFPU_RCX1: usize = 9;
pub(crate) const VFPU_RCX2: usize = 10;
pub(crate) const VFPU_RCX3: usize = 11;
pub(crate) const VFPU_RCX4: usize = 12;
pub(crate) const VFPU_RCX5: usize = 13;
pub(crate) const VFPU_RCX6: usize = 14;
pub(crate) const VFPU_RCX7: usize = 15;

const CC_ANY: u32 = 1 << 4;
const CC_ALL: u32 = 1 << 5;
const CC_SELECT_PER_ELEMENT: u8 = 6;

#[derive(Clone)]
pub struct Vfpu {
    registers: [[[f32; MATRIX_SIZE]; MATRIX_SIZE]; MATRIX_COUNT],
    pub(crate) cr: ControlRegisters,
}

impl Vfpu {
    pub fn new() -> Self {
        Self {
            registers: [[[0.0; MATRIX_SIZE]; MATRIX_SIZE]; MATRIX_COUNT],
            cr: ControlRegisters::default(),
        }
    }

    pub(super) fn compare<const N: usize>(
        &mut self,
        condition: Condition,
        vs: Register,
        vt: Register,
    ) {
        let s = self.read_vector::<N>(vs);
        let t = self.read_vector::<N>(vt);
        let results: [bool; N] =
            std::array::from_fn(|index| condition.check(s.0[index], t.0[index]));

        let mut cc = self.cr[VFPU_CC] & !(CC_ANY | CC_ALL);
        for (index, &result) in results.iter().enumerate() {
            cc = cc & !(1 << index) | (result as u32) << index;
        }

        if results.contains(&true) {
            cc |= CC_ANY;
        }
        if !results.contains(&false) {
            cc |= CC_ALL;
        }

        self.cr[VFPU_CC] = cc;
    }

    pub(super) fn conditional_move<const N: usize>(
        &mut self,
        vd: Register,
        vs: Register,
        select: u8,
        expected: bool,
    ) {
        let cc = self.cr[VFPU_CC];
        let matches = |bit: usize| (cc >> bit & 1 != 0) == expected;

        match select {
            CC_SELECT_PER_ELEMENT => {
                let s = self.read_vector::<N>(vs);
                let mut d = self.read_vector::<N>(vd);
                for index in (0..N).filter(|&index| matches(index)) {
                    d.0[index] = s.0[index];
                }
                self.write_vector(vd, d);
            }
            bit if bit < CC_SELECT_PER_ELEMENT && matches(bit as usize) => {
                self.write_vector(vd, self.read_vector::<N>(vs));
            }
            _ => {}
        }
    }

    pub(super) fn condition(&self, select: u8) -> bool {
        (self.cr[VFPU_CC] >> select & 1) != 0
    }

    pub(super) fn read_vector<const N: usize>(&self, register: Register) -> Vector<N> {
        let matrix = &self.registers[register.matrix() as usize];
        Vector(
            register
                .vector_cells()
                .map(|(column, row)| matrix[column][row]),
        )
    }

    pub(super) fn write_vector<const N: usize>(&mut self, register: Register, vector: Vector<N>) {
        let matrix = &mut self.registers[register.matrix() as usize];
        for ((column, row), value) in register.vector_cells::<N>().into_iter().zip(vector.0) {
            matrix[column][row] = value;
        }
    }

    pub(super) fn read_matrix<const N: usize>(&self, register: Register) -> Matrix<N> {
        let matrix = &self.registers[register.matrix() as usize];
        Matrix(
            register
                .matrix_cells()
                .map(|cells| cells.map(|(column, row)| matrix[column][row])),
        )
    }

    pub(super) fn write_matrix<const N: usize>(&mut self, register: Register, values: Matrix<N>) {
        let matrix = &mut self.registers[register.matrix() as usize];
        for (cells, vector) in register.matrix_cells::<N>().into_iter().zip(values.0) {
            for ((column, row), value) in cells.into_iter().zip(vector) {
                matrix[column][row] = value;
            }
        }
    }

    pub(super) fn consume_prefix(&mut self, prefix: usize) -> u32 {
        const DEFAULT: [u32; 3] = [
            ControlRegisters::VFPU_PFXS,
            ControlRegisters::VFPU_PFXT,
            ControlRegisters::VFPU_PFXD,
        ];

        debug_assert!(prefix < DEFAULT.len(), "Invalid prefix index");

        let value = self.cr[prefix];
        self.cr[prefix] = DEFAULT[prefix];
        value
    }
}

#[derive(PartialEq)]
pub(super) struct Vector<const N: usize>(pub(super) [f32; N]);

impl<const N: usize> Vector<N> {
    pub const ZERO: Self = Self([0.0; N]);
    pub const ONE: Self = Self([1.0; N]);

    pub fn unit(index: usize) -> Self {
        let mut values = [0.0; N];
        values[index] = 1.0;
        Self(values)
    }

    pub fn as_bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.0)
    }

    pub fn sign_compare(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| {
            match self.0[index].partial_cmp(&other.0[index]) {
                Some(std::cmp::Ordering::Less) => -1.0,
                Some(std::cmp::Ordering::Equal) => 0.0,
                Some(std::cmp::Ordering::Greater) => 1.0,
                None => unimplemented!("vscmp with a NaN operand"),
            }
        }))
    }

    pub fn mul(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] * other.0[index]))
    }

    pub fn scale(self, factor: f32) -> Self {
        Self(self.0.map(|value| value * factor))
    }

    pub fn neg(self) -> Self {
        self.scale(-1.0)
    }

    pub fn min(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| {
            self.0[index].min(other.0[index])
        }))
    }

    pub fn abs(self) -> Self {
        Self(self.0.map(f32::abs))
    }

    pub fn max(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| {
            self.0[index].max(other.0[index])
        }))
    }

    pub fn dot(self, other: Self) -> f32 {
        let mut result = 0.0;
        for i in 0..N {
            result += self.0[i] * other.0[i];
        }
        result
    }

    pub fn sqrt_reciprocal(self) -> Self {
        Self(self.0.map(|x| 1.0 / x.sqrt()))
    }

    pub fn sqrt(self) -> Self {
        Self(self.0.map(f32::sqrt))
    }

    pub fn reciprocal(self) -> Self {
        Self(self.0.map(|x| 1.0 / x))
    }

    pub fn add(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] + other.0[index]))
    }

    pub fn sub(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] - other.0[index]))
    }

    pub fn saturate(self, min: f32, max: f32) -> Self {
        Self(self.0.map(|x| x.max(min).min(max)))
    }

    pub fn sum(self) -> f32 {
        self.0.iter().sum()
    }

    pub fn one_minus(self) -> Self {
        Self(self.0.map(|x| 1.0 - x))
    }

    pub fn sin(self) -> Self {
        Self(self.0.map(f32::sin))
    }

    pub fn asin(self) -> Self {
        Self(self.0.map(f32::asin))
    }

    pub fn int_to_float(self, scale: u8) -> Self {
        Self(self.0.map(|x| x.to_bits() as i32 as f32)).scale(2.0f32.powi(-(scale as i32)))
    }

    pub fn float_to_int(self, scale: u8, round: fn(f32) -> f32) -> Self {
        let scaled = self.scale(2.0f32.powi(scale as i32));
        Self(scaled.0.map(|x| f32::from_bits(round(x) as i32 as u32)))
    }

    pub fn avg(self) -> f32 {
        self.sum() / (N as f32)
    }

    pub fn rotation(angle: f32, control: RotationControl) -> Self {
        let radians = angle * std::f32::consts::FRAC_PI_2;
        let (mut sin, cos) = radians.sin_cos();

        let sin_lane = control.sin_lane() as usize;
        let cos_lane = control.cos_lane() as usize;
        let negate_sin = control.negate_sin();

        if negate_sin {
            sin *= -1.0;
        }

        Self(std::array::from_fn(|lane| match lane {
            lane if lane == cos_lane => cos,
            _ if sin_lane == cos_lane => sin,
            lane if lane == sin_lane => sin,
            _ => 0.0,
        }))
    }
}

impl Vector<3> {
    pub fn cross(self, other: Self) -> Self {
        Self([
            self.0[1] * other.0[2] - self.0[2] * other.0[1],
            self.0[2] * other.0[0] - self.0[0] * other.0[2],
            self.0[0] * other.0[1] - self.0[1] * other.0[0],
        ])
    }
}

#[derive(PartialEq)]
pub(super) struct Matrix<const N: usize>(pub(super) [[f32; N]; N]);

impl<const N: usize> Matrix<N> {
    pub const ZERO: Self = Self([[0.0; N]; N]);
    pub const ONE: Self = Self([[1.0; N]; N]);
    pub const IDENTITY: Self = {
        let mut vectors = [[0.0; N]; N];
        let mut index = 0;
        while index < N {
            vectors[index][index] = 1.0;
            index += 1;
        }
        Self(vectors)
    };

    pub fn transform(&self, vector: Vector<N>) -> Vector<N> {
        let mut result = Vector::<N>::ZERO;
        for i in 0..N {
            for j in 0..N {
                result.0[i] += self.0[j][i] * vector.0[j];
            }
        }
        result
    }

    pub fn homogeneous_transform<const M: usize>(&self, vector: Vector<M>) -> Vector<N> {
        const { assert!(M + 1 == N) };

        let extended = std::array::from_fn(|index| vector.0.get(index).copied().unwrap_or(1.0));
        self.transform(Vector(extended))
    }

    pub fn mul(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let mut sum = 0.0;
                for k in 0..N {
                    sum += self.0[i][k] * other.0[k][j];
                }
                sum
            })
        }))
    }
}

#[chapa::bitfield(u8, order = lsb0)]
pub(super) struct Register {
    #[bits(1..=0)]
    pub(super) index: u8,
    #[bits(4..=2)]
    pub(super) matrix: u8,

    #[bits(5, overlay = "vector")]
    pub(super) transposed: bool,
    #[bits(6, overlay = "vector")]
    pub(super) shifted: bool,

    #[bits(6..=5, overlay = "single")]
    pub(super) row: u8,
}

impl Register {
    fn shift<const N: usize>(&self) -> usize {
        match (self.shifted(), N) {
            (false, _) => 0,
            (true, 3) => 1,
            (true, _) => 2,
        }
    }

    fn vector_cells<const N: usize>(&self) -> [(usize, usize); N] {
        let (transposed, shift) = match N {
            1 => (false, self.row() as usize),
            _ => (self.transposed(), self.shift::<N>()),
        };
        let fixed = self.index() as usize;

        std::array::from_fn(|element| {
            let moving = (shift + element) % MATRIX_SIZE;
            if transposed {
                (moving, fixed)
            } else {
                (fixed, moving)
            }
        })
    }

    fn matrix_cells<const N: usize>(&self) -> [[(usize, usize); N]; N] {
        std::array::from_fn(|vector| {
            let across = (self.shift::<N>() + vector) % MATRIX_SIZE;
            std::array::from_fn(|element| {
                let along = (self.index() as usize + element) % MATRIX_SIZE;
                if self.transposed() {
                    (across, along)
                } else {
                    (along, across)
                }
            })
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Condition {
    False = 0,
    Equal = 1,
    Less = 2,
    LessEqual = 3,
    True = 4,
    NotEqual = 5,
    GreaterEqual = 6,
    Greater = 7,
    Zero = 8,
    Nan = 9,
    Infinite = 10,
    InfiniteOrNan = 11,
    NotZero = 12,
    NotNan = 13,
    NotInfinite = 14,
    NotInfiniteOrNan = 15,
}

impl From<u8> for Condition {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::False,
            1 => Self::Equal,
            2 => Self::Less,
            3 => Self::LessEqual,
            4 => Self::True,
            5 => Self::NotEqual,
            6 => Self::GreaterEqual,
            7 => Self::Greater,
            8 => Self::Zero,
            9 => Self::Nan,
            10 => Self::Infinite,
            11 => Self::InfiniteOrNan,
            12 => Self::NotZero,
            13 => Self::NotNan,
            14 => Self::NotInfinite,
            15 => Self::NotInfiniteOrNan,
            _ => panic!("Invalid condition value: {}", value),
        }
    }
}

impl Condition {
    pub(super) fn check(&self, s: f32, t: f32) -> bool {
        match self {
            Self::False => false,
            Self::Equal => s == t,
            Self::Less => s < t,
            Self::LessEqual => s <= t,
            Self::True => true,
            Self::NotEqual => s != t,
            Self::GreaterEqual => s >= t,
            Self::Greater => s > t,
            Self::Zero => s == 0.0,
            Self::Nan => s.is_nan(),
            Self::Infinite => s.is_infinite(),
            Self::InfiniteOrNan => !s.is_finite(),
            Self::NotZero => s != 0.0,
            Self::NotNan => !s.is_nan(),
            Self::NotInfinite => !s.is_infinite(),
            Self::NotInfiniteOrNan => s.is_finite(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct ControlRegisters([u32; 16]);

impl ControlRegisters {
    const VFPU_PFXS: u32 = 0x000000e4;
    const VFPU_PFXT: u32 = 0x000000e4;
    const VFPU_PFXD: u32 = 0x00000000;
    const VFPU_CC: u32 = 0x0000003f;
    const VFPU_INF4: u32 = 0x00000000;
    const VFPU_RSV5: u32 = 0x00000000;
    const VFPU_RSV6: u32 = 0x00000000;
    const VFPU_REV: u32 = 0x00000000;
    const VFPU_RCX0: u32 = 0x3f800001;
    const VFPU_RCX1: u32 = 0x3f800002;
    const VFPU_RCX2: u32 = 0x3f800004;
    const VFPU_RCX3: u32 = 0x3f800008;
    const VFPU_RCX4: u32 = 0x3f800000;
    const VFPU_RCX5: u32 = 0x3f800000;
    const VFPU_RCX6: u32 = 0x3f800000;
    const VFPU_RCX7: u32 = 0x3f800000;
}

impl Default for ControlRegisters {
    fn default() -> Self {
        Self([
            Self::VFPU_PFXS,
            Self::VFPU_PFXT,
            Self::VFPU_PFXD,
            Self::VFPU_CC,
            Self::VFPU_INF4,
            Self::VFPU_RSV5,
            Self::VFPU_RSV6,
            Self::VFPU_REV,
            Self::VFPU_RCX0,
            Self::VFPU_RCX1,
            Self::VFPU_RCX2,
            Self::VFPU_RCX3,
            Self::VFPU_RCX4,
            Self::VFPU_RCX5,
            Self::VFPU_RCX6,
            Self::VFPU_RCX7,
        ])
    }
}

impl std::ops::Index<usize> for ControlRegisters {
    type Output = u32;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl std::ops::IndexMut<usize> for ControlRegisters {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

#[chapa::bitfield(u8, order = lsb0)]
pub(super) struct RotationControl {
    #[bits(1..=0)]
    pub(super) cos_lane: u8,
    #[bits(3..=2)]
    pub(super) sin_lane: u8,
    #[bits(4)]
    pub(super) negate_sin: bool,
}
