use engine_core::prelude::*;
const UPDATE_FILTER_ENTRIES: u32 = 0x00da_48e0;
const LINEAR_CAST_BODY: u32 = 0x00d3_4810;
const CLOSEST_POINTS_BODY: u32 = 0x00d3_6920;
const PENETRATIONS_BODY: u32 = 0x00d3_6990;
const LIST_AGENT_VTABLE: u32 = 0x010c_ed34;
const SETUP_ENTRIES: u32 = 0x00da_4430;
// Typed from 00d368c0
pub fn hkp_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: Ptr,
    c: u32,
    d: u32,
) {
    e.with_stack(0x20, |e, record| {
        let at = record.addr();
        let word = e.mem.u32(this.addr() + 8);
        e.mem.set_u32(at + 0x10, c);
        e.mem.set_u32(at, a);
        e.mem.set_u32(at + 0x18, d);
        e.mem.set_u32(at + 4, b.addr());
        e.mem.set_u32(at + 0x14, word);
        let object = e.mem.u32(b.addr());
        let result = e.vcall(object, 0x10, &args![]).u32();
        e.mem.set_u32(at + 0xc, result);
        e.call(UPDATE_FILTER_ENTRIES, &args![this.addr() + 0x10, record]);
    });
}

// Typed from 00d36930
pub fn the_jump_passes_all_five_words_on(e: &mut Engine, a: u32, b: u32, c: u32, d: u32, f: u32) {
    e.call(LINEAR_CAST_BODY, &args![a, b, c, d, f]);
}

// Typed from 00d36940
pub fn hkp_list_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    e.call(CLOSEST_POINTS_BODY, &args![a, b, c, d]);
}

// Typed from 00d36b00
pub fn hkp_list_agent_get_penetrations(e: &mut Engine, _this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    e.call(PENETRATIONS_BODY, &args![a, b, c, d]);
}

// Typed from 00d36b20
pub fn the_constructor_empties_the_array_and_sets_it_up(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, fourth);
    e.mem.set_u32(me, LIST_AGENT_VTABLE);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0x8000_0000);
    let word = e.mem.u32(third.addr());
    e.mem.set_u32(me + 0xc, word);
    e.call(SETUP_ENTRIES, &args![me + 0x10]);
    this
}

// Typed from 00d36bb0
pub fn the_registration_fills_two_records_and_registers_both(e: &mut Engine, record: Ptr) {
    let at = record.addr();
    e.mem.set_u32(at, 0x00d3_6b70);
    e.mem.set_u32(at + 4, 0x00d3_4790);
    e.mem.set_u32(at + 8, 0x00d3_47d0);
    e.mem.set_u32(at + 0xc, 0x00d3_4810);
    e.mem.set_u8(at + 0x10, 0);
    e.mem.set_u8(at + 0x11, 1);
}

// Typed from 00d36c30
pub fn the_registration_fills_two_records_and_registers_both_ov2(e: &mut Engine, record: Ptr) {
    let at = record.addr();
    e.mem.set_u32(at, 0x00d3_6be0);
    e.mem.set_u32(at + 4, 0x00d4_3dc0);
    e.mem.set_u32(at + 8, 0x00d4_3960);
    e.mem.set_u32(at + 0xc, 0x00d4_3b90);
    e.mem.set_u8(at + 0x10, 1);
    e.mem.set_u8(at + 0x11, 1);
}
