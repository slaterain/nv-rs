use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
enum Kind {
    /// Types 0, 8 and 15.
    Translation,
    /// Types 1, 2, 6, 7, 9 and 14.
    Rotation,
    /// Type 12: the wrapped data is the pointer at `+0x18`.
    Wrapper,
    /// Type 13: the wrapped data is what `00cdf6d0`/`00cdf6c0` (the word at `+0xc`) answers.
    Malleable,
    /// Types 3, 4, 5, 10, 11 and everything above 15.
    Nothing,
}
fn locate_part(
    e: &mut Engine,
    mut data: u32,
    translation_offset: u32,
    rotation_offset: u32,
) -> u32 {
    let mut ty = constraint_type(e, data);
    loop {
        match kind(ty) {
            Kind::Translation => return data.wrapping_add(translation_offset),
            Kind::Rotation => return data.wrapping_add(rotation_offset),
            Kind::Nothing => return DEFAULT_PIVOT,
            Kind::Wrapper => data = e.mem.u32(data.wrapping_add(0x18)),
            Kind::Malleable => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6d0,
                    crate::havok::scalar::constraint_child(e, Ptr::new(data))
                )
                .addr()
            }
        }
        ty = constraint_type(e, data);
    }
}
const DEFAULT_PIVOT: u32 = 0x0126_7e30;
fn constraint_type(e: &mut Engine, data: u32) -> u32 {
    e.vcall(data, 0x20, &args![]).u32()
}
fn kind(constraint_type: u32) -> Kind {
    match constraint_type {
        0 | 8 | 15 => Kind::Translation,
        1 | 2 | 6 | 7 | 9 | 14 => Kind::Rotation,
        12 => Kind::Wrapper,
        13 => Kind::Malleable,
        _ => Kind::Nothing,
    }
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for offset in [0u32, 4, 8, 12] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}
const COPY_ROTATION: u32 = 0x00c6_cd60;
fn reset_to_identity(e: &mut Engine, out: u32) {
    for offset in 0..12u32 {
        e.mem.set_u32(out.wrapping_add(4 * offset), 0);
    }
    e.mem.set_f32(out, 1.0);
    e.mem.set_f32(out.wrapping_add(0x14), 1.0);
    e.mem.set_f32(out.wrapping_add(0x28), 1.0);
    for offset in 0..4u32 {
        e.mem.set_u32(out.wrapping_add(0x30 + 4 * offset), 0);
    }
}
const COLLECTOR_CONSTRUCT: u32 = 0x00cb_fba0;
const COLLECTOR_DESTRUCT: u32 = 0x00cf_a860;
const COLLECTOR_TABLE: [u32; 5] = [
    0x010c_646c,
    0x010c_6460,
    0x010c_644c,
    0x010c_6440,
    0x010c_6434,
];
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
const QUERY_DISTANCE: u32 = 0x0104_da48;
const QUERY_OUTPUT_VTABLE: u32 = 0x010c_476c;
const QUERY_TOLERANCE: u32 = 0x010c_c3b0;
const SPHERE_RADIUS: u32 = 0x0101_3ea4;
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x00cd_8160;
// Typed from 00d84ca0
pub fn locators_follow_both_kinds_of_wrapper(e: &mut Engine, data: u32) -> u32 {
    locate_part(e, data, 0x20, 0x50)
}

// Typed from 00d84dc0
pub fn store_vector_writes_to_the_slot_the_type_selects(
    e: &mut Engine,
    data: u32,
    vector: u32,
    index: u32,
) {
    let mut data = data;
    let mut ty = constraint_type(e, data);
    loop {
        match kind(ty) {
            Kind::Translation => {
                copy_vector(e, vector, data.wrapping_add(index.wrapping_add(2) << 4));
                return;
            }
            Kind::Rotation => {
                copy_vector(e, vector, data.wrapping_add(index << 6).wrapping_add(0x50));
                return;
            }
            Kind::Nothing => return,
            Kind::Wrapper => data = e.mem.u32(data.wrapping_add(0x18)),
            Kind::Malleable => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6c0,
                    crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        Ptr::new(data)
                    )
                )
                .addr()
            }
        }
        ty = constraint_type(e, data);
    }
}

// Typed from 00d84ee0
pub fn frame_reader_starts_from_the_identity_and_copies_a_translation(
    e: &mut Engine,
    data: u32,
    index: u32,
    out: u32,
) {
    let mut data = data;
    reset_to_identity(e, out);
    let mut ty = constraint_type(e, data);
    loop {
        match kind(ty) {
            Kind::Translation => {
                copy_vector(
                    e,
                    data.wrapping_add(index.wrapping_add(2) << 4),
                    out.wrapping_add(0x30),
                );
                return;
            }
            Kind::Rotation => {
                let source = data.wrapping_add(index << 6).wrapping_add(0x20);
                e.call(COPY_ROTATION, &args![out, source]);
                return;
            }
            Kind::Nothing => return,
            Kind::Wrapper => {
                data = e.mem.u32(data.wrapping_add(0x18));
                reset_to_identity(e, out);
            }
            Kind::Malleable => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6d0,
                    crate::havok::scalar::constraint_child(e, Ptr::new(data))
                )
                .addr();
                reset_to_identity(e, out);
            }
        }
        ty = constraint_type(e, data);
    }
}

// Typed from 00d85040
pub fn frame_writer_stores_the_translation_or_calls_the_rotation_copy(
    e: &mut Engine,
    data: u32,
    transform: u32,
    index: u32,
) {
    let mut data = data;
    let mut ty = constraint_type(e, data);
    loop {
        match kind(ty) {
            Kind::Translation => {
                copy_vector(
                    e,
                    transform.wrapping_add(0x30),
                    data.wrapping_add(index.wrapping_add(2) << 4),
                );
                return;
            }
            Kind::Rotation => {
                let target = data.wrapping_add(index << 6).wrapping_add(0x20);
                e.call(COPY_ROTATION, &args![target, transform]);
                return;
            }
            Kind::Nothing => return,
            Kind::Wrapper => data = e.mem.u32(data.wrapping_add(0x18)),
            Kind::Malleable => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6c0,
                    crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        Ptr::new(data)
                    )
                )
                .addr()
            }
        }
        ty = constraint_type(e, data);
    }
}

// Typed from 00d85160
pub fn contact_query_answers_zero_when_nothing_was_found(
    e: &mut Engine,
    world: u32,
    body: u32,
    position: u32,
) -> u32 {
    let radius = x87_quiet_bits(e.mem.u32(SPHERE_RADIUS));
    e.with_stack(0x1a0, |e, frame| {
        let frame = frame.addr();
        e.call(
            SPHERE_SHAPE_CONSTRUCT,
            &args![frame + 0xa0, f32::from_bits(radius)],
        );
        copy_vector(e, position, frame + 0x90);
        let shape_type = e.mem.u32(frame + 0xac);
        for offset in 0..4u32 {
            e.mem.set_u32(frame + 0x60 + 4 * offset, 0);
        }
        e.mem.set_f32(frame + 0x60, 1.0);
        for offset in 0..4u32 {
            e.mem.set_u32(frame + 0x70 + 4 * offset, 0);
        }
        e.mem.set_f32(frame + 0x74, 1.0);
        e.mem.set_u32(frame + 0x28, frame + 0x60);
        for offset in 0..4u32 {
            e.mem.set_u32(frame + 0x80 + 4 * offset, 0);
        }
        e.mem.set_f32(frame + 0x88, 1.0);
        let distance = x87_quiet_bits(e.mem.u32(QUERY_DISTANCE));
        e.mem.set_u32(frame + 0x24, 0xffff_ffff);
        e.mem.set_u32(frame + 0x14, 0xffff_ffff);
        e.mem.set_u32(frame + 0xec, distance);
        e.mem.set_u32(frame + 0xc4, distance);
        let tolerance = x87_quiet_bits(e.mem.u32(QUERY_TOLERANCE));
        e.mem.set_u32(frame + 0x20, frame + 0xa0);
        e.mem.set_u32(frame + 0x2c, 0);
        e.mem.set_u32(frame + 0x10, body);
        e.mem.set_u32(frame + 0x1c, 0);
        e.mem.set_u32(frame + 0xf0, 0);
        let dispatcher = e.mem.u32(world.wrapping_add(0x80));
        let source = e.mem.u32(world.wrapping_add(0x78));
        let table_row = shape_type
            .wrapping_add(0xd)
            .wrapping_shl(5)
            .wrapping_add(e.mem.u32(body.wrapping_add(0xc)));
        e.mem.set_u32(frame + 0x18, DEFAULT_TRANSFORM);
        e.mem.set_u32(frame + 0xc0, QUERY_OUTPUT_VTABLE);
        let selector = u32::from(e.mem.u8(table_row.wrapping_add(dispatcher)));
        let function = e.mem.u32(
            dispatcher
                .wrapping_add(selector.wrapping_mul(5).wrapping_mul(4))
                .wrapping_add(0x9a8),
        );
        for word in 0..0x14u32 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(frame + 0x140 + 4 * word, value);
        }
        e.mem.set_u32(frame + 0x148, tolerance);
        e.call(COLLECTOR_CONSTRUCT, &args![frame + 0x30]);
        e.mem.set_u32(frame + 0x14c, frame + 0x30);
        e.mem.set_u32(frame + 0x30, COLLECTOR_TABLE[0]);
        e.mem.set_u32(frame + 0x38, COLLECTOR_TABLE[1]);
        e.mem.set_u32(frame + 0x3c, COLLECTOR_TABLE[2]);
        e.mem.set_u32(frame + 0x40, COLLECTOR_TABLE[3]);
        e.mem.set_u32(frame + 0x44, COLLECTOR_TABLE[4]);
        e.mem.set_u32(frame + 0x50, 1);
        e.call(
            function,
            &args![frame + 0x20, frame + 0x10, frame + 0x140, frame + 0xc0],
        );
        if e.mem.u32(frame + 0xf0) != 0 {
            let answer = e.mem.u32(frame + 0x11c);
            e.call(COLLECTOR_DESTRUCT, &args![frame + 0x30]);
            answer
        } else {
            e.call(COLLECTOR_DESTRUCT, &args![frame + 0x30]);
            0
        }
    })
}

// Typed from 00d85300
pub fn record_copy_moves_the_word_and_eight_vectors(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let word = e.mem.u16(source);
    e.mem.set_u16(this.addr(), word);
    for offset in (0x10..=0x80u32).step_by(0x10) {
        copy_vector(
            e,
            source.wrapping_add(offset),
            this.addr().wrapping_add(offset),
        );
    }
    this
}
