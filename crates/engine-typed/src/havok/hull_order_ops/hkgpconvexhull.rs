use super::layouts::HkgpConvexHullImpl;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn fld(value: f32) -> f64 {
    f64::from(crate::havok::quiet(value))
}
fn squared_distance(vector: Vec4, centre: Vec4) -> f32 {
    let difference = sub(vector, centre);
    sum3(mul(difference, difference))
}
fn store_bits_at(e: &mut Engine, at: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const SORT_NEGATIVE_ONE: u32 = 0x0101_a6b0;
fn assert_indices(e: &mut Engine, implementation: Ptr<HkgpConvexHullImpl>, break_address: u32) {
    if !e.get(implementation, HkgpConvexHullImpl::indices_valid) {
        report_with_number(
            e,
            MESSAGE_NO_INDEX,
            implementation.addr() + 0x1b0,
            0x79f9_d886,
            0x148,
            break_address,
        );
    }
}
fn grid_coordinate(e: &mut Engine, limits: &GridLimits, value: f32) -> i32 {
    let quiet = crate::havok::quiet(value);
    let m = if fld(quiet) > limits.top_double {
        crate::havok::quiet(limits.top_float)
    } else {
        quiet
    };
    let (rounding, base) = if fld(m) < limits.bottom_double {
        (
            crate::havok::quiet(limits.round_down),
            crate::havok::quiet(limits.bottom_float),
        )
    } else if fld(m) < 0.0 {
        (crate::havok::quiet(limits.round_down), m)
    } else {
        (crate::havok::quiet(e.mem.f32(HALF_FLOAT)), m)
    };
    let sum = fld(rounding) + fld(base);
    e.call(FTOL, &args![sum]).i32()
}
fn grid_limits(e: &Engine) -> GridLimits {
    GridLimits {
        top_double: e.global(GRID_MAX_DOUBLE),
        top_float: e.global(GRID_MAX_FLOAT),
        bottom_double: e.global(GRID_MIN_DOUBLE),
        bottom_float: e.global(GRID_MIN_FLOAT),
        round_down: e.global(GRID_ROUND_DOWN),
    }
}
fn product_64(e: &mut Engine, first: i32, second: i32) -> i64 {
    e.call(
        ALLMUL,
        &args![
            first as u32,
            (first >> 31) as u32,
            second as u32,
            (second >> 31) as u32
        ],
    )
    .u64() as i64
}
const ALLMUL: u32 = 0x00ec_c300;
const FTOL: u32 = 0x00ec_62c0;
const GRID_MAX_DOUBLE: u32 = 0x010d_3698;
const GRID_MAX_FLOAT: u32 = 0x010d_3690;
const GRID_MIN_DOUBLE: u32 = 0x010d_3688;
const GRID_MIN_FLOAT: u32 = 0x010d_3694;
const GRID_ROUND_DOWN: u32 = 0x0102_295c;
struct GridLimits {
    top_double: f64,
    top_float: f32,
    bottom_double: f64,
    bottom_float: f32,
    round_down: f32,
}
const HALF_FLOAT: u32 = 0x0101_6248;
const MESSAGE_NO_INDEX: u32 = 0x010d_3574;
fn report_with_number(
    e: &mut Engine,
    message: u32,
    number_address: u32,
    id: u32,
    line: u32,
    break_address: u32,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), buffer, 0x200u32));
            let number = e.mem.u32(number_address);
            let text = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(message))).addr();
            let text = typed_call!(FAMILY,0x00cc_02d0, crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov4(e, Ptr::new(text), number)).addr();
            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(text), Ptr::new(REPORT_CLOSE)));
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![3u32, id, buffer, REPORT_FILE, line])
                .u32();
            if answer != 0 {
                panic!("INT3 at {break_address:08x} (assertion break)");
            }
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const REPORT_CLOSE: u32 = 0x0103_d078;
const REPORT_FILE: u32 = 0x010d_3540;
const REPORT_SINK: u32 = 0x0126_8360;
// Typed from 00d7a420
pub fn sort_node_pointers(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    visit_sort_node_pointers(e, data, low, high, centre)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sort_node_pointers(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    let key = |e: &Engine, index: i32| -> i32 {
        let node = e.mem.u32(data.wrapping_add(4 * index as u32));
        e.mem.i32(node + 0x38)
    };
    let mut low = low;
    loop {
        let middle = (low.wrapping_add(high)) >> 1;
        let pivot = e.mem.u32(data.wrapping_add(4 * middle as u32));
        let mut left = low;
        let mut right = high;
        loop {
            let pivot_key = e.mem.i32(pivot + 0x38);
            while key(e, left) < pivot_key {
                left += 1;
            }
            while pivot_key < key(e, right) {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let at_left = data.wrapping_add(4 * left as u32);
                let at_right = data.wrapping_add(4 * right as u32);
                let a = e.mem.u32(at_left);
                let b = e.mem.u32(at_right);
                e.mem.set_u32(at_right, a);
                e.mem.set_u32(at_left, b);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sort_node_pointers(e, data, low, right, centre);
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7aaf0
pub fn sort_by_distance(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    visit_sort_by_distance(e, data, low, high, centre)
}

fn visit_sort_by_distance(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    let element = |index: i32| data.wrapping_add((index as u32).wrapping_shl(4));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = load_vec(e, element(middle));
        let mut left = low;
        let mut right = high;
        loop {
            let centre_vector = load_vec(e, centre.addr());
            let pivot_distance = squared_distance(pivot, centre_vector);
            while fld(pivot_distance)
                > fld(squared_distance(load_vec(e, element(left)), centre_vector))
            {
                left += 1;
            }
            while fld(squared_distance(load_vec(e, element(right)), centre_vector))
                > fld(pivot_distance)
            {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_right = load_bits(e, element(right));
                let from_left = load_bits(e, element(left));
                store_bits_at(e, element(right), from_left);
                store_bits_at(e, element(left), from_right);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sort_by_distance(e, data, low, right, centre);
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7af90
pub fn sort_grid_records(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_grid_records(e, data, low, high, extra)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sort_grid_records(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_shl(6));
    let key = |e: &Engine, index: i32| -> [i32; 3] {
        let at = record(index);
        [
            e.mem.i32(at + 0x20),
            e.mem.i32(at + 0x24),
            e.mem.i32(at + 0x28),
        ]
    };
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = key(e, middle);
        let mut left = low;
        let mut right = high;
        loop {
            while key(e, left) < pivot {
                left += 1;
            }
            while pivot < key(e, right) {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let (from_right, from_left) = (record(right), record(left));
                let mut saved = [0u32; 10];
                for (word, slot) in saved.iter_mut().enumerate() {
                    *slot = e.mem.u32(
                        from_right
                            + 0x10
                            + 4 * u32::try_from(word).expect("index fits in a game word"),
                    );
                }
                saved[7] = crate::havok::quiet_bits(saved[7]);
                for word in 0..10u32 {
                    let value = e.mem.u32(from_left + 0x10 + 4 * word);
                    let value = if word == 7 {
                        crate::havok::quiet_bits(value)
                    } else {
                        value
                    };
                    e.mem.set_u32(from_right + 0x10 + 4 * word, value);
                }
                for (word, value) in saved.iter().enumerate() {
                    e.mem.set_u32(
                        from_left
                            + 0x10
                            + 4 * u32::try_from(word).expect("index fits in a game word"),
                        *value,
                    );
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sort_grid_records(e, data, low, right, extra);
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b160
pub fn sort_weights(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_weights(e, data, low, high, extra)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sort_weights(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    let minus_one: f64 = e.global(SORT_NEGATIVE_ONE);
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_mul(12));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = fld(e.mem.f32(record(middle) + 8));
        let mut left = low;
        let mut right = high;
        loop {
            while (fld(e.mem.f32(record(left) + 8)) - pivot) * minus_one > 0.0 {
                left += 1;
            }
            while (pivot - fld(e.mem.f32(record(right) + 8))) * minus_one > 0.0 {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                for word in 0..3u32 {
                    let a = e.mem.u32(record(right) + 4 * word);
                    let b = e.mem.u32(record(left) + 4 * word);
                    e.mem.set_u32(record(right) + 4 * word, b);
                    e.mem.set_u32(record(left) + 4 * word, a);
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sort_weights(e, data, low, right, extra);
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b270
pub fn sort_scores(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_scores(e, data, low, high, extra)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sort_scores(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_shl(3));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = fld(e.mem.f32(record(middle) + 4));
        let mut left = low;
        let mut right = high;
        loop {
            while fld(e.mem.f32(record(left) + 4)) - pivot > 0.0 {
                left += 1;
            }
            while pivot - fld(e.mem.f32(record(right) + 4)) > 0.0 {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                for word in 0..2u32 {
                    let a = e.mem.u32(record(right) + 4 * word);
                    let b = e.mem.u32(record(left) + 4 * word);
                    e.mem.set_u32(record(right) + 4 * word, b);
                    e.mem.set_u32(record(left) + 4 * word, a);
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_sort_scores(e, data, low, right, extra);
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b330
pub fn contains_hull_point(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    point: Ptr,
    exact: u8,
    tolerance: f32,
) -> bool {
    let at = this.addr();
    if exact == 0 {
        let limits = grid_limits(e);
        let cell: Vec4 =
            std::array::from_fn(|lane| {
                f32::from_bits(e.mem.u32(
                    point.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                ))
            });
        let offset = load_vec(e, at + 0xf0);
        let scale = load_vec(e, at + 0x100);
        let q = mul(sub(cell, offset), scale);
        let mut outside = false;
        let mut integers = [0i32; 3];
        for (lane, integer) in integers.iter_mut().enumerate() {
            let high = fld(q[lane]) > limits.top_double;
            let low = !high && fld(limits.bottom_float) > fld(q[lane]);
            outside |= high || low;
            *integer = grid_coordinate(e, &limits, q[lane]);
        }
        if outside {
            return false;
        }
        let mut node = e.mem.u32(at + 0x3c);
        while node != 0 {
            let normal_z = e.mem.i32(node + 0x28);
            let product_2 = product_64(e, normal_z, integers[2]);
            let normal_y = e.mem.i32(node + 0x24);
            let product_1 = product_64(e, normal_y, integers[1]);
            let sum = product_2.wrapping_add(product_1);
            let normal_x = e.mem.i32(node + 0x20);
            let product_0 = product_64(e, normal_x, integers[0]);
            let constant =
                i64::from(e.mem.u32(node + 0x30)) | i64::from(e.mem.i32(node + 0x34)) << 32;
            let total = sum.wrapping_add(product_0).wrapping_add(constant);
            if total > 0 {
                return false;
            }
            node = e.mem.u32(node);
        }
        true
    } else {
        assert_indices(e, this, 0x00d7_b57d);
        let count = e.mem.i32(at + 0x58);
        if count <= 0 {
            return true;
        }
        let limit = fld(tolerance);
        let planes = e.mem.u32(at + 0x54);
        let vector = load_vec(e, point.addr());
        let mut plane = planes;
        let mut index = 0;
        loop {
            let values = load_vec(e, plane);
            let products = mul(values, vector);
            let distance = crate::havok::quiet(sum3(products) + values[3]);
            if fld(distance) > limit {
                return false;
            }
            index += 1;
            plane = plane.wrapping_add(0x10);
            if index >= count {
                break;
            }
        }
        true
    }
}
