use engine_core::prelude::*;
const CRT_STRNCPY: u32 = 0x00ec_c7b0;
const CRT_STRTOUL: u32 = 0x00ec_8d33;
const CRT_STRSTR: u32 = 0x00ec_7750;
const CRT_STRCHR: u32 = 0x00ec_7690;
// Typed from 00cb10b0
pub fn hk_string_str_ncpy(e: &mut Engine, destination: Ptr, source: Ptr, count: u32) -> Ptr {
    if count == 0 {
        return Ptr::NULL;
    }
    e.call(CRT_STRNCPY, &args![destination, source, count])
        .ptr()
}

// Typed from 00cb10f0
pub fn hk_string_atoi(e: &mut Engine, text: Ptr, base: i32) -> i32 {
    e.call(CRT_STRTOUL, &args![text, 0u32, base]).i32()
}

// Typed from 00cb1130
pub fn hk_string_str_str(e: &mut Engine, text: Ptr, pattern: Ptr) -> Ptr {
    e.call(CRT_STRSTR, &args![text, pattern]).ptr()
}

// Typed from 00cb1140
pub fn hk_string_str_chr(e: &mut Engine, text: Ptr, character: i32) -> Ptr {
    e.call(CRT_STRCHR, &args![text, character]).ptr()
}
