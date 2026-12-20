use crate::types::*;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn FixedMul(mut a: fixed_t, mut b: fixed_t) -> fixed_t {
    return (a as int64_t * b as int64_t >> FRACBITS) as fixed_t;
}
#[no_mangle]
pub unsafe extern "C" fn FixedDiv(mut a: fixed_t, mut b: fixed_t) -> fixed_t {
    if abs(a as ::core::ffi::c_int) >> 14 as ::core::ffi::c_int >= abs(b as ::core::ffi::c_int) {
        return if a ^ b < 0 as ::core::ffi::c_int {
            INT_MIN
        } else {
            INT_MAX
        };
    } else {
        let mut result: int64_t = 0;
        result = ((a as int64_t) << 16 as ::core::ffi::c_int) / b as int64_t;
        return result as fixed_t;
    };
}
