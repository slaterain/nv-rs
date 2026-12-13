use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FTOL: u32 = 0x00ec_62c0;
const LANE_NUMBERS: u32 = 0x010d_9fe0;
const LANE_STEP: u32 = 0x010d_0fa0;
const LOWEST_FLOAT: u32 = 0x0104_e148;
const ZERO_SCALAR: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
type Vec4 = [f32; 4];
const START_VECTOR: u32 = 0x0126_7e30;
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
// Typed from 00dea810
pub fn the_support_search_finds_the_vertex_with_the_largest_dot_product(
    e: &mut Engine,
    blocks: u32,
    direction: u32,
    out: u32,
) -> u32 {
    let vertices = e.mem.u32(blocks);
    let count = e.mem.i32(blocks + 4);
    let lowest = e.mem.f32(LOWEST_FLOAT);
    let mut best = [lowest; 4];
    let mut best_number = [0.0f32; 4];
    let dir = load_vec4(e, direction);
    let (dx, dy, dz) = ([dir[0]; 4], [dir[1]; 4], [dir[2]; 4]);
    let mut number = load_vec4(e, LANE_NUMBERS);
    let step = load_vec4(e, LANE_STEP);
    let total = count.wrapping_mul(4);
    if total > 0 {
        let mut remaining = (((total - 1) as u32) >> 2) + 1;
        let mut at = vertices;
        while remaining != 0 {
            let x4 = load_vec4(e, at);
            let y4 = load_vec4(e, at + 0x10);
            let z4 = load_vec4(e, at + 0x20);
            let dot = add4(add4(mul4(y4, dy), mul4(dx, x4)), mul4(z4, dz));
            let mut next_best = best;
            let mut next_number = best_number;
            for lane in 0..4 {
                if best[lane] < dot[lane] {
                    next_best[lane] = dot[lane];
                    next_number[lane] = number[lane];
                }
            }
            number = add4(number, step);
            at = at.wrapping_add(0x30);
            best = next_best;
            best_number = next_number;
            remaining -= 1;
        }
    }
    let lane_wins = |winner: f32, loser: f32| {
        test_parity_even(compare_flags(f64::from(winner), f64::from(loser)), 5)
    };
    let first = usize::from(lane_wins(best[1], best[0]));
    let second = if lane_wins(best[3], best[2]) { 3 } else { 2 };
    let winner = if lane_wins(best[second], best[first]) {
        second
    } else {
        first
    };
    let index = e.call(FTOL, &args![f64::from(best_number[winner])]).u32();
    let block = (index >> 2).wrapping_mul(0x30).wrapping_add(vertices);
    let lane = block.wrapping_add((index & 3) * 4);
    let vertex = [
        e.mem.f32(lane),
        e.mem.f32(lane + 0x10),
        e.mem.f32(lane + 0x20),
        e.mem.f32(ZERO_SCALAR),
    ];
    store_vec4(e, out, vertex);
    let tagged = index | 0x3f00_0000;
    e.mem.set_u32(out + 0xc, tagged);
    tagged
}

// Typed from 00dedcf0
pub fn vectors_are_transposed_four_to_a_block(e: &mut Engine, vectors: u32, blocks: u32) {
    let start = load_bits(e, START_VECTOR);
    let mut slots = [start; 4];
    let count = e.mem.i32(vectors + 4);
    let new_blocks = ((count.wrapping_add(3)) >> 2) as u32;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let old_size = e.mem.u32(blocks + 4);
    let wanted = old_size.wrapping_add(new_blocks) as i32;
    let capacity = (e.mem.u32(blocks + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let mut grown = capacity.wrapping_add(capacity);
        if wanted >= grown {
            grown = wanted;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(blocks),
                grown,
                0x30u32 as i32
            )
        );
    }
    let size = e.mem.u32(blocks + 4).wrapping_add(new_blocks);
    e.mem.set_u32(blocks + 4, size);
    let mut out = old_size
        .wrapping_mul(3)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(blocks));
    let source_count = e.mem.i32(vectors + 4);
    if source_count <= 0 {
        return;
    }
    let transpose = |e: &mut Engine, slots: &[[u32; 4]; 4], out: u32| {
        for axis in 0..3 {
            for (lane, slot) in slots.iter().enumerate() {
                e.mem.set_u32(
                    out + 0x10 * axis + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    slot[axis as usize],
                );
            }
        }
    };
    let mut collected = 0usize;
    let mut offset = 0u32;
    let mut remaining = source_count;
    loop {
        let data = e.mem.u32(vectors);
        let vector = load_bits(e, data.wrapping_add(offset));
        slots[collected] = vector;
        collected += 1;
        if collected == 4 {
            collected = 0;
            out = out.wrapping_add(0x30);
            transpose(e, &slots, out.wrapping_sub(0x30));
        }
        offset = offset.wrapping_add(0x10);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    if collected == 0 {
        return;
    }
    let first = slots[0];
    for slot in &mut slots[collected..] {
        *slot = first;
    }
    transpose(e, &slots, out);
}
