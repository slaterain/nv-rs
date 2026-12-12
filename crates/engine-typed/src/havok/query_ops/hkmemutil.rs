use engine_core::prelude::*;

// Typed from 00d2cb70
pub fn backward_copy_overlaps_correctly_at_every_unit_size(
    e: &mut Engine,
    destination: u32,
    source: u32,
    bytes: u32,
) {
    for unit in [8u32, 4, 2] {
        let whole = bytes & !(unit - 1);
        if whole != 0
            && bytes & (unit - 1) == 0
            && destination & (unit - 1) == 0
            && source & (unit - 1) == 0
        {
            let mut offset = whole;
            while offset != 0 {
                offset -= unit;
                match unit {
                    8 => {
                        let low = e.mem.u32(source + offset);
                        e.mem.set_u32(destination + offset, low);
                        let high = e.mem.u32(source + offset + 4);
                        e.mem.set_u32(destination + offset + 4, high);
                    }
                    4 => {
                        let word = e.mem.u32(source + offset);
                        e.mem.set_u32(destination + offset, word);
                    }
                    _ => {
                        let half = e.mem.u16(source + offset);
                        e.mem.set_u16(destination + offset, half);
                    }
                }
            }
            return;
        }
    }
    for offset in (0..bytes).rev() {
        let byte = e.mem.u8(source + offset);
        e.mem.set_u8(destination + offset, byte);
    }
}
