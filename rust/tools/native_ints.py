#!/usr/bin/env python3
"""Replace ::core::ffi::c_* aliases with native Rust types; literal `N as i32` -> `N`."""
import re,sys,glob
M={'c_int':'i32','c_uint':'u32','c_short':'i16','c_ushort':'u16','c_uchar':'u8','c_char':'i8','c_schar':'i8',
 'c_long':'i64','c_ulong':'u64','c_longlong':'i64','c_ulonglong':'u64','c_double':'f64','c_float':'f32'}
pat=re.compile(r'::core::ffi::(%s)\b'%'|'.join(M))
for f in glob.glob('**/*.rs',recursive=True):
    s=open(f).read();o=s
    s=pat.sub(lambda m:M[m.group(1)],s)
    if s!=o: open(f,'w').write(s)
