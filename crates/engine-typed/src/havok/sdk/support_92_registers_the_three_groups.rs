use engine_core::prelude::*;

// Typed from 00d2dc70
pub fn registers_the_three_groups(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        let groups = [
            (
                [0x00d2_e680u32, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_daf0],
                1u8,
                0xau32,
                0x12u32,
            ),
            (
                [0x00d2_df50, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
                0,
                0x12,
                0xa,
            ),
            (
                [0x00d2_f240, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
                0,
                0xa,
                0xa,
            ),
        ];
        for (functions, first_flag, first_number, second_number) in groups {
            for (index, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    r + u32::try_from(index).expect("index fits in a game word") * 4,
                    function,
                );
            }
            e.mem.set_u8(r + 0x10, first_flag);
            e.mem.set_u8(r + 0x11, 1);
            e.call(
                0x00cf_bbe0,
                &args![queue, record, first_number, second_number],
            );
        }
    });
}
