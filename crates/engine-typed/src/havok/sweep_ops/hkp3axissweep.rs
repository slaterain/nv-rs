use super::layouts::Hkp3AxisSweep;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn lane_greater(a: i16, b: i16) -> i16 {
    if a > b {
        -1
    } else {
        0
    }
}
const OFFSET_LOW: u32 = 0x40;
const SCALE: u32 = 0x60;
const SCALE_FLOAT: u32 = 0x010c_d5b0;
const SIGN_MASK: u32 = 0x010c_44d0;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::addps(a, b)
}
fn load_mask(e: &Engine, addr: u32) -> [u32; 4] {
    [
        e.mem.u32(addr),
        e.mem.u32(addr + 4),
        e.mem.u32(addr + 8),
        e.mem.u32(addr + 12),
    ]
}
fn load_vec4(e: &Engine, addr: u32) -> Vec4 {
    [
        e.mem.f32(addr),
        e.mem.f32(addr + 4),
        e.mem.f32(addr + 8),
        e.mem.f32(addr + 12),
    ]
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::mulps(a, b)
}
fn refined_reciprocal(e: &Engine, scale: u32) -> Vec4 {
    let mut x = load_vec4(e, scale);
    x[3] = e.mem.f32(ONES + 12);
    let r = x.map(rcp_estimate);
    let rx = mul4(r, x);
    sub4(add4(r, r), mul4(rx, r))
}
fn store_vec4(e: &mut Engine, addr: u32, v: Vec4) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}
fn xor4(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i]))
}
const ONES: u32 = 0x010c_7170;
type Vec4 = [f32; 4];
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::subps(a, b)
}
const OFFSET_HIGH: u32 = 0x50;
const OFFSET_HIGH_32: u32 = 0x80;
const OFFSET_LOW_32: u32 = 0x70;
const SCALE_32: u32 = 0x90;
const INVERSE_SCALE_FLOAT: u32 = 0x010c_d5b4;
const WORLD_MAX: u32 = 0x30;
const WORLD_MIN: u32 = 0x20;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn x87_inverse(divisor: f32) -> f32 {
    crate::native::to_float(1.0f64 / divisor as f64)
}
const AXIS_ARRAYS: [u32; 3] = [0xac, 0xb8, 0xc4];
const AXIS_NODE_FIELDS: [[u32; 2]; 3] = [[8, 10], [0, 4], [2, 6]];
fn push_handle_pair(e: &mut Engine, pairs: u32, first: u32, second: u32) {
    array_make_room(e, pairs, 8);
    let size = e.mem.u32(pairs + 4);
    let slot = e.mem.u32(pairs) + size * 8;
    e.mem.set_u32(pairs + 4, size + 1);
    let first_handle = e.mem.u32(first + 0xc);
    e.mem.set_u32(slot, first_handle);
    let second_handle = e.mem.u32(second + 0xc);
    e.mem.set_u32(slot + 4, second_handle);
}
fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let heap = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn remove_swap_u16(e: &mut Engine, marker: u32, value: u16) {
    let size = e.mem.i32(marker + 8);
    let data = e.mem.u32(marker + 4);
    let mut found = -1i32;
    let mut i = 0i32;
    while i < size {
        if e.mem.u16(data + 2 * i as u32) == value {
            found = i;
            break;
        }
        i += 1;
    }
    let new_size = size.wrapping_sub(1);
    e.mem.set_i32(marker + 8, new_size);
    if new_size != found {
        let data = e.mem.u32(marker + 4);
        let last = e
            .mem
            .u16(data.wrapping_add((new_size as u32).wrapping_mul(2)));
        e.mem
            .set_u16(data.wrapping_add((found as u32).wrapping_mul(2)), last);
    }
}
fn array_reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        let heap = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
fn copy_endpoint(e: &mut Engine, from: u32, to: u32) {
    let word = e.mem.u32(from);
    e.mem.set_u32(to, word);
}
const NODE_FIELD_TABLE: u32 = 0x011b_37a4;
fn push_pair(e: &mut Engine, pairs: u32, first: u32, second: u32) {
    array_make_room(e, pairs, 8);
    let size = e.mem.u32(pairs + 4);
    let slot = e.mem.u32(pairs) + size * 8;
    e.mem.set_u32(slot, first);
    e.mem.set_u32(slot + 4, second);
    e.mem.set_u32(pairs + 4, size + 1);
}
fn records_overlap(e: &Engine, first: u32, second: u32) -> bool {
    let high_low = e.mem.u32(first + 4).wrapping_sub(e.mem.u32(second));
    let low_high = e.mem.u32(second + 4).wrapping_sub(e.mem.u32(first));
    (high_low | low_high) & 0x8000_8000 == 0
}
const NOT_OWNED: u32 = 0x8000_0000;
const VTABLE: u32 = 0x010c_d5cc;
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.mem.set_u32(slot, value);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn search_exponent_offset(e: &mut Engine, me: u32) -> f32 {
    let mut upper: f32 = e.global(ELEVEN_FLOAT);
    let mut lower: f32 = e.global(TEN_FLOAT);
    let unit: f32 = e.global(UNIT_FLOAT);
    store_vec4(e, me + SCALE, [unit; 4]);
    let scale = load_vec4(e, me + SCALE);
    let limit = load_vec4(e, QUANTISE_MAX);
    let add_lanes = load_vec4(e, QUANTISE_ADD);
    let half: f64 = e.global(HALF_DOUBLE);
    for _ in 0..23 {
        let middle = crate::native::to_float((upper as f64 + lower as f64) * half);
        let shifted = crate::native::to_float(middle as f64 + 1.0);
        let value = add4(
            maxps(
                minps(mul4(add4([shifted; 4], [0.0; 4]), scale), limit),
                [0.0; 4],
            ),
            add_lanes,
        );
        if u16::from_le_bytes(
            ((value[0].to_bits() >> 7) | 1).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ) >= 0xc
        {
            upper = middle;
        } else {
            lower = middle;
        }
    }
    let eleven: f64 = e.global(ELEVEN_DOUBLE);
    crate::native::to_float((upper as f64 + lower as f64) * half - eleven)
}
const ELEVEN_DOUBLE: u32 = 0x0103_5718;
const ELEVEN_FLOAT: u32 = 0x0105_0cb0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const QUANTISE_ADD: u32 = 0x011b_3770;
const QUANTISE_MAX: u32 = 0x011b_3790;
const TEN_FLOAT: u32 = 0x0101_7b78;
const UNIT_FLOAT: u32 = 0x0101_2068;
fn maxps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] > b[i] { a[i] } else { b[i] })
}
fn minps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] < b[i] { a[i] } else { b[i] })
}
// Typed from 00d10b30
pub fn new_node_raises_the_indices_above_its_endpoints(
    e: &mut Engine,
    _unused_1: u32,
    nodes: u32,
    count: u32,
    new_node: u32,
) {
    let field = |e: &Engine, off: u32| e.mem.u16(new_node + off) as i16;
    let low = [
        field(e, 0).wrapping_sub(1),
        field(e, 2).wrapping_sub(1),
        field(e, 0).wrapping_sub(1),
        field(e, 2).wrapping_sub(1),
    ];
    let high = [
        field(e, 4).wrapping_sub(2),
        field(e, 6).wrapping_sub(2),
        field(e, 4).wrapping_sub(2),
        field(e, 6).wrapping_sub(2),
    ];
    let x_low = field(e, 8).wrapping_sub(1);
    let x_high = field(e, 10).wrapping_sub(2);
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node < end {
        for lane in 0..4u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, low[lane as usize])
                .wrapping_add(lane_greater(a, high[lane as usize]));
            e.mem.set_u16(node + 2 * lane, a.wrapping_sub(step) as u16);
        }
        for lane in 4..6u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, x_low).wrapping_add(lane_greater(a, x_high));
            e.mem.set_u16(node + 2 * lane, a.wrapping_sub(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10c40
pub fn indices_above_a_limit_move_by_delta(
    e: &mut Engine,
    nodes: u32,
    count: u32,
    delta: i32,
    limits: u32,
) {
    let x_limit = (e.mem.u16(limits) as i16).wrapping_sub(1);
    let y_limit = (e.mem.u16(limits + 4) as i16).wrapping_sub(1);
    let z_limit = (e.mem.u16(limits + 8) as i16).wrapping_sub(1);
    let delta = i16::from_le_bytes((delta).to_le_bytes()[..2].try_into().unwrap());
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node < end {
        let thresholds = [y_limit, z_limit, y_limit, z_limit, x_limit, x_limit];
        for (lane, limit) in thresholds.iter().enumerate() {
            let at = node + 2 * u32::try_from(lane).expect("index fits in a game word");
            let a = e.mem.u16(at) as i16;
            let step = lane_greater(a, *limit) & delta;
            e.mem.set_u16(at, a.wrapping_add(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10d10
pub fn removed_node_lowers_the_indices_above_its_endpoints(
    e: &mut Engine,
    _unused_1: u32,
    nodes: u32,
    count: u32,
    removed: u32,
) {
    let field = |e: &Engine, off: u32| e.mem.u16(removed + off) as i16;
    let first = [field(e, 0), field(e, 2), field(e, 0), field(e, 2)];
    let second = [field(e, 4), field(e, 6), field(e, 4), field(e, 6)];
    let x_first = field(e, 8);
    let x_second = field(e, 10);
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node != end {
        for lane in 0..4u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, first[lane as usize])
                .wrapping_add(lane_greater(a, second[lane as usize]));
            e.mem.set_u16(node + 2 * lane, a.wrapping_add(step) as u16);
        }
        for lane in 4..6u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, x_first).wrapping_add(lane_greater(a, x_second));
            e.mem.set_u16(node + 2 * lane, a.wrapping_add(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10e10
pub fn get_extents(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, low: u32, high: u32) {
    let sign = load_mask(e, SIGN_MASK);
    let offset = load_vec4(e, this.addr() + OFFSET_LOW);
    store_vec4(e, low, xor4(offset, sign));
    let inverse = refined_reciprocal(e, this.addr() + SCALE);
    store_vec4(e, high, inverse);
    let scale: f32 = e.global(SCALE_FLOAT);
    let scaled = mul4([scale; 4], inverse);
    store_vec4(e, high, scaled);
    let low_now = load_vec4(e, low);
    store_vec4(e, high, add4(low_now, scaled));
}

// Typed from 00d10ea0
pub fn hkp_bp_axis_find(e: &mut Engine, _unused_1: u32, begin: u32, end: u32, value: u16) -> u32 {
    let mut begin = begin;
    let mut end = end;
    let mut span = end.wrapping_sub(begin);
    while (span & 0xffff_fffc) as i32 > 0x40 {
        let middle = begin.wrapping_add((((span as i32) >> 3) * 4) as u32);
        if e.mem.u16(middle) < value {
            begin = middle;
        } else {
            end = middle;
        }
        span = end.wrapping_sub(begin);
    }
    while e.mem.u16(begin) < value {
        begin += 4;
    }
    begin
}

// Typed from 00d10f00
pub fn shift_broad_phase(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    amount: u32,
    result: u32,
    third: u32,
) {
    let me = this.addr();
    let sign = load_mask(e, SIGN_MASK);
    let negated = xor4(load_vec4(e, amount), sign);
    let applied = e.with_stack(0x20, |e, block| {
        let negated_at = block.addr();
        let applied_at = block.addr() + 0x10;
        store_vec4(e, negated_at, negated);
        e.vcall(me, 0x50, &args![negated_at, applied_at, third]);
        load_vec4(e, applied_at)
    });
    let low = add4(load_vec4(e, me + OFFSET_LOW), applied);
    store_vec4(e, me + OFFSET_LOW, low);
    let inverse = refined_reciprocal(e, me + SCALE);
    let low_now = load_vec4(e, me + OFFSET_LOW);
    store_vec4(e, me + OFFSET_HIGH, add4(inverse, low_now));
    let low_32 = add4(load_vec4(e, me + OFFSET_LOW_32), applied);
    store_vec4(e, me + OFFSET_LOW_32, low_32);
    let inverse_32 = refined_reciprocal(e, me + SCALE_32);
    let low_32_now = load_vec4(e, me + OFFSET_LOW_32);
    store_vec4(e, me + OFFSET_HIGH_32, add4(inverse_32, low_32_now));
    store_vec4(e, result, xor4(applied, sign));
}

// Typed from 00d11020
pub fn set_32_bit_offset_and_scale(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    offset_low: u32,
    offset_high: u32,
    scale: u32,
) {
    let me = this.addr();
    let world_min = load_vec4(e, me + WORLD_MIN);
    copy_vec4(e, offset_low, me + OFFSET_LOW_32);
    copy_vec4(e, offset_high, me + OFFSET_HIGH_32);
    copy_vec4(e, scale, me + SCALE_32);
    let extent = sub4(load_vec4(e, me + WORLD_MAX), world_min);
    let low = load_vec4(e, offset_low);
    copy_vec4(e, offset_low, me + OFFSET_LOW);
    let inverse_scale: f32 = e.global(INVERSE_SCALE_FLOAT);
    store_vec4(
        e,
        me + OFFSET_HIGH,
        add4(mul4([inverse_scale; 4], extent), low),
    );
    let scale_float: f32 = e.global(SCALE_FLOAT);
    let zero: f32 = e.global(ZERO_FLOAT);
    let inverse = [
        x87_inverse(extent[0]),
        x87_inverse(extent[1]),
        x87_inverse(extent[2]),
        zero,
    ];
    store_vec4(e, me + SCALE, mul4(inverse, [scale_float; 4]));
    // The last lane of the three vectors is cleared.
    for base in [SCALE, OFFSET_LOW, OFFSET_HIGH] {
        e.mem.set_u32(me + base + 12, 0);
    }
}

// Typed from 00d11790
pub fn fix_deterministic_order_after_node_id_was_decreased(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    node: u32,
) {
    let me = this.addr();
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let node_ptr = nodes + node * 16;
    for (axis, array) in AXIS_ARRAYS.iter().enumerate() {
        for field in AXIS_NODE_FIELDS[axis] {
            let endpoints = e.mem.u32(me + array);
            let mut index = e.mem.u16(node_ptr + field) as u32;
            let mut at = endpoints + index * 4;
            if e.mem.u16(at) == e.mem.u16(at - 4) {
                loop {
                    let before = e.mem.u16(at - 2) as u32;
                    if before <= node {
                        break;
                    }
                    let moved = e.mem.u32(at - 4);
                    e.mem.set_u32(at, moved);
                    e.mem.set_u16(
                        nodes + before * 16 + field,
                        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
                    );
                    index = index.wrapping_sub(1);
                    at -= 4;
                    if e.mem.u16(at) != e.mem.u16(at - 4) {
                        break;
                    }
                }
            }
            e.mem.set_u16(
                at + 2,
                u16::from_le_bytes([node.to_le_bytes()[0], node.to_le_bytes()[1]]),
            );
            e.mem.set_u16(
                node_ptr + field,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        }
    }
}

// Typed from 00d11960
pub fn two_elements_are_removed_from_an_array(e: &mut Engine, array: u32, first: u32, second: u32) {
    let data = e.mem.u32(array);
    let mut to = data.wrapping_add(first.wrapping_mul(4));
    let end = data.wrapping_add(second.wrapping_mul(4)).wrapping_sub(4);
    if to < end {
        let count = (end - to - 1) / 4 + 1;
        let mut from = to + 4;
        for _ in 0..count {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            from += 4;
            to += 4;
        }
    }
    let size = e.mem.i32(array + 4).wrapping_sub(2);
    let data_now = e.mem.u32(array);
    let top = data_now.wrapping_add((size as u32).wrapping_mul(4));
    e.mem.set_i32(array + 4, size);
    if to < top {
        let count = (top - to - 1) / 4 + 1;
        let mut from = to + 8;
        for _ in 0..count {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            from += 4;
            to += 4;
        }
    }
}

// Typed from 00d11bc0
pub fn pair_of_handles_is_appended(e: &mut Engine, first: u32, second: u32, pairs: u32) {
    push_handle_pair(e, pairs, first, second);
}

// Typed from 00d11c10
pub fn identical_twin_appends_the_same_pair(e: &mut Engine, first: u32, second: u32, pairs: u32) {
    push_handle_pair(e, pairs, first, second);
}

// Typed from 00d11c60
pub fn new_overlap_is_a_pair_or_a_marker_entry(
    e: &mut Engine,
    markers: u32,
    first: u32,
    index: u16,
    second: u32,
    pairs: u32,
) {
    let second_handle = e.mem.u32(second + 0xc);
    if second_handle & 1 == 0 {
        push_handle_pair(e, pairs, first, second);
        return;
    }
    let overlap = (second_handle & 0xffff_fffe) + 4 + markers;
    array_make_room(e, overlap, 2);
    let size = e.mem.u32(overlap + 4);
    let slot = e.mem.u32(overlap) + size * 2;
    e.mem.set_u16(slot, index);
    e.mem.set_u32(overlap + 4, size + 1);
}

// Typed from 00d11d00
pub fn ended_overlap_is_a_pair_or_leaves_the_marker(
    e: &mut Engine,
    markers: u32,
    first: u32,
    index: u16,
    second: u32,
    pairs: u32,
) {
    let second_handle = e.mem.u32(second + 0xc);
    if second_handle & 1 == 0 {
        push_handle_pair(e, pairs, first, second);
        return;
    }
    remove_swap_u16(e, (second_handle & 0xffff_fffe) + markers, index);
}

// Typed from 00d11da0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_bp_axis_insert(
    e: &mut Engine,
    this: u32,
    _unused_1: u32,
    node_id: u32,
    min_value: u16,
    max_value: u16,
    out_min: u32,
    out_max: u32,
) {
    let size = e.mem.i32(this + 4).wrapping_add(2);
    array_reserve_at_least(e, this, size, 4);
    let data = e.mem.u32(this);
    let mut at = data
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_sub(0xc);
    e.mem.set_i32(this + 4, size);
    copy_endpoint(e, at, at + 8);
    at = at.wrapping_sub(4);
    while max_value < e.mem.u16(at) {
        copy_endpoint(e, at, at + 8);
        at = at.wrapping_sub(4);
    }
    while max_value == e.mem.u16(at) && node_id < e.mem.u16(at + 2) as u32 {
        copy_endpoint(e, at, at + 8);
        at = at.wrapping_sub(4);
    }
    e.mem.set_u16(at + 8, max_value);
    e.mem.set_u16(
        at + 0xa,
        u16::from_le_bytes([node_id.to_le_bytes()[0], node_id.to_le_bytes()[1]]),
    );
    let data = e.mem.u32(this);
    e.mem.set_u16(
        out_max,
        u16::from_le_bytes(
            ((at.wrapping_sub(data) as i32 >> 2).wrapping_add(2)).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
    while min_value < e.mem.u16(at) {
        copy_endpoint(e, at, at + 4);
        at = at.wrapping_sub(4);
    }
    while min_value == e.mem.u16(at) && node_id < e.mem.u16(at + 2) as u32 {
        copy_endpoint(e, at, at + 4);
        at = at.wrapping_sub(4);
    }
    e.mem.set_u16(
        at + 6,
        u16::from_le_bytes([node_id.to_le_bytes()[0], node_id.to_le_bytes()[1]]),
    );
    e.mem.set_u16(at + 4, min_value);
    let data = e.mem.u32(this);
    e.mem.set_u16(
        out_min,
        u16::from_le_bytes(
            ((at.wrapping_sub(data) as i32 >> 2).wrapping_add(1)).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
}

// Typed from 00d11e80
pub fn hkp_bp_axis_insert_tail(
    e: &mut Engine,
    this: u32,
    nodes: u32,
    axis: u32,
    new_endpoints: u32,
    count: i32,
) -> i32 {
    let old_size = e.mem.i32(this + 4);
    let size = old_size.wrapping_add(count);
    array_reserve_at_least(e, this, size, 4);
    e.mem.set_i32(this + 4, size);
    let last_value = e.mem.u16(
        new_endpoints
            .wrapping_add((count as u32).wrapping_mul(4))
            .wrapping_sub(4),
    );
    let data = e.mem.u32(this);
    let mut to = data
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_sub(4);
    let mut from = data
        .wrapping_add((old_size as u32).wrapping_mul(4))
        .wrapping_sub(4);
    copy_endpoint(e, from, to);
    let update_node_field = |e: &mut Engine, from: u32, to: u32| {
        let flag = (e.mem.u16(from) & 1) as u32;
        let node = e.mem.u16(from + 2) as u32;
        let field = e
            .mem
            .u32(NODE_FIELD_TABLE + (flag + axis.wrapping_mul(2)) * 4);
        let data = e.mem.u32(this);
        e.mem.set_u16(
            nodes.wrapping_add(node << 4).wrapping_add(field),
            u16::from_le_bytes(
                (to.wrapping_sub(data) as i32 >> 2).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            ),
        );
    };
    update_node_field(e, from, to);
    from = from.wrapping_sub(4);
    to = to.wrapping_sub(4);
    while e.mem.u16(from) > last_value {
        copy_endpoint(e, from, to);
        update_node_field(e, from, to);
        from = from.wrapping_sub(4);
        to = to.wrapping_sub(4);
    }
    let data = e.mem.u32(this);
    (to.wrapping_sub(data) as i32 >> 2).wrapping_add(1)
}

// Typed from 00d138a0
pub fn collide_1_axis_one_list(e: &mut Engine, _unused_1: u32, list: u32, count: i32, pairs: u32) {
    let mut remaining = count.wrapping_sub(1);
    if remaining <= 0 {
        return;
    }
    let mut current = list;
    loop {
        let max_x = e.mem.u16(current + 0xa);
        let following = current.wrapping_add(0x10);
        let mut candidate = following;
        if e.mem.u16(current + 0x18) < max_x {
            loop {
                if records_overlap(e, current, candidate) && e.mem.u8(candidate + 0xc) & 1 == 0 {
                    let first = e.mem.u32(current + 0xc);
                    let second = e.mem.u32(candidate + 0xc);
                    push_pair(e, pairs, first, second);
                }
                let next_min = e.mem.u16(candidate + 0x18);
                candidate = candidate.wrapping_add(0x10);
                if next_min >= max_x {
                    break;
                }
            }
        }
        current = following;
        remaining -= 1;
        if remaining <= 0 {
            break;
        }
    }
}

// Typed from 00d13bd0
pub fn hkp_3_axis_sweep(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    world_min: u32,
    world_max: u32,
    marker_request: i32,
) -> Ptr<Hkp3AxisSweep> {
    let me = this.addr();
    let nodes_array = me + 0xa0;
    let x_array = me + AXIS_ARRAYS[0];
    let y_array = me + AXIS_ARRAYS[1];
    let z_array = me + AXIS_ARRAYS[2];
    typed_call!(FAMILY,0x00d9_7010, crate::havok::sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::the_constructor_fills_the_header_and_runs_the_base_init(e, Ptr::new(me)));
    e.mem.set_u32(me, VTABLE);
    copy_vec4(e, world_min, me + WORLD_MIN);
    copy_vec4(e, world_max, me + WORLD_MAX);
    for array in [nodes_array, x_array, y_array, z_array] {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
    }
    e.mem.set_u32(me + 0xd0, 0);
    e.mem.set_u32(me + 0xd4, 0);
    let mut requested = if marker_request == 0 {
        1
    } else {
        marker_request
    };
    let mut bits = -1i32;
    if requested > 0 {
        loop {
            requested >>= 1;
            bits += 1;
            if requested <= 0 {
                break;
            }
        }
    }
    array_reserve_at_least(e, nodes_array, 0xff, 0x10);
    let exponent_offset = search_exponent_offset(e, me);
    store_vec4(e, me + SCALE, [0.0; 4]);
    store_vec4(e, me + OFFSET_LOW, [0.0; 4]);
    store_vec4(e, me + OFFSET_HIGH, [0.0; 4]);
    e.mem.set_f32(me + 0xdc, exponent_offset);
    array_make_room(e, nodes_array, 0x10);
    let node_count = e.mem.u32(me + 0xa4);
    let sentinel = e.mem.u32(me + 0xa0).wrapping_add(node_count << 4);
    e.mem.set_u32(me + 0xa4, node_count.wrapping_add(1));
    e.mem.set_u16(sentinel + 2, 0);
    e.mem.set_u16(sentinel, 0);
    e.mem.set_u16(sentinel + 8, 0);
    e.mem.set_u32(sentinel + 0xc, 0);
    let marker_total = 1u32 << (bits as u32 & 31);
    array_reserve_at_least(
        e,
        x_array,
        marker_total.wrapping_mul(2).wrapping_add(0x1fe) as i32,
        4,
    );
    array_reserve_at_least(e, y_array, 0x200, 4);
    array_reserve_at_least(e, z_array, 0x200, 4);
    for array in [x_array, y_array, z_array] {
        push_word(e, array, 0);
    }
    e.mem.set_i32(me + 0xd4, bits);
    let marker_count = marker_total.wrapping_sub(1) as i32;
    e.mem.set_i32(me + 0xd0, marker_count);
    e.mem.set_u32(me + 0xd8, 0);
    if marker_count != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        let markers = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(
                e,
                heap,
                (marker_count as u32) << 4
            )
        );
        e.mem.set_u32(me + 0xd8, markers);
    }
    if e.mem.i32(me + 0xd0) > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let marker = e.mem.u32(me + 0xd8).wrapping_add(offset);
            e.mem.set_u32(marker + 4, 0);
            e.mem.set_u32(marker + 8, 0);
            e.mem.set_u32(marker + 0xc, NOT_OWNED);
            let node_id = e.mem.u16(me + 0xa4);
            let shift = 0x10u32.wrapping_sub(bits as u32) & 31;
            let value = u16::from_le_bytes(
                (index.wrapping_add(1).wrapping_shl(shift)).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            );
            e.mem.set_u16(marker, node_id);
            e.mem.set_u16(marker + 2, value);
            let endpoint = (node_id as u32) << 16 | value as u32;
            array_make_room(e, nodes_array, 0x10);
            let count = e.mem.u32(me + 0xa4);
            e.mem.set_u32(me + 0xa4, count.wrapping_add(1));
            let node = e.mem.u32(me + 0xa0).wrapping_add(count << 4);
            let x_index = e.mem.u16(me + 0xb0);
            e.mem.set_u16(node + 8, x_index);
            push_word(e, x_array, endpoint);
            let x_index = e.mem.u16(me + 0xb0);
            e.mem.set_u16(node + 0xa, x_index);
            push_word(e, x_array, endpoint | 1);
            e.mem.set_u32(node + 0xc, offset | 1);
            e.mem.set_u16(node + 2, 0);
            e.mem.set_u16(node, 0);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u16(node + 4, 1);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x10);
            if (index as i32) >= e.mem.i32(me + 0xd0) {
                break;
            }
        }
    }
    let first = e.mem.u32(me + 0xa0);
    copy_vec4(e, first, sentinel);
    let x_max = e.mem.u16(me + 0xb0);
    e.mem.set_u16(sentinel + 0xa, x_max);
    let y_max = e.mem.u16(me + 0xbc);
    e.mem.set_u16(sentinel + 4, y_max);
    let z_max = e.mem.u16(me + 0xc8);
    e.mem.set_u16(sentinel + 6, z_max);
    for array in [x_array, y_array, z_array] {
        push_word(e, array, 0xfffd);
    }
    this
}

// Typed from 00d182a0
pub fn creation_function_allocates_and_constructs(
    e: &mut Engine,
    world_min: u32,
    world_max: u32,
    marker_request: i32,
) -> Ptr<Hkp3AxisSweep> {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    let object = e.vcall(heap, 4, &args![0xe0u32]).u32();
    e.mem.set_u16(object + 4, 0xe0);
    e.call(
        0x00d1_3bd0,
        &args![object, world_min, world_max, marker_request],
    )
    .ptr::<Hkp3AxisSweep>()
}

// Typed from 00d19d10
pub fn index_of_the_smallest_of_three_floats(e: &mut Engine, values: u32, out: u32) -> u32 {
    let first = e.mem.f32(values);
    let second = e.mem.f32(values + 4);
    let third = e.mem.f32(values + 8);
    let (index, source) = if second > first {
        if third > first {
            (0, values)
        } else {
            (2, values + 8)
        }
    } else if third > second {
        (1, values + 4)
    } else {
        (2, values + 8)
    };
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(out, bits);
    index
}

// Typed from 00d19fa0
pub fn quick_sort_recursive(e: &mut Engine, base: u32, lo: i32, hi: i32, comparator: u32) {
    visit_quick_sort_recursive(e, base, lo, hi, comparator)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_quick_sort_recursive(e: &mut Engine, base: u32, lo: i32, hi: i32, comparator: u32) {
    let at = |index: i32| base.wrapping_add((index as u32).wrapping_mul(4));
    let mut lo = lo;
    loop {
        let pivot = e.mem.u32(at(lo.wrapping_add(hi) >> 1));
        let pivot_value = u16::from_le_bytes([pivot.to_le_bytes()[0], pivot.to_le_bytes()[1]]);
        let pivot_id = (pivot >> 16) as u16;
        let mut i = lo;
        let mut j = hi;
        loop {
            loop {
                let value = e.mem.u16(at(i));
                if value > pivot_value || (value == pivot_value && e.mem.u16(at(i) + 2) >= pivot_id)
                {
                    break;
                }
                i = i.wrapping_add(1);
            }
            loop {
                let value = e.mem.u16(at(j));
                if !(pivot_value < value
                    || (pivot_value == value && pivot_id < e.mem.u16(at(j) + 2)))
                {
                    break;
                }
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let left = e.mem.u32(at(i));
                let right = e.mem.u32(at(j));
                e.mem.set_u32(at(j), left);
                e.mem.set_u32(at(i), right);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            visit_quick_sort_recursive(e, base, lo, j, comparator);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

// Typed from 00d1a220
pub fn value_only_sort_orders_endpoints_by_value(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    comparator: u32,
) {
    visit_value_only_sort_orders_endpoints_by_value(e, base, lo, hi, comparator)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_value_only_sort_orders_endpoints_by_value(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    comparator: u32,
) {
    let at = |index: i32| base.wrapping_add((index as u32).wrapping_mul(4));
    let mut lo = lo;
    loop {
        let pivot = e.mem.u16(at(lo.wrapping_add(hi) >> 1));
        let mut i = lo;
        let mut j = hi;
        loop {
            while e.mem.u16(at(i)) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < e.mem.u16(at(j)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let left = e.mem.u32(at(i));
                let right = e.mem.u32(at(j));
                e.mem.set_u32(at(j), left);
                e.mem.set_u32(at(i), right);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            visit_value_only_sort_orders_endpoints_by_value(e, base, lo, j, comparator);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

// Typed from 00d1a2a0
pub fn get_offset_low_high_32_bit(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, low: u32, high: u32) {
    copy_vec4(e, this.addr() + OFFSET_LOW_32, low);
    copy_vec4(e, this.addr() + OFFSET_HIGH_32, high);
}
