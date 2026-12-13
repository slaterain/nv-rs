use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn draw_entity(e: &mut Engine, this: u32, t: u32, entity: u32) {
    let body = e.mem.u32(entity + 0x10);
    if e.mem.u32(body + 0xc) != 0xa {
        return;
    }
    let owner = e.mem.u32(body + 0x34);
    let container = owner + 0x10;
    let mut key = e.vcall(container, 8, &args![]).u32();
    if key == 0xffff_ffff {
        return;
    }
    loop {
        let shape = e.vcall(container, 0x14, &args![key, t + 0x150]).u32();
        if e.mem.u32(shape + 0xc) == 3 {
            let kind = e.mem.u8(shape + 0x16);
            if kind != 5 && kind != 6 {
                draw_triangle(e, this, t, entity, shape, kind);
            }
        }
        key = e.vcall(container, 0xc, &args![key]).u32();
        if key == 0xffff_ffff {
            break;
        }
    }
}
fn draw_triangle(e: &mut Engine, this: u32, t: u32, entity: u32, shape: u32, kind: u8) {
    let id = entity + 0x10;
    let rows = [0xf0u32, 0x100, 0x110, 0x120].map(|offset| lanes(e, entity + offset));
    let word = u32::from(e.mem.u16(shape + 0x14));
    let p0 = transformed(lanes(e, shape + 0x20), rows);
    store(e, t + 0x50, p0);
    let p1 = transformed(lanes(e, shape + 0x30), rows);
    store(e, t + 0x60, p1);
    let p2 = transformed(lanes(e, shape + 0x40), rows);
    e.mem.set_u32(t + 0x48, word);
    store(e, t + 0x70, p2);
    line(e, this, t + 0x50, t + 0x60, 0xffff_0000, id);
    line(e, this, t + 0x60, t + 0x70, 0xffff_0000, id);
    line(e, this, t + 0x70, t + 0x50, 0xffff_0000, id);
    let sum = add_lanes(
        add_lanes(lanes(e, t + 0x60), lanes(e, t + 0x50)),
        lanes(e, t + 0x70),
    );
    let third = e.mem.f32(THIRD_FLOAT);
    store(e, t + 0x140, mul(sum, [third; 4]));
    typed_call!(FAMILY,0x00dd_d620, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(e, t + 0x50, t + 0x60, t + 0x70, t + 0x90));
    let dot_limit = e.mem.f64(DOT_LIMIT);
    let arc_steps = e.mem.f64(ARC_STEPS);
    for edge in 0..3u32 {
        let next = (edge + 1) % 3;
        let from = lanes(e, t + 0x50 + edge * 0x10);
        let to = lanes(e, t + 0x50 + next * 0x10);
        let delta = sub(to, from);
        let direction = normalised(e, delta);
        store(e, t + 0x100, direction);
        let index = typed_call!(
            FAMILY,
            0x00dd_cdf0,
            crate::havok::scalar::read_packed_field(e, word, edge)
        );
        let fraction = e.mem.f32(EDGE_FRACTION);
        let ones = lanes(e, ONES);
        let from = lanes(e, t + 0x50 + edge * 0x10);
        let to = lanes(e, t + 0x50 + next * 0x10);
        let midpoint = add_lanes(mul(sub(ones, [fraction; 4]), from), mul([fraction; 4], to));
        store(e, t + 0x80, midpoint);
        let entry = ANGLE_TABLE + index * 24 + u32::from(kind) * 4;
        let sine = e.mem.f32(entry);
        let cosine = e.mem.f32(entry + 4);
        let normal = lanes(e, t + 0x90);
        let unit = lanes(e, t + 0x100);
        let cross = sub(mul(zxy(normal), yzx(unit)), mul(yzx(normal), zxy(unit)));
        let turned = add_lanes(mul(cross, [cosine; 4]), mul([sine; 4], normal));
        let w = normalised(e, turned);
        store(e, t + 0xd0, w);
        let mut normal = normal;
        if kind == 4 {
            let mask = [0u32, 1, 2, 3].map(|lane| e.mem.u32(SIGN_MASK + lane * 4));
            normal =
                [0usize, 1, 2, 3].map(|lane| f32::from_bits(normal[lane].to_bits() ^ mask[lane]));
            store(e, t + 0x90, normal);
        }
        let dot = sum_of_three(mul(w, normal));
        if x87_load32(dot.to_bits()) < dot_limit {
            continue;
        }
        store(e, t + 0x130, add_lanes(w, midpoint));
        store(e, t + 0xe0, add_lanes(normal, midpoint));
        line(e, this, t + 0x80, t + 0x130, 0xffff_a500, id);
        line(e, this, t + 0x80, t + 0xe0, 0xffff_a500, id);
        line(e, this, t + 0x80, t + 0x140, 0xff00_8000, id);
        let mut previous = lanes(e, t + 0xd0);
        for step in 1..=10u32 {
            let amount = f32::from_bits(store_float(rounded(f64::from(step) / arc_steps)));
            let ones = lanes(e, ONES);
            let normal_now = lanes(e, t + 0x90);
            let blend = add_lanes(
                mul(sub(ones, [amount; 4]), lanes(e, t + 0xd0)),
                mul([amount; 4], normal_now),
            );
            let arc = normalised(e, blend);
            store(e, t + 0x110, arc);
            let middle = lanes(e, t + 0x80);
            store(e, t + 0xf0, add_lanes(middle, previous));
            store(e, t + 0x120, add_lanes(arc, middle));
            line(e, this, t + 0xf0, t + 0x120, 0xffff_a500, id);
            previous = lanes(e, t + 0x110);
        }
    }
}
const ANGLE_TABLE: u32 = 0x0126_9210;
const ARC_STEPS: u32 = 0x0102_0758;
const DOT_LIMIT: u32 = 0x010d_1640;
const EDGE_FRACTION: u32 = 0x010d_1648;
const ONES: u32 = 0x010e_c7f0;
const SIGN_MASK: u32 = 0x010c_4c00;
const THIRD_FLOAT: u32 = 0x0106_c2e0;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn lanes(e: &Engine, at: u32) -> Lanes {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn line(e: &mut Engine, this: u32, from: u32, to: u32, color: u32, id: u32) {
    let tag = e.mem.u32(DEBUG_TAG);
    let display = e.mem.u32(this.wrapping_sub(0x10));
    e.vcall(display, 0x24, &args![from, to, color, id, tag]);
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] * b[lane])
}
fn normalised(e: &Engine, v: Lanes) -> Lanes {
    let zero = e.mem.f32(ZERO_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let scale = normalising_scale(sum_of_three(mul(v, v)), zero, half, three);
    mul([scale; 4], v)
}
fn store(e: &mut Engine, at: u32, value: Lanes) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(u32::try_from(lane).expect("index fits in a game word") * 4),
            word.to_bits(),
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    [0usize, 1, 2, 3].map(|lane| a[lane] - b[lane])
}
fn transformed(v: Lanes, rows: [Lanes; 4]) -> Lanes {
    let by_x = mul([v[0]; 4], rows[0]);
    let by_y = mul([v[1]; 4], rows[1]);
    let by_z = mul([v[2]; 4], rows[2]);
    add_lanes(add_lanes(by_x, by_y), add_lanes(by_z, rows[3]))
}
fn yzx(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
const DEBUG_TAG: u32 = 0x0126_8fbc;
const HALF_FLOAT: u32 = 0x0101_6248;
type Lanes = [f32; 4];
const THREE_FLOAT: u32 = 0x0101_7718;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
type Vec4 = [f32; 4];
// Typed from 00d62780
pub fn draw_triangle_normals(e: &mut Engine, this: Ptr, source: u32) {
    profile_record(e, 0x010d_164c);
    typed_call!(
        FAMILY,
        0x00c9_1180,
        crate::havok::hkpworld_c::lock_world(e, Ptr::new(source))
    );
    let list = typed_call!(
        FAMILY,
        0x00c9_29e0,
        crate::havok::hkpworld_e::create_physics_system(e, Ptr::new(source))
    )
    .addr();
    e.with_stack(0x350, |e, frame| {
        let t = frame.addr();
        if e.mem.i32(list + 0xc) > 0 {
            let mut index = 0i32;
            loop {
                let items = e.mem.u32(list + 8);
                let entity = e.mem.u32(items.wrapping_add(index as u32 * 4));
                draw_entity(e, this.addr(), t, entity);
                index += 1;
                if index >= e.mem.i32(list + 0xc) {
                    break;
                }
            }
        }
    });
    e.call(0x00c9_05b0, &args![list]);
    typed_call!(
        FAMILY,
        0x00c9_1190,
        crate::havok::hkpworld_c::unlock_world(e, Ptr::new(source))
    );
    profile_record(e, 0x010c_41f8);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
