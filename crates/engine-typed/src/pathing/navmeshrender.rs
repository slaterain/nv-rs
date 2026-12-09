//! The `navmeshrender` unit of `fallout shared/pathfinding`: `NavMeshRender`, the debug drawing of
//! navmeshes (the console's navmesh view): its constructor and destructor (`006a2a20`, `006a3580`),
//! the singleton set-up and shut-down (`006a2920`, `006a29a0`), the drawing switches and the redraw
//! (`006a36e0`, `006a5ee0`, `006a5bb0`, `006a5ca0`), the triangle helpers (`006a5af0` to `006a5da0`),
//! the `NiTMap` and `BSSimpleArray` members it owns, and the builder `AddDrawOnlyNavMeshes`
//! (`006a37a0`) that turns a cell's navmeshes into scene objects.
//!
//! The objects stay in guest memory, read through [`NavMeshRender`]'s fields; the builder's locals
//! are one block of the guest stack, as the translation keeps them. The `NavMesh` and triangle
//! classes are [`super::layout`]'s.
//!
//! **Floats.** This family runs on the main thread and on the AI threads
//! ([`Threads::Both`](engine_core::typed::Threads)), so a longer float chain is written over
//! [`Real`](crate::native::Real) (see the family's module doc); one operation on two floats is
//! plain `f32`.

use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, layout, typed_call, AbiFn, Engine};

layout! {
    /// `NavMeshRender` (Xbox PDB), 0x214 bytes: the fields this unit reads.
    pub struct NavMeshRender: 0x214 {
        0x000 sp3DNode: u32,
        0x004 spSelectedPathGeometry: u32,
        0x008 spLOSMapGeometry: u32,
        0x1e8 spAlphaProp: u32,
        0x1ec spLocalMapMaterial: u32,
        0x210 bDraw: bool,
    }
}

/// `spVertPoints` (Xbox PDB) at +0x0C: 17 `NiPointer<NiTriShape>`.
const VERT_POINTS: u32 = 0x0c;
/// `spEdgeAndVertexMaterialArray` (Xbox PDB) at +0x50: 17 `NiPointer<NiMaterialProperty>`.
const EDGE_AND_VERTEX_MATERIALS: u32 = 0x50;
/// `spTriangleMaterialArray` (Xbox PDB) at +0x94: 17 `NiPointer<NiMaterialProperty>`.
const TRIANGLE_MATERIALS: u32 = 0x94;
/// `ColorValues` (Xbox PDB) at +0xD8: 17 `NiColorA` (16 bytes each).
const COLOUR_VALUES: u32 = 0xd8;
/// `NavMeshNodes` (Xbox PDB) at +0x1F0: `NiTMap<NavMesh *, NiPointer<NiNode>>`.
const NAV_MESH_NODES: u32 = 0x1f0;
/// `NavMeshCellMap` (Xbox PDB) at +0x200: `NiTMap<TESObjectCELL *, NiPointer<NiNode>>`.
const NAV_MESH_CELL_MAP: u32 = 0x200;
/// Number of style slots in each array.
const STYLE_COUNT: u32 = 0x11;

/// Style (colour) slots the drawing code picks, by what they colour.
const STYLE_ORDINARY: u32 = 0;
const STYLE_CONNECTION_START: u32 = 2;
const STYLE_CONNECTION_END: u32 = 9;
const STYLE_BLACK: u32 = 10;
const STYLE_BORDER_KIND_0: u32 = 6;
const STYLE_BORDER_KIND_2: u32 = 5;
const STYLE_BORDER_KIND_15: u32 = 9;
const STYLE_BORDER_OTHER: u32 = 7;

/// `NavMeshRender::TheRender` (Xbox PDB static), the singleton.
const THE_RENDER: u32 = 0x011d_6e2c;
/// `NavMeshRender::spRootDrawNode` (Xbox PDB static), a `NiPointer<NiNode>`.
const ROOT_DRAW_NODE: u32 = 0x011d_6e5c;
/// `NavMeshRender::bDrawCover` (Xbox PDB static), a byte.
const DRAW_COVER: u32 = 0x011d_6e28;
/// `NavMeshRender::bDrawConnections` (Xbox PDB static), a byte.
const DRAW_CONNECTIONS: u32 = 0x011d_6e29;
/// The `TES` singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The `INI` setting whose value is the number of cells loaded around the player.
const GRID_SETTING: u32 = 0x011c_63cc;

/// `NiColor` white (1, 1, 1).
const COLOUR_WHITE: u32 = 0x011a_9b7c;
/// `float` read as the size of the vertex-point shapes.
const POINT_SHAPE_SIZE: u32 = 0x0119_cb84;
/// `float` constants of the cover boxes.
const COVER_BOX_SIZE: u32 = 0x0119_cb9c;
const COVER_END_BOX_SIZE: u32 = 0x0119_cb90;
const COVER_END_BOX_EXTRA_HEIGHT: u32 = 0x0119_cb94;
const COVER_STEP: u32 = 0x0119_cb98;
/// The `z` of the translation of the second set of lines (`3.0`).
const LINES_C_HEIGHT: u32 = 0x0101_7718;
/// Weights of the three vertices in the point drawn for a connection edge.
const CONNECTION_WEIGHT_A: u32 = 0x0106_b524;
const CONNECTION_WEIGHT_B: u32 = 0x0102_6994;
const CONNECTION_WEIGHT_C: u32 = 0x0101_7870;
/// `0.5`, `0.25`, `0.75` as `float`s.
const HALF: u32 = 0x0101_6248;
const QUARTER: u32 = 0x0101_622c;
const THREE_QUARTERS: u32 = 0x0101_6264;
/// `16.0`: the factor of the cover box height.
const BOX_HEIGHT_STEP: u32 = 0x0106_b4b8;

// Callees outside this unit.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `vector_constructor_iterator(p, size, count, ctor)` (stdcall).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// `eh_vector_constructor_iterator` and `eh_vector_destructor_iterator`.
const EH_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
/// `NiAlloc(size)` and the raw array version.
const NI_ALLOC: u32 = 0x00aa_13e0;
const NI_ALLOC_ARRAY: u32 = 0x00aa_1070;
/// `memcpy(dst, src, n)` and `memset(p, value, n)`.
const MEMCPY: u32 = 0x0040_1460;
const MEMSET: u32 = 0x0040_3d30;
/// `NiPointer<T>`: constructor from a pointer, assignment, destructor and copy constructor.
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTROY: u32 = 0x0045_cec0;
const NI_POINTER_COPY: u32 = 0x0055_9a40;
/// The default constructors the vector helpers run: `NiPointer<T>` (stores null), `NiPoint3`
/// (does nothing) and `NiColorA` (zeroes all four).
const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINT3_CONSTRUCT: u32 = 0x0068_15c0;
const NI_COLOR_A_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
/// `NiColorA(r, g, b, a)`.
const NI_COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `NiPoint3` arithmetic: `this * factor`, `this + other`, `this - other`, normalise in place and
/// scale in place.
const NI_POINT3_SCALE: u32 = 0x0045_bb20;
const NI_POINT3_ADD: u32 = 0x0043_9e90;
const NI_POINT3_NORMALISE: u32 = 0x004a_0c10;
/// `BSSimpleArray<NiPoint3>::operator[]` (12-byte elements) and
/// `BSSimpleArray<NiColorA>::operator[]` (16-byte elements).
const POINT_ARRAY_AT: u32 = 0x006a_1440;
const COLOUR_ARRAY_AT: u32 = 0x0055_8dd0;
/// Scene graph and property calls.
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const NI_ALPHA_PROPERTY_SET_BLENDING: u32 = 0x0049_ed90;
const NI_MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const NI_MATERIAL_SET_AMBIENT: u32 = 0x004b_c450;
const NI_MATERIAL_SET_ALPHA: u32 = 0x0068_c9f0;
const BS_SHADER_NO_LIGHTING_CONSTRUCT: u32 = 0x00b6_fc90;
const BS_SHADER_PROPERTY_SET_FLAG: u32 = 0x0044_1130;
const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NI_AV_OBJECT_REMOVE_PROPERTY: u32 = 0x00a5_b230;
const NI_AV_OBJECT_SET_TRANSLATE: u32 = 0x0044_0460;
const NI_AV_OBJECT_SET_NAME: u32 = 0x00a5_b950;
const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NI_NODE_CLEAR_CHILDREN: u32 = 0x004d_ef90;
const NI_UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const NI_FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const NI_FIXED_STRING_DESTROY: u32 = 0x0043_81b0;
const NI_LINES_CONSTRUCT: u32 = 0x00a7_46e0;
const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
const MAKE_TRI_POINT: u32 = 0x004b_29b0;
const SHADER_PROPERTY_SET_FLAG_RECURSE: u32 = 0x00ba_91a0;
const ADD_NO_LIGHTING_PROPERTY_RECURSE: u32 = 0x004b_6e90;
const SHADER_MANAGER_PREPARE_OBJECT: u32 = 0x00b5_7e30;
const TEST_OBJECTS_CREATE_BOX: u32 = 0x00c5_5d50;
const TEST_OBJECTS_CREATE_SPHERE: u32 = 0x00c5_6680;
/// The slot of `NiNode::AttachChild(child, firstAvailable)` and of `DetachChild(child)`.
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_DETACH_CHILD: u32 = 0xe8;
/// `NiAVObject`'s parent accessor.
const NODE_PARENT: u32 = 0x0096_11e0;
/// `NiTMap` operations: `GetAt(key, &out)`, `SetAt(key, value)`, `RemoveAt(key)`, `RemoveAll`.
const NI_T_MAP_GET_AT: u32 = 0x006c_62d0;
const NI_T_MAP_SET_AT: u32 = 0x006c_6920;
const NI_T_MAP_REMOVE_AT: u32 = 0x0040_5430;
const NI_T_MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `BSSimpleArray` helpers: the point array constructor body, the destructor body shared by all
/// instances, the reallocation, the element construction/destruction of `BSSimpleArray<NiColorA>`
/// and the point array's destructor.
const POINT_ARRAY_CONSTRUCT_BODY: u32 = 0x0049_f990;
const POINT_ARRAY_SET_SIZE: u32 = 0x0069_cea0;
const SIMPLE_ARRAY_DESTROY_BODY: u32 = 0x0084_54f0;
const SIMPLE_ARRAY_REALLOCATE: u32 = 0x009f_6540;
const COLOUR_ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x006a_68f0;
const COLOUR_ARRAY_DESTROY_ELEMENTS: u32 = 0x0072_ba80;
const POINT_ARRAY_DESTRUCTOR: u32 = 0x0049_f1f0;
/// The vtables of the classes built here.
const VTABLE_NAV_MESH_NODE_MAP: u32 = 0x0106_b52c;
const VTABLE_NAV_MESH_CELL_MAP: u32 = 0x0106_b54c;
const VTABLE_NAV_MESH_NODE_MAP_BASE: u32 = 0x0106_b56c;
const VTABLE_NAV_MESH_CELL_MAP_BASE: u32 = 0x0106_b58c;
const VTABLE_POINT_ARRAY: u32 = 0x0101_e114;
const VTABLE_COLOUR_ARRAY: u32 = 0x0106_b5ac;
const VTABLE_BYTE_ARRAY: u32 = 0x0106_b5c0;
/// The name given to the triangle shape (a string literal).
const TRI_SHAPE_NAME: u32 = 0x0106_b510;
/// Hash size of the two maps.
const MAP_HASH_SIZE: u32 = 0x25;

/// The cell's navmesh array (+0x64 of the cell), its length and its element accessor.
const CELL_NAV_MESH_ARRAY: u32 = 0x0070_ec90;
const NAV_MESH_ARRAY_COUNT: u32 = 0x0062_0b80;
const NAV_MESH_ARRAY_GET: u32 = 0x0046_4f60;
/// `NiPointer<NavMesh>` helpers: default construct, copy construct, assign, destroy, equal.
const NAV_MESH_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_MESH_POINTER_COPY: u32 = 0x0042_fa20;
const NAV_MESH_POINTER_ASSIGN: u32 = 0x0042_f4c0;
const NAV_MESH_POINTER_DESTROY: u32 = 0x0042_fa40;
const NAV_MESH_POINTER_EQUAL: u32 = 0x0042_ff30;
/// `NavMesh` queries: vertex count, triangle count, triangle by index, the extra info of an edge,
/// sphere count and sphere by index.
const NAV_MESH_VERTEX_COUNT: u32 = 0x0099_0a60;
/// Offset of the vertex array in a `NavMesh`.
const NAV_MESH_VERTICES: u32 = 0x28;
/// Triangle queries: flag test, edge flag test, the border information of an edge.
const TRIANGLE_TEST_FLAGS: u32 = 0x0069_1140;
/// Edge extra info queries: "has a loaded navmesh" and "get the navmesh"; the radius of a sphere.
const SPHERE_RADIUS: u32 = 0x004a_7bd0;
/// The current cell of the `TES` singleton, the cell's "interior" test, its world space, its grid
/// coordinates, the world space's cell by grid coordinates, and the getter of the singleton.
const TES_GET_CURRENT_CELL: u32 = 0x0045_7070;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_GRID_X: u32 = 0x0054_4c30;
const CELL_GRID_Y: u32 = 0x0054_4c60;
const WORLD_SPACE_CELL_BY_GRID: u32 = 0x0058_75a0;
const THE_RENDER_GETTER: u32 = 0x0055_2ba0;
/// `INI` setting lookup helper.
const INI_SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
/// Triangle/edge classification helpers of the style picker.
const TRIANGLE_FLAGS_SPECIAL_KIND: u32 = 0x0069_9790;
const TRIANGLE_HAS_FLAG_0X40: u32 = 0x0069_3b70;
const TRIANGLE_HAS_FLAG_0X10: u32 = 0x0069_3b90;
const TRIANGLE_HAS_FLAG_0X400: u32 = 0x0069_0e70;

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

/// `NiPointer<T>::operator*` of the slot at `slot`.
fn deref(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `NiPointer(T *)` constructed at `slot` from `value`.
fn pointer_construct(e: &mut Engine, slot: u32, value: u32) {
    e.call(NI_POINTER_CONSTRUCT, &args![slot, value]);
}

/// `NiPointer::operator=(T *)` on the slot at `slot`.
fn pointer_assign(e: &mut Engine, slot: u32, value: u32) {
    e.call(NI_POINTER_ASSIGN, &args![slot, value]);
}

/// `~NiPointer` on the slot at `slot`.
fn pointer_destroy(e: &mut Engine, slot: u32) {
    e.call(NI_POINTER_DESTROY, &args![slot]);
}

/// Copies `words` words from `src` to `dst`.
fn copy_words(e: &mut Engine, dst: u32, src: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(src + 4 * i);
        e.mem.set_u32(dst + 4 * i, word);
    }
}

/// `*dst = *src` for a `NiPoint3`.
fn copy_point(e: &mut Engine, dst: u32, src: u32) {
    copy_words(e, dst, src, 3);
}

/// `*dst = *src` for a `NiColorA`.
fn copy_colour(e: &mut Engine, dst: u32, src: u32) {
    copy_words(e, dst, src, 4);
}

/// `array[index]` of a `BSSimpleArray<NiPoint3>`.
fn point_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    e.call(POINT_ARRAY_AT, &args![array, index]).u32()
}

/// `array[index]` of a `BSSimpleArray<NiColorA>`.
fn colour_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    e.call(COLOUR_ARRAY_AT, &args![array, index]).u32()
}

/// `out = point * factor`.
fn scale_point(e: &mut Engine, point: u32, out: u32, factor: f32) -> u32 {
    e.call(NI_POINT3_SCALE, &args![point, out, factor]).u32()
}

/// `out = a + b`.
fn add_points(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    e.call(NI_POINT3_ADD, &args![a, out, b]).u32()
}

/// `out = a - b`.
/// `new T[count]` for an element type with a constructor: the allocation size saturates to
/// `0xFFFFFFFF` when `count * element` overflows (the compiler's array-new check); null when the
/// allocation failed, else the elements are constructed by `ctor`.
fn new_array_with_constructor(e: &mut Engine, count: u32, element: u32, ctor: u32) -> u32 {
    let size = count.saturating_mul(element);
    let memory = e.call(OPERATOR_NEW, &args![size]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![memory, element, count, ctor],
    );
    memory
}

/// A style colour of the render, by index.
fn style_colour(this: u32, index: u32) -> u32 {
    this + COLOUR_VALUES + 0x10 * index
}

// ---------------------------------------------------------------------------
// Construction and destruction
// ---------------------------------------------------------------------------

/// Which value a component of a style colour has.
#[derive(Clone, Copy)]
enum Component {
    Zero,
    One,
    /// A `float` constant of the exe's data.
    Global(u32),
}

use Component::{Global as G, One as O, Zero as Z};

/// The 17 style colours as `NiColorA(r, g, b, a)` arguments, in slot order.
const STYLE_COLOURS: [[Component; 4]; 17] = [
    [O, Z, Z, O],
    [O, Z, Z, O],
    [Z, O, Z, O],
    [Z, O, Z, O],
    [Z, O, G(HALF), O],
    [Z, G(HALF), O, O],
    [O, O, Z, O],
    [Z, Z, O, O],
    [G(HALF), G(HALF), O, O],
    [O, O, O, O],
    [Z, Z, Z, O],
    [O, Z, O, O],
    [G(THREE_QUARTERS), G(QUARTER), O, O],
    [O, G(HALF), Z, O],
    [O, G(HALF), G(HALF), O],
    [O, Z, O, O],
    [G(THREE_QUARTERS), Z, Z, O],
];

/// Alpha of the edge-and-vertex material of each style slot.
const EDGE_ALPHA_SOURCES: [u32; 17] = [
    0x0106_b4fc,
    0x0106_b500,
    0x0106_b4fc,
    0x0106_b500,
    0x0106_b500,
    0x0106_b500,
    0x0106_b4fc,
    0x0106_b4fc,
    0x0106_b4fc,
    0x0106_b4fc,
    0x0106_b508,
    0x0106_b50c,
    0x0106_b50c,
    0x0106_b4fc,
    0x0106_b4fc,
    0x0106_b4fc,
    0x0106_b4fc,
];

/// Alpha of the triangle material of each style slot; slot 5 is the one the game never
/// initialises (`None`: its stack slot is read as it is).
const TRIANGLE_ALPHA_SOURCES: [Option<u32>; 17] = [
    Some(0x0106_b4f0),
    Some(0x0106_b4f4),
    Some(0x0106_b4f0),
    Some(0x0106_b4f4),
    Some(0x0106_b4f0),
    None,
    Some(0x0106_b4f0),
    Some(0x0106_b4f0),
    Some(0x0106_b4f0),
    Some(0x0106_b500),
    Some(0x0106_b4f0),
    Some(0x0106_b50c),
    Some(0x0106_b50c),
    Some(0x0106_b4f0),
    Some(0x0106_b4f0),
    Some(0x0106_b4f0),
    Some(0x0106_b4f0),
];

/// A new `NiMaterialProperty`; null when the allocation failed.
fn new_material(e: &mut Engine) -> u32 {
    let memory = e.call(NI_ALLOC, &args![0x4cu32]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(NI_MATERIAL_PROPERTY_CONSTRUCT, &args![memory]).u32()
}

/// Sets the `NiPointer<NiMaterialProperty>` at `slot` to a new material whose ambient colour is
/// white and whose alpha is `alpha`.
fn set_up_material(e: &mut Engine, slot: u32, alpha: f32) {
    let material = new_material(e);
    pointer_assign(e, slot, material);
    let target = deref(e, slot);
    e.call(NI_MATERIAL_SET_AMBIENT, &args![target, COLOUR_WHITE]);
    let target = deref(e, slot);
    e.call(NI_MATERIAL_SET_ALPHA, &args![target, alpha]);
}

/// A new `BSShaderNoLightingProperty`; null when the allocation failed.
fn new_no_lighting_property(e: &mut Engine) -> u32 {
    let memory = e.call(NI_ALLOC, &args![0x80u32]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(BS_SHADER_NO_LIGHTING_CONSTRUCT, &args![memory])
        .u32()
}

// Typed from 006a2a20
/// `NavMeshRender::NavMeshRender` (Xbox PDB): sets up the empty node and geometry slots, the two
/// maps (hash size 0x25), the 17 style colours and the 17 vertex shapes with their materials, the
/// alpha property and the local-map material.
///
/// The triangle-material alpha of style slot 5 is never written by the game (its local table has
/// a hole there); it is read from the zeroed stack block as it stands.
pub fn nav_mesh_render_new(e: &mut Engine, this: Ptr<NavMeshRender>) -> Ptr<NavMeshRender> {
    let this = this.addr();
    // Local tables: 17 edge alphas, 17 triangle alphas, a colour scratch block, a `NiPointer` slot.
    e.with_stack(0xa0, |e, locals| {
        let locals = locals.addr();
        let edge_alphas = locals;
        let triangle_alphas = locals + 0x44;
        let colour_scratch = locals + 0x88;
        let shader_slot = locals + 0x98;

        pointer_construct(e, this, 0);
        pointer_construct(e, this + 4, 0);
        pointer_construct(e, this + 8, 0);
        for base in [VERT_POINTS, EDGE_AND_VERTEX_MATERIALS, TRIANGLE_MATERIALS] {
            e.call(
                EH_VECTOR_CONSTRUCTOR_ITERATOR,
                &args![
                    this + base,
                    4u32,
                    STYLE_COUNT,
                    NI_POINTER_DEFAULT_CONSTRUCT,
                    NI_POINTER_DESTROY
                ],
            );
        }
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                this + COLOUR_VALUES,
                0x10u32,
                STYLE_COUNT,
                NI_COLOR_A_DEFAULT_CONSTRUCT
            ],
        );
        pointer_construct(e, this + 0x1e8, 0);
        pointer_construct(e, this + 0x1ec, 0);
        typed_call!(
            FAMILY,
            0x006a_6290,
            nav_mesh_map_new(e, Ptr::new(this + NAV_MESH_NODES), MAP_HASH_SIZE)
        );
        typed_call!(
            FAMILY,
            0x006a_62c0,
            cell_map_new(e, Ptr::new(this + NAV_MESH_CELL_MAP), MAP_HASH_SIZE)
        );
        e.mem.set_u8(this + 0x210, 0);

        for index in 0..STYLE_COUNT {
            let components = STYLE_COLOURS[index as usize];
            let mut rgba = [0f32; 4];
            for (value, component) in rgba.iter_mut().zip(&components) {
                *value = match *component {
                    Component::Zero => 0.0,
                    Component::One => 1.0,
                    Component::Global(address) => e.global::<f32>(address),
                };
            }
            let made = e
                .call(
                    NI_COLOR_A_CONSTRUCT,
                    &args![colour_scratch, rgba[0], rgba[1], rgba[2], rgba[3]],
                )
                .u32();
            copy_colour(e, style_colour(this, index), made);
        }

        for index in 0..STYLE_COUNT {
            let alpha = e.global::<f32>(EDGE_ALPHA_SOURCES[index as usize]);
            e.mem.set_f32(edge_alphas + 4 * index, alpha);
        }
        for index in 0..STYLE_COUNT {
            if let Some(source) = TRIANGLE_ALPHA_SOURCES[index as usize] {
                let alpha = e.global::<f32>(source);
                e.mem.set_f32(triangle_alphas + 4 * index, alpha);
            }
        }

        // The alpha property.
        let memory = e.call(NI_ALLOC, &args![0x1cu32]).u32();
        let alpha_property = if memory == 0 {
            0
        } else {
            e.call(NI_ALPHA_PROPERTY_CONSTRUCT, &args![memory]).u32()
        };
        pointer_assign(e, this + 0x1e8, alpha_property);
        let alpha_property = deref(e, this + 0x1e8);
        e.call(NI_ALPHA_PROPERTY_SET_BLENDING, &args![alpha_property, 1u32]);

        for index in 0..STYLE_COUNT {
            let edge_slot = this + EDGE_AND_VERTEX_MATERIALS + 4 * index;
            let edge_alpha = e.mem.f32(edge_alphas + 4 * index);
            set_up_material(e, edge_slot, edge_alpha);
            let triangle_slot = this + TRIANGLE_MATERIALS + 4 * index;
            let triangle_alpha = e.mem.f32(triangle_alphas + 4 * index);
            set_up_material(e, triangle_slot, triangle_alpha);

            let point_size = e.global::<f32>(POINT_SHAPE_SIZE);
            let shape = e
                .call(
                    MAKE_TRI_POINT,
                    &args![point_size, style_colour(this, index), 1u32],
                )
                .u32();
            let shape_slot = this + VERT_POINTS + 4 * index;
            pointer_assign(e, shape_slot, shape);
            let material = deref(e, edge_slot);
            let target = deref(e, shape_slot);
            e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![target, material]);

            let property = new_no_lighting_property(e);
            pointer_construct(e, shader_slot, property);
            let property = deref(e, shader_slot);
            e.call(BS_SHADER_PROPERTY_SET_FLAG, &args![property, 0x20u32, 0u32]);
            let target = deref(e, shape_slot);
            e.call(NI_AV_OBJECT_REMOVE_PROPERTY, &args![target, 3u32]);
            let property = deref(e, shader_slot);
            let target = deref(e, shape_slot);
            e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![target, property]);
            pointer_destroy(e, shader_slot);
        }

        let alpha = e.global::<f32>(HALF);
        set_up_material(e, this + 0x1ec, alpha);
    });
    Ptr::new(this)
}

// Typed from 006a2920
/// `NavMeshRender::InitSDM` (Xbox PDB): creates the singleton (`TheRender`).
pub fn init_sdm(e: &mut Engine) {
    let memory = e.call(OPERATOR_NEW, &args![0x214u32]).u32();
    let render = if memory == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x006a_2a20,
            nav_mesh_render_new(e, Ptr::new(memory))
        )
        .addr()
    };
    e.set_global(THE_RENDER, render);
}

// Typed from 006a29a0
/// Shuts the singleton down (unnamed in the map; the counterpart of `InitSDM`): runs the scalar
/// deleting destructor on it and clears the global.
pub fn shutdown(e: &mut Engine) {
    let render: u32 = e.global(THE_RENDER);
    if render != 0 {
        typed_call!(
            FAMILY,
            0x006a_29f0,
            render_scalar_deleting_dtor(e, Ptr::new(render), 1)
        );
    }
    e.set_global(THE_RENDER, 0u32);
}

// Typed from 006a29f0
/// The scalar deleting destructor of `NavMeshRender` (unnamed in the map): the destructor body,
/// then `operator delete` when bit 0 of `flags` is set.
pub fn render_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr<NavMeshRender>,
    flags: u32,
) -> Ptr<NavMeshRender> {
    typed_call!(FAMILY, 0x006a_3580, render_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a3580
/// The destructor body of `NavMeshRender` (unnamed in the map): releases the vertex shapes and
/// both material arrays, destroys the two maps and releases the remaining pointers.
pub fn render_dtor(e: &mut Engine, this: Ptr<NavMeshRender>) {
    let this = this.addr();
    for index in 0..STYLE_COUNT {
        pointer_assign(e, this + EDGE_AND_VERTEX_MATERIALS + 4 * index, 0);
        pointer_assign(e, this + TRIANGLE_MATERIALS + 4 * index, 0);
        pointer_assign(e, this + VERT_POINTS + 4 * index, 0);
    }
    typed_call!(
        FAMILY,
        0x006a_6550,
        cell_map_dtor(e, Ptr::new(this + NAV_MESH_CELL_MAP))
    );
    typed_call!(
        FAMILY,
        0x006a_6450,
        nav_mesh_map_dtor(e, Ptr::new(this + NAV_MESH_NODES))
    );
    pointer_destroy(e, this + 0x1ec);
    pointer_destroy(e, this + 0x1e8);
    for base in [TRIANGLE_MATERIALS, EDGE_AND_VERTEX_MATERIALS, VERT_POINTS] {
        e.call(
            EH_VECTOR_DESTRUCTOR_ITERATOR,
            &args![this + base, 4u32, STYLE_COUNT, NI_POINTER_DESTROY],
        );
    }
    pointer_destroy(e, this + 8);
    pointer_destroy(e, this + 4);
    pointer_destroy(e, this);
}

// ---------------------------------------------------------------------------
// Drawing switches
// ---------------------------------------------------------------------------

/// Updates `spRootDrawNode` after a change: `NiUpdateData(0, 0, 0)` built in `update_data`, then
/// the node's update through it.
fn update_root(e: &mut Engine, update_data: u32) {
    e.call(
        NI_UPDATE_DATA_CONSTRUCT,
        &args![update_data, 0.0f32, 0u32, 0u32],
    );
    let root = deref(e, ROOT_DRAW_NODE);
    e.call(NI_AV_OBJECT_UPDATE, &args![root, update_data]);
}

// Typed from 006a36e0
/// `NavMeshRender::SetDraw` (Xbox PDB): with `draw` the root node's properties are updated, then
/// the node is updated through an `NiUpdateData`; without it the root node's children are first
/// cleared, it is updated the same way, and the cell map is emptied. Stores the flag in `bDraw`.
pub fn set_draw(e: &mut Engine, this: Ptr<NavMeshRender>, draw: u8) {
    e.with_stack(0x20, |e, update_data| {
        let update_data = update_data.addr();
        if draw != 0 {
            let root = deref(e, ROOT_DRAW_NODE);
            e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![root]);
            update_root(e, update_data);
        } else {
            let root = deref(e, ROOT_DRAW_NODE);
            e.call(NI_NODE_CLEAR_CHILDREN, &args![root]);
            let root = deref(e, ROOT_DRAW_NODE);
            e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![root]);
            update_root(e, update_data);
            e.call(NI_T_MAP_REMOVE_ALL, &args![this.addr() + NAV_MESH_CELL_MAP]);
        }
    });
    e.mem.set_u8(this.addr() + NavMeshRender::bDraw.off, draw);
}

// Typed from 006a5ee0
/// `NavMeshRender::SetTransparentOverLayMode` (Xbox PDB): sets the alpha of eleven of the style
/// materials to the "transparent" values or back to the opaque ones, then sets shader flag 0x1F
/// below the root node to `!enable`.
pub fn set_transparent_overlay(e: &mut Engine, this: Ptr<NavMeshRender>, enable: bool) {
    let this = this.addr();
    // (slot offset in the render, constant when on, constant when off)
    const SLOTS: [(u32, u32, u32); 11] = [
        (0x94, 0x0106_b4ec, 0x0106_b4f0),
        (0xb0, 0x0106_b4ec, 0x0106_b4f0),
        (0xb4, 0x0106_b4ec, 0x0106_b4f0),
        (0xa4, 0x0106_b4f0, 0x0106_b500),
        (0xa8, 0x0106_b4f0, 0x0106_b500),
        (0x50, 0x0106_b4f8, 0x0106_b4fc),
        (0x68, 0x0106_b4f8, 0x0106_b4fc),
        (0x58, 0x0106_b4f8, 0x0106_b4fc),
        (0x6c, 0x0106_b4f8, 0x0106_b4fc),
        (0x74, 0x0106_b4f8, 0x0106_b4fc),
        (0x78, 0x0106_b504, 0x0106_b508),
    ];
    for (slot, on, off) in SLOTS {
        let alpha = e.global::<f32>(if enable { on } else { off });
        let material = deref(e, this + slot);
        e.call(NI_MATERIAL_SET_ALPHA, &args![material, alpha]);
    }
    let root = deref(e, ROOT_DRAW_NODE);
    e.call(
        SHADER_PROPERTY_SET_FLAG_RECURSE,
        &args![root, 0x1fu32, !enable],
    );
}

// Typed from 006a5bb0
/// `NavMeshRender::RemoveDrawOnlyNavMeshes` (Xbox PDB): if the cell has a node in the cell map,
/// detaches it from the root node, updates the root, and removes the cell from the map.
pub fn remove_draw_only_nav_meshes(e: &mut Engine, this: Ptr<NavMeshRender>, cell: Ptr) {
    let cell_map = this.addr() + NAV_MESH_CELL_MAP;
    e.with_stack(0x20, |e, slots| {
        let node_slot = slots.addr();
        let update_data = slots.addr() + 0x10;
        pointer_construct(e, node_slot, 0);
        let found = e
            .call(NI_T_MAP_GET_AT, &args![cell_map, cell, node_slot])
            .bool();
        if found {
            let root = deref(e, ROOT_DRAW_NODE);
            let node = deref(e, node_slot);
            e.vcall(root, SLOT_DETACH_CHILD, &args![node]);
            update_root(e, update_data);
            let root = deref(e, ROOT_DRAW_NODE);
            e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![root]);
            e.call(NI_T_MAP_REMOVE_AT, &args![cell_map, cell]);
        }
        pointer_destroy(e, node_slot);
    });
}

// Typed from 006a61b0
/// Detaches the selected-path and line-of-sight geometry (+0x04 and +0x08, unnamed in the map) from
/// their parents, then releases both.
pub fn detach_geometry(e: &mut Engine, this: Ptr<NavMeshRender>) {
    let this = this.addr();
    for slot in [this + 4, this + 8] {
        if deref(e, slot) != 0 {
            let geometry = deref(e, slot);
            if e.call(NODE_PARENT, &args![geometry]).u32() != 0 {
                let geometry = deref(e, slot);
                let parent = e.call(NODE_PARENT, &args![geometry]).u32();
                let geometry = deref(e, slot);
                e.vcall(parent, SLOT_DETACH_CHILD, &args![geometry]);
            }
        }
    }
    pointer_assign(e, this + 4, 0);
    pointer_assign(e, this + 8, 0);
}

// Typed from 006a5ca0
/// Redraws the navmeshes around the player (unnamed in the map): switches the drawing off, then in
/// the current cell draws, for an interior cell, that cell, and for an exterior one every cell of
/// the loaded grid (the `(grid - 1) / 2` cells around it, through the world space), and switches
/// the drawing on again.
pub fn redraw(e: &mut Engine, this: Ptr<NavMeshRender>) {
    typed_call!(FAMILY, 0x006a_36e0, set_draw(e, this, 0));
    let tes: u32 = e.global(TES_SINGLETON);
    let cell = e.call(TES_GET_CURRENT_CELL, &args![tes]).u32();
    if cell != 0 {
        if !e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
            let setting = e
                .call(INI_SETTING_VALUE_ADDRESS, &args![GRID_SETTING])
                .u32();
            let grid = e.mem.i32(setting);
            let radius = grid.wrapping_sub(1) / 2;
            let mut x = e.call(CELL_GRID_X, &args![cell]).i32().wrapping_sub(radius);
            while x <= e.call(CELL_GRID_X, &args![cell]).i32().wrapping_add(radius) {
                let mut y = e.call(CELL_GRID_Y, &args![cell]).i32().wrapping_sub(radius);
                while y <= e.call(CELL_GRID_Y, &args![cell]).i32().wrapping_add(radius) {
                    let world_space = e.call(CELL_WORLD_SPACE, &args![cell]).u32();
                    let grid_cell = e
                        .call(WORLD_SPACE_CELL_BY_GRID, &args![world_space, x, y])
                        .u32();
                    typed_call!(
                        FAMILY,
                        0x006a_37a0,
                        add_draw_only_nav_meshes(e, this, Ptr::new(grid_cell), false)
                    );
                    y = y.wrapping_add(1);
                }
                x = x.wrapping_add(1);
            }
        } else {
            let render = e.call(THE_RENDER_GETTER, &args![]).u32();
            typed_call!(
                FAMILY,
                0x006a_37a0,
                add_draw_only_nav_meshes(e, Ptr::new(render), Ptr::new(cell), false)
            );
        }
    }
    typed_call!(FAMILY, 0x006a_36e0, set_draw(e, this, 1));
}

// ---------------------------------------------------------------------------
// Triangle helpers
// ---------------------------------------------------------------------------

// Typed from 006a5af0
/// Height step of a cover box (unnamed in the map): `min(kind, 15) * 16.0`, returned as a `float`.
pub fn cover_height(e: &mut Engine, kind: u32) -> f32 {
    let kind = kind.min(15);
    let step = e.global::<f32>(BOX_HEIGHT_STEP);
    to_float(f64::from(kind) * f64::from(step))
}

// Typed from 006a5b30
/// Reads the three vertex indices of a navmesh triangle into the three `u16` outputs.
pub fn triangle_vertices(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr, third: Ptr) {
    let this = this.addr();
    let value = e.mem.u16(this);
    e.mem.set_u16(first.addr(), value);
    let value = e.mem.u16(this + 2);
    e.mem.set_u16(second.addr(), value);
    let value = e.mem.u16(this + 4);
    e.mem.set_u16(third.addr(), value);
}

// Typed from 006a5b70
/// Reads the three neighbour triangle indices of a navmesh triangle into the three `u16` outputs.
pub fn triangle_links(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr, third: Ptr) {
    let this = this.addr();
    let value = e.mem.u16(this + 6);
    e.mem.set_u16(first.addr(), value);
    let value = e.mem.u16(this + 8);
    e.mem.set_u16(second.addr(), value);
    let value = e.mem.u16(this + 0xa);
    e.mem.set_u16(third.addr(), value);
}

// Typed from 006a5da0
/// The style slot (colour index) a triangle is drawn in, 0 for an ordinary triangle (`this` is not
/// read). Reads the triangle's flag word through the flag tests: a non-zero kind (bits 0xE000)
/// gives slot 12 with flag 0x100 and slot 11 without it; flag 0x40 gives 5 (with flag 0x400), 8
/// (with flag 0x200) or 13; without flag 0x40 the first of flag 0x200 (7), flag 0x10 (14), flag
/// 0x400 (4), flag 0x1000 (9) and flag 0x80000000 (16) that is set decides.
pub fn triangle_style(e: &mut Engine, _this: Ptr<NavMeshRender>, triangle: Ptr) -> u32 {
    let mut style = 0;
    let kind = e.call(TRIANGLE_FLAGS_SPECIAL_KIND, &args![triangle]).u16();
    if kind != 0 {
        style = if e
            .call(TRIANGLE_TEST_FLAGS, &args![triangle, 0x100u32])
            .bool()
        {
            12
        } else {
            11
        };
    } else if e.call(TRIANGLE_HAS_FLAG_0X40, &args![triangle]).bool() {
        style = if e.call(TRIANGLE_HAS_FLAG_0X400, &args![triangle]).bool() {
            5
        } else if typed_call!(
            FAMILY,
            0x006a_5ec0,
            super::navmesh::flag_200(e, triangle.cast())
        ) {
            8
        } else {
            13
        };
    } else if typed_call!(
        FAMILY,
        0x006a_5ec0,
        super::navmesh::flag_200(e, triangle.cast())
    ) {
        style = 7;
    } else if e.call(TRIANGLE_HAS_FLAG_0X10, &args![triangle]).bool() {
        style = 14;
    } else if e.call(TRIANGLE_HAS_FLAG_0X400, &args![triangle]).bool() {
        style = 4;
    } else if e
        .call(TRIANGLE_TEST_FLAGS, &args![triangle, 0x1000u32])
        .bool()
    {
        style = 9;
    } else if e
        .call(TRIANGLE_TEST_FLAGS, &args![triangle, 0x8000_0000u32])
        .bool()
    {
        style = 16;
    }
    style
}

// ---------------------------------------------------------------------------
// Containers
// ---------------------------------------------------------------------------

// Typed from 006a6370
/// The `NiTMapBase<NavMesh *, NiPointer<NiNode>>` constructor (unnamed in the map): vtable, hash
/// size, no items, and a zeroed bucket array of `hash_size` words.
pub fn nav_mesh_map_base_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    let this_address = this.addr();
    e.mem.set_u32(this_address, VTABLE_NAV_MESH_NODE_MAP_BASE);
    e.mem.set_u32(this_address + 4, hash_size);
    e.mem.set_u32(this_address + 0xc, 0);
    let bytes = hash_size.wrapping_shl(2);
    let buckets = e.call(NI_ALLOC_ARRAY, &args![bytes]).u32();
    e.mem.set_u32(this_address + 8, buckets);
    e.call(MEMSET, &args![buckets, 0u32, bytes]);
    this
}

// Typed from 006a64e0
/// The `NiTMapBase<TESObjectCELL *, NiPointer<NiNode>>` constructor (unnamed in the map): same as
/// [`nav_mesh_map_base_new`] with its own vtable.
pub fn cell_map_base_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    let this_address = this.addr();
    e.mem.set_u32(this_address, VTABLE_NAV_MESH_CELL_MAP_BASE);
    e.mem.set_u32(this_address + 4, hash_size);
    e.mem.set_u32(this_address + 0xc, 0);
    let bytes = hash_size.wrapping_shl(2);
    let buckets = e.call(NI_ALLOC_ARRAY, &args![bytes]).u32();
    e.mem.set_u32(this_address + 8, buckets);
    e.call(MEMSET, &args![buckets, 0u32, bytes]);
    this
}

// Typed from 006a6290
/// The `NiTMap<NavMesh *, NiPointer<NiNode>>` constructor (unnamed in the map): the base
/// constructor, then the `NiTMap` vtable.
pub fn nav_mesh_map_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006a_6370,
        nav_mesh_map_base_new(e, this, hash_size)
    );
    e.mem.set_u32(this.addr(), VTABLE_NAV_MESH_NODE_MAP);
    this
}

// Typed from 006a62c0
/// The `NiTMap<TESObjectCELL *, NiPointer<NiNode>>` constructor (unnamed in the map).
pub fn cell_map_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_64e0, cell_map_base_new(e, this, hash_size));
    e.mem.set_u32(this.addr(), VTABLE_NAV_MESH_CELL_MAP);
    this
}

// Typed from 006a6450
/// `NiTMap<NavMesh *, NiPointer<NiNode>>`'s destructor body (unnamed in the map): vtable,
/// `RemoveAll`, then the `NiTMapBase` destructor.
pub fn nav_mesh_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_NAV_MESH_NODE_MAP);
    e.call(NI_T_MAP_REMOVE_ALL, &args![this]);
    typed_call!(
        FAMILY,
        0x006a_64b0,
        super::search::mesh_node_map_drop(e, this.cast())
    );
}

// Typed from 006a6550
/// `NiTMap<TESObjectCELL *, NiPointer<NiNode>>`'s destructor body (unnamed in the map).
pub fn cell_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_NAV_MESH_CELL_MAP);
    e.call(NI_T_MAP_REMOVE_ALL, &args![this]);
    typed_call!(
        FAMILY,
        0x006a_65b0,
        super::search::cell_node_map_drop(e, this.cast())
    );
}

// Typed from 006a6310
/// `NiTMap<NavMesh *, NiPointer<NiNode>>::scalar deleting destructor` (Xbox PDB): the destructor
/// body, then `operator delete` when bit 0 of `flags` is set.
pub fn nav_mesh_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_6450, nav_mesh_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a6340
/// `NiTMap<TESObjectCELL *, NiPointer<NiNode>>::scalar deleting destructor` (Xbox PDB).
pub fn cell_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_6550, cell_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a67f0
/// `NiTMapBase<..NavMesh *, NiPointer<NiNode>..>::scalar deleting destructor` (Xbox PDB): the
/// `NiTMapBase` destructor body, then `operator delete` when bit 0 of `flags` is set.
pub fn nav_mesh_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006a_64b0,
        super::search::mesh_node_map_drop(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a6820
/// `NiTMapBase<..TESObjectCELL *, NiPointer<NiNode>..>::scalar deleting destructor` (Xbox PDB).
pub fn cell_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006a_65b0,
        super::search::cell_node_map_drop(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a62f0
/// Address of element `index` of a `BSSimpleArray<unsigned char>` (unnamed in the map): the buffer
/// pointer at +4 plus the index.
pub fn byte_array_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(this.addr() + 4).wrapping_add(index)
}

// Typed from 006a65e0
/// `BSSimpleArray<NiPoint3,1024>::BSSimpleArray<NiPoint3,1024>` (Xbox PDB): vtable, then the
/// shared constructor body with size and capacity `count`.
pub fn point_array_new(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_POINT_ARRAY);
    e.call(POINT_ARRAY_CONSTRUCT_BODY, &args![this, count, count]);
    this
}

// Typed from 006a69b0
/// The constructor body of `BSSimpleArray<NiColorA,1024>` (unnamed in the map): empty buffer, then
/// room for `max(capacity, size)` elements (the allocation is the vtable's slot 1) of which `size`
/// are constructed.
pub fn colour_array_base_new(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    let this_address = this.addr();
    e.mem.set_u32(this_address + 4, 0);
    e.mem.set_u32(this_address + 8, 0);
    e.mem.set_u32(this_address + 0xc, 0);
    let capacity = capacity.max(size);
    if capacity > 0 {
        let buffer = e.vcall(this_address, 4, &args![capacity]).u32();
        e.mem.set_u32(this_address + 4, buffer);
        e.mem.set_u32(this_address + 0xc, capacity);
    }
    if size > 0 {
        let buffer = e.mem.u32(this_address + 4);
        e.call(COLOUR_ARRAY_CONSTRUCT_ELEMENTS, &args![this, buffer, size]);
        e.mem.set_u32(this_address + 8, size);
    }
}

// Typed from 006a6610
/// `BSSimpleArray<NiColorA,1024>::BSSimpleArray<NiColorA,1024>`-style constructor (unnamed in the
/// map for this instance): vtable, then [`colour_array_base_new`] with size and capacity `count`.
pub fn colour_array_new(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_COLOUR_ARRAY);
    typed_call!(
        FAMILY,
        0x006a_69b0,
        colour_array_base_new(e, this, count, count)
    );
    this
}

// Typed from 006a67a0
/// The `BSSimpleArray<unsigned char,1024>` constructor (unnamed in the map): vtable, then the
/// shared constructor body with size and capacity `count`.
pub fn byte_array_new(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_BYTE_ARRAY);
    typed_call!(
        FAMILY,
        0x0069_b940,
        super::navmesh_arrays::byte_array_init(e, this.cast(), count, count)
    );
    this
}

// Typed from 006a6640
/// The destructor body of `BSSimpleArray<NiColorA,1024>` (unnamed in the map): vtable, then the
/// shared destructor body (frees the buffer).
pub fn colour_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_COLOUR_ARRAY);
    e.call(SIMPLE_ARRAY_DESTROY_BODY, &args![this, 1u32]);
}

// Typed from 006a67d0
/// The destructor body of `BSSimpleArray<unsigned char,1024>` (unnamed in the map).
pub fn byte_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_BYTE_ARRAY);
    e.call(SIMPLE_ARRAY_DESTROY_BODY, &args![this, 1u32]);
}

// Typed from 006a6850
/// `BSSimpleArray<NiColorA,1024>::scalar deleting destructor` (Xbox PDB).
pub fn colour_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_6640, colour_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a6880
/// `BSSimpleArray<unsigned char,1024>::scalar deleting destructor` (Xbox PDB).
pub fn byte_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_67d0, byte_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a6660
/// `BSSimpleArray<NiColorA,1024>::SetSize`-style resize (unnamed in the map; 16-byte elements):
/// `new_size == 0` empties the array; a larger size reallocates (the first allocation through
/// vtable slot 1, later ones through `009f6540`) and constructs the new elements; a smaller one
/// destroys the tail and, with `shrink` and a size at most a quarter of the capacity, reallocates
/// to fit; an equal one constructs nothing.
pub fn colour_array_set_size(e: &mut Engine, this: Ptr, new_size: u32, shrink: bool) {
    let this_address = this.addr();
    if new_size == 0 {
        e.call(SIMPLE_ARRAY_DESTROY_BODY, &args![this, shrink]);
        return;
    }
    let capacity = e.mem.u32(this_address + 0xc);
    let size = e.mem.u32(this_address + 8);
    if new_size > capacity {
        if capacity == 0 {
            let buffer = e.vcall(this_address, 4, &args![new_size]).u32();
            e.mem.set_u32(this_address + 4, buffer);
            e.mem.set_u32(this_address + 0xc, new_size);
        } else {
            e.call(SIMPLE_ARRAY_REALLOCATE, &args![this, new_size, size]);
            e.mem.set_u32(this_address + 0xc, new_size);
        }
        let buffer = e.mem.u32(this_address + 4);
        let size = e.mem.u32(this_address + 8);
        e.call(
            COLOUR_ARRAY_CONSTRUCT_ELEMENTS,
            &args![
                this,
                size.wrapping_shl(4).wrapping_add(buffer),
                new_size.wrapping_sub(size)
            ],
        );
        e.mem.set_u32(this_address + 8, new_size);
    } else if new_size < size {
        let buffer = e.mem.u32(this_address + 4);
        e.call(
            COLOUR_ARRAY_DESTROY_ELEMENTS,
            &args![
                this,
                new_size.wrapping_shl(4).wrapping_add(buffer),
                size - new_size
            ],
        );
        e.mem.set_u32(this_address + 8, new_size);
        if shrink && new_size <= e.mem.u32(this_address + 0xc) >> 2 {
            e.call(SIMPLE_ARRAY_REALLOCATE, &args![this, new_size, new_size]);
            e.mem.set_u32(this_address + 0xc, new_size);
        }
    } else {
        let buffer = e.mem.u32(this_address + 4);
        e.call(
            COLOUR_ARRAY_CONSTRUCT_ELEMENTS,
            &args![
                this,
                size.wrapping_shl(4).wrapping_add(buffer),
                new_size - size
            ],
        );
        e.mem.set_u32(this_address + 8, new_size);
    }
}

// ---------------------------------------------------------------------------
// AddDrawOnlyNavMeshes
// ---------------------------------------------------------------------------

/// The low half of a word, as the exe passes a `u16` argument (its callers mask or truncate).
#[allow(clippy::cast_possible_truncation)] // The exe truncates to the narrower word, as `as` does.
fn low_u16(value: u32) -> u16 {
    value as u16
}

/// Size of the block that stands for the locals of `AddDrawOnlyNavMeshes`.
const FRAME_SIZE: u32 = 0x300;
// `NiPointer` slots (4 bytes each).
/// The cell's `NiPointer<NiNode>`.
const F_NODE: u32 = 0x000;
/// The current `NiPointer<NavMesh>` and the temporary the array getter fills.
const F_MESH: u32 = 0x004;
const F_MESH_TEMP: u32 = 0x008;
/// The navmesh on the other side of an edge, and the one found while searching back across it.
const F_OTHER_MESH: u32 = 0x00c;
const F_BACK_EDGE_MESH: u32 = 0x010;
/// The first set of lines, its shader property, the second set of lines, the triangle shape and
/// its shader property.
const F_LINES_B: u32 = 0x014;
const F_SHADER_B: u32 = 0x018;
const F_LINES_C: u32 = 0x01c;
const F_TRI_SHAPE: u32 = 0x020;
const F_SHADER_A: u32 = 0x024;
/// A sphere and its alpha property.
const F_SPHERE: u32 = 0x028;
const F_SPHERE_ALPHA: u32 = 0x02c;
/// The `NiFixedString` temporary for the triangle shape's name.
const F_NAME: u32 = 0x030;
/// The by-value `NiPointer<NiNode>` argument of `NiTMap::SetAt`.
const F_NODE_COPY: u32 = 0x034;
// Arrays (0x10 bytes each): vertices and colours of the triangle shape (A), points, flags and
// colours of the first set of lines (B) and of the second set (C).
const F_POINTS_A: u32 = 0x040;
const F_COLOURS_A: u32 = 0x050;
const F_POINTS_B: u32 = 0x060;
const F_FLAGS_B: u32 = 0x070;
const F_COLOURS_B: u32 = 0x080;
const F_POINTS_C: u32 = 0x090;
const F_FLAGS_C: u32 = 0x0a0;
const F_COLOURS_C: u32 = 0x0b0;
// Three `u16` each: the vertex indices of the triangle, its neighbour triangles, the neighbours
// of the triangle across a navmesh edge (read and not used), the neighbours of the neighbour
// triangle, and the vertex indices of the triangle found across an edge.
const F_CORNERS: u32 = 0x0c0;
const F_NEIGHBOURS: u32 = 0x0c8;
const F_OTHER_NEIGHBOURS: u32 = 0x0d0;
const F_BACK_NEIGHBOURS: u32 = 0x0d8;
const F_OTHER_CORNERS: u32 = 0x0e0;
/// The border information: a `u16` kind, then two bytes (flags).
const F_BORDER: u32 = 0x0e8;
// `NiPoint3`s (0x10 bytes each): the corners of the triangle (three), the corners of the
// triangle across (three), the two ends of a connection line, eight scratch points, the
// direction step, four box ends, the translation being built.
const F_CORNER_POINTS: u32 = 0x0f0;
const F_OTHER_CORNER_POINTS: u32 = 0x120;
const F_LINE_START: u32 = 0x150;
const F_LINE_END: u32 = 0x160;
const F_SCRATCH: u32 = 0x170;
const F_DIRECTION: u32 = 0x1f0;
const F_BOX_POINTS: u32 = 0x200;
const F_TRANSLATE: u32 = 0x240;
/// The colour of a sphere, and the `NiUpdateData` built at the end.
const F_SPHERE_COLOUR: u32 = 0x250;
const F_UPDATE: u32 = 0x260;

/// The counters and buffers `AddDrawOnlyNavMeshes` keeps while it walks the triangles of one
/// navmesh.
struct Build {
    this: u32,
    frame: u32,
    /// Number of vertices of the triangle shape (grows with every triangle drawn in a style
    /// colour).
    a_count: u32,
    /// Number of points used in the first and second sets of lines.
    b_count: u32,
    c_count: u32,
    /// The triangle shape's index buffer and how much of it is written.
    index_buffer: u32,
    index_cursor: u32,
}

impl Build {
    fn push_index(&mut self, e: &mut Engine, value: u32) {
        e.mem
            .set_u16(self.index_buffer + 2 * self.index_cursor, low_u16(value));
        self.index_cursor += 1;
    }
}

/// `node->AttachChild(child, true)`: virtual slot 0xDC.
fn attach_child(e: &mut Engine, node: u32, child: u32) {
    e.vcall(node, SLOT_ATTACH_CHILD, &args![child, 1u32]);
}

/// `target->AttachProperty(property)` for the object in the pointer slot `target_slot`.
fn attach_property(e: &mut Engine, target_slot: u32, property: u32) {
    let target = deref(e, target_slot);
    e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![target, property]);
}

/// Builds the translation `(x, y, z)` and sets it on the object in `target_slot`.
fn set_translation(e: &mut Engine, frame: u32, target_slot: u32, x: f32, y: f32, z: f32) {
    let translation = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, Ptr::<()>::new(frame + F_TRANSLATE), x, y, z)
    );
    let target = deref(e, target_slot);
    e.call(NI_AV_OBJECT_SET_TRANSLATE, &args![target, translation]);
}

/// A new line-set object over copies of the points, colours and flags of three parallel arrays
/// (`count` entries): the copies are allocated first (12, 16 and 1 bytes per entry), filled from
/// the arrays, and handed to `NiLines`; null when its allocation failed.
fn new_lines(
    e: &mut Engine,
    points_array: u32,
    colours_array: u32,
    flags_array: u32,
    count: u32,
) -> u32 {
    let points = new_array_with_constructor(e, count, 12, NI_POINT3_CONSTRUCT);
    let colours = new_array_with_constructor(e, count, 16, NI_COLOR_A_DEFAULT_CONSTRUCT);
    let flags = e.call(OPERATOR_NEW, &args![count]).u32();
    let source = point_at(e, points_array, 0);
    e.call(MEMCPY, &args![points, source, count.wrapping_mul(12)]);
    let source = colour_at(e, colours_array, 0);
    e.call(MEMCPY, &args![colours, source, count.wrapping_shl(4)]);
    let source = typed_call!(
        FAMILY,
        0x006a_62f0,
        byte_array_at(e, Ptr::new(flags_array), 0)
    );
    e.call(MEMCPY, &args![flags, source, count]);
    let memory = e.call(NI_ALLOC, &args![0xc4u32]).u32();
    if memory == 0 {
        return 0;
    }
    e.call(
        NI_LINES_CONSTRUCT,
        &args![
            memory,
            count & 0xffff,
            points,
            colours,
            0u32,
            0u32,
            0u32,
            flags
        ],
    )
    .u32()
}

/// A shader property in the slot: new `BSShaderNoLightingProperty` (built into `construct` or
/// assigned), then flag 0x20 cleared.
fn set_up_shader_property(e: &mut Engine, slot: u32, construct: bool) {
    let property = new_no_lighting_property(e);
    if construct {
        pointer_construct(e, slot, property);
    } else {
        pointer_assign(e, slot, property);
    }
    let property = deref(e, slot);
    e.call(BS_SHADER_PROPERTY_SET_FLAG, &args![property, 0x20u32, 0u32]);
}

// Typed from 006a37a0
/// `NavMeshRender::AddDrawOnlyNavMeshes` (Xbox PDB): draws the navmeshes of `cell` unless the
/// cell already has a node in the cell map. A new node is made (capacity: twice the number of
/// navmeshes), attached to the root draw node and entered in the cell map; then every navmesh of
/// the cell becomes a set of scene objects under it (see [`draw_nav_mesh`]). With `update` the
/// root node is updated at the end.
///
/// The compiler's exception states and the stack cookie check are not done.
pub fn add_draw_only_nav_meshes(e: &mut Engine, this: Ptr<NavMeshRender>, cell: Ptr, update: bool) {
    if cell.is_null() {
        return;
    }
    let frame = e.mem.alloc(FRAME_SIZE);
    add_cell_nodes(e, this.addr(), cell.addr(), update, frame);
    e.mem.free(frame);
}

/// The body of `AddDrawOnlyNavMeshes` after the null check, on the locals block `frame`.
fn add_cell_nodes(e: &mut Engine, this: u32, cell: u32, update: bool, frame: u32) {
    let nav_meshes = e.call(CELL_NAV_MESH_ARRAY, &args![cell]).u32();
    if nav_meshes == 0 {
        return;
    }
    let mesh_count = e.call(NAV_MESH_ARRAY_COUNT, &args![nav_meshes]).u32();
    pointer_construct(e, frame + F_NODE, 0);
    let cell_map = this + NAV_MESH_CELL_MAP;
    if e.call(NI_T_MAP_GET_AT, &args![cell_map, cell, frame + F_NODE])
        .bool()
    {
        pointer_destroy(e, frame + F_NODE);
        return;
    }
    let memory = e.call(NI_ALLOC, &args![0xacu32]).u32();
    let node = if memory == 0 {
        0
    } else {
        e.call(
            NI_NODE_CONSTRUCT,
            &args![memory, mesh_count.wrapping_shl(1)],
        )
        .u32()
    };
    pointer_assign(e, frame + F_NODE, node);
    let root = deref(e, ROOT_DRAW_NODE);
    let new_node = deref(e, frame + F_NODE);
    e.vcall(root, SLOT_ATTACH_CHILD, &args![new_node, 1u32]);
    e.call(NI_POINTER_COPY, &args![frame + F_NODE_COPY, frame + F_NODE]);
    let copy = e.mem.u32(frame + F_NODE_COPY);
    e.call(NI_T_MAP_SET_AT, &args![cell_map, cell, copy]);

    e.call(NAV_MESH_POINTER_CONSTRUCT, &args![frame + F_MESH]);
    for index in 0..mesh_count {
        let made = e
            .call(
                NAV_MESH_ARRAY_GET,
                &args![nav_meshes, frame + F_MESH_TEMP, index],
            )
            .u32();
        e.call(NAV_MESH_POINTER_ASSIGN, &args![frame + F_MESH, made]);
        e.call(NAV_MESH_POINTER_DESTROY, &args![frame + F_MESH_TEMP]);
        draw_nav_mesh(e, this, frame);
    }
    if update {
        update_root(e, frame + F_UPDATE);
        let root = deref(e, ROOT_DRAW_NODE);
        e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![root]);
    }
    e.call(NAV_MESH_POINTER_DESTROY, &args![frame + F_MESH]);
    pointer_destroy(e, frame + F_NODE);
}

/// Builds the scene objects of the navmesh in `F_MESH` under the cell's node: a triangle shape
/// (vertices, a colour per vertex, an index per triangle corner; triangles in a style colour get
/// vertices of their own), up to two sets of lines (borders, connections), the boxes of the cover
/// edges, and a sphere for each of the mesh's spheres.
///
/// A mesh without triangles is skipped.
fn draw_nav_mesh(e: &mut Engine, this: u32, frame: u32) {
    let mesh_slot = frame + F_MESH;
    let mesh = deref(e, mesh_slot);
    let triangle_count = typed_call!(
        FAMILY,
        0x0055_8200,
        super::navmesh::triangle_count(e, Ptr::new(mesh))
    );
    let mesh = deref(e, mesh_slot);
    let vertex_count = e.call(NAV_MESH_VERTEX_COUNT, &args![mesh]).u32();
    if triangle_count == 0 {
        return;
    }
    let mesh = deref(e, mesh_slot);
    let is_special = typed_call!(
        leaf::FAMILY,
        0x0044_0da0,
        leaf::form_flag_800(e, Ptr::<()>::new(mesh))
    );

    typed_call!(
        FAMILY,
        0x006a_65e0,
        point_array_new(e, Ptr::new(frame + F_POINTS_A), vertex_count)
    );
    typed_call!(
        FAMILY,
        0x006a_6610,
        colour_array_new(e, Ptr::new(frame + F_COLOURS_A), vertex_count)
    );
    let vertex_colour = style_colour(
        this,
        if is_special {
            STYLE_BLACK
        } else {
            STYLE_ORDINARY
        },
    );
    for index in 0..vertex_count {
        let mesh = deref(e, mesh_slot);
        let source = point_at(e, mesh + NAV_MESH_VERTICES, index);
        let target = point_at(e, frame + F_POINTS_A, index);
        copy_point(e, target, source);
        let target = colour_at(e, frame + F_COLOURS_A, index);
        copy_colour(e, target, vertex_colour);
    }

    let index_buffer = e
        .call(
            NI_ALLOC_ARRAY,
            &args![triangle_count.wrapping_mul(3).wrapping_shl(1)],
        )
        .u32();
    let line_capacity = triangle_count.wrapping_mul(6);
    typed_call!(
        FAMILY,
        0x006a_65e0,
        point_array_new(e, Ptr::new(frame + F_POINTS_B), line_capacity)
    );
    typed_call!(
        FAMILY,
        0x006a_67a0,
        byte_array_new(e, Ptr::new(frame + F_FLAGS_B), line_capacity)
    );
    typed_call!(
        FAMILY,
        0x006a_6610,
        colour_array_new(e, Ptr::new(frame + F_COLOURS_B), line_capacity)
    );
    typed_call!(
        FAMILY,
        0x006a_65e0,
        point_array_new(e, Ptr::new(frame + F_POINTS_C), line_capacity)
    );
    typed_call!(
        FAMILY,
        0x006a_67a0,
        byte_array_new(e, Ptr::new(frame + F_FLAGS_C), line_capacity)
    );
    typed_call!(
        FAMILY,
        0x006a_6610,
        colour_array_new(e, Ptr::new(frame + F_COLOURS_C), line_capacity)
    );
    let mut build = Build {
        this,
        frame,
        a_count: vertex_count,
        b_count: 0,
        c_count: 0,
        index_buffer,
        index_cursor: 0,
    };

    for triangle_index in 0..triangle_count {
        let mesh = deref(e, mesh_slot);
        let triangle = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(mesh), low_u16(triangle_index))
        )
        .addr();
        if typed_call!(
            FAMILY,
            0x0069_1140,
            super::navmesh::has_flags(e, Ptr::new(triangle), 0x20)
        ) {
            continue;
        }
        draw_triangle(e, &mut build, is_special, triangle_index, triangle);
    }

    finish_nav_mesh(e, &mut build, triangle_count);
}

/// One triangle of the navmesh: its vertex indices go into the index buffer (a triangle in a
/// style colour first gets three vertices of its own, in that colour), then each of its three
/// edges may add lines.
fn draw_triangle(
    e: &mut Engine,
    build: &mut Build,
    is_special: bool,
    triangle_index: u32,
    triangle: u32,
) {
    let (this, frame) = (build.this, build.frame);
    let mesh_slot = frame + F_MESH;
    let corners = frame + F_CORNERS;
    typed_call!(
        FAMILY,
        0x006a_5b30,
        triangle_vertices(
            e,
            Ptr::new(triangle),
            Ptr::new(corners),
            Ptr::new(corners + 2),
            Ptr::new(corners + 4),
        )
    );
    let corner = |e: &Engine, i: u32| u32::from(e.mem.u16(corners + 2 * i));
    if is_special {
        for i in 0..3 {
            let value = corner(e, i);
            build.push_index(e, value);
        }
    } else {
        let style = typed_call!(
            FAMILY,
            0x006a_5da0,
            triangle_style(e, Ptr::new(this), Ptr::new(triangle))
        );
        if style != 0 {
            let new_size = build.a_count + 3;
            e.call(
                POINT_ARRAY_SET_SIZE,
                &args![frame + F_POINTS_A, new_size, 1u32],
            );
            typed_call!(
                FAMILY,
                0x006a_6660,
                colour_array_set_size(e, Ptr::new(frame + F_COLOURS_A), new_size, true)
            );
            for i in 0..3 {
                let vertex = corner(e, i);
                let source = point_at(e, frame + F_POINTS_A, vertex);
                let target = point_at(e, frame + F_POINTS_A, build.a_count);
                copy_point(e, target, source);
                let target = colour_at(e, frame + F_COLOURS_A, build.a_count);
                copy_colour(e, target, style_colour(this, style));
                let value = build.a_count;
                build.push_index(e, value);
                build.a_count += 1;
            }
        } else {
            for i in 0..3 {
                let value = corner(e, i);
                build.push_index(e, value);
            }
        }
    }

    typed_call!(
        FAMILY,
        0x006a_5b70,
        triangle_links(
            e,
            Ptr::new(triangle),
            Ptr::new(frame + F_NEIGHBOURS),
            Ptr::new(frame + F_NEIGHBOURS + 2),
            Ptr::new(frame + F_NEIGHBOURS + 4),
        )
    );
    for edge in 0..3u32 {
        let next_b = build.b_count + 1;
        let edge_flag = typed_call!(
            FAMILY,
            0x0068_f1d0,
            super::navmesh::edge_flag(e, Ptr::new(triangle), edge)
        );
        let neighbour = e.mem.u16(frame + F_NEIGHBOURS + 2 * edge);
        if e.mem.u8(DRAW_CONNECTIONS) != 0 && neighbour != 0xffff {
            add_connection_line(e, build, triangle_index, edge, edge_flag);
        }
        if u32::from(neighbour) > triangle_index || edge_flag {
            let source = {
                let vertex = corner(e, edge);
                let mesh = deref(e, mesh_slot);
                point_at(e, mesh + NAV_MESH_VERTICES, vertex)
            };
            let target = point_at(e, frame + F_POINTS_B, build.b_count);
            copy_point(e, target, source);
            let source = {
                let vertex = corner(e, (edge + 1) % 3);
                let mesh = deref(e, mesh_slot);
                point_at(e, mesh + NAV_MESH_VERTICES, vertex)
            };
            let target = point_at(e, frame + F_POINTS_B, next_b);
            copy_point(e, target, source);
            let flag = typed_call!(
                FAMILY,
                0x006a_62f0,
                byte_array_at(e, Ptr::new(frame + F_FLAGS_B), build.b_count)
            );
            e.mem.set_u8(flag, 1);
            let flag = typed_call!(
                FAMILY,
                0x006a_62f0,
                byte_array_at(e, Ptr::new(frame + F_FLAGS_B), next_b)
            );
            e.mem.set_u8(flag, 0);
            if neighbour != 0xffff {
                // The colour of the line to a neighbouring triangle (the game's two branches,
                // for an edge to another navmesh and for one inside this mesh, write the same
                // colour).
                let ordinary = style_colour(this, STYLE_ORDINARY);
                let target = colour_at(e, frame + F_COLOURS_B, build.b_count);
                copy_colour(e, target, ordinary);
                let target = colour_at(e, frame + F_COLOURS_B, next_b);
                copy_colour(e, target, ordinary);
            } else {
                add_border_edge(e, build, triangle, edge, next_b);
            }
            build.b_count += 2;
        }
    }
}

/// For a triangle edge that has a neighbour, with the connection lines on: finds the edge of the
/// neighbour that leads back to this triangle (across a navmesh border through the edge extra
/// info, else inside the mesh) and, if there is one, adds a line between two points weighted from
/// the corners of the two triangles to the second set of lines.
fn add_connection_line(
    e: &mut Engine,
    build: &mut Build,
    triangle_index: u32,
    edge: u32,
    edge_flag: bool,
) {
    let (this, frame) = (build.this, build.frame);
    let mesh_slot = frame + F_MESH;
    let other_mesh_slot = frame + F_OTHER_MESH;
    e.call(NAV_MESH_POINTER_COPY, &args![other_mesh_slot, mesh_slot]);
    let mut other_triangle = 0u32;
    let mut back_edge: Option<u32> = None;
    if edge_flag {
        let mesh = deref(e, mesh_slot);
        let info = typed_call!(
            FAMILY,
            0x0068_f230,
            super::navmesh::edge_info(e, Ptr::new(mesh), low_u16(triangle_index), edge as i32)
        );
        let target = if info != 0 { e.mem.u32(info + 4) } else { 0 };
        if info != 0
            && target != 0
            && typed_call!(
                FAMILY,
                0x0069_dfb0,
                super::navmesh::is_loaded(e, Ptr::<()>::new(target).cast())
            )
        {
            typed_call!(
                FAMILY,
                0x0069_0860,
                super::navmesh_records::info_get_mesh(
                    e,
                    Ptr::new(target),
                    Ptr::new(other_mesh_slot)
                )
            );
            let other_index = e.mem.u16(info + 8);
            let other_mesh = deref(e, other_mesh_slot);
            other_triangle = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, Ptr::new(other_mesh), other_index)
            )
            .addr();
            typed_call!(
                FAMILY,
                0x006a_5b70,
                triangle_links(
                    e,
                    Ptr::new(other_triangle),
                    Ptr::new(frame + F_OTHER_NEIGHBOURS),
                    Ptr::new(frame + F_OTHER_NEIGHBOURS + 2),
                    Ptr::new(frame + F_OTHER_NEIGHBOURS + 4),
                )
            );
            for other_edge in 0..3u32 {
                if typed_call!(
                    FAMILY,
                    0x0068_f1d0,
                    super::navmesh::edge_flag(e, Ptr::new(other_triangle), other_edge)
                ) {
                    let other_mesh = deref(e, other_mesh_slot);
                    let back_info = typed_call!(
                        FAMILY,
                        0x0068_f230,
                        super::navmesh::edge_info(
                            e,
                            Ptr::new(other_mesh),
                            other_index,
                            other_edge as i32
                        )
                    );
                    if back_info != 0 {
                        e.call(NAV_MESH_POINTER_CONSTRUCT, &args![frame + F_BACK_EDGE_MESH]);
                        let back_target = e.mem.u32(back_info + 4);
                        typed_call!(
                            FAMILY,
                            0x0069_0860,
                            super::navmesh_records::info_get_mesh(
                                e,
                                Ptr::new(back_target),
                                Ptr::new(frame + F_BACK_EDGE_MESH)
                            )
                        );
                        let same = e
                            .call(
                                NAV_MESH_POINTER_EQUAL,
                                &args![frame + F_BACK_EDGE_MESH, mesh_slot],
                            )
                            .u32()
                            != 0;
                        if same && u32::from(e.mem.u16(back_info + 8)) == triangle_index {
                            back_edge = Some(other_edge);
                        }
                        e.call(NAV_MESH_POINTER_DESTROY, &args![frame + F_BACK_EDGE_MESH]);
                    }
                }
            }
        }
    } else {
        let neighbour = e.mem.u16(frame + F_NEIGHBOURS + 2 * edge);
        let mesh = deref(e, mesh_slot);
        other_triangle = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(mesh), neighbour)
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006a_5b70,
            triangle_links(
                e,
                Ptr::new(other_triangle),
                Ptr::new(frame + F_BACK_NEIGHBOURS),
                Ptr::new(frame + F_BACK_NEIGHBOURS + 2),
                Ptr::new(frame + F_BACK_NEIGHBOURS + 4),
            )
        );
        for other_edge in 0..3u32 {
            if u32::from(e.mem.u16(frame + F_BACK_NEIGHBOURS + 2 * other_edge)) == triangle_index {
                back_edge = Some(other_edge);
            }
        }
    }

    if let Some(back_edge) = back_edge {
        let corners = frame + F_CORNERS;
        let line_next = build.c_count + 1;
        let weight_a = e.global::<f32>(CONNECTION_WEIGHT_A);
        let weight_b = e.global::<f32>(CONNECTION_WEIGHT_B);
        let weight_c = e.global::<f32>(CONNECTION_WEIGHT_C);
        // The corners of this triangle, starting at the edge's own vertex.
        for slot in 0..3u32 {
            let vertex = u32::from(e.mem.u16(corners + 2 * ((edge + slot) % 3)));
            let mesh = deref(e, mesh_slot);
            let source = point_at(e, mesh + NAV_MESH_VERTICES, vertex);
            copy_point(e, frame + F_CORNER_POINTS + 0x10 * slot, source);
        }
        let (p1, p2, p3) = (
            frame + F_CORNER_POINTS,
            frame + F_CORNER_POINTS + 0x10,
            frame + F_CORNER_POINTS + 0x20,
        );
        // (P2 * a) + (P1 * b) + (P3 * c), in the order the game evaluates it.
        let third = scale_point(e, p3, frame + F_SCRATCH, weight_c);
        let first = scale_point(e, p1, frame + F_SCRATCH + 0x10, weight_b);
        let second = scale_point(e, p2, frame + F_SCRATCH + 0x20, weight_a);
        let sum = add_points(e, second, frame + F_SCRATCH + 0x30, first);
        add_points(e, sum, frame + F_LINE_START, third);

        typed_call!(
            FAMILY,
            0x006a_5b30,
            triangle_vertices(
                e,
                Ptr::new(other_triangle),
                Ptr::new(frame + F_OTHER_CORNERS),
                Ptr::new(frame + F_OTHER_CORNERS + 2),
                Ptr::new(frame + F_OTHER_CORNERS + 4),
            )
        );
        for slot in 0..3u32 {
            let vertex = u32::from(
                e.mem
                    .u16(frame + F_OTHER_CORNERS + 2 * ((back_edge + slot) % 3)),
            );
            let other_mesh = deref(e, other_mesh_slot);
            let source = point_at(e, other_mesh + NAV_MESH_VERTICES, vertex);
            copy_point(e, frame + F_OTHER_CORNER_POINTS + 0x10 * slot, source);
        }
        let (q1, q2, q3) = (
            frame + F_OTHER_CORNER_POINTS,
            frame + F_OTHER_CORNER_POINTS + 0x10,
            frame + F_OTHER_CORNER_POINTS + 0x20,
        );
        let third = scale_point(e, q3, frame + F_SCRATCH + 0x40, weight_c);
        let second = scale_point(e, q2, frame + F_SCRATCH + 0x50, weight_b);
        let first = scale_point(e, q1, frame + F_SCRATCH + 0x60, weight_a);
        let sum = add_points(e, first, frame + F_SCRATCH + 0x70, second);
        add_points(e, sum, frame + F_LINE_END, third);

        let target = point_at(e, frame + F_POINTS_C, build.c_count);
        copy_point(e, target, frame + F_LINE_START);
        let target = point_at(e, frame + F_POINTS_C, line_next);
        copy_point(e, target, frame + F_LINE_END);
        let flag = typed_call!(
            FAMILY,
            0x006a_62f0,
            byte_array_at(e, Ptr::new(frame + F_FLAGS_C), build.c_count)
        );
        e.mem.set_u8(flag, 1);
        let flag = typed_call!(
            FAMILY,
            0x006a_62f0,
            byte_array_at(e, Ptr::new(frame + F_FLAGS_C), line_next)
        );
        e.mem.set_u8(flag, 0);
        let target = colour_at(e, frame + F_COLOURS_C, build.c_count);
        copy_colour(e, target, style_colour(this, STYLE_CONNECTION_START));
        let target = colour_at(e, frame + F_COLOURS_C, line_next);
        copy_colour(e, target, style_colour(this, STYLE_CONNECTION_END));
        build.c_count += 2;
    }
    e.call(NAV_MESH_POINTER_DESTROY, &args![other_mesh_slot]);
}

/// The border edge of a triangle (no neighbour): both ends of the line get the colour of the
/// border kind (0, 1, 2, 15, other), and with the cover boxes on and a kind above 1 the edge gets
/// a box of a height by its kind (and smaller boxes at its ends where the border information says
/// so).
fn add_border_edge(e: &mut Engine, build: &mut Build, triangle: u32, edge: u32, next_b: u32) {
    let (this, frame) = (build.this, build.frame);
    let border = frame + F_BORDER;
    e.mem.set_u16(border, 0);
    e.mem.set_u8(border + 2, 0);
    e.mem.set_u8(border + 3, 0);
    if edge < 2 {
        typed_call!(
            FAMILY,
            0x0069_1040,
            super::navmesh::unpack_edge_bits(
                e,
                Ptr::new(triangle),
                low_u16(edge),
                Ptr::new(border),
                Ptr::new(border + 2),
                Ptr::new(border + 3),
            )
        );
    }
    let kind = u32::from(e.mem.u16(border));
    let style = match kind {
        0 => STYLE_BORDER_KIND_0,
        1 => STYLE_BLACK,
        2 => STYLE_BORDER_KIND_2,
        15 => STYLE_BORDER_KIND_15,
        _ => STYLE_BORDER_OTHER,
    };
    let target = colour_at(e, frame + F_COLOURS_B, build.b_count);
    copy_colour(e, target, style_colour(this, style));
    let target = colour_at(e, frame + F_COLOURS_B, next_b);
    copy_colour(e, target, style_colour(this, style));
    if e.mem.u8(DRAW_COVER) != 0 && kind > 1 {
        add_cover_boxes(e, build, next_b, kind);
    }
}

/// The boxes drawn on a cover edge: one along the edge, and (by the two border flags) one at each
/// end.
fn add_cover_boxes(e: &mut Engine, build: &mut Build, next_b: u32, kind: u32) {
    let (this, frame) = (build.this, build.frame);
    let node_slot = frame + F_NODE;
    let border = frame + F_BORDER;
    let height = typed_call!(FAMILY, 0x006a_5af0, cover_height(e, kind));
    let box_size = e.global::<f32>(COVER_BOX_SIZE);
    let end_box_size = e.global::<f32>(COVER_END_BOX_SIZE);
    let end_height = height + e.global::<f32>(COVER_END_BOX_EXTRA_HEIGHT);

    let colour = colour_at(e, frame + F_COLOURS_B, build.b_count);
    let end = point_at(e, frame + F_POINTS_B, next_b);
    let start = point_at(e, frame + F_POINTS_B, build.b_count);
    let created = e
        .call(
            TEST_OBJECTS_CREATE_BOX,
            &args![start, end, box_size, box_size, height, 0.0f32, colour, 0u32],
        )
        .u32();
    let node = deref(e, node_slot);
    attach_child(e, node, created);

    let end = point_at(e, frame + F_POINTS_B, next_b);
    let start = point_at(e, frame + F_POINTS_B, build.b_count);
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::new(start),
            Ptr::new(frame + F_DIRECTION),
            Ptr::new(end)
        )
    );
    e.call(NI_POINT3_NORMALISE, &args![frame + F_DIRECTION]);
    let step = e.global::<f32>(COVER_STEP);
    typed_call!(
        FAMILY,
        0x0043_9180,
        super::point::scale_by(e, Ptr::new(frame + F_DIRECTION), step)
    );
    let black = style_colour(this, STYLE_BLACK);
    if e.mem.u8(border + 2) != 0 {
        let end = point_at(e, frame + F_POINTS_B, next_b);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(end),
                Ptr::new(frame + F_BOX_POINTS),
                Ptr::new(frame + F_DIRECTION)
            )
        );
        let end = point_at(e, frame + F_POINTS_B, next_b);
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                Ptr::new(end),
                Ptr::new(frame + F_BOX_POINTS + 0x10),
                Ptr::new(frame + F_DIRECTION)
            )
        );
        let created = e
            .call(
                TEST_OBJECTS_CREATE_BOX,
                &args![
                    frame + F_BOX_POINTS,
                    frame + F_BOX_POINTS + 0x10,
                    end_box_size,
                    end_box_size,
                    end_height,
                    0.0f32,
                    black,
                    0u32
                ],
            )
            .u32();
        let node = deref(e, node_slot);
        attach_child(e, node, created);
    }
    if e.mem.u8(border + 3) != 0 {
        let start = point_at(e, frame + F_POINTS_B, build.b_count);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(start),
                Ptr::new(frame + F_BOX_POINTS + 0x20),
                Ptr::new(frame + F_DIRECTION)
            )
        );
        let start = point_at(e, frame + F_POINTS_B, build.b_count);
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                Ptr::new(start),
                Ptr::new(frame + F_BOX_POINTS + 0x30),
                Ptr::new(frame + F_DIRECTION)
            )
        );
        let created = e
            .call(
                TEST_OBJECTS_CREATE_BOX,
                &args![
                    frame + F_BOX_POINTS + 0x20,
                    frame + F_BOX_POINTS + 0x30,
                    end_box_size,
                    end_box_size,
                    end_height,
                    0.0f32,
                    black,
                    0u32
                ],
            )
            .u32();
        let node = deref(e, node_slot);
        attach_child(e, node, created);
    }
}

/// After the triangles of one navmesh: makes the objects from the collected arrays and attaches
/// them under the cell's node, then destroys the arrays.
#[allow(clippy::too_many_lines)]
fn finish_nav_mesh(e: &mut Engine, build: &mut Build, triangle_count: u32) {
    let (this, frame) = (build.this, build.frame);
    let mesh_slot = frame + F_MESH;
    let node_slot = frame + F_NODE;

    // The first set of lines: borders.
    let lines = new_lines(
        e,
        frame + F_POINTS_B,
        frame + F_COLOURS_B,
        frame + F_FLAGS_B,
        build.b_count,
    );
    pointer_construct(e, frame + F_LINES_B, lines);
    set_up_shader_property(e, frame + F_SHADER_B, true);
    let shader = deref(e, frame + F_SHADER_B);
    attach_property(e, frame + F_LINES_B, shader);
    let material = deref(e, this + EDGE_AND_VERTEX_MATERIALS);
    attach_property(e, frame + F_LINES_B, material);
    let alpha = deref(e, this + 0x1e8);
    attach_property(e, frame + F_LINES_B, alpha);
    set_translation(e, frame, frame + F_LINES_B, 0.0, 0.0, 1.0);

    // The second set of lines: connections.
    pointer_construct(e, frame + F_LINES_C, 0);
    if build.c_count != 0 {
        let lines = new_lines(
            e,
            frame + F_POINTS_C,
            frame + F_COLOURS_C,
            frame + F_FLAGS_C,
            build.c_count,
        );
        pointer_assign(e, frame + F_LINES_C, lines);
        set_up_shader_property(e, frame + F_SHADER_B, false);
        let shader = deref(e, frame + F_SHADER_B);
        attach_property(e, frame + F_LINES_C, shader);
        let alpha = deref(e, this + 0x1e8);
        attach_property(e, frame + F_LINES_C, alpha);
        let height = e.global::<f32>(LINES_C_HEIGHT);
        set_translation(e, frame, frame + F_LINES_C, 0.0, 0.0, height);
    }

    // The triangle shape.
    let a_count = build.a_count;
    let points = new_array_with_constructor(e, a_count, 12, NI_POINT3_CONSTRUCT);
    let colours = new_array_with_constructor(e, a_count, 16, NI_COLOR_A_DEFAULT_CONSTRUCT);
    let source = point_at(e, frame + F_POINTS_A, 0);
    e.call(MEMCPY, &args![points, source, a_count.wrapping_mul(12)]);
    let source = colour_at(e, frame + F_COLOURS_A, 0);
    e.call(MEMCPY, &args![colours, source, a_count.wrapping_shl(4)]);
    let memory = e.call(NI_ALLOC, &args![0xc4u32]).u32();
    let shape = if memory == 0 {
        0
    } else {
        e.call(
            NI_TRI_SHAPE_CONSTRUCT,
            &args![
                memory,
                a_count & 0xffff,
                points,
                0u32,
                colours,
                0u32,
                0u32,
                0u32,
                triangle_count & 0xffff,
                build.index_buffer
            ],
        )
        .u32()
    };
    pointer_construct(e, frame + F_TRI_SHAPE, shape);
    e.call(
        NI_FIXED_STRING_CONSTRUCT,
        &args![frame + F_NAME, TRI_SHAPE_NAME],
    );
    let target = deref(e, frame + F_TRI_SHAPE);
    e.call(NI_AV_OBJECT_SET_NAME, &args![target, frame + F_NAME]);
    e.call(NI_FIXED_STRING_DESTROY, &args![frame + F_NAME]);
    set_up_shader_property(e, frame + F_SHADER_A, true);
    let material = deref(e, this + TRIANGLE_MATERIALS);
    attach_property(e, frame + F_TRI_SHAPE, material);
    let alpha = deref(e, this + 0x1e8);
    attach_property(e, frame + F_TRI_SHAPE, alpha);
    let shader = deref(e, frame + F_SHADER_A);
    attach_property(e, frame + F_TRI_SHAPE, shader);
    set_translation(e, frame, frame + F_TRI_SHAPE, 0.0, 0.0, 1.0);

    // The spheres of the mesh.
    let mut sphere_index = 0u32;
    loop {
        let mesh = deref(e, mesh_slot);
        let sphere_count = typed_call!(
            FAMILY,
            0x0069_1620,
            super::navmesh::avoid_node_count(e, Ptr::new(mesh))
        );
        if sphere_index >= sphere_count {
            break;
        }
        let mesh = deref(e, mesh_slot);
        let sphere = typed_call!(
            FAMILY,
            0x0069_1640,
            super::navmesh::avoid_node_at(e, Ptr::new(mesh), sphere_index)
        )
        .addr();
        let red = e.global::<f32>(QUARTER);
        let alpha = e.global::<f32>(HALF);
        let colour = e
            .call(
                NI_COLOR_A_CONSTRUCT,
                &args![frame + F_SPHERE_COLOUR, red, 0.0f32, 0.0f32, alpha],
            )
            .u32();
        let radius = e.call(SPHERE_RADIUS, &args![sphere]).f32();
        let made = e
            .call(
                TEST_OBJECTS_CREATE_SPHERE,
                &args![radius, 10u32, 10u32, colour],
            )
            .u32();
        pointer_construct(e, frame + F_SPHERE, made);
        let memory = e.call(NI_ALLOC, &args![0x1cu32]).u32();
        let alpha_property = if memory == 0 {
            0
        } else {
            e.call(NI_ALPHA_PROPERTY_CONSTRUCT, &args![memory]).u32()
        };
        pointer_construct(e, frame + F_SPHERE_ALPHA, alpha_property);
        let alpha_property = deref(e, frame + F_SPHERE_ALPHA);
        e.call(NI_ALPHA_PROPERTY_SET_BLENDING, &args![alpha_property, 1u32]);
        let alpha_property = deref(e, frame + F_SPHERE_ALPHA);
        attach_property(e, frame + F_SPHERE, alpha_property);
        let position = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, Ptr::<()>::new(sphere))
        );
        let target = deref(e, frame + F_SPHERE);
        e.call(NI_AV_OBJECT_SET_TRANSLATE, &args![target, position]);
        let node = deref(e, node_slot);
        let child = deref(e, frame + F_SPHERE);
        attach_child(e, node, child);
        pointer_destroy(e, frame + F_SPHERE_ALPHA);
        pointer_destroy(e, frame + F_SPHERE);
        sphere_index += 1;
    }

    let node = deref(e, node_slot);
    let child = deref(e, frame + F_LINES_B);
    attach_child(e, node, child);
    let node = deref(e, node_slot);
    let child = deref(e, frame + F_TRI_SHAPE);
    attach_child(e, node, child);
    if build.c_count != 0 {
        let node = deref(e, node_slot);
        let child = deref(e, frame + F_LINES_C);
        attach_child(e, node, child);
    }
    let node = deref(e, node_slot);
    e.call(ADD_NO_LIGHTING_PROPERTY_RECURSE, &args![node]);
    let node = deref(e, node_slot);
    e.call(SHADER_MANAGER_PREPARE_OBJECT, &args![node, 0u32, 0u32]);

    pointer_destroy(e, frame + F_SHADER_A);
    pointer_destroy(e, frame + F_TRI_SHAPE);
    pointer_destroy(e, frame + F_LINES_C);
    pointer_destroy(e, frame + F_SHADER_B);
    pointer_destroy(e, frame + F_LINES_B);
    typed_call!(
        FAMILY,
        0x006a_6640,
        colour_array_dtor(e, Ptr::new(frame + F_COLOURS_C))
    );
    typed_call!(
        FAMILY,
        0x006a_67d0,
        byte_array_dtor(e, Ptr::new(frame + F_FLAGS_C))
    );
    e.call(POINT_ARRAY_DESTRUCTOR, &args![frame + F_POINTS_C]);
    typed_call!(
        FAMILY,
        0x006a_6640,
        colour_array_dtor(e, Ptr::new(frame + F_COLOURS_B))
    );
    typed_call!(
        FAMILY,
        0x006a_67d0,
        byte_array_dtor(e, Ptr::new(frame + F_FLAGS_B))
    );
    e.call(POINT_ARRAY_DESTRUCTOR, &args![frame + F_POINTS_B]);
    typed_call!(
        FAMILY,
        0x006a_6640,
        colour_array_dtor(e, Ptr::new(frame + F_COLOURS_A))
    );
    e.call(POINT_ARRAY_DESTRUCTOR, &args![frame + F_POINTS_A]);
}

/// This unit's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006a_2920, init_sdm()),
        entry!(0x006a_29a0, shutdown()),
        entry!(
            0x006a_29f0,
            render_scalar_deleting_dtor(Ptr<NavMeshRender>, u32) -> Ptr<NavMeshRender>
        ),
        entry!(
            0x006a_2a20,
            nav_mesh_render_new(Ptr<NavMeshRender>) -> Ptr<NavMeshRender>
        ),
        entry!(0x006a_3580, render_dtor(Ptr<NavMeshRender>)),
        entry!(0x006a_36e0, set_draw(Ptr<NavMeshRender>, u8)),
        entry!(
            0x006a_37a0,
            add_draw_only_nav_meshes(Ptr<NavMeshRender>, Ptr, bool)
        ),
        entry!(0x006a_5af0, cover_height(u32) -> f32),
        entry!(0x006a_5b30, triangle_vertices(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x006a_5b70, triangle_links(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x006a_5bb0,
            remove_draw_only_nav_meshes(Ptr<NavMeshRender>, Ptr)
        ),
        entry!(0x006a_5ca0, redraw(Ptr<NavMeshRender>)),
        entry!(0x006a_5da0, triangle_style(Ptr<NavMeshRender>, Ptr) -> u32),
        entry!(
            0x006a_5ee0,
            set_transparent_overlay(Ptr<NavMeshRender>, bool)
        ),
        entry!(0x006a_61b0, detach_geometry(Ptr<NavMeshRender>)),
        entry!(0x006a_6290, nav_mesh_map_new(Ptr, u32) -> Ptr),
        entry!(0x006a_62c0, cell_map_new(Ptr, u32) -> Ptr),
        entry!(0x006a_62f0, byte_array_at(Ptr, u32) -> u32),
        entry!(0x006a_6310, nav_mesh_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6340, cell_map_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6370, nav_mesh_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6450, nav_mesh_map_dtor(Ptr)),
        entry!(0x006a_64e0, cell_map_base_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6550, cell_map_dtor(Ptr)),
        entry!(0x006a_65e0, point_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6610, colour_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_6640, colour_array_dtor(Ptr)),
        entry!(0x006a_6660, colour_array_set_size(Ptr, u32, bool)),
        entry!(0x006a_67a0, byte_array_new(Ptr, u32) -> Ptr),
        entry!(0x006a_67d0, byte_array_dtor(Ptr)),
        entry!(0x006a_67f0, nav_mesh_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6820, cell_map_base_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6850, colour_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_6880, byte_array_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x006a_69b0, colour_array_base_new(Ptr, u32, u32)),
    ]
}
