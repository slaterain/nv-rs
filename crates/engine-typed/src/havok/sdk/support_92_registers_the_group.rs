use engine_core::prelude::*;

// Typed from 00d39840
pub fn registers_the_group(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + 0x31, 0);
        e.mem.set_u8(r + 0x32, 0);
        for offset in [0x18u32, 0x1c, 0x20, 0x24] {
            e.mem.set_u32(r + offset, 0);
        }
        e.mem.set_u8(r + 0x30, 0);
        for (offset, function) in [
            (0u32, 0x00d3_90a0u32),
            (0x2c, 0x00d3_9390),
            (0x28, 0x00d3_9150),
            (0x08, 0x00d3_90e0),
            (0x0c, 0x00d3_9030),
            (0x10, 0x00d3_9060),
            (0x14, 0x00d3_9090),
            (0x04, 0x00d3_9130),
        ] {
            e.mem.set_u32(r + offset, function);
        }
        e.call(0x00cf_bd60, &args![queue, record, 5u32, 3u32]);
    });
}
