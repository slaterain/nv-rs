use engine_core::prelude::*;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
// Typed from 00d389f0
pub fn registration_makes_two_records(e: &mut Engine, dispatcher: u32) {
    for (functions, flipped, first, second) in [
        (
            [0x00d3_7e60u32, 0x00d3_8ac0, 0x00d3_8ed0, 0x00d3_ac80],
            1u8,
            3u32,
            0x15u32,
        ),
        (
            [0x00d3_7da0u32, 0x00d3_8130, 0x00d3_86c0, 0x00da_f8e0],
            0u8,
            0x15u32,
            3u32,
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
            e.mem.set_u8(record + 0x11, 0);
            e.call(REGISTER_AGENT, &args![dispatcher, record, first, second]);
        });
    }
}
