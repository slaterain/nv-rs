//! `LoadedAreaBound`: six phantoms, the walls of a box around the loaded cells. A body that touches one
//! is pushed back in or moved to where it can stay.

use super::{filter, keyframe, maths, FAMILY};
use crate::multibound::GridCellArray;
use crate::{
    ai, cell_refs, collision, dispatch, extra_data, game_update, image, multibound, scene,
};
use engine_core::ptr::Ptr;
use engine_core::sse::{maxps, minps, mulps};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `hkSimdReal`'s value in all four lanes (`00561240`, `thiscall(this, out)`; answers `out`), and its
/// constructor from a float.
const SPLAT: u32 = 0x0056_1240;
const SIMD_REAL_CONSTRUCT: u32 = 0x005d_bf20;
/// `hkVector4::set`, `setAll` and its copy; `hkAabb`'s constructor.
const VECTOR_SET: u32 = 0x004b_4d50;
const VECTOR_SET_ALL: u32 = 0x0045_89c0;
const VECTOR_COPY: u32 = 0x004a_3f10;
const AABB_CONSTRUCT: u32 = 0x0043_7c10;
/// `hkArray<hkpRigidBody *>`: constructor, append, reserve, element, destructor, `indexOf`.
const ARRAY_CONSTRUCT: u32 = 0x0062_99a0;
const ARRAY_PUSH_BACK: u32 = 0x0062_99c0;
const ARRAY_RESERVE: u32 = 0x0062_9a20;
const ARRAY_ELEMENT: u32 = 0x0062_9ab0;
const ARRAY_DESTRUCT: u32 = 0x0062_9b40;
const ARRAY_INDEX_OF: u32 = 0x0062_9f10;
/// `NiTMap<bhkRigidBody *, unsigned short>`.
const MAP_CONSTRUCT: u32 = 0x0062_99f0;
const MAP_SET: u32 = 0x0062_9c10;
const MAP_GET: u32 = 0x0062_9cf0;
const MAP_NEXT: u32 = 0x0062_9d70;
const MAP_DESTRUCT: u32 = 0x0062_9e50;
/// `BSSimpleArray<bhkRigidBody *>`.
const SIMPLE_ARRAY_CONSTRUCT: u32 = 0x0062_9fd0;
const SIMPLE_ARRAY_ADD: u32 = 0x007c_b2e0;
const SIMPLE_ARRAY_DESTRUCT: u32 = 0x0062_a000;
/// `bhkAabbPhantom`: its construction info's constructor and destructor, its size and constructor.
const INFO_CONSTRUCT: u32 = 0x0056_e4e0;
const INFO_DESTRUCT: u32 = 0x0056_d730;
const PHANTOM_SIZE: u32 = 0x18;
const PHANTOM_CONSTRUCT: u32 = 0x0056_e550;
/// The collision filter's next system group, and a filter word's constructor (layer, group, flags).
const NEXT_SYSTEM_GROUP: u32 = 0x005d_be10;
const FILTER_CONSTRUCT: u32 = 0x0062_2290;
/// `bhkWorld`'s `hkpWorld`, an island's bodies and a world's broad phase.
const WORLD_HAVOK: u32 = 0x0054_1c80;
const ISLAND_BODIES: u32 = 0x0062_4700;
const WORLD_BROAD_PHASE: u32 = 0x0062_86d0;
/// A cell's `CellMopp`, a `bhkRigidBody`'s `bhkShape` and an `hkTransform`'s constructor.
const CELL_MOPP: u32 = 0x0053_7b30;
const TRANSFORM_CONSTRUCT: u32 = 0x0056_ded0;
/// A phantom's overlapped collidables, whether there are none (an `hkBool`), and an `hkBool`'s value.
const PHANTOM_OVERLAPS: u32 = 0x0045_c650;
const ARRAY_IS_EMPTY: u32 = 0x0062_e120;
const BOOL_VALUE: u32 = 0x0056_09f0;
/// A collidable's rigid body, its phantom (both `cdecl`, null when it is the other), and a body's
/// `bhkRigidBody`.
const COLLIDABLE_BODY: u32 = 0x004b_59f0;
const COLLIDABLE_PHANTOM: u32 = 0x004b_5950;
const BODY_WRAPPER: u32 = 0x004b_5a80;
/// `TESHavokUtilities::FindCollidableRef` and a body's motion type.
const FIND_COLLIDABLE_REF: u32 = 0x0062_b4e0;
const MOTION_TYPE: u32 = 0x0051_7670;
/// `LoadedAreaBound`'s members outside this module.
const AREA_ADD_WALLS: u32 = 0x0062_86f0;
const AREA_REMOVE_WALLS: u32 = 0x0062_8da0;
const AREA_MOVE_BODY: u32 = 0x0062_8f90;
const WARP_ACTOR: u32 = 0x0062_95e0;

/// The floats the box's maximum and minimum start at, and the doubles that say neither moved.
const MAXIMUM_START: u32 = 0x0104_e148;
const MINIMUM_START: u32 = 0x0104_da48;
const MAXIMUM_EMPTY: u32 = 0x0104_e140;
const MINIMUM_EMPTY: u32 = 0x0104_e138;
/// The tolerance (`0.1f`) a body's shape is asked its box with.
const SHAPE_TOLERANCE: u32 = 0x0101_e2bc;
/// `-1.0`, a double.
const MINUS_ONE: u32 = 0x0101_a6b0;

/// `hkAabb::m_max`.
const AABB_MAXIMUM: u32 = 0x10;
const WALLS: u32 = 6;
/// The walls below and above the loaded cells.
const FLOOR: u32 = 0;
const CEILING: u32 = 1;
/// The collision layer of a character controller.
const LAYER_CHARACTER: u32 = 0x1e;
/// `hkpMotion::MotionType`s: keyframed, fixed, character.
const MOTIONS_LEFT_ALONE: [u32; 3] = [4, 5, 7];
/// `TESObjectREFR::IsActor`, `hkpShape::getAabb`, `hkpBroadPhase::getAabb`,
/// `bhkWorldObject::GethkWorld` and `bhkRigidBody::GetTransform`.
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_SHAPE_AABB: u32 = 0x1c;
const SLOT_BROAD_PHASE_AABB: u32 = 0x3c;
const SLOT_HAVOK_WORLD: u32 = 0x94;
const SLOT_TRANSFORM: u32 = 0xf4;

image! {
    /// `LoadedAreaBound` (Xbox PDB), an `NiRefObject`.
    pub struct LoadedAreaBound / LoadedAreaBoundImage: 0x44 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// The walls, counted pointers to `bhkAabbPhantom`s.
        0x08 spPhantomA: [u32; 6],
        0x20 pCurrentCell: u32,
        /// The walls (a bit each) every body touched at the last update.
        0x24 HitMap: [u32; 4],
        0x34 fBoundOffset: f32 = f32,
        0x38 fBoundDepth: f32 = f32,
        0x3C fSideWallHeightOffset: f32 = f32,
        0x40 fVelocityDampen: f32 = f32,
    }
}

fn wall_pointer(this: Ptr<LoadedAreaBound>, wall: u32) -> u32 {
    this.addr()
        .wrapping_add(LoadedAreaBound::spPhantomA.off + 4 * wall)
}

fn hit_map(this: Ptr<LoadedAreaBound>) -> u32 {
    this.addr().wrapping_add(LoadedAreaBound::HitMap.off)
}

/// The address of a vector's component.
fn component(e: &mut Engine, vector: u32, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, Ptr::new(vector), index)
    )
    .addr()
}

/// An `hkArray`'s size.
fn size(e: &mut Engine, array: u32) -> i32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, array)) as i32
}

/// The word in an `hkArray`'s element.
fn element(e: &mut Engine, array: u32, index: i32) -> u32 {
    let at = e.call(ARRAY_ELEMENT, &args![array, index]).u32();
    e.mem.u32(at)
}

fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

fn cell_world(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// The member at `+8` of a Havok wrapper: the object it wraps.
fn wrapped(e: &mut Engine, wrapper: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, wrapper)
    )
}

/// The member at `+0x10` of an `hkpWorldObject`: its collidable.
fn collidable(e: &mut Engine, object: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(object))
    )
}

fn map_first(e: &mut Engine, map: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, Ptr::new(map))
    )
}

/// [`update`]'s locals that callees get by address, as offsets into its frame.
mod local {
    /// The loaded box, an `hkAabb`.
    pub const BOUNDS: u32 = 0x00;
    /// The walls every body touches now, a map like `LoadedAreaBound::HitMap`.
    pub const HITS: u32 = 0x20;
    /// `hkArray`s: the phantoms and the bodies a wall overlaps, the bodies moved so far and those
    /// moved together.
    pub const PHANTOMS: u32 = 0x30;
    pub const BODIES: u32 = 0x3c;
    pub const MOVED: u32 = 0x48;
    pub const GROUP: u32 = 0x54;
    /// The words appended to the first two, and the body looked for in the third.
    pub const OVERLAPPED_BODY: u32 = 0x60;
    pub const OVERLAPPED_PHANTOM: u32 = 0x64;
    pub const BODY: u32 = 0x68;
    /// Whether a wall overlaps nothing (an `hkBool`), and a collidable's filter word.
    pub const EMPTY: u32 = 0x6c;
    pub const FILTER: u32 = 0x70;
    /// A body's walls at the last update and now.
    pub const WALLS_BEFORE: u32 = 0x74;
    pub const WALLS_NOW: u32 = 0x78;
    /// The maps' iterator, key and value.
    pub const ITERATOR: u32 = 0x7c;
    pub const KEY: u32 = 0x80;
    pub const VALUE: u32 = 0x84;
    /// The velocity a body is turned back with and what scales it.
    pub const VELOCITY: u32 = 0x90;
    pub const SCALE: u32 = 0xa0;
    /// The bodies that touch no wall any more, a `BSSimpleArray`.
    pub const GONE: u32 = 0xb0;
    pub const SIZE: u32 = 0xc0;
}

// Typed from 006271b0
/// The area's update for the player's cell (`thiscall(this, cell, grid)`, `RET 8`; `grid` is the
/// exterior's cells). A new cell gets new walls. Each wall then goes through the bodies it overlaps:
/// the side walls and the ceiling of an exterior turn them back once per contact, the floor and an
/// interior's walls move them to where they can stay.
pub fn update(e: &mut Engine, this: Ptr<LoadedAreaBound>, cell: u32, grid: Ptr<GridCellArray>) {
    e.with_stack(local::SIZE, |e, frame| {
        let frame = frame.addr();
        if cell != e.get(this, LoadedAreaBound::pCurrentCell) && cell != 0 {
            let bounds = Ptr::new(frame + local::BOUNDS);
            e.call(AABB_CONSTRUCT, &args![bounds]);
            if !typed_call!(
                FAMILY,
                0x0062_81d0,
                loaded_bounds(e, this, cell, grid, bounds)
            ) {
                return;
            }
            typed_call!(FAMILY, 0x0062_7980, build_walls(e, this, cell, bounds));
            e.set(this, LoadedAreaBound::pCurrentCell, cell);
            e.call(AREA_ADD_WALLS, &args![this]);
        }
        if cell == 0 {
            e.set(this, LoadedAreaBound::pCurrentCell, 0);
            e.call(AREA_REMOVE_WALLS, &args![this]);
            return;
        }

        e.call(MAP_CONSTRUCT, &args![frame + local::HITS, 0x25u32]);
        for wall in 0..WALLS {
            let current = e.get(this, LoadedAreaBound::pCurrentCell);
            let moves = is_interior(e, current) || wall == FLOOR;
            let phantom = e.mem.u32(wall_pointer(this, wall));
            let phantom = wrapped(e, phantom);
            let overlaps = e.call(PHANTOM_OVERLAPS, &args![phantom]).u32();
            let empty = e.call(ARRAY_IS_EMPTY, &args![overlaps, frame + local::EMPTY]);
            if !e.call(BOOL_VALUE, &args![empty.u32()]).bool() {
                touch_wall(e, this, wall, moves, overlaps, frame);
            }
        }
        keep_hits(e, this, frame);
        e.call(MAP_DESTRUCT, &args![frame + local::HITS]);
    });
}

/// [`update`]'s loop body for a wall that overlaps something.
fn touch_wall(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    wall: u32,
    moves: bool,
    overlaps: u32,
    frame: u32,
) {
    let phantoms = frame + local::PHANTOMS;
    let bodies = frame + local::BODIES;
    let moved = frame + local::MOVED;

    let count = size(e, overlaps);
    e.call(ARRAY_CONSTRUCT, &args![phantoms]);
    e.call(ARRAY_CONSTRUCT, &args![bodies]);
    let reserve = size(e, overlaps);
    e.call(ARRAY_RESERVE, &args![bodies, reserve]);
    for index in 0..count {
        let overlapped = element(e, overlaps, index);
        let body = e.call(COLLIDABLE_BODY, &args![overlapped]).u32();
        let at = frame + local::OVERLAPPED_BODY;
        e.mem.set_u32(at, body);
        if body != 0 {
            e.call(ARRAY_PUSH_BACK, &args![bodies, at]);
            continue;
        }
        let overlapped = element(e, overlaps, index);
        let phantom = e.call(COLLIDABLE_PHANTOM, &args![overlapped]).u32();
        let at = frame + local::OVERLAPPED_PHANTOM;
        e.mem.set_u32(at, phantom);
        if phantom != 0 {
            e.call(ARRAY_PUSH_BACK, &args![phantoms, at]);
        }
    }

    let mut index = 0;
    while index < size(e, phantoms) {
        if moves {
            warp_character(e, this, index, frame);
        }
        index += 1;
    }

    e.call(ARRAY_CONSTRUCT, &args![moved]);
    let at = frame + local::BODY;
    let mut index = 0;
    while index < size(e, bodies) {
        let body = element(e, bodies, index);
        e.mem.set_u32(at, body);
        index += 1;
        let seen = e.call(ARRAY_INDEX_OF, &args![moved, at, 0u32, -1i32]);
        if seen.i32() != -1 {
            continue;
        }
        let body = e.mem.u32(at);
        // The reference is found and not used.
        let of = collidable(e, body);
        e.call(FIND_COLLIDABLE_REF, &args![of]);
        if body == 0
            || MOTIONS_LEFT_ALONE
                .into_iter()
                .any(|motion| e.call(MOTION_TYPE, &args![body]).u32() == motion)
        {
            continue;
        }
        let body = e.call(BODY_WRAPPER, &args![body]).u32();
        if moves {
            move_body(e, this, body, frame);
        } else {
            turn_back(e, this, wall, body, frame);
        }
    }
    e.call(ARRAY_DESTRUCT, &args![moved]);
    e.call(ARRAY_DESTRUCT, &args![bodies]);
    e.call(ARRAY_DESTRUCT, &args![phantoms]);
}

/// Warps the actor whose character controller is the phantom at `index`.
fn warp_character(e: &mut Engine, this: Ptr<LoadedAreaBound>, index: i32, frame: u32) {
    let phantoms = frame + local::PHANTOMS;
    let filter_word = Ptr::new(frame + local::FILTER);
    let phantom = element(e, phantoms, index);
    let of = collidable(e, phantom);
    let word = typed_call!(
        dispatch::FAMILY,
        0x0043_b540,
        dispatch::scene::handle_3d(e, of)
    );
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, filter_word, word)
    );
    let phantom = element(e, phantoms, index);
    let of = collidable(e, phantom);
    let actor = e.call(FIND_COLLIDABLE_REF, &args![of]).u32();
    let layer = typed_call!(FAMILY, 0x0043_b4d0, filter::layer_of(e, filter_word));
    if layer == LAYER_CHARACTER && actor != 0 && e.vcall(actor, SLOT_IS_ACTOR, &args![]).bool() {
        e.call(WARP_ACTOR, &args![this, actor]);
    }
}

/// Moves `body` and what it is attached to.
fn move_body(e: &mut Engine, this: Ptr<LoadedAreaBound>, body: u32, frame: u32) {
    let group = frame + local::GROUP;
    e.call(ARRAY_CONSTRUCT, &args![group]);
    e.call(AREA_MOVE_BODY, &args![this, body, group]);
    let mut index = 0;
    while index < size(e, group) {
        let item = e.call(ARRAY_ELEMENT, &args![group, index]).u32();
        e.call(ARRAY_PUSH_BACK, &args![frame + local::MOVED, item]);
        index += 1;
    }
    e.call(ARRAY_DESTRUCT, &args![group]);
}

/// Turns `body` back unless it touched the wall at the last update already, and marks the wall.
fn turn_back(e: &mut Engine, this: Ptr<LoadedAreaBound>, wall: u32, body: u32, frame: u32) {
    let mask = 1u16 << wall;
    let before = frame + local::WALLS_BEFORE;
    let known = e.call(MAP_GET, &args![hit_map(this), body, before]);
    if !(known.bool() && e.mem.u16(before) & mask != 0) {
        let velocity = Ptr::new(frame + local::VELOCITY);
        let scale = Ptr::new(frame + local::SCALE);
        let from = typed_call!(
            collision::FAMILY,
            0x0056_0d80,
            collision::body::linear_velocity(e, Ptr::new(body))
        );
        typed_call!(
            dispatch::FAMILY,
            0x004a_3c90,
            dispatch::math::copy_16(e, velocity, from)
        );
        let dampen = x87_load32(e.get(this, LoadedAreaBound::fVelocityDampen).to_bits());
        let factor = if wall == CEILING {
            dampen
        } else {
            x87_mul(dampen, e.global::<f64>(MINUS_ONE))
        };
        e.call(SIMD_REAL_CONSTRUCT, &args![scale, x87_store32(factor)]);
        typed_call!(FAMILY, 0x0062_7920, scale_by(e, velocity, scale));
        let z = component(e, velocity.addr(), 2);
        let turned = x87_mul(x87_load32(e.mem.u32(z)), e.global::<f64>(MINUS_ONE));
        e.mem.set_u32(z, x87_store32(turned));
        typed_call!(
            FAMILY,
            0x0056_1690,
            keyframe::object_set_linear_velocity(e, Ptr::new(body), velocity)
        );
    }
    let hits = frame + local::HITS;
    let now = frame + local::WALLS_NOW;
    e.mem.set_u16(now, mask);
    if e.call(MAP_GET, &args![hits, body, now]).bool() {
        let walls = e.mem.u16(now) | mask;
        e.mem.set_u16(now, walls);
    }
    let walls = u32::from(e.mem.u16(now));
    e.call(MAP_SET, &args![hits, body, walls]);
}

/// Writes the walls touched now into the area's map and takes out the bodies that touch none.
fn keep_hits(e: &mut Engine, this: Ptr<LoadedAreaBound>, frame: u32) {
    let map = hit_map(this);
    let hits = frame + local::HITS;
    let gone = frame + local::GONE;
    let iterator = frame + local::ITERATOR;
    let body = frame + local::KEY;
    let walls = frame + local::VALUE;

    let first = map_first(e, hits);
    e.mem.set_u32(iterator, first);
    while e.mem.u32(iterator) != 0 {
        e.call(MAP_NEXT, &args![hits, iterator, body, walls]);
        let (key, value) = (e.mem.u32(body), u32::from(e.mem.u16(walls)));
        e.call(MAP_SET, &args![map, key, value]);
    }

    e.call(SIMPLE_ARRAY_CONSTRUCT, &args![gone]);
    let first = map_first(e, map);
    e.mem.set_u32(iterator, first);
    while e.mem.u32(iterator) != 0 {
        e.call(MAP_NEXT, &args![map, iterator, body, walls]);
        let key = e.mem.u32(body);
        if !e.call(MAP_GET, &args![hits, key, walls]).bool() {
            e.call(SIMPLE_ARRAY_ADD, &args![gone, body]);
        }
    }
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, gone)) {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, gone, index)
        );
        let key = e.mem.u32(at);
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(map), key)
        );
        index += 1;
    }
    e.call(SIMPLE_ARRAY_DESTRUCT, &args![gone]);
}

// Typed from 00627920
/// `hkVector4::mul4` by an `hkSimdReal` (`thiscall(this, factor)`, `RET 4`).
pub fn scale_by(e: &mut Engine, this: Ptr, factor: Ptr) {
    let value = maths::load(e, this.addr());
    e.with_stack(0x10, |e, lanes| {
        let lanes = e.call(SPLAT, &args![factor, lanes]).u32();
        let product = mulps(maths::load(e, lanes), value);
        maths::store(e, this.addr(), product);
    });
}

/// A wall's coordinate: the loaded box's minimum less a margin, or its maximum plus one. The upper
/// edge also has the side walls' height on it.
#[derive(Clone, Copy)]
enum Edge {
    Low(Margin),
    High(Margin),
}

#[derive(Clone, Copy)]
enum Margin {
    /// `fBoundOffset`.
    Offset,
    /// `fBoundDepth`.
    Depth,
}

use Edge::{High, Low};
use Margin::{Depth, Offset};

/// Each wall's two corners, maximum then minimum, as `x, y, z`.
const CORNERS: [[[Edge; 3]; 2]; WALLS as usize] = [
    [
        [High(Depth), High(Depth), Low(Offset)],
        [Low(Depth), Low(Depth), Low(Depth)],
    ],
    [
        [High(Depth), High(Depth), High(Depth)],
        [Low(Depth), Low(Depth), High(Offset)],
    ],
    [
        [High(Offset), Low(Offset), High(Offset)],
        [Low(Offset), Low(Depth), Low(Offset)],
    ],
    [
        [Low(Offset), High(Depth), High(Offset)],
        [Low(Depth), Low(Depth), Low(Offset)],
    ],
    [
        [High(Depth), High(Depth), High(Offset)],
        [High(Offset), Low(Depth), Low(Offset)],
    ],
    [
        [High(Offset), High(Depth), High(Offset)],
        [Low(Offset), High(Offset), Low(Offset)],
    ],
];

/// `height` is the bits of the side walls' height, on the z axis only.
fn coordinate(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    bounds: Ptr,
    axis: u32,
    edge: Edge,
    height: Option<u32>,
) -> u32 {
    let (corner, margin) = match edge {
        Low(margin) => (bounds.addr(), margin),
        High(margin) => (bounds.addr().wrapping_add(AABB_MAXIMUM), margin),
    };
    let at = component(e, corner, axis);
    let start = x87_load32(e.mem.u32(at));
    let by = x87_m32(
        e.get(
            this,
            match margin {
                Offset => LoadedAreaBound::fBoundOffset,
                Depth => LoadedAreaBound::fBoundDepth,
            },
        )
        .to_bits(),
    );
    x87_store32(match (edge, height.map(x87_m32)) {
        (Low(_), _) => x87_sub(start, by),
        (High(_), None) => x87_add(start, by),
        // The exe adds the height after the depth and before the offset, which rounds differently.
        (High(Depth), Some(height)) => x87_add(x87_add(start, by), height),
        (High(Offset), Some(height)) => x87_add(x87_add(start, height), by),
    })
}

// Typed from 00627980
/// Replaces the six walls with new ones around `bounds`, an `hkAabb` (`thiscall(this, cell, bounds)`,
/// `RET 8`).
pub fn build_walls(e: &mut Engine, this: Ptr<LoadedAreaBound>, cell: u32, bounds: Ptr) {
    let world = cell_world(e, cell);
    // The construction info (its box at `+0x20`), a box, two corners and a filter word.
    e.with_stack(0x90, |e, frame| {
        let info = frame.addr();
        let aabb = info + 0x40;
        let corners = [info + 0x60, info + 0x70];
        let filter_word = info + 0x80;
        for (wall, edges) in (0u32..).zip(CORNERS) {
            let pointer = wall_pointer(this, wall);
            assign(e, pointer, 0);
            e.call(INFO_CONSTRUCT, &args![info]);
            e.call(AABB_CONSTRUCT, &args![aabb]);
            let height = if is_interior(e, cell) {
                0
            } else {
                x87_quiet_bits(
                    e.get(this, LoadedAreaBound::fSideWallHeightOffset)
                        .to_bits(),
                )
            };
            for (corner, [x, y, z]) in corners.into_iter().zip(edges) {
                let z = coordinate(e, this, bounds, 2, z, Some(height));
                let y = coordinate(e, this, bounds, 1, y, None);
                let x = coordinate(e, this, bounds, 0, x, None);
                e.call(VECTOR_SET, &args![corner, x, y, z, 0.0f32]);
            }
            e.call(VECTOR_COPY, &args![aabb + AABB_MAXIMUM, corners[0]]);
            e.call(VECTOR_COPY, &args![aabb, corners[1]]);
            typed_call!(
                FAMILY,
                0x0062_81a0,
                copy_box(e, Ptr::new(info + 0x20), Ptr::new(aabb))
            );
            let group = e.call(NEXT_SYSTEM_GROUP, &args![]).u32();
            let word = e.call(FILTER_CONSTRUCT, &args![filter_word, 0u32, group, 0u32]);
            let word = e.mem.u32(word.u32());
            e.mem.set_u32(info, word);
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, PHANTOM_SIZE)
            );
            let phantom = if memory == 0 {
                0
            } else {
                e.call(PHANTOM_CONSTRUCT, &args![memory, info]).u32()
            };
            assign(e, pointer, phantom);
            let phantom = e.mem.u32(pointer);
            typed_call!(
                cell_refs::FAMILY,
                0x0056_d2c0,
                cell_refs::havok_members::world_add(e, Ptr::new(world), Ptr::new(phantom))
            );
            e.call(INFO_DESTRUCT, &args![info]);
        }
    });
}

/// `NiPointer`'s assignment from an object.
fn assign(e: &mut Engine, at: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::new(object))
    );
}

// Typed from 006281a0
/// `hkAabb`'s assignment (`thiscall(this, from)`, `RET 4`).
pub fn copy_box(e: &mut Engine, this: Ptr, from: Ptr) -> Ptr {
    e.call(VECTOR_COPY, &args![this, from]);
    e.call(
        VECTOR_COPY,
        &args![
            this.addr().wrapping_add(AABB_MAXIMUM),
            from.addr().wrapping_add(AABB_MAXIMUM)
        ],
    );
    this
}

/// [`loaded_bounds`]'s locals: an object's `hkAabb`, the minimum and the maximum of all of them, and the
/// transform an object's shape is measured with.
#[derive(Clone, Copy)]
struct Boxes {
    object: u32,
    minimum: u32,
    maximum: u32,
    transform: u32,
}

// Typed from 006281d0
/// The box around what is loaded, into the `hkAabb` at `out` (`thiscall(this, cell, grid, out)`,
/// `RET 0xc`): the fixed island's bodies of an interior's world, or the bodies of the `CellMopp` of
/// every cell in the exterior's grid. False when there are none.
pub fn loaded_bounds(
    e: &mut Engine,
    _this: Ptr<LoadedAreaBound>,
    cell: u32,
    grid: Ptr<GridCellArray>,
    out: Ptr,
) -> bool {
    let world = match cell_world(e, cell) {
        0 => 0,
        world => e.call(WORLD_HAVOK, &args![world]).u32(),
    };
    if world == 0 {
        return false;
    }
    e.with_stack(0x80, |e, frame| {
        let boxes = Boxes {
            object: frame.addr(),
            minimum: frame.addr() + 0x20,
            maximum: frame.addr() + 0x30,
            transform: frame.addr() + 0x40,
        };
        let (minimum, maximum) = (boxes.minimum, boxes.maximum);
        e.call(AABB_CONSTRUCT, &args![boxes.object]);
        let start = x87_quiet_bits(e.mem.u32(MAXIMUM_START));
        e.call(VECTOR_SET_ALL, &args![maximum, start]);
        let start = x87_quiet_bits(e.mem.u32(MINIMUM_START));
        e.call(VECTOR_SET_ALL, &args![minimum, start]);

        if is_interior(e, cell) {
            let island = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, world));
            let bodies = e.call(ISLAND_BODIES, &args![island]).u32();
            let mut index = 0;
            while index < size(e, bodies) {
                let body = element(e, bodies, index);
                let of = collidable(e, body);
                if e.mem.u32(of.addr()) != 0 {
                    collidable_box(e, world, of, boxes);
                    include(e, boxes);
                }
                index += 1;
            }
        } else if !grid.is_null() {
            let cells = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid));
            for x in 0..cells {
                for y in 0..cells {
                    let slot = typed_call!(
                        multibound::FAMILY,
                        0x004b_a490,
                        multibound::getters::grid_cell(e, grid, x, y)
                    );
                    if e.mem.u32(slot) != 0 {
                        let loaded = e.mem.u32(slot);
                        mopp_boxes(e, world, loaded, boxes);
                    }
                }
            }
        }

        e.call(VECTOR_COPY, &args![out, minimum]);
        let out_maximum = out.addr().wrapping_add(AABB_MAXIMUM);
        e.call(VECTOR_COPY, &args![out_maximum, maximum]);
        let x = component(e, maximum, 0);
        if x87_load32(e.mem.u32(x)) == e.global::<f64>(MAXIMUM_EMPTY) {
            return false;
        }
        let x = component(e, minimum, 0);
        x87_load32(e.mem.u32(x)) != e.global::<f64>(MINIMUM_EMPTY)
    })
}

/// The boxes of the bodies of a grid cell's `CellMopp`.
fn mopp_boxes(e: &mut Engine, world: u32, cell: u32, boxes: Boxes) {
    let mopp = e.call(CELL_MOPP, &args![cell]).u32();
    let bodies = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, mopp)
    );
    let body = |e: &mut Engine, index: u32| {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, bodies, index)
        );
        e.mem.u32(at)
    };
    let mut index = 0;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0065_8930,
            dispatch::scene::array_size(e, Ptr::new(bodies))
        ))
    {
        let wrapper = body(e, index);
        let of = typed_call!(
            dispatch::FAMILY,
            0x0043_b560,
            dispatch::scene::loaded_handle(e, Ptr::new(wrapper))
        );
        // The exe reads `[of]` through `00559450`, so a null `of` (no object in the wrapper) takes its
        // null answer: 0 with JIP LN NVSE's game patches in, else the game's read of address 0.
        let first = if of == 0 {
            leaf::word_at_0_of_null(e)
        } else {
            e.mem.u32(of)
        };
        if first != 0 {
            let wrapper = body(e, index);
            if e.vcall(wrapper, SLOT_HAVOK_WORLD, &args![]).u32() != 0 {
                collidable_box(e, world, Ptr::new(of), boxes);
            } else {
                e.call(TRANSFORM_CONSTRUCT, &args![boxes.transform]);
                let wrapper = body(e, index);
                e.vcall(wrapper, SLOT_TRANSFORM, &args![boxes.transform]);
                let wrapper = body(e, index);
                let shape = typed_call!(
                    scene::FAMILY,
                    0x004a_e6a0,
                    scene::containers::proxy_list_count(e, Ptr::new(wrapper))
                );
                let shape = Ptr::new(wrapped(e, shape));
                let tolerance = x87_quiet(e.global::<f32>(SHAPE_TOLERANCE));
                typed_call!(
                    FAMILY,
                    0x0062_86a0,
                    shape_box(e, shape, boxes.transform, tolerance, boxes.object)
                );
            }
            include(e, boxes);
        }
        index += 1;
    }
}

/// The box the world's broad phase has for a collidable.
fn collidable_box(e: &mut Engine, world: u32, collidable: Ptr, boxes: Boxes) {
    let broad_phase = e.call(WORLD_BROAD_PHASE, &args![world]).u32();
    let handle = typed_call!(
        scene::FAMILY,
        0x007d_6bb0,
        scene::frame::member_at_14(e, collidable)
    );
    e.vcall(
        broad_phase,
        SLOT_BROAD_PHASE_AABB,
        &args![handle, boxes.object],
    );
}

fn include(e: &mut Engine, boxes: Boxes) {
    let (low, high) = (Ptr::new(boxes.minimum), Ptr::new(boxes.maximum));
    typed_call!(
        FAMILY,
        0x0062_8640,
        set_maximum(e, high, high, Ptr::new(boxes.object + AABB_MAXIMUM))
    );
    typed_call!(
        FAMILY,
        0x0062_85e0,
        set_minimum(e, low, low, Ptr::new(boxes.object))
    );
}

// Typed from 006285e0
/// `hkVector4::setMin4` (`thiscall(this, first, second)`, `RET 8`).
pub fn set_minimum(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let result = minps(maths::load(e, first.addr()), maths::load(e, second.addr()));
    maths::store(e, this.addr(), result);
}

// Typed from 00628640
/// `hkVector4::setMax4` (`thiscall(this, first, second)`, `RET 8`).
pub fn set_maximum(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let result = maxps(maths::load(e, first.addr()), maths::load(e, second.addr()));
    maths::store(e, this.addr(), result);
}

// Typed from 006286a0
/// `hkpShape::getAabb` through its slot (`thiscall(this, transform, tolerance, out)`, `RET 0xc`).
pub fn shape_box(e: &mut Engine, this: Ptr, transform: u32, tolerance: f32, out: u32) {
    e.vcall(
        this.addr(),
        SLOT_SHAPE_AABB,
        &args![transform, x87_quiet(tolerance), out],
    );
}
