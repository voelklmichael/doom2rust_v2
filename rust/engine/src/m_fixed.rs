//! 16.16 fixed-point arithmetic: FixedMul/FixedDiv (C: m_fixed.c). The arithmetic lives on `crate::fixed::Fixed`;
//! these wrappers keep the raw-`i32` signatures until callers are converted.
use crate::fixed::Fixed;
use crate::types::*;
pub fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t {
    Fixed(a).mul(Fixed(b)).0
}
pub fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t {
    Fixed(a).div(Fixed(b)).0
}
