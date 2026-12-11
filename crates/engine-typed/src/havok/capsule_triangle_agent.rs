//! `hkpCapsuleTriangleAgent`: the collision agent of a capsule (body A) and a triangle
//! (body B) - its cleanup, its closest point and penetration queries (virtual and static),
//! the agent entry builders and registrations, the symmetric linear cast, the per-pair
//! `processCollision` and the symmetric wrappers.
//!
//! The agent's base is `hkpCollisionAgent`: contact manager `+8`, three 16-bit manifold
//! contact point ids at `+0xC` (`0xFFFF` = none), and from `+0x14` a cache of five floats of
//! the triangle (made by `00cd72a0`). A body is an `hkpCdBody` (shape `+0`, motion `+8`); the
//! capsule shape holds its radius at `+0x10` and its end points at `+0x20` and `+0x30`, the
//! triangle shape its radius at `+0x10` and its vertices at `+0x20`, `+0x30` and `+0x40`.
//!
//! The vector maths is SSE (`f32` lane by lane); the x87 steps are ordered `f32` compares or
//! stores.

use super::agents;
use super::capsule_capsule_agent::{
    load_matrix, low_id, radius_bits, store_ends, transform_point, world_ends,
};
use super::sdk;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// Profiling labels: `"TtCapsTriangle"`, `"TtCapsuleTri"` (`processCollision`) and the shared
/// end label.
const LABEL_TRIANGLE: u32 = 0x010c_ef80;
const LABEL_PROCESS: u32 = 0x010c_ef70;
const LABEL_END: u32 = 0x010c_41f8;
/// `hkCollideCapsuleUtilCapsVsTri` (cdecl, 9 words: capsule ends, capsule radius, triangle
/// vertices, triangle radius, cache, tolerance, search manifold, out contacts, features).
const CAPS_VS_TRI: u32 = 0x00cd_6520;
/// Makes the cache of a triangle (cdecl: the triangle's vertices, the cache).
const TRIANGLE_PREPARE: u32 = 0x00cd_72a0;
/// Replaces the normal's first three lanes of a contact (`this` = the contact, the vector).
const SET_NORMAL: u32 = 0x00ca_ad60;
/// The linear cast of the bounding-volume pair (cdecl: two bodies, input, two collectors).
const LINEAR_CAST: u32 = 0x00da_f8e0;
/// `hkpCollisionDispatcher` agent registrations (`this` = dispatcher, `RET 0xC`).
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const REGISTER_AGENT_OTHER: u32 = 0x00cf_bcc0;
/// The `float` large enough to mean "no limit" (`0104da48`).
const LARGE_FLOAT: u32 = 0x0104_da48;
/// The four-lane sign mask and the three-lane one (`010c44d0`, `010c4c00`).
const NEGATE_ALL_MASK: u32 = 0x010c_44d0;
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
/// The collectors the symmetric wrappers build: a flip collector, a flip cast collector and
/// a flip body collector.
const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const FLIP_CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;
const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;

/// The frame the queries build on the stack: three contacts of 0x20 bytes, three feature
/// entries of 8 bytes, the capsule's end points, the triangle's vertices (in world space), a
/// byte for the kind of the feature asked about, a temporary vector, the triangle's cache and
/// a copy of a contact followed by the two bodies.
const OUT: u32 = 0;
const FEATURES: u32 = 0x60;
const ENDS: u32 = 0x80;
const TRIANGLE: u32 = 0xa0;
const KIND: u32 = 0xd0;
const TEMP: u32 = 0xe0;
const CACHE: u32 = 0xf0;
const COPY: u32 = 0x110;
const FRAME_SIZE: u32 = 0x138;

/// The two bodies, the input and the triangle's cache of a query.
#[derive(Clone, Copy)]
struct Pair {
    body_a: u32,
    body_b: u32,
    input: u32,
    cache: u32,
}

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

/// Moves the capsule's end points and the triangle's vertices to world space into `frame`
/// and runs `hkCollideCapsuleUtilCapsVsTri` (`00cd6520`) on them with the radii, the cache,
/// the input's tolerance (`+8`, an x87 load and store), `search_manifold`, the contacts at
/// `out` and the feature entries at `features` (0 for none).
fn collide(e: &mut Engine, frame: u32, out: u32, pair: Pair, search_manifold: u32, features: u32) {
    let ends = world_ends(e, pair.body_a);
    store_ends(e, frame + ENDS, ends);
    let shape = e.mem.u32(pair.body_b);
    let rows = load_matrix(e, e.mem.u32(pair.body_b + 8));
    for (offset, vertex_offset) in [0x20u32, 0x30, 0x40].into_iter().zip([0u32, 0x10, 0x20]) {
        let vertex = transform_point(&rows, sdk::load4(e, shape + offset));
        sdk::store4(e, frame + TRIANGLE + vertex_offset, vertex);
    }
    let radius_a = radius_bits(e, pair.body_a);
    let radius_b = radius_bits(e, pair.body_b);
    let tolerance = x87_quiet_bits(e.mem.u32(pair.input + 8));
    e.call(
        CAPS_VS_TRI,
        &args![
            frame + ENDS,
            radius_a,
            frame + TRIANGLE,
            radius_b,
            pair.cache,
            tolerance,
            search_manifold,
            out,
            features
        ],
    );
}

/// The cache of a static query: made by `00cd72a0` from the triangle's vertices
/// (`shape + 0x20`) into the frame.
fn make_cache(e: &mut Engine, frame: u32, body_b: u32) -> u32 {
    let shape = e.mem.u32(body_b);
    e.call(TRIANGLE_PREPARE, &args![shape + 0x20, frame + CACHE]);
    frame + CACHE
}

/// Asks the triangle shape (`[shape + 0x40]`, with the shape as `this`) about the feature
/// `index` of the contact at `contact`: the feature's vertex indices (`+2` of its entry), the
/// kind byte in the frame, the contact, both motions, the capsule shape and a copy of the
/// contact's normal vector (`+0x10`) in the frame, which the shape may change. Answers the
/// shape's answer (0 drop the contact, 1 take the changed vector).
fn ask_feature(e: &mut Engine, frame: u32, index: u32, pair: Pair, contact: u32) -> u32 {
    copy_vec(e, contact + 0x10, frame + TEMP);
    let shape_a = e.mem.u32(pair.body_a);
    let motion_a = e.mem.u32(pair.body_a + 8);
    let shape_b = e.mem.u32(pair.body_b);
    let motion_b = e.mem.u32(pair.body_b + 8);
    e.vcall(
        shape_b,
        0x40,
        &args![
            frame + FEATURES + 8 * index + 2,
            frame + KIND,
            contact,
            motion_b,
            shape_a,
            motion_a,
            frame + TEMP
        ],
    )
    .u32()
}

/// What the closest point queries do after the utility: picks the contact of the smaller gap
/// (lane 3 of the normal at `+0x1C`; the second also when the gaps are equal or unordered)
/// when it is below the input's tolerance (`+8`); then, when the input's word `+4` is set and
/// the feature kind is not 0, asks the triangle shape about the feature: answer 0 drops the
/// contact, answer 1 puts the vector it changed into the contact's normal (`00caad60`).
fn pick_contact(e: &mut Engine, frame: u32, pair: Pair) -> Option<u32> {
    let first = e.mem.f32(frame + OUT + 0x1c);
    let second = e.mem.f32(frame + OUT + 0x3c);
    let tolerance = e.mem.f32(pair.input + 8);
    let index = if second > first {
        if tolerance > first {
            0
        } else {
            return None;
        }
    } else if tolerance > second {
        1
    } else {
        return None;
    };
    let contact = frame + OUT + 0x20 * index;
    let kind = e.mem.u8(frame + FEATURES + 8 * index);
    e.mem.set_u8(frame + KIND, kind);
    if e.mem.u32(pair.input + 4) != 0 && kind != 0 {
        match ask_feature(e, frame, index, pair, contact) {
            0 => return None,
            1 => {
                e.call(SET_NORMAL, &args![contact, frame + TEMP]);
            }
            _ => {}
        }
    }
    Some(contact)
}

/// `getClosestPoints`: profiled (`"TtCapsTriangle"`); `this` gives the cache (`this + 0x14`)
/// of the virtual version, the static version makes it. The picked contact is copied (32
/// bytes), followed by body A and body B, and that `hkpCdPoint` is handed to the collector
/// (slot 4, `addCdPoint`).
fn closest_points(
    e: &mut Engine,
    this: Option<u32>,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    sdk::monitor_record(e, LABEL_TRIANGLE);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let cache = match this {
            Some(this) => this + 0x14,
            None => make_cache(e, frame, body_b),
        };
        let pair = Pair {
            body_a,
            body_b,
            input,
            cache,
        };
        collide(e, frame, frame + OUT, pair, 0, frame + FEATURES);
        if let Some(contact) = pick_contact(e, frame, pair) {
            copy_vec(e, contact, frame + COPY);
            copy_vec(e, contact + 0x10, frame + COPY + 0x10);
            e.mem.set_u32(frame + COPY + 0x20, body_a);
            e.mem.set_u32(frame + COPY + 0x24, body_b);
            e.vcall(collector, 4, &args![frame + COPY]);
        }
    });
    sdk::monitor_record(e, LABEL_END);
}

/// `getPenetrations`: profiled (`"TtCapsTriangle"`); the cache as in `closest_points`; the
/// collector (slot 4, with the two bodies) is told when the gap of the first or of the second
/// contact is below 0 (ordered compares).
fn penetrations(
    e: &mut Engine,
    this: Option<u32>,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    sdk::monitor_record(e, LABEL_TRIANGLE);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let cache = match this {
            Some(this) => this + 0x14,
            None => make_cache(e, frame, body_b),
        };
        let pair = Pair {
            body_a,
            body_b,
            input,
            cache,
        };
        collide(e, frame, frame + OUT, pair, 0, 0);
        let first = e.mem.f32(frame + OUT + 0x1c);
        let second = e.mem.f32(frame + OUT + 0x3c);
        if first < 0.0 || second < 0.0 {
            e.vcall(collector, 4, &args![body_a, body_b]);
        }
    });
    sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d39930
/// `hkpCapsuleTriangleAgent::cleanup` (Xbox PDB): gives every contact point id that is not
/// `0xFFFF` back to the contact manager (`[this + 8]`, slot `0x14`, with the id and `param`),
/// then runs the agent's deleting destructor (slot 0, argument 1).
pub fn cleanup(e: &mut Engine, this: Ptr, param: u32) {
    e.call(0x00d3_b3d0, &args![this, param]);
}

// Typed from 00d399f0
/// A static helper of the unit (no engine-map name): moves the capsule of body A and the
/// triangle of body B to world space and runs `hkCollideCapsuleUtilCapsVsTri` (`00cd6520`)
/// on them with the radii, `cache`, the input's tolerance (`+8`), `search_manifold`, the
/// contacts at `out` and no feature entries.
pub fn collide_fragment(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cache: u32,
    search_manifold: u32,
    out: u32,
) {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let pair = Pair {
            body_a: body_a.addr(),
            body_b: body_b.addr(),
            input: input.addr(),
            cache,
        };
        collide(e, frame.addr(), out, pair, search_manifold, 0);
    });
}

// Typed from 00d39980
/// No name in the engine map (the agent class is unconfirmed): a collision agent creation
/// function, cdecl, four stack words (nothing popped): the first is the first collidable,
/// the second and third are never read and the last is the contact manager. Allocates 0x28
/// bytes through the memory router's allocator and fills the block: the size at +4, the
/// count 1 at +6, the manager at +8, `0xffff` at +0xc, +0xe and +0x10 and the vtable
/// `010ceefc` at +0 (replaced by `010cef38` once the cache is made). Then calls `00cd72a0`
/// with the shape's data at +0x20 and the block + 0x14. Returns the block.
pub fn create_agent(
    e: &mut Engine,
    body_a: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(block + 4, 0x28);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    e.mem.set_u16(block + 0xc, 0xffff);
    e.mem.set_u16(block + 0xe, 0xffff);
    e.mem.set_u16(block + 0x10, 0xffff);
    e.mem.set_u32(block, 0x010c_eefc);
    let shape = e.mem.u32(body_a);
    e.call(TRIANGLE_PREPARE, &args![shape + 0x20, block + 0x14]);
    e.mem.set_u32(block, 0x010c_ef38);
    block
}

// Typed from 00d39bf0
/// A static closest point query of the unit (no engine-map name), without profiling and with
/// the caller's `cache`: runs the capsule against the triangle (see `pick_contact`) and, when
/// a contact is picked, copies it (32 bytes) to `out` and answers 1; else answers 0.
pub fn closest_point_fragment(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cache: u32,
    out: Ptr,
) -> u32 {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let pair = Pair {
            body_a: body_a.addr(),
            body_b: body_b.addr(),
            input: input.addr(),
            cache,
        };
        collide(e, frame, frame + OUT, pair, 0, frame + FEATURES);
        match pick_contact(e, frame, pair) {
            Some(contact) => {
                copy_vec(e, contact, out.addr());
                copy_vec(e, contact + 0x10, out.addr() + 0x10);
                1
            }
            None => 0,
        }
    })
}

// Typed from 00d39ef0
/// `hkpCapsuleTriangleAgent::getClosestPoints` (Xbox PDB): profiled; the capsule of body A
/// against the triangle of body B with the agent's cache (`this + 0x14`); the picked contact
/// goes to the collector (see `closest_points`).
pub fn get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(
        e,
        Some(this.addr()),
        body_a.addr(),
        body_b.addr(),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3a280
/// The static (cdecl) `getClosestPoints` of the capsule-triangle pair (no engine-map name):
/// as the virtual version, with a cache made on the stack by `00cd72a0`.
pub fn closest_points_static(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(
        e,
        None,
        body_a.addr(),
        body_b.addr(),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3a620
/// `hkpCapsuleTriangleAgent::getPenetrations` (Xbox PDB): profiled; the capsule of body A
/// against the triangle of body B with the agent's cache (`this + 0x14`); the collector is
/// told when a gap is below 0 (see `penetrations`).
pub fn get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    penetrations(
        e,
        Some(this.addr()),
        body_a.addr(),
        body_b.addr(),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3a8c0
/// The static (cdecl) `getPenetrations` of the capsule-triangle pair (no engine-map name): as
/// the virtual version, with a cache made on the stack by `00cd72a0`.
pub fn penetrations_static(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    penetrations(
        e,
        None,
        body_a.addr(),
        body_b.addr(),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3ab60
/// Fills an agent function entry (no engine-map name; cdecl, `EAX` holds the entry on
/// return) with the direct functions of the capsule-triangle pair: `createFunc`
/// `00d398c0`, `getPenetrations` `00d3a8c0`, `getClosestPoints` `00d3a280`, `linearCast`
/// `00daf8e0`; both flag bytes (`+0x10`, `+0x11`) 0.
pub fn fill_direct_entry(e: &mut Engine, entry: Ptr) {
    let entry = entry.addr();
    for (index, word) in (0u32..).zip([0x00d3_98c0u32, 0x00d3_a8c0, 0x00d3_a280, 0x00da_f8e0]) {
        e.mem.set_u32(entry + 4 * index, word);
    }
    e.mem.set_u8(entry + 0x10, 0);
    e.mem.set_u8(entry + 0x11, 0);
}

// Typed from 00d3ab90
/// Fills an agent function entry (no engine-map name; cdecl, `EAX` holds the entry on
/// return) with the symmetric functions: `createFunc` `00d39980`, `getPenetrations`
/// `00d3b1a0`, `getClosestPoints` `00d3b220`, `linearCast` `00d3ac80`; the flag bytes `+0x10`
/// = 1 and `+0x11` = 0.
pub fn fill_symmetric_entry(e: &mut Engine, entry: Ptr) {
    let entry = entry.addr();
    for (index, word) in (0u32..).zip([0x00d3_9980u32, 0x00d3_b1a0, 0x00d3_b220, 0x00d3_ac80]) {
        e.mem.set_u32(entry + 4 * index, word);
    }
    e.mem.set_u8(entry + 0x10, 1);
    e.mem.set_u8(entry + 0x11, 0);
}

/// The registration of both entries with a dispatcher through `register` (`this` = the
/// dispatcher, `(entry, type a, type b)`): the symmetric entry for the types (3, 5), then the
/// direct entry for (5, 3), both built in the same 20-byte block on the stack.
fn register_entries(e: &mut Engine, dispatcher: Ptr, register: u32) {
    e.with_stack(0x14, |e, entry| {
        typed_call!(FAMILY, 0x00d3_ab90, fill_symmetric_entry(e, entry));
        e.call(register, &args![dispatcher, entry, 3u32, 5u32]);
        typed_call!(FAMILY, 0x00d3_ab60, fill_direct_entry(e, entry));
        e.call(register, &args![dispatcher, entry, 5u32, 3u32]);
    });
}

// Typed from 00d3abc0
/// Registers the capsule-triangle agent with a dispatcher (no engine-map name): the
/// symmetric entry (`00d3ab90`) for the shape types (3, 5) and the direct entry (`00d3ab60`)
/// for (5, 3), through `00cfbbe0`.
pub fn register_agent(e: &mut Engine, dispatcher: Ptr) {
    register_entries(e, dispatcher, REGISTER_AGENT);
}

// Typed from 00d3ac20
/// As `00d3abc0`, through the other registration function `00cfbcc0`.
pub fn register_agent_other(e: &mut Engine, dispatcher: Ptr) {
    register_entries(e, dispatcher, REGISTER_AGENT_OTHER);
}

/// XORPS of the vector at `at` with the mask at `010c4c00` (the sign of lanes 0 to 2).
fn negate_xyz(e: &mut Engine, at: u32) {
    for lane in 0..4u32 {
        let mask = e.mem.u32(NEGATE_XYZ_MASK + 4 * lane);
        let value = e.mem.u32(at + 4 * lane) ^ mask;
        e.mem.set_u32(at + 4 * lane, value);
    }
}

/// Turns the time-of-impact words around that start at `base`: the two nibbles of the byte at
/// `base + 0xA` swap, the bytes at `base + 8` and `base + 9` exchange, the `u16` at `base` is
/// exchanged with the one at index `(old base + 9) + (old base + 8) - 1` of the array that
/// starts there, and when the AND of the two bytes is then 2 the words at `base + 2` and
/// `base + 4` exchange.
fn flip_toi_words(e: &mut Engine, base: u32) {
    let packed = e.mem.u8(base + 0xa);
    let swapped = (packed >> 4) | ((packed & 0xf) << 4);
    let old_9 = e.mem.u8(base + 9);
    e.mem.set_u8(base + 0xa, swapped);
    let old_8 = e.mem.u8(base + 8);
    e.mem.set_u8(base + 9, old_8);
    e.mem.set_u8(base + 8, old_9);
    let index = u32::from(old_9)
        .wrapping_add(u32::from(old_8))
        .wrapping_sub(1);
    let other_at = base.wrapping_add(index.wrapping_mul(2));
    let first = e.mem.u16(base);
    let other = e.mem.u16(other_at);
    e.mem.set_u16(base, other);
    e.mem.set_u16(other_at, first);
    if e.mem.u8(base + 8) & e.mem.u8(base + 9) == 2 {
        let at_2 = e.mem.u16(base + 2);
        let at_4 = e.mem.u16(base + 4);
        e.mem.set_u16(base + 2, at_4);
        e.mem.set_u16(base + 4, at_2);
    }
}

/// Runs `f` with a flip-body collector (vtable `010ce81c`, byte 0 at `+4`, the caller's word
/// at `+8`) built on the stack.
fn with_flip_body_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_BODY_COLLECTOR_VTABLE);
        e.mem.set_u8(flip + 4, 0);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}

/// Runs `f` with a flip collector (vtable `010ce7fc`, the large float through `FLD`/`FSTP` at
/// `+4`, the caller's word at `+8`) built on the stack.
fn with_flip_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_COLLECTOR_VTABLE);
        let large = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
        e.mem.set_u32(flip + 4, large);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}

/// Builds the pair of flip-cast collectors the symmetric linear casts hand on (vtable
/// `010ce80c`, the large float at `+4`, the input's path vector (`input + 0x50`) at `+0x10`
/// and the caller's collector at `+0x20`) and calls `cast_fn` with the swapped bodies, a copy of
/// the input with its path vector negated, the first collector and the second (null when the
/// caller's is).
fn symmetric_linear_cast(
    e: &mut Engine,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
    cast_fn: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let copy = frame;
        let first = frame + 0x70;
        let second = frame + 0x98;
        let large = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
        let path = input.addr() + 0x50;
        let bytes = e.mem.bytes(input.addr(), 0x70);
        e.mem.write(copy, &bytes);
        for lane in 0..4u32 {
            let mask = e.mem.u32(NEGATE_ALL_MASK + 4 * lane);
            let value = e.mem.u32(path + 4 * lane) ^ mask;
            e.mem.set_u32(copy + 0x50 + 4 * lane, value);
        }
        e.mem.set_u32(first, FLIP_CAST_COLLECTOR_VTABLE);
        e.mem.set_u32(first + 4, large);
        for lane in 0..4u32 {
            let value = e.mem.u32(path + 4 * lane);
            e.mem.set_u32(first + 0x10 + 4 * lane, value);
        }
        e.mem.set_u32(first + 0x20, cast_collector);
        let second_argument = if start_collector != 0 {
            e.mem.set_u32(second, FLIP_CAST_COLLECTOR_VTABLE);
            e.mem.set_u32(second + 4, large);
            for lane in 0..4u32 {
                let value = e.mem.u32(path + 4 * lane);
                e.mem.set_u32(second + 0x10 + 4 * lane, value);
            }
            e.mem.set_u32(second + 0x20, start_collector);
            second
        } else {
            0
        };
        cast_fn(e, copy, first, second_argument);
    });
}

/// Runs the process function `process_fn` on the output and turns what it appended around: each
/// contact's position becomes `normal.w * normal + position`, its normal is negated, and when
/// the output's time (`+0x3030`) changed the time-of-impact words are turned too.
fn flip_appended_contacts(e: &mut Engine, output: u32, process_fn: impl FnOnce(&mut Engine)) {
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + 0x3030);
    process_fn(e);
    while point < e.mem.u32(output) {
        let normal: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + 0x10 + offset));
        let position: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + offset));
        for lane in 0u32..4 {
            let index = lane as usize;
            e.mem.set_f32(
                point + 4 * lane,
                normal[3] * normal[index] + position[index],
            );
        }
        negate_xyz(e, point + 0x10);
        point += 0x30;
    }
    let new_time = e.mem.f32(output + 0x3030);
    // FUCOMPP then `TEST AH,0x44; JNP`: the flip is skipped only when the two times are equal.
    if old_time != new_time {
        negate_xyz(e, output + 0x3020);
        flip_toi_words(e, output + 0x3040);
    }
}

// Typed from 00d3ac80
/// The symmetric static linear cast of the capsule-triangle pair (no engine-map name): runs
/// the bounding-volume pair's linear cast `00daf8e0` with the two bodies swapped, a copy of
/// the input whose path vector (`input + 0x50`) is negated, and flip-cast collectors (vtable
/// `010ce80c`) wrapping the caller's two (`start_collector` null stays null).
pub fn symmetric_linear_cast_capsule_triangle(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            e.call(LINEAR_CAST, &args![body_b, body_a, copy, first, second]);
        },
    );
}

/// Gives the id at `id_at` back to the contact manager of the agent (`[this + 8]`, slot
/// `0x14`, with the id and `[output + 4]`) and clears it, when there is one.
fn release_id(e: &mut Engine, this: u32, id_at: u32, output: u32) {
    let id = e.mem.u16(id_at);
    if id != 0xffff {
        let manager = e.mem.u32(this + 8);
        let second = e.mem.u32(output + 4);
        e.vcall(manager, 0x14, &args![u32::from(id), second]);
        e.mem.set_u16(id_at, 0xffff);
    }
}

/// One contact of `processCollision` whose gap is below the tolerance: asks the triangle
/// shape about its feature (answer 0 gives the id back, answer 1 puts the changed vector's
/// first three lanes into the normal), gets an id from the contact manager when there is
/// none (slot `0xC`; an id of `0xFFFF` drops the contact) and appends the 32 bytes of the
/// contact and the id (a word at `+0x20`) at the output's next free contact point.
fn add_contact(e: &mut Engine, frame: u32, index: u32, pair: Pair, this: u32, output: u32) {
    let contact = frame + OUT + 0x20 * index;
    let id_at = this + 0xc + 2 * index;
    let kind = e.mem.u8(frame + FEATURES + 8 * index);
    e.mem.set_u8(frame + KIND, kind);
    if kind != 0 {
        match ask_feature(e, frame, index, pair, contact) {
            0 => {
                release_id(e, this, id_at, output);
                return;
            }
            1 => {
                let temp = sdk::load4(e, frame + TEMP);
                let normal_w = e.mem.f32(contact + 0x1c);
                sdk::store4(e, contact + 0x10, [temp[0], temp[1], temp[2], normal_w]);
            }
            _ => {}
        }
    }
    if e.mem.u16(id_at) == 0xffff {
        let manager = e.mem.u32(this + 8);
        let id = low_id(
            e.vcall(
                manager,
                0xc,
                &args![pair.body_a, pair.body_b, pair.input, output, 0u32, contact],
            )
            .u32(),
        );
        e.mem.set_u16(id_at, id);
        if id == 0xffff {
            return;
        }
    }
    let free = e.mem.u32(output);
    e.mem.set_u32(output, free + 0x30);
    copy_vec(e, contact, free);
    copy_vec(e, contact + 0x10, free + 0x10);
    let id = u32::from(e.mem.u16(id_at));
    e.mem.set_u32(free + 0x20, id);
}

// Typed from 00d3ad70
/// `hkpCapsuleTriangleAgent::processCollision` (Xbox PDB): profiled (`"TtCapsuleTri"`). Runs
/// `hkCollideCapsuleUtilCapsVsTri` (`00cd6520`) on the capsule of body A and the triangle of
/// body B with the agent's cache and the manifold search on, into three contacts and their
/// feature entries. For contact `i` (its id at `this + 0xC + 2 * i`): when the input's
/// tolerance (`+8`) is above its gap it is added to the output (see `add_contact`), else an
/// existing id goes back to the contact manager (slot `0x14`) and is cleared.
pub fn process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let (this, output) = (this.addr(), output.addr());
    let pair = Pair {
        body_a: body_a.addr(),
        body_b: body_b.addr(),
        input: input.addr(),
        cache: this + 0x14,
    };
    sdk::monitor_record(e, LABEL_PROCESS);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        collide(e, frame, frame + OUT, pair, 1, frame + FEATURES);
        for index in 0..3 {
            let gap = e.mem.f32(frame + OUT + 0x20 * index + 0x1c);
            if e.mem.f32(pair.input + 8) > gap {
                add_contact(e, frame, index, pair, this, output);
            } else {
                release_id(e, this, this + 0xc + 2 * index, output);
            }
        }
    });
    sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d3b160
/// `hkpSymmetricAgentLinearCast<hkpCapsuleTriangleAgent>::getPenetrations` (Xbox PDB): runs
/// `hkpCapsuleTriangleAgent::getPenetrations` with the bodies swapped and, in place of the
/// caller's collector word `output`, a flip-body collector (vtable `010ce81c`, byte 0 at
/// `+4`, the caller's word at `+8`). `this` goes on in `ECX`.
pub fn symmetric_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_a620,
            get_penetrations(e, this, body_b, body_a, input, Ptr::new(flip))
        );
    });
}

// Typed from 00d3b1a0
/// The symmetric static `getPenetrations` of the capsule-triangle pair (no engine-map name):
/// runs `00d3a8c0` with the bodies swapped and a flip-body collector around the caller's
/// word `output`.
pub fn symmetric_penetrations_static(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_a8c0,
            penetrations_static(e, body_b, body_a, input, Ptr::new(flip))
        );
    });
}

// Typed from 00d3b1e0
/// `hkpSymmetricAgentLinearCast<hkpCapsuleTriangleAgent>::getClosestPoints` (Xbox PDB): runs
/// `hkpCapsuleTriangleAgent::getClosestPoints` with the bodies swapped and a flip collector
/// (vtable `010ce7fc`, the large float through `FLD`/`FSTP` at `+4`, the caller's word
/// `output` at `+8`). `this` goes on in `ECX`.
pub fn symmetric_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_9ef0,
            get_closest_points(e, this, body_b, body_a, input, Ptr::new(flip))
        );
    });
}

// Typed from 00d3b220
/// The symmetric static `getClosestPoints` of the capsule-triangle pair (no engine-map name):
/// runs `00d3a280` with the bodies swapped and a flip collector around the caller's word
/// `output`.
pub fn symmetric_closest_points_static(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_a280,
            closest_points_static(e, body_b, body_a, input, Ptr::new(flip))
        );
    });
}

// Typed from 00d3b260
/// `hkpSymmetricAgentLinearCast<hkpCapsuleTriangleAgent>::processCollision` (Xbox PDB): runs
/// `hkpCapsuleTriangleAgent::processCollision` with the bodies swapped, then turns what it
/// appended to the output around, as `00d46220` does for the bounding-volume pair.
pub fn symmetric_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let output_address = output.addr();
    flip_appended_contacts(e, output_address, |e| {
        typed_call!(
            FAMILY,
            0x00d3_ad70,
            process_collision(e, this, body_b, body_a, input, output)
        );
    });
}
