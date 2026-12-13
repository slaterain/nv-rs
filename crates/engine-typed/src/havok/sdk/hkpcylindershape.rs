use engine_core::prelude::*;
const CYLINDER_RADIUS: u32 = 0x14;
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn vertex_from_id(e: &mut Engine, this: u32, id: u32) -> Vec4 {
    let bits = id & 0xffff;
    let half: f64 = e.global(HALF_DOUBLE);
    let scale: f32 = e.global(ID_ANGLE_SCALE);
    let step = crate::native::to_float((bits & 0xf) as f64 + half);
    let first = crate::native::to_float(f64::from(step) * f64::from(scale));
    let remainder = crate::native::to_float(1.0 - f64::from(first) * f64::from(first));
    let second = x87_sqrt(e, remainder);
    let (mut factor_u, mut factor_v) = if bits & 0x10 != 0 {
        (second, first)
    } else {
        (first, second)
    };
    if bits & 0x40 == 0 {
        factor_v = -factor_v;
    }
    if bits & 0x20 == 0 {
        factor_u = -factor_u;
    }
    let direction_u = load_vec(e, this + DIRECTION_U);
    let direction_v = load_vec(e, this + DIRECTION_V);
    let radius = e.mem.f32(this + CYLINDER_RADIUS);
    let end = load_vec(e, this + 0x10 * (3 - ((bits >> 7) & 1)));
    std::array::from_fn(|lane| {
        ((factor_v * direction_v[lane]) + (factor_u * direction_u[lane])) * radius + end[lane]
    })
}
const DIRECTION_U: u32 = 0x40;
const DIRECTION_V: u32 = 0x50;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn x87_sqrt(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(e.call(X87_SQRT, &args![f64::from(value)]).f64())
}
const X87_SQRT: u32 = 0x00ec_6040;
const VERTEX_B: u32 = 0x30;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d571a0
pub fn hkp_cylinder_shape_get_cylinder_radius(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + CYLINDER_RADIUS)
}

// Typed from 00d576d0
pub fn hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    for _ in 0..count.max(0) {
        let id = u32::from(e.mem.u16(id_address));
        let vertex = vertex_from_id(e, this.addr(), id);
        store_vec(e, out_address, vertex);
        e.mem.set_u32(out_address + 0xc, id | 0x3f00_0000);
        id_address = id_address.wrapping_add(2);
        out_address = out_address.wrapping_add(0x10);
    }
}

// Typed from 00d57870
pub fn hkp_cylinder_shape_get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_vec(e, this.addr() + VERTEX_B, out.addr());
}
