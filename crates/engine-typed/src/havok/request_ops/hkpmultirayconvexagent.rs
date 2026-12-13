use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn closest_points(e: &mut Engine, body_a: u32, body_b: u32, collector: u32) {
    monitor_record(e, LABEL_RAY_CONVEX);
    let shape_b = e.mem.u32(body_b);
    let transform_b = e.mem.u32(body_b + 8);
    let transform_a = e.mem.u32(body_a + 8);
    let shape_a = e.mem.u32(body_a);
    e.with_stack(0x110, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0x1c, shape_b);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(s + 0x80),
                Ptr::new(transform_b),
                Ptr::new(transform_a)
            )
        );
        let count = e.mem.u32(shape_a + 0x14) as i32;
        let mut ray = e.mem.u32(shape_a + 0x10);
        e.mem.set_u32(s + 0x70, body_a);
        e.mem.set_u32(s + 0x74, body_b);
        e.mem.set_u32(s + 0x40, 0);
        e.mem.set_u32(s + 0x44, 0);
        for _ in 0..count.max(0) {
            let columns = load_columns(e, s + 0x80);
            e.mem.set_f32(s + 0xd0, 1.0);
            store_transformed_ray(e, ray, &columns, s + 0x20, s + 0x30);
            e.mem.set_u32(s + 0xd4, 0xffff_ffff);
            e.mem.set_u32(s + 0xe0, 0xffff_ffff);
            e.mem.set_u32(s + 0x100, 0);
            e.vcall(shape_b, 0x20, &args![s + 0x17, s + 0x20, s + 0xc0]);
            if e.mem.u8(s + 0x17) != 0 {
                let fraction = x87_quiet(e.mem.f32(s + 0xd0));
                let start = load_vec(e, s + 0x20);
                let end = load_vec(e, s + 0x30);
                let ones = load_vec(e, ONES);
                let along: Vec4 = std::array::from_fn(|lane| {
                    (ones[lane] - fraction) * start[lane] + fraction * end[lane]
                });
                let body_columns = load_columns(e, transform_b);
                let point = transform_point(&body_columns, along);
                store_vec(e, s + 0x50, point);
                let normal = rotate_direction(&body_columns, load_vec(e, s + 0xc0));
                store_vec(e, s + 0x60, normal);
                let length = f64::from(x87_quiet(e.mem.f32(ray + 0xc)));
                let margin = f64::from(x87_quiet(e.mem.f32(shape_a + 0x1c)));
                let distance = crate::native::to_float(
                    (f64::from(fraction) - e.mem.f64(DOUBLE_ONE)) * length + margin,
                );
                e.mem.set_f32(s + 0x6c, distance);
                e.vcall(collector, 4, &args![s + 0x50]);
            }
            ray = ray.wrapping_add(0x20);
        }
    });
    monitor_record(e, LABEL_END);
}
const DOUBLE_ONE: u32 = 0x0101_2070;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_RAY_CONVEX: u32 = 0x010c_eda8;
const ONES: u32 = 0x010e_c7f0;
type Vec4 = [f32; 4];
fn load_columns(e: &Engine, at: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, at + offset))
}
fn load_vec(e: &Engine, at: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn monitor_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn rotate_direction(columns: &[Vec4; 4], v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[1] * columns[1][lane] + v[0] * columns[0][lane]) + v[2] * columns[2][lane]
    })
}
fn store_transformed_ray(
    e: &mut Engine,
    ray: u32,
    columns: &[Vec4; 4],
    start_at: u32,
    end_at: u32,
) {
    let start = transform_point(columns, load_vec(e, ray));
    store_vec(e, start_at, start);
    let end = transform_point(columns, load_vec(e, ray + 0x10));
    store_vec(e, end_at, end);
}
fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn transform_point(columns: &[Vec4; 4], v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[1] * columns[1][lane] + v[0] * columns[0][lane])
            + (v[2] * columns[2][lane] + columns[3][lane])
    })
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d37280
pub fn check_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    collector: Ptr,
) {
    closest_points(e, body_a.addr(), body_b.addr(), collector.addr());
}
