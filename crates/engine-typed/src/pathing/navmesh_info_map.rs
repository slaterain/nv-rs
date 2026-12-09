//! The `NavMeshInfoMap` (`navmeshinfomap`): the form's constructor with its info map at +0x1C
//! and worldspace map at +0x2C, filing and unfiling a `NavMeshInfo` in both maps, `InitItem`,
//! `CheckMap` with its portal and door walks, the save's three form chunks, the list of every
//! info, and the small cast, key and cell helpers.
//!
//! The three chained hash maps (the info map, the worldspace map and the cell map, each a
//! `NiTMap` instantiation): their base constructors, constructors, destructor bodies and scalar
//! deleting destructors, the map iterator's step, and the `GetAllNavMeshInfo` array's item
//! constructor and rebuild. The step and the constructors are native here too, so they are called
//! by name (`typed_call!`); the `NiTMap`/`BSSimpleArray` callees outside this file stay by address.

use super::FAMILY;
use crate::ai;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `TESForm::TESForm` (`00483370`, engine map).
const TES_FORM_CTOR: u32 = 0x0048_3370;
/// `004f15a0` (unnamed in the engine map; `thiscall`, one word): stores the byte at +4.
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The vtable of `NavMeshInfoMap` (RTTI `.?AVNavMeshInfoMap@@`).
const NAV_MESH_INFO_MAP_VTABLE: u32 = 0x0106_bb8c;
/// The vtable of `NiTPointerMap<unsigned int, NavMeshInfo*>` (RTTI).
const INFO_MAP_VTABLE: u32 = 0x0106_c134;
/// `NiTMapBase<..>` constructor under the info map (`006b7eb0`; `thiscall`, `RET 4`).
/// Constructor of the `NiTMap` of worldspace ids to cell maps (`006b7dc0`; `RET 4`).
/// `00438af0` (unnamed in the engine map): empties a map (`RemoveAll`).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `MemoryManager` allocation (`00401000`, cdecl, the size).
const ALLOCATE: u32 = 0x0040_1000;
/// `MemoryManager` deallocation (`00401030`, cdecl, the block).
const DEALLOCATE: u32 = 0x0040_1030;
/// `004b9ba0` (unnamed in the engine map): a map's first position.
const MAP_FIRST: u32 = 0x004b_9ba0;
/// `006b6390` (`NavMeshInfo` scalar deleting destructor; `thiscall`, `RET 4`).
const NAV_MESH_INFO_DELETE: u32 = 0x006b_6390;
/// `006a7ad0` (`thiscall`, `RET 4`): the address of an array's element.
const ARRAY_AT: u32 = 0x006a_7ad0;
/// `006286d0` (named `LowProcess::GetNumberOfItemsActivated` in the engine map, a folded body):
/// the word the cell check counts non-zero.
const INFO_VALUE: u32 = 0x0062_86d0;
/// `00484730` (`thiscall`, `RET 4`): the `TESForm` step `006b68b0` runs first with its byte.
const FORM_STEP: u32 = 0x0048_4730;
/// `004534f0` (`thiscall`, `RET 4`): run on each info with 0.
const INFO_STEP: u32 = 0x0045_34f0;
/// `00690830` (unnamed in the engine map): the object the cast checks.
const INFO_PARENT: u32 = 0x0069_0830;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The cast's source type descriptor (`.?AVTESForm@@`).
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
/// The cast's target type descriptor (`.?AVTESObjectCELL@@`).
const CAST_TARGET_TYPE: u32 = 0x0118_3fb4;
/// `00464f30` (cdecl, one word): the key of a cell or form.
const KEY_OF: u32 = 0x0046_4f30;
/// `00853130` (`thiscall`, `RET 8`: key, the address of the value): a map lookup.
const MAP_GET_AT: u32 = 0x0085_3130;
/// `NiTMapBase<..>::SetAt` (`00844700`; `thiscall`, `RET 8`: key, value).
const MAP_SET_AT: u32 = 0x0084_4700;
/// `004839c0` (cdecl, one word): the form of an id.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `005861b0`: a byte of the worldspace that picks the larger cell map.
const WORLD_FLAG: u32 = 0x0058_61b0;
/// `0069aee0`: the `BSSimpleArray` constructor.
const ARRAY_CTOR: u32 = 0x0069_aee0;
/// `0069af10`: the `BSSimpleArray` destructor.
const ARRAY_DTOR: u32 = 0x0069_af10;
/// `00719b20` (`thiscall`, `RET 0xC`: the item, a start index, a comparison function).
const ARRAY_FIND: u32 = 0x0071_9b20;
/// The comparison function `0x009a3830` the search is given.
const COMPARE: u32 = 0x009a_3830;
/// `007cb2e0` (`thiscall`, `RET 4`): appends the item whose address it gets.
const ARRAY_ADD: u32 = 0x007c_b2e0;
/// `006bf8f0` (`BSSimpleArray<..>::Remove`; `thiscall`, `RET 8`: the index, a byte).
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
/// `0076b610` (`ECX` only): whether an array's size (+8) is zero.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// `0069b080` (`ECX` only): whether the word at +0xC of a map is zero.
const MAP_IS_EMPTY: u32 = 0x0069_b080;
/// `006f2290` (`BSSimpleArray<..>::SetSize`; `thiscall`, `RET 8`).
const ARRAY_SET_SIZE: u32 = 0x006f_2290;
/// `0084b5c0` (`BSSimpleArray<..>::SetReservedSize`; `thiscall`, `RET 4`).
const ARRAY_SET_RESERVED: u32 = 0x0084_b5c0;
/// `0042fb00` (`ECX` only): constructs an empty `NiPointer`.
const NI_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
/// `0042fa40` (`ECX` only): destroys an `NiPointer`.
const NI_POINTER_DESTRUCT: u32 = 0x0042_fa40;
/// `00690860` (`thiscall`, `RET 4`: the address of an `NiPointer`): stores the info's `pNavMesh`
/// (+0x54) into the pointer and returns whether it is set.
const INFO_NAV_MESH: u32 = 0x0069_0860;
/// `TESForm::GetFile` (`00484e60`; `thiscall`, `RET 4`: the index).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESFile::GetMaster` (`00471c20`; `ECX` only): bit 0 of the word at +0x3E8.
const FILE_GET_MASTER: u32 = 0x0047_1c20;
/// `00460340` (`ECX` only): whether bit 1 of the word at +8 of a form is set.
const FORM_FLAG_2: u32 = 0x0046_0340;
/// `00401170` (`ECX` only): the byte at +4 of a form (its form type), zero-extended.
const FORM_TYPE: u32 = 0x0040_1170;
/// `00484020` (`thiscall`, `RET 4`, `tesform`): the comparison `006b6910` falls back on.
const FORM_COMPARE: u32 = 0x0048_4020;
/// `0047c850` (`ECX` only): returns 0 in AL.
const ALWAYS_ZERO: u32 = 0x0047_c850;
/// `0069dfb0` (`ECX` only): whether the word at +0x54 of a `NavMeshInfo` is set.
const INFO_HAS_NAV_MESH: u32 = 0x0069_dfb0;
/// `00690800` (`navmesh`; `ECX` only): the info's parent cast to `TESWorldSpace`.
const INFO_WORLD_SPACE: u32 = 0x0069_0800;
/// `TESWorldSpace::GetCellFromKey` (`00587630`; `thiscall`, `RET 4`).
const WORLD_SPACE_GET_CELL_FROM_KEY: u32 = 0x0058_7630;
/// `00587410` (cdecl, x and y): the cell key.
const CELL_KEY: u32 = 0x0058_7410;
/// `00587520` (cdecl: a cell key, the addresses of two halfwords): splits the key.
const SPLIT_CELL_KEY: u32 = 0x0058_7520;
/// `006986d0` (`navmesh_util`; `ECX` only): the step `006b6580` runs on each navmesh.
const NAV_MESH_STEP: u32 = 0x0069_86d0;
/// The global holding the object whose list `006b6580` counts form type 0x43 in.
const FORM_LIST: u32 = 0x011c_54c4;
/// `006b5490` (`NavMeshInfo::InitDoorPointers`).
const INIT_DOOR_POINTERS: u32 = 0x006b_5490;
/// `006953b0` (`NavMesh::FixPortalsFromNavMeshDeletion`; cdecl, one word).
const FIX_PORTALS: u32 = 0x0069_53b0;
/// `00693d70` (`thiscall`, `RET 4`): the info of an id, or null.
const INFO_OF_ID: u32 = 0x0069_3d70;
/// `00694de0` / `00694e10` (`ECX` only): construct and destroy a triangle array.
const TRIANGLE_ARRAY_CONSTRUCT: u32 = 0x0069_4de0;
const TRIANGLE_ARRAY_DESTRUCT: u32 = 0x0069_4e10;
/// `NavMesh::FindPortalTriangles` (`00697590`; `thiscall`, `RET 8`).
const FIND_PORTAL_TRIANGLES: u32 = 0x0069_7590;
/// `00695370` (`ECX` only): a navmesh's triangle count.
const TRIANGLE_COUNT: u32 = 0x0069_5370;
/// `00693d30` (`thiscall`, `RET 4`: a halfword index): a navmesh triangle's address.
const TRIANGLE_AT: u32 = 0x0069_3d30;
/// `0069e090` (`ECX` only): whether an edge link has a non-null word and a halfword other than -1.
const EDGE_LINK_SET: u32 = 0x0069_e090;
/// `006b5a90` (`ECX` only): a navmesh's door count.
const DOOR_COUNT: u32 = 0x006b_5a90;
/// `0068f6b0` (`thiscall`, `RET 4`: a halfword index): the address of a navmesh's door entry.
const DOOR_AT: u32 = 0x0068_f6b0;
/// `006b5560` (`thiscall`, `RET 4`: the navmesh): rebuilds a `NavMeshInfo` from its navmesh.
const INFO_REBUILD: u32 = 0x006b_5560;
/// `00485910` (`tesform`; cdecl: the chunk id, a word): adds a four-byte chunk.
const FORM_ADD_WORD_DATA: u32 = 0x0048_5910;
/// `TESForm::__AddChunkData` (`00485990`; cdecl: the chunk id, the data, its size).
const FORM_ADD_CHUNK_DATA: u32 = 0x0048_5990;
/// `TESForm::StartForm` (`004855a0`).
const FORM_START_FORM: u32 = 0x0048_55a0;
/// `TESForm::CloseForm` (`00485680`).
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
/// The chunk ids `006b6740` writes: the bytes `NVER`, `NVMI`, `NVCI`.
const CHUNK_NVER: u32 = 0x5245_564e;
const CHUNK_NVMI: u32 = 0x494d_564e;
const CHUNK_NVCI: u32 = 0x4943_564e;
/// `006b4880` (`ECX` only): the size of a `NavMeshInfo`'s `NVMI` data.
const INFO_DATA_SIZE: u32 = 0x006b_4880;
/// `006b48f0` (`thiscall`, `RET 4`: the buffer): writes a `NavMeshInfo`'s `NVMI` data.
const INFO_WRITE_DATA: u32 = 0x006b_48f0;
/// `006b4e10` (`ECX` only): the size of a `NavMeshInfo`'s connection data.
const INFO_CONNECTIONS_SIZE: u32 = 0x006b_4e10;
/// `006b4e80` (`thiscall`, `RET 4`: the buffer): writes a `NavMeshInfo`'s connection data.
const INFO_WRITE_CONNECTIONS: u32 = 0x006b_4e80;
/// `00401500` (no arguments): the byte at `011c54ba` that asks for byte-swapped words.
const SWAP_BYTES: u32 = 0x0040_1500;
/// `00401080` (cdecl: the address of a word, a byte): reverses the word's bytes.
const BYTE_SWAP: u32 = 0x0040_1080;
/// `00408840` (cdecl, a float): a float result (ST0).
const FLOAT_OF: u32 = 0x0040_8840;
/// The location limit (a double) the info's float at +0x18 is checked against.
const LOCATION_LIMIT: u32 = 0x0106_ab98;
/// `005b5e40` (cdecl, a format and its words): prints a warning.
const PRINT_WARNING: u32 = 0x005b_5e40;
/// `"MASTERFILE: Could not find Parent Space with ID %08x for NavmeshInfo %08x"`.
const NO_PARENT_SPACE_FORMAT: u32 = 0x0106_bd60;
/// `"MASTERFILE: NavmeshInfo %08x has bad approx location, ignoring"`.
const BAD_LOCATION_FORMAT: u32 = 0x0106_bd1c;
/// The `CheckMap` warnings (`"PATHFINDING: NavMeshInfo %08x ..."`).
const NO_PARENT_SPACE_WARNING: u32 = 0x0106_c0d8;
const NO_NAV_MESH_WARNING: u32 = 0x0106_c078;
const DELETED_NAV_MESH_WARNING: u32 = 0x0106_c008;
const PORTAL_WITHOUT_NAV_MESH_WARNING: u32 = 0x0106_bfa8;
const NO_TRIANGLE_PORTAL_WARNING: u32 = 0x0106_bf18;
const MISSING_PORTAL_WARNING: u32 = 0x0106_be98;
const MISSING_DOOR_PORTAL_WARNING: u32 = 0x0106_be20;
const EXTRA_DOOR_PORTAL_WARNING: u32 = 0x0106_bdb0;
/// An empty string (`""`, the byte at `01011584` is 0).
const EMPTY_STRING: u32 = 0x0101_1584;
/// The chained hash map's iterator step (`006b7f20`; `RET 0xc`).
/// The virtual slot (byte offset) of a cell that gives the `%s` of the `CheckMap` warnings.
const SLOT_CELL_NAME: u32 = 0x130;
/// The virtual slot (byte offset) `006b6b20` and friends call on the map with 1 at the end.
const SLOT_MAP_FINISH: u32 = 0xc8;

/// `00853130(map, key, out)` with `out` a stack slot: the found flag and the value.
/// The vtable of the `NiTMap` of worldspace ids to cell-key maps (RTTI `0106c154`).
const WORLD_MAP_VTABLE: u32 = 0x0106_c154;
/// The vtable of the `NiTMap` of cell keys to `BSSimpleArray<NavMeshInfo*>*` (RTTI `0106c174`).
const CELL_MAP_VTABLE: u32 = 0x0106_c174;
/// The vtable of the `NiTMapBase` under the info map (RTTI `0106c194`).
const INFO_MAP_BASE_VTABLE: u32 = 0x0106_c194;
/// The vtable of the `NiTMapBase` under the worldspace map (RTTI `0106c1b4`).
const WORLD_MAP_BASE_VTABLE: u32 = 0x0106_c1b4;
/// The vtable of the `NiTMapBase` under the cell map (RTTI `0106c1d4`).
const CELL_MAP_BASE_VTABLE: u32 = 0x0106_c1d4;

/// Callees.
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x0040_3d30;
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE_TABLE: u32 = 0x00aa_10f0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const ITEM_ARRAY_CONSTRUCT: u32 = 0x006e_1070;
const ITEM_INIT: u32 = 0x006d_f200;
const NAV_MESH_COUNT: u32 = 0x0069_11c0;
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const ARRAY_RESERVE: u32 = 0x0084_b5c0;
const NAV_MESH_VALUE: u32 = 0x0068_efb0;

/// The virtual slot (byte offset) of the map that answers the bucket index of a key.
const SLOT_BUCKET_OF_KEY: u32 = 0x04;

fn map_get(e: &mut Engine, map: u32, key: u32, slot: u32) -> bool {
    e.call(MAP_GET_AT, &args![map, key, slot]).u8() != 0
}

// Typed from 006b7d90
/// `NiTPointerMap<unsigned int, NavMeshInfo*>` constructor (RTTI of the vtable; unnamed in the
/// engine map; `RET 4`): the base constructor `006b7eb0` with `hash_size`, then the class's
/// vtable. Returns `this`.
pub fn info_map_ctor(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_7eb0, info_map_base_new(e, this, hash_size));
    e.mem.set_u32(this.addr(), INFO_MAP_VTABLE);
    this
}

// Typed from 006b5c30
/// `NavMeshInfoMap::NavMeshInfoMap` (Xbox PDB): the `TESForm` constructor, the class's vtable,
/// clears the byte at +0x18, constructs the info map at +0x1C (`006b7d90`, 0x2719 buckets) and
/// the worldspace map at +0x2C (`006b7dc0`, 0x67 buckets), clears the byte at +0x3C and sets the
/// form type to 0x38 (`004f15a0`). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(TES_FORM_CTOR, &args![this]);
    e.mem.set_u32(base, NAV_MESH_INFO_MAP_VTABLE);
    e.mem.set_u8(base + 0x18, 0);
    typed_call!(
        FAMILY,
        0x006b_7d90,
        info_map_ctor(e, Ptr::new(base + 0x1c), 0x2719)
    );
    typed_call!(
        FAMILY,
        0x006b_7dc0,
        world_map_new(e, Ptr::new(base + 0x2c), 0x67)
    );
    e.mem.set_u8(base + 0x3c, 0);
    e.call(SET_FORM_TYPE, &args![this, 0x38u32]);
    this
}

// Typed from 006b77b0
/// Unnamed in the engine map: `__RTDynamicCast` of what `00690830` returns for `this` from
/// `TESForm` to `TESObjectCELL` (the type descriptors `01183028` and `01183fb4`). Returns the
/// cast result.
pub fn cast_cell(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.call(INFO_PARENT, &args![this]).u32();
    e.call(
        RT_DYNAMIC_CAST,
        &args![object, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
    )
    .u32()
}

// Typed from 006b7b30
/// Unnamed in the engine map (cdecl, one word): the key (`00464f30`) of the cast object
/// `006b77b0` finds for `info`, or, when that is null, of the word at `info` + 0xC.
pub fn cell_key_of(e: &mut Engine, info: Ptr) -> u32 {
    let object = typed_call!(FAMILY, 0x006b_77b0, cast_cell(e, info));
    if object != 0 {
        e.call(KEY_OF, &args![object]).u32()
    } else {
        let word = e.mem.u32(info.addr() + 0xc);
        e.call(KEY_OF, &args![word]).u32()
    }
}

// Typed from 006b78b0
/// Unnamed in the engine map (`thiscall`, `RET 4`): the info array of an interior `cell`: the
/// worldspace map's entry 0, then that map looked up with `00464f30(cell)`. Null when either
/// lookup fails.
pub fn interior_array(e: &mut Engine, this: Ptr, cell: Ptr) -> u32 {
    e.with_stack(8, |e, locals| {
        let inner_slot = locals.addr();
        let array_slot = locals.addr() + 4;
        if !map_get(e, this.addr() + 0x2c, 0, inner_slot) {
            return 0;
        }
        let cell_key = e.call(KEY_OF, &args![cell]).u32();
        let inner = e.mem.u32(inner_slot);
        if !map_get(e, inner, cell_key, array_slot) {
            return 0;
        }
        e.mem.u32(array_slot)
    })
}

// Typed from 006b7980
/// `NavMeshInfoMap::AddInfoToCellKeyMap` (Xbox PDB; `RET 4`): files `info` under its worldspace
/// id (0 when `006b77b0` finds the cast object, else the word at `info` + 4) and its cell key
/// (`006b7b30`). A missing worldspace entry gets a new cell map (0x10 bytes, `006b7df0`) of 0x67
/// buckets, or 0x3F1 for id 0 or a worldspace form whose byte `005861b0` is clear (null when the
/// allocation fails), stored with `SetAt`. A missing cell entry gets a new array (0x10 bytes,
/// `0069aee0`). The info is appended (`007cb2e0`) unless the array already holds it (`00719b20`
/// with the comparison `009a3830` from index 0 is not -1). Both calls get the address of the
/// argument's own stack slot.
pub fn add_to_cell_key_map(e: &mut Engine, this: Ptr, info: u32) {
    // The argument's slot, the cell map (EBP-0x1C) and the array (EBP-0x10).
    e.with_stack(0xc, |e, locals| {
        let info_slot = locals.addr();
        let inner_slot = locals.addr() + 4;
        let array_slot = locals.addr() + 8;
        e.mem.set_u32(info_slot, info);
        let key = typed_call!(FAMILY, 0x006b_7b30, cell_key_of(e, Ptr::new(info)));
        let world = if typed_call!(FAMILY, 0x006b_77b0, cast_cell(e, Ptr::new(info))) != 0 {
            0
        } else {
            e.mem.u32(info.wrapping_add(4))
        };
        if !map_get(e, this.addr() + 0x2c, world, inner_slot) {
            let mut size = 0x67;
            if world == 0 {
                size = 0x3f1;
            } else {
                let form = e.call(LOOKUP_FORM, &args![world]).u32();
                if form != 0 && e.call(WORLD_FLAG, &args![form]).u8() == 0 {
                    size = 0x3f1;
                }
            }
            let block = e.call(ALLOCATE, &args![0x10u32]).u32();
            let inner = if block != 0 {
                typed_call!(FAMILY, 0x006b_7df0, cell_map_new(e, Ptr::new(block), size)).addr()
            } else {
                0
            };
            e.mem.set_u32(inner_slot, inner);
            e.call(MAP_SET_AT, &args![this.addr() + 0x2c, world, inner]);
        }
        let inner = e.mem.u32(inner_slot);
        if !map_get(e, inner, key, array_slot) {
            let block = e.call(ALLOCATE, &args![0x10u32]).u32();
            let array = if block != 0 {
                e.call(ARRAY_CTOR, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(array_slot, array);
            let inner = e.mem.u32(inner_slot);
            e.call(MAP_SET_AT, &args![inner, key, array]);
        }
        let array = e.mem.u32(array_slot);
        let index = e
            .call(ARRAY_FIND, &args![array, info_slot, 0u32, COMPARE])
            .u32();
        if index == 0xffff_ffff {
            let array = e.mem.u32(array_slot);
            e.call(ARRAY_ADD, &args![array, info_slot]);
        }
    });
}

// Typed from 006b7cb0
/// Unnamed in the engine map: a check over the worldspace map at +0x2C. For every info array (of
/// every cell map) with more than one entry, it counts the entries whose info word `006286d0`
/// (on the element `006a7ad0` gives) is non-zero; the result is false as soon as one array
/// counts fewer than its size minus one, else true.
pub fn check_arrays(e: &mut Engine, this: Ptr) -> bool {
    let world_map: Ptr = Ptr::new(this.addr() + 0x2c);
    // it (EBP-4), key (EBP-0x10), value (EBP-0x14), it2 (EBP-0xC), key2 (EBP-0x1C), value2
    // (EBP-0x18).
    e.with_stack(0x18, |e, locals| {
        let base = locals.addr();
        let (it, key, value) = (base, base + 4, base + 8);
        let (it2, key2, value2) = (base + 0xc, base + 0x10, base + 0x14);
        let mut result = true;
        let first = e.call(MAP_FIRST, &args![world_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, world_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            let inner = e.mem.u32(value);
            let first = e.call(MAP_FIRST, &args![inner]).u32();
            e.mem.set_u32(it2, first);
            while e.mem.u32(it2) != 0 {
                let inner = e.mem.u32(value);
                typed_call!(
                    FAMILY,
                    0x006b_7f20,
                    map_step(
                        e,
                        Ptr::new(inner),
                        Ptr::new(it2),
                        Ptr::new(key2),
                        Ptr::new(value2)
                    )
                );
                let array = e.mem.u32(value2);
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) > 1 {
                    let mut counted: u32 = 0;
                    let mut index: u32 = 0;
                    loop {
                        let array = e.mem.u32(value2);
                        if index
                            >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
                        {
                            break;
                        }
                        let element = e.call(ARRAY_AT, &args![array, index]).u32();
                        let info = e.mem.u32(element);
                        if e.call(INFO_VALUE, &args![info]).u32() != 0 {
                            counted = counted.wrapping_add(1);
                        }
                        index = index.wrapping_add(1);
                    }
                    let array = e.mem.u32(value2);
                    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                    if counted < size.wrapping_sub(1) {
                        result = false;
                    }
                }
            }
        }
        result
    })
}

// Typed from 006b68b0
/// Unnamed in the engine map (`thiscall`, `RET 4`): runs the `TESForm` step `00484730` with
/// `flag`; when `flag` is clear, runs `004534f0(info, 0)` on every info of the map at +0x1C.
pub fn form_step(e: &mut Engine, this: Ptr, flag: u8) {
    e.call(FORM_STEP, &args![this, u32::from(flag)]);
    if flag != 0 {
        return;
    }
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    // it (EBP-4), key (EBP-0xC), value (EBP-8).
    e.with_stack(0xc, |e, locals| {
        let (it, key, value) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            let info = e.mem.u32(value);
            e.call(INFO_STEP, &args![info, 0u32]);
        }
    });
}

// Typed from 006b6b20
/// Unnamed in the engine map: empties the navmesh info map. Every info of the map at +0x1C is
/// deleted (`006b6390(info, 1)`, skipped for null), the map emptied (`00438af0`); then for every
/// cell map of the worldspace map at +0x2C, each of its arrays and then the cell map itself are
/// deleted through their vtable slot 0 with 1 (null skipped), and the worldspace map is emptied.
/// Last, the form's virtual slot +0xC8 runs with 1.
pub fn clear(e: &mut Engine, this: Ptr) {
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    let world_map: Ptr = Ptr::new(this.addr() + 0x2c);
    // it (EBP-4), key (EBP-0xC), value (EBP-8); the nested walk's it2 (EBP-0x14), key2
    // (EBP-0x20), value2 (EBP-0x1C).
    e.with_stack(0x18, |e, locals| {
        let base = locals.addr();
        let (it, key, value) = (base, base + 4, base + 8);
        let (it2, key2, value2) = (base + 0xc, base + 0x10, base + 0x14);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            let info = e.mem.u32(value);
            if info != 0 {
                e.call(NAV_MESH_INFO_DELETE, &args![info, 1u32]);
            }
        }
        e.call(MAP_REMOVE_ALL, &args![info_map]);
        let first = e.call(MAP_FIRST, &args![world_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, world_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            let inner = e.mem.u32(value);
            let first = e.call(MAP_FIRST, &args![inner]).u32();
            e.mem.set_u32(it2, first);
            while e.mem.u32(it2) != 0 {
                let inner = e.mem.u32(value);
                typed_call!(
                    FAMILY,
                    0x006b_7f20,
                    map_step(
                        e,
                        Ptr::new(inner),
                        Ptr::new(it2),
                        Ptr::new(key2),
                        Ptr::new(value2)
                    )
                );
                let array = e.mem.u32(value2);
                if array != 0 {
                    e.vcall(array, 0, &args![1u32]);
                }
            }
            let inner = e.mem.u32(value);
            if inner != 0 {
                e.vcall(inner, 0, &args![1u32]);
            }
        }
        e.call(MAP_REMOVE_ALL, &args![world_map]);
    });
    e.vcall(this.addr(), SLOT_MAP_FINISH, &args![1u32]);
}

// Typed from 006b63c0
/// `NavMeshInfoMap::InitItem` (Xbox PDB): with a local array (`0069aee0`), walks the info map at
/// +0x1C. For each info: its parent space id (+4) is looked up (`004839c0`); a missing one prints
/// the parent-space warning (id, then the map key) and marks the info bad; the float at +0x18
/// through `00408840` above the location limit prints the bad-location warning (key) and marks it
/// bad too. A bad info goes to the local array (`007cb2e0` with the address of its slot); a good
/// one gets the parent at +0x1C and is filed by `AddInfoToCellKeyMap`. While the byte at +0x3C is
/// clear, each info also runs `InitDoorPointers`. Then every bad info is removed from the map
/// (`RemoveAt` with its first word) and deleted (`006b6390(info, 1)`, null skipped), the byte at
/// +0x3C is set, the check `006b7cb0` runs and the local array is destroyed (`0069af10`).
pub fn init_item(e: &mut Engine, this: Ptr) {
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    // The local array (EBP-0x20, 0x10 bytes), it (EBP-0x10), key (EBP-0x30), info (EBP-0x2C).
    e.with_stack(0x1c, |e, locals| {
        let array = locals.addr();
        let (it, key, info_slot) = (array + 0x10, array + 0x14, array + 0x18);
        e.call(ARRAY_CTOR, &args![array]);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(
                    e,
                    info_map,
                    Ptr::new(it),
                    Ptr::new(key),
                    Ptr::new(info_slot)
                )
            );
            let mut bad = false;
            let info = e.mem.u32(info_slot);
            let parent_id = e.mem.u32(info.wrapping_add(4));
            let parent = e.call(LOOKUP_FORM, &args![parent_id]).u32();
            if parent == 0 {
                let map_key = e.mem.u32(key);
                let parent_id = e.mem.u32(info.wrapping_add(4));
                e.call(
                    PRINT_WARNING,
                    &args![NO_PARENT_SPACE_FORMAT, parent_id, map_key],
                );
                bad = true;
            }
            let info = e.mem.u32(info_slot);
            let location = x87_quiet_bits(e.mem.u32(info.wrapping_add(0x18)));
            let value = e.call(FLOAT_OF, &args![location]).f64();
            if value > e.global::<f64>(LOCATION_LIMIT) {
                let map_key = e.mem.u32(key);
                e.call(PRINT_WARNING, &args![BAD_LOCATION_FORMAT, map_key]);
                bad = true;
            }
            if bad {
                e.call(ARRAY_ADD, &args![array, info_slot]);
            } else {
                let info = e.mem.u32(info_slot);
                e.mem.set_u32(info.wrapping_add(0x1c), parent);
                typed_call!(FAMILY, 0x006b_7980, add_to_cell_key_map(e, this, info));
            }
            if e.mem.u8(this.addr() + 0x3c) == 0 {
                let info = e.mem.u32(info_slot);
                e.call(INIT_DOOR_POINTERS, &args![info]);
            }
        }
        let mut index: u32 = 0;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let info = e.mem.u32(element);
            let info_key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            typed_call!(
                ai::FAMILY,
                0x0040_5430,
                ai::combat_threat_map::remove_at(e, info_map, info_key)
            );
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let info = e.mem.u32(element);
            if info != 0 {
                e.call(NAV_MESH_INFO_DELETE, &args![info, 1u32]);
            }
            index = index.wrapping_add(1);
        }
        e.mem.set_u8(this.addr() + 0x3c, 1);
        typed_call!(FAMILY, 0x006b_7cb0, check_arrays(e, this));
        e.call(ARRAY_DTOR, &args![array]);
    });
}

// Typed from 006b6910
/// Unnamed in the engine map (`NavMeshInfoMap`'s virtual slot +0x3C; `thiscall`, `RET 4`): 1 when
/// `form`'s type (`00401170`) is 0x43, else what `00484020(this, form)` returns (all of EAX).
pub fn compare_form(e: &mut Engine, this: Ptr, form: Ptr) -> u32 {
    // `MOV AL,1` over EAX = 0x43's zero upper bytes: EAX is 1.
    if e.call(FORM_TYPE, &args![form]).u32() == 0x43 {
        return 1;
    }
    e.call(FORM_COMPARE, &args![this, form]).u32()
}

// Typed from 006b6940
/// `NavMeshInfoMap::AddNavMeshInfo` (engine map; `RET 4`): files `info` in the info map at +0x1C
/// under its id (`00559450`, `SetAt`), then in the cell key map (`AddInfoToCellKeyMap`), and runs
/// the form's virtual slot +0xC8 with 1.
pub fn add_nav_mesh_info(e: &mut Engine, this: Ptr, info: u32) {
    let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
    e.call(MAP_SET_AT, &args![this.addr() + 0x1c, id, info]);
    typed_call!(FAMILY, 0x006b_7980, add_to_cell_key_map(e, this, info));
    e.vcall(this.addr(), SLOT_MAP_FINISH, &args![1u32]);
}

// Typed from 006b6990
/// Unnamed in the engine map (`RET 4`): removes the info of id `key` from the info map at +0x1C
/// when it is there (`00853130`, `RemoveAt`), takes it out of the cell key maps (`006b7b70`)
/// unless the worldspace map at +0x2C is empty (`0069b080`), and runs the form's virtual slot
/// +0xC8 with 1. The info itself is not deleted.
pub fn remove_nav_mesh_info(e: &mut Engine, this: Ptr, key: u32) {
    let info_map = this.addr() + 0x1c;
    e.with_stack(4, |e, info_slot| {
        if !map_get(e, info_map, key, info_slot.addr()) {
            return;
        }
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(info_map), key)
        );
        let empty = e.call(MAP_IS_EMPTY, &args![this.addr() + 0x2c]).u8();
        if empty == 0 {
            let info = e.mem.u32(info_slot.addr());
            typed_call!(FAMILY, 0x006b_7b70, remove_from_cell_key_map(e, this, info));
        }
        e.vcall(this.addr(), SLOT_MAP_FINISH, &args![1u32]);
    });
}

// Typed from 006b6a00
/// `NavMeshInfoMap::DeleteNavMeshInfo` (engine map; `RET 4`): when the info map at +0x1C holds
/// the id `key`, the info leaves the cell key maps (`006b7b70`); with a local `NiPointer`
/// (`0042fb00`) filled with its navmesh (`00690860`), the flag is set when that navmesh's first
/// file (`TESForm::GetFile(0)`) exists and is a master (`TESFile::GetMaster`). The info is deleted
/// (`006b6390(info, 1)`, null skipped), removed from the map (`RemoveAt`), the form's virtual slot
/// +0xC8 runs with 1 when the flag is set, and the pointer is destroyed (`0042fa40`).
pub fn delete_nav_mesh_info(e: &mut Engine, this: Ptr, key: u32) {
    let info_map = this.addr() + 0x1c;
    // The info (EBP-0x10) and the NiPointer (EBP-0x18).
    e.with_stack(8, |e, locals| {
        let info_slot = locals.addr();
        let mesh = locals.addr() + 4;
        if !map_get(e, info_map, key, info_slot) {
            return;
        }
        let info = e.mem.u32(info_slot);
        typed_call!(FAMILY, 0x006b_7b70, remove_from_cell_key_map(e, this, info));
        let mut master = false;
        e.call(NI_POINTER_CONSTRUCT, &args![mesh]);
        let info = e.mem.u32(info_slot);
        if e.call(INFO_NAV_MESH, &args![info, mesh]).u8() != 0 {
            let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
            let file = e.call(FORM_GET_FILE, &args![nav_mesh, 0u32]).u32();
            if file != 0 && e.call(FILE_GET_MASTER, &args![file]).u8() != 0 {
                master = true;
            }
        }
        let info = e.mem.u32(info_slot);
        if info != 0 {
            e.call(NAV_MESH_INFO_DELETE, &args![info, 1u32]);
        }
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(info_map), key)
        );
        if master {
            e.vcall(this.addr(), SLOT_MAP_FINISH, &args![1u32]);
        }
        e.call(NI_POINTER_DESTRUCT, &args![mesh]);
    });
}

// Typed from 006b7770
/// Unnamed in the engine map (`ECX` only): the cell of a `NavMeshInfo`: with a worldspace
/// (`00690800`), `TESWorldSpace::GetCellFromKey` with the info's `iCellKey` (+0xC, Xbox PDB);
/// otherwise the cell cast `006b77b0`.
pub fn cell_of(e: &mut Engine, info: Ptr) -> u32 {
    let world = e.call(INFO_WORLD_SPACE, &args![info]).u32();
    if world != 0 {
        // NavMeshInfo::iCellKey (Xbox PDB) +0xC.
        let cell_key = e.mem.u32(info.addr().wrapping_add(0xc));
        e.call(WORLD_SPACE_GET_CELL_FROM_KEY, &args![world, cell_key])
            .u32()
    } else {
        typed_call!(FAMILY, 0x006b_77b0, cast_cell(e, info))
    }
}

// Typed from 006b7910
/// Unnamed in the engine map (`RET 4`): fills `out` with every info of the info map at +0x1C:
/// `SetSize(0, 0)`, `SetReservedSize(0x800)`, then each value appended (`007cb2e0` with the
/// address of its slot).
pub fn list_all(e: &mut Engine, this: Ptr, out: Ptr) {
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    e.call(ARRAY_SET_SIZE, &args![out, 0u32, 0u32]);
    e.call(ARRAY_SET_RESERVED, &args![out, 0x800u32]);
    // it (EBP-4), value (EBP-8), key (EBP-0xC).
    e.with_stack(0xc, |e, locals| {
        let (key, value, it) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            e.call(ARRAY_ADD, &args![out, value]);
        }
    });
}

// Typed from 006b7b70
/// Unnamed in the engine map (`RET 4`), the reverse of `AddInfoToCellKeyMap`: finds `info`'s
/// array under its worldspace id (0 when `006b77b0` finds the cast object, else the word at
/// `info` + 4) and its cell key (`006b7b30`); nothing happens when a lookup fails or the array
/// lacks the info (`00719b20` with `009a3830` from 0, given the address of the argument's own
/// slot). Otherwise the entry is removed (`006bf8f0(index, 1)`); an array left empty (`0076b610`)
/// is removed from its cell map and deleted (vtable slot 0 with 1, null skipped), and a cell map
/// left empty (`0069b080`) likewise from the worldspace map.
pub fn remove_from_cell_key_map(e: &mut Engine, this: Ptr, info: u32) {
    // The argument's slot (EBP+8), the array (EBP-4) and the cell map (EBP-0x14).
    e.with_stack(0xc, |e, locals| {
        let info_slot = locals.addr();
        let array_slot = locals.addr() + 4;
        let inner_slot = locals.addr() + 8;
        e.mem.set_u32(info_slot, info);
        let key = typed_call!(FAMILY, 0x006b_7b30, cell_key_of(e, Ptr::new(info)));
        let world = if typed_call!(FAMILY, 0x006b_77b0, cast_cell(e, Ptr::new(info))) != 0 {
            0
        } else {
            e.mem.u32(info.wrapping_add(4))
        };
        if !map_get(e, this.addr() + 0x2c, world, inner_slot) {
            return;
        }
        let inner = e.mem.u32(inner_slot);
        if !map_get(e, inner, key, array_slot) {
            return;
        }
        let array = e.mem.u32(array_slot);
        let index = e
            .call(ARRAY_FIND, &args![array, info_slot, 0u32, COMPARE])
            .u32();
        if index == 0xffff_ffff {
            return;
        }
        e.call(ARRAY_REMOVE, &args![array, index, 1u32]);
        if e.call(ARRAY_IS_EMPTY, &args![array]).u8() == 0 {
            return;
        }
        let inner = e.mem.u32(inner_slot);
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(inner), key)
        );
        let array = e.mem.u32(array_slot);
        if array != 0 {
            e.vcall(array, 0, &args![1u32]);
        }
        let inner = e.mem.u32(inner_slot);
        if e.call(MAP_IS_EMPTY, &args![inner]).u8() == 0 {
            return;
        }
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(this.addr() + 0x2c), world)
        );
        let inner = e.mem.u32(inner_slot);
        if inner != 0 {
            e.vcall(inner, 0, &args![1u32]);
        }
    });
}

/// `006b7770`, the cell's name (virtual slot +0x130) or `""` without a cell, then
/// `005b5e40(format, info id, name)`: the `in cell %s` warnings of `CheckMap` (the cell asked for
/// twice, as the exe does).
fn warn_with_cell(e: &mut Engine, format: u32, info: u32) {
    let name = if typed_call!(FAMILY, 0x006b_7770, cell_of(e, Ptr::new(info))) != 0 {
        let cell = typed_call!(FAMILY, 0x006b_7770, cell_of(e, Ptr::new(info)));
        e.vcall(cell, SLOT_CELL_NAME, &args![]).u32()
    } else {
        EMPTY_STRING
    };
    let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
    e.call(PRINT_WARNING, &args![format, id, name]);
}

/// One of `CheckMap`'s two portal walks over the array at `info` + `offset` (`AdjacentNavMeshes`
/// +0x24 or `PreferredAdjacentNavMeshes` +0x34, Xbox PDB): an entry that is null or whose id has
/// no info in the map (`00693d70`) is reported and removed (`006bf8f0(index, 1)`), and the walk
/// goes on at the same index.
fn remove_dangling_portals(e: &mut Engine, this: Ptr, info_slot: u32, offset: u32) {
    let mut index: u32 = 0;
    loop {
        let info = e.mem.u32(info_slot);
        let array = info.wrapping_add(offset);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            break;
        }
        let mut missing = false;
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        if e.mem.u32(element) == 0 {
            missing = true;
        } else {
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let neighbour = e.mem.u32(element);
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, neighbour));
            if e.call(INFO_OF_ID, &args![this, id]).u32() == 0 {
                missing = true;
            }
        }
        if missing {
            warn_with_cell(e, PORTAL_WITHOUT_NAV_MESH_WARNING, info);
            let info = e.mem.u32(info_slot);
            e.call(ARRAY_REMOVE, &args![info.wrapping_add(offset), index, 1u32]);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

/// One of `CheckMap`'s two triangle-portal walks over the array at `info` + `offset`: for each
/// neighbour (kept at `target_slot`), a local triangle array at `triangles` (`00694de0`) is
/// filled by `NavMesh::FindPortalTriangles` on the navmesh in `mesh`; an empty result
/// (`0076b610`) is reported and ends the walk with true. The array is destroyed (`00694e10`)
/// each time.
fn find_missing_triangle_portal(
    e: &mut Engine,
    info_slot: u32,
    offset: u32,
    mesh: u32,
    target_slot: u32,
    triangles: u32,
) -> bool {
    let mut index: u32 = 0;
    loop {
        let info = e.mem.u32(info_slot);
        let array = info.wrapping_add(offset);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            return false;
        }
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let target = e.mem.u32(element);
        e.mem.set_u32(target_slot, target);
        e.call(TRIANGLE_ARRAY_CONSTRUCT, &args![triangles]);
        let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
        e.call(FIND_PORTAL_TRIANGLES, &args![nav_mesh, target, triangles]);
        if e.call(ARRAY_IS_EMPTY, &args![triangles]).u8() != 0 {
            let target = e.mem.u32(target_slot);
            let target_id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
            let info = e.mem.u32(info_slot);
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            e.call(
                PRINT_WARNING,
                &args![NO_TRIANGLE_PORTAL_WARNING, id, target_id],
            );
            e.call(TRIANGLE_ARRAY_DESTRUCT, &args![triangles]);
            return true;
        }
        e.call(TRIANGLE_ARRAY_DESTRUCT, &args![triangles]);
        index = index.wrapping_add(1);
    }
}

/// Whether the array at `info` + `offset` holds `target` (the first equal entry ends the search).
fn portal_listed(e: &mut Engine, info: u32, offset: u32, target: u32) -> bool {
    let array = info.wrapping_add(offset);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
    let mut index: u32 = 0;
    while index < count {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        if e.mem.u32(element) == target {
            return true;
        }
        index = index.wrapping_add(1);
    }
    false
}

/// The portal and door checks of `CheckMap` for an info whose navmesh is in `mesh`: whether the
/// info needs rebuilding (each check stops at its first finding and reports it).
fn portals_disagree(
    e: &mut Engine,
    info_slot: u32,
    mesh: u32,
    near: u32,
    frame: &dyn Fn(u32) -> u32,
) -> bool {
    let mut changed = false;
    if find_missing_triangle_portal(e, info_slot, 0x24, mesh, frame(0x88), frame(0x84)) {
        changed = true;
    }
    if find_missing_triangle_portal(e, info_slot, 0x34, mesh, frame(0xa0), frame(0x9c)) {
        changed = true;
    }
    // Every linked triangle edge of the navmesh: a neighbour neither array lists but the nearby
    // infos hold (`00719b20` on the local array).
    let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
    let triangles = e.call(TRIANGLE_COUNT, &args![nav_mesh]).u32();
    let target_slot = frame(0xb0);
    let mut index: u32 = 0;
    while index < triangles {
        let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
        let triangle = e.call(TRIANGLE_AT, &args![nav_mesh, index & 0xffff]).u32();
        if e.call(EDGE_LINK_SET, &args![triangle.wrapping_add(4)]).u8() != 0 {
            let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
            let triangle = e.call(TRIANGLE_AT, &args![nav_mesh, index & 0xffff]).u32();
            let target = e.mem.u32(triangle.wrapping_add(4));
            e.mem.set_u32(target_slot, target);
            // Both arrays are searched (the exe runs both walks).
            let info = e.mem.u32(info_slot);
            let in_adjacent = portal_listed(e, info, 0x24, target);
            let in_preferred = portal_listed(e, info, 0x34, target);
            if !in_adjacent && !in_preferred {
                let found = e
                    .call(ARRAY_FIND, &args![near, target_slot, 0u32, COMPARE])
                    .u32();
                if found != 0xffff_ffff {
                    let target = e.mem.u32(target_slot);
                    let target_id =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target));
                    let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
                    e.call(PRINT_WARNING, &args![MISSING_PORTAL_WARNING, id, target_id]);
                    changed = true;
                    break;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    // Every door of the navmesh must be in `ConnectedDoors` (+0x44).
    let mut index: u32 = 0;
    loop {
        let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
        if index >= e.call(DOOR_COUNT, &args![nav_mesh]).u32() {
            break;
        }
        let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
        let door = e.call(DOOR_AT, &args![nav_mesh, index & 0xffff]).u32();
        let info = e.mem.u32(info_slot);
        let found = e
            .call(
                ARRAY_FIND,
                &args![info.wrapping_add(0x44), door, 0u32, COMPARE],
            )
            .u32();
        if found == 0xffff_ffff {
            let reference = e.mem.u32(door);
            let door_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            e.call(
                PRINT_WARNING,
                &args![MISSING_DOOR_PORTAL_WARNING, id, door_id],
            );
            changed = true;
            break;
        }
        index = index.wrapping_add(1);
    }
    // Every door in `ConnectedDoors` must be one of the navmesh's.
    let mut index: u32 = 0;
    loop {
        let info = e.mem.u32(info_slot);
        let doors = info.wrapping_add(0x44);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) {
            break;
        }
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, doors, index)
        );
        let door = e.mem.u32(element);
        let mut found = false;
        let mut door_index: u32 = 0;
        loop {
            let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
            if door_index >= e.call(DOOR_COUNT, &args![nav_mesh]).u32() {
                break;
            }
            let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
            let entry = e.call(DOOR_AT, &args![nav_mesh, door_index & 0xffff]).u32();
            if e.mem.u32(entry) == door {
                found = true;
                break;
            }
            door_index = door_index.wrapping_add(1);
        }
        if !found {
            let door_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, door));
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            e.call(
                PRINT_WARNING,
                &args![EXTRA_DOOR_PORTAL_WARNING, id, door_id],
            );
            changed = true;
            break;
        }
        index = index.wrapping_add(1);
    }
    changed
}

// Typed from 006b6c60
/// `NavMeshInfoMap::CheckMap` (engine map, from its strings): checks every info of the map at
/// +0x1C, collecting the bad ones in a local array (`0069aee0`). An info with no parent
/// (`00690830` null), with no navmesh (`0069dfb0`; also `NavMesh::FixPortalsFromNavMeshDeletion`)
/// or whose navmesh pointer (`00690860`) comes back empty is reported (`in cell %s`) and
/// collected. Otherwise: a navmesh with form flag 0x20 (`00440d80`) collects the info but the
/// checks go on; dangling portals of both portal arrays are reported and removed; with a
/// worldspace (`00690800`) the infos of the eight neighbouring cells (`00587520`, `00587410`,
/// `006b7850`) are gathered; with the navmesh again in a second pointer, the triangle, portal and
/// door checks run and any finding rebuilds the info (`006b5560`). Finally every collected info is
/// removed from the map (`006b6990` with its id) and deleted (`006b6390(info, 1)`, null skipped),
/// and the local array is destroyed.
pub fn check_map(e: &mut Engine, this: Ptr) {
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    // The frame from EBP-0x110; `at(n)` is EBP-n.
    e.with_stack(0x110, |e, frame| {
        let base = frame.addr();
        let at = move |offset: u32| base + 0x110 - offset;
        let bad = at(0x20);
        let (it, key, info_slot) = (at(0x10), at(0x28), at(0x24));
        let (first_mesh, second_mesh, near) = (at(0x2c), at(0x30), at(0x40));
        let (cell_x, cell_y) = (at(0x58), at(0x54));
        e.call(ARRAY_CTOR, &args![bad]);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(
                    e,
                    info_map,
                    Ptr::new(it),
                    Ptr::new(key),
                    Ptr::new(info_slot)
                )
            );
            let info = e.mem.u32(info_slot);
            if e.call(INFO_PARENT, &args![info]).u32() == 0 {
                warn_with_cell(e, NO_PARENT_SPACE_WARNING, info);
                e.call(ARRAY_ADD, &args![bad, info_slot]);
                continue;
            }
            let info = e.mem.u32(info_slot);
            if e.call(INFO_HAS_NAV_MESH, &args![info]).u8() == 0 {
                warn_with_cell(e, NO_NAV_MESH_WARNING, info);
                let info = e.mem.u32(info_slot);
                e.call(FIX_PORTALS, &args![info]);
                e.call(ARRAY_ADD, &args![bad, info_slot]);
                continue;
            }
            e.call(NI_POINTER_CONSTRUCT, &args![first_mesh]);
            let info = e.mem.u32(info_slot);
            if e.call(INFO_NAV_MESH, &args![info, first_mesh]).u8() == 0 {
                warn_with_cell(e, DELETED_NAV_MESH_WARNING, info);
                e.call(ARRAY_ADD, &args![bad, info_slot]);
                e.call(NI_POINTER_DESTRUCT, &args![first_mesh]);
                continue;
            }
            let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first_mesh));
            if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, nav_mesh)) {
                e.call(ARRAY_ADD, &args![bad, info_slot]);
            }
            remove_dangling_portals(e, this, info_slot, 0x24);
            remove_dangling_portals(e, this, info_slot, 0x34);
            e.call(ARRAY_CTOR, &args![near]);
            let info = e.mem.u32(info_slot);
            if e.call(INFO_WORLD_SPACE, &args![info]).u32() != 0 {
                // NavMeshInfo::iCellKey (Xbox PDB) +0xC.
                let cell_key = e.mem.u32(info.wrapping_add(0xc));
                e.call(SPLIT_CELL_KEY, &args![cell_key, cell_x, cell_y]);
                let own_x = |e: &Engine| i32::from(e.mem.u16(cell_x) as i16);
                let own_y = |e: &Engine| i32::from(e.mem.u16(cell_y) as i16);
                let mut x = own_x(e).wrapping_sub(1);
                while x <= own_x(e).wrapping_add(1) {
                    let mut y = own_y(e).wrapping_sub(1);
                    while y <= own_y(e).wrapping_add(1) {
                        if x != own_x(e) || y != own_y(e) {
                            let cell = e
                                .call(CELL_KEY, &args![x as u32 & 0xffff, y as u32 & 0xffff])
                                .u32();
                            let info = e.mem.u32(info_slot);
                            let world = e.call(INFO_WORLD_SPACE, &args![info]).ptr();
                            let list = typed_call!(
                                FAMILY,
                                0x006b_7850,
                                super::navmesh::info_in_world(e, this, world, cell)
                            );
                            if list != 0 {
                                let mut index: u32 = 0;
                                while index
                                    < typed_call!(
                                        leaf::FAMILY,
                                        0x0044_ddc0,
                                        leaf::word_at_8(e, list)
                                    )
                                {
                                    let element = e.call(ARRAY_AT, &args![list, index]).u32();
                                    e.call(ARRAY_ADD, &args![near, element]);
                                    index = index.wrapping_add(1);
                                }
                            }
                        }
                        y = y.wrapping_add(1);
                    }
                    x = x.wrapping_add(1);
                }
            }
            e.call(NI_POINTER_CONSTRUCT, &args![second_mesh]);
            let info = e.mem.u32(info_slot);
            if e.call(INFO_NAV_MESH, &args![info, second_mesh]).u8() != 0
                && portals_disagree(e, info_slot, second_mesh, near, &at)
            {
                let nav_mesh =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, second_mesh));
                let info = e.mem.u32(info_slot);
                e.call(INFO_REBUILD, &args![info, nav_mesh]);
            }
            e.call(NI_POINTER_DESTRUCT, &args![second_mesh]);
            e.call(ARRAY_DTOR, &args![near]);
            e.call(NI_POINTER_DESTRUCT, &args![first_mesh]);
        }
        let mut index: u32 = 0;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, bad)) {
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, bad, index)
            );
            let info = e.mem.u32(element);
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            typed_call!(FAMILY, 0x006b_6990, remove_nav_mesh_info(e, this, id));
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, bad, index)
            );
            let info = e.mem.u32(element);
            if info != 0 {
                e.call(NAV_MESH_INFO_DELETE, &args![info, 1u32]);
            }
            index = index.wrapping_add(1);
        }
        e.call(ARRAY_DTOR, &args![bad]);
    });
}

// Typed from 006b6580
/// Unnamed in the engine map (`NavMeshInfoMap`'s virtual slot +0x1C; `ECX` only): nothing without
/// form flag 2 (`00460340`). Otherwise it counts the entries of the list in the object at
/// `011c54c4` (count `0084e3a0`, entries `00877a30`) whose form type is 0x43; with none, it walks
/// the info map at +0x1C for one whose `0047c850` is set, and without one runs the form's virtual
/// slot +0xC8 with 0 and stops. Then, for each info whose navmesh pointer (`00690860`) is set, a
/// navmesh with form flag 2 and without flag 0x20 gets `006986d0`; then `CheckMap`. Returns 1.
pub fn update(e: &mut Engine, this: Ptr) -> u8 {
    if e.call(FORM_FLAG_2, &args![this]).u8() == 0 {
        return 1;
    }
    let list: u32 = e.global(FORM_LIST);
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
    let mut of_type: u32 = 0;
    let mut index: u32 = 0;
    while index < count {
        let list: u32 = e.global(FORM_LIST);
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let form = e.mem.u32(element);
        if e.call(FORM_TYPE, &args![form]).u32() == 0x43 {
            of_type = of_type.wrapping_add(1);
        }
        index = index.wrapping_add(1);
    }
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    // it (EBP-0x24), key (EBP-0x30), value (EBP-0x2C); it2 (EBP-0x10), key2 (EBP-0x3C), value2
    // (EBP-0x38), the NiPointer (EBP-0x34).
    e.with_stack(0x1c, |e, locals| {
        let base = locals.addr();
        let (it, key, value) = (base, base + 4, base + 8);
        let (it2, key2, value2, mesh) = (base + 0xc, base + 0x10, base + 0x14, base + 0x18);
        if of_type == 0 {
            let mut found = false;
            let first = e.call(MAP_FIRST, &args![info_map]).u32();
            e.mem.set_u32(it, first);
            while e.mem.u32(it) != 0 {
                typed_call!(
                    FAMILY,
                    0x006b_7f20,
                    map_step(e, info_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
                );
                let info = e.mem.u32(value);
                if e.call(ALWAYS_ZERO, &args![info]).u8() != 0 {
                    found = true;
                    break;
                }
            }
            if !found {
                e.vcall(this.addr(), SLOT_MAP_FINISH, &args![0u32]);
                return;
            }
        }
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it2, first);
        while e.mem.u32(it2) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it2), Ptr::new(key2), Ptr::new(value2))
            );
            e.call(NI_POINTER_CONSTRUCT, &args![mesh]);
            let info = e.mem.u32(value2);
            if e.call(INFO_NAV_MESH, &args![info, mesh]).u8() != 0 {
                let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
                if e.call(FORM_FLAG_2, &args![nav_mesh]).u8() != 0 {
                    let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
                    if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, nav_mesh)) {
                        let nav_mesh =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
                        e.call(NAV_MESH_STEP, &args![nav_mesh]);
                    }
                }
            }
            e.call(NI_POINTER_DESTRUCT, &args![mesh]);
        }
        typed_call!(FAMILY, 0x006b_6c60, check_map(e, this));
    });
    1
}

// Typed from 006b6740
/// Unnamed in the engine map (`NavMeshInfoMap`'s virtual slot +0x2C; `ECX` only): writes the
/// form. `TESForm::StartForm`, an `NVER` word chunk of 0xB (`00485910`); per info of the map at
/// +0x1C an `NVMI` chunk (a block of `006b4880` bytes, filled by `006b48f0`); then per info an
/// `NVCI` chunk: a block of `006b4e10` + 4 bytes holding the info's id (`00559450`,
/// byte-swapped by `00401080` when `00401500` asks) and the connection data (`006b4e80`). Each
/// block comes from `00401000` and goes back to `00401030`. Last `TESForm::CloseForm`.
pub fn save(e: &mut Engine, this: Ptr) {
    let info_map: Ptr = Ptr::new(this.addr() + 0x1c);
    e.call(FORM_START_FORM, &args![this]);
    e.call(FORM_ADD_WORD_DATA, &args![CHUNK_NVER, 0xbu32]);
    // it (EBP-4), value (EBP-0xC), key (EBP-0x14), the id word (EBP-0x18), value2 (EBP-0x20),
    // key2 (EBP-0x2C).
    e.with_stack(0x18, |e, locals| {
        let base = locals.addr();
        let (it, value, key) = (base, base + 4, base + 8);
        let (word, value2, key2) = (base + 0xc, base + 0x10, base + 0x14);
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it), Ptr::new(key), Ptr::new(value))
            );
            let info = e.mem.u32(value);
            let size = e.call(INFO_DATA_SIZE, &args![info]).u32();
            let block = e.call(ALLOCATE, &args![size]).u32();
            let info = e.mem.u32(value);
            e.call(INFO_WRITE_DATA, &args![info, block]);
            e.call(FORM_ADD_CHUNK_DATA, &args![CHUNK_NVMI, block, size]);
            e.call(DEALLOCATE, &args![block]);
        }
        let first = e.call(MAP_FIRST, &args![info_map]).u32();
        e.mem.set_u32(it, first);
        while e.mem.u32(it) != 0 {
            typed_call!(
                FAMILY,
                0x006b_7f20,
                map_step(e, info_map, Ptr::new(it), Ptr::new(key2), Ptr::new(value2))
            );
            let info = e.mem.u32(value2);
            let size = e
                .call(INFO_CONNECTIONS_SIZE, &args![info])
                .u32()
                .wrapping_add(4);
            let block = e.call(ALLOCATE, &args![size]).u32();
            let info = e.mem.u32(value2);
            let id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, info));
            e.mem.set_u32(word, id);
            if e.call(SWAP_BYTES, &args![]).u8() != 0 {
                e.call(BYTE_SWAP, &args![word, 0u32]);
            }
            let id = e.mem.u32(word);
            e.mem.set_u32(block, id);
            let info = e.mem.u32(value2);
            e.call(INFO_WRITE_CONNECTIONS, &args![info, block.wrapping_add(4)]);
            e.call(FORM_ADD_CHUNK_DATA, &args![CHUNK_NVCI, block, size]);
            e.call(DEALLOCATE, &args![block]);
        }
    });
    e.call(FORM_CLOSE_FORM, &args![this]);
}

/// The shared body of the three `NiTMapBase` constructors: stores `vtable`, the bucket count,
/// clears the entry count at +0xC, allocates the bucket array (`00aa1070`, count * 4 bytes)
/// into +8 and zero-fills it.
fn map_base_ctor(e: &mut Engine, this: Ptr, hash_size: u32, vtable: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, vtable);
    e.mem.set_u32(base + 4, hash_size);
    e.mem.set_u32(base + 0xc, 0);
    let bytes = e.mem.u32(base + 4).wrapping_mul(4);
    let buckets = e.call(TABLE_ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(base + 8, buckets);
    let bytes = e.mem.u32(base + 4).wrapping_mul(4);
    let buckets = e.mem.u32(base + 8);
    e.call(MEMSET, &args![buckets, 0u32, bytes]);
    this
}

/// The shared body of the three `NiTMapBase` destructors: stores `vtable`, empties the map
/// (`00438af0`) and frees the bucket array (`00aa10f0`).
fn map_base_dtor(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    e.call(REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr() + 8);
    e.call(FREE_TABLE, &args![buckets]);
}

// Typed from 006b7f20
/// The iterator step of a chained hash map (`this`: vtable, bucket count at +4, bucket array
/// at +8; an entry: next at +0, key at +4, value at +8; `thiscall`, `RET 0xc`). `iterator`
/// points to the current entry: its key and value are stored through `key` and `value`, then
/// the iterator moves to the entry's next, or, at the end of the chain, to the first entry of a
/// later non-empty bucket (the current key's bucket index comes from virtual slot +4 of the
/// map), or to null after the last bucket. The key is read from the entry again for the slot
/// call, as the exe does.
pub fn map_step(e: &mut Engine, this: Ptr, iterator: Ptr, key: Ptr, value: Ptr) {
    let entry = e.mem.u32(iterator.addr());
    let entry_key = e.mem.u32(entry.wrapping_add(4));
    e.mem.set_u32(key.addr(), entry_key);
    let entry_value = e.mem.u32(entry.wrapping_add(8));
    e.mem.set_u32(value.addr(), entry_value);
    let next = e.mem.u32(entry);
    if next != 0 {
        e.mem.set_u32(iterator.addr(), next);
        return;
    }
    let key_again = e.mem.u32(entry.wrapping_add(4));
    let bucket = e
        .vcall(this.addr(), SLOT_BUCKET_OF_KEY, &args![key_again])
        .u32();
    let mut index = bucket.wrapping_add(1);
    loop {
        if index >= e.mem.u32(this.addr().wrapping_add(4)) {
            e.mem.set_u32(iterator.addr(), 0);
            return;
        }
        let buckets = e.mem.u32(this.addr().wrapping_add(8));
        let first = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
        if first != 0 {
            e.mem.set_u32(iterator.addr(), first);
            return;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 006b7eb0
/// The `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned int, NavMeshInfo*>` constructor
/// (RTTI of the vtable; `RET 4`). Answers `this`.
pub fn info_map_base_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    map_base_ctor(e, this, hash_size, INFO_MAP_BASE_VTABLE)
}

// Typed from 006b8060
/// The `NiTMapBase` constructor under the worldspace map (RTTI of the vtable; `RET 4`).
/// Answers `this`.
pub fn world_map_base_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    map_base_ctor(e, this, hash_size, WORLD_MAP_BASE_VTABLE)
}

// Typed from 006b8160
/// The `NiTMapBase` constructor under the cell map (RTTI of the vtable; `RET 4`). Answers
/// `this`.
pub fn cell_map_base_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    map_base_ctor(e, this, hash_size, CELL_MAP_BASE_VTABLE)
}

// Typed from 006b7dc0
/// The `NiTMap` of worldspace ids to cell maps constructor (RTTI of the vtable; `RET 4`): the
/// base constructor with `hash_size`, then the class's vtable. Answers `this`.
pub fn world_map_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    let _: Ptr = typed_call!(FAMILY, 0x006b_8060, world_map_base_new(e, this, hash_size));
    e.mem.set_u32(this.addr(), WORLD_MAP_VTABLE);
    this
}

// Typed from 006b7df0
/// The `NiTMap` of cell keys to info arrays constructor (RTTI of the vtable; `RET 4`): the base
/// constructor with `hash_size`, then the class's vtable. Answers `this`.
pub fn cell_map_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    let _: Ptr = typed_call!(FAMILY, 0x006b_8160, cell_map_base_new(e, this, hash_size));
    e.mem.set_u32(this.addr(), CELL_MAP_VTABLE);
    this
}

// Typed from 006b8030
/// The destructor body of the `NiTMapBase` under the info map (RTTI of the vtable).
pub fn info_map_base_dtor(e: &mut Engine, this: Ptr) {
    map_base_dtor(e, this, INFO_MAP_BASE_VTABLE);
}

// Typed from 006b8130
/// The destructor body of the `NiTMapBase` under the worldspace map (RTTI of the vtable).
pub fn world_map_base_dtor(e: &mut Engine, this: Ptr) {
    map_base_dtor(e, this, WORLD_MAP_BASE_VTABLE);
}

// Typed from 006b8250
/// The destructor body of the `NiTMapBase` under the cell map (RTTI of the vtable).
pub fn cell_map_base_dtor(e: &mut Engine, this: Ptr) {
    map_base_dtor(e, this, CELL_MAP_BASE_VTABLE);
}

// Typed from 006b7fd0
/// The `NiTPointerMap<unsigned int, NavMeshInfo*>` destructor body: stores the class's vtable,
/// empties the map (`00438af0`), then the base destructor (`006b8030`).
pub fn info_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), INFO_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006b_8030, info_map_base_dtor(e, this));
}

// Typed from 006b80d0
/// The destructor body of the worldspace `NiTMap`: stores the class's vtable, empties the map,
/// then the base destructor `006b8130`.
pub fn world_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WORLD_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006b_8130, world_map_base_dtor(e, this));
}

// Typed from 006b81f0
/// The destructor body of the cell `NiTMap`: stores the class's vtable, empties the map, then
/// the base destructor `006b8250`.
pub fn cell_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006b_8250, cell_map_base_dtor(e, this));
}

// Typed from 006b7e20
/// The `NiTPointerMap<unsigned int, NavMeshInfo*>` scalar deleting destructor (`RET 4`): the
/// destructor body `006b7fd0`, then `00401030(this)` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn info_map_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_7fd0, info_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006b7e50
/// The scalar deleting destructor of the worldspace `NiTMap` (`RET 4`): the destructor body
/// `006b80d0`, then `00401030(this)` when bit 0 of `flags` is set. Answers `this`.
pub fn world_map_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_80d0, world_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006b7e80
/// The scalar deleting destructor of the cell `NiTMap` (`RET 4`): the destructor body
/// `006b81f0`, then `00401030(this)` when bit 0 of `flags` is set. Answers `this`.
pub fn cell_map_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_81f0, cell_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006b8280
/// The `NiTMapBase<..>` under the info map's scalar deleting destructor (`RET 4`): the
/// destructor body `006b8030`, then `00401030(this)` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn info_map_base_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_8030, info_map_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006b82b0
/// The `NiTMapBase` under the worldspace map's scalar deleting destructor (`RET 4`): the
/// destructor body `006b8130`, then `00401030(this)` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn world_map_base_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_8130, world_map_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006b82e0
/// The `NiTMapBase` under the cell map's scalar deleting destructor (`RET 4`): the destructor
/// body `006b8250`, then `00401030(this)` when bit 0 of `flags` is set. Answers `this`.
pub fn cell_map_base_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006b_8250, cell_map_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006dfcb0
/// Constructs the 0x1C-byte item `006dfba0` makes (`RET 8`): the array at +4 (`006e1070`), then
/// `006df200(first, second)` (the byte at +0 cleared, the words at +0x14 and +0x18). Answers
/// `this`.
pub fn info_item_new(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.call(ITEM_ARRAY_CONSTRUCT, &args![this.addr().wrapping_add(4)]);
    e.call(ITEM_INIT, &args![this, first, second]);
    this
}

// Typed from 006dfba0
/// The engine map's `NavMeshInfoMap::GetAllNavMeshInfo` (the body is an array method; `RET 4`):
/// `navmesh` points to the word holding a navmesh. The count is `006911c0` of that navmesh;
/// when the word at +0x10 is null or the size (`0044ddc0`) differs from the count, the array is
/// emptied (`008454f0(0)`), reserved to the count (`0084b5c0`) and gets one new 0x1C-byte item
/// per index (`00401000`; `006dfcb0` with the navmesh's word `0068efb0` and the index; null when
/// the allocation fails), appended (`007cb2e0` with the address of a slot holding it); then the
/// word at +0x10 becomes the navmesh's word `0068efb0`.
pub fn info_array_rebuild(e: &mut Engine, this: Ptr, navmesh: Ptr) {
    let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, navmesh));
    let count = e.call(NAV_MESH_COUNT, &args![nav_mesh]).u32();
    if e.mem.u32(this.addr().wrapping_add(0x10)) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) == count
    {
        return;
    }
    e.call(ARRAY_RELEASE, &args![this, 0u32]);
    e.call(ARRAY_RESERVE, &args![this, count]);
    // The slot the new item is appended from (EBP-0x18).
    e.with_stack(4, |e, slot| {
        let mut index: u32 = 0;
        while index < count {
            let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
            let item = if block != 0 {
                let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, navmesh));
                let word = e.call(NAV_MESH_VALUE, &args![nav_mesh]).u32();
                typed_call!(
                    FAMILY,
                    0x006d_fcb0,
                    info_item_new(e, Ptr::new(block), word, index)
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), item);
            e.call(ARRAY_ADD, &args![this, slot]);
            index = index.wrapping_add(1);
        }
    });
    let nav_mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, navmesh));
    let word = e.call(NAV_MESH_VALUE, &args![nav_mesh]).u32();
    e.mem.set_u32(this.addr().wrapping_add(0x10), word);
}
