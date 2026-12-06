//! The `NavMeshObstacleManager`'s portal reconnection after a round of obstacle tasks
//! (`006c3ba0`), and the joins of one or both sides of a portal (`006c4390`, `006c4460`).

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::layout::{MeshEdge, NavMesh, NavMeshInfo, NavMeshTriangle, SimpleArray};
use super::obstacle_manager::{array_at, array_size, pointer_get};
use super::{
    copy_point, float_global, navmesh, navmesh_records, point, pov, search, triangle, FAMILY,
};
use crate::extra_data;

/// Callees.
const HOLDER_POINTER: u32 = 0x0045_8b50;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MATCHING_EDGE_DEFAULT: u32 = 0x0062_40d0;
const NAVMESH_MATCHING_EDGE: u32 = 0x0068_f340;
const EDGE_RECORD_DEFAULT: u32 = 0x0069_23c0;

/// The text logged for a bad triangle index.
const BAD_TRIANGLE_MESSAGE: u32 = 0x0106_c548;
/// The squared x-y distance under which two portal ends meet (a float, 2500.0).
const PORTAL_SQUARED_DISTANCE: u32 = 0x0106_c3a0;
/// The triangle flag that keeps a partner triangle from being joined.
const PARTNER_REFUSED_FLAG: u32 = 0x20;

/// The manager's `ProcessedTasks` offset.
const PROCESSED_TASKS: u32 = 0x14c;
/// `ObstacleTaskData` fields: `pInfo`, `spSrcMesh`, `spNewNavMesh`, the two arrays of 12-byte
/// portal records of `PortalSwaps` and `bPortalModified`.
const TASK_INFO: u32 = 0x18;
const TASK_SOURCE_MESH: u32 = 0x1c;
const TASK_NEW_MESH: u32 = 0x20;
const TASK_PORTAL_SWAPS: u32 = 0x34;
const TASK_SECOND_PORTAL_ARRAY: u32 = 0x44;
const TASK_PORTAL_MODIFIED: u32 = 0x54;
/// A 12-byte portal record: a word, the triangle index (`u16` at `+4`) and the edge (`u32` at
/// `+8`).
const RECORD_TRIANGLE: u32 = 4;
const RECORD_EDGE: u32 = 8;

/// The low 16 bits of a word (what the exe keeps of `AX`).
fn low_half(value: u32) -> u16 {
    let [low, high, _, _] = value.to_le_bytes();
    u16::from_le_bytes([low, high])
}

/// The navmesh held by the `NiPointer<NavMesh>` slot at `slot`.
fn held_navmesh(e: &mut Engine, slot: u32) -> Ptr<NavMesh> {
    Ptr::new(pointer_get(e, slot))
}

/// The task at element `index` of `tasks`.
fn task_at(e: &mut Engine, tasks: u32, index: u32) -> u32 {
    let element = array_at(e, tasks, index);
    e.mem.u32(element)
}

/// Whether the task's `spNewNavMesh` holds a navmesh (`00458b50`).
fn has_new_navmesh(e: &mut Engine, task: u32) -> bool {
    e.call(HOLDER_POINTER, &args![task + TASK_NEW_MESH]).u32() != 0
}

/// Element `index` of an array of 12-byte records (`006a1440`).
fn record_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006a_1440,
        navmesh::entry_12(e, Ptr::<SimpleArray>::new(array), index)
    )
}

/// Removes element `index` of an array of 12-byte records (`00691c90`).
fn remove_record(e: &mut Engine, array: u32, index: u32) {
    typed_call!(
        FAMILY,
        0x0069_1c90,
        search::remove_entries_12(e, Ptr::<SimpleArray>::new(array), index, 1)
    );
}

/// The copy constructor of a 12-byte portal record (`006c4350`) from `source` into `to`.
fn copy_record(e: &mut Engine, to: u32, source: u32) {
    typed_call!(
        FAMILY,
        0x006c_4350,
        pov::mesh_edge_new(e, Ptr::<MeshEdge>::new(to), Ptr::new(source))
    );
}

/// The number of triangles of the navmesh held at `slot` (`00558200`).
fn triangle_count(e: &mut Engine, slot: u32) -> u32 {
    let navmesh = held_navmesh(e, slot);
    typed_call!(FAMILY, 0x0055_8200, navmesh::triangle_count(e, navmesh))
}

/// Triangle `index` of the navmesh held at `slot` (`005582f0`).
fn triangle_of(e: &mut Engine, slot: u32, index: u16) -> Ptr<NavMeshTriangle> {
    let navmesh = held_navmesh(e, slot);
    typed_call!(FAMILY, 0x0055_82f0, navmesh::triangle(e, navmesh, index))
}

/// A navmesh holder made null (`0042fb00`), assigned from another (`0042f4c0`) and released
/// (`0042fa40`).
fn holder_new(e: &mut Engine, holder: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb00,
        extra_data::arrays::navmesh_ptr_null(e, holder)
    );
}

fn holder_assign(e: &mut Engine, holder: u32, source: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_f4c0,
        extra_data::arrays::element_assign(e, holder, source)
    );
}

fn holder_drop(e: &mut Engine, holder: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_fa40,
        extra_data::arrays::navmesh_ptr_drop(e, holder)
    );
}

/// What [`join_portals`] and [`link_portal`] do with one side of a portal: builds an edge record
/// from `source` (default constructor `006923c0`, then the word at `+0` and the `u16` at `+4`
/// copied to `+4` and `+8`), appends it to the extra edge information of the navmesh held at
/// `navmesh_slot` (`00691020`) and points the edge `triangle_record` names (its triangle and edge)
/// at the new entry (`00690e30`).
fn link_portal_side(e: &mut Engine, navmesh_slot: u32, triangle_record: u32, source: u32) {
    e.with_stack(0x10, |e, record| {
        e.call(EDGE_RECORD_DEFAULT, &args![record]);
        let first = e.mem.u32(source);
        e.mem.set_u32(record.addr() + 4, first);
        let second = e.mem.u16(source + RECORD_TRIANGLE);
        e.mem.set_u16(record.addr() + 8, second);
        let navmesh = held_navmesh(e, navmesh_slot);
        let number = low_half(typed_call!(
            FAMILY,
            0x0069_1020,
            navmesh_records::append_edge_info(e, navmesh, record)
        ));
        let edge = e.mem.u32(triangle_record + RECORD_EDGE);
        let index = e.mem.u16(triangle_record + RECORD_TRIANGLE);
        let linked = triangle_of(e, navmesh_slot, index);
        typed_call!(
            FAMILY,
            0x0069_0e30,
            triangle::set_edge_info(e, linked, edge, number)
        );
    });
}

// Typed from 006c4390
/// Joins two navmeshes' portals (`thiscall` on the manager, which it does not use):
/// `first_navmesh` and `second_navmesh` are `NiPointer<NavMesh>` slots and `first_portal` /
/// `second_portal` portal records. First the triangle `first_portal` names in the first navmesh
/// is linked with the edge record built from `second_portal`, then the triangle `second_portal`
/// names in the second navmesh with the one built from `first_portal`. Returns true.
pub fn join_portals(
    e: &mut Engine,
    _this: Ptr,
    first_navmesh: u32,
    first_portal: u32,
    second_navmesh: u32,
    second_portal: u32,
) -> bool {
    link_portal_side(e, first_navmesh, first_portal, second_portal);
    link_portal_side(e, second_navmesh, second_portal, first_portal);
    true
}

// Typed from 006c4460
/// Links one side of a portal (`thiscall` on the manager, which it does not use): the triangle
/// `portal` names in the navmesh held at `navmesh`, with the edge record built from `other`.
/// Returns true.
pub fn link_portal(e: &mut Engine, _this: Ptr, navmesh: u32, portal: u32, other: u32) -> bool {
    link_portal_side(e, navmesh, portal, other);
    true
}

// Typed from 006c3ba0
/// `NavMeshObstacleManager::ReconnectPortals` (Xbox PDB): after a round of obstacle tasks, joins
/// the portals the tasks cut. For every processed task with a new navmesh, every portal record of
/// its `PortalSwaps` is looked at; a removed record leaves the next one at the same index. A
/// record whose triangle index is out of range is logged and skipped. Otherwise its edge's two
/// ends are compared with those of the portal records of every other task with a new navmesh:
/// when each end is within the portal distance (squared x-y distance under the float at
/// `0106c3a0`) of the other's opposite end, the two triangles are joined ([`join_portals`]), both
/// tasks get `bPortalModified` and both records are removed. A record without a partner there is
/// tried against the task's second array: `GetMatchingEdge` on the source mesh names the
/// partner's `NavMeshInfo`, whose navmesh is the new one of the processed task with that info, or
/// else the info's own (`0069ad00`). Without a navmesh, when the source mesh has extra edge
/// information for the edge, only this side is linked ([`link_portal`]) and the record removed;
/// with one, a partner triangle in range and without flag `0x20` whose edge ends meet this
/// record's is joined, this task (and the partner's, if any) gets `bPortalModified` and the record
/// is removed. Always returns true.
pub fn reconnect_portals(e: &mut Engine, this: Ptr) -> bool {
    let tasks = this.addr() + PROCESSED_TASKS;
    let count = array_size(e, tasks);
    e.with_stack(0x150, |e, frame| {
        let top = frame.addr() + 0x150;
        let mut task_index = 0;
        while task_index < count {
            let task = task_at(e, tasks, task_index);
            if has_new_navmesh(e, task) {
                let portals = task + TASK_PORTAL_SWAPS;
                let mut portal_index = 0;
                while portal_index < array_size(e, portals) {
                    let round = Round {
                        this,
                        top,
                        tasks,
                        count,
                        task_index,
                        task,
                    };
                    if !reconnect_portal(e, &round, portal_index) {
                        portal_index += 1;
                    }
                }
            }
            task_index += 1;
        }
    });
    true
}

/// What [`reconnect_portal`] needs of [`reconnect_portals`]: the manager, the top of the frame the
/// exe keeps its locals in, `ProcessedTasks` with its count, and the task looked at with its
/// index.
struct Round {
    this: Ptr,
    top: u32,
    tasks: u32,
    count: u32,
    task_index: u32,
    task: u32,
}

impl Round {
    /// The local `below` bytes under the frame's top.
    fn at(&self, below: u32) -> u32 {
        self.top - below
    }
}

/// One portal record of [`reconnect_portals`] (index `portal_index` of the task's `PortalSwaps`):
/// true when the record was removed (the caller looks at the same index again), false when it
/// stays.
fn reconnect_portal(e: &mut Engine, round: &Round, portal_index: u32) -> bool {
    let task = round.task;
    let portals = task + TASK_PORTAL_SWAPS;
    let record = round.at(0x38);
    let entry = record_at(e, portals, portal_index);
    copy_record(e, record, entry);
    let triangle = u32::from(e.mem.u16(record + RECORD_TRIANGLE));
    if triangle >= triangle_count(e, task + TASK_NEW_MESH) {
        e.call(LOG_MESSAGE, &args![BAD_TRIANGLE_MESSAGE]);
        return false;
    }
    let (first_end, second_end) = (round.at(0x48), round.at(0x2c));
    edge_end_points(
        e,
        task + TASK_NEW_MESH,
        record,
        (round.at(0xdc), round.at(0xe4)),
        (first_end, second_end),
    );
    if join_other_task(e, round, portal_index, (first_end, second_end)) {
        return true;
    }
    join_second_array(e, round, portal_index, (first_end, second_end))
}

/// The partner of the record at `round.at(0x38)` among the portal records of the other tasks
/// with a new navmesh; true when one was joined and both records removed.
fn join_other_task(e: &mut Engine, round: &Round, portal_index: u32, ends: (u32, u32)) -> bool {
    let (first_end, second_end) = ends;
    let task = round.task;
    let record = round.at(0x38);
    let mut other_index = 0;
    while other_index < round.count {
        if other_index == round.task_index {
            other_index += 1;
            continue;
        }
        let other = task_at(e, round.tasks, other_index);
        if has_new_navmesh(e, other) {
            let other_portals = other + TASK_PORTAL_SWAPS;
            let other_record = round.at(0x70);
            let mut other_portal = 0;
            while other_portal < array_size(e, other_portals) {
                let entry = record_at(e, other_portals, other_portal);
                copy_record(e, other_record, entry);
                let other_triangle = u32::from(e.mem.u16(other_record + RECORD_TRIANGLE));
                if other_triangle >= triangle_count(e, other + TASK_NEW_MESH) {
                    e.call(LOG_MESSAGE, &args![BAD_TRIANGLE_MESSAGE]);
                    other_portal += 1;
                    continue;
                }
                let (other_first, other_second) = (round.at(0x64), round.at(0x7c));
                edge_end_points(
                    e,
                    other + TASK_NEW_MESH,
                    other_record,
                    (round.at(0xec), round.at(0xf4)),
                    (other_first, other_second),
                );
                if ends_are_close(e, second_end, other_first, round.at(0x100))
                    && ends_are_close(e, first_end, other_second, round.at(0x10c))
                {
                    typed_call!(
                        FAMILY,
                        0x006c_4390,
                        join_portals(
                            e,
                            round.this,
                            task + TASK_NEW_MESH,
                            record,
                            other + TASK_NEW_MESH,
                            other_record,
                        )
                    );
                    e.mem.set_u8(task + TASK_PORTAL_MODIFIED, 1);
                    e.mem.set_u8(other + TASK_PORTAL_MODIFIED, 1);
                    remove_record(e, task + TASK_PORTAL_SWAPS, portal_index);
                    remove_record(e, other_portals, other_portal);
                    return true;
                }
                other_portal += 1;
            }
        }
        other_index += 1;
    }
    false
}

/// The partner of the record at `round.at(0x38)` from the task's second array of portal records;
/// true when this side was linked or joined and the record removed.
fn join_second_array(e: &mut Engine, round: &Round, portal_index: u32, ends: (u32, u32)) -> bool {
    let (first_end, second_end) = ends;
    let task = round.task;
    let portals = task + TASK_PORTAL_SWAPS;
    let record = round.at(0x38);
    let second_portals = task + TASK_SECOND_PORTAL_ARRAY;
    let mut second_index = 0;
    while second_index < array_size(e, second_portals) {
        let entry = record_at(e, second_portals, second_index);
        let partner_edge = round.at(0x8c);
        copy_record(e, partner_edge, entry);
        let matching = round.at(0x98);
        e.call(MATCHING_EDGE_DEFAULT, &args![matching]);
        let source_mesh = held_navmesh(e, task + TASK_SOURCE_MESH);
        let has_match = e
            .call(
                NAVMESH_MATCHING_EDGE,
                &args![source_mesh, partner_edge, matching],
            )
            .bool();
        if !has_match || e.mem.u32(partner_edge) == e.mem.u32(matching) {
            second_index += 1;
            continue;
        }
        let holder = round.at(0xa0);
        let partner_task_slot = round.at(0x9c);
        holder_new(e, holder);
        e.mem.set_u32(partner_task_slot, 0);
        let mut scan = 0;
        while scan < round.count {
            let candidate = task_at(e, round.tasks, scan);
            if e.mem.u32(candidate + TASK_INFO) == e.mem.u32(matching) {
                let candidate = task_at(e, round.tasks, scan);
                holder_assign(e, holder, candidate + TASK_NEW_MESH);
                let candidate = task_at(e, round.tasks, scan);
                e.mem.set_u32(partner_task_slot, candidate);
                break;
            }
            scan += 1;
        }
        if pointer_get(e, holder) == 0 {
            let info = Ptr::<NavMeshInfo>::new(e.mem.u32(matching));
            typed_call!(
                FAMILY,
                0x0069_ad00,
                navmesh::resolve(e, info, Ptr::new(holder))
            );
            e.mem.set_u32(partner_task_slot, 0);
        }
        if pointer_get(e, holder) == 0 {
            let entry = record_at(e, second_portals, second_index);
            let own_edge = round.at(0xb0);
            copy_record(e, own_edge, entry);
            let edge = e.mem.u32(own_edge + RECORD_EDGE);
            let index = e.mem.u16(own_edge + RECORD_TRIANGLE);
            let source_mesh = held_navmesh(e, task + TASK_SOURCE_MESH);
            let extra = typed_call!(
                FAMILY,
                0x0068_f230,
                navmesh::edge_info(e, source_mesh, index, edge as i32)
            );
            if extra != 0 {
                let extra_record = round.at(0xbc);
                let mesh = e.mem.u32(extra + 4);
                let extra_triangle = e.mem.u16(extra + 8);
                typed_call!(
                    FAMILY,
                    0x0069_a660,
                    pov::triangle_ref_set(e, Ptr::new(extra_record), mesh, extra_triangle)
                );
                typed_call!(
                    FAMILY,
                    0x006c_4460,
                    link_portal(e, round.this, task + TASK_NEW_MESH, record, extra_record)
                );
                remove_record(e, portals, portal_index);
                holder_drop(e, holder);
                return true;
            }
            holder_drop(e, holder);
            second_index += 1;
            continue;
        }
        let partner_triangle = e.mem.u16(matching + RECORD_TRIANGLE);
        if u32::from(partner_triangle) >= triangle_count(e, holder) {
            holder_drop(e, holder);
            second_index += 1;
            continue;
        }
        let partner = triangle_of(e, holder, partner_triangle);
        if typed_call!(
            FAMILY,
            0x0069_1140,
            navmesh::has_flags(e, partner, PARTNER_REFUSED_FLAG)
        ) {
            holder_drop(e, holder);
            second_index += 1;
            continue;
        }
        let (partner_first, partner_second) = (round.at(0xc8), round.at(0xd4));
        edge_end_points(
            e,
            holder,
            matching,
            (round.at(0x114), round.at(0x11c)),
            (partner_first, partner_second),
        );
        if ends_are_close(e, second_end, partner_first, round.at(0x128))
            && ends_are_close(e, first_end, partner_second, round.at(0x134))
        {
            typed_call!(
                FAMILY,
                0x006c_4390,
                join_portals(
                    e,
                    round.this,
                    task + TASK_NEW_MESH,
                    record,
                    holder,
                    matching,
                )
            );
            e.mem.set_u8(task + TASK_PORTAL_MODIFIED, 1);
            let partner_task = e.mem.u32(partner_task_slot);
            if partner_task != 0 {
                e.mem.set_u8(partner_task + TASK_PORTAL_MODIFIED, 1);
            }
            remove_record(e, portals, portal_index);
            holder_drop(e, holder);
            return true;
        }
        holder_drop(e, holder);
        second_index += 1;
    }
    false
}

/// The two end points of the edge the portal record at `record` names (its triangle and edge) in
/// the navmesh held at `navmesh_slot`: `NavMesh::GetEdgeVertices` fills the pair of vertex
/// addresses at `outputs.0` for the first end and at `outputs.1` for the second; the vertices are
/// copied to `points.0` and `points.1`.
fn edge_end_points(
    e: &mut Engine,
    navmesh_slot: u32,
    record: u32,
    outputs: (u32, u32),
    points: (u32, u32),
) {
    let edge = e.mem.u32(record + RECORD_EDGE) as i32;
    let index = e.mem.u16(record + RECORD_TRIANGLE);
    let navmesh = held_navmesh(e, navmesh_slot);
    let pair = typed_call!(
        FAMILY,
        0x0068_f040,
        navmesh::edge_vertices(e, navmesh, Ptr::new(outputs.0), index, edge)
    );
    let vertex = e.mem.u32(pair.addr());
    copy_point(e, Ptr::new(vertex), Ptr::new(points.0));
    let navmesh = held_navmesh(e, navmesh_slot);
    let pair = typed_call!(
        FAMILY,
        0x0068_f040,
        navmesh::edge_vertices(e, navmesh, Ptr::new(outputs.1), index, edge)
    );
    let vertex = e.mem.u32(pair.addr() + 4);
    copy_point(e, Ptr::new(vertex), Ptr::new(points.1));
}

/// Whether `first - second` (into `difference`, `00439ef0`) is shorter than the portal distance:
/// its squared x-y length (`00595c80`) under the float at `0106c3a0`.
fn ends_are_close(e: &mut Engine, first: u32, second: u32, difference: u32) -> bool {
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        point::subtract(e, Ptr::new(first), Ptr::new(difference), Ptr::new(second))
    );
    let squared = typed_call!(FAMILY, 0x0059_5c80, point::length_xy_squared(e, difference));
    squared < float_global(e, PORTAL_SQUARED_DISTANCE)
}
