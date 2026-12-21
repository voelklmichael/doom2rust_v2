//! 16.16 fixed-point arithmetic: FixedMul/FixedDiv (C: m_fixed.c).
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t {
    ((a as i64 * b as i64) >> FRACBITS) as fixed_t
}
pub fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t {
    if a.wrapping_abs() >> 14 >= b.wrapping_abs() {
        if a ^ b < 0 {
            INT_MIN
        } else {
            INT_MAX
        }
    } else {
        let result: i64 = ((a as i64) << 16) / b as i64;
        result as fixed_t
    }
}
