//! PC layouts and shared addresses for distant terrain.

use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
pub use crate::pathing::layout::{SimpleArray, SimpleArrayImage};
use engine_core::ptr::{Inline, Ptr};

image! {
    /// Allocated by TESWorldSpace at 00584b62 and initialized at 006fc490.
    pub struct BGSTerrainManager / BGSTerrainManagerImage: 0x3c {
        0x00 world: Ptr = u32,
        0x04 root: Ptr<BGSTerrainNode> = u32,
        0x08 lod_root: Ptr = u32,
        0x0c water_root: Ptr = u32,
        0x10 min_x: i16,
        0x12 min_y: i16,
        0x14 max_x: i16,
        0x16 max_y: i16,
        0x18 max_level: u32,
        0x1c min_level: u32,
        0x20 root_level: u32,
        0x24 block_level: u32,
        0x28 needs_immediate_update: u8,
        0x29 has_lod: u8,
        0x2a _pad: [u8; 2],
        0x2c trees_queued_to_hide: Inline<SimpleArray> = SimpleArrayImage,
    }

    /// The constructor at 006fd210 allocates children of the same size, with a four-word child array.
    pub struct BGSTerrainNode / BGSTerrainNodeImage: 0x60 {
        0x00 manager: Ptr<BGSTerrainManager> = u32,
        0x04 level: u32,
        0x08 base_x: i16,
        0x0a base_y: i16,
        0x0c has_geometry: u8,
        0x0d children_loaded: u8,
        0x0e _pad0: [u8; 2],
        0x10 chunk: Ptr<BGSTerrainChunk> = u32,
        0x14 object_block: Ptr<BGSDistantObjectBlock> = u32,
        0x18 tree_block: Ptr<BGSDistantTreeBlock> = u32,
        0x1c _unknown: [u8; 4],
        0x20 children: [u32; 4],
        0x30 parent: Ptr<BGSTerrainNode> = u32,
        0x34 center: Inline<NiPoint3> = NiPoint3Image,
        0x40 corner_radius: f32,
        0x44 split_distance: f32,
        0x48 start_morph_distance: f32,
        0x4c end_morph_distance: f32,
        0x50 fade_start_time: u32,
        0x54 texture_fading: u8,
        0x55 _pad1: [u8; 3],
        0x58 parent_position: u32,
        0x5c persistent: u8,
        0x5d split: u8,
        0x5e _pad2: [u8; 2],
    }

    /// The chunk allocated at 006fdb7c and initialized at 006fa210.
    pub struct BGSTerrainChunk / BGSTerrainChunkImage: 0x30 {
        0x00 node: Ptr<BGSTerrainNode> = u32,
        0x04 mesh: Ptr = u32,
        0x08 water: Ptr = u32,
        0x0c reflected_water: Ptr = u32,
        0x10 scene_node: Ptr = u32,
        0x14 water_node: Ptr = u32,
        0x18 reflected_water_node: Ptr = u32,
        0x1c water_reference: Ptr = u32,
        0x20 reflected_water_reference: Ptr = u32,
        0x24 load_task: Ptr<BGSTerrainChunkLoadTask> = u32,
        0x28 done_loading: u8,
        0x29 attached: u8,
        0x2a prepared: u8,
        0x2b _pad: u8,
        0x2c lighting_property: Ptr = u32,
    }

    /// The object block allocated by the node at 006fe051.
    pub struct BGSDistantObjectBlock / BGSDistantObjectBlockImage: 0x2c {
        0x00 node: Ptr<BGSTerrainNode> = u32,
        0x04 mesh: Ptr = u32,
        0x08 scene_node: Ptr = u32,
        0x0c old_mesh: Ptr = u32,
        0x10 stinger: Ptr = u32,
        0x14 old_stinger: Ptr = u32,
        0x18 load_task: Ptr<BGSDistantObjectBlockLoadTask> = u32,
        0x1c stinger_task: Ptr<BGSDistantObjectBlockLoadTask> = u32,
        0x20 done_loading: u8,
        0x21 attached: u8,
        0x22 prepared: u8,
        0x23 high_priority: u8,
        0x24 detach_flag: u8,
        0x25 _pad: [u8; 3],
        0x28 detach_count: u32,
    }

    /// The tree block allocated at 006fe3d1 and initialized at 006f7540.
    pub struct BGSDistantTreeBlock / BGSDistantTreeBlockImage: 0x4c {
        0x00 load_task: Ptr<BGSDistantTreeBlockLoadTask> = u32,
        0x04 groups: Inline<SimpleArray> = SimpleArrayImage,
        0x14 instances: Inline<TreeMap> = TreeMapImage,
        0x24 groups_by_type: Inline<TreeMap> = TreeMapImage,
        0x34 trees_queued_to_hide: Inline<SimpleArray> = SimpleArrayImage,
        0x44 node: Ptr<BGSTerrainNode> = u32,
        0x48 loaded: u8,
        0x49 attached: u8,
        0x4a _pad: [u8; 2],
    }

    pub struct BGSTerrainChunkLoadTask / BGSTerrainChunkLoadTaskImage: 0x60 {
        0x00 vtable: u32,
        0x04 queued_file_entry: [u32; 11],
        0x30 finished_queuing: u8,
        0x31 _pad0: [u8; 3],
        0x34 x: u32,
        0x38 y: u32,
        0x3c level: u32,
        0x40 chunk: Ptr<BGSTerrainChunk> = u32,
        0x44 world: Ptr = u32,
        0x48 mesh: Ptr = u32,
        0x4c water: Ptr = u32,
        0x50 reflected_water: Ptr = u32,
        0x54 scene_node: Ptr = u32,
        0x58 canceled: u8,
        0x59 _pad1: [u8; 7],
    }

    pub struct BGSDistantObjectBlockLoadTask / BGSDistantObjectBlockLoadTaskImage: 0x58 {
        0x00 vtable: u32,
        0x04 queued_file_entry: [u32; 11],
        0x30 finished_queuing: u8,
        0x31 _pad0: [u8; 3],
        0x34 x: u32,
        0x38 y: u32,
        0x3c level: u32,
        0x40 block: Ptr<BGSDistantObjectBlock> = u32,
        0x44 world: Ptr = u32,
        0x48 mesh: Ptr = u32,
        0x4c scene_node: Ptr = u32,
        0x50 canceled: u8,
        0x51 stinger: u8,
        0x52 _pad1: [u8; 6],
    }

    pub struct BGSDistantTreeBlockLoadTask / BGSDistantTreeBlockLoadTaskImage: 0x48 {
        0x00 vtable: u32,
        0x04 queued_file_entry: [u32; 11],
        0x30 block: Ptr<BGSDistantTreeBlock> = u32,
        0x34 finished_queuing: u8,
        0x35 _pad0: [u8; 3],
        0x38 x: u32,
        0x3c y: u32,
        0x40 level: u32,
        0x44 canceled: u8,
        0x45 file_exists: u8,
        0x46 _pad1: [u8; 2],
    }

    /// The embedded head of a BSSimpleList and the shape of its later nodes.
    pub struct SimpleList / SimpleListImage: 0x08 {
        0x00 item: u32,
        0x04 next: Ptr<SimpleList> = u32,
    }

    /// BSMapBase for both tree maps. Slots 1 and 2 hash and compare the integer key.
    pub struct TreeMap / TreeMapImage: 0x10 {
        0x00 vtable: u32,
        0x04 bucket_count: u32,
        0x08 buckets: Ptr<u32> = u32,
        0x0c size: u32,
    }

    pub struct TreeMapItem / TreeMapItemImage: 0x0c {
        0x00 next: Ptr<TreeMapItem> = u32,
        0x04 key: u32,
        0x08 value: u32,
    }

    pub struct TreeType / TreeTypeImage: 0x20 {
        0x00 id: u32,
        0x04 width: f32,
        0x08 height: f32,
        0x0c uv: [f32; 4],
        0x1c geometry: Ptr = u32,
    }

    pub struct TreeGroup / TreeGroupImage: 0x20 {
        0x00 tree_type: Ptr<TreeType> = u32,
        0x04 geometry: Ptr = u32,
        0x08 instances: Inline<SimpleArray> = SimpleArrayImage,
        0x18 index: u32,
        0x1c shader_current: u8,
        0x1d _pad: [u8; 3],
    }

    pub struct TreeInstance / TreeInstanceImage: 0x20 {
        0x00 position: Inline<NiPoint3> = NiPoint3Image,
        0x0c rotation: f32,
        0x10 scale: f32,
        0x14 id: u32,
        0x18 group: u32,
        0x1c hidden: u8,
        0x1d _pad: [u8; 3],
    }
}

pub const OBJECT_TASK_VTABLE: u32 = 0x0106_dc3c;
pub const TREE_TASK_VTABLE: u32 = 0x0106_ded0;
pub const CHUNK_TASK_VTABLE: u32 = 0x0106_e1dc;
pub const TREE_INSTANCE_MAP_VTABLE: u32 = 0x0106_df38;
pub const TREE_GROUP_MAP_VTABLE: u32 = 0x0106_df58;
pub const TREE_INSTANCE_ARRAY_VTABLE: u32 = 0x0106_df78;
pub const TREE_GROUP_ARRAY_VTABLE: u32 = 0x0106_df8c;
pub const TREE_INSTANCE_MAP_BASE_VTABLE: u32 = 0x0106_dfa0;
pub const TREE_GROUP_MAP_BASE_VTABLE: u32 = 0x0106_dfc0;
pub const TREE_TYPE_ARRAY_VTABLE: u32 = 0x0106_dfe0;

pub const LOW_PRIORITY_BLOCK_COUNT: u32 = 0x011d_8510;
pub const HIGH_PRIORITY_BLOCK_COUNT: u32 = 0x011d_8514;
pub const BLOCKS_LOADED: u32 = 0x011d_8524;
pub const TREE_BLOCK_COUNT: u32 = 0x011d_8598;
pub const TREE_STATIC_DATA_LOADED: u32 = 0x011d_85a0;
pub const TREE_SHARED_STENCIL: u32 = 0x011d_85bc;
pub const TREE_SHARED_ALPHA: u32 = 0x011d_85c4;
pub const TREE_TYPES: u32 = 0x011d_85d0;
pub const TREE_ATLAS_TEXTURE: u32 = 0x011d_85e0;
pub const CHUNK_COUNT: u32 = 0x011d_85ec;
pub const CHUNKS_LOADED: u32 = 0x011d_8624;
pub const ACTIVE_MANAGER: u32 = 0x011d_8670;
pub const TES: u32 = 0x011d_ea10;
pub const PLAYER: u32 = 0x011d_ea3c;
pub const MODEL_LOADER: u32 = 0x011c_3b3c;
pub const TASK_MANAGER: u32 = 0x0120_2d98;
pub const TREE_SHADER_TEXTURE: u32 = 0x0120_07c4;

pub const WATER_LOD_SWITCH: u32 = 0x0119_f154;
pub const TERRAIN_UPDATE_ENABLED: u32 = 0x0119_f188;
pub const UPDATE_TERRAIN_SETTING: u32 = 0x011d_86ac;
pub const UPDATE_OBJECTS_SETTING: u32 = 0x011d_869c;
pub const UPDATE_TREES_SETTING: u32 = 0x011d_8680;
pub const WATER_LOD_SETTING: u32 = 0x011c_7adc;
pub const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
pub const MORPH_END_DISTANCE_MULT: u32 = 0x011d_86d4;
pub const SPLIT_DISTANCE_MULT: u32 = 0x011d_86e0;
pub const DETAIL_TEXTURE_SCALE: u32 = 0x011d_86f8;
pub const BLOCK_LOAD_DISTANCE_LOW: u32 = 0x011d_8724;
pub const TEXTURE_FADE_TIME: u32 = 0x011d_8740;
pub const MORPH_START_DISTANCE_MULT: u32 = 0x011d_8754;
pub const KEEP_LOW_DETAIL_TERRAIN: u32 = 0x011d_8760;
pub const BLOCK_LOAD_DISTANCE: u32 = 0x011d_877c;
pub const TREE_LOAD_DISTANCE: u32 = 0x011d_8788;

pub const ONE_HALF: u32 = 0x0101_1588;
pub const FLOAT_MAX: u32 = 0x0101_6970;

pub const SLOT_ARRAY_ALLOCATE: u32 = 0x4;
pub const SLOT_ARRAY_RESIZE: u32 = 0xc;
pub const SLOT_AS_GEOMETRY: u32 = 0x18;
pub const SLOT_AS_NODE: u32 = 0xc;
pub const SLOT_AS_SEGMENTED_TRI_SHAPE: u32 = 0x28;
pub const SLOT_ATTACH_CHILD: u32 = 0xdc;
pub const SLOT_CLONE_PROPERTY: u32 = 0xb0;
pub const SLOT_DELETE_WATER_REFERENCE: u32 = 0x10;
pub const SLOT_DETACH_CHILD: u32 = 0xe8;
pub const SLOT_FILE_DELETE: u32 = 0x0;
pub const SLOT_FORM_NAME: u32 = 0x130;
pub const SLOT_GET_3D: u32 = 0x1d0;
pub const SLOT_GET_GEOMETRY_BOUND: u32 = 0xf8;
pub const SLOT_MAP_BUCKET: u32 = 0x4;
pub const SLOT_MAP_CLEAR_VALUE: u32 = 0x10;
pub const SLOT_MAP_KEYS_EQUAL: u32 = 0x8;
pub const SLOT_MAP_NEW_ITEM: u32 = 0x14;
pub const SLOT_MAP_SET_VALUE: u32 = 0xc;
pub const SLOT_POSITION: u32 = 0x1f4;
pub const SLOT_PRECACHE_MESH: u32 = 0xec;
pub const SLOT_SET_BOUND_CENTER: u32 = 0xb8;
pub const SLOT_SET_GEOMETRY_BOUND: u32 = 0xf4;
pub const SLOT_SET_TEXTURE: u32 = 0xf0;
pub const SLOT_SHADER_OWNER_DATA: u32 = 0x118;
pub const SLOT_TASK_CHECK_FINISHED: u32 = 0x28;
pub const SLOT_TASK_MANAGER_QUEUE: u32 = 0x48;
pub const SLOT_TASK_QUEUE: u32 = 0x20;
pub const SLOT_UPDATE_WORLD_BOUND: u32 = 0xbc;
pub const SLOT_WATER_CHILD_OBJECT: u32 = 0x14;

pub const WORD_SIZE: u32 = u32::BITS / 8;
pub const HALF_WORD_SIZE: u32 = u16::BITS / 8;
pub const POINT2_SIZE: u32 = 2 * WORD_SIZE;
pub const POINT2_Y: u32 = WORD_SIZE;
pub const MAX_PATH: u32 = 260;
pub const PADDED_PATH_SIZE: u32 = MAX_PATH + WORD_SIZE;
pub const DATA_PATH_PREFIX_LEN: u32 = 5;
pub const UPDATE_DATA_SIZE: u32 = 0xc;
pub const HEAP_CONTEXT_GUARD_SIZE: u32 = WORD_SIZE;
pub const HEAP_MANAGER: u32 = 0x22;
pub const HEAP_CHUNK: u32 = 0x23;
pub const HEAP_OBJECTS: u32 = 0x24;
pub const HEAP_TREES: u32 = 0x25;
pub const HEAP_SCOPE_MODE: u8 = 1;
pub const DELETE_STORAGE: u32 = 1;
pub const SHADER_CONSISTENCY: u32 = 0x4000;
pub const NI_ALPHA_PROPERTY_SIZE: u32 = 0x1c;
pub const BLOCK_FILE_TYPE: u32 = 3;
pub const DEFAULT_ARCHIVE: u32 = 0;
pub const NO_PATH_OUTPUT: u32 = 0;
pub const DEFAULT_FILE_SEARCH_FLAGS: u32 = 0;
pub const FILE_CHECK_SEARCH_FLAGS: u32 = 6;
pub const FILE_READ_MODE: u32 = 0;
pub const FILE_DELETE_STORAGE: u32 = 1;
pub const ATTACH_FIRST_AVAILABLE: u32 = 1;
pub const POINT3_OFFSETS: [u32; 3] = [NiPoint3::x.off, NiPoint3::y.off, NiPoint3::z.off];

pub const QUEUED_FILE_OPEN_MODE: u32 = 1;
pub const SHADER_FLAG_21: u32 = 0x21;
pub const LOD_ALPHA_THRESHOLD: u32 = 0x80;
pub const LOD_ALPHA_TEST_FUNCTION: u32 = 4;
