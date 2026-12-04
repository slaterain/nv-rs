//! Pathing locations: a point with the navmesh triangle and the cell or world space it is in.

use super::layout::{
    NavMesh, NavMeshInfo, PathingLocation, SimpleArray, VirtualPathingNode, PATHING_LOCATION_VTABLE,
};
use super::navmesh::{self, is_loaded, parent_world_space, resolve, NO_TRIANGLE};
use super::search;
use super::{copy_point, double_global, float_global, point, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// Callees.
const CELL_AT: u32 = 0x0058_7630;
const INTERIOR_CELL: u32 = 0x006b_77b0;
/// `TESObjectREFR` helpers: the parent cell (`008d6f30`) and `GetWorldSpace` (`00575d70`).
const REFERENCE_CELL: u32 = 0x008d_6f30;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
/// `TES` helpers: `005f36f0` returns the interior cell, `004fd3e0` is `TES::GetWorldSpace`.
const TES_INTERIOR_CELL: u32 = 0x005f_36f0;
const TES_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `BGSWorldLocation::GetCellOrWorld(&cell, &worldspace)`.
const WORLD_LOCATION_CELL_OR_WORLD: u32 = 0x0052_7990;
/// `TESWorldSpace::GetKeyForWorldCoord(position)` (cdecl) and `GetCellFromWorldCoord(position)`.
const WORLD_SPACE_KEY_FOR_COORD: u32 = 0x0058_7440;
const WORLD_SPACE_CELL_FROM_COORD: u32 = 0x0058_7550;
/// `TESObjectCELL` accessors: `00425fd0` (tested before the worldspace is asked for),
/// `GetWorldSpace`, `GetDataX`, `GetDataY`; and `00587410(x, y)` builds the cell key.
const CELL_TEST: u32 = 0x0042_5fd0;
const CELL_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_DATA_X: u32 = 0x0054_4c30;
const CELL_DATA_Y: u32 = 0x0054_4c60;
const CELL_KEY_FROM_GRID: u32 = 0x0058_7410;
/// `00450ff0`: a cell test the resolving functions ask for.
const CELL_IS_KIND: u32 = 0x0045_0ff0;
/// `NavMeshInfo` helpers: `0068f320` (flag `0x10`), `006286d0` (the bounds pointer).
const INFO_IS_DISABLED: u32 = 0x0068_f320;
const INFO_BOUNDS: u32 = 0x0062_86d0;
/// `NavMeshBounds` helpers: `0069bea0(position)` and `0069c070(out, position)`.
const BOUNDS_CONTAIN: u32 = 0x0069_bea0;
const BOUNDS_OFFSET_TO: u32 = 0x0069_c070;
/// `NavMesh::FindInterectingEdge2` (`00698160`) and the `NiPointer` mesh test (`00458b50`).
const NAV_MESH_FIND_INTERSECTING_EDGE: u32 = 0x0069_8160;
const NI_POINTER_HAS_MESH: u32 = 0x0045_8b50;
/// `NiPoint3::operator*` by a scale (`0045bb20`, `thiscall(point, out, scale)`).
const POINT_SCALE: u32 = 0x0045_bb20;
/// `BSSimpleArray`s: add a value by address (`007cb2e0`), copy into another array (`006e5330`),
/// remove `count` items at an index (`009a4320`), empty the array (`008454f0(array, free)`),
/// find with a comparison (`00719b20(array, &value, start, compare)`), construct/destroy a plain
/// array (`005e0510`, `005e0540`); `009a3830` is the comparison given to the find.
const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_COPY_TO: u32 = 0x006e_5330;
const ARRAY_REMOVE: u32 = 0x009a_4320;
const ARRAY_EMPTY: u32 = 0x0084_54f0;
const ARRAY_FIND: u32 = 0x0071_9b20;
const ARRAY_CONSTRUCT: u32 = 0x005e_0510;
const ARRAY_DESTROY: u32 = 0x005e_0540;
const POINTER_EQUAL: u32 = 0x009a_3830;
/// `0076b610(list)`: a test of the candidate list that rules the connectivity check out.
const LIST_TEST: u32 = 0x0076_b610;
/// Scrap-heap array: destructor (`006cf340`), vtable (`0106c968`), `MemoryManager` (`00401020`),
/// the thread's scrap heap (`00aa42e0`).
const SCRAP_ARRAY_DESTROY: u32 = 0x006c_f340;
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_c968;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// `Pathing::CheckLineOfSight_ov2(location, &point, 0, 0)` (cdecl) and `005c3420(location, out)`.
const CHECK_LINE_OF_SIGHT: u32 = 0x006d_7490;
const GET_POSITION: u32 = 0x005c_3420;
/// `sprintf_s(buffer, size, format, ...)`.
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// Save and load: `SaveGame(buffer, data, size, 0)` (`00865e50`), `SaveFormID(id, 0)`
/// (`00865db0`), `SaveFormID_ov2(form, 0)` (`00865df0`); `LoadGame(buffer, data, size)`
/// (`00864980`), `LoadFormID_ov2(buffer, &id)` (`008648e0`), `LoadFormID(buffer)` (`008648a0`).
const SAVE_BYTES: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5db0;
const SAVE_FORM: u32 = 0x0086_5df0;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
const LOAD_FORM: u32 = 0x0086_48a0;
/// `TES::GetNavMeshInfoMap` (`0045af00`), `TESForm` lookup (`004839c0`), `__RTDynamicCast`.
const TES_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const LOOK_UP_FORM: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The run-time type descriptors of the load's dynamic casts.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_CELL: u32 = 0x0118_3fb4;
const TYPE_WORLD_SPACE: u32 = 0x0118_3fd0;
/// `TES::GetHeight` (`0045cbc0(position, cell)`, `ST0` the ground height).
const TES_GROUND_HEIGHT: u32 = 0x0045_cbc0;
/// `TES` singleton pointer (`011dea10`) and the player character pointer (`011dea3c`).
const TES_SINGLETON: u32 = 0x011d_ea10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// Strings and formats of `PrintDebugText`.
const TEXT_NONE: u32 = 0x0101_a6c0;
const FORMAT_CELL: u32 = 0x0106_ce4c;
const FORMAT_WORLD_CELL_NAMED: u32 = 0x0106_ce28;
const FORMAT_WORLD_CELL: u32 = 0x0106_ce08;
const FORMAT_TRIANGLE: u32 = 0x0106_cdec;
const FORMAT_NAV_MESH: u32 = 0x0106_cdd8;
/// The virtual slot of `TESForm` that returns the name `PrintDebugText` shows (byte offset), and
/// the virtual slot of `TESObjectREFR` that returns the position's address.
const SLOT_NAME: u32 = 0x130;
const SLOT_POSITION: u32 = 0x1f4;
/// The doubles the resolving functions read: `0.0` (`01012060`), `16384.0` (`0106cd60`), `25.0`
/// (`0104f2f0`), `180.0` (`0104ed58`), `-64.0` (`0106b9f0`); the floats `0.1f` (`0101e2bc`) and
/// `0.9f` (`0101777e8`).
const ZERO: u32 = 0x0101_2060;
const FAR_DISTANCE: u32 = 0x0106_cd60;
const GROUND_MARGIN: u32 = 0x0104_f2f0;
const MAX_HEIGHT_ABOVE: u32 = 0x0104_ed58;
const MIN_HEIGHT_BELOW: u32 = 0x0106_b9f0;
const CENTER_WEIGHT: u32 = 0x0101_e2bc;
const EDGE_WEIGHT: u32 = 0x0101_77e8;
/// The cell key of a location in no exterior cell.
const NO_CELL_KEY: u32 = 0xdead_dead;
/// "Not found" from the array search, and the index of a candidate that was not found.
const NOT_FOUND: u32 = u32::MAX;

/// The low byte of a word (a byte the exe stores from a register).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The vtable and `ReturnThis` on the point, as each constructor starts.
fn construct_base(e: &mut Engine, this: Ptr<PathingLocation>) {
    e.set(this, PathingLocation::vtable, PATHING_LOCATION_VTABLE);
    let point = this.at(PathingLocation::point);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
}

/// Every field after the vtable copied as words.
fn copy_fields(e: &mut Engine, this: Ptr<PathingLocation>, other: Ptr<PathingLocation>) {
    copy_point(
        e,
        other.at(PathingLocation::point),
        this.at(PathingLocation::point),
    );
    for f in [
        PathingLocation::info,
        PathingLocation::unknown_14,
        PathingLocation::cell,
        PathingLocation::world_space,
        PathingLocation::cell_key,
    ] {
        let w = e.get(other, f);
        e.set(this, f, w);
    }
    let t = e.get(other, PathingLocation::triangle);
    e.set(this, PathingLocation::triangle, t);
    let flags = e.get(other, PathingLocation::flags);
    e.set(this, PathingLocation::flags, flags);
}

// Typed from 00441110
/// `PathingLocation::GetWorldspace` (`thiscall(location)`).
pub fn world_space(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    e.get(this, PathingLocation::world_space)
}

// Typed from 006a9520
/// Whether the location's flag 2 is set (`thiscall(location)`).
pub fn is_valid(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    e.get(this, PathingLocation::flags) & 2 != 0
}

// Typed from 006dd640
/// `PathingLocation::GetNavMeshAndTriangle` (`thiscall(location, out holder, out triangle)`): false
/// without an info or a triangle, or when the info's mesh doesn't resolve.
pub fn mesh_and_triangle(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    out_mesh: Ptr,
    out_triangle: Ptr,
) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    if e.get(this, PathingLocation::triangle) == NO_TRIANGLE {
        return false;
    }
    let info = Ptr::<NavMeshInfo>::new(e.get(this, PathingLocation::info));
    if !typed_call!(FAMILY, 0x0069_ad00, resolve(e, info, out_mesh)) {
        return false;
    }
    let t = e.get(this, PathingLocation::triangle);
    e.mem.set_u16(out_triangle.addr(), t);
    true
}

// Typed from 006dd610
/// `PathingLocation::GetNavMesh` (`thiscall(location, out holder)`).
pub fn mesh(e: &mut Engine, this: Ptr<PathingLocation>, out: Ptr) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    typed_call!(FAMILY, 0x0069_ad00, resolve(e, Ptr::new(info), out))
}

// Typed from 006dd6a0
/// `PathingLocation::HasValidTriangle` (`thiscall(location)`): an info whose mesh is loaded, and a
/// triangle.
pub fn has_triangle(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    let info = e.get(this, PathingLocation::info);
    if info == 0 {
        return false;
    }
    if !typed_call!(FAMILY, 0x0069_dfb0, is_loaded(e, Ptr::new(info))) {
        return false;
    }
    e.get(this, PathingLocation::triangle) != NO_TRIANGLE
}

// Typed from 006dd4f0
/// `PathingLocation::GetCell` (`thiscall(location)`): the cell, else the world space's cell at the
/// key (`00587630`), else null.
pub fn cell(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    let c = e.get(this, PathingLocation::cell);
    if c != 0 {
        return c;
    }
    let w = e.get(this, PathingLocation::world_space);
    if w != 0 {
        let key = e.get(this, PathingLocation::cell_key);
        let c = e.call(CELL_AT, &args![w, key]).u32();
        if c != 0 {
            return c;
        }
    }
    0
}

// Typed from 006dcbb0
/// `PathingLocation::PathingLocation` (`thiscall(location)`): the point at `FLT_MAX` in each axis, no
/// info, cell, world space or triangle.
pub fn new(e: &mut Engine, this: Ptr<PathingLocation>) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let point = this.at(PathingLocation::point);
    for f in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let v = float_global(e, FLOAT_MAX);
        e.set(point, f, v);
    }
    e.set(this, PathingLocation::cell, 0);
    e.set(this, PathingLocation::world_space, 0);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    e.set(this, PathingLocation::info, 0);
    e.set(this, PathingLocation::unknown_14, 0);
    e.set(this, PathingLocation::flags, 0);
    this
}

// Typed from 006dcee0
/// `PathingLocation::PathingLocation(point, cell, world space)` (`thiscall`): set by `006dd280`.
pub fn new_at(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
    world_space: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Typed from 006dcf20
/// `PathingLocation::PathingLocation(point, info)` (`thiscall`): the point copied, the info, its
/// world space ([`parent_world_space`]) and cell key, or its interior cell (`006b77b0`);
/// chosen-by-position flag set, no triangle.
pub fn new_in(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: Ptr<NiPoint3>,
    info: Ptr<NavMeshInfo>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, point, this.at(PathingLocation::point));
    e.set(this, PathingLocation::flags, 0);
    e.set(this, PathingLocation::info, info.addr());
    e.set(this, PathingLocation::unknown_14, 0);
    let w = typed_call!(FAMILY, 0x0069_0800, parent_world_space(e, info));
    e.set(this, PathingLocation::world_space, w);
    if e.get(this, PathingLocation::world_space) != 0 {
        e.set(this, PathingLocation::cell, 0);
        let key = e.get(info, NavMeshInfo::cell_key);
        e.set(this, PathingLocation::cell_key, key);
    } else {
        let c = e.call(INTERIOR_CELL, &args![info]).u32();
        e.set(this, PathingLocation::cell, c);
        e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    }
    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    this
}

// Typed from 006dcc40
/// `PathingLocation`'s copy constructor (`thiscall(location, other)`).
pub fn copy(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_fields(e, this, other);
    this
}

// Typed from 006dcce0
/// `PathingLocation::operator=` (`thiscall(location, other)`).
pub fn assign(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    copy_fields(e, this, other);
    this
}

// Typed from 006d5320
/// `WORLD_LOCATION::WORLD_LOCATION` (`thiscall(this)`): `ReturnThis` on the point at +4.
pub fn world_location_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(4))
    );
    this
}

// Typed from 006f4cd0
pub fn virtual_node_new(e: &mut Engine, node: Ptr<VirtualPathingNode>) -> Ptr<VirtualPathingNode> {
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        new(e, node.at(VirtualPathingNode::location))
    );
    e.set(node, VirtualPathingNode::flags, 0);
    e.set(node, VirtualPathingNode::door, 0);
    node
}

// Typed from 006f4d00
pub fn virtual_node_from_location(
    e: &mut Engine,
    node: Ptr<VirtualPathingNode>,
    source: Ptr<PathingLocation>,
) -> Ptr<VirtualPathingNode> {
    let loc = node.at(VirtualPathingNode::location);
    typed_call!(FAMILY, 0x006d_cbb0, new(e, loc));
    typed_call!(FAMILY, 0x006d_cce0, assign(e, loc, source));
    e.set(node, VirtualPathingNode::door, 0);
    e.set(node, VirtualPathingNode::flags, 2);
    if typed_call!(FAMILY, 0x006d_d6f0, resolve_info(e, loc, 0)) {
        let flags = e.get(node, VirtualPathingNode::flags);
        e.set(node, VirtualPathingNode::flags, flags | 1);
    }
    node
}

// ---------------------------------------------------------------------------
// Batch 23: the constructors from a reference, cell, world space or world
// location, the setters, the resolvers, the debug text, validity, save/load
// and the scrap-array constructor
// ---------------------------------------------------------------------------

/// The address of the location's position (`Location`, a `NiPoint3` at +4).
fn position(this: Ptr<PathingLocation>) -> Ptr<NiPoint3> {
    this.at(PathingLocation::point)
}

/// `BSSimpleArray::GetSize` (the word at `+8`).
fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The pointer stored at `index` of the candidate list (its `operator[]` is `006a7ad0`).
fn array_pointer(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        FAMILY,
        0x006a_7ad0,
        search::element(e, Ptr::new(array), index)
    );
    e.mem.u32(element)
}

/// The same for the arrays inside a navmesh info and the ones the functions build on their stack
/// (`00877a30`).
fn stack_array_pointer(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(element)
}

/// A `NiPointer<NavMesh>` the game keeps on its stack for the duration of `body`.
fn with_mesh_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, slot.addr())
        );
        let result = body(e, slot);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, slot.addr())
        );
        result
    })
}

/// The mesh in the `NiPointer` at `slot` (`00559450`).
fn pointed_mesh(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The triangle of `point` in the mesh held by `slot` (`00696a50`).
fn find_triangle(e: &mut Engine, slot: Ptr, point: Ptr<NiPoint3>, arg: u32) -> u16 {
    let mesh = pointed_mesh(e, slot);
    typed_call!(
        FAMILY,
        0x0069_6a50,
        navmesh::triangle_for(e, Ptr::<NavMesh>::new(mesh), point, arg)
    )
}

/// `ArrayFind(array, &value, 0, pointer equality)`: the index of `value`, [`NOT_FOUND`] if it is
/// not in the array.
fn find_pointer(e: &mut Engine, array: u32, value: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(ARRAY_FIND, &args![array, slot.addr(), 0u32, POINTER_EQUAL])
            .u32()
    })
}

/// `ArrayAdd(array, &value)` with the value on the stack.
fn add_pointer(e: &mut Engine, array: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(ARRAY_ADD, &args![array, slot.addr()]);
    })
}

/// Constructs the scrap-heap array the game keeps on its stack (0x14 bytes), runs `body` and
/// destroys it with `006cf340`.
fn with_scrap_array<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(0x14, |e, array| {
        typed_call!(FAMILY, 0x006d_f180, scrap_array_new(e, array));
        let result = body(e, array);
        e.call(SCRAP_ARRAY_DESTROY, &args![array]);
        result
    })
}

/// Sets the navmesh info, no candidate list, the info's worldspace (or, if it has none, its cell)
/// and the key; then flag 1 (`006dcfe0(1)`).
fn adopt_info(e: &mut Engine, this: Ptr<PathingLocation>, info: u32) {
    e.set(this, PathingLocation::info, info);
    e.set(this, PathingLocation::unknown_14, 0);
    let world_space = typed_call!(
        FAMILY,
        0x0069_0800,
        parent_world_space(e, Ptr::<NavMeshInfo>::new(info))
    );
    e.set(this, PathingLocation::world_space, world_space);
    if world_space == 0 {
        let cell = e.call(INTERIOR_CELL, &args![info]).u32();
        e.set(this, PathingLocation::cell, cell);
        e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
    } else {
        e.set(this, PathingLocation::cell, 0);
        let key = e.get(Ptr::<NavMeshInfo>::new(info), NavMeshInfo::cell_key);
        e.set(this, PathingLocation::cell_key, key);
    }
    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
}

// Unregistered: no family entry at 006dcd70.
/// `PathingLocation::PathingLocation(TESObjectREFR*)` (Xbox PDB, the map's `_ov3`): the location
/// of a reference, in its cell and worldspace; for the player character without either, the `TES`
/// singleton's interior cell or, if none, its worldspace. The position comes from the reference's
/// virtual slot `+0x1f4`.
pub fn new_from_reference(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    reference: Ptr,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let mut cell = e.call(REFERENCE_CELL, &args![reference]).u32();
    let mut world_space = e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32();
    if cell == 0 && world_space == 0 && reference.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        let tes: u32 = e.global(TES_SINGLETON);
        cell = e.call(TES_INTERIOR_CELL, &args![tes]).u32();
        if cell == 0 {
            world_space = e.call(TES_WORLD_SPACE, &args![tes]).u32();
        }
    }
    let point = e.vcall(reference.addr(), SLOT_POSITION, &args![]).u32();
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Unregistered: no family entry at 006dce10.
/// `PathingLocation::PathingLocation(const NiPoint3&, TESObjectREFR*)` (Xbox PDB, the map's
/// `_ov4`): the given position in the reference's cell and worldspace.
pub fn new_at_reference(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    reference: Ptr,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    let world_space = e.call(REFERENCE_WORLD_SPACE, &args![reference]).u32();
    let cell = e.call(REFERENCE_CELL, &args![reference]).u32();
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, cell, world_space)
    );
    this
}

// Unregistered: no family entry at 006dce60.
/// `PathingLocation::PathingLocation(const NiPoint3&, TESObjectCELL*)` (Xbox PDB, the map's
/// `_ov5`).
pub fn new_at_cell(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(FAMILY, 0x006d_d280, setup_data(e, this, point, cell, 0));
    this
}

// Unregistered: no family entry at 006dcea0.
/// `PathingLocation::PathingLocation(const NiPoint3&, TESWorldSpace*)` (Xbox PDB, the map's
/// `_ov6`).
pub fn new_at_world_space(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    world_space: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, point, 0, world_space)
    );
    this
}

// Unregistered: no family entry at 006dcfe0.
/// Sets bit 0 of `uiFlags` (the navmesh info was chosen by position) to the low byte of `value`
/// (the callers pass 0 or 1).
pub fn set_chosen_by_position(e: &mut Engine, this: Ptr<PathingLocation>, value: u32) {
    let flags = e.get(this, PathingLocation::flags);
    let cleared = flags & 0xfe;
    e.set(this, PathingLocation::flags, cleared);
    e.set(this, PathingLocation::flags, cleared | low_byte(value));
}

// Unregistered: no family entry at 006dd010.
/// Like `006dcf20` with the triangle given.
pub fn new_in_triangle(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    info: u32,
    triangle: u16,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    adopt_info(e, this, info);
    e.set(this, PathingLocation::triangle, triangle);
    this
}

// Unregistered: no family entry at 006dd0d0.
/// Constructs a location at `point` that takes `other`'s navmesh info, worldspace, cell and key if
/// `other`'s navmesh has a triangle for the position; otherwise it is set up from `other`'s cell
/// and worldspace like a plain position.
pub fn new_from_location(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    other: Ptr<PathingLocation>,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    let adopted = with_mesh_pointer(e, |e, slot| {
        if !typed_call!(FAMILY, 0x006d_d610, mesh(e, other, slot)) {
            return false;
        }
        let triangle = find_triangle(e, slot, Ptr::<NiPoint3>::new(point), 0);
        e.set(this, PathingLocation::triangle, triangle);
        if triangle == NO_TRIANGLE {
            return false;
        }
        let info = e.get(other, PathingLocation::info);
        e.set(this, PathingLocation::info, info);
        e.set(this, PathingLocation::unknown_14, 0);
        for f in [
            PathingLocation::cell,
            PathingLocation::world_space,
            PathingLocation::cell_key,
        ] {
            let w = e.get(other, f);
            e.set(this, f, w);
        }
        true
    });
    if !adopted {
        let world_space = e.get(other, PathingLocation::world_space);
        let cell = typed_call!(FAMILY, 0x006d_d4f0, cell(e, other));
        typed_call!(
            FAMILY,
            0x006d_d280,
            setup_data(e, this, point, cell, world_space)
        );
    }
    this
}

// Unregistered: no family entry at 006dd220.
/// `PathingLocation::PathingLocation(const BGSWorldLocation&)` (Xbox PDB, the map's `_ov8`): the
/// location of a world location, in the cell or worldspace `BGSWorldLocation::GetCellOrWorld`
/// gives; the position is the world location's own address (`006815c0` returns its `this`).
pub fn new_from_world_location(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    world_location: u32,
) -> Ptr<PathingLocation> {
    construct_base(e, this);
    e.with_stack(8, |e, out| {
        e.call(
            WORLD_LOCATION_CELL_OR_WORLD,
            &args![world_location, out.addr(), out.addr() + 4],
        );
        let cell = e.mem.u32(out.addr());
        let world_space = e.mem.u32(out.addr() + 4);
        let point = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, world_location)
        );
        typed_call!(
            FAMILY,
            0x006d_d280,
            setup_data(e, this, point, cell, world_space)
        );
    });
    this
}

// Unregistered: no family entry at 006dd280.
/// `PathingLocation::SetupData` (Xbox PDB): stores the position and works out where it lies. With
/// a worldspace: the worldspace, its cell key for the position and the potential navmesh infos for
/// that key. Without: the potential navmesh infos of the cell, and the cell itself stored unless
/// `00425fd0` rejects it, in which case the cell's worldspace and the key of its grid coordinates
/// are stored instead. Exactly one potential navmesh info becomes the info (flag 1 set),
/// otherwise the list is kept and the flag cleared. The triangle is cleared.
pub fn setup_data(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    point: u32,
    cell: u32,
    world_space: u32,
) {
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::flags, 0);
    if world_space != 0 {
        e.set(this, PathingLocation::world_space, world_space);
        let key = e
            .call(WORLD_SPACE_KEY_FOR_COORD, &args![position(this)])
            .u32();
        e.set(this, PathingLocation::cell_key, key);
        e.set(this, PathingLocation::cell, 0);
        let list = typed_call!(
            FAMILY,
            0x006d_6f60,
            navmesh::potential_info_in_world(e, world_space, key)
        );
        e.set(this, PathingLocation::unknown_14, list);
    } else {
        let list = typed_call!(FAMILY, 0x006d_6f40, navmesh::potential_info(e, cell));
        e.set(this, PathingLocation::unknown_14, list);
        if cell != 0 && !e.call(CELL_TEST, &args![cell]).bool() {
            let cell_world_space = e.call(CELL_WORLD_SPACE, &args![cell]).u32();
            e.set(this, PathingLocation::world_space, cell_world_space);
            let grid_y = e.call(CELL_DATA_Y, &args![cell]).u32();
            let grid_x = e.call(CELL_DATA_X, &args![cell]).u32();
            let key = e.call(CELL_KEY_FROM_GRID, &args![grid_x, grid_y]).u32();
            e.set(this, PathingLocation::cell_key, key);
            e.set(this, PathingLocation::cell, 0);
        } else {
            e.set(this, PathingLocation::cell, cell);
            e.set(this, PathingLocation::world_space, 0);
            e.set(this, PathingLocation::cell_key, NO_CELL_KEY);
        }
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list != 0 && array_count(e, list) == 1 {
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
        let only = array_pointer(e, list, 0);
        e.set(this, PathingLocation::info, only);
        e.set(this, PathingLocation::unknown_14, 0);
    } else {
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 0));
        e.set(this, PathingLocation::info, 0);
    }
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

// Unregistered: no family entry at 006dd3e0.
/// Makes `info` the location's navmesh info (no candidate list), with the info's worldspace (or
/// cell) and key, flag 1 set and no triangle.
pub fn set_info(e: &mut Engine, this: Ptr<PathingLocation>, info: u32) {
    adopt_info(e, this, info);
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

// Unregistered: no family entry at 006dd460.
/// `PathingLocation::SetLocation` (Xbox PDB): moves the location to `point` and clears the
/// triangle; with a worldspace whose cell key for the new position differs from the stored one, it
/// is set up again from scratch (`SetupData(point, no cell, worldspace)`).
pub fn set_location(e: &mut Engine, this: Ptr<PathingLocation>, point: u32) {
    copy_point(e, Ptr::<NiPoint3>::new(point), position(this));
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    let world_space = e.get(this, PathingLocation::world_space);
    if world_space != 0 {
        let key = e
            .call(WORLD_SPACE_KEY_FOR_COORD, &args![position(this)])
            .u32();
        if key != e.get(this, PathingLocation::cell_key) {
            typed_call!(
                FAMILY,
                0x006d_d280,
                setup_data(e, this, point, 0, world_space)
            );
        }
    }
}

// Unregistered: no family entry at 006dd4d0.
/// Sets the triangle.
pub fn set_triangle(e: &mut Engine, this: Ptr<PathingLocation>, triangle: u16) {
    e.set(this, PathingLocation::triangle, triangle);
}

// Unregistered: no family entry at 006dd540.
/// `PathingLocation::GetBestNavMeshInfo` (Xbox PDB): the navmesh info; else, if there is a
/// candidate list and the flag says the info was chosen by position, the list's first entry; else
/// null.
pub fn best_info(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    let info = e.get(this, PathingLocation::info);
    if info != 0 {
        return info;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list == 0 {
        return 0;
    }
    if typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) == 0 {
        return 0;
    }
    array_pointer(e, list, 0)
}

// Unregistered: no family entry at 006dd5a0.
/// Bit 0 of `uiFlags` (the navmesh info was chosen by position).
pub fn chosen_by_position(e: &mut Engine, this: Ptr<PathingLocation>) -> u32 {
    u32::from(e.get(this, PathingLocation::flags)) & 0x01
}

// Unregistered: no family entry at 006dd5c0.
/// `PathingLocation::GetNavMeshInfos` (Xbox PDB): fills `out` with the navmesh info (added by
/// `007cb2e0`) or, if there is only a candidate list, a copy of the list (`006e5330`); false if
/// there is neither.
pub fn nav_mesh_infos(e: &mut Engine, this: Ptr<PathingLocation>, out: u32) -> bool {
    if e.get(this, PathingLocation::info) != 0 {
        e.call(
            ARRAY_ADD,
            &args![out, this.byte_add(PathingLocation::info.off)],
        );
        return true;
    }
    let list = e.get(this, PathingLocation::unknown_14);
    if list != 0 {
        e.call(ARRAY_COPY_TO, &args![list, out]);
        return true;
    }
    false
}

// Unregistered: no family entry at 006dd6f0.
/// `PathingLocation::ResolveNavMeshInfo` (Xbox PDB): decides the location's navmesh info (and
/// triangle) from its candidate list; `arg` goes to the triangle search (`00696a50`). False if
/// `006a9520` says to give up, there is nothing to resolve, or the navmesh info is disabled (flag
/// `0x10`).
///
/// With a navmesh info already: only the triangle is searched, if missing. Otherwise, if the cell
/// is the kind `00450ff0` accepts, each candidate whose navmesh loads, is not flagged by
/// `00440da0` and has a triangle for the position is taken; when none is, the closest navmesh and
/// triangle are resolved (`006ddc00`, the position restored afterwards). In every other case the
/// first candidate that is not disabled and has bounds that contain the position is taken, else
/// the one with the closest bounds within 16384 (squared distance); failing both, the candidate
/// without bounds is taken and `006de490` decides the flag.
pub fn resolve_info(e: &mut Engine, this: Ptr<PathingLocation>, arg: u32) -> bool {
    if typed_call!(FAMILY, 0x006a_9520, is_valid(e, this)) {
        return false;
    }
    let info = e.get(this, PathingLocation::info);
    let list = e.get(this, PathingLocation::unknown_14);
    if info == 0 && list == 0 {
        return false;
    }
    if info != 0 {
        if e.call(INFO_IS_DISABLED, &args![info]).bool() {
            return false;
        }
        if e.get(this, PathingLocation::triangle) == NO_TRIANGLE {
            with_mesh_pointer(e, |e, slot| {
                if typed_call!(
                    FAMILY,
                    0x0069_ad00,
                    resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
                ) {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::triangle, triangle);
                }
            });
        }
        return true;
    }

    if typed_call!(FAMILY, 0x006d_d4f0, cell(e, this)) != 0 {
        let c = typed_call!(FAMILY, 0x006d_d4f0, cell(e, this));
        if e.call(CELL_IS_KIND, &args![c]).bool() {
            for index in 0..array_count(e, list) {
                let taken = with_mesh_pointer(e, |e, slot| {
                    let candidate = array_pointer(e, list, index);
                    if !typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    ) {
                        return false;
                    }
                    let mesh = pointed_mesh(e, slot);
                    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh)) {
                        return false;
                    }
                    let triangle = find_triangle(e, slot, position(this), arg);
                    if triangle == NO_TRIANGLE {
                        return false;
                    }
                    let chosen = array_pointer(e, list, index);
                    e.set(this, PathingLocation::info, chosen);
                    e.set(this, PathingLocation::unknown_14, 0);
                    e.set(this, PathingLocation::triangle, triangle);
                    typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
                    true
                });
                if taken {
                    return true;
                }
            }
            let p = position(this);
            let saved = [
                e.get(p, NiPoint3::x),
                e.get(p, NiPoint3::y),
                e.get(p, NiPoint3::z),
            ];
            let resolved = typed_call!(FAMILY, 0x006d_dc00, resolve_closest(e, this));
            e.set(this, PathingLocation::triangle, NO_TRIANGLE);
            for (i, value) in saved.into_iter().enumerate() {
                e.set(p, [NiPoint3::x, NiPoint3::y, NiPoint3::z][i], value);
            }
            if resolved {
                typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            } else {
                let flag = typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this));
                typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, flag));
            }
            return resolved;
        }
    }

    // The first candidate whose bounds contain the position.
    for index in 0..array_count(e, list) {
        let candidate = array_pointer(e, list, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = e.call(INFO_BOUNDS, &args![candidate]).u32();
        if bounds != 0
            && e.call(BOUNDS_CONTAIN, &args![bounds, position(this)])
                .bool()
        {
            let chosen = array_pointer(e, list, index);
            e.set(this, PathingLocation::info, chosen);
            e.set(this, PathingLocation::unknown_14, 0);
            with_mesh_pointer(e, |e, slot| {
                if typed_call!(
                    FAMILY,
                    0x0069_ad00,
                    resolve(e, Ptr::<NavMeshInfo>::new(chosen), slot)
                ) {
                    let triangle = find_triangle(e, slot, position(this), arg);
                    e.set(this, PathingLocation::triangle, triangle);
                }
            });
            typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            return true;
        }
    }

    // The closest bounds, and the candidate without bounds.
    let mut without_bounds = NOT_FOUND;
    let mut closest_distance = float_global(e, FLOAT_MAX);
    let mut closest = NOT_FOUND;
    for index in 0..array_count(e, list) {
        let candidate = array_pointer(e, list, index);
        if e.call(INFO_IS_DISABLED, &args![candidate]).bool() {
            continue;
        }
        let bounds = e.call(INFO_BOUNDS, &args![candidate]).u32();
        if bounds == 0 {
            without_bounds = index;
        } else {
            let distance = e.with_stack(12, |e, offset| {
                e.call(
                    BOUNDS_OFFSET_TO,
                    &args![bounds, offset.addr(), position(this)],
                );
                typed_call!(FAMILY, 0x004a_7290, point::length_squared(e, offset.cast()))
            });
            if distance < closest_distance {
                closest = index;
                closest_distance = distance;
            }
        }
    }
    let far = double_global(e, FAR_DISTANCE);
    if f64::from(closest_distance) < far {
        let chosen = array_pointer(e, list, closest);
        e.set(this, PathingLocation::info, chosen);
        e.set(this, PathingLocation::unknown_14, 0);
        e.set(this, PathingLocation::triangle, NO_TRIANGLE);
        typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
        true
    } else {
        let chosen = array_pointer(e, list, without_bounds);
        e.set(this, PathingLocation::info, chosen);
        e.set(this, PathingLocation::unknown_14, 0);
        let neighbours_reach_all = typed_call!(FAMILY, 0x006d_e490, neighbours_reach_all(e, this));
        typed_call!(
            FAMILY,
            0x006d_cfe0,
            set_chosen_by_position(e, this, u32::from(neighbours_reach_all))
        );
        typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) != 0
    }
}

// Unregistered: no family entry at 006ddbe0.
/// `PathingLocation::ClearTriangleData` (Xbox PDB): no triangle.
pub fn clear_triangle(e: &mut Engine, this: Ptr<PathingLocation>) {
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
}

/// After the closest triangle was found: when the position is not inside it, the triangle centre
/// (`00558220`) and the edge crossing (`00698160`) decide a new position, `edge point * 0.9 +
/// centre * 0.1`; `slot` is the `NiPointer<NavMesh>` and the triangle is the location's.
fn pull_position_to_triangle_centre(e: &mut Engine, this: Ptr<PathingLocation>, slot: Ptr) {
    let triangle = e.get(this, PathingLocation::triangle);
    e.with_stack(0x80, |e, temp| {
        let edge = temp.addr() + 0x10;
        let centre_part = temp.addr() + 0x30;
        let edge_part = temp.addr() + 0x40;
        let sum = temp.addr() + 0x50;
        let mesh = pointed_mesh(e, slot);
        let centre = typed_call!(
            FAMILY,
            0x0055_8220,
            navmesh::center(e, Ptr::<NavMesh>::new(mesh), temp.cast(), triangle)
        )
        .addr();
        let mesh = pointed_mesh(e, slot);
        e.call(
            NAV_MESH_FIND_INTERSECTING_EDGE,
            &args![
                mesh,
                edge,
                u32::from(triangle),
                u32::MAX,
                centre,
                position(this)
            ],
        );
        if e.mem.u32(edge) == 0 {
            return;
        }
        let centre_weight = float_global(e, CENTER_WEIGHT);
        let edge_weight = float_global(e, EDGE_WEIGHT);
        // The crossing point is at +8 of the record `00698160` fills.
        let scaled_centre = e
            .call(POINT_SCALE, &args![centre, centre_part, centre_weight])
            .u32();
        let scaled_edge = e
            .call(POINT_SCALE, &args![edge + 8, edge_part, edge_weight])
            .u32();
        let result = typed_call!(
            FAMILY,
            0x0043_9e90,
            point::add(
                e,
                Ptr::<NiPoint3>::new(scaled_edge),
                Ptr::<NiPoint3>::new(sum),
                Ptr::<NiPoint3>::new(scaled_centre)
            )
        )
        .addr();
        copy_point(e, Ptr::<NiPoint3>::new(result), position(this));
    });
}

// Unregistered: no family entry at 006ddc00.
/// `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB): sets the location up again
/// from its own cell and worldspace, then finds the navmesh and triangle.
///
/// With a navmesh info and no triangle: the closest triangle of that navmesh (`00696cf0`); when
/// the position is not inside it, the position is pulled in towards the triangle centre (`0.9`
/// edge point, `0.1` centre). Without a navmesh info: each candidate that is not disabled and
/// whose navmesh loads is searched the same way; a candidate that holds the position exactly is
/// taken at once; otherwise the best is the one with the smallest squared horizontal distance to
/// its triangle centre, those whose centre is within 25 units of the ground height or between
/// `-64` and `180` units below the position being preferred. False if nothing is found.
pub fn resolve_closest(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    let cell = e.get(this, PathingLocation::cell);
    let world_space = e.get(this, PathingLocation::world_space);
    typed_call!(
        FAMILY,
        0x006d_d280,
        setup_data(e, this, position(this).addr(), cell, world_space)
    );
    let info = e.get(this, PathingLocation::info);
    let list = e.get(this, PathingLocation::unknown_14);
    if info == 0 && list == 0 {
        return false;
    }
    if info != 0 && e.get(this, PathingLocation::triangle) != NO_TRIANGLE {
        return true;
    }

    if info != 0 {
        return with_mesh_pointer(e, |e, slot| {
            if !typed_call!(
                FAMILY,
                0x0069_ad00,
                resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
            ) {
                return false;
            }
            let (found, exact) = e.with_stack(4, |e, exact_slot| {
                let mesh = pointed_mesh(e, slot);
                let found = typed_call!(
                    FAMILY,
                    0x0069_6cf0,
                    navmesh::closest_triangle(
                        e,
                        Ptr::<NavMesh>::new(mesh),
                        position(this),
                        this.byte_add(PathingLocation::triangle.off),
                        exact_slot
                    )
                );
                (found, e.mem.u8(exact_slot.addr()) != 0)
            });
            if !found {
                return false;
            }
            if !exact {
                pull_position_to_triangle_centre(e, this, slot);
            }
            true
        });
    }

    let mut best_distance = float_global(e, FLOAT_MAX);
    let mut best_index = NOT_FOUND;
    let mut best_triangle = NO_TRIANGLE;
    let mut have_inside = false;
    let count = array_count(e, list);
    let tes: u32 = e.global(TES_SINGLETON);
    let ground_cell = e.get(this, PathingLocation::cell);
    let ground = e
        .call(TES_GROUND_HEIGHT, &args![tes, position(this), ground_cell])
        .f64();
    let margin = double_global(e, GROUND_MARGIN);
    let height = e.get(position(this), NiPoint3::z);
    let near_ground = f64::from(height) < ground + margin;
    let max_above = double_global(e, MAX_HEIGHT_ABOVE);
    let min_below = double_global(e, MIN_HEIGHT_BELOW);
    for index in 0..count {
        let exact_hit = with_mesh_pointer(e, |e, slot| {
            // `triangle` (u16) and `exact` (u8) are the block the closest-triangle search fills in.
            let (triangle, exact) = e.with_stack(4, |e, block| {
                e.mem.set_u16(block.addr(), NO_TRIANGLE);
                e.mem.set_u8(block.addr() + 2, 0);
                let candidate = array_pointer(e, list, index);
                let disabled = e.call(INFO_IS_DISABLED, &args![candidate]).bool();
                // A disabled candidate, or one whose navmesh does not load, goes on to the
                // processing below with the defaults.
                if !disabled
                    && typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    )
                {
                    let mesh = pointed_mesh(e, slot);
                    let found = typed_call!(
                        FAMILY,
                        0x0069_6cf0,
                        navmesh::closest_triangle(
                            e,
                            Ptr::<NavMesh>::new(mesh),
                            position(this),
                            block,
                            block.byte_add(2)
                        )
                    );
                    if !found {
                        return None;
                    }
                }
                Some((e.mem.u16(block.addr()), e.mem.u8(block.addr() + 2) != 0))
            })?;
            if exact {
                let chosen = array_pointer(e, list, index);
                e.set(this, PathingLocation::info, chosen);
                e.set(this, PathingLocation::unknown_14, 0);
                e.set(this, PathingLocation::triangle, triangle);
                return Some(true);
            }
            if e.call(NI_POINTER_HAS_MESH, &args![slot]).u32() == 0 {
                return Some(false);
            }
            let (distance, height_difference) = e.with_stack(0x30, |e, temp| {
                let mesh = pointed_mesh(e, slot);
                let centre = typed_call!(
                    FAMILY,
                    0x0055_8220,
                    navmesh::center(e, Ptr::<NavMesh>::new(mesh), temp.cast(), triangle)
                )
                .addr();
                let difference = typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    point::subtract(
                        e,
                        position(this),
                        temp.byte_add(0x10).cast(),
                        Ptr::<NiPoint3>::new(centre)
                    )
                )
                .addr();
                let distance = typed_call!(
                    FAMILY,
                    0x0059_5c80,
                    point::length_xy_squared(e, Ptr::<NiPoint3>::new(difference))
                );
                (distance, e.mem.f32(difference + 8))
            });
            let height_difference = f64::from(height_difference);
            let acceptable =
                (near_ground || height_difference < max_above) && height_difference > min_below;
            let nearer = distance < best_distance;
            if have_inside {
                if acceptable && nearer {
                    best_triangle = triangle;
                    best_index = index;
                    best_distance = distance;
                }
            } else if acceptable {
                best_triangle = triangle;
                best_index = index;
                have_inside = true;
                best_distance = distance;
            } else if nearer {
                best_triangle = triangle;
                best_index = index;
                best_distance = distance;
            }
            Some(false)
        });
        if exact_hit == Some(true) {
            return true;
        }
    }
    if best_index == NOT_FOUND {
        return false;
    }
    let chosen = array_pointer(e, list, best_index);
    e.set(this, PathingLocation::info, chosen);
    e.set(this, PathingLocation::unknown_14, 0);
    e.set(this, PathingLocation::triangle, best_triangle);
    with_mesh_pointer(e, |e, slot| {
        let info = e.get(this, PathingLocation::info);
        if !typed_call!(
            FAMILY,
            0x0069_ad00,
            resolve(e, Ptr::<NavMeshInfo>::new(info), slot)
        ) {
            return false;
        }
        pull_position_to_triangle_centre(e, this, slot);
        true
    })
}

// Unregistered: no family entry at 006de250.
/// Decides the navmesh info among the candidates by position: false if `006a9520` says to give up
/// or there is nothing; with a navmesh info, true unless it is disabled. Otherwise a copy of the
/// list is pruned: a candidate that has bounds is kept alone (and the pruning ends) when the
/// bounds contain the position, else dropped; one without bounds is dropped when its navmesh
/// loads and `00440d80` holds for it. A single survivor becomes the info (flag 1); otherwise
/// `006de490` decides the flag.
pub fn resolve_by_position(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    if typed_call!(FAMILY, 0x006a_9520, is_valid(e, this)) {
        return false;
    }
    let info = e.get(this, PathingLocation::info);
    let list = e.get(this, PathingLocation::unknown_14);
    if info == 0 && list == 0 {
        return false;
    }
    if info != 0 {
        return !e.call(INFO_IS_DISABLED, &args![info]).bool();
    }
    e.with_stack(0x10, |e, copy| {
        let copy = copy.addr();
        e.call(ARRAY_CONSTRUCT, &args![copy]);
        e.call(ARRAY_COPY_TO, &args![list, copy]);
        let mut index: u32 = 0;
        while index < array_count(e, copy) {
            let candidate = stack_array_pointer(e, copy, index);
            let bounds = e.call(INFO_BOUNDS, &args![candidate]).u32();
            if bounds != 0 {
                if e.call(BOUNDS_CONTAIN, &args![bounds, position(this)])
                    .bool()
                {
                    e.call(ARRAY_EMPTY, &args![copy, 0u32]);
                    add_pointer(e, copy, candidate);
                    break;
                }
                e.call(ARRAY_REMOVE, &args![copy, index, 1u32]);
                index = index.wrapping_sub(1);
            } else {
                let drop = with_mesh_pointer(e, |e, slot| {
                    if typed_call!(
                        FAMILY,
                        0x0069_ad00,
                        resolve(e, Ptr::<NavMeshInfo>::new(candidate), slot)
                    ) {
                        let mesh = pointed_mesh(e, slot);
                        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh))
                    } else {
                        false
                    }
                });
                if drop {
                    e.call(ARRAY_REMOVE, &args![copy, index, 1u32]);
                    index = index.wrapping_sub(1);
                }
            }
            index = index.wrapping_add(1);
        }
        let result = if array_count(e, copy) == 1 {
            let first = typed_call!(
                FAMILY,
                0x006d_f160,
                search::first_element(e, Ptr::<SimpleArray>::new(copy))
            );
            let only = e.mem.u32(first);
            e.set(this, PathingLocation::info, only);
            e.set(this, PathingLocation::unknown_14, 0);
            typed_call!(FAMILY, 0x006d_cfe0, set_chosen_by_position(e, this, 1));
            true
        } else {
            let reaches_all = typed_call!(FAMILY, 0x006d_e490, neighbours_reach_all(e, this));
            typed_call!(
                FAMILY,
                0x006d_cfe0,
                set_chosen_by_position(e, this, u32::from(reaches_all))
            );
            typed_call!(FAMILY, 0x006d_d5a0, chosen_by_position(e, this)) != 0
        };
        e.call(ARRAY_DESTROY, &args![copy]);
        result
    })
}

// Unregistered: no family entry at 006de490.
/// Whether the candidates are all reachable from the first one through the adjacent navmesh infos
/// (`+0x24` and `+0x34` of a `NavMeshInfo`). True at once when there already is a navmesh info;
/// false when there is no candidate list or `0076b610` holds for it. A scrap-heap array starts with
/// the first candidate, takes the first candidate's neighbours that are candidates, then keeps
/// adding the not yet taken candidates among the (adjacent only) neighbours of the taken ones until
/// nothing is added. True when it then holds as many entries as the candidate list (and, early,
/// when the first round already does).
pub fn neighbours_reach_all(e: &mut Engine, this: Ptr<PathingLocation>) -> bool {
    with_scrap_array(e, |e, reached| {
        let reached = reached.addr();
        if e.get(this, PathingLocation::info) != 0 {
            return true;
        }
        let list = e.get(this, PathingLocation::unknown_14);
        if list == 0 || e.call(LIST_TEST, &args![list]).bool() {
            return false;
        }
        let first_element = typed_call!(FAMILY, 0x006a_7ad0, search::element(e, Ptr::new(list), 0));
        e.call(ARRAY_ADD, &args![reached, first_element]);
        let first = array_pointer(e, list, 0);
        let adjacent = array_count(e, first + 0x24);
        let preferred = array_count(e, first + 0x34);
        for index in 0..adjacent + preferred {
            let neighbour = if index < adjacent {
                stack_array_pointer(e, first + 0x24, index)
            } else {
                stack_array_pointer(e, first + 0x34, index - adjacent)
            };
            if find_pointer(e, list, neighbour) != NOT_FOUND {
                add_pointer(e, reached, neighbour);
            }
        }
        if array_count(e, reached) == array_count(e, list) {
            return true;
        }
        loop {
            let mut added = false;
            let mut index = 1;
            while index < array_count(e, reached) {
                let taken = stack_array_pointer(e, reached, index);
                let mut neighbour_index = 0;
                while neighbour_index < array_count(e, taken + 0x24) {
                    let neighbour = stack_array_pointer(e, taken + 0x24, neighbour_index);
                    if find_pointer(e, list, neighbour) != NOT_FOUND
                        && find_pointer(e, reached, neighbour) == NOT_FOUND
                    {
                        add_pointer(e, reached, neighbour);
                        added = true;
                    }
                    neighbour_index += 1;
                }
                index += 1;
            }
            if !added {
                break;
            }
        }
        array_count(e, reached) == array_count(e, list)
    })
}

// Unregistered: no family entry at 006de790.
/// `PathingLocation::PrintDebugText` (Xbox PDB): writes a description of the location into
/// `buffer` (`size` bytes) with `sprintf_s`: the cell (its name from virtual slot `+0x130`, or
/// `"NONE"`), or the worldspace with the grid coordinates (position / 4096) and the cell found
/// there, and the position; with a navmesh info, a text buffer that the function never fills (it is
/// uninitialised stack in the game, zeros here), the triangle if there is one and the position.
pub fn print_debug_text(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32, size: u32) {
    let info = e.get(this, PathingLocation::info);
    let list = e.get(this, PathingLocation::unknown_14);
    let p = position(this);
    let x = f64::from(e.get(p, NiPoint3::x));
    let y = f64::from(e.get(p, NiPoint3::y));
    let z = f64::from(e.get(p, NiPoint3::z));
    let cell_text = info == 0 || (list != 0 && array_count(e, list) == 0);
    if !cell_text {
        // A navmesh info: the text buffer is never written.
        e.with_stack(0x100, |e, text| {
            let triangle = e.get(this, PathingLocation::triangle);
            if triangle != NO_TRIANGLE {
                e.call(
                    FORMAT_TEXT,
                    &args![
                        buffer,
                        size,
                        FORMAT_TRIANGLE,
                        text,
                        u32::from(triangle),
                        x,
                        y,
                        z
                    ],
                );
            } else {
                e.call(
                    FORMAT_TEXT,
                    &args![buffer, size, FORMAT_NAV_MESH, text, x, y, z],
                );
            }
        });
        return;
    }
    let world_space = e.get(this, PathingLocation::world_space);
    if world_space == 0 {
        let cell = e.get(this, PathingLocation::cell);
        let name = if cell != 0 {
            e.vcall(cell, SLOT_NAME, &args![]).u32()
        } else {
            TEXT_NONE
        };
        e.call(
            FORMAT_TEXT,
            &args![buffer, size, FORMAT_CELL, name, x, y, z],
        );
        return;
    }
    let grid_x = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x)
    )) as i32
        >> 12;
    let grid_y = crate::crt::low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, y)
    )) as i32
        >> 12;
    let found = e
        .call(WORLD_SPACE_CELL_FROM_COORD, &args![world_space, p])
        .u32();
    if found != 0 {
        let cell_name = e.vcall(found, SLOT_NAME, &args![]).u32();
        let world_name = e.vcall(world_space, SLOT_NAME, &args![]).u32();
        e.call(
            FORMAT_TEXT,
            &args![
                buffer,
                size,
                FORMAT_WORLD_CELL_NAMED,
                world_name,
                grid_x,
                grid_y,
                cell_name,
                x,
                y,
                z
            ],
        );
    } else {
        let world_name = e.vcall(world_space, SLOT_NAME, &args![]).u32();
        e.call(
            FORMAT_TEXT,
            &args![
                buffer,
                size,
                FORMAT_WORLD_CELL,
                world_name,
                grid_x,
                grid_y,
                x,
                y,
                z
            ],
        );
    }
}

// Unregistered: no family entry at 006ded70.
/// `PathingLocation::IsValidLocation` (Xbox PDB): resolves the navmesh info and returns whether
/// the location has a loaded navmesh and a triangle and, for a positive `radius`, whether four
/// line-of-sight checks hold (from the location to the points `radius` away in -x, +x, -y and +y).
pub fn is_valid_location(e: &mut Engine, this: Ptr<PathingLocation>, radius: f32) -> bool {
    typed_call!(FAMILY, 0x006d_d6f0, resolve_info(e, this, 0));
    if !typed_call!(FAMILY, 0x006d_d6a0, has_triangle(e, this)) {
        return false;
    }
    let zero = double_global(e, ZERO);
    if f64::from(radius) <= zero {
        return true;
    }
    e.with_stack(0x20, |e, block| {
        let here = block.addr();
        let point = block.addr() + 0x10;
        e.call(GET_POSITION, &args![this, here]);
        // (axis, away): the x axis first, then y, each below and above.
        for (axis, below) in [(0u32, true), (0, false), (1, true), (1, false)] {
            copy_point(e, Ptr::<NiPoint3>::new(here), Ptr::<NiPoint3>::new(point));
            let value = e.mem.f32(point + 4 * axis);
            let shifted = if below {
                value - radius
            } else {
                value + radius
            };
            e.mem.set_f32(point + 4 * axis, shifted);
            if !e
                .call(CHECK_LINE_OF_SIGHT, &args![this, point, 0u32, 0u32])
                .bool()
            {
                return false;
            }
        }
        true
    })
}

// Unregistered: no family entry at 006deeb0.
/// Whether `other` is in the same worldspace (and with a worldspace, the same cell key; without,
/// the same cell) and within `radius` of this location (the squared distance, `004a7290`, at most
/// `radius * radius`).
pub fn within(
    e: &mut Engine,
    this: Ptr<PathingLocation>,
    other: Ptr<PathingLocation>,
    radius: f32,
) -> bool {
    if e.get(other, PathingLocation::world_space) != e.get(this, PathingLocation::world_space) {
        return false;
    }
    if e.get(this, PathingLocation::world_space) != 0 {
        if e.get(other, PathingLocation::cell_key) != e.get(this, PathingLocation::cell_key) {
            return false;
        }
    } else if e.get(other, PathingLocation::cell) != e.get(this, PathingLocation::cell) {
        return false;
    }
    e.with_stack(0x10, |e, difference| {
        let result = typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(e, position(other), difference.cast(), position(this))
        );
        let squared = typed_call!(FAMILY, 0x004a_7290, point::length_squared(e, result));
        let limit = f64::from(radius) * f64::from(radius);
        // `FCOMPP` of the limit against the squared distance: false only when the limit is below
        // it (a NaN counts as within).
        limit.partial_cmp(&f64::from(squared)) != Some(std::cmp::Ordering::Less)
    })
}

// Unregistered: no family entry at 006def40.
/// `PathingLocation::SaveGame` (Xbox PDB): writes the position (12 bytes), the navmesh info's id
/// (0 if none), the cell and worldspace as form ids, the key (4 bytes), the triangle (2), the
/// flags (1) and a byte that says whether a candidate list is held.
pub fn save_game(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32) {
    e.call(SAVE_BYTES, &args![buffer, position(this), 0x0cu32, 0u32]);
    let info = e.get(this, PathingLocation::info);
    let id = if info != 0 {
        // `NavMeshInfo::NavMeshID` (Xbox PDB) +0x00, read by `00559450`.
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info))
    } else {
        0
    };
    e.call(SAVE_FORM_ID, &args![buffer, id, 0u32]);
    let cell = e.get(this, PathingLocation::cell);
    e.call(SAVE_FORM, &args![buffer, cell, 0u32]);
    let world_space = e.get(this, PathingLocation::world_space);
    e.call(SAVE_FORM, &args![buffer, world_space, 0u32]);
    e.call(
        SAVE_BYTES,
        &args![
            buffer,
            this.byte_add(PathingLocation::cell_key.off),
            4u32,
            0u32
        ],
    );
    e.call(
        SAVE_BYTES,
        &args![
            buffer,
            this.byte_add(PathingLocation::triangle.off),
            2u32,
            0u32
        ],
    );
    e.call(
        SAVE_BYTES,
        &args![
            buffer,
            this.byte_add(PathingLocation::flags.off),
            1u32,
            0u32
        ],
    );
    let has_list = e.get(this, PathingLocation::unknown_14) != 0;
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), has_list as u8);
        e.call(SAVE_BYTES, &args![buffer, flag, 1u32, 0u32]);
    });
}

// Unregistered: no family entry at 006df010.
/// `PathingLocation::LoadGame` (Xbox PDB): reads what `SaveGame` wrote. The navmesh info is
/// looked up by id in the `TES` navmesh info map, the cell and worldspace by form id and
/// `__RTDynamicCast`; the triangle is read and then set to none. If the candidate-list byte is
/// set, the candidate list is recomputed from the worldspace and key, or from the cell if there is
/// one.
pub fn load_game(e: &mut Engine, this: Ptr<PathingLocation>, buffer: u32) {
    e.call(LOAD_BYTES, &args![buffer, position(this), 0x0cu32]);
    let id = e.with_stack(4, |e, out| {
        e.call(LOAD_FORM_ID, &args![buffer, out]);
        e.mem.u32(out.addr())
    });
    let tes: u32 = e.global(TES_SINGLETON);
    let map = e.call(TES_NAV_MESH_INFO_MAP, &args![tes]).u32();
    let info = typed_call!(
        FAMILY,
        0x0069_3d70,
        navmesh::reference_by_id(e, Ptr::new(map), id)
    );
    e.set(this, PathingLocation::info, info);
    for (field, target) in [
        (PathingLocation::cell, TYPE_CELL),
        (PathingLocation::world_space, TYPE_WORLD_SPACE),
    ] {
        let form_id = e.call(LOAD_FORM, &args![buffer]).u32();
        let form = e.call(LOOK_UP_FORM, &args![form_id]).u32();
        let cast = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
            )
            .u32();
        e.set(this, field, cast);
    }
    e.call(
        LOAD_BYTES,
        &args![buffer, this.byte_add(PathingLocation::cell_key.off), 4u32],
    );
    e.call(
        LOAD_BYTES,
        &args![buffer, this.byte_add(PathingLocation::triangle.off), 2u32],
    );
    e.set(this, PathingLocation::triangle, NO_TRIANGLE);
    e.call(
        LOAD_BYTES,
        &args![buffer, this.byte_add(PathingLocation::flags.off), 1u32],
    );
    let has_list = e.with_stack(4, |e, flag| {
        e.call(LOAD_BYTES, &args![buffer, flag, 1u32]);
        e.mem.u8(flag.addr()) != 0
    });
    if has_list {
        let world_space = e.get(this, PathingLocation::world_space);
        if world_space != 0 {
            let key = e.get(this, PathingLocation::cell_key);
            let list = typed_call!(
                FAMILY,
                0x006d_6f60,
                navmesh::potential_info_in_world(e, world_space, key)
            );
            e.set(this, PathingLocation::unknown_14, list);
        } else {
            let cell = e.get(this, PathingLocation::cell);
            if cell != 0 {
                let list = typed_call!(FAMILY, 0x006d_6f40, navmesh::potential_info(e, cell));
                e.set(this, PathingLocation::unknown_14, list);
            }
        }
    }
}

// Unregistered: no family entry at 006df180.
/// Constructs the scrap-heap `BSSimpleArray` (0x14 bytes): the plain array's constructor
/// (`005e0510`), then the scrap-array vtable (`0106c968`), the thread's scrap heap
/// (`MemoryManager::GetThreadScrapHeap`) at +0x10 and the set-up call `006b3eb0(0, 0)`. Returns
/// `this`.
pub fn scrap_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(ARRAY_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &args![]).u32();
    let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}
