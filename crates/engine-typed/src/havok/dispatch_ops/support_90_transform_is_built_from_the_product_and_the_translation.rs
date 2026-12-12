use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const DECOMPOSE_TRANSFORM: u32 = 0x00d7_2e90;
// Typed from 00ce51f0
pub fn transform_is_built_from_the_product_and_the_translation(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let base = this.addr();
    e.with_stack(0x30, |e, rotation| {
        typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, rotation, Ptr::new(base + 0x10)));
        e.with_stack(0x30, |e, scale| {
            for (row, source) in [0x20u32, 0x24, 0x28].into_iter().enumerate() {
                let row = u32::try_from(row).expect("index fits in a game word");
                for lane in 0..4 {
                    e.mem.set_u32(scale.addr() + 0x10 * row + 4 * lane, 0);
                }
                let bits = x87_quiet_bits(e.mem.u32(base + source));
                e.mem.set_u32(scale.addr() + 0x10 * row + 4 * row, bits);
            }
            e.with_stack(0x30, |e, product| {
                typed_call!(FAMILY,0x00cd_55b0, crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(e, product, rotation, scale));
                e.with_stack(0x40, |e, transform| {
                    for row in 0..3 {
                        copy_vector(
                            e,
                            product.addr() + 0x10 * row,
                            transform.addr() + 0x10 * row,
                        );
                    }
                    copy_vector(e, base, transform.addr() + 0x30);
                    typed_call!(FAMILY,0x00cb_2050, crate::havok::object_ops::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word::matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(e, transform, out));
                });
            });
        });
    });
}

// Typed from 00ce5290
pub fn decomposition_result_block_is_the_exes_size(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    input: Ptr,
) -> Ptr {
    let base = this.addr();
    e.with_stack(0xf0, |e, result| {
        e.call(DECOMPOSE_TRANSFORM, &args![input, result]);
        for row in 0..3 {
            copy_vector(e, result.addr() + 0x10 * row, base + 0x10 * row);
        }
        let flag = e.mem.u8(result.addr() + 0x31);
        e.mem.set_u8(out.addr(), u8::from(flag == 0));
    });
    out
}

// Typed from 00ce5360
pub fn initialiser_writes_the_defaults(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}
