use engine_core::prelude::*;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const SHAPE_BASE_CONSTRUCT: u32 = 0x004b_5120;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const ADDRESS_FORMAT: u32 = 0x010c_54b0;
const ADDRESS_NAME: u32 = 0x010c_5bf4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const REFERENCE_COUNT_NAME: u32 = 0x010c_5be8;
const REF_OBJECT_RTTI: u32 = 0x0126_8160;
const SPRINTF_BOUNDED: u32 = 0x0040_6d00;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const SCOPE_WORD: u32 = 0x2b4;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 0056e6f0
pub fn shape_constructor_runs_the_base_stores_the_vtable_and_counts(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    e.call(SHAPE_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_SHAPE);
    e.mem.set_u32(this.addr() + 0x10, 0);
    let count: u32 = e.global(COUNT_SHAPE);
    e.set_global(COUNT_SHAPE, count.wrapping_add(1));
    this
}

// Typed from 00c87c50
pub fn bhk_ref_object_set_hk_object(e: &mut Engine, this: Ptr, object: u32) {
    if e.mem.u32(this.addr() + 8) == object {
        return;
    }
    e.vcall(this.addr(), 0x90, &args![0u32]);
    e.mem.set_u32(this.addr() + 8, object);
    e.vcall(this.addr(), 0x90, &args![1u32]);
}

// Typed from 00c87de0
pub fn bhk_ref_object_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let rtti = e.global::<u32>(REF_OBJECT_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![rtti]).u32();
    push_viewer_string(e, strings, text);
    let object = e.mem.u32(this.addr() + 8);
    e.with_stack(0x20, |e, buffer| {
        e.call(
            SPRINTF_BOUNDED,
            &args![buffer, 0x20u32, ADDRESS_FORMAT, object],
        );
        let text = e
            .call(NI_GET_VIEWER_STRING_TEXT, &args![ADDRESS_NAME, buffer])
            .u32();
        push_viewer_string(e, strings, text);
    });
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        let count = i32::from(e.mem.i16(object + 6));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_INT,
                &args![REFERENCE_COUNT_NAME, count],
            )
            .u32();
        push_viewer_string(e, strings, text);
    }
    e.mem.set_u32(word, saved);
}
