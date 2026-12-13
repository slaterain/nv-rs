use engine_core::prelude::*;

// Typed from 00d85d40
pub fn cleanup_null_pointers_ov2(e: &mut Engine, array: Ptr) {
    let array = array.addr();
    let mut index = i32::from(e.mem.u16(array + 4)) - 1;
    while index >= 0 {
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == 0 {
            let size = e.mem.u16(array + 4).wrapping_add(0xffff);
            e.mem.set_u16(array + 4, size);
            if index < i32::from(size) {
                let mut at = index;
                loop {
                    let data = e.mem.u32(array);
                    let next = e
                        .mem
                        .u32(data.wrapping_add((at as u32).wrapping_mul(4)) + 4);
                    e.mem
                        .set_u32(data.wrapping_add((at as u32).wrapping_mul(4)), next);
                    at += 1;
                    if at >= i32::from(e.mem.u16(array + 4)) {
                        break;
                    }
                }
            }
        }
        index -= 1;
    }
}
