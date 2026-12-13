//! The LOS (line-of-sight) search's small functions: the LOS map's flag byte, the position and
//! point copies the request and search use, and the per-triangle LOS score. The search itself
//! (`BuildNodePath`, `GetNodeConnections`, `IsGoalNode`, `SetNodeData`) stays translated.
//!
//! No floats here: the copies move words and the score is a byte, so plain memory reads and
//! writes, with the callees the translations call by address.

use super::layout::{NavMesh, PathingLocation, Point2, SearchLocation, SimpleArray};
use super::{copy_point, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::{extra_data, forms};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `005c3420` (unnamed in the engine map; `RET 4`: out): a location's position into `out`.
const LOCATION_POSITION: u32 = 0x005c_3420;
/// `004ff7e0`: the `PathingLocation` destructor body.
const LOCATION_DTOR: u32 = 0x004f_f7e0;
/// `00853130` (unnamed in the engine map; `RET 8`: key, out): looks a key up in the map at `this+8`
/// (AL: found; the value to `out`).
const MAP_LOOKUP: u32 = 0x0085_3130;
/// The score an entry without one gets: `0x7f`.
const NO_SCORE: u8 = 0x7f;

// Typed from 006aabf0
/// A getter (unnamed in the engine map): the byte at +0x39 of `this`.
pub fn flag_byte(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x39)
}

// Typed from 006aabd0
/// Unnamed in the engine map (`RET 4`): the position of the location at +0x1c into `out`;
/// returns `out`.
pub fn location_position(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    e.call(LOCATION_POSITION, &args![this.addr() + 0x1c, out]);
    out
}

// Typed from 006ab150
/// Unnamed in the engine map (`RET 4`): the three words at +0xc8 copied into `out`; returns `out`.
pub fn copy_member_c8(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_point(e, this.byte_add(0xc8).cast(), out.cast());
    out
}

// Typed from 006ab3b0
/// Unnamed in the engine map (`RET 8`): the LOS score of a navmesh key and `triangle`: the key's
/// base (the map lookup at +8) plus the 16-bit `triangle` indexes the byte buffer at +0x18 when
/// below the count at +0x2c (unsigned); otherwise, or for an unknown key, `0x7f`.
pub fn los_score(e: &mut Engine, this: Ptr, key: u32, triangle: u32) -> u8 {
    let base = this.addr();
    e.with_stack(4, |e, found| {
        if e.call(MAP_LOOKUP, &args![base + 8, key, found]).u8() == 0 {
            return NO_SCORE;
        }
        let index = (triangle & 0xffff).wrapping_add(e.mem.u32(found.addr()));
        if index >= e.mem.u32(base + 0x2c) {
            return NO_SCORE;
        }
        let buffer = e.mem.u32(base + 0x18);
        e.mem.u8(index.wrapping_add(buffer))
    })
}

// ---- The `NavMeshSearchLOS` search (the navmeshsearchlos unit) ----

/// `NavMeshSearchLOS` fields (Xbox PDB names, PC offsets): the current request (+0x2058), the
/// start node (+0x205C), the LOS map holder (+0x2070), the goal-node flag (+0x2074), the goal
/// node (+0x2078), the minimum LOS score (+0x208C), the first ignored goal (+0x2090), the last
/// valid node (+0x2094), the closest node (+0x2098) and its squared distance (+0x209C).
const CURRENT_REQUEST: u32 = 0x2058;
const START_NODE: u32 = 0x205c;
const LOS_MAP: u32 = 0x2070;
const HAS_GOAL_NODE: u32 = 0x2074;
const GOAL_NODE: u32 = 0x2078;
const MIN_LOS_SCORE: u32 = 0x208c;
const FIRST_IGNORED_GOAL: u32 = 0x2090;
const LAST_VALID_NODE: u32 = 0x2094;
const CLOSEST_NODE: u32 = 0x2098;
const CLOSEST_NODE_DISTANCE_SQUARED: u32 = 0x209c;

/// `00984230`: the request's target location (here its LOS map holder).
const REQUEST_TARGET: u32 = 0x0098_4230;
/// `00508050`: a float of the target (ST0).
const TARGET_VALUE: u32 = 0x0050_8050;
/// `0066b0d0` (`RET 4`): sets a smart pointer.
const POINTER_SET: u32 = 0x0066_b0d0;
/// `006e07a0` (`RET 4`): fills the LOS map from the target.
const LOS_MAP_FILL: u32 = 0x006e_07a0;
/// `0048d150`: the request's start location.
const REQUEST_START: u32 = 0x0048_d150;
/// `AStarSearch<NavMeshSearchNode,NavMeshSearchLink>::AddStartNode` (`006a7c90`, `RET 0xC`).
const ADD_START_NODE: u32 = 0x006a_7c90;
/// `AStarSearch<..>::Search` (`006a7d60`, `RET 0xC`).
const SEARCH: u32 = 0x006a_7d60;
/// `AStarSearch<..>::GetOrCreateAStarNode` (`006a7e00`, `RET 0xC`: key, cost, out node).
const NODE_FOR_KEY: u32 = 0x006a_7e00;
/// `PathingLocation::ResolveNavMeshInfo` (`006dd6f0`, `RET 4`).
const RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
/// `004a8f20` (cdecl, two ints; AL).
const PICK: u32 = 0x004a_8f20;
/// `006e2050` (`RET 4`): whether the LOS map covers a navmesh (AL).
const MAP_HAS: u32 = 0x006e_2050;
/// `0073cb80`, on the request (AL).
const REQUEST_FLAG: u32 = 0x0073_cb80;
/// `NavMesh::GetClosedDoorInfoForTriangle` (`00699af0`, `RET 4`).
const CLOSED_DOOR_INFO: u32 = 0x0069_9af0;
/// `004839c0` (cdecl): the door's lock.
const DOOR_LOCK: u32 = 0x0048_39c0;
/// `DoorLock::DoorLock` (`00501d20`), `DoorLock::~DoorLock` (`00501e50`),
/// `DoorLock::CanActorUnlockDoorLock` (`00502450`, `RET 0xC`).
const DOOR_LOCK_CTOR: u32 = 0x0050_1d20;
const DOOR_LOCK_DTOR: u32 = 0x0050_1e50;
const CAN_UNLOCK: u32 = 0x0050_2450;
/// `006c9900`: the request's actor.
const REQUEST_ACTOR: u32 = 0x006c_9900;
/// `TESObjectDOOR::IsMinimalUse` (`00518000`).
const IS_MINIMAL_USE: u32 = 0x0051_8000;
/// The cost factor (float, `01016410`) of a minimal-use door.
const DOOR_COST: u32 = 0x0101_6410;
/// `00979260`: the LOS request's range (ST0).
const REQUEST_RANGE: u32 = 0x0097_9260;
/// `00403e20`: the address of a setting's value; the setting at `011d6ef0`.
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING: u32 = 0x011d_6ef0;
/// `PathingAvoidNodeArray::GetCostForPoint` (`006dc990`, `RET 4`; ST0).
const AVOID_COST: u32 = 0x006d_c990;
/// `004a0c10`: normalizes a 3D vector.
const NORMALIZE: u32 = 0x004a_0c10;
/// `00404010` (cdecl, two floats; ST0): the larger.
const MAX: u32 = 0x0040_4010;
/// `BSSimpleArray<BGSBodyPart*,1024>::AddUninitialized` (`007cb2e0`, `RET 4`).
const ARRAY_PUSH: u32 = 0x007c_b2e0;
/// `00413f40`: returns `this + 8`.
const PLUS_EIGHT: u32 = 0x0041_3f40;
/// `0.0` (double, `01012060`).
const ZERO: u32 = 0x0101_2060;

/// Copies `count` words from `from` to `to` (`MOV`, never through the x87 stack).
#[inline(always)]
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

#[allow(clippy::cast_possible_truncation)] // the exe passes the triangle as a word.
fn center_into(e: &mut Engine, navmesh: u32, triangle: u32, temp: u32, to: u32) {
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::<NavMesh>::new(navmesh),
            Ptr::<NiPoint3>::new(temp),
            triangle as u16
        )
    );
    for i in 0..3u32 {
        let word = x87_quiet_bits(e.mem.u32(temp + 4 * i));
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A node's center into `out` (`006a6eb0`).
#[inline(always)]
fn node_center(e: &mut Engine, node_data: u32, out: u32) {
    typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            Ptr::<SearchLocation>::new(node_data),
            Ptr::<NiPoint3>::new(out)
        )
    );
}

/// `this - other` into `out` (`00439ef0`).
#[inline(always)]
fn point_minus(e: &mut Engine, this: u32, out: u32, other: u32) {
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(this),
            Ptr::<NiPoint3>::new(out),
            Ptr::<NiPoint3>::new(other)
        )
    );
}

// Typed from 006aac10
/// `NavMeshSearchLOS::SetNodeData` (Xbox PDB; `RET 0xC`): the node's navmesh (+8), triangle (+0xC,
/// 16 bits) and center (+0x10, `NavMesh::GetCenter`); its heuristic (+4) is the distance to the
/// goal node's center (`006a6eb0`, `00589850`) when there is a goal node, else 0
/// (`thiscall(this, node, navmesh, triangle)`).
#[allow(clippy::cast_possible_truncation)] // the exe stores the triangle as a word.
pub fn los_set_node_data(e: &mut Engine, this: Ptr, node: Ptr, navmesh: u32, triangle: u32) {
    let base = this.addr();
    let node = node.addr();
    e.with_stack(0x28, |e, locals| {
        let ebp = locals.addr() + 0x28;
        e.mem.set_u32(node + 8, navmesh);
        e.mem.set_u16(node + 0xc, triangle as u16);
        let center = ebp - 0xc;
        center_into(e, navmesh, triangle & 0xffff, center, node + 0x10);
        if e.mem.u8(base + HAS_GOAL_NODE) != 0 {
            node_center(e, base + GOAL_NODE, ebp - 0x18);
            let goal = ebp - 0x18;
            point_minus(e, center, ebp - 0x24, goal);
            let distance = f64::from(typed_call!(
                FAMILY,
                0x0058_9850,
                super::point::length_2d(e, Ptr::<Point2>::new(ebp - 0x24))
            ));
            e.mem.set_u32(node + 4, x87_store32(distance));
        } else {
            e.mem.set_u32(node + 4, x87_store32(0.0));
        }
    });
}

// Typed from 006aa780
/// `NavMeshSearchLOS::BuildNodePath` (Xbox PDB; `RET 0x10`: the request, the start node data, two
/// words for the search): keeps the request and the start node; false when the request's target
/// (`00984230`) has no object. Makes the LOS map (0x50 bytes, `006e1370` with the target's
/// position `006aabd0` and float `00508050`; null when the allocation fails) into `spLOSMap` and
/// fills it (`006e07a0`), clears `pFirstIgnoredGoal`, sets the start node's center, adds it
/// (`006a7c90`; heuristic the distance to the goal node's center when there is one, else 0),
/// finds the goal node from the request's goal location (`006dd6f0`, `006dd640`; with its center),
/// sets `cMinLOSScore` from the map's byte (`004a8f20(byte + 1, -1)`) and returns the search's
/// result (`006a7d60(first, second, 0)`).
#[allow(clippy::too_many_lines, clippy::cast_possible_truncation)]
pub fn los_build_node_path(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    start: Ptr,
    first: u32,
    second: u32,
) -> bool {
    let base = this.addr();
    e.with_stack(0xa8, |e, locals| {
        let ebp = locals.addr() + 0xa8;
        e.mem.set_u32(base + CURRENT_REQUEST, request);
        copy_words(e, base + START_NODE, start.addr(), 5);
        let target = e.call(REQUEST_TARGET, &args![request]).u32();
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target)) == 0 {
            return false;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x50u32)
        );
        let map = if block != 0 {
            let target = e.call(REQUEST_TARGET, &args![request]).u32();
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
            let float = e.call(TARGET_VALUE, &args![object]).f64();
            let float = x87_store32(float);
            let target = e.call(REQUEST_TARGET, &args![request]).u32();
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
            let position = typed_call!(
                FAMILY,
                0x006a_abd0,
                location_position(e, Ptr::new(object), Ptr::new(ebp - 0x78))
            )
            .addr();
            let x = e.mem.u32(position);
            let y = e.mem.u32(position + 4);
            let z = e.mem.u32(position + 8);
            typed_call!(
                FAMILY,
                0x006e_1370,
                super::search::los_map_new(e, Ptr::new(block), x, y, z, f32::from_bits(float))
            )
            .addr()
        } else {
            0
        };
        e.call(POINTER_SET, &args![base + LOS_MAP, map]);
        let target = e.call(REQUEST_TARGET, &args![request]).u32();
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
        e.call(LOS_MAP_FILL, &args![object, base + LOS_MAP]);
        e.mem.set_u32(base + FIRST_IGNORED_GOAL, 0);
        let location = e.call(REQUEST_START, &args![request]).u32();
        e.call(LOCATION_POSITION, &args![location, ebp - 0x58]);
        let navmesh = e.mem.u32(start.addr());
        e.mem.set_u32(base + START_NODE, navmesh);
        let triangle = e.mem.u16(start.addr() + 4);
        e.mem.set_u16(base + START_NODE + 4, triangle);
        let navmesh = e.mem.u32(base + START_NODE);
        let triangle = u32::from(e.mem.u16(base + START_NODE + 4));
        center_into(e, navmesh, triangle, ebp - 0x1c, base + START_NODE + 8);
        if e.mem.u8(base + HAS_GOAL_NODE) != 0 {
            node_center(e, base + GOAL_NODE, ebp - 0x90);
            node_center(e, base + START_NODE, ebp - 0x84);
            point_minus(e, ebp - 0x84, ebp - 0x9c, ebp - 0x90);
            let distance = f64::from(typed_call!(
                FAMILY,
                0x0058_9850,
                super::point::length_2d(e, Ptr::<Point2>::new(ebp - 0x9c))
            ));
            e.mem.set_u32(ebp - 0x20, x87_store32(distance));
        } else {
            e.mem.set_u32(ebp - 0x20, x87_store32(0.0));
        }
        let heuristic = x87_quiet_bits(e.mem.u32(ebp - 0x20));
        let navmesh = e.mem.u32(base + START_NODE);
        let triangle = u32::from(e.mem.u16(base + START_NODE + 4));
        let key = typed_call!(
            FAMILY,
            0x006a_94f0,
            super::search::node_key(e, this, Ptr::new(navmesh), triangle as u16)
        );
        e.call(
            ADD_START_NODE,
            &args![this, key, base + START_NODE, heuristic],
        );
        let holder = ebp - 0x24;
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u8(base + HAS_GOAL_NODE, 0);
        let request = e.mem.u32(base + CURRENT_REQUEST);
        let goal = typed_call!(
            FAMILY,
            0x006a_9540,
            super::search::at_34(e, Ptr::new(request))
        );
        let location = ebp - 0x4c;
        typed_call!(
            FAMILY,
            0x006d_cc40,
            super::location::copy(
                e,
                Ptr::<PathingLocation>::new(location),
                Ptr::<PathingLocation>::new(goal)
            )
        );
        if e.call(RESOLVE_NAVMESH_INFO, &args![location, 0u32]).u8() != 0
            && typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(
                    e,
                    Ptr::<PathingLocation>::new(location),
                    Ptr::new(holder),
                    Ptr::new(ebp - 0x10)
                )
            )
        {
            e.mem.set_u8(base + HAS_GOAL_NODE, 1);
            let navmesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            e.mem.set_u32(base + GOAL_NODE, navmesh);
            let triangle = e.mem.u16(ebp - 0x10);
            e.mem.set_u16(base + GOAL_NODE + 4, triangle);
            let navmesh = e.mem.u32(base + GOAL_NODE);
            let triangle = u32::from(e.mem.u16(base + GOAL_NODE + 4));
            center_into(e, navmesh, triangle, ebp - 0x64, base + GOAL_NODE + 8);
        }
        let map = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + LOS_MAP)
        );
        let score = typed_call!(FAMILY, 0x006a_abf0, flag_byte(e, Ptr::new(map))) as i8;
        let pick = e
            .call(
                PICK,
                &args![i32::from(score).wrapping_add(1), 0xffff_ffffu32],
            )
            .u8();
        e.mem.set_u8(base + MIN_LOS_SCORE, pick);
        let found = e.call(SEARCH, &args![this, first, second, 0u32]).u8();
        e.call(LOCATION_DTOR, &args![location]);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        found != 0
    })
}

/// One edge `edge` of `006aacb0`; adds a connection unless the edge is skipped.
#[allow(clippy::too_many_lines, clippy::cast_possible_truncation)]
fn los_connection(e: &mut Engine, this: u32, ebp: u32, node: u32, connections: u32, edge: u32) {
    let navmesh = e.mem.u32(node + 8);
    let triangle = u32::from(e.mem.u16(node + 0xc));
    let next_navmesh = ebp - 0x28;
    let next_triangle = ebp - 0x20;
    let matched = typed_call!(
        FAMILY,
        0x0068_f460,
        super::navmesh::matching_edge(
            e,
            Ptr::<NavMesh>::new(navmesh),
            triangle as u16,
            edge as i32,
            Ptr::new(next_navmesh),
            Ptr::new(next_triangle),
            Ptr::new(ebp - 0x24)
        )
    );
    if !matched {
        return;
    }
    let navmesh = e.mem.u32(node + 8);
    let triangle = u32::from(e.mem.u16(node + 0xc));
    let info = typed_call!(
        FAMILY,
        0x0068_f230,
        super::navmesh::edge_info(
            e,
            Ptr::<NavMesh>::new(navmesh),
            triangle as u16,
            edge as i32
        )
    );
    if info != 0 && e.mem.u32(info) == 1 {
        return;
    }
    if e.mem.u32(next_navmesh) != e.mem.u32(node + 8) {
        let key = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, e.mem.u32(next_navmesh))
        );
        let map = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, this + LOS_MAP)
        );
        if e.call(MAP_HAS, &args![map, key]).u8() == 0 {
            return;
        }
    }
    e.mem.set_u32(ebp - 0x48, x87_store32(1.0));
    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(
            e,
            Ptr::<NavMesh>::new(e.mem.u32(next_navmesh)),
            e.mem.u16(next_triangle)
        )
    );
    if typed_call!(
        FAMILY,
        0x0069_1140,
        super::navmesh::has_flags(e, record, 0x1000u32)
    ) {
        let request = e.mem.u32(this + CURRENT_REQUEST);
        if e.call(REQUEST_FLAG, &args![request]).u8() != 0 {
            return;
        }
        let info = e
            .call(
                CLOSED_DOOR_INFO,
                &args![e.mem.u32(next_navmesh), u32::from(e.mem.u16(next_triangle))],
            )
            .u32();
        let door = e.mem.u32(info);
        e.mem.set_u32(ebp - 0x50, door);
        let lock = e.call(DOOR_LOCK, &args![door]).u32();
        e.mem.set_u32(ebp - 0x4c, lock);
        if lock != 0 {
            let temp_lock = ebp - 0x70;
            e.call(DOOR_LOCK_CTOR, &args![temp_lock, lock]);
            let request = e.mem.u32(this + CURRENT_REQUEST);
            let actor = e.call(REQUEST_ACTOR, &args![request]).u32();
            e.mem.set_u32(ebp - 0x54, actor);
            let can = e
                .call(CAN_UNLOCK, &args![temp_lock, actor, lock, ebp - 0x55])
                .u8();
            if can == 0 {
                e.call(DOOR_LOCK_DTOR, &args![temp_lock]);
                return;
            }
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, lock));
            if e.call(IS_MINIMAL_USE, &args![form]).u8() != 0 {
                let factor = x87_quiet_bits(e.global::<u32>(DOOR_COST));
                e.mem.set_u32(ebp - 0x48, factor);
            }
            e.call(DOOR_LOCK_DTOR, &args![temp_lock]);
        }
    }
    let request = e.mem.u32(this + CURRENT_REQUEST);
    let range = e.call(REQUEST_RANGE, &args![request]).f64();
    let zero: f64 = e.global(ZERO);
    if range != zero {
        let request = e.mem.u32(this + CURRENT_REQUEST);
        let point = typed_call!(
            FAMILY,
            0x006a_b150,
            copy_member_c8(e, Ptr::new(request), Ptr::new(ebp - 0xac))
        )
        .addr();
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(
                e,
                Ptr::<NavMesh>::new(e.mem.u32(next_navmesh)),
                Ptr::<NiPoint3>::new(ebp - 0xa0),
                e.mem.u16(next_triangle)
            )
        );
        point_minus(e, ebp - 0xa0, ebp - 0x7c, point);
        let squared = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(ebp - 0x7c))
        ));
        let request = e.mem.u32(this + CURRENT_REQUEST);
        let first = e.call(REQUEST_RANGE, &args![request]).f64();
        let request = e.mem.u32(this + CURRENT_REQUEST);
        let second = e.call(REQUEST_RANGE, &args![request]).f64();
        if x87_mul(second, first) < squared {
            return;
        }
    }
    let request = e.mem.u32(this + CURRENT_REQUEST);
    let limit = typed_call!(
        FAMILY,
        0x0069_ef80,
        super::search::request_radius(e, Ptr::new(request))
    );
    let setting = e.call(SETTING_VALUE, &args![SETTING]).u32();
    if x87_load32(e.mem.u32(setting)) < limit {
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(
                e,
                Ptr::<NavMesh>::new(e.mem.u32(next_navmesh)),
                e.mem.u16(next_triangle)
            )
        );
        if typed_call!(
            FAMILY,
            0x0069_1140,
            super::navmesh::has_flags(e, record, 0x10u32)
        ) {
            return;
        }
    }
    let center = ebp - 0x38;
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::<NavMesh>::new(e.mem.u32(next_navmesh)),
            Ptr::<NiPoint3>::new(center),
            e.mem.u16(next_triangle)
        )
    );
    let position = ebp - 0x18;
    point_minus(e, position, ebp - 0xb8, center);
    let length = f64::from(typed_call!(
        FAMILY,
        0x0058_9850,
        super::point::length_2d(e, Ptr::<Point2>::new(ebp - 0xb8))
    ));
    e.mem.set_u32(ebp - 0x40, x87_store32(length));
    e.mem.set_u32(ebp - 0x2c, x87_store32(0.0));
    let request = e.mem.u32(this + CURRENT_REQUEST);
    if typed_call!(
        FAMILY,
        0x0069_e390,
        super::search::first_word_at_94(e, Ptr::new(request))
    ) != 0
    {
        let request = e.mem.u32(this + CURRENT_REQUEST);
        let nodes = typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, Ptr::new(request))
        );
        let avoid = e.call(AVOID_COST, &args![nodes, center]).f64();
        e.mem.set_u32(ebp - 0x2c, x87_store32(avoid));
    }
    if e.mem.u8(this + HAS_GOAL_NODE) != 0 {
        node_center(e, this + GOAL_NODE, ebp - 0xc4);
        let to_goal = ebp - 0x88;
        point_minus(e, position, to_goal, ebp - 0xc4);
        let to_next = ebp - 0x94;
        point_minus(e, position, to_next, center);
        e.call(NORMALIZE, &args![to_goal]);
        e.call(NORMALIZE, &args![to_next]);
        let dot = f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, to_goal, to_next)
        ));
        let turn = x87_mul(x87_sub(1.0, dot), x87_m32(e.mem.u32(ebp - 0x40)));
        e.mem.set_u32(ebp - 0x40, x87_store32(turn));
        let turn = x87_quiet_bits(e.mem.u32(ebp - 0x40));
        let kept = e.call(MAX, &args![turn, x87_store32(0.0)]).f64();
        e.mem.set_u32(ebp - 0x40, x87_store32(kept));
    }
    let cost = x87_add(x87_load32(e.mem.u32(node)), x87_m32(e.mem.u32(ebp - 0x40)));
    let factor = x87_add(x87_load32(e.mem.u32(ebp - 0x2c)), 1.0);
    e.mem
        .set_u32(ebp - 0x40, x87_store32(x87_mul(cost, factor)));
    let cost = x87_mul(
        x87_load32(e.mem.u32(ebp - 0x40)),
        x87_m32(e.mem.u32(ebp - 0x48)),
    );
    e.mem.set_u32(ebp - 0x40, x87_store32(cost));
    let cost = x87_quiet_bits(e.mem.u32(ebp - 0x40));
    let next = ebp - 0x3c;
    let key = typed_call!(
        FAMILY,
        0x006a_94f0,
        super::search::node_key(
            e,
            Ptr::new(this),
            Ptr::new(e.mem.u32(next_navmesh)),
            e.mem.u16(next_triangle)
        )
    );
    match e.call(NODE_FOR_KEY, &args![this, key, cost, next]).u32() {
        0 => {
            let new_node = e.mem.u32(next);
            typed_call!(
                FAMILY,
                0x006a_ac10,
                los_set_node_data(
                    e,
                    Ptr::new(this),
                    Ptr::new(new_node),
                    e.mem.u32(next_navmesh),
                    u32::from(e.mem.u16(next_triangle)),
                )
            );
        }
        1 => {}
        _ => return,
    }
    let new_node = e.mem.u32(next);
    let navmesh = e.mem.u32(node + 8);
    e.mem.set_u32(new_node + 0x1c, navmesh);
    let triangle = e.mem.u16(node + 0xc);
    e.mem.set_u16(new_node + 0x20, triangle);
    e.mem.set_u32(new_node + 0x24, edge);
    e.call(ARRAY_PUSH, &args![connections, next]);
}

// Typed from 006aacb0
/// `NavMeshSearchLOS::GetNodeConnections` (Xbox PDB; `RET 8`: node, connections): from the node's
/// center (`006a6eb0`), for each of the triangle's three edges with a matching edge
/// (`GetMatchingEdge_ov3`) whose extra info is not of type 1 and whose navmesh the LOS map covers
/// (`006e2050`, checked on a change of navmesh): door triangles and flag 0x10 triangles as in
/// `006aa000`; with a range (`00979260`, not 0) the next triangle's center must be within it of the
/// request's point (`006ab150`; squared distance not above the range squared). The cost is the
/// step's length (turned by `1 - dot` of the directions to the goal and to the next center when
/// there is a goal node, kept non-negative by `00404010`) plus the node's cost, times one plus the
/// avoid nodes' cost, times the door factor; the node for the key (`006a7e00`; a new one through
/// `006aac10`) gets the link and is appended. Returns true (`thiscall(this, node, connections)`).
pub fn los_get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, connections: Ptr) -> bool {
    let base = this.addr();
    let node = node.addr();
    e.with_stack(0xe4, |e, locals| {
        let ebp = locals.addr() + 0xe4;
        node_center(e, node + 8, ebp - 0x18);
        let mut edge = 0i32;
        while edge < 3 {
            los_connection(e, base, ebp, node, connections.addr(), edge as u32);
            edge = edge.wrapping_add(1);
        }
        true
    })
}

// Typed from 006ab180
/// `NavMeshSearchLOS::IsGoalNode` (Xbox PDB; `RET 4`): the node's LOS score (`006ab3b0` with its
/// navmesh's key `0084e3a0` and triangle). A negative score is a goal unless the node's center is,
/// horizontally (`00595c80`), farther than the request's distance (`00644a50`, squared) from one
/// of the request's points (`006ab360`, elements `006a1440`); then it is the first ignored goal
/// (when none is kept yet) and not a goal. A score other than 0x7F makes the node the last valid
/// one; with 0x7F and no last valid node, a node other than the start becomes the closest node
/// when its squared distance to the map's center (`006ab380`) is below the kept one. Those cases
/// are not goals (`thiscall(this, node)`).
pub fn los_is_goal_node(e: &mut Engine, this: Ptr, node: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(0x60, |e, locals| {
        let ebp = locals.addr() + 0x60;
        let navmesh = e.mem.u32(node.addr() + 8);
        let triangle = u32::from(e.mem.u16(node.addr() + 0xc));
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, navmesh));
        let map = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + LOS_MAP)
        );
        let score = typed_call!(
            FAMILY,
            0x006a_b3b0,
            los_score(e, Ptr::new(map), key, triangle)
        );
        e.mem.set_u8(ebp - 1, score);
        if (e.mem.u8(ebp - 1) as i8) < 0 {
            let request = e.mem.u32(base + CURRENT_REQUEST);
            let points = typed_call!(
                FAMILY,
                0x006a_b360,
                super::point::member_b4(e, Ptr::new(request))
            )
            .addr();
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, points)) {
                let center = ebp - 0x24;
                node_center(e, node.addr() + 8, center);
                let point = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(points), index)
                );
                point_minus(e, center, ebp - 0x18, point);
                let horizontal = f64::from(typed_call!(
                    FAMILY,
                    0x0059_5c80,
                    super::point::length_xy_squared(e, Ptr::<NiPoint3>::new(ebp - 0x18))
                ));
                let request = e.mem.u32(base + CURRENT_REQUEST);
                let first = f64::from(typed_call!(
                    forms::FAMILY,
                    0x0064_4a50,
                    forms::combat_formulas::dodge_during_attack_mult(e, request)
                ));
                let request = e.mem.u32(base + CURRENT_REQUEST);
                let second = f64::from(typed_call!(
                    forms::FAMILY,
                    0x0064_4a50,
                    forms::combat_formulas::dodge_during_attack_mult(e, request)
                ));
                if x87_mul(second, first) > horizontal {
                    if e.mem.u32(base + FIRST_IGNORED_GOAL) == 0 {
                        e.mem.set_u32(base + FIRST_IGNORED_GOAL, node.addr());
                    }
                    return false;
                }
                index = index.wrapping_add(1);
            }
            return true;
        }
        if e.mem.u8(ebp - 1) != NO_SCORE {
            e.mem.set_u32(base + LAST_VALID_NODE, node.addr());
            return false;
        }
        if e.mem.u32(base + LAST_VALID_NODE) != 0 {
            return false;
        }
        let data = e.call(PLUS_EIGHT, &args![node]).u32();
        if e.mem.u16(data + 4) == e.mem.u16(base + START_NODE + 4) {
            let data = e.call(PLUS_EIGHT, &args![node]).u32();
            if e.mem.u32(data) == e.mem.u32(base + START_NODE) {
                return false;
            }
        }
        let data = e.call(PLUS_EIGHT, &args![node]).u32();
        node_center(e, data, ebp - 0x4c);
        let map = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + LOS_MAP)
        );
        typed_call!(
            FAMILY,
            0x006a_b380,
            super::point::copy_member_point(e, Ptr::new(map), Ptr::<NiPoint3>::new(ebp - 0x40))
        );
        point_minus(e, ebp - 0x40, ebp - 0x30, ebp - 0x4c);
        let squared = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(ebp - 0x30))
        ));
        e.mem.set_u32(ebp - 0x34, x87_store32(squared));
        let closest = x87_load32(e.mem.u32(base + CLOSEST_NODE_DISTANCE_SQUARED));
        if closest > x87_load32(e.mem.u32(ebp - 0x34)) {
            e.mem.set_u32(base + CLOSEST_NODE, node.addr());
            let squared = x87_quiet_bits(e.mem.u32(ebp - 0x34));
            e.mem.set_u32(base + CLOSEST_NODE_DISTANCE_SQUARED, squared);
        }
        false
    })
}
