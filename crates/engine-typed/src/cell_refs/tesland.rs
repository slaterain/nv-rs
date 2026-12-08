//! The `fallout shared/tesland` unit's first 76 functions (`00533120` to `00539500`), the batch
//! cell-028: `TESObjectLAND`'s constructor, destructors and statics, the cell accessors and flag
//! bits, the vertex, normal and colour readers, the form-record load, the vertex and texture
//! chunk readers, the mesh builders, the small getters and constructors around the Havok MOPP
//! code, the save writer and the save-reference slots.
//!
//! **Native.** Each function is the translation's order of work, with the fields it reads read in
//! place and every call that does work kept at its address. The unit's functions call each other
//! often: those of this batch go through this family's registration (`typed_call!`), so a caller
//! reaches the native version as the exe reaches the original. This family runs on both threads
//! (`Threads::Both`), so a float that the exe stores as a `float` goes through
//! `native::to_float`, and a float becomes an integer through `x87`'s helpers.

use super::FAMILY;
use crate::native;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::fistp_chop;
use engine_core::{args, typed_call, Engine};

engine_core::layout! {
    /// `TESObjectLAND` (Xbox PDB), 0x2C bytes on the PC: `TESForm` (0x18), the `TESChildCell`
    /// vtable at +0x18, then the fields below.
    pub struct TESObjectLAND: 0x2c {
        /// `Data` (Xbox PDB, `OBJ_LAND`): the land's flags.
        0x1C Data: u32,
        /// `pParentCell` (Xbox PDB): the cell the land belongs to.
        0x20 pParentCell: Ptr,
        /// `spQueuedTextures` (Xbox PDB): `NiPointer<QueuedFile>` slot.
        0x24 spQueuedTextures: Ptr,
        /// `pLoadedData` (Xbox PDB): `LoadedLandData*`.
        0x28 pLoadedData: Ptr,
    }

    /// `TESObjectLAND::LoadedLandData` (Xbox PDB), 0xA4 bytes on both builds.
    pub struct LoadedLandData: 0xa4 {
        /// `ppMesh` (Xbox PDB): four `NiNode*`.
        0x00 ppMesh: Ptr,
        /// `ppVertices` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x04 ppVertices: Ptr,
        /// `ppNormals` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x08 ppNormals: Ptr,
        /// `ppColorsA` (Xbox PDB): four arrays of 0x121 `NiColorA`.
        0x0C ppColorsA: Ptr,
        /// `ppNormalsSet` (Xbox PDB).
        0x10 ppNormalsSet: Ptr,
        /// `spBorder` (Xbox PDB): `NiPointer<NiLines>` slot.
        0x14 spBorder: Ptr,
        /// `HeightExtents.x` (Xbox PDB `NiPoint2`): the lowest vertex height.
        0x18 HeightExtentsMin: f32,
        /// `HeightExtents.y` (Xbox PDB): the highest vertex height.
        0x1C HeightExtentsMax: f32,
        /// `pDefQuadTexture` (Xbox PDB): four `TESLandTexture*`.
        0x20 pDefQuadTexture: Ptr,
        /// `pQuadTextureArray` (Xbox PDB): four arrays of layer textures.
        0x30 pQuadTextureArray: Ptr,
        /// `ppPercentArrays` (Xbox PDB): four arrays of opacity blocks.
        0x40 ppPercentArrays: Ptr,
        /// `pMoppCode` (Xbox PDB): `hkpMoppCode*`.
        0x50 pMoppCode: Ptr,
        /// `pmGrassMap` (Xbox PDB): four `NiTPointerMap`s (0x10 bytes each).
        0x54 pmGrassMap: Ptr,
        /// `spLandRB` (Xbox PDB): `NiPointer<bhkRigidBody>` slot.
        0x94 spLandRB: Ptr,
        /// `iCellX` (Xbox PDB).
        0x98 iCellX: i32,
        /// `iCellY` (Xbox PDB).
        0x9C iCellY: i32,
        /// `fBaseHeight` (Xbox PDB).
        0xA0 fBaseHeight: f32,
    }
}

// ---- The land and its statics ----------------------------------------------

const LAND_VTABLE: u32 = 0x0102_dcd4;
const CHILD_CELL_VTABLE: u32 = 0x0102_dccc;
const CHILD_CELL_ABSTRACT_VTABLE: u32 = 0x0102_de10;
const DEFAULT_TRIANGLE_LIST: u32 = 0x011c_9ee8;
const DEFAULT_COLORS: u32 = 0x011c_9eec;
const DEFAULT_NORMALS: u32 = 0x011c_9ef0;
const DEFAULT_TEXTURE_COORDINATES: u32 = 0x011c_9ef4;
const DEFAULT_NORMAL_SET: u32 = 0x011c_9ef8;
const STATICS_DEFINED: u32 = 0x011c_9efc;
const LANDS_IN_USE: u32 = 0x011c_9f00;
const DEFAULT_LAND_TEXTURE: u32 = 0x011c_9f04;
const DEFAULT_TEXTURE_SET: u32 = 0x011c_9f08;
const DEFAULT_TEXTURING_PROPERTY: u32 = 0x011c_a000;
const DEFAULT_DIFFUSE_TEXTURE_SETTING: u32 = 0x011c_a004;
const DEFAULT_NORMAL_TEXTURE_SETTING: u32 = 0x011c_9f8c;
const TEXTURE_TILING_SETTING: u32 = 0x011c_9f2c;
const DEFAULT_VERTEX_BLOCKS: u32 = 0x011c_9ed4;
const X_OFFSETS: u32 = 0x011c_9ec4;
const Y_OFFSETS: u32 = 0x011c_9eb4;
const TRIANGLE_STRIP_LIST: u32 = 0x0118_ae90;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEFAULT_COLOR_WORDS: u32 = 0x011a_9be0;

const SOURCE_FILE: u32 = 0x0102_de60;
const GUARD_TAG: u32 = 0x1b;
const GUARD_SIZE: u32 = 4;

const LANDSCAPE_PATH_FORMAT: u32 = 0x0102_de50;
const BLOCK_NAME_FORMAT: u32 = 0x0102_e1c8;
const TILING_WARNING: u32 = 0x0102_de14;
const UNKNOWN_FILE_NAME: u32 = 0x0101_5890;
const LAND_LOAD_FAILED: u32 = 0x0102_e170;
const NO_NORMAL_DATA: u32 = 0x0102_dfe8;

const LARGEST_F32: u32 = 0x0101_6970;
const LOWEST_F32: u32 = 0x0101_5f5c;
const SIXTEEN_F32: u32 = 0x0101_e57c;
const F32_1024: u32 = 0x0102_36e0;
const F32_MINUS_2048: u32 = 0x0102_dcc4;
const F64_ZERO: u32 = 0x0101_2060;
const F64_ONE: u32 = 0x0101_2070;
const F64_HALF: u32 = 0x0101_1588;
const F64_TWO: u32 = 0x0101_1590;
const F64_FOUR: u32 = 0x0101_db80;
const F64_HUNDRED: u32 = 0x0101_7a40;
const F64_127: u32 = 0x0102_dfe0;
const F64_255: u32 = 0x0101_e568;
const F64_1024: u32 = 0x0101_ecb8;
const F64_2048: u32 = 0x0101_6968;

// ---- Callees outside this unit --------------------------------------------

const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
const MEMORY_COPY: u32 = 0x0040_1460;
const MEMORY_SET: u32 = 0x0040_3d30;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const NI_ALLOCATE: u32 = 0x00aa_1070;
const NI_ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const FORMAT_STRING: u32 = 0x0040_6d00;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const SCOPE_GUARD_ENTER: u32 = 0x0040_4eb0;
const SCOPE_GUARD_LEAVE: u32 = 0x0040_4ee0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_LAND: u32 = 0x0118_ac10;
const RTTI_TES_LAND_TEXTURE: u32 = 0x0118_6350;
const NI_POINT3_CONSTRUCT: u32 = 0x0041_6870;
const NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const NI_COLOR_CONSTRUCT: u32 = 0x0041_4430;
const NI_POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const NI_COLOR_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
const TEXTURING_PROPERTY_SET: u32 = 0x0066_b0d0;
const QUEUED_FILE_POINTER_SET: u32 = 0x006f_74f0;
const SMART_POINTER_RELEASE: u32 = 0x0045_cec0;
const SMART_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const TEXTURE_SET_CONSTRUCT: u32 = 0x0059_22e0;
const TEXTURE_SET_SET_PATH: u32 = 0x0059_2cc0;
const LAND_TEXTURE_CONSTRUCT: u32 = 0x0054_0c50;
const LAND_TEXTURE_SET_TEXTURE_SET: u32 = 0x0098_4f60;
const DATA_HANDLER_ADD_TEXTURE_SET: u32 = 0x0051_0130;
const SETTING_GET_STRING: u32 = 0x0040_3df0;
const SETTING_GET_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const TEXTURE_MAP_CONSTRUCT: u32 = 0x00a6_9e00;
const TEXTURING_PROPERTY_CONSTRUCT: u32 = 0x00a6_aa40;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const PROPERTY_SET_MODE: u32 = 0x0043_9360;
const FORM_CONSTRUCT: u32 = 0x0048_3370;
const FORM_DESTRUCT: u32 = 0x0048_3630;
const FORM_BASE_DESTRUCT: u32 = 0x0048_3710;
const FORM_SET_FORM_TYPE: u32 = 0x004f_15a0;
const FORM_LOAD: u32 = 0x0048_5110;
const FORM_LOOKUP_BY_ID: u32 = 0x0048_39c0;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const NI_POINTER_SLOT_CONSTRUCT: u32 = 0x0052_8cb0;
const QUEUED_FILE_POINTER_DESTRUCT: u32 = 0x0044_cbf0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_GET_3D: u32 = 0x0054_5cb0;
const CELL_QUADRANT_TEST: u32 = 0x0054_4590;
const CELL_GET_NODE: u32 = 0x0045_c9a0;
const WORLD_SPACE_HAS_LAND: u32 = 0x0058_6390;
const WORLD_SPACE_FIND_LAND_DATA: u32 = 0x0058_5ee0;
const FILE_GET_TES_FORM: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_GET_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
const FILE_GET_ACTIVE: u32 = 0x0047_1d60;
const FILE_GET_NAME: u32 = 0x0089_1170;
const FILE_GET_THREAD_SAFE_FILE: u32 = 0x0047_39b0;
const FILE_FIND_FORM: u32 = 0x0047_34d0;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const FILE_RECORD_OFFSET: u32 = 0x0046_7bb0;
const SWAP_WORD: u32 = 0x0050_3210;
const LOADING_MENU_VISIBLE: u32 = 0x0070_5e80;
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
const LOADING_MASTER_FILE: u32 = 0x0055_1680;
const NI_POINT3_NORMALIZE: u32 = 0x004a_0c10;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const LAND_DEFAULT_HEIGHT: u32 = 0x0053_a550;
const LAND_HAS_VERTEX_ARRAYS: u32 = 0x0045_cb90;
const LAND_SET_VERTEX_OPACITY: u32 = 0x0053_a8a0;
const LAND_FLUSH_WARNINGS: u32 = 0x0053_a940;
const LAND_QUADRANT_EXTENTS: u32 = 0x0053_f390;
const LAND_BUILD_FOLLOW_UPS: [u32; 3] = [0x0053_bc10, 0x0053_aeb0, 0x0053_9960];
const LAND_BASE_HEIGHT: u32 = 0x0049_db00;
const RENDERER_GET: u32 = 0x0043_c4b0;
const FORM_LOOKUP: u32 = 0x0048_67a0;
const SWAP_BYTES_32: u32 = 0x0040_1080;
const SWAP_BYTES_16: u32 = 0x0040_7a90;
const GEOMETRY_GET_MODEL_DATA: u32 = 0x0043_b4a0;
const GEOMETRY_GET_POSITIONS: u32 = 0x0049_ec60;
const GEOMETRY_GET_NORMALS: u32 = 0x004a_8030;
const GEOMETRY_GET_COLORS: u32 = 0x004a_8050;
const GEOMETRY_GET_DATA: u32 = 0x0054_95f0;
const GEOMETRY_DATA_GET_OWNER: u32 = 0x004a_8a90;
const OWNER_CAN_LOCK_SLOT: u32 = 0x8c;
const GEOMETRY_DATA_BEGIN: u32 = 0x00a6_7360;
const GEOMETRY_DATA_LOCK_POSITIONS: u32 = 0x00a6_75b0;
const GEOMETRY_DATA_LOCK_COLORS: u32 = 0x00a6_7660;
const GEOMETRY_DATA_END: u32 = 0x00a6_73d0;
const LOCK_CONSTRUCT: u32 = 0x0054_0720;
const LOCK_CHECK_INDEX: u32 = 0x0045_34f0;
const NODE_GET_CULLED: u32 = 0x0045_6610;
const NODE_SET_CULLED: u32 = 0x0045_0f90;
const NODE_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xf8;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1c40;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const TRI_STRIPS_VERTEX_COUNT: u32 = 0x0045_6650;
const BOUND_COMPUTE_FROM_DATA: u32 = 0x00a7_ee30;
const GEOMETRY_DATA_MARK_CHANGED: u32 = 0x00a6_7090;
const GEOMETRY_DATA_SET_CONSISTENCY: u32 = 0x00a6_7050;
const GEOMETRY_DATA_SET_KEEP_FLAGS: u32 = 0x0044_10f0;
const GEOMETRY_DATA_SET_COMPRESS_FLAGS: u32 = 0x0044_10d0;
const FACE_GEN_NODE_GET_ANIMATION_DATA: u32 = 0x0066_29f0;
const ANIMATION_DATA_GET_ROOT: u32 = 0x0043_b230;
const ROOT_SET_LOCAL_TRANSLATE: u32 = 0x0043_9680;
const ROOT_SET_WORLD_TRANSLATE_SLOT: u32 = 0xb8;
const OBJECT_SET_NAME: u32 = 0x00a5_b950;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const CELL_MOPP_CREATE: u32 = 0x0062_1f60;
const CELL_MOPP_PREPARE: u32 = 0x0062_1e60;
const GEOMETRY_GET_SCHEDULER: u32 = 0x0040_30b0;
const RENDERER_QUEUE_SLOT: u32 = 0xec;
const RENDERER_AFTER_QUEUE: u32 = 0x00e7_4120;
const VECTOR_DESTRUCT_ITERATOR: u32 = 0x00ec_5fce;
const GRASS_MAP_DESTRUCT: u32 = 0x0054_09b0;
const HAVOK_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const HAVOK_ADD_REFERENCE: u32 = 0x00c9_0510;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x006b_7f20;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const QUEUED_FILE_CONSTRUCT: u32 = 0x00c3_c590;
const LAND_TEXTURE_QUEUE: u32 = 0x0054_1540;
const QUEUE_PRIORITY: u32 = 5;

// ---- Second session: save and Havok data -----------------------------------

const SAVE_REFERENCE_MARKER: u32 = 0x0118_7020;
const RTTI_TES_CHILD_CELL: u32 = 0x0118_ac2c;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const RTTI_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
const SAVE_HEIGHT_ERROR: u32 = 0x0102_e308;

const ADDITIONAL_GEOMETRY_DATA_VTABLE: u32 = 0x0102_e274;
const PACKED_ADDITIONAL_GEOMETRY_DATA_VTABLE: u32 = 0x0102_e1dc;
const ADDITIONAL_GEOMETRY_DATA_RTTI: u32 = 0x011f_4a30;
const PACKED_ADDITIONAL_GEOMETRY_DATA_RTTI: u32 = 0x011f_4aac;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const ADDITIONAL_GEOMETRY_DATA_DESTRUCT: u32 = 0x00a7_3080;
const NI_FREE: u32 = 0x00aa_1460;
const MEMBER_CONSTRUCT: u32 = 0x0054_0830;
const MEMBER_CONSTRUCT_AGAIN: u32 = 0x005e_03d0;
const MEMBER_DESTRUCT: u32 = 0x0054_0800;

const HAVOK_BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const HAVOK_REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e378;
const HAVOK_MOPP_CODE_VTABLE: u32 = 0x0102_e368;
const MOPP_ALLOCATE: u32 = 0x0056_d280;
const MOPP_MEMBER_CONSTRUCT_A: u32 = 0x0062_40d0;
const MOPP_MEMBER_CONSTRUCT_B: u32 = 0x0062_99a0;
const MOPP_ARRAY_SET_SIZE: u32 = 0x0054_0750;
const MOPP_MEMBER_FINISH: u32 = 0x0054_07b0;
const MOPP_ARRAY_DESTRUCT: u32 = 0x0054_08e0;
const HAVOK_MEMORY_ROUTER: u32 = 0x00c8_5750;
const HAVOK_ALLOCATOR_OF_ROUTER: u32 = 0x0044_edb0;

const TABLE_ENTRY: u32 = 0x0045_0b80;
const CELL_PHYSICS_OBJECT: u32 = 0x0045_43c0;
const SLOT_HOLDS_OTHER_THAN: u32 = 0x0052_aa80;
const PHYSICS_OBJECT_ADD_BODY: u32 = 0x0053_80d0;
const SHADOW_SCENE_NODE_REMOVE_OBJECT: u32 = 0x00b5_b1c0;
const OBJECT_FIELD_0X18: u32 = 0x0096_11e0;
const NODE_DETACH_SLOT: u32 = 0xf0;
const BORDER_OWNER_SLOT: u32 = 0xe8;

const SMART_POINTER_GET_OBJECT: u32 = 0x0046_0140;
const CELL_MOPP: u32 = 0x0041_bb10;
const HAVOK_BASE_CONSTRUCT: u32 = 0x004b_5020;

const FORM_TYPE: u32 = 0x0040_1170;
const TYPE_IS_REFERENCE_KIND: u32 = 0x0055_48a0;
const GET_REF_PERSISTS: u32 = 0x0056_53d0;
const FORM_ID_IN_CELL_FILE: u32 = 0x0048_5be0;
const CELL_SAVE_ID: u32 = 0x0054_4210;
const FORM_FLAG_SETTER: u32 = 0x0048_4730;
const CELL_SLOT_REFERENCE_OWNED: u32 = 0x38;
const CELL_SLOT_REFERENCE_CHECK: u32 = 0x3c;
const CELL_SLOT_SAVE_CHECK: u32 = 0x110;
const CHILD_CELL_PARENT_SLOT: u32 = 0;
const CELL_SLOT_MARK: u32 = 0xc8;

const FORM_START: u32 = 0x0048_55a0;
const FORM_CLOSE: u32 = 0x0048_5680;
const FORM_COMPRESS_SAVE_BUFFER: u32 = 0x0048_3d70;
const FORM_ADD_CHUNK_DATA: u32 = 0x0048_5990;
const FORM_ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
const IS_BIG_ENDIAN: u32 = 0x0040_1500;
const LAND_LOAD_FOR_SAVE: u32 = 0x0053_db20;
const LAND_LAYER_OPACITY: u32 = 0x0053_a830;
const INT_ABS: u32 = 0x00ec_7d40;
const FTOL2: u32 = 0x00ec_62c0;

const LOADED_LAND_DATA_CONSTRUCT: u32 = 0x0054_05a0;

// ---- Layout constants ------------------------------------------------------

/// The offset of the `TESChildCell` sub-object in the land.
const CHILD_CELL_OFFSET: u32 = 0x18;
/// The offset of the `pmGrassMap` maps (0x10 bytes each, four).
const GRASS_MAP_OFFSET: u32 = 0x54;
/// Quadrants of a land and the vertices of a quadrant (17 x 17).
const QUADRANTS: u32 = 4;
const QUADRANT_VERTICES: u32 = 0x121;
/// Vertices of a chunk's grid (33 x 33).
const CHUNK_VERTICES: usize = 0x441;

/// The four-character tag of a land chunk as the record reader compares it.
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}

const CHUNK_DATA: u32 = tag(b"DATA");
const CHUNK_HEIGHTS: u32 = tag(b"VHGT");
const CHUNK_NORMALS: u32 = tag(b"VNML");
const CHUNK_COLORS: u32 = tag(b"VCLR");
const CHUNK_MOPP: u32 = tag(b"MPCD");
const CHUNK_BASE_TEXTURE: u32 = tag(b"BTXT");
const CHUNK_ADDITIONAL_TEXTURE: u32 = tag(b"ATXT");
const CHUNK_VERTEX_TEXTURE: u32 = tag(b"VTXT");

/// The land's flag bits.
const FLAG_HEIGHTS: u32 = 0x1;
const FLAG_COLORS: u32 = 0x2;
const FLAG_TEXTURES: u32 = 0x4;
const FLAG_LOADED: u32 = 0x8;
const FLAG_EDITED: u32 = 0x10;
const FLAG_FROM_WORLD_SPACE: u32 = 0x400;
const FLAG_MOPP_BUILT: u32 = 0x800;

// ---- Helpers ---------------------------------------------------------------

/// The land's `pLoadedData`.
fn loaded_data(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(TESObjectLAND::pLoadedData.off))
}

/// Element `index` of an array of pointers.
fn element(e: &Engine, array: u32, index: u32) -> u32 {
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

/// Reads `count` words at `at`.
fn read_words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
    (0..count)
        .map(|i| e.mem.u32(at.wrapping_add(4 * i)))
        .collect()
}

/// Writes `words` at `at`.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
fn write_words(e: &mut Engine, at: u32, words: &[u32]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at.wrapping_add(4 * i as u32), *word);
    }
}

/// Copies `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    let words = read_words(e, from, count);
    write_words(e, to, &words);
}

/// Runs a constructor of a vector type on a temporary of `size` bytes and returns the words of the
/// value it returns a pointer to.
fn construct_words(e: &mut Engine, construct: u32, size: u32, arguments: &[u32]) -> Vec<u32> {
    e.with_stack(size, |e, temporary| {
        let mut words = vec![temporary.addr()];
        words.extend_from_slice(arguments);
        let result = e.call(construct, &words).u32();
        read_words(e, result, size / 4)
    })
}

fn ni_point3(e: &mut Engine, x: f32, y: f32, z: f32) -> Vec<u32> {
    construct_words(e, NI_POINT3_CONSTRUCT, 12, &args![x, y, z])
}

fn ni_point2(e: &mut Engine, x: f32, y: f32) -> Vec<u32> {
    construct_words(e, NI_POINT2_CONSTRUCT, 8, &args![x, y])
}

fn ni_color(e: &mut Engine, r: f32, g: f32, b: f32, a: f32) -> Vec<u32> {
    construct_words(e, NI_COLOR_CONSTRUCT, 16, &args![r, g, b, a])
}

/// The allocation-tag scope guard the loaders run under.
fn scoped<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(GUARD_SIZE, |e, guard| {
        e.call(
            SCOPE_GUARD_ENTER,
            &args![guard, GUARD_TAG, 1u32, SOURCE_FILE, line],
        );
        let result = body(e);
        e.call(SCOPE_GUARD_LEAVE, &args![guard]);
        result
    })
}

/// A vector of `count` elements built by the vector constructor iterator.
fn allocate_vector(
    e: &mut Engine,
    size: u32,
    element_size: u32,
    count: u32,
    construct: u32,
) -> u32 {
    let memory = e.call(ALLOCATE, &args![size]).u32();
    if memory != 0 {
        e.call(
            VECTOR_CONSTRUCT,
            &args![memory, element_size, count, construct],
        );
    }
    memory
}

/// A `__RTDynamicCast` from `TESForm`.
fn form_cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, RTTI_TES_FORM, target, 0u32],
    )
    .u32()
}

/// The cell coordinates of the land `(x, y)`, evaluated y first as the message calls do.
fn cell_coordinates(e: &mut Engine, this: u32) -> (i32, i32) {
    let y = typed_call!(FAMILY, 0x0053_4010, fn_00534010(e, this));
    let x = typed_call!(FAMILY, 0x0053_3fd0, fn_00533fd0(e, this));
    (x, y)
}

// ---- Constructor, destructors and statics ---------------------------------

// Typed from 00533120
/// `TESObjectLAND::TESObjectLAND` (Xbox PDB): builds the form and the `TESChildCell` part, stores
/// the two vtables, constructs the queued textures slot, defines the statics when no land has yet,
/// clears the flags, the cell and the loaded data, sets the form type to 0x42 and counts the land
/// in `iLANDsinuse`. Returns `this`.
pub fn tes_object_land_tes_object_land(e: &mut Engine, this: u32) -> u32 {
    e.call(FORM_CONSTRUCT, &args![this]);
    typed_call!(
        FAMILY,
        0x0053_3240,
        fn_00533240(e, this.wrapping_add(CHILD_CELL_OFFSET))
    );
    e.mem.set_u32(this, LAND_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(CHILD_CELL_OFFSET), CHILD_CELL_VTABLE);
    e.call(
        NI_POINTER_SLOT_CONSTRUCT,
        &args![this.wrapping_add(TESObjectLAND::spQueuedTextures.off), 0u32],
    );
    if e.global::<u8>(STATICS_DEFINED) == 0 {
        typed_call!(FAMILY, 0x0053_3420, tes_object_land_initialize_statics(e));
    }
    e.call(
        MEMORY_SET,
        &args![this.wrapping_add(TESObjectLAND::Data.off), 0u32, 4u32],
    );
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pParentCell.off), 0);
    e.call(FORM_SET_FORM_TYPE, &args![this, 0x42u32]);
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pLoadedData.off), 0);
    let in_use = e.global::<u32>(LANDS_IN_USE).wrapping_add(1);
    e.set_global(LANDS_IN_USE, in_use);
    this
}

// Typed from 005331f0
/// `TESChildCell::GetSaveParentCell` for a land (slot 0 of the vtable `0102dccc`; `this` is the
/// `TESChildCell` part at +0x18): the land's parent cell.
pub fn fn_005331f0(e: &mut Engine, this: u32) -> u32 {
    let land = this.wrapping_sub(CHILD_CELL_OFFSET);
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, land))
}

// Typed from 00533210
/// `TESObjectLAND::__vecDelDtor` (Xbox PDB, "scalar deleting destructor", slot 0x10): runs the
/// destructor and frees the land when bit 0 of `flags` is set. Returns `this`.
pub fn tes_object_land_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_3260, tes_object_land_destructor(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 00533240
/// `TESChildCell::TESChildCell`: stores the vtable of the abstract class. Returns `this`.
pub fn fn_00533240(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, CHILD_CELL_ABSTRACT_VTABLE);
    this
}

// Typed from 00533260
/// `TESObjectLAND::~TESObjectLAND` (Xbox PDB): resets the vtables, unloads the vertices, and when
/// this was the last land frees the shared blocks, clears `bStaticsDefined`, releases the default
/// texturing property and deletes the default land texture and texture set. Then destroys the
/// queued textures slot and the form.
pub fn tes_object_land_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, LAND_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(CHILD_CELL_OFFSET), CHILD_CELL_VTABLE);
    typed_call!(
        FAMILY,
        0x0053_6d80,
        tes_object_land_un_load_vertices(e, this)
    );
    let in_use = e.global::<u32>(LANDS_IN_USE).wrapping_sub(1);
    e.set_global(LANDS_IN_USE, in_use);
    if in_use == 0 {
        for block in [
            DEFAULT_TRIANGLE_LIST,
            DEFAULT_COLORS,
            DEFAULT_NORMALS,
            DEFAULT_TEXTURE_COORDINATES,
            DEFAULT_NORMAL_SET,
        ] {
            let memory = e.global::<u32>(block);
            e.call(DEALLOCATE, &args![memory]);
        }
        for quadrant in 0..QUADRANTS {
            let memory = e.global::<u32>(DEFAULT_VERTEX_BLOCKS + 4 * quadrant);
            e.call(DEALLOCATE, &args![memory]);
        }
        e.set_global(STATICS_DEFINED, 0u8);
        e.call(
            TEXTURING_PROPERTY_SET,
            &args![DEFAULT_TEXTURING_PROPERTY, 0u32],
        );
        for slot in [DEFAULT_LAND_TEXTURE, DEFAULT_TEXTURE_SET] {
            let object = e.global::<u32>(slot);
            if object != 0 {
                e.vcall(object, 0x10, &args![1u32]);
            }
            e.set_global(slot, 0u32);
        }
    }
    e.call(FORM_BASE_DESTRUCT, &args![this]);
    e.call(
        QUEUED_FILE_POINTER_DESTRUCT,
        &args![this.wrapping_add(TESObjectLAND::spQueuedTextures.off)],
    );
    e.call(FORM_DESTRUCT, &args![this]);
}

// Typed from 00533420
/// `TESObjectLAND::InitializeStatics` (Xbox PDB): builds what all lands share.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
pub fn tes_object_land_initialize_statics(e: &mut Engine) {
    scoped(e, 0xc6, |e| {
        // The default texture set and its two texture paths.
        let memory = e.call(NI_ALLOCATE_OBJECT, &args![0xa0u32]).u32();
        let texture_set = if memory == 0 {
            0
        } else {
            e.call(TEXTURE_SET_CONSTRUCT, &args![memory]).u32()
        };
        e.set_global(DEFAULT_TEXTURE_SET, texture_set);
        e.with_stack(0x104, |e, path| {
            for (index, setting) in [
                (0u32, DEFAULT_DIFFUSE_TEXTURE_SETTING),
                (1u32, DEFAULT_NORMAL_TEXTURE_SETTING),
            ] {
                let name = e.call(SETTING_GET_STRING, &args![setting]).u32();
                e.call(
                    FORMAT_STRING,
                    &args![path, 0x104u32, LANDSCAPE_PATH_FORMAT, name],
                );
                let texture_set = e.global::<u32>(DEFAULT_TEXTURE_SET);
                e.call(TEXTURE_SET_SET_PATH, &args![texture_set, index, path]);
            }
        });
        let texture_set = e.global::<u32>(DEFAULT_TEXTURE_SET);
        let handler = e.global::<u32>(DATA_HANDLER);
        let word = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, handler));
        e.call(DATA_HANDLER_ADD_TEXTURE_SET, &args![word, texture_set]);

        // The default land texture.
        let memory = e.call(ALLOCATE, &args![0x28u32]).u32();
        let land_texture = if memory == 0 {
            0
        } else {
            e.call(LAND_TEXTURE_CONSTRUCT, &args![memory]).u32()
        };
        e.set_global(DEFAULT_LAND_TEXTURE, land_texture);
        let texture_set = e.global::<u32>(DEFAULT_TEXTURE_SET);
        e.call(
            LAND_TEXTURE_SET_TEXTURE_SET,
            &args![land_texture, texture_set],
        );

        // The diffuse texture of the set (slot 0x90 of the base at +0x30) goes into a smart
        // pointer that lives until the end of the function.
        let diffuse = e.mem.alloc(4);
        e.call(SMART_POINTER_CONSTRUCT, &args![diffuse, 0u32]);
        let texture_set = e.global::<u32>(DEFAULT_TEXTURE_SET);
        e.vcall(texture_set + 0x30, 0x90, &args![0u32, diffuse]);
        let memory = e.call(ALLOCATE, &args![0x10u32]).u32();
        let map = if memory == 0 {
            0
        } else {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, diffuse));
            e.call(
                TEXTURE_MAP_CONSTRUCT,
                &args![memory, texture, 0u32, 3u32, 5u32, 0u32],
            )
            .u32()
        };
        let memory = e.call(NI_ALLOCATE_OBJECT, &args![0x30u32]).u32();
        let property = if memory == 0 {
            0
        } else {
            e.call(TEXTURING_PROPERTY_CONSTRUCT, &args![memory]).u32()
        };
        e.call(
            TEXTURING_PROPERTY_SET,
            &args![DEFAULT_TEXTURING_PROPERTY, property],
        );
        let property = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, DEFAULT_TEXTURING_PROPERTY)
        );
        typed_call!(FAMILY, 0x0053_3fb0, fn_00533fb0(e, property, 2u16));
        let property = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, DEFAULT_TEXTURING_PROPERTY)
        );
        typed_call!(FAMILY, 0x0053_3f40, fn_00533f40(e, property, map));

        // The triangle list of a quadrant: 16 x 16 cells, six indices each.
        let triangles = e.call(ALLOCATE, &args![0xc00u32]).u32();
        e.set_global(DEFAULT_TRIANGLE_LIST, triangles);
        let mut count = 0u32;
        for row in 0..16u32 {
            for column in 0..16u32 {
                let next = (row + 1) * 17;
                let current = row * 17;
                let indices = if row % 2 == column % 2 {
                    [
                        next + column + 1,
                        next + column,
                        current + column,
                        current + column,
                        current + column + 1,
                        next + column + 1,
                    ]
                } else {
                    [
                        next + column,
                        current + column,
                        current + column + 1,
                        current + column + 1,
                        next + column + 1,
                        next + column,
                    ]
                };
                for index in indices {
                    e.mem
                        .set_u16(triangles.wrapping_add(2 * count), index as u16);
                    count += 1;
                }
            }
        }

        // The texture coordinate scale.
        let setting = e
            .call(SETTING_GET_FLOAT_ADDRESS, &args![TEXTURE_TILING_SETTING])
            .u32();
        let mut tiling = e.mem.f32(setting);
        let zero: f64 = e.global(F64_ZERO);
        if f64::from(tiling) == zero {
            e.call(LOG_MESSAGE, &args![TILING_WARNING]);
            tiling = e.global(SIXTEEN_F32);
        }
        let four: f64 = e.global(F64_FOUR);
        let scale = native::to_float(four / f64::from(tiling));

        // The blocks of 0x121 colours, normals, flags and coordinates.
        let colors = allocate_vector(
            e,
            0x1210,
            0x10,
            QUADRANT_VERTICES,
            NI_COLOR_DEFAULT_CONSTRUCT,
        );
        e.set_global(DEFAULT_COLORS, colors);
        let normals = allocate_vector(e, 0xd8c, 12, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
        e.set_global(DEFAULT_NORMALS, normals);
        let flags = e.call(ALLOCATE, &args![0x121u32]).u32();
        e.set_global(DEFAULT_NORMAL_SET, flags);
        let coordinates =
            allocate_vector(e, 0x908, 8, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
        e.set_global(DEFAULT_TEXTURE_COORDINATES, coordinates);
        let mut index = 0u32;
        for row in 0..17u32 {
            for column in 0..17u32 {
                let color = ni_color(e, 1.0, 1.0, 1.0, 0.0);
                write_words(e, colors.wrapping_add(0x10 * index), &color);
                let normal = ni_point3(e, 0.0, 0.0, 1.0);
                write_words(e, normals.wrapping_add(12 * index), &normal);
                e.mem.set_u8(flags.wrapping_add(index), 1);
                let u = native::to_float(f64::from(column) / f64::from(scale));
                let v = native::to_float(f64::from(row) / f64::from(scale));
                let coordinate = ni_point2(e, u, v);
                write_words(e, coordinates.wrapping_add(8 * index), &coordinate);
                index += 1;
            }
        }

        // The offsets of the four quadrants and the default vertex blocks.
        for quadrant in 0..QUADRANTS {
            let x = ((quadrant % 2) << 11) as i32 - 0x800;
            e.set_global(X_OFFSETS + 4 * quadrant, x as f32);
            let y = ((quadrant / 2) << 11) as i32 - 0x800;
            e.set_global(Y_OFFSETS + 4 * quadrant, y as f32);
        }
        for quadrant in 0..QUADRANTS {
            let block =
                allocate_vector(e, 0xd8c, 12, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
            e.set_global(DEFAULT_VERTEX_BLOCKS + 4 * quadrant, block);
            let mut index = 0u32;
            for row in 0..17u32 {
                for column in 0..17u32 {
                    let z: f32 = e.global(F32_MINUS_2048);
                    let y_offset: f32 = e.global(Y_OFFSETS + 4 * quadrant);
                    let y = ((row << 7) as f32) + y_offset;
                    let x_offset: f32 = e.global(X_OFFSETS + 4 * quadrant);
                    let x = ((column << 7) as f32) + x_offset;
                    let point = ni_point3(e, x, y, z);
                    write_words(e, block.wrapping_add(12 * index), &point);
                    index += 1;
                }
            }
        }
        e.set_global(STATICS_DEFINED, 1u8);
        e.call(SMART_POINTER_RELEASE, &args![diffuse]);
        e.mem.free(diffuse);
    })
}

// Typed from 00533f40
/// Sets the map at slot 0 of the texturing property's table (`this + 0x1c`): when it differs from
/// the current one, deletes the current map (virtual destructor, slot 0) and stores the new one.
pub fn fn_00533f40(e: &mut Engine, this: u32, map: u32) {
    let table = this.wrapping_add(0x1c);
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, table, 0u32)
    );
    let current = e.mem.u32(slot);
    if map != current {
        if current != 0 {
            e.vcall(current, 0, &args![1u32]);
        }
        e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), map);
            e.call(ARRAY_SET_AT, &args![table, 0u32, value]);
        });
    }
}

// Typed from 00533fb0
/// Sets the 16-bit `value` of a texturing property through `00439360(value, 0xe, 1)`.
pub fn fn_00533fb0(e: &mut Engine, this: u32, value: u16) {
    e.call(PROPERTY_SET_MODE, &args![this, value as u32, 0xeu32, 1u32]);
}

// ---- Cell accessors and flags ---------------------------------------------

// Typed from 00533fd0
/// The land's cell X: from the loaded data when there is any, else from the parent cell, else 0.
pub fn fn_00533fd0(e: &mut Engine, this: u32) -> i32 {
    let data = loaded_data(e, this);
    if data != 0 {
        return e.mem.i32(data.wrapping_add(LoadedLandData::iCellX.off));
    }
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if cell == 0 {
        return 0;
    }
    e.call(CELL_GET_DATA_X, &args![cell]).i32()
}

// Typed from 00534010
/// The land's cell Y, like [`fn_00533fd0`].
pub fn fn_00534010(e: &mut Engine, this: u32) -> i32 {
    let data = loaded_data(e, this);
    if data != 0 {
        return e.mem.i32(data.wrapping_add(LoadedLandData::iCellY.off));
    }
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if cell == 0 {
        return 0;
    }
    e.call(CELL_GET_DATA_Y, &args![cell]).i32()
}

// Typed from 00534050
/// The world X of the land's cell corner: the cell X times 4096, returned in `ST0` (the `FILD` of
/// an integer, so an exact `f64`).
pub fn fn_00534050(e: &mut Engine, this: u32) -> f64 {
    let x = typed_call!(FAMILY, 0x0053_3fd0, fn_00533fd0(e, this));
    f64::from(x.wrapping_shl(12))
}

// Typed from 00534080
/// The world Y of the land's cell corner, like [`fn_00534050`].
pub fn fn_00534080(e: &mut Engine, this: u32) -> f64 {
    let y = typed_call!(FAMILY, 0x0053_4010, fn_00534010(e, this));
    f64::from(y.wrapping_shl(12))
}

// Typed from 005340b0
/// The world space of the parent cell, or null without a cell.
pub fn fn_005340b0(e: &mut Engine, this: u32) -> u32 {
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if cell == 0 {
        return 0;
    }
    e.call(CELL_GET_WORLD_SPACE, &args![cell]).u32()
}

// Typed from 005340e0
/// `TESObjectLAND::SetCell` (Xbox PDB): stores the parent cell; for a cell whose world space has
/// land data (`00586390(0)`) sets flag 0x400 (the data comes from the world space's land file),
/// otherwise clears it.
pub fn tes_object_land_set_cell(e: &mut Engine, this: u32, cell: u32) {
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pParentCell.off), cell);
    if cell == 0 {
        return;
    }
    let world_space = e.call(CELL_GET_WORLD_SPACE, &args![cell]).u32();
    if world_space != 0
        && e.call(WORLD_SPACE_HAS_LAND, &args![world_space, 0u32])
            .u32()
            != 0
    {
        typed_call!(FAMILY, 0x0053_4160, fn_00534160(e, this, true));
        return;
    }
    typed_call!(FAMILY, 0x0053_4160, fn_00534160(e, this, false));
}

/// Sets or clears `bit` in the land's flags.
fn set_flag(e: &mut Engine, this: u32, bit: u32, on: bool) {
    let flags = e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off));
    let flags = if on { flags | bit } else { flags & !bit };
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::Data.off), flags);
}

fn flag(e: &Engine, this: u32, bit: u32) -> bool {
    e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & bit != 0
}

// Typed from 00534140
/// Whether the land's data comes from the world space's land file (flag 0x400).
pub fn fn_00534140(e: &mut Engine, this: u32) -> bool {
    flag(e, this, FLAG_FROM_WORLD_SPACE)
}

// Typed from 00534160
/// Sets or clears flag 0x400.
pub fn fn_00534160(e: &mut Engine, this: u32, on: bool) {
    set_flag(e, this, FLAG_FROM_WORLD_SPACE, on);
}

// Typed from 005341a0
/// Sets or clears flag 0x800 (the Havok MOPP code was built).
pub fn fn_005341a0(e: &mut Engine, this: u32, on: bool) {
    set_flag(e, this, FLAG_MOPP_BUILT, on);
}

// Typed from 005341e0
/// Whether flag 0x10 is set.
pub fn fn_005341e0(e: &mut Engine, this: u32) -> bool {
    flag(e, this, FLAG_EDITED)
}

// Typed from 00534200
/// Sets or clears flag 0x10.
pub fn fn_00534200(e: &mut Engine, this: u32, on: bool) {
    set_flag(e, this, FLAG_EDITED, on);
}

// ---- Vertex, normal and colour readers --------------------------------------

/// The default `NiPoint3` of a reader written to `out`.
fn write_point3(e: &mut Engine, out: u32, x: f32, y: f32, z: f32) {
    let point = ni_point3(e, x, y, z);
    write_words(e, out, &point);
}

/// The default colour of the colour reader: the four floats at `011a9be0`.
fn write_default_color(e: &mut Engine, out: u32) {
    copy_words(e, DEFAULT_COLOR_WORDS, out, 4);
}

/// The vertex arrays exist (`0045cb90`: loaded data with `ppVertices`).
fn has_vertex_arrays(e: &mut Engine, this: u32) -> bool {
    e.call(LAND_HAS_VERTEX_ARRAYS, &args![this]).bool()
}

// Typed from 00534240
/// Reads the position of vertex `index` of quadrant `block` into `out` (an `NiPoint3`), adding the
/// land's base height to Z.
pub fn fn_00534240(e: &mut Engine, this: u32, block: u32, index: i32, out: u32) {
    if !has_vertex_arrays(e, this) {
        let height = e.call(LAND_DEFAULT_HEIGHT, &args![this]).f32();
        let point = ni_point3(e, 0.0, 0.0, height);
        write_words(e, out, &point);
        return;
    }
    let data = loaded_data(e, this);
    let offset = (index as u32).wrapping_mul(12);
    let vertices = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
    let direct = if vertices == 0 {
        0
    } else {
        element(e, vertices, block)
    };
    if direct != 0 {
        copy_words(e, direct.wrapping_add(offset), out, 3);
    } else {
        let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
        let mesh = if meshes == 0 {
            0
        } else {
            element(e, meshes, block)
        };
        if mesh != 0 {
            let geometry = e.call(GEOMETRY_GET_MODEL_DATA, &args![mesh, 0u32]).u32();
            let positions = e.call(GEOMETRY_GET_POSITIONS, &args![geometry]).u32();
            copy_words(e, positions.wrapping_add(offset), out, 3);
        } else {
            let height = e.call(LAND_DEFAULT_HEIGHT, &args![this]).f32();
            let point = ni_point3(e, 0.0, 0.0, height);
            write_words(e, out, &point);
        }
    }
    let base_height = e
        .mem
        .f32(data.wrapping_add(LoadedLandData::fBaseHeight.off));
    let z = e.mem.f32(out.wrapping_add(8));
    e.mem.set_f32(out.wrapping_add(8), z + base_height);
}

// Typed from 00534390
/// Reads the normal of vertex `index` of quadrant `block` into `out`: from `ppNormals`, else from
/// the normal array of the quadrant's mesh geometry, else (when the geometry has no normal stream)
/// locks the geometry data and reads the packed vertex through [`fn_00534570`].
pub fn fn_00534390(e: &mut Engine, this: u32, block: u32, index: i32, out: u32) {
    if !has_vertex_arrays(e, this) {
        write_point3(e, out, 0.0, 0.0, 1.0);
        return;
    }
    let data = loaded_data(e, this);
    let offset = (index as u32).wrapping_mul(12);
    let mut found = false;
    let normals = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
    let direct = if normals == 0 {
        0
    } else {
        element(e, normals, block)
    };
    if direct != 0 {
        copy_words(e, direct.wrapping_add(offset), out, 3);
        found = true;
    } else {
        let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
        let mesh = if meshes == 0 {
            0
        } else {
            element(e, meshes, block)
        };
        if mesh != 0 {
            let geometry = e.call(GEOMETRY_GET_MODEL_DATA, &args![mesh, 0u32]).u32();
            if e.call(GEOMETRY_GET_NORMALS, &args![geometry]).u32() != 0 {
                let normals = e.call(GEOMETRY_GET_NORMALS, &args![geometry]).u32();
                copy_words(e, normals.wrapping_add(offset), out, 3);
                found = true;
            } else {
                let geometry_data = e.call(GEOMETRY_GET_DATA, &args![geometry]).u32();
                found = e.with_stack(12, |e, lock| {
                    typed_call!(FAMILY, 0x0053_4550, fn_00534550(e, lock.addr()));
                    let owner = e.call(GEOMETRY_DATA_GET_OWNER, &args![geometry_data]).u32();
                    if owner != 0
                        && e.vcall(owner, OWNER_CAN_LOCK_SLOT, &[]).bool()
                        && e.call(GEOMETRY_DATA_BEGIN, &args![geometry_data, 1u32])
                            .bool()
                    {
                        e.call(GEOMETRY_DATA_LOCK_POSITIONS, &args![geometry_data, lock]);
                        typed_call!(FAMILY, 0x0053_4570, fn_00534570(e, lock.addr(), index, out));
                        e.call(GEOMETRY_DATA_END, &args![geometry_data]);
                        true
                    } else {
                        false
                    }
                });
            }
        }
    }
    if !found {
        write_point3(e, out, 0.0, 0.0, 1.0);
    }
}

// Typed from 00534550
/// Constructs a vertex lock (`{base, stride, packed}` zeroed) and returns it.
pub fn fn_00534550(e: &mut Engine, this: u32) -> u32 {
    e.call(LOCK_CONSTRUCT, &args![this]);
    this
}

// Typed from 00534570
/// Copies the three floats of vertex `index` of a locked vertex stream (`this` = `{base, stride,
/// packed}`) into `out`.
pub fn fn_00534570(e: &mut Engine, this: u32, index: i32, out: u32) {
    e.call(LOCK_CHECK_INDEX, &args![this, index]);
    let base = e.mem.u32(this);
    let stride = e.mem.u32(this.wrapping_add(4));
    let vertex = (index as u32).wrapping_mul(stride).wrapping_add(base);
    copy_words(e, vertex, out, 3);
}

// Typed from 005345c0
/// Reads the colour of vertex `index` of quadrant `block` into `out` (an `NiColorA`): from
/// `ppColorsA`, else from the colour array of the quadrant's mesh geometry, else from its locked
/// colour stream through [`fn_00534780`].
pub fn fn_005345c0(e: &mut Engine, this: u32, block: u32, index: i32, out: u32) {
    if !has_vertex_arrays(e, this) {
        write_default_color(e, out);
        return;
    }
    let data = loaded_data(e, this);
    let mut found = false;
    let colors = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
    let direct = if colors == 0 {
        0
    } else {
        element(e, colors, block)
    };
    if direct != 0 {
        copy_words(e, direct.wrapping_add((index as u32) << 4), out, 4);
        found = true;
    } else {
        let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
        let mesh = if meshes == 0 {
            0
        } else {
            element(e, meshes, block)
        };
        if mesh != 0 {
            let geometry = e.call(GEOMETRY_GET_MODEL_DATA, &args![mesh, 0u32]).u32();
            if e.call(GEOMETRY_GET_NORMALS, &args![geometry]).u32() != 0 {
                let colors = e.call(GEOMETRY_GET_COLORS, &args![geometry]).u32();
                copy_words(e, colors.wrapping_add((index as u32) << 4), out, 4);
                found = true;
            } else {
                let geometry_data = e.call(GEOMETRY_GET_DATA, &args![geometry]).u32();
                found = e.with_stack(12, |e, lock| {
                    typed_call!(FAMILY, 0x0053_4550, fn_00534550(e, lock.addr()));
                    let owner = e.call(GEOMETRY_DATA_GET_OWNER, &args![geometry_data]).u32();
                    if owner != 0
                        && e.vcall(owner, OWNER_CAN_LOCK_SLOT, &[]).bool()
                        && e.call(GEOMETRY_DATA_BEGIN, &args![geometry_data, 1u32])
                            .bool()
                    {
                        e.call(GEOMETRY_DATA_LOCK_COLORS, &args![geometry_data, lock]);
                        typed_call!(FAMILY, 0x0053_4780, fn_00534780(e, lock.addr(), index, out));
                        e.call(GEOMETRY_DATA_END, &args![geometry_data]);
                        true
                    } else {
                        false
                    }
                });
            }
        }
    }
    if !found {
        write_default_color(e, out);
    }
}

// Typed from 00534780
/// Reads the colour of vertex `index` of a locked colour stream (`this` = `{base, stride,
/// packed}`) into `out`. A packed stream holds one 32-bit `0xAARRGGBB` word per vertex, which
/// becomes `(r, g, b, a) / 255`; otherwise the four floats are copied.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
pub fn fn_00534780(e: &mut Engine, this: u32, index: i32, out: u32) {
    e.call(LOCK_CHECK_INDEX, &args![this, index]);
    let base = e.mem.u32(this);
    let stride = e.mem.u32(this.wrapping_add(4));
    let vertex = (index as u32).wrapping_mul(stride).wrapping_add(base);
    if e.mem.u8(this.wrapping_add(8)) != 0 {
        let word = e.mem.u32(vertex);
        let red = (word >> 16) & 0xff;
        let green = (word >> 8) & 0xff;
        let blue = word & 0xff;
        let alpha = (word >> 24) & 0xff;
        let divisor: f64 = e.global(F64_255);
        for (i, channel) in [red, green, blue, alpha].into_iter().enumerate() {
            e.mem.set_f32(
                out.wrapping_add(4 * i as u32),
                native::to_float(f64::from(channel) / divisor),
            );
        }
    } else {
        copy_words(e, vertex, out, 4);
    }
}

// Typed from 00534880
/// Looks the form `id` up (`004867a0(0, id)`) and casts it to `TESObjectLAND`; the first stack
/// word is not read.
pub fn fn_00534880(e: &mut Engine, this: u32, _unused_1: u32, id: u32) -> u32 {
    let form = e.call(FORM_LOOKUP, &args![this, 0u32, id]).u32();
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, RTTI_TES_FORM, RTTI_TES_OBJECT_LAND, 0u32],
    )
    .u32()
}

// Typed from 005348c0
/// Copies another land's data into this one.
pub fn fn_005348c0(e: &mut Engine, this: u32, form: u32) {
    let source = form_cast(e, form, RTTI_TES_OBJECT_LAND);
    if source == 0 {
        return;
    }
    let was_loaded = typed_call!(FAMILY, 0x0053_94a0, fn_005394a0(e, source));
    if !was_loaded {
        typed_call!(
            FAMILY,
            0x0053_5b90,
            tes_object_land_load_vertices(e, source, false)
        );
    }
    let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, source));
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pParentCell.off), cell);
    typed_call!(FAMILY, 0x0053_9500, fn_00539500(e, this, source));
    let to = loaded_data(e, this);
    let from = loaded_data(e, source);
    for quadrant in 0..QUADRANTS {
        for (field, size) in [
            (LoadedLandData::ppVertices.off, 0xd8cu32),
            (LoadedLandData::ppNormals.off, 0xd8c),
            (LoadedLandData::ppColorsA.off, 0x1210),
            (LoadedLandData::ppNormalsSet.off, 0x121),
        ] {
            let destination = e.mem.u32(to.wrapping_add(field));
            let source_block = e.mem.u32(from.wrapping_add(field));
            let destination = e.mem.u32(destination.wrapping_add(4 * quadrant));
            let source_block = e.mem.u32(source_block.wrapping_add(4 * quadrant));
            e.call(MEMORY_COPY, &args![destination, source_block, size]);
        }
        let destination = e
            .mem
            .u32(to.wrapping_add(LoadedLandData::ppPercentArrays.off + 4 * quadrant));
        let source_block = e
            .mem
            .u32(from.wrapping_add(LoadedLandData::ppPercentArrays.off + 4 * quadrant));
        let destination = e.mem.u32(destination);
        let source_block = e.mem.u32(source_block);
        e.call(MEMORY_COPY, &args![destination, source_block, 0x2420u32]);
        let destination = e
            .mem
            .u32(to.wrapping_add(LoadedLandData::pQuadTextureArray.off + 4 * quadrant));
        let source_block = e
            .mem
            .u32(from.wrapping_add(LoadedLandData::pQuadTextureArray.off + 4 * quadrant));
        e.call(MEMORY_COPY, &args![destination, source_block, 0x18u32]);
        let base_texture = e
            .mem
            .u32(from.wrapping_add(LoadedLandData::pDefQuadTexture.off + 4 * quadrant));
        e.mem.set_u32(
            to.wrapping_add(LoadedLandData::pDefQuadTexture.off + 4 * quadrant),
            base_texture,
        );
    }
    e.call(
        MEMORY_COPY,
        &args![
            this.wrapping_add(TESObjectLAND::Data.off),
            source.wrapping_add(TESObjectLAND::Data.off),
            4u32
        ],
    );
    e.call(
        MEMORY_COPY,
        &args![
            to.wrapping_add(LoadedLandData::HeightExtentsMin.off),
            from.wrapping_add(LoadedLandData::HeightExtentsMin.off),
            8u32
        ],
    );
    if !was_loaded {
        typed_call!(
            FAMILY,
            0x0053_6d80,
            tes_object_land_un_load_vertices(e, source)
        );
    }
    typed_call!(FAMILY, 0x0053_94c0, fn_005394c0(e, this, true));
}

// ---- Chunk readers shared by Load and LoadVerticesIntoArrays ---------------

/// The messages the texture chunks log.
struct TextureMessages {
    clamped_layer: u32,
    missing_additional: u32,
    missing_base: u32,
    unrecognized_data: u32,
}

const MASTER_FILE_MESSAGES: TextureMessages = TextureMessages {
    clamped_layer: 0x0102_df48,
    missing_additional: 0x0102_def0,
    missing_base: 0x0102_df90,
    unrecognized_data: 0x0102_dea0,
};

const CELL_MESSAGES: TextureMessages = TextureMessages {
    clamped_layer: 0x0102_e0dc,
    missing_additional: 0x0102_e088,
    missing_base: 0x0102_e120,
    unrecognized_data: 0x0102_e038,
};

/// The state the chunk loop of a loader keeps.
struct ChunkState {
    warned: bool,
    quadrant: i32,
    layer: i32,
}

impl ChunkState {
    fn new() -> Self {
        ChunkState {
            warned: false,
            quadrant: -1,
            layer: -1,
        }
    }
}

fn file_needs_swap(e: &mut Engine, file: u32) -> bool {
    e.call(FILE_NEEDS_SWAP, &args![file]).bool()
}

/// The first index of quadrant `quadrant`'s 17 x 17 block in a 33 x 33 chunk grid, and the grid
/// index of its vertex `k`.
fn quadrant_origin(quadrant: u32) -> u32 {
    (quadrant / 2) * 0x10 * 0x21 + (quadrant % 2) * 0x10
}

fn grid_index(origin: u32, k: u32) -> u32 {
    (k / 0x11) * 0x21 + origin + k % 0x11
}

/// The `VHGT` chunk at `buffer`.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
fn read_height_chunk(e: &mut Engine, this: u32, buffer: u32) {
    let data = loaded_data(e, this);
    let float_max: f32 = e.global(LARGEST_F32);
    let negative_float_max: f32 = e.global(LOWEST_F32);
    let extents = ni_point2(e, float_max, negative_float_max);
    e.mem.set_u32(
        data.wrapping_add(LoadedLandData::HeightExtentsMin.off),
        extents[0],
    );
    e.mem.set_u32(
        data.wrapping_add(LoadedLandData::HeightExtentsMax.off),
        extents[1],
    );
    let mut offset = e.mem.f32(buffer);
    let mut heights = vec![0f32; CHUNK_VERTICES];
    for i in 0..CHUNK_VERTICES {
        let step = e.mem.i8(buffer.wrapping_add(4).wrapping_add(i as u32));
        heights[i] = f32::from(step) + offset;
        offset = if (i + 1) % 0x21 == 0 {
            heights[i - 0x20]
        } else {
            heights[i]
        };
    }
    let vertices = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
    for quadrant in 0..QUADRANTS {
        let origin = quadrant_origin(quadrant);
        for k in 0..QUADRANT_VERTICES {
            let sample = grid_index(origin, k) as usize;
            let rounded = e.call(FLOAT_TO_INT, &args![heights[sample]]).i32();
            let z = rounded.wrapping_shl(3) as f32;
            let x_offset: f32 = e.global(X_OFFSETS + 4 * quadrant);
            let x = ((k % 0x11) << 7) as f32 + x_offset;
            let y_offset: f32 = e.global(Y_OFFSETS + 4 * quadrant);
            let y = ((k / 0x11) << 7) as f32 + y_offset;
            let vertex = element(e, vertices, quadrant).wrapping_add(12 * k);
            e.mem.set_f32(vertex, x);
            e.mem.set_f32(vertex.wrapping_add(4), y);
            e.mem.set_f32(vertex.wrapping_add(8), z);
            let lowest = e
                .mem
                .f32(data.wrapping_add(LoadedLandData::HeightExtentsMin.off));
            if z < lowest {
                e.mem
                    .set_f32(data.wrapping_add(LoadedLandData::HeightExtentsMin.off), z);
            } else {
                let highest = e
                    .mem
                    .f32(data.wrapping_add(LoadedLandData::HeightExtentsMax.off));
                if highest < z {
                    e.mem
                        .set_f32(data.wrapping_add(LoadedLandData::HeightExtentsMax.off), z);
                }
            }
        }
    }
    let lowest = e
        .mem
        .f32(data.wrapping_add(LoadedLandData::HeightExtentsMin.off));
    let highest = e
        .mem
        .f32(data.wrapping_add(LoadedLandData::HeightExtentsMax.off));
    let half: f64 = e.global(F64_HALF);
    let base_height = native::to_float((f64::from(lowest) + f64::from(highest)) * half);
    e.mem.set_f32(
        data.wrapping_add(LoadedLandData::fBaseHeight.off),
        base_height,
    );
    for quadrant in 0..QUADRANTS {
        for k in 0..QUADRANT_VERTICES {
            let vertex = element(e, vertices, quadrant).wrapping_add(12 * k);
            let base_height = e
                .mem
                .f32(data.wrapping_add(LoadedLandData::fBaseHeight.off));
            let z = e.mem.f32(vertex.wrapping_add(8));
            e.mem.set_f32(vertex.wrapping_add(8), z - base_height);
        }
    }
}

/// The `VNML` chunk at `buffer`.
fn read_normal_chunk(e: &mut Engine, this: u32, buffer: u32) {
    let data = loaded_data(e, this);
    let normals = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
    for quadrant in 0..QUADRANTS {
        let origin = quadrant_origin(quadrant);
        for k in 0..QUADRANT_VERTICES {
            let sample = buffer.wrapping_add(grid_index(origin, k) * 3);
            let normal = element(e, normals, quadrant).wrapping_add(12 * k);
            for component in 0..3u32 {
                let divisor: f64 = e.global(F64_127);
                let value = f64::from(e.mem.i8(sample.wrapping_add(component))) / divisor;
                e.mem
                    .set_f32(normal.wrapping_add(4 * component), native::to_float(value));
            }
            e.call(NI_POINT3_NORMALIZE, &args![normal]);
        }
    }
}

/// The `VCLR` chunk at `buffer`.
fn read_color_chunk(e: &mut Engine, this: u32, buffer: u32) {
    let data = loaded_data(e, this);
    let colors = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
    for quadrant in 0..QUADRANTS {
        let origin = quadrant_origin(quadrant);
        for k in 0..QUADRANT_VERTICES {
            let sample = buffer.wrapping_add(grid_index(origin, k) * 3);
            let divisor: f64 = e.global(F64_255);
            let r = native::to_float(f64::from(e.mem.u8(sample)) / divisor);
            let g = native::to_float(f64::from(e.mem.u8(sample.wrapping_add(1))) / divisor);
            let b = native::to_float(f64::from(e.mem.u8(sample.wrapping_add(2))) / divisor);
            let color = ni_color(e, r, g, b, 1.0);
            let at = element(e, colors, quadrant).wrapping_add(0x10 * k);
            write_words(e, at, &color);
        }
    }
}

/// Queues the texture for loading: creates the land's `QueuedFile` first when it has none.
fn queue_texture(e: &mut Engine, this: u32, texture: u32) {
    let slot = this.wrapping_add(TESObjectLAND::spQueuedTextures.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0 {
        let memory = e.call(ALLOCATE, &args![0x28u32]).u32();
        let queued = if memory == 0 {
            0
        } else {
            e.call(QUEUED_FILE_CONSTRUCT, &args![memory, QUEUE_PRIORITY])
                .u32()
        };
        e.call(QUEUED_FILE_POINTER_SET, &args![slot, queued]);
    }
    let queued = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    e.call(LAND_TEXTURE_QUEUE, &args![texture, QUEUE_PRIORITY, queued]);
}

/// The `ATXT` chunk.
fn read_additional_texture_chunk(
    e: &mut Engine,
    this: u32,
    file: u32,
    messages: &TextureMessages,
    state: &mut ChunkState,
) {
    e.with_stack(8, |e, record| {
        let record = record.addr();
        e.call(MEMORY_SET, &args![record, 0u32, 8u32]);
        e.call(FILE_GET_CHUNK_DATA, &args![file, record, 8u32]);
        if file_needs_swap(e, file) {
            typed_call!(FAMILY, 0x0053_5a60, fn_00535a60(e, record));
        }
        let quadrant = u32::from(e.mem.u8(record.wrapping_add(4)));
        if e.mem.u16(record.wrapping_add(6)) > 5 {
            let layer = u32::from(e.mem.u16(record.wrapping_add(6)));
            let (x, y) = cell_coordinates(e, this);
            e.call(
                LOG_MESSAGE,
                &args![messages.clamped_layer, x, y, layer, quadrant],
            );
            e.mem.set_u16(record.wrapping_add(6), 5);
            state.warned = true;
        }
        let texture = if e.mem.u32(record) == 0 {
            typed_call!(FAMILY, 0x0053_5ae0, fn_00535ae0(e))
        } else {
            e.call(FORM_ADD_COMPILE_INDEX, &args![record, file]);
            let id = e.mem.u32(record);
            let form = e.call(FORM_LOOKUP_BY_ID, &args![id]).u32();
            let texture = form_cast(e, form, RTTI_TES_LAND_TEXTURE);
            if texture == 0 {
                let id = e.mem.u32(record);
                let (x, y) = cell_coordinates(e, this);
                e.call(
                    LOG_MESSAGE,
                    &args![messages.missing_additional, x, y, id, quadrant],
                );
                state.warned = true;
            }
            texture
        };
        let data = loaded_data(e, this);
        let layers = e
            .mem
            .u32(data.wrapping_add(LoadedLandData::pQuadTextureArray.off + 4 * quadrant));
        let layer = u32::from(e.mem.u16(record.wrapping_add(6)));
        e.mem.set_u32(layers.wrapping_add(4 * layer), texture);
        if texture != 0 {
            queue_texture(e, this, texture);
        }
        state.quadrant = quadrant as i32;
        state.layer = layer as i32;
    });
}

/// The `BTXT` chunk.
fn read_base_texture_chunk(
    e: &mut Engine,
    this: u32,
    file: u32,
    messages: &TextureMessages,
    state: &mut ChunkState,
) {
    e.with_stack(8, |e, record| {
        let record = record.addr();
        e.call(MEMORY_SET, &args![record, 0u32, 8u32]);
        e.call(FILE_GET_CHUNK_DATA, &args![file, record, 8u32]);
        if file_needs_swap(e, file) {
            typed_call!(FAMILY, 0x0053_5a60, fn_00535a60(e, record));
        }
        e.call(FORM_ADD_COMPILE_INDEX, &args![record, file]);
        let id = e.mem.u32(record);
        let form = e.call(FORM_LOOKUP_BY_ID, &args![id]).u32();
        let texture = form_cast(e, form, RTTI_TES_LAND_TEXTURE);
        let quadrant = u32::from(e.mem.u8(record.wrapping_add(4)));
        let data = loaded_data(e, this);
        let slot = data.wrapping_add(LoadedLandData::pDefQuadTexture.off + 4 * quadrant);
        e.mem.set_u32(slot, texture);
        if e.mem.u32(slot) == 0 {
            let id = e.mem.u32(record);
            let (x, y) = cell_coordinates(e, this);
            e.call(
                LOG_MESSAGE,
                &args![messages.missing_base, x, y, id, quadrant],
            );
            state.warned = true;
        } else {
            let texture = e.mem.u32(slot);
            queue_texture(e, this, texture);
        }
    });
}

/// The `VTXT` chunk.
fn read_vertex_texture_chunk(
    e: &mut Engine,
    this: u32,
    file: u32,
    messages: &TextureMessages,
    scale_opacity: bool,
    state: &mut ChunkState,
) {
    if state.quadrant >= 0 && state.layer >= 0 {
        let size = e.call(FILE_GET_CHUNK_SIZE, &args![file]).u32();
        if size % 8 == 0 {
            let entries = e.call(ALLOCATE, &args![size]).u32();
            e.call(FILE_GET_CHUNK_DATA, &args![file, entries, size]);
            for i in 0..size >> 3 {
                let entry = entries.wrapping_add(8 * i);
                if file_needs_swap(e, file) {
                    typed_call!(FAMILY, 0x0053_5aa0, fn_00535aa0(e, entry));
                }
                if scale_opacity {
                    let one: f64 = e.global(F64_ONE);
                    let opacity = e.mem.f32(entry.wrapping_add(4));
                    if f64::from(opacity) > one {
                        let hundred: f64 = e.global(F64_HUNDRED);
                        e.mem.set_f32(
                            entry.wrapping_add(4),
                            native::to_float(f64::from(opacity) / hundred),
                        );
                    }
                }
                let position = u32::from(e.mem.u16(entry));
                let opacity = e.mem.f32(entry.wrapping_add(4));
                e.call(
                    LAND_SET_VERTEX_OPACITY,
                    &args![
                        this,
                        state.quadrant as u32 & 0xff,
                        position,
                        state.layer as u32 & 0xffff,
                        opacity
                    ],
                );
            }
            e.call(DEALLOCATE, &args![entries]);
        } else {
            let name = e.call(FILE_GET_NAME, &args![file]).u32();
            let (x, y) = cell_coordinates(e, this);
            e.call(LOG_MESSAGE, &args![messages.unrecognized_data, x, y, name]);
            state.warned = true;
        }
    }
    state.quadrant = -1;
    state.layer = -1;
}

/// The `MPCD` chunk: the Havok MOPP code.
fn read_mopp_chunk(e: &mut Engine, this: u32, file: u32) {
    let size = e.call(FILE_GET_CHUNK_SIZE, &args![file]).u32();
    let code = e.call(ALLOCATE, &args![size]).u32();
    e.call(FILE_GET_CHUNK_DATA, &args![file, code, size]);
    let data = loaded_data(e, this);
    let old = e.mem.u32(data.wrapping_add(LoadedLandData::pMoppCode.off));
    if old != 0 {
        e.call(HAVOK_REMOVE_REFERENCE, &args![old]);
        e.mem
            .set_u32(data.wrapping_add(LoadedLandData::pMoppCode.off), 0);
    }
    typed_call!(
        FAMILY,
        0x0053_8c00,
        fn_00538c00(
            e,
            this,
            code,
            size,
            data.wrapping_add(LoadedLandData::pMoppCode.off)
        )
    );
    let new = e.mem.u32(data.wrapping_add(LoadedLandData::pMoppCode.off));
    if new != 0 {
        e.call(HAVOK_ADD_REFERENCE, &args![new]);
        typed_call!(FAMILY, 0x0053_41a0, fn_005341a0(e, this, true));
    }
    e.call(DEALLOCATE, &args![code]);
}

// ---- Loading ---------------------------------------------------------------

// Typed from 00534ad0
/// `TESObjectLAND::Load` (Xbox PDB): loads the land record from `file`.
pub fn tes_object_land_load(e: &mut Engine, this: u32, file: u32) -> bool {
    scoped(e, 0x2c2, |e| {
        if e.call(FILE_GET_TES_FORM, &args![file]).u8() != b'B' {
            return false;
        }
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.call(FORM_LOAD, &args![this, file]);
        let mut state = ChunkState::new();
        let active = e.call(FILE_GET_ACTIVE, &args![file]).bool();
        let load_geometry = (active || e.call(LOADING_MASTER_FILE, &[]).bool())
            && !typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this));
        if load_geometry {
            typed_call!(FAMILY, 0x0053_9500, fn_00539500(e, this, 0));
        }
        loop {
            let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
            match chunk {
                CHUNK_DATA => {
                    let from_world_space = typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this));
                    e.call(
                        FILE_GET_CHUNK_DATA,
                        &args![file, this.wrapping_add(TESObjectLAND::Data.off), 4u32],
                    );
                    if file_needs_swap(e, file) {
                        e.call(
                            SWAP_WORD,
                            &args![this.wrapping_add(TESObjectLAND::Data.off)],
                        );
                    }
                    typed_call!(FAMILY, 0x0053_94c0, fn_005394c0(e, this, false));
                    typed_call!(FAMILY, 0x0053_4160, fn_00534160(e, this, from_world_space));
                }
                CHUNK_HEIGHTS => {
                    if load_geometry && flag(e, this, FLAG_HEIGHTS) {
                        e.with_stack(0x448, |e, buffer| {
                            e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                            if file_needs_swap(e, file) {
                                e.call(SWAP_WORD, &args![buffer]);
                            }
                            read_height_chunk(e, this, buffer.addr());
                        });
                    }
                }
                CHUNK_NORMALS => {
                    if load_geometry && flag(e, this, FLAG_HEIGHTS) {
                        e.with_stack(0xcc3, |e, buffer| {
                            e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                            read_normal_chunk(e, this, buffer.addr());
                        });
                    }
                }
                CHUNK_MOPP => {
                    if load_geometry {
                        read_mopp_chunk(e, this, file);
                    }
                }
                CHUNK_COLORS => {
                    if load_geometry && flag(e, this, FLAG_COLORS) {
                        e.with_stack(0xcc3, |e, buffer| {
                            e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                            read_color_chunk(e, this, buffer.addr());
                        });
                    }
                }
                CHUNK_ADDITIONAL_TEXTURE => {
                    if load_geometry {
                        read_additional_texture_chunk(
                            e,
                            this,
                            file,
                            &MASTER_FILE_MESSAGES,
                            &mut state,
                        );
                    }
                }
                CHUNK_BASE_TEXTURE => {
                    if load_geometry {
                        read_base_texture_chunk(e, this, file, &MASTER_FILE_MESSAGES, &mut state);
                    }
                }
                CHUNK_VERTEX_TEXTURE if load_geometry => {
                    read_vertex_texture_chunk(
                        e,
                        this,
                        file,
                        &MASTER_FILE_MESSAGES,
                        true,
                        &mut state,
                    );
                }
                _ => {}
            }
            if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
                break;
            }
        }
        if state.warned {
            e.call(LAND_FLUSH_WARNINGS, &args![this]);
        }
        typed_call!(FAMILY, 0x0053_94c0, fn_005394c0(e, this, load_geometry));
        true
    })
}

// Typed from 00535a60
/// Byte swaps an `ATXT`/`BTXT` record: the form id (a 32-bit word at +0) and the layer (a 16-bit
/// word at +6).
pub fn fn_00535a60(e: &mut Engine, this: u32) {
    e.call(SWAP_BYTES_32, &args![this, 0u32]);
    e.call(SWAP_BYTES_16, &args![this.wrapping_add(6), 0u32]);
}

// Typed from 00535aa0
/// Byte swaps a `VTXT` entry: the position (a 16-bit word at +0) and the opacity (a 32-bit word at
/// +4).
pub fn fn_00535aa0(e: &mut Engine, this: u32) {
    e.call(SWAP_BYTES_16, &args![this, 0u32]);
    e.call(SWAP_BYTES_32, &args![this.wrapping_add(4), 0u32]);
}

// Typed from 00535ae0
/// `TESObjectLAND::pDefText` (Xbox PDB): the default land texture.
pub fn fn_00535ae0(e: &mut Engine) -> u32 {
    e.global::<u32>(DEFAULT_LAND_TEXTURE)
}

// Typed from 00535af0
/// The scene node of quadrant `index` (0 to 3) of the parent cell's 3D (`0045c9a0`), or null
/// without a cell or for an index of 4 or more.
pub fn fn_00535af0(e: &mut Engine, this: u32, index: i32) -> u32 {
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if cell != 0 && index < 4 {
        return e.call(CELL_GET_NODE, &args![cell, index]).u32();
    }
    0
}

// Typed from 00535b30
/// `TESObjectLAND::GetWorldOffsetForBlock` (Xbox PDB): writes the world position of the land's
/// centre into `out` (an `NiPoint3`). Returns `out`.
pub fn tes_object_land_get_world_offset_for_block(
    e: &mut Engine,
    this: u32,
    out: u32,
    _unused_2: u32,
) -> u32 {
    e.with_stack(12, |e, local| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
        let offset: f64 = e.global(F64_2048);
        let x = native::to_float(typed_call!(FAMILY, 0x0053_4050, fn_00534050(e, this)) + offset);
        e.mem.set_f32(local.addr(), x);
        let offset: f64 = e.global(F64_2048);
        let y = native::to_float(typed_call!(FAMILY, 0x0053_4080, fn_00534080(e, this)) + offset);
        e.mem.set_f32(local.addr().wrapping_add(4), y);
        let z = e.call(LAND_BASE_HEIGHT, &args![this]).f32();
        e.mem.set_f32(local.addr().wrapping_add(8), z);
        copy_words(e, local.addr(), out, 3);
    });
    out
}

// Typed from 00535b90
/// `TESObjectLAND::LoadVertices` (Xbox PDB): makes sure the land's vertex arrays are loaded, and
/// builds the quadrant meshes (`005374f0`) when `build_meshes` is set.
pub fn tes_object_land_load_vertices(e: &mut Engine, this: u32, build_meshes: bool) -> bool {
    scoped(e, 0x455, |e| {
        let build_meshes = if e.call(LOADING_MENU_VISIBLE, &[]).bool() {
            false
        } else {
            build_meshes
        };
        if typed_call!(FAMILY, 0x0053_94a0, fn_005394a0(e, this)) {
            let data = loaded_data(e, this);
            if e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off)) == 0 && build_meshes {
                typed_call!(FAMILY, 0x0053_74f0, fn_005374f0(e, this));
            }
            return true;
        }
        if !typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this)) {
            let flags = e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off));
            let has_file = flags & (FLAG_HEIGHTS | FLAG_COLORS | FLAG_TEXTURES) != 0
                && e.call(FORM_GET_FILE, &args![this, 0xffff_ffffu32]).u32() != 0;
            if !has_file {
                typed_call!(FAMILY, 0x0053_9500, fn_00539500(e, this, 0));
                if build_meshes {
                    typed_call!(FAMILY, 0x0053_74f0, fn_005374f0(e, this));
                }
                return true;
            }
        }
        typed_call!(FAMILY, 0x0053_9500, fn_00539500(e, this, 0));
        let loaded = typed_call!(
            FAMILY,
            0x0053_5d00,
            tes_object_land_load_vertices_into_arrays(e, this)
        );
        typed_call!(FAMILY, 0x0053_94c0, fn_005394c0(e, this, true));
        if build_meshes {
            typed_call!(FAMILY, 0x0053_74f0, fn_005374f0(e, this));
        }
        loaded
    })
}

// Typed from 00535d00
/// `TESObjectLAND::LoadVerticesIntoArrays` (Xbox PDB): reads the land's chunks from its plugin file
/// into the (already allocated) loaded data.
pub fn tes_object_land_load_vertices_into_arrays(e: &mut Engine, this: u32) -> bool {
    if typed_call!(FAMILY, 0x0053_94a0, fn_005394a0(e, this)) {
        return true;
    }
    let mut state = ChunkState::new();
    let mut failed = false;
    let file;
    let offset;
    if !typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this)) {
        let flags = e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off));
        if flags & (FLAG_HEIGHTS | FLAG_COLORS | FLAG_TEXTURES) == 0 {
            return true;
        }
        let form_file = e.call(FORM_GET_FILE, &args![this, 0xffff_ffffu32]).u32();
        file = e.call(FILE_GET_THREAD_SAFE_FILE, &args![form_file]).u32();
        if !e.call(FILE_FIND_FORM, &args![file, this]).bool() {
            failed = true;
        }
        if !failed && e.call(FILE_GET_TES_FORM, &args![file]).u8() != b'B' {
            failed = true;
        }
        offset = if failed {
            0
        } else {
            e.call(FILE_RECORD_OFFSET, &args![file]).u32()
        };
    } else {
        let world_space = typed_call!(FAMILY, 0x0053_40b0, fn_005340b0(e, this));
        if world_space == 0 {
            return true;
        }
        let found = e.with_stack(8, |e, found_at| {
            let y = typed_call!(FAMILY, 0x0053_4010, fn_00534010(e, this));
            let x = typed_call!(FAMILY, 0x0053_3fd0, fn_00533fd0(e, this));
            let found = e
                .call(
                    WORLD_SPACE_FIND_LAND_DATA,
                    &args![
                        world_space,
                        x as u32,
                        y as u32,
                        found_at,
                        found_at.addr().wrapping_add(4)
                    ],
                )
                .bool();
            (
                found,
                e.mem.u32(found_at.addr()),
                e.mem.u32(found_at.addr().wrapping_add(4)),
            )
        });
        if !found.0 {
            return true;
        }
        file = found.1;
        offset = found.2;
    }
    if failed {
        e.call(DISABLE_WARNINGS, &args![0u32]);
        let name = if file == 0 {
            UNKNOWN_FILE_NAME
        } else {
            e.call(FILE_GET_NAME, &args![file]).u32()
        };
        let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let y = e.call(CELL_GET_DATA_Y, &args![cell]).u32();
        let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let x = e.call(CELL_GET_DATA_X, &args![cell]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.call(LOG_MESSAGE, &args![LAND_LOAD_FAILED, id, x, y, name]);
        e.call(DISABLE_WARNINGS, &args![1u32]);
        return false;
    }
    if !e.call(FILE_SET_OFFSET, &args![file, offset]).bool() {
        return false;
    }
    let mut got_heights = false;
    let mut got_normals = false;
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        match chunk {
            CHUNK_DATA => {
                if typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this)) {
                    e.with_stack(4, |e, value| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, value, 4u32]);
                        if file_needs_swap(e, file) {
                            e.call(SWAP_WORD, &args![value]);
                        }
                        let low_bits = e.mem.u32(value.addr()) & 7;
                        e.mem.set_u32(value.addr(), low_bits);
                        let flags = e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & !7;
                        e.mem
                            .set_u32(this.wrapping_add(TESObjectLAND::Data.off), flags);
                        let flags =
                            e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) | low_bits;
                        e.mem
                            .set_u32(this.wrapping_add(TESObjectLAND::Data.off), flags);
                    });
                }
            }
            CHUNK_MOPP => read_mopp_chunk(e, this, file),
            CHUNK_HEIGHTS => {
                if flag(e, this, FLAG_HEIGHTS) {
                    e.with_stack(0x448, |e, buffer| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0x448u32]);
                        if file_needs_swap(e, file) {
                            e.call(SWAP_WORD, &args![buffer]);
                        }
                        read_height_chunk(e, this, buffer.addr());
                    });
                    got_heights = true;
                }
            }
            CHUNK_NORMALS => {
                if flag(e, this, FLAG_HEIGHTS) {
                    e.with_stack(0xcc3, |e, buffer| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0xcc3u32]);
                        read_normal_chunk(e, this, buffer.addr());
                    });
                    got_normals = true;
                }
            }
            CHUNK_COLORS => {
                if flag(e, this, FLAG_COLORS) {
                    e.with_stack(0xcc3, |e, buffer| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0xcc3u32]);
                        read_color_chunk(e, this, buffer.addr());
                    });
                }
            }
            CHUNK_ADDITIONAL_TEXTURE => {
                if flag(e, this, FLAG_TEXTURES) {
                    read_additional_texture_chunk(e, this, file, &CELL_MESSAGES, &mut state);
                }
            }
            CHUNK_BASE_TEXTURE => {
                if flag(e, this, FLAG_TEXTURES) {
                    read_base_texture_chunk(e, this, file, &CELL_MESSAGES, &mut state);
                }
            }
            CHUNK_VERTEX_TEXTURE if flag(e, this, FLAG_TEXTURES) => {
                read_vertex_texture_chunk(e, this, file, &CELL_MESSAGES, false, &mut state);
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    if state.warned {
        e.call(LAND_FLUSH_WARNINGS, &args![this]);
    }
    if got_heights && !got_normals {
        let name = e.call(FILE_GET_NAME, &args![file]).u32();
        let (x, y) = cell_coordinates(e, this);
        e.call(LOG_MESSAGE, &args![NO_NORMAL_DATA, x, y, name]);
    }
    true
}

// ---- Unloading and meshes ----------------------------------------------------

// Typed from 00536d80
/// `TESObjectLAND::UnLoadVertices` (Xbox PDB): marks the vertices as not loaded, releases the
/// border lines, and frees the loaded data.
pub fn tes_object_land_un_load_vertices(e: &mut Engine, this: u32) -> bool {
    typed_call!(FAMILY, 0x0053_94c0, fn_005394c0(e, this, false));
    typed_call!(FAMILY, 0x0053_7eb0, fn_00537eb0(e, this));
    let data = loaded_data(e, this);
    if data != 0 {
        let at = data;
        e.with_stack(12, |e, frame| {
            let position_cell = frame.addr();
            let key_cell = frame.addr().wrapping_add(4);
            let value_cell = frame.addr().wrapping_add(8);
            for quadrant in 0..QUADRANTS {
                let percent_slot =
                    at.wrapping_add(LoadedLandData::ppPercentArrays.off + 4 * quadrant);
                let percent = e.mem.u32(percent_slot);
                if percent != 0 {
                    let first = e.mem.u32(percent);
                    e.call(DEALLOCATE, &args![first]);
                    e.call(DEALLOCATE, &args![percent]);
                    e.mem.set_u32(percent_slot, 0);
                }
                let layers_slot =
                    at.wrapping_add(LoadedLandData::pQuadTextureArray.off + 4 * quadrant);
                let layers = e.mem.u32(layers_slot);
                if layers != 0 {
                    e.call(DEALLOCATE, &args![layers]);
                    e.mem.set_u32(layers_slot, 0);
                }
                for field in [
                    LoadedLandData::ppVertices.off,
                    LoadedLandData::ppNormals.off,
                    LoadedLandData::ppColorsA.off,
                    LoadedLandData::ppNormalsSet.off,
                ] {
                    let array = e.mem.u32(at.wrapping_add(field));
                    if array != 0 {
                        let block = e.mem.u32(array.wrapping_add(4 * quadrant));
                        e.call(DEALLOCATE, &args![block]);
                        e.mem.set_u32(array.wrapping_add(4 * quadrant), 0);
                    }
                }
                let map = at.wrapping_add(GRASS_MAP_OFFSET + 0x10 * quadrant);
                if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, map)) > 0 {
                    let first = e.call(MAP_FIRST_POSITION, &args![map]).u32();
                    e.mem.set_u32(position_cell, first);
                    while e.mem.u32(position_cell) != 0 {
                        e.call(
                            MAP_GET_NEXT,
                            &args![map, position_cell, key_cell, value_cell],
                        );
                        let value = e.mem.u32(value_cell);
                        if value != 0 {
                            for item in 0..16u32 {
                                let pointer = e.mem.u32(value.wrapping_add(4 * item));
                                if pointer != 0 {
                                    e.mem.set_u32(pointer, 0);
                                    e.call(DEALLOCATE, &args![pointer]);
                                }
                            }
                            e.call(DEALLOCATE, &args![value]);
                        }
                    }
                }
                e.call(MAP_REMOVE_ALL, &args![map]);
            }
        });
        for field in [
            LoadedLandData::ppNormalsSet.off,
            LoadedLandData::ppVertices.off,
            LoadedLandData::ppColorsA.off,
            LoadedLandData::ppNormals.off,
        ] {
            let array = e.mem.u32(at.wrapping_add(field));
            e.call(DEALLOCATE, &args![array]);
        }
        let mopp = e.mem.u32(data.wrapping_add(LoadedLandData::pMoppCode.off));
        if mopp != 0 {
            e.call(HAVOK_REMOVE_REFERENCE, &args![mopp]);
            e.mem
                .set_u32(data.wrapping_add(LoadedLandData::pMoppCode.off), 0);
        }
    }
    let data = loaded_data(e, this);
    if data != 0 {
        typed_call!(FAMILY, 0x0053_7100, fn_00537100(e, data, 1));
    }
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pLoadedData.off), 0);
    true
}

// Typed from 00537100
/// `LoadedLandData`'s scalar deleting destructor: runs [`fn_00537130`] and frees the block when bit
/// 0 of `flags` is set. Returns `this`.
pub fn fn_00537100(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_7130, fn_00537130(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 00537130
/// `LoadedLandData`'s destructor body: releases the land rigid body, runs the destructors of the
/// four grass maps (16 bytes each), releases the border lines.
pub fn fn_00537130(e: &mut Engine, this: u32) {
    e.call(
        SMART_POINTER_RELEASE,
        &args![this.wrapping_add(LoadedLandData::spLandRB.off)],
    );
    e.call(
        VECTOR_DESTRUCT_ITERATOR,
        &args![
            this.wrapping_add(GRASS_MAP_OFFSET),
            0x10u32,
            QUADRANTS,
            GRASS_MAP_DESTRUCT
        ],
    );
    e.call(
        SMART_POINTER_RELEASE,
        &args![this.wrapping_add(LoadedLandData::spBorder.off)],
    );
}

// Typed from 005371b0
/// `TESObjectLAND::MakeLandTriStrips` (Xbox PDB): builds the `NiTriStrips` of quadrant `block`.
pub fn tes_object_land_make_land_tri_strips(e: &mut Engine, this: u32, block: u8) -> u32 {
    let data = loaded_data(e, this);
    if block >= 4 || data == 0 {
        return 0;
    }
    let block = u32::from(block);
    let coordinates = allocate_vector(e, 0x908, 8, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
    let default_coordinates = e.global::<u32>(DEFAULT_TEXTURE_COORDINATES);
    e.call(
        MEMORY_COPY,
        &args![coordinates, default_coordinates, 0x908u32],
    );
    let lengths = e.call(NI_ALLOCATE, &args![2u32]).u32();
    let indices = e.call(NI_ALLOCATE, &args![0x7fau32]).u32();
    e.mem.set_u16(lengths, 0x3fd);
    e.call(MEMORY_COPY, &args![indices, TRIANGLE_STRIP_LIST, 0x7fau32]);
    let normals = allocate_vector(e, 0xd8c, 12, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
    let source_normals = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
    let source_normals = element(e, source_normals, block);
    e.call(MEMORY_COPY, &args![normals, source_normals, 0xd8cu32]);
    let memory = e.call(NI_ALLOCATE_OBJECT, &args![0xc4u32]).u32();
    let strips = if memory == 0 {
        0
    } else {
        let vertices = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
        let vertices = element(e, vertices, block);
        let colors = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
        let colors = element(e, colors, block);
        let strip_length = u32::from(e.mem.u16(lengths));
        e.call(
            TRI_STRIPS_CONSTRUCT,
            &args![
                memory,
                QUADRANT_VERTICES,
                vertices,
                normals,
                colors,
                coordinates,
                1u32,
                0u32,
                strip_length.wrapping_sub(2),
                1u32,
                lengths,
                indices
            ],
        )
        .u32()
    };
    e.with_stack(12, |e, offset| {
        typed_call!(
            FAMILY,
            0x0053_5b30,
            tes_object_land_get_world_offset_for_block(e, this, offset.addr(), block)
        );
        e.call(NODE_SET_TRANSLATE, &args![strips, offset]);
    });
    e.with_stack(0x104, |e, name| {
        e.call(
            FORMAT_STRING,
            &args![name, 0x104u32, BLOCK_NAME_FORMAT, block & 3, block >> 2],
        );
        e.with_stack(4, |e, fixed| {
            let handle = e.call(FIXED_STRING_CONSTRUCT, &args![fixed, name]).u32();
            e.call(OBJECT_SET_NAME, &args![strips, handle]);
            e.call(FIXED_STRING_DESTRUCT, &args![fixed]);
        });
    });
    strips
}

// Typed from 005374f0
/// Builds the four quadrant meshes of the land in its cell's 3D, when the cell has one.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
pub fn fn_005374f0(e: &mut Engine, this: u32) {
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if cell == 0 || e.call(CELL_GET_3D, &args![cell]).u32() == 0 {
        return;
    }
    let data = loaded_data(e, this);
    if e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off)) == 0 {
        let memory = e.call(ALLOCATE, &args![0x10u32]).u32();
        e.mem
            .set_u32(data.wrapping_add(LoadedLandData::ppMesh.off), memory);
        // Locals: the four hidden flags at +0 and the four strips at +0x10.
        e.with_stack(0x20, |e, frame| {
            let hidden = frame.addr();
            let strips = frame.addr().wrapping_add(0x10);
            e.call(MEMORY_SET, &args![hidden, 0u32, 4u32]);
            e.call(MEMORY_SET, &args![strips, 0u32, 0x10u32]);
            let float_max: f32 = e.global(LARGEST_F32);
            let negative_float_max: f32 = e.global(LOWEST_F32);
            let extents = ni_point2(e, float_max, negative_float_max);
            let mut lowest = f32::from_bits(extents[0]);
            let mut highest = f32::from_bits(extents[1]);
            let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
            for quadrant in 0..QUADRANTS {
                let node = typed_call!(FAMILY, 0x0053_5af0, fn_00535af0(e, this, quadrant as i32));
                e.mem.set_u32(meshes.wrapping_add(4 * quadrant), node);
                if element(e, meshes, quadrant) == 0 {
                    continue;
                }
                let node = element(e, meshes, quadrant);
                let was_hidden = e.call(NODE_GET_CULLED, &args![node]).u8();
                e.mem.set_u8(hidden.wrapping_add(quadrant), was_hidden);
                let node = element(e, meshes, quadrant);
                e.call(NODE_SET_CULLED, &args![node, 1u32]);
                let property = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, DEFAULT_TEXTURING_PROPERTY)
                );
                let node = element(e, meshes, quadrant);
                e.call(NODE_ATTACH_PROPERTY, &args![node, property]);
                let tri_strips = typed_call!(
                    FAMILY,
                    0x0053_71b0,
                    tes_object_land_make_land_tri_strips(e, this, quadrant as u8)
                );
                e.mem.set_u32(strips.wrapping_add(4 * quadrant), tri_strips);
                let node = element(e, meshes, quadrant);
                e.vcall(node, NODE_ATTACH_CHILD_SLOT, &args![0u32, tri_strips]);
                let vertex_count = e.call(TRI_STRIPS_VERTEX_COUNT, &args![tri_strips]).u16();
                let positions = e.call(GEOMETRY_GET_POSITIONS, &args![tri_strips]).u32();
                let bound = typed_call!(FAMILY, 0x0053_7b10, fn_00537b10(e, tri_strips));
                e.call(
                    BOUND_COMPUTE_FROM_DATA,
                    &args![bound, u32::from(vertex_count), positions],
                );
                let geometry_data = e.call(GEOMETRY_GET_DATA, &args![tri_strips]).u32();
                e.call(GEOMETRY_DATA_MARK_CHANGED, &args![geometry_data, 0xfu32]);
                let node = element(e, meshes, quadrant);
                let animation = e.call(FACE_GEN_NODE_GET_ANIMATION_DATA, &args![node]).u32();
                let root = e.call(ANIMATION_DATA_GET_ROOT, &args![animation]).u32();
                let (low, high) = e.with_stack(8, |e, extents| {
                    e.call(LAND_QUADRANT_EXTENTS, &args![this, extents, quadrant]);
                    (
                        e.mem.f32(extents.addr()),
                        e.mem.f32(extents.addr().wrapping_add(4)),
                    )
                });
                let half_height =
                    native::to_float((f64::from(high) - f64::from(low)) / e.global::<f64>(F64_TWO));
                let size: f32 = e.global(F32_1024);
                e.with_stack(12, |e, local| {
                    let point = typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, local, size, size, half_height)
                    );
                    e.call(ROOT_SET_LOCAL_TRANSLATE, &args![root, point]);
                });
                let corner_x = typed_call!(FAMILY, 0x0053_4050, fn_00534050(e, this))
                    + e.global::<f64>(F64_1024);
                let x = native::to_float(corner_x + ((quadrant % 2) << 11) as f64);
                let corner_y = typed_call!(FAMILY, 0x0053_4080, fn_00534080(e, this))
                    + e.global::<f64>(F64_1024);
                let y = native::to_float(corner_y + ((quadrant / 2) << 11) as f64);
                let z =
                    native::to_float((f64::from(low) + f64::from(high)) / e.global::<f64>(F64_TWO));
                e.with_stack(12, |e, translation| {
                    e.mem.set_f32(translation.addr(), x);
                    e.mem.set_f32(translation.addr().wrapping_add(4), y);
                    e.mem.set_f32(translation.addr().wrapping_add(8), z);
                    e.vcall(root, ROOT_SET_WORLD_TRANSLATE_SLOT, &args![translation]);
                });
                if low < lowest {
                    lowest = low;
                }
                if highest < high {
                    highest = high;
                }
            }
            let _ = (lowest, highest);
            let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
            let cell_mopp = typed_call!(FAMILY, 0x0053_7b30, fn_00537b30(e, cell));
            e.call(CELL_MOPP_PREPARE, &args![cell_mopp]);
            e.with_stack(0x10, |e, local| {
                typed_call!(FAMILY, 0x0053_7b80, fn_00537b80(e, local.addr()));
            });
            let base_height = e
                .mem
                .f32(data.wrapping_add(LoadedLandData::fBaseHeight.off));
            e.call(
                CELL_MOPP_CREATE,
                &args![cell_mopp, strips, QUADRANTS, base_height],
            );
            for follow_up in LAND_BUILD_FOLLOW_UPS {
                e.call(follow_up, &args![this]);
            }
            for quadrant in 0..QUADRANTS {
                let tri_strips = e.mem.u32(strips.wrapping_add(4 * quadrant));
                if tri_strips != 0 {
                    let geometry_data = e.call(GEOMETRY_GET_DATA, &args![tri_strips]).u32();
                    e.call(
                        GEOMETRY_DATA_SET_CONSISTENCY,
                        &args![geometry_data, 0x4000u32],
                    );
                    e.call(GEOMETRY_DATA_SET_KEEP_FLAGS, &args![geometry_data, 1u32]);
                    e.call(
                        GEOMETRY_DATA_SET_COMPRESS_FLAGS,
                        &args![geometry_data, 0x11u32 | 6],
                    );
                    let scheduler = e.call(GEOMETRY_GET_SCHEDULER, &args![tri_strips]).u32();
                    // Only a scheduler whose saved acquire object (asked twice, as the code
                    // does) is 1 to 5 gets the geometry queued.
                    let accepted = scheduler != 0
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, scheduler))
                            as i32
                            >= 1
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, scheduler))
                            as i32
                            <= 5;
                    if accepted {
                        let renderer = e.call(RENDERER_GET, &[]).u32();
                        let task = typed_call!(FAMILY, 0x0053_7bd0, fn_00537bd0(e, scheduler));
                        e.vcall(
                            renderer,
                            RENDERER_QUEUE_SLOT,
                            &args![tri_strips, 0u32, 0u32, task],
                        );
                        e.call(RENDERER_AFTER_QUEUE, &args![renderer]);
                    }
                }
                let node = element(e, meshes, quadrant);
                if node != 0 {
                    let was_hidden = u32::from(e.mem.u8(hidden.wrapping_add(quadrant)));
                    e.call(NODE_SET_CULLED, &args![node, was_hidden]);
                    e.with_stack(0x10, |e, update| {
                        e.call(UPDATE_DATA_CONSTRUCT, &args![update, 0.0f32, 0u32, 0u32]);
                        e.call(NODE_UPDATE, &args![node, update]);
                    });
                    e.call(NODE_UPDATE_PROPERTIES, &args![node]);
                }
            }
        });
    }
    let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
    if meshes == 0 {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) == 0 {
        return;
    }
    let mut hide_all = false;
    if typed_call!(FAMILY, 0x0053_4140, fn_00534140(e, this)) {
        let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        hide_all = !typed_call!(FAMILY, 0x0053_7b50, fn_00537b50(e, cell));
    }
    for quadrant in 0..QUADRANTS {
        let hide = if hide_all {
            true
        } else {
            let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            e.call(CELL_QUADRANT_TEST, &args![cell, quadrant]).bool()
        };
        let node = element(e, meshes, quadrant);
        e.call(NODE_SET_CULLED, &args![node, hide as u32]);
    }
}

// ---- Second session: small functions, Havok MOPP code, save ---------------

/// Whether the save writer targets a big-endian file (`00401500`).
fn is_big_endian(e: &mut Engine) -> bool {
    e.call(IS_BIG_ENDIAN, &args![]).bool()
}

// Typed from 00537b10
/// The object `00460140` gives for the smart pointer at `this + 0xb8` (the strips' bound).
pub fn fn_00537b10(e: &mut Engine, this: u32) -> u32 {
    let held = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.wrapping_add(0xb8))
    );
    e.call(SMART_POINTER_GET_OBJECT, &args![held]).u32()
}

// Typed from 00537b30
/// The result of `0041bb10` on the member at `this + 0x28` (a cell's MOPP holder).
pub fn fn_00537b30(e: &mut Engine, this: u32) -> u32 {
    e.call(CELL_MOPP, &args![this.wrapping_add(0x28)]).u32()
}

// Typed from 00537b50
/// Whether `008256d0` returns 0 for the member at `this + 0xac` of a cell (the check on the cell's
/// reference list).
pub fn fn_00537b50(e: &mut Engine, this: u32) -> bool {
    !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.wrapping_add(0xac))
    )
}

// Typed from 00537b80
/// Constructor of the local `fn_005374f0` keeps: runs `00537bb0`, then sets +8 to 0 and +0xc to
/// 1.0. Returns `this`.
pub fn fn_00537b80(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_7bb0, fn_00537bb0(e, this));
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_f32(this.wrapping_add(0xc), 1.0);
    this
}

// Typed from 00537bb0
/// Runs the base constructor `004b5020` and clears +4. Returns `this`.
pub fn fn_00537bb0(e: &mut Engine, this: u32) -> u32 {
    e.call(HAVOK_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.wrapping_add(4), 0);
    this
}

// Typed from 00537bd0
/// The value of the smart pointer at `this + 0x78` (the render task of a scheduler).
pub fn fn_00537bd0(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.wrapping_add(0x78))
    )
}

// Typed from 00537bf0
/// `NiAdditionalGeometryData::NiAdditionalGeometryData` (Xbox PDB).
pub fn ni_additional_geometry_data_ni_additional_geometry_data(
    e: &mut Engine,
    this: u32,
    value: u16,
) -> u32 {
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this, ADDITIONAL_GEOMETRY_DATA_VTABLE);
    e.call(
        MEMBER_CONSTRUCT,
        &args![this.wrapping_add(0x1c), 0u32, 1u32],
    );
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u16(this.wrapping_add(0xc), value);
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0);
    e.call(MEMBER_CONSTRUCT_AGAIN, &args![this.wrapping_add(0x1c)]);
    e.mem.set_u32(this.wrapping_add(0x18), 0);
    this
}

// Typed from 00537ca0
/// `NiAdditionalGeometryData::GetRTTI` (Xbox PDB): the class's `NiRTTI`.
pub fn ni_additional_geometry_data_get_rtti(_e: &mut Engine) -> u32 {
    ADDITIONAL_GEOMETRY_DATA_RTTI
}

// Typed from 00537cb0
/// `NiAdditionalGeometryData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// `00a73080` and frees the 0x2C bytes when bit 0 of `flags` is set. Returns `this`.
pub fn ni_additional_geometry_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    e.call(ADDITIONAL_GEOMETRY_DATA_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0x2cu32]);
    }
    this
}

// Typed from 00537ce0
/// Runs `00540800` on `this`.
pub fn fn_00537ce0(e: &mut Engine, this: u32) {
    e.call(MEMBER_DESTRUCT, &args![this]);
}

// Typed from 00537d00
/// `BSPackedAdditionalGeometryData::GetRTTI` (Xbox PDB): the class's `NiRTTI`.
pub fn bs_packed_additional_geometry_data_get_rtti(_e: &mut Engine) -> u32 {
    PACKED_ADDITIONAL_GEOMETRY_DATA_RTTI
}

// Typed from 00537d10
/// `BSPackedAdditionalGeometryData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `00537d40` and frees the 0x34 bytes when bit 0 of `flags` is set. Returns `this`.
pub fn bs_packed_additional_geometry_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0053_7d40, fn_00537d40(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0x34u32]);
    }
    this
}

// Typed from 00537d40
/// Destructor of `BSPackedAdditionalGeometryData`: stores its vtable and runs the base destructor
/// body `00a73080`.
pub fn fn_00537d40(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, PACKED_ADDITIONAL_GEOMETRY_DATA_VTABLE);
    e.call(ADDITIONAL_GEOMETRY_DATA_DESTRUCT, &args![this]);
}

// Typed from 00537eb0
/// Releases what the loaded data of a land holds in the scene and physics.
pub fn fn_00537eb0(e: &mut Engine, this: u32) {
    e.call(
        QUEUED_FILE_POINTER_SET,
        &args![this.wrapping_add(TESObjectLAND::spQueuedTextures.off), 0u32],
    );
    let data = loaded_data(e, this);
    if data == 0 {
        return;
    }
    let meshes = e.mem.u32(data.wrapping_add(LoadedLandData::ppMesh.off));
    if meshes != 0 {
        let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
        let physics = if cell == 0 {
            0
        } else {
            e.call(CELL_PHYSICS_OBJECT, &args![cell]).u32()
        };
        let body_slot = data.wrapping_add(LoadedLandData::spLandRB.off);
        if physics != 0
            && e.call(SLOT_HOLDS_OTHER_THAN, &args![body_slot, 0u32])
                .bool()
        {
            let body = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, body_slot));
            e.call(PHYSICS_OBJECT_ADD_BODY, &args![physics, body]);
        }
        e.call(TEXTURING_PROPERTY_SET, &args![body_slot, 0u32]);
        for quadrant in 0..QUADRANTS {
            let node = element(e, meshes, quadrant);
            if node != 0 {
                let vertices = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
                e.mem.set_u32(vertices.wrapping_add(4 * quadrant), 0);
                let colors = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
                e.mem.set_u32(colors.wrapping_add(4 * quadrant), 0);
                let normals = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
                let block = element(e, normals, quadrant);
                e.call(DEALLOCATE, &args![block]);
                e.mem.set_u32(normals.wrapping_add(4 * quadrant), 0);
                let manager = e.call(TABLE_ENTRY, &args![0u32]).u32();
                e.call(SHADOW_SCENE_NODE_REMOVE_OBJECT, &args![manager, node]);
                e.vcall(node, NODE_DETACH_SLOT, &args![0u32]);
            }
            e.mem.set_u32(meshes.wrapping_add(4 * quadrant), 0);
        }
        e.call(DEALLOCATE, &args![meshes]);
        e.mem
            .set_u32(data.wrapping_add(LoadedLandData::ppMesh.off), 0);
    }
    let border_slot = data.wrapping_add(LoadedLandData::spBorder.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, border_slot)) != 0 {
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, border_slot));
        let owner = e.call(OBJECT_FIELD_0X18, &args![border]).u32();
        if owner != 0 {
            let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, border_slot));
            e.vcall(owner, BORDER_OWNER_SLOT, &args![border]);
        }
        e.call(TEXTURING_PROPERTY_SET, &args![border_slot, 0u32]);
    }
}

// Typed from 00538110
/// `TESObjectLAND::Save` (Xbox PDB): writes the land record.
pub fn tes_object_land_save(e: &mut Engine, this: u32) {
    if !typed_call!(FAMILY, 0x0053_9460, fn_00539460(e, this)) {
        return;
    }
    let data = loaded_data(e, this);
    let has_arrays = data != 0
        && e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off)) != 0
        && e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off)) != 0
        && e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off)) != 0;
    if e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & FLAG_LOADED == 0 && !has_arrays {
        return;
    }
    if !typed_call!(FAMILY, 0x0053_41e0, fn_005341e0(e, this)) {
        e.call(LAND_LOAD_FOR_SAVE, &args![this]);
    }
    e.call(FORM_START, &args![this]);
    let flags_word = this.wrapping_add(TESObjectLAND::Data.off);
    if is_big_endian(e) {
        e.call(SWAP_WORD, &args![flags_word]);
    }
    e.call(FORM_ADD_CHUNK_DATA, &args![CHUNK_DATA, flags_word, 4u32]);
    if is_big_endian(e) {
        e.call(SWAP_WORD, &args![flags_word]);
    }
    if e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & FLAG_HEIGHTS != 0 {
        save_heights_and_normals(e, this);
    }
    if e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & FLAG_COLORS != 0 {
        save_colors(e, this);
    }
    if e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & FLAG_TEXTURES != 0 {
        save_textures(e, this);
    }
    e.call(FORM_CLOSE, &args![this]);
    e.call(FORM_COMPRESS_SAVE_BUFFER, &args![]);
}

/// The cells of the 33 x 33 grid that quadrant `quadrant` writes, without the shared edge
/// vertices the neighbouring quadrant writes.
fn quadrant_grid_cells(quadrant: i32) -> Vec<(u32, usize)> {
    let mut cells = Vec::new();
    for vertex in 0..QUADRANT_VERTICES as i32 {
        let row = vertex / 0x11;
        let column = vertex % 0x11;
        let grid = row * 0x21 + (quadrant / 2) * 16 * 0x21 + (quadrant % 2) * 16 + column;
        let mut skip = false;
        if row == 0x10 {
            skip = true;
            if quadrant / 2 == 1 {
                skip = false;
            }
        }
        if column == 0x10 {
            skip = true;
            if quadrant % 2 == 1 {
                skip = false;
            }
        }
        if !skip {
            cells.push((vertex as u32, grid as usize));
        }
    }
    cells
}

/// The `VNML` and `VHGT` chunks of `Save`.
#[allow(clippy::cast_possible_truncation)] // the exe stores these as bytes on purpose
fn save_heights_and_normals(e: &mut Engine, this: u32) {
    let data = loaded_data(e, this);
    let vertices = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
    let normals = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
    let mut heights = vec![0i32; CHUNK_VERTICES];
    let mut normal_bytes = vec![0u8; CHUNK_VERTICES * 3];
    for quadrant in 0..QUADRANTS as i32 {
        for (vertex, grid) in quadrant_grid_cells(quadrant) {
            let position = element(e, vertices, quadrant as u32).wrapping_add(vertex * 12);
            let height = e.mem.f32(position.wrapping_add(8));
            heights[grid] = e.call(FLOAT_TO_INT, &args![height]).i32() >> 3;
            let normal = element(e, normals, quadrant as u32).wrapping_add(vertex * 12);
            e.call(NI_POINT3_NORMALIZE, &args![normal]);
            for axis in 0..3 {
                let scaled =
                    f64::from(e.mem.f32(normal.wrapping_add(4 * axis))) * e.global::<f64>(F64_127);
                normal_bytes[grid * 3 + axis as usize] = e.call(FTOL2, &args![scaled]).u32() as u8;
            }
        }
    }
    e.with_stack(0xcc3, |e, buffer| {
        e.mem.write(buffer.addr(), &normal_bytes);
        e.call(
            FORM_ADD_CHUNK_ARRAY,
            &args![CHUNK_NORMALS, buffer, 0xcc3u32],
        );
    });
    let mut previous = heights[0];
    let base = heights[0] as f32;
    let mut clamped = false;
    let mut steps = vec![0u8; CHUNK_VERTICES];
    for index in 0..CHUNK_VERTICES {
        let difference = heights[index].wrapping_sub(previous);
        let magnitude = e.call(INT_ABS, &args![difference]).i32();
        if magnitude >= 0x80 {
            clamped = true;
            steps[index] = if heights[index] > previous {
                0x7f
            } else {
                0x81
            };
        } else {
            steps[index] = difference as u8;
        }
        if (index + 1) % 0x21 == 0 {
            previous = heights[index - 32];
        } else if !clamped {
            previous = heights[index];
        } else {
            previous = (steps[index] as i8 as i32).wrapping_add(previous);
        }
    }
    e.with_stack(0x448, |e, chunk| {
        e.mem.set_f32(chunk.addr(), base);
        e.mem.write(chunk.addr().wrapping_add(4), &steps);
        if is_big_endian(e) {
            e.call(SWAP_WORD, &args![chunk]);
        }
        e.call(FORM_ADD_CHUNK_DATA, &args![CHUNK_HEIGHTS, chunk, 0x448u32]);
        if is_big_endian(e) {
            e.call(SWAP_WORD, &args![chunk]);
        }
    });
    if clamped {
        let (x, y) = cell_coordinates(e, this);
        e.call(LOG_MESSAGE, &args![SAVE_HEIGHT_ERROR, x, y]);
    }
}

/// The `VCLR` chunk of `Save`.
#[allow(clippy::cast_possible_truncation)] // the exe stores these as bytes on purpose
fn save_colors(e: &mut Engine, this: u32) {
    let data = loaded_data(e, this);
    let colors = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
    let mut bytes = vec![0u8; CHUNK_VERTICES * 3];
    for quadrant in 0..QUADRANTS as i32 {
        for (vertex, grid) in quadrant_grid_cells(quadrant) {
            let color = element(e, colors, quadrant as u32).wrapping_add(vertex * 16);
            for axis in 0..3 {
                let scaled =
                    f64::from(e.mem.f32(color.wrapping_add(4 * axis))) * e.global::<f64>(F64_255);
                bytes[grid * 3 + axis as usize] = fistp_chop(scaled) as u8;
            }
        }
    }
    e.with_stack(0xcc3, |e, buffer| {
        e.mem.write(buffer.addr(), &bytes);
        e.call(FORM_ADD_CHUNK_ARRAY, &args![CHUNK_COLORS, buffer, 0xcc3u32]);
    });
}

/// Writes one 8-byte `BTXT` or `ATXT` record (form id, quadrant, layer), byte swapped around the
/// write when the writer is big-endian.
#[allow(clippy::cast_possible_truncation)] // a small index or quadrant, cut on purpose
fn save_texture_record(e: &mut Engine, tag: u32, form_id: u32, quadrant: u32, layer: u16) {
    e.with_stack(8, |e, record| {
        e.mem.set_u32(record.addr(), form_id);
        e.mem.set_u8(record.addr().wrapping_add(4), quadrant as u8);
        e.mem.set_u16(record.addr().wrapping_add(6), layer);
        if is_big_endian(e) {
            typed_call!(FAMILY, 0x0053_5a60, fn_00535a60(e, record.addr()));
        }
        e.call(FORM_ADD_CHUNK_DATA, &args![tag, record, 8u32]);
        if is_big_endian(e) {
            typed_call!(FAMILY, 0x0053_5a60, fn_00535a60(e, record.addr()));
        }
    });
}

/// The word at `field + 4 * index` of the land's loaded data.
fn data_slot(e: &mut Engine, this: u32, field: u32, index: u32) -> u32 {
    let data = loaded_data(e, this);
    e.mem.u32(data.wrapping_add(field).wrapping_add(4 * index))
}

/// The `BTXT`, `ATXT` and `VTXT` chunks of `Save`.
#[allow(clippy::cast_possible_truncation)] // the exe stores these as 16-bit words on purpose
fn save_textures(e: &mut Engine, this: u32) {
    e.call(LAND_FLUSH_WARNINGS, &args![this]);
    for quadrant in 0..QUADRANTS {
        let texture = data_slot(e, this, LoadedLandData::pDefQuadTexture.off, quadrant);
        if texture != 0 {
            let default_texture = typed_call!(FAMILY, 0x0053_5ae0, fn_00535ae0(e));
            if texture != default_texture {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, texture));
                save_texture_record(e, CHUNK_BASE_TEXTURE, form_id, quadrant, 0xffff);
            }
        }
        let layers = data_slot(e, this, LoadedLandData::pQuadTextureArray.off, quadrant);
        if layers == 0 {
            continue;
        }
        for layer in 0..6u32 {
            let texture = e.mem.u32(layers.wrapping_add(4 * layer));
            if texture == 0 {
                continue;
            }
            let default_texture = typed_call!(FAMILY, 0x0053_5ae0, fn_00535ae0(e));
            let form_id = if texture == default_texture {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, texture))
            };
            save_texture_record(e, CHUNK_ADDITIONAL_TEXTURE, form_id, quadrant, layer as u16);
            let mut entries: Vec<(u16, f32)> = Vec::new();
            for vertex in 0..QUADRANT_VERTICES {
                if data_slot(e, this, LoadedLandData::ppPercentArrays.off, quadrant) != 0 {
                    let opacity = e
                        .call(LAND_LAYER_OPACITY, &args![this, quadrant, vertex, layer])
                        .f32();
                    if opacity > 0.0 {
                        entries.push((vertex as u16, opacity));
                    }
                }
            }
            if entries.is_empty() {
                continue;
            }
            let count = entries.len() as u32;
            e.with_stack(count * 8, |e, buffer| {
                for (i, (position, opacity)) in entries.iter().enumerate() {
                    let entry = buffer.addr().wrapping_add(8 * i as u32);
                    e.mem.set_u16(entry, *position);
                    e.mem.set_f32(entry.wrapping_add(4), *opacity);
                }
                if is_big_endian(e) {
                    for i in 0..count {
                        typed_call!(
                            FAMILY,
                            0x0053_5aa0,
                            fn_00535aa0(e, buffer.addr().wrapping_add(8 * i))
                        );
                    }
                }
                e.call(
                    FORM_ADD_CHUNK_DATA,
                    &args![CHUNK_VERTEX_TEXTURE, buffer, count * 8],
                );
                if is_big_endian(e) {
                    for i in 0..count {
                        typed_call!(
                            FAMILY,
                            0x0053_5aa0,
                            fn_00535aa0(e, buffer.addr().wrapping_add(8 * i))
                        );
                    }
                }
            });
        }
    }
}

// Typed from 00538c00
/// Builds the Havok MOPP code object of a land from `size` bytes at `data` and stores it at `out`.
pub fn fn_00538c00(e: &mut Engine, _unused_0: u32, data: u32, size: u32, out: u32) -> bool {
    let mut built = false;
    if data != 0 && size != 0 && out != 0 {
        let memory = e.call(MOPP_ALLOCATE, &args![0x30u32]).u32();
        let object = if memory == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x0053_8d70, fn_00538d70(e, memory))
        };
        e.mem.set_u32(out, object);
        if size > 0x10 {
            e.call(
                MEMORY_COPY,
                &args![object.wrapping_add(0x10), data, 0x10u32],
            );
            let remaining = size - 0x10;
            if remaining != 0 {
                e.call(
                    MOPP_ARRAY_SET_SIZE,
                    &args![object.wrapping_add(0x20), remaining],
                );
                let buffer = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, object.wrapping_add(0x20))
                );
                e.call(
                    MEMORY_COPY,
                    &args![buffer, data.wrapping_add(0x10), remaining],
                );
                built = true;
            }
        }
        if !built {
            if object != 0 {
                e.vcall(object, 0, &args![1u32]);
            }
            e.mem.set_u32(out, 0);
        }
    }
    built
}

// Typed from 00538d70
/// Constructor of the Havok MOPP code object. Returns `this`.
pub fn fn_00538d70(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_8ef0, fn_00538ef0(e, this));
    e.mem.set_u32(this, HAVOK_MOPP_CODE_VTABLE);
    e.call(MOPP_MEMBER_CONSTRUCT_A, &args![this.wrapping_add(0x10)]);
    e.call(MOPP_MEMBER_CONSTRUCT_B, &args![this.wrapping_add(0x20)]);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.wrapping_add(0x2c))
    );
    typed_call!(FAMILY, 0x0053_8f40, fn_00538f40(e, this.wrapping_add(0x10)));
    e.call(MOPP_MEMBER_FINISH, &args![this.wrapping_add(0x2c), 2u32]);
    this
}

// Typed from 00538e10
/// Destructor body of the referenced-object base: stores its vtable and runs `fn_00538e30`.
pub fn fn_00538e10(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, HAVOK_REFERENCED_OBJECT_VTABLE);
    typed_call!(FAMILY, 0x0053_8e30, fn_00538e30(e, this));
}

// Typed from 00538e30
/// Destructor body of the Havok base object: stores its vtable.
pub fn fn_00538e30(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, HAVOK_BASE_OBJECT_VTABLE);
}

// Typed from 00538e50
/// `hkBaseObject::_scalar_deleting_destructor_` (Xbox PDB): the destructor body `fn_00538e30`,
/// then the allocator's free when bit 0 of `flags` is set. Returns `this`.
pub fn hk_base_object_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_8e30, fn_00538e30(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 00538e80
/// Scalar deleting destructor of the referenced-object base (vtable `0102e378`).
pub fn fn_00538e80(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_8e10, fn_00538e10(e, this));
    if flags & 1 != 0 {
        typed_call!(FAMILY, 0x0053_8eb0, fn_00538eb0(e, this));
    }
    this
}

// Typed from 00538eb0
/// Gives the object back to the Havok allocator.
pub fn fn_00538eb0(e: &mut Engine, object: u32) {
    let router = e.call(HAVOK_MEMORY_ROUTER, &args![]).u32();
    let allocator = e.call(HAVOK_ALLOCATOR_OF_ROUTER, &args![router]).u32();
    let size = u32::from(e.mem.u16(object.wrapping_add(4)));
    e.vcall(allocator, 8, &args![object, size]);
}

// Typed from 00538ef0
/// Constructor of the referenced-object base. Returns `this`.
pub fn fn_00538ef0(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_8f20, fn_00538f20(e, this));
    e.mem.set_u32(this, HAVOK_REFERENCED_OBJECT_VTABLE);
    e.mem.set_u16(this.wrapping_add(6), 1);
    this
}

// Typed from 00538f20
/// Constructor of the Havok base object: stores its vtable. Returns `this`.
pub fn fn_00538f20(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, HAVOK_BASE_OBJECT_VTABLE);
    this
}

// Typed from 00538f40
/// Clears the 16 bytes at `this` (the code stores a zeroed `XMM` register).
pub fn fn_00538f40(e: &mut Engine, this: u32) {
    for word in 0..4 {
        e.mem.set_u32(this.wrapping_add(4 * word), 0);
    }
}

// Typed from 00538f80
/// `hkpMoppCode::_scalar_deleting_destructor_` (Xbox PDB). Returns `this`.
pub fn hkp_mopp_code_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0053_8fb0, fn_00538fb0(e, this));
    if flags & 1 != 0 {
        typed_call!(FAMILY, 0x0053_8eb0, fn_00538eb0(e, this));
    }
    this
}

// Typed from 00538fb0
/// Destructor of the Havok MOPP code object.
pub fn fn_00538fb0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, HAVOK_MOPP_CODE_VTABLE);
    e.call(MOPP_ARRAY_DESTRUCT, &args![this.wrapping_add(0x20)]);
    typed_call!(FAMILY, 0x0053_8e10, fn_00538e10(e, this));
}

// Typed from 00539010
/// Runs the form method `00484730` with `flag`, and when `flag` is set and the land has a parent
/// cell, calls slot `0xc8` of that cell's vtable with 1.
pub fn fn_00539010(e: &mut Engine, this: u32, flag: u8) {
    e.call(FORM_FLAG_SETTER, &args![this, flag]);
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    if flag != 0 && cell != 0 {
        e.vcall(cell, CELL_SLOT_MARK, &args![1u32]);
    }
}

// Typed from 00539060
/// Slot `0x3c` of the land's vtable: whether the land saves `form`.
pub fn fn_00539060(e: &mut Engine, this: u32, form: u32) -> u8 {
    let child_cell = this.wrapping_add(CHILD_CELL_OFFSET);
    let kind = e.call(FORM_TYPE, &args![form]).u32();
    if !e.call(TYPE_IS_REFERENCE_KIND, &args![kind]).bool() {
        let cell = e.vcall(child_cell, CHILD_CELL_PARENT_SLOT, &args![]).u32();
        return e.vcall(cell, CELL_SLOT_REFERENCE_CHECK, &args![form]).u8();
    }
    let owner = form_cast(e, form, RTTI_TES_CHILD_CELL);
    let other_cell = e.vcall(owner, 0, &args![]).u32();
    let own_cell = e.vcall(child_cell, CHILD_CELL_PARENT_SLOT, &args![]).u32();
    if other_cell != own_cell {
        let cell = e.vcall(child_cell, CHILD_CELL_PARENT_SLOT, &args![]).u32();
        return e
            .vcall(cell, CELL_SLOT_REFERENCE_CHECK, &args![other_cell])
            .u8();
    }
    let kind = e.call(FORM_TYPE, &args![form]).u32();
    match kind {
        0x3a..=0x40 | 0x69 => {
            let reference = form_cast(e, form, RTTI_TES_OBJECT_REFR);
            if reference != 0 && !e.call(GET_REF_PERSISTS, &args![reference]).bool() {
                1
            } else {
                0
            }
        }
        0x43 => 1,
        _ => 0,
    }
}

// Typed from 005391d0
/// Slot `0x38` of the land's vtable, on a save reference record `reference`.
pub fn fn_005391d0(e: &mut Engine, this: u32, reference: u32) -> u8 {
    if reference == 0 || e.mem.u32(reference) != e.global::<u32>(SAVE_REFERENCE_MARKER) {
        return 0;
    }
    let kind = e.mem.u32(reference.wrapping_add(0xc));
    if (8..=9).contains(&kind) {
        let id = e.mem.u32(reference.wrapping_add(8));
        let form = e.call(FORM_LOOKUP_BY_ID, &args![id]).u32();
        let cell = form_cast(e, form, RTTI_TES_OBJECT_CELL);
        if cell != 0 {
            let _same = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) == cell;
        }
        0
    } else {
        let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        e.vcall(cell, CELL_SLOT_REFERENCE_OWNED, &args![reference])
            .u8()
    }
}

// Typed from 00539280
/// Slot `0x110` of the land's vtable, on a save reference record `reference` and two flag bytes.
pub fn fn_00539280(e: &mut Engine, this: u32, reference: u32, flag: u8, second_flag: u8) -> u8 {
    if reference == 0 || e.mem.u32(reference) != e.global::<u32>(SAVE_REFERENCE_MARKER) {
        return 0;
    }
    let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let kind = e.mem.u32(reference.wrapping_add(0xc));
    match kind {
        6 => {
            if flag == 0 {
                return 0;
            }
        }
        8 | 9 => {}
        _ => {
            if flag == 0 {
                return 0;
            }
            return e
                .vcall(
                    cell,
                    CELL_SLOT_SAVE_CHECK,
                    &args![reference, flag, second_flag],
                )
                .u8();
        }
    }
    let id = e.mem.u32(reference.wrapping_add(8));
    if e.call(FORM_ID_IN_CELL_FILE, &args![cell, id]).bool() {
        let kind = e.mem.u32(reference.wrapping_add(0xc));
        if kind == 8 {
            0
        } else {
            1
        }
    } else {
        0
    }
}

// Typed from 00539360
/// Slot `0x114` of the land's vtable: fills the save reference record `out` for the record
/// `reference`.
pub fn fn_00539360(e: &mut Engine, this: u32, out: u32, reference: u32) {
    if out == 0 {
        return;
    }
    e.mem.set_u32(out, 0);
    if reference == 0 {
        return;
    }
    let cell = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let parent = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
    let kind = e.mem.u32(reference.wrapping_add(0xc));
    match kind {
        3 | 5 => {
            let save_id = e.call(CELL_SAVE_ID, &args![cell]).u32();
            if e.mem.u32(reference.wrapping_add(8)) == save_id {
                let marker = e.global::<u32>(SAVE_REFERENCE_MARKER);
                e.mem.set_u32(out, marker);
                e.mem.set_u32(out.wrapping_add(0xc), 6);
                e.mem.set_u32(out.wrapping_add(8), form_id);
                e.mem.set_u32(out.wrapping_add(4), 0);
                e.mem.set_u32(out.wrapping_add(0x10), 0);
            }
        }
        6 if e.mem.u32(reference.wrapping_add(8)) == form_id => {
            let marker = e.global::<u32>(SAVE_REFERENCE_MARKER);
            e.mem.set_u32(out, marker);
            e.mem.set_u32(out.wrapping_add(0xc), 9);
            let parent = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
            e.mem.set_u32(out.wrapping_add(8), form_id);
            e.mem.set_u32(out.wrapping_add(4), 0);
            e.mem.set_u32(out.wrapping_add(0x10), 0);
        }
        _ => {}
    }
}

// Typed from 00539460
/// Whether any of the flag bits 1 (heights), 4 (textures) or 2 (colours) of the land's data is set.
pub fn fn_00539460(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off))
        & (FLAG_HEIGHTS | FLAG_COLORS | FLAG_TEXTURES)
        != 0
}

// Typed from 005394a0
/// Whether flag bit 8 of the land's data (the vertex data is loaded) is set.
pub fn fn_005394a0(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off)) & FLAG_LOADED != 0
}

// Typed from 005394c0
/// Sets or clears flag bit 8 of the land's data (the vertex data is loaded).
pub fn fn_005394c0(e: &mut Engine, this: u32, loaded: bool) {
    let data = e.mem.u32(this.wrapping_add(TESObjectLAND::Data.off));
    let data = if loaded {
        data | FLAG_LOADED
    } else {
        data & !FLAG_LOADED
    };
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::Data.off), data);
}

// Typed from 00539500
/// Allocates the loaded data of a land that has none (or has no vertex array).
pub fn fn_00539500(e: &mut Engine, this: u32, source: u32) -> bool {
    let existing = loaded_data(e, this);
    if existing != 0
        && e.mem
            .u32(existing.wrapping_add(LoadedLandData::ppVertices.off))
            != 0
    {
        return false;
    }
    let memory = e.call(ALLOCATE, &args![0xa4u32]).u32();
    let data = if memory == 0 {
        0
    } else {
        e.call(LOADED_LAND_DATA_CONSTRUCT, &args![memory]).u32()
    };
    e.mem
        .set_u32(this.wrapping_add(TESObjectLAND::pLoadedData.off), data);
    let cell = e.mem.u32(this.wrapping_add(TESObjectLAND::pParentCell.off));
    let x = e.call(CELL_GET_DATA_X, &args![cell]).i32();
    e.mem
        .set_i32(data.wrapping_add(LoadedLandData::iCellX.off), x);
    let y = e.call(CELL_GET_DATA_Y, &args![cell]).i32();
    e.mem
        .set_i32(data.wrapping_add(LoadedLandData::iCellY.off), y);
    for field in [
        LoadedLandData::ppVertices.off,
        LoadedLandData::ppColorsA.off,
        LoadedLandData::ppNormals.off,
        LoadedLandData::ppNormalsSet.off,
    ] {
        let array = e.call(ALLOCATE, &args![0x10u32]).u32();
        e.mem.set_u32(data.wrapping_add(field), array);
    }
    let default_height = e.call(LAND_DEFAULT_HEIGHT, &args![this]).f32();
    for quadrant in 0..QUADRANTS {
        let slot = 4 * quadrant;
        let vertices =
            allocate_vector(e, 0xd8c, 12, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
        let array = e.mem.u32(data.wrapping_add(LoadedLandData::ppVertices.off));
        e.mem.set_u32(array.wrapping_add(slot), vertices);
        let colors = allocate_vector(e, 0x1210, 16, QUADRANT_VERTICES, NI_COLOR_DEFAULT_CONSTRUCT);
        let array = e.mem.u32(data.wrapping_add(LoadedLandData::ppColorsA.off));
        e.mem.set_u32(array.wrapping_add(slot), colors);
        let normals = allocate_vector(e, 0xd8c, 12, QUADRANT_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
        let array = e.mem.u32(data.wrapping_add(LoadedLandData::ppNormals.off));
        e.mem.set_u32(array.wrapping_add(slot), normals);
        let flags = e.call(ALLOCATE, &args![0x121u32]).u32();
        let array = e
            .mem
            .u32(data.wrapping_add(LoadedLandData::ppNormalsSet.off));
        e.mem.set_u32(array.wrapping_add(slot), flags);
        let percent = e.call(ALLOCATE, &args![0x484u32]).u32();
        e.mem.set_u32(
            data.wrapping_add(LoadedLandData::ppPercentArrays.off + slot),
            percent,
        );
        let default_texture = typed_call!(FAMILY, 0x0053_5ae0, fn_00535ae0(e));
        e.mem.set_u32(
            data.wrapping_add(LoadedLandData::pDefQuadTexture.off + slot),
            default_texture,
        );
        let layers = e.call(ALLOCATE, &args![0x18u32]).u32();
        e.mem.set_u32(
            data.wrapping_add(LoadedLandData::pQuadTextureArray.off + slot),
            layers,
        );
        if source != 0 && loaded_data(e, source) != 0 {
            continue;
        }
        let blocks = e.global::<u32>(DEFAULT_VERTEX_BLOCKS + slot);
        e.call(MEMORY_COPY, &args![vertices, blocks, 0xd8cu32]);
        let defaults = e.global::<u32>(DEFAULT_COLORS);
        e.call(MEMORY_COPY, &args![colors, defaults, 0x1210u32]);
        let defaults = e.global::<u32>(DEFAULT_NORMALS);
        e.call(MEMORY_COPY, &args![normals, defaults, 0xd8cu32]);
        let defaults = e.global::<u32>(DEFAULT_NORMAL_SET);
        e.call(MEMORY_COPY, &args![flags, defaults, 0x121u32]);
        if default_height != e.global::<f32>(F32_MINUS_2048) {
            for vertex in 0..QUADRANT_VERTICES {
                e.mem.set_f32(
                    vertices.wrapping_add(8).wrapping_add(vertex * 12),
                    default_height,
                );
            }
        }
        let block = e.call(ALLOCATE, &args![0x2420u32]).u32();
        e.call(MEMORY_SET, &args![block, 0u32, 0x2420u32]);
        for entry in 0..QUADRANT_VERTICES {
            e.mem.set_u32(
                percent.wrapping_add(4 * entry),
                block.wrapping_add(0x20 * entry),
            );
        }
        e.call(MEMORY_SET, &args![layers, 0u32, 0x18u32]);
    }
    true
}
