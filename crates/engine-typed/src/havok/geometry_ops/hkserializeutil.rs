use engine_core::prelude::*;
const TAGFILE_MAGIC_FIRST: u32 = 0xcab0_0d1e;
const TAGFILE_MAGIC_SECOND: u32 = 0xd011_face;
// Typed from 00d483a0
pub fn hk_binary_tagfile_is_binary_magic(e: &mut Engine, out: u32, first: u32, second: u32) -> u32 {
    let native = first == TAGFILE_MAGIC_FIRST && second == TAGFILE_MAGIC_SECOND;
    let swapped =
        first.swap_bytes() == TAGFILE_MAGIC_FIRST && second.swap_bytes() == TAGFILE_MAGIC_SECOND;
    e.mem.set_u8(out, u8::from(native || swapped));
    out
}
