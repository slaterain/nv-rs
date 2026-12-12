use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR_BASE_VTABLE: u32 = 0x0104_da3c;
fn gsk_mode(e: &Engine, this: u32) -> bool {
    e.mem.u8(this + 0x84) != 0
}
const MACHINE_INVALIDATE_TIM: u32 = 0x00da_3510;
const MACHINE_WARP_TIME: u32 = 0x00da_35f0;
const MACHINE_CLEAR_AND_DESTROY: u32 = 0x00da_42b0;
const MACHINE_CLEANUP: u32 = 0x00da_d640;
const CONVEX_LIST_AGENT_VTABLE: u32 = 0x010c_ebf0;
const MINUS_ONE: u32 = 0x0101_2054;
const CLOSEST_POINT_VTABLE: u32 = 0x010c_476c;
const LABEL_CHECK_HULL: u32 = 0x010c_ec34;
const LABEL_CHILDREN: u32 = 0x010c_ec28;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_STATIC_LIST: u32 = 0x010c_ec40;
const PENETRATION_FLAG_VTABLE: u32 = 0x010c_ebd0;
fn far_distance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FAR_DISTANCE))
}
fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const FAR_DISTANCE: u32 = 0x0104_da48;
fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const MACHINE_RESET: u32 = 0x00da_4430;
type AgentRegistration = ([u32; 4], u8, u32, u32);
const REGISTER_AGENT_TABLE: u32 = 0x00cf_bbe0;
const CHILDREN_PENETRATIONS: u32 = 0x00d4_3dc0;
const WRAPPED_PENETRATION_VTABLE: u32 = 0x010c_e81c;
const CHILDREN_CLOSEST_POINTS: u32 = 0x00d4_3960;
const WRAPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
const COLLECTOR_ARRAY_VTABLE: u32 = 0x0104_e328;
// Typed from 00d2dc10
pub fn hkp_simple_closest_contact_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), COLLECTOR_BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        e.vcall(heap, 8, &args![this.addr(), 0x30u32]);
    }
    this
}

// Typed from 00d33740
pub fn hkp_convex_list_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    stats: Ptr,
    _unused_3: u32,
) {
    if !gsk_mode(e, this.addr()) {
        let nested = e.mem.u32(stats.addr() + 8);
        typed_call!(
            FAMILY,
            0x00d9_7250,
            crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_1n_statistics(
                e,
                this.addr() + 0x30,
                nested,
                stats.addr()
            )
        );
    }
}

// Typed from 00d33770
pub fn hkp_convex_list_agent_invalidate_tim(e: &mut Engine, this: Ptr, word: u32) {
    if gsk_mode(e, this.addr()) {
        typed_call!(
            FAMILY,
            0x00da_beb0,
            crate::havok::sdk::hkpgskbaseagent::stores_the_constant_and_clears_sixteen_bytes(
                e,
                this.addr(),
                word
            )
        );
    } else {
        e.call(MACHINE_INVALIDATE_TIM, &args![this.addr() + 0x30, word]);
    }
}

// Typed from 00d337a0
pub fn hkp_convex_list_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    first: f32,
    second: f32,
    word: u32,
) {
    let first = x87_quiet(first).to_bits();
    let second = x87_quiet(second).to_bits();
    if gsk_mode(e, this.addr()) {
        typed_call!(
            FAMILY,
            0x00da_bed0,
            crate::havok::sdk::hkpgskbaseagent::hkp_gsk_base_agent_warp_time(
                e,
                Ptr::new(this.addr()),
                f32::from_bits(first),
                f32::from_bits(second),
                word
            )
        );
    } else {
        e.call(
            MACHINE_WARP_TIME,
            &args![this.addr() + 0x30, first, second, word],
        );
    }
}

// Typed from 00d33850
pub fn leaving_multi_contact_mode_clears_the_machine(e: &mut Engine, this: Ptr, word: u32) {
    let this = this.addr();
    let owner = e.mem.u32(this + 8);
    let key = e.mem.u32(this + 0x80);
    e.call(
        MACHINE_CLEAR_AND_DESTROY,
        &args![this + 0x30, key, owner, word],
    );
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u8(this + 0x84, 1);
}

// Typed from 00d33890
pub fn hkp_convex_list_agent_cleanup(e: &mut Engine, this: Ptr, word: u32) {
    let this = this.addr();
    let owner = e.mem.u32(this + 8);
    if gsk_mode(e, this) {
        e.call(MACHINE_CLEANUP, &args![this + 0x30, owner, word]);
    } else {
        let key = e.mem.u32(this + 0x80);
        e.call(
            MACHINE_CLEAR_AND_DESTROY,
            &args![this + 0x30, key, owner, word],
        );
    }
    e.vcall(this, 0, &args![1u32]);
}

// Typed from 00d338e0
pub fn hkp_convex_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: u32,
    fourth: u32,
) {
    let this = this.addr();
    if gsk_mode(e, this) {
        return;
    }
    e.with_stack(0x20, |e, record| {
        let record = record.addr();
        let owner = e.mem.u32(this + 8);
        let shape = e.mem.u32(second.addr());
        e.mem.set_u32(record, first.addr());
        e.mem.set_u32(record + 4, second.addr());
        let filter = e.vcall(shape, 0x10, &[]).u32();
        e.mem.set_u32(record + 0xc, filter);
        e.mem.set_u32(record + 0x10, third);
        e.mem.set_u32(record + 0x14, owner);
        e.mem.set_u32(record + 0x18, fourth);
        typed_call!(FAMILY,0x00da_48e0, crate::havok::link_ops::hkpagent1nmachine::hk_agent1n_machine_update_shape_collection_filter(e, Ptr::new(this + 0x30), Ptr::new(record)));
    });
}

// Typed from 00d33940
pub fn hkp_convex_list_agent_ctor(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    pair: Ptr,
    fourth: u32,
) -> Ptr {
    let this_addr = this.addr();
    typed_call!(
        FAMILY,
        0x00da_cbd0,
        crate::havok::dispatch_ops::hkpgskfagent::hkp_gskf_agent_construct(
            e,
            Ptr::new(this_addr),
            body_a.addr(),
            body_b.addr(),
            fourth
        )
    );
    e.mem.set_u32(this_addr, CONVEX_LIST_AGENT_VTABLE);
    let key = e.mem.u32(pair.addr());
    e.mem.set_u32(this_addr + 0x80, key);
    e.mem.set_u8(this_addr + 0x84, 1);
    e.mem.set_u8(this_addr + 0x85, 0);
    let collidable_a = e.mem.u32(body_a.addr());
    let collidable_b = e.mem.u32(body_b.addr());
    let transform_a = e.mem.u32(body_a.addr() + 8);
    let transform_b = e.mem.u32(body_b.addr() + 8);
    e.with_stack(0x60, |e, frame| {
        let relative = frame.addr();
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(relative),
                Ptr::new(transform_a),
                Ptr::new(transform_b)
            )
        );
        typed_call!(
            FAMILY,
            0x00da_fcd0,
            crate::havok::link_ops::hkpgskcache::hkp_gsk_cache_init(
                e,
                Ptr::new(this_addr + 0xc),
                Ptr::new(collidable_a),
                Ptr::new(collidable_b),
                Ptr::new(relative)
            )
        );
    });
    let distance = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(this_addr + 0x2c, distance);
    e.mem.set_u32(this_addr + 0x18, distance);
    this
}

// Typed from 00d339d0
pub fn hkp_convex_list_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    let (a, b, c, collector) = (body_a.addr(), body_b.addr(), input.addr(), collector.addr());
    monitor_start_record(e, LABEL_STATIC_LIST, LABEL_CHECK_HULL);
    // The exe's frame: the flag collector at +0xC, the closest-point collector at +0x44 and the
    // record at +0x14.
    e.with_stack(0xd0, |e, frame| {
        let frame = frame.addr();
        let flagged = frame + 0xc;
        e.mem.set_u32(flagged, PENETRATION_FLAG_VTABLE);
        e.mem.set_u8(flagged + 4, 0);
        typed_call!(FAMILY,0x00da_c2b0, crate::havok::link_ops::hkpgskbaseagent::hkp_gsk_base_agent_static_get_penetrations(e, Ptr::new(a), Ptr::new(b), c, Ptr::new(flagged)));
        if e.mem.u8(flagged + 4) != 0 {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(FAMILY,0x00d3_47d0, crate::havok::agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector_ov2(e, body_a, body_b, input, collector));
            return;
        }
        let closest = frame + 0x44;
        let far = far_distance_bits(e);
        e.mem.set_u32(closest + 0x2c, far);
        e.mem.set_u32(closest + 4, far);
        e.mem.set_u32(closest, CLOSEST_POINT_VTABLE);
        e.mem.set_u32(closest + 0x30, 0);
        typed_call!(FAMILY,0x00da_c450, crate::havok::link_ops::hkpgskbaseagent::hkp_gsk_base_agent_static_get_closest_points(e, Ptr::new(a), Ptr::new(b), Ptr::new(c), Ptr::new(closest)));
        if e.mem.u32(closest + 0x30) == 0 {
            return;
        }
        let collidable = e.mem.u32(b);
        let limit = e.mem.f32(collidable + 0x18);
        let distance = e.mem.f32(closest + 0x2c);
        if limit < distance {
            let record = frame + 0x14;
            let first = e.mem.bytes(closest + 0x10, 0x10);
            e.mem.write(record, &first);
            let second = e.mem.bytes(closest + 0x20, 0x10);
            e.mem.write(record + 0x10, &second);
            e.mem.set_u32(record + 0x20, a);
            e.mem.set_u32(record + 0x24, b);
            e.vcall(collector, 4, &args![record]);
        } else {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(FAMILY,0x00d3_47d0, crate::havok::agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector_ov2(e, body_a, body_b, input, collector));
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d33b90
pub fn hkp_convex_list_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    monitor_start_record(e, LABEL_STATIC_LIST, LABEL_CHECK_HULL);
    e.with_stack(0xc, |e, frame| {
        let flagged = frame.addr();
        e.mem.set_u32(flagged, PENETRATION_FLAG_VTABLE);
        e.mem.set_u8(flagged + 4, 0);
        typed_call!(
            FAMILY,
            0x00da_c2b0,
            crate::havok::link_ops::hkpgskbaseagent::hkp_gsk_base_agent_static_get_penetrations(
                e,
                Ptr::new(body_a.addr()),
                Ptr::new(body_b.addr()),
                input.addr(),
                Ptr::new(flagged)
            )
        );
        if e.mem.u8(flagged + 4) != 0 {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(
                FAMILY,
                0x00d3_4790,
                crate::havok::agent_ops::hkpconvexlistagent::child_walk_stubs_wrap_the_collector(
                    e,
                    body_a,
                    body_b,
                    input,
                    collector.addr()
                )
            );
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d33c80
pub fn hkp_convex_list_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00d3_3b90,
        crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_penetrations(
            e, body_a, body_b, input, collector
        )
    );
}

// Typed from 00d33ef0
pub fn re_entering_multi_contact_mode_resets_the_machine(e: &mut Engine, this: Ptr, word: u32) {
    let this = this.addr();
    let machine = this.wrapping_add(0x30);
    let owner = e.mem.u32(this + 8);
    e.call(MACHINE_CLEANUP, &args![machine, owner, word]);
    e.mem.set_u8(this + 0x84, 0);
    if machine != 0 {
        e.mem.set_u32(machine, 0);
        e.mem.set_u32(machine + 4, 0);
        e.mem.set_u32(machine + 8, 0x8000_0000);
    }
    e.call(MACHINE_RESET, &args![machine]);
    e.mem.set_u32(this + 0x3c, 0);
    e.mem.set_u16(this + 0x86, 0x19);
}

// Typed from 00d346b0
pub fn registration_hands_the_three_tables_to_the_registry(e: &mut Engine, registry: Ptr) {
    let registrations: [AgentRegistration; 3] = [
        (
            [0x00d3_3dd0, 0x00d3_4930, 0x00d3_4970, 0x00d3_49b0],
            1,
            0x16,
            0x12,
        ),
        (
            [0x00d3_43f0, 0x00d3_3b90, 0x00d3_39d0, 0x00d3_3ca0],
            0,
            0x12,
            0x16,
        ),
        (
            [0x00d3_4510, 0x00d3_3b90, 0x00d3_39d0, 0x00d3_3ca0],
            0,
            0x16,
            0x16,
        ),
    ];
    // The exe's 0x14-byte frame holds the table at +0.
    e.with_stack(0x14, |e, frame| {
        let table = frame.addr();
        for (functions, flag, word_1, word_2) in registrations {
            for (slot, function) in functions.iter().enumerate() {
                e.mem.set_u32(
                    table + 4 * u32::try_from(slot).expect("index fits in a game word"),
                    *function,
                );
            }
            e.mem.set_u8(table + 0x10, flag);
            e.mem.set_u8(table + 0x11, 1);
            e.call(
                REGISTER_AGENT_TABLE,
                &args![registry.addr(), table, word_1, word_2],
            );
        }
    });
}

// Typed from 00d34790
pub fn child_walk_stubs_wrap_the_collector(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u8(wrapper + 4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        e.call(
            CHILDREN_PENETRATIONS,
            &args![second.addr(), first.addr(), third.addr(), wrapper],
        );
    });
}

// Typed from 00d347d0
pub fn child_walk_stubs_wrap_the_collector_ov2(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        let far = far_distance_bits(e);
        e.mem.set_u32(wrapper + 4, far);
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        e.call(
            CHILDREN_CLOSEST_POINTS,
            &args![second.addr(), first.addr(), third.addr(), wrapper],
        );
    });
}

// Typed from 00d34900
pub fn deleting_destructors_store_the_vtable_and_free_on_bit_zero(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), COLLECTOR_ARRAY_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        e.vcall(heap, 8, &args![this.addr(), 8u32]);
    }
    this
}

// Typed from 00d34930
pub fn table_stubs_wrap_the_collector_and_swap_the_bodies(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u8(wrapper + 4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        typed_call!(FAMILY,0x00d3_3b90, crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_penetrations(e, second, first, third, Ptr::new(wrapper)));
    });
}

// Typed from 00d34970
pub fn table_stubs_wrap_the_collector_and_swap_the_bodies_ov2(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        let far = far_distance_bits(e);
        e.mem.set_u32(wrapper + 4, far);
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        typed_call!(FAMILY,0x00d3_39d0, crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_static_get_closest_points(e, second, first, third, Ptr::new(wrapper)));
    });
}

// Typed from 00d34aa0
pub fn hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: u32,
    fourth: u32,
) {
    typed_call!(FAMILY,0x00d3_38e0, crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_update_shape_collection_filter(e, this, second, first, third, fourth));
}

// Typed from 00d34ac0
pub fn hkp_symmetric_agent_linear_cast_convex_list_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u8(wrapper + 4, 0);
        e.mem.set_u32(wrapper, WRAPPED_PENETRATION_VTABLE);
        typed_call!(
            FAMILY,
            0x00d3_3c80,
            crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_get_penetrations(
                e,
                _unused_this,
                second,
                first,
                third,
                Ptr::new(wrapper)
            )
        );
    });
}

// Typed from 00d34b00
pub fn hkp_symmetric_agent_linear_cast_convex_list_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    collector: u32,
) {
    e.with_stack(0xc, |e, frame| {
        let wrapper = frame.addr();
        let far = far_distance_bits(e);
        e.mem.set_u32(wrapper + 8, collector);
        e.mem.set_u32(wrapper + 4, far);
        e.mem.set_u32(wrapper, WRAPPED_CLOSEST_VTABLE);
        e.call(
            0x00d3_3b70,
            &args![_unused_this, second, first, third, wrapper,],
        );
    });
}
