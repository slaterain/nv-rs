//! The Havok debug viewers that draw the bodies' centres of mass and inertia tensors: their
//! listener sub-objects, the world walks that join and leave every world of their context, the
//! watched-body array, the per-frame callbacks and the process registrations.
//!
//! A viewer (`this`) has its world-viewer base at the start, the physics context at `+0x24`, an
//! entity-listener sub-object at `+0x28`, a post-simulation listener sub-object at `+0x2C` and
//! the array of watched bodies (data, size, capacity words) at `+0x30`. The callbacks run on the
//! listener sub-objects: the body array's data at `+4` and size at `+8`, the display handler at
//! `this - 0x14`.
//!
//! Floats: the vectors are SSE (`f32` lane by lane in the exe's operand order); the x87 steps
//! run at the running thread's precision (`at_precision!`); the copies only quiet a signalling
//! NaN.

use super::{agents, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, sync_direct, typed_call, Engine};

type Vec4 = [f32; 4];

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

fn zip(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// The profiling stream's TLS slot and the end label.
const PROFILE_SLOT: u32 = 0x0126_835c;
const PROFILE_END: u32 = 0x010c_41f8;

/// A 12-byte profiling record (`label`, time stamp) while the thread's stream has room.
fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.mem.u32(PROFILE_SLOT);
    let stream = sync_direct::tls_get_value(e, slot);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0xc));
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

/// `hkpMotion::getMass` (`00c86430`, thiscall on the motion, the mass in `ST0`).
const GET_MASS: u32 = 0x00c8_6430;
/// The array growth (`00c90940`, cdecl: allocator, array, element size).
const GROW_ARRAY: u32 = 0x00c9_0940;
/// The world's listener lists (thiscall on the world, one word, `RET 4`): the entity listener
/// and the post-simulation listener are added (`00c93820`, `00c93920`) or removed (`00c917a0`,
/// `00c918e0`).
const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;
const ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
const REMOVE_ENTITY_LISTENER: u32 = 0x00c9_17a0;
const REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;
/// The world viewer base's constructor (`00ddccb0`, thiscall, one word) and destructor
/// (`00ddcc60`, thiscall).
const VIEWER_BASE_CONSTRUCT: u32 = 0x00dd_ccb0;
const VIEWER_BASE_DESTRUCT: u32 = 0x00dd_cc60;
/// `hkProcessFactory::registerProcess` (`00dd9380`, thiscall on the factory: name, creator;
/// `RET 8`).
const REGISTER_PROCESS: u32 = 0x00dd_9380;

/// Calls slot `slot` of the listener at `listener` with each entity of the array at
/// `island + 0x48` (the count is `+0x4C`); the array and the count are read again at every step.
fn for_each_entity(e: &mut Engine, listener: u32, island: u32, slot: u32) {
    let mut index = 0;
    while index < e.mem.i32(island.wrapping_add(0x4c)) {
        let entity = e.mem.u32(
            e.mem
                .u32(island.wrapping_add(0x48))
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        e.vcall(listener, slot, &args![entity]);
        index += 1;
    }
}

/// Calls slot `slot` of the entity listener (`this + 0x28`) for every entity of the world's
/// active islands (array `+0x28`, count `+0x2C`), its inactive islands (array `+0x34`, count
/// `+0x38`) and, when there is one, its fixed island (`+0x20`).
fn for_each_world_entity(e: &mut Engine, this: u32, world: u32, slot: u32) {
    let listener = this.wrapping_add(0x28);
    for (array, count) in [(0x28, 0x2c), (0x34, 0x38)] {
        let mut index = 0;
        while index < e.mem.i32(world.wrapping_add(count)) {
            let island = e.mem.u32(
                e.mem
                    .u32(world.wrapping_add(array))
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            for_each_entity(e, listener, island, slot);
            index += 1;
        }
    }
    let fixed = e.mem.u32(world.wrapping_add(0x20));
    if fixed != 0 {
        for_each_entity(e, listener, fixed, slot);
    }
}

/// A listener sub-object address of the viewer: `this + offset`, or 0 for a null viewer.
fn sub_object(this: u32, offset: u32) -> u32 {
    if this == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

/// The memory router's allocator (slot 4 allocates, slot 0x10 frees).
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}

/// Resizes the array at `array` (data, size, capacity word) of `element_size`-byte elements to
/// `count` entries: the capacity (low 30 bits of `+8`) is raised through `00c908c0` to the
/// larger of twice itself and `count` when it is below `count`; entries from `count` up to the
/// old size are destroyed through slot 0 of their vtable with the flag 0, those from the old
/// size up to `count` are constructed (`construct`, skipped for a null address), and the size
/// becomes `count`.
fn set_count(e: &mut Engine, array: u32, count: i32, element_size: u32, construct: u32) {
    let allocator = allocator(e);
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            super::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                element_size as i32
            )
        );
    }
    let size = e.mem.i32(array.wrapping_add(4));
    let mut element = (count as u32)
        .wrapping_mul(element_size)
        .wrapping_add(e.mem.u32(array));
    let mut remaining = size.wrapping_sub(count);
    if remaining > 0 {
        loop {
            e.vcall(element, 0, &args![0u32]);
            element = element.wrapping_add(element_size);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    let size = e.mem.i32(array.wrapping_add(4));
    let mut remaining = count.wrapping_sub(size);
    let mut element = (size as u32)
        .wrapping_mul(element_size)
        .wrapping_add(e.mem.u32(array));
    if remaining > 0 {
        loop {
            if element != 0 {
                e.call(construct, &args![element]);
            }
            element = element.wrapping_add(element_size);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_i32(array.wrapping_add(4), count);
}

// Typed from 00d69b20
/// The centre-of-mass viewer's world removal (thiscall with the world, `RET 4`): the world
/// drops the viewer's entity listener (`this + 0x28`, `00c917a0`) and post-simulation listener
/// (`this + 0x2C`, `00c918e0`) (both 0 for a null `this`), then slot 8 of the entity listener
/// is called with each entity of the world's islands.
pub fn world_removal(e: &mut Engine, this: Ptr, world: Ptr) {
    let me = this.addr();
    e.call(REMOVE_ENTITY_LISTENER, &args![world, sub_object(me, 0x28)]);
    e.call(
        REMOVE_POST_SIMULATION_LISTENER,
        &args![world, sub_object(me, 0x2c)],
    );
    for_each_world_entity(e, me, world.addr(), 8);
}

// Typed from 00d69c10
/// The centre-of-mass viewer's world addition (thiscall with the world, `RET 4`): the world
/// takes the viewer's entity listener (`this + 0x28`, `00c93820`) and post-simulation listener
/// (`this + 0x2C`, `00c93920`) (both 0 for a null `this`), then slot 4 of the entity listener is
/// called with each entity of the world's islands.
pub fn world_addition(e: &mut Engine, this: Ptr, world: Ptr) {
    let me = this.addr();
    e.call(ADD_ENTITY_LISTENER, &args![world, sub_object(me, 0x28)]);
    e.call(
        ADD_POST_SIMULATION_LISTENER,
        &args![world, sub_object(me, 0x2c)],
    );
    for_each_world_entity(e, me, world.addr(), 4);
}

/// The profiling labels of the centre-of-mass callback: the callback, the mass and lines, the
/// drawing.
const LABEL_VIEWER: u32 = 0x010d_2224;
const LABEL_MASS_AND_LINES: u32 = 0x010d_2210;
const LABEL_DISPLAY_LINES: u32 = 0x010d_2200;
/// The scale of the axis lines (`011b6194`, a float).
const AXIS_SCALE: u32 = 0x011b_6194;
/// The process id the viewer registration answers (`01269020`).
const PROCESS_ID: u32 = 0x0126_9020;
/// The process factory (`01269cd0`), the creator (`00d6a140`) and the name `Center of Mass`.
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const CREATOR: u32 = 0x00d6_a140;
const PROCESS_NAME: u32 = 0x010d_21f0;
/// The shared zero float.
const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00d69d00
/// `hkpRigidBodyCentreOfMassViewer::postSimulationCallback` (Xbox PDB), `RET 4` with one unread
/// stack word, fastcall on the post-simulation listener sub-object (`this`: the body array's
/// data at `+4`, its size at `+8`; the display handler is the object at `this - 0x14`). For each
/// body whose mass (`hkpMotion::getMass` of the motion at `+0xE0`; skipped only when equal to
/// zero, so a NaN is drawn) is not zero, three axis lines are drawn from the centre of mass
/// (`+0x140`) to the centre of mass plus the scaled (`011b6194`) rotation columns (`+0xF0`,
/// `+0x100`, `+0x110`), through slot `0x24` of the display handler with `(centre, end point,
/// colour, the body's transform at +0x10, process id)`: red for the first column, green for the
/// second, blue for the third (ARGB `ffff0000`, `ff008000`, `ff0000ff`).
pub fn post_simulation_callback(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let me = this.addr();
    profile_record(e, LABEL_VIEWER);
    // The frame: the centre at +0, then the end points of the third, first and second axes.
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let zero = f64::from(e.global::<f32>(ZERO_F32));
        let mut index = 0;
        while index < e.mem.i32(me.wrapping_add(8)) {
            let slot = e
                .mem
                .u32(me.wrapping_add(4))
                .wrapping_add((index as u32).wrapping_mul(4));
            let body = e.mem.u32(slot);
            let mass = e.call(GET_MASS, &args![body.wrapping_add(0xe0)]).f64();
            if mass != zero {
                profile_record(e, LABEL_MASS_AND_LINES);
                let body = e.mem.u32(
                    e.mem
                        .u32(me.wrapping_add(4))
                        .wrapping_add((index as u32).wrapping_mul(4)),
                );
                let centre = load(e, body.wrapping_add(0x140));
                store(e, frame, centre);
                let scale: f32 = e.global(AXIS_SCALE);
                let broadcast = [scale; 4];
                let first = zip(broadcast, load(e, body.wrapping_add(0xf0)), |s, c| s * c);
                let first = zip(first, centre, |a, b| a + b);
                store(e, frame.wrapping_add(0x20), first);
                let second = zip(broadcast, load(e, body.wrapping_add(0x100)), |s, c| s * c);
                let second = zip(second, centre, |a, b| a + b);
                store(e, frame.wrapping_add(0x30), second);
                let third = zip(broadcast, load(e, body.wrapping_add(0x110)), |s, c| s * c);
                let third = zip(third, centre, |a, b| a + b);
                store(e, frame.wrapping_add(0x10), third);
                profile_record(e, PROFILE_END);
                profile_record(e, LABEL_DISPLAY_LINES);
                let body = e.mem.u32(
                    e.mem
                        .u32(me.wrapping_add(4))
                        .wrapping_add((index as u32).wrapping_mul(4)),
                );
                let transform = body.wrapping_add(0x10);
                for (end_point, colour) in [
                    (frame.wrapping_add(0x20), 0xffff_0000u32),
                    (frame.wrapping_add(0x30), 0xff00_8000),
                    (frame.wrapping_add(0x10), 0xff00_00ff),
                ] {
                    let process: u32 = e.global(PROCESS_ID);
                    let handler = e.mem.u32(me.wrapping_sub(0x14));
                    e.vcall(
                        handler,
                        0x24,
                        &args![frame, end_point, colour, transform, process],
                    );
                }
                profile_record(e, PROFILE_END);
            }
            index += 1;
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d69f60
/// Adds the viewer to every world of its context (fastcall; `this` is the viewer plus 8, the
/// context is at `this + 0x1C` and may be null): `00d69c10` on the viewer (`this - 8`) with each
/// world of the context's array (data `+0x6C`, count `+0x70`, both read again at every step).
pub fn add_to_every_world(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut context = e.mem.u32(me.wrapping_add(0x1c));
    if context == 0 {
        return;
    }
    let mut index = 0;
    while index < e.mem.i32(context.wrapping_add(0x70)) {
        let world = e.mem.u32(
            e.mem
                .u32(context.wrapping_add(0x6c))
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        typed_call!(
            FAMILY,
            0x00d6_9c10,
            world_addition(e, Ptr::new(me.wrapping_sub(8)), Ptr::new(world))
        );
        context = e.mem.u32(me.wrapping_add(0x1c));
        index += 1;
    }
}

// Typed from 00d69fa0
/// The thunk of `fn_00d69b20` for the sub-object at the viewer plus `0x20` (thiscall with the
/// world, `RET 4`): `this - 0x20`.
pub fn removal_thunk(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(
        FAMILY,
        0x00d6_9b20,
        world_removal(e, Ptr::new(this.addr().wrapping_sub(0x20)), world)
    );
}

// Typed from 00d69fb0
/// The thunk of `fn_00d69c10` for the sub-object at the viewer plus `0x20` (thiscall with the
/// world, `RET 4`): `this - 0x20`.
pub fn addition_thunk(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(
        FAMILY,
        0x00d6_9c10,
        world_addition(e, Ptr::new(this.addr().wrapping_sub(0x20)), world)
    );
}

// Typed from 00d69fc0
/// Removes the first entry equal to `value` from the pointer array whose data is at
/// `this + 8` and size at `this + 0xC` (thiscall, `RET 4`): the size shrinks and the last entry
/// moves into the freed place (unless the entry was the last one). The size is read once for
/// the search.
pub fn array_remove_first(e: &mut Engine, this: Ptr, value: u32) {
    let me = this.addr();
    let size = e.mem.i32(me.wrapping_add(0xc));
    if size <= 0 {
        return;
    }
    let data = e.mem.u32(me.wrapping_add(8));
    let mut index: i32 = 0;
    loop {
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == value {
            break;
        }
        index += 1;
        if index >= size {
            return;
        }
    }
    if index < 0 {
        return;
    }
    let last = e.mem.i32(me.wrapping_add(0xc)).wrapping_sub(1);
    e.mem.set_i32(me.wrapping_add(0xc), last);
    if last != index {
        let data = e.mem.u32(me.wrapping_add(8));
        let moved = e.mem.u32(data.wrapping_add((last as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
}

// Typed from 00d6a000
/// Appends `value` to the pointer array whose data is at `this + 8`, size at `this + 0xC` and
/// capacity (low 30 bits of `+0x10`) after it (thiscall, `RET 4`): a full array grows through
/// `00c90940` with the memory router's allocator first.
pub fn array_append(e: &mut Engine, this: Ptr, value: u32) {
    let array = this.addr().wrapping_add(8);
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    if e.mem.u32(array.wrapping_add(4)) == e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.call(GROW_ARRAY, &args![allocator, array, 4u32]);
    }
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(
        array.wrapping_add(4),
        e.mem.u32(array.wrapping_add(4)).wrapping_add(1),
    );
}

/// The vtables the centre-of-mass viewer's constructor and destructor store.
const VTABLE_BASE_SELF: u32 = 0x010d_22a8;
const VTABLE_BASE_VIEWER: u32 = 0x010d_2288;
const VTABLE_WORLD_LISTENER: u32 = 0x010d_2278;
const VTABLE_ENTITY_LISTENER: u32 = 0x010d_225c;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_224c;
const VTABLE_ENTITY_LISTENER_BASE: u32 = 0x0102_f13c;
const VTABLE_POST_SIMULATION_LISTENER_BASE: u32 = 0x010c_cf7c;

// Typed from 00d6a040
/// The centre-of-mass viewer's constructor (thiscall with the context, `RET 4`; answers
/// `this`): the world viewer base is constructed with the context, the listener vtables are
/// stored (the entity and post-simulation listener ones first as the base's, then as the
/// viewer's), and the body array (`+0x30`) starts empty with the capacity word `0x80000000`.
pub fn viewer_construct(e: &mut Engine, this: Ptr, context: u32) -> Ptr {
    let me = this.addr();
    e.call(VIEWER_BASE_CONSTRUCT, &args![this, context]);
    e.mem
        .set_u32(me.wrapping_add(0x28), VTABLE_ENTITY_LISTENER_BASE);
    e.mem
        .set_u32(me.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER_BASE);
    e.mem.set_u32(me, VTABLE_BASE_SELF);
    e.mem.set_u32(me.wrapping_add(8), VTABLE_BASE_VIEWER);
    e.mem.set_u32(me.wrapping_add(0x20), VTABLE_WORLD_LISTENER);
    e.mem.set_u32(me.wrapping_add(0x28), VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(me.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(me.wrapping_add(0x30), 0);
    e.mem.set_u32(me.wrapping_add(0x34), 0);
    e.mem.set_u32(me.wrapping_add(0x38), 0x8000_0000);
    this
}

// Typed from 00d6a0a0
/// The centre-of-mass viewer's destructor (fastcall): the vtables are stored, the viewer leaves
/// every world of its context (`+0x24`, read before the stores; `fn_00d69b20` for each world of
/// the array at `+0x6C`, count `+0x70`), the body array is emptied and its storage freed
/// (allocator slot `0x10`, data and `capacity * 4` bytes, unless the capacity word is
/// negative), the base-class listener vtables are stored and the world viewer base's
/// destructor (`00ddcc60`) finishes.
pub fn viewer_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let context = e.mem.u32(me.wrapping_add(0x24));
    e.mem.set_u32(me, VTABLE_BASE_SELF);
    e.mem.set_u32(me.wrapping_add(8), VTABLE_BASE_VIEWER);
    e.mem.set_u32(me.wrapping_add(0x20), VTABLE_WORLD_LISTENER);
    e.mem.set_u32(me.wrapping_add(0x28), VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(me.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER);
    if context != 0 {
        let mut current = context;
        let mut index = 0;
        while index < e.mem.i32(current.wrapping_add(0x70)) {
            current = e.mem.u32(me.wrapping_add(0x24));
            let world = e.mem.u32(
                e.mem
                    .u32(current.wrapping_add(0x6c))
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            typed_call!(FAMILY, 0x00d6_9b20, world_removal(e, this, Ptr::new(world)));
            current = e.mem.u32(me.wrapping_add(0x24));
            index += 1;
        }
    }
    let allocator = allocator(e);
    let capacity = e.mem.i32(me.wrapping_add(0x38));
    e.mem.set_u32(me.wrapping_add(0x34), 0);
    if capacity >= 0 {
        let bytes = ((capacity as u32) & 0x3fff_ffff).wrapping_mul(4);
        let data = e.mem.u32(me.wrapping_add(0x30));
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me.wrapping_add(0x30), 0);
    e.mem.set_u32(me.wrapping_add(0x38), 0x8000_0000);
    e.mem
        .set_u32(me.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER_BASE);
    e.mem
        .set_u32(me.wrapping_add(0x28), VTABLE_ENTITY_LISTENER_BASE);
    e.call(VIEWER_BASE_DESTRUCT, &args![this]);
}

// Typed from 00d6a180
/// `hkpRigidBodyCentreOfMassViewer::registerViewer` (Xbox PDB): registers the process
/// `Center of Mass` (creator `00d6a140`) with the process factory (`01269cd0`) and keeps the
/// id in `01269020`.
pub fn centre_of_mass_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(REGISTER_PROCESS, &args![factory, PROCESS_NAME, CREATOR])
        .u32();
    e.set_global(PROCESS_ID, id);
}

// Typed from 00d6a140
/// A process creation function, the kind `hkProcessFactory::registerProcess` is given: it takes
/// one stack word, the process contexts. Allocates 0x3c bytes through the memory router's
/// allocator (slot 4), stores the size as a 16-bit word at +4, runs the constructor `00d6a040`
/// on the block with the contexts, and answers that object + 8 when it is not null, else null.
pub fn centre_of_mass_creator(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x3c]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x3c);
    let object = typed_call!(
        FAMILY,
        0x00d6_a040,
        viewer_construct(e, Ptr::new(block), process_contexts)
    )
    .addr();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// ---- The inertia viewer ----

/// The CRT square root (`00ec6040`), the array reservation (`00c908c0`), the display box
/// constructor and set-up (`00de1fc0`, `00de2010`) and `hkVector4::setRotatedDir` (`00c7f700`).
const X87_SQRT: u32 = 0x00ec_6040;
const DISPLAY_BOX_CONSTRUCT: u32 = 0x00de_1fc0;
const DISPLAY_BOX_SET: u32 = 0x00de_2010;
/// The process factory, the id and the creator of the inertia viewer, and its name
/// `Inertia Tensors`.
const INERTIA_PROCESS_ID: u32 = 0x0126_8ffc;
const INERTIA_CREATOR: u32 = 0x00d6_7880;
const INERTIA_PROCESS_NAME: u32 = 0x010d_1d10;
/// The doubles the box sizes are made of: `6.0` and `12.0` (`01034208`, `01035710`), and the
/// extent factors `1.01` (a float widened, `010d0f68`) and `0.5` (`01011588`).
const SIX: u32 = 0x0103_4208;
const TWELVE: u32 = 0x0103_5710;
const EXTENT_GROWTH: u32 = 0x010d_0f68;
const HALF: u32 = 0x0101_1588;
/// The inertia callback's profiling labels.
const LABEL_VIEWER_INERTIA: u32 = 0x010d_1da4;
const LABEL_GET_PROPS: u32 = 0x010d_1d98;
const LABEL_SEND_PROPS: u32 = 0x010d_1d8c;
/// Size of a display box element of the viewer's array.
const BOX_SIZE: u32 = 0x70;

/// The square root of `x` through the CRT helper, or `0` when `x` is below zero (a NaN takes
/// the root); the result passes the x87 store and load, so a signalling NaN comes out quiet.
fn clamped_root(e: &mut Engine, x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else {
        let root = e.call(X87_SQRT, &args![f64::from(x)]).f64();
        let stored = at_precision!(R::narrow(root).store());
        x87_quiet(f32::from_bits(stored))
    }
}

// Typed from 00d67340
/// `hkpRigidBodyInertiaViewer::postSimulationCallback` (Xbox PDB), fastcall on the
/// post-simulation listener sub-object (`this`: the body array's data at `+4`, its size at
/// `+8`, the display box array at `+0x10` / `+0x14` / `+0x18`; the display handler pointer is
/// the word at `this - 0x14`) with one unread stack word (`RET 4`).
///
/// The box array is first resized to the number of bodies. Every body with a mass that is not
/// zero (a NaN counts) asks its motion (`+0xE0`, slot `0x14`) for the inertia matrix (three
/// 16-byte columns), takes the diagonal `i0`, `i1`, `i2` and the mass `m`, and computes
/// `v = ((i0 - i1) + i2) / m * 6`, `b = (i0 / m) * 12 - v` and `c = (i2 / m) * 12 - v`, each
/// rounded to a float. The three square roots (CRT `00ec6040`; `0` for a negative value) of
/// `v`, `b` and `c` are scaled by `1.01 * 0.5` into the half extents `(root c, root v, root b,
/// 0)`. The box is placed with the body's rotation columns (`+0xF0`, `+0x100`, `+0x110`) and
/// the translation `+0x120` plus the body's `+0x170` vector rotated by them
/// (`hkVector4::setRotatedDir`), then set up (`00de2010`) as the next box. After the loop the
/// array is cut to the number of boxes made, a temporary array of pointers to them is built
/// back to front and handed to slot `0x38` of the display handler with `(array, 0xffff00ff, 0,
/// process id)`, and the temporary storage is freed through slot `0x10` of the allocator when
/// it was allocated.
///
/// The code keeps its working values in its stack frame; the frame here is a block of 0xE0
/// bytes with the same offsets.
pub fn inertia_post_simulation_callback(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let me = this.addr();
    profile_record(e, LABEL_VIEWER_INERTIA);
    profile_record(e, LABEL_GET_PROPS);
    e.with_stack(0xe0, |e, frame| {
        let frame = frame.addr();
        let boxes = me.wrapping_add(0x10);
        let bodies = e.mem.i32(me.wrapping_add(8));
        set_count(e, boxes, bodies, BOX_SIZE, DISPLAY_BOX_CONSTRUCT);
        let mut drawn: i32 = 0;
        let mut box_offset: u32 = 0;
        let mut index: i32 = 0;
        while index < e.mem.i32(me.wrapping_add(8)) {
            let body = e.mem.u32(
                e.mem
                    .u32(me.wrapping_add(4))
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let mass = f32::from_bits(x87_quiet_bits(
                e.call(GET_MASS, &args![body.wrapping_add(0xe0)])
                    .f32()
                    .to_bits(),
            ));
            if mass != 0.0 {
                let body = e.mem.u32(
                    e.mem
                        .u32(me.wrapping_add(4))
                        .wrapping_add((index as u32).wrapping_mul(4)),
                );
                let motion = body.wrapping_add(0xe0);
                e.vcall(motion, 0x14, &args![frame.wrapping_add(0x50)]);
                let first = f64::from(e.mem.f32(frame.wrapping_add(0x50)));
                let second = f64::from(e.mem.f32(frame.wrapping_add(0x64)));
                let third = f64::from(e.mem.f32(frame.wrapping_add(0x78)));
                let mass = f64::from(mass);
                let six = e.mem.f64(SIX);
                let twelve = e.mem.f64(TWELVE);
                let rise = at_precision!(((R::narrow(first) - R::narrow(second)
                    + R::narrow(third))
                    / R::narrow(mass)
                    * R::narrow(six))
                .store());
                let rise = f32::from_bits(rise);
                let root_rise = clamped_root(e, rise);
                let rise = f64::from(rise);
                let wide = at_precision!((R::narrow(first) / R::narrow(mass) * R::narrow(twelve)
                    - R::narrow(rise))
                .store());
                let wide = f32::from_bits(wide);
                let root_wide = clamped_root(e, wide);
                let deep = at_precision!((R::narrow(third) / R::narrow(mass) * R::narrow(twelve)
                    - R::narrow(rise))
                .store());
                let deep = f32::from_bits(deep);
                let root_deep = clamped_root(e, deep);
                let growth = e.mem.f64(EXTENT_GROWTH);
                let half = e.mem.f64(HALF);
                let scaled_deep = at_precision!((R::narrow(f64::from(root_deep))
                    * R::narrow(growth)
                    * R::narrow(half))
                .store());
                let scaled_rise = at_precision!((R::narrow(f64::from(root_rise))
                    * R::narrow(growth)
                    * R::narrow(half))
                .store());
                let scaled_wide = at_precision!((R::narrow(half)
                    * (R::narrow(growth) * R::narrow(f64::from(root_wide))))
                .store());
                let zero: f32 = e.global(ZERO_F32);
                store(
                    e,
                    frame.wrapping_add(0x40),
                    [
                        f32::from_bits(scaled_deep),
                        f32::from_bits(scaled_rise),
                        f32::from_bits(scaled_wide),
                        zero,
                    ],
                );
                // The transform copy: the three rotation columns and the translation.
                let columns = [
                    load(e, body.wrapping_add(0xf0)),
                    load(e, body.wrapping_add(0x100)),
                    load(e, body.wrapping_add(0x110)),
                    load(e, body.wrapping_add(0x120)),
                ];
                for (slot, column) in [(0x90, 0), (0xa0, 1), (0xb0, 2), (0xc0, 3)] {
                    store(e, frame.wrapping_add(slot), columns[column]);
                }
                let offset_vector = load(e, body.wrapping_add(0x170));
                store(e, frame.wrapping_add(0x80), offset_vector);
                typed_call!(
                    FAMILY,
                    0x00c7_f700,
                    super::maths::set_rotated_dir(
                        e,
                        Ptr::new(frame.wrapping_add(0x30)),
                        Ptr::new(frame.wrapping_add(0x90)),
                        Ptr::new(frame.wrapping_add(0x80))
                    )
                );
                let translation = load(e, frame.wrapping_add(0xc0));
                let rotated = load(e, frame.wrapping_add(0x30));
                let moved = zip(translation, rotated, |a, b| a + b);
                drawn += 1;
                let box_address = e.mem.u32(boxes).wrapping_add(box_offset);
                store(e, frame.wrapping_add(0x30), moved);
                store(e, frame.wrapping_add(0xc0), moved);
                box_offset = box_offset.wrapping_add(BOX_SIZE);
                e.call(
                    DISPLAY_BOX_SET,
                    &args![
                        box_address,
                        frame.wrapping_add(0x40),
                        frame.wrapping_add(0x90)
                    ],
                );
            }
            index += 1;
        }
        profile_record(e, PROFILE_END);
        profile_record(e, LABEL_SEND_PROPS);
        set_count(e, boxes, drawn, BOX_SIZE, DISPLAY_BOX_CONSTRUCT);
        // The temporary array of pointers to the boxes: data, size, capacity word.
        let count = e.mem.i32(me.wrapping_add(0x14));
        e.mem.set_u32(frame.wrapping_add(0x18), 0);
        e.mem.set_u32(frame.wrapping_add(0x1c), 0);
        e.mem.set_u32(frame.wrapping_add(0x20), 0x8000_0000);
        let allocator_block = allocator(e);
        let capacity = (e.mem.u32(frame.wrapping_add(0x20)) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                super::world::reserve(
                    e,
                    Ptr::new(allocator_block),
                    Ptr::new(frame.wrapping_add(0x18)),
                    wanted,
                    4
                )
            );
        }
        let mut slot = e.mem.i32(me.wrapping_add(0x14)).wrapping_sub(1);
        e.mem.set_i32(frame.wrapping_add(0x1c), count);
        if slot >= 0 {
            let mut bytes = (slot as u32).wrapping_mul(BOX_SIZE);
            loop {
                let target = e.mem.u32(boxes).wrapping_add(bytes);
                let data = e.mem.u32(frame.wrapping_add(0x18));
                e.mem
                    .set_u32(data.wrapping_add((slot as u32).wrapping_mul(4)), target);
                slot = slot.wrapping_sub(1);
                bytes = bytes.wrapping_sub(BOX_SIZE);
                if slot < 0 {
                    break;
                }
            }
        }
        let process: u32 = e.global(INERTIA_PROCESS_ID);
        let handler = e.mem.u32(me.wrapping_sub(0x14));
        e.vcall(
            handler,
            0x38,
            &args![frame.wrapping_add(0x18), 0xffff_00ffu32, 0u32, process],
        );
        profile_record(e, PROFILE_END);
        profile_record(e, PROFILE_END);
        let allocator = allocator(e);
        let capacity = e.mem.u32(frame.wrapping_add(0x20));
        e.mem.set_u32(frame.wrapping_add(0x1c), 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            let data = e.mem.u32(frame.wrapping_add(0x18));
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00d678c0
/// `hkpRigidBodyInertiaViewer::registerViewer` (Xbox PDB): registers the process
/// `Inertia Tensors` (creator `00d67880`) with the process factory (`01269cd0`) and keeps the
/// id in `01268ffc`.
pub fn inertia_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, INERTIA_PROCESS_NAME, INERTIA_CREATOR],
        )
        .u32();
    e.set_global(INERTIA_PROCESS_ID, id);
}

// Typed from 00d67880
/// A process creation function, the kind `hkProcessFactory::registerProcess` is given: it takes
/// one stack word, the process contexts. Allocates 0x48 bytes through the memory router's
/// allocator (slot 4), stores the size as a 16-bit word at +4, runs the constructor `00d671f0`
/// on the block with the contexts, and answers that object + 8 when it is not null, else null.
pub fn inertia_creator(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x48]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x48);
    let object = e.call(0x00d6_71f0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}
