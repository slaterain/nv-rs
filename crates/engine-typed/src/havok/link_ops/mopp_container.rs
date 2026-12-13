use engine_core::prelude::*;
// Typed from 00cc9d70
/// The tail jump preserves every stack word following the receiver.
pub fn child_container(e: &mut Engine, words: &[u32]) -> Ret {
    let child = e.mem.u32(words[0].wrapping_add(0x34));
    e.vcall(child, 0x10, &words[1..])
}
