use engine_core::prelude::*;

// Typed from 00d41710
pub fn registers_the_group_twice(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + 0x32, 0);
        for offset in [0x18u32, 0x1c, 0x20, 0x24] {
            e.mem.set_u32(r + offset, 0);
        }
        for (offset, function) in [
            (0u32, 0x00d4_0b90u32),
            (0x2c, 0x00d4_0d80),
            (0x28, 0x00d4_1930),
            (0x08, 0x00d4_1860),
            (0x0c, 0x00d4_17b0),
            (0x10, 0x00d4_17f0),
            (0x14, 0x00d4_1830),
            (0x04, 0x00d4_18b0),
        ] {
            e.mem.set_u32(r + offset, function);
        }
        e.mem.set_u8(r + 0x30, 1);
        e.mem.set_u8(r + 0x31, 1);
        e.call(0x00cf_bd60, &args![queue, record, 2u32, 0x12u32]);
        e.mem.set_u8(r + 0x32, 1);
        e.call(0x00cf_bd60, &args![queue, record, 0x12u32, 2u32]);
    });
}

// Typed from 00d417f0
pub fn stores_into_the_first_free_entry(
    e: &mut Engine,
    _unused_1: u32,
    object: u32,
    value: u32,
) -> u32 {
    let count = i32::from(e.mem.u8(object + 0xe));
    let mut index = 0u32;
    if count <= 0 {
        return 0;
    }
    let mut slot = object + 0x12;
    loop {
        if e.mem.u16(slot) == 0xffff {
            e.mem.set_u16(
                object + index * 8 + 0x12,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return index;
        }
        index += 1;
        slot += 8;
        if index as i32 >= count {
            return index;
        }
    }
}

// Typed from 00d41830
pub fn clears_the_first_entry_with_the_id(
    e: &mut Engine,
    _unused_0: u32,
    record: u32,
    id: u32,
) -> u32 {
    let count = u32::from(e.mem.u8(record + 0xe));
    if count == 0 {
        return 0;
    }
    let id = u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]);
    let mut index = 0u32;
    let mut entry = record + 0x10;
    loop {
        if e.mem.u16(entry + 2) == id {
            e.mem.set_u8(entry, 0);
            e.mem.set_u8(entry + 1, 0);
            return index;
        }
        index += 1;
        entry += 8;
        if index >= count {
            return index;
        }
    }
}
