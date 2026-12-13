use engine_core::prelude::*;

// Typed from 00cb1810
pub fn slot_bytes_is_a_power_of_two_slot_count(_e: &mut Engine, count: i32) -> u32 {
    let wanted = count.wrapping_add(count);
    let mut slots = 8i32;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    (slots as u32) << 4
}
