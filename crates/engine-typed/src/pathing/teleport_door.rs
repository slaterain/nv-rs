//! `TeleportDoorSearch` and its `AStarSearch<ParentSpaceNode,TeleportLink>` base (the
//! `teleportdoorsearch` unit of `fallout shared/pathfinding`): the constructors and destructors of
//! the search, its node pool, its node hash and its bucketed open list, the scrap node array and
//! its `SetSize`, the node find-or-make, the start node, the path writer, the search loop and its
//! run, the goal test, the connection gathering over a worldspace's or cell's doors, `BuildNodePath`
//! and the four scalar deleting destructors.
//!
//! The one float chain (a door step's cost in `GetNodeConnections`) is written once over [`Real`]
//! and runs at the running thread's precision, the sum stored to a float as the exe's `FSTP dword`
//! rounds it; the estimates the open list sorts by come from the typed [`search::sort_key`].

use super::layout::{
    AStarQueue, AStarQueueImage, NodeSlots, NodeSlotsImage, PathingLocation, PathingLocationImage,
    SimpleArray, SimpleArrayImage, SortNode,
};
use super::{double_global, float, float_global, real, FAMILY};
use crate::archives;
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::native::{float_precision, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::{args, typed_call, Engine};

image! {
    /// `AStarNode<ParentSpaceNode,TeleportLink>` (Xbox PDB), 0x38 bytes: the cost and the
    /// heuristic, the parent-space data (a worldspace flag byte, the worldspace, the cell), the
    /// teleport link (the door and its destination's position), the parent, the open-list links,
    /// the hash key and the hash chain.
    pub struct DoorNode / DoorNodeImage: 0x38 {
        0x00 cost: f32,
        0x04 estimate: f32,
        0x08 worldspace_flag: u8,
        0x09 pad: [u8; 3],
        0x0c worldspace: u32,
        0x10 cell: u32,
        0x14 door: u32,
        0x18 position: Inline<NiPoint3> = NiPoint3Image,
        0x24 parent: u32,
        0x28 pprev: u32,
        0x2c next: u32,
        0x30 key: u32,
        0x34 hash_next: u32,
    }

    /// `TeleportDoorSearch` (Xbox PDB), 0x20B8 bytes: the `AStarSearch` base (the vtable, the node
    /// pool, the node hash, the open list, the best, current and last-added nodes, the time-sliced
    /// byte), then the start's space data and `PathingLocation`, the goal's space data, the mode,
    /// the cost limit, the actor, the door array and the lock mode.
    pub struct TeleportDoorSearch / TeleportDoorSearchImage: 0x20b8 {
        0x0000 vtable: u32,
        0x0004 pool: [u32; 4],
        0x0014 hash: Inline<NodeSlots> = NodeSlotsImage,
        0x1ff4 queue: Inline<AStarQueue> = AStarQueueImage,
        0x2048 best_node: u32,
        0x204c current_node: u32,
        0x2050 last_added: u32,
        0x2054 time_sliced: u8,
        0x2055 pad: [u8; 3],
        0x2058 start_flag: u8,
        0x2059 pad2: [u8; 3],
        0x205c start_worldspace: u32,
        0x2060 start_cell: u32,
        0x2064 start_location: Inline<PathingLocation> = PathingLocationImage,
        0x208c goal_flag: u8,
        0x208d pad3: [u8; 3],
        0x2090 goal_worldspace: u32,
        0x2094 goal_cell: u32,
        0x2098 mode: u32,
        0x209c cost_limit: f32,
        0x20a0 actor: u32,
        0x20a4 doors: Inline<SimpleArray> = SimpleArrayImage,
        0x20b4 lock_mode: u32,
    }
}

/// The vtables the constructors and destructors install.
const ARRAY_VTABLE: u32 = 0x0106_d930;
const NODE_ARRAY_VTABLE: u32 = 0x0106_d91c;
const A_STAR_VTABLE: u32 = 0x0106_d90c;
const SEARCH_VTABLE: u32 = 0x0106_d8fc;

/// Callees by address.
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const POOL_CONSTRUCT: u32 = 0x00aa_5410;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const HASH_SLOT: u32 = 0x0099_6840;
const REALLOC: u32 = 0x009f_6540;
const DESTROY_TAIL: u32 = 0x0072_ba80;
const POINTS_SET_SIZE: u32 = 0x006a_8890;
const TABLE_DTOR: u32 = 0x0048_3710;
const POOL_DTOR: u32 = 0x0098_2610;
const DOORS_CTOR: u32 = 0x005e_04c0;
const DOORS_DTOR: u32 = 0x005e_04f0;
const LOCATION_DTOR: u32 = 0x004f_f7e0;
const MAP_DATA: u32 = 0x0058_6400;
const CURRENT_THREAD: u32 = 0x0040_fc90;
const YIELD: u32 = 0x0040_fca0;
const LOCATION_POINT: u32 = 0x005c_3420;
const WORLDSPACE_DOORS: u32 = 0x0058_8270;
const FORM_FLAG_800: u32 = 0x0044_0da0;
const WORD_AT_8: u32 = 0x0044_ddc0;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const TELEPORT_DATA: u32 = 0x0056_8e50;
const TELEPORT_WORLDSPACE: u32 = 0x0043_a320;
const TELEPORT_CELL: u32 = 0x0043_a2b0;
const LOCK_CTOR: u32 = 0x0050_1d20;
const LOCK_CAN_UNLOCK: u32 = 0x0050_2450;
const LOCK_DTOR: u32 = 0x0050_1e50;
const WORD_AT_20: u32 = 0x007a_f430;
const MINIMAL_USE: u32 = 0x0051_8000;
const NODE_HAS_POSITION: u32 = 0x0059_bb30;
const LINK_POSITION: u32 = 0x0071_7e50;
const NEIGHBOURS_PUSH: u32 = 0x007c_b2e0;
const FREE_BLOCK: u32 = 0x0040_1030;

/// The `double` 0.0 (`01012060`).
const ZERO: u32 = 0x0101_2060;
/// The float `409600.0` (`0106c238`): the extra cost of a locked or minimal-use door.
const DOOR_PENALTY: u32 = 0x0106_c238;
/// The door reference's virtual slot +0x1F4: its position.
const REFERENCE_POSITION_SLOT: u32 = 0x1f4;

/// The door's destination worldspace (`0043a320` on its teleport data, `00568e50`).
fn teleport_worldspace(e: &mut Engine, door: u32) -> u32 {
    let data = e.call(TELEPORT_DATA, &args![door]).u32();
    e.call(TELEPORT_WORLDSPACE, &args![data]).u32()
}

/// The door's destination cell (`0043a2b0` on its teleport data).
fn teleport_cell(e: &mut Engine, door: u32) -> u32 {
    let data = e.call(TELEPORT_DATA, &args![door]).u32();
    e.call(TELEPORT_CELL, &args![data]).u32()
}

/// The open list of `search`.
#[inline(always)]
fn queue_of(this: Ptr) -> Ptr {
    Ptr::new(this.addr() + TeleportDoorSearch::queue.off)
}

// Typed from 006f4640
/// The `BSSimpleArray<AStarNode<ParentSpaceNode,TeleportLink>*>` base destructor: the vtable
/// `0106d930`, then the buffer released (`008454f0` with 1) (`thiscall(this)`).
pub fn simple_array_node_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006f4320
/// The node pool's constructor: `00aa5410` with `0x7000` (`thiscall(this) -> this`).
pub fn node_pool_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(POOL_CONSTRUCT, &args![this, 0x7000u32]);
    this
}

// Typed from 006f4880
/// The node array's base constructor: the vtable `0106d930`, then `006b3eb0` with two zero words
/// (`thiscall(this) -> this`).
pub fn node_array_base_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006f47f0
/// The search node's constructor: both floats 0.0, the member at +0x14 constructed (`006d5320`),
/// the parent, links, key and chain null (`thiscall(this) -> this`).
pub fn search_node_new(e: &mut Engine, this: Ptr) -> Ptr {
    let node = this.cast::<DoorNode>();
    e.set(node, DoorNode::cost, 0.0);
    e.set(node, DoorNode::estimate, 0.0);
    typed_call!(
        FAMILY,
        0x006d_5320,
        super::location::world_location_new(e, Ptr::new(this.addr() + DoorNode::door.off))
    );
    for field in [
        DoorNode::parent,
        DoorNode::pprev,
        DoorNode::next,
        DoorNode::key,
        DoorNode::hash_next,
    ] {
        e.set(node, field, 0);
    }
    this
}

// Typed from 006f4340
/// A new search node from the pool: 0x38 bytes from `006a1f90`, constructed (`006f47f0`); null
/// when the pool gives none (`thiscall(this) -> node`).
pub fn pool_node_new(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(FAMILY, 0x006a_1f90, super::search::scrap_new(e, 0x38, this));
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x006f_47f0, search_node_new(e, Ptr::new(block))).addr()
}

// Typed from 006f4430
/// Takes `node` off its open-list bucket: the word its `pprev` points at takes its `next`, the
/// next node's `pprev` takes its `pprev`; both links cleared. `this` is not read
/// (`thiscall(this, node)`).
pub fn open_list_remove(e: &mut Engine, _this: Ptr, node: u32) {
    let node = Ptr::<DoorNode>::new(node);
    let pprev = e.get(node, DoorNode::pprev);
    if pprev != 0 {
        let next = e.get(node, DoorNode::next);
        e.mem.set_u32(pprev, next);
    }
    let next = e.get(node, DoorNode::next);
    if next != 0 {
        let pprev = e.get(node, DoorNode::pprev);
        e.mem.set_u32(next + DoorNode::pprev.off, pprev);
    }
    e.set(node, DoorNode::pprev, 0);
    e.set(node, DoorNode::next, 0);
}

// Typed from 006f4390
/// Puts `node` into its open-list bucket, after every node whose estimate (`006b9710`, kept as a
/// `double`) is below the new node's (`thiscall(this, node)`).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: not above, including unordered.
pub fn open_list_insert(e: &mut Engine, this: Ptr, node: u32) {
    let bucket = typed_call!(
        FAMILY,
        0x006f_4790,
        super::search::scaled_cost(e, this, Ptr::<SortNode>::new(node))
    );
    let mut slot = this
        .addr()
        .wrapping_add(bucket.wrapping_mul(4))
        .wrapping_add(4);
    while e.mem.u32(slot) != 0 {
        let current = f64::from(typed_call!(
            FAMILY,
            0x006b_9710,
            super::search::sort_key(e, Ptr::<SortNode>::new(e.mem.u32(slot)))
        ));
        let estimate = f64::from(typed_call!(
            FAMILY,
            0x006b_9710,
            super::search::sort_key(e, Ptr::<SortNode>::new(node))
        ));
        if !(estimate > current) {
            break;
        }
        slot = e.mem.u32(slot) + DoorNode::next.off;
    }
    if e.mem.u32(slot) != 0 {
        let next = e.mem.u32(slot);
        e.mem
            .set_u32(next + DoorNode::pprev.off, node + DoorNode::next.off);
    }
    let next = e.mem.u32(slot);
    e.mem.set_u32(node + DoorNode::next.off, next);
    e.mem.set_u32(node + DoorNode::pprev.off, slot);
    e.mem.set_u32(slot, node);
}

// Typed from 006f46f0
/// Takes the first node of the first non-empty bucket of the 20 (`thiscall(this) -> node`); null
/// when all are empty.
pub fn open_list_pop(e: &mut Engine, this: Ptr) -> u32 {
    for index in 0..0x14u32 {
        let slot = this.addr() + 4 * index + 4;
        if e.mem.u32(slot) == 0 {
            continue;
        }
        let node = e.mem.u32(slot);
        let next = e.mem.u32(node + DoorNode::next.off);
        if next != 0 {
            e.mem.set_u32(next + DoorNode::pprev.off, slot);
            let next = e.mem.u32(e.mem.u32(slot) + DoorNode::next.off);
            e.mem.set_u32(slot, next);
        } else {
            e.mem.set_u32(slot, 0);
        }
        e.mem.set_u32(node + DoorNode::pprev.off, 0);
        e.mem.set_u32(node + DoorNode::next.off, 0);
        return node;
    }
    0
}

// Typed from 006f45c0
/// The node array's constructor: the base (`006f4880`), the vtable `0106d91c`, the thread's scrap
/// heap (`00401020`'s memory manager, `00aa42e0`) at +0x10, then `006b3eb0` with two zero words
/// (`thiscall(this) -> this`).
pub fn scrap_node_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006f_4880, node_array_base_new(e, this));
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006f4690
/// The node array's destructor: the vtable `0106d91c`, the buffer released (`008454f0` with 1),
/// then the base destructor (`006f4640`) (`thiscall(this)`).
pub fn scrap_node_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    typed_call!(FAMILY, 0x006f_4640, simple_array_node_dtor(e, this));
}

// Typed from 006f4480
/// `BSSimpleArray::SetSize` for 16-byte elements (`thiscall(this, size, shrink)`, `RET 8`): size 0
/// releases (`008454f0` with `shrink`); a size beyond the capacity allocates (vtable slot +4) or
/// reallocates (`009f6540`) and builds the new elements (`006dbcf0`); a smaller size destroys the
/// tail (`0072ba80`) and, with `shrink` and a size at most a quarter of the capacity, reallocates
/// to it; otherwise the new elements are built.
pub fn node_array_set_size(e: &mut Engine, this: Ptr, size: u32, shrink: bool) {
    let array = this.cast::<SimpleArray>();
    if size == 0 {
        e.call(ARRAY_RELEASE, &args![this, u32::from(shrink)]);
        return;
    }
    if size > e.get(array, SimpleArray::capacity) {
        if e.get(array, SimpleArray::capacity) == 0 {
            let data = e.vcall(this.addr(), 4, &args![size]).u32();
            e.set(array, SimpleArray::data, data);
            e.set(array, SimpleArray::capacity, size);
        } else {
            let current = e.get(array, SimpleArray::size);
            e.call(REALLOC, &args![this, size, current]);
            e.set(array, SimpleArray::capacity, size);
        }
        let current = e.get(array, SimpleArray::size);
        let start = (current << 4).wrapping_add(e.get(array, SimpleArray::data));
        typed_call!(
            FAMILY,
            0x006d_bcf0,
            super::search::construct_16s(e, this, start, size.wrapping_sub(current))
        );
        e.set(array, SimpleArray::size, size);
    } else if size < e.get(array, SimpleArray::size) {
        let current = e.get(array, SimpleArray::size);
        let start = (size << 4).wrapping_add(e.get(array, SimpleArray::data));
        e.call(
            DESTROY_TAIL,
            &args![this, start, current.wrapping_sub(size)],
        );
        e.set(array, SimpleArray::size, size);
        if shrink && size <= e.get(array, SimpleArray::capacity) >> 2 {
            e.call(REALLOC, &args![this, size, size]);
            e.set(array, SimpleArray::capacity, size);
        }
    } else {
        let current = e.get(array, SimpleArray::size);
        let start = (current << 4).wrapping_add(e.get(array, SimpleArray::data));
        typed_call!(
            FAMILY,
            0x006d_bcf0,
            super::search::construct_16s(e, this, start, size.wrapping_sub(current))
        );
        e.set(array, SimpleArray::size, size);
    }
}

// Typed from 006f3e30
/// Finds or makes the node for `key` (`thiscall(this, key, cost, &node)`, `RET 0xC`): in the key's
/// hash chain (`00996840` answers the slot), a node with the key answers 1 when `cost` is below its
/// cost (it is taken off the open list and given the cost) and 2 otherwise. Without one, a new node
/// from the pool gets the key and cost, goes to the front of the chain, and 0 is answered. The
/// node goes to `*node` in cases 0 and 1.
pub fn find_or_make_node(e: &mut Engine, this: Ptr, key: u32, cost: f32, out: Ptr) -> u32 {
    let index = e
        .call(
            HASH_SLOT,
            &args![this.addr() + TeleportDoorSearch::hash.off, key],
        )
        .u32();
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(TeleportDoorSearch::hash.off);
    let mut node = e.mem.u32(slot);
    while node != 0 {
        let at = Ptr::<DoorNode>::new(node);
        if e.get(at, DoorNode::key) == key {
            if cost < e.get(at, DoorNode::cost) {
                e.mem.set_u32(out.addr(), node);
                let found = e.mem.u32(out.addr());
                typed_call!(
                    FAMILY,
                    0x006f_4430,
                    open_list_remove(e, queue_of(this), found)
                );
                let found = e.mem.u32(out.addr());
                e.set(Ptr::<DoorNode>::new(found), DoorNode::cost, cost);
                return 1;
            }
            return 2;
        }
        node = e.mem.u32(node + DoorNode::hash_next.off);
    }
    let created = typed_call!(
        FAMILY,
        0x006f_4340,
        pool_node_new(e, Ptr::new(this.addr() + TeleportDoorSearch::pool.off))
    );
    e.mem.set_u32(out.addr(), created);
    let at = Ptr::<DoorNode>::new(created);
    e.set(at, DoorNode::key, key);
    e.set(at, DoorNode::cost, cost);
    let first = e.mem.u32(slot);
    e.set(at, DoorNode::hash_next, first);
    e.mem.set_u32(slot, created);
    0
}

// Typed from 006f3d00
/// Adds the start node for `key` (`thiscall(this, key, &space data, estimate)`, `RET 0xC`): a new
/// node (cost 0) gets the estimate and the 3 words of space data, goes into the open list and
/// becomes the last added; an existing cheaper one is answered as it is; otherwise null.
pub fn add_start_node(e: &mut Engine, this: Ptr, key: u32, data: Ptr, estimate: f32) -> u32 {
    let search = this.addr();
    e.with_stack(4, |e, node_out| {
        let result = typed_call!(
            FAMILY,
            0x006f_3e30,
            find_or_make_node(e, this, key, 0.0, node_out)
        );
        let node = e.mem.u32(node_out.addr());
        match result {
            0 => {
                let at = Ptr::<DoorNode>::new(node);
                e.set(at, DoorNode::estimate, estimate);
                for i in 0..3 {
                    let value = e.mem.u32(data.addr() + 4 * i);
                    e.mem.set_u32(node + 8 + 4 * i, value);
                }
                typed_call!(
                    FAMILY,
                    0x006f_4390,
                    open_list_insert(e, queue_of(this), node)
                );
                e.mem
                    .set_u32(search + TeleportDoorSearch::last_added.off, node);
                node
            }
            1 => node,
            _ => 0,
        }
    })
}

// Typed from 006f4230
/// Writes the path ending at `node` (`thiscall(this, node, points, links)`, `RET 0xC`): false
/// without a node. The point array is sized to the number of nodes up the parent chain (`006a8890`
/// with 1) and the link array to one less (`006f4480` with 1); walking from `node` up, each node's
/// position (+8, 3 words) goes to its point (`006a1440`, last first) and, but for the first node,
/// its 4 words at +0x14 to the link before it (`00558dd0`). True.
pub fn write_node_path(e: &mut Engine, _this: Ptr, node: u32, points: Ptr, links: Ptr) -> bool {
    if node == 0 {
        return false;
    }
    let mut count = 0u32;
    let mut current = node;
    while current != 0 {
        count = count.wrapping_add(1);
        current = e.mem.u32(current + DoorNode::parent.off);
    }
    e.call(POINTS_SET_SIZE, &args![points, count, 1u32]);
    typed_call!(
        FAMILY,
        0x006f_4480,
        node_array_set_size(e, links, count.wrapping_sub(1), true)
    );
    let mut current = node;
    let mut index = count.wrapping_sub(1);
    while current != 0 {
        let point = typed_call!(
            FAMILY,
            0x006a_1440,
            super::navmesh::entry_12(e, points.cast(), index)
        );
        for i in 0..3 {
            let value = e.mem.u32(current + 8 + 4 * i);
            e.mem.set_u32(point + 4 * i, value);
        }
        if index as i32 > 0 {
            let link = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, links.cast(), index.wrapping_sub(1))
            )
            .addr();
            for i in 0..4 {
                let value = e.mem.u32(current + 0x14 + 4 * i);
                e.mem.set_u32(link + 4 * i, value);
            }
        }
        current = e.mem.u32(current + DoorNode::parent.off);
        index = index.wrapping_sub(1);
    }
    true
}

// Typed from 006f3bd0
/// `AStarSearch<ParentSpaceNode,TeleportLink>::AStarSearch` (Xbox PDB): the vtable `0106d90c`, the
/// node pool (`006f4320`), the hash (`006b3de0`) and the open list (`006b9470`) constructed; best,
/// current and last added nodes null, not time-sliced (`thiscall(this) -> this`).
pub fn a_star_base_new(e: &mut Engine, this: Ptr) -> Ptr {
    let search = this.cast::<TeleportDoorSearch>();
    e.set(search, TeleportDoorSearch::vtable, A_STAR_VTABLE);
    typed_call!(
        FAMILY,
        0x006f_4320,
        node_pool_new(e, Ptr::new(this.addr() + TeleportDoorSearch::pool.off))
    );
    typed_call!(
        FAMILY,
        0x006b_3de0,
        super::search::slots_new(e, Ptr::new(this.addr() + TeleportDoorSearch::hash.off))
    );
    typed_call!(
        FAMILY,
        0x006b_9470,
        super::search::queue_new(e, search.at(TeleportDoorSearch::queue))
    );
    e.set(search, TeleportDoorSearch::best_node, 0);
    e.set(search, TeleportDoorSearch::current_node, 0);
    e.set(search, TeleportDoorSearch::last_added, 0);
    e.set(search, TeleportDoorSearch::time_sliced, 0u8);
    this
}

// Typed from 006f3c80
/// The `AStarSearch` destructor: the vtable `0106d90c`, the open list and the hash destroyed
/// (`00483710` each), then the node pool (`00982610`) (`thiscall(this)`).
pub fn a_star_base_dtor(e: &mut Engine, this: Ptr) {
    let search = this.cast::<TeleportDoorSearch>();
    e.set(search, TeleportDoorSearch::vtable, A_STAR_VTABLE);
    e.call(
        TABLE_DTOR,
        &args![this.addr() + TeleportDoorSearch::queue.off],
    );
    e.call(
        TABLE_DTOR,
        &args![this.addr() + TeleportDoorSearch::hash.off],
    );
    e.call(
        POOL_DTOR,
        &args![this.addr() + TeleportDoorSearch::pool.off],
    );
}

// Typed from 006f33b0
/// `TeleportDoorSearch::TeleportDoorSearch` (Xbox PDB): the `AStarSearch` base, the class's vtable
/// `0106d8fc`, the start `PathingLocation` (`006dcbb0`) and the door array (`005e04c0`) constructed
/// (`thiscall(this) -> this`).
pub fn teleport_door_search_new(e: &mut Engine, this: Ptr) -> Ptr {
    let search = this.cast::<TeleportDoorSearch>();
    typed_call!(FAMILY, 0x006f_3bd0, a_star_base_new(e, this));
    e.set(search, TeleportDoorSearch::vtable, SEARCH_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, search.at(TeleportDoorSearch::start_location))
    );
    e.call(
        DOORS_CTOR,
        &args![this.addr() + TeleportDoorSearch::doors.off],
    );
    this
}

// Typed from 006f3460
/// `TeleportDoorSearch::~TeleportDoorSearch` (Xbox PDB): the class's vtable, the door array
/// (`005e04f0`) and the start location (`004ff7e0`) destroyed, then the `AStarSearch` destructor
/// (`thiscall(this)`).
pub fn teleport_door_search_dtor(e: &mut Engine, this: Ptr) {
    let search = this.cast::<TeleportDoorSearch>();
    e.set(search, TeleportDoorSearch::vtable, SEARCH_VTABLE);
    e.call(
        DOORS_DTOR,
        &args![this.addr() + TeleportDoorSearch::doors.off],
    );
    e.call(
        LOCATION_DTOR,
        &args![this.addr() + TeleportDoorSearch::start_location.off],
    );
    typed_call!(FAMILY, 0x006f_3c80, a_star_base_dtor(e, this));
}

// Typed from 006f3b00
/// `TeleportDoorSearch::IsGoalNode` (Xbox PDB; `RET 4`): in mode 3, any worldspace node whose
/// worldspace has map data (`00586400`) with both of its first two words set; otherwise a node with
/// the goal's worldspace flag, cell and worldspace (`thiscall(this, node) -> bool`).
pub fn is_goal_node(e: &mut Engine, this: Ptr, node: u32) -> bool {
    let search = this.cast::<TeleportDoorSearch>();
    let node = Ptr::<DoorNode>::new(node);
    if e.get(search, TeleportDoorSearch::mode) == 3 {
        let worldspace = e.get(node, DoorNode::worldspace);
        let map_data = if worldspace != 0 {
            e.call(MAP_DATA, &args![worldspace]).u32()
        } else {
            0
        };
        return e.get(node, DoorNode::worldspace_flag) != 0
            && map_data != 0
            && e.mem.u32(map_data) != 0
            && e.mem.u32(map_data + 4) != 0;
    }
    e.get(node, DoorNode::worldspace_flag) == e.get(search, TeleportDoorSearch::goal_flag)
        && e.get(node, DoorNode::cell) == e.get(search, TeleportDoorSearch::goal_cell)
        && e.get(node, DoorNode::worldspace) == e.get(search, TeleportDoorSearch::goal_worldspace)
}

// Typed from 006f3d90
/// `AStarSearch<ParentSpaceNode,TeleportLink>::Search` (`thiscall(this, points, links, partial)`,
/// `RET 0xC`): the tasklet manager (vtable +0xC with `0040fc90`'s answer) sets the time-sliced byte;
/// the search runs (`006f3fb0`). A goal node answers true; without one, with `partial` the best node
/// is used, answering false. The path to the node used, if any, is written (`006f4230`).
pub fn search_run(e: &mut Engine, this: Ptr, points: Ptr, links: Ptr, partial: bool) -> bool {
    let search = this.cast::<TeleportDoorSearch>();
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    let thread = e.call(CURRENT_THREAD, &args![]).u32();
    let sliced = e.vcall(manager, 0xc, &args![thread]).u8();
    e.set(search, TeleportDoorSearch::time_sliced, sliced);
    let found = typed_call!(FAMILY, 0x006f_3fb0, search_loop(e, this));
    let (result, node) = if found != 0 {
        (true, found)
    } else if partial {
        (false, e.get(search, TeleportDoorSearch::best_node))
    } else {
        (false, 0)
    };
    if node != 0 {
        typed_call!(
            FAMILY,
            0x006f_4230,
            write_node_path(e, this, node, points, links)
        );
    }
    result
}

// Typed from 006f3fb0
/// The search loop: nodes come off the open list cheapest first; a goal node (vtable +8) becomes
/// the best and is answered. Otherwise its neighbours (vtable +4 into a local node array) are taken
/// off the open list; one that is the node's parent ends the search (null); each other gets the
/// node as parent, goes back into the open list, and becomes the best when its value (`006b9130`,
/// as a `double`) is below the best's. When time-sliced, every 50th node yields (`0040fca0` with 0).
/// An empty open list restores the last node as current and answers null (`thiscall(this) -> node`).
pub fn search_loop(e: &mut Engine, this: Ptr) -> u32 {
    let search = this.cast::<TeleportDoorSearch>();
    e.with_stack(0x14, |e, neighbours| {
        typed_call!(FAMILY, 0x006f_45c0, scrap_node_array_new(e, neighbours));
        let mut previous = e.get(search, TeleportDoorSearch::current_node);
        let first = typed_call!(FAMILY, 0x006f_46f0, open_list_pop(e, queue_of(this)));
        e.set(search, TeleportDoorSearch::current_node, first);
        if e.get(search, TeleportDoorSearch::current_node) == 0 {
            typed_call!(FAMILY, 0x006f_4690, scrap_node_array_dtor(e, neighbours));
            return 0;
        }
        let current = e.get(search, TeleportDoorSearch::current_node);
        e.set(search, TeleportDoorSearch::best_node, current);
        let mut steps = 0u32;
        while e.get(search, TeleportDoorSearch::current_node) != 0 {
            let current = e.get(search, TeleportDoorSearch::current_node);
            if e.vcall(this.addr(), 8, &args![current]).bool() {
                let current = e.get(search, TeleportDoorSearch::current_node);
                e.set(search, TeleportDoorSearch::best_node, current);
                typed_call!(FAMILY, 0x006f_4690, scrap_node_array_dtor(e, neighbours));
                return current;
            }
            e.call(ARRAY_RELEASE, &args![neighbours, 0u32]);
            let current = e.get(search, TeleportDoorSearch::current_node);
            e.vcall(this.addr(), 4, &args![current, neighbours]);
            let mut index = 0u32;
            while index < e.call(WORD_AT_8, &args![neighbours]).u32() {
                let slot = e.call(ARRAY_ELEMENT, &args![neighbours, index]).u32();
                let neighbour = e.mem.u32(slot);
                typed_call!(
                    FAMILY,
                    0x006f_4430,
                    open_list_remove(e, queue_of(this), neighbour)
                );
                let current = e.get(search, TeleportDoorSearch::current_node);
                if e.mem.u32(current + DoorNode::parent.off) == neighbour {
                    typed_call!(FAMILY, 0x006f_4690, scrap_node_array_dtor(e, neighbours));
                    return 0;
                }
                e.mem.set_u32(neighbour + DoorNode::parent.off, current);
                typed_call!(
                    FAMILY,
                    0x006f_4390,
                    open_list_insert(e, queue_of(this), neighbour)
                );
                let value = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, Ptr::<SortNode>::new(neighbour))
                );
                let best = e.get(search, TeleportDoorSearch::best_node);
                let best_value = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, Ptr::<SortNode>::new(best))
                );
                if best_value > value {
                    e.set(search, TeleportDoorSearch::best_node, neighbour);
                }
                index = index.wrapping_add(1);
            }
            if e.get(search, TeleportDoorSearch::time_sliced) != 0 {
                steps = steps.wrapping_add(1);
                if steps == 0x32 {
                    steps = 0;
                    e.call(YIELD, &args![0u32]);
                }
            }
            previous = e.get(search, TeleportDoorSearch::current_node);
            let next = typed_call!(FAMILY, 0x006f_46f0, open_list_pop(e, queue_of(this)));
            e.set(search, TeleportDoorSearch::current_node, next);
        }
        e.set(search, TeleportDoorSearch::current_node, previous);
        typed_call!(FAMILY, 0x006f_4690, scrap_node_array_dtor(e, neighbours));
        0
    })
}

// Typed from 006f34e0
/// `TeleportDoorSearch::BuildNodePath` (Xbox PDB; `thiscall(this, start, goal, path, mode, cost
/// limit, actor, lock mode)`, `RET 0x1C`): the start location is kept; its worldspace (else its
/// cell; else false) becomes the start node's key and space data. Mode 2 with a worldspace start
/// answers false. The cost limit, lock mode and (unless in mode 3) the goal's worldspace or cell are
/// kept, then the actor. The path's two points take the start and goal positions (`005c3420`), the
/// start node is added (estimate 1.0) and the search run (`006f3d90`, partial allowed); its answer
/// is answered.
#[allow(clippy::too_many_arguments)]
pub fn build_node_path(
    e: &mut Engine,
    this: Ptr,
    start: Ptr,
    goal: Ptr,
    path: Ptr,
    mode: u32,
    cost_limit: f32,
    actor: u32,
    lock_mode: u32,
) -> bool {
    let search = this.cast::<TeleportDoorSearch>();
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
            e,
            search.at(TeleportDoorSearch::start_location),
            start.cast()
        )
    );
    let key = if typed_call!(
        FAMILY,
        0x0044_1110,
        super::location::world_space(e, start.cast())
    ) != 0
    {
        let worldspace = typed_call!(
            FAMILY,
            0x0044_1110,
            super::location::world_space(e, start.cast())
        );
        e.set(search, TeleportDoorSearch::start_worldspace, worldspace);
        e.set(search, TeleportDoorSearch::start_flag, 1u8);
        e.set(search, TeleportDoorSearch::start_cell, 0);
        e.get(search, TeleportDoorSearch::start_worldspace)
    } else if typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, start.cast())) != 0 {
        let cell = typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, start.cast()));
        e.set(search, TeleportDoorSearch::start_cell, cell);
        e.set(search, TeleportDoorSearch::start_flag, 0u8);
        e.set(search, TeleportDoorSearch::start_worldspace, 0);
        e.get(search, TeleportDoorSearch::start_cell)
    } else {
        return false;
    };
    e.set(search, TeleportDoorSearch::mode, mode);
    if e.get(search, TeleportDoorSearch::start_worldspace) != 0 && mode == 2 {
        return false;
    }
    e.set(search, TeleportDoorSearch::cost_limit, cost_limit);
    e.set(search, TeleportDoorSearch::lock_mode, lock_mode);
    if e.get(search, TeleportDoorSearch::mode) != 3 {
        if typed_call!(
            FAMILY,
            0x0044_1110,
            super::location::world_space(e, goal.cast())
        ) != 0
        {
            let worldspace = typed_call!(
                FAMILY,
                0x0044_1110,
                super::location::world_space(e, goal.cast())
            );
            e.set(search, TeleportDoorSearch::goal_worldspace, worldspace);
            e.set(search, TeleportDoorSearch::goal_flag, 1u8);
            e.set(search, TeleportDoorSearch::goal_cell, 0);
        } else if typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, goal.cast())) != 0 {
            let cell = typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, goal.cast()));
            e.set(search, TeleportDoorSearch::goal_cell, cell);
            e.set(search, TeleportDoorSearch::goal_flag, 0u8);
            e.set(search, TeleportDoorSearch::goal_worldspace, 0);
        }
    }
    e.set(search, TeleportDoorSearch::actor, actor);
    e.with_stack(0x18, |e, frame| {
        let start_point = e.call(LOCATION_POINT, &args![start, frame.addr()]).u32();
        for i in 0..3 {
            let value = e.mem.u32(start_point + 4 * i);
            e.mem.set_u32(path.addr() + 0x20 + 4 * i, value);
        }
        let goal_point = e
            .call(LOCATION_POINT, &args![goal, frame.addr() + 0xc])
            .u32();
        for i in 0..3 {
            let value = e.mem.u32(goal_point + 4 * i);
            e.mem.set_u32(path.addr() + 0x2c + 4 * i, value);
        }
    });
    typed_call!(
        FAMILY,
        0x006f_3d00,
        add_start_node(
            e,
            this,
            key,
            Ptr::new(this.addr() + TeleportDoorSearch::start_flag.off),
            1.0
        )
    );
    typed_call!(
        FAMILY,
        0x006f_3d90,
        search_run(e, this, path, Ptr::new(path.addr() + 0x10), true)
    )
}

// Typed from 006f36d0
/// `TeleportDoorSearch::GetNodeConnections` (Xbox PDB; `thiscall(this, node, neighbours)`, `RET 8`):
/// the doors of the node's worldspace (`00588270`) or cell (`0054db50`) are gathered; with lock
/// mode 1 or 3 or an actor, each door is considered (skipping those `00440da0` rejects): its
/// destination (worldspace, else cell); in mode 1 a worldspace destination other than the start's
/// is skipped, in mode 2 any worldspace destination. A door the actor cannot unlock (or only with a
/// key) is skipped in lock mode 0 and costs the penalty `0106c238` in lock mode 2; a minimal-use
/// door costs it too unless in lock mode 3. The step cost is the distance (`00457990` of `00439ef0`)
/// from the node's position, or from the start location's position for a node without one, to the
/// door's position (vtable +0x1F4); with a nonzero cost limit a door beyond it is skipped. The
/// destination's node is found or made (`006f3e30`): a new one gets the destination's space data and
/// estimate 1.0; a new or cheaper one gets the door and its position (`00717e50`) and is added to
/// `neighbours` (`007cb2e0`). True.
pub fn get_node_connections(e: &mut Engine, this: Ptr, node: u32, neighbours: Ptr) -> bool {
    let search = this.cast::<TeleportDoorSearch>();
    let doors = this.addr() + TeleportDoorSearch::doors.off;
    e.call(ARRAY_RELEASE, &args![doors, 0u32]);
    let node_at = Ptr::<DoorNode>::new(node);
    if e.get(node_at, DoorNode::worldspace_flag) != 0 {
        let worldspace = e.get(node_at, DoorNode::worldspace);
        e.call(WORLDSPACE_DOORS, &args![worldspace, doors]);
    } else {
        let cell = e.get(node_at, DoorNode::cell);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_db50,
            crate::cell_refs::cell_walks::door_references(e, cell, doors)
        );
    }
    if !(e.get(search, TeleportDoorSearch::lock_mode) == 1
        || e.get(search, TeleportDoorSearch::lock_mode) == 3
        || e.get(search, TeleportDoorSearch::actor) != 0)
    {
        return true;
    }
    let zero = double_global(e, ZERO);
    // The exe's locals from `EBP - 0x80`: offsets below are `0x80 - k` for the local at `EBP - k`.
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let local = |k: u32| frame + 0x80 - k;
        let mut index = 0u32;
        while index < e.call(WORD_AT_8, &args![doors]).u32() {
            let slot = e.call(ARRAY_ELEMENT, &args![doors, index]).u32();
            let door = e.mem.u32(slot);
            index = index.wrapping_add(1);
            if e.call(FORM_FLAG_800, &args![door]).bool() {
                continue;
            }
            let destination = if teleport_worldspace(e, door) != 0 {
                teleport_worldspace(e, door)
            } else {
                teleport_cell(e, door)
            };
            let skip = match e.get(search, TeleportDoorSearch::mode) {
                1 => {
                    teleport_worldspace(e, door) != 0
                        && teleport_worldspace(e, door)
                            != e.get(search, TeleportDoorSearch::start_worldspace)
                }
                2 => teleport_worldspace(e, door) != 0,
                _ => false,
            };
            if skip {
                continue;
            }
            let lock = local(0x50);
            let key_only = local(0x21);
            e.call(LOCK_CTOR, &args![lock, door]);
            let actor = e.get(search, TeleportDoorSearch::actor);
            let unlockable = e
                .call(LOCK_CAN_UNLOCK, &args![lock, actor, door, key_only])
                .bool();
            let mut penalty = 0.0f32;
            if !unlockable || e.mem.u8(key_only) != 0 {
                match e.get(search, TeleportDoorSearch::lock_mode) {
                    0 => {
                        e.call(LOCK_DTOR, &args![lock]);
                        continue;
                    }
                    2 => penalty = float_global(e, DOOR_PENALTY),
                    _ => {}
                }
            }
            let base = e.call(WORD_AT_20, &args![door]).u32();
            if e.call(MINIMAL_USE, &args![base]).bool()
                && e.get(search, TeleportDoorSearch::lock_mode) != 3
            {
                penalty = float_global(e, DOOR_PENALTY);
            }
            let position = e.vcall(door, REFERENCE_POSITION_SLOT, &args![]).u32();
            let door_position = local(0x30);
            for i in 0..3 {
                let value = e.mem.u32(position + 4 * i);
                e.mem.set_u32(door_position + 4 * i, value);
            }
            let difference = if e.call(NODE_HAS_POSITION, &args![node]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::<NiPoint3>::new(node + DoorNode::position.off),
                        Ptr::<NiPoint3>::new(local(0x64)),
                        Ptr::<NiPoint3>::new(door_position)
                    )
                )
                .addr()
            } else {
                let start = e
                    .call(
                        LOCATION_POINT,
                        &args![
                            this.addr() + TeleportDoorSearch::start_location.off,
                            local(0x70)
                        ],
                    )
                    .u32();
                typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::<NiPoint3>::new(start),
                        Ptr::<NiPoint3>::new(local(0x7c)),
                        Ptr::<NiPoint3>::new(door_position)
                    )
                )
                .addr()
            };
            let distance = typed_call!(
                FAMILY,
                0x0045_7990,
                super::point::length(e, Ptr::<NiPoint3>::new(difference))
            );
            let node_cost = e.get(node_at, DoorNode::cost);
            let cost_limit = e.get(search, TeleportDoorSearch::cost_limit);
            // The step's cost chain: `(cost + distance) [+ penalty]` at the running thread's
            // precision, the sum stored to a float; the limit compared before it is stored.
            let total = if float_precision() {
                let sum = real::<f32>(node_cost) + real::<f32>(distance);
                if real::<f32>(cost_limit).wide() != zero && real::<f32>(cost_limit) < sum {
                    e.call(LOCK_DTOR, &args![lock]);
                    continue;
                }
                float::<f32>(sum + real::<f32>(penalty))
            } else {
                let sum = real::<f64>(node_cost) + real::<f64>(distance);
                if real::<f64>(cost_limit).wide() != zero && real::<f64>(cost_limit) < sum {
                    e.call(LOCK_DTOR, &args![lock]);
                    continue;
                }
                float::<f64>(sum + real::<f64>(penalty))
            };
            teleport_cell(e, door);
            let found = local(0x1c);
            let result = typed_call!(
                FAMILY,
                0x006f_3e30,
                find_or_make_node(e, this, destination, total, Ptr::new(found))
            );
            if result == 0 {
                let created = e.mem.u32(found);
                let at = Ptr::<DoorNode>::new(created);
                if teleport_worldspace(e, door) != 0 {
                    e.set(at, DoorNode::worldspace_flag, 1u8);
                    e.set(at, DoorNode::cell, 0);
                    let worldspace = teleport_worldspace(e, door);
                    e.set(at, DoorNode::worldspace, worldspace);
                } else {
                    e.set(at, DoorNode::worldspace_flag, 0u8);
                    e.set(at, DoorNode::worldspace, 0);
                    let cell = teleport_cell(e, door);
                    e.set(at, DoorNode::cell, cell);
                }
                e.set(at, DoorNode::estimate, 1.0);
            }
            if result <= 1 {
                let found_node = e.mem.u32(found);
                e.mem.set_u32(found_node + DoorNode::door.off, door);
                let data = e.call(TELEPORT_DATA, &args![door]).u32();
                let position = e.call(LINK_POSITION, &args![data]).u32();
                let target = found_node + DoorNode::position.off;
                for i in 0..3 {
                    let value = e.mem.u32(position + 4 * i);
                    e.mem.set_u32(target + 4 * i, value);
                }
                e.call(NEIGHBOURS_PUSH, &args![neighbours, found]);
            }
            e.call(LOCK_DTOR, &args![lock]);
        }
    });
    true
}

// Typed from 006f3430
/// `TeleportDoorSearch::scalar deleting destructor` (`thiscall(this, flags)`, `RET 4`): the
/// destructor (`006f3460`), then the block freed (`00401030`) when bit 0 of `flags` is set.
/// Returns `this`.
pub fn teleport_door_search_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006f_3460, teleport_door_search_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

// Typed from 006f3f80
/// `AStarSearch<ParentSpaceNode,TeleportLink>::scalar deleting destructor` (`thiscall(this, flags)`,
/// `RET 4`): the destructor (`006f3c80`), then the block freed when bit 0 of `flags` is set.
/// Returns `this`.
pub fn a_star_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006f_3c80, a_star_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

// Typed from 006f4660
/// `BSSimpleArray<AStarNode<ParentSpaceNode,TeleportLink>*,1024>::scalar deleting destructor`
/// (`thiscall(this, flags)`, `RET 4`): the destructor (`006f4640`), then the block freed when bit 0
/// of `flags` is set. Returns `this`.
pub fn simple_array_node_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006f_4640, simple_array_node_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

// Typed from 006f4850
/// `BSScrapArray<AStarNode<ParentSpaceNode,TeleportLink>*,1024>::scalar deleting destructor`
/// (`thiscall(this, flags)`, `RET 4`): the destructor (`006f4690`), then the block freed when bit 0
/// of `flags` is set. Returns `this`.
pub fn scrap_node_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006f_4690, scrap_node_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}
