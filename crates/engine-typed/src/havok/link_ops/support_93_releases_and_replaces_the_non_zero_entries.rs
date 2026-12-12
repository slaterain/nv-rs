use engine_core::prelude::*;

// Typed from 00d409d0
pub fn releases_and_replaces_the_non_zero_entries(e: &mut Engine, first: u32, second: u32) {
    for k in 0..2u32 {
        let slot = first.wrapping_add(k * 4);
        let value = e.mem.u32(second.wrapping_add(k * 4));
        if value != 0 {
            let p = e.mem.u32(slot);
            let held = e.mem.u32(e.mem.u32(p));
            e.call(0x00c9_05b0, &args![held]);
            let p = e.mem.u32(slot);
            let value = e.mem.u32(second.wrapping_add(k * 4));
            e.mem.set_u32(p, value);
        }
    }
}
