use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const CLOSEST_POINTS_WRAPPER_VTABLE: u32 = 0x010c_e7fc;
const WRAPPER_FLOAT: u32 = 0x0104_da48;
const PENETRATIONS_WRAPPER_VTABLE: u32 = 0x010c_e81c;
// Typed from 00d36960
pub fn hkp_list_agent_linear_cast(
    e: &mut Engine,
    _this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_6930,
        crate::havok::dispatch_ops::hkplistagent::the_jump_passes_all_five_words_on(
            e, a, b, c, d, f
        )
    );
}

// Typed from 00d36b70
pub fn allocates_the_agent_and_runs_the_constructor(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x1c);
    typed_call!(
        FAMILY,
        0x00d3_6b20,
        crate::havok::dispatch_ops::hkplistagent::the_constructor_empties_the_array_and_sets_it_up(
            e,
            Ptr::new(agent),
            body_a,
            body_b,
            input,
            contact_mgr
        )
    )
    .cast::<()>()
    .addr()
}

// Typed from 00d36be0
pub fn makes_the_flipped_agent(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x1c);
    typed_call!(
        FAMILY,
        0x00d3_6b20,
        crate::havok::dispatch_ops::hkplistagent::the_constructor_empties_the_array_and_sets_it_up(
            e,
            Ptr::new(agent),
            body_b,
            body_a,
            input,
            contact_mgr
        )
    )
    .cast::<()>();
    e.mem.set_u32(agent, 0x010c_ed70);
    agent
}

// Typed from 00d36c60
pub fn the_registration_fills_two_records_and_registers_both(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, record| {
        e.mem.set_u8(record.addr() + 0x10, 0);
        e.mem.set_u8(record.addr() + 0x11, 0);
        typed_call!(FAMILY,0x00d3_6c30, crate::havok::dispatch_ops::hkplistagent::the_registration_fills_two_records_and_registers_both_ov2(e, record));
        e.call(
            REGISTER_AGENT,
            &args![dispatcher, record, 9u32, 0xffff_ffffu32],
        );
        e.mem.set_u8(record.addr() + 0x10, 0);
        e.mem.set_u8(record.addr() + 0x11, 0);
        typed_call!(FAMILY,0x00d3_6bb0, crate::havok::dispatch_ops::hkplistagent::the_registration_fills_two_records_and_registers_both(e, record));
        e.call(
            REGISTER_AGENT,
            &args![dispatcher, record, 0xffff_ffffu32, 9u32],
        );
    });
}

// Typed from 00d36cc0
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_68c0,
        crate::havok::dispatch_ops::hkplistagent::hkp_list_agent_update_shape_collection_filter(
            e,
            this,
            second,
            Ptr::new(first),
            third,
            fourth
        )
    );
}

// Typed from 00d36ce0
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    let value = x87_quiet(e.global::<f32>(WRAPPER_FLOAT));
    e.with_stack(0xc, |e, wrapper| {
        let at = wrapper.addr();
        e.mem.set_u32(at + 8, fourth);
        e.mem.set_f32(at + 4, value);
        e.mem.set_u32(at, CLOSEST_POINTS_WRAPPER_VTABLE);
        typed_call!(
            FAMILY,
            0x00d3_6940,
            crate::havok::dispatch_ops::hkplistagent::hkp_list_agent_get_closest_points(
                e, this, second, first, third, at
            )
        );
    });
}

// Typed from 00d36d20
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    e.with_stack(0xc, |e, wrapper| {
        let at = wrapper.addr();
        e.mem.set_u32(at + 8, fourth);
        e.mem.set_u8(at + 4, 0);
        e.mem.set_u32(at, PENETRATIONS_WRAPPER_VTABLE);
        typed_call!(
            FAMILY,
            0x00d3_6b00,
            crate::havok::dispatch_ops::hkplistagent::hkp_list_agent_get_penetrations(
                e, this, second, first, third, at
            )
        );
    });
}
