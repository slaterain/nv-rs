//! The classes of the pathing family, once each, at their PC offsets, read from the functions that
//! use them. A class read only as far as this family's code reads it says so; its size is then where
//! the last field read ends, rounded to a word. Floats are `f32` fields: their bits load and store
//! unchanged until an x87 load in the code reads them.

use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use engine_core::ptr::{Field, Inline, Ptr};

image! {
    /// A two-float point or direction (an angle's cosine and sine, an arc's ends).
    pub struct Point2 / Point2Image: 0x8 {
        0x0 x: f32,
        0x4 y: f32,
    }

    /// `BSSimpleArray` (Xbox PDB): a vtable (whose slot 1 allocates and slot 2 frees), the buffer,
    /// the count in use and the count allocated.
    pub struct SimpleArray / SimpleArrayImage: 0x10 {
        0x0 vtable: u32,
        0x4 data: u32,
        0x8 size: u32,
        0xc capacity: u32,
    }

    /// `NavMeshTriangle` (Xbox PDB): three vertex indices, three edge links (another triangle of the
    /// mesh, or `0xffff`), and the flags (bit `n` of the low three: edge `n` leads to another mesh).
    pub struct NavMeshTriangle / NavMeshTriangleImage: 0x10 {
        0x0 vertex_0: u16,
        0x2 vertex_1: u16,
        0x4 vertex_2: u16,
        0x6 link_0: u16,
        0x8 link_1: u16,
        0xa link_2: u16,
        0xc flags: u32,
    }

    /// Obstacle cutter edge through the two triangle indices and their corresponding sides.
    pub struct CutterEdge / CutterEdgeImage: 0x10 {
        0x0 head: [u32; 2],
        0x8 triangle_0: u16,
        0xa triangle_1: u16,
        0xc side_0: u16,
        0xe side_1: u16,
    }

    /// An edge's extra information: the navmesh info of the mesh on the other side and its triangle.
    pub struct EdgeInfo / EdgeInfoImage: 0xc {
        0x0 head: u32,
        0x4 info: u32,
        0x8 triangle: u16,
        0xa pad: u16,
    }

    /// The navmesh's grid of triangle lists: cells per side, a cell's width and depth, the box it
    /// covers and the cells (a triangle list of 0x10 bytes each, row by row).
    pub struct NavMeshGrid / NavMeshGridImage: 0x28 {
        0x00 side: u32,
        0x04 cell_x: f32,
        0x08 cell_y: f32,
        0x0c min_x: f32,
        0x10 min_y: f32,
        0x14 min_z: f32,
        0x18 max_x: f32,
        0x1c max_y: f32,
        0x20 max_z: f32,
        0x24 cells: u32,
    }

    /// `NavMesh` (Xbox PDB), as far as this family reads it: the parent cell (whose ground height
    /// is the water the mesh lies under), the vertices (0xc bytes each), the triangles, the edges'
    /// extra information, the door portals, closed doors, cover list, POV map, the grid, the
    /// obstacle bookkeeping and its navmesh info.
    pub struct NavMesh / NavMeshImage: 0x108 {
        0x000 head: [u32; 9],
        0x024 water: u32,
        0x028 vertices: Inline<SimpleArray> = SimpleArrayImage,
        0x038 triangles: Inline<SimpleArray> = SimpleArrayImage,
        0x048 edge_infos: Inline<SimpleArray> = SimpleArrayImage,
        0x058 door_portals: Inline<SimpleArray> = SimpleArrayImage,
        0x068 closed_doors: Inline<SimpleArray> = SimpleArrayImage,
        0x078 cover: Inline<SimpleArray> = SimpleArrayImage,
        0x088 povs: [u32; 4],
        0x098 closest_povs: Inline<SimpleArray> = SimpleArrayImage,
        0x0a8 grid: Inline<NavMeshGrid> = NavMeshGridImage,
        0x0d0 obstacles: Inline<SimpleArray> = SimpleArrayImage,
        0x0e0 obstacle_map: u32,
        0x0e4 obstacle_povs: Inline<SimpleArray> = SimpleArrayImage,
        0x0f4 avoid_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x104 info: u32,
    }

    /// `NavMeshInfo` (Xbox PDB), as far as this family reads it.
    pub struct NavMeshInfo / NavMeshInfoImage: 0x58 {
        0x00 vtable: u32,
        0x04 cell_id: u32,
        0x08 unknown_8: u32,
        0x0c cell_key: u32,
        0x10 unknown_10: [u32; 3],
        0x1c world_space: u32,
        0x20 unknown_20: [u32; 13],
        0x54 navmesh: u32,
    }

    /// The eight-byte navmesh portal record constructed for an XNVP chunk.
    pub struct NavMeshPortal / NavMeshPortalImage: 8 {
        0x0 mesh: u32,
        0x4 triangle: u16,
        0x6 pad: u16,
    }

    /// A triangle of a mesh, with a word beside it: an edge's or a node's reference.
    pub struct MeshEdge / MeshEdgeImage: 0xc {
        0x0 mesh: u32,
        0x4 triangle: u16,
        0x6 pad: u16,
        0x8 extra: u32,
    }

    /// A point on an edge of the point-of-view search.
    pub struct EdgeLocation / EdgeLocationImage: 0x18 {
        0x00 edge: Inline<MeshEdge> = MeshEdgeImage,
        0x0c point: Inline<NiPoint3> = NiPoint3Image,
    }

    /// An arc of directions: its two ends and which way it turns.
    pub struct Arc / ArcImage: 0x14 {
        0x00 first: Inline<Point2> = Point2Image,
        0x08 second: Inline<Point2> = Point2Image,
        0x10 flag: u32,
    }

    /// Two references: a triangle of a mesh and an edge, with three words after them.
    pub struct EdgePair / EdgePairImage: 0x20 {
        0x00 mesh: u32,
        0x04 triangle: u16,
        0x06 pad: u16,
        0x08 edge: Inline<MeshEdge> = MeshEdgeImage,
        0x14 word_14: u32,
        0x18 word_18: u32,
        0x1c word_1c: u32,
    }

    /// A tangent of the sphere-tangent list (after its count word): which side, the direction and
    /// the second direction.
    pub struct Tangent / TangentImage: 0x14 {
        0x00 side: u32,
        0x04 x: f32,
        0x08 y: f32,
        0x0c x2: f32,
        0x10 y2: f32,
    }

    /// A sphere: a centre and a radius.
    pub struct Sphere / SphereImage: 0x10 {
        0x0 center: Inline<NiPoint3> = NiPoint3Image,
        0xc radius: f32,
    }

    /// A search node's cost so far and estimate left (the sort key is their sum).
    pub struct SortNode / SortNodeImage: 0x8 {
        0x0 cost: f32,
        0x4 estimate: f32,
    }

    /// A hash map through its bucket count and bucket array.
    pub struct Counter / CounterImage: 0xc {
        0x0 vtable: u32,
        0x4 buckets: u32,
        0x8 bucket_array: u32,
    }

    /// The A* search's best-node queue, as far as its constructor writes it.
    pub struct AStarQueue / AStarQueueImage: 0x54 {
        0x00 best: f32,
        0x04 slots: [u32; 20],
    }

    /// `AStarSearch<NavMeshSearchNode, NavMeshSearchLink>` and the `NavMeshSearch` built on it (Xbox
    /// PDB), as far as this family reads them: the open list, the node slots, the queue, the
    /// request and the goal triangle.
    pub struct AStarSearch / AStarSearchImage: 0x2084 {
        0x0000 vtable: u32,
        0x0004 open: [u32; 4],
        0x0014 nodes: [u32; 0x7f8],
        0x1ff4 queue: Inline<AStarQueue> = AStarQueueImage,
        0x2048 unknown_2048: u32,
        0x204c unknown_204c: u32,
        0x2050 unknown_2050: u32,
        0x2054 done: u8,
        0x2055 pad: [u8; 3],
        0x2058 request: u32,
        0x205c unknown_205c: [u32; 5],
        0x2070 goal: Inline<SearchLocation> = SearchLocationImage,
    }

    /// NavMeshSearchMaxCost (Xbox PDB), through its distance limit and goal flag.
    pub struct MaxCostSearch / MaxCostSearchImage: 0x20ac {
        0x0000 base: Inline<AStarSearch> = AStarSearchImage,
        0x2084 rest_of_base: [u32; 8],
        0x20a4 max_distance: f32,
        0x20a8 has_goal: u8,
        0x20a9 pad: [u8; 3],
    }

    /// A search location: a triangle of a mesh and a point.
    pub struct SearchLocation / SearchLocationImage: 0x14 {
        0x0 mesh: u32,
        0x4 triangle: u16,
        0x6 pad: u16,
        0x8 point: Inline<NiPoint3> = NiPoint3Image,
    }

    /// The node slots of the A* search, as far as their constructor writes them.
    pub struct NodeSlots / NodeSlotsImage: 0x1fe0 {
        0x0000 slots: [u32; 0x7f7],
        0x1fdc count: u32,
    }

    /// The navmesh-info search, as far as its goal test reads it.
    pub struct InfoSearch / InfoSearchImage: 0x2078 {
        0x0000 head: [u32; 0x81d],
        0x2074 goal: u32,
    }

    /// A node of the navmesh-info search, as far as the goal test reads it.
    pub struct InfoNode / InfoNodeImage: 0xc {
        0x0 head: [u32; 2],
        0x8 info: u32,
    }

    /// A float a cost is scaled against.
    pub struct Scale / ScaleImage: 0x4 {
        0x0 value: f32,
    }

    /// `PathingRequest` (Xbox PDB), as far as its radii.
    pub struct PathingRequest / PathingRequestImage: 0x78 {
        0x00 head: [u32; 26],
        0x68 radius: f32,
        0x6c head_6c: [u32; 2],
        0x74 target_radius: f32,
    }

    /// `PathingRequestCoveredMove` (Xbox PDB), 0x10C bytes: a `PathingRequest` and the cover
    /// pointers, as far as this family reads them.
    pub struct PathingRequestCoveredMove / PathingRequestCoveredMoveImage: 0x10c {
        0x00 head: [u32; 0x32],
        0xc8 cover_location: Inline<NiPoint3> = NiPoint3Image,
        0xd4 head_d4: [u32; 0xc],
        0x104 pCombatCoverLocation: u32,
        0x108 pCombatCoverSearchInfo: u32,
    }

    /// `PathingCoverLocation` (Xbox PDB), 0x54 bytes: a `PathingLocation` and three points.
    pub struct PathingCoverLocation / PathingCoverLocationImage: 0x54 {
        0x00 head: [u32; 0xa],
        0x28 left_vertex: Inline<NiPoint3> = NiPoint3Image,
        0x34 right_vertex: Inline<NiPoint3> = NiPoint3Image,
        0x40 edge_direction: Inline<NiPoint3> = NiPoint3Image,
        0x4c tail: [u32; 2],
    }

    /// `CoverReservationInfo` (Xbox PDB): six bytes of flags.
    pub struct CoverReservationInfo / CoverReservationInfoImage: 0x6 {
        0x0 flags: [u8; 6],
    }

    /// `CombatCoverLocation` (Xbox PDB), 0x78 bytes.
    pub struct CombatCoverLocation / CombatCoverLocationImage: 0x78 {
        0x00 bDirtyFlag: bool,
        0x01 bReserved: bool,
        0x02 cCoverHeight: u8,
        0x03 pad_3: u8,
        0x04 iLocation: i32,
        0x08 cover_search_target: Inline<NiPoint3> = NiPoint3Image,
        0x14 cover_location: Inline<PathingCoverLocation> = PathingCoverLocationImage,
        0x68 iCoverLocationKey: i32,
        0x6c iCoverLocationLastMovedTimeStamp: i32,
        0x70 reservation_info: Inline<CoverReservationInfo> = CoverReservationInfoImage,
    }

    /// `PathingLOSMap` (Xbox PDB), as far as this family reads it: the triangle scores and the
    /// navmesh array.
    pub struct PathingLOSMap / PathingLOSMapImage: 0x40 {
        0x00 head: [u32; 6],
        0x18 pTriangleScores: u32,
        0x1c navmeshes: Inline<SimpleArray> = SimpleArrayImage,
        0x2c tail: [u32; 5],
    }

    /// `PathingLOSGridMap` (Xbox PDB), as far as its radius.
    pub struct PathingLOSGridMap / PathingLOSGridMapImage: 0x48 {
        0x00 head: [u32; 0x11],
        0x44 fRadius: f32,
    }

    /// `PathingRequestSafeStraightLine` (Xbox PDB), 0xBC bytes: a `PathingRequestClosePoint`
    /// (0xB8 bytes) and the target (`TESObjectREFR*`, saved as its form id).
    pub struct PathingRequestSafeStraightLine / PathingRequestSafeStraightLineImage: 0xbc {
        0x00 head: [u32; 0x2e],
        0xb8 pTarget: u32,
    }

    /// `PathingRequestLOS` (Xbox PDB), 0xD8 bytes; only the members after the `PathingRequest`
    /// base (0xB0 bytes).
    pub struct PathingRequestLOS / PathingRequestLOSImage: 0xd8 {
        0x00 head: [u32; 0x2c],
        0xb0 spLOSGridMap: u32,
        0xb4 ignore_locations: Inline<SimpleArray> = SimpleArrayImage,
        0xc4 fIgnoreLocationRadius: f32,
        0xc8 search_center: Inline<NiPoint3> = NiPoint3Image,
        0xd4 fSearchCenterRadius: f32,
    }

    /// `PathingRequestCover` (Xbox PDB), 0xEC bytes: a `PathingRequest` (0xB0 bytes) and the
    /// cover search's parameters, as far as this family reads them.
    pub struct PathingRequestCover / PathingRequestCoverImage: 0xe0 {
        0x00 head: [u32; 0x2c],
        0xb0 threat: Inline<NiPoint3> = NiPoint3Image,
        0xbc fMaxCoverDistance: f32,
        0xc0 fActorCrouchHeight: f32,
        0xc4 fMaxHeightChange: f32,
        0xc8 iMaxResults: u32,
        0xcc bCanCrouch: u8,
        0xcd bFindBothSides: u8,
        0xce bFindBehindTarget: u8,
        0xcf bSortFarthestFirst: u8,
        0xd0 bSortDistanceFromTarget: u8,
        0xd1 bHideCover: u8,
        0xd4 distance_projection_vector: Inline<NiPoint3> = NiPoint3Image,
    }

    /// `PathingRequestFlee` (Xbox PDB), 0xB4 bytes: a `PathingRequest` (0xB0 bytes) and the flee
    /// distance.
    pub struct PathingRequestFlee / PathingRequestFleeImage: 0xB4 {
        0x00 head: [u32; 44],
        0xB0 fMinFleeDistance: f32,
    }

    /// `PathingRequestClosePoint` (Xbox PDB), 0xB8 bytes: a `PathingRequest` (0xB0 bytes) and the
    /// minimum and maximum distance of the point searched.
    pub struct PathingRequestClosePoint / PathingRequestClosePointImage: 0xB8 {
        0x00 head: [u32; 44],
        0xB0 fMinDistance: f32,
        0xB4 fMaxDistance: f32,
    }

    /// `PathingRequestOptimalLocation` (Xbox PDB), 0xC0 bytes: a `PathingRequest` (0xB0 bytes) and
    /// four distances.
    pub struct PathingRequestOptimalLocation / PathingRequestOptimalLocationImage: 0xC0 {
        0x00 head: [u32; 44],
        0xB0 fMinDistance: f32,
        0xB4 fMaxDistance: f32,
        0xB8 fAbsoluteMinDistance: f32,
        0xBC fAbsoluteMaxDistance: f32,
    }

    /// `PathingRequestHide` (Xbox PDB), 0xDC bytes: a `PathingRequest` (0xB0 bytes), the threat's
    /// `PathingLocation` (+0xB0, 0x28 bytes) and the hide distance.
    pub struct PathingRequestHide / PathingRequestHideImage: 0xDC {
        0x00 head: [u32; 44],
        0xB0 threat_location: [u32; 10],
        0xD8 fMinHideDistance: f32,
    }

    /// `PathingRequestCoveredMove` (Xbox PDB), 0x10C bytes: a `PathingRequest` (0xB0 bytes), the
    /// attacker fields, both locations, the flags, both arrays and the two pointers.
    pub struct PathingRequestCoveredMove / PathingRequestCoveredMoveImage: 0x10C {
        0x00 head: [u32; 44],
        0xB0 attacker_radius: f32,
        0xB4 attacker_speed: f32,
        0xB8 attacker_height: f32,
        0xBC attacker_sneak_height: f32,
        0xC0 attacker_health: f32,
        0xC4 location_index: u32,
        0xC8 cover_location: Inline<NiPoint3> = NiPoint3Image,
        0xD4 target_location: Inline<NiPoint3> = NiPoint3Image,
        0xE0 has_target_location: u8,
        0xE1 finished: u8,
        0xE2 pad: [u8; 2],
        0xE4 unreachable_cover_locations: Inline<SimpleArray> = SimpleArrayImage,
        0xF4 target_locations: Inline<SimpleArray> = SimpleArrayImage,
        0x104 combat_cover_location: Ptr,
        0x108 combat_cover_search_info: Ptr,
    }

    /// `TeleportPath` (Xbox PDB), 0x38 bytes: the spaces and doors arrays and the start and
    /// end points.
    pub struct TeleportPath / TeleportPathImage: 0x38 {
        0x00 spaces: Inline<SimpleArray> = SimpleArrayImage,
        0x10 doors: Inline<SimpleArray> = SimpleArrayImage,
        0x20 start: Inline<NiPoint3> = NiPoint3Image,
        0x2c end: Inline<NiPoint3> = NiPoint3Image,
    }

    /// A path smoother node, as far as its flag byte.
    pub struct SmootherNode / SmootherNodeImage: 0x44 {
        0x00 head: [u32; 16],
        0x40 flag: u8,
        0x41 pad: [u8; 3],
    }

    /// `PathingLocation` (Xbox PDB): a point, the navmesh info and triangle it is on (or `0xffff`), the
    /// cell or world space it is in and its cell key, and flags.
    pub struct PathingLocation / PathingLocationImage: 0x28 {
        0x00 vtable: u32,
        0x04 point: Inline<NiPoint3> = NiPoint3Image,
        0x10 info: u32,
        0x14 unknown_14: u32,
        0x18 cell: u32,
        0x1c world_space: u32,
        0x20 cell_key: u32,
        0x24 triangle: u16,
        0x26 flags: u8,
        0x27 pad: u8,
    }

    /// `PathingAvoidNode` (Xbox PDB): a point, or a segment from one point to another, with a
    /// radius, a cost and a type (0 or 2: the point; 1: the segment; else: neither).
    pub struct PathingAvoidNode / PathingAvoidNodeImage: 0x24 {
        0x00 start: Inline<NiPoint3> = NiPoint3Image,
        0x0c end: Inline<NiPoint3> = NiPoint3Image,
        0x18 radius: f32,
        0x1c cost: f32,
        0x20 kind: u32,
    }

    /// `NavMeshStaticAvoidNode` (Xbox PDB), 0x28 bytes: a `PathingAvoidNode` and the triangle it
    /// sits on.
    pub struct StaticAvoidNode / StaticAvoidNodeImage: 0x28 {
        0x00 base: Inline<PathingAvoidNode> = PathingAvoidNodeImage,
        0x24 triangle: u16,
        0x26 pad: u16,
    }

    /// A virtual pathing node stores its location inline and may refer to a door.
    pub struct VirtualPathingNode / VirtualPathingNodeImage: 0x30 {
        0x00 flags: u32,
        0x04 location: Inline<PathingLocation> = PathingLocationImage,
        0x2c door: u32,
    }

    /// `PathingSolution` (Xbox PDB), 0x44 bytes: the `NiRefObject` base, the virtual node array,
    /// the loaded node range, the current pathing node array and the incomplete-path flag.
    pub struct PathingSolution / PathingSolutionImage: 0x44 {
        0x00 head: [u32; 2],
        0x08 virtual_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x18 first_loaded_node: i32,
        0x1c last_loaded_node: i32,
        0x20 current_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x30 unknown_30: [u32; 4],
        0x40 incomplete: u8,
        0x41 pad: [u8; 3],
    }

    /// `PathingCoverLocation` (Xbox PDB), 0x54 bytes: a `PathingLocation` followed by three
    /// points.
    pub struct PathingCoverLocation / PathingCoverLocationImage: 0x54 {
        0x00 location: Inline<PathingLocation> = PathingLocationImage,
        0x28 point_28: Inline<NiPoint3> = NiPoint3Image,
        0x34 point_34: Inline<NiPoint3> = NiPoint3Image,
        0x40 point_40: Inline<NiPoint3> = NiPoint3Image,
        0x4c tail: [u32; 2],
    }

    /// `CoverReservationInfo` (Xbox PDB), six bytes of flags.
    pub struct CoverReservationInfo / CoverReservationInfoImage: 0x06 {
        0x00 flags: [u8; 6],
    }

    /// `CombatCoverLocation` (Xbox PDB), 0x78 bytes: the flags, the location key, the search
    /// target, the cover location, the key and time stamp and the reservation info.
    pub struct CombatCoverLocation / CombatCoverLocationImage: 0x78 {
        0x00 dirty: u8,
        0x01 reserved: u8,
        0x02 cover_height: u8,
        0x03 pad: u8,
        0x04 location_key: i32,
        0x08 search_target: Inline<NiPoint3> = NiPoint3Image,
        0x14 cover_location: Inline<PathingCoverLocation> = PathingCoverLocationImage,
        0x68 cover_location_key: i32,
        0x6c last_moved_time_stamp: i32,
        0x70 reservation_info: Inline<CoverReservationInfo> = CoverReservationInfoImage,
    }

    /// `CombatCoverSearchInfo` (Xbox PDB), 0x3C bytes: the target and center points, the radius,
    /// the time stamp, the cover location array and the previous key, state and flag.
    pub struct CombatCoverSearchInfo / CombatCoverSearchInfoImage: 0x3c {
        0x00 target_location: Inline<NiPoint3> = NiPoint3Image,
        0x0c center: Inline<NiPoint3> = NiPoint3Image,
        0x18 radius: f32,
        0x1c time_stamp: f32,
        0x20 cover_locations: Inline<SimpleArray> = SimpleArrayImage,
        0x30 previous_cover_location_key: i32,
        0x34 previous_cover_state: i32,
        0x38 used_last_seen_location: u8,
        0x39 pad: [u8; 3],
    }
}

/// Vertex `i` of a triangle (the exe indexes the words from the start, `i` unchecked).
pub const fn vertex_field(i: u32) -> Field<NavMeshTriangle, u16> {
    Field::new(i.wrapping_mul(2))
}

/// Edge link `i` of a triangle.
pub const fn link_field(i: u32) -> Field<NavMeshTriangle, u16> {
    Field::new(6u32.wrapping_add(i.wrapping_mul(2)))
}

/// The vtable `PathingLocation`'s constructors install.
pub const PATHING_LOCATION_VTABLE: u32 = 0x0102_583c;
