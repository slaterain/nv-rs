use engine_core::prelude::*;
fn map_letters(e: &mut Engine, text: Ptr, convert: fn(&u8) -> u8) {
    let mut i = 0i32;
    while i < e.mem.i32(text.addr().wrapping_add(4)).wrapping_sub(1) {
        let at = e.mem.u32(text.addr()).wrapping_add(i as u32);
        e.mem.set_u8(at, convert(&e.mem.u8(at)));
        i += 1;
    }
}
// Typed from 00d61890
pub fn lowercase(e: &mut Engine, text: Ptr) {
    map_letters(e, text, u8::to_ascii_lowercase);
}
// Typed from 00d618d0
pub fn uppercase(e: &mut Engine, text: Ptr) {
    map_letters(e, text, u8::to_ascii_uppercase);
}
