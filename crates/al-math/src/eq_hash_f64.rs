#[repr(C)]
#[cfg_attr(feature = "gpu", derive(bytemuck::Pod, bytemuck::Zeroable))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Default, Copy, Clone)]
pub struct EqHashf64(f64);

impl EqHashf64 {
    pub const ZERO: Self = EqHashf64(0.);
    pub const ONE: Self = EqHashf64(1.);
    pub const INFINITY: Self = EqHashf64(f64::INFINITY);

    pub fn new(value: f64) -> Self {
        Self(value)
    }

    pub fn inner(&self) -> f64 {
        self.0
    }

    pub fn replace(&mut self, value: f64) -> f64 {
        let tmp = self.0;
        self.0 = value;
        tmp
    }

    fn normalize(&self) -> f64 {
        if self.0 == 0.0 {
            0.0
        } else if self.0.is_nan() {
            f64::NAN
        } else {
            self.0
        }
    }
}

impl std::fmt::Display for EqHashf64 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl PartialEq for EqHashf64 {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 || (self.0.is_nan() && other.0.is_nan())
    }
}
impl PartialEq<f64> for EqHashf64 {
    fn eq(&self, other: &f64) -> bool {
        self.0 == *other || (self.0.is_nan() && other.is_nan())
    }
}
impl PartialEq<EqHashf64> for f64 {
    fn eq(&self, other: &EqHashf64) -> bool {
        *self == other.0 || (self.is_nan() && other.0.is_nan())
    }
}
impl Eq for EqHashf64 {}

impl PartialOrd for EqHashf64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialOrd<f64> for EqHashf64 {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&EqHashf64(*other)))
    }
}
impl PartialOrd<EqHashf64> for f64 {
    fn partial_cmp(&self, other: &EqHashf64) -> Option<std::cmp::Ordering> {
        Some(EqHashf64(*self).cmp(other))
    }
}
impl Ord for EqHashf64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.normalize().total_cmp(&other.normalize())
    }
}

impl std::hash::Hash for EqHashf64 {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.normalize().to_bits().hash(state);
    }
}

impl From<f64> for EqHashf64 {
    fn from(value: f64) -> Self {
        Self(value)
    }
}
impl From<EqHashf64> for f64 {
    fn from(value: EqHashf64) -> f64 {
        value.0
    }
}
impl std::str::FromStr for EqHashf64 {
    type Err = std::num::ParseFloatError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<f64>().map(EqHashf64)
    }
}

impl std::ops::Deref for EqHashf64 {
    type Target = f64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl AsRef<f64> for EqHashf64 {
    fn as_ref(&self) -> &f64 {
        &self.0
    }
}
impl AsMut<f64> for EqHashf64 {
    fn as_mut(&mut self) -> &mut f64 {
        &mut self.0
    }
}

impl std::ops::Neg for EqHashf64 {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl std::iter::Sum for EqHashf64 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        EqHashf64(iter.map(|x| x.0).sum())
    }
}
impl<'a> std::iter::Sum<&'a EqHashf64> for EqHashf64 {
    fn sum<I: Iterator<Item = &'a EqHashf64>>(iter: I) -> Self {
        EqHashf64(iter.map(|x| x.0).sum())
    }
}
impl std::iter::Product for EqHashf64 {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        EqHashf64(iter.map(|x| x.0).product())
    }
}
impl<'a> std::iter::Product<&'a EqHashf64> for EqHashf64 {
    fn product<I: Iterator<Item = &'a EqHashf64>>(iter: I) -> Self {
        EqHashf64(iter.map(|x| x.0).product())
    }
}

macro_rules! impl_f64_rhs_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<f64> for EqHashf64 {
            type Output = EqHashf64;
            fn $method(self, rhs: f64) -> EqHashf64 {
                EqHashf64(self.0 $op rhs)
            }
        }
    };
}
macro_rules! impl_f64_lhs_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<EqHashf64> for f64 {
            type Output = EqHashf64;
            fn $method(self, rhs: EqHashf64) -> EqHashf64 {
                EqHashf64(self $op rhs.0)
            }
        }
    };
}
macro_rules! impl_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for EqHashf64 {
            type Output = EqHashf64;
            fn $method(self, rhs: Self) -> EqHashf64 {
                EqHashf64(self.0 $op rhs.0)
            }
        }
    };
}
macro_rules! impl_all_arith {
    ($trait:ident, $method:ident, $op:tt) => {
        impl_arith!($trait, $method, $op);
        impl_f64_rhs_arith!($trait, $method, $op);
        impl_f64_lhs_arith!($trait, $method, $op);
    };
}

impl_all_arith!(Add, add, +);
impl_all_arith!(Sub, sub, -);
impl_all_arith!(Mul, mul, *);
impl_all_arith!(Div, div, /);
impl_all_arith!(Rem, rem, %);

macro_rules! impl_f64_rhs_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<f64> for EqHashf64 {
            fn $method(&mut self, rhs: f64) {
                self.0 = self.0 $op rhs;
            }
        }
    };
}
macro_rules! impl_f64_lhs_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait<EqHashf64> for f64 {
            fn $method(&mut self, rhs: EqHashf64) {
                *self = *self $op rhs.0;
            }
        }
    };
}
macro_rules! impl_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl std::ops::$trait for EqHashf64 {
            fn $method(&mut self, rhs: Self) {
                self.0 = self.0 $op rhs.0;
            }
        }
    };
}
macro_rules! impl_all_arith_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl_f64_rhs_arith_assign!($trait, $method, $op);
        impl_f64_lhs_arith_assign!($trait, $method, $op);
        impl_arith_assign!($trait, $method, $op);
    };
}

impl_all_arith_assign!(AddAssign, add_assign, +);
impl_all_arith_assign!(SubAssign, sub_assign, -);
impl_all_arith_assign!(MulAssign, mul_assign, *);
impl_all_arith_assign!(DivAssign, div_assign, /);
impl_all_arith_assign!(RemAssign, rem_assign, %);
