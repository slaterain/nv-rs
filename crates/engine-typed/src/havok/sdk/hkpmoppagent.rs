use engine_core::prelude::*;
const BASE_CONSTRUCTOR: u32 = 0x00d2_f980;
const VTABLE_AGENT: u32 = 0x010c_e930;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const BV_TREE_UPDATE_FILTER: u32 = 0x00d2_f760;
const BV_TREE_GET_PENETRATIONS: u32 = 0x00d3_15f0;
const VTABLE_COLLECTOR: u32 = 0x010c_e81c;
// Typed from 00d2f220
pub fn the_constructor_runs_the_base_constructor_and_sets_the_vtable(
    e: &mut Engine,
    this: Ptr,
    value: u32,
) -> Ptr {
    e.call(BASE_CONSTRUCTOR, &args![this, value]);
    e.mem.set_u32(this.addr(), VTABLE_AGENT);
    this
}

// Typed from 00d2f2c0
pub fn three_entries_are_registered_with_their_types(e: &mut Engine, dispatcher: Ptr) {
    let entries: [([u32; 4], [u8; 2], u32, u32); 3] = [
        (
            [0x00d2_fa00, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_daf0],
            [1, 0],
            10,
            0xffff_ffff,
        ),
        (
            [0x00d2_f9d0, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
            [0, 0],
            0xffff_ffff,
            10,
        ),
        (
            [0x00d2_f240, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
            [0, 1],
            10,
            10,
        ),
    ];
    e.with_stack(0x14, |e, entry| {
        for (functions, flags, first, second) in entries {
            for (index, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    entry.addr() + 4 * u32::try_from(index).expect("index fits in a game word"),
                    function,
                );
            }
            e.mem.set_u8(entry.addr() + 0x10, flags[0]);
            e.mem.set_u8(entry.addr() + 0x11, flags[1]);
            e.call(REGISTER_AGENT, &args![dispatcher, entry, first, second]);
        }
    });
}

// Typed from 00d2f3d0
pub fn hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    e.call(
        BV_TREE_UPDATE_FILTER,
        &args![this, second, first, third, fourth],
    );
}

// Typed from 00d2f3f0
pub fn get_penetrations_wraps_the_fourth_word_in_a_collector(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    e.with_stack(0xc, |e, collector| {
        let at = collector.addr();
        e.mem.set_u32(at + 8, fourth);
        e.mem.set_u8(at + 4, 0);
        e.mem.set_u32(at, VTABLE_COLLECTOR);
        // 00d2f41b: `00d315f0` (RET 0x10) is a method; ECX is this function's `this`.
        e.call(
            BV_TREE_GET_PENETRATIONS,
            &args![this, second, first, third, collector],
        );
    });
}
