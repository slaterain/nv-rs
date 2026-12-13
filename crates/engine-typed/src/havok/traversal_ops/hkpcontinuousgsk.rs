use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INTERPOLATE_TRANSFORM: u32 = 0x00cf_1710;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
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
fn transpose_rows(rows: [Lanes; 3]) -> [Lanes; 3] {
    let [row0, row1, row2] = rows;
    [
        [row0[0], row1[0], row2[0], row2[1]],
        [row0[1], row1[1], row2[1], row2[3]],
        [row0[2], row1[2], row2[2], row2[3]],
    ]
}
type Lanes = [u32; 4];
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
// Typed from 00db4b50
pub fn collide_init_matrices(e: &mut Engine, state: Ptr, fraction: u32, out: Ptr) {
    let state = state.addr();
    let out = out.addr();
    let times = e.mem.u32(state + 0x40);
    let first_body = e.mem.u32(state);
    let span_value = rounded(x87_load32(e.mem.u32(times + 8)) * x87_load32(fraction));
    let span = x87_quiet_bits(store_float(span_value));
    let start = x87_quiet_bits(e.mem.u32(times));
    e.call(
        INTERPOLATE_TRANSFORM,
        &args![first_body + 0x40, start, span, out],
    );
    let second_body = e.mem.u32(state + 4);
    e.call(
        INTERPOLATE_TRANSFORM,
        &args![second_body + 0x40, start, span, out + 0x40],
    );
    typed_call!(
        FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(out + 0x80),
            Ptr::new(out),
            Ptr::new(out + 0x40)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f700,
        crate::havok::maths::set_rotated_dir(
            e,
            Ptr::new(out + 0xc0),
            Ptr::new(out + 0x80),
            Ptr::new(state + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(out + 0xd0),
            Ptr::new(out + 0x80),
            Ptr::new(state + 0x30)
        )
    );
    let offset = x87_quiet_bits(e.mem.u32(state + 0x14)) ^ 0x8000_0000;
    e.mem.set_u32(out + 0xcc, offset);
    let first_body = e.mem.u32(state);
    copy_vector(e, first_body + 0x80, out + 0x110);

    // The three rows transposed into columns.
    let rows = [0, 0x10, 0x20].map(|row| load_lanes(e, out + row));
    let columns = transpose_rows(rows);
    for row in 0..2 {
        let v = load_lanes(e, state + 0x60 + 0x10 * row);
        let spread = |lane: usize| [v[lane]; 4];
        let from_y = lanes_op(spread(1), columns[1], mul);
        let from_x = lanes_op(spread(0), columns[0], mul);
        let sum = lanes_op(from_y, from_x, add_lanes);
        let from_z = lanes_op(spread(2), columns[2], mul);
        store_lanes(e, out + 0xf0 + 0x10 * row, lanes_op(sum, from_z, add_lanes));
    }
    let second_body = e.mem.u32(state + 4);
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(out + 0x120),
            Ptr::new(out + 0x80),
            Ptr::new(second_body + 0x80)
        )
    );
    typed_call!(
        FAMILY,
        0x004b_4ab0,
        crate::havok::maths::rows_times_vector(
            e,
            Ptr::new(out + 0xe0),
            Ptr::new(out),
            Ptr::new(state + 0x50)
        )
    );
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
