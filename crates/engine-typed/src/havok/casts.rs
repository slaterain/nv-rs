//! The ray casts the game makes every frame (the camera, the actors' line of sight and footing,
//! the projectiles, the ragdolls' penetration checks): the world ray caster's broad-phase callback
//! for each object the ray's box meets, the phantom's ray against its overlapping objects, the
//! shapes' ray casts with a collector (a convex shape, the terrain's height field tree and its
//! height field, a MOPP tree), the closest-hit collector and the shape keys of a hit's body chain;
//! the world's ray cast and its ray caster, the rotated-normal collector and the ragdoll's
//! penetration cast.
//!
//! A ray input (`hkpShapeRayCastInput`) is the start (+0), the end (+0x10), the filter info (+0x20)
//! and the filter pointer (+0x24); an output holds the normal (+0), the fraction (+0x10) and the
//! shape keys (+0x20). A shape's ray cast with a collector (slot 0x24) and a collector's `addRayHit`
//! (slot 0) are answered directly when they hold this family's bodies.

use super::maths::{self, Vec4};
use super::{agents, height_field, mopp, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The shapes' ray cast with a collector (slot 0x24, `(input, body, collector)`) and their own ray
/// cast (slot 0x20, `(&hit, input, &output)`); the collector's `addRayHit` (slot 0).
const SLOT_CAST_COLLECTOR: u32 = 0x24;
const SLOT_CAST: u32 = 0x20;
const SLOT_ADD_HIT: u32 = 0;
/// `hkpSampledHeightFieldShape::castRayInternal` (`00d24b50`, `thiscall`, five words) and the
/// collector it is given on the stack (vtable `010ce310`).
const CAST_RAY_INTERNAL: u32 = 0x00d2_4b50;
const NORMAL_COLLECTOR_VTABLE: u32 = 0x010c_e310;
/// The phantom's profiling labels: `castRay` and the end.
const LABEL_RAY: u32 = 0x010c_9538;
const LABEL_END: u32 = 0x010c_41f8;

/// A ray point in the local space of a collidable's transform (three columns, the translation
/// +0x30): the point less the translation, then `(y * Y + x * X) + Z * z` with the exe's lanes
/// (`X = [c0.x, c1.x, c2.x, c2.y]`, `Y = [c0.y, c1.y, c2.y, c2.w]`, `Z = [c0.z, c1.z, c2.z, c2.w]`).
fn to_local(c: &[Vec4; 4], point: Vec4) -> Vec4 {
    let d: Vec4 = std::array::from_fn(|l| point[l] - c[3][l]);
    let x = [c[0][0], c[1][0], c[2][0], c[2][1]];
    let y = [c[0][1], c[1][1], c[2][1], c[2][3]];
    let z = [c[0][2], c[1][2], c[2][2], c[2][3]];
    std::array::from_fn(|l| (d[1] * y[l] + d[0] * x[l]) + z[l] * d[2])
}

/// A shape's ray cast with a collector (slot 0x24): this family's bodies directly.
fn cast_with_collector(e: &mut Engine, shape: u32, input: u32, body: u32, collector: u32) {
    match crate::slot_target(e, shape, SLOT_CAST_COLLECTOR) {
        0x00d2_6b30 => {
            let this = Ptr::new(shape);
            typed_call!(
                FAMILY,
                0x00d2_6b30,
                tree_cast(e, this, input, body, collector)
            );
        }
        0x00d2_60d0 => {
            let (this, ray, hits) = (Ptr::new(shape), Ptr::new(input), Ptr::new(collector));
            typed_call!(FAMILY, 0x00d2_60d0, field_cast(e, this, ray, body, hits));
        }
        0x00c9_e2a0 => {
            let (this, body, hits) = (Ptr::new(shape), Ptr::new(body), Ptr::new(collector));
            typed_call!(FAMILY, 0x00c9_e2a0, convex_cast(e, this, input, body, hits));
        }
        0x00d5_4720 => {
            let (this, body) = (Ptr::new(shape), Ptr::new(body));
            typed_call!(
                FAMILY,
                0x00d5_4720,
                mopp::shape_cast_ray(e, this, input, body, collector)
            );
        }
        _ => {
            e.vcall(shape, SLOT_CAST_COLLECTOR, &args![input, body, collector]);
        }
    }
}

// Typed from 00cbf710
/// `hkpWorldRayCaster::addBroadPhaseHandle` (Xbox PDB; `thiscall(this, handle, index)`, the answer
/// in `ST0`): for ray `index`, the collidable (`handle` plus its signed byte +5), unless it has no
/// shape or the filter (+8, slot 4) turns it down, gets the ray in its local space (the first ray's
/// start and this ray's end, at +0x20 and +0x30 with the filter word at +0x40) cast against its shape
/// (slot 0x24) into the ray's result (`[+0xC] + [+0x10] * index`). Answers the result's fraction
/// (+4).
pub fn add_broad_phase_handle(e: &mut Engine, this: Ptr, handle: Ptr, index: u32) -> f32 {
    let me = this.addr();
    let handle = handle.addr();
    let offset = e.mem.i8(handle.wrapping_add(5)) as u32;
    let collidable = handle.wrapping_add(offset);
    let shape = e.mem.u32(collidable);
    let result = e
        .mem
        .u32(me.wrapping_add(0x10))
        .wrapping_mul(index)
        .wrapping_add(e.mem.u32(me.wrapping_add(0xc)));
    let fraction = |e: &Engine| f32::from_bits(x87_quiet_bits(e.mem.u32(result.wrapping_add(4))));
    if shape == 0 {
        return fraction(e);
    }
    let inputs = e.mem.u32(me.wrapping_add(4));
    let ray = index.wrapping_mul(0x30).wrapping_add(inputs);
    let filter = e.mem.u32(me.wrapping_add(8));
    let accepted = e.with_stack(4, |e, slot| {
        let answer = e.vcall(filter, 4, &args![slot, ray, collidable]).u32();
        e.mem.u8(answer) != 0
    });
    if !accepted {
        return fraction(e);
    }
    let transform = maths::columns4(e, e.mem.u32(collidable.wrapping_add(8)));
    let inputs = e.mem.u32(me.wrapping_add(4));
    let from = to_local(&transform, maths::load(e, inputs));
    maths::store(e, me.wrapping_add(0x20), from);
    let to = to_local(&transform, maths::load(e, ray.wrapping_add(0x10)));
    maths::store(e, me.wrapping_add(0x30), to);
    let filter_info = e.mem.u32(ray.wrapping_add(0x24));
    e.mem.set_u32(me.wrapping_add(0x40), filter_info);
    cast_with_collector(e, shape, me.wrapping_add(0x20), collidable, result);
    fraction(e)
}

// Typed from 00cf2510
/// `hkpAabbPhantom::castRay` with a collector (`thiscall(this, &input, collector)`): between its
/// profiling records, the world ray (start +0, end +0x10; with the flag byte +0x20 the world's
/// filter plus 0x10, the filter info +0x24) in the local space of every overlapping collidable
/// (+0xD0, +0xD4 of them) that has a shape, cast against it (slot 0x24).
pub fn phantom_cast_ray(e: &mut Engine, this: Ptr, input: Ptr, collector: u32) {
    agents::profile_record(e, LABEL_RAY);
    let (me, ray) = (this.addr(), input.addr());
    let filter_info = e.mem.u32(ray.wrapping_add(0x24));
    let mut filter_pointer = 0;
    if e.mem.u8(ray.wrapping_add(0x20)) != 0 {
        let world = e.mem.u32(me.wrapping_add(8));
        let filter = e.mem.u32(world.wrapping_add(0x7c));
        if filter != 0 {
            filter_pointer = filter.wrapping_add(0x10);
        }
    }
    let data = e.mem.u32(me.wrapping_add(0xd0));
    let size = e.mem.i32(me.wrapping_add(0xd4));
    let from = maths::load(e, ray);
    let to = maths::load(e, ray.wrapping_add(0x10));
    for k in 0..size.max(0) as u32 {
        let collidable = e.mem.u32(data.wrapping_add(4 * k));
        let shape = e.mem.u32(collidable);
        if shape == 0 {
            continue;
        }
        let transform = maths::columns4(e, e.mem.u32(collidable.wrapping_add(8)));
        let (local_from, local_to) = (to_local(&transform, from), to_local(&transform, to));
        e.with_stack(0x28, |e, local| {
            let at = local.addr();
            maths::store(e, at, local_from);
            maths::store(e, at + 0x10, local_to);
            e.mem.set_u32(at + 0x20, filter_info);
            e.mem.set_u32(at + 0x24, filter_pointer);
            cast_with_collector(e, shape, at, collidable, collector);
        });
    }
    agents::profile_record(e, LABEL_END);
}

// Typed from 00d26b30
/// `hkpTriSampledHeightFieldBvTreeShape::castRayWithCollectorImpl` (Xbox PDB; `thiscall(this, input,
/// body, collector)`): the collection's (+0x18) height field (`00d26450`, directly) casts it (slot
/// 0x24).
pub fn tree_cast(e: &mut Engine, this: Ptr, input: u32, body: u32, collector: u32) {
    let collection = Ptr::new(e.mem.u32(this.addr().wrapping_add(0x18)));
    let field = typed_call!(
        FAMILY,
        0x00d2_6450,
        height_field::height_field_of(e, collection)
    );
    cast_with_collector(e, field.addr(), input, body, collector);
}

// Typed from 00d260d0
/// `hkpSampledHeightFieldShape::castRayWithCollectorImpl` (engine map; `thiscall(this, &ray, body,
/// &hits)`): a collector on the stack (vtable `010ce310`, the hits' fraction +4 through the x87, the
/// hits) for `castRayInternal` (`00d24b50`) with the body, no one-sided test and no slope.
pub fn field_cast(e: &mut Engine, this: Ptr, ray: Ptr, body: u32, hits: Ptr) {
    let fraction = x87_quiet_bits(e.mem.u32(hits.addr().wrapping_add(4)));
    e.with_stack(0xc, |e, collector| {
        let at = collector.addr();
        e.mem.set_u32(at, NORMAL_COLLECTOR_VTABLE);
        e.mem.set_u32(at + 4, fraction);
        e.mem.set_u32(at + 8, hits.addr());
        e.call(
            CAST_RAY_INTERNAL,
            &args![this, ray, body, 0u32, 0u32, collector],
        );
    });
}

// Typed from 00c9e2a0
/// `hkpConvexShape::castRayWithCollectorImpl` (Xbox PDB; `thiscall(this, input, &body,
/// &collector)`): an output on the stack (the collector's fraction +4 through the x87, -1 shape keys
/// at +0x14 and +0x20, 0 at +0x40) for the shape's own cast (slot 0x20); on a hit the normal turned
/// by the body's rotation (`[body + 8]`: `(y * c1 + x * c0) + z * c2`) and the hit added (the
/// collector's slot 0; the closest-hit collector's directly).
pub fn convex_cast(e: &mut Engine, this: Ptr, input: u32, body: Ptr, collector: Ptr) {
    e.with_stack(0x60, |e, base| {
        let hit = base.addr() + 0xf;
        let output = base.addr() + 0x10;
        let fraction = x87_quiet_bits(e.mem.u32(collector.addr().wrapping_add(4)));
        e.mem.set_u32(output + 0x10, fraction);
        e.mem.set_u32(output + 0x14, u32::MAX);
        e.mem.set_u32(output + 0x20, u32::MAX);
        e.mem.set_u32(output + 0x40, 0);
        e.vcall(this.addr(), SLOT_CAST, &args![hit, input, output]);
        if e.mem.u8(hit) == 0 {
            return;
        }
        let n = maths::load(e, output);
        let c = maths::columns4(e, e.mem.u32(body.addr().wrapping_add(8)));
        let turned: Vec4 =
            std::array::from_fn(|l| (n[1] * c[1][l] + n[0] * c[0][l]) + n[2] * c[2][l]);
        maths::store(e, output, turned);
        if crate::slot_target(e, collector.addr(), SLOT_ADD_HIT) == 0x00ca_9440 {
            let out = Ptr::new(output);
            typed_call!(
                FAMILY,
                0x00ca_9440,
                closest_add_hit(e, collector, body, out)
            );
        } else {
            e.vcall(collector.addr(), SLOT_ADD_HIT, &args![body, output]);
        }
    });
}

// Typed from 00ca9440
/// `hkpClosestRayHitCollector::addRayHit` (Xbox PDB; `thiscall(this, &body, &hit)`): a hit nearer
/// than the stored one (its fraction +0x10 below the stored +0x20; a NaN is not) replaces it: the
/// normal, the fraction (through the x87, also to the early-out fraction +4), the words +0x14 to
/// +0x1C, the shape keys of the body chain (`00cf0860`, at most eight, at +0x30) and the chain's
/// root (+0x60).
pub fn closest_add_hit(e: &mut Engine, this: Ptr, body: Ptr, hit: Ptr) {
    let (me, new) = (this.addr(), hit.addr());
    let (stored, fraction) = (
        e.mem.f32(me.wrapping_add(0x20)),
        e.mem.f32(new.wrapping_add(0x10)),
    );
    if stored.partial_cmp(&fraction) != Some(core::cmp::Ordering::Greater) {
        return;
    }
    for word in 0..4u32 {
        let value = e.mem.u32(new.wrapping_add(4 * word));
        e.mem.set_u32(me.wrapping_add(0x10 + 4 * word), value);
    }
    let fraction = x87_quiet_bits(e.mem.u32(new.wrapping_add(0x10)));
    e.mem.set_u32(me.wrapping_add(0x20), fraction);
    for offset in [0x14u32, 0x18, 0x1c] {
        let value = e.mem.u32(new.wrapping_add(offset));
        e.mem.set_u32(me.wrapping_add(0x10 + offset), value);
    }
    let keys = Ptr::new(me.wrapping_add(0x30));
    typed_call!(FAMILY, 0x00cf_0860, shape_keys(e, keys, 8, body));
    let mut root = body.addr();
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            break;
        }
        root = parent;
    }
    e.mem.set_u32(me.wrapping_add(0x60), root);
    e.mem.set_u32(me.wrapping_add(4), fraction);
}

// Typed from 00cf0860
/// `hkpRayHitCollector::shapeKeysFromCdBody` (Xbox PDB; cdecl `(keys, max_keys, &body)`): the shape
/// keys (+4) of the body's chain (parents at +0xC; the topmost, which has none, left out) from the
/// one just below the top down to the body, at most `max_keys - 1` of them, then -1. Answers the
/// number of words written. The exe keeps the chain in an array of eight on its stack.
pub fn shape_keys(e: &mut Engine, keys: Ptr, max_keys: i32, body: Ptr) -> i32 {
    let mut chain = [0u32; 8];
    let mut depth = 0usize;
    let mut node = body.addr();
    let mut parent = e.mem.u32(node.wrapping_add(0xc));
    while parent != 0 {
        assert!(
            depth < 8,
            "00cf0860: a chain of more than eight bodies overruns the stack array"
        );
        chain[depth] = node;
        depth += 1;
        node = parent;
        parent = e.mem.u32(node.wrapping_add(0xc));
    }
    let limit = max_keys.wrapping_sub(1);
    let mut index: i32 = 0;
    while depth > 0 && index < limit {
        depth -= 1;
        let key = e.mem.u32(chain[depth].wrapping_add(4));
        e.mem
            .set_u32(keys.addr().wrapping_add((index as u32) << 2), key);
        index += 1;
    }
    e.mem
        .set_u32(keys.addr().wrapping_add((index as u32) << 2), u32::MAX);
    index + 1
}

// Typed from 00d26310
/// `RotateNormalHitCollector::addRayHit` (Xbox PDB, anonymous namespace; `thiscall(this, &body,
/// &hit)`): the hit (eight words) copied into a 32-byte local with its normal rotated by the body's
/// transform (`[body + 8]`, three columns: `(y c1 + x c0) + z c2`), handed to the inner collector
/// (+8, slot 0).
pub fn rotate_normal_add_hit(e: &mut Engine, this: Ptr, body: Ptr, hit: Ptr) {
    let normal = maths::load(e, hit.addr());
    let transform = e.mem.u32(body.addr().wrapping_add(8));
    let c = [0u32, 0x10, 0x20].map(|k| maths::load(e, transform.wrapping_add(k)));
    let inner = e.mem.u32(this.addr().wrapping_add(8));
    e.with_stack(0x20, |e, record| {
        let at = record.addr();
        for k in (0..0x20).step_by(4) {
            let w = e.mem.u32(hit.addr().wrapping_add(k));
            e.mem.set_u32(at.wrapping_add(k), w);
        }
        let turned: Vec4 = std::array::from_fn(|l| {
            (normal[1] * c[1][l] + normal[0] * c[0][l]) + normal[2] * c[2][l]
        });
        maths::store(e, at, turned);
        e.vcall(inner, SLOT_ADD_HIT, &args![body, at]);
    });
}

/// The world ray caster's profiling label (`TtRayCstCached`) and the world cast's
/// (`TtworldCastRayCollector`); the ray caster object's vtable (`010c3bd4`).
const LABEL_CASTER: u32 = 0x010c_9268;
const LABEL_WORLD: u32 = 0x010c_6490;
const RAY_CASTER_VTABLE: u32 = 0x010c_3bd4;

// Typed from 00cbf860
/// `hkpWorldRayCaster::castRay` (Xbox PDB; `thiscall(this, broad phase, &input, filter, buffer,
/// results)`): between its profiling records, the input (+4), the filter's ray interface (+8, the
/// filter + 0x14), the results (+0xc) with no stride (+0x10) and the shape filter (+0x44, the
/// filter + 0x10 when the input's flag +0x20 is set) noted; the broad phase's ray cast (slot 0x5c)
/// with a 32-byte local `(start, 1 ray, &end, 0x10, buffer)` and this caster.
pub fn caster_cast_ray(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    input: Ptr,
    filter: Ptr,
    buffer: u32,
    results: u32,
) {
    agents::profile_record(e, LABEL_CASTER);
    let (me, ray, f) = (this.addr(), input.addr(), filter.addr());
    e.mem.set_u32(me.wrapping_add(4), ray);
    let interface = if f != 0 { f.wrapping_add(0x14) } else { 0 };
    e.mem.set_u32(me.wrapping_add(8), interface);
    e.mem.set_u32(me.wrapping_add(0xc), results);
    e.mem.set_u32(me.wrapping_add(0x10), 0);
    let shapes = if e.mem.u8(ray.wrapping_add(0x20)) != 0 && f != 0 {
        f.wrapping_add(0x10)
    } else {
        0
    };
    e.mem.set_u32(me.wrapping_add(0x44), shapes);
    e.with_stack(0x20, |e, cast| {
        let at = cast.addr();
        let start = maths::load(e, ray);
        maths::store(e, at, start);
        for (k, w) in (4u32..).zip([1, ray.wrapping_add(0x10), 0x10, buffer]) {
            e.mem.set_u32(at.wrapping_add(4 * k), w);
        }
        e.vcall(broad_phase.addr(), 0x5c, &args![at, me, 0u32]);
    });
    agents::profile_record(e, LABEL_END);
}

// Typed from 00c91f70
/// `hkpWorld::castRay` with a collector (Xbox PDB; `thiscall(this, &input, collector)`): between its
/// profiling records, the kd-tree manager's cast (+0x5c, slot 0x18 with the collision filter +0x7c)
/// when it is in use (slot 0x10), else a ray caster object in an 84-byte local ([`caster_cast_ray`]
/// on the broad phase, +0x58).
pub fn world_cast_ray(e: &mut Engine, this: Ptr, input: u32, collector: u32) {
    agents::profile_record(e, LABEL_WORLD);
    let me = this.addr();
    let tree = e.mem.u32(me.wrapping_add(0x5c));
    // The filter is read in each arm, after the manager's slot 0x10 (00c91fd0, 00c91fdf).
    if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
        let tree = e.mem.u32(me.wrapping_add(0x5c));
        let filter = e.mem.u32(me.wrapping_add(0x7c));
        e.vcall(tree, 0x18, &args![input, filter, collector]);
    } else {
        let broad_phase = Ptr::new(e.mem.u32(me.wrapping_add(0x58)));
        let filter = e.mem.u32(me.wrapping_add(0x7c));
        e.with_stack(0x54, |e, caster| {
            let at = caster.addr();
            e.mem.set_u32(at, RAY_CASTER_VTABLE);
            e.mem.set_u32(at.wrapping_add(0x40), 0);
            e.mem.set_u32(at.wrapping_add(0x44), 0);
            let (input, filter) = (Ptr::new(input), Ptr::new(filter));
            typed_call!(
                FAMILY,
                0x00cb_f860,
                caster_cast_ray(e, caster, broad_phase, input, filter, 0, collector)
            );
        });
    }
    agents::profile_record(e, LABEL_END);
}

/// The all-hits collector's constructor and destructor (`004a3a70`, `004a3bc0`).
const ALL_HITS_CONSTRUCT: u32 = 0x004a_3a70;
const ALL_HITS_DESTRUCT: u32 = 0x004a_3bc0;

// Typed from 00ca1c50
/// `bhkRagdollPenetrationUtil::castRay` (`thiscall(this, &result, phantom, &from, &to, &point,
/// &normal)`): an all-hits collector (a 0x31c-byte local) and a ray (a 48-byte local, filter info
/// `(group (+0x14) << 16) | 0x1d`): the phantom's cast from `from` to `to` (the shapes' filter off),
/// then back (on), stopping at the first hit whose collidable is an entity's (type 1 at +0x18, an
/// owner at the signed offset +0x10) on a layer other than 8 and 0x1d: its point `(1 - t) start + t
/// end` and normal. The result byte says whether there was one; answers `result`. (The exe's
/// exception frame and stack cookie only guard the collector's destructor.)
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_cast_ray(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    phantom: u32,
    from: Ptr,
    to: Ptr,
    point: Ptr,
    normal: Ptr,
) -> Ptr {
    e.with_stack(0x31c, |e, collector| {
        let hits = collector.addr();
        e.with_stack(0x30, |e, ray| {
            let r = ray.addr();
            e.mem.set_u8(r.wrapping_add(0x20), 0);
            e.mem.set_u32(r.wrapping_add(0x24), 0);
            e.call(ALL_HITS_CONSTRUCT, &args![hits]);
            e.mem.set_f32(hits.wrapping_add(4), 1.0);
            let group = e.mem.u32(this.addr().wrapping_add(0x14));
            let filter = (group << 16) | 0x1d;
            let mut found = false;
            for pass in 0..2u8 {
                let (start, end) = if pass == 0 { (from, to) } else { (to, from) };
                let (a, b) = (maths::load(e, start.addr()), maths::load(e, end.addr()));
                maths::store(e, r, a);
                maths::store(e, r.wrapping_add(0x10), b);
                e.mem.set_u32(r.wrapping_add(0x24), filter);
                e.mem.set_u8(r.wrapping_add(0x20), pass);
                e.mem.set_u32(hits.wrapping_add(0x14), 0);
                let target = Ptr::new(phantom);
                typed_call!(FAMILY, 0x00cf_2510, phantom_cast_ray(e, target, ray, hits));
                let count = e.mem.i32(hits.wrapping_add(0x14));
                let mut k = 0i32;
                while k < count && !found {
                    let entry = e
                        .mem
                        .u32(hits.wrapping_add(0x10))
                        .wrapping_add(0x60u32.wrapping_mul(k as u32));
                    let t = x87_quiet(e.mem.f32(entry.wrapping_add(0x10)));
                    let n = maths::load(e, entry);
                    let collidable = e.mem.u32(entry.wrapping_add(0x50));
                    if e.mem.u8(collidable.wrapping_add(0x18)) == 1 {
                        let offset = e.mem.i8(collidable.wrapping_add(0x10)) as u32;
                        let owner = collidable.wrapping_add(offset);
                        if owner != 0 {
                            let layer = e.mem.u32(owner.wrapping_add(0x2c)) & 0x7f;
                            if layer != 8 && layer != 0x1d {
                                let at: Vec4 = std::array::from_fn(|l| (1.0 - t) * a[l] + t * b[l]);
                                maths::store(e, point.addr(), at);
                                maths::store(e, normal.addr(), n);
                                found = true;
                            }
                        }
                    }
                    k += 1;
                }
                if found {
                    break;
                }
                if pass == 0 {
                    e.mem.set_f32(hits.wrapping_add(4), 1.0);
                }
            }
            e.mem.set_u8(result.addr(), u8::from(found));
            e.call(ALL_HITS_DESTRUCT, &args![hits]);
            result
        })
    })
}
