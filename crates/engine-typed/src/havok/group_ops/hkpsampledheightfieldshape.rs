use engine_core::prelude::*;
const CAST_RAY_INTERNAL: u32 = 0x00d2_4b50;
// Typed from 00d26120
pub fn hk_sampled_height_field_shape_cast_sphere(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    extra: u32,
    hits: Ptr,
) {
    let mut radius = x87_quiet_bits(e.mem.u32(input.addr() + 0x30));
    if 0.0 < e.mem.f32(this.addr() + 0x24) {
        radius ^= 0x8000_0000;
    }
    let radius = f32::from_bits(radius);
    let fraction = x87_quiet_bits(e.mem.u32(input.addr() + 0x34));
    e.with_stack(0x30, |e, copy| {
        let copy = copy.addr();
        for word in 0..12 {
            let value = e.mem.u32(input.addr() + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        let second =
            crate::native::to_float(f64::from(radius) + f64::from(x87_quiet(e.mem.f32(copy + 4))));
        e.mem.set_f32(copy + 4, second);
        let sixth = crate::native::to_float(f64::from(radius) + f64::from(e.mem.f32(copy + 0x14)));
        e.mem.set_f32(copy + 0x14, sixth);
        e.call(
            CAST_RAY_INTERNAL,
            &args![this, copy, extra, 1u32, fraction, hits],
        );
    });
}

// Typed from 00d261b0
pub fn nearest_hit_collector_add_ray_hit(e: &mut Engine, this: Ptr, _unused_1: u32, hit: Ptr) {
    let this = this.addr();
    let hit = hit.addr();
    let fraction = e.mem.f32(hit + 0x10);
    if fraction < e.mem.f32(this + 4) {
        e.mem.set_u32(this + 4, x87_quiet_bits(fraction.to_bits()));
        let record = e.mem.u32(this + 0xc);
        for word in 0..4 {
            let value = e.mem.u32(hit + 4 * word);
            e.mem.set_u32(record + 4 * word, value);
        }
        let record = e.mem.u32(this + 0xc);
        let quieted = x87_quiet_bits(e.mem.u32(hit + 0x10));
        e.mem.set_u32(record + 0x10, quieted);
        let record = e.mem.u32(this + 0xc);
        let extra = e.mem.u32(hit + 0x14);
        e.mem.set_u32(record + 0x14, extra);
        let record = e.mem.u32(this + 0xc);
        let index = e.mem.u32(record + 0x40);
        let entry = record
            .wrapping_add(index.wrapping_mul(4))
            .wrapping_add(0x20);
        e.mem.set_u32(entry, u32::MAX);
        e.mem.set_u8(this + 8, 1);
    }
}
