//! `ShadowSceneNode::BuildSharedCompoundFrustum` (`00b5ba80`): the compound frustum a portal's target
//! is culled with, made from the frustums of the two rooms the portal joins (the scene's own for
//! the unbound space), each time the scene node's `OnVisible` looks through a portal and the world
//! pass reaches a shared object. The frustum's own functions are the culling family's
//! ([`crate::culling::compound`], [`crate::culling::compound_build`]); its op list's preparation
//! (`00c49850`) stays a call by address.

use crate::culling::compound_build;
use crate::culling::layout::BSCompoundFrustum;
use crate::culling::{self, compound};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The portal's rooms (+0xfc, +0x100) and its target (+0x104); a room's (and the target's) multi-bound
/// object (+0xac) and a room's frustum (+0xcc). A room's object's word +0xc is a record whose word +8
/// says the room is in view (1).
const PORTAL_FIRST_ROOM: u32 = 0xfc;
const PORTAL_SECOND_ROOM: u32 = 0x100;
const PORTAL_TARGET: u32 = 0x104;
const ROOM_OBJECT: u32 = 0xac;
const ROOM_FRUSTUM: u32 = 0xcc;
/// The scene node's own compound frustum (+0x138), that frustum's `iFreeOp` (+0x160, its +0x28: the
/// same word the early return reads, no operations meaning it culls nothing) and
/// `bVisibleUnboundSpace` (+0x1dc).
const NODE_FRUSTUM: u32 = 0x138;
const NODE_NO_UNBOUND: u32 = 0x160;
const NODE_UNBOUND_VISIBLE: u32 = 0x1dc;
/// A frustum's `iFreeOp` (+0x28): none means it culls nothing.
const FRUSTUM_FREE_OP: u32 = 0x28;
/// `BSCompoundFrustum::PrethreadOpList` (`thiscall(this)`).
const PRETHREAD_OP_LIST: u32 = 0x00c4_9850;

/// One side of the portal: its frustum, whether it is in view, and whether it counts (in view and
/// with a frustum).
struct Side {
    frustum: u32,
    in_view: bool,
    counts: bool,
}

fn side(e: &Engine, node: u32, room: u32) -> Side {
    if room == 0 {
        return Side {
            frustum: node + NODE_FRUSTUM,
            in_view: e.mem.u8(node + NODE_UNBOUND_VISIBLE) != 0,
            counts: e.mem.u32(node + NODE_NO_UNBOUND) == 0,
        };
    }
    let object = e.mem.u32(room + ROOM_OBJECT);
    let record = e.mem.u32(object.wrapping_add(0xc));
    let in_view = e.mem.u32(record.wrapping_add(8)) == 1;
    let frustum = e.mem.u32(room + ROOM_FRUSTUM);
    Side {
        frustum,
        in_view,
        counts: in_view && frustum != 0,
    }
}

// Typed from 00b5ba80
/// `ShadowSceneNode::BuildSharedCompoundFrustum` (`thiscall(this, camera, portal)`): the portal's
/// target's compound frustum set to the camera; unless a room in view has a frustum that culls
/// nothing, the frustums of the rooms that count are added (in a union group when both do), then the
/// frustum's empty groups go and its op list is prepared.
pub fn build_shared_compound_frustum(e: &mut Engine, this: Ptr, camera: u32, portal: u32) {
    let node = this.addr();
    let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
    let frustum = Ptr::<BSCompoundFrustum>::new(e.mem.u32(target.wrapping_add(ROOM_OBJECT)));
    let first = side(e, node, e.mem.u32(portal.wrapping_add(PORTAL_FIRST_ROOM)));
    let second = side(e, node, e.mem.u32(portal.wrapping_add(PORTAL_SECOND_ROOM)));
    typed_call!(
        culling::FAMILY,
        0x00c4_7980,
        compound::set_camera(e, frustum, camera)
    );
    for s in [&first, &second] {
        if s.in_view && e.mem.u32(s.frustum.wrapping_add(FRUSTUM_FREE_OP)) == 0 {
            return;
        }
    }
    let add = |e: &mut Engine, from: u32| {
        typed_call!(
            culling::FAMILY,
            0x00c4_8800,
            compound_build::add_compound_frustum(e, frustum, Ptr::new(from))
        );
    };
    match (first.counts, second.counts) {
        (true, true) => {
            typed_call!(
                culling::FAMILY,
                0x00c4_7a70,
                compound_build::start_group_union(e, frustum)
            );
            add(e, first.frustum);
            add(e, second.frustum);
            typed_call!(
                culling::FAMILY,
                0x00c4_7ae0,
                compound_build::end_group(e, frustum)
            );
        }
        (true, false) => add(e, first.frustum),
        (false, true) => add(e, second.frustum),
        (false, false) => {}
    }
    typed_call!(
        culling::FAMILY,
        0x00c4_9700,
        compound_build::remove_empty_groups(e, frustum)
    );
    e.call(PRETHREAD_OP_LIST, &args![frustum]);
}
