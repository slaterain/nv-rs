//! The navmesh-info search (`NavMeshInfoSearch`, an `AStarSearch<const NavMeshInfo *, TESObjectREFR *>`)
//! and the `AStarSearch`/`AStarQueue`/`AStarNode` machinery it runs on: the node heap, the node map and
//! the priority queue's constructors and destructors, the queue's insert and remove, the node-for-key
//! lookup, the start node, `Search` and its run wrapper, the search's set-up between two locations, and
//! `GetNodeConnections` (the mesh adjacency arrays and the doors).
//!
//! The objects stay in guest memory and are read through their word offsets below (the family's
//! [`layout`](super::layout) holds only the goal word). Floats: the cost chains are written once over
//! [`Real`] (a product of a length and a factor, then a sum, stored), the single products against the
//! exe's `double`s (0.1, 3.0) are one operation each, taken as a `double` and rounded once to a float.

use super::layout::{AStarQueue, NavMeshInfo, SortNode};
use super::{double_global, real, FAMILY};
use crate::archives;
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use crate::{dispatch, extra_data, process};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@PAV?$AStarNode@PBVNavMeshInfo@@PAVTESObjectREFR@@@@$0EAA@@`.
const ARRAY_VTABLE: u32 = 0x0106_c264;
/// `NavMeshInfoSearch`'s vtable (RTTI `.?AVNavMeshInfoSearch@@`).
const INFO_SEARCH_VTABLE: u32 = 0x0106_c22c;
/// `AStarSearch<const NavMeshInfo *, TESObjectREFR *>`'s vtable.
const A_STAR_SEARCH_VTABLE: u32 = 0x0106_c240;
/// The `BSScrapArray<AStarNode *>` vtable.
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_c250;
/// The search's vtable slots: `GetNodeConnections` (`0x4`, node, array) and `IsGoalNode` (`0x8`, node).
const GET_NODE_CONNECTIONS_SLOT: u32 = 0x4;
const IS_GOAL_NODE_SLOT: u32 = 0x8;

/// `AStarSearch` fields (Xbox PDB names, PC offsets).
const NODE_HEAP: u32 = 0x4;
const NODE_MAP: u32 = 0x14;
const SEARCH_QUEUE: u32 = 0x1ff4;
const BEST_NODE: u32 = 0x2048;
const LAST_SEARCHED_NODE: u32 = 0x204c;
const START_NODE: u32 = 0x2050;
const RUNNING_IN_TASKLET: u32 = 0x2054;
const START_LOCATION: u32 = 0x2058;
const START_MESH: u32 = 0x2064;
const GOAL_LOCATION: u32 = 0x2068;
const GOAL_MESH: u32 = 0x2074;
const ACTOR_LOCK_DATA: u32 = 0x2078;
const DOOR_LOCK_DISPOSITION: u32 = 0x207c;
const SAME_SPACE: u32 = 0x2080;
const TEMP_DOOR_LOCK: u32 = 0x2084;
/// `AStarNode` fields (Xbox PDB).
const NODE_HEURISTIC: u32 = 0x4;
const NODE_DATA: u32 = 0x8;
const NODE_PARENT_LINK: u32 = 0xc;
const NODE_PARENT: u32 = 0x10;
const NODE_PREVIOUS: u32 = 0x14;
const NODE_NEXT: u32 = 0x18;
const NODE_KEY: u32 = 0x1c;
const NODE_NEXT_IN_BUCKET: u32 = 0x20;

/// The exe's data: the heuristic scale, a `double` 0.1 (`0101ffa0`), the cost factor's scale, a
/// `double` 100.0 (`01017a40`), the factor's floor, a float 0.1 (`0101e2bc`), the edge scale, a
/// `double` 3.0 (`01021928`), and the door penalty, a float 409600.0 (`0106c238`).
const HEURISTIC_SCALE: u32 = 0x0101_ffa0;
const FACTOR_SCALE: u32 = 0x0101_7a40;
const FACTOR_FLOOR: u32 = 0x0101_e2bc;
const EDGE_SCALE: u32 = 0x0102_1928;
const DOOR_PENALTY: u32 = 0x0106_c238;
/// The `TES` singleton (`011dea10`).
const TES_SINGLETON: u32 = 0x011d_ea10;

/// Callees by address (not typed).
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const SCRAP_HEAP_INIT: u32 = 0x00aa_5410;
const NODE_HEAP_DESTRUCT: u32 = 0x0098_2610;
const DOOR_LOCK_DESTRUCT: u32 = 0x0050_1e50;
const CURRENT_THREAD_HEAP_HOLDER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const MAP_BUCKET_INDEX: u32 = 0x0099_6840;
const QUEUE_POP_BEST: u32 = 0x0099_6ce0;
const TASKLET_SLOT: u32 = 0xc;
const BUILD_PATH: u32 = 0x0099_6ae0;
const TASKLET_YIELD: u32 = 0x0040_fca0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const CLAMP: u32 = 0x0053_30e0;
const DOOR_LOCK_SET_FROM_DOOR: u32 = 0x0050_1e80;
const DOOR_LOCK_CAN_UNLOCK: u32 = 0x0050_2450;
const DOOR_IS_MINIMAL_USE: u32 = 0x0051_8000;
const DOOR_TEST: u32 = 0x0057_b4b0;
const DOOR_TELEPORT: u32 = 0x0056_8e50;
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
const GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const INFO_TEST: u32 = 0x0068_f320;
const PLUS_4: u32 = 0x0071_7e50;
const DEALLOCATE: u32 = 0x0040_1030;

/// `1.0f32` as `FSTP dword` stores it.
const ONE_BITS: u32 = 0x3f80_0000;

// Typed from 006b9610
/// The `BSSimpleArray<AStarNode *>` destructor body: the instance's vtable at `this`, then the array's
/// release (`008454f0(this, 1)`).
pub fn simple_array_dtor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006b96c0
/// The `AStarNode` constructor: cost and heuristic 0.0, parent, links, key and bucket link cleared
/// (the parent link at +0xc is left as it was). Answers `this`.
pub fn node_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let zero = to_float(0.0).to_bits();
    e.mem.set_u32(base, zero);
    e.mem.set_u32(base.wrapping_add(NODE_HEURISTIC), zero);
    for offset in [
        NODE_PARENT,
        NODE_PREVIOUS,
        NODE_NEXT,
        NODE_KEY,
        NODE_NEXT_IN_BUCKET,
    ] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 006b9420
/// A new `AStarNode` from the node heap (0x24 bytes through `006a1f90`), constructed (`006b96c0`)
/// unless the allocation failed.
pub fn node_new(e: &mut Engine, heap: Ptr) -> u32 {
    let block = typed_call!(FAMILY, 0x006a_1f90, super::search::scrap_new(e, 0x24, heap));
    if block != 0 {
        typed_call!(FAMILY, 0x006b_96c0, node_ctor(e, Ptr::new(block))).addr()
    } else {
        0
    }
}

// Typed from 006b9400
/// The node heap's constructor: its scrap heap with 0x4800 bytes (`00aa5410`). Answers `this`.
pub fn heap_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SCRAP_HEAP_INIT, &args![this, 0x4800u32]);
    this
}

// Typed from 006b9540
/// The `AStarQueue` removal (`RET 4`): unlinks the node from its bucket chain (the previous link takes
/// `pNextNode`, the next node's `ppPrevNode` takes the node's) and clears both links.
pub fn queue_remove(e: &mut Engine, _this: Ptr, node: Ptr) {
    let base = node.addr();
    let previous = e.mem.u32(base.wrapping_add(NODE_PREVIOUS));
    if previous != 0 {
        let next = e.mem.u32(base.wrapping_add(NODE_NEXT));
        e.mem.set_u32(previous, next);
    }
    let next = e.mem.u32(base.wrapping_add(NODE_NEXT));
    if next != 0 {
        let previous = e.mem.u32(base.wrapping_add(NODE_PREVIOUS));
        e.mem.set_u32(next.wrapping_add(NODE_PREVIOUS), previous);
    }
    e.mem.set_u32(base.wrapping_add(NODE_PREVIOUS), 0);
    e.mem.set_u32(base.wrapping_add(NODE_NEXT), 0);
}

// Typed from 006b94a0
/// The `AStarQueue` insertion (`RET 4`): in the node's bucket (`006f4790`), after every node whose
/// fitness the new one's is above (`006b9710`), linked in both directions.
pub fn queue_insert(e: &mut Engine, this: Ptr, node: Ptr) {
    let index = typed_call!(
        FAMILY,
        0x006f_4790,
        super::search::scaled_cost(e, this, node.cast())
    );
    let mut slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(4);
    while e.mem.u32(slot) != 0 {
        let there = f64::from(typed_call!(
            FAMILY,
            0x006b_9710,
            super::search::sort_key(e, Ptr::<SortNode>::new(e.mem.u32(slot)))
        ));
        let fitness = f64::from(typed_call!(
            FAMILY,
            0x006b_9710,
            super::search::sort_key(e, node.cast())
        ));
        // FCOM; TEST AH,0x41; JNZ: stop when the fitness is below, equal or unordered to the node's.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        // NaN-aware as the exe: unordered stops the loop.
        if !(fitness > there) {
            break;
        }
        slot = e.mem.u32(slot).wrapping_add(NODE_NEXT);
    }
    let following = e.mem.u32(slot);
    if following != 0 {
        e.mem.set_u32(
            following.wrapping_add(NODE_PREVIOUS),
            node.addr().wrapping_add(NODE_NEXT),
        );
    }
    let following = e.mem.u32(slot);
    e.mem
        .set_u32(node.addr().wrapping_add(NODE_NEXT), following);
    e.mem.set_u32(node.addr().wrapping_add(NODE_PREVIOUS), slot);
    e.mem.set_u32(slot, node.addr());
}

// Typed from 006b8fe0
/// `RET 0xc` (key, cost, the address that gets the node): finds the key's node in the node map's
/// bucket (`00996840`) chain. A found node with a higher cost than the new one is taken out of the
/// queue (`006b9540`), given the cost and answered with 1; one not cheaper answers 2. Otherwise a new
/// node (`006b9420`) takes the key and cost, goes first in the bucket, and 0 is answered.
pub fn node_for_key(e: &mut Engine, this: Ptr, key: u32, cost: f32, out: Ptr) -> u32 {
    let base = this.addr();
    let index = e
        .call(MAP_BUCKET_INDEX, &args![base.wrapping_add(NODE_MAP), key])
        .u32();
    let bucket = base
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(NODE_MAP);
    let mut node = e.mem.u32(bucket);
    while node != 0 {
        if e.mem.u32(node.wrapping_add(NODE_KEY)) == key {
            let old = f64::from(e.mem.f32(node));
            // FCOM cost,old; TEST AH,5; JP: 2 when the new cost is not below the old (equal, above or
            // unordered).
            #[allow(clippy::neg_cmp_op_on_partial_ord)]
            // NaN-aware as the exe: unordered answers 2.
            if !(f64::from(cost) < old) {
                return 2;
            }
            e.mem.set_u32(out.addr(), node);
            let found = e.mem.u32(out.addr());
            typed_call!(
                FAMILY,
                0x006b_9540,
                queue_remove(
                    e,
                    Ptr::new(base.wrapping_add(SEARCH_QUEUE)),
                    Ptr::new(found)
                )
            );
            let found = e.mem.u32(out.addr());
            e.mem.set_u32(found, x87_quiet_bits(cost.to_bits()));
            return 1;
        }
        node = e.mem.u32(node.wrapping_add(NODE_NEXT_IN_BUCKET));
    }
    let made = typed_call!(
        FAMILY,
        0x006b_9420,
        node_new(e, Ptr::new(base.wrapping_add(NODE_HEAP)))
    );
    e.mem.set_u32(out.addr(), made);
    let made = e.mem.u32(out.addr());
    e.mem.set_u32(made.wrapping_add(NODE_KEY), key);
    e.mem.set_u32(made, x87_quiet_bits(cost.to_bits()));
    let first = e.mem.u32(bucket);
    e.mem.set_u32(made.wrapping_add(NODE_NEXT_IN_BUCKET), first);
    e.mem.set_u32(bucket, made);
    0
}

// Typed from 006b8ec0
/// `RET 0xc` (key, the address of the node data, heuristic): the start node. `006b8fe0` with cost
/// 0.0; a new node gets the heuristic and the data, goes into the queue (`006b94a0`) and becomes
/// `pStartAStarNode`; a new or updated node is answered, else null.
pub fn add_start_node(e: &mut Engine, this: Ptr, key: u32, data: Ptr, heuristic: f32) -> u32 {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let result = typed_call!(FAMILY, 0x006b_8fe0, node_for_key(e, this, key, 0.0, local));
        let node = e.mem.u32(local.addr());
        match result {
            0 => {
                e.mem.set_u32(
                    node.wrapping_add(NODE_HEURISTIC),
                    x87_quiet_bits(heuristic.to_bits()),
                );
                let value = e.mem.u32(data.addr());
                e.mem.set_u32(node.wrapping_add(NODE_DATA), value);
                typed_call!(
                    FAMILY,
                    0x006b_94a0,
                    queue_insert(e, Ptr::new(base.wrapping_add(SEARCH_QUEUE)), Ptr::new(node))
                );
                e.mem.set_u32(base.wrapping_add(START_NODE), node);
                node
            }
            1 => node,
            _ => 0,
        }
    })
}

// Typed from 006b9760
/// The `BSSimpleArray<AStarNode *>` constructor: the vtable, then `006b3eb0` with 0, 0. Answers `this`.
pub fn simple_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006b9590
/// The `BSScrapArray<AStarNode *>` constructor: the `BSSimpleArray` base (`006b9760`), its own vtable,
/// the thread's scrap heap (`00aa42e0` on `00401020`'s answer) at +0x10, then `006b3eb0` with 0, 0.
/// Answers `this`.
pub fn scrap_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006b_9760, simple_array_ctor(e, this));
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let holder = e.call(CURRENT_THREAD_HEAP_HOLDER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![holder]).u32();
    e.mem.set_u32(this.addr().wrapping_add(0x10), heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006b9660
/// The `BSScrapArray<AStarNode *>` destructor body: its vtable, the buffer released (`008454f0` with
/// 1), then the `BSSimpleArray` base (`006b9610`).
pub fn scrap_array_dtor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    typed_call!(FAMILY, 0x006b_9610, simple_array_dtor_body(e, this));
}

// Typed from 006b8d90
/// The `AStarSearch` constructor: the vtable, the node heap (`006b9400`), the node map (`006b3de0`),
/// the queue (`006b9470`), and no best, last or start node, not in a tasklet. Answers `this`.
pub fn astar_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, A_STAR_SEARCH_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_9400,
        heap_ctor(e, Ptr::new(base.wrapping_add(NODE_HEAP)))
    );
    typed_call!(
        FAMILY,
        0x006b_3de0,
        super::search::slots_new(e, Ptr::new(base.wrapping_add(NODE_MAP)))
    );
    typed_call!(
        FAMILY,
        0x006b_9470,
        super::search::queue_new(e, Ptr::<AStarQueue>::new(base.wrapping_add(SEARCH_QUEUE)))
    );
    e.mem.set_u32(base.wrapping_add(BEST_NODE), 0);
    e.mem.set_u32(base.wrapping_add(LAST_SEARCHED_NODE), 0);
    e.mem.set_u32(base.wrapping_add(START_NODE), 0);
    e.mem.set_u8(base.wrapping_add(RUNNING_IN_TASKLET), 0);
    this
}

// Typed from 006b8e40
/// The `AStarSearch` destructor body: the vtable, then the queue and the node map (`00483710` each, a
/// no-op) and the node heap (`00982610`).
pub fn astar_dtor_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, A_STAR_SEARCH_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, base.wrapping_add(SEARCH_QUEUE))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, base.wrapping_add(NODE_MAP))
    );
    e.call(NODE_HEAP_DESTRUCT, &args![base.wrapping_add(NODE_HEAP)]);
}

// Typed from 006b8420
/// The `NavMeshInfoSearch` destructor body: the vtable, `TempDoorLock`'s destructor (`00501e50`), then
/// the `AStarSearch` base (`006b8e40`).
pub fn info_search_dtor_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, INFO_SEARCH_VTABLE);
    e.call(
        DOOR_LOCK_DESTRUCT,
        &args![base.wrapping_add(TEMP_DOOR_LOCK)],
    );
    typed_call!(FAMILY, 0x006b_8e40, astar_dtor_body(e, this));
}

// Typed from 006b9180
/// `AStarSearch::Search`: runs the search from the queue. With a stack `BSScrapArray` of connections
/// (`006b9590`, destroyed with `006b9660` on every way out), it pops the best node (`00996ce0`) into
/// `pLastSearchedNode`; none answers null. The first popped node is the best so far. Each popped node
/// that is the goal (vtable `+0x8`) becomes the best and is answered. Otherwise its connections (vtable
/// `+0x4` into the emptied array, `008454f0` with 0) are each taken out of the queue; a connection that
/// is the node's parent ends the search with null; others get the node as parent, go back into the
/// queue and replace the best when their heuristic is below its. In a tasklet every 50th node yields
/// (`0040fca0(0)`). When the queue runs out, `pLastSearchedNode` goes back to the last node popped and
/// null is answered.
pub fn search(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let queue = Ptr::new(base.wrapping_add(SEARCH_QUEUE));
    e.with_stack(0x14, |e, connections| {
        typed_call!(FAMILY, 0x006b_9590, scrap_array_ctor(e, connections));
        let finish = |e: &mut Engine, result: u32| {
            typed_call!(FAMILY, 0x006b_9660, scrap_array_dtor_body(e, connections));
            result
        };
        let mut previous = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
        let popped = e.call(QUEUE_POP_BEST, &args![queue]).u32();
        e.mem.set_u32(base.wrapping_add(LAST_SEARCHED_NODE), popped);
        if e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE)) == 0 {
            return finish(e, 0);
        }
        let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
        e.mem.set_u32(base.wrapping_add(BEST_NODE), current);
        let mut yield_count: u32 = 0;
        while e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE)) != 0 {
            let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
            if e.vcall(base, IS_GOAL_NODE_SLOT, &args![current]).bool() {
                let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
                e.mem.set_u32(base.wrapping_add(BEST_NODE), current);
                let result = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
                return finish(e, result);
            }
            e.call(ARRAY_RELEASE, &args![connections, 0u32]);
            let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
            e.vcall(
                base,
                GET_NODE_CONNECTIONS_SLOT,
                &args![current, connections],
            );
            let mut index: u32 = 0;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, connections)) {
                let at = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, connections, index)
                );
                let node = e.mem.u32(at);
                typed_call!(FAMILY, 0x006b_9540, queue_remove(e, queue, Ptr::new(node)));
                let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
                if e.mem.u32(current.wrapping_add(NODE_PARENT)) == node {
                    return finish(e, 0);
                }
                let current = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
                e.mem.set_u32(node.wrapping_add(NODE_PARENT), current);
                typed_call!(FAMILY, 0x006b_94a0, queue_insert(e, queue, Ptr::new(node)));
                let heuristic = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, Ptr::<SortNode>::new(node))
                );
                let best = Ptr::<SortNode>::new(e.mem.u32(base.wrapping_add(BEST_NODE)));
                let best_heuristic = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, best.cast())
                );
                // FCOMPP; TEST AH,0x41; JZ: replace the best when its heuristic is above (ordered).
                if best_heuristic > heuristic {
                    e.mem.set_u32(base.wrapping_add(BEST_NODE), node);
                }
                index = index.wrapping_add(1);
            }
            if e.mem.u8(base.wrapping_add(RUNNING_IN_TASKLET)) != 0 {
                yield_count = yield_count.wrapping_add(1);
                if yield_count == 0x32 {
                    yield_count = 0;
                    e.call(TASKLET_YIELD, &args![0u32]);
                }
            }
            previous = e.mem.u32(base.wrapping_add(LAST_SEARCHED_NODE));
            let popped = e.call(QUEUE_POP_BEST, &args![queue]).u32();
            e.mem.set_u32(base.wrapping_add(LAST_SEARCHED_NODE), popped);
        }
        e.mem
            .set_u32(base.wrapping_add(LAST_SEARCHED_NODE), previous);
        finish(e, 0)
    })
}

// Typed from 006b8f40
/// `RET 0xc` (two words passed to `00996ae0` and a byte): runs the search. `bIsRunningInTasklet` is
/// the tasklet manager's answer (`00b00a00`, vtable `+0xc` with `0040fc90`'s word). A goal found
/// (`006b9180`) answers true; otherwise, when the byte is set, the best node so far is used. A node
/// used gets `00996ae0` (node and the two words).
pub fn run(e: &mut Engine, this: Ptr, first: u32, second: u32, use_best: u8) -> bool {
    let base = this.addr();
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    let thread = typed_call!(
        dispatch::FAMILY,
        0x0040_fc90,
        dispatch::refs::current_thread(e)
    );
    let running = e.vcall(manager, TASKLET_SLOT, &args![thread]).u8();
    e.mem.set_u8(base.wrapping_add(RUNNING_IN_TASKLET), running);
    let found = typed_call!(FAMILY, 0x006b_9180, super::info_search::search(e, this));
    let (result, node) = if found != 0 {
        (true, found)
    } else if use_best != 0 {
        (false, e.mem.u32(base.wrapping_add(BEST_NODE)))
    } else {
        (false, 0)
    };
    if node != 0 {
        e.call(BUILD_PATH, &args![this, node, first, second]);
    }
    result
}

/// The point a mesh contributes: the search's own location for its start (or goal) mesh, else the
/// mesh's point (+0x10); copied into `into`.
fn mesh_point(e: &mut Engine, this: u32, mesh: u32, own_mesh: u32, own_location: u32, into: u32) {
    let from = if mesh == e.mem.u32(this.wrapping_add(own_mesh)) {
        this.wrapping_add(own_location)
    } else {
        mesh.wrapping_add(0x10)
    };
    let words = e.mem.bytes(from, 0xc);
    e.mem.write(into, &words);
}

/// The length of `to - from` (`00439ef0` into a scratch point, `00457990`).
fn distance(e: &mut Engine, to: u32, from: u32) -> f64 {
    e.with_stack(0xc, |e, scratch| {
        let at = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(to),
                scratch.cast(),
                Ptr::<NiPoint3>::new(from)
            )
        );
        f64::from(typed_call!(
            FAMILY,
            0x0045_7990,
            super::point::length(e, at)
        ))
    })
}

/// The new node's heuristic for a connection to `mesh`: in the same space the distance from the goal
/// location to the mesh's point times the `double` at `0101ffa0`, else 1.0.
fn connection_heuristic(e: &mut Engine, this: u32, mesh: u32) -> u32 {
    if e.mem.u8(this.wrapping_add(SAME_SPACE)) != 0 {
        let length = distance(e, this.wrapping_add(GOAL_LOCATION), mesh.wrapping_add(0x10));
        // FMUL m64; FSTP dword: one operation with the `double`, stored.
        to_float(length * double_global(e, HEURISTIC_SCALE)).to_bits()
    } else {
        ONE_BITS
    }
}

/// The cost of a connection to `mesh`: `length * factor` (times the `double` 3.0 when `scaled`) plus
/// the node's cost, stored (`FMUL m32`, [`FMUL m64`], `FADD m32`, `FSTP dword`), in `R`.
#[inline(always)]
fn mesh_cost<R: Real>(length: f64, factor: f32, scaled: bool, cost: f32, edge_scale: f64) -> f32 {
    let mut value = R::narrow(length) * real::<R>(factor);
    if scaled {
        value = value * R::narrow(edge_scale);
    }
    super::float(value + real::<R>(cost))
}

/// One adjacency loop of [`get_node_connections`]: for each non-null mesh in the array at `info +
/// array`, the cost from the node's mesh point to the mesh's (`distance * factor`, times the `double`
/// at `01021928` when `scaled`, plus the node's cost) goes through `006b8fe0`; a new node gets the mesh
/// and its heuristic, and a new or cheaper node gets no parent link and is added to the output array.
fn add_mesh_connections(
    e: &mut Engine,
    this: Ptr,
    info: u32,
    array: u32,
    scaled: bool,
    costs: (u32, u32),
    out: Ptr,
) {
    let base = this.addr();
    let (factor, cost) = costs;
    let list = info.wrapping_add(array);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
    let mut index: u32 = 0;
    while index < count {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let other = e.mem.u32(at);
        if other != 0 {
            let new_cost = e.with_stack(0x18, |e, points| {
                let from = points.addr();
                let to = from + 0xc;
                mesh_point(e, base, info, START_MESH, START_LOCATION, from);
                mesh_point(e, base, other, GOAL_MESH, GOAL_LOCATION, to);
                let length = distance(e, to, from);
                if float_precision() {
                    mesh_cost::<f32>(
                        length,
                        f32::from_bits(factor),
                        scaled,
                        f32::from_bits(cost),
                        double_global(e, EDGE_SCALE),
                    )
                } else {
                    mesh_cost::<f64>(
                        length,
                        f32::from_bits(factor),
                        scaled,
                        f32::from_bits(cost),
                        double_global(e, EDGE_SCALE),
                    )
                }
                .to_bits()
            });
            e.with_stack(4, |e, local| {
                let result = typed_call!(
                    FAMILY,
                    0x006b_8fe0,
                    node_for_key(e, this, other, f32::from_bits(new_cost), local)
                );
                if result == 0 {
                    let node = e.mem.u32(local.addr());
                    e.mem.set_u32(node.wrapping_add(NODE_DATA), other);
                    let heuristic = connection_heuristic(e, base, other);
                    let node = e.mem.u32(local.addr());
                    e.mem.set_u32(node.wrapping_add(NODE_HEURISTIC), heuristic);
                }
                if result <= 1 {
                    let node = e.mem.u32(local.addr());
                    e.mem.set_u32(node.wrapping_add(NODE_PARENT_LINK), 0);
                    e.call(ARRAY_ADD, &args![out, local]);
                }
            });
        }
        index = index.wrapping_add(1);
    }
}

/// The cost factor: `1 - 007df1f0(mesh) * 100` (`FMUL m64` then `FSUBRP`, `FSTP dword`), in `R`.
/// The `double` 100 (`01017a40`) is exact in a float.
#[inline(always)]
fn cost_factor<R: Real>(value: f64, hundred: f64) -> f32 {
    super::float(R::ONE - R::narrow(value) * R::narrow(hundred))
}

// Typed from 006b8490
/// `NavMeshInfoSearch::GetNodeConnections` (Xbox PDB, `RET 8`: the node, the output array): adds the
/// node's neighbours to the array and answers true. The cost factor is `1 - 007df1f0(mesh) * 100`
/// (clamped by `005330e0` to the float at `0101e2bc` and 1.0). The meshes of the node's mesh's two
/// adjacency arrays (+0x24, edges scaled by the `double` at `01021928`; +0x34, unscaled) are added.
/// With lock data or the door disposition 1, each door of the array at +0x44 (skipped when bit 0x800
/// of its flags is set) is checked with the temporary door lock; a locked or unopenable door is
/// skipped for disposition 0 and costs the penalty at `0106c238` for disposition 2, as does a
/// minimal-use door; for disposition 2 a door `0057b4b0` refuses is skipped. Its teleport's
/// destination's portal gives the mesh on the other side (`00693d70` on the `TES`'s nav mesh info map,
/// unless `0068f320`); the cost is the walk to this door plus the walk from the other door, times the
/// factor and the `double` at `01021928`, plus the node's cost and the penalty; a new node's
/// heuristic is twice the node's in the same space (else 1.0), and the door is the parent link.
pub fn get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, out: Ptr) -> bool {
    let base = this.addr();
    let cost = x87_quiet_bits(e.mem.u32(node.addr()));
    let info = e.mem.u32(node.addr().wrapping_add(NODE_DATA));
    let factor = e.with_stack(4, |e, factor_slot| {
        let value = f64::from(typed_call!(
            process::FAMILY,
            0x007d_f1f0,
            process::levels::hour_last_processed(e, Ptr::new(info))
        ));
        let hundred = double_global(e, FACTOR_SCALE);
        let factor_bits = if float_precision() {
            cost_factor::<f32>(value, hundred).to_bits()
        } else {
            cost_factor::<f64>(value, hundred).to_bits()
        };
        e.mem.set_u32(factor_slot.addr(), factor_bits);
        let floor = x87_quiet_bits(e.global::<u32>(FACTOR_FLOOR));
        e.call(CLAMP, &args![factor_slot, floor, ONE_BITS]);
        e.mem.u32(factor_slot.addr())
    });
    add_mesh_connections(e, this, info, 0x24, true, (factor, cost), out);
    add_mesh_connections(e, this, info, 0x34, false, (factor, cost), out);
    if e.mem.u32(base.wrapping_add(ACTOR_LOCK_DATA)) == 0
        && e.mem.u32(base.wrapping_add(DOOR_LOCK_DISPOSITION)) != 1
    {
        return true;
    }
    let doors = info.wrapping_add(0x44);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors));
    let mut index: u32 = 0;
    while index < count {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        let door = e.mem.u32(at);
        index = index.wrapping_add(1);
        if door == 0 || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, door)) {
            continue;
        }
        add_door_connection(e, this, node, info, door, (factor, cost), out);
    }
    true
}

/// One door of [`get_node_connections`]: the temporary door lock's check, the teleport destination's
/// mesh on the other side, the walk cost through the door and the new node with the door as its
/// parent link.
fn add_door_connection(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    info: u32,
    door: u32,
    costs: (u32, u32),
    out: Ptr,
) {
    let base = this.addr();
    let (factor, cost) = costs;
    let lock = base.wrapping_add(TEMP_DOOR_LOCK);
    e.call(DOOR_LOCK_SET_FROM_DOOR, &args![lock, door]);
    let (can_unlock, blocked) = e.with_stack(4, |e, flag| {
        let actor = e.mem.u32(base.wrapping_add(ACTOR_LOCK_DATA));
        let can = e
            .call(DOOR_LOCK_CAN_UNLOCK, &args![lock, actor, door, flag])
            .u8();
        (can, e.mem.u8(flag.addr()))
    });
    let mut penalty = to_float(0.0).to_bits();
    if can_unlock == 0 || blocked != 0 {
        match e.mem.u32(base.wrapping_add(DOOR_LOCK_DISPOSITION)) {
            0 => return,
            2 => penalty = x87_quiet_bits(e.global::<u32>(DOOR_PENALTY)),
            _ => {}
        }
    }
    let door_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
    if e.call(DOOR_IS_MINIMAL_USE, &args![door_base]).bool() {
        penalty = x87_quiet_bits(e.global::<u32>(DOOR_PENALTY));
    }
    if e.mem.u32(base.wrapping_add(DOOR_LOCK_DISPOSITION)) == 2
        && e.call(DOOR_TEST, &args![door]).bool()
    {
        return;
    }
    if e.call(DOOR_TELEPORT, &args![door]).u32() == 0 {
        return;
    }
    let teleport = e.call(DOOR_TELEPORT, &args![door]).u32();
    let destination = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
    if destination == 0 {
        return;
    }
    let extra = e.call(REFERENCE_EXTRA_LIST, &args![destination]).u32();
    let portal = typed_call!(
        extra_data::FAMILY,
        0x0042_e2a0,
        extra_data::more_setters::navmesh_portal(e, extra)
    );
    if portal == 0 {
        return;
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    let map = e.call(GET_NAV_MESH_INFO_MAP, &args![tes]).u32();
    let key = e.mem.u32(portal.wrapping_add(0xc));
    let other = typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, Ptr::new(map), key)
    );
    if other == 0 || e.call(INFO_TEST, &args![other]).bool() {
        return;
    }
    let new_cost = e.with_stack(0x18, |e, points| {
        let from = points.addr();
        let to = from + 0xc;
        mesh_point(e, base, info, START_MESH, START_LOCATION, from);
        mesh_point(e, base, other, GOAL_MESH, GOAL_LOCATION, to);
        let teleport = e.call(DOOR_TELEPORT, &args![destination]).u32();
        let there = e.call(PLUS_4, &args![teleport]).u32();
        let first = distance(e, there, from);
        let teleport = e.call(DOOR_TELEPORT, &args![door]).u32();
        let here = e.call(PLUS_4, &args![teleport]).u32();
        let second = distance(e, to, here);
        // Every step stores its float and reloads it, so each is one `f32` operation.
        let mut value = to_float(second + first);
        value *= f32::from_bits(factor);
        value *= to_float(double_global(e, EDGE_SCALE));
        value += f32::from_bits(cost);
        to_float(f64::from(value) + f64::from(f32::from_bits(penalty))).to_bits()
    });
    e.with_stack(4, |e, local| {
        let result = typed_call!(
            FAMILY,
            0x006b_8fe0,
            node_for_key(e, this, other, f32::from_bits(new_cost), local)
        );
        if result == 0 {
            let made = e.mem.u32(local.addr());
            e.mem.set_u32(made.wrapping_add(NODE_DATA), other);
            let heuristic = if e.mem.u8(base.wrapping_add(SAME_SPACE)) != 0 {
                let value = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, node.cast())
                );
                to_float(value + value).to_bits()
            } else {
                ONE_BITS
            };
            let made = e.mem.u32(local.addr());
            e.mem.set_u32(made.wrapping_add(NODE_HEURISTIC), heuristic);
        }
        if result <= 1 {
            let made = e.mem.u32(local.addr());
            e.mem.set_u32(made.wrapping_add(NODE_PARENT_LINK), door);
            e.call(ARRAY_ADD, &args![out, local]);
        }
    });
}

// Typed from 006b8c50
/// `RET 0x20`: sets up and runs a search: the lock data, the start location (copied), start mesh,
/// goal location (copied), goal mesh, two words passed on to the path step, and the door lock
/// disposition. Same space when the start mesh's space (`00690800`) is set and the goal's is the same.
/// The start heuristic is the distance from the start mesh's point (+0x10) to the goal location times
/// the `double` at `0101ffa0` in the same space, else 1.0. The start node is made from the start mesh
/// (`006b8ec0`) and the search runs (`006b8f40` with the best node allowed); answers its result.
#[allow(clippy::too_many_arguments)]
pub fn run_from_locations(
    e: &mut Engine,
    this: Ptr,
    lock_data: u32,
    start: Ptr,
    start_mesh: u32,
    goal: Ptr,
    goal_mesh: u32,
    first: u32,
    second: u32,
    disposition: u32,
) -> bool {
    let base = this.addr();
    let words = e.mem.bytes(start.addr(), 0xc);
    e.mem.write(base.wrapping_add(START_LOCATION), &words);
    e.mem.set_u32(base.wrapping_add(START_MESH), start_mesh);
    let words = e.mem.bytes(goal.addr(), 0xc);
    e.mem.write(base.wrapping_add(GOAL_LOCATION), &words);
    e.mem.set_u32(base.wrapping_add(GOAL_MESH), goal_mesh);
    e.mem.set_u32(base.wrapping_add(ACTOR_LOCK_DATA), lock_data);
    e.mem
        .set_u32(base.wrapping_add(DOOR_LOCK_DISPOSITION), disposition);
    e.mem.set_u8(base.wrapping_add(SAME_SPACE), 0);
    if typed_call!(
        FAMILY,
        0x0069_0800,
        super::navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(start_mesh))
    ) != 0
    {
        let start_space = typed_call!(
            FAMILY,
            0x0069_0800,
            super::navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(start_mesh))
        );
        if start_space
            == typed_call!(
                FAMILY,
                0x0069_0800,
                super::navmesh::parent_world_space(e, Ptr::<NavMeshInfo>::new(goal_mesh))
            )
        {
            e.mem.set_u8(base.wrapping_add(SAME_SPACE), 1);
        }
    }
    let heuristic = if e.mem.u8(base.wrapping_add(SAME_SPACE)) != 0 {
        e.with_stack(0xc, |e, difference| {
            let mesh = e.mem.u32(base.wrapping_add(START_MESH));
            let at = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(base.wrapping_add(GOAL_LOCATION)),
                    difference.cast(),
                    Ptr::<NiPoint3>::new(mesh.wrapping_add(0x10))
                )
            );
            let length = f64::from(typed_call!(
                FAMILY,
                0x0045_7990,
                super::point::length(e, at)
            ));
            // FMUL m64; FSTP dword: one operation with the `double`, stored.
            to_float(length * double_global(e, HEURISTIC_SCALE))
        })
    } else {
        to_float(1.0)
    };
    e.with_stack(4, |e, mesh_slot| {
        e.mem.set_u32(mesh_slot.addr(), start_mesh);
        typed_call!(
            FAMILY,
            0x006b_8ec0,
            add_start_node(e, this, start_mesh, mesh_slot, heuristic)
        );
    });
    typed_call!(FAMILY, 0x006b_8f40, run(e, this, first, second, 1))
}

// Typed from 006b83f0
/// `NavMeshInfoSearch` scalar deleting destructor (`RET 4`): the destructor body `006b8420`, then
/// `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn info_search_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_8420, info_search_dtor_body(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006b9150
/// `AStarSearch<const NavMeshInfo *, TESObjectREFR *>` scalar deleting destructor (`RET 4`): the
/// destructor body `006b8e40`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn astar_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_8e40, astar_dtor_body(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006b9630
/// `BSSimpleArray<AStarNode<...> *,1024>` scalar deleting destructor (`RET 4`): the destructor body
/// `006b9610`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn simple_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_9610, simple_array_dtor_body(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006b9730
/// `BSScrapArray<AStarNode<...> *,1024>` scalar deleting destructor (`RET 4`): the destructor body
/// `006b9660`, then `00401030(this)` when bit 0 of `flags` is set. Returns `this`.
pub fn scrap_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_9660, scrap_array_dtor_body(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}
