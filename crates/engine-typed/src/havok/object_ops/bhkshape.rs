use super::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SHAPE_COUNT: u32 = 0x0126_80f8;
const SHAPE_VTABLE: u32 = 0x0103_0bf4;
const ENTRY_TABLE: u32 = 0x011b_09d8;
const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
const COMPUTE_SHAPE_VOLUME_MASS_PROPERTIES: u32 = 0x00cf_0690;
const CLASS_RTTI: u32 = 0x0126_8100;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_FORMATTED: u32 = 0x00a7_d4d0;
const MATERIAL_FORMAT: u32 = 0x010c_59cc;
const MATERIAL_MASK: u32 = 0x1f;
const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}
const SCOPE_WORD: u32 = 0x2b4;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00c84c50
pub fn bhk_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(SHAPE_COUNT);
    e.mem.set_u32(SHAPE_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c8_77b0,
        crate::havok::object_ops::bhkserializable::bhk_serializable_destructor(e, this.cast())
    );
}

// Typed from 00c84cd0
pub fn copies_the_indexed_twelve_byte_entry(e: &mut Engine, index: u32, out: Ptr) {
    let entry = ENTRY_TABLE.wrapping_add(index.wrapping_mul(3).wrapping_mul(4));
    for word in 0..3 {
        let value = e.mem.u32(entry.wrapping_add(4 * word));
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
}

// Typed from 00c84e50
pub fn bhk_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    if this.addr() != 0 {
        let object = e.mem.u32(this.addr() + 8);
        if object != 0 {
            let owner = if flag & 0xff != 0 { this.addr() } else { 0 };
            e.mem.set_u32(object + 8, owner);
        }
    }
    e.call(REF_OBJECT_LINK, &args![this, flag]);
}

// Typed from 00c84e80
pub fn bhk_shape_calc_mass(e: &mut Engine, this: Ptr, properties: Ptr) -> bool {
    if this.addr() == 0 {
        return true;
    }
    let object = e.mem.u32(this.addr() + 8);
    if object == 0 {
        return true;
    }
    let volume = x87_quiet(e.mem.f32(properties.addr() + 4));
    e.call(
        COMPUTE_SHAPE_VOLUME_MASS_PROPERTIES,
        &args![object, volume.to_bits(), properties],
    );
    false
}

// Typed from 00c851c0
pub fn bhk_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    e.call(SERIALIZABLE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    let material = e.mem.u32(this.addr() + 0x10) & MATERIAL_MASK;
    let text = e
        .call(
            GET_VIEWER_STRING_FORMATTED,
            &args![MATERIAL_FORMAT, material],
        )
        .u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}
