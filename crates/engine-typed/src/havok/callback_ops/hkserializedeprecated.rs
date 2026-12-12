use engine_core::prelude::*;
fn load_unsupported(e: &mut Engine, result: u32) -> u32 {
    if result != 0 {
        e.mem.set_u32(result, LOAD_RESULT_UNSUPPORTED);
        e.call(
            STRING_PTR_ASSIGN,
            &args![result + 4, INIT_DEPRECATED_MESSAGE],
        );
    }
    0
}
const INIT_DEPRECATED_MESSAGE: u32 = 0x010d_6280;
const LOAD_RESULT_UNSUPPORTED: u32 = 7;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
// Typed from 00dba5d0
pub fn hk_serialize_deprecated_load_old_packfile(
    e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    result: u32,
) -> u32 {
    load_unsupported(e, result)
}

// Typed from 00dba5f0
pub fn hk_serialize_deprecated_load_old_packfile_on_heap(
    e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    result: u32,
) -> u32 {
    load_unsupported(e, result)
}
