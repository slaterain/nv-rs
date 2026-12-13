use engine_core::prelude::*;
type Lanes = [f32; 4];
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const GETAABB_TRANSFORM: u32 = 0x0126_8370;
const HALF: u32 = 0x0101_6248;
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const SINGLE_SHAPE_CONTAINER_VTABLE: u32 = 0x010c_6fd0;
const TRANSFORM_SHAPE_VTABLE: u32 = 0x010c_710c;
// Typed from 00c9e1f0
pub fn hkp_convex_shape_get_maximum_projection(e: &mut Engine, this: Ptr, direction: Ptr) -> f32 {
    let vertex = e.with_stack(0x10, |e, out| {
        e.vcall(this.addr(), 0x38, &args![direction, out]);
        load_lanes(e, out.addr())
    });
    let d = load_lanes(e, direction.addr());
    let product: Lanes = std::array::from_fn(|lane| d[lane] * vertex[lane]);
    let dot = product[2] + (product[1] + product[0]);
    let radius = x87_quiet(e.mem.f32(this.addr() + 0x10));
    x87_quiet(crate::native::to_float(f64::from(radius) + f64::from(dot)))
}

// Typed from 00c9e250
pub fn hkp_convex_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    let (low, high) = e.with_stack(0x20, |e, aabb| {
        e.vcall(this.addr(), 0x1c, &args![GETAABB_TRANSFORM, 0.0f32, aabb]);
        (
            load_lanes(e, aabb.addr()),
            load_lanes(e, aabb.addr() + 0x10),
        )
    });
    let half = e.mem.f32(HALF);
    let sum: Lanes = std::array::from_fn(|lane| high[lane] + low[lane]);
    store_lanes(e, out.addr(), sum.map(|v| half * v));
}

// Typed from 00c9e340
pub fn hkp_convex_transform_shape_base_ctor(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
    child: Ptr,
    add_reference: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x10, x87_quiet(second).to_bits());
    e.mem.set_u32(base + 0xc, first);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base, TRANSFORM_SHAPE_VTABLE);
    e.mem.set_u32(base + 0x14, SINGLE_SHAPE_CONTAINER_VTABLE);
    e.mem.set_u32(base + 0x18, child.addr());
    if add_reference == 1 {
        e.call(ADD_REFERENCE, &args![child]);
    }
    this
}
