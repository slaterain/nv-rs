//! The contact-side classes of the Havok SDK: the response modifier (the surface velocity it puts
//! on a constraint instance, and the disable marker it adds or removes), the listener that rejects
//! chassis collisions, and the manager that reports contact points and time-of-impact events to the
//! world's and the entities' callbacks.
//!
//! `hkpReportContactMgr` (Xbox PDB; vtable `010cc86c`, 0x1C bytes) keeps the world's callback owner
//! at `+0xC`, its two entities at `+0x10` and `+0x14` and a countdown of 16 bits at `+0x18` (the
//! number of contact processings to skip). Its factory (vtable `010cc8bc`) keeps a word at `+8`.
//! The events the functions hand to the callback utilities are locals of the exe's stack frames,
//! modelled as zeroed blocks of the same size (the exe leaves what it does not write
//! uninitialised). An entity's `+0x204` (16 bits) says whether it has callbacks to run.
//!
//! Floats: the vector maths is SSE (`f32` lane by lane, the exe's operand order); the x87 copies of
//! the event fields are single moves (`x87_quiet_bits`), which only quiet a signalling NaN.

use super::{agents, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, sync_direct, typed_call, Engine};

type Vec4 = [f32; 4];

/// The sign mask of the vector negation (`010c44d0`).
const SIGN_MASK: u32 = 0x010c_44d0;
/// The lookup of a modifier of a given type on an instance (`00d277c0`, cdecl: instance, type);
/// answers the modifier or 0.
const FIND_MODIFIER: u32 = 0x00d2_77c0;
/// Adds a modifier block to an instance (`00d27960`, cdecl: instance, owner, block).
const ADD_MODIFIER: u32 = 0x00d2_7960;
/// Removes the modifier of a type from an instance (`00d27690`, cdecl: instance, owner, type).
const REMOVE_MODIFIER: u32 = 0x00d2_7690;

/// The profiling labels of the three response-modifier functions.
const LABEL_SET_SURFACE_VELOCITY: u32 = 0x010c_b7dc;
const LABEL_DISABLE_CONSTRAINT: u32 = 0x010c_b80c;
const LABEL_ENABLE_CONSTRAINT: u32 = 0x010c_b81c;
/// The end label every record pair closes with, and the TLS slot of the stream.
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_SLOT: u32 = 0x0126_835c;

/// The modifier types: the surface velocity (block of 0x30 bytes) and the disable marker
/// (block of 0x20 bytes).
const TYPE_SURFACE_VELOCITY: u32 = 0x1a;
const TYPE_DISABLE: u32 = 0x1b;

/// The vtable the second base (`+8`) is left with (a table of the pure-virtual stub), and the
/// `hkBaseObject` vtable the object ends as.
const SECOND_BASE_VTABLE: u32 = 0x010c_925c;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn zip(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// `SHUFPS dst, src, imm`: lanes 0 and 1 from `dst`, lanes 2 and 3 from `src`.
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// A 12-byte profiling record (`label`, time stamp) while the thread's stream has room.
fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.mem.u32(PROFILE_SLOT);
    let stream = sync_direct::tls_get_value(e, slot);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        let stamp = time_stamp_low();
        e.mem.set_u32(cursor.wrapping_add(4), stamp);
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0xc));
    }
}

/// The low 16 bits of a word, what a 16-bit store keeps.
fn low_half(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

/// The low word of the time stamp counter (`RDTSC`); the host's clock stands in, as in the
/// translation.
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// A modifier block of `size` bytes with the type in its first 16 bits and the size at `+0x10`
/// (16 bits), from the memory router's allocator (slot 4); 0 when the allocator answers 0.
fn allocate_modifier(e: &mut Engine, kind: u32, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    if block != 0 {
        e.mem.set_u16(block, low_half(kind));
        e.mem.set_u16(block.wrapping_add(0x10), low_half(size));
    }
    block
}

// Typed from 00e360f0
/// `hkpRejectChassisListener::~hkpRejectChassisListener` (Xbox PDB): sets the vtable at `+8` to
/// the pure-virtual one and the one at `+0` to `hkBaseObject`'s.
pub fn reject_chassis_listener_destruct(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr().wrapping_add(8), SECOND_BASE_VTABLE);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00cdfcd0
/// `hkpResponseModifier::setSurfaceVelocity` (engine map), cdecl with four words: `source`
/// answers the constraint instance through its slot `0x40` (nothing happens when it answers 0),
/// `entity` is compared with the instance's first entity (`+0x14`), `owner` is told through its
/// slot `0x18` that it is about to be written, and `velocity` is a 16-byte vector. The vector is
/// negated (sign mask `010c44d0`) when the instance's first entity is `entity`. The surface
/// velocity modifier (type `0x1a`) of the instance gets the vector at `+0x20`; without one a
/// 0x30-byte block is allocated, given the vector and added to the instance.
///
/// The code stores the vector into the new block without testing it; an allocator answering 0
/// faults at address `0x20` there, which is a panic here.
pub fn response_modifier_set_surface_velocity(
    e: &mut Engine,
    source: Ptr,
    entity: u32,
    owner: Ptr,
    velocity: Ptr,
) {
    let instance = e.vcall(source.addr(), 0x40, &args![]).u32();
    if instance == 0 {
        return;
    }
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_SET_SURFACE_VELOCITY);
    let mut vector = [0u32, 4, 8, 12].map(|lane| e.mem.u32(velocity.addr().wrapping_add(lane)));
    if e.mem.u32(instance.wrapping_add(0x14)) == entity {
        let mask = [0u32, 4, 8, 12].map(|lane| e.mem.u32(SIGN_MASK.wrapping_add(lane)));
        for lane in 0..4 {
            vector[lane] ^= mask[lane];
        }
    }
    let modifier = e
        .call(FIND_MODIFIER, &args![instance, TYPE_SURFACE_VELOCITY])
        .u32();
    if modifier != 0 {
        for lane in 0..4u32 {
            e.mem.set_u32(
                modifier.wrapping_add(0x20 + 4 * lane),
                vector[lane as usize],
            );
        }
    } else {
        let block = allocate_modifier(e, TYPE_SURFACE_VELOCITY, 0x30);
        if block == 0 {
            panic!("00cdfcd0: the new modifier block is null; the vector store at +0x20 faults");
        }
        for lane in 0..4u32 {
            e.mem
                .set_u32(block.wrapping_add(0x20 + 4 * lane), vector[lane as usize]);
        }
        e.call(ADD_MODIFIER, &args![instance, owner, block]);
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00cdff60
/// `hkpResponseModifier::disableConstraint` (engine map), cdecl with two words: `owner` is told
/// through its slot `0x18` that it is about to be written; an instance without a modifier of
/// type `0x1b` gets a 0x20-byte one added (an allocator answering 0 adds the null block).
pub fn response_modifier_disable_constraint(e: &mut Engine, instance: Ptr, owner: Ptr) {
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_DISABLE_CONSTRAINT);
    let found = e.call(FIND_MODIFIER, &args![instance, TYPE_DISABLE]).u32();
    if found == 0 {
        let block = allocate_modifier(e, TYPE_DISABLE, 0x20);
        e.call(ADD_MODIFIER, &args![instance, owner, block]);
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00ce0020
/// `hkpResponseModifier::enableConstraint` (engine map), cdecl with two words: `owner` is told
/// through its slot `0x18` that it is about to be written, the type `0x1b` modifier is removed
/// from the instance, and the solver results of the instance (`[[instance + 0x30] + 0x1c]`,
/// when not null) are cleared: the instance's constraint data (`+0xC`) fills in an 8-byte
/// record through its slot `0x24` (a byte flag of 1, the record) whose second word is the number
/// of results, and each result (two floats) is set to zero.
///
/// The flag word is pushed whole although only its low byte is set (the compiler shares the
/// stack slot with the record's second word); the callee takes the flag as a byte and writes
/// the record, so the three other bytes do not matter and are zero here.
pub fn response_modifier_enable_constraint(e: &mut Engine, instance: Ptr, owner: Ptr) {
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_ENABLE_CONSTRAINT);
    e.call(REMOVE_MODIFIER, &args![instance, owner, TYPE_DISABLE]);
    let internal = e.mem.u32(instance.addr().wrapping_add(0x30));
    let results = e.mem.u32(internal.wrapping_add(0x1c));
    if results != 0 {
        let data = e.mem.u32(instance.addr().wrapping_add(0xc));
        let count = e.with_stack(8, |e, record| {
            e.mem.set_u8(record.addr().wrapping_add(4), 1);
            let flag = e.mem.u32(record.addr().wrapping_add(4));
            e.vcall(data, 0x24, &args![flag, record]);
            e.mem.i32(record.addr().wrapping_add(4))
        });
        for index in 0..count.max(0) as u32 {
            e.mem.set_f32(results.wrapping_add(index * 8), 0.0);
            e.mem.set_f32(results.wrapping_add(index * 8 + 4), 0.0);
        }
    }
    profile_record(e, PROFILE_END);
}

/// The velocity of the point at offset `r` of a body: `w x r + linear`, the products in the order
/// the code multiplies them.
fn point_velocity(r: Vec4, w: Vec4, linear: Vec4) -> Vec4 {
    let first = zip(shufps(w, w, 0xc9), shufps(r, r, 0xd2), |a, b| a * b);
    let second = zip(shufps(w, w, 0xd2), shufps(r, r, 0xc9), |a, b| a * b);
    zip(zip(first, second, |a, b| a - b), linear, |a, b| a + b)
}

/// The event constructor (`00cfcba0`, `this` = the event, ten stack words, the last a float).
const EVENT_CONSTRUCT: u32 = 0x00cf_cba0;
/// `hkpWorldCallbackUtil` functions (cdecl `(world, event)`): `fireContactPointAdded`,
/// `fireContactPointRemoved`, `fireContactPointCallback`, `fireContactProcess`.
const WORLD_FIRE_ADDED: u32 = 0x00d0_1850;
const WORLD_FIRE_REMOVED: u32 = 0x00d0_1900;
const WORLD_FIRE_CALLBACK: u32 = 0x00d0_0ca0;
const WORLD_FIRE_PROCESS: u32 = 0x00d0_19b0;
/// `hkpEntityCallbackUtil` functions (cdecl `(entity, event)`): `fireContactPointAddedInternal`,
/// `fireContactPointRemovedInternal`, `fireContactPointCallbackInternal`,
/// `fireContactProcessInternal`.
const ENTITY_FIRE_ADDED: u32 = 0x00d0_0110;
const ENTITY_FIRE_REMOVED: u32 = 0x00d0_01c0;
const ENTITY_FIRE_CALLBACK: u32 = 0x00cf_ff00;
const ENTITY_FIRE_PROCESS: u32 = 0x00d0_0270;

/// The manager's vtable, and its factory's.
const REPORT_CONTACT_MGR_VTABLE: u32 = 0x010c_c86c;
const REPORT_CONTACT_MGR_FACTORY_VTABLE: u32 = 0x010c_c8bc;

/// Whether the entity has callbacks (`+0x204`, 16 bits, non-zero).
fn has_callbacks(e: &Engine, entity: u32) -> bool {
    e.mem.u16(entity.wrapping_add(0x204)) != 0
}

/// The smaller of the two 16-bit values at `+0xAA` of the objects, compared unsigned.
fn smaller_word(e: &Engine, first: u32, second: u32) -> u16 {
    e.mem
        .u16(first.wrapping_add(0xaa))
        .min(e.mem.u16(second.wrapping_add(0xaa)))
}

// Typed from 00cfc5a0
/// The `hkpReportContactMgr` constructor (the vtable is confirmed through its RTTI; the map
/// has no name): reference count 1 (`+6`, 16 bits), `+8` = 1, the vtable, the callback owner
/// (`+0xC`), the two entities (`+0x10` = `entity_a`, `+0x14` = `entity_b`) and the countdown
/// (`+0x18`, 16 bits) set to the smaller of the entities' words at `+0xAA`. Answers `this`.
pub fn report_contact_mgr_construct(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    entity_a: Ptr,
    entity_b: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(8), 1);
    e.mem.set_u32(me, REPORT_CONTACT_MGR_VTABLE);
    let countdown = smaller_word(e, entity_b.addr(), entity_a.addr());
    e.mem.set_u32(me.wrapping_add(0x10), entity_a.addr());
    e.mem.set_u32(me.wrapping_add(0x14), entity_b.addr());
    e.mem.set_u16(me.wrapping_add(0x18), countdown);
    e.mem.set_u32(me.wrapping_add(0xc), owner);
    this
}

// Typed from 00cfc5f0
/// `hkpReportContactMgr::addContactPointImpl` (Xbox PDB), `RET 0x18` (six words: `p1` to `p3`
/// and `p5` are handed on to the event constructor, `p4` too and its `+4` is an argument of the
/// slot-`0x14` call below, `point` is the contact point). The relative velocity of the two
/// entities' points (positions at `+0x140`, linear velocity `+0x1B0`, angular velocity
/// `+0x1C0`), dotted with the vector at `point + 0x10`, goes to the event constructor
/// (`00cfcba0`) as its float. The event is then fired at the world (`+0xC`) and at each entity
/// that has callbacks. When the event's status (`+0x20`) is 1 the manager's slot `0x14` is
/// called with `(0, [p4 + 4])` and 0xFFFF is the answer; otherwise the countdown (`+0x18`) takes
/// the event's 16-bit word at `+0x32` and the answer is 0.
#[allow(clippy::too_many_arguments)]
pub fn report_contact_mgr_add_contact_point_impl(
    e: &mut Engine,
    this: Ptr,
    p1: u32,
    p2: u32,
    p3: u32,
    p4: Ptr,
    p5: u32,
    point: Ptr,
) -> u32 {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let second = e.mem.u32(me.wrapping_add(0x14));
    let p = load(e, point.addr());
    let r_first = zip(p, load(e, first.wrapping_add(0x140)), |a, b| a - b);
    let r_second = zip(p, load(e, second.wrapping_add(0x140)), |a, b| a - b);
    let v_second = point_velocity(
        r_second,
        load(e, second.wrapping_add(0x1c0)),
        load(e, second.wrapping_add(0x1b0)),
    );
    let v_first = point_velocity(
        r_first,
        load(e, first.wrapping_add(0x1c0)),
        load(e, first.wrapping_add(0x1b0)),
    );
    let normal = load(e, point.addr().wrapping_add(0x10));
    let relative = zip(v_second, v_first, |a, b| a - b);
    let along = sum3(zip(relative, normal, |a, b| a * b));
    e.with_stack(0x40, |e, event| {
        e.call(
            EVENT_CONSTRUCT,
            &args![
                event,
                0u32,
                this,
                p3,
                p4,
                p1,
                p2,
                point,
                p5,
                0u32,
                x87_quiet_bits(along.to_bits())
            ],
        );
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.call(WORLD_FIRE_ADDED, &args![world, event]);
        if has_callbacks(e, first) {
            e.call(ENTITY_FIRE_ADDED, &args![first, event]);
        }
        if has_callbacks(e, second) {
            e.call(ENTITY_FIRE_ADDED, &args![second, event]);
        }
        if e.mem.u32(event.addr().wrapping_add(0x20)) == 1 {
            let key = e.mem.u32(p4.addr().wrapping_add(4));
            e.vcall(me, 0x14, &args![0u32, key]);
            return 0xffff;
        }
        let countdown = e.mem.u16(event.addr().wrapping_add(0x32));
        e.mem.set_u16(me.wrapping_add(0x18), countdown);
        0
    })
}

// Typed from 00cfc760
/// `hkpReportContactMgr::addToiImpl` (Xbox PDB), `RET 0x24` (nine words): clears the output
/// (`out`: bytes `+0xC`, `+0xD`, `+0xE` = 0, `+0xF` = 1), builds the event on the stack (`p1`
/// `+0x00`, `p2` `+0x04`, 0 `+0x08`, `p6` `+0x10`, `p7` `+0x14`, `out` `+0x18`, the float at
/// `fraction` `+0x1C`, 0 `+0x20`, `this` `+0x24`, `p3` `+0x28`, `p4` `+0x2C`, the float `p5`
/// `+0x30`; floats go through the x87 stack) and fires it at the world (`+0xC`) and at each
/// entity (`+0x10`, `+0x14`) that has callbacks. When the status (`+0x20`) is 1 the manager's
/// slot `0x20` is called with `([p4 + 4], out)`; otherwise the event's float goes back to
/// `fraction`. Answers the status.
#[allow(clippy::too_many_arguments)]
pub fn report_contact_mgr_add_toi_impl(
    e: &mut Engine,
    this: Ptr,
    p1: u32,
    p2: u32,
    p3: u32,
    p4: Ptr,
    p5: f32,
    p6: u32,
    p7: u32,
    fraction: Ptr,
    out: Ptr,
) -> u32 {
    let me = this.addr();
    e.mem.set_u8(out.addr().wrapping_add(0xc), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xe), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xd), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xf), 1);
    let first = e.mem.u32(me.wrapping_add(0x10));
    let fraction_bits = x87_quiet_bits(e.mem.u32(fraction.addr()));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x34, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, p1);
        e.mem.set_u32(at.wrapping_add(0x10), p6);
        e.mem.set_u32(at.wrapping_add(4), p2);
        e.mem.set_u32(at.wrapping_add(0x14), p7);
        e.mem.set_u32(at.wrapping_add(0x1c), fraction_bits);
        e.mem.set_u32(at.wrapping_add(0x28), p3);
        e.mem.set_f32(at.wrapping_add(0x30), x87_quiet(p5));
        e.mem.set_u32(at.wrapping_add(0x2c), p4.addr());
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.mem.set_u32(at.wrapping_add(8), 0);
        e.mem.set_u32(at.wrapping_add(0x18), out.addr());
        e.mem.set_u32(at.wrapping_add(0x24), me);
        e.mem.set_u32(at.wrapping_add(0x20), 0);
        e.call(WORLD_FIRE_ADDED, &args![world, event]);
        if has_callbacks(e, first) {
            e.call(ENTITY_FIRE_ADDED, &args![first, event]);
        }
        if has_callbacks(e, second) {
            e.call(ENTITY_FIRE_ADDED, &args![second, event]);
        }
        let status = e.mem.u32(at.wrapping_add(0x20));
        if status == 1 {
            let key = e.mem.u32(p4.addr().wrapping_add(4));
            e.vcall(me, 0x20, &args![key, out]);
            return e.mem.u32(at.wrapping_add(0x20));
        }
        let updated = x87_quiet_bits(e.mem.u32(at.wrapping_add(0x1c)));
        e.mem.set_u32(fraction.addr(), updated);
        status
    })
}

// Typed from 00cfc860
/// `hkpReportContactMgr::removeToiImpl` (Xbox PDB), `RET 8`: builds the removal event on the
/// stack (16 bits `+0x00` = 0xFFFF, `p2` `+0x04`, the entities `+0x08`/`+0x0C`, the manager
/// `+0x14`, `p1` `+0x18`) and fires it at the world of the first entity (`entity + 8`) and at
/// each entity that has callbacks.
pub fn report_contact_mgr_remove_toi_impl(e: &mut Engine, this: Ptr, p1: u32, p2: u32) {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let world = e.mem.u32(first.wrapping_add(8));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x20, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, 0xffff);
        e.mem.set_u32(at.wrapping_add(4), p2);
        e.mem.set_u32(at.wrapping_add(0x14), me);
        e.mem.set_u32(at.wrapping_add(8), first);
        e.mem.set_u32(at.wrapping_add(0xc), second);
        e.mem.set_u32(at.wrapping_add(0x18), p1);
        e.call(WORLD_FIRE_REMOVED, &args![world, event]);
        if has_callbacks(e, first) {
            e.call(ENTITY_FIRE_REMOVED, &args![first, event]);
        }
        if has_callbacks(e, second) {
            e.call(ENTITY_FIRE_REMOVED, &args![second, event]);
        }
    });
}

// Typed from 00cfc8e0
/// `hkpReportContactMgr::removeContactPointImpl` (Xbox PDB), `RET 8`: builds the removal event
/// on the stack (`id`, 16 bits, `+0x00`; 0 `+0x04`; the entities `+0x08`/`+0x0C`; the manager
/// `+0x14`; `p2` `+0x18`) and fires it at the world (`+0xC`) and at each entity that has
/// callbacks.
pub fn report_contact_mgr_remove_contact_point_impl(e: &mut Engine, this: Ptr, id: u16, p2: u32) {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x20, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, id);
        e.mem.set_u32(at.wrapping_add(0x14), me);
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.mem.set_u32(at.wrapping_add(4), 0);
        e.mem.set_u32(at.wrapping_add(8), first);
        e.mem.set_u32(at.wrapping_add(0xc), second);
        e.mem.set_u32(at.wrapping_add(0x18), p2);
        e.call(WORLD_FIRE_REMOVED, &args![world, event]);
        if has_callbacks(e, first) {
            e.call(ENTITY_FIRE_REMOVED, &args![first, event]);
        }
        if has_callbacks(e, second) {
            e.call(ENTITY_FIRE_REMOVED, &args![second, event]);
        }
    });
}

// Typed from 00cfc960
/// `hkpReportContactMgr::confirmToi` (Xbox PDB), `RET 0xC`: `this` and the third word are not
/// read. `toi` is a record whose `+0xC` and `+0x10` are the two entities (the first is also
/// the world's owner: its `+8` is the world). The event built on the stack has: 2 `+0x00`,
/// `toi[+0xC]` `+0x04`, `toi[+0x10]` `+0x08`, `toi[+0x14]` `+0x0C`, 0 `+0x10`, `toi + 0x50`
/// `+0x14`, `toi + 0x18` `+0x18`, three zero bytes from `+0x1C`, `toi + 4` `+0x20`, the
/// address of the second argument word `+0x24`, `toi + 0x2C` `+0x28`, 0 `+0x2C`, 0 `+0x30`.
/// It is fired at the world of the first entity (`00d00ca0`), then at the first entity with its
/// first word set to 0 and at the second with it set to 1, each only when it has callbacks.
pub fn report_contact_mgr_confirm_toi(
    e: &mut Engine,
    _this: Ptr,
    toi: Ptr,
    p2: u32,
    unused_2: u32,
) {
    let record = toi.addr();
    let first = e.mem.u32(record.wrapping_add(0xc));
    let second = e.mem.u32(record.wrapping_add(0x10));
    let third = e.mem.u32(record.wrapping_add(0x14));
    // The second and third argument words sit next to each other on the stack.
    e.with_stack(8, |e, words| {
        e.mem.set_u32(words.addr(), p2);
        e.mem.set_u32(words.addr().wrapping_add(4), unused_2);
        e.with_stack(0x34, |e, event| {
            let at = event.addr();
            e.mem.set_u32(at.wrapping_add(8), second);
            e.mem
                .set_u32(at.wrapping_add(0x14), record.wrapping_add(0x50));
            e.mem
                .set_u32(at.wrapping_add(0x18), record.wrapping_add(0x18));
            e.mem.set_u32(at.wrapping_add(0xc), third);
            e.mem.set_u32(at.wrapping_add(0x20), record.wrapping_add(4));
            e.mem.set_u32(at.wrapping_add(0x24), words.addr());
            e.mem.set_u32(at.wrapping_add(4), first);
            e.mem.set_u32(at.wrapping_add(0x10), 0);
            e.mem.set_u8(at.wrapping_add(0x1c), 0);
            e.mem.set_u8(at.wrapping_add(0x1d), 0);
            e.mem.set_u8(at.wrapping_add(0x1e), 0);
            e.mem.set_u32(at, 2);
            e.mem
                .set_u32(at.wrapping_add(0x28), record.wrapping_add(0x2c));
            e.mem.set_u32(at.wrapping_add(0x2c), 0);
            e.mem.set_u32(at.wrapping_add(0x30), 0);
            let world = e.mem.u32(first.wrapping_add(8));
            e.call(WORLD_FIRE_CALLBACK, &args![world, event]);
            e.mem.set_u32(at, 0);
            if has_callbacks(e, first) {
                e.call(ENTITY_FIRE_CALLBACK, &args![first, event]);
            }
            e.mem.set_u32(at, 1);
            if has_callbacks(e, second) {
                e.call(ENTITY_FIRE_CALLBACK, &args![second, event]);
            }
        });
    });
}

// Typed from 00cfca20
/// The constructor of the manager's factory (the map has no name): reference count 1 (`+6`,
/// 16 bits), the factory vtable, `owner` at `+8`. Answers `this`.
pub fn report_contact_mgr_factory_construct(e: &mut Engine, this: Ptr, owner: u32) -> Ptr {
    e.mem.set_u16(this.addr().wrapping_add(6), 1);
    e.mem
        .set_u32(this.addr(), REPORT_CONTACT_MGR_FACTORY_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(8), owner);
    this
}

// Typed from 00cfca40
/// `hkpReportContactMgr::Factory::createContactMgr` (Xbox PDB), `RET 0xC`: the two entities are
/// each the first argument plus the signed byte at its `+0x10`; the manager is a 0x1C-byte
/// block from the memory router's allocator (slot 4) whose size field (`+4`, 16 bits) is set
/// to 0x1C and which the constructor (`00cfc5a0`) builds with the factory's `+8`. The third
/// argument word is not read. Answers the manager.
pub fn report_contact_mgr_factory_create_contact_mgr(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    _unused_2: u32,
) -> Ptr {
    let offset_first = i32::from(e.mem.i8(first.addr().wrapping_add(0x10))) as u32;
    let entity_a = first.addr().wrapping_add(offset_first);
    let offset_second = i32::from(e.mem.i8(second.addr().wrapping_add(0x10))) as u32;
    let entity_b = second.addr().wrapping_add(offset_second);
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x1c);
    let owner = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        FAMILY,
        0x00cf_c5a0,
        report_contact_mgr_construct(
            e,
            Ptr::new(block),
            owner,
            Ptr::new(entity_a),
            Ptr::new(entity_b)
        )
    )
}

/// How many words the zeroing loop of `processContactImpl` clears below the contact words:
/// `span / 0x30 - 1` with the signed division the compiler does through the magic multiplier
/// `0x2AAAAAAB` (high word of the 64-bit product, shifted right by 3, plus its sign bit).
fn contact_slots(span: i32) -> i32 {
    let high = ((i64::from(span) * 0x2aaa_aaab) >> 32) as i32;
    let shifted = high >> 3;
    shifted
        .wrapping_add(((shifted as u32) >> 31) as i32)
        .wrapping_sub(1)
}

// Typed from 00cfca90
/// `hkpReportContactMgr::processContactImpl` (Xbox PDB), `RET 0x10` (the third word is not
/// read): the countdown (`+0x18`, 16 bits) is decremented; when it was not 0 nothing else
/// happens. Otherwise it is set to the smaller of the entities' words at `+0xAA` (the entities
/// are `first` and `second` plus the signed bytes at their `+0x10`), and the event on the stack
/// (`first` `+0x00`, `second` `+0x04`, `list` `+0x0C`, the manager at `+0x410`; the words from
/// `+0x10` to `+0x14 + 4 * (n - 1)` cleared, `n = contact_slots(list[0] - list - 0x10)`) is
/// fired at the world (`+0xC`) and at each entity that has callbacks.
///
/// The event is the exe's 0x414-byte frame; more than 256 words would overwrite its return
/// address, so that case panics.
pub fn report_contact_mgr_process_contact_impl(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    _unused_2: u32,
    list: Ptr,
) {
    let me = this.addr();
    let counter = e.mem.u16(me.wrapping_add(0x18));
    e.mem
        .set_u16(me.wrapping_add(0x18), counter.wrapping_sub(1));
    if counter != 0 {
        return;
    }
    let offset_first = i32::from(e.mem.i8(first.addr().wrapping_add(0x10))) as u32;
    let entity_a = first.addr().wrapping_add(offset_first);
    let offset_second = i32::from(e.mem.i8(second.addr().wrapping_add(0x10))) as u32;
    let entity_b = second.addr().wrapping_add(offset_second);
    let countdown = smaller_word(e, entity_a, entity_b);
    e.mem.set_u16(me.wrapping_add(0x18), countdown);
    let end = e.mem.u32(list.addr());
    let span = end.wrapping_sub(list.addr()).wrapping_sub(0x10) as i32;
    let slots = contact_slots(span);
    e.with_stack(0x414, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, first.addr());
        e.mem.set_u32(at.wrapping_add(4), second.addr());
        e.mem.set_u32(at.wrapping_add(0xc), list.addr());
        e.mem.set_u32(at.wrapping_add(0x410), me);
        if slots >= 0 {
            let mut slot = slots;
            loop {
                slot -= 1;
                let offset = 0x14u32.wrapping_add(4u32.wrapping_mul(slot as u32));
                assert!(
                    offset < 0x414,
                    "00cfca90: the contact words overrun the stack frame"
                );
                e.mem.set_u32(at.wrapping_add(offset), 0);
                if slot < 0 {
                    break;
                }
            }
        }
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.call(WORLD_FIRE_PROCESS, &args![world, event]);
        if has_callbacks(e, entity_a) {
            e.call(ENTITY_FIRE_PROCESS, &args![entity_a, event]);
        }
        if has_callbacks(e, entity_b) {
            e.call(ENTITY_FIRE_PROCESS, &args![entity_b, event]);
        }
    });
}
