use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REGISTER_BV_TREE_AGENT3: u32 = 0x00d2_da20;
const REGISTER_TREE_PAIR: u32 = 0x00d2_dc70;
const REGISTER_STREAM_TREE: u32 = 0x00d2_e6d0;
const REGISTER_MOPP: u32 = 0x00d2_f2c0;
const REGISTER_BV_TREE: u32 = 0x00d3_14e0;
const REGISTER_HEIGHTFIELD: u32 = 0x00d3_21e0;
const REGISTER_CONVEX_LIST_AGENT3: u32 = 0x00d3_31a0;
const REGISTER_CONVEX_LIST: u32 = 0x00d3_46b0;
const REGISTER_COLLECTION_PAIR: u32 = 0x00d3_62c0;
const REGISTER_CONVEX_COLLECTION: u32 = 0x00d3_67d0;
const REGISTER_WILDCARD_LIST: u32 = 0x00d3_6c60;
const REGISTER_STREAM_TREE_PAIR: u32 = 0x00d2_e760;
const REGISTER_MULTI_RAY_CONVEX: u32 = 0x00d3_77d0;
const REGISTER_TRIANGLE_PAIR: u32 = 0x00d3_89f0;
const REGISTER_SHAPE_PAIR_FIVE_THREE: u32 = 0x00d3_9840;
const REGISTER_CAPSULE_TRIANGLE: u32 = 0x00d3_abc0;
const REGISTER_CAPSULE_PAIR: u32 = 0x00d3_c010;
const REGISTER_SPHERE_BOX: u32 = 0x00d3_cef0;
const REGISTER_SPHERE_TRIANGLE: u32 = 0x00d3_dca0;
const REGISTER_SPHERE_CAPSULE: u32 = 0x00d3_ef70;
const REGISTER_SPHERE_PAIR: u32 = 0x00d3_fd00;
const REGISTER_BOX_PAIR_AGENT3: u32 = 0x00d4_0130;
const REGISTER_BOX_PAIR: u32 = 0x00d4_0910;
const REGISTER_TRIANGLE_CONVEX: u32 = 0x00d4_1710;
const REGISTER_GENERIC_PAIR: u32 = 0x00d4_1f00;
// Typed from 00cbfc10
pub fn first_group_clears_the_flag_around_the_registrations(e: &mut Engine, dispatcher: u32) {
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 0u8)
    );
    for group in [
        REGISTER_BV_TREE,
        REGISTER_MOPP,
        REGISTER_STREAM_TREE,
        REGISTER_TREE_PAIR,
        REGISTER_BV_TREE_AGENT3,
    ] {
        e.call(group, &args![dispatcher]);
    }
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 1u8)
    );
}

// Typed from 00cbfc60
pub fn second_group_sets_the_flag_around_two_registrations(e: &mut Engine, dispatcher: u32) {
    e.call(REGISTER_WILDCARD_LIST, &args![dispatcher]);
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 0u8)
    );
    e.call(REGISTER_CONVEX_COLLECTION, &args![dispatcher]);
    e.call(REGISTER_COLLECTION_PAIR, &args![dispatcher]);
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 1u8)
    );
    for group in [
        REGISTER_CONVEX_LIST,
        REGISTER_CONVEX_LIST_AGENT3,
        REGISTER_HEIGHTFIELD,
    ] {
        e.call(group, &args![dispatcher]);
    }
}

// Typed from 00cbfcb0
pub fn third_group_passes_the_two_extra_words_to_the_second_registration(
    e: &mut Engine,
    dispatcher: u32,
) {
    typed_call!(
        FAMILY,
        0x00d4_1fd0,
        crate::havok::sdk::support_93_a_non_zero_flag_builds_the_large_agent::registers_the_record(
            e,
            Ptr::new(dispatcher)
        )
    );
    e.call(REGISTER_GENERIC_PAIR, &args![dispatcher, 0x12u32, 0x12u32]);
    for group in [
        REGISTER_TRIANGLE_CONVEX,
        REGISTER_BOX_PAIR,
        REGISTER_BOX_PAIR_AGENT3,
        REGISTER_SPHERE_PAIR,
        REGISTER_SPHERE_CAPSULE,
        REGISTER_SPHERE_TRIANGLE,
        REGISTER_SPHERE_BOX,
        REGISTER_CAPSULE_PAIR,
        REGISTER_CAPSULE_TRIANGLE,
        REGISTER_SHAPE_PAIR_FIVE_THREE,
        REGISTER_TRIANGLE_PAIR,
        REGISTER_MULTI_RAY_CONVEX,
        REGISTER_STREAM_TREE_PAIR,
    ] {
        e.call(group, &args![dispatcher]);
    }
}
