use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
fn body_inertia_sum(e: &mut Engine, body: u32, source_basis: u32, matrices: u32) -> u32 {
    let inertia = matrices;
    let basis = matrices + 0x30;
    e.vcall(body + 0xe0, 0x24, &args![inertia]);
    for row in 0..3 {
        copy_vector(e, source_basis + 0x10 * row, basis + 0x10 * row);
    }
    typed_call!(
        FAMILY,
        0x00cd_4b60,
        crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_transpose(e, Ptr::new(basis))
    );
    typed_call!(
        FAMILY,
        0x00cd_5880,
        crate::havok::link_ops::hkmatrix3::hk_matrix3_change_basis(
            e,
            Ptr::new(inertia),
            Ptr::new(basis)
        )
    );
    let element = |e: &Engine, offset: u32| x87_load32(e.mem.u32(inertia + offset));
    let lower = store_float(rounded(element(e, 0x28) + element(e, 0x24)));
    let upper = store_float(rounded(element(e, 0x18) + element(e, 0x14)));
    let mut sum = store_float(rounded(x87_load32(lower) + x87_load32(upper)));
    let epsilon = x87_load32(e.mem.u32(FLOAT_EPSILON));
    let mass_factor = e.mem.u32(body + 0x1ac);
    if epsilon < f64::from(f32::from_bits(mass_factor)) {
        let divisor = e.mem.u32(body + 0x1ac);
        sum = store_float(rounded(x87_load32(sum) / x87_load32(divisor)));
    }
    sum
}
fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add_lanes);
    sse(lanes[2], low, add_lanes)
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
const FLOAT_EPSILON: u32 = 0x0104_da4c;
type Lanes = [u32; 4];
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
// Typed from 00e5a800
pub fn set_hinge_pivot_to_optimal_position(e: &mut Engine, constraint: Ptr) {
    let data = e.mem.u32(constraint.addr() + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    if kind != 1 && kind != 2 {
        return;
    }
    let body_a = e.mem.u32(constraint.addr() + 0x14);
    let body_b = e.mem.u32(constraint.addr() + 0x18);
    let (sum_a, sum_b) = e.with_stack(0xc0, |e, frame| {
        let sum_a = body_inertia_sum(e, body_a, data + 0x20, frame.addr());
        let sum_b = body_inertia_sum(e, body_b, data + 0x60, frame.addr() + 0x60);
        (sum_a, sum_b)
    });
    let position_a = load_lanes(e, body_a + 0x170);
    let axis_a = load_lanes(e, data + 0x20);
    let pivot_a = load_lanes(e, data + 0x50);
    let offset_a = lanes_op(pivot_a, position_a, sub);
    let distance_a = lane_sum(lanes_op(axis_a, offset_a, mul));
    let position_b = load_lanes(e, body_b + 0x170);
    let pivot_b = load_lanes(e, data + 0x90);
    let axis_b = load_lanes(e, data + 0x60);
    let offset_b = lanes_op(pivot_b, position_b, sub);
    let distance_b = lane_sum(lanes_op(axis_b, offset_b, mul));

    let sum_a = x87_load32(sum_a);
    let sum_b = x87_load32(sum_b);
    let inverse = x87_load32(store_float(rounded(1.0 / rounded(sum_b + sum_a))));
    let distance_a = x87_load32(distance_a);
    let distance_b = x87_load32(distance_b);
    let difference = x87_load32(store_float(rounded(distance_a - distance_b)));
    let shared = store_float(rounded(rounded(sum_b * difference) * inverse));
    let move_a = store_float(rounded(x87_load32(shared) - distance_a));
    let shared = store_float(rounded(inverse * rounded(sum_a * -difference)));
    let move_b = store_float(rounded(x87_load32(shared) - distance_b));

    let moved = lanes_op([move_a; 4], axis_a, mul);
    let moved = lanes_op(moved, offset_a, add_lanes);
    let moved = lanes_op(moved, position_a, add_lanes);
    store_lanes(e, data + 0x50, moved);
    let moved = lanes_op([move_b; 4], axis_b, mul);
    let moved = lanes_op(moved, offset_b, add_lanes);
    let position_b = load_lanes(e, body_b + 0x170);
    let moved = lanes_op(moved, position_b, add_lanes);
    store_lanes(e, data + 0x90, moved);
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
