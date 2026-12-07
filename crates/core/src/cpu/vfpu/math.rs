#[derive(PartialEq)]
pub struct Vector<const N: usize>(pub [f32; N]);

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

    pub fn swizzle(self, lanes: [u8; 4]) -> Self {
        Self(std::array::from_fn(|index| {
            let lane = lanes[index] as usize;
            debug_assert!(lane < N);
            self.0[lane]
        }))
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

impl<const N: usize> std::ops::Index<usize> for Vector<N> {
    type Output = f32;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const N: usize> std::ops::IndexMut<usize> for Vector<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

#[derive(PartialEq)]
pub struct Matrix<const N: usize>(pub [[f32; N]; N]);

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
pub struct RotationControl {
    #[bits(1..=0)]
    pub cos_lane: u8,
    #[bits(3..=2)]
    pub sin_lane: u8,
    #[bits(4)]
    pub negate_sin: bool,
}
