use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn fire_phantom_listeners(e: &mut Engine, this: Ptr, slot: u32) {
    let me = this.addr();
    let mut index = e.mem.i32(me + 0x9c).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(me + 0x98);
        let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if listener != 0 {
            e.vcall(listener, slot, &args![this]);
        }
        index -= 1;
    }
    typed_call!(
        FAMILY,
        0x00d0_7af0,
        crate::havok::dispatch_ops::hkpphantom::null_phantom_listeners_are_swept_out(e, this)
    );
}
fn call_phantom_listeners(e: &mut Engine, this: Ptr, slot: u32) {
    let me = this.addr();
    let mut index = e.mem.i32(me + 0x9c).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(me + 0x98);
        let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if listener != 0 {
            e.vcall(listener, slot, &args![this]);
        }
        index -= 1;
    }
}
const OPERATION_UPDATE_PHANTOM: u8 = 0x11;
fn close_pair_array(e: &mut Engine, array: u32) {
    let start = e.mem.u32(array + 0xc);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, start);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
}
fn open_pair_array(e: &mut Engine, array: u32, count: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let used = count.wrapping_mul(8).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, top.wrapping_add(used));
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 8, count | 0x8000_0000);
    e.mem.set_u32(array + 0xc, top);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const PHANTOM_VTABLE: u32 = 0x010c_7214;
fn release_pointer_array(e: &mut Engine, array: u32) {
    let allocator = router_allocator(e);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00d07b50
pub fn hkp_phantom_fire_phantom_removed(e: &mut Engine, this: Ptr) {
    fire_phantom_listeners(e, this, 8);
}

// Typed from 00d07b90
pub fn hkp_phantom_fire_phantom_added(e: &mut Engine, this: Ptr) {
    fire_phantom_listeners(e, this, 4);
}

// Typed from 00d07bd0
pub fn hkp_phantom_fire_phantom_shape_set(e: &mut Engine, this: Ptr) {
    call_phantom_listeners(e, this, 0xc);
    typed_call!(
        FAMILY,
        0x00d0_7af0,
        crate::havok::dispatch_ops::hkpphantom::null_phantom_listeners_are_swept_out(e, this)
    );
}

// Typed from 00d07ec0
pub fn hkp_phantom_update_broad_phase(e: &mut Engine, this: Ptr, aabb: Ptr) {
    // The exe's frame (`SUB ESP,0x30`, three pushes): 0x3c bytes, the queued operation at +0x10
    // (00d07ee6..00d07ef4; two pushes on that path), the handle slot at +0xc, the pair arrays at
    // +0x1c and +0x2c (00d07f17..00d07fc5).
    e.with_stack(0x3c, |e, frame| {
        let frame = frame.addr();
        let me = this.addr();
        let world = e.mem.u32(me + 8);
        if world == 0 {
            return;
        }
        if e.mem
            .u32(world + 0x98)
            .wrapping_add(e.mem.u32(world + 0x94))
            != 0
        {
            let record = frame + 0x10;
            e.mem.set_u8(record, OPERATION_UPDATE_PHANTOM);
            e.mem.set_u32(record + 4, me);
            e.mem.set_u32(record + 8, aabb.addr());
            typed_call!(FAMILY,0x00c9_1160, crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world), Ptr::new(record)));
            return;
        }
        let locks = e.mem.u32(world + 0x94);
        e.mem.set_u32(world + 0x94, locks.wrapping_add(1));
        // Locals: the two pair arrays (16 bytes each) and the slot holding the handle pointer.
        let first = frame + 0x2c;
        let second = frame + 0x1c;
        let handles = frame + 0xc;
        let update_size = e.mem.u32(e.mem.u32(me + 8) + 0x33c);
        open_pair_array(e, first, update_size);
        let update_size = e.mem.u32(e.mem.u32(me + 8) + 0x33c);
        open_pair_array(e, second, update_size);
        e.mem.set_u32(handles, me + 0x24);
        let broad_phase = e.mem.u32(e.mem.u32(me + 8) + 0x58);
        if e.mem.u32(broad_phase + 0x10) != 0 {
            typed_call!(FAMILY,0x00d9_7050, crate::havok::object_ops::hkpbroadphase::hkp_broad_phase_lock_implementation(e, Ptr::new(broad_phase)));
        }
        let broad_phase = e.mem.u32(e.mem.u32(me + 8) + 0x58);
        e.vcall(
            broad_phase,
            0x28,
            &args![handles, aabb, 1u32, first, second],
        );
        if e.mem.u32(first + 4) != 0 || e.mem.u32(second + 4) != 0 {
            typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(first), Ptr::new(second)));
            let world_now = e.mem.u32(me + 8);
            let dispatcher = e.mem.u32(world_now + 0x64);
            let removed_data = e.mem.u32(second);
            let removed_count = e.mem.u32(second + 4);
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(removed_data), removed_count as i32));
            let world_now = e.mem.u32(me + 8);
            let filter = e.mem.u32(world_now + 0x7c);
            let listener = if filter == 0 { 0 } else { filter + 8 };
            let dispatcher = e.mem.u32(world_now + 0x64);
            let added_data = e.mem.u32(first);
            let added_count = e.mem.u32(first + 4);
            typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(added_data), added_count as i32, Ptr::new(listener)));
            typed_call!(FAMILY,0x00d0_7a90, crate::havok::dispatch_ops::hkpphantom::hkp_phantom_remove_null_overlap_listeners(e, this));
        }
        let broad_phase = e.mem.u32(e.mem.u32(me + 8) + 0x58);
        if e.mem.u32(broad_phase + 0x10) != 0 {
            typed_call!(FAMILY,0x00d9_7060, crate::havok::state_ops::hkpbroadphase::hkp_broad_phase_unlock_implementation(e, Ptr::new(broad_phase)));
        }
        typed_call!(FAMILY,0x00d0_7950, crate::havok::dispatch_ops::hkpphantom::hkp_phantom_set_bounding_volume_data(e, this, aabb));
        let world = e.mem.u32(me + 8);
        let tree = e.mem.u32(world + 0x5c);
        if tree != 0 {
            e.vcall(tree, 0x14, &args![0u32]);
        }
        let world = e.mem.u32(me + 8);
        let locks = e.mem.u32(world + 0x94).wrapping_sub(1);
        e.mem.set_u32(world + 0x94, locks);
        if locks == 0 && e.mem.u8(world + 0x9c) == 0 {
            if e.mem.u32(world + 0x8c) != 0 {
                typed_call!(FAMILY,0x00c9_1120, crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world)));
            }
            if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
                typed_call!(FAMILY,0x00c9_1140, crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world)));
            }
        }
        close_pair_array(e, second);
        e.mem.set_u32(second, 0);
        e.mem.set_u32(second + 8, 0x8000_0000);
        close_pair_array(e, first);
    })
}

// Typed from 00d08130
pub fn hkp_phantom_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, PHANTOM_VTABLE);
    typed_call!(
        FAMILY,
        0x00d0_7910,
        crate::havok::dispatch_ops::hkpphantom::the_unnamed_listener_call_does_not_sweep_nulls(
            e, this
        )
    );
    release_pointer_array(e, me + 0x98);
    release_pointer_array(e, me + 0x8c);
    typed_call!(
        FAMILY,
        0x00c9_d3b0,
        crate::havok::dispatch_ops::hkpentity::hkp_world_object_destruct(e, this)
    );
}
