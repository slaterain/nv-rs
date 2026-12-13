use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GENERIC_LOAD_BINARY: u32 = 0x00d5_0000;
const KIT_APPLY_FLOAT: u32 = 0x00d5_2ae0;
const KIT_FIRST_ROTATION: u32 = 0x00d5_1c30;
const KIT_FIRST_TRANSLATION: u32 = 0x00d5_2000;
const KIT_FLOAT: u32 = 0x0101_e2bc;
const KIT_SECOND_ROTATION: u32 = 0x00d5_1d40;
const KIT_SECOND_TRANSLATION: u32 = 0x00d5_20a0;
const KIT_STEP_A: u32 = 0x00d5_1bc0;
const KIT_STEP_B: u32 = 0x00d5_1f90;
const KIT_STEP_C: u32 = 0x00d5_2ba0;
const KIT_STEP_D: u32 = 0x00d5_2ca0;
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
const FIXED_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f54;
const FIXED_CONSTRUCT: u32 = 0x00cc_7dc0;
const HOLDER_BASE_VTABLE: u32 = 0x0108_ffb4;
const HOLDER_TEARDOWN: u32 = 0x00c8_9ac0;
const WRAPPED_CONSTRUCT: u32 = 0x00cb_9a10;
const WRAPPER_SET_SCALE: u32 = 0x00ca_9840;
const WRAPPER_VTABLE: u32 = 0x010c_8288;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

// Typed from 00cc7ce0
pub fn hk_fixed_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(GENERIC_LOAD_BINARY, &args![this, stream]).u32()
}

// Typed from 00cc7fe0
pub fn hk_fixed_constraint_cinfo_fix(e: &mut Engine, this: Ptr, transform: u32) {
    let holder = this.addr();
    e.with_stack(0xb4, |e, frame| {
        let frame = frame.addr();
        let kit = frame + 8;
        let first = frame + 0x24;
        let second = frame + 0x64;
        e.vcall(holder, 0x10, &args![]);
        let data = e.mem.u32(holder + 4);
        typed_call!(
            FAMILY,
            0x00d5_1720,
            crate::havok::sdk::hkpconstraintconstructionkit::hkp_constraint_construction_kit_begin(
                e,
                Ptr::new(kit),
                Ptr::new(data)
            )
        );
        let body_a = e.mem.u32(holder + 0xc);
        let body_b = e.mem.u32(holder + 0x10);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(first),
                Ptr::new(body_a.wrapping_add(0xf0)),
                Ptr::new(transform)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(second),
                Ptr::new(body_b.wrapping_add(0xf0)),
                Ptr::new(transform)
            )
        );
        e.call(KIT_FIRST_TRANSLATION, &args![kit, first + 0x30]);
        e.call(KIT_FIRST_ROTATION, &args![kit, first]);
        let answer = e
            .call(KIT_SECOND_TRANSLATION, &args![kit, second + 0x30])
            .u32();
        e.mem.set_u32(holder + 0x14, answer);
        let answer = e.call(KIT_SECOND_ROTATION, &args![kit, second]).u32();
        e.mem.set_u32(holder + 0x18, answer);
        e.call(KIT_STEP_A, &args![kit]);
        e.call(KIT_STEP_B, &args![kit]);
        let float = x87_quiet_bits(e.global::<u32>(KIT_FLOAT));
        e.call(KIT_APPLY_FLOAT, &args![kit, float]);
        e.call(KIT_STEP_C, &args![kit]);
        e.call(KIT_STEP_D, &args![kit]);
    });
}

// Typed from 00cc81c0
pub fn bhk_fixed_constraint_fix_constraint(e: &mut Engine, object: Ptr, scale: f32) -> u32 {
    let (word, saved) = enter_scope(e);
    let this = object.addr();
    // The wrapper and, right after it, the holder, as laid out in the exe's frame.
    let made = e.with_stack(0x30, |e, frame| {
        let wrapper = frame.addr();
        let holder = wrapper + 0x14;
        e.mem.set_u32(holder + 4, 0);
        e.mem.set_u32(holder + 8, 1);
        e.mem.set_u32(holder + 0xc, 0);
        e.mem.set_u32(holder + 0x10, 0);
        e.mem.set_u32(holder, FIXED_CINFO_BLOCK_VTABLE);
        let first = e.vcall(this, 0xd0, &args![]).u32();
        let first_body = if first != 0 {
            e.mem.u32(first + 0xc)
        } else {
            0
        };
        let second = e.vcall(this, 0xcc, &args![]).u32();
        let second_value = if second == 0 {
            0
        } else {
            let second_body = e.mem.u32(second + 0xc);
            if second_body == 0 {
                0
            } else {
                e.mem.u32(second_body + 8)
            }
        };
        e.mem.set_u32(holder + 0xc, second_value);
        let first_value = if first_body == 0 {
            0
        } else {
            e.mem.u32(first_body + 8)
        };
        e.mem.set_u32(holder + 0x10, first_value);
        let third = e.vcall(this, 0xcc, &args![]).u32();
        let transform = if third == 0 {
            DEFAULT_TRANSFORM
        } else {
            third + 0xf0
        };
        typed_call!(FAMILY,0x00cc_7fe0, crate::havok::object_ops::bhkfixedconstraint::hk_fixed_constraint_cinfo_fix(e, Ptr::new(holder), transform));
        let below_one = 1.0 > scale;
        let made = if below_one {
            e.mem.set_u32(wrapper + 4, 0);
            e.mem.set_u32(wrapper + 8, 1);
            e.mem.set_u32(wrapper + 0xc, 0);
            e.mem.set_u32(wrapper + 0x10, 0);
            e.mem.set_u32(wrapper, WRAPPER_VTABLE);
            typed_call!(FAMILY,0x00ca_9da0, crate::havok::object_ops::bhkmalleableconstraint::hk_malleable_constraint_cinfo_create_data(e, Ptr::new(wrapper)));
            let data = e.mem.u32(holder + 4);
            typed_call!(FAMILY,0x00ca_9e50, crate::havok::shape_actions::bhkmalleableconstraint::hk_malleable_constraint_cinfo_set_wrapped_constraint_data(e, Ptr::new(wrapper), data));
            let scale_bits = x87_quiet_bits(scale.to_bits());
            let copied_a = e.mem.u32(holder + 0xc);
            let copied_b = e.mem.u32(holder + 0x10);
            e.mem.set_u32(wrapper + 0xc, copied_a);
            e.mem.set_u32(wrapper + 0x10, copied_b);
            e.call(WRAPPER_SET_SCALE, &args![wrapper, scale_bits]);
            let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
            let made = if block != 0 {
                e.call(WRAPPED_CONSTRUCT, &args![block, wrapper]).u32()
            } else {
                0
            };
            e.mem.set_u32(wrapper, HOLDER_BASE_VTABLE);
            e.call(HOLDER_TEARDOWN, &args![wrapper, 0u32]);
            made
        } else {
            let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
            if block != 0 {
                e.call(FIXED_CONSTRUCT, &args![block, holder]).u32()
            } else {
                0
            }
        };
        e.mem.set_u32(holder, HOLDER_BASE_VTABLE);
        e.call(HOLDER_TEARDOWN, &args![holder, 0u32]);
        made
    });
    e.mem.set_u32(word, saved);
    made
}
