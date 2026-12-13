use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d40130
pub fn registers_the_record(e: &mut Engine, queue: Ptr) {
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
            0x00d4_00f0,
            crate::havok::dispatch_ops::support_93_fills_the_record::fills_the_record(e, record)
        );
        e.call(0x00cf_bd60, &args![queue, record, 4u32, 4u32]);
    });
}
