use super::{load_vec, splat};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_CAPACITY_CHILD_AABBS: u32 = 0x52;
const ENTITY_SHAPE: u32 = 0x10;
const FRAME_SIZE: u32 = 0x5f0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const INPUT_TOLERANCE: u32 = 0x08;
fn recalc_children(
    e: &mut Engine,
    input: u32,
    entity: u32,
    shape: u32,
    half_tolerance: u32,
    frame: u32,
) {
    let motion = entity + ENTITY_MOTION;
    let container = e.vcall(shape, SHAPE_GET_CONTAINER, &[]).u32();
    let children = e.vcall(container, CONTAINER_NUM_CHILDREN, &[]).u32();
    let aabbs = carve(e, children << 5);
    let keys = carve(e, children.wrapping_mul(4));
    let offset_input = frame + FRAME_OFFSET_INPUT;
    typed_call!(
        FAMILY,
        0x00cb_ec90,
        crate::havok::link_ops::hkaabbutil::hk_aabb_util_init_offset_aabb_input(
            e,
            Ptr::new(motion),
            Ptr::new(offset_input)
        )
    );
    let start = load_vec(e, motion + MOTION_CENTRE_1);

    let mut union_expanded_min = start;
    let mut union_expanded_max = start;
    let mut union_min = start;
    let mut union_max = start;
    let mut key_at = keys;
    let mut key = e.vcall(container, CONTAINER_FIRST_KEY, &[]).u32();
    let mut slot = aabbs;
    while key != u32::MAX {
        let child = e
            .vcall(
                container,
                CONTAINER_CHILD_SHAPE,
                &args![key, frame + FRAME_CHILD_BUFFER],
            )
            .u32();
        let out = frame + FRAME_AABB;
        e.vcall(
            child,
            SHAPE_GET_AABB,
            &args![motion, x87_quiet_bits(half_tolerance), out],
        );
        let max = load_vec(e, out + 0x10);
        let min = load_vec(e, out);
        let half = splat(e.mem.f32(HALF));
        let rest = sub(load_vec(e, ONES), half);
        let state = e.mem.u32(offset_input);
        let half_extent = mul(sub(max, min), half);
        let centre = add_lanes(mul(rest, max), mul(half, min));
        let local = transform(e, offset_input + OFFSET_INPUT_INVERSE, centre);
        let first = transform(e, offset_input + OFFSET_INPUT_FIRST, local);
        let body_centre = load_vec(e, state + MOTION_LOCAL_CENTRE);
        let mut swept_max = max4(centre, first);
        let mut swept_min = min4(centre, first);
        let steps = e.mem.i32(offset_input + OFFSET_INPUT_STEP_COUNT);
        if steps > 0 {
            let along = sub(local, body_centre);
            let mut step = offset_input + OFFSET_INPUT_STEPS;
            for _ in 0..steps {
                let fraction = e.mem.f32(step + 0x3c);
                let point = add_lanes(mul(splat(fraction), along), body_centre);
                let moved = transform(e, step, point);
                step += 0x40;
                swept_min = min4(swept_min, moved);
                swept_max = max4(swept_max, moved);
            }
        }
        let squares = mul(half_extent, half_extent);
        let length = (squares[2] + (squares[1] + squares[0])).sqrt();
        let angle = e.mem.f32(state + MOTION_DELTA_ANGLE_W);
        let growth = min4(
            splat(length),
            add_lanes(mul(splat(angle), splat(length)), half_extent),
        );
        union_min = min4(union_min, min);
        union_max = max4(union_max, max);
        swept_min = sub(swept_min, growth);
        swept_max = add_lanes(swept_max, growth);
        let expanded_min = min4(min, swept_min);
        let low = load_vec(e, input + INPUT_OFFSET_LOW);
        union_expanded_min = min4(union_expanded_min, expanded_min);
        let expanded_max = max4(max, swept_max);
        union_expanded_max = max4(union_expanded_max, expanded_max);
        let min_words = quantise(e, input, add_lanes(min, low));
        let high = load_vec(e, input + INPUT_OFFSET_HIGH);
        let max_words = quantise(e, input, add_lanes(max, high));
        let low_words = quantise(e, input, add_lanes(expanded_min, low));
        let high_words = quantise(e, input, add_lanes(expanded_max, high));
        store_quantised(e, slot, min_words, max_words, low_words, high_words);
        e.mem.set_u8(slot + 0x1f, key.to_le_bytes()[0]);
        slot = slot.wrapping_add(0x20);
        e.mem.set_u32(key_at, key);
        key_at = key_at.wrapping_add(4);
        key = e.vcall(container, CONTAINER_NEXT_KEY, &args![key]).u32();
    }

    let found = (key_at.wrapping_sub(keys) as i32) >> 2;
    e.mem.set_u16(
        entity + ENTITY_NUM_CHILD_AABBS,
        u16::from_le_bytes([found.to_le_bytes()[0], found.to_le_bytes()[1]]),
    );
    let low = load_vec(e, input + INPUT_OFFSET_LOW);
    let min_words = quantise(e, input, add_lanes(union_min, low));
    let high = load_vec(e, input + INPUT_OFFSET_HIGH);
    let max_words = quantise(e, input, add_lanes(high, union_max));
    let low_words = quantise(e, input, add_lanes(union_expanded_min, low));
    let high_words = quantise(e, input, add_lanes(union_expanded_max, high));
    store_quantised(
        e,
        entity + ENTITY_VOLUME,
        min_words,
        max_words,
        low_words,
        high_words,
    );
    let n = children as i32;
    if n != 0 {
        let pairs = carve(e, children.wrapping_mul(8));
        if n > 1 {
            for i in 0..n {
                let pair = pairs.wrapping_add((i as u32).wrapping_mul(8));
                e.mem.set_i32(pair + 4, i);
                let first_word = e.mem.u32(aabbs.wrapping_add((i as u32).wrapping_mul(0x20)));
                e.mem.set_u32(pair, first_word);
            }

            e.mem.set_u8(frame + FRAME_SORT_WORD, 0);
            let word = e.mem.u32(frame + FRAME_SORT_WORD);
            typed_call!(FAMILY,0x00d1_b1d0, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::sorts_the_pairs_by_unsigned_first_word(e, Ptr::new(pairs), 0u32 as i32, n - 1, word));
        } else if n == 1 {
            e.mem.set_u32(pairs + 4, 0);
        }
        let mut keys_out = e.mem.u32(entity + ENTITY_CHILD_KEYS);
        let mut aabbs_out = e.mem.u32(entity + ENTITY_CHILD_AABBS);
        if n > 0 {
            for i in 0..n {
                let which = e
                    .mem
                    .u32(pairs.wrapping_add((i as u32).wrapping_mul(8)) + 4);
                let from = (which << 5).wrapping_add(aabbs);
                for word in 0..8u32 {
                    let value = e.mem.u32(from + 4 * word);
                    e.mem.set_u32(aabbs_out + 4 * word, value);
                }
                aabbs_out = aabbs_out.wrapping_add(0x20);
                let key_value = e.mem.u32(keys.wrapping_add(which.wrapping_mul(4)));
                e.mem.set_u32(keys_out, key_value);
                keys_out = keys_out.wrapping_add(4);
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, pairs);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, keys);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, aabbs);
}
fn recalc_single(
    e: &mut Engine,
    input: u32,
    entity: u32,
    shape: u32,
    half_tolerance: u32,
    frame: u32,
) {
    let motion = entity + ENTITY_MOTION;
    let out = frame + FRAME_AABB;
    e.vcall(
        shape,
        SHAPE_GET_AABB,
        &args![motion, x87_quiet_bits(half_tolerance), out],
    );

    let angle_radius = f32::from_bits(store_float(rounded(
        x87_load32(e.mem.u32(motion + MOTION_DELTA_ANGLE_W))
            * x87_m32(e.mem.u32(motion + MOTION_OBJECT_RADIUS)),
    )));
    let min = load_vec(e, out);
    let centre_1 = load_vec(e, motion + MOTION_CENTRE_1);
    let max = load_vec(e, out + 0x10);

    let reach = f32::from_bits(store_float(rounded(
        x87_load32(e.mem.u32(motion + MOTION_OBJECT_RADIUS)) + x87_m32(half_tolerance),
    )));
    let grown_min = sub(min, splat(angle_radius));
    let grown_max = add_lanes(splat(angle_radius), max);
    let reach_min = sub(centre_1, splat(reach));
    let reach_max = add_lanes(splat(reach), centre_1);
    let upper = max4(min4(grown_max, reach_max), max);
    let lower = min4(max4(grown_min, reach_min), min);
    let moved = sub(load_vec(e, motion + MOTION_CENTRE_0), centre_1);
    let back = min4(splat(0.0), moved);
    let ahead = max4(splat(0.0), moved);
    let low = load_vec(e, input + INPUT_OFFSET_LOW);
    let min_words = quantise(e, input, add_lanes(min, low));
    let expanded_min = add_lanes(back, lower);
    let expanded_max = add_lanes(ahead, upper);
    let high = load_vec(e, input + INPUT_OFFSET_HIGH);
    let max_words = quantise(e, input, add_lanes(high, max));
    let low_words = quantise(e, input, add_lanes(expanded_min, low));
    let high_words = quantise(e, input, add_lanes(high, expanded_max));
    store_quantised(
        e,
        entity + ENTITY_VOLUME,
        min_words,
        max_words,
        low_words,
        high_words,
    );
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const CONTAINER_CHILD_SHAPE: u32 = 0x14;
const CONTAINER_FIRST_KEY: u32 = 0x08;
const CONTAINER_NEXT_KEY: u32 = 0x0c;
const CONTAINER_NUM_CHILDREN: u32 = 0x04;
const ENTITY_CHILD_AABBS: u32 = 0x54;
const ENTITY_CHILD_KEYS: u32 = 0x58;
const ENTITY_MOTION: u32 = 0xf0;
const ENTITY_NUM_CHILD_AABBS: u32 = 0x50;
const ENTITY_VOLUME: u32 = 0x30;
const FRAME_AABB: u32 = 0x20;
const FRAME_CHILD_BUFFER: u32 = 0x3e0;
const FRAME_OFFSET_INPUT: u32 = 0x240;
const FRAME_SORT_WORD: u32 = 0x124;
const HALF: u32 = 0x0101_6248;
const INPUT_OFFSET_HIGH: u32 = 0x30;
const INPUT_OFFSET_LOW: u32 = 0x20;
const MOTION_CENTRE_0: u32 = 0x40;
const MOTION_CENTRE_1: u32 = 0x50;
const MOTION_DELTA_ANGLE_W: u32 = 0x9c;
const MOTION_LOCAL_CENTRE: u32 = 0x80;
const MOTION_OBJECT_RADIUS: u32 = 0xa0;
const OFFSET_INPUT_FIRST: u32 = 0x120;
const OFFSET_INPUT_INVERSE: u32 = 0x160;
const OFFSET_INPUT_STEPS: u32 = 0x10;
const OFFSET_INPUT_STEP_COUNT: u32 = 0x110;
const ONES: u32 = 0x010e_c7f0;
const SHAPE_GET_AABB: u32 = 0x1c;
const SHAPE_GET_CONTAINER: u32 = 0x10;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn carve(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem
        .set_u32(router, (size.wrapping_add(0x7f) & !0x7f).wrapping_add(top));
    top
}
fn max4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] > b[i] { a[i] } else { b[i] })
}
fn min4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] < b[i] { a[i] } else { b[i] })
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn quantise(e: &Engine, input: u32, sum: Vec4) -> [i32; 4] {
    let scaled = mul(sum, load_vec(e, input + INPUT_SCALE));
    let clamped = max4(
        min4(scaled, load_vec(e, UPPER_CLAMP)),
        load_vec(e, LOWER_CLAMP),
    );
    clamped.map(|lane| engine_core::x87::fistp(x87_load32(lane.to_bits())))
}

fn store_quantised(
    e: &mut Engine,
    at: u32,
    min: [i32; 4],
    max: [i32; 4],
    low: [i32; 4],
    high: [i32; 4],
) {
    for lane in 0..4u32 {
        e.mem.set_i32(at + 4 * lane, min[lane as usize]);
    }
    for lane in 0..4u32 {
        e.mem.set_i32(at + 0x10 + 4 * lane, max[lane as usize]);
    }
    let below = [0, 1, 2].map(|i| min[i].wrapping_sub(low[i]));
    let above = [0, 1, 2].map(|i| high[i].wrapping_sub(max[i]));
    let bits = below
        .iter()
        .chain(above.iter())
        .fold(0u32, |acc, d| acc | *d as u32);
    let shift = expansion_shift(bits);
    e.mem.set_u8(at + 0xf, shift.to_le_bytes()[0]);
    for i in 0..3u32 {
        e.mem.set_u8(
            at + 0xc + i,
            (below[i as usize] >> (shift & 31)).to_le_bytes()[0],
        );
        e.mem.set_u8(
            at + 0x1c + i,
            (above[i as usize] >> (shift & 31)).to_le_bytes()[0],
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn transform(e: &Engine, at: u32, p: Vec4) -> Vec4 {
    let (row0, row1, row2) = (
        load_vec(e, at),
        load_vec(e, at + 0x10),
        load_vec(e, at + 0x20),
    );
    let translation = load_vec(e, at + 0x30);
    let yx = add_lanes(mul(splat(p[1]), row1), mul(splat(p[0]), row0));
    add_lanes(yx, add_lanes(mul(splat(p[2]), row2), translation))
}
const INPUT_SCALE: u32 = 0x40;
const LOWER_CLAMP: u32 = 0x0126_7e30;
const UPPER_CLAMP: u32 = 0x011b_6d70;
fn expansion_shift(bits: u32) -> u32 {
    let mut value = bits;
    let mut shift = 0u32;
    if value as i32 >= 0x800 {
        loop {
            value >>= 4;
            shift += 4;
            if (value as i32) < 0x800 {
                break;
            }
        }
    }
    if value as i32 >= 0x100 {
        loop {
            value >>= 1;
            shift += 1;
            if (value as i32) < 0x100 {
                break;
            }
        }
    }
    shift
}

type Vec4 = [f32; 4];
// Typed from 00d1a330
pub fn hkp_entity_aabb_util_entity_batch_recalc_aabb(
    e: &mut Engine,
    input: Ptr,
    entities: Ptr,
    count: i32,
) {
    let input = input.addr();
    let tolerance = x87_load32(e.mem.u32(input + INPUT_TOLERANCE));
    let half_tolerance = store_float(rounded(tolerance * e.mem.f64(HALF_DOUBLE)));
    if count <= 0 {
        return;
    }
    // The exe aligns ESP, then `SUB ESP,0x5e4` and three pushes: the frame is the 0x5f0 bytes
    // under the 16-byte boundary (00d1a333..00d1a348), so its base is aligned too.
    with_aligned_frame(e, FRAME_SIZE, |e, frame| {
        let mut index = 0i32;
        while index < count {
            let entity = e
                .mem
                .u32(entities.addr().wrapping_add((index as u32).wrapping_mul(4)));
            let shape = e.mem.u32(entity + ENTITY_SHAPE);
            if e.mem.u16(entity + ENTITY_CAPACITY_CHILD_AABBS) == 0 {
                recalc_single(e, input, entity, shape, half_tolerance, frame);
            } else {
                recalc_children(e, input, entity, shape, half_tolerance, frame);
            }
            index += 1;
        }
    });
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
