use engine_core::prelude::*;
const BUILT_OBJECT_VTABLE: u32 = 0x010c_b644;
fn copy_vector_global(e: &mut Engine, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(VECTOR_GLOBAL + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const VECTOR_GLOBAL: u32 = 0x0126_7e30;
// Typed from 00cd8820
pub fn the_first_constructor_is_reachable_through_the_uniform_form(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let me = this.addr();
    let from = source.addr();
    e.mem.set_u32(me, BUILT_OBJECT_VTABLE);
    e.mem.set_u16(me + 6, 1);
    for word in 0..0x20 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(me + 0x10 + 4 * word, value);
    }
    e.mem.set_f32(me + 0x90, 0.0);
    e.mem.set_f32(me + 0x94, 0.0);
    for word in 0..4 {
        let value = e.mem.u32(from + 0x30 + 4 * word);
        e.mem.set_u32(me + 0xa0 + 4 * word, value);
    }
    e.mem.set_f32(me + 0xb0, 0.0);
    e.mem.set_u8(me + 0xb4, 0);
    copy_vector_global(e, me + 0xc0);
    copy_vector_global(e, me + 0xd0);
    copy_vector_global(e, me + 0xe0);
    this
}
