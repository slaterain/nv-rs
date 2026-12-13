use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_VTABLE: u32 = 0x010c_9498;
const BASE_CONSTRUCT: u32 = 0x00a7_b2e0;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NAME_STRING: u32 = 0x010c_9488;
const OBJECT_VTABLE: u32 = 0x010c_94a4;
const SET_NAME: u32 = 0x00a5_b950;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const ARRAY_DESTRUCTOR_VTABLE: u32 = 0x010c_9490;
const BASE_DESTRUCT: u32 = 0x00a7_b300;
const RAW_FREE: u32 = 0x00aa_10f0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc1d80
pub fn constructor_sets_the_fields_and_drops_the_name_handle(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x20, 1);
    e.mem.set_u32(object + 0x18, 0);
    e.mem.set_u32(object + 0x1c, 0);
    e.mem.set_u32(object + 0x10, 0);
    e.mem.set_u32(object + 0xc, ARRAY_VTABLE);
    let handle = e.call(FIXED_STRING_CREATE, &args![NAME_STRING]).u32();
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), handle);
        e.call(SET_NAME, &args![this, cell]);
        let handle = e.mem.u32(cell.addr());
        if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
    this
}

// Typed from 00cc1e40
pub fn destructor_body_empties_the_array_under_the_scope_word(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, OBJECT_VTABLE);
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00cc_1cf0,
        crate::havok::object_ops::bhkextradata::remove_all_releases_and_clears_every_entry(
            e,
            Ptr::new(object + 0xc)
        )
    );
    e.mem.set_u32(word, saved);
    e.mem.set_u32(object + 0xc, ARRAY_DESTRUCTOR_VTABLE);
    let data = e.mem.u32(object + 0x10);
    e.call(RAW_FREE, &args![data]);
    e.call(BASE_DESTRUCT, &args![this]);
}
