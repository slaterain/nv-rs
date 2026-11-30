//! The narrow phase's per-pair work and the thread's memory router: `hkBvTreeAgent3::process` (a
//! body against a tree shape: the terrain, a MOPP: the tree queried for the leaves near the body,
//! then the one-to-many machine over them), `hkPredGskAgent3::process` (two convex bodies: the
//! time of impact or the cached closest points' vertices, moved by the bodies' transforms and
//! handed to the manifold), and the thread's memory router (`TlsGetValue` of the index at
//! `01268108`), which the agents take their scratch buffers from.
//!
//! Both agents bracket their work with records in the thread's profiling stream (`TlsGetValue` of
//! the index at `0126835c`: the cursor at +4, the limit at +0xC): a label and the time stamp's low
//! word, while the stream has room. The time stamp is the host's clock, as in the translation (the
//! exe's `RDTSC`; nothing in the game reads it back).
//!
//! The predictive agent's few x87 steps are done in `f64` with a float store where the exe stores,
//! as its translation does (the narrow phase runs on the Havok threads, at 53 bits).

use super::{maths, shapes, FAMILY};
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, sync_direct, typed_call, Engine};

/// The thread's memory router's TLS index (`01268108`) and the profiling stream's (`0126835c`).
const ROUTER_INDEX: u32 = 0x0126_8108;
const PROFILE_INDEX: u32 = 0x0126_835c;
/// The tree agent's profiling labels: `LtBvTree3` and `StQueryTree` (one 16-byte record),
/// `StNarrow`, and its end label `Et` (`01076f38`); the predictive agent's `TtPredGskf3` and its end
/// label (`010c41f8`).
const TREE_BEGIN: u32 = 0x010c_e7ec;
const TREE_QUERY: u32 = 0x010c_e7e0;
const TREE_NARROW: u32 = 0x010c_e7d4;
const TREE_END: u32 = 0x0107_6f38;
const GSK_BEGIN: u32 = 0x010c_f220;
const GSK_END: u32 = 0x010c_41f8;

/// `hkBvTreeAgent3::calcAabbAndQueryTree` (`00d2d4f0`, cdecl, eight words) and the one-to-many
/// machine (`00da4aa0`, cdecl, five words).
const CALC_AABB_AND_QUERY_TREE: u32 = 0x00d2_d4f0;
const AGENT_1N_PROCESS: u32 = 0x00da_4aa0;
/// `hk4dGskCollideCalcToi` (cdecl, seven words), `hkGskAgentUtil::processCollisionNoTim` (cdecl,
/// seven words) and the manifold's point adder (`00dae3a0`, cdecl, five words).
const COLLIDE_CALC_TOI: u32 = 0x00db_60c0;
const PROCESS_COLLISION_NO_TIM: u32 = 0x00db_4180;
const ADD_POINTS: u32 = 0x00da_e3a0;
/// The shapes' `convertVertexIdsToVertices` slot and the bodies this family has.
const SLOT_GET_VERTICES: u32 = 0x3c;
const SPHERE_VERTICES: u32 = 0x00cd_8080;
const TRIANGLE_VERTICES: u32 = 0x00d2_0370;
const CONVEX_VERTICES: u32 = 0x00d5_9060;
/// The GSK cache in an agent's data block: the two shapes' vertex counts and the entry count.
const CACHE: u32 = 0xc;

/// The low word of the time stamp counter (`RDTSC`); the host's clock stands in, as in the
/// translation.
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// The calling thread's profiling stream.
fn profile_stream(e: &mut Engine) -> u32 {
    let index = e.mem.u32(PROFILE_INDEX);
    sync_direct::tls_get_value(e, index)
}

/// A 12-byte record (`label`, time stamp) while the stream has room.
fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0xc));
    }
}

// Typed from 00c85750
/// The calling thread's memory router (no map name, `hkmemoryrouter`'s unit): `TlsGetValue` of the
/// index at `01268108`.
pub fn memory_router(e: &mut Engine) -> u32 {
    let index = e.mem.u32(ROUTER_INDEX);
    sync_direct::tls_get_value(e, index)
}

// Typed from 00d2d890
/// `hkBvTreeAgent3::process` (engine map; cdecl `(agent, unused, result, unused, last)`): between
/// its profiling records, 0x4000 bytes off the memory router's cursor for a hit buffer; the inverse
/// of the agent's transform (+0x20) in a local; the tree queried (`calcAabbAndQueryTree` with the
/// two collidables, that transform, the velocity +0x70, the input +0xC, no cache, the buffer and
/// 0x1000 hits); the second collidable's leaf source (its object's slot 0x10, the jump of
/// `00d2d4b0` in place); the one-to-many machine (the result, the agent, that source, the buffer or
/// 0 for a negative count, the last word); and the cursor put back. Answers the result plus 0x10.
pub fn bv_tree_process(
    e: &mut Engine,
    agent: Ptr,
    _unused_1: u32,
    result: u32,
    _unused_2: u32,
    last: u32,
) -> u32 {
    let agent = agent.addr();
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, TREE_BEGIN);
        e.mem.set_u32(cursor.wrapping_add(0xc), TREE_QUERY);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0x10));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, memory_router(e));
    let buffer = e.mem.u32(router);
    e.mem.set_u32(router, buffer.wrapping_add(0x4000));
    let (count, source) = e.with_stack(0x250, |e, locals| {
        let transform = locals.addr();
        let leaves = transform.wrapping_add(0x40);
        let (to, from) = (Ptr::new(transform), Ptr::new(agent.wrapping_add(0x20)));
        typed_call!(FAMILY, 0x00cb_21e0, maths::set_inverse(e, to, from));
        let first = e.mem.u32(agent);
        let second = e.mem.u32(agent.wrapping_add(4));
        let input = e.mem.u32(agent.wrapping_add(0xc));
        let count = e
            .call(
                CALC_AABB_AND_QUERY_TREE,
                &args![
                    first,
                    second,
                    transform,
                    agent.wrapping_add(0x70),
                    input,
                    0u32,
                    buffer,
                    0x1000u32
                ],
            )
            .i32();
        let object = e.mem.u32(second);
        let source = e.vcall(object, 0x10, &args![second, leaves]).u32();
        (count, source)
    });
    profile_record(e, TREE_NARROW);
    let hits = if count < 0 { 0 } else { buffer };
    e.call(AGENT_1N_PROCESS, &args![result, agent, source, hits, last]);
    profile_record(e, TREE_END);
    let router = typed_call!(FAMILY, 0x00c8_5750, memory_router(e));
    e.mem.set_u32(router, buffer);
    result.wrapping_add(0x10)
}

/// A float as the x87 loads and stores it (a signalling NaN quieted).
fn quiet(e: &Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

/// The root of the parent chain (+0xC) from `body`.
fn root_body(e: &Engine, body: u32) -> u32 {
    let mut root = body;
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            return root;
        }
        root = parent;
    }
}

/// `min(m * f, weight + g * m)` of the settings' floats at `at` and `at + 4`, each step in `f64`
/// and the two ends stored as floats; on a tie or a NaN the second.
fn smaller_bound(e: &Engine, at: u32, scale: f32, weight: f32) -> f32 {
    let upper = to_float(f64::from(quiet(e, at)) * f64::from(scale));
    let lower =
        to_float(f64::from(quiet(e, at.wrapping_add(4))) * f64::from(scale) + f64::from(weight));
    if lower > upper {
        upper
    } else {
        lower
    }
}

/// The shape's vertices of the cache's ids into `out` (slot 0x3C), the sphere's, the triangle's and
/// the convex vertices shape's directly.
fn shape_vertices(e: &mut Engine, shape: u32, ids: u32, count: u32, out: u32) {
    let (this, ids_at, out_at) = (Ptr::new(shape), Ptr::new(ids), Ptr::new(out));
    let n = count as i32;
    match crate::slot_target(e, shape, SLOT_GET_VERTICES) {
        SPHERE_VERTICES => {
            typed_call!(
                FAMILY,
                SPHERE_VERTICES,
                shapes::sphere_vertices(e, this, ids_at, n, out_at)
            );
        }
        TRIANGLE_VERTICES => {
            typed_call!(
                FAMILY,
                TRIANGLE_VERTICES,
                shapes::triangle_vertices(e, this, ids_at, n, out_at)
            );
        }
        CONVEX_VERTICES => {
            typed_call!(
                FAMILY,
                CONVEX_VERTICES,
                shapes::convex_vertices(e, this, ids_at, n, out_at)
            );
        }
        _ => {
            e.vcall(shape, SLOT_GET_VERTICES, &args![ids, count, out]);
        }
    }
}

/// The `count` vertices from `first` moved by the transform at `transform` (`(y r1 + x r0) + (z r2
/// + t)`), last to first. The exe's loop tests at its end: a count of 0 moves the vector just below
/// `first`.
fn transform_vertices(e: &mut Engine, transform: u32, first: u32, count: u32) {
    let [r0, r1, r2] = maths::columns(e, transform);
    let t = maths::load(e, transform.wrapping_add(0x30));
    let mut index = count as i32 - 1;
    loop {
        let at = first.wrapping_add((index as u32) << 4);
        let v = maths::load(e, at);
        let moved: maths::Vec4 = core::array::from_fn(|lane| {
            (v[1] * r1[lane] + v[0] * r0[lane]) + (v[2] * r2[lane] + t[lane])
        });
        maths::store(e, at, moved);
        index -= 1;
        if index < 0 {
            break;
        }
    }
}

/// The predictive agent's vertex path for a non-zero entry count, in the exe's frame (the local
/// array of vertices 0x70 above the frame block): the input (its fourth word the time of impact
/// just stored), the two shapes' radii, the tolerance (the owner's +8) and the square of their sum
/// above the array for `00dae3a0`; both shapes' vertices of the cache, each moved by its body's
/// transform; the points added. When entries are left the collector's newest record
/// (`first - 0x30 * entries`) is appended to the list at +0x3080.
fn collide_vertices(
    e: &mut Engine,
    pair: u32,
    data: u32,
    entries: u32,
    input: u32,
    collector: u32,
) {
    e.with_stack(0x184, |e, frame| {
        let f = frame.addr().wrapping_sub(0xc);
        let owner = e.mem.u32(pair.wrapping_add(0xc));
        let tolerance = quiet(e, owner.wrapping_add(8));
        e.mem.set_u32(f.wrapping_add(0x188), tolerance.to_bits());
        let body_a = e.mem.u32(pair);
        let body_b = e.mem.u32(pair.wrapping_add(4));
        let shape_a = e.mem.u32(body_a);
        let shape_b = e.mem.u32(body_b);
        let radius_a = quiet(e, shape_a.wrapping_add(0x10));
        e.mem.set_u32(f.wrapping_add(0x180), radius_a.to_bits());
        let radius_b = quiet(e, shape_b.wrapping_add(0x10));
        e.mem.set_u32(f.wrapping_add(0x184), radius_b.to_bits());
        for lane in [0u32, 4, 8, 12] {
            let word = e.mem.u32(input.wrapping_add(lane));
            e.mem.set_u32(f.wrapping_add(0x170 + lane), word);
        }
        let sum = to_float((f64::from(radius_a) + f64::from(tolerance)) + f64::from(radius_b));
        let squared = to_float(f64::from(sum) * f64::from(sum));
        e.mem.set_u32(f.wrapping_add(0x18c), squared.to_bits());
        let count_a = u32::from(e.mem.u8(data.wrapping_add(CACHE)));
        let count_b = u32::from(e.mem.u8(data.wrapping_add(CACHE + 1)));
        let source = data.wrapping_add(0x10 + entries * 8);
        // The second body waits in a frame slot that a count of 0 would move as a vertex.
        e.mem.set_u32(f.wrapping_add(0x6c), body_b);
        let first_array = f.wrapping_add(0x70);
        shape_vertices(e, shape_a, source, count_a, first_array);
        let motion_a = e.mem.u32(body_a.wrapping_add(8));
        transform_vertices(e, motion_a, first_array, count_a);
        let second_array = first_array.wrapping_add(count_a * 0x10);
        shape_vertices(
            e,
            shape_b,
            source.wrapping_add(count_a * 2),
            count_b,
            second_array,
        );
        let body_b = e.mem.u32(f.wrapping_add(0x6c));
        let motion_b = e.mem.u32(body_b.wrapping_add(8));
        transform_vertices(e, motion_b, second_array, count_b);
        let manager = e.mem.u32(pair.wrapping_add(0x10));
        e.call(
            ADD_POINTS,
            &args![
                data.wrapping_add(CACHE),
                first_array,
                0u32,
                collector,
                manager
            ],
        );
    });
    let entries = u32::from(e.mem.u8(data.wrapping_add(CACHE + 2)));
    if entries == 0 {
        return;
    }
    let list = e.mem.u32(collector.wrapping_add(0x3080));
    if list != 0 {
        let record = e.mem.u32(collector).wrapping_sub(entries * 0x30);
        let cursor = e.mem.u32(list.wrapping_add(4));
        e.mem.set_u32(cursor, record);
        e.mem.set_u32(list.wrapping_add(4), cursor.wrapping_add(4));
    }
}

// Typed from 00d41a30
/// `hkPredGskAgent3::process` (engine map; cdecl `(pair, entry, data, input, collector)`), between
/// its profiling records. `pair` holds the two bodies (+0, +4), the owner (+0xC, its settings block
/// at +0x60), the manager (+0x10) and the time of impact (+0x60). With the settings' word +0x10 set,
/// the smaller of the root bodies' floats +0x4C scales the settings' bounds: a first bound above the
/// time of impact calls `hk4dGskCollideCalcToi` (the scale, both bounds) and then
/// `processCollisionNoTim`. Otherwise a time of impact above the settings' +0xC with bit 4 of the
/// data's byte +0xB clear becomes the input's fourth word and, with cache entries, takes the vertex
/// path; anything else calls `processCollisionNoTim`. The entry's byte +2 takes the entry count;
/// answers the address behind the cache.
pub fn pred_gsk_process(
    e: &mut Engine,
    pair: Ptr,
    entry: Ptr,
    data: Ptr,
    input: Ptr,
    collector: Ptr,
) -> u32 {
    let (pair, entry, data) = (pair.addr(), entry.addr(), data.addr());
    let (input, collector) = (input.addr(), collector.addr());
    profile_record(e, GSK_BEGIN);
    let cache = data.wrapping_add(CACHE);
    let owner = e.mem.u32(pair.wrapping_add(0xc));
    let toi = quiet(e, pair.wrapping_add(0x60));
    let settings = e.mem.u32(owner.wrapping_add(0x60));
    let mut vertex_path = true;
    if e.mem.u32(settings.wrapping_add(0x10)) != 0 {
        let body_a = root_body(e, e.mem.u32(pair));
        let body_b = root_body(e, e.mem.u32(pair.wrapping_add(4)));
        let first = quiet(e, body_a.wrapping_add(0x4c));
        let second = quiet(e, body_b.wrapping_add(0x4c));
        let scale = if second > first { first } else { second };
        let weight = quiet(e, input.wrapping_add(0xc));
        let bound = smaller_bound(e, settings.wrapping_add(0x18), scale, weight);
        if bound > toi || bound.is_nan() || toi.is_nan() {
            let limit = smaller_bound(e, settings.wrapping_add(0x28), scale, weight);
            e.call(
                COLLIDE_CALC_TOI,
                &args![
                    pair,
                    scale.to_bits(),
                    bound.to_bits(),
                    limit.to_bits(),
                    data,
                    input,
                    collector
                ],
            );
            vertex_path = false;
        }
    }
    let mut no_tim = true;
    if vertex_path {
        let threshold = quiet(e, settings.wrapping_add(0xc));
        if threshold < toi && e.mem.u8(data.wrapping_add(0xb)) & 0x10 == 0 {
            no_tim = false;
            e.mem.set_u32(input.wrapping_add(0xc), toi.to_bits());
            let entries = u32::from(e.mem.u8(cache.wrapping_add(2)));
            if entries != 0 {
                collide_vertices(e, pair, data, entries, input, collector);
            }
        }
    }
    if no_tim {
        e.call(
            PROCESS_COLLISION_NO_TIM,
            &args![pair, entry, data, data, cache, input, collector],
        );
    }
    let entries = e.mem.u8(cache.wrapping_add(2));
    e.mem.set_u8(entry.wrapping_add(2), entries);
    let counts = [0u32, 1, 2].map(|at| u32::from(e.mem.u8(cache.wrapping_add(at))));
    let next =
        (((counts[1] + counts[2] * 4 + counts[0]) * 2 + 0x1f) & 0xffff_fff0).wrapping_add(data);
    profile_record(e, GSK_END);
    next
}
