use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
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
fn transform_point(columns: &[Vec4; 4], v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[1] * columns[1][lane] + v[0] * columns[0][lane])
            + (v[2] * columns[2][lane] + columns[3][lane])
    })
}
const SIGN_MASK: u32 = 0x010c_4c00;
// Typed from 00d378e0
pub fn hkp_multi_ray_convex_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let (t, a, b, o) = (this.addr(), body_a.addr(), body_b.addr(), output.addr());
    monitor_record(e, LABEL_RAY_CONVEX);
    let shape_a = e.mem.u32(a);
    let shape_b = e.mem.u32(b);
    let transform_b = e.mem.u32(b + 8);
    let transform_a = e.mem.u32(a + 8);
    e.with_stack(0xe8, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0x1c, shape_a);
        e.mem.set_u32(s + 0x18, shape_b);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(s + 0x50),
                Ptr::new(transform_b),
                Ptr::new(transform_a)
            )
        );
        let count = e.mem.u32(shape_a + 0x14) as i32;
        e.mem.set_u32(s + 0x40, 0);
        e.mem.set_u32(s + 0x44, 0);
        let mut ray = e.mem.u32(shape_a + 0x10);
        for index in 0..count.max(0) as u32 {
            let columns = load_columns(e, s + 0x50);
            e.mem.set_f32(s + 0xb0, 1.0);
            store_transformed_ray(e, ray, &columns, s + 0x20, s + 0x30);
            e.mem.set_u32(s + 0xb4, 0xffff_ffff);
            e.mem.set_u32(s + 0xc0, 0xffff_ffff);
            e.mem.set_u32(s + 0xe0, 0);
            e.vcall(shape_b, 0x20, &args![s + 0x13, s + 0x20, s + 0xa0]);
            let ids = e.mem.u32(t + 0xc);
            if e.mem.u8(s + 0x13) == 0 {
                let id = e.mem.u16(ids + 2 * index);
                if id != 0xffff {
                    let cause = e.mem.u32(o + 4);
                    let owner = e.mem.u32(t + 8);
                    e.vcall(owner, 0x14, &args![u32::from(id), cause]);
                    let ids = e.mem.u32(t + 0xc);
                    e.mem.set_u16(ids + 2 * index, 0xffff);
                }
            } else {
                let fraction = e.mem.f32(s + 0xb0);
                let contact = e.mem.u32(o);
                let ones = load_vec(e, ONES);
                let start = load_vec(e, s + 0x20);
                let end = load_vec(e, s + 0x30);
                let along: Vec4 = std::array::from_fn(|lane| {
                    (ones[lane] - fraction) * start[lane] + fraction * end[lane]
                });
                store_vec(e, s + 0x90, along);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(contact),
                        Ptr::new(transform_b),
                        Ptr::new(s + 0x90)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00c7_f700,
                    crate::havok::maths::set_rotated_dir(
                        e,
                        Ptr::new(contact + 0x10),
                        Ptr::new(transform_b),
                        Ptr::new(s + 0xa0)
                    )
                );
                let length = f64::from(crate::havok::quiet(e.mem.f32(ray + 0xc)));
                let margin = f64::from(crate::havok::quiet(e.mem.f32(shape_a + 0x1c)));
                let stored = crate::havok::quiet(e.mem.f32(s + 0xb0));
                let distance = crate::native::to_float(
                    (f64::from(stored) - e.mem.f64(DOUBLE_ONE)) * length + margin,
                );
                e.mem.set_f32(contact + 0x1c, distance);
                let ids = e.mem.u32(t + 0xc);
                if e.mem.u16(ids + 2 * index) == 0xffff {
                    let owner = e.mem.u32(t + 8);
                    let created = e
                        .vcall(owner, 0xc, &args![a, b, input.addr(), o, 0u32, contact])
                        .u16();
                    let ids = e.mem.u32(t + 0xc);
                    e.mem.set_u16(ids + 2 * index, created);
                }
                let ids = e.mem.u32(t + 0xc);
                let id = e.mem.u16(ids + 2 * index);
                if id != 0xffff {
                    let cursor = e.mem.u32(o);
                    e.mem.set_u32(o, cursor.wrapping_add(0x30));
                    e.mem.set_u32(contact + 0x20, u32::from(id));
                }
            }
            ray = ray.wrapping_add(0x20);
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d37c10
pub fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    a0: Ptr,
    a1: Ptr,
    a2: Ptr,
    output: Ptr,
) {
    let o = output.addr();
    let before = crate::havok::quiet(e.mem.f32(o + 0x3030));
    let mut at = e.mem.u32(o);
    typed_call!(FAMILY,0x00d3_78e0, crate::havok::ray_contacts_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_process_collision(e, this, a1, a0, a2, output));
    while at < e.mem.u32(o) {
        let position = load_vec(e, at);
        let normal = load_vec(e, at + 0x10);
        let moved: Vec4 = std::array::from_fn(|lane| normal[3] * normal[lane] + position[lane]);
        store_vec(e, at, moved);
        for lane in 0..4 {
            let word = e.mem.u32(at + 0x10 + 4 * lane) ^ e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(at + 0x10 + 4 * lane, word);
        }
        at = at.wrapping_add(0x30);
    }
    let after = crate::havok::quiet(e.mem.f32(o + 0x3030));
    if before != after {
        for lane in 0..4 {
            let word = e.mem.u32(o + 0x3020 + 4 * lane) ^ e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(o + 0x3020 + 4 * lane, word);
        }
        let nibbles = e.mem.u8(o + 0x304a);
        let swapped = (nibbles >> 4) | ((nibbles & 0xf) << 4);
        let first = e.mem.u8(o + 0x3049);
        e.mem.set_u8(o + 0x304a, swapped);
        let second = e.mem.u8(o + 0x3048);
        e.mem.set_u8(o + 0x3049, second);
        e.mem.set_u8(o + 0x3048, first);
        let index = u32::from(first)
            .wrapping_add(u32::from(second))
            .wrapping_sub(1);
        let word = e.mem.u16(o + 0x3040);
        let other_at = (o + 0x3040).wrapping_add(index.wrapping_mul(2));
        let other = e.mem.u16(other_at);
        e.mem.set_u16(o + 0x3040, other);
        e.mem.set_u16(other_at, word);
        if e.mem.u8(o + 0x3048) & e.mem.u8(o + 0x3049) == 2 {
            let low = e.mem.u16(o + 0x3042);
            let high = e.mem.u16(o + 0x3044);
            e.mem.set_u16(o + 0x3042, high);
            e.mem.set_u16(o + 0x3044, low);
        }
    }
}
