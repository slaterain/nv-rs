//! More of `hkpWorld`: the solver info the dynamics step writes, a motion's filter bits, the
//! read-only unlock, the kd-tree reset, the simulation's two locked calls, the island body and
//! action collectors, the queued object call, the island span call, the null filter's pair
//! answers and the ray casters' deleting destructors.
//!
//! **Threads.** The step, the world-data update and the casts run on main and on the Havok
//! threads: [`Threads::Both`](engine_core::typed::Threads::Both), as the family. **Floats.** The
//! solver info is the exe's x87 arithmetic on `float`s: each step in `f64` (the way the
//! translation writes it), each `float` store rounded by `crate::native::to_float`.

use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// The `double` 0.5 the solver info multiplies with.
const HALF: u32 = 0x0101_1588;

// `hkpWorld`'s fields read here (the translation's layout).
const SIMULATION: u32 = 0x08;
const ACTIVE_ISLANDS: u32 = 0x28;
const ACTIVE_ISLANDS_SIZE: u32 = 0x2c;
const INACTIVE_ISLANDS: u32 = 0x34;
const INACTIVE_ISLANDS_SIZE: u32 = 0x38;
const KD_TREE_MANAGER: u32 = 0x5c;
const CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;

/// `00d064a0(system, body)` and `00d06590(system, action)`.
const PHYSICS_SYSTEM_ADD_RIGID_BODY: u32 = 0x00d0_64a0;
const PHYSICS_SYSTEM_ADD_ACTION: u32 = 0x00d0_6590;
/// `00c91180` / `00c91190`: the world's lock and unlock.
const LOCK_WORLD: u32 = 0x00c9_1180;
const UNLOCK_WORLD: u32 = 0x00c9_1190;
/// `00c91160`: the pending operation queue's enqueue.
const QUEUE_ENQUEUE_PREPARED: u32 = 0x00c9_1160;
/// `00c92a80`: the simulation's time-span call.
const SPAN_CALL: u32 = 0x00c9_2a80;
/// The memory router (`00c85750`) and the ray casters' destructor and free.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const RAY_CASTER_BASE_DESTRUCT: u32 = 0x00cf_a860;
const FREE_OBJECT: u32 = 0x0040_1030;
/// The base vtable the simple world ray caster's destructor stores.
const RAY_CASTER_BASE_VTABLE: u32 = 0x010c_3bb8;

/// The entry `index` of an `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

/// A `SHUFPS` splat: the word `bits` into the four lanes at `to`.
fn splat(e: &mut Engine, bits: u32, to: u32) {
    for lane in 0..4 {
        e.mem.set_u32(to + 4 * lane, bits);
    }
}

/// Adds every entity of the island's array (data at +0x48, size at +0x4c) to the physics system.
fn add_island_bodies(e: &mut Engine, island: u32, system: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(island + 0x4c) {
        let data = e.mem.u32(island + 0x48);
        let body = array_entry(e, data, index);
        e.call(PHYSICS_SYSTEM_ADD_RIGID_BODY, &args![system, body]);
        index += 1;
    }
}

/// Adds every action of the island's array (data at +0x38, size at +0x3c) to the physics system.
fn add_island_actions(e: &mut Engine, island: u32, system: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(island + 0x3c) {
        let data = e.mem.u32(island + 0x38);
        let action = array_entry(e, data, index);
        e.call(PHYSICS_SYSTEM_ADD_ACTION, &args![system, action]);
        index += 1;
    }
}

// Typed from 00c90e60
/// Unnamed. Stores `a` at +4, half of it at +0xC and `b` at +8, then the ratios `b / a` (+0x50),
/// `b / (a * 0.5)` (+0x58), `a / b` (+0x54) and `(a * 0.5) / b` (+0x5C), each as a `float`; the
/// 16-byte vectors at +0x30 and +0x40 hold `a / b` and `b / a` in all four lanes. The `float`s
/// are quieted as the exe's `FLD`/`FSTP` pairs quiet them.
pub fn solver_info(e: &mut Engine, this: Ptr, a: f32, b: f32) {
    let base = this.addr();
    let a = x87_quiet(a);
    e.mem.set_f32(base + 4, a);
    let half = e.global::<f64>(HALF);
    let half_a = to_float(half * f64::from(a));
    e.mem.set_f32(base + 0xc, half_a);
    let b = x87_quiet(b);
    e.mem.set_f32(base + 8, b);
    e.mem
        .set_f32(base + 0x50, to_float(f64::from(b) / f64::from(a)));
    e.mem
        .set_f32(base + 0x58, to_float(f64::from(b) / f64::from(half_a)));
    e.mem
        .set_f32(base + 0x54, to_float(f64::from(a) / f64::from(b)));
    let a_over_b = e.mem.u32(base + 0x54);
    splat(e, a_over_b, base + 0x30);
    let b_over_a = e.mem.u32(base + 0x50);
    splat(e, b_over_a, base + 0x40);
    e.mem
        .set_f32(base + 0x5c, to_float(f64::from(half_a) / f64::from(b)));
}

// Typed from 00c90ed0
/// Unnamed. Called on the motion embedded in an entity (+0xE0) with the world's three bytes at
/// +0x305..+0x307. Compares `c & 3` with the low two bits of the byte at +9 (and `c` with the
/// whole byte): the first two arguments are complemented when the comparison says "below", then
/// shifted into the top two bits of the words at +0xA and +0xC.
pub fn motion_filter_bits(e: &mut Engine, this: Ptr, a: u32, b: u32, c: i32) {
    let base = this.addr();
    let reference = u32::from(e.mem.u8(base + 9));
    let first = if ((c as u32 & 3) as u8) < (reference & 3) as u8 {
        !a
    } else {
        a
    };
    let second = if c < reference as i32 { !b } else { b };
    let word_a = e.mem.u16(base + 0xa);
    let high_a = u16::try_from((first << 14) & 0xffff).unwrap_or(0);
    e.mem.set_u16(base + 0xa, (word_a & 0x3fff) | high_a);
    let word_b = e.mem.u16(base + 0xc);
    let high_b = u16::try_from((second << 14) & 0xffff).unwrap_or(0);
    e.mem.set_u16(base + 0xc, (word_b & 0x3fff) | high_b);
}

// Typed from 00c911b0
/// `hkpWorld::unlockReadOnly` (Xbox PDB): does nothing in this build.
pub fn unlock_read_only(_e: &mut Engine, _this: Ptr) {}

// Typed from 00c91250
/// Unnamed. When the world has a kd-tree manager (+0x5C), calls its vtable slot +0x14 with 0.
pub fn kd_tree_clear(e: &mut Engine, this: Ptr) {
    let tree = e.mem.u32(this.addr() + KD_TREE_MANAGER);
    if tree != 0 {
        e.vcall(tree, 0x14, &args![0u32]);
    }
}

// Typed from 00c91ba0
/// Unnamed. Locks the world, calls the simulation's vtable slot +0x14, unlocks and returns the
/// result.
pub fn simulation_slot_14(e: &mut Engine, this: Ptr) -> u32 {
    e.call(LOCK_WORLD, &args![this]);
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    let result = e.vcall(simulation, 0x14, &args![]).u32();
    e.call(UNLOCK_WORLD, &args![this]);
    result
}

// Typed from 00c91bd0
/// Unnamed. As `00c91ba0` with the simulation's vtable slot +0x18.
pub fn simulation_slot_18(e: &mut Engine, this: Ptr) -> u32 {
    e.call(LOCK_WORLD, &args![this]);
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    let result = e.vcall(simulation, 0x18, &args![]).u32();
    e.call(UNLOCK_WORLD, &args![this]);
    result
}

// Typed from 00c92760
/// Unnamed (cdecl `(out, world, system)`, returns `out`). Adds the rigid bodies of every active
/// island (+0x28) of the world to the physics system; `*out` is 1 when there are active islands.
pub fn active_island_bodies(e: &mut Engine, out: Ptr, world: Ptr, system: Ptr) -> Ptr {
    let base = world.addr();
    let mut cursor = e.mem.u32(base + ACTIVE_ISLANDS);
    loop {
        let data = e.mem.u32(base + ACTIVE_ISLANDS);
        let size = e.mem.i32(base + ACTIVE_ISLANDS_SIZE);
        if cursor == data.wrapping_add((size as u32).wrapping_mul(4)) {
            break;
        }
        let island = e.mem.u32(cursor);
        add_island_bodies(e, island, system.addr());
        cursor = cursor.wrapping_add(4);
    }
    let any = e.mem.i32(base + ACTIVE_ISLANDS_SIZE) > 0;
    e.mem.set_u8(out.addr(), any as u8);
    out
}

// Typed from 00c928c0
/// Unnamed (cdecl `(world, system)`). Adds the actions of every active island (+0x28) and then of
/// every inactive island (+0x34) to the physics system.
pub fn all_island_actions(e: &mut Engine, world: Ptr, system: Ptr) {
    let base = world.addr();
    let mut cursor = e.mem.u32(base + ACTIVE_ISLANDS);
    loop {
        let data = e.mem.u32(base + ACTIVE_ISLANDS);
        let size = e.mem.i32(base + ACTIVE_ISLANDS_SIZE);
        if cursor == data.wrapping_add((size as u32).wrapping_mul(4)) {
            break;
        }
        let island = e.mem.u32(cursor);
        add_island_actions(e, island, system.addr());
        cursor = cursor.wrapping_add(4);
    }
    let mut cursor = e.mem.u32(base + INACTIVE_ISLANDS);
    loop {
        let data = e.mem.u32(base + INACTIVE_ISLANDS);
        let size = e.mem.i32(base + INACTIVE_ISLANDS_SIZE);
        if cursor == data.wrapping_add((size as u32).wrapping_mul(4)) {
            break;
        }
        let island = e.mem.u32(cursor);
        add_island_actions(e, island, system.addr());
        cursor = cursor.wrapping_add(4);
    }
}

// Typed from 00c92a30
/// Unnamed (two stack words, `RET 8`): while critical operations are locked the request is
/// queued (operation 0x24: object at +4, argument at +8); otherwise the object's virtual
/// function at vtable offset 0xC runs with `argument`. Returns `object`.
pub fn object_call_or_queue(e: &mut Engine, this: Ptr, object: u32, argument: u32) -> u32 {
    if e.mem.i32(this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT) != 0 {
        e.with_stack(0x20, |e, operation| {
            e.mem.set_u8(operation.addr(), 0x24);
            e.mem.set_u32(operation.addr() + 4, object);
            e.mem.set_u32(operation.addr() + 8, argument);
            e.call(QUEUE_ENQUEUE_PREPARED, &args![this, operation]);
        });
        return object;
    }
    e.vcall(object, 0xc, &args![argument]);
    object
}

// Typed from 00c92b00
/// Unnamed. Fastcall, no stack word. Calls `00c92a80` with the words at +0x48 and +0x4C of every
/// active island (+0x28, size +0x2C), then of every inactive one (+0x34, size +0x38); the sizes
/// are read again after each call.
pub fn island_span_calls(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(base + ACTIVE_ISLANDS_SIZE) {
        let data = e.mem.u32(base + ACTIVE_ISLANDS);
        let island = array_entry(e, data, index);
        let (first, second) = (e.mem.u32(island + 0x48), e.mem.u32(island + 0x4c));
        e.call(SPAN_CALL, &args![this, first, second]);
        index = index.wrapping_add(1);
    }
    index = 0;
    while index < e.mem.i32(base + INACTIVE_ISLANDS_SIZE) {
        let data = e.mem.u32(base + INACTIVE_ISLANDS);
        let island = array_entry(e, data, index);
        let (first, second) = (e.mem.u32(island + 0x48), e.mem.u32(island + 0x4c));
        e.call(SPAN_CALL, &args![this, first, second]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00c982a0
/// Unnamed (five stack words after `out`, `RET 0x18`; `ECX` is not read): stores the byte 1 at
/// `out` and answers `out`.
#[allow(clippy::too_many_arguments)]
pub fn accepts_pair_18(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00c982b0
/// Unnamed (seven stack words after `out`, `RET 0x20`; `ECX` is not read): stores the byte 1 at
/// `out` and answers `out`.
#[allow(clippy::too_many_arguments)]
pub fn accepts_pair_20(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00c982c0
/// Unnamed (four stack words after `out`, `RET 0x14`; `ECX` is not read): stores the byte 1 at
/// `out` and answers `out`.
pub fn accepts_pair_14(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

/// Frees an object of the size in its 16-bit word at +4 through the memory router when bit 0 of
/// the deleting destructor's flags is set.
fn free_if_flagged(e: &mut Engine, object: Ptr, flags: u32) {
    if flags & 1 != 0 {
        let size = u32::from(e.mem.u16(object.addr() + 4));
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![object.addr(), size]);
    }
}

// Typed from 00c982e0
/// Unnamed (the destructor body `00cfa860` plus the deleting tail). One stack word (`RET 4`):
/// `flags`. Runs `00cfa860` on the object; when bit 0 of `flags` is set it is freed through the
/// router (size: the 16-bit word at +4). Returns `this`.
pub fn ray_caster_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(RAY_CASTER_BASE_DESTRUCT, &args![this]);
    free_if_flagged(e, this, flags);
    this
}

// Typed from 00c98350
/// `hkpSimpleWorldRayCaster::_scalar_deleting_destructor_` (Xbox PDB). One stack word (`RET 4`):
/// `flags`. Stores the vtable `010c3bb8`; when bit 0 of `flags` is set it frees the object with
/// `00401030` (cdecl). Returns `this`.
pub fn simple_world_ray_caster_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), RAY_CASTER_BASE_VTABLE);
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}
