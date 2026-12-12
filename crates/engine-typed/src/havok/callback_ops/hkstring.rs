use engine_core::prelude::*;
const CRT_MEMCPY: u32 = 0x00ec_44d0;
const CRT_MEMMOVE: u32 = 0x00ec_7230;
const CRT_MEMSET: u32 = 0x00ec_61c0;
// Typed from 00cb1260
pub fn hk_string_mem_cpy(e: &mut Engine, destination: Ptr, source: Ptr, size: u32) -> Ptr {
    e.call(CRT_MEMCPY, &args![destination, source, size]).ptr()
}

// Typed from 00cb1270
pub fn hk_string_mem_move(e: &mut Engine, destination: Ptr, source: Ptr, size: u32) -> Ptr {
    e.call(CRT_MEMMOVE, &args![destination, source, size]).ptr()
}

// Typed from 00cb1280
pub fn hk_string_mem_set(e: &mut Engine, destination: Ptr, value: i32, size: u32) -> Ptr {
    e.call(CRT_MEMSET, &args![destination, value, size]).ptr()
}
