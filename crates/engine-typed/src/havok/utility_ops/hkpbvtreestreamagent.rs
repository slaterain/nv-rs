use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const STREAM_INIT: u32 = 0x00da_4430;
const VTABLE: u32 = 0x010c_e838;
const SYMMETRIC_VTABLE: u32 = 0x010c_e874;
fn allocate_agent(e: &mut Engine, size: u32) -> u32 {
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn register_pair(
    e: &mut Engine,
    dispatcher: Ptr,
    other_type: u32,
    create_symmetric: u32,
    create_direct: u32,
) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, flag_b, type_a, type_b) in [
            (
                [create_symmetric, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_e9f0],
                1u8,
                1u8,
                8u32,
                other_type,
            ),
            (
                [
                    create_direct,
                    STATIC_GET_PENETRATIONS,
                    STATIC_GET_CLOSEST_POINTS,
                    STATIC_LINEAR_CAST,
                ],
                0,
                1,
                other_type,
                8,
            ),
        ] {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    entry + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, flag_b);
            e.call(REGISTER_AGENT, &args![dispatcher, entry, type_a, type_b]);
        }
    });
}
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const STATIC_GET_CLOSEST_POINTS: u32 = 0x00d3_1110;
const STATIC_GET_PENETRATIONS: u32 = 0x00d3_12f0;
const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
fn flip_toi_words(e: &mut Engine, base: u32) {
    let packed = e.mem.u8(base + 0xa);
    let swapped = (packed >> 4) | ((packed & 0xf) << 4);
    let old_9 = e.mem.u8(base + 9);
    e.mem.set_u8(base + 0xa, swapped);
    let old_8 = e.mem.u8(base + 8);
    e.mem.set_u8(base + 9, old_8);
    e.mem.set_u8(base + 8, old_9);
    let index = u32::from(old_9)
        .wrapping_add(u32::from(old_8))
        .wrapping_sub(1);
    let other_at = base.wrapping_add(index.wrapping_mul(2));
    let first = e.mem.u16(base);
    let other = e.mem.u16(other_at);
    e.mem.set_u16(base, other);
    e.mem.set_u16(other_at, first);
    if e.mem.u8(base + 8) & e.mem.u8(base + 9) == 2 {
        let at_2 = e.mem.u16(base + 2);
        let at_4 = e.mem.u16(base + 4);
        e.mem.set_u16(base + 2, at_4);
        e.mem.set_u16(base + 4, at_2);
    }
}
// Typed from 00d2def0
pub fn constructor_builds_an_empty_agent(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    input: Ptr,
    contact_mgr: u32,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 8, contact_mgr);
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0);
    e.mem.set_u32(at + 0x38, EMPTY_CAPACITY);
    let dispatcher = e.mem.u32(input.addr());
    e.mem.set_u32(at + 0xc, dispatcher);
    for word in 0..8 {
        e.mem.set_u32(at + 0x10 + 4 * word, 0);
    }
    e.call(STREAM_INIT, &args![at + 0x30]);
    this
}

// Typed from 00d2e5a0
pub fn create_asks_the_mediator_and_makes_the_agent_it_names(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    if contact_mgr == 0 {
        let agent = allocate_agent(e, 0x40);
        typed_call!(
            FAMILY,
            0x00d2_def0,
            crate::havok::utility_ops::hkpbvtreestreamagent::constructor_builds_an_empty_agent(
                e,
                Ptr::new(agent),
                body_b.addr(),
                body_a.addr(),
                input,
                0
            )
        )
        .cast::<()>();
        e.mem.set_u32(agent, SYMMETRIC_VTABLE);
        return agent;
    }
    let mediator = e.mem.u32(input.addr() + 0x10);
    let kind = e.vcall(mediator, 0xc, &args![body_a, body_b, input]).u32();
    match kind {
        1 => {
            let agent = allocate_agent(e, 0x38);
            typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(agent), body_a.addr(), body_b.addr(), input.addr(), contact_mgr)).addr()
        }
        0 | 2 => {
            let agent = allocate_agent(e, 0x40);
            typed_call!(
                FAMILY,
                0x00d2_def0,
                crate::havok::utility_ops::hkpbvtreestreamagent::constructor_builds_an_empty_agent(
                    e,
                    Ptr::new(agent),
                    body_a.addr(),
                    body_b.addr(),
                    input,
                    contact_mgr
                )
            )
            .cast::<()>()
            .addr()
        }
        _ => 0,
    }
}

// Typed from 00d2e6d0
pub fn registration_for_the_types_8_and_0x12(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x12, 0x00d2_e680, 0x00d2_df50);
}

// Typed from 00d2e760
pub fn registration_for_the_types_8_and_0x18(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x18, 0x00d2_e680, 0x00d2_df50);
}

// Typed from 00d2e8e0
pub fn registration_for_the_types_8_and_0x16(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x16, 0x00d2_e7f0, 0x00d2_e5a0);
}

// Typed from 00d2eb50
pub fn flip_toi_words_turns_the_block_at_this(e: &mut Engine, this: Ptr) {
    flip_toi_words(e, this.addr());
}
