use std::fmt;
use std::ops::{Add, AddAssign, Sub};

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Address(pub u32);

impl Address {
    pub const NULL: Self = Self(0);

    pub const fn wrapping_add(self, offset: usize) -> Self {
        Self(self.0.wrapping_add(offset as u32))
    }

    pub const fn align_down(self, alignment: u32) -> Self {
        Self(self.0 & !(alignment - 1))
    }

    pub const fn align_up(self, alignment: u32) -> Self {
        Self(self.0.next_multiple_of(alignment))
    }

    pub const fn physical(self) -> Self {
        Self(self.0 & 0x1FFF_FFFF)
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:#010X}", self.0)
    }
}

impl From<u32> for Address {
    fn from(value: u32) -> Self {
        Address(value)
    }
}

impl From<Address> for u32 {
    fn from(address: Address) -> Self {
        address.0
    }
}

impl From<Address> for usize {
    fn from(address: Address) -> Self {
        address.0 as usize
    }
}

impl Add<u32> for Address {
    type Output = Self;

    fn add(self, offset: u32) -> Self {
        Self(self.0 + offset)
    }
}

impl AddAssign<u32> for Address {
    fn add_assign(&mut self, offset: u32) {
        self.0 += offset;
    }
}

impl Sub for Address {
    type Output = u32;

    fn sub(self, rhs: Self) -> u32 {
        self.0 - rhs.0
    }
}

impl Sub<u32> for Address {
    type Output = Self;

    fn sub(self, offset: u32) -> Self {
        Self(self.0 - offset)
    }
}

impl std::fmt::Debug for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}
