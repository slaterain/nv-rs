use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn copy_16(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
// Typed from 00df6550
pub fn hk_simple_localframe_set_group(e: &mut Engine, this: Ptr, group: Ptr) {
    if group.addr() != 0 {
        e.call(ADD_REFERENCE, &args![group]);
    }
    let old = e.mem.u32(this.addr() + 0x60);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(this.addr() + 0x60, group.addr());
}

// Typed from 00df6580
pub fn hk_simple_localframe_set_local_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    for column in 0..4 {
        copy_16(
            e,
            this.addr() + 0x10 + 0x10 * column,
            transform.addr().wrapping_add(0x10 * column),
        );
    }
}

// Typed from 00df6710
pub fn the_world_position_applies_each_ancestors_transform(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
) {
    e.vcall(this.addr(), 0x14, &args![position]);
    let mut frame = e.vcall(this.addr(), 0x20, &args![]).u32();
    if frame != 0 {
        e.with_stack(0x40, |e, transform| {
            while frame != 0 {
                e.vcall(frame, 0xc, &args![transform]);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(e, position, transform, position)
                );
                frame = e.vcall(frame, 0x20, &args![]).u32();
            }
        });
    }
}

// Typed from 00df6770
pub fn copies_the_translation_column_of_the_local_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0x40, |e, transform| {
        e.vcall(this.addr(), 0xc, &args![transform]);
        copy_16(e, out.addr(), transform.addr() + 0x30);
    });
}
