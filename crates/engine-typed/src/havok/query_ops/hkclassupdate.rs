use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRST_STEP_CALLBACK: u32 = 0x00e0_4a60;
const SECOND_STEP_CALLBACK: u32 = 0x00e0_4a80;
// Typed from 00e04d30
pub fn hk_class_update_metadata_inplace(e: &mut Engine, class: u32, map: u32, version: i32) {
    if version == 1 {
        typed_call!(
            FAMILY,
            0x00e0_4bb0,
            crate::havok::dispatch_ops::hkclassupdate::update_class_version1_inplace(e, class, map)
        );
        typed_call!(
            FAMILY,
            0x00e0_4cc0,
            crate::havok::dispatch_ops::hkclassupdate::update_constraint_instance300(e, class, map)
        );
    }
    // Version 1 is below 4: the exe falls from its version 1 steps into this walk.
    if version < 4 {
        typed_call!(
            FAMILY,
            0x00e0_4af0,
            crate::havok::dispatch_ops::hkclassupdate::walk_members(
                e,
                class,
                map,
                2,
                FIRST_STEP_CALLBACK
            )
        );
    }
    if version < 5 {
        typed_call!(
            FAMILY,
            0x00e0_4af0,
            crate::havok::dispatch_ops::hkclassupdate::walk_members(
                e,
                class,
                map,
                8,
                SECOND_STEP_CALLBACK
            )
        );
    }
}
