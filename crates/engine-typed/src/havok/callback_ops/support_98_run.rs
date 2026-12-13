use engine_core::prelude::*;
const MAP_FIND_KEY: u32 = 0x00cb_18f0;
const RETARGET_CLASS_INPLACE: u32 = 0x00dc_1960;
// Typed from 00dc1bb0
pub fn run(e: &mut Engine, this: u32, key: u32, map: u32, extra: u32) {
    let found = e.call(MAP_FIND_KEY, &args![map, key]).i32();
    if found > e.mem.i32(map + 8) {
        e.call(RETARGET_CLASS_INPLACE, &args![key, this, map, extra]);
    }
}
