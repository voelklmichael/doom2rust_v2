//! `Fixed` (16.16 fixed point, C `Fixed`) and `Angle` (binary angle, C `Angle`) newtypes.
//! Arithmetic wraps like the C code does on 32-bit ints.
use core::ops::{Add, AddAssign, Div, Mul, Neg, Shl, Shr, Sub, SubAssign};
use serde::{Deserialize, Serialize};

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: Fixed = Fixed(1 << FRACBITS);

#[derive(
    Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize,
)]
pub struct Fixed(pub i32);

impl Fixed {
    pub const ZERO: Fixed = Fixed(0);
    pub const MIN: Fixed = Fixed(i32::MIN);
    pub const MAX: Fixed = Fixed(i32::MAX);
    /// Whole-unit value `n * FRACUNIT`.
    pub const fn from_int(n: i32) -> Fixed {
        Fixed(n << FRACBITS)
    }
    /// A coordinate or height as the map stores it, in whole units.
    pub const fn from_map(n: i16) -> Fixed {
        Fixed((n as i32) << FRACBITS)
    }
    /// Integer part (rounded towards minus infinity).
    pub const fn to_int(self) -> i32 {
        self.0 >> FRACBITS
    }
    pub const fn abs(self) -> Fixed {
        Fixed(self.0.wrapping_abs())
    }
}
impl Add for Fixed {
    type Output = Fixed;
    fn add(self, o: Fixed) -> Fixed {
        Fixed(self.0.wrapping_add(o.0))
    }
}
impl Sub for Fixed {
    type Output = Fixed;
    fn sub(self, o: Fixed) -> Fixed {
        Fixed(self.0.wrapping_sub(o.0))
    }
}
impl Neg for Fixed {
    type Output = Fixed;
    fn neg(self) -> Fixed {
        Fixed(self.0.wrapping_neg())
    }
}
impl AddAssign for Fixed {
    fn add_assign(&mut self, o: Fixed) {
        *self = *self + o
    }
}
impl SubAssign for Fixed {
    fn sub_assign(&mut self, o: Fixed) {
        *self = *self - o
    }
}
/// `FixedMul`: 16.16 times 16.16.
impl Mul for Fixed {
    type Output = Fixed;
    fn mul(self, o: Fixed) -> Fixed {
        Fixed(((self.0 as i64 * o.0 as i64) >> FRACBITS) as i32)
    }
}
/// `FixedDiv`: 16.16 over 16.16, saturating on overflow.
impl Div for Fixed {
    type Output = Fixed;
    fn div(self, o: Fixed) -> Fixed {
        let (a, b) = (self.0, o.0);
        if a.wrapping_abs() >> 14 >= b.wrapping_abs() {
            if a ^ b < 0 {
                Fixed::MIN
            } else {
                Fixed::MAX
            }
        } else {
            Fixed((((a as i64) << 16) / b as i64) as i32)
        }
    }
}
/// Scaling by a plain integer.
impl Mul<i32> for Fixed {
    type Output = Fixed;
    fn mul(self, n: i32) -> Fixed {
        Fixed(self.0.wrapping_mul(n))
    }
}
impl Div<i32> for Fixed {
    type Output = Fixed;
    fn div(self, n: i32) -> Fixed {
        Fixed(self.0 / n)
    }
}
impl Shl<i32> for Fixed {
    type Output = Fixed;
    fn shl(self, n: i32) -> Fixed {
        Fixed(self.0 << n)
    }
}
/// `x >> n` as in C: the result is a plain integer (`>> FRACBITS` is the integer part). Use `sar` to stay fixed-point.
impl Shr<i32> for Fixed {
    type Output = i32;
    fn shr(self, n: i32) -> i32 {
        self.0 >> n
    }
}
impl Fixed {
    /// Arithmetic shift right keeping the fixed-point type (e.g. halving a height).
    pub const fn sar(self, n: i32) -> Fixed {
        Fixed(self.0 >> n)
    }
}

#[derive(
    Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize,
)]
pub struct Angle(pub u32);

impl Add for Angle {
    type Output = Angle;
    fn add(self, o: Angle) -> Angle {
        Angle(self.0.wrapping_add(o.0))
    }
}
impl Sub for Angle {
    type Output = Angle;
    fn sub(self, o: Angle) -> Angle {
        Angle(self.0.wrapping_sub(o.0))
    }
}
impl Neg for Angle {
    type Output = Angle;
    fn neg(self) -> Angle {
        Angle(self.0.wrapping_neg())
    }
}
impl AddAssign for Angle {
    fn add_assign(&mut self, o: Angle) {
        *self = *self + o
    }
}
impl SubAssign for Angle {
    fn sub_assign(&mut self, o: Angle) {
        *self = *self - o
    }
}
impl Shr<i32> for Angle {
    type Output = u32;
    fn shr(self, n: i32) -> u32 {
        self.0 >> n
    }
}
impl core::ops::BitAnd<u32> for Angle {
    type Output = Angle;
    fn bitand(self, m: u32) -> Angle {
        Angle(self.0 & m)
    }
}
impl core::ops::BitAndAssign<u32> for Angle {
    fn bitand_assign(&mut self, m: u32) {
        self.0 &= m
    }
}
impl Angle {
    pub const fn wrapping_add(self, o: Angle) -> Angle {
        Angle(self.0.wrapping_add(o.0))
    }
    pub const fn wrapping_sub(self, o: Angle) -> Angle {
        Angle(self.0.wrapping_sub(o.0))
    }
    /// Index into the fine sine/cosine tables (`angle.fine()`).
    pub const fn fine(self) -> usize {
        (self.0 >> 19) as usize
    }
    /// Raw bits reinterpreted as a signed offset (C: `(int)angle`).
    pub const fn signed(self) -> i32 {
        self.0 as i32
    }
}
impl core::ops::Mul<u32> for Angle {
    type Output = Angle;
    fn mul(self, n: u32) -> Angle {
        Angle(self.0.wrapping_mul(n))
    }
}
impl core::ops::Div<u32> for Angle {
    type Output = Angle;
    fn div(self, n: u32) -> Angle {
        Angle(self.0 / n)
    }
}
impl Angle {
    pub const fn wrapping_mul(self, o: Angle) -> Angle {
        Angle(self.0.wrapping_mul(o.0))
    }
}
impl Angle {
    pub const fn wrapping_neg(self) -> Angle {
        Angle(self.0.wrapping_neg())
    }
}
impl Angle {
    /// `finesine[angle >> ANGLETOFINESHIFT]`.
    pub fn sin(self) -> Fixed {
        crate::tables::FINESINE[self.fine()]
    }
    /// `finecosine[angle >> ANGLETOFINESHIFT]` (C's `finecosine` is `&finesine[FINEANGLES / 4]`).
    pub fn cos(self) -> Fixed {
        crate::tables::FINESINE[2048 + self.fine()]
    }
}
impl Mul<Fixed> for i32 {
    type Output = Fixed;
    fn mul(self, f: Fixed) -> Fixed {
        f * self
    }
}
impl core::ops::MulAssign<i32> for Fixed {
    fn mul_assign(&mut self, n: i32) {
        *self = *self * n
    }
}
impl core::ops::ShrAssign<i32> for Fixed {
    fn shr_assign(&mut self, n: i32) {
        *self = self.sar(n)
    }
}
impl core::ops::ShlAssign<i32> for Fixed {
    fn shl_assign(&mut self, n: i32) {
        *self = *self << n
    }
}
impl Fixed {
    pub const fn wrapping_abs(self) -> Fixed {
        Fixed(self.0.wrapping_abs())
    }
    pub const fn wrapping_add(self, o: Fixed) -> Fixed {
        Fixed(self.0.wrapping_add(o.0))
    }
    pub const fn wrapping_sub(self, o: Fixed) -> Fixed {
        Fixed(self.0.wrapping_sub(o.0))
    }
    pub const fn wrapping_mul(self, n: i32) -> Fixed {
        Fixed(self.0.wrapping_mul(n))
    }
}
impl core::ops::Rem<i32> for Fixed {
    type Output = Fixed;
    fn rem(self, n: i32) -> Fixed {
        Fixed(self.0 % n)
    }
}
impl core::ops::BitAnd<i32> for Fixed {
    type Output = Fixed;
    fn bitand(self, m: i32) -> Fixed {
        Fixed(self.0 & m)
    }
}
impl core::ops::BitAnd for Fixed {
    type Output = Fixed;
    fn bitand(self, m: Fixed) -> Fixed {
        Fixed(self.0 & m.0)
    }
}
impl core::ops::BitXor for Fixed {
    type Output = Fixed;
    fn bitxor(self, m: Fixed) -> Fixed {
        Fixed(self.0 ^ m.0)
    }
}
impl core::ops::DivAssign<i32> for Fixed {
    fn div_assign(&mut self, n: i32) {
        *self = *self / n
    }
}
impl core::fmt::LowerHex for Fixed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::LowerHex::fmt(&self.0, f)
    }
}
