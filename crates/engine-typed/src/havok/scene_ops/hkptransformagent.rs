use engine_core::prelude::*;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
// Typed from 00d43120
pub fn registration_hands_the_dispatcher_both_entries(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, flag_b, type_a, type_b) in [
            (
                [0x00d4_3030, 0x00d4_32f0, 0x00d4_3330, 0x00d4_3370],
                1u8,
                1u8,
                0xffff_ffffu32,
                0xfu32,
            ),
            (
                [0x00d4_2a70, 0x00d4_2f40, 0x00d4_2e50, 0x00d4_2d60],
                0,
                1,
                0xf,
                0xffff_ffff,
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
