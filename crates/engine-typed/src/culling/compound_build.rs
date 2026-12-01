//! Building a compound frustum's program, as the shadow scene node does for each portal it looks
//! through each frame: the group operations (`00c47a00`, `StartGroupUnion` `00c47a70`, `EndGroup`
//! `00c47ae0`), another frustum appended (`AddCompoundFrustum` `00c48800`), the list shifted and
//! wrapped in a group (`00c48a10`, `00c48b90`, `00c48ca0`), its tests counted (`00c48fe0`), its
//! empty groups taken out (`RemoveEmptyGroups` `00c49700`), its groups checked (`00c49f10`); and the
//! two plane set tests the program runs for each object (`00c4a6e0`, `00c4a790`).
//!
//! The arrays grow through the family's own `BSSimpleArray` functions ([`super::compound_arrays`]).
//! Everything here is integer work except the bound tests, which ask `NiBound::WhichSide`
//! (`004b6100`, this family's).

use super::layout::{BSCompoundFrustum, NiBound, NiFrustumPlanes, NiPlane};
use super::{bound, compound_arrays, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The operation codes: a group intersection, union and end; a portal's and an occluder's test (the
/// plane set's index is the next entry's word).
const OP_GROUP_INTERSECTION: i32 = 4;
const OP_GROUP_UNION: i32 = 5;
const OP_GROUP_END: i32 = 6;
const OP_PORTAL: i32 = 7;
const OP_OCCLUSION: i32 = 8;
/// An operation is 12 bytes (its code first), a plane set 0x64 (its active planes at +0x60).
const OP_SIZE: u32 = 12;
const PLANES_SIZE: u32 = 0x64;
const ACTIVE_PLANES: u32 = 0x60;
/// The frustum's two arrays (`kPlanes` at +4, `kFunctionOperators` at +0x14): the buffer (+4) and the
/// reserved size (+0xc) of each.
const PLANES_ARRAY: u32 = 4;
const OPS_ARRAY: u32 = 0x14;
const ARRAY_BUFFER: u32 = 4;
const ARRAY_RESERVED: u32 = 0xc;
/// `bPrethreaded` (+0), `iFreePlane` (+0x24), `iFreeOp` (+0x28).
const PRETHREADED: u32 = 0;
const FREE_PLANE: u32 = 0x24;
const FREE_OP: u32 = 0x28;
/// The imported `DebugBreak`.
const DEBUG_BREAK: u32 = 0x00fd_f0c8;

type Frustum = Ptr<BSCompoundFrustum>;

fn free_op(e: &Engine, this: u32) -> i32 {
    e.mem.i32(this + FREE_OP)
}

fn set_free_op(e: &mut Engine, this: u32, value: i32) {
    e.mem.set_i32(this + FREE_OP, value);
}

/// The address of operation `index` (the buffer read each time, as the exe does).
fn op_at(e: &Engine, this: u32, index: i32) -> u32 {
    let buffer = e.mem.u32(this + OPS_ARRAY + ARRAY_BUFFER);
    buffer.wrapping_add((index as u32).wrapping_mul(OP_SIZE))
}

fn op(e: &Engine, this: u32, index: i32) -> i32 {
    e.mem.i32(op_at(e, this, index))
}

fn set_op(e: &mut Engine, this: u32, index: i32, value: i32) {
    let at = op_at(e, this, index);
    e.mem.set_i32(at, value);
}

/// The address of plane set `index`.
fn planes_at(e: &Engine, this: u32, index: i32) -> u32 {
    let buffer = e.mem.u32(this + PLANES_ARRAY + ARRAY_BUFFER);
    buffer.wrapping_add((index as u32).wrapping_mul(PLANES_SIZE))
}

/// The operation array grown by `grow` when `count` more would not leave it room
/// (`reserved <= iFreeOp + count`).
fn ensure_op_room(e: &mut Engine, this: u32, count: i32, grow: i32) {
    let reserved = e.mem.i32(this + OPS_ARRAY + ARRAY_RESERVED);
    if reserved <= free_op(e, this).wrapping_add(count) {
        let array = Ptr::new(this + OPS_ARRAY);
        let size = reserved.wrapping_add(grow) as u32;
        typed_call!(
            FAMILY,
            0x00c4_a1e0,
            compound_arrays::ops_set_size(e, array, size, true)
        );
    }
}

/// The plane set array grown the same way against `iFreePlane`.
fn ensure_plane_room(e: &mut Engine, this: u32, count: i32, grow: i32) {
    let reserved = e.mem.i32(this + PLANES_ARRAY + ARRAY_RESERVED);
    let free = e.mem.i32(this + FREE_PLANE);
    if reserved <= free.wrapping_add(count) {
        let array = Ptr::new(this + PLANES_ARRAY);
        let size = reserved.wrapping_add(grow) as u32;
        typed_call!(
            FAMILY,
            0x00c4_a070,
            compound_arrays::planes_set_size(e, array, size, true)
        );
    }
}

/// One operation code appended at `iFreeOp` (room for one made first, ten more at a time).
fn append(e: &mut Engine, this: u32, code: i32) {
    let at = free_op(e, this);
    set_op(e, this, at, code);
    set_free_op(e, this, at.wrapping_add(1));
}

// Typed from 00c47a00
/// The group intersection's start (`thiscall(this)`): an `OP_GROUP_INTERSECTION` appended;
/// `bPrethreaded` is left alone.
pub fn start_group_intersection(e: &mut Engine, this: Frustum) {
    let t = this.addr();
    ensure_op_room(e, t, 1, 10);
    append(e, t, OP_GROUP_INTERSECTION);
}

// Typed from 00c47a70
/// `BSCompoundFrustum::StartGroupUnion` (`thiscall(this)`): `bPrethreaded` cleared, an
/// `OP_GROUP_UNION` appended.
pub fn start_group_union(e: &mut Engine, this: Frustum) {
    let t = this.addr();
    ensure_op_room(e, t, 1, 10);
    e.mem.set_u8(t + PRETHREADED, 0);
    append(e, t, OP_GROUP_UNION);
}

// Typed from 00c47ae0
/// `BSCompoundFrustum::EndGroup` (`thiscall(this)`): `bPrethreaded` cleared, an `OP_GROUP_END`
/// appended.
pub fn end_group(e: &mut Engine, this: Frustum) {
    let t = this.addr();
    ensure_op_room(e, t, 1, 10);
    e.mem.set_u8(t + PRETHREADED, 0);
    append(e, t, OP_GROUP_END);
}

// Typed from 00c48800
/// `BSCompoundFrustum::AddCompoundFrustum` (`thiscall(this, other)`): room made for `other`'s
/// operations and plane sets (one more each, at least 10 and 4 more), `bPrethreaded` cleared, its
/// operation codes and plane sets appended, and the appended tests' plane set indexes moved up by
/// this frustum's plane count (when it has any).
pub fn add_compound_frustum(e: &mut Engine, this: Frustum, other: Frustum) {
    let t = this.addr();
    let o = other.addr();
    let other_ops = free_op(e, o);
    let other_planes = e.mem.i32(o + FREE_PLANE);
    let ops_needed = other_ops.wrapping_add(1);
    ensure_op_room(e, t, ops_needed, ops_needed.max(10));
    let planes_needed = other_planes.wrapping_add(1);
    ensure_plane_room(e, t, planes_needed, planes_needed.max(4));
    e.mem.set_u8(t + PRETHREADED, 0);
    let first_op = free_op(e, t);
    let first_plane = e.mem.i32(t + FREE_PLANE);
    for index in 0..other_ops {
        let code = op(e, o, index);
        set_op(e, t, first_op.wrapping_add(index), code);
    }
    for index in 0..other_planes {
        let from = planes_at(e, o, index);
        let to = planes_at(e, t, first_plane.wrapping_add(index));
        let words = e.mem.bytes(from, PLANES_SIZE);
        e.mem.write(to, &words);
    }
    if first_plane != 0 {
        let end = first_op.wrapping_add(other_ops);
        let mut index = first_op;
        while index < end {
            if (OP_PORTAL..=OP_OCCLUSION).contains(&op(e, t, index)) {
                let set = op(e, t, index + 1).wrapping_add(first_plane);
                set_op(e, t, index + 1, set);
                index += 1;
            }
            index += 1;
        }
    }
    set_free_op(e, t, first_op.wrapping_add(other_ops));
    e.mem
        .set_i32(t + FREE_PLANE, first_plane.wrapping_add(other_planes));
}

// Typed from 00c48a10
/// The operation list shifted (`thiscall(this, count, clear)`): a positive `count` opens a gap of
/// that many at the start (room made first, at least 10 more), the codes moved up from the last,
/// with `clear` the gap's entries from `count - 1` down to 1 zeroed; a negative one takes the first
/// `-count` out (all of them when there are no more). `iFreeOp` follows.
pub fn shift_ops(e: &mut Engine, this: Frustum, count: i32, clear: bool) {
    let t = this.addr();
    if count > 0 {
        ensure_op_room(e, t, count, count.max(10));
        let free = free_op(e, t);
        let mut index = free.wrapping_add(count).wrapping_sub(1);
        while index >= count {
            let code = op(e, t, index - count);
            set_op(e, t, index, code);
            index -= 1;
        }
        if clear {
            while index > 0 {
                set_op(e, t, index, 0);
                index -= 1;
            }
        }
        set_free_op(e, t, free.wrapping_add(count));
    } else if count < 0 {
        let removed = count.wrapping_neg();
        let free = free_op(e, t);
        if free > removed {
            for index in 0..free.wrapping_sub(removed) {
                let code = op(e, t, index + removed);
                set_op(e, t, index, code);
            }
            set_free_op(e, t, free.wrapping_sub(removed));
        } else {
            set_free_op(e, t, 0);
        }
    }
}

/// Whether the group entry 0 opens spans the whole list: from entry 1, the groups opened and closed
/// counted from 1 until the count is back at 0 or the list is used up.
fn first_group_spans_list(e: &Engine, t: u32) -> bool {
    let free = free_op(e, t);
    let mut depth = 1;
    let mut index = 1;
    while depth > 0 && index < free {
        match op(e, t, index) {
            OP_GROUP_INTERSECTION | OP_GROUP_UNION => depth += 1,
            OP_GROUP_END => depth -= 1,
            _ => {}
        }
        index += 1;
    }
    index == free && depth == 0
}

/// The whole list wrapped in a group of `code`, unless entry 0 already opens one that spans it
/// (then the last entry is dropped instead).
fn wrap_in_group(e: &mut Engine, this: Frustum, code: i32) {
    let t = this.addr();
    if op(e, t, 0) == code && first_group_spans_list(e, t) {
        set_free_op(e, t, free_op(e, t).wrapping_sub(1));
        return;
    }
    ensure_op_room(e, t, 1, 10);
    typed_call!(FAMILY, 0x00c4_8a10, shift_ops(e, this, 1, false));
    set_op(e, t, 0, code);
}

// Typed from 00c48b90
/// The list wrapped in a group union (`thiscall(this)`): see [`wrap_in_group`].
pub fn wrap_in_union(e: &mut Engine, this: Frustum) {
    wrap_in_group(e, this, OP_GROUP_UNION);
}

// Typed from 00c48ca0
/// The list wrapped in a group intersection (`thiscall(this)`): see [`wrap_in_group`].
pub fn wrap_in_intersection(e: &mut Engine, this: Frustum) {
    wrap_in_group(e, this, OP_GROUP_INTERSECTION);
}

// Typed from 00c48fe0
/// The number of tests in the list (`thiscall(this)`): the portal and occluder operations, each
/// one's plane set entry passed over.
pub fn count_tests(e: &mut Engine, this: Frustum) -> i32 {
    let t = this.addr();
    let mut count = 0;
    let mut index = 0;
    while index < free_op(e, t) {
        let code = op(e, t, index);
        if code == OP_PORTAL || code == OP_OCCLUSION {
            count += 1;
            index += 1;
        }
        index += 1;
    }
    count
}

/// A group opening code: intersection or union.
fn opens_group(code: i32) -> bool {
    code == OP_GROUP_INTERSECTION || code == OP_GROUP_UNION
}

// Typed from 00c49700
/// `BSCompoundFrustum::RemoveEmptyGroups` (`thiscall(this)`): the list compacted, each group opened
/// and closed at once dropped (one pass: a group left empty by that stays, so `[5, 4, 6, 6, 8, 0]`
/// becomes `[5, 6, 8, 0]`, the outer union kept and the test moved out of it); a kept test takes its
/// plane set entry along. `iFreeOp` and the codes are read again at each step, as the exe does.
pub fn remove_empty_groups(e: &mut Engine, this: Frustum) {
    let t = this.addr();
    let original = free_op(e, t);
    let mut removed = 0;
    let mut index = 0;
    while index < free_op(e, t) {
        while index < free_op(e, t)
            && free_op(e, t) > 0
            && opens_group(op(e, t, index + removed))
            && op(e, t, index + 1 + removed) == OP_GROUP_END
        {
            removed += 2;
            set_free_op(e, t, free_op(e, t) - 2);
        }
        if index + removed < original {
            let code = op(e, t, index + removed);
            set_op(e, t, index, code);
            let code = op(e, t, index);
            if code == OP_PORTAL || code == OP_OCCLUSION {
                let set = op(e, t, index + 1 + removed);
                set_op(e, t, index + 1, set);
                index += 1;
            }
        }
        index += 1;
    }
}

/// `NiBound::WhichSide` of `bound` and plane `plane` of the set: 2 wholly behind it, 1 wholly in
/// front, 0 across.
fn side(e: &mut Engine, bound: Ptr<NiBound>, planes: u32, plane: u32) -> u32 {
    let at = Ptr::<NiPlane>::new(planes + (plane << 4));
    typed_call!(FAMILY, 0x004b_6100, bound::which_side(e, bound, at))
}

/// Plane `plane` of the set made inactive.
fn drop_plane(e: &mut Engine, planes: u32, plane: u32) {
    let mask = e.mem.u32(planes + ACTIVE_PLANES);
    e.mem
        .set_u32(planes + ACTIVE_PLANES, !(1u32 << plane) & mask);
}

// Typed from 00c4a6e0
/// A bound against a portal's plane set (`thiscall(frustum, bound, planes)`, the frustum not read):
/// true unless an active plane has the bound wholly behind it; a plane with it wholly in front is
/// made inactive on the way. A set with no active plane passes. The mask is read at each plane.
pub fn bound_in_planes(
    e: &mut Engine,
    _this: Frustum,
    bound: Ptr<NiBound>,
    planes: Ptr<NiFrustumPlanes>,
) -> bool {
    let p = planes.addr();
    if e.mem.u32(p + ACTIVE_PLANES) == 0 {
        return true;
    }
    for plane in 0..6 {
        if (1u32 << plane) & e.mem.u32(p + ACTIVE_PLANES) == 0 {
            continue;
        }
        match side(e, bound, p, plane) {
            2 => return false,
            1 => drop_plane(e, p, plane),
            _ => {}
        }
    }
    true
}

// Typed from 00c4a790
/// A bound against an occluder's plane set (`thiscall(frustum, bound, planes)`, the frustum not
/// read): false for a set with no active plane; otherwise each active plane with the bound wholly in
/// front is made inactive, and the answer is true at the first that has not.
pub fn bound_past_occluder(
    e: &mut Engine,
    _this: Frustum,
    bound: Ptr<NiBound>,
    planes: Ptr<NiFrustumPlanes>,
) -> bool {
    let p = planes.addr();
    if e.mem.u32(p + ACTIVE_PLANES) == 0 {
        return false;
    }
    for plane in 0..6 {
        if (1u32 << plane) & e.mem.u32(p + ACTIVE_PLANES) == 0 {
            continue;
        }
        if side(e, bound, p, plane) != 1 {
            return true;
        }
        drop_plane(e, p, plane);
    }
    false
}

// Typed from 00c49f10
/// The list's groups checked (`thiscall(this)`): `DebugBreak` for each close past the opens and once
/// more when they are not balanced at the end (a test's plane set entry passed over).
pub fn check_groups(e: &mut Engine, this: Frustum) {
    let t = this.addr();
    let mut depth = 0i32;
    let mut index = 0;
    while index < free_op(e, t) {
        match op(e, t, index) {
            OP_GROUP_INTERSECTION | OP_GROUP_UNION => depth += 1,
            OP_GROUP_END => depth -= 1,
            OP_PORTAL | OP_OCCLUSION => index += 1,
            _ => {}
        }
        if depth < 0 {
            e.call(DEBUG_BREAK, &args![]);
        }
        index += 1;
    }
    if depth != 0 {
        e.call(DEBUG_BREAK, &args![]);
    }
}
