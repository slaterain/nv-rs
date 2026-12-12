use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d41f00
pub fn registers_the_record_with_the_two_numbers(
    e: &mut Engine,
    queue: Ptr,
    first: u32,
    second: u32,
) {
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + 0x30, 0);
        e.mem.set_u8(r + 0x31, 0);
        e.mem.set_u8(r + 0x32, 0);
        for offset in [0x18u32, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(r + offset, 0);
        }
        typed_call!(
            FAMILY,
            0x00d4_1ec0,
            crate::havok::dispatch_ops::support_93_fills_the_record_group_130::fills_the_record(
                e, record
            )
        );
        e.call(0x00cf_bd60, &args![queue, record, first, second]);
    });
}
