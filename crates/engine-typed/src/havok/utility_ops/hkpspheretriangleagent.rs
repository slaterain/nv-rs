use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LINEAR_CAST: u32 = 0x00da_f8e0;
fn fill_entry(e: &mut Engine, entry: u32, words: [u32; 4], flags: [u8; 2]) -> u32 {
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            entry + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
    e.mem.set_u8(entry + 0x10, flags[0]);
    e.mem.set_u8(entry + 0x11, flags[1]);
    entry
}
const SYMMETRIC_LINEAR_CAST: u32 = 0x00d3_ac80;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
fn register_entries(e: &mut Engine, dispatcher: Ptr, register: u32) {
    e.with_stack(0x14, |e, entry| {
        typed_call!(
            FAMILY,
            0x00d3_dc10,
            crate::havok::utility_ops::hkpspheretriangleagent::the_symmetric_entry_is_filled(
                e, entry
            )
        );
        e.call(register, &args![dispatcher, entry, 3u32, 1u32]);
        typed_call!(
            FAMILY,
            0x00d3_dbe0,
            crate::havok::utility_ops::hkpspheretriangleagent::the_direct_entry_is_filled(e, entry)
        );
        e.call(register, &args![dispatcher, entry, 1u32, 3u32]);
    });
}
const REGISTER_AGENT_OTHER: u32 = 0x00cf_bcc0;
// Typed from 00d3dbe0
pub fn the_direct_entry_is_filled(e: &mut Engine, entry: Ptr) -> u32 {
    fill_entry(
        e,
        entry.addr(),
        [0x00d3_d1a0, 0x00d3_d3e0, 0x00d3_d8c0, LINEAR_CAST],
        [0, 0],
    )
}

// Typed from 00d3dc10
pub fn the_symmetric_entry_is_filled(e: &mut Engine, entry: Ptr) -> u32 {
    fill_entry(
        e,
        entry.addr(),
        [0x00d3_d240, 0x00d3_dd50, 0x00d3_e110, SYMMETRIC_LINEAR_CAST],
        [1, 0],
    )
}

// Typed from 00d3dc40
pub fn registration_adds_the_symmetric_then_the_direct_entry(e: &mut Engine, dispatcher: Ptr) {
    register_entries(e, dispatcher, REGISTER_AGENT);
}

// Typed from 00d3dca0
pub fn the_other_registration_adds_the_same_entries(e: &mut Engine, dispatcher: Ptr) {
    register_entries(e, dispatcher, REGISTER_AGENT_OTHER);
}
