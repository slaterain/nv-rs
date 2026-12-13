use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn replace_reference(e: &mut Engine, this: u32, key: u32, value: u32) {
    e.mem.set_u32(this + 4, key);
    let old = e.mem.u32(this + 8);
    if old != value {
        if old != 0 {
            release_reference(e, old);
        }
        e.mem.set_u32(this + 8, value);
        if value != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![value + 4]);
        }
    }
    if value != 0 {
        release_reference(e, value);
    }
}
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_reference(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
// Typed from 00c75e20
pub fn item_pointer_setters_swap_the_reference_and_drop_the_callers_extra_one_2(
    e: &mut Engine,
    _this: u32,
    item: Ptr,
    key: u32,
    value: u32,
) {
    replace_reference(e, item.addr(), key, value);
}

// Typed from 00c7a570
pub fn ni_t_map_pose_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_5d90,
        crate::havok::viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels(
            e, this
        )
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c7a590
pub fn ni_t_map_ragdoll_share_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_5ed0,
        crate::havok::viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels_ov2(
            e, this
        )
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c7a5b0
pub fn ni_t_map_ni_av_object_short_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_5fa0,
        crate::havok::viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels_ov3(
            e, this
        )
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c7a690
pub fn bs_simple_array_bone_transf_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY,0x00c7_a630, crate::havok::viewer_ops::bhkragdollcontroller::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c7a6e0
pub fn bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY,0x00c7_a660, crate::havok::viewer_ops::bhkragdollcontroller::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}
