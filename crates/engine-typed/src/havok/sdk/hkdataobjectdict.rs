use engine_core::prelude::*;
pub const STRING_DUP: u32 = 0x00cb_1410;
pub const STRING_FREE: u32 = 0x00cb_13c0;
// Typed from 00dca670
pub fn cstring_array_implementation_set_string(e: &mut Engine, this: u32, index: i32, text: u32) {
    let data = e.mem.u32(this + 0xc);
    let old = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
    e.call(STRING_FREE, &args![old]);
    let copy = if text != 0 {
        e.call(STRING_DUP, &args![text]).u32()
    } else {
        0
    };
    let data = e.mem.u32(this + 0xc);
    e.mem
        .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), copy);
}

// Typed from 00dcb120
pub fn struct_array_object_has_member(e: &mut Engine, this: u32, name: u32) -> bool {
    e.with_stack(4, |e, interned_slot| {
        e.vcall(this, 0x60, &args![interned_slot.addr(), name]);
        let interned = e.mem.u32(interned_slot.addr());
        let array = e.mem.u32(this + 0xc);
        let count = e.mem.i32(array + 0x10);
        let mut index = 0;
        if count > 0 {
            let mut record = e.mem.u32(array + 0xc);
            while index < count {
                if interned == e.mem.u32(record) {
                    return true;
                }
                index += 1;
                record = record.wrapping_add(8);
            }
        }
        false
    })
}

// Typed from 00dcb280
pub fn struct_array_implementation_set_size(e: &mut Engine, this: u32, size: i32) {
    let count = e.mem.i32(this + 0x10);
    e.mem.set_i32(this + 0x1c, size);
    let mut index = 0i32;
    if count > 0 {
        loop {
            let records = e.mem.u32(this + 0xc);
            let array = e
                .mem
                .u32(records.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            e.vcall(array, 0x10, &args![size]);
            index += 1;
            if index >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
}
