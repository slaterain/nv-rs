//! The `navmesh_loadsave` unit of `fallout shared/pathfinding`: `NavMesh::Load` and its chunk
//! helpers (`00692950` and the private bodies under it), the triangle flag and byte-swap methods
//! (`00693bb0` to `00693dc0`), the form follow-ups of the flags 0x800 and 0x20 (`00693e60`,
//! `00693ef0`, `00693fe0`, `00694090`), the detailed string (`00693f30`), the file-group record
//! matching (`006940e0`, `006941c0`), `TESForm::SetFormID` on the mesh (`006942c0`), the copy of
//! one mesh into another (`006942e0`), `NavMesh::SetDisableNavMesh` (`00694500`) and the
//! `BSSimpleArray<unsigned short, 1024>::SetSize` template instance (`005eee80`).
//!
//! The `NavMesh` layout is [`layout::NavMesh`]'s; the fields past its last named one (the parent
//! cell at +0x24, the door portals, closed doors, cover, POVs, obstacles and the maps) are read
//! at their offsets (`MESH_*`). The compiler's exception-unwinding frames and the `/GS` cookie
//! check are left out, as in the translations.
//!
//! The `navmesh_loadsave` unit of `fallout shared/pathfinding`'s small members and template
//! instances: the mesh's altered
//! setter that copies the disabled flag into the navmesh info (`00694620`), the `u16` clamp
//! (`00694660`), the obstacle and point-of-view maps' `SetAt` and `GetNext` (`006946a0`,
//! `006947e0`, `00694c50`, `00694d30`), the five `BSSimpleArray::SetSize` instances of the
//! vertex, triangle, edge-extra-info, door-portal and obstacle arrays (`00694890`, `006949d0`,
//! `00694b10`, `006950f0`, `00695230`), the `BSSimpleArray<int>` constructor, destructor and
//! scalar deleting destructor (`00694de0`, `00694e10`, `006950a0`), and the six array copies
//! (`00694e30` to `00695040`).

use super::layout::{NavMesh, NavMeshInfo, NavMeshTriangle, SimpleArray};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The `TES` singleton pointer.
const TES_INSTANCE: u32 = 0x011d_ea10;
/// A cell the loader uses in place of a navmesh's missing parent cell when set (`DATA` chunk).
const FALLBACK_PARENT_CELL: u32 = 0x011c_3f30;
/// The word the file-group functions (`006940e0`, `006941c0`) compare a group record's first
/// word with and store into one; zero in the exe's image, set at run time.
const GROUP_RECORD_TAG: u32 = 0x0118_7020;
/// The object `00408d60` is called on at the end of `NavMesh::Load`.
const LOAD_CHECK_OBJECT: u32 = 0x011d_6ca8;

/// The `NavMesh_LoadSave` source path string the loader passes to its warning print.
const SOURCE_FILE_NAME: u32 = 0x0106_af98;
/// `"NavMesh: Door reference %08X is not found but is linked to %s.  ..."`.
const DOOR_NOT_FOUND_FORMAT: u32 = 0x0106_aeb0;
/// `"MASTERFILE: Navmesh %s has a bad navmesh grid, please touch and resave"`.
const BAD_GRID_FORMAT: u32 = 0x0106_ae68;
/// `"CELL: Could not find parent cell (%08X) for NavMesh (%08X)."`.
const NO_PARENT_CELL_FORMAT: u32 = 0x0106_af5c;
/// `"CELL: Attempting to remap NavMesh parent to cell (%08X) instead."`.
const REMAP_PARENT_FORMAT: u32 = 0x0106_af18;
/// `"MASTERFILE: %s has unresolved warnings and will not be loaded."`.
const UNRESOLVED_FORMAT: u32 = 0x0106_ae24;
/// `"Depreciated NavMesh Door Portals found in %s, removing portals, ..."`.
const OLD_DOOR_PORTALS_FORMAT: u32 = 0x0106_adb0;
/// `"%s had cover that could not be converted to the new format, ..."`.
const COVER_FORMAT: u32 = 0x0106_ad58;
/// `"MASTERFILE: Did not find matching NavMeshInfo for NavMesh ID %08X, Creating a temporary one"`.
const NO_INFO_FORMAT: u32 = 0x0106_acf8;
/// `"NavMesh (%08X) with %d Triangles in Cell %s"`.
const DETAILED_STRING_FORMAT: u32 = 0x0106_afec;
/// `"DisableNavMesh Script Function: Did not find matching NavMeshInfo for NavMesh ID parameter %08X"`.
const DISABLE_NO_INFO_FORMAT: u32 = 0x0106_b078;
/// `"DisableNavMesh Script Function: Did not find matching NavMesh for NavMesh ID parameter %08X"`.
const DISABLE_NO_MESH_FORMAT: u32 = 0x0106_b018;

/// RTTI type descriptors of `TESForm` and `TESObjectCELL`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;

/// Chunk types (four characters, little-endian).
const CHUNK_NVDP: u32 = 0x5044_564e;
const CHUNK_NVGD: u32 = 0x4447_564e;
const CHUNK_NVCA: u32 = 0x4143_564e;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_NVEX: u32 = 0x5845_564e;
const CHUNK_NVER: u32 = 0x5245_564e;
const CHUNK_NVTR: u32 = 0x5254_564e;
const CHUNK_NVVX: u32 = 0x5856_564e;
/// The form-type byte `00472660` must return for a navmesh record.
const NAV_MESH_FORM_TYPE: u8 = 0x43;

/// Offsets in `NavMesh` used through other units' functions.
const MESH_REF_OBJECT_BASE: u32 = 0x1c;
const MESH_VERTICES: u32 = 0x28;
const MESH_TRIANGLES: u32 = 0x38;
const MESH_EXTRA_EDGE_INFO: u32 = 0x48;
const MESH_DOOR_PORTALS: u32 = 0x58;
const MESH_CLOSED_DOORS: u32 = 0x68;
const MESH_COVER: u32 = 0x78;
const MESH_POVS: u32 = 0x88;
const MESH_CLOSEST_POVS: u32 = 0x98;
const MESH_GRID: u32 = 0xa8;
const MESH_OBSTACLES: u32 = 0xd0;
const MESH_OBSTACLE_MAP: u32 = 0xe0;
const MESH_OBSTACLE_POVS: u32 = 0xe4;
const MESH_PARENT_CELL: u32 = 0x24;

/// `NavMeshInfo` fields (read at their offsets): the parent space's form id, the flag word, the
/// two int arrays at +0x24 and +0x34, and the map at +0x1c of the `NavMeshInfoMap`.
const INFO_PARENT_SPACE_ID: u32 = 0x04;
const INFO_FLAGS: u32 = 0x08;
const INFO_ARRAY_24: u32 = 0x24;
const INFO_ARRAY_34: u32 = 0x34;

// Callees outside this unit.
/// `TESFile`: the chunk's data size (`+0x25c`).
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile`: whether the file's data must be byte-swapped (`+0x299`).
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// `TESFile::GetTESForm` (engine map): the form type byte of the record.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
/// `TESFile::GetTESChunk` (engine map): the current chunk's type.
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
/// `TESFile`: moves to the next chunk, false at the end of the record.
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData` (engine map, `_ov3`): `(buffer, size)`.
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
/// `TESFile::GetMaster` (engine map).
const FILE_GET_MASTER: u32 = 0x0047_1c20;
/// Byte-swaps the `u32` at the address (cdecl, second word unused).
const SWAP_U32: u32 = 0x0040_1080;
/// Byte-swaps the `u16` at the address (cdecl, second word unused).
const SWAP_U16: u32 = 0x0040_7a90;
/// Byte-swaps three `u32` (a point).
const SWAP_POINT: u32 = 0x005a_6b10;
/// Byte-swaps a door portal (a `u32`, then a `u16` at +4).
const SWAP_DOOR_PORTAL: u32 = 0x0041_41e0;
/// The allocator (cdecl, size) and its free (cdecl, block).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `memcpy` wrapper (cdecl, destination, source, size).
const COPY_MEMORY: u32 = 0x0040_1460;
/// A 4-byte scope object constructed with `(0x2e, 1, file name, line)` and destroyed at the end
/// of `NavMesh::Load`.
const SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_DESTRUCT: u32 = 0x0040_4ee0;
/// Called on the mesh's `+0x1c` when `NavMesh::Load` finds the flag 0x20 set on entry.
const REF_OBJECT_ENTRY_CALL: u32 = 0x0040_1970;
/// Called on the mesh's `+0x1c` when the flag 0x20 is set after loading.
const REF_OBJECT_DELETED_CALL: u32 = 0x0040_f6e0;
/// `TESForm::LoadForm` (engine map).
const FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESForm::SetDelete` (engine map).
const FORM_SET_DELETE: u32 = 0x0048_4530;
/// `TESForm::SetDisabled` (engine map).
const FORM_SET_DISABLED: u32 = 0x0048_4af0;
/// `TESForm::GetFile` (engine map).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// Looks a form up by id (cdecl).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `BSSimpleArray<int, 1024>` vtable (RTTI `.?AV?$BSSimpleArray@H$0EAA@@`).
const INT_ARRAY_VTABLE: u32 = 0x0106_b0dc;
/// `004534f0` on the mesh's form: the altered flag.
const FORM_ALTERED: u32 = 0x0045_34f0;
/// `00693ef0`: sets the navmesh info's flag 0x10.
const INFO_SET_FLAG_10: u32 = 0x0069_3ef0;
/// `NiPointer<T>::Assign` (`006e5cc0`, thiscall).
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// `BSSimpleArray<unsigned short, 1024>::SetSize` (`005eee80`).
const UNSIGNED_SHORT_SET_SIZE: u32 = 0x005e_ee80;
/// The map's bucket count (+4), bucket table (+8) and item count (+0xc).
const MAP_BUCKETS: u32 = 0x4;
const MAP_TABLE: u32 = 0x8;
const MAP_COUNT: u32 = 0xc;
/// A map item's key (+4); the obstacle map's value at +8, the point-of-view map's at +6.
const ITEM_KEY: u32 = 0x4;
const OBSTACLE_ITEM_VALUE: u32 = 0x8;
const POV_ITEM_VALUE: u32 = 0x6;

/// The word at +0x24 (the mesh's parent cell).
const GET_PARENT_CELL: u32 = 0x0059_bb30;
/// `__RTDynamicCast`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// Debug print (cdecl, format, ...).
const PRINT: u32 = 0x005b_5e40;
/// `BSStringT` constructor, destructor, `sprintf`.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_PRINTF: u32 = 0x0040_6f60;
/// `TES::GetNavMeshInfoMap` (engine map).
const TES_GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
/// `BSSimpleArray` element addresses: 2-byte (`005eeda0`).
const ELEMENT_2: u32 = 0x005e_eda0;
/// `BSSimpleArray<BGSBodyPart *>::AddUninitialized` (engine map): appends `*value`.
const ARRAY_APPEND_4: u32 = 0x007c_b2e0;
/// `BSSimpleArray<BGSBodyPart *>::_MoveItems` (engine map), here `(index, 1)`: removes an element.
const ARRAY_REMOVE_4: u32 = 0x009a_4320;
/// Removes element `index` of the door portal array (`(index, 1)`).
const DOOR_PORTALS_REMOVE: u32 = 0x0084_4c90;
/// Clears the given bits of a triangle's flags.
const TRIANGLE_CLEAR_FLAGS: u32 = 0x0051_9270;
/// `NavMesh`: `pNavMeshInfo` is at +0x104; `NavMesh::GetParentSpace` (engine map).
const MESH_GET_PARENT_SPACE: u32 = 0x0068_ef70;
/// `NavMesh::CheckNavMesh` (engine map).
const MESH_CHECK: u32 = 0x0068_f6d0;
/// `NavMesh::ClearNavMesh` (engine map).
const MESH_CLEAR: u32 = 0x0069_0d50;
/// `NavMesh`: rebuilds the cover array.
const MESH_REBUILD_COVER: u32 = 0x0069_10a0;
/// `NavMesh`: called when the grid chunk does not load.
const MESH_BAD_GRID: u32 = 0x0069_59b0;
/// `NavMesh`: called when no `NavMeshInfo` matches the mesh.
const MESH_CREATE_TEMPORARY_INFO: u32 = 0x0069_86d0;
/// `NavMesh`: called after enabling a mesh (`00694500`).
const MESH_ENABLED_CALL: u32 = 0x0069_aa20;
/// `NavMesh::FixPortalsFromNavMeshDeletion` (engine map; cdecl, info).
const MESH_FIX_PORTALS: u32 = 0x0069_53b0;
/// `NavMeshGrid::Load` (engine map): `(buffer, size, file)`.
const GRID_LOAD: u32 = 0x0069_da40;
/// Copies one `NavMeshGrid` into another.
const GRID_COPY: u32 = 0x0069_dd50;
/// `EdgeExtraInfo` loader before version 9: `(info, file, data)`.
const EDGE_INFO_LOAD_OLD: u32 = 0x0069_d240;
/// Called with `(info, mesh)` after a mesh found its `NavMeshInfo`.
const INFO_ATTACH_MESH: u32 = 0x005a_8040;
/// `NavMeshInfoMap::DeleteNavMeshInfo` (engine map).
const INFO_MAP_DELETE: u32 = 0x006b_6a00;
/// `NavMeshInfoMap`: called with the mesh's form id when the loaded mesh has the flag 0x20.
const INFO_MAP_REMOVE: u32 = 0x006b_6990;
/// The first position of a `NiTMap`.
const MAP_GET_FIRST_POS: u32 = 0x004b_9ba0;
/// `NiPointer`: construct from a raw pointer, copy-construct.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_COPY: u32 = 0x0055_9a40;
/// `00408d60`: the byte at the object it returns decides whether `NavMesh::Load` checks.
const LOAD_CHECK: u32 = 0x0040_8d60;
/// `00460340`: the byte `00693e60` passes to the info map's slot `+0xc8`.
const MAP_FLAG_BYTE: u32 = 0x0046_0340;
/// `00544210`: the cell's key the group records compare a label with.
const CELL_KEY: u32 = 0x0054_4210;
/// `NavMeshInfo`: stores `value` in the float at +0x20.
const INFO_SET_FLOAT_20: u32 = 0x0069_3d50;
/// `00694660`: clamps the `u16` at the address to `minimum..=maximum`.
const CLAMP_U16: u32 = 0x0069_4660;
/// `00694890`, `006949d0`, `00694b10`, `006950f0`: the `SetSize` of the vertex, triangle, extra
/// edge info and door portal arrays.
const VERTEX_SET_SIZE: u32 = 0x0069_4890;
const TRIANGLE_SET_SIZE: u32 = 0x0069_49d0;
const EDGE_INFO_SET_SIZE: u32 = 0x0069_4b10;
const DOOR_PORTAL_SET_SIZE: u32 = 0x0069_50f0;
/// `00694de0`, `00694e10`: the `BSSimpleArray<int, 1024>` constructor and destructor.
const INT_ARRAY_NEW: u32 = 0x0069_4de0;
const INT_ARRAY_DTOR: u32 = 0x0069_4e10;
/// The array copies of `006942e0` and the two map accessors it uses.
const COPY_VERTICES: u32 = 0x0069_4e30;
const COPY_TRIANGLES: u32 = 0x0069_4ea0;
const COPY_EDGE_INFOS: u32 = 0x0069_4f20;
const COPY_COVER: u32 = 0x0069_4f80;
const COPY_OBSTACLES: u32 = 0x0069_4fe0;
const COPY_CLOSED_DOORS: u32 = 0x0069_5040;
const OBSTACLE_MAP_SET_AT: u32 = 0x0069_46a0;
const OBSTACLE_MAP_GET_NEXT: u32 = 0x0069_47e0;
const POV_MAP_SET_AT: u32 = 0x0069_4c50;
const POV_MAP_GET_NEXT: u32 = 0x0069_4d30;
/// The vtable slot of a `BSSimpleArray`'s allocation.
const SLOT_ALLOCATE: u32 = 0x4;
/// The `SetSize` callees of `BSSimpleArray<unsigned short, 1024>`.
const U16_REALLOCATE: u32 = 0x005e_f6a0;
const U16_CONSTRUCT: u32 = 0x005e_f650;
const U16_DESTRUCT: u32 = 0x0072_ba80;

/// The word at `address`.
fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}

/// The `BSSimpleArray` size (the word at +8).
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The `NavMeshInfoMap` of the `TES` singleton.
fn nav_mesh_info_map(e: &mut Engine) -> u32 {
    let tes: u32 = e.global(TES_INSTANCE);
    e.call(TES_GET_NAV_MESH_INFO_MAP, &args![tes]).u32()
}

/// The form id of `form` (the word at +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A temporary `BSStringT` filled by the mesh's virtual slot `+0x90`, passed as its character
/// pointer to `f`.
fn with_detailed_string(e: &mut Engine, mesh: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(8, |e, text| {
        let text = text.addr();
        e.call(STRING_CONSTRUCT, &args![text]);
        e.vcall(mesh, 0x90, &args![text]);
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        f(e, chars);
        e.call(STRING_DESTRUCT, &args![text]);
    });
}

// Typed from 005eee80
/// `BSSimpleArray<unsigned short, 1024>::SetSize` (Xbox PDB, `thiscall(this, count, shrink)`):
/// 2-byte elements. Zero clears (`008454f0` with the byte); growing past the capacity allocates
/// (vtable slot +4, when the capacity is 0) or reallocates (`005ef6a0`) and constructs the new
/// elements (`005ef650`); shrinking destroys the dropped ones (`0072ba80`) and, with `shrink`
/// at a quarter of the capacity or less, reallocates to the count.
pub fn unsigned_short_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: bool) {
    const STRIDE: u32 = 2;
    if count == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, this.cast(), u8::from(shrink))
        );
        return;
    }
    let reserved = e.get(this, SimpleArray::capacity);
    if count > reserved {
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![count]).u32();
            e.set(this, SimpleArray::data, buffer);
        } else {
            let size = e.get(this, SimpleArray::size);
            e.call(U16_REALLOCATE, &args![this, count, size]);
        }
        e.set(this, SimpleArray::capacity, count);
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(size.wrapping_mul(STRIDE));
        e.call(U16_CONSTRUCT, &args![this, first, count.wrapping_sub(size)]);
        e.set(this, SimpleArray::size, count);
    } else if count < e.get(this, SimpleArray::size) {
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(count.wrapping_mul(STRIDE));
        e.call(U16_DESTRUCT, &args![this, first, size.wrapping_sub(count)]);
        e.set(this, SimpleArray::size, count);
        if shrink && count <= e.get(this, SimpleArray::capacity) >> 2 {
            e.call(U16_REALLOCATE, &args![this, count, count]);
            e.set(this, SimpleArray::capacity, count);
        }
    } else {
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(size.wrapping_mul(STRIDE));
        e.call(U16_CONSTRUCT, &args![this, first, count.wrapping_sub(size)]);
        e.set(this, SimpleArray::size, count);
    }
}

/// The `DATA` chunk: 0x14 bytes before version 5 (no door portal count), 0x18 from 5: parent
/// cell id and the counts of vertices, triangles, extra edge infos, cover triangles and door
/// portals. Sizes the arrays, resolves the parent cell (or falls back to
/// [`FALLBACK_PARENT_CELL`]). A triangle count of `0x10000000` or more is a marker: it is
/// reduced by `0x10000000` and the mesh is later rejected (`unresolved`).
fn load_data_chunk(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    file: Ptr,
    version: i32,
    data: u32,
    unresolved: &mut bool,
) {
    let mesh = this.addr();
    if version < 5 {
        e.call(FILE_GET_CHUNK_DATA, &args![file, data, 0x14u32]);
        e.mem.set_u32(data + 0x14, 0);
    } else {
        e.call(FILE_GET_CHUNK_DATA, &args![file, data, 0x18u32]);
    }
    if e.call(FILE_NEEDS_SWAP, &args![file]).bool() {
        typed_call!(
            FAMILY,
            0x0069_3dc0,
            data_chunk_byte_swap(e, Ptr::<()>::new(data))
        );
    }
    let triangles = word(e, data + 8);
    if triangles >= 0x1000_0000 {
        e.mem.set_u32(data + 8, triangles.wrapping_sub(0x1000_0000));
        *unresolved = true;
    }
    let count = word(e, data + 4);
    e.call(
        VERTEX_SET_SIZE,
        &args![Ptr::<()>::new(mesh + MESH_VERTICES), count, true],
    );
    let count = word(e, data + 8);
    e.call(
        TRIANGLE_SET_SIZE,
        &args![Ptr::<()>::new(mesh + MESH_TRIANGLES), count, true],
    );
    let count = word(e, data + 0x0c);
    e.call(
        EDGE_INFO_SET_SIZE,
        &args![Ptr::<()>::new(mesh + MESH_EXTRA_EDGE_INFO), count, true],
    );
    let count = word(e, data + 0x10);
    typed_call!(
        FAMILY,
        0x005e_ee80,
        unsigned_short_set_size(e, Ptr::<SimpleArray>::new(mesh + MESH_COVER), count, true)
    );
    let count = word(e, data + 0x14);
    e.call(
        DOOR_PORTAL_SET_SIZE,
        &args![Ptr::<()>::new(mesh + MESH_DOOR_PORTALS), count, true],
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5d50,
        crate::forms::tesform::add_compile_index(e, data, file.addr())
    );
    let cell_id = word(e, data);
    let form = e.call(LOOKUP_FORM, &args![cell_id]).u32();
    let cell = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_CELL, 0u32],
        )
        .u32();
    e.mem.set_u32(mesh + MESH_PARENT_CELL, cell);
    if e.mem.u32(mesh + MESH_PARENT_CELL) == 0 {
        let id = form_id(e, mesh);
        let cell_id = word(e, data);
        e.call(PRINT, &args![NO_PARENT_CELL_FORMAT, cell_id, id]);
        let fallback: u32 = e.global(FALLBACK_PARENT_CELL);
        if fallback != 0 {
            let fallback_id = form_id(e, fallback);
            e.call(PRINT, &args![REMAP_PARENT_FORMAT, fallback_id]);
            let fallback: u32 = e.global(FALLBACK_PARENT_CELL);
            e.mem.set_u32(mesh + MESH_PARENT_CELL, fallback);
        }
    }
}

/// The `NVDP` chunk: the door portals (8 bytes: door reference id, then the triangle at +4).
/// Each id is resolved to its form; a portal whose door is not found is reported, its triangle
/// (when in range) loses flag `0x400`, and it is removed.
fn load_door_portals_chunk(e: &mut Engine, this: Ptr<NavMesh>, file: Ptr) {
    let mesh = this.addr();
    let portals: Ptr<SimpleArray> = Ptr::<SimpleArray>::new(mesh + MESH_DOOR_PORTALS);
    let mut count = array_size(e, portals.addr()) as i32;
    let first = typed_call!(FAMILY, 0x0069_50d0, super::search::entry_8(e, portals, 0));
    e.call(
        FILE_GET_CHUNK_DATA,
        &args![file, first, (count as u32).wrapping_shl(3)],
    );
    let mut index = 0i32;
    while index < count {
        if e.call(FILE_NEEDS_SWAP, &args![file]).bool() {
            let portal = typed_call!(
                FAMILY,
                0x0069_50d0,
                super::search::entry_8(e, portals, index as u32)
            );
            e.call(SWAP_DOOR_PORTAL, &args![portal]);
        }
        let portal = typed_call!(
            FAMILY,
            0x0069_50d0,
            super::search::entry_8(e, portals, index as u32)
        );
        let door_id = word(e, portal);
        let (door_id, door) = e.with_stack(4, |e, id_slot| {
            e.mem.set_u32(id_slot.addr(), door_id);
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(e, id_slot.addr(), file.addr())
            );
            let door_id = word(e, id_slot.addr());
            let door = e.call(LOOKUP_FORM, &args![door_id]).u32();
            (door_id, door)
        });
        if door != 0 {
            let portal = typed_call!(
                FAMILY,
                0x0069_50d0,
                super::search::entry_8(e, portals, index as u32)
            );
            e.mem.set_u32(portal, door);
        } else {
            with_detailed_string(e, mesh, |e, chars| {
                e.call(PRINT, &args![DOOR_NOT_FOUND_FORMAT, door_id, chars]);
                let portal = typed_call!(
                    FAMILY,
                    0x0069_50d0,
                    super::search::entry_8(e, portals, index as u32)
                );
                let triangle = e.mem.u16(portal + 4) as u32;
                if triangle < array_size(e, mesh + MESH_TRIANGLES) {
                    let record = typed_call!(
                        FAMILY,
                        0x0055_8dd0,
                        super::navmesh::triangle_at(
                            e,
                            Ptr::<SimpleArray>::new(mesh + MESH_TRIANGLES),
                            triangle
                        )
                    );
                    e.call(TRIANGLE_CLEAR_FLAGS, &args![record, 0x400u32]);
                }
                e.call(DOOR_PORTALS_REMOVE, &args![portals, index, true]);
            });
            index -= 1;
            count -= 1;
        }
        index += 1;
    }
}

/// The `NVEX` chunk: the extra edge infos, from a heap copy of the chunk. Before version 5 each
/// entry is a 0x30-byte record read 0x2e bytes apart whose word at +8 marks an old door portal
/// (the entry's index goes into `old_portals`) and whose word at +4 and `u16` at +0x2c are
/// passed on; before 9 the data goes to the old loader (`0069d240`), from 9 to `0069d1d0`, each
/// followed by the entry's size.
fn load_extra_edge_info_chunk(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    file: Ptr,
    version: i32,
    old_portals: u32,
) {
    let infos = this.addr() + MESH_EXTRA_EDGE_INFO;
    let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
    let buffer = e.call(ALLOCATE, &args![size]).u32();
    e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, size]);
    let mut cursor = buffer;
    if version < 5 {
        let count = array_size(e, infos);
        let mut index = 0u32;
        while index < count {
            e.with_stack(0x30, |e, record| {
                let record = record.addr();
                e.call(COPY_MEMORY, &args![record, cursor, 0x30u32]);
                if word(e, record + 8) != 0 {
                    e.with_stack(4, |e, value| {
                        e.mem.set_u32(value.addr(), index);
                        e.call(ARRAY_APPEND_4, &args![old_portals, value]);
                    });
                }
                e.with_stack(8, |e, converted| {
                    let converted = converted.addr();
                    let portal = word(e, record + 4);
                    e.mem.set_u32(converted, portal);
                    let triangle = e.mem.u16(record + 0x2c);
                    e.mem.set_u16(converted + 4, triangle);
                    let info = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(infos), index)
                    );
                    e.call(EDGE_INFO_LOAD_OLD, &args![info, file, converted]);
                });
            });
            cursor = typed_call!(FAMILY, 0x0069_3db0, entry_size_old(e)).wrapping_add(cursor);
            index += 1;
        }
    } else if version < 9 {
        let count = array_size(e, infos);
        for index in 0..count {
            let info = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(infos), index)
            );
            e.call(EDGE_INFO_LOAD_OLD, &args![info, file, cursor]);
            let info = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(infos), index)
            );
            cursor = typed_call!(FAMILY, 0x0069_3d10, entry_size_v5(e, Ptr::<()>::new(info)))
                .wrapping_add(cursor);
        }
    } else {
        let count = array_size(e, infos);
        for index in 0..count {
            let info = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(infos), index)
            );
            typed_call!(
                FAMILY,
                0x0069_d1d0,
                super::element_array::edge_extra_info_load(e, Ptr::<()>::new(info), file, cursor)
            );
            let info = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(infos), index)
            );
            cursor = typed_call!(FAMILY, 0x0069_3cd0, entry_size_v9(e, Ptr::<()>::new(info)))
                .wrapping_add(cursor);
        }
    }
    e.call(FREE, &args![buffer]);
}

/// One chunk of the record (the body of `NavMesh::Load`'s loop).
fn load_chunk(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    file: Ptr,
    frame: &LoadFrame,
    unresolved: &mut bool,
) {
    let mesh = this.addr();
    let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
    let version = e.mem.i32(frame.version);
    let swap = |e: &mut Engine| e.call(FILE_NEEDS_SWAP, &args![file]).bool();
    match chunk {
        CHUNK_EDID => {
            let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
            // `_alloca_probe_16`: the block is padded so that its size is 4 modulo 16 (the
            // return address completes the 16).
            let padded = size.wrapping_add(4u32.wrapping_sub(size) & 0xf);
            e.with_stack(padded, |e, buffer| {
                e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0x200u32]);
                e.vcall(mesh, 0x134, &args![buffer]);
            });
        }
        CHUNK_OBND => {
            e.vcall(mesh, 0xe0, &args![file]);
        }
        CHUNK_NVER => {
            e.call(FILE_GET_CHUNK_DATA, &args![file, frame.version, 4u32]);
            if swap(e) {
                e.call(SWAP_U32, &args![frame.version, 0u32]);
            }
        }
        CHUNK_DATA => {
            load_data_chunk(e, this, file, version, frame.data, unresolved);
        }
        CHUNK_NVVX => {
            let vertices = mesh + MESH_VERTICES;
            let bytes = array_size(e, vertices).wrapping_mul(12);
            let first = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(vertices), 0u32)
            );
            e.call(FILE_GET_CHUNK_DATA, &args![file, first, bytes]);
            if swap(e) {
                let count = array_size(e, vertices);
                for index in 0..count {
                    let vertex = typed_call!(
                        FAMILY,
                        0x006a_1440,
                        super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(vertices), index)
                    );
                    e.call(SWAP_POINT, &args![vertex]);
                }
            }
        }
        CHUNK_NVCA => {
            let cover = mesh + MESH_COVER;
            let bytes = array_size(e, cover).wrapping_shl(1);
            let first = e.call(ELEMENT_2, &args![cover, 0u32]).u32();
            e.call(FILE_GET_CHUNK_DATA, &args![file, first, bytes]);
            if swap(e) {
                let count = array_size(e, cover);
                for index in 0..count {
                    let item = e.call(ELEMENT_2, &args![cover, index]).u32();
                    e.call(SWAP_U16, &args![item, 0u32]);
                }
            }
        }
        CHUNK_NVDP => load_door_portals_chunk(e, this, file),
        CHUNK_NVTR => {
            let triangles = mesh + MESH_TRIANGLES;
            let bytes = array_size(e, triangles).wrapping_shl(4);
            let first = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(triangles), 0u32)
            );
            e.call(FILE_GET_CHUNK_DATA, &args![file, first.addr(), bytes]);
            let count = array_size(e, triangles);
            for index in 0..count {
                if swap(e) {
                    let triangle = typed_call!(
                        FAMILY,
                        0x0055_8dd0,
                        super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(triangles), index)
                    );
                    typed_call!(FAMILY, 0x0069_3c10, triangle_byte_swap(e, triangle));
                }
                let triangle = typed_call!(
                    FAMILY,
                    0x0055_8dd0,
                    super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(triangles), index)
                );
                typed_call!(FAMILY, 0x0069_3bd0, set_bits_13_15(e, triangle, 0));
            }
        }
        CHUNK_NVGD => {
            let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
            let buffer = e.call(ALLOCATE, &args![size]).u32();
            e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, size]);
            let loaded = e
                .call(GRID_LOAD, &args![mesh + MESH_GRID, buffer, size, file])
                .bool();
            if !loaded {
                with_detailed_string(e, mesh, |e, chars| {
                    e.call(PRINT, &args![BAD_GRID_FORMAT, chars]);
                    e.call(MESH_BAD_GRID, &args![mesh]);
                });
            }
            e.call(FREE, &args![buffer]);
        }
        CHUNK_NVEX => {
            load_extra_edge_info_chunk(e, this, file, version, frame.old_portals);
        }
        _ => {}
    }
}

/// `NavMesh::Load`'s locals that the game keeps in memory: the scope object, the
/// old-door-portal index array (`BSSimpleArray<int>`), the record version and the `DATA` chunk.
struct LoadFrame {
    scope: u32,
    old_portals: u32,
    version: u32,
    data: u32,
}

/// The upgrades after loading for a mesh without the flag 0x20; false when there is no
/// `NavMeshInfoMap`.
fn load_upgrade(e: &mut Engine, this: Ptr<NavMesh>, version: i32, old_portals: u32) -> bool {
    let mesh = this.addr();
    let triangles = mesh + MESH_TRIANGLES;
    if version < 5 {
        if array_size(e, old_portals) > 0 {
            with_detailed_string(e, mesh, |e, chars| {
                e.call(PRINT, &args![OLD_DOOR_PORTALS_FORMAT, chars]);
            });
        }
        let count = array_size(e, old_portals) as i32;
        let mut index = count.wrapping_sub(1);
        while index >= 0 {
            let item = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, old_portals, index)
            );
            #[allow(clippy::cast_possible_truncation)]
            let info = word(e, item) as u16;
            typed_call!(
                FAMILY,
                0x0069_0e90,
                super::navmesh_records::delete_extra_edge_info(e, this, info)
            );
            index -= 1;
        }
    }
    if version < 6 {
        // The flag is never set: the conversion it reports was removed.
        let cover_failed = false;
        let count = array_size(e, triangles);
        for index in 0..count {
            typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, (index & 0xffff) as u16)
            );
        }
        e.call(MESH_REBUILD_COVER, &args![mesh]);
        if cover_failed {
            with_detailed_string(e, mesh, |e, chars| {
                let id = form_id(e, mesh);
                e.call(PRINT, &args![COVER_FORMAT, id, chars]);
            });
        }
    }
    if version < 8 {
        let count = array_size(e, triangles);
        for index in 0..count {
            #[allow(clippy::cast_possible_truncation)]
            let at = (index & 0xffff) as u16;
            let triangle = typed_call!(FAMILY, 0x0055_82f0, super::navmesh::triangle(e, this, at));
            if typed_call!(FAMILY, 0x0069_3b90, super::navmesh::flag_10(e, triangle)) {
                typed_call!(FAMILY, 0x0069_3bb0, toggle_flag_10(e, triangle));
            }
        }
    }
    let map = nav_mesh_info_map(e);
    if map == 0 {
        return false;
    }
    let id = form_id(e, mesh);
    let map = nav_mesh_info_map(e);
    let info = typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, Ptr::<()>::new(map), id)
    );
    e.set(this, NavMesh::info, info);
    let info = e.get(this, NavMesh::info);
    if info == 0 {
        let id = form_id(e, mesh);
        e.call(PRINT, &args![NO_INFO_FORMAT, id]);
        e.call(MESH_CREATE_TEMPORARY_INFO, &args![mesh]);
    } else {
        if typed_call!(
            FAMILY,
            0x0069_0830,
            super::navmesh::info_world_space(e, Ptr::<NavMeshInfo>::new(info))
        ) == 0
        {
            let space = e.call(MESH_GET_PARENT_SPACE, &args![mesh]).u32();
            let space_id = form_id(e, space);
            let info = e.get(this, NavMesh::info);
            e.mem.set_u32(info + INFO_PARENT_SPACE_ID, space_id);
        }
        let info = e.get(this, NavMesh::info);
        e.call(INFO_ATTACH_MESH, &args![info, mesh]);
    }
    if version < 10 {
        let count = array_size(e, triangles);
        let mut flagged = 0u32;
        for index in 0..count {
            #[allow(clippy::cast_possible_truncation)]
            let at = (index & 0xffff) as u16;
            let triangle = typed_call!(FAMILY, 0x0055_82f0, super::navmesh::triangle(e, this, at));
            if typed_call!(FAMILY, 0x0069_3b70, super::navmesh::flag_40(e, triangle)) {
                flagged += 1;
            }
        }
        let info = e.get(this, NavMesh::info);
        if info != 0 && count != 0 {
            // FILD/FILD/FDIVP at the default 53-bit precision, then FSTP.
            #[allow(clippy::cast_possible_truncation)]
            let ratio = (flagged as f64 / count as f64) as f32;
            e.call(INFO_SET_FLOAT_20, &args![Ptr::<()>::new(info), ratio]);
        }
    }
    if version < 11 {
        let count = array_size(e, triangles);
        for index in 0..count {
            #[allow(clippy::cast_possible_truncation)]
            let at = (index & 0xffff) as u16;
            let triangle = typed_call!(FAMILY, 0x0055_82f0, super::navmesh::triangle(e, this, at));
            if !typed_call!(FAMILY, 0x0069_3b70, super::navmesh::flag_40(e, triangle))
                || !typed_call!(
                    FAMILY,
                    0x0069_0e10,
                    super::triangle::has_edge_info(e, triangle)
                )
            {
                continue;
            }
            for edge in 0..3i32 {
                if !typed_call!(
                    FAMILY,
                    0x0068_f1d0,
                    super::navmesh::edge_flag(e, triangle, edge as u32)
                ) {
                    continue;
                }
                let slot =
                    typed_call!(FAMILY, 0x0068_f2c0, super::navmesh::link(e, triangle, edge));
                let edge_info = typed_call!(
                    FAMILY,
                    0x0069_3d30,
                    super::navmesh::edge_info_at(e, this, slot)
                );
                if e.get(this, NavMesh::info) == 0 {
                    continue;
                }
                let mut position = 0u32;
                loop {
                    let info = e.get(this, NavMesh::info);
                    if position >= array_size(e, info + INFO_ARRAY_24) {
                        break;
                    }
                    let info = e.get(this, NavMesh::info);
                    let item = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, info + INFO_ARRAY_24, position)
                    );
                    if word(e, item) == word(e, edge_info + 4) {
                        let info = e.get(this, NavMesh::info);
                        e.call(ARRAY_REMOVE_4, &args![info + INFO_ARRAY_24, position, 1u32]);
                        let info = e.get(this, NavMesh::info);
                        e.call(ARRAY_APPEND_4, &args![info + INFO_ARRAY_34, edge_info + 4]);
                        break;
                    }
                    position += 1;
                }
            }
        }
    }
    true
}

/// `NavMesh::Load`'s body after the scope object and the early returns, with the
/// old-door-portal array constructed.
fn load_record(e: &mut Engine, this: Ptr<NavMesh>, file: Ptr, frame: &LoadFrame) -> bool {
    let mesh = this.addr();
    e.call(FORM_LOAD_FORM, &args![mesh, file]);
    e.call(INT_ARRAY_NEW, &args![Ptr::<()>::new(frame.old_portals)]);
    e.mem.set_i32(frame.version, 1);
    let mut unresolved = false;
    if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
        loop {
            load_chunk(e, this, file, frame, &mut unresolved);
            if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
                break;
            }
        }
    }
    if unresolved {
        with_detailed_string(e, mesh, |e, chars| {
            e.call(PRINT, &args![UNRESOLVED_FORMAT, chars]);
            e.call(MESH_CLEAR, &args![mesh, true]);
            e.set(this, NavMesh::info, 0);
            e.mem.set_u32(mesh + MESH_PARENT_CELL, 0);
            e.call(FORM_SET_DELETE, &args![mesh, true]);
        });
    }
    let result = if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
        e.call(REF_OBJECT_DELETED_CALL, &args![mesh + MESH_REF_OBJECT_BASE]);
        let id = form_id(e, mesh);
        let map = nav_mesh_info_map(e);
        e.call(INFO_MAP_REMOVE, &args![map, id]);
        false
    } else {
        if e.get(this, NavMesh::info) != 0 {
            e.set(this, NavMesh::info, 0);
        }
        let version = e.mem.i32(frame.version);
        if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh))
            && !load_upgrade(e, this, version, frame.old_portals)
        {
            e.call(INT_ARRAY_DTOR, &args![Ptr::<()>::new(frame.old_portals)]);
            return false;
        }
        let check = e.call(LOAD_CHECK, &args![LOAD_CHECK_OBJECT]).u32();
        let checked = e.mem.u8(check) != 0 || !e.call(FILE_GET_MASTER, &args![file]).bool();
        if checked && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
            e.call(MESH_CHECK, &args![mesh, false]);
        }
        true
    };
    e.call(INT_ARRAY_DTOR, &args![Ptr::<()>::new(frame.old_portals)]);
    result
}

// Typed from 00692950
/// `NavMesh::Load` (Xbox PDB): loads the mesh from the record `file` is on. Returns false when
/// the mesh has the flag 0x20 on entry (after `00401970` on its `+0x1c`), when the record's form
/// type is not `0x43`, when the loaded mesh has the flag 0x20 (it is then removed from the
/// `NavMeshInfoMap`) or when there is no `NavMeshInfoMap`; true otherwise.
///
/// The chunks: `NVER` (version, default 1), `DATA` (counts and parent cell), `NVVX` (vertices),
/// `NVTR` (triangles, whose bits 13 to 15 are cleared), `NVCA` (cover), `NVDP` (door portals),
/// `NVGD` (grid), `NVEX` (extra edge infos), `EDID` (editor id, virtual slot `+0x134`) and
/// `OBND` (slot `+0xe0`); data is byte-swapped when the file says so. A mesh with the
/// unresolved marker is reported, cleared and deleted. Then, by version, the upgrades of
/// [`load_upgrade`]; finally the mesh is checked (`NavMesh::CheckNavMesh(0)`) unless the file
/// is a master and the byte `00408d60` returns is zero.
pub fn nav_mesh_load(e: &mut Engine, this: Ptr<NavMesh>, file: Ptr) -> bool {
    e.with_stack(0x30, |e, block| {
        let block = block.addr();
        let frame = LoadFrame {
            scope: block,
            old_portals: block + 0x04,
            version: block + 0x14,
            data: block + 0x18,
        };
        let mesh = this.addr();
        e.call(
            SCOPE_CONSTRUCT,
            &args![frame.scope, 0x2eu32, 1u32, SOURCE_FILE_NAME, 0x113u32],
        );
        let result = if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
            e.call(REF_OBJECT_ENTRY_CALL, &args![mesh + MESH_REF_OBJECT_BASE]);
            false
        } else if e.call(FILE_GET_FORM_TYPE, &args![file]).u8() != NAV_MESH_FORM_TYPE {
            false
        } else {
            load_record(e, this, file, &frame)
        };
        e.call(SCOPE_DESTRUCT, &args![frame.scope]);
        result
    })
}

// Typed from 00693bb0
/// `NavMeshTriangle` method (`thiscall(triangle)`): toggles flag `0x10`.
pub fn toggle_flag_10(e: &mut Engine, this: Ptr<NavMeshTriangle>) {
    let flags = e.get(this, NavMeshTriangle::flags);
    e.set(this, NavMeshTriangle::flags, flags ^ 0x10);
}

// Typed from 00693bd0
/// `NavMeshTriangle` method (`thiscall(triangle, value)`): stores `value`, clamped to `0..=7`
/// (`00694660` on the argument's stack slot), in bits 13 to 15 of the flags.
pub fn set_bits_13_15(e: &mut Engine, this: Ptr<NavMeshTriangle>, value: u16) {
    let value = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value as u32);
        e.call(CLAMP_U16, &args![slot, 0u16, 7u16]);
        e.mem.u16(slot.addr())
    });
    let flags = e.get(this, NavMeshTriangle::flags);
    e.set(
        this,
        NavMeshTriangle::flags,
        flags & 0xffff_1fff | (value as u32) << 13,
    );
}

// Typed from 00693c10
/// `NavMeshTriangle` method (`thiscall(triangle)`): byte-swaps the flags and the six `u16`
/// slots (three vertices, three neighbours).
pub fn triangle_byte_swap(e: &mut Engine, this: Ptr<NavMeshTriangle>) {
    let triangle = this.addr();
    e.call(SWAP_U32, &args![triangle + 0xc, 0u32]);
    for offset in [0u32, 2, 4, 6, 8, 10] {
        e.call(SWAP_U16, &args![triangle + offset, 0u32]);
    }
}

// Typed from 00693cd0
/// Size of an `NVEX` entry from version 9 (`thiscall(this)`): [`entry_size_tail`] on
/// `this + 4`, plus 4 (10).
pub fn entry_size_v9(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0069_3cf0,
        entry_size_tail(e, Ptr::<()>::new(this.addr().wrapping_add(4)))
    )
    .wrapping_add(4)
}

// Typed from 00693cf0
/// Returns 6 (`4 + 2`); `this` is not read.
pub fn entry_size_tail(_e: &mut Engine, _unused_0: Ptr) -> u32 {
    6
}

// Typed from 00693d10
/// Size of an `NVEX` entry from version 5 to 8 (`thiscall(this)`): [`entry_size_tail`] on
/// `this + 4` (6).
pub fn entry_size_v5(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0069_3cf0,
        entry_size_tail(e, Ptr::<()>::new(this.addr().wrapping_add(4)))
    )
}

// Typed from 00693db0
/// Size of an `NVEX` entry before version 5: 0x2e.
pub fn entry_size_old(_e: &mut Engine) -> u32 {
    0x2e
}

// Typed from 00693dc0
/// Byte-swaps the six words of a `DATA` chunk (`thiscall(this)`).
pub fn data_chunk_byte_swap(e: &mut Engine, this: Ptr) {
    for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
        e.call(SWAP_U32, &args![this.addr() + offset, 0u32]);
    }
}

// Typed from 00693e60
/// `NavMesh` method (`thiscall(mesh)`): with the flag 0x800 set, sets flag `0x10` of the mesh's
/// `NavMeshInfo` ([`info_flag_10`]). Then, with the flag 0x20 set, clears the mesh
/// (`NavMesh::ClearNavMesh(0)`) and calls the `NavMeshInfoMap`'s virtual slot `+0xc8` with the
/// byte `00460340` returned for it beforehand; otherwise calls `00699b60`.
pub fn flags_800_20_follow_up(e: &mut Engine, this: Ptr<NavMesh>) {
    let mesh = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh)) {
        let info = typed_call!(FAMILY, 0x0068_efb0, super::navmesh::info(e, this));
        typed_call!(
            FAMILY,
            0x0069_3ef0,
            info_flag_10(e, Ptr::<()>::new(info), true)
        );
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mesh)) {
        let map = nav_mesh_info_map(e);
        let flag = e.call(MAP_FLAG_BYTE, &args![map]).u8();
        e.call(MESH_CLEAR, &args![mesh, false]);
        let map = nav_mesh_info_map(e);
        e.vcall(map, 0xc8, &args![flag]);
    } else {
        typed_call!(
            crate::navmesh_edges::FAMILY,
            0x0069_9b60,
            crate::navmesh_edges::rebuild_edge_pairs(e, this)
        );
    }
}

// Typed from 00693ef0
/// Sets (`set`) or clears flag `0x10` of the word at +8 (a `NavMeshInfo`'s flags here)
/// (`thiscall(this, set)`).
pub fn info_flag_10(e: &mut Engine, this: Ptr, set: bool) {
    let flags = word(e, this.addr() + INFO_FLAGS);
    let flags = if set {
        flags | 0x10
    } else {
        flags & 0xffff_ffef
    };
    e.mem.set_u32(this.addr() + INFO_FLAGS, flags);
}

// Typed from 00693f30
/// `NavMesh::GetFormDetailedString` (Xbox PDB, `thiscall(mesh, result)`): writes
/// `"NavMesh (%08X) with %d Triangles in Cell %s"` (form id, triangle count, the parent cell's
/// detailed string from its virtual slot `+0x90`, empty without a cell) into the string at
/// `result`.
pub fn get_form_detailed_string(e: &mut Engine, this: Ptr<NavMesh>, result: Ptr) {
    let mesh = this.addr();
    e.with_stack(8, |e, text| {
        let text = text.addr();
        e.call(STRING_CONSTRUCT, &args![text]);
        let cell = e.call(GET_PARENT_CELL, &args![mesh]).u32();
        if cell != 0 {
            e.vcall(cell, 0x90, &args![text]);
        }
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        let triangles = array_size(e, mesh + MESH_TRIANGLES);
        let id = form_id(e, mesh);
        e.call(
            STRING_PRINTF,
            &args![result, DETAILED_STRING_FORMAT, id, triangles, chars],
        );
        e.call(STRING_DESTRUCT, &args![text]);
    });
}

// Typed from 00693fe0
/// `NavMesh` method (`thiscall(mesh, value)`): sets the flag 0x20 to `value`. When it changes:
/// `TESForm::SetDelete(value)`, then virtual slot `+0xc8` with 1, or with 0 when setting it on a
/// mesh whose file is missing or not a master. When `value` is set, the portals into the mesh
/// are fixed (`NavMesh::FixPortalsFromNavMeshDeletion` on its `NavMeshInfo`) and the info is
/// deleted from the `NavMeshInfoMap`.
pub fn set_flag_20(e: &mut Engine, this: Ptr<NavMesh>, value: u8) {
    let mesh = this.addr();
    let current = u8::from(typed_call!(
        leaf::FAMILY,
        0x0044_0d80,
        leaf::form_flag_20(e, mesh)
    ));
    if value != current {
        let mut altered = 1u8;
        let source = e.call(FORM_GET_FILE, &args![mesh, 0u32]).u32();
        if value != 0 && (source == 0 || !e.call(FILE_GET_MASTER, &args![source]).bool()) {
            altered = 0;
        }
        e.call(FORM_SET_DELETE, &args![mesh, value]);
        e.vcall(mesh, 0xc8, &args![altered]);
    }
    if value != 0 {
        let info = typed_call!(FAMILY, 0x0068_efb0, super::navmesh::info(e, this));
        e.call(MESH_FIX_PORTALS, &args![info]);
        let id = form_id(e, mesh);
        let map = nav_mesh_info_map(e);
        e.call(INFO_MAP_DELETE, &args![map, id]);
    }
}

// Typed from 00694090
/// `NavMesh` method (`thiscall(mesh, value)`): `00484730(value)` on the form, then, when
/// `value` is set and the mesh has a parent cell, the cell's virtual slot `+0xc8` with 1.
pub fn set_listed(e: &mut Engine, this: Ptr<NavMesh>, value: u8) {
    let mesh = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4730,
        crate::forms::tesform::set_listed_flag(e, mesh, value != 0)
    );
    if value != 0 {
        let cell = word(e, mesh + MESH_PARENT_CELL);
        if cell != 0 {
            e.vcall(cell, 0xc8, &args![1u32]);
        }
    }
}

// Typed from 006940e0
/// `NavMesh` method on a file group record (`thiscall(mesh, record, accept, extra)`, `record[0]`
/// must equal the word at [`GROUP_RECORD_TAG`], group type at +0x0C, label at +8): type 6 needs
/// `accept`; types 6, 8 and 9 match when `00485be0` on the parent cell accepts the label (true
/// except for type 8); other types are passed to the parent cell's virtual slot `+0x110` when
/// `accept` is set. False otherwise.
pub fn group_record_matches(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    record: Ptr,
    accept: u8,
    extra: u8,
) -> bool {
    let record = record.addr();
    if record == 0 || word(e, record) != e.global::<u32>(GROUP_RECORD_TAG) {
        return false;
    }
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    let kind = word(e, record + 0x0c);
    let check_label = if kind == 6 {
        if accept == 0 {
            return false;
        }
        true
    } else {
        kind > 7 && kind <= 9
    };
    if !check_label {
        if accept == 0 {
            return false;
        }
        return e.vcall(cell, 0x110, &args![record, accept, extra]).bool();
    }
    let label = word(e, record + 8);
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_5be0,
        crate::forms::tesform::same_low_id(e, cell, label)
    ) {
        word(e, record + 0x0c) != 8
    } else {
        false
    }
}

// Typed from 006941c0
/// `NavMesh` method (`thiscall(mesh, result, record)`): fills the 0x14-byte group record at
/// `result` (cleared first) for the group `record` belongs to: for a group of type 3 or 5 whose
/// label is the parent cell's key (`00544210`) a type 6 group labelled with the cell's form id;
/// for a type 6 group of the cell a type 9 group labelled likewise. Nothing for a null `result`
/// or `record`.
pub fn group_record_for(e: &mut Engine, this: Ptr<NavMesh>, result: Ptr, record: Ptr) {
    let (result, record) = (result.addr(), record.addr());
    if result == 0 {
        return;
    }
    e.mem.set_u32(result, 0);
    if record == 0 {
        return;
    }
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    let cell_again = e.call(GET_PARENT_CELL, &args![this]).u32();
    let cell_id = form_id(e, cell_again);
    let kind = word(e, record + 0x0c);
    let fill = |e: &mut Engine, kind: u32, label: u32| {
        let tag: u32 = e.global(GROUP_RECORD_TAG);
        e.mem.set_u32(result, tag);
        e.mem.set_u32(result + 0x0c, kind);
        e.mem.set_u32(result + 8, label);
        e.mem.set_u32(result + 4, 0);
        e.mem.set_u32(result + 0x10, 0);
    };
    if kind == 3 || kind == 5 {
        let key = e.call(CELL_KEY, &args![cell]).u32();
        if word(e, record + 8) == key {
            fill(e, 6, cell_id);
        }
    } else if kind == 6 && word(e, record + 8) == cell_id {
        let tag: u32 = e.global(GROUP_RECORD_TAG);
        e.mem.set_u32(result, tag);
        e.mem.set_u32(result + 0x0c, 9);
        let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
        let label = form_id(e, cell);
        e.mem.set_u32(result + 8, label);
        e.mem.set_u32(result + 4, 0);
        e.mem.set_u32(result + 0x10, 0);
    }
}

// Typed from 006942c0
/// `NavMesh` method (`thiscall(mesh, id)`): `TESForm::SetFormID(id, 0)`.
pub fn mesh_set_form_id(e: &mut Engine, this: Ptr<NavMesh>, id: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5c10,
        crate::forms::tesform::set_form_id(e, this.addr(), id, false)
    );
}

// Typed from 006942e0
/// `NavMesh` method (`thiscall(mesh, target)`): copies this mesh into the mesh the `NiPointer`
/// at `target` holds: parent cell, vertices, triangles, extra edge infos, cover, grid
/// (`0069dd50`), obstacles, closed doors, every obstacle map entry (into the target's map,
/// through a `NiPointer` passed by value), every point-of-view map entry, the closest and
/// obstacle point-of-view arrays; the target's `pNavMeshInfo` is cleared.
pub fn copy_into_other(e: &mut Engine, this: Ptr<NavMesh>, target: Ptr) {
    let mesh = this.addr();
    let other = |e: &mut Engine| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
    let target_mesh = other(e);
    let cell = word(e, mesh + MESH_PARENT_CELL);
    e.mem.set_u32(target_mesh + MESH_PARENT_CELL, cell);
    let pairs: [(u32, u32); 3] = [
        (MESH_VERTICES, COPY_VERTICES),
        (MESH_TRIANGLES, COPY_TRIANGLES),
        (MESH_EXTRA_EDGE_INFO, COPY_EDGE_INFOS),
    ];
    for (offset, copy) in pairs {
        let target_mesh = other(e);
        e.call(
            copy,
            &args![
                Ptr::<()>::new(mesh + offset),
                Ptr::<()>::new(target_mesh + offset)
            ],
        );
    }
    let target_mesh = other(e);
    e.call(
        COPY_COVER,
        &args![
            Ptr::<()>::new(mesh + MESH_COVER),
            Ptr::<()>::new(target_mesh + MESH_COVER)
        ],
    );
    let target_mesh = other(e);
    e.call(GRID_COPY, &args![mesh + MESH_GRID, target_mesh + MESH_GRID]);
    let target_mesh = other(e);
    e.call(
        COPY_OBSTACLES,
        &args![
            Ptr::<()>::new(mesh + MESH_OBSTACLES),
            Ptr::<()>::new(target_mesh + MESH_OBSTACLES)
        ],
    );
    let target_mesh = other(e);
    e.call(
        COPY_CLOSED_DOORS,
        &args![
            Ptr::<()>::new(mesh + MESH_CLOSED_DOORS),
            Ptr::<()>::new(target_mesh + MESH_CLOSED_DOORS)
        ],
    );

    // Locals: the position (+0), the key (+4), the `NiPointer` (+8) and the by-value copy
    // (+0xc).
    e.with_stack(0x10, |e, locals| {
        let position = locals.addr();
        let key_slot = position + 4;
        let pointer = position + 8;
        let copy = position + 0x0c;
        let map = word(e, mesh + MESH_OBSTACLE_MAP);
        let first = e.call(MAP_GET_FIRST_POS, &args![map]).u32();
        e.mem.set_u32(position, first);
        while word(e, position) != 0 {
            e.call(POINTER_CONSTRUCT, &args![pointer, 0u32]);
            let map = word(e, mesh + MESH_OBSTACLE_MAP);
            e.call(
                OBSTACLE_MAP_GET_NEXT,
                &args![
                    Ptr::<()>::new(map),
                    Ptr::<()>::new(position),
                    Ptr::<()>::new(key_slot),
                    Ptr::<()>::new(pointer)
                ],
            );
            e.call(POINTER_COPY, &args![copy, pointer]);
            let value = word(e, copy);
            let key = e.mem.u16(key_slot);
            let target_mesh = other(e);
            let target_map = word(e, target_mesh + MESH_OBSTACLE_MAP);
            e.call(
                OBSTACLE_MAP_SET_AT,
                &args![Ptr::<()>::new(target_map), key, value],
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, Ptr::<()>::new(pointer))
            );
        }

        let povs = mesh + MESH_POVS;
        let first = e.call(MAP_GET_FIRST_POS, &args![povs]).u32();
        e.mem.set_u32(position, first);
        while word(e, position) != 0 {
            e.call(
                POV_MAP_GET_NEXT,
                &args![
                    Ptr::<()>::new(povs),
                    Ptr::<()>::new(position),
                    Ptr::<()>::new(key_slot),
                    Ptr::<()>::new(pointer)
                ],
            );
            let value = word(e, pointer);
            let key = e.mem.u16(key_slot);
            let target_mesh = other(e);
            e.call(
                POV_MAP_SET_AT,
                &args![Ptr::<()>::new(target_mesh + MESH_POVS), key, value],
            );
        }
    });

    let target_mesh = other(e);
    e.call(
        COPY_COVER,
        &args![
            Ptr::<()>::new(mesh + MESH_CLOSEST_POVS),
            Ptr::<()>::new(target_mesh + MESH_CLOSEST_POVS)
        ],
    );
    let target_mesh = other(e);
    e.call(
        COPY_COVER,
        &args![
            Ptr::<()>::new(mesh + MESH_OBSTACLE_POVS),
            Ptr::<()>::new(target_mesh + MESH_OBSTACLE_POVS)
        ],
    );
    let target_mesh = other(e);
    e.mem.set_u32(target_mesh + 0x104, 0);
}

// Typed from 00694500
/// `NavMesh::SetDisableNavMesh` (Xbox PDB, `thiscall(id, disable)`): finds the `NavMeshInfo`
/// of the mesh with form id `id` and its loaded mesh (reporting and returning false when either
/// is missing); when the mesh's flag 0x800 differs from `disable`, calls
/// `TESForm::SetDisabled(disable)`, sets the info's flag `0x10` likewise and, when enabling,
/// calls `0069aa20` on the mesh. True.
pub fn set_disable_nav_mesh(e: &mut Engine, id: u32, disable: u8) -> bool {
    let map = nav_mesh_info_map(e);
    let info = typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, Ptr::<()>::new(map), id)
    );
    if info == 0 {
        e.call(PRINT, &args![DISABLE_NO_INFO_FORMAT, id]);
        return false;
    }
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, slot.addr())
        );
        if !typed_call!(
            FAMILY,
            0x0069_0860,
            super::navmesh_records::info_get_mesh(e, Ptr::<()>::new(info), slot)
        ) {
            e.call(PRINT, &args![DISABLE_NO_MESH_FORMAT, id]);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, slot.addr())
            );
            return false;
        }
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let current = u8::from(typed_call!(
            leaf::FAMILY,
            0x0044_0da0,
            leaf::form_flag_800(e, mesh)
        ));
        if current != disable {
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            e.call(FORM_SET_DISABLED, &args![mesh, disable]);
            typed_call!(
                FAMILY,
                0x0069_3ef0,
                info_flag_10(e, Ptr::<()>::new(info), disable != 0)
            );
            if disable == 0 {
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                e.call(MESH_ENABLED_CALL, &args![mesh]);
            }
        }
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, slot.addr())
        );
        true
    })
}

/// The callees of one `BSSimpleArray<T, 1024>::SetSize` instance.
struct SetSizeCallees {
    element_size: u32,
    clear: u32,
    reallocate: u32,
    construct: u32,
    destruct: u32,
}

/// Empties the array through the registered `clear` (`thiscall(this, free_buffer)`).
fn clear_array(e: &mut Engine, this: Ptr<SimpleArray>, clear: u32, shrink: bool) {
    if clear == 0x0084_54f0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, this.cast(), u8::from(shrink))
        );
    } else {
        e.call(clear, &args![this, shrink]);
    }
}

/// Moves the array's buffer to `capacity` elements through the registered `reallocate`
/// (`thiscall(this, capacity, count)`).
fn reallocate_array(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    reallocate: u32,
    capacity: u32,
    count: u32,
) {
    if reallocate == 0x006d_c590 {
        typed_call!(
            FAMILY,
            0x006d_c590,
            super::arrays::grow_dc590(e, this, capacity, count)
        );
    } else if reallocate == 0x0042_fc00 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fc00,
            crate::extra_data::arrays::reallocate_buffer(e, this.addr(), capacity, count)
        );
    } else {
        e.call(reallocate, &args![this, capacity, count]);
    }
}

/// Constructs `count` elements from `first` on through the registered `construct`
/// (`thiscall(this, first, count)`).
fn construct_range(e: &mut Engine, this: Ptr<SimpleArray>, construct: u32, first: u32, count: u32) {
    if construct == 0x0069_2320 {
        typed_call!(
            FAMILY,
            0x0069_2320,
            super::arrays::construct_2320(e, this.cast(), first, count)
        );
    } else if construct == 0x0069_27d0 {
        typed_call!(
            FAMILY,
            0x0069_27d0,
            super::search::construct_small_elements(e, this.cast(), first, count)
        );
    } else {
        e.call(construct, &args![this, first, count]);
    }
}

/// `BSSimpleArray<T, 1024>::SetSize`: sets the number of elements to `count`. Zero clears
/// (freeing the buffer with `shrink`); more than the capacity allocates (virtual slot `+4`) or
/// reallocates to exactly `count` and constructs the new elements; fewer than now destroys the
/// dropped ones (and, with `shrink`, reallocates when `count` is at most a quarter of the
/// capacity); otherwise constructs the new elements.
fn simple_array_set_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    count: u32,
    shrink: bool,
    callees: &SetSizeCallees,
) {
    let n = callees.element_size;
    if count == 0 {
        clear_array(e, this, callees.clear, shrink);
        return;
    }
    let reserved = e.get(this, SimpleArray::capacity);
    if count > reserved {
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![count]).u32();
            e.set(this, SimpleArray::data, buffer);
        } else {
            let size = e.get(this, SimpleArray::size);
            reallocate_array(e, this, callees.reallocate, count, size);
        }
        e.set(this, SimpleArray::capacity, count);
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(size.wrapping_mul(n));
        construct_range(e, this, callees.construct, first, count.wrapping_sub(size));
        e.set(this, SimpleArray::size, count);
    } else if count < e.get(this, SimpleArray::size) {
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(count.wrapping_mul(n));
        e.call(
            callees.destruct,
            &args![this, first, size.wrapping_sub(count)],
        );
        e.set(this, SimpleArray::size, count);
        if shrink && count <= e.get(this, SimpleArray::capacity) >> 2 {
            reallocate_array(e, this, callees.reallocate, count, count);
            e.set(this, SimpleArray::capacity, count);
        }
    } else {
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add(size.wrapping_mul(n));
        construct_range(e, this, callees.construct, first, count.wrapping_sub(size));
        e.set(this, SimpleArray::size, count);
    }
}

/// Moves the map position at `position` to the item after `item` (the next in its bucket, else
/// the first item of a later bucket, else 0), as the `GetNext` functions of the two maps do.
fn map_advance(e: &mut Engine, this: u32, position: Ptr, item: u32) {
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let key = u32::from(e.mem.u16(item + ITEM_KEY));
    let mut bucket = e.vcall(this, 0x04, &args![key]).u32();
    loop {
        bucket = bucket.wrapping_add(1);
        if bucket >= e.mem.u32(this + MAP_BUCKETS) {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let table = e.mem.u32(this + MAP_TABLE);
        let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if head != 0 {
            e.mem.set_u32(position.addr(), head);
            return;
        }
    }
}

/// Links a new item at the head of bucket `bucket` and counts it.
fn map_link_item(e: &mut Engine, this: u32, bucket: u32, item: u32) {
    let table = e.mem.u32(this + MAP_TABLE);
    let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(item, head);
    let table = e.mem.u32(this + MAP_TABLE);
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(4)), item);
    e.mem.set_u32(
        this + MAP_COUNT,
        e.mem.u32(this + MAP_COUNT).wrapping_add(1),
    );
}

/// The shape of the array copies: `destination` gets the source's size through `set_size_to`,
/// then each element `index` of the source (`buffer`) is passed to `copy_each`.
fn copy_array(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    destination: Ptr<SimpleArray>,
    mut set_size_to: impl FnMut(&mut Engine, Ptr<SimpleArray>, u32),
    mut copy_each: impl FnMut(&mut Engine, u32, u32),
) {
    let count = e.get(this, SimpleArray::size);
    set_size_to(e, destination, count);
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let buffer = e.get(this, SimpleArray::data);
        copy_each(e, index, buffer);
        index += 1;
    }
}

// Typed from 00694620
/// The `NavMesh` method: `004534f0(value)` on the form, then, with a `NavMeshInfo` at +0x104,
/// sets its flag `0x10` to the mesh's flag 0x800 (`00440da0` of the form's flags at +8).
pub fn mesh_set_altered(e: &mut Engine, this: Ptr<NavMesh>, value: u32) {
    let mesh = this.addr();
    e.call(FORM_ALTERED, &args![mesh, value]);
    let info = e.get(this, NavMesh::info);
    if info != 0 {
        let flag = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mesh));
        let info = e.get(this, NavMesh::info);
        e.call(INFO_SET_FLAG_10, &args![Ptr::<()>::new(info), flag]);
    }
}

// Typed from 00694660
/// Clamps the `u16` at `value` to `minimum..=maximum` (the maximum is tested first).
pub fn clamp_u16(e: &mut Engine, value: Ptr, minimum: u16, maximum: u16) {
    let current = e.mem.u16(value.addr());
    if current > maximum {
        e.mem.set_u16(value.addr(), maximum);
    } else if current < minimum {
        e.mem.set_u16(value.addr(), minimum);
    }
}

// Typed from 006946a0
/// `NiTMapBase<unsigned short, NiPointer<ObstacleData>>::SetAt`: `value` is an `NiPointer`
/// passed by value, which the function destroys (`0045cec0` of the stack slot). The bucket of
/// `key` is found through virtual slot `+0x04`, the chain searched with slot `+0x08`; a matching
/// item gets the value assigned (`006e5cc0`); otherwise a new item (slot `+0x14`) gets the key
/// and a copy of the value (slot `+0x0c`, taking the copy by value, `00559a40`), is linked at
/// the head of the bucket and counted.
pub fn obstacle_map_set_at(e: &mut Engine, this: Ptr, key: u16, value: u32) {
    let map = this.addr();
    e.with_stack(4, |e, value_slot| {
        let value_slot = value_slot.addr();
        e.mem.set_u32(value_slot, value);
        let bucket = e.vcall(map, 0x04, &args![u32::from(key)]).u32();
        let table = e.mem.u32(map + MAP_TABLE);
        let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        while item != 0 {
            let item_key = u32::from(e.mem.u16(item + ITEM_KEY));
            if e.vcall(map, 0x08, &args![u32::from(key), item_key]).bool() {
                e.call(
                    POINTER_ASSIGN,
                    &args![item + OBSTACLE_ITEM_VALUE, value_slot],
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, Ptr::new(value_slot))
                );
                return;
            }
            item = e.mem.u32(item);
        }
        let item = e.vcall(map, 0x14, &args![]).u32();
        e.with_stack(4, |e, copy| {
            e.call(POINTER_COPY, &args![copy, value_slot]);
            let copied = e.mem.u32(copy.addr());
            e.vcall(map, 0x0c, &args![item, u32::from(key), copied]);
        });
        map_link_item(e, map, bucket, item);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, Ptr::new(value_slot))
        );
    });
}

// Typed from 006947e0
/// `NiTMapBase<unsigned short, NiPointer<ObstacleData>>::GetNext`: stores the item at
/// `*position`'s key at `key` and assigns its value to the `NiPointer` at `value`
/// (`006e5cc0`), then moves `*position` to the next item.
pub fn obstacle_map_get_next(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u16(item + ITEM_KEY);
    e.mem.set_u16(key.addr(), item_key);
    e.call(POINTER_ASSIGN, &args![value, item + OBSTACLE_ITEM_VALUE]);
    map_advance(e, this.addr(), position, item);
}

// Typed from 00694890
/// `BSSimpleArray<T, 1024>::SetSize` of the vertex array (12-byte elements; cleared by
/// `008454f0`, reallocated by `006dc590`, constructed by `0069b9d0`, destroyed by `0072ba80`);
/// see [`simple_array_set_size`].
pub fn vertex_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: bool) {
    simple_array_set_size(
        e,
        this,
        count,
        shrink,
        &SetSizeCallees {
            element_size: 12,
            clear: 0x0084_54f0,
            reallocate: 0x006d_c590,
            construct: 0x0069_b9d0,
            destruct: 0x0072_ba80,
        },
    );
}

// Typed from 006949d0
/// `BSSimpleArray<T, 1024>::SetSize` of the triangle array (16-byte elements; cleared by
/// `008454f0`, reallocated by `009f6540`, constructed by `00644490`, destroyed by `0072ba80`);
/// see [`simple_array_set_size`].
pub fn triangle_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: bool) {
    simple_array_set_size(
        e,
        this,
        count,
        shrink,
        &SetSizeCallees {
            element_size: 16,
            clear: 0x0084_54f0,
            reallocate: 0x009f_6540,
            construct: 0x0064_4490,
            destruct: 0x0072_ba80,
        },
    );
}

// Typed from 00694b10
/// `BSSimpleArray<T, 1024>::SetSize` of the extra edge info array (12-byte elements; cleared by
/// `008454f0`, reallocated by `006dc590`, constructed by `00692320`, destroyed by `0072ba80`);
/// see [`simple_array_set_size`].
pub fn edge_info_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: bool) {
    simple_array_set_size(
        e,
        this,
        count,
        shrink,
        &SetSizeCallees {
            element_size: 12,
            clear: 0x0084_54f0,
            reallocate: 0x006d_c590,
            construct: 0x0069_2320,
            destruct: 0x0072_ba80,
        },
    );
}

// Typed from 00694c50
/// `NiTMapBase::SetAt` of the point-of-view map (4-byte value at +6 of each item): assigns
/// `value` to the item with `key` (bucket from slot `+0x04`, chain compared with slot `+0x08`),
/// or adds a new item (slots `+0x14` and `+0x0c`) at the head of the bucket and counts it.
pub fn pov_map_set_at(e: &mut Engine, this: Ptr, key: u16, value: u32) {
    let map = this.addr();
    let bucket = e.vcall(map, 0x04, &args![u32::from(key)]).u32();
    let table = e.mem.u32(map + MAP_TABLE);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = u32::from(e.mem.u16(item + ITEM_KEY));
        if e.vcall(map, 0x08, &args![u32::from(key), item_key]).bool() {
            e.mem.set_u32(item + POV_ITEM_VALUE, value);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(map, 0x14, &args![]).u32();
    e.vcall(map, 0x0c, &args![item, u32::from(key), value]);
    map_link_item(e, map, bucket, item);
}

// Typed from 00694d30
/// `NiTMapBase::GetNext` of the point-of-view map: stores the key and the 4-byte value of the
/// item at `*position` at `key` and `value`, then moves `*position` to the next item.
pub fn pov_map_get_next(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u16(item + ITEM_KEY);
    e.mem.set_u16(key.addr(), item_key);
    let item_value = e.mem.u32(item + POV_ITEM_VALUE);
    e.mem.set_u32(value.addr(), item_value);
    map_advance(e, this.addr(), position, item);
}

// Typed from 00694de0
/// `BSSimpleArray<int, 1024>` constructor: the vtable, then the empty initialisation
/// `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn int_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, INT_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_3eb0,
        super::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 00694e10
/// `BSSimpleArray<int, 1024>` destructor: the vtable, then the clear that frees the buffer
/// (`008454f0(this, 1)`).
pub fn int_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, INT_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this.cast(), 1)
    );
}

// Typed from 00694e30
/// Copies the vertex array into `destination` (12-byte elements, word by word, through
/// `006a1440`), after sizing `destination` (`00694890`).
pub fn copy_vertices(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            typed_call!(
                FAMILY,
                0x0069_4890,
                vertex_array_set_size(e, dest, count, true)
            )
        },
        |e, index, buffer| {
            let source = buffer.wrapping_add(index.wrapping_mul(12));
            let target = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, destination, index)
            );
            for offset in [0u32, 4, 8] {
                let value = e.mem.u32(source + offset);
                e.mem.set_u32(target + offset, value);
            }
        },
    );
}

// Typed from 00694ea0
/// Copies the triangle array into `destination` (16-byte elements, word by word, through
/// `00558dd0`), after sizing `destination` (`006949d0`).
pub fn copy_triangles(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            typed_call!(
                FAMILY,
                0x0069_49d0,
                triangle_array_set_size(e, dest, count, true)
            )
        },
        |e, index, buffer| {
            let source = buffer.wrapping_add(index.wrapping_shl(4));
            let target = typed_call!(
                FAMILY,
                0x0055_8dd0,
                super::navmesh::triangle_at(e, destination, index)
            );
            for offset in [0u32, 4, 8, 0xc] {
                let value = e.mem.u32(source + offset);
                e.mem.set_u32(target.addr() + offset, value);
            }
        },
    );
}

// Typed from 00694f20
/// Copies the extra edge info array into `destination` (12-byte elements, each assigned by
/// `00691c60` through `006a1440`), after sizing `destination` (`00694b10`).
pub fn copy_edge_infos(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            typed_call!(
                FAMILY,
                0x0069_4b10,
                edge_info_array_set_size(e, dest, count, true)
            )
        },
        |e, index, buffer| {
            let source = buffer.wrapping_add(index.wrapping_mul(12));
            let target = typed_call!(
                FAMILY,
                0x006a_1440,
                super::navmesh::entry_12(e, destination, index)
            );
            typed_call!(
                FAMILY,
                0x0069_1c60,
                super::search::copy_entry_12(e, Ptr::new(target), Ptr::new(source))
            );
        },
    );
}

// Typed from 00694f80
/// Copies a `BSSimpleArray<unsigned short>` into `destination` (through `005eeda0`), after
/// sizing `destination` (`005eee80`).
pub fn copy_unsigned_shorts(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            e.call(UNSIGNED_SHORT_SET_SIZE, &args![dest, count, true]);
        },
        |e, index, buffer| {
            let target = e.call(ELEMENT_2, &args![destination, index]).u32();
            let value = e.mem.u16(buffer.wrapping_add(index.wrapping_mul(2)));
            e.mem.set_u16(target, value);
        },
    );
}

// Typed from 00694fe0
/// Copies the obstacle array (`NiPointer`s) into `destination`, each assigned through
/// `006e5cc0` (`00877a30` for the element), after sizing `destination` (`00695230`).
pub fn copy_obstacles(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            typed_call!(
                FAMILY,
                0x0069_5230,
                obstacle_array_set_size(e, dest, count, true)
            )
        },
        |e, index, buffer| {
            let source = buffer.wrapping_add(index.wrapping_mul(4));
            let target = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, destination, index)
            );
            e.call(POINTER_ASSIGN, &args![target, source]);
        },
    );
}

// Typed from 00695040
/// Copies an 8-byte element array (the closed doors) into `destination`, each assigned by
/// `0069a690` (`006950d0` for the element), after sizing `destination` (`006950f0`).
pub fn copy_closed_doors(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    copy_array(
        e,
        this,
        destination,
        |e, dest, count| {
            typed_call!(
                FAMILY,
                0x0069_50f0,
                door_portal_array_set_size(e, dest, count, true)
            )
        },
        |e, index, buffer| {
            let source = buffer.wrapping_add(index.wrapping_mul(8));
            let target = typed_call!(
                FAMILY,
                0x0069_50d0,
                super::search::entry_8(e, destination, index)
            );
            typed_call!(
                FAMILY,
                0x0069_a690,
                super::pov::triangle_ref_copy(e, Ptr::new(target), Ptr::new(source))
            );
        },
    );
}

// Typed from 006950a0
/// `BSSimpleArray<int, 1024>::scalar deleting destructor`: [`int_array_dtor`], then frees the
/// object with `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn int_array_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x0069_4e10, int_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006950f0
/// `BSSimpleArray<NavMeshTriangleDoorPortal, 1024>::SetSize` (8-byte elements; cleared by
/// `008454f0`, reallocated by `006a2770`, constructed by `006927d0`, destroyed by `0072ba80`);
/// see [`simple_array_set_size`].
pub fn door_portal_array_set_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    count: u32,
    shrink: bool,
) {
    simple_array_set_size(
        e,
        this,
        count,
        shrink,
        &SetSizeCallees {
            element_size: 8,
            clear: 0x0084_54f0,
            reallocate: 0x006a_2770,
            construct: 0x0069_27d0,
            destruct: 0x0072_ba80,
        },
    );
}

// Typed from 00695230
/// `BSSimpleArray<T, 1024>::SetSize` of the obstacle array (`NiPointer`s, 4 bytes; cleared by
/// `006c6200`, reallocated by `0042fc00`, constructed by `00822780`, destroyed by `00822820`);
/// see [`simple_array_set_size`].
pub fn obstacle_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: bool) {
    simple_array_set_size(
        e,
        this,
        count,
        shrink,
        &SetSizeCallees {
            element_size: 4,
            clear: 0x006c_6200,
            reallocate: 0x0042_fc00,
            construct: 0x0082_2780,
            destruct: 0x0082_2820,
        },
    );
}
