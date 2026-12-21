#![forbid(unsafe_code)]
use crate::types::*;
pub fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t {
    return (a as int64_t * b as int64_t >> FRACBITS) as fixed_t;
}
pub fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t {
    if a.wrapping_abs() >> 14 >= b.wrapping_abs() {
        return if a ^ b < 0 {
            INT_MIN
        } else {
            INT_MAX
        };
    } else {
        let mut result: int64_t = 0;
        result = ((a as int64_t) << 16) / b as int64_t;
        return result as fixed_t;
    };
}
