use engine_core::prelude::*;

// Typed from 00d31730
pub fn builds_the_record_and_calls(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    e.with_stack(0xc, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r + 8, fourth);
        let large = x87_quiet_bits(e.mem.u32(0x0104_da48));
        e.mem.set_u32(r + 4, large);
        e.mem.set_u32(r, 0x010c_e7fc);
        e.call(0x00d3_15d0, &args![this, second, first, third, record]);
    });
}
