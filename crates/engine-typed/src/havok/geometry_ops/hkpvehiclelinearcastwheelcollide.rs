use super::layouts::HkpVehicleLinearCastWheelCollide;
use engine_core::prelude::*;

// Typed from 00e36250
pub fn determine_nearest_hit(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    wheel_word: u32,
    entries: Ptr,
) -> u32 {
    let count = e.vcall(this.addr(), 0x34, &args![wheel_word]).i32();
    let mut best = 0u32;
    for index in 0..count {
        let entry = entries
            .addr()
            .wrapping_add(0x28)
            .wrapping_add((index as u32).wrapping_mul(0x40));
        if e.mem.u32(entry + 8) == 0 {
            continue;
        }
        let candidate = e.mem.u32(entry);
        if best == 0 {
            best = candidate;
        } else {
            let candidate_fraction = e.mem.f32(candidate.wrapping_add(0x1c));
            let best_fraction = e.mem.f32(best.wrapping_add(0x1c));
            if candidate_fraction < best_fraction {
                best = candidate;
            }
        }
    }
    best
}
