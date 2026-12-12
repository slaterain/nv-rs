use engine_core::prelude::*;
const LINEAR_CAST: u32 = 0x00da_f8e0;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const SYMMETRIC_LINEAR_CAST: u32 = 0x00d3_ac80;
fn fill_entry(e: &mut Engine, entry: u32, words: [u32; 4], flags: [u8; 2]) {
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            entry + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
    e.mem.set_u8(entry + 0x10, flags[0]);
    e.mem.set_u8(entry + 0x11, flags[1]);
}
// Typed from 00d3ef70
pub fn registration_adds_the_symmetric_then_the_direct_entry(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        fill_entry(
            e,
            entry,
            [0x00d3_e2f0, 0x00d3_f040, 0x00d3_f4c0, SYMMETRIC_LINEAR_CAST],
            [1, 0],
        );
        e.call(REGISTER_AGENT, &args![dispatcher, entry, 5u32, 1u32]);
        fill_entry(
            e,
            entry,
            [0x00d3_e270, 0x00d3_e330, 0x00d3_ebe0, LINEAR_CAST],
            [0, 0],
        );
        e.call(REGISTER_AGENT, &args![dispatcher, entry, 1u32, 5u32]);
    });
}
