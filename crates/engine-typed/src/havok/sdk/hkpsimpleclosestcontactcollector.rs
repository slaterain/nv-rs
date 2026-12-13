use engine_core::prelude::*;

// Typed from 00dafc90
pub fn hkp_simple_closest_contact_collector_add_cd_point(e: &mut Engine, this: Ptr, point: Ptr) {
    let base = this.addr();
    let source = point.addr();
    if e.mem.u8(base + 8) != 0 {
        let held = e.mem.f32(base + 0x2c);
        let new = e.mem.f32(source + 0x1c);
        if held.partial_cmp(&new) != Some(std::cmp::Ordering::Greater) {
            return;
        }
    }
    e.mem.set_u8(base + 8, 1);
    for offset in (0..0x20).step_by(4) {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(base + 0x10 + offset, word);
    }
    let distance = e.mem.u32(source + 0x1c);
    e.mem.set_u32(base + 4, x87_quiet_bits(distance));
}
