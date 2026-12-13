use engine_core::prelude::*;
const BUILD_CONFIG_CONSTRUCTOR: u32 = 0x00d7_4d40;
const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
const CONVEX_HULL_BUILD: u32 = 0x00d7_7200;
const CONVEX_HULL_BUILD_INDICES: u32 = 0x00d7_6990;
const CONVEX_HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
const CONVEX_HULL_DESTRUCTOR: u32 = 0x00d7_6940;
const CONVEX_HULL_FETCH_PLANES: u32 = 0x00d7_6250;
const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;
fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits.to_be_bytes()[0] & 0x80) << 24;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
// Typed from 00d5a630
pub fn hk_geometry_utility_create_convex_geometry_ov2(
    e: &mut Engine,
    vertices: u32,
    geometry: u32,
    planes: u32,
) {
    e.with_stack(0x14, |e, hull| {
        e.with_stack(0x10, |e, config| {
            e.call(CONVEX_HULL_CONSTRUCTOR, &args![hull]);
            e.call(BUILD_CONFIG_CONSTRUCTOR, &args![config]);
            e.mem.set_u8(config.addr(), 1);
            let built = e
                .call(CONVEX_HULL_BUILD, &args![hull, vertices, config])
                .i32();
            if built != -1 {
                e.call(CONVEX_HULL_GENERATE_GEOMETRY, &args![hull, 0u32, geometry]);
                let value = x87_to_float(float_to_x87(e.mem.f32(BUILD_INDICES_FLOAT)));
                e.call(CONVEX_HULL_BUILD_INDICES, &args![hull, value, 0u32]);
                e.call(CONVEX_HULL_FETCH_PLANES, &args![hull, planes]);
            }
            e.call(CONVEX_HULL_DESTRUCTOR, &args![hull]);
        });
    });
}
