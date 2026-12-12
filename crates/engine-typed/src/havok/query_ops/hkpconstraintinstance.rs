use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CLONE_IF_CAN_HAVE_MOTORS: u32 = 0x00d8_58f0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
fn allocate_instance(e: &mut Engine) -> Ptr {
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x38u32]).u32();
    e.mem.set_u16(block + 4, 0x38);
    Ptr::new(block)
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cf3fa0
pub fn clone_instance(e: &mut Engine, this: Ptr, entity_a: u32, entity_b: u32, mode: u32) -> Ptr {
    let data = e.mem.u32(this.addr() + 0xc);
    let priority = e.mem.u8(this.addr() + 0x1c);
    let created = if mode == 0 {
        let constrained = e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x00cf_2fb0,
                crate::havok::group_ops::hkpconstraintinstance::is_constrained_to_world(
                    e, this, out
                )
            )
            .cast::<()>();
            e.mem.u8(out.addr()) != 0
        });
        if constrained {
            let cloned = typed_call!(FAMILY,0x00d8_5700, crate::havok::link_ops::hkpconstraintdatacloningutil::a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(e, Ptr::new(data))).addr();
            let block = allocate_instance(e);
            let created = typed_call!(
                FAMILY,
                0x00cf_3ea0,
                crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(
                    e, block, entity_a, 0, cloned, priority
                )
            );
            e.call(REMOVE_REFERENCE, &args![cloned]);
            created
        } else {
            let block = allocate_instance(e);
            typed_call!(
                FAMILY,
                0x00cf_3ea0,
                crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(
                    e, block, entity_a, entity_b, data, priority
                )
            )
        }
    } else if mode == 1 {
        let mut cloned = e.call(CLONE_IF_CAN_HAVE_MOTORS, &args![data]).u32();
        if cloned == 0 {
            cloned = data;
            e.call(ADD_REFERENCE, &args![cloned]);
        }
        let block = allocate_instance(e);
        let created = typed_call!(
            FAMILY,
            0x00cf_3ea0,
            crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(
                e, block, entity_a, entity_b, cloned, priority
            )
        );
        e.call(REMOVE_REFERENCE, &args![cloned]);
        created
    } else {
        let block = allocate_instance(e);
        typed_call!(
            FAMILY,
            0x00cf_3ea0,
            crate::havok::dispatch_ops::hkpconstraintinstance::construct_instance(
                e, block, entity_a, entity_b, data, priority
            )
        )
    };
    let name = e.mem.u32(this.addr() + 0x28) & 0xffff_fffe;
    e.call(STRING_PTR_ASSIGN, &args![created.addr() + 0x28, name]);
    created
}
