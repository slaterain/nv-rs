use engine_core::prelude::*;

// Typed from 00dacb20
pub fn answers_the_count_when_the_id_is_missing(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let base = this.addr();
    let count = u32::from(e.mem.u8(base.wrapping_add(0x32)));
    if count == 0 {
        return 0;
    }
    let wanted = u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]);
    let mut index = 0u32;
    let mut slot = base.wrapping_add(0x36);
    loop {
        if e.mem.u16(slot) == wanted {
            return e
                .call(0x00da_e340, &args![base.wrapping_add(0x30), index])
                .u32();
        }
        index += 1;
        slot = slot.wrapping_add(8);
        if index >= count {
            return index;
        }
    }
}

// Typed from 00dacb60
pub fn stores_the_id_in_the_first_free_entry(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let base = this.addr();
    let count = u32::from(e.mem.u8(base.wrapping_add(0x32)));
    if count == 0 {
        return 0;
    }
    let mut index = 0u32;
    let mut slot = base.wrapping_add(0x36);
    loop {
        if e.mem.u16(slot) == 0xffff {
            e.mem.set_u16(
                base.wrapping_add(index.wrapping_mul(8)).wrapping_add(0x36),
                u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            );
            return index;
        }
        index += 1;
        slot = slot.wrapping_add(8);
        if index >= count {
            return index;
        }
    }
}

// Typed from 00dacba0
pub fn clears_the_two_bytes_of_the_entry_with_the_id(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let base = this.addr();
    let count = u32::from(e.mem.u8(base.wrapping_add(0x32)));
    if count == 0 {
        return 0;
    }
    let wanted = u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]);
    let mut index = 0u32;
    let mut entry = base.wrapping_add(0x34);
    loop {
        if e.mem.u16(entry.wrapping_add(2)) == wanted {
            e.mem.set_u8(entry, 0);
            e.mem.set_u8(entry.wrapping_add(1), 0);
            return index;
        }
        index += 1;
        entry = entry.wrapping_add(8);
        if index >= count {
            return index;
        }
    }
}
