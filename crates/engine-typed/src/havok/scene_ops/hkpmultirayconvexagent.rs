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
const LABEL_GET_PENETRATIONS: u32 = 0x010c_edb8;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const CLOSEST_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
const BASE_VTABLE: u32 = 0x0102_e388;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d36fc0
pub fn hkp_multi_ray_convex_agent_cleanup(e: &mut Engine, this: Ptr, arg: u32) {
    let t = this.addr();
    let size = e.mem.u32(t + 0x10) as i32;
    for i in 0..size.max(0) as u32 {
        let id = e.mem.u16(e.mem.u32(t + 0xc) + 2 * i);
        if id != 0xffff {
            let owner = e.mem.u32(t + 8);
            e.vcall(owner, 0x14, &args![u32::from(id), arg]);
        }
    }
    e.vcall(t, 0, &args![1u32]);
}

// Typed from 00d37010
pub fn hkp_multi_ray_convex_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    collector: Ptr,
) {
    closest_points(e, body_a.addr(), body_b.addr(), collector.addr());
}

// Typed from 00d374f0
pub fn hkp_multi_ray_convex_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    collector: Ptr,
) {
    let (a, b, c) = (body_a.addr(), body_b.addr(), collector.addr());
    monitor_record(e, LABEL_GET_PENETRATIONS);
    let shape_a = e.mem.u32(a);
    let shape_b = e.mem.u32(b);
    let transform_b = e.mem.u32(b + 8);
    let transform_a = e.mem.u32(a + 8);
    e.with_stack(0xe0, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0x1c, shape_b);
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
        let mut remaining = e.mem.u32(shape_a + 0x14);
        let mut ray = e.mem.u32(shape_a + 0x10);
        e.mem.set_f32(s + 0xa0, 1.0);
        e.mem.set_u32(s + 0x40, 0);
        e.mem.set_u32(s + 0x44, 0);
        e.mem.set_u32(s + 0xa4, 0xffff_ffff);
        e.mem.set_u32(s + 0xd0, 0);
        e.mem.set_u32(s + 0xb0, 0xffff_ffff);
        while remaining != 0 {
            remaining -= 1;
            if e.mem.u8(c + 4) != 0 {
                break;
            }
            let columns = load_columns(e, s + 0x50);
            store_transformed_ray(e, ray, &columns, s + 0x20, s + 0x30);
            e.vcall(shape_b, 0x20, &args![s + 0x1b, s + 0x20, s + 0x90]);
            if e.mem.u8(s + 0x1b) != 0 {
                e.vcall(c, 4, &args![a, b]);
            }
            ray = ray.wrapping_add(0x20);
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d37690
pub fn hkp_multi_ray_convex_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    typed_call!(FAMILY,0x00d3_74f0, crate::havok::scene_ops::hkpmultirayconvexagent::hkp_multi_ray_convex_agent_static_get_penetrations(e, body_a, body_b, input, collector));
}

// Typed from 00d377d0
pub fn the_registration_hands_over_two_records(e: &mut Engine, dispatcher: Ptr) {
    let records = [
        (
            [0x00d3_7780u32, 0x00d3_7860, 0x00d3_78a0, 0x00d3_ac80],
            [1u8, 1],
            (0x12u32, 0x18u32),
        ),
        (
            [0x00d3_7740, 0x00d3_74f0, 0x00d3_7280, 0x00da_f8e0],
            [0, 1],
            (0x18, 0x12),
        ),
    ];
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        for (functions, flags, (type_a, type_b)) in records {
            for (i, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    r + 4 * u32::try_from(i).expect("index fits in a game word"),
                    function,
                );
            }
            e.mem.set_u8(r + 0x10, flags[0]);
            e.mem.set_u8(r + 0x11, flags[1]);
            e.call(REGISTER_AGENT, &args![dispatcher, r, type_a, type_b]);
        }
    });
}

// Typed from 00d378a0
pub fn the_wrapper_copies_the_float_through_the_x87_stack(
    e: &mut Engine,
    a0: Ptr,
    a1: Ptr,
    a2: u32,
    a3: u32,
) {
    e.with_stack(0xc, |e, collector| {
        let c = collector.addr();
        let limit = x87_quiet_bits(e.mem.u32(NEARLY_FLOAT_MAX));
        e.mem.set_u32(c + 8, a3);
        e.mem.set_u32(c + 4, limit);
        e.mem.set_u32(c, CLOSEST_COLLECTOR_VTABLE);
        e.call(0x00d3_7280, &args![a1, a0, a2, collector]);
    });
}

// Typed from 00d37d30
pub fn hkp_multi_ray_convex_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let t = this.addr();
    let heap = allocator(e);
    let capacity_word = e.mem.u32(t + 0x14);
    e.mem.set_u32(t + 0x10, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(t + 0xc);
        e.vcall(
            heap,
            0x10,
            &args![data, (capacity_word & 0x3fff_ffff).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x14, 0x8000_0000);
    e.mem.set_u32(t, BASE_VTABLE);
    if flags & 1 != 0 {
        let heap = allocator(e);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(heap, 8, &args![t, size]);
    }
    this
}
