use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

fn negated(e: &Engine, vector: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(vector[lane].to_bits() ^ mask)
    })
}

const SIGN_MASK: u32 = 0x010c_44d0;
const CLOSE_HOLE: u32 = 0x00e2_d1b0;
// Typed from 00df9b50
pub fn the_support_point_of_the_difference_uses_both_shapes(
    e: &mut Engine,
    this: Ptr,
    vec: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    let shape_a = e.mem.u32(t + 0x54);
    e.vcall(shape_a, 0x38, &args![vec, out.addr() + 0x10]);
    let backwards = negated(e, load_vec(e, vec.addr()));
    let c0 = load_vec(e, t);
    let c1 = load_vec(e, t + 0x10);
    let c2 = load_vec(e, t + 0x20);
    let c3 = load_vec(e, t + 0x30);
    let row_x = [c0[0], c1[0], c2[0], c2[1]];
    let row_y = [c0[1], c1[1], c2[1], c2[3]];
    let row_z = [c0[2], c1[2], c2[2], c2[3]];
    let turned: Vec4 = std::array::from_fn(|lane| {
        (backwards[1] * row_y[lane] + backwards[0] * row_x[lane]) + backwards[2] * row_z[lane]
    });
    let shape_b = e.mem.u32(t + 0x58);
    e.with_stack(0x10, |e, tmp| {
        store_vec(e, tmp.addr(), turned);
        e.vcall(shape_b, 0x38, &args![tmp, out.addr() + 0x20]);
    });
    let b = load_vec(e, out.addr() + 0x20);
    let moved: Vec4 = std::array::from_fn(|lane| {
        (b[1] * c1[lane] + b[0] * c0[lane]) + (b[2] * c2[lane] + c3[lane])
    });
    let a = load_vec(e, out.addr() + 0x10);
    store_vec(e, out.addr(), zip_with(a, moved, |x, y| x - y));
}

// Typed from 00df9c90
pub fn expanding_stops_when_the_point_is_inside_the_tolerance(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
) -> u32 {
    let t = this.addr();
    e.with_stack(0x50, |e, frame| {
        let result = frame.addr();
        let first = frame.addr() + 0x10;
        let count_word = frame.addr() + 0x40;
        let edge_word = frame.addr() + 0x44;
        let point = load_vec(e, c.addr());
        for k in 0..3u32 {
            let vertex = e.mem.u32(b.addr() + 0x10 * (k + 1));
            let difference = zip_with(point, load_vec(e, vertex), |x, y| x - y);
            store_vec(e, first + 0x10 * k, difference);
        }
        typed_call!(FAMILY,0x004b_4ab0, crate::havok::maths::rows_times_vector(e, Ptr::new(result), Ptr::new(first), b));
        let found = load_vec(e, result);
        let tolerance = load_vec(e, t + 0x40);
        if found[0] < tolerance[0] || found[1] < tolerance[1] || found[2] < tolerance[2] {
            e.mem.set_u32(d.addr(), 0);
            return 1;
        }
        let checked = typed_call!(FAMILY,0x00df_b040, crate::havok::sdk::support_102_probe_other_than_one_returns_two_without_solving::probe_other_than_one_returns_two_without_solving(e, a, b, c.addr(), Ptr::new(count_word), Ptr::new(edge_word)));
        if checked != 0 {
            e.mem.set_u32(d.addr(), 3);
            return 1;
        }
        let count = e.mem.i32(count_word);
        let room = e
            .mem
            .i32(a.addr() + 0xc)
            .wrapping_sub(e.mem.i32(a.addr() + 0x10));
        if room.wrapping_add(0x64) < count {
            e.mem.set_u32(d.addr(), 2);
            return 1;
        }
        let edges = e.mem.u32(edge_word);
        let closed = e.call(CLOSE_HOLE, &args![a, count, edges, c]).u32();
        if closed != 0 {
            e.mem.set_u32(d.addr(), 3);
            return 1;
        }
        0
    })
}
