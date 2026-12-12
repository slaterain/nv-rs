use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT3_READY: u32 = 0x0126_8ad5;
const DISPATCHER_AGENT3: u32 = 0x1e22;
const REGISTER_AGENT3: u32 = 0x00cf_bd60;
// Typed from 00d34d60
pub fn hands_its_last_two_words_to(e: &mut Engine, _unused_0: u32, first: u32, second: u32) -> u32 {
    e.call(0x00da_3510, &args![first, second]).u32()
}

// Typed from 00d34db0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_visit_block_holds_the_words_and_the_two_answers(
    e: &mut Engine,
    _unused_1: u32,
    stream: u32,
    first: Ptr,
    second: Ptr,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) {
    let first_object = e.mem.u32(first.addr());
    let second_object = e.mem.u32(second.addr());
    let first_answer = e.vcall(first_object, 0x10, &args![]).u32();
    let second_answer = e.vcall(second_object, 0x10, &args![]).u32();
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        for (index, word) in [
            first.addr(),
            second.addr(),
            first_answer,
            second_answer,
            fifth,
            sixth,
            seventh,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(block + 4 * u32::try_from(index).expect("index fits in a game word"), word);
        }
        typed_call!(FAMILY,0x00da_4900, crate::havok::object_ops::support_97_the_agents_are_visited_with_the_callback::the_agents_are_visited_with_the_callback(e, stream, block));
    });
}

// Typed from 00d36270
pub fn the_entry_filler_sets_the_functions_and_the_first_flag(e: &mut Engine, entry: Ptr) {
    let entry = entry.addr();
    for (offset, word) in [
        (0, 0x00da_6fa0),
        (0x2c, 0x00d3_5770),
        (0x28, 0),
        (8, 0),
        (0xc, 0),
        (0x10, 0),
        (0x14, 0),
        (0x18, 0x00d3_4db0),
        (0x1c, 0x00d3_4d30),
        (0x20, 0x00d3_4d60),
        (0x24, 0x00d3_4d80),
        (4, 0x00da_6dc0),
    ] {
        e.mem.set_u32(entry + offset, word);
    }
    e.mem.set_u8(entry + 0x30, 1);
}

// Typed from 00d362c0
pub fn registration_covers_the_four_type_pairs(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x40, |e, entry| {
        let entry = entry.addr();
        typed_call!(FAMILY,0x00d3_6270, crate::havok::utility_ops::hkpcollectioncollectionagent3::the_entry_filler_sets_the_functions_and_the_first_flag(e, Ptr::new(entry)));
        e.call(REGISTER_AGENT3, &args![dispatcher, entry, 8u32, 8u32]);
        e.mem.set_u8(entry + 0x31, 1);
        e.mem.set_u8(entry + 0x32, 1);
        for (type_a, type_b) in [(7u32, 8u32), (8, 7), (7, 7)] {
            e.call(REGISTER_AGENT3, &args![dispatcher, entry, type_a, type_b]);
        }
    });
    e.mem.set_u8(dispatcher.addr() + DISPATCHER_AGENT3, 1);
    e.mem.set_u8(AGENT3_READY, 1);
}
