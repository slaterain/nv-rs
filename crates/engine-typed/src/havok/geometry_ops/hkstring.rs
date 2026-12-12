use engine_core::prelude::*;

// Typed from 00cb1290
pub fn hk_string_mem_cmp(e: &mut Engine, left: Ptr, right: Ptr, count: u32) -> i32 {
    let mut a = left.addr();
    let mut b = right.addr();
    let mut remaining = count;
    let mut differs = false;
    while remaining >= 4 {
        if e.mem.u32(a) != e.mem.u32(b) {
            differs = true;
            break;
        }
        remaining -= 4;
        b = b.wrapping_add(4);
        a = a.wrapping_add(4);
    }
    if !differs && remaining == 0 {
        return 0;
    }
    let mut difference = 0i32;
    for index in 0..4u32 {
        if index > 0 && remaining <= index {
            return 0;
        }
        difference =
            i32::from(e.mem.u8(a.wrapping_add(index))) - i32::from(e.mem.u8(b.wrapping_add(index)));
        // The fourth byte falls straight into the sign extraction.
        if difference != 0 || index == 3 {
            break;
        }
    }
    (difference >> 31) | 1
}
