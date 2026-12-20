use crate::types::*;
use crate::src::game::{GameState};
use crate::src::m_argv::{M_CheckParm};
use crate::src::w_file_stdc::{stdc_wad_file};
static mut wad_file_classes: [*mut wad_file_class_t; 1] =
    unsafe { [&raw const stdc_wad_file as *mut wad_file_class_t] };
#[no_mangle]
pub unsafe extern "C" fn W_OpenFile(g: &mut GameState, mut path: *mut ::core::ffi::c_char) -> *mut wad_file_t {
    let mut result: *mut wad_file_t = ::core::ptr::null_mut::<wad_file_t>();
    let mut i: ::core::ffi::c_int = 0;
    if M_CheckParm(g, 
        b"-mmap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) == 0
    {
        return stdc_wad_file.OpenFile.expect("non-null function pointer")(g, path);
    }
    result = ::core::ptr::null_mut::<wad_file_t>();
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[*mut wad_file_class_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut wad_file_class_t>() as usize)
    {
        result = (*wad_file_classes[i as usize])
            .OpenFile
            .expect("non-null function pointer")(g, path);
        if !result.is_null() {
            break;
        }
        i += 1;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn W_CloseFile(g: &mut GameState, mut wad: *mut wad_file_t) {
    (*(*wad).file_class)
        .CloseFile
        .expect("non-null function pointer")(g, wad);
}
#[no_mangle]
pub unsafe extern "C" fn W_Read(g: &mut GameState, 
    mut wad: *mut wad_file_t,
    mut offset: ::core::ffi::c_uint,
    mut buffer: *mut ::core::ffi::c_void,
    mut buffer_len: size_t,
) -> size_t {
    return (*(*wad).file_class)
        .Read
        .expect("non-null function pointer")(g, wad, offset, buffer, buffer_len);
}
