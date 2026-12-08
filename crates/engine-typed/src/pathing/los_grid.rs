//! The LOS grid map (`PathingLOSGridMap`), its grids (`PathingLOSGrid`) and cells
//! (`PathingLOSGridCell`): the folded `NiTMap<unsigned int, PathingLOSGrid *>` table's
//! constructors, destructors and deleting destructors, the `BSSimpleArray` constructors and
//! destructors of the cell list, the element-offset forwarder, the save/load of a cell, a grid
//! and the map, the map's construction, destruction, set-up, reset and grid add/remove passes, the
//! location tests and updates through a grid, and the percent-seen fraction (its one float chain,
//! written once over [`Real`]).

use super::layout::{PathingLocation, PathingLocationImage, SimpleArray, SimpleArrayImage};
use super::{float, los_map, FAMILY};
use crate::image;
use crate::native::{float_precision, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathingLOSGridCell` (Xbox PDB), 0x1C bytes (allocated with that size by
    /// `PathingLOSGrid::LoadGame`).
    pub struct LosGridCell / LosGridCellImage: 0x1C {
        /// `bAllSeen` (Xbox PDB).
        0x00 bAllSeen: u8,
        0x01 pad: [u8; 3],
        /// `SeenTriangleList` (Xbox PDB): a `BSSimpleArray<char,1024>`.
        0x04 seen_list: Inline<SimpleArray> = SimpleArrayImage,
        /// `pNavMeshInfo` (Xbox PDB).
        0x14 pNavMeshInfo: Ptr,
        /// `iNavMeshGridCellIndex` (Xbox PDB).
        0x18 iNavMeshGridCellIndex: u32,
    }

    /// `PathingLOSGrid` (Xbox PDB), 0x14 bytes (allocated with that size by
    /// `PathingLOSGridMap::LoadGame`).
    pub struct LosGrid / LosGridImage: 0x14 {
        /// `LOSGridCells` (Xbox PDB): a `BSSimpleArray<PathingLOSGridCell *,1024>`.
        0x00 cells: Inline<SimpleArray> = SimpleArrayImage,
        /// `pNavMeshInfo` (Xbox PDB).
        0x10 pNavMeshInfo: Ptr,
    }

    /// `PathingLOSGridMap` (Xbox PDB), 0x54 bytes (the size its deleting destructor frees).
    /// `Center` (+0x1C) is a `PathingLocation` (0x28 bytes) and `Lock` (+0x4C) a `BSReadWriteLock`.
    pub struct LosGridMap / LosGridMapImage: 0x54 {
        0x00 vtable: u32,
        0x04 head_4: u32,
        /// `NavMeshToLOSGridMap` (Xbox PDB): `NiTMap<unsigned int,PathingLOSGrid *>`.
        0x08 grid_table: [u32; 4],
        /// `fPercentSeen` (Xbox PDB).
        0x18 fPercentSeen: f32,
        /// `Center` (Xbox PDB), a `PathingLocation`.
        0x1c center: Inline<PathingLocation> = PathingLocationImage,
        /// `fRadius` (Xbox PDB).
        0x44 fRadius: f32,
        /// `fSightRadius` (Xbox PDB).
        0x48 fSightRadius: f32,
        /// `Lock` (Xbox PDB), a `BSReadWriteLock`.
        0x4c lock: [u32; 2],
    }
}

/// The vtable of `NiTMap<unsigned int, PathingLOSGrid *>` (`0106ceb8`).
const GRID_TABLE_VTABLE: u32 = 0x0106_ceb8;
/// The vtable of its base `NiTMapBase` (`0106ced8`).
const GRID_TABLE_BASE_VTABLE: u32 = 0x0106_ced8;
/// The vtable of `BSSimpleArray<char,1024>` and `BSSimpleArray<unsigned int,1024>` (`0106cf0c`).
const ARRAY_VTABLE: u32 = 0x0106_cf0c;
/// The vtable of `BSSimpleArray<PathingLOSGridCell *,1024>` (`0106cef8`).
const CELL_ARRAY_VTABLE: u32 = 0x0106_cef8;

/// Callees.
const OFFSET_TARGET: u32 = 0x006a_62f0;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x0040_3d30;
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE_TABLE: u32 = 0x00aa_10f0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const ARRAY_RELEASE: u32 = 0x0084_54f0;
/// `006b3eb0` (`thiscall`, `RET 8`): the `BSSimpleArray` constructor shape (reserved hint, size).
const ARRAY_INIT: u32 = 0x006b_3eb0;

// Typed from 006e0ed0
/// Forwards `this` and one word to `006a62f0` (the word at `this+4` plus the argument); answers
/// the address it returns.
pub fn element_at(e: &mut Engine, this: Ptr, offset: u32) -> Ptr {
    e.call(OFFSET_TARGET, &args![this, offset]).ptr()
}

// Typed from 006e0f20
/// The `NiTMapBase<unsigned int, PathingLOSGrid *>` constructor (by the vtable it sets): the
/// base vtable `0106ced8` at `+0`, `buckets` at `+4`, 0 at `+0xC`, then the bucket table at `+8`:
/// `buckets * 4` bytes (wrapping) from `00aa1070`, cleared with `00403d30` (the count and the
/// table are reread after the allocation). Answers `this`.
pub fn table_base_ctor(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    e.mem.set_u32(this.addr(), GRID_TABLE_BASE_VTABLE);
    e.mem.set_u32(this.addr() + 4, buckets);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let size = e.mem.u32(this.addr() + 4).wrapping_shl(2);
    let table = e.call(TABLE_ALLOCATE, &args![size]).u32();
    e.mem.set_u32(this.addr() + 8, table);
    let size = e.mem.u32(this.addr() + 4).wrapping_shl(2);
    let table = e.mem.u32(this.addr() + 8);
    e.call(MEMSET, &args![table, 0u32, size]);
    this
}

// Typed from 006e0ea0
/// The `NiTMap<unsigned int, PathingLOSGrid *>` constructor (by the vtable it sets): the base
/// (`006e0f20`) with `buckets`, then its own vtable `0106ceb8`. Answers `this`.
pub fn table_ctor(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let _: Ptr = typed_call!(FAMILY, 0x006e_0f20, table_base_ctor(e, this, buckets));
    e.mem.set_u32(this.addr(), GRID_TABLE_VTABLE);
    this
}

// Typed from 006e0f90
/// The grid table's destructor (by the vtable it sets): its own vtable `0106ceb8`, removes every
/// item (`00438af0`), then the base destructor (`006e0ff0`).
pub fn table_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GRID_TABLE_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006e_0ff0, table_base_dtor(e, this));
}

// Typed from 006e0ff0
/// The grid table base's destructor (by the vtable it sets): the base vtable `0106ced8`, removes
/// every item (`00438af0`), then frees the bucket table at `+8` (`00aa10f0`).
pub fn table_base_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GRID_TABLE_BASE_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr() + 8);
    e.call(FREE_TABLE, &args![table]);
}

// Typed from 006e0ef0
/// The `NiTMap<unsigned int, PathingLOSGrid *>` scalar deleting destructor (engine map): the
/// destructor (`006e0f90`), then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn table_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_0f90, table_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e1070
/// The `BSSimpleArray<char,1024>` constructor (by the vtable it sets): its vtable `0106cf0c`,
/// then `0069b940(this, 0, 0)`. Answers `this`.
pub fn char_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x0069_b940,
        super::navmesh_arrays::byte_array_init(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006e10a0
/// The `BSSimpleArray<unsigned int,1024>` destructor (by the vtable it sets): its vtable
/// `0106cf0c`, then the array's release (`008454f0(this, 1)`).
pub fn word_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006e1020
/// The `BSSimpleArray<PathingLOSGridCell *,1024>` constructor (by the vtable it sets): the cell
/// array's vtable `0106cef8`, then the init (`006b3eb0(this, 0, 0)`). Answers `this`.
pub fn cell_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), CELL_ARRAY_VTABLE);
    e.call(ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006e1050
/// The `BSSimpleArray<PathingLOSGridCell *,1024>` destructor (by the vtable it sets): the cell
/// array's vtable `0106cef8`, then the release (`008454f0(this, 1)`).
pub fn cell_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

/// `PathingLOSGridMap::Center` (Xbox PDB), a `PathingLocation`.
const GRID_MAP_CENTER: u32 = 0x1c;
/// `PathingLOSGridMap::Lock` (Xbox PDB), a `BSReadWriteLock`.
const GRID_MAP_LOCK: u32 = 0x4c;
/// The `PathingLOSGridMap` vtable (by its RTTI).
const GRID_MAP_VTABLE: u32 = 0x0106_ceac;

/// `BGSSaveGameBuffer` raw save (`00865e50`, `thiscall`: data, size, 0).
const SAVE_DATA: u32 = 0x0086_5e50;
/// `BGSSaveGameBuffer::SaveFormID` (engine map), `thiscall`, `RET 8`.
const SAVE_FORM_ID: u32 = 0x0086_5db0;
/// `BGSSaveGameBuffer::SaveVariableSizedValue` (engine map), `thiscall`, `RET 4`.
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f60;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (engine map), `thiscall`: returns a mark the
/// matching `_ov2` save takes.
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (engine map), `thiscall`, `RET 8`: (value,
/// mark).
const SAVE_VARIABLE_SIZED_VALUE_AT: u32 = 0x0086_5ff0;
/// `BGSLoadGameBuffer` raw load (`00864980`, `thiscall`: data, size).
const LOAD_DATA: u32 = 0x0086_4980;
/// `BGSLoadGameBuffer::LoadVariableSizedValue` (engine map), `thiscall`.
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// `BGSLoadGameBuffer::LoadFormID_ov2` (engine map), `thiscall`, `RET 4`: the form id into an out
/// word.
const LOAD_FORM_ID: u32 = 0x0086_48e0;
/// The `NiPointer` constructors (`0042fb00`: null; `0042fa20`, `RET 4`: from a pointer argument)
/// and destructor (`0042fa40`).
const NI_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const NI_POINTER_CONSTRUCT_FROM: u32 = 0x0042_fa20;
const NI_POINTER_DESTRUCT: u32 = 0x0042_fa40;
/// `0069ad00` (`thiscall`, `RET 4`): the navmesh of a navmesh info into an `NiPointer` out
/// argument; answers whether there is one.
const NAV_MESH_INFO_GET_NAV_MESH: u32 = 0x0069_ad00;
/// `006dfba0` (named `NavMeshInfoMap::GetAllNavMeshInfo` by the engine map, unconfirmed),
/// `thiscall`, `RET 4`: called on a grid with an `NiPointer`.
const GRID_SET_NAV_MESH: u32 = 0x006d_fba0;
/// `006df230` / `006df440` (`thiscall`, `RET 4`): per-cell passes of the grid's update over one
/// argument.
const CELL_PASS_A: u32 = 0x006d_f230;
const CELL_PASS_B: u32 = 0x006d_f440;
/// `005c3420` (`thiscall`, `RET 4`): a location's point into an out argument; returns its
/// address.
const LOCATION_POINT: u32 = 0x005c_3420;
/// `00691240` (`thiscall`, `RET 4`): a navmesh's grid cell index for a point.
const NAV_MESH_CELL_INDEX: u32 = 0x0069_1240;
/// `006df5f0` (`thiscall`, `RET 4`): a cell's test for a location.
const CELL_TEST_LOCATION: u32 = 0x006d_f5f0;
/// `006df760` (`thiscall`): a location's triangle (16 bits, `0xFFFF` none).
const LOCATION_TRIANGLE: u32 = 0x006d_f760;
/// `00691350` (`thiscall`, `RET 8`): a navmesh's cell indices for a triangle into an array.
const NAV_MESH_TRIANGLE_CELLS: u32 = 0x0069_1350;
/// `006df780` (`thiscall`, `RET 8`): a cell's update for a location and a flag.
const CELL_UPDATE_LOCATION: u32 = 0x006d_f780;
/// The `BSSimpleArray<unsigned int,1024>` (by its constructor's vtable) constructor (`00438660`)
/// and destructor (`00438690`), both `thiscall`.
const INDEX_ARRAY_CONSTRUCT: u32 = 0x0043_8660;
const INDEX_ARRAY_DESTRUCT: u32 = 0x0043_8690;
/// `TES::GetNavMeshInfoMap` (engine map) on the `TES` singleton (`011dea10`).
const TES_GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `BSSimpleArray<TESObjectWEAP *,1024>::SetSize` (engine map; folded), `thiscall`, `RET 8`:
/// (size, shrink).
const WORD_ARRAY_SET_SIZE: u32 = 0x006f_2290;
/// `MemoryManager` allocation (`00401000`, `cdecl`: size).
const ALLOCATE: u32 = 0x0040_1000;
/// `00600ab0` (`thiscall`, `RET 4`): a cell's set-up with a navmesh info.
const CELL_SET_NAV_MESH_INFO: u32 = 0x0060_0ab0;
/// `NiRefObject` constructor (`004968b0`) and destructor body (`00496910`).
const REF_OBJECT_CONSTRUCT: u32 = 0x0049_68b0;
const REF_OBJECT_DESTRUCT: u32 = 0x0049_6910;
/// `PathingLocation::PathingLocation` (engine map), its destructor (`004ff7e0`) and
/// `PathingLocation::operator=` (engine map, `RET 4`).
const LOCATION_CONSTRUCT: u32 = 0x006d_cbb0;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
/// The `BSReadWriteLock` constructor (`00aa5fc0`), `LockForWrite` (engine map, `00aa6060`), the
/// read lock (`00aa5ff0`) and the two unlocks (`00aa62e0` after a write lock, `00aa62c0` after a
/// read lock).
const LOCK_CONSTRUCT: u32 = 0x00aa_5fc0;
const LOCK_FOR_WRITE: u32 = 0x00aa_6060;
const LOCK_FOR_READ: u32 = 0x00aa_5ff0;
const UNLOCK_WRITE: u32 = 0x00aa_62e0;
const UNLOCK_READ: u32 = 0x00aa_62c0;
/// The `BSScrapArray<NavMeshPtr,1024>` (0x14 bytes, by its constructor's vtable) constructor
/// (`006c6c60`) and destructor (`006c6ce0`).
const NAV_MESH_ARRAY_CONSTRUCT: u32 = 0x006c_6c60;
const NAV_MESH_ARRAY_DESTRUCT: u32 = 0x006c_6ce0;
/// `006d8a20` (`cdecl`: location, radius, out array): the navmeshes within a radius of a
/// location; answers whether it found any.
const NAV_MESHES_IN_RADIUS: u32 = 0x006d_8a20;
/// `004b9ba0` (`thiscall`): an `NiTMap`'s first iteration position.
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
/// `006b7f20` (`thiscall`, `RET 0xC`): the next item (position, key, value out words).
const MAP_NEXT: u32 = 0x006b_7f20;
/// `00853130` (`thiscall`, `RET 8`): an `NiTMap` lookup (key, value out).
const MAP_GET_AT: u32 = 0x0085_3130;
/// `NiTMapBase<...>::SetAt` (engine map; folded), `thiscall`, `RET 8`: (key, value).
const MAP_SET_AT: u32 = 0x0084_4700;
/// `0068efb0` (`thiscall`): a navmesh's navmesh info.
const NAV_MESH_INFO_OF: u32 = 0x0068_efb0;
/// The `BSSimpleArray<NavMeshPtr,1024>` (by its constructor's vtable) constructor (`0042f800`),
/// add (`0042f850`, `RET 4`) and destructor (`0042f830`).
const NAV_MESH_POINTERS_CONSTRUCT: u32 = 0x0042_f800;
const NAV_MESH_POINTERS_ADD: u32 = 0x0042_f850;
const NAV_MESH_POINTERS_DESTRUCT: u32 = 0x0042_f830;
/// `006d8990` (`thiscall`): a LOS map's navmesh count; `006d89b0` (`thiscall`, `RET 4`): its
/// navmesh `i`.
const LOS_MAP_NAV_MESH_COUNT: u32 = 0x006d_8990;
const LOS_MAP_NAV_MESH: u32 = 0x006d_89b0;
/// `0044edb0` (named `BaseProcess::GetCurrentProcedureIndex` by the engine map; folded): a
/// location's navmesh info (the word at +0x14).
const LOCATION_NAV_MESH_INFO: u32 = 0x0044_edb0;
/// `006e12c0` (`thiscall`, `RET 8`): the char array's buffer reallocation (new reserved size,
/// element count to keep).
const CHAR_ARRAY_REALLOCATE: u32 = 0x006e_12c0;
/// `006e1280` (`thiscall`, `RET 8`): constructs `count` elements at an address.
const CHAR_ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x006e_1280;
/// `0072ba80` (`thiscall`, `RET 8`): destroys `count` elements at an address.
const CHAR_ARRAY_DESTROY_ELEMENTS: u32 = 0x0072_ba80;

// Typed from 006df9c0
/// `PathingLOSGridCell::SaveGame` (Xbox PDB): saves `bAllSeen` (1 byte) and
/// `iNavMeshGridCellIndex` (4 bytes); when not all seen, the seen-triangle count and each byte of
/// the list.
pub fn cell_save_game(e: &mut Engine, this: Ptr<LosGridCell>, buffer: Ptr) {
    e.call(SAVE_DATA, &args![buffer, this, 1u32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, this.byte_add(0x18), 4u32, 0u32]);
    if e.get(this, LosGridCell::bAllSeen) == 0 {
        let list = this.byte_add(4);
        // The exe tests the list's address (`this + 4`) for null.
        let count = if list.addr() != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
        } else {
            0
        };
        e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count]);
        for i in 0..count {
            let item = typed_call!(FAMILY, 0x006e_0ed0, element_at(e, list, i)).addr();
            e.call(SAVE_DATA, &args![buffer, item, 1u32, 0u32]);
        }
    }
}

// Typed from 006dfa70
/// `PathingLOSGridCell::LoadGame` (Xbox PDB): the reverse of [`cell_save_game`]; sizes the list
/// with `006e10c0` (shrinking) before reading its bytes.
pub fn cell_load_game(e: &mut Engine, this: Ptr<LosGridCell>, buffer: Ptr) {
    e.call(LOAD_DATA, &args![buffer, this, 1u32]);
    e.call(LOAD_DATA, &args![buffer, this.byte_add(0x18), 4u32]);
    if e.get(this, LosGridCell::bAllSeen) == 0 {
        let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
        let list = this.byte_add(4);
        typed_call!(FAMILY, 0x006e_10c0, char_array_set_size(e, list, count, 1));
        for i in 0..count {
            let item = typed_call!(FAMILY, 0x006e_0ed0, element_at(e, list, i)).addr();
            e.call(LOAD_DATA, &args![buffer, item, 1u32]);
        }
    }
}

// Typed from 006dfb00
/// Stores the navmesh info at `+0x10`, takes its navmesh into a local `NiPointer` (`0069ad00`);
/// without one it clears `+0x10`, with one it hands it to `006dfba0`.
pub fn set_nav_mesh_info(e: &mut Engine, this: Ptr<LosGrid>, nav_mesh_info: Ptr) {
    e.set(this, LosGrid::pNavMeshInfo, nav_mesh_info);
    e.with_stack(4, |e, nav_mesh| {
        e.call(NI_POINTER_CONSTRUCT, &args![nav_mesh]);
        let info = e.get(this, LosGrid::pNavMeshInfo);
        if !e
            .call(NAV_MESH_INFO_GET_NAV_MESH, &args![info, nav_mesh])
            .bool()
        {
            e.set(this, LosGrid::pNavMeshInfo, Ptr::NULL);
            e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        } else {
            e.call(GRID_SET_NAV_MESH, &args![this, nav_mesh]);
            e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        }
    });
}

/// Runs `pass(cell, argument)` on every cell of the grid; answers true.
fn each_cell(e: &mut Engine, this: Ptr<LosGrid>, argument: u32, pass: u32) -> bool {
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
        let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, this, i));
        let cell = e.mem.u32(slot);
        e.call(pass, &args![cell, argument]);
        i = i.wrapping_add(1);
    }
    true
}

// Typed from 006dfd20
/// `006df230(cell, argument)` on every cell (the size is reread each step); answers true.
pub fn cell_pass_a(e: &mut Engine, this: Ptr<LosGrid>, argument: u32) -> bool {
    each_cell(e, this, argument, CELL_PASS_A)
}

// Typed from 006dfd70
/// `006df440(cell, argument)` on every cell; answers true.
pub fn cell_pass_b(e: &mut Engine, this: Ptr<LosGrid>, argument: u32) -> bool {
    each_cell(e, this, argument, CELL_PASS_B)
}

// Typed from 006dfdc0
/// The cell holding a location. With the location's navmesh (`006dd610`), the navmesh's cell
/// index for the location's point (`005c3420`, `00691240`); when it is inside the grid, the
/// cell's answer `006df5f0(cell, location)`, else 0.
pub fn cell_test_location(e: &mut Engine, this: Ptr<LosGrid>, location: Ptr) -> u8 {
    e.with_stack(4, |e, nav_mesh| {
        e.call(NI_POINTER_CONSTRUCT, &args![nav_mesh]);
        if typed_call!(
            FAMILY,
            0x006d_d610,
            super::location::mesh(e, location.cast(), nav_mesh)
        ) {
            let index = e.with_stack(0xc, |e, point| {
                let point = e.call(LOCATION_POINT, &args![location, point]).u32();
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
                e.call(NAV_MESH_CELL_INDEX, &args![mesh, point]).u32()
            });
            if index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this, index)
                );
                let cell = e.mem.u32(slot);
                let result = e.call(CELL_TEST_LOCATION, &args![cell, location]).u8();
                e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
                return result;
            }
        }
        e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        0
    })
}

// Typed from 006dfe90
/// With the location's navmesh, collects the navmesh's cell indices for the location's triangle
/// (`006df760`, `00691350`) into a local array and runs `006df780(cell, location, flag)` on each
/// cell inside the grid; answers whether any of them answered true (false without a navmesh).
pub fn update_location(e: &mut Engine, this: Ptr<LosGrid>, location: Ptr, flag: u8) -> bool {
    e.with_stack(4, |e, nav_mesh| {
        e.call(NI_POINTER_CONSTRUCT, &args![nav_mesh]);
        if !typed_call!(
            FAMILY,
            0x006d_d610,
            super::location::mesh(e, location.cast(), nav_mesh)
        ) {
            e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
            return false;
        }
        let any = e.with_stack(0x10, |e, cells| {
            e.call(INDEX_ARRAY_CONSTRUCT, &args![cells]);
            let triangle = e.call(LOCATION_TRIANGLE, &args![location]).u16();
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
            e.call(
                NAV_MESH_TRIANGLE_CELLS,
                &args![mesh, u32::from(triangle), cells],
            );
            let mut any = false;
            let mut i = 0u32;
            while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, cells)) {
                let slot = typed_call!(FAMILY, 0x006a_7ad0, super::search::element(e, cells, i));
                let index = e.mem.u32(slot);
                if index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
                    let slot = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, this, index)
                    );
                    let cell = e.mem.u32(slot);
                    if e.call(
                        CELL_UPDATE_LOCATION,
                        &args![cell, location, u32::from(flag)],
                    )
                    .u8()
                        != 0
                    {
                        any = true;
                    }
                }
                i = i.wrapping_add(1);
            }
            e.call(INDEX_ARRAY_DESTRUCT, &args![cells]);
            any
        });
        e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        any
    })
}

// Typed from 006dffc0
/// `PathingLOSGrid::SaveGame` (Xbox PDB): the navmesh info's form id (the first word of the
/// info, 0 without one), the cell count and each cell (`006df9c0`).
pub fn grid_save_game(e: &mut Engine, this: Ptr<LosGrid>, buffer: Ptr) {
    let info = e.get(this, LosGrid::pNavMeshInfo);
    let form_id = if !info.is_null() {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info))
    } else {
        0
    };
    e.call(SAVE_FORM_ID, &args![buffer, form_id, 0u32]);
    let count = if !this.is_null() {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this))
    } else {
        0
    };
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count]);
    for i in 0..count {
        let slot = typed_call!(
            FAMILY,
            0x006a_7ad0,
            super::search::element(e, this.cast(), i)
        );
        let cell = Ptr::<LosGridCell>::new(e.mem.u32(slot));
        typed_call!(FAMILY, 0x006d_f9c0, cell_save_game(e, cell, buffer));
    }
}

// Typed from 006e0070
/// `PathingLOSGrid::LoadGame` (Xbox PDB): the navmesh info by its saved form id
/// (`TES::GetNavMeshInfoMap`, `00693d70`) into `+0x10`, then the cell count (`SetSize`,
/// shrinking) and each cell: allocated (0x1C bytes), constructed (`006e0190`, or null when the
/// allocation fails), loaded (`006dfa70`) and given the navmesh info (`00600ab0`).
pub fn grid_load_game(e: &mut Engine, this: Ptr<LosGrid>, buffer: Ptr) {
    let form_id = e.with_stack(4, |e, form_id| {
        e.call(LOAD_FORM_ID, &args![buffer, form_id]);
        e.mem.u32(form_id.addr())
    });
    let tes: u32 = e.global(TES_SINGLETON);
    let map = e.call(TES_GET_NAV_MESH_INFO_MAP, &args![tes]).u32();
    let info = typed_call!(
        FAMILY,
        0x0069_3d70,
        super::navmesh::reference_by_id(e, Ptr::new(map), form_id)
    );
    e.set(this, LosGrid::pNavMeshInfo, Ptr::new(info));
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    e.call(WORD_ARRAY_SET_SIZE, &args![this, count, 1u32]);
    for i in 0..count {
        let slot = typed_call!(
            FAMILY,
            0x006a_7ad0,
            super::search::element(e, this.cast(), i)
        );
        let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
        let cell = if block != 0 {
            typed_call!(
                FAMILY,
                0x006e_0190,
                cell_ctor(e, Ptr::<LosGridCell>::new(block))
            )
        } else {
            Ptr::NULL
        };
        e.mem.set_u32(slot, cell.addr());
        let cell = Ptr::<LosGridCell>::new(e.mem.u32(slot));
        typed_call!(FAMILY, 0x006d_fa70, cell_load_game(e, cell, buffer));
        let info = e.get(this, LosGrid::pNavMeshInfo);
        let cell = e.mem.u32(slot);
        e.call(CELL_SET_NAV_MESH_INFO, &args![cell, info]);
    }
}

// Typed from 006e0190
/// The `PathingLOSGridCell` constructor (by the fields it sets): the seen list (`006e1070`),
/// `bAllSeen` false, no navmesh info, cell index -1.
pub fn cell_ctor(e: &mut Engine, this: Ptr<LosGridCell>) -> Ptr<LosGridCell> {
    typed_call!(FAMILY, 0x006e_1070, char_array_ctor(e, this.byte_add(4)));
    e.set(this, LosGridCell::bAllSeen, 0);
    e.set(this, LosGridCell::pNavMeshInfo, Ptr::NULL);
    e.set(this, LosGridCell::iNavMeshGridCellIndex, 0xffff_ffff);
    this
}

// Typed from 006e01d0
/// `PathingLOSGridMap::PathingLOSGridMap` (Xbox PDB): the `NiRefObject` base, the vtable, the
/// grid table (0x25 buckets, `006e0ea0`), `fPercentSeen` 0, the center location, `fRadius` and
/// `fSightRadius` 0, and the lock.
pub fn grid_map_ctor(e: &mut Engine, this: Ptr<LosGridMap>) -> Ptr<LosGridMap> {
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), GRID_MAP_VTABLE);
    typed_call!(
        FAMILY,
        0x006e_0ea0,
        table_ctor(e, this.byte_add(8), 0x25u32)
    );
    e.set(this, LosGridMap::fPercentSeen, 0.0);
    e.call(LOCATION_CONSTRUCT, &args![this.byte_add(GRID_MAP_CENTER)]);
    e.set(this, LosGridMap::fRadius, 0.0);
    e.set(this, LosGridMap::fSightRadius, 0.0);
    e.call(LOCK_CONSTRUCT, &args![this.byte_add(GRID_MAP_LOCK)]);
    this
}

// Typed from 006e0270
/// `PathingLOSGridMap::_scalar_deleting_destructor_` (Xbox PDB): the destructor (`006e02a0`),
/// then frees 0x54 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn grid_map_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr<LosGridMap>,
    flags: u32,
) -> Ptr<LosGridMap> {
    typed_call!(FAMILY, 0x006e_02a0, grid_map_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x54u32)
        );
    }
    this
}

// Typed from 006e02a0
/// The `PathingLOSGridMap` destructor (by the vtable it sets): empties the grids (`006e03e0`),
/// then destroys the center location, the grid table (`006e0f90`) and the `NiRefObject` base.
pub fn grid_map_dtor(e: &mut Engine, this: Ptr<LosGridMap>) {
    e.mem.set_u32(this.addr(), GRID_MAP_VTABLE);
    typed_call!(FAMILY, 0x006e_03e0, clear_grids(e, this));
    e.call(LOCATION_DESTRUCT, &args![this.byte_add(GRID_MAP_CENTER)]);
    typed_call!(FAMILY, 0x006e_0f90, table_dtor(e, this.byte_add(8)));
    e.call(REF_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 006e0320
/// Under the write lock, copies the location into the center and the radius into `fRadius`,
/// gathers the navmeshes within the radius (`006d8a20`) into a local array and, when it found
/// any, adds their grids (`006e05f0`); otherwise `fRadius` becomes 0. The radius goes through the
/// x87 stack (a signalling NaN is stored and passed quiet).
pub fn set_up(e: &mut Engine, this: Ptr<LosGridMap>, location: Ptr, radius: f32) {
    e.call(LOCK_FOR_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    let center = this.byte_add(GRID_MAP_CENTER);
    e.call(LOCATION_ASSIGN, &args![center, location]);
    let radius = x87_quiet_bits(radius.to_bits());
    e.mem.set_u32(this.addr().wrapping_add(0x44), radius);
    e.with_stack(0x14, |e, nav_meshes| {
        e.call(NAV_MESH_ARRAY_CONSTRUCT, &args![nav_meshes]);
        if e.call(NAV_MESHES_IN_RADIUS, &args![center, radius, nav_meshes])
            .bool()
        {
            typed_call!(FAMILY, 0x006e_05f0, add_grids(e, this, nav_meshes));
        } else {
            e.set(this, LosGridMap::fRadius, 0.0);
        }
        e.call(UNLOCK_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
        e.call(NAV_MESH_ARRAY_DESTRUCT, &args![nav_meshes]);
    });
}

/// Iterates an `NiTMap` the way the exe does: the first position, then `006b7f20` for each item
/// (key, value), until the position is null.
fn for_each_item(e: &mut Engine, map: Ptr, mut f: impl FnMut(&mut Engine, u32, u32)) {
    let position = e.call(MAP_FIRST_POSITION, &args![map]).u32();
    e.with_stack(0xc, |e, words| {
        let (position_slot, key_slot, value_slot) =
            (words.addr(), words.addr() + 4, words.addr() + 8);
        e.mem.set_u32(position_slot, position);
        while e.mem.u32(position_slot) != 0 {
            e.call(MAP_NEXT, &args![map, position_slot, key_slot, value_slot]);
            let (key, value) = (e.mem.u32(key_slot), e.mem.u32(value_slot));
            f(e, key, value);
        }
    });
}

// Typed from 006e03e0
/// Under the write lock, deletes every grid of the table (`006e0480` with 1) and removes all its
/// items.
pub fn clear_grids(e: &mut Engine, this: Ptr<LosGridMap>) {
    e.call(LOCK_FOR_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    let table = this.byte_add(8);
    let position = e.call(MAP_FIRST_POSITION, &args![table]).u32();
    e.with_stack(0xc, |e, words| {
        let (position_slot, key_slot, value_slot) =
            (words.addr(), words.addr() + 4, words.addr() + 8);
        e.mem.set_u32(position_slot, position);
        while e.mem.u32(position_slot) != 0 {
            // Key and value are cleared before each step.
            e.mem.set_u32(key_slot, 0);
            e.mem.set_u32(value_slot, 0);
            e.call(MAP_NEXT, &args![table, position_slot, key_slot, value_slot]);
            let grid = Ptr::<LosGrid>::new(e.mem.u32(value_slot));
            if !grid.is_null() {
                typed_call!(FAMILY, 0x006e_0480, grid_scalar_deleting_dtor(e, grid, 1));
            }
        }
    });
    e.call(REMOVE_ALL, &args![table]);
    e.call(UNLOCK_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
}

// Typed from 006e0480
/// The `PathingLOSGrid` scalar deleting destructor (by its body): the destructor (`006e04b0`),
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn grid_scalar_deleting_dtor(e: &mut Engine, this: Ptr<LosGrid>, flags: u32) -> Ptr<LosGrid> {
    typed_call!(FAMILY, 0x006e_04b0, grid_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e04b0
/// The `PathingLOSGrid` destructor (by its body): deletes every cell (`006e0560` with 1), then
/// destroys the cell array (`006e1050`).
pub fn grid_dtor(e: &mut Engine, this: Ptr<LosGrid>) {
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
        let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, this, i));
        let cell = Ptr::<LosGridCell>::new(e.mem.u32(slot));
        if !cell.is_null() {
            typed_call!(FAMILY, 0x006e_0560, cell_scalar_deleting_dtor(e, cell, 1));
        }
        i = i.wrapping_add(1);
    }
    typed_call!(FAMILY, 0x006e_1050, cell_array_dtor(e, this.cast()));
}

// Typed from 006e0560
/// The `PathingLOSGridCell` scalar deleting destructor (by its body): the destructor
/// (`006e0590`), then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn cell_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr<LosGridCell>,
    flags: u32,
) -> Ptr<LosGridCell> {
    typed_call!(FAMILY, 0x006e_0590, cell_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e0590
/// The `PathingLOSGridCell` destructor (by its body): destroys the seen list (`006e10a0`).
pub fn cell_dtor(e: &mut Engine, this: Ptr<LosGridCell>) {
    typed_call!(FAMILY, 0x006e_10a0, word_array_dtor(e, this.byte_add(4)));
}

// Typed from 006e05b0
/// Resets `fPercentSeen` to 0, empties the grids (`006e03e0`) and sets the map up again around
/// its own center and radius (`006e0320`; the radius goes through the x87 stack).
pub fn reset(e: &mut Engine, this: Ptr<LosGridMap>) {
    e.set(this, LosGridMap::fPercentSeen, 0.0);
    typed_call!(FAMILY, 0x006e_03e0, clear_grids(e, this));
    let radius = x87_quiet(e.get(this, LosGridMap::fRadius));
    typed_call!(
        FAMILY,
        0x006e_0320,
        set_up(e, this, this.byte_add(GRID_MAP_CENTER), radius)
    );
}

// Typed from 006e05f0
/// Under the write lock, for each navmesh of the array: looks its grid up by the navmesh's key
/// (`0084e3a0`); a new navmesh gets a new grid (0x14 bytes, `006e0730`, null when the allocation
/// fails) set in the table, a known one is handed the navmesh again (`006dfba0`). Answers true.
pub fn add_grids(e: &mut Engine, this: Ptr<LosGridMap>, nav_meshes: Ptr) -> bool {
    e.call(LOCK_FOR_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    let table = this.byte_add(8);
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nav_meshes)) {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nav_meshes, i)
        );
        e.with_stack(8, |e, locals| {
            let (nav_mesh, grid_slot) = (locals, locals.byte_add(4));
            e.call(NI_POINTER_CONSTRUCT_FROM, &args![nav_mesh, element]);
            e.mem.set_u32(grid_slot.addr(), 0);
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
            if !e.call(MAP_GET_AT, &args![table, key, grid_slot]).bool() {
                let block = e.call(ALLOCATE, &args![0x14u32]).u32();
                let grid = if block != 0 {
                    typed_call!(
                        FAMILY,
                        0x006e_0730,
                        grid_ctor_from_nav_mesh(e, Ptr::<LosGrid>::new(block), nav_mesh)
                    )
                } else {
                    Ptr::NULL
                };
                e.mem.set_u32(grid_slot.addr(), grid.addr());
                let grid = e.mem.u32(grid_slot.addr());
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
                let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
                e.call(MAP_SET_AT, &args![table, key, grid]);
            } else {
                let grid = e.mem.u32(grid_slot.addr());
                e.call(GRID_SET_NAV_MESH, &args![grid, nav_mesh]);
            }
            e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        });
        i = i.wrapping_add(1);
    }
    e.call(UNLOCK_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    true
}

// Typed from 006e0730
/// A `PathingLOSGrid` constructor from a navmesh (by its body): the cell array (`006e1020`), no
/// navmesh info, then `006dfba0(this, nav_mesh)`. Answers `this`.
pub fn grid_ctor_from_nav_mesh(e: &mut Engine, this: Ptr<LosGrid>, nav_mesh: Ptr) -> Ptr<LosGrid> {
    typed_call!(FAMILY, 0x006e_1020, cell_array_ctor(e, this.cast()));
    e.set(this, LosGrid::pNavMeshInfo, Ptr::NULL);
    e.call(GRID_SET_NAV_MESH, &args![this, nav_mesh]);
    this
}

// Typed from 006e07a0
/// Under the read lock, collects the navmesh of every grid that has one (`006e08f0`) into a local
/// list (`0042f850`), sets the LOS map the argument points to up from it (`006e1500`), then runs
/// `006dfd20` with the argument on every grid that has a navmesh. Answers true.
pub fn fill_los_map(e: &mut Engine, this: Ptr<LosGridMap>, los_map_ptr: Ptr) -> bool {
    e.call(LOCK_FOR_READ, &args![this.byte_add(GRID_MAP_LOCK)]);
    let table = this.byte_add(8);
    e.with_stack(0x10, |e, list| {
        e.call(NAV_MESH_POINTERS_CONSTRUCT, &args![list]);
        for_each_item(e, table, |e, _, grid| {
            e.with_stack(4, |e, nav_mesh| {
                e.call(NI_POINTER_CONSTRUCT, &args![nav_mesh]);
                if typed_call!(
                    FAMILY,
                    0x006e_08f0,
                    grid_nav_mesh(e, Ptr::<LosGrid>::new(grid), nav_mesh)
                ) {
                    e.call(NAV_MESH_POINTERS_ADD, &args![list, nav_mesh]);
                }
                e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
            });
        });
        let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, los_map_ptr));
        typed_call!(
            FAMILY,
            0x006e_1500,
            super::los_map::set_up(e, Ptr::<los_map::LosMap>::new(map), list)
        );
        for_each_item(e, table, |e, _, grid| {
            e.with_stack(4, |e, nav_mesh| {
                e.call(NI_POINTER_CONSTRUCT, &args![nav_mesh]);
                if typed_call!(
                    FAMILY,
                    0x006e_08f0,
                    grid_nav_mesh(e, Ptr::<LosGrid>::new(grid), nav_mesh)
                ) {
                    typed_call!(
                        FAMILY,
                        0x006d_fd20,
                        cell_pass_a(e, Ptr::<LosGrid>::new(grid), los_map_ptr.addr())
                    );
                }
                e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
            });
        });
        e.call(UNLOCK_READ, &args![this.byte_add(GRID_MAP_LOCK)]);
        e.call(NAV_MESH_POINTERS_DESTRUCT, &args![list]);
    });
    true
}

// Typed from 006e08f0
/// False without a navmesh info, else the info's navmesh into the `NiPointer` out argument
/// (`0069ad00`) and its answer.
pub fn grid_nav_mesh(e: &mut Engine, this: Ptr<LosGrid>, nav_mesh: Ptr) -> bool {
    let info = e.get(this, LosGrid::pNavMeshInfo);
    if info.is_null() {
        return false;
    }
    e.call(NAV_MESH_INFO_GET_NAV_MESH, &args![info, nav_mesh])
        .bool()
}

// Typed from 006e0920
/// Under the write lock, for each navmesh of the LOS map the argument points to (`006d8990`,
/// `006d89b0`): looks its grid up by key; a new one gets a grid built from the navmesh's info
/// (0x14 bytes, `006e0a90`, null when the allocation fails) set in the table; then `006dfd70` runs
/// on the grid with the argument. Finally `fPercentSeen` becomes the LOS map's seen fraction
/// (`006e0b00`). Answers true.
pub fn update_from_los_map(e: &mut Engine, this: Ptr<LosGridMap>, los_map_ptr: Ptr) -> bool {
    e.call(LOCK_FOR_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    let table = this.byte_add(8);
    let mut i = 0u32;
    loop {
        let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, los_map_ptr));
        if i >= e.call(LOS_MAP_NAV_MESH_COUNT, &args![map]).u32() {
            break;
        }
        let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, los_map_ptr));
        let element = e.call(LOS_MAP_NAV_MESH, &args![map, i]).u32();
        e.with_stack(8, |e, locals| {
            let (nav_mesh, grid_slot) = (locals, locals.byte_add(4));
            e.call(NI_POINTER_CONSTRUCT_FROM, &args![nav_mesh, element]);
            e.mem.set_u32(grid_slot.addr(), 0);
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
            if !e.call(MAP_GET_AT, &args![table, key, grid_slot]).bool() {
                let block = e.call(ALLOCATE, &args![0x14u32]).u32();
                let grid = if block != 0 {
                    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
                    let info = e.call(NAV_MESH_INFO_OF, &args![mesh]).ptr();
                    typed_call!(
                        FAMILY,
                        0x006e_0a90,
                        grid_ctor_from_info(e, Ptr::<LosGrid>::new(block), info)
                    )
                } else {
                    Ptr::NULL
                };
                e.mem.set_u32(grid_slot.addr(), grid.addr());
                let grid = e.mem.u32(grid_slot.addr());
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, nav_mesh));
                let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
                e.call(MAP_SET_AT, &args![table, key, grid]);
            }
            let grid = Ptr::<LosGrid>::new(e.mem.u32(grid_slot.addr()));
            typed_call!(
                FAMILY,
                0x006d_fd70,
                cell_pass_b(e, grid, los_map_ptr.addr())
            );
            e.call(NI_POINTER_DESTRUCT, &args![nav_mesh]);
        });
        i = i.wrapping_add(1);
    }
    let map = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, los_map_ptr));
    let seen = typed_call!(FAMILY, 0x006e_0b00, percent_seen(e, Ptr::new(map)));
    e.set(this, LosGridMap::fPercentSeen, seen);
    e.call(UNLOCK_WRITE, &args![this.byte_add(GRID_MAP_LOCK)]);
    true
}

// Typed from 006e0a90
/// A `PathingLOSGrid` constructor from a navmesh info (by its body): the cell array
/// (`006e1020`), no navmesh info, then `006dfb00(this, nav_mesh_info)`. Answers `this`.
pub fn grid_ctor_from_info(e: &mut Engine, this: Ptr<LosGrid>, nav_mesh_info: Ptr) -> Ptr<LosGrid> {
    typed_call!(FAMILY, 0x006e_1020, cell_array_ctor(e, this.cast()));
    e.set(this, LosGrid::pNavMeshInfo, Ptr::NULL);
    typed_call!(
        FAMILY,
        0x006d_fb00,
        set_nav_mesh_info(e, this, nav_mesh_info)
    );
    this
}

// Typed from 006e0b00
/// Unnamed (on a `PathingLOSMap`, by the fields it reads): the fraction of triangles seen,
/// `iTotalTrianglesSeen / (iTotalTrianglesSeen + iTotalTrianglesUnseen)` (+0x30, +0x34; the sum
/// wraps as the exe's 32-bit add), computed on the x87 stack from the two unsigned words and
/// stored as a `float`; 1.0 when the sum is 0.
pub fn percent_seen(e: &mut Engine, this: Ptr) -> f32 {
    let seen = e.mem.u32(this.addr().wrapping_add(0x30));
    let total = seen.wrapping_add(e.mem.u32(this.addr().wrapping_add(0x34)));
    if total == 0 {
        return 1.0;
    }
    // FILD qword (zero-extended) twice, FDIVP ST(1),ST(0), FSTP float.
    if float_precision() {
        percent::<f32>(seen, total)
    } else {
        percent::<f64>(seen, total)
    }
}

/// `seen / total` (`FILD qword` twice, `FDIVP`, `FSTP float`) at the running thread's precision
/// `R`.
fn percent<R: Real>(seen: u32, total: u32) -> f32 {
    float(R::narrow(f64::from(seen)) / R::narrow(f64::from(total)))
}

/// The grid of the location's navmesh info's key (its first word) looked up in the map's table
/// (`00853130`); `None` when the location has no navmesh info (`0044edb0`) or no triangle
/// (`0xFFFF`), or the table has none.
fn grid_of_location(e: &mut Engine, this: Ptr<LosGridMap>, location: Ptr) -> Option<Ptr<LosGrid>> {
    let info = e.call(LOCATION_NAV_MESH_INFO, &args![location]).u32();
    if info == 0 || e.call(LOCATION_TRIANGLE, &args![location]).u16() == 0xffff {
        return None;
    }
    e.with_stack(4, |e, grid_slot| {
        let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
        let table = this.byte_add(8);
        if e.call(MAP_GET_AT, &args![table, key, grid_slot]).bool() {
            Some(Ptr::<LosGrid>::new(e.mem.u32(grid_slot.addr())))
        } else {
            None
        }
    })
}

// Typed from 006e0b50
/// The grid of the location's navmesh info's key and that grid's answer (`006dfdc0`); 0 when the
/// location has no navmesh info or no triangle, or the table has no such grid.
pub fn location_test(e: &mut Engine, this: Ptr<LosGridMap>, location: Ptr) -> u8 {
    match grid_of_location(e, this, location) {
        Some(grid) => typed_call!(FAMILY, 0x006d_fdc0, cell_test_location(e, grid, location)),
        None => 0,
    }
}

// Typed from 006e0bc0
/// The location's grid lookup, then the grid's `006dfe90(grid, location, flag)`.
pub fn location_update(e: &mut Engine, this: Ptr<LosGridMap>, location: Ptr, flag: u8) -> bool {
    match grid_of_location(e, this, location) {
        Some(grid) => typed_call!(
            FAMILY,
            0x006d_fe90,
            update_location(e, grid, location, flag)
        ),
        None => false,
    }
}

// Typed from 006e0c40
/// `PathingLOSGridMap::SaveGame` (Xbox PDB): a variable-sized count started before the grids
/// (`StartVariableSizedValue`), each grid that is not null as its key (`SaveFormID`) and contents
/// (`006dffc0`), then the count written at the mark; then `fPercentSeen`, `fRadius`,
/// `fSightRadius` (4 bytes each) and the center location (its vtable slot 0).
pub fn grid_map_save_game(e: &mut Engine, this: Ptr<LosGridMap>, buffer: Ptr) {
    let mut count = 0u32;
    let mark = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let table = this.byte_add(8);
    let position = e.call(MAP_FIRST_POSITION, &args![table]).u32();
    e.with_stack(0xc, |e, words| {
        let (position_slot, key_slot, value_slot) =
            (words.addr(), words.addr() + 4, words.addr() + 8);
        e.mem.set_u32(position_slot, position);
        while e.mem.u32(position_slot) != 0 {
            e.mem.set_u32(value_slot, 0);
            e.call(MAP_NEXT, &args![table, position_slot, key_slot, value_slot]);
            let grid = Ptr::<LosGrid>::new(e.mem.u32(value_slot));
            if !grid.is_null() {
                let key = e.mem.u32(key_slot);
                e.call(SAVE_FORM_ID, &args![buffer, key, 0u32]);
                typed_call!(FAMILY, 0x006d_ffc0, grid_save_game(e, grid, buffer));
                count = count.wrapping_add(1);
            }
        }
    });
    e.call(SAVE_VARIABLE_SIZED_VALUE_AT, &args![buffer, count, mark]);
    e.call(SAVE_DATA, &args![buffer, this.byte_add(0x18), 4u32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, this.byte_add(0x44), 4u32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, this.byte_add(0x48), 4u32, 0u32]);
    e.vcall(this.addr().wrapping_add(GRID_MAP_CENTER), 0, &args![buffer]);
}

// Typed from 006e0d20
/// `PathingLOSGridMap::LoadGame` (Xbox PDB): the grid count, then for each grid: allocated (0x14
/// bytes, `006e0e80`, null when the allocation fails), its key (`LoadFormID_ov2`), its contents
/// (`006e0070`); a grid with key 0 is deleted (`006e0480` with 1, when not null), the others are
/// set in the table. Then `fPercentSeen`, `fRadius`, `fSightRadius` and the center location (its
/// vtable slot 4).
pub fn grid_map_load_game(e: &mut Engine, this: Ptr<LosGridMap>, buffer: Ptr) {
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    for _ in 0..count {
        let block = e.call(ALLOCATE, &args![0x14u32]).u32();
        let grid = if block != 0 {
            typed_call!(
                FAMILY,
                0x006e_0e80,
                grid_ctor(e, Ptr::<LosGrid>::new(block))
            )
        } else {
            Ptr::NULL
        };
        let key = e.with_stack(4, |e, key| {
            e.call(LOAD_FORM_ID, &args![buffer, key]);
            e.mem.u32(key.addr())
        });
        typed_call!(FAMILY, 0x006e_0070, grid_load_game(e, grid, buffer));
        let skip = key == 0;
        if !skip {
            e.call(MAP_SET_AT, &args![this.byte_add(8), key, grid]);
        } else if !grid.is_null() {
            typed_call!(FAMILY, 0x006e_0480, grid_scalar_deleting_dtor(e, grid, 1));
        }
    }
    e.call(LOAD_DATA, &args![buffer, this.byte_add(0x18), 4u32]);
    e.call(LOAD_DATA, &args![buffer, this.byte_add(0x44), 4u32]);
    e.call(LOAD_DATA, &args![buffer, this.byte_add(0x48), 4u32]);
    e.vcall(this.addr().wrapping_add(GRID_MAP_CENTER), 4, &args![buffer]);
}

// Typed from 006e0e80
/// The `PathingLOSGrid` default constructor (by its body): the cell array (`006e1020`) and no
/// navmesh info. Answers `this`.
pub fn grid_ctor(e: &mut Engine, this: Ptr<LosGrid>) -> Ptr<LosGrid> {
    typed_call!(FAMILY, 0x006e_1020, cell_array_ctor(e, this.cast()));
    e.set(this, LosGrid::pNavMeshInfo, Ptr::NULL);
    this
}

// Typed from 006e10c0
/// `BSSimpleArray<char,1024>::SetSize` (by its body; 1-byte elements): size 0 releases the
/// buffer (`008454f0` with `shrink`). Growing past the reserved size allocates (vtable slot +4)
/// when nothing is reserved, else reallocates (`006e12c0` keeping the old size), then constructs
/// the new elements (`006e1280`). Shrinking destroys the elements past `size` (`0072ba80`) and,
/// with `shrink` and `size` at most a quarter of the reserved size, reallocates to `size`.
/// Growing within the reservation constructs the new elements.
pub fn char_array_set_size(e: &mut Engine, this: Ptr, size: u32, shrink: u8) {
    let array = this.cast::<SimpleArray>();
    if size == 0 {
        e.call(ARRAY_RELEASE, &args![this, u32::from(shrink)]);
        return;
    }
    if size > e.get(array, SimpleArray::capacity) {
        if e.get(array, SimpleArray::capacity) == 0 {
            let buffer = e.vcall(this.addr(), 4, &args![size]).u32();
            e.set(array, SimpleArray::data, buffer);
            e.set(array, SimpleArray::capacity, size);
        } else {
            let used = e.get(array, SimpleArray::size);
            e.call(CHAR_ARRAY_REALLOCATE, &args![this, size, used]);
            e.set(array, SimpleArray::capacity, size);
        }
        let used = e.get(array, SimpleArray::size);
        let at = e.get(array, SimpleArray::data).wrapping_add(used);
        e.call(
            CHAR_ARRAY_CONSTRUCT_ELEMENTS,
            &args![this, at, size.wrapping_sub(used)],
        );
        e.set(array, SimpleArray::size, size);
    } else if size < e.get(array, SimpleArray::size) {
        let used = e.get(array, SimpleArray::size);
        let at = e.get(array, SimpleArray::data).wrapping_add(size);
        e.call(
            CHAR_ARRAY_DESTROY_ELEMENTS,
            &args![this, at, used.wrapping_sub(size)],
        );
        e.set(array, SimpleArray::size, size);
        if shrink != 0 && size <= e.get(array, SimpleArray::capacity) >> 2 {
            e.call(CHAR_ARRAY_REALLOCATE, &args![this, size, size]);
            e.set(array, SimpleArray::capacity, size);
        }
    } else {
        let used = e.get(array, SimpleArray::size);
        let at = e.get(array, SimpleArray::data).wrapping_add(used);
        e.call(
            CHAR_ARRAY_CONSTRUCT_ELEMENTS,
            &args![this, at, size.wrapping_sub(used)],
        );
        e.set(array, SimpleArray::size, size);
    }
}

// Typed from 006e11f0
/// `NiTMapBase<DFALL<NiTMapItem<unsigned int,PathingLOSGrid *>>,...>::_scalar_deleting_destructor_`
/// (engine map): the base destructor (`006e0ff0`), then `operator delete` when bit 0 of `flags`
/// is set. Answers `this`.
pub fn table_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_0ff0, table_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e1220
/// `BSSimpleArray<PathingLOSGridCell *,1024>::_scalar_deleting_destructor_` (engine map): the
/// destructor (`006e1050`), then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn cell_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_1050, cell_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e1250
/// `BSSimpleArray<char,1024>::_scalar_deleting_destructor_` (engine map): the destructor
/// (`006e10a0`), then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn char_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_10a0, word_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
