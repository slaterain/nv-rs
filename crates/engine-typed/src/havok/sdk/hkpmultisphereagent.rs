use engine_core::prelude::*;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
// Typed from 00d44d50
pub fn registration_makes_two_records(e: &mut Engine, dispatcher: u32) {
    for (functions, flipped, first, second) in [
        (
            [0x00d4_4d00u32, 0x00d4_4de0, 0x00d4_4e20, 0x00d4_4e60],
            1u8,
            u32::MAX,
            0x15u32,
        ),
        (
            [0x00d4_4cc0u32, 0x00d4_49f0, 0x00d4_45e0, 0x00d4_47f0],
            0u8,
            0x15u32,
            u32::MAX,
        ),
    ] {
        e.with_stack(0x14, |e, record| {
            let record = record.addr();
            for (slot, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    record + 4 * u32::try_from(slot).expect("index fits in a game word"),
                    function,
                );
            }
            e.mem.set_u8(record + 0x10, flipped);
            e.mem.set_u8(record + 0x11, 1);
            e.call(REGISTER_AGENT, &args![dispatcher, record, first, second]);
        });
    }
}
