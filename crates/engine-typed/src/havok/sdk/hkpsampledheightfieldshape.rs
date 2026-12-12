use engine_core::prelude::*;
const CAST_RAY_INTERNAL: u32 = 0x00d2_4b50;
const NEAREST_HIT_COLLECTOR_VTABLE: u32 = 0x010c_e304;
// Typed from 00d26080
pub fn hk_sampled_height_field_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    ray: Ptr,
    input: Ptr,
) -> Ptr {
    let fraction = x87_quiet_bits(e.mem.u32(input.addr() + 0x10));
    let hit = e.with_stack(0x10, |e, collector| {
        let collector = collector.addr();
        e.mem.set_u32(collector, NEAREST_HIT_COLLECTOR_VTABLE);
        e.mem.set_u32(collector + 4, fraction);
        e.mem.set_u8(collector + 8, 0);
        e.mem.set_u32(collector + 0xc, input.addr());
        e.call(
            CAST_RAY_INTERNAL,
            &args![this, ray, 0u32, 0u32, 0u32, collector],
        );
        e.mem.u8(collector + 8)
    });
    e.mem.set_u8(found.addr(), hit);
    found
}
