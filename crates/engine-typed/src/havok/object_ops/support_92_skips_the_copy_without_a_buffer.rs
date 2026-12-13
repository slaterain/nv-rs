use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_BYTES: u32 = 0x00ec_44d0;
// Typed from 00d33600
pub fn skips_the_copy_without_a_buffer(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    target: Ptr,
    notifier: Ptr,
) {
    let me = this.addr();
    let record = target.addr();
    let theirs = x87_load32(e.mem.u32(record + 0x3030));
    let ours = x87_load32(e.mem.u32(me + 0x1030));
    if ours != theirs {
        let key = e.mem.u32(record + 4);
        e.vcall(notifier.addr(), 0x20, &args![key, record + 0x3050]);
        typed_call!(
            FAMILY,
            0x00d3_3330,
            crate::havok::sdk::hkpconvexlistagent3::copy_record(
                e,
                Ptr::new(record + 0x3010),
                Ptr::new(me + 0x1010)
            )
        );
    }
    let head = e.mem.u32(me);
    e.mem.set_u32(record, head);
    let buffer = e.mem.u32(record + 0x3080);
    if buffer != 0 {
        e.call(COPY_BYTES, &args![buffer, me + 4, 0x1008u32]);
    }
}

// Typed from 00d33670
pub fn copies_the_record(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let me = this.addr();
    let from = source.addr();
    let head = e.mem.u32(from);
    let large = x87_quiet_bits(e.mem.u32(0x0104_da48));
    e.mem.set_u32(me + 0x1030, large);
    e.mem.set_u32(me, head);
    e.mem.set_u32(me + 0x1050, 0);
    e.mem.set_u32(me + 0x1054, 0);
    for (source_offset, our_offset) in [(0x3010u32, 0x1010u32), (0x3020, 0x1020)] {
        for lane in 0..4 {
            let value = e.mem.u32(from + source_offset + lane * 4);
            e.mem.set_u32(me + our_offset + lane * 4, value);
        }
    }
    for (source_offset, our_offset) in [
        (0x3030u32, 0x1030u32),
        (0x3034, 0x1034),
        (0x3040, 0x1040),
        (0x3044, 0x1044),
        (0x3048, 0x1048),
        (0x304c, 0x104c),
    ] {
        let value = e.mem.u32(from + source_offset);
        e.mem.set_u32(me + our_offset, value);
    }
    for word in 0..12 {
        let value = e.mem.u32(from + 0x3050 + word * 4);
        e.mem.set_u32(me + 0x1050 + word * 4, value);
    }
    let buffer = e.mem.u32(from + 0x3080);
    if buffer != 0 {
        e.call(COPY_BYTES, &args![me + 4, buffer, 0x1008u32]);
    }
    this
}
