//! `hkBvTreeAgent3`: the collision agent between a shape and a bounding-volume tree - its
//! statistics, the box query it runs each pair, the jump through an object's first word, the
//! shape-type picker, the unsigned quick sort, the agent function table and its registration,
//! and the two table entries that forward to other functions.
//!
//! The agent holds the two collidables at `+0`/`+4` (each: the shape at `+0`, a motion state
//! at `+8`), the input at `+0xC`, a transform at `+0x20` and a velocity vector at `+0x70`.
//! The vector maths is SSE (`f32` lane by lane, the destination operand first); the x87
//! chains are computed in `f64` and rounded where the exe stores a `float`.

use super::sdk;
use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::sse;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// `hkpAgentMachineUtil::calc1nStatistics` (cdecl, three words) and the agent registration
/// (`00cfbd60`, `this` the dispatcher, the table, -1 and 8).
const CALC_1N_STATISTICS: u32 = 0x00d9_7250;
const REGISTER_AGENT: u32 = 0x00cf_bd60;
/// The name `calcStatistics` gives the collector (`"hkBvTreeAgent3"`).
const AGENT_NAME: u32 = 0x010c_e7c4;
/// The `double` 0.5 and the two `float` constants (0.4 and -2.0) of the cached box growth.
const HALF_F64: u32 = 0x0101_1588;
const GROWTH_FACTOR: u32 = 0x0102_31a8;
const SWEEP_FACTOR: u32 = 0x0104_a494;
/// The agent function table `00d2d9d0` fills: the vtable-like word at `+0`, the process
/// function and the other entries, as set by the exe.
const TABLE_FIRST: u32 = 0x00da_6fa0;
const TABLE_SECOND: u32 = 0x00da_6dc0;
const TABLE_PROCESS: u32 = 0x00d2_d890;
const TABLE_ENTRY_18: u32 = 0x00d2_d3e0;
const TABLE_ENTRY_1C: u32 = 0x00d2_d430;
const TABLE_ENTRY_20: u32 = 0x00d2_d460;
const TABLE_ENTRY_24: u32 = 0x00d2_d480;
/// The sign mask of the four lanes (`010c44d0`).
const SIGN_MASK: u32 = 0x010c_44d0;

type Vec4 = sdk::Lanes;

fn load(e: &Engine, at: u32) -> Vec4 {
    sdk::load4(e, at)
}

fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(at + offset))
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

/// One lane in all four (`SHUFPS v, v, 0x55 * lane`).
fn splat(v: Vec4, lane: u8) -> Vec4 {
    [v[lane as usize]; 4]
}

/// `SHUFPS v, v`: lanes picked by the two-bit fields of `imm`, low to high.
fn shufps(v: Vec4, imm: u32) -> Vec4 {
    std::array::from_fn(|lane| v[((imm >> (2 * lane)) & 3) as usize])
}

fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, 0xc9), shufps(r, 0xd2));
    let plus = mul(shufps(v, 0xd2), shufps(r, 0xc9));
    sub(plus, minus)
}

/// `v` times the matrix whose rows are `r0`, `r1`, `r2`, the `UNPCK`/`MOVLHPS`/`SHUFPS`
/// chain: `(v.y * column_y + v.x * column_x) + column_z * v.z`.
fn rows_times(v: Vec4, r0: Vec4, r1: Vec4, r2: Vec4) -> Vec4 {
    let low = [r0[0], r1[0], r0[1], r1[1]];
    let high = [r0[2], r1[2], r0[3], r1[3]];
    let column_x = [low[0], low[1], r2[0], r2[1]];
    let moved = [low[2], low[3], column_x[2], column_x[3]];
    let column_y = [moved[0], moved[1], r2[1], r2[3]];
    let column_z = [high[0], high[1], r2[2], r2[3]];
    let part_y = mul(splat(v, 1), column_y);
    let part_x = mul(splat(v, 0), column_x);
    let part_z = mul(column_z, splat(v, 2));
    add(add(part_y, part_x), part_z)
}

// Typed from 00d2d430
/// `hkBvTreeAgent3::calcStatistics` (engine map): cdecl, four words (the first never read).
/// Gives the collector (the fourth word) the name `"hkBvTreeAgent3"` (slot `0x18`), calls
/// `calc1nStatistics` with the second and third words and the collector, then jumps to the
/// collector's slot `0x1C` with no arguments.
pub fn calc_statistics(e: &mut Engine, _unused: u32, second: u32, third: u32, collector: Ptr) {
    e.vcall(collector.addr(), 0x18, &args![AGENT_NAME]);
    e.call(CALC_1N_STATISTICS, &args![second, third, collector]);
    e.vcall(collector.addr(), 0x1c, &args![]);
}

// Typed from 00d2d460
/// No name in the engine map: three stack words (cdecl, nothing popped), the first never
/// read. Calls `00da3510` with the second and third words and returns its answer (`EAX`).
pub fn table_entry_20(e: &mut Engine, _unused_0: u32, a: u32, b: u32) -> u32 {
    e.call(0x00da_3510, &args![a, b]).u32()
}

// Typed from 00d2d480
/// No name in the engine map: five stack words (cdecl, nothing popped), the first never
/// read. Calls `00da35f0` with the second word, the two floats (each passed through the x87
/// stack: a signalling NaN is quieted) and the last word, and returns its answer (`EAX`).
pub fn table_entry_24(
    e: &mut Engine,
    _unused_0: u32,
    a: u32,
    first: f32,
    second: f32,
    b: u32,
) -> u32 {
    e.call(
        0x00da_35f0,
        &args![a, x87_quiet(first), x87_quiet(second), b],
    )
    .u32()
}

// Typed from 00d2d4b0
/// A jump through the object's first word (no engine-map name; cdecl, two words, the object
/// and an output): `this` is the pointer stored at `[object]`; its vtable's slot `0x10` is
/// called with the same two stack words. Returns what that returns.
pub fn jump_through_first(e: &mut Engine, object: Ptr, output: u32) -> u32 {
    let inner = e.mem.u32(object.addr());
    e.vcall(inner, 0x10, &args![object, output]).u32()
}

// Typed from 00d2d4c0
/// Picks a pointer out of the shape behind `[collidable]` by its type at `+0xC` (no
/// engine-map name; cdecl, one word): type 8 with the byte 1 at `+0x10` gives the word at
/// `+0x18`, type 10 the word at `+0x34`, everything else 0.
pub fn shape_type_word(e: &mut Engine, collidable: Ptr) -> u32 {
    let shape = e.mem.u32(collidable.addr());
    match e.mem.u32(shape + 0xc) {
        8 if e.mem.u8(shape + 0x10) == 1 => e.mem.u32(shape + 0x18),
        10 => e.mem.u32(shape + 0x34),
        _ => 0,
    }
}

/// `hkAlgorithm::quickSortRecursive<unsigned int, less<unsigned int>>` core: Hoare
/// partition around the middle element (`(first + last) >> 1`, signed), recursing into the
/// left part and iterating on the right one.
fn quick_sort_u32(e: &mut Engine, array: u32, first: i32, last: i32, _functor: u32) {
    let at = |index: i32| array.wrapping_add((index as u32).wrapping_mul(4));
    let mut first = first;
    loop {
        let mut low = first;
        let mut high = last;
        let pivot = e.mem.u32(at(low.wrapping_add(high) >> 1));
        loop {
            while e.mem.u32(at(low)) < pivot {
                low += 1;
            }
            while pivot < e.mem.u32(at(high)) {
                high -= 1;
            }
            if high < low {
                break;
            }
            if high != low {
                let at_low = e.mem.u32(at(low));
                let at_high = e.mem.u32(at(high));
                e.mem.set_u32(at(high), at_low);
                e.mem.set_u32(at(low), at_high);
            }
            high -= 1;
            low += 1;
            if low > high {
                break;
            }
        }
        if first < high {
            quick_sort_u32(e, array, first, high, 0);
        }
        if low < last {
            first = low;
        } else {
            return;
        }
    }
}

// Typed from 00d2da70
/// `hkAlgorithm::quickSortRecursive<unsigned int, less<unsigned int>>` (engine map): cdecl;
/// the array, the first and last index (signed), and the empty comparison object (a word the
/// code never reads).
pub fn quick_sort_recursive_u32(e: &mut Engine, array: u32, first: i32, last: i32, functor: u32) {
    quick_sort_u32(e, array, first, last, functor);
}

// Typed from 00d2d4f0
/// `hkBvTreeAgent3::calcAabbAndQueryTree` (engine map): cdecl, eight words: the two
/// collidables (`entity_a`, `entity_b`: shape at `+0`, motion state at `+8`), the inverse
/// transform, the velocity vector (motion state B's rotation rows `+0`, `+0x10`, `+0x20`
/// carry it into B's frame), the input, an optional cached box (two vectors, or 0), the hit
/// buffer and its length. Computes the box of A's shape (its slot `0x1C` with the inverse
/// transform, a tolerance and a 32-byte output) in B's frame, widened by the swept motion when
/// `[[input + 0x60] + 0x10]` is not 0; returns -1 when the cached box already contains it;
/// otherwise grows the cached box (by 0.4 of the extents and -2 times the motion) and asks B's
/// shape (slot `0x34`) for the tree leaves in the box, falling back to the input owner's
/// function (slot 8 of the sub-object at `[input + 0xC] + 0xC`) when the buffer overflows, sorts
/// the hits as unsigned integers and ends the list with `0xffffffff`. Returns the number of
/// hits.
#[allow(clippy::too_many_arguments)]
pub fn calc_aabb_and_query_tree(
    e: &mut Engine,
    entity_a: Ptr,
    entity_b: Ptr,
    transform: u32,
    velocity: Ptr,
    input: Ptr,
    cached: Ptr,
    hits: u32,
    max_hits: i32,
) -> i32 {
    let a_state = e.mem.u32(entity_a.addr() + 8);
    let b_state = e.mem.u32(entity_b.addr() + 8);
    let rows = [
        load(e, b_state),
        load(e, b_state + 0x10),
        load(e, b_state + 0x20),
    ];
    let carried = rows_times(load(e, velocity.addr()), rows[0], rows[1], rows[2]);
    let input_address = input.addr();
    let sweeping = e.mem.u32(e.mem.u32(input_address + 0x60) + 0x10) != 0;
    let half: f64 = e.global(HALF_F64);
    let shape_a = e.mem.u32(entity_a.addr());
    e.with_stack(0x20, |e, bounds| {
        let bounds = bounds.addr();
        let (lower, upper, extents, motion) = if sweeping {
            let radius = x87_quiet(e.mem.f32(b_state + 0x9c));
            let mass = e.mem.f32(b_state + 0xa0);
            let own_term = to_float(f64::from(radius) * f64::from(radius) * f64::from(mass));
            let other_radius = x87_quiet(e.mem.f32(a_state + 0x9c));
            let other_mass = e.mem.f32(a_state + 0xa0);
            let combined =
                to_float((f64::from(other_radius) + f64::from(radius)) * f64::from(other_mass));
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let tolerance = to_float((f64::from(combined) + f64::from(own_term)) + margin);
            e.vcall(shape_a, 0x1c, &args![transform, tolerance, bounds]);
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let growth =
                to_float((margin + f64::from(e.mem.f32(a_state + 0xa0))) + f64::from(own_term));
            let difference = sub(load(e, a_state + 0x50), load(e, b_state + 0x30));
            let local = rows_times(difference, rows[0], rows[1], rows[2]);
            let box_lower = load(e, bounds);
            let box_upper = load(e, bounds + 0x10);
            let spread = [growth; 4];
            let widened_lower = zip_with(box_lower, sub(local, spread), sse::max);
            let widened_upper = zip_with(box_upper, add(local, spread), sse::min);
            sdk::store4(e, bounds, widened_lower);
            sdk::store4(e, bounds + 0x10, widened_upper);
            let box_extents = sub(widened_upper, widened_lower);
            let total = if 0.0 < f64::from(radius) {
                let scale = to_float(
                    f64::from(x87_quiet(e.mem.f32(b_state + 0x5c)))
                        * f64::from(e.mem.f32(input_address + 0x58)),
                );
                let offset = sub(local, load(e, b_state + 0x80));
                let spin = mul(cross(offset, load(e, b_state + 0x90)), [scale; 4]);
                add(spin, carried)
            } else {
                carried
            };
            let zero = [0.0; 4];
            let below = zip_with(zero, total, sse::min);
            let above = zip_with(zero, total, sse::max);
            let lower = add(below, widened_lower);
            let upper = add(above, widened_upper);
            sdk::store4(e, bounds, lower);
            sdk::store4(e, bounds + 0x10, upper);
            (lower, upper, box_extents, total)
        } else {
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            e.vcall(shape_a, 0x1c, &args![transform, to_float(margin), bounds]);
            let lower = load(e, bounds);
            let upper = load(e, bounds + 0x10);
            (lower, upper, sub(upper, lower), carried)
        };
        if cached.addr() != 0 {
            let cached_lower = load(e, cached.addr());
            let cached_upper = load(e, cached.addr() + 0x10);
            let inside = (0..3)
                .all(|lane| cached_lower[lane] <= lower[lane] && upper[lane] <= cached_upper[lane]);
            if inside {
                return -1;
            }
            let margin = to_float(f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half);
            let growth_factor = x87_quiet(e.global::<f32>(GROWTH_FACTOR));
            let sweep_factor = x87_quiet(e.global::<f32>(SWEEP_FACTOR));
            let margin_vector = [margin; 4];
            let lowered = sub(lower, margin_vector);
            let raised = add(margin_vector, upper);
            let zero = [0.0; 4];
            let forward = mul([sweep_factor; 4], zip_with(zero, motion, sse::max));
            let grown = mul([growth_factor; 4], extents);
            let sign = load_bits(e, SIGN_MASK);
            let negated: Vec4 =
                std::array::from_fn(|lane| f32::from_bits(grown[lane].to_bits() ^ sign[lane]));
            let backward = mul([sweep_factor; 4], zip_with(zero, motion, sse::min));
            let new_lower = add(zip_with(forward, negated, sse::max), lowered);
            let new_upper = add(zip_with(backward, grown, sse::min), raised);
            sdk::store4(e, bounds, new_lower);
            sdk::store4(e, bounds + 0x10, new_upper);
            sdk::store4(e, cached.addr(), new_lower);
            sdk::store4(e, cached.addr() + 0x10, new_upper);
        }
        let shape_b = e.mem.u32(entity_b.addr());
        let mut count = e.vcall(shape_b, 0x34, &args![bounds, hits, max_hits]).u32() as i32;
        if count >= max_hits {
            let owner = e.mem.u32(input_address + 0xc);
            let shape_b = e.mem.u32(entity_b.addr());
            count = e
                .vcall(
                    owner + 0xc,
                    8,
                    &args![input, entity_a, entity_b, shape_b, bounds, hits, max_hits],
                )
                .u32() as i32;
            if count >= max_hits - 1 {
                count = max_hits - 1;
            }
        }
        if count > 1 {
            quick_sort_u32(e, hits, 0, count - 1, 0);
        }
        e.mem.set_u32(
            hits.wrapping_add((count as u32).wrapping_mul(4)),
            0xffff_ffff,
        );
        count
    })
}

// Typed from 00d2d9d0
/// Fills an agent function table (no engine-map name; cdecl, one word): `+0` and `+4` the two
/// shared entries `00da6fa0` and `00da6dc0`, `+8` to `+0x14` and `+0x28` zero, `+0x18` to
/// `+0x24` the four agent functions, `+0x2C` the `process` function and the byte 1 at `+0x30`.
pub fn fill_table(e: &mut Engine, table: Ptr) {
    let table = table.addr();
    e.mem.set_u32(table, TABLE_FIRST);
    e.mem.set_u32(table + 0x2c, TABLE_PROCESS);
    e.mem.set_u32(table + 0x28, 0);
    for offset in [0x8, 0xc, 0x10, 0x14] {
        e.mem.set_u32(table + offset, 0);
    }
    e.mem.set_u32(table + 0x18, TABLE_ENTRY_18);
    e.mem.set_u32(table + 0x1c, TABLE_ENTRY_1C);
    e.mem.set_u32(table + 0x20, TABLE_ENTRY_20);
    e.mem.set_u32(table + 0x24, TABLE_ENTRY_24);
    e.mem.set_u32(table + 4, TABLE_SECOND);
    e.mem.set_u8(table + 0x30, 1);
}

// Typed from 00d2da20
/// Registers the agent with the dispatcher (no engine-map name; cdecl, one word: the
/// dispatcher): builds the function table on the stack (`00d2d9d0` after clearing the bytes
/// `+0x30` to `+0x32` and the words `+0x18` to `+0x28`) and calls `00cfbd60` on the dispatcher
/// with the table, -1 and 8.
pub fn register_agent(e: &mut Engine, dispatcher: u32) {
    e.with_stack(0x40, |e, table| {
        for offset in [0x30, 0x31, 0x32] {
            e.mem.set_u8(table.addr() + offset, 0);
        }
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(table.addr() + offset, 0);
        }
        typed_call!(FAMILY, 0x00d2_d9d0, fill_table(e, table));
        e.call(REGISTER_AGENT, &args![dispatcher, table, u32::MAX, 8u32]);
    });
}
