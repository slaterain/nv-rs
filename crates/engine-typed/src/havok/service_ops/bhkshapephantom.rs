use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_VECTOR3: u32 = 0x0045_8620;
const MATRIX_FROM_TRANSFORM: u32 = 0x0062_4b10;
const MATRIX_SIZE: u32 = 0x24;
const TRANSFORM_SIZE: u32 = 0x40;
const COPY_VECTOR: u32 = 0x004b_4db0;
const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
const CLASS_RTTI: u32 = 0x0126_8224;
const GAME_TRANSFORM_SIZE: u32 = 0x30;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const ROTATION_LABEL: u32 = 0x010c_604c;
const TRANSLATION_LABEL: u32 = 0x010c_6050;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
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
// Typed from 00c9ec60
pub fn bhk_shape_phantom_get_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        typed_call!(
            FAMILY,
            0x00c9_ec00,
            crate::havok::dispatch_ops::bhkshapephantom::copies_the_transform_between_two_locks(
                e, this, transform
            )
        );
        e.call(MATRIX_FROM_TRANSFORM, &args![out, transform]);
        e.call(
            COPY_VECTOR3,
            &args![out.addr() + MATRIX_SIZE, transform.addr() + 0x30],
        );
    });
}

// Typed from 00c9ecb0
pub fn copies_the_cinfo_then_the_four_transform_vectors(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    e.call(WORLD_OBJECT_COPY_CINFO, &args![this, cinfo]);
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        typed_call!(
            FAMILY,
            0x00c9_ec00,
            crate::havok::dispatch_ops::bhkshapephantom::copies_the_transform_between_two_locks(
                e, this, transform
            )
        );
        for vector in 0..4 {
            e.call(
                COPY_VECTOR,
                &args![
                    cinfo.addr() + 0x20 + 0x10 * vector,
                    transform.addr() + 0x10 * vector
                ],
            );
        }
    });
}

// Typed from 00c9ed30
pub fn bhk_shape_phantom_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_f480,
        crate::havok::object_ops::bhkphantom::bhk_phantom_get_viewer_strings(
            e,
            this.cast(),
            strings.addr()
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        e.with_stack(GAME_TRANSFORM_SIZE, |e, game| {
            typed_call!(
                FAMILY,
                0x00c9_ec00,
                crate::havok::dispatch_ops::bhkshapephantom::copies_the_transform_between_two_locks(
                    e, this, transform
                )
            );
            e.call(MATRIX_FROM_TRANSFORM, &args![game, transform]);
            e.call(
                COPY_VECTOR3,
                &args![game.addr() + MATRIX_SIZE, transform.addr() + 0x30],
            );
            let text = e
                .call(MATRIX_GET_VIEWER_STRING, &args![game, ROTATION_LABEL])
                .u32();
            store_text(e, strings.addr(), text);
            let text = e
                .call(
                    POINT_GET_VIEWER_STRING,
                    &args![game.addr() + MATRIX_SIZE, TRANSLATION_LABEL],
                )
                .u32();
            store_text(e, strings.addr(), text);
        });
    });
    leave_scope(e, scope);
}
