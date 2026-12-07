//! The Gamebryo geometry a [`BSTreeModel`] makes from its SpeedTree: a strip for each branch level, two
//! triangles for each leaf of a leaf level, and the billboard the tree is drawn as from afar.
//!
//! A vertex carries four floats for the wind: the weight and the matrix (times four, its first
//! register) of the sway, and two the branch and the leaf shader each use their own way.

use super::tree_model::{
    self, assign, at, drop_array, form_value, hold, new_object, operator_delete, pointer,
    release_pointer, speed_tree, BSTreeModel, ONE, POINTER_DESTRUCT, TEXTURES_CONSTRUCT,
    TEXTURES_DESTRUCT,
};
use super::{speedtree as scene_tree, trees, FAMILY};
use crate::speedtree::{geometry, speedtreert, tree_file};
use crate::{crt, dispatch, extra_data, facegen, image, magic, speedtree};
use engine_core::ptr::{Field, Layout, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, typed_call, Engine};

/// The geometry arrays' allocation (`cdecl(size)`).
const ALLOCATE_ARRAY: u32 = 0x00aa_1070;
/// The vector constructor iterator with a destructor (`stdcall(array, size, count, constructor,
/// destructor)`), and the constructors the two iterators run: `NiPointer`'s and the empty one of the
/// points and colours.
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const POINT_CONSTRUCT: u32 = 0x0068_15c0;

/// `NiTArray<u32>`: constructor (`this, size, growth`), `Add(&value)`, destructor.
const WORDS_CONSTRUCT: u32 = 0x0047_4790;
const WORDS_ADD: u32 = 0x0096_a610;
const WORDS_DESTRUCT: u32 = 0x0047_3f00;

/// `NiTriStripsData`'s, `NiTriShapeData`'s and `NiTriShape`'s constructors.
const STRIPS_DATA_CONSTRUCT: u32 = 0x00a7_5dc0;
const SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b630;
const SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
/// `NiGeometryData`'s setters: the consistency, the keep flags, the compress flags and the additional
/// data; the values the trees' static geometry gets and the method of strips with tangents.
const SET_CONSISTENCY: u32 = 0x00a6_7050;
const SET_KEEP_FLAGS: u32 = 0x0044_10d0;
const SET_COMPRESS_FLAGS: u32 = 0x0044_10f0;
const SET_ADDITIONAL_DATA: u32 = 0x00a6_7260;
const CONSISTENCY_STATIC: u32 = 0x4000;
const KEEP_POSITIONS_AND_INDICES: u32 = 0x11;
const NORMALS_WITH_TANGENTS: u32 = 0x1000;

/// The constructors of [`WindVertices`], of the branch and leaf shader properties and of the leaf
/// shader data, with the leaf shader data's other setters.
const WIND_VERTICES_CONSTRUCT: u32 = 0x00bb_33c0;
const BRANCH_PROPERTY_CONSTRUCT: u32 = 0x00bb_3070;
const LEAF_PROPERTY_CONSTRUCT: u32 = 0x00bb_3ba0;
const LEAF_DATA_CONSTRUCT: u32 = 0x00bb_3950;
const SET_CURVE_SCALAR: u32 = 0x0063_f790;
const SET_ROCK_SCALE: u32 = 0x0062_1b20;
const SET_ROCK_SPEED: u32 = 0x0081_9a50;
const SET_RUSTLE_SPEED: u32 = 0x0080_4cb0;
/// The wind engine's two speed scales.
const WIND_ROCK_SCALE: u32 = 0x0059_8040;
const WIND_RUSTLE_SCALE: u32 = 0x0079_2760;
/// The `TESObjectTREE` slots of the rock and rustle speeds, and the leaf property's slots that set its
/// texture and make the additional data of its vertices.
const TREE_ROCK_SPEED: u32 = 0x1c4;
const TREE_RUSTLE_SPEED: u32 = 0x1cc;
const PROPERTY_SET_TEXTURE: u32 = 0xdc;
const PROPERTY_ADDITIONAL_DATA: u32 = 0xf4;
/// Compares two leaf texture names (`cdecl`).
const COMPARE_NAMES: u32 = 0x0040_8b20;

/// `TESObjectTREE::CreateBillboardGeomData(0, &data)`, `NiAVObject::AttachProperty` and the lighting
/// property: its constructor, `LoadTextureSet(name, set)` with `"STBB"`, `SetFlag(flag, on)`, the texture
/// its slot +0x100 gets and its slot +0xe4.
const CREATE_BILLBOARD_DATA: u32 = 0x0051_c490;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00ba_8630;
const LOAD_TEXTURE_SET: u32 = 0x00b6_6ad0;
const BILLBOARD_SET_NAME: u32 = 0x0102_bf34;
const SET_FLAG: u32 = 0x0044_1130;
const SHARED_TEXTURE: u32 = 0x0065_6db0;
const PROPERTY_SLOT_100: u32 = 0x100;
const PROPERTY_SLOT_E4: u32 = 0xe4;
/// `BSShaderManager::PrepareObject`, the renderer, its `PrecacheGeometry` slot and what runs the
/// precaching.
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const RENDERER: u32 = 0x0043_c4b0;
const PRECACHE_GEOMETRY: u32 = 0xec;
const PERFORM_PRECACHE: u32 = 0x00e7_4120;

/// The normal that takes a NaN normal's place, 255.0 (`double`), the shade a full one becomes and the
/// y of the direction the billboard is made from (floats).
const DEFAULT_NORMAL: u32 = 0x011a_9484;
const BYTE_RANGE: u32 = 0x0101_e568;
const BRIGHTEST_SHADE: u32 = 0x0106_682c;
const BILLBOARD_DIRECTION_Y: u32 = 0x0101_2054;

/// `CSpeedTreeRT::GetGeometry`'s flags and the level that stands for the current one.
const BRANCHES: u32 = 1;
const LEAVES: u32 = 4;
const CURRENT_LEVEL: i16 = -1;
/// `CSpeedTreeRT::SGeometry`: its size and where the leaves are. The branches are at its start.
const RECORD_SIZE: u32 = 0x134;
const RECORD_LEAVES: u32 = 0x78;

image! {
    /// `CSpeedTreeRT::SGeometry::SIndexed` (Xbox PDB).
    pub struct Indexed / IndexedImage: 0x38 {
        0x00 m_nDiscreteLodLevel: u32,
        0x04 m_usNumStrips: u16,
        0x08 m_pStripLengths: u32,
        0x0C m_pStrips: u32,
        0x10 m_usVertexCount: u16,
        0x14 m_pColors: u32,
        0x18 m_pNormals: u32,
        0x1C m_pBinormals: u32,
        0x20 m_pTangents: u32,
        0x24 m_pCoords: u32,
        0x28 m_pTexCoords0: u32,
        0x2C m_pTexCoords1: u32,
        0x30 m_pWindWeights: u32,
        0x34 m_pWindMatrixIndices: u32,
    }

    /// `CSpeedTreeRT::SGeometry::SLeaf` (Xbox PDB).
    pub struct Leaves / LeavesImage: 0x3C {
        0x00 m_bIsActive: u8,
        0x04 m_fAlphaTestValue: u32,
        0x08 m_nDiscreteLodLevel: u32,
        0x0C m_usLeafCount: u16,
        0x10 m_pLeafMapIndices: u32,
        0x14 m_pLeafClusterIndices: u32,
        0x18 m_pCenterCoords: u32,
        /// A pointer to four texture coordinates for each leaf.
        0x1C m_pLeafMapTexCoords: u32,
        0x20 m_pLeafMapCoords: u32,
        0x24 m_pColors: u32,
        0x28 m_pNormals: u32,
        0x2C m_pBinormals: u32,
        0x30 m_pTangents: u32,
        0x34 m_pWindWeights: u32,
        0x38 m_pWindMatrixIndices: u32,
    }

    /// `CSpeedTreeRT::STextures` (Xbox PDB).
    pub struct Textures / TexturesImage: 0x1C {
        0x00 m_pBranchTextureFilename: u32,
        0x04 m_uiLeafTextureCount: u32,
        0x08 m_pLeafTextureFilenames: u32,
        0x0C m_uiFrondTextureCount: u32,
        0x10 m_pFrondTextureFilenames: u32,
        0x14 m_pCompositeFilename: u32,
        0x18 m_pSelfShadowFilename: u32,
    }

    /// The counted object (vtable `010b9488`) that holds the vertices' four wind floats for the shader
    /// properties.
    pub struct WindVertices / WindVerticesImage: 0x10 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 floats: u32,
        0x0C count: u16,
    }
}

// Typed from 006684d0
/// Gives the wind vertices their floats (`thiscall(this, floats, count)`, `RET 8`).
pub fn set_wind_vertices(e: &mut Engine, this: Ptr<WindVertices>, floats: u32, count: u16) {
    e.set(this, WindVertices::floats, floats);
    e.set(this, WindVertices::count, count);
}

// Typed from 006694c0
/// Stores the float at +0x14 (`thiscall(this, value)`, `RET 4`): the leaf shader data's rustle scale.
pub fn set_rustle_scale(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr() + 0x14, x87_quiet(value));
}

// Typed from 006698d0
/// What the counted pointer at +0x6c holds (`thiscall(this)`): a shader's vertex declaration.
pub fn shader_declaration(e: &mut Engine, this: Ptr) -> u32 {
    pointer(e, this.addr() + 0x6c)
}

/// A new array of null counted pointers, the count in the word before it; null when the allocation
/// fails.
fn new_pointer_array(e: &mut Engine, count: u16) -> Ptr {
    let count = u32::from(count);
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, count * 4 + 4)
    );
    if block.is_null() {
        return Ptr::NULL;
    }
    e.mem.set_u32(block.addr(), count);
    let array = block.byte_add(4);
    e.call(
        VECTOR_CONSTRUCT,
        &args![array, 4u32, count, POINTER_CONSTRUCT, POINTER_DESTRUCT],
    );
    array
}

/// New data and shader property arrays, each pointer set to null once more as the exe does.
fn new_level_arrays(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    levels: u16,
    arrays: [Field<BSTreeModel, Ptr>; 2],
) {
    for array in arrays {
        let made = new_pointer_array(e, levels);
        e.set(this, array, made);
    }
    for level in 0..levels {
        for array in arrays {
            let slot = level_slot(e, this, array, level);
            assign(e, slot, 0);
        }
    }
}

/// The address of a level's pointer.
fn level_slot(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    array: Field<BSTreeModel, Ptr>,
    level: u16,
) -> u32 {
    e.get(this, array).addr() + u32::from(level) * 4
}

/// What a level's pointer holds.
fn level_object(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    array: Field<BSTreeModel, Ptr>,
    level: u16,
) -> u32 {
    let slot = level_slot(e, this, array, level);
    pointer(e, slot)
}

/// `new` of `count` points or colours of `size` bytes. The exe runs their empty constructor over them.
fn new_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, count * size)
    )
    .addr();
    if block != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, block, size, crt::signed(count), POINT_CONSTRUCT)
        );
    }
    block
}

fn allocate_array(e: &mut Engine, bytes: u32) -> u32 {
    e.call(ALLOCATE_ARRAY, &args![bytes]).u32()
}

/// Fills the record with the level of one kind of geometry.
fn get_geometry(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    record: u32,
    kind: u32,
    branch_level: i16,
    leaf_level: i16,
) {
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_ab20,
        geometry::get_geometry(
            e,
            tree,
            record,
            kind,
            branch_level,
            CURRENT_LEVEL,
            leaf_level
        )
    );
}

fn construct_record(e: &mut Engine, record: u32) {
    typed_call!(
        FAMILY,
        0x00b0_29f0,
        scene_tree::geometry_new(e, Ptr::new(record))
    );
}

fn destruct_record(e: &mut Engine, record: u32) {
    typed_call!(
        FAMILY,
        0x00b0_2ac0,
        scene_tree::geometry_drop(e, Ptr::new(record))
    );
}

pub(super) fn get_textures(e: &mut Engine, this: Ptr<BSTreeModel>, textures: Ptr<Textures>) {
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_d040,
        tree_file::get_textures(e, tree, textures.addr())
    );
}

/// The SpeedTree's leaf size factor of each leaf level.
fn leaf_size_factors(e: &mut Engine, this: Ptr<BSTreeModel>) -> u32 {
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_cb10,
        geometry::get_leaf_lod_size_adjustments(e, tree)
    )
}

/// Copies `words` words, in order.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

/// The float at `at`, as `FLD` leaves it.
fn float(e: &Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

/// Entry `index` of an array of points, through a temporary point.
fn copy_point(e: &mut Engine, temporary: u32, points: u32, index: u32, to: u32) {
    let from = points.wrapping_add(index.wrapping_mul(12));
    let [x, y, z] = [0, 4, 8].map(|axis| float(e, from.wrapping_add(axis)));
    let made = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, temporary, x, y, z)
    );
    copy_words(e, made, to, 3);
}

/// A texture coordinate, through a temporary one.
fn store_coordinate(e: &mut Engine, temporary: u32, u: f32, v: f32, to: u32) {
    let made = typed_call!(
        dispatch::FAMILY,
        0x0045_2dc0,
        dispatch::math::point2_new(e, Ptr::new(temporary), u, v)
    );
    copy_words(e, made.addr(), to, 2);
}

/// A vertex's four wind floats, through a temporary colour.
fn store_wind(e: &mut Engine, temporary: u32, [a, b, c, d]: [f32; 4], to: u32) {
    let made = typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, temporary, a, b, c, d)
    );
    copy_words(e, made, to, 4);
}

/// The green byte of a SpeedTree colour over 255: its shade.
fn shade(e: &Engine, colour: u32) -> u32 {
    let green = f64::from((colour >> 8) & 0xff);
    x87_store32(x87_div(green, e.global::<f64>(BYTE_RANGE)))
}

/// The first register of a wind matrix: the byte at `at` times four, as a float.
fn wind_register(e: &Engine, at: u32) -> f32 {
    f32::from(u16::from(e.mem.u8(at)) * 4)
}

fn new_wind_vertices(e: &mut Engine) -> u32 {
    new_object(e, WindVertices::SIZE, |e, block| {
        e.call(WIND_VERTICES_CONSTRUCT, &args![block]).u32()
    })
}

fn fill_wind_vertices(e: &mut Engine, holder: u32, floats: u32, count: u16) {
    let vertices = Ptr::new(pointer(e, holder));
    typed_call!(
        FAMILY,
        0x0066_84d0,
        set_wind_vertices(e, vertices, floats, count)
    );
}

/// The flags every tree geometry gets: never changed again, positions and indices kept.
fn set_static(e: &mut Engine, data: impl Fn(&mut Engine) -> u32) {
    for (setter, value) in [
        (SET_CONSISTENCY, CONSISTENCY_STATIC),
        (SET_KEEP_FLAGS, KEEP_POSITIONS_AND_INDICES),
        (SET_COMPRESS_FLAGS, 1),
    ] {
        let data = data(e);
        e.call(setter, &args![data, value]);
    }
}

const BRANCH_ARRAYS: [Field<BSTreeModel, Ptr>; 2] = [
    BSTreeModel::pspBranchData,
    BSTreeModel::pspBranchShaderProperties,
];
const LEAF_ARRAYS: [Field<BSTreeModel, Ptr>; 2] = [
    BSTreeModel::pspLeafData,
    BSTreeModel::pspLeafShaderProperties,
];

/// The locals of [`create_branches`], behind its record.
#[derive(Clone, Copy)]
struct BranchLocals {
    record: Ptr<Indexed>,
    /// `NiTArray<u32>`: the SpeedTree vertices a level uses.
    used: Ptr,
    /// `NiPointer<WindVertices>`.
    wind: u32,
    point: u32,
    coordinate: u32,
    colour: u32,
    vertex: u32,
}

// Typed from 00667470
/// Makes the branch geometry (`thiscall(this)`): for each level its first strip, over the vertices that
/// strip uses, and a shader property. The SpeedTree's wind arrays are freed at the end.
pub fn create_branches(e: &mut Engine, this: Ptr<BSTreeModel>) {
    e.with_stack(0x180, |e, locals| {
        let start = locals.addr();
        let locals = BranchLocals {
            record: Ptr::new(start),
            used: Ptr::new(start + RECORD_SIZE),
            wind: start + 0x154,
            point: start + 0x158,
            coordinate: start + 0x164,
            colour: start + 0x16c,
            vertex: start + 0x17c,
        };
        construct_record(e, start);
        if !e.get(this, BSTreeModel::pSpeedTree).is_null()
            && !typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, this))
        {
            for array in BRANCH_ARRAYS {
                drop_array(e, this, array);
            }
            let levels = typed_call!(
                FAMILY,
                0x0066_9990,
                trees::model_branch_levels(e, this.cast())
            );
            if levels != 0 {
                branch_levels(e, this, levels, locals);
            }
        }
        destruct_record(e, start);
    });
}

fn branch_levels(e: &mut Engine, this: Ptr<BSTreeModel>, levels: u16, locals: BranchLocals) {
    let record = locals.record;
    get_geometry(
        e,
        this,
        record.addr(),
        BRANCHES,
        CURRENT_LEVEL,
        CURRENT_LEVEL,
    );
    let complete = [
        Indexed::m_pCoords,
        Indexed::m_pNormals,
        Indexed::m_pTexCoords0,
        Indexed::m_pColors,
        Indexed::m_pWindWeights,
        Indexed::m_pWindMatrixIndices,
    ]
    .iter()
    .all(|&array| e.get(record, array) != 0);
    let vertices = e.get(record, Indexed::m_usVertexCount);
    if !complete || vertices == 0 {
        return;
    }
    new_level_arrays(e, this, levels, BRANCH_ARRAYS);
    if has_tangents(e, record) {
        replace_nan_normals(e, record, vertices);
    }
    for level in 0..levels {
        get_geometry(
            e,
            this,
            record.addr(),
            BRANCHES,
            level as i16,
            CURRENT_LEVEL,
        );
        if e.get(record, Indexed::m_usVertexCount) != 0
            && e.get(record, Indexed::m_pStripLengths) != 0
            && e.get(record, Indexed::m_pStrips) != 0
        {
            branch_level(e, this, level, locals);
        }
    }
    // The record's destructor does not see the arrays these two free.
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_8750,
        speedtreert::clear_branch_colors(e, tree)
    );
    e.set(record, Indexed::m_pColors, 0);
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_8780,
        speedtreert::clear_branch_wind(e, tree)
    );
    e.set(record, Indexed::m_pWindWeights, 0);
    e.set(record, Indexed::m_pWindMatrixIndices, 0);
}

fn has_tangents(e: &Engine, record: Ptr<Indexed>) -> bool {
    e.get(record, Indexed::m_pTangents) != 0 && e.get(record, Indexed::m_pBinormals) != 0
}

fn replace_nan_normals(e: &mut Engine, record: Ptr<Indexed>, vertices: u16) {
    let normals = e.get(record, Indexed::m_pNormals);
    for vertex in 0..u32::from(vertices) {
        let normal = normals.wrapping_add(vertex * 12);
        let nan = [0, 4, 8].into_iter().any(|axis| {
            let wide = x87_load32(e.mem.u32(normal + axis)).to_bits();
            let (low, high) = halves(wide);
            typed_call!(crt::FAMILY, 0x00ec_75b1, crt::math::isnan(e, low, high)) != 0
        });
        if nan {
            copy_words(e, DEFAULT_NORMAL, normal, 3);
        }
    }
}

/// A double's two words, the low one first.
#[allow(clippy::cast_possible_truncation)]
fn halves(wide: u64) -> (u32, u32) {
    (wide as u32, (wide >> 32) as u32)
}

/// How many vertices the level uses.
fn used_count(e: &mut Engine, used: Ptr) -> u16 {
    typed_call!(
        dispatch::FAMILY,
        0x0065_8930,
        dispatch::scene::array_size(e, used)
    )
}

/// The SpeedTree vertex that became vertex `index` of the level.
fn used_vertex(e: &mut Engine, used: Ptr, index: u16) -> u32 {
    let entry = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, used, u32::from(index))
    );
    e.mem.u32(entry)
}

/// One branch level: its vertices, strip, wind floats and shader property.
fn branch_level(e: &mut Engine, this: Ptr<BSTreeModel>, level: u16, locals: BranchLocals) {
    let BranchLocals { record, used, .. } = locals;
    let length = allocate_array(e, 2);
    let first_length = e.mem.u16(e.get(record, Indexed::m_pStripLengths));
    e.mem.set_u16(length, first_length);
    let indices = allocate_array(e, u32::from(first_length) * 2);
    let bytes = u32::from(e.mem.u16(length)) * 2;
    let strip = e.mem.u32(e.get(record, Indexed::m_pStrips));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(indices), Ptr::new(strip), bytes)
    );

    find_used_vertices(e, indices, length, locals);
    renumber_strip(e, indices, length, locals);

    let count = used_count(e, used);
    let positions = new_elements(e, u32::from(count), 12);
    let count = used_count(e, used);
    let coordinates = new_elements(e, u32::from(count), 8);
    let tangents = has_tangents(e, record);
    let count = u32::from(used_count(e, used));
    // With tangents one block holds the normals, the binormals and the tangents.
    let normals = new_elements(e, if tangents { count * 3 } else { count }, 12);
    let [to_binormals, to_tangents] = if tangents {
        [1, 2].map(|arrays| {
            let count = u32::from(used_count(e, used));
            normals.wrapping_add(arrays * count * 12)
        })
    } else {
        [0; 2]
    };
    let mut vertex = 0u16;
    while vertex < used_count(e, used) {
        let from = used_vertex(e, used, vertex);
        let to = u32::from(vertex);
        let points = e.get(record, Indexed::m_pCoords);
        copy_point(
            e,
            locals.point,
            points,
            from,
            positions.wrapping_add(to * 12),
        );
        let points = e.get(record, Indexed::m_pNormals);
        copy_point(e, locals.point, points, from, normals.wrapping_add(to * 12));
        let pair = e
            .get(record, Indexed::m_pTexCoords0)
            .wrapping_add(from.wrapping_mul(8));
        let (u, v) = (float(e, pair), float(e, pair.wrapping_add(4)));
        store_coordinate(e, locals.coordinate, u, v, coordinates.wrapping_add(to * 8));
        if tangents {
            let points = e.get(record, Indexed::m_pTangents);
            copy_point(
                e,
                locals.point,
                points,
                from,
                to_tangents.wrapping_add(to * 12),
            );
            let points = e.get(record, Indexed::m_pBinormals);
            copy_point(
                e,
                locals.point,
                points,
                from,
                to_binormals.wrapping_add(to * 12),
            );
        }
        vertex += 1;
    }

    let wind = branch_wind(e, locals);
    let made = new_wind_vertices(e);
    hold(e, locals.wind, made);
    let count = used_count(e, used);
    fill_wind_vertices(e, locals.wind, wind, count);

    let data = new_object(e, 0x50, |e, block| {
        let lengths = e.get(record, Indexed::m_pStripLengths);
        let triangles = u32::from(e.mem.u16(lengths)).wrapping_sub(2);
        let method = if tangents { NORMALS_WITH_TANGENTS } else { 0 };
        let count = used_count(e, used);
        e.call(
            STRIPS_DATA_CONSTRUCT,
            &args![
                block,
                u32::from(count),
                positions,
                normals,
                0u32,
                coordinates,
                1u32,
                method,
                triangles,
                1u32,
                length,
                indices
            ],
        )
        .u32()
    });
    let slot = level_slot(e, this, BSTreeModel::pspBranchData, level);
    assign(e, slot, data);
    set_static(e, |e| {
        level_object(e, this, BSTreeModel::pspBranchData, level)
    });
    let property = new_object(e, 0x108, |e, block| {
        let wind = pointer(e, locals.wind);
        e.call(BRANCH_PROPERTY_CONSTRUCT, &args![block, wind]).u32()
    });
    let slot = level_slot(e, this, BSTreeModel::pspBranchShaderProperties, level);
    assign(e, slot, property);
    release_pointer(e, locals.wind);
    e.call(WORDS_DESTRUCT, &args![used]);
}

/// Lists the vertices the strip names, in the order of their numbers.
fn find_used_vertices(e: &mut Engine, indices: u32, length: u32, locals: BranchLocals) {
    let BranchLocals { record, used, .. } = locals;
    let vertices = e.get(record, Indexed::m_usVertexCount);
    let marks = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, u32::from(vertices))
    );
    let vertices = e.get(record, Indexed::m_usVertexCount);
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, marks, 0, u32::from(vertices))
    );
    for index in 0..u32::from(e.mem.u16(length)) {
        let vertex = u32::from(e.mem.u16(indices.wrapping_add(index * 2)));
        e.mem.set_u8(marks.addr().wrapping_add(vertex), 1);
    }
    e.call(WORDS_CONSTRUCT, &args![used, 0u32, 1u32]);
    let mut vertex = 0u16;
    while vertex < e.get(record, Indexed::m_usVertexCount) {
        let vertex_word = u32::from(vertex);
        if e.mem.u8(marks.addr().wrapping_add(vertex_word)) != 0 {
            e.mem.set_u32(locals.vertex, vertex_word);
            e.call(WORDS_ADD, &args![used, locals.vertex]);
        }
        vertex += 1;
    }
    operator_delete(e, marks);
}

/// Makes the copied strip name the level's own vertices.
fn renumber_strip(e: &mut Engine, indices: u32, length: u32, locals: BranchLocals) {
    let BranchLocals { record, used, .. } = locals;
    let mut vertex = 0u16;
    while vertex < used_count(e, used) {
        let original = used_vertex(e, used, vertex);
        for index in 0..u32::from(e.mem.u16(length)) {
            let strip = e.mem.u32(e.get(record, Indexed::m_pStrips));
            if u32::from(e.mem.u16(strip.wrapping_add(index * 2))) == original {
                e.mem.set_u16(indices.wrapping_add(index * 2), vertex);
            }
        }
        vertex += 1;
    }
}

/// The wind floats of a level's vertices: weight, matrix register, shade and 0.
fn branch_wind(e: &mut Engine, locals: BranchLocals) -> u32 {
    let BranchLocals { record, used, .. } = locals;
    let count = u32::from(used_count(e, used));
    let wind = new_elements(e, count, 16);
    let mut vertex = 0u16;
    while vertex < used_count(e, used) {
        let from = used_vertex(e, used, vertex);
        let words = from.wrapping_mul(4);
        let colours = e.get(record, Indexed::m_pColors);
        let colour = e.mem.u32(colours.wrapping_add(words));
        let shade = f32::from_bits(shade(e, colour));
        let matrices = e.get(record, Indexed::m_pWindMatrixIndices);
        let register = wind_register(e, matrices.wrapping_add(from));
        let weights = e.get(record, Indexed::m_pWindWeights);
        let weight = float(e, weights.wrapping_add(words));
        store_wind(
            e,
            locals.colour,
            [weight, register, shade, 0.0],
            wind.wrapping_add(u32::from(vertex) * 16),
        );
        vertex += 1;
    }
    wind
}

/// The locals of [`create_leaves`], behind its record.
#[derive(Clone, Copy)]
struct LeafLocals {
    record: u32,
    textures: Ptr<Textures>,
    /// `NiPointer<WindVertices>`.
    wind: u32,
    coordinate: u32,
    colour: u32,
}

// Typed from 00668500
/// Makes the leaf geometry (`thiscall(this, tree form)`, `RET 4`): for each level two triangles a leaf,
/// all four corners at the leaf's centre for the shader to spread, and a shader property. The
/// SpeedTree's leaf arrays are freed at the end.
pub fn create_leaves(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    e.with_stack(0x16c, |e, locals| {
        let start = locals.addr();
        let locals = LeafLocals {
            record: start,
            textures: Ptr::new(start + RECORD_SIZE),
            wind: start + 0x150,
            coordinate: start + 0x154,
            colour: start + 0x15c,
        };
        construct_record(e, start);
        e.call(TEXTURES_CONSTRUCT, &args![locals.textures]);
        hold(e, locals.wind, 0);
        if !e.get(this, BSTreeModel::pSpeedTree).is_null()
            && leaf_size_factors(e, this) != 0
            && !typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, this))
        {
            for array in LEAF_ARRAYS {
                drop_array(e, this, array);
            }
            let levels = typed_call!(
                FAMILY,
                0x0066_99d0,
                trees::model_leaf_levels(e, this.cast())
            );
            if levels != 0 {
                leaf_levels(e, this, form, levels, locals);
            }
        }
        release_pointer(e, locals.wind);
        e.call(TEXTURES_DESTRUCT, &args![locals.textures]);
        destruct_record(e, start);
    });
}

fn leaf_levels(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr, levels: u16, locals: LeafLocals) {
    get_textures(e, this, locals.textures);
    // The exe keeps the count's low half.
    let maps = crt::low_half(e.get(locals.textures, Textures::m_uiLeafTextureCount));
    if maps == 0 {
        return;
    }
    let flipped = leaf_textures_differ(e, locals.textures, maps);
    new_level_arrays(e, this, levels, LEAF_ARRAYS);
    new_leaf_shader_data(e, this, form);
    for level in 0..levels {
        get_geometry(e, this, locals.record, LEAVES, CURRENT_LEVEL, level as i16);
        let leaves = Ptr::new(locals.record + RECORD_LEAVES);
        if e.get(leaves, Leaves::m_usLeafCount) != 0 {
            leaf_level(e, this, level, flipped, leaves, locals);
        }
    }
    let tree = speed_tree(e, this);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_88b0,
        speedtreert::delete_leaf_geometry_data(e, tree)
    );
}

/// Whether two of the leaf textures have different names; the leaves' v is then flipped. The exe
/// compares every pair, also past a difference.
fn leaf_textures_differ(e: &mut Engine, textures: Ptr<Textures>, maps: u16) -> bool {
    let mut differ = false;
    for first in 0..maps {
        for second in first + 1..maps {
            let names = e.get(textures, Textures::m_pLeafTextureFilenames);
            let [a, b] = [first, second].map(|map| e.mem.u32(names + u32::from(map) * 4));
            if e.call(COMPARE_NAMES, &args![a, b]).u32() != 0 {
                differ = true;
            }
        }
    }
    differ
}

/// The leaf shader data: the model's curve scalar, the wind engine's two speed scales and the form's
/// speeds.
fn new_leaf_shader_data(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    let held = at(this, BSTreeModel::spLeafShaderData);
    let made = new_object(e, 0x20, |e, block| {
        e.call(LEAF_DATA_CONSTRUCT, &args![block]).u32()
    });
    assign(e, held, made);
    let curve = x87_quiet(e.get(this, BSTreeModel::fCurveScalar));
    let data = pointer(e, held);
    e.call(SET_CURVE_SCALAR, &args![data, curve]);
    if e.get(this, BSTreeModel::pSpeedTree).is_null() || wind_engine(e, this) == 0 {
        return;
    }
    let wind = wind_engine(e, this);
    let scale = x87_store32(e.call(WIND_ROCK_SCALE, &args![wind]).f64());
    let data = pointer(e, held);
    e.call(SET_ROCK_SCALE, &args![data, scale]);
    let wind = wind_engine(e, this);
    let scale = x87_store32(e.call(WIND_RUSTLE_SCALE, &args![wind]).f64());
    let data = Ptr::new(pointer(e, held));
    typed_call!(
        FAMILY,
        0x0066_94c0,
        set_rustle_scale(e, data, f32::from_bits(scale))
    );
    if form.is_null() {
        return;
    }
    for (slot, setter) in [
        (TREE_ROCK_SPEED, SET_ROCK_SPEED),
        (TREE_RUSTLE_SPEED, SET_RUSTLE_SPEED),
    ] {
        let speed = form_value(e, form, slot);
        let data = pointer(e, held);
        e.call(setter, &args![data, speed]);
    }
}

/// The SpeedTree's wind engine.
fn wind_engine(e: &mut Engine, this: Ptr<BSTreeModel>) -> u32 {
    let tree = e.get(this, BSTreeModel::pSpeedTree);
    typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, tree)
    )
}

/// One leaf level: its corners, triangles, wind floats and shader property.
fn leaf_level(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    level: u16,
    flipped: bool,
    leaves: Ptr<Leaves>,
    locals: LeafLocals,
) {
    let count = e.get(leaves, Leaves::m_usLeafCount);
    // The exe keeps the corner count in 16 bits.
    let corners = count.wrapping_mul(4);
    let centres = e.get(leaves, Leaves::m_pCenterCoords);
    let leaf_normals = e.get(leaves, Leaves::m_pNormals);
    let positions = new_elements(e, u32::from(corners), 12);
    let normals = new_elements(e, u32::from(corners), 12);
    let coordinates = new_elements(e, u32::from(corners), 8);
    let wind = new_elements(e, u32::from(corners), 16);
    let indices = allocate_array(e, u32::from(count) * 12);
    for leaf in 0..count {
        let first = leaf.wrapping_mul(4);
        let entry = u32::from(leaf) * 12;
        spread(e, centres.wrapping_add(entry), positions, first);
        spread(e, leaf_normals.wrapping_add(entry), normals, first);
        let shade = leaf_shade(e, leaves, leaf);
        let table = e.get(leaves, Leaves::m_pLeafMapTexCoords);
        let map = e.mem.u32(table.wrapping_add(u32::from(leaf) * 4));
        for corner in 0..4 {
            let vertex = u32::from(first) + corner;
            let u = float(e, map.wrapping_add(corner * 8));
            let row = if flipped { 3 - corner } else { corner };
            let v = float(e, map.wrapping_add(row * 8 + 4));
            let to = coordinates.wrapping_add(vertex * 8);
            store_coordinate(e, locals.coordinate, u, v, to);
            let floats = leaf_wind(e, this, level, leaves, leaf, corner, shade);
            store_wind(e, locals.colour, floats, wind.wrapping_add(vertex * 16));
        }
        let triangles = indices.wrapping_add(u32::from(leaf.wrapping_mul(6)) * 2);
        for (place, corner) in (0u32..).zip([3u16, 1, 2, 0, 1, 3]) {
            e.mem.set_u16(
                triangles.wrapping_add(place * 2),
                first.wrapping_add(corner),
            );
        }
    }

    let data = new_object(e, 0x58, |e, block| {
        e.call(
            SHAPE_DATA_CONSTRUCT,
            &args![
                block,
                u32::from(corners),
                positions,
                normals,
                0u32,
                coordinates,
                1u32,
                0u32,
                u32::from(count) * 2,
                indices
            ],
        )
        .u32()
    });
    let slot = level_slot(e, this, BSTreeModel::pspLeafData, level);
    assign(e, slot, data);
    let made = new_wind_vertices(e);
    assign(e, locals.wind, made);
    fill_wind_vertices(e, locals.wind, wind, corners);
    let property = new_object(e, 0x90, |e, block| {
        let shader_data = pointer(e, at(this, BSTreeModel::spLeafShaderData));
        let wind = pointer(e, locals.wind);
        e.call(
            LEAF_PROPERTY_CONSTRUCT,
            &args![block, u32::from(level), wind, shader_data],
        )
        .u32()
    });
    let slot = level_slot(e, this, BSTreeModel::pspLeafShaderProperties, level);
    assign(e, slot, property);
    let property = level_object(e, this, BSTreeModel::pspLeafShaderProperties, level);
    let texture = pointer(e, at(this, BSTreeModel::spLeafFrondTexture));
    e.vcall(property, PROPERTY_SET_TEXTURE, &args![texture]);
    let property = level_object(e, this, BSTreeModel::pspLeafShaderProperties, level);
    let additional = e
        .vcall(property, PROPERTY_ADDITIONAL_DATA, &args![0u32])
        .u32();
    let data = level_object(e, this, BSTreeModel::pspLeafData, level);
    e.call(SET_ADDITIONAL_DATA, &args![data, additional]);
    set_static(e, |e| {
        level_object(e, this, BSTreeModel::pspLeafData, level)
    });
}

/// Gives a leaf's four corners its point, the last corner first and each from the one behind it.
fn spread(e: &mut Engine, point: u32, corners: u32, first: u16) {
    let corner = |index: u32| corners.wrapping_add((u32::from(first) + index) * 12);
    copy_words(e, point, corner(3), 3);
    for index in [2, 1, 0] {
        copy_words(e, corner(index + 1), corner(index), 3);
    }
}

/// A leaf's shade, below 1 so that the corner number it is added to stays readable.
fn leaf_shade(e: &Engine, leaves: Ptr<Leaves>, leaf: u16) -> u32 {
    let colours = e.get(leaves, Leaves::m_pColors);
    let colour = e.mem.u32(colours.wrapping_add(u32::from(leaf) * 4));
    let shade = shade(e, colour);
    if x87_load32(shade) >= e.global::<f64>(ONE) {
        x87_quiet_bits(e.global::<u32>(BRIGHTEST_SHADE))
    } else {
        shade
    }
}

/// A leaf corner's wind floats: weight, matrix register, the corner's entry of the angle table plus
/// the shade, and the level's leaf size factor.
fn leaf_wind(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    level: u16,
    leaves: Ptr<Leaves>,
    leaf: u16,
    corner: u32,
    shade: u32,
) -> [f32; 4] {
    let leaf = u32::from(leaf);
    let clusters = e.get(leaves, Leaves::m_pLeafClusterIndices);
    let cluster = u32::from(e.mem.u8(clusters.wrapping_add(leaf)));
    let entry = x87_store32(f64::from(cluster * 4 + ((corner + 2) & 3)));
    let entry = x87_store32(x87_add(x87_load32(entry), x87_m32(shade)));
    let factors = leaf_size_factors(e, this);
    let factor = float(e, factors.wrapping_add(u32::from(level) * 4));
    let matrices = e.get(leaves, Leaves::m_pWindMatrixIndices);
    let register = wind_register(e, matrices.wrapping_add(leaf));
    let weights = e.get(leaves, Leaves::m_pWindWeights);
    let weight = float(e, weights.wrapping_add(leaf * 4));
    [weight, register, f32::from_bits(entry), factor]
}

/// The type of the billboard shape's shader (+0x68).
fn shader_type(e: &mut Engine, shader: u32) -> i32 {
    crt::signed(typed_call!(
        leaf::FAMILY,
        0x008d_8520,
        leaf::word_at_68(e, shader)
    ))
}

fn set_camera(e: &mut Engine, position: u32, direction: u32) {
    typed_call!(
        speedtree::FAMILY,
        0x00b0_6c10,
        speedtreert::set_camera(e, position, direction)
    );
}

// Typed from 00669500
/// Makes the model's billboard (`thiscall(this, tree form)`, `RET 4`): the shape, its alpha and lighting
/// properties and its precached buffers, with SpeedTree's camera at the origin meanwhile.
pub fn create_billboard(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    e.with_stack(0x1a0, |e, locals| {
        let [saved_direction, direction, record, saved_position, data, alpha, position] =
            [0x1c, 0x28, 0x34, 0x174, 0x180, 0x184, 0x188].map(|local| locals.addr() + local);
        construct_record(e, record);
        let y = float(e, BILLBOARD_DIRECTION_Y);
        for (vector, floats) in [(position, [0.0; 3]), (direction, [0.0, y, 0.0])] {
            for (axis, value) in (0u32..).zip(floats) {
                e.mem.set_f32(vector + 4 * axis, value);
            }
        }
        if !e.get(this, BSTreeModel::pSpeedTree).is_null()
            && !typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, this))
            && !form.is_null()
        {
            typed_call!(
                speedtree::FAMILY,
                0x00b0_6b70,
                speedtreert::get_camera(e, saved_position, saved_direction)
            );
            set_camera(e, position, direction);
            let tree = e.get(this, BSTreeModel::pSpeedTree);
            typed_call!(FAMILY, 0x00b0_8480, scene_tree::set_lod_level(e, tree, 0.0));
            billboard_shape(e, this, form, data);
            billboard_properties(e, this, alpha);
            precache_billboard(e, this);
            set_camera(e, saved_position, saved_direction);
            release_pointer(e, alpha);
            release_pointer(e, data);
        }
        destruct_record(e, record);
    });
}

/// The billboard's `NiTriShape`, its data in the counted pointer at `data`.
fn billboard_shape(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr, data: u32) {
    hold(e, data, 0);
    e.call(CREATE_BILLBOARD_DATA, &args![form, 0u32, data]);
    set_static(e, |e| pointer(e, data));
    let shape = new_object(e, 0xc4, |e, block| {
        let data = pointer(e, data);
        e.call(SHAPE_CONSTRUCT, &args![block, data]).u32()
    });
    assign(e, at(this, BSTreeModel::spBillboard), shape);
}

fn attach_to_billboard(e: &mut Engine, this: Ptr<BSTreeModel>, property: u32) {
    let shape = pointer(e, at(this, BSTreeModel::spBillboard));
    e.call(ATTACH_PROPERTY, &args![shape, property]);
}

/// The billboard's alpha property, in the counted pointer at `alpha`, and its lighting property. The exe
/// uses the lighting property also when its allocation failed.
fn billboard_properties(e: &mut Engine, this: Ptr<BSTreeModel>, alpha: u32) {
    let made = typed_call!(FAMILY, 0x0066_98f0, tree_model::create_alpha_property(e));
    hold(e, alpha, made.addr());
    if pointer(e, alpha) != 0 {
        let property = pointer(e, alpha);
        attach_to_billboard(e, this, property);
    }
    let lighting = new_object(e, 0x104, |e, block| {
        e.call(LIGHTING_PROPERTY_CONSTRUCT, &args![block]).u32()
    });
    attach_to_billboard(e, this, lighting);
    let textures = pointer(e, at(this, BSTreeModel::spBillboardTextureSet));
    e.call(
        LOAD_TEXTURE_SET,
        &args![lighting, BILLBOARD_SET_NAME, textures],
    );
    let texture = e.call(SHARED_TEXTURE, &args![]).u32();
    e.vcall(lighting, PROPERTY_SLOT_100, &args![0u32, texture]);
    e.vcall(lighting, PROPERTY_SLOT_E4, &args![0u32]);
    for flag in [0xdu32, 0x16] {
        e.call(SET_FLAG, &args![lighting, flag, 1u32]);
    }
    let shape = pointer(e, at(this, BSTreeModel::spBillboard));
    e.call(PREPARE_OBJECT, &args![shape, 0u32, 0u32]);
}

/// Has the renderer make the billboard's buffers now when its shader's type is 1 to 5.
fn precache_billboard(e: &mut Engine, this: Ptr<BSTreeModel>) {
    let held = at(this, BSTreeModel::spBillboard);
    let shape = pointer(e, held);
    let shader = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, Ptr::new(shape))
    );
    if shader == 0 || shader_type(e, shader) < 1 || shader_type(e, shader) > 5 {
        return;
    }
    let renderer = e.call(RENDERER, &args![]).u32();
    let declaration = typed_call!(FAMILY, 0x0066_98d0, shader_declaration(e, Ptr::new(shader)));
    let shape = pointer(e, held);
    e.vcall(
        renderer,
        PRECACHE_GEOMETRY,
        &args![shape, 0u32, 0u32, declaration],
    );
    let renderer = e.call(RENDERER, &args![]).u32();
    e.call(PERFORM_PRECACHE, &args![renderer]);
}
