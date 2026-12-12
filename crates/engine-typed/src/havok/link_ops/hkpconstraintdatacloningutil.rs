use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d85700
pub fn a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(
    e: &mut Engine,
    data: Ptr,
) -> Ptr {
    visit_a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(e, data)
}

fn visit_a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(
    e: &mut Engine,
    data: Ptr,
) -> Ptr {
    let at = data.addr();
    let kind = e.vcall(at, 0x20, &args![]).u32();
    match kind {
        0 => e.call(0x00d8_5360, &args![data]).ptr::<()>(),
        1 => e.call(0x00d8_53a0, &args![data]).ptr::<()>(),
        2 => e.call(0x00d8_53f0, &args![data]).ptr::<()>(),
        3 => {
            let copy = e.call(0x00d8_5440, &args![data]).ptr::<()>();
            let path = e.mem.u32(at + 0x18);
            let answer = e.vcall(path, 0x34, &args![]).u32();
            typed_call!(FAMILY,0x00de_e6f0, crate::havok::object_ops::support_101_a_new_pointer_gains_a_reference_and_the_old_one_loses_one::a_new_pointer_gains_a_reference_and_the_old_one_loses_one(e, copy, path));
            e.call(REMOVE_REFERENCE, &args![answer]);
            copy
        }
        6 => e.call(0x00d8_5490, &args![data]).ptr::<()>(),
        7 => e.call(0x00d8_54e0, &args![data]).ptr::<()>(),
        8 => e.call(0x00d8_5530, &args![data]).ptr::<()>(),
        9 => e.call(0x00d8_5570, &args![data]).ptr::<()>(),
        12 => {
            let inner = e.mem.u32(at + 0x18);
            let child = visit_a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(
                e,
                Ptr::new(inner),
            );
            if child.is_null() {
                return Ptr::NULL;
            }
            let block = allocate_block(e, 0x28);
            let copy: Ptr = e.call(0x00d4_df30, &args![block, child]).ptr();
            e.call(REMOVE_REFERENCE, &args![child]);
            let strength = x87_quiet(e.mem.f32(at + 0x20));
            e.mem.set_f32(copy.addr() + 0x20, strength);
            let flag = e.mem.u8(at + 0x24);
            e.mem.set_u8(copy.addr() + 0x24, flag);
            let flag = e.mem.u8(at + 0x25);
            e.mem.set_u8(copy.addr() + 0x25, flag);
            let word = e.mem.u32(at + 8);
            e.mem.set_u32(copy.addr() + 8, word);
            copy
        }
        13 => {
            let inner = typed_call!(
                FAMILY,
                0x00cd_f6d0,
                crate::havok::scalar::constraint_child(e, data)
            )
            .addr();
            let child = visit_a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(
                e,
                Ptr::new(inner),
            );
            if child.is_null() {
                return Ptr::NULL;
            }
            let block = allocate_block(e, 0x20);
            let copy: Ptr = typed_call!(FAMILY,0x00cd_f710, crate::havok::sdk::hkpmalleableconstraintdata::the_constructor_wraps_references_and_sets_the_owner(e, Ptr::new(block), child));
            e.call(REMOVE_REFERENCE, &args![child]);
            let value = x87_quiet(e.mem.f32(at + 0x1c));
            e.mem.set_f32(copy.addr() + 0x1c, value);
            let word = e.mem.u32(at + 8);
            e.mem.set_u32(copy.addr() + 8, word);
            copy
        }
        14 => e.call(0x00d8_55c0, &args![data]).ptr::<()>(),
        15 => e.call(0x00d8_5610, &args![data]).ptr::<()>(),
        18 => e.call(0x00d8_5660, &args![data]).ptr::<()>(),
        19 => e.call(0x00d8_56b0, &args![data]).ptr::<()>(),
        _ => Ptr::NULL,
    }
}
