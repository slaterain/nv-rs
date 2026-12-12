use engine_core::prelude::*;
const HIT_FRACTION: u32 = 4;
// Typed from 00d983f0
pub fn hkp_kd_tree_world_linear_caster_has_hit(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let record = e.mem.u32(this.addr() + 0xc);
    let found = 1.0f32 > e.mem.f32(record + HIT_FRACTION);
    e.mem.set_u8(out.addr(), u8::from(found));
    out
}

// Typed from 00d98420
pub fn hkp_kd_tree_world_linear_caster_get_hit_fraction(e: &mut Engine, this: Ptr) -> f32 {
    let record = e.mem.u32(this.addr() + 0xc);
    x87_quiet(e.mem.f32(record + HIT_FRACTION))
}
