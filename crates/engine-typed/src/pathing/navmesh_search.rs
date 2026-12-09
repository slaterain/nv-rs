//! The `NavMeshSearch` A* search (`navmeshsearch` unit of `fallout shared/pathfinding`): the node
//! data, the neighbour expansion and the goal test of the navmesh search; the open queue, the
//! node heap and map; the node and link arrays with their `SetSize` and destructors; the search
//! loop and the path builder.
//!
//! `NavMeshSearch` is an `AStarSearch<NavMeshSearchNode, NavMeshSearchLink>` (vtable slot `+4`
//! `GetNodeConnections`, slot `+8` `IsGoalNode`) plus the request, the start and goal nodes, the
//! bad links, the high-level solution and a `DoorLock` (Xbox PDB names, PC offsets: the base is
//! 0x2058 bytes on PC).
//!
//! **Floats.** The family runs on the main thread and the AI threads
//! ([`Threads::Both`](engine_core::typed::Threads)), so its maths is native (ADR-0014's float
//! rule): a short chain is plain `f32`, a longer one is written once over
//! [`Real`](crate::native::Real) and runs as `f32` on main (24-bit steps) or `f64` on the AI
//! threads (53-bit steps, the exe's float stores rounding). The translations keep the exe's x87
//! chains; each typed function's doc says how its floats are done.

use super::layout::{AStarQueue, SearchLocation, SearchLocationImage, SimpleArray};
use super::FAMILY;
use crate::image;
use crate::native::{float_precision, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

image! {
    /// `AStarNode<NavMeshSearchNode, NavMeshSearchLink>` (Xbox PDB), 0x3C bytes: the cost and
    /// heuristic, the node data (navmesh, triangle, centre), the parent link, the queue and bucket
    /// links and the key.
    pub struct AStarNode / AStarNodeImage: 0x3c {
        0x00 fCost: f32,
        0x04 fHeuristic: f32,
        0x08 pNavMesh: Ptr,
        0x0c sTriangle: u16,
        0x0e pad: u16,
        0x10 center: [f32; 3],
        0x1c ParentLink_pNavMesh: Ptr,
        0x20 ParentLink_sTriangle: u16,
        0x22 pad2: u16,
        0x24 ParentLink_iEdgeIndex: u32,
        0x28 pParentAStarNode: Ptr<AStarNode>,
        0x2c ppPrevNode: u32,
        0x30 pNextNode: u32,
        0x34 iKey: u32,
        0x38 pNextNodeInBucket: u32,
    }

    /// `NavMeshSearch` (Xbox PDB), 0x20A4 bytes on PC: the `AStarSearch` base's members this unit
    /// reads, then the request, the start and goal nodes, the bad links and the high-level
    /// solution.
    pub struct NavMeshSearch / NavMeshSearchImage: 0x20a4 {
        0x0000 vtable: u32,
        0x0004 node_heap: [u32; 4],
        0x0014 node_map: [u32; 0x7f8],
        0x1ff4 queue: [u32; 0x15],
        0x2048 best_node_so_far: Ptr<AStarNode>,
        0x204c last_searched_node: Ptr<AStarNode>,
        0x2050 start_a_star_node: Ptr<AStarNode>,
        0x2054 is_running_in_tasklet: u8,
        0x2055 pad: [u8; 3],
        0x2058 pCurrentRequest: Ptr,
        0x205c start_node: Inline<SearchLocation> = SearchLocationImage,
        0x2070 goal_node: Inline<SearchLocation> = SearchLocationImage,
        0x2084 pBadNodes: Ptr,
        0x2088 pHighLevelSolution: Ptr,
        0x208c tail: [u32; 6],
    }
}

/// Offset of the `StartNode` (`NavMeshSearchNode`, 0x14 bytes) in `NavMeshSearch`.
const START_NODE: u32 = 0x205c;
/// Offset of the `GoalNode`.
const GOAL_NODE: u32 = 0x2070;
/// Offset of the `TempDoorLock` (`DoorLock`).
const TEMP_DOOR_LOCK: u32 = 0x208c;
/// Offset of the first queue bucket in `AStarQueue`.
const QUEUE_FIRST_BUCKET: u32 = 0x4;
/// Number of fitness buckets of the PC `AStarQueue`.
const QUEUE_BUCKETS: u32 = 20;

/// `NavMeshSearch` vtable (`0106b63c`).
const NAV_MESH_SEARCH_VTABLE: u32 = 0x0106_b63c;
/// `AStarSearch<NavMeshSearchNode, NavMeshSearchLink>` vtable (`0106b650`).
const A_STAR_SEARCH_VTABLE: u32 = 0x0106_b650;
/// The vtable `006a7f60` / `006a7f90` set (`BSSimpleArray` of `NavMeshStaticAvoidNode*`).
const STATIC_AVOID_ARRAY_VTABLE: u32 = 0x0106_b660;
/// The vtable `006a8530` / `006a8600` set (`BSScrapArray` of A* node pointers).
const NODE_SCRAP_ARRAY_VTABLE: u32 = 0x0106_b674;
/// The vtable `006a8a00` / `006a85b0` set (`BSSimpleArray` of A* node pointers).
const NODE_ARRAY_VTABLE: u32 = 0x0106_b688;

/// `00401030(p)` (cdecl): frees a block through the memory manager.
const FREE: u32 = 0x0040_1030;
/// `00501e50(lock)`: `DoorLock::~DoorLock` (map name).
const DOOR_LOCK_DESTRUCT: u32 = 0x0050_1e50;
/// `0048_3710(this)`: the destructor the `AStarSearch` destructor runs on its node map and queue.
const MEMBER_DESTRUCT_483710: u32 = 0x0048_3710;
/// `00982610(heap)`: the node heap's destructor.
const NODE_HEAP_DESTRUCT: u32 = 0x0098_2610;
/// `0052ce20(queue, fitness)`: sets the queue's maximum fitness.
const QUEUE_SET_MAX_FITNESS: u32 = 0x0052_ce20;
/// `00aa5410(heap, size)`: the scrap heap's constructor.
const SCRAP_HEAP_CONSTRUCT: u32 = 0x00aa_5410;
/// `00aa42e0(manager)`: the thread's scrap heap.
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// `00401020()`: the memory manager singleton.
const MEMORY_MANAGER: u32 = 0x0040_1020;
/// `00b00a00()`: `BSTaskletManager::QInstance` (map name).
const TASKLET_MANAGER: u32 = 0x00b0_0a00;
/// `0040fca0(milliseconds)` (cdecl): sleeps (through the import at `00fdf104`).
const SLEEP: u32 = 0x0040_fca0;
/// `00996800(map)`: empties the node map.
const NODE_MAP_CLEAR: u32 = 0x0099_6800;
/// `00996840(map, key)`: the node map bucket of a key.
const NODE_MAP_BUCKET: u32 = 0x0099_6840;
/// `009a3c50(array, size, count)`: reallocates a 0x14-byte element array.
const REALLOCATE_NODES: u32 = 0x009a_3c50;
/// `0072ba80(array, first, count)`: destroys `count` elements.
const DESTROY_ELEMENTS: u32 = 0x0072_ba80;
/// `004f5d90(node, heuristic)`: stores the A* node's heuristic.
const NODE_SET_HEURISTIC: u32 = 0x004f_5d90;
const RADIUS_SETTING: u32 = 0x011d_6ef0;
const FIND_PREDICATE: u32 = 0x009a_3830;
/// `0073cb80(request)`: the request's `bCantOpenDoors` (`+0x98`).
const REQUEST_CANT_OPEN_DOORS: u32 = 0x0073_cb80;
/// `0057b460(door)`: a test on the door reference; a door that passes cannot be crossed when
/// the request does not ignore locks.
const DOOR_TEST_57B460: u32 = 0x0057_b460;
/// `00501e80(lock, door)`: `DoorLock::SetFromDoorRef` (map name).
const DOOR_LOCK_SET_FROM_DOOR: u32 = 0x0050_1e80;
/// `00502450(lock, actor lock data, door, &flag)`: `DoorLock::CanActorUnlockDoorLock`.
const DOOR_LOCK_CAN_UNLOCK: u32 = 0x0050_2450;
/// `00518000(base form)`: `TESObjectDOOR::IsMinimalUse` (map name).
const IS_MINIMAL_USE: u32 = 0x0051_8000;
/// `004b13c0(vector)` (cdecl): `GetZAngleFromVector` (map name), in ST0.
const GET_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;
/// `004e44f0(&value, minimum, maximum)` (cdecl): `BSWrap` (map name).
const BS_WRAP: u32 = 0x004e_44f0;
/// `005330e0(&value, minimum, maximum)` (cdecl): clamps the float in place.
const CLAMP: u32 = 0x0053_30e0;
/// `007cb2e0(array, &item)`: appends the word at `item` to the array.
const ARRAY_ADD: u32 = 0x007c_b2e0;

/// Triangle flag of a closed door.
const TRIANGLE_DOOR_FLAG: u32 = 0x1000;
/// Triangle flag the actor radius check tests.
const TRIANGLE_NARROW_FLAG: u32 = 0x10;
/// Triangle flag of a triangle with static avoid nodes.
const TRIANGLE_AVOID_FLAG: u32 = 0x8000_0000;

/// `0.01` (`double`, the `float` 0.01 widened, `01016408`).
const ONE_HUNDREDTH: u32 = 0x0101_6408;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;
/// `0.5` (`double`, `01011588`).
const HALF: u32 = 0x0101_1588;
/// `pi` (`double`, `0101ff40`).
const PI_DOUBLE: u32 = 0x0101_ff40;
/// `100.0f`: the cost factor of a minimal-use door and of a bad link (`01016410`).
const HUNDRED: u32 = 0x0101_6410;
/// `5.0f`: the cost factor of a link between water and land (`0101712c`).
const SIDE_CHANGE_COST: u32 = 0x0101_712c;
/// `4.0f`: the cost factor of a link between two water triangles (`0101e570`).
const SAME_SIDE_COST: u32 = 0x0101_e570;
/// `512.0f`: the edge width that halves the cost no more (`010231a0`).
const EDGE_WIDTH_SCALE: u32 = 0x0102_31a0;
/// `pi` and `-pi` (`float`, `0102b3c8`, `0106b648`).
const PI_FLOAT: u32 = 0x0102_b3c8;
const MINUS_PI_FLOAT: u32 = 0x0106_b648;
/// A `float` in `.data` that scales the turn penalty (`0119cdf8`).
const TURN_PENALTY_SCALE: u32 = 0x0119_cdf8;

/// The local array and pointer the search start fills from the high-level solution:
/// `0042f7d0(this, count)` (constructor), `0042fb00(this)` (constructor), `0042f4c0(this,
/// &value)` (assignment), `0042fa40(this)` and `0042f830(this)` (destructors).
const LOCAL_ARRAY_CONSTRUCT: u32 = 0x0042_f7d0;
const LOCAL_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const LOCAL_POINTER_ASSIGN: u32 = 0x0042_f4c0;
const LOCAL_POINTER_DESTRUCT: u32 = 0x0042_fa40;
const LOCAL_ARRAY_DESTRUCT: u32 = 0x0042_f830;

// Typed from 006a78f0
/// `PathingRequest::fCenterRadius` (`+0x78`, Xbox PDB) as `FLD` leaves it.
pub fn center_radius(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x78))
}

// Typed from 006a7910
/// Copies the three words at `+0x7C` (`PathingRequest::Center`, Xbox PDB) to `out` and returns
/// `out` (`thiscall(request, out) -> out`).
pub fn request_center(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    for i in 0..3 {
        let word = e
            .mem
            .u32(this.addr().wrapping_add(0x7c).wrapping_add(4 * i));
        e.mem.set_u32(out.addr().wrapping_add(4 * i), word);
    }
    out
}

// Typed from 006a7940
/// `PathingRequest::bCanSwim` (`+0x9D`, Xbox PDB).
pub fn can_swim(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x9d))
}

// Typed from 006a7960
/// `PathingRequest::bCanFly` (`+0x9E`, Xbox PDB).
pub fn can_fly(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x9e))
}

// Typed from 006a7980
/// `PathingRequest::bTryToUseCurvedPath` (`+0xA2`, Xbox PDB).
pub fn try_curved_path(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xa2))
}

// Typed from 006a79a0
/// `PathingRequest::bIgnoreLocks` (`+0xA4`, Xbox PDB).
pub fn ignore_locks(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xa4))
}

// Typed from 006a7d30
/// Sets the queue's maximum fitness (`0052ce20`), the float passed as the x87 stack stored it.
pub fn set_max_fitness(e: &mut Engine, this: Ptr<NavMeshSearch>, max_fitness: f32) {
    let value = engine_core::x87::x87_quiet_bits(max_fitness.to_bits());
    e.call(
        QUEUE_SET_MAX_FITNESS,
        &args![this.addr().wrapping_add(0x1ff4), value],
    );
}

// Typed from 006a7f60
/// The constructor of the `BSSimpleArray` of `NavMeshStaticAvoidNode*`: the vtable, then
/// `006b3eb0` with no reserve and no size (`thiscall(array) -> this`).
pub fn static_avoid_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, STATIC_AVOID_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006a7f90
/// The destructor of the `BSSimpleArray` of `NavMeshStaticAvoidNode*`: the vtable, then its
/// buffer freed (`008454f0` with 1).
pub fn static_avoid_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, STATIC_AVOID_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this.cast(), 1)
    );
}

// Typed from 006a7fe0
/// `BSSimpleArray<NavMeshStaticAvoidNode *,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor, then `operator delete` when bit 0 of `flags` is set (`thiscall(this, flags) -> this`).
pub fn static_avoid_array_deleting_dtor(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006a_7f90, static_avoid_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006a8380
/// The node heap's constructor: a scrap heap of `0x7800` bytes (`thiscall(heap) -> heap`).
pub fn node_heap_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SCRAP_HEAP_CONSTRUCT, &args![this, 0x7800u32]);
    this
}

// Typed from 006a8490
/// Takes the node out of its queue list (`this`, the queue, is not used).
pub fn unlink_node(e: &mut Engine, _this: Ptr<AStarQueue>, node: Ptr<AStarNode>) {
    let previous = e.get(node, AStarNode::ppPrevNode);
    if previous != 0 {
        let next = e.get(node, AStarNode::pNextNode);
        e.mem.set_u32(previous, next);
    }
    let next = e.get(node, AStarNode::pNextNode);
    if next != 0 {
        let previous = e.get(node, AStarNode::ppPrevNode);
        e.set(Ptr::<AStarNode>::new(next), AStarNode::ppPrevNode, previous);
    }
    e.set(node, AStarNode::ppPrevNode, 0);
    e.set(node, AStarNode::pNextNode, 0);
}

// Typed from 006a84e0
/// Empties the queue: clears its 20 bucket heads (`memset` of 0x50 bytes at +4).
pub fn queue_clear(e: &mut Engine, this: Ptr<AStarQueue>) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, this.byte_add(QUEUE_FIRST_BUCKET), 0, QUEUE_BUCKETS * 4)
    );
}

// Typed from 006a8660
/// Takes the first node of the first non-empty bucket out of the queue; null when the queue is
/// empty (`thiscall(queue) -> node`).
pub fn queue_pop(e: &mut Engine, this: Ptr<AStarQueue>) -> Ptr<AStarNode> {
    for bucket in 0..QUEUE_BUCKETS {
        let link = this.addr().wrapping_add(QUEUE_FIRST_BUCKET + bucket * 4);
        let head = e.mem.u32(link);
        if head == 0 {
            continue;
        }
        let node: Ptr<AStarNode> = Ptr::new(head);
        let next = e.get(node, AStarNode::pNextNode);
        if next == 0 {
            e.mem.set_u32(link, 0);
        } else {
            e.set(Ptr::<AStarNode>::new(next), AStarNode::ppPrevNode, link);
            e.mem.set_u32(link, next);
        }
        e.set(node, AStarNode::ppPrevNode, 0);
        e.set(node, AStarNode::pNextNode, 0);
        return node;
    }
    Ptr::NULL
}

// Typed from 006a8700
/// The A* node constructor: zero cost and heuristic, no parent, no queue or bucket links, key 0
/// (`thiscall(node) -> node`).
pub fn node_new(e: &mut Engine, this: Ptr<AStarNode>) -> Ptr<AStarNode> {
    e.set(this, AStarNode::fCost, 0.0);
    e.set(this, AStarNode::fHeuristic, 0.0);
    e.set(this, AStarNode::pParentAStarNode, Ptr::NULL);
    e.set(this, AStarNode::ppPrevNode, 0);
    e.set(this, AStarNode::pNextNode, 0);
    e.set(this, AStarNode::iKey, 0);
    e.set(this, AStarNode::pNextNodeInBucket, 0);
    this
}

// Typed from 006a85b0
/// The destructor of the `BSSimpleArray` of A* node pointers: the vtable, then its buffer freed
/// (`008454f0` with 1).
pub fn node_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, NODE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this.cast(), 1)
    );
}

// Typed from 006a85d0
/// `BSSimpleArray<AStarNode<...> *,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor, then `operator delete` when bit 0 of `flags` is set.
pub fn node_array_deleting_dtor(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006a_85b0, node_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006a8600
/// The destructor of the `BSScrapArray` of A* node pointers: its vtable, its buffer freed
/// (`008454f0` with 1), then the `BSSimpleArray` destructor.
pub fn scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, NODE_SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this.cast(), 1)
    );
    typed_call!(FAMILY, 0x006a_85b0, node_array_dtor(e, this));
}

// Typed from 006a89d0
/// `BSScrapArray<AStarNode<...> *,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor, then `operator delete` when bit 0 of `flags` is set.
pub fn scrap_array_deleting_dtor(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006a_8600, scrap_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006a7bc0
/// The `AStarSearch` destructor: the vtable, then the queue, the node map and the node heap
/// destroyed.
pub fn search_dtor(e: &mut Engine, this: Ptr<NavMeshSearch>) {
    e.mem.set_u32(this.addr(), A_STAR_SEARCH_VTABLE);
    e.call(
        MEMBER_DESTRUCT_483710,
        &args![this.addr().wrapping_add(0x1ff4)],
    );
    e.call(
        MEMBER_DESTRUCT_483710,
        &args![this.addr().wrapping_add(0x14)],
    );
    e.call(NODE_HEAP_DESTRUCT, &args![this.addr().wrapping_add(4)]);
}

// Typed from 006a7fb0
/// The `AStarSearch` scalar deleting destructor (slot 0 of its vtable): the destructor, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn search_deleting_dtor(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    flags: u32,
) -> Ptr<NavMeshSearch> {
    typed_call!(FAMILY, 0x006a_7bc0, search_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006a6b00
/// The `NavMeshSearch` destructor: the vtable, the `TempDoorLock` destroyed, then the
/// `AStarSearch` base.
pub fn nav_search_dtor(e: &mut Engine, this: Ptr<NavMeshSearch>) {
    e.mem.set_u32(this.addr(), NAV_MESH_SEARCH_VTABLE);
    e.call(DOOR_LOCK_DESTRUCT, &args![this.byte_add(TEMP_DOOR_LOCK)]);
    typed_call!(FAMILY, 0x006a_7bc0, search_dtor(e, this));
}

// Typed from 006a6ad0
/// `NavMeshSearch::_scalar_deleting_destructor_` (Xbox PDB): the destructor, then `operator
/// delete` when bit 0 of `flags` is set.
pub fn nav_search_deleting_dtor(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    flags: u32,
) -> Ptr<NavMeshSearch> {
    typed_call!(FAMILY, 0x006a_6b00, nav_search_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006a8530
/// The constructor of the `BSScrapArray` of A* node pointers: the `BSSimpleArray` base
/// (`006a8a00`), the vtable, the thread's scrap heap at `+0x10`, then an empty initialisation
/// (`006b3eb0`).
pub fn scrap_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006a_8a00, array_new(e, this));
    e.set(this, SimpleArray::vtable, NODE_SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr().wrapping_add(0x10), heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006a8a00
/// The constructor of the `BSSimpleArray` of A* node pointers: the vtable, then `006b3eb0` with
/// no reserve and no size.
pub fn array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, NODE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006a83a0
/// Allocates a 0x3C-byte A* node from the node heap and initialises it; null when the
/// allocation fails.
pub fn node_allocate(e: &mut Engine, this: Ptr) -> Ptr<AStarNode> {
    let block = typed_call!(FAMILY, 0x006a_1f90, super::search::scrap_new(e, 0x3c, this));
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x006a_8700, node_new(e, Ptr::new(block)))
    }
}

// Typed from 006a83f0
/// `AStarQueue::AddNode` (Xbox PDB): inserts the node into its fitness bucket before the first
/// node whose fitness is not smaller than its own (the list stays sorted by fitness).
pub fn queue_add_node(e: &mut Engine, this: Ptr<AStarQueue>, node: Ptr<AStarNode>) {
    let bucket = typed_call!(
        FAMILY,
        0x006f_4790,
        super::search::scaled_cost(e, this.cast(), node.cast())
    );
    let mut link = this
        .addr()
        .wrapping_add(bucket.wrapping_mul(4))
        .wrapping_add(QUEUE_FIRST_BUCKET);
    loop {
        let next = e.mem.u32(link);
        if next == 0 {
            break;
        }
        let other = typed_call!(
            FAMILY,
            0x006b_9710,
            super::search::sort_key(e, Ptr::<AStarNode>::new(next).cast())
        );
        let own = typed_call!(FAMILY, 0x006b_9710, super::search::sort_key(e, node.cast()));
        if f64::from(own) > f64::from(other) {
            link = next.wrapping_add(0x30);
        } else {
            break;
        }
    }
    let next = e.mem.u32(link);
    if next != 0 {
        e.set(
            Ptr::<AStarNode>::new(next),
            AStarNode::ppPrevNode,
            node.addr().wrapping_add(0x30),
        );
    }
    e.set(node, AStarNode::pNextNode, next);
    e.set(node, AStarNode::ppPrevNode, link);
    e.mem.set_u32(link, node.addr());
}

// Typed from 006a7c40
/// Resets the search: empties the node map and the queue and forgets the best, last and start
/// nodes.
pub fn search_reset(e: &mut Engine, this: Ptr<NavMeshSearch>) {
    e.call(NODE_MAP_CLEAR, &args![this.addr().wrapping_add(0x14)]);
    typed_call!(
        FAMILY,
        0x006a_84e0,
        queue_clear(e, Ptr::new(this.addr().wrapping_add(0x1ff4)))
    );
    e.set(this, NavMeshSearch::best_node_so_far, Ptr::NULL);
    e.set(this, NavMeshSearch::last_searched_node, Ptr::NULL);
    e.set(this, NavMeshSearch::start_a_star_node, Ptr::NULL);
}

// Typed from 006a7c90
/// `AStarSearch::AddStartNode` (Xbox PDB): creates the node for `key` at cost 0 with `heuristic`
/// and a copy of the 0x14-byte node data at `node_data`, queues it and makes it the start node.
/// Returns the new node, the existing node when the lookup answers 1, else null.
pub fn add_start_node(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    key: u32,
    node_data: Ptr,
    heuristic: f32,
) -> Ptr<AStarNode> {
    let out = e.mem.alloc(4);
    let status = typed_call!(
        FAMILY,
        0x006a_7e00,
        get_or_create_node(e, this, key, 0.0, Ptr::new(out))
    );
    let node: Ptr<AStarNode> = Ptr::new(e.mem.u32(out));
    e.mem.free(out);
    match status {
        0 => {
            e.set(
                node,
                AStarNode::fHeuristic,
                engine_core::x87::x87_quiet(heuristic),
            );
            for i in 0..5 {
                let word = e.mem.u32(node_data.addr().wrapping_add(4 * i));
                e.mem
                    .set_u32(node.addr().wrapping_add(8).wrapping_add(4 * i), word);
            }
            typed_call!(
                FAMILY,
                0x006a_83f0,
                queue_add_node(e, Ptr::new(this.addr().wrapping_add(0x1ff4)), node)
            );
            e.set(this, NavMeshSearch::start_a_star_node, node);
            node
        }
        1 => node,
        _ => Ptr::NULL,
    }
}

// Typed from 006a7e00
/// `AStarSearch::GetOrCreateAStarNode` (Xbox PDB): looks `key` up in its map bucket. A node that
/// exists and costs more than `cost` is taken out of the queue, given `cost` and written to `out`
/// (returns 1); one that does not is left (returns 2). A missing node is allocated with `key` and
/// `cost`, put at the head of the bucket and written to `out` (returns 0).
pub fn get_or_create_node(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    key: u32,
    cost: f32,
    out: Ptr,
) -> u32 {
    let bucket_index = e
        .call(NODE_MAP_BUCKET, &args![this.addr().wrapping_add(0x14), key])
        .u32();
    let bucket = this
        .addr()
        .wrapping_add(bucket_index.wrapping_mul(4))
        .wrapping_add(0x14);
    let head = e.mem.u32(bucket);
    if head != 0 {
        let mut candidate = head;
        loop {
            let node: Ptr<AStarNode> = Ptr::new(candidate);
            if e.get(node, AStarNode::iKey) == key {
                let current = f64::from(e.mem.f32(candidate));
                if f64::from(cost) < current {
                    e.mem.set_u32(out.addr(), candidate);
                    typed_call!(
                        FAMILY,
                        0x006a_8490,
                        unlink_node(e, Ptr::new(this.addr().wrapping_add(0x1ff4)), node)
                    );
                    e.set(node, AStarNode::fCost, engine_core::x87::x87_quiet(cost));
                    return 1;
                }
                return 2;
            }
            candidate = e.get(node, AStarNode::pNextNodeInBucket);
            if candidate == 0 {
                break;
            }
        }
    }
    let node = typed_call!(
        FAMILY,
        0x006a_83a0,
        node_allocate(e, Ptr::new(this.addr().wrapping_add(4)))
    );
    e.mem.set_u32(out.addr(), node.addr());
    e.set(node, AStarNode::iKey, key);
    e.set(node, AStarNode::fCost, engine_core::x87::x87_quiet(cost));
    let head = e.mem.u32(bucket);
    e.set(node, AStarNode::pNextNodeInBucket, head);
    e.mem.set_u32(bucket, node.addr());
    0
}

// Typed from 006a7d60
/// `AStarSearch::Search` (Xbox PDB): notes whether it runs in a tasklet (`BSTaskletManager` slot
/// `+0xC` with the current thread id), runs the search loop and builds the path into `nodes` and
/// `links` from the goal found, or, with `allow_partial`, from the best node so far. Returns
/// whether a goal was found.
pub fn search(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    nodes: Ptr,
    links: Ptr,
    allow_partial: bool,
) -> bool {
    let manager = e.call(TASKLET_MANAGER, &args![]).u32();
    let thread = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    let in_tasklet = e.vcall(manager, 0xc, &args![thread]).u8();
    e.set(this, NavMeshSearch::is_running_in_tasklet, in_tasklet);
    let goal = typed_call!(FAMILY, 0x006a_8010, search_loop(e, this));
    let (found, last) = if !goal.is_null() {
        (true, goal)
    } else if allow_partial {
        (false, e.get(this, NavMeshSearch::best_node_so_far))
    } else {
        (false, Ptr::NULL)
    };
    if !last.is_null() {
        typed_call!(FAMILY, 0x006a_8290, build_path(e, this, last, nodes, links));
    }
    found
}

// Typed from 006a8010
/// The search loop: takes the best node out of the queue until it is empty. A goal node (vtable
/// slot `+8`) ends the search and is returned. Otherwise its connections (slot `+4`, into a local
/// `BSScrapArray`) are taken out of the queue, linked to it and queued again, and the best node so
/// far becomes a connection with a smaller heuristic. A connection that is the node's own parent
/// ends the search with null. In a tasklet, the loop sleeps 0 ms every 50 nodes. When the queue
/// runs dry the last searched node goes back to the one before and the loop returns null.
pub fn search_loop(e: &mut Engine, this: Ptr<NavMeshSearch>) -> Ptr<AStarNode> {
    let queue: Ptr<AStarQueue> = Ptr::new(this.addr().wrapping_add(0x1ff4));
    let connections: Ptr<SimpleArray> = Ptr::new(e.mem.alloc(0x14));
    typed_call!(FAMILY, 0x006a_8530, scrap_array_new(e, connections));
    let mut previous = e.get(this, NavMeshSearch::last_searched_node);
    let first = typed_call!(FAMILY, 0x006a_8660, queue_pop(e, queue));
    e.set(this, NavMeshSearch::last_searched_node, first);
    let result = 'search: {
        if first.is_null() {
            break 'search Ptr::NULL;
        }
        e.set(this, NavMeshSearch::best_node_so_far, first);
        let mut yields = 0u32;
        while !e.get(this, NavMeshSearch::last_searched_node).is_null() {
            let current = e.get(this, NavMeshSearch::last_searched_node);
            if e.vcall(this.addr(), 0x8, &args![current]).bool() {
                let current = e.get(this, NavMeshSearch::last_searched_node);
                e.set(this, NavMeshSearch::best_node_so_far, current);
                break 'search e.get(this, NavMeshSearch::last_searched_node);
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0084_54f0,
                crate::dispatch::refs::array_clear(e, connections.cast(), 0)
            );
            let current = e.get(this, NavMeshSearch::last_searched_node);
            e.vcall(this.addr(), 0x4, &args![current, connections]);
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, connections)) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, connections, index)
                );
                let connection: Ptr<AStarNode> = Ptr::new(e.mem.u32(slot));
                typed_call!(FAMILY, 0x006a_8490, unlink_node(e, queue, connection));
                let current = e.get(this, NavMeshSearch::last_searched_node);
                if e.get(current, AStarNode::pParentAStarNode) == connection {
                    break 'search Ptr::NULL;
                }
                let current = e.get(this, NavMeshSearch::last_searched_node);
                e.set(connection, AStarNode::pParentAStarNode, current);
                typed_call!(FAMILY, 0x006a_83f0, queue_add_node(e, queue, connection));
                let candidate = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, connection.cast())
                );
                let best = e.get(this, NavMeshSearch::best_node_so_far);
                let best_heuristic = typed_call!(
                    FAMILY,
                    0x006b_9130,
                    super::search::second_float(e, best.cast())
                );
                if best_heuristic > candidate {
                    e.set(this, NavMeshSearch::best_node_so_far, connection);
                }
                index += 1;
            }
            if e.get(this, NavMeshSearch::is_running_in_tasklet) != 0 {
                yields += 1;
                if yields == 50 {
                    yields = 0;
                    e.call(SLEEP, &args![0u32]);
                }
            }
            previous = e.get(this, NavMeshSearch::last_searched_node);
            let next = typed_call!(FAMILY, 0x006a_8660, queue_pop(e, queue));
            e.set(this, NavMeshSearch::last_searched_node, next);
        }
        e.set(this, NavMeshSearch::last_searched_node, previous);
        Ptr::NULL
    };
    typed_call!(FAMILY, 0x006a_8600, scrap_array_dtor(e, connections));
    e.mem.free(connections.addr());
    result
}

// Typed from 006a8290
/// Builds the path that ends at `last`: counts the nodes up the parent chain, sizes `nodes`
/// (0x14-byte node data) to that count and `links` (12-byte links) to one less, then fills them
/// backwards, each node's data and, except for the first node, its parent link. Returns false for
/// a null `last`.
#[allow(clippy::cast_sign_loss)] // the count is at least one here.
pub fn build_path(
    e: &mut Engine,
    _this: Ptr<NavMeshSearch>,
    last: Ptr<AStarNode>,
    nodes: Ptr,
    links: Ptr,
) -> bool {
    if last.is_null() {
        return false;
    }
    let nodes = nodes.cast::<SimpleArray>();
    let links = links.cast::<SimpleArray>();
    let mut count = 0i32;
    let mut node = last;
    while !node.is_null() {
        count += 1;
        node = e.get(node, AStarNode::pParentAStarNode);
    }
    typed_call!(
        FAMILY,
        0x006a_8750,
        node_array_set_size(e, nodes, count as u32, 1)
    );
    typed_call!(
        FAMILY,
        0x006a_8890,
        link_array_set_size(e, links, (count - 1) as u32, 1)
    );
    let mut node = last;
    let mut index = count - 1;
    while !node.is_null() {
        let slot = typed_call!(
            FAMILY,
            0x006b_3160,
            super::search::entry_14(e, nodes, index as u32)
        );
        for i in 0..5 {
            let word = e.mem.u32(node.addr().wrapping_add(8).wrapping_add(4 * i));
            e.mem.set_u32(slot.wrapping_add(4 * i), word);
        }
        if index > 0 {
            let slot = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, links, (index - 1) as u32)
            );
            for i in 0..3 {
                let word = e
                    .mem
                    .u32(node.addr().wrapping_add(0x1c).wrapping_add(4 * i));
                e.mem.set_u32(slot.wrapping_add(4 * i), word);
            }
        }
        node = e.get(node, AStarNode::pParentAStarNode);
        index -= 1;
    }
    true
}

/// `SetSize` of a `BSSimpleArray`: size 0 empties it (`shrink` frees the buffer); growing past
/// the reserve allocates (slot `+4`) or reallocates and constructs the new elements; shrinking
/// destroys the dropped elements and, with `shrink`, reallocates to the size when it is at most a
/// quarter of the reserve. The element size and the reallocation and construction callees differ
/// per array.
fn array_set_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    size: u32,
    shrink: u8,
    stride: u32,
    reallocator: fn(&mut Engine, Ptr<SimpleArray>, u32, u32),
    construct_new: fn(&mut Engine, Ptr<SimpleArray>, u32, u32),
) {
    let a = this.addr();
    if size == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, this.cast(), shrink)
        );
        return;
    }
    let reserved = e.mem.u32(a.wrapping_add(0xc));
    if size > reserved {
        if reserved == 0 {
            let buffer = e.vcall(a, 0x4, &args![size]).u32();
            e.mem.set_u32(a.wrapping_add(4), buffer);
            e.mem.set_u32(a.wrapping_add(0xc), size);
        } else {
            let count = e.mem.u32(a.wrapping_add(8));
            reallocator(e, this, size, count);
            e.mem.set_u32(a.wrapping_add(0xc), size);
        }
        let count = e.mem.u32(a.wrapping_add(8));
        let first = count
            .wrapping_mul(stride)
            .wrapping_add(e.mem.u32(a.wrapping_add(4)));
        construct_new(e, this, first, size.wrapping_sub(count));
        e.mem.set_u32(a.wrapping_add(8), size);
    } else if size < e.mem.u32(a.wrapping_add(8)) {
        let count = e.mem.u32(a.wrapping_add(8));
        let first = size
            .wrapping_mul(stride)
            .wrapping_add(e.mem.u32(a.wrapping_add(4)));
        e.call(
            DESTROY_ELEMENTS,
            &args![this, first, count.wrapping_sub(size)],
        );
        e.mem.set_u32(a.wrapping_add(8), size);
        if shrink != 0 && size <= e.mem.u32(a.wrapping_add(0xc)) >> 2 {
            reallocator(e, this, size, size);
            e.mem.set_u32(a.wrapping_add(0xc), size);
        }
    } else {
        let count = e.mem.u32(a.wrapping_add(8));
        let first = count
            .wrapping_mul(stride)
            .wrapping_add(e.mem.u32(a.wrapping_add(4)));
        construct_new(e, this, first, size.wrapping_sub(count));
        e.mem.set_u32(a.wrapping_add(8), size);
    }
}

/// [`array_set_size`]'s reallocation of a 0x14-byte element array (`009a3c50`).
fn reallocate_nodes(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, count: u32) {
    e.call(REALLOCATE_NODES, &args![this, size, count]);
}

/// [`array_set_size`]'s reallocation of a 12-byte element array (`006dc590`).
fn reallocate_links(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x006d_c590,
        super::arrays::grow_dc590(e, this, size, count)
    );
}

/// [`array_set_size`]'s construction of 0x14-byte `NavMeshSearchNode`s (`006a8a30`).
fn construct_nodes(e: &mut Engine, this: Ptr<SimpleArray>, first: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x006a_8a30,
        super::search::construct_20s(e, this.cast(), first, count)
    );
}

/// [`array_set_size`]'s construction of 12-byte `NavMeshSearchLink`s (`006d03d0`).
fn construct_links(e: &mut Engine, this: Ptr<SimpleArray>, first: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x006d_03d0,
        super::search::construct_12s(e, this.cast(), first, count)
    );
}

// Typed from 006a8750
/// `SetSize` of a `BSSimpleArray` of 0x14-byte `NavMeshSearchNode`s (see [`array_set_size`]).
pub fn node_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, shrink: u8) {
    array_set_size(
        e,
        this,
        size,
        shrink,
        0x14,
        reallocate_nodes,
        construct_nodes,
    );
}

// Typed from 006a8890
/// `SetSize` of a `BSSimpleArray` of 12-byte `NavMeshSearchLink`s (see [`array_set_size`]).
pub fn link_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, size: u32, shrink: u8) {
    array_set_size(
        e,
        this,
        size,
        shrink,
        0xc,
        reallocate_links,
        construct_links,
    );
}

/// Copies a `float` the way `FLD dword` / `FSTP dword` does.
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, engine_core::x87::x87_quiet_bits(bits));
}

/// A `float` in the exe's data.
fn float_global(e: &Engine, addr: u32) -> f32 {
    e.global::<f32>(addr)
}

/// A float as `R` (`FLD dword`).
fn load<R: Real>(value: f32) -> R {
    R::load(value.to_bits())
}

/// `R` stored as a float (`FSTP dword`).
fn store<R: Real>(value: R) -> f32 {
    f32::from_bits(value.store())
}

/// `value * factor` at the thread's precision, stored to a float, with `factor` one of the exe's
/// doubles.
fn scale<R: Real>(value: f32, factor: f64) -> f32 {
    store(load::<R>(value) * R::narrow(factor))
}

// Typed from 006a6ef0
/// `NavMeshSearch::SetNodeData` (Xbox PDB): stores the navmesh, the triangle and the triangle's
/// centre in the A* node, and sets its heuristic to 0.01 times the distance from that centre to
/// the goal node's centre.
pub fn set_node_data(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    node: Ptr<AStarNode>,
    mesh: Ptr,
    triangle: u16,
) {
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, node.addr())
    );
    e.mem.set_u32(data, mesh.addr());
    e.mem.set_u16(data.wrapping_add(4), triangle);
    let center = e.mem.alloc(0xc);
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(e, mesh.cast(), Ptr::new(center), triangle)
    );
    for i in 0..3 {
        copy_float(
            e,
            center.wrapping_add(4 * i),
            data.wrapping_add(8).wrapping_add(4 * i),
        );
    }
    let scratch = e.mem.alloc(0x24);
    let goal = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(e, this.byte_add(GOAL_NODE).cast(), Ptr::new(scratch))
    );
    let here = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(e, Ptr::new(data), Ptr::new(scratch.wrapping_add(0xc)))
    );
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(e, here, Ptr::new(scratch.wrapping_add(0x18)), goal)
    );
    let distance = typed_call!(FAMILY, 0x0045_7990, super::point::length(e, difference));
    let factor = e.global::<f64>(ONE_HUNDREDTH);
    let heuristic = if float_precision() {
        scale::<f32>(distance, factor)
    } else {
        scale::<f64>(distance, factor)
    };
    e.call(NODE_SET_HEURISTIC, &args![node, heuristic.to_bits()]);
    e.mem.free(scratch);
    e.mem.free(center);
}

/// The locals of [`get_node_connections`] passed by address (as the exe's stack frame has them).
struct ConnectionLocals {
    neighbour_mesh: u32,
    neighbour_triangle: u32,
    neighbour_edge: u32,
    key: u32,
    unlock_flag: u32,
    center: u32,
    node: u32,
    ratio: u32,
    vertex_a: u32,
    vertex_b: u32,
    avoid_nodes: u32,
    scratch: u32,
}

impl ConnectionLocals {
    fn new(e: &mut Engine) -> Self {
        let mut a = |size| e.mem.alloc(size);
        ConnectionLocals {
            neighbour_mesh: a(4),
            neighbour_triangle: a(4),
            neighbour_edge: a(4),
            key: a(4),
            unlock_flag: a(4),
            center: a(0xc),
            node: a(4),
            ratio: a(4),
            vertex_a: a(0xc),
            vertex_b: a(0xc),
            avoid_nodes: a(0x10),
            scratch: a(0x80),
        }
    }

    fn free(self, e: &mut Engine) {
        for block in [
            self.neighbour_mesh,
            self.neighbour_triangle,
            self.neighbour_edge,
            self.key,
            self.unlock_flag,
            self.center,
            self.node,
            self.ratio,
            self.vertex_a,
            self.vertex_b,
            self.avoid_nodes,
            self.scratch,
        ] {
            e.mem.free(block);
        }
    }
}

// Typed from 006a6fa0
/// `NavMeshSearch::GetNodeConnections` (Xbox PDB): for each of the three edges of the node's
/// triangle, finds the triangle across it and, unless the link is excluded, adds the neighbour's
/// A* node (created or made cheaper) to `connections`. Always returns true.
///
/// A link is excluded when the high-level solution is set and the edge is flagged as leading to a
/// navmesh info that is not in it; when there is no neighbour, the edge's extra info has type 1,
/// or the neighbour is the node itself; when the request's centre radius is positive and the
/// neighbour's centre lies outside it; when it is a closed door the actor cannot open (or the
/// request cannot open doors); when the actor radius is above the radius setting and the
/// neighbour is flagged narrow (0x10); when the neighbour is water (0x200) and the request can
/// neither swim nor fly; and when the node lookup answers neither "created" nor "cheaper".
///
/// The link cost is the flat distance between the centres, scaled by 0.01 for 0x40 triangles, by
/// `1 + avoid cost` for the request's avoid nodes, by the sum of the static avoid nodes of
/// 0x80000000 triangles, by `0.5 + 0.5 * clamp(1 - edge width / 512)`, by the water factor (5
/// when only one side is water, 4 when both are), by 100 for a bad link and by 100 for a
/// minimal-use door; with `bTryToUseCurvedPath`, also by a turn penalty. The node's own cost is
/// added.
pub fn get_node_connections(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    node: Ptr<AStarNode>,
    connections: Ptr,
) -> bool {
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, node.addr())
    );
    let locals = ConnectionLocals::new(e);
    for edge in 0..3u32 {
        if float_precision() {
            connect_edge::<f32>(e, this, node, connections, data, edge, &locals);
        } else {
            connect_edge::<f64>(e, this, node, connections, data, edge, &locals);
        }
    }
    locals.free(e);
    true
}

/// One edge of [`get_node_connections`]; returns early where the exe continues with the next
/// edge. Its float chains keep the exe's order at the running thread's precision.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn connect_edge<R: Real>(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    node: Ptr<AStarNode>,
    connections: Ptr,
    data: u32,
    edge: u32,
    l: &ConnectionLocals,
) {
    let mesh = e.mem.u32(data);
    let triangle = e.mem.u16(data.wrapping_add(4));
    let solution = e.get(this, NavMeshSearch::pHighLevelSolution);
    if !solution.is_null() {
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(mesh), triangle)
        );
        if typed_call!(
            FAMILY,
            0x0068_f1d0,
            super::navmesh::edge_flag(e, record, edge)
        ) {
            let link = typed_call!(
                FAMILY,
                0x0068_f2c0,
                super::navmesh::link(e, record, edge as i32)
            );
            let entry = typed_call!(
                FAMILY,
                0x0069_3d30,
                super::navmesh::edge_info_at(e, Ptr::new(mesh), link)
            );
            let key = e.mem.u32(entry.wrapping_add(4));
            e.mem.set_u32(l.key, key);
            let found = typed_call!(
                crate::dispatch::FAMILY,
                0x0071_9b20,
                crate::dispatch::refs::array_find(e, solution, l.key, 0, FIND_PREDICATE)
            );
            if found == -1 {
                return;
            }
        }
    }

    let matched = typed_call!(
        FAMILY,
        0x0068_f460,
        super::navmesh::matching_edge(
            e,
            Ptr::new(mesh),
            triangle,
            edge as i32,
            Ptr::new(l.neighbour_mesh),
            Ptr::new(l.neighbour_triangle),
            Ptr::new(l.neighbour_edge)
        )
    );
    if !matched {
        return;
    }
    let extra = typed_call!(
        FAMILY,
        0x0068_f230,
        super::navmesh::edge_info(e, Ptr::new(mesh), triangle, edge as i32)
    );
    if extra != 0 && e.mem.u32(extra) == 1 {
        return;
    }
    let other_mesh = e.mem.u32(l.neighbour_mesh);
    let other_triangle = e.mem.u16(l.neighbour_triangle);
    if mesh == other_mesh && triangle == other_triangle {
        return;
    }

    let request = e.get(this, NavMeshSearch::pCurrentRequest);
    let zero = e.global::<f64>(ZERO);
    let radius = f64::from(typed_call!(FAMILY, 0x006a_78f0, center_radius(e, request)));
    if radius > zero {
        let near = l.scratch;
        typed_call!(
            FAMILY,
            0x0055_8220,
            super::navmesh::center(e, Ptr::new(other_mesh), Ptr::new(near), other_triangle)
        );
        let request_center = typed_call!(
            FAMILY,
            0x006a_7910,
            request_center(e, request, Ptr::new(l.scratch.wrapping_add(0xc)))
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(near),
                Ptr::new(l.scratch.wrapping_add(0x18)),
                request_center.cast()
            )
        );
        let measure = f64::from(typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::new(l.scratch.wrapping_add(0x18)))
        ));
        let first = f64::from(typed_call!(FAMILY, 0x006a_78f0, center_radius(e, request)));
        let second = f64::from(typed_call!(FAMILY, 0x006a_78f0, center_radius(e, request)));
        if second * first < measure {
            return;
        }
    }

    let mut door_cost = 1.0f32;
    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, Ptr::new(other_mesh), other_triangle)
    );
    if typed_call!(
        FAMILY,
        0x0069_1140,
        super::navmesh::has_flags(e, record, TRIANGLE_DOOR_FLAG)
    ) {
        if e.call(REQUEST_CANT_OPEN_DOORS, &args![request]).u8() != 0 {
            return;
        }
        let info = typed_call!(
            FAMILY,
            0x0069_9af0,
            super::navmesh_util_doors::nav_mesh_get_closed_door_info_for_triangle(
                e,
                Ptr::new(other_mesh),
                other_triangle
            )
        );
        let door_id = e.mem.u32(info.addr());
        let door = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, door_id)
        );
        if door != 0 {
            if typed_call!(FAMILY, 0x006a_79a0, ignore_locks(e, request)) == 0 {
                if e.call(DOOR_TEST_57B460, &args![door]).bool() {
                    return;
                }
                let lock = this.byte_add(TEMP_DOOR_LOCK);
                e.call(DOOR_LOCK_SET_FROM_DOOR, &args![lock, door]);
                let lock_data =
                    typed_call!(FAMILY, 0x006c_9900, super::search::at_5c(e, request.addr()));
                let can_unlock = e
                    .call(
                        DOOR_LOCK_CAN_UNLOCK,
                        &args![lock, lock_data, door, l.unlock_flag],
                    )
                    .bool();
                if !can_unlock {
                    return;
                }
            }
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
            if e.call(IS_MINIMAL_USE, &args![base]).bool() {
                door_cost = float_global(e, HUNDRED);
            }
        }
    }

    let actor_radius = typed_call!(
        FAMILY,
        0x0069_ef80,
        super::search::request_radius(e, request)
    );
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, RADIUS_SETTING)
    );
    let limit = f64::from(e.mem.f32(setting));
    if limit < actor_radius {
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(other_mesh), other_triangle)
        );
        if typed_call!(
            FAMILY,
            0x0069_1140,
            super::navmesh::has_flags(e, record, TRIANGLE_NARROW_FLAG)
        ) {
            return;
        }
    }

    let mut side_cost = 1.0f32;
    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, Ptr::new(other_mesh), other_triangle)
    );
    let other_water = typed_call!(FAMILY, 0x006a_5ec0, super::navmesh::flag_200(e, record));
    let record = typed_call!(
        FAMILY,
        0x006a_78d0,
        super::navmesh::referenced_triangle(e, Ptr::new(data))
    );
    let own_water = typed_call!(FAMILY, 0x006a_5ec0, super::navmesh::flag_200(e, record));
    if typed_call!(FAMILY, 0x006a_7940, can_swim(e, request)) == 0
        && typed_call!(FAMILY, 0x006a_7960, can_fly(e, request)) == 0
    {
        if other_water {
            return;
        }
    } else if other_water != own_water {
        side_cost = float_global(e, SIDE_CHANGE_COST);
    } else if other_water {
        side_cost = float_global(e, SAME_SIDE_COST);
    }

    let mut bad_link_cost = 1.0f32;
    let bad_nodes = e.get(this, NavMeshSearch::pBadNodes);
    if !bad_nodes.is_null() {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, bad_nodes)) {
            let link = typed_call!(
                FAMILY,
                0x006a_7af0,
                super::navmesh::entry_12_of(e, bad_nodes.cast(), index)
            );
            if e.mem.u16(link.wrapping_add(4)) == e.get(node, AStarNode::sTriangle) {
                let link = typed_call!(
                    FAMILY,
                    0x006a_7af0,
                    super::navmesh::entry_12_of(e, bad_nodes.cast(), index)
                );
                if e.mem.u32(link) == e.get(node, AStarNode::pNavMesh).addr() {
                    let link = typed_call!(
                        FAMILY,
                        0x006a_7af0,
                        super::navmesh::entry_12_of(e, bad_nodes.cast(), index)
                    );
                    if e.mem.u32(link.wrapping_add(8)) == edge {
                        bad_link_cost = float_global(e, HUNDRED);
                        break;
                    }
                }
            }
            index += 1;
        }
    }

    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(e, Ptr::new(other_mesh), Ptr::new(l.center), other_triangle)
    );
    let here = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, node.addr())
    );
    let here_center = l.scratch.wrapping_add(0x24);
    typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(e, Ptr::new(here), Ptr::new(here_center))
    );
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::new(l.center),
            Ptr::new(l.scratch.wrapping_add(0x30)),
            Ptr::new(here_center)
        )
    );
    let mut cost = typed_call!(
        FAMILY,
        0x0058_9850,
        super::point::length_2d(e, difference.cast())
    );

    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, Ptr::new(other_mesh), other_triangle)
    );
    if typed_call!(FAMILY, 0x0069_3b70, super::navmesh::flag_40(e, record)) {
        let factor = e.global::<f64>(ONE_HUNDREDTH);
        cost = scale::<R>(cost, factor);
    }

    if !request.is_null() {
        let avoid = typed_call!(
            FAMILY,
            0x0069_e390,
            super::search::first_word_at_94(e, request)
        );
        if avoid != 0 {
            let avoid_cost = typed_call!(
                FAMILY,
                0x006d_c990,
                super::avoid_node::array_cost_for_point(e, Ptr::new(avoid), Ptr::new(l.center))
            );
            if f64::from(avoid_cost) > zero {
                cost = store((load::<R>(avoid_cost) + R::ONE) * load::<R>(cost));
            }
        }
    }

    let record = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, Ptr::new(other_mesh), other_triangle)
    );
    if typed_call!(
        FAMILY,
        0x0069_1140,
        super::navmesh::has_flags(e, record, TRIANGLE_AVOID_FLAG)
    ) {
        let array: Ptr<SimpleArray> = Ptr::new(l.avoid_nodes);
        typed_call!(FAMILY, 0x006a_7f60, static_avoid_array_new(e, array));
        let found = typed_call!(
            FAMILY,
            0x0069_1660,
            super::navmesh::avoid_nodes_for_triangle(
                e,
                Ptr::new(other_mesh),
                other_triangle,
                array
            )
        );
        if found {
            let mut sum = 0.0f32;
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, array, index)
                );
                let avoid_node = e.mem.u32(slot);
                let value = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_5460,
                    crate::animation::transform::scale_of(e, Ptr::new(avoid_node))
                );
                sum = store(load::<R>(value) + load::<R>(sum));
                index += 1;
            }
            cost = store(load::<R>(cost) * load::<R>(sum));
        }
        typed_call!(FAMILY, 0x006a_7f90, static_avoid_array_dtor(e, array));
    }

    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.vertex_a));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l.vertex_b));
    let other_edge = e.mem.u32(l.neighbour_edge);
    typed_call!(
        FAMILY,
        0x0068_f0c0,
        super::navmesh::edge_points(
            e,
            Ptr::new(other_mesh),
            other_triangle,
            other_edge as i32,
            Ptr::new(l.vertex_a),
            Ptr::new(l.vertex_b)
        )
    );
    let span = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::new(l.vertex_a),
            Ptr::new(l.scratch.wrapping_add(0x3c)),
            Ptr::new(l.vertex_b)
        )
    );
    let width = typed_call!(FAMILY, 0x0058_9850, super::point::length_2d(e, span.cast()));
    let scale_value = float_global(e, EDGE_WIDTH_SCALE);
    let ratio = store(R::ONE - load::<R>(width) / load::<R>(scale_value));
    e.mem.set_f32(l.ratio, ratio);
    e.call(CLAMP, &args![l.ratio, 0.0f32.to_bits(), 1.0f32.to_bits()]);
    let ratio = e.mem.f32(l.ratio);
    let half = e.global::<f64>(HALF);
    let half_r: R = R::narrow(half);
    cost = store((load::<R>(ratio) * half_r + half_r) * load::<R>(cost));
    cost = store(load::<R>(cost) * load::<R>(side_cost));
    cost = store(load::<R>(cost) * load::<R>(bad_link_cost));
    cost = store(load::<R>(cost) * load::<R>(door_cost));

    if typed_call!(FAMILY, 0x006a_7980, try_curved_path(e, request)) != 0 {
        let goal = typed_call!(
            FAMILY,
            0x006a_6eb0,
            super::search::location_center(
                e,
                this.byte_add(GOAL_NODE).cast(),
                Ptr::new(l.scratch.wrapping_add(0x48))
            )
        );
        let start = typed_call!(
            FAMILY,
            0x006a_6eb0,
            super::search::location_center(
                e,
                this.byte_add(START_NODE).cast(),
                Ptr::new(l.scratch.wrapping_add(0x54))
            )
        );
        let from_goal = l.scratch.wrapping_add(0x60);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, start, Ptr::new(from_goal), goal)
        );
        let goal = typed_call!(
            FAMILY,
            0x006a_6eb0,
            super::search::location_center(
                e,
                this.byte_add(GOAL_NODE).cast(),
                Ptr::new(l.scratch.wrapping_add(0x48))
            )
        );
        let to_goal = l.scratch.wrapping_add(0x6c);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, Ptr::new(l.center), Ptr::new(to_goal), goal)
        );
        let start_angle =
            crate::native::to_float(e.call(GET_Z_ANGLE_FROM_VECTOR, &args![from_goal]).f64());
        let angle = crate::native::to_float(e.call(GET_Z_ANGLE_FROM_VECTOR, &args![to_goal]).f64());
        let turn_at = l.scratch.wrapping_add(0x78);
        let turn_value = store(load::<R>(angle) - load::<R>(start_angle));
        e.mem.set_f32(turn_at, turn_value);
        let minimum = float_global(e, MINUS_PI_FLOAT);
        let maximum = float_global(e, PI_FLOAT);
        e.call(
            BS_WRAP,
            &args![turn_at, minimum.to_bits(), maximum.to_bits()],
        );
        let wrapped = engine_core::x87::x87_quiet_bits(e.mem.u32(turn_at));
        let turn = typed_call!(
            FAMILY,
            0x0040_8840,
            super::point::abs(e, f32::from_bits(wrapped))
        );
        let start_distance = typed_call!(
            FAMILY,
            0x0045_7990,
            super::point::length(e, Ptr::new(from_goal))
        );
        let pi = e.global::<f64>(PI_DOUBLE);
        let pi_r: R = R::narrow(pi);
        let expected = store((pi_r - load::<R>(turn)) * load::<R>(start_distance) / pi_r);
        let distance = typed_call!(
            FAMILY,
            0x0045_7990,
            super::point::length(e, Ptr::new(to_goal))
        );
        let excess = store(load::<R>(distance) - load::<R>(expected));
        let penalty = f64::from(typed_call!(
            FAMILY,
            0x0040_8840,
            super::point::abs(e, excess)
        ));
        let penalty_scale = float_global(e, TURN_PENALTY_SCALE);
        cost = store(R::narrow(penalty) * load::<R>(penalty_scale) * load::<R>(cost));
    }

    let node_cost = typed_call!(
        FAMILY,
        0x006a_7f50,
        super::search::first_float(e, node.cast())
    );
    let total = store(R::narrow(node_cost) + load::<R>(cost));
    let key = typed_call!(
        FAMILY,
        0x006a_94f0,
        super::search::node_key(e, this.cast(), Ptr::new(other_mesh), other_triangle)
    );
    let status = typed_call!(
        FAMILY,
        0x006a_7e00,
        get_or_create_node(
            e,
            this,
            key,
            engine_core::x87::x87_quiet(total),
            Ptr::new(l.node)
        )
    );
    let neighbour: Ptr<AStarNode> = Ptr::new(e.mem.u32(l.node));
    match status {
        0 => typed_call!(
            FAMILY,
            0x006a_6ef0,
            set_node_data(e, this, neighbour, Ptr::new(other_mesh), other_triangle)
        ),
        1 => {}
        _ => return,
    }
    let parent_mesh = e.get(node, AStarNode::pNavMesh);
    e.set(neighbour, AStarNode::ParentLink_pNavMesh, parent_mesh);
    let parent_triangle = e.get(node, AStarNode::sTriangle);
    e.set(neighbour, AStarNode::ParentLink_sTriangle, parent_triangle);
    e.set(neighbour, AStarNode::ParentLink_iEdgeIndex, edge);
    e.call(ARRAY_ADD, &args![connections, l.node]);
}

// Typed from 006a6b70
/// Runs the navmesh search for `request` from the triangle `start` to the triangle `goal` (each a
/// pair: navmesh, then the 16-bit triangle at `+4`): empties the output arrays, resets the search,
/// fills the start and goal nodes with their centres, sets the queue's maximum fitness to twice
/// the start-goal distance, adds the start node with that distance as its heuristic, and keeps
/// `high_level_solution`. When there is one, it builds a local array with one entry per
/// `NavMeshInfo` of the solution that passes `0069ad00`. Then it searches (allowing a partial
/// path) into `nodes` and `links` and returns whether a goal was found.
#[allow(clippy::too_many_arguments)]
pub fn run_search(
    e: &mut Engine,
    this: Ptr<NavMeshSearch>,
    request: Ptr,
    start: Ptr,
    goal: Ptr,
    nodes: Ptr,
    links: Ptr,
    high_level_solution: Ptr,
) -> bool {
    e.set(this, NavMeshSearch::pCurrentRequest, request);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, nodes, 0)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, links, 0)
    );
    typed_call!(FAMILY, 0x006a_7c40, search_reset(e, this));

    let center = e.mem.alloc(0xc);
    let start_mesh = e.mem.u32(start.addr());
    let start_location = this.at(NavMeshSearch::start_node);
    e.set(start_location, SearchLocation::mesh, start_mesh);
    let start_triangle = e.mem.u16(start.addr().wrapping_add(4));
    e.set(start_location, SearchLocation::triangle, start_triangle);
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(e, Ptr::new(start_mesh), Ptr::new(center), start_triangle)
    );
    for i in 0..3 {
        copy_float(
            e,
            center.wrapping_add(4 * i),
            this.addr().wrapping_add(START_NODE + 8).wrapping_add(4 * i),
        );
    }

    let goal_mesh = e.mem.u32(goal.addr());
    let goal_location = this.at(NavMeshSearch::goal_node);
    e.set(goal_location, SearchLocation::mesh, goal_mesh);
    let goal_triangle = e.mem.u16(goal.addr().wrapping_add(4));
    e.set(goal_location, SearchLocation::triangle, goal_triangle);
    let goal_center = e.mem.alloc(0xc);
    let result = typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(e, Ptr::new(goal_mesh), Ptr::new(goal_center), goal_triangle)
    );
    for i in 0..3 {
        let word = e.mem.u32(result.addr().wrapping_add(4 * i));
        e.mem.set_u32(center.wrapping_add(4 * i), word);
    }
    for i in 0..3 {
        copy_float(
            e,
            center.wrapping_add(4 * i),
            this.addr().wrapping_add(GOAL_NODE + 8).wrapping_add(4 * i),
        );
    }

    let scratch = e.mem.alloc(0x48);
    let distance = start_goal_distance(e, this, scratch);
    let max_fitness = distance + distance;
    typed_call!(FAMILY, 0x006a_7d30, set_max_fitness(e, this, max_fitness));
    let heuristic = start_goal_distance(e, this, scratch.wrapping_add(0x24));
    let key = typed_call!(
        FAMILY,
        0x006a_94f0,
        super::search::node_key(e, this.cast(), Ptr::new(start_mesh), start_triangle)
    );
    typed_call!(
        FAMILY,
        0x006a_7c90,
        add_start_node(e, this, key, this.byte_add(START_NODE), heuristic,)
    );

    e.set(this, NavMeshSearch::pHighLevelSolution, high_level_solution);
    if !high_level_solution.is_null() {
        let infos = e.mem.alloc(0x10);
        let pointer = e.mem.alloc(4);
        let count = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, high_level_solution)
        );
        e.call(LOCAL_ARRAY_CONSTRUCT, &args![infos, count]);
        let mut index = 0u32;
        while index
            < typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, high_level_solution)
            )
        {
            e.call(LOCAL_POINTER_CONSTRUCT, &args![pointer]);
            let element = typed_call!(
                FAMILY,
                0x006a_7ad0,
                super::search::element(e, high_level_solution, index)
            );
            let info = e.mem.u32(element);
            if typed_call!(
                FAMILY,
                0x0069_ad00,
                super::navmesh::resolve(e, Ptr::new(info), Ptr::new(pointer))
            ) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, infos, index)
                );
                e.call(LOCAL_POINTER_ASSIGN, &args![slot, pointer]);
            }
            e.call(LOCAL_POINTER_DESTRUCT, &args![pointer]);
            index += 1;
        }
        e.call(LOCAL_ARRAY_DESTRUCT, &args![infos]);
        e.mem.free(pointer);
        e.mem.free(infos);
    }
    e.mem.free(scratch);
    e.mem.free(goal_center);
    e.mem.free(center);
    typed_call!(FAMILY, 0x006a_7d60, search(e, this, nodes, links, true))
}

/// The distance between the start and goal centres, as [`run_search`] measures it: the
/// centres through `006a6eb0` (in `search.rs`), their difference `00439ef0` and its length
/// `00457990`.
fn start_goal_distance(e: &mut Engine, this: Ptr<NavMeshSearch>, scratch: u32) -> f32 {
    let goal = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(e, this.byte_add(GOAL_NODE).cast(), Ptr::new(scratch))
    );
    let start = typed_call!(
        FAMILY,
        0x006a_6eb0,
        super::search::location_center(
            e,
            this.byte_add(START_NODE).cast(),
            Ptr::new(scratch.wrapping_add(0xc))
        )
    );
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(e, start, Ptr::new(scratch.wrapping_add(0x18)), goal,)
    );
    typed_call!(FAMILY, 0x0045_7990, super::point::length(e, difference))
}

// === next ===
