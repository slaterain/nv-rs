use engine_core::prelude::*;
const STRING_APPEND_JOIN: u32 = 0x00d6_1e30;
const STRING_CLEAR: u32 = 0x00d6_1cc0;
const STRING_ASSIGN: u32 = 0x00d6_1c10;
// Typed from 00d61f30
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn clears_then_appends_the_join(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) {
    e.call(STRING_CLEAR, &args![this]);
    e.call(
        STRING_APPEND_JOIN,
        &args![this, first, second, third, fourth, fifth, sixth],
    );
}

// Typed from 00d623a0
pub fn sets_up_inline_storage_and_assigns_the_text(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, at.wrapping_add(0xc));
    e.mem.set_u32(at.wrapping_add(4), 0);
    e.mem.set_u32(at.wrapping_add(8), 0x8000_0080);
    let word = e.mem.u32(source.addr());
    e.call(STRING_ASSIGN, &args![this, word & 0xffff_fffe]);
    this
}
