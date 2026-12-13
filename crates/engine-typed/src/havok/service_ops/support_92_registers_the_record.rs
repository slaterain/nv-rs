use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d3fd00
pub fn registers_the_record(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + 0x10, 0);
        e.mem.set_u8(r + 0x11, 0);
        typed_call!(FAMILY,0x00d3_fce0, crate::havok::dispatch_ops::support_92_fills_the_function_words::fills_the_function_words(e, record));
        e.call(0x00cf_bbe0, &args![queue, record, 1u32, 1u32]);
    });
}
