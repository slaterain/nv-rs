use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STREAM_CLEANUP: u32 = 0x00da_42b0;
const STREAM_INVALIDATE_TIM: u32 = 0x00da_3510;
const STREAM_WARP_TIME: u32 = 0x00da_35f0;
const LABEL_SECTOR_PTRS: u32 = 0x010c_e828;
const BASE_VTABLE: u32 = 0x0102_e388;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const VTABLE: u32 = 0x010c_e838;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d2dda0
pub fn hkp_bv_tree_stream_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let this = this.addr();
    let dispatcher = e.mem.u32(this + 0xc);
    let contact_mgr = e.mem.u32(this + 8);
    e.call(
        STREAM_CLEANUP,
        &args![this + 0x30, dispatcher, contact_mgr, param],
    );
    e.vcall(this, 0, &args![1u32]);
}

// Typed from 00d2ddd0
pub fn hkp_bv_tree_stream_agent_invalidate_tim(e: &mut Engine, this: Ptr, param: u32) {
    e.call(STREAM_INVALIDATE_TIM, &args![this.addr() + 0x30, param]);
}

// Typed from 00d2ddf0
pub fn hkp_bv_tree_stream_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    third: u32,
) {
    let old_time = x87_quiet(old_time);
    let new_time = x87_quiet(new_time);
    e.call(
        STREAM_WARP_TIME,
        &args![this.addr() + 0x30, old_time, new_time, third],
    );
}

// Typed from 00d2de90
pub fn hkp_bv_tree_stream_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let array = this.addr() + 0x30;
    let collector = collector.addr();
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, data, bytes));
        let used = e.mem.u32(array + 4).wrapping_mul(4);
        e.vcall(
            collector,
            0x14,
            &args![3u32, LABEL_SECTOR_PTRS, data, used, allocated],
        );
    }
    let word = e.mem.u32(collector + 8);
    typed_call!(
        FAMILY,
        0x00d9_7250,
        crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_1n_statistics(
            e, array, word, collector
        )
    );
}

// Typed from 00d2eae0
pub fn hkp_bv_tree_stream_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    let allocator_object = allocator(e);
    let capacity = e.mem.u32(at + 0x38);
    e.mem.set_u32(at + 0x34, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at + 0x30);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator_object, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x38, EMPTY_CAPACITY);
    e.mem.set_u32(at, BASE_VTABLE);
    if flags & 1 != 0 {
        let allocator_object = allocator(e);
        let size = u32::from(e.mem.u16(at + 4));
        e.vcall(allocator_object, 8, &args![this, size]);
    }
    this
}

// Typed from 00d2ec30
pub fn hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    e.call(0x00d2_de20, &args![this, body_b, body_a, third, fourth]);
}

// Typed from 00d2ed70
pub fn hkp_symmetric_agent_linear_cast_shape_collection_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    typed_call!(FAMILY,0x00d4_3f10, crate::havok::scene_ops::hkpshapecollectionagent::hkp_shape_collection_agent_update_shape_collection_filter(e, this, body_b, body_a, Ptr::new(third), fourth));
}
