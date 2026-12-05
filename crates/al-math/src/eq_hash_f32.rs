#[repr(C)]
#[cfg_attr(feature = "gpu", derive(bytemuck::Pod, bytemuck::Zeroable))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Default, Copy, Clone)]
pub struct EqHashf32(f32);

impl EqHashf32 {
    pub const ZERO: Self = EqHashf32(0.);
    pub const ONE: Self = EqHashf32(1.);
    pub const INFINITY: Self = EqHashf32(f32::INFINITY);

    pub fn new(value: f32) -> Self {
        Self(value)
    }

    pub fn inner(&self) -> f32 {
        self.0
    }

    pub fn replace(&mut self, value: f32) -> f32 {
        let tmp = self.0;
        self.0 = value;
        tmp
    }

    fn normalize(&self) -> f32 {
        if self.0 == 0.0 {
            0.0
        } else if self.0.is_nan() {
            f32::NAN
        } else {
            self.0
        }
    }
}

impl std::fmt::Display for EqHashf32 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl PartialEq for EqHashf32 {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 || (self.0.is_nan() && other.0.is_nan())
    }
}
impl PartialEq<f32> for EqHashf32 {
    fn eq(&self, other: &f32) -> bool {
        self.0 == *other || (self.0.is_nan() && other.is_nan())
    }
}
impl PartialEq<EqHashf32> for f32 {
    fn eq(&self, other: &EqHashf32) -> bool {
        *self == other.0 || (self.is_nan() && other.0.is_nan())
    }
}
impl Eq for EqHashf32 {}

impl PartialOrd for EqHashf32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialOrd<f32> for EqHashf32 {
    fn partial_cmp(&self, other: &f32) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&EqHashf32(*other)))
    }
}
impl PartialOrd<EqHashf32> for f32 {
    fn partial_cmp(&self, other: &EqHashf32) -> Option<std::cmp::Ordering> {
        Some(EqHashf32(*self).cmp(other))
    }
}
impl Ord for EqHashf32 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.normalize().total_cmp(&other.normalize())
    }
}

impl std::hash::Hash for EqHashf32 {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.normalize().to_bits().hash(state);
    }
}

impl From<f32> for EqHashf32 {
    fn from(value: f32) -> Self {
        Self(value)
    }
}
impl From<EqHashf32> for f32 {
    fn from(value: EqHashf32) -> f32 {
        value.0
    }
}
impl std::str::FromStr for EqHashf32 {
    type Err = std::num::ParseFloatError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<f32>().map(EqHashf32)
    }
}

impl std::ops::Deref for EqHashf32 {
    type Target = f32;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl AsRef<f32> for EqHashf32 {
    fn as_ref(&self) -> &f32 {
        &self.0
    }
}
impl AsMut<f32> for EqHashf32 {
    fn as_mut(&mut self) -> &mut f32 {
        &mut self.0
    }
}

impl std::ops::Neg for EqHashf32 {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl std::iter::Sum for EqHashf32 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        EqHashf32(iter.map(|x| x.0).sum())
    }
}
impl<'a> std::iter::Sum<&'a EqHashf32> for EqHashf32 {
    fn sum<I: Iterator<Item = &'a EqHashf32>>(iter: I) -> Self {
        EqHashf32(iter.map(|x| x.0).sum())
    }
}
impl std::iter::Product for EqHashf32 {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        EqHashf32(iter.map(|x| x.0).product())
    }
}
impl<'a> std::iter::Product<&'a EqHashf32> for EqHashf32 {
    fn product<I: Iterator<Item = &'a EqHashf32>>(iter: I) -> Self {
        EqHashf32(iter.map(|x| x.0).product())
    }
}

macro_rules! impl_f32_rhs_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<f32> for EqHashf32 {
            type Output = EqHashf32;
            fn $method(self, rhs: f32) -> EqHashf32 {
                EqHashf32(self.0 $op rhs)
            }
        }
    };
}
macro_rules! impl_f32_lhs_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<EqHashf32> for f32 {
            type Output = EqHashf32;
            fn $method(self, rhs: EqHashf32) -> EqHashf32 {
                EqHashf32(self $op rhs.0)
            }
        }
    };
}
macro_rules! impl_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for EqHashf32 {
            type Output = EqHashf32;
            fn $method(self, rhs: Self) -> EqHashf32 {
                EqHashf32(self.0 $op rhs.0)
            }
        }
    };
}
macro_rules! impl_all_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl_arith!($trait, $method, $op);
        impl_f32_rhs_arith!($trait, $method, $op);
        impl_f32_lhs_arith!($trait, $method, $op);
    };
}

impl_all_arith!(Add, add, +);
impl_all_arith!(Sub, sub, -);
impl_all_arith!(Mul, mul, *);
impl_all_arith!(Div, div, /);
impl_all_arith!(Rem, rem, %);

macro_rules! impl_f32_rhs_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<f32> for EqHashf32 {
            fn $method(&mut self, rhs: f32) {
                self.0 = self.0 $op rhs;
            }
        }
    };
}
macro_rules! impl_f32_lhs_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<EqHashf32> for f32 {
            fn $method(&mut self, rhs: EqHashf32) {
                *self = *self $op rhs.0;
            }
        }
    };
}
macro_rules! impl_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for EqHashf32 {
            fn $method(&mut self, rhs: Self) {
                self.0 = self.0 $op rhs.0;
            }
        }
    };
}
macro_rules! impl_all_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl_f32_rhs_arith_assign!($trait, $method, $op);
        impl_f32_lhs_arith_assign!($trait, $method, $op);
        impl_arith_assign!($trait, $method, $op);
    };
}

impl_all_arith_assign!(AddAssign, add_assign, +);
impl_all_arith_assign!(SubAssign, sub_assign, -);
impl_all_arith_assign!(MulAssign, mul_assign, *);
impl_all_arith_assign!(DivAssign, div_assign, /);
impl_all_arith_assign!(RemAssign, rem_assign, %);
