use engine_core::prelude::*;

// Typed from 00d44310
pub fn registers_the_two_records(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        for (functions, first_byte, first_number, second_number) in [
            (
                [0x00d4_42c0u32, 0x00d3_4790, 0x00d3_47d0, 0x00d3_4810],
                1u8,
                0xffff_ffffu32,
                7u32,
            ),
            (
                [0x00d4_4280, 0x00d4_3dc0, 0x00d4_3960, 0x00d4_3b90],
                0,
                7,
                0xffff_ffff,
            ),
        ] {
            for (index, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    r + u32::try_from(index).expect("index fits in a game word") * 4,
                    function,
                );
            }
            e.mem.set_u8(r + 0x10, first_byte);
            e.mem.set_u8(r + 0x11, 1);
            e.call(
                0x00cf_bbe0,
                &args![queue, record, first_number, second_number],
            );
        }
    });
}
