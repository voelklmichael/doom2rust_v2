#![forbid(unsafe_code)]
use crate::types::*;
pub fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t {
    return (a as i64 * b as i64 >> FRACBITS) as fixed_t;
}
pub fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t {
    if a.wrapping_abs() >> 14 >= b.wrapping_abs() {
        return if a ^ b < 0 {
            INT_MIN
        } else {
            INT_MAX
        };
    } else {
        let mut result: i64 = 0;
        result = ((a as i64) << 16) / b as i64;
        return result as fixed_t;
    };
}
