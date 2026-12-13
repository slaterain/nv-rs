use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn last_entity(e: &Engine, chain: u32) -> u32 {
    let entities = e.mem.u32(chain + 0x38);
    let count = e.mem.u32(chain + 0x3c);
    e.mem
        .u32(entities.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4))
}
fn report(e: &mut Engine, message: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(builder),
                Ptr::new(message)
            )
        );
        let sink = e.global::<u32>(REPORT_SINK);
        e.vcall(sink, 0xc, &args![1u32, id, buffer, REPORT_FILE, line]);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
const REPORT_FILE: u32 = 0x010e_cc38;
const REPORT_SINK: u32 = 0x0126_8360;
// Typed from 00e5b510
pub fn build_powered_chain(e: &mut Engine, constraints: Ptr, copy_motors: u8) -> Ptr {
    let record = constraints.addr();
    let data_block = allocate_sized(e, 0x40);
    let data = typed_call!(
        FAMILY,
        0x00e3_b8f0,
        crate::havok::sdk::hkppoweredchaindata::powered_chain_construct(e, Ptr::new(data_block))
    )
    .addr();
    let chain_block = allocate_sized(e, 0x48);
    let chain = typed_call!(
        FAMILY,
        0x00dd_0530,
        crate::havok::sdk::hkpconstraintchaininstance::the_constructor_makes_the_action(
            e,
            Ptr::new(chain_block),
            Ptr::new(data)
        )
    )
    .addr();
    let count = e.mem.i32(record + 4);
    let array = e.mem.u32(record);
    let first = e.mem.u32(array);
    let mut start = e.mem.u32(first + 0x14);
    if count > 1 {
        let second = e.mem.u32(array + 4);
        if start == e.mem.u32(second + 0x14) || start == e.mem.u32(second + 0x18) {
            start = e.mem.u32(first + 0x18);
        }
    }
    typed_call!(FAMILY,0x00dd_04d0, crate::havok::sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(chain), Ptr::new(start)));
    if e.mem.i32(record + 4) > 0 {
        let fault = e.with_stack(0x50, |e, frame| {
            let pivot_a = frame.addr();
            let pivot_b = frame.addr() + 0x10;
            let product = frame.addr() + 0x20;
            let motors = frame.addr() + 0x30;
            let mut index = 0u32;
            loop {
                let constraint = e.mem.u32(e.mem.u32(record) + 4 * index);
                if typed_call!(FAMILY,0x00e5_ad40, crate::havok::dispatch_ops::hkpconstraintutils::get_constraint_pivots(e, Ptr::new(constraint), Ptr::new(pivot_a), Ptr::new(pivot_b)))
                    == 1
                {
                    return Some(ChainFault::UnsupportedConstraint);
                }
                let constraint = e.mem.u32(e.mem.u32(record) + 4 * index);
                let entity_a = e.mem.u32(constraint + 0x14);
                if entity_a != last_entity(e, chain) {
                    for word in 0..4 {
                        let first = e.mem.u32(pivot_a + 4 * word);
                        let second = e.mem.u32(pivot_b + 4 * word);
                        e.mem.set_u32(pivot_a + 4 * word, second);
                        e.mem.set_u32(pivot_b + 4 * word, first);
                    }
                    let entity_b = e.mem.u32(constraint + 0x18);
                    if entity_b != last_entity(e, chain) {
                        return Some(ChainFault::NotOrdered);
                    }
                }
                let entity_a = e.mem.u32(constraint + 0x14);
                let entity_b = e.mem.u32(constraint + 0x18);
                typed_call!(FAMILY,0x00c7_4b70, crate::havok::dispatch_ops::bhkragdollcontroller::multiplies_two_quaternions_lane_by_lane(e, Ptr::new(product), Ptr::new(entity_a + 0x160), Ptr::new(entity_b + 0x160)));
                let constraint_data = e.mem.u32(constraint + 0xc);
                typed_call!(FAMILY,0x00e5_ae60, crate::havok::sdk::hkpconstraintutils::get_constraint_motors(e, Ptr::new(constraint_data), Ptr::new(motors), Ptr::new(motors + 4), Ptr::new(motors + 8)));
                let mut twist = e.mem.u32(motors);
                if twist == 0 {
                    return Some(ChainFault::NoMotors);
                }
                let mut cone = e.mem.u32(motors + 4);
                if cone == 0 {
                    cone = twist;
                }
                let mut plane = e.mem.u32(motors + 8);
                if plane == 0 {
                    plane = twist;
                }
                if copy_motors != 0 {
                    twist = e.vcall(twist, 0xc, &args![]).u32();
                    cone = e.vcall(cone, 0xc, &args![]).u32();
                    plane = e.vcall(plane, 0xc, &args![]).u32();
                }
                typed_call!(FAMILY,0x00e3_b850, crate::havok::vector_ops::hkppoweredchaindata::adding_a_link_grows_the_array_only_when_it_is_full(e, Ptr::new(data), pivot_a, pivot_b, product, twist, cone, plane));
                let constraint = e.mem.u32(e.mem.u32(record) + 4 * index);
                let mut next = e.mem.u32(constraint + 0x14);
                if next == last_entity(e, chain) {
                    let records = e.mem.u32(data + 0x18);
                    let used = e.mem.u32(data + 0x1c);
                    e.mem.set_u8(
                        records
                            .wrapping_add(used.wrapping_mul(0x50))
                            .wrapping_sub(4),
                        1,
                    );
                    let constraint = e.mem.u32(e.mem.u32(record) + 4 * index);
                    next = e.mem.u32(constraint + 0x18);
                }
                typed_call!(FAMILY,0x00dd_04d0, crate::havok::sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(chain), Ptr::new(next)));
                index += 1;
                if index as i32 >= e.mem.i32(record + 4) {
                    return None;
                }
            }
        });
        if let Some(fault) = fault {
            let (message, id, line) = match fault {
                ChainFault::UnsupportedConstraint => (0x010e_cc68, 0xabba_d88d, 0xb7),
                ChainFault::NotOrdered => (0x010e_cbd8, 0xabba_d88d, 0xc2),
                ChainFault::NoMotors => (0x010e_cba0, 0xabba_88d3, 0xcf),
            };
            report(e, message, id, line);
            e.call(REMOVE_REFERENCE, &args![data]);
            e.call(REMOVE_REFERENCE, &args![chain]);
            return Ptr::NULL;
        }
    }
    e.call(REMOVE_REFERENCE, &args![data]);
    Ptr::new(chain)
}
enum ChainFault {
    UnsupportedConstraint,
    NotOrdered,
    NoMotors,
}
