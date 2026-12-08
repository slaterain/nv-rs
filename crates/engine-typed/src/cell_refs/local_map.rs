//! The cell's local map pictures: `TESObjectCELL::TakeLocalMapPicture` (`0054e830`, Xbox PDB), which
//! draws the scene below a camera into a rendered texture, the exterior and interior pictures that
//! set that camera up above the cell and hide what must not show (`0054ee80`, `0054f500`), the two
//! getters that keep the picture's texture and empty its texture slots (`0054e640`, `0054e750`,
//! `0054e710`), and the small accessors the pictures use (`0054ede0`, `0054ee60`, `0054f4b0` to
//! `0054f4f0`).
//!
//! **Calls.** Every call the exe makes stays, in its order. The counted pointers' constructor,
//! assignments and destructor (`00633c90`, `0066b0d0`, `006e5cc0`, `0045cec0`) and the other
//! callees that are native are their typed calls; the rest go by address.
//!
//! **Frames.** Every local whose address the exe hands a callee (the counted pointers, the scope,
//! the culling process, the colours, the vectors, the matrices, the frustum, the update data) is at
//! its `ebp` offset in one guest frame of the exe's size. The values the exe keeps in its frame
//! across calls without handing them on (the saved flags, the nodes it hides) are not stored.
//!
//! **Floats.** The pictures place their camera with the x87's exact steps at the running thread's
//! precision (`x87_add`, `x87_sub`, `x87_div`), each stored with `FSTP dword`; the float constants
//! the exe moves with `FLD dword`/`FSTP dword` are quieted as that pair quiets them.

use super::FAMILY;
use crate::native::to_float;
use crate::{
    ai, ai_queries, animation, culling, dispatch, extra_data, game_update, multibound, render,
    scene, scripts, shader,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0054_e640, exterior_local_map_texture(u32, u32)),
        entry!(0x0054_e710, clear_texture_slots(u32)),
        entry!(0x0054_e750, interior_local_map_texture(u32, i32, i32, u32)),
        entry!(0x0054_e830, take_local_map_picture(u32, u32, u32)),
        entry!(0x0054_ede0, render_into(u32, u32)),
        entry!(0x0054_ee60, set_trees_on(u8)),
        entry!(0x0054_ee80, take_exterior_local_map_picture(u32, u32)),
        entry!(0x0054_f4b0, fade_enabled() -> u8),
        entry!(0x0054_f4c0, grass_node() -> u32),
        entry!(0x0054_f4d0, set_trees_for_picture(u8)),
        entry!(0x0054_f4f0, precipitation_node() -> u32),
        entry!(0x0054_f500, take_interior_local_map_picture(u32, i32, i32, u32)),
    ]
}

/// The texture getters' frame (`sub esp, 0x10` after three words pushed) and their two counted
/// pointers: the texture they hand on and the picture.
const TEXTURE_FRAME: u32 = 0x1c;
const TEXTURE: u32 = 0x14;
const PICTURE: u32 = 0x18;

/// `TakeLocalMapPicture`'s frame (`sub esp, 0x134` after three words pushed) and its locals: the
/// first texture (kind 0x1e), the culling process, the second texture (kind 0x1c), the heap context
/// scope, the saved accumulator, a counted pointer the exe never fills, the saved clear colour, the
/// accumulator and the clear colour of the picture.
const PICTURE_FRAME: u32 = 0x140;
const FIRST: u32 = 0x10;
const CULLING: u32 = 0xdc;
const SECOND: u32 = 0xe0;
const SCOPE: u32 = 0xe4;
const SAVED_ACCUMULATOR: u32 = 0xe8;
const UNUSED: u32 = 0xec;
const SAVED_COLOR: u32 = 0x100;
const ACCUMULATOR: u32 = 0x110;
const CLEAR_COLOR: u32 = 0x124;

/// The exterior picture's frame (`sub esp, 0xe0` after three words pushed) and its locals: the node's
/// and the camera's update data, the node, the camera's position, the land's lowest and highest
/// point, the camera's rotation, the word the exe stores and never reads, the frustum, the camera,
/// the picture and the land's answer.
const EXTERIOR_FRAME: u32 = 0xec;
const EXTERIOR_CAMERA_UPDATE: u32 = 0x20;
const EXTERIOR_NODE_UPDATE: u32 = 0x2c;
const EXTERIOR_NODE: u32 = 0x30;
const EXTERIOR_POSITION: u32 = 0x3c;
const EXTERIOR_HEIGHTS: u32 = 0x44;
const EXTERIOR_MATRIX: u32 = 0x70;
const EXTERIOR_UNREAD: u32 = 0x78;
const EXTERIOR_FRUSTUM: u32 = 0x98;
const EXTERIOR_CAMERA: u32 = 0x9c;
const EXTERIOR_PICTURE: u32 = 0xb0;
const EXTERIOR_LAND_HEIGHTS: u32 = 0xc4;

/// The interior picture's frame (`sub esp, 0x130` after three words pushed) and its locals: the
/// camera's and the node's update data, the node, the camera's position, the bound's lowest and
/// highest point, the camera's rotation, the word the exe stores and never reads, the bound, the
/// frustum, the camera, the picture, the north rotation and the product of the two rotations.
const INTERIOR_FRAME: u32 = 0x13c;
const INTERIOR_CAMERA_UPDATE: u32 = 0x1c;
const INTERIOR_NODE_UPDATE: u32 = 0x28;
const INTERIOR_NODE: u32 = 0x2c;
const INTERIOR_POSITION: u32 = 0x38;
const INTERIOR_HEIGHTS: u32 = 0x40;
const INTERIOR_MATRIX: u32 = 0x70;
const INTERIOR_UNREAD: u32 = 0x78;
const INTERIOR_BOUND: u32 = 0x8c;
const INTERIOR_FRUSTUM: u32 = 0xa8;
const INTERIOR_CAMERA: u32 = 0xac;
const INTERIOR_PICTURE: u32 = 0xb8;
const INTERIOR_NORTH: u32 = 0xe4;
const INTERIOR_PRODUCT: u32 = 0x118;

/// The word both pictures store at `ebp-0x78` and never read.
const UNREAD_WORD: u32 = 0x880;

/// The heap context the picture runs under (`(scope, 0xe, 1, file, line)`, `00404eb0`): the
/// source file's name and the line.
const SCOPE_CONTEXT: u32 = 0xe;
const SCOPE_MODE: u8 = 1;
const SOURCE_FILE: u32 = 0x0102_ed68;
const SOURCE_LINE: u32 = 0x2251;
/// `BSCullingProcess`'s constructor (`thiscall(this, 0)`), its culling mode's begin
/// (`thiscall(this, mode)`) and end (`thiscall(this)`), and the modes of the scene and of the cell's
/// child 6.
const CULLING_PROCESS_NEW: u32 = 0x004a_0eb0;
const CULLING_BEGIN: u32 = 0x00c4_f270;
const CULLING_END: u32 = 0x00c4_f2d0;
const CULLING_SCENE: u32 = 3;
const CULLING_CHILD: u32 = 1;
/// The render target holder and the texture manager (`cdecl()`), the manager's two textures
/// (`thiscall(manager, holder, kind, 0, 0, 0)` and `thiscall(manager, holder, kind, 0, 0)`) with
/// their kinds, and the texture handed back (`thiscall(manager, texture)`).
const RENDER_TARGET_HOLDER: u32 = 0x004a_0e90;
const TEXTURE_MANAGER: u32 = 0x004a_0ea0;
const TEXTURE_MANAGER_CREATE: u32 = 0x00b6_e110;
const TEXTURE_MANAGER_CREATE_SHARED: u32 = 0x00b6_d370;
const TEXTURE_MANAGER_RETURN: u32 = 0x00b6_da10;
const FIRST_KIND: u32 = 0x1e;
const SECOND_KIND: u32 = 0x1c;
/// The holder's slots for its clear colour: read into a colour (0xb4) and set from one (0xac).
const SLOT_GET_CLEAR_COLOR: u32 = 0xb4;
const SLOT_SET_CLEAR_COLOR: u32 = 0xac;
/// The shadow scene node's byte +0x130 read (`thiscall(node)`) and set (`thiscall(node, byte)`).
const SCENE_NODE_FLAG: u32 = 0x005f_9ad0;
const SCENE_NODE_SET_FLAG: u32 = 0x005f_9af0;
/// Whether the water's main pass is on (`cdecl()`, `AL`), the water's node (`cdecl()`), and a node's
/// flag bit 0 (`00456610`, `thiscall(node)`).
const WATER_MAIN_PASS: u32 = 0x004e_9510;
const WATER_NODE: u32 = 0x004e_7ff0;
const NODE_CULLED: u32 = 0x0045_6610;
/// The render target group set (`cdecl(7, group)`), the one `0054ede0` sets (`cdecl(group, flag)`),
/// the slot both pass, and the two ends of the offscreen pass (`cdecl()`, main pass and not).
const SET_RENDER_TARGET: u32 = 0x00b6_b8d0;
const SET_RENDER_TARGET_GROUP: u32 = 0x00b6_b7d0;
const TARGET_SLOT: u32 = 7;
const END_MAIN_PASS: u32 = 0x00b6_b790;
const END_PASS: u32 = 0x00b6_b840;
/// The game's allocator (`cdecl(size)`), `BSShaderAccumulator`'s constructor
/// (`thiscall(this, 0x63, 1, 0x2f7)`) with its size and words, its scene node set
/// (`thiscall(this, node)`), its mode set (`thiscall(this, 9)`) and its flag set
/// (`thiscall(this, 1)`).
const ALLOCATE: u32 = 0x00aa_13e0;
const ACCUMULATOR_NEW: u32 = 0x00b6_60d0;
const ACCUMULATOR_SIZE: u32 = 0x280;
const ACCUMULATOR_WORDS: [u32; 3] = [0x63, 1, 0x2f7];
const ACCUMULATOR_SET_SCENE_NODE: u32 = 0x004a_1020;
const ACCUMULATOR_SET_MODE: u32 = 0x004a_1040;
const ACCUMULATOR_MODE: u32 = 9;
const ACCUMULATOR_SET_FLAG: u32 = 0x008a_5cf0;
/// `AccumulateScene` (`cdecl(camera, node, culling)`), and the scene's draw (`cdecl(camera,
/// accumulator, 0)`, the draw family's, by address: it takes two of the three words the exe pushes).
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const SCENE_DRAW: u32 = 0x00b6_c0d0;
/// The cell's child node the picture also draws.
const CHILD_DRAWN: u32 = 6;
/// The image space effect from the first texture into the second (`thiscall(manager, kind)` for
/// the effect, `thiscall(manager, effect, holder, from, to, 0, 0)` for its draw).
const IMAGE_SPACE_EFFECT: u32 = 0x004e_bbc0;
const IMAGE_SPACE_RENDER: u32 = 0x00b8_c830;
const EFFECT_KIND: u32 = 0xe;
/// The tree manager's bytes: +0x18 (the trees on) and +0x1b (set for the exterior picture).
const TREES_ON: u32 = 0x18;
const TREES_FOR_PICTURE: u32 = 0x1b;
/// A rendered texture's four counted texture slots (+0x30).
const TEXTURE_SLOTS: u32 = 0x30;
const TEXTURE_SLOT_COUNT: u32 = 4;

/// `BSFadeNode::bFadeEnabled` (a byte) and its setter (`cdecl(byte)`), the grass node (`011ca438`)
/// and the counted pointer of the precipitation's node (`011deda4`).
const FADE_ENABLED: u32 = 0x011a_d7b4;
const SET_FADE_ENABLED: u32 = 0x004e_20b0;
const GRASS_NODE: u32 = 0x011c_a438;
const PRECIPITATION_NODE: u32 = 0x011d_eda4;

/// The default vector (three words) the camera's position starts from.
const DEFAULT_VECTOR: u32 = 0x011f_426c;
/// `NiMatrix3::FromEulerAnglesXYZ` (`thiscall(matrix, x, y, z)`), the camera's rotation set
/// (`thiscall(node, matrix)`), a rotation about z (`thiscall(matrix, angle)`) and the identity.
const MATRIX_FROM_EULER: u32 = 0x00a5_9540;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const MATRIX_FROM_ANGLE: u32 = 0x004a_0c90;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const MATRIX_WORDS: u32 = 9;
/// The exterior camera's angles: -pi/2 about x and y (`01016b78`), pi/2 about z (`0101ff38`).
const QUARTER_TURN_BACK: u32 = 0x0101_6b78;
const QUARTER_TURN: u32 = 0x0101_ff38;
/// The interior camera's angles: pi (`0102e964`) over the double 2.0 (`01011590`).
const HALF_TURN: u32 = 0x0102_e964;
const TWO: u32 = 0x0101_1590;
/// `NiFrustum`: its planes (left, right, top, bottom, near, far) and its ortho byte; the near plane
/// (100.0, `01016410`), the half width of the picture (2176.0 and -2176.0, `0102f05c` and
/// `0102f060`).
const FRUSTUM_LEFT: u32 = 0;
const FRUSTUM_RIGHT: u32 = 4;
const FRUSTUM_TOP: u32 = 8;
const FRUSTUM_BOTTOM: u32 = 0xc;
const FRUSTUM_NEAR: u32 = 0x10;
const FRUSTUM_FAR: u32 = 0x14;
const FRUSTUM_ORTHO: u32 = 0x18;
const NEAR_PLANE: u32 = 0x0101_6410;
const HALF_WIDTH: u32 = 0x0102_f05c;
const NEGATIVE_HALF_WIDTH: u32 = 0x0102_f060;
/// The exterior picture's doubles: 32.0 off the camera's y (`0102f070`), 20000.0 above the land's
/// highest point (`0102f068`) and 10.0 past its lowest (`01020758`).
const EXTERIOR_Y_OFFSET: u32 = 0x0102_f070;
const EXTERIOR_HEIGHT: u32 = 0x0102_f068;
const EXTERIOR_DEPTH: u32 = 0x0102_0758;
/// The interior picture's doubles: 40000.0 above the bound's highest point (`0102f080`), 10000.0
/// past its lowest (`0102f078`), and the 0.0 the north rotation is compared with (`01012060`).
const INTERIOR_HEIGHT: u32 = 0x0102_f080;
const INTERIOR_DEPTH: u32 = 0x0102_f078;
const ZERO: u32 = 0x0101_2060;
/// A cell's size as a shift (4096), and the offsets of the exterior and interior camera within it.
const CELL_SHIFT: u32 = 12;
const EXTERIOR_OFFSET: i32 = 0x880;
const INTERIOR_OFFSET: i32 = 0x1080;
/// The cell's land (`thiscall(cell)`) and its lowest and highest point
/// (`TESObjectLAND::GetMinMaxLandHeight`, `thiscall(land, out)`, answers the two floats' address).
const CELL_LAND: u32 = 0x0054_6fb0;
const LAND_MIN_MAX_HEIGHT: u32 = 0x0053_f440;
/// `TESObjectCELL::AdjustCoordForNorthRotation` (`thiscall(cell, in, out, 0)`), the cell's first
/// reference of a base form (`thiscall(cell, form, 1)`) and the base form whose reference turns the
/// picture (`011ca254`).
const ADJUST_FOR_NORTH: u32 = 0x0055_5b10;
const FIRST_REFERENCE_OF: u32 = 0x0054_cf20;
const NORTH_FORM: u32 = 0x011c_a254;
/// The z angle among a reference's angles.
const ANGLE_Z: u32 = 8;
/// The `NiCamera` and `NiNode` sizes, and the node's initial child count.
const CAMERA_SIZE: u32 = 0x114;
const NODE_SIZE: u32 = 0xac;
const NODE_CHILDREN: u32 = 0;
/// A node's slots: attach a child (`(child, 1)`) and detach one (`(child)`).
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_DETACH_CHILD: u32 = 0xe8;
/// The cell's child nodes the pictures hide.
const CHILD_0: u32 = 0;
const CHILD_1: u32 = 1;
const CHILD_2: u32 = 2;
/// The cell's walk of its trees after the trees' picture byte is set and cleared (`thiscall(cell)`),
/// the object the trees are updated with afterwards (`cdecl()`).
const CELL_TREE_WALK: u32 = 0x0055_70d0;
const TREES_RESTORE_CAMERA: u32 = 0x0052_4c90;

/// A local of a frame of `size` bytes by its `ebp` offset.
fn local(frame: Ptr, size: u32, ebp_offset: u32) -> u32 {
    frame.addr() + size - ebp_offset
}

/// What the counted pointer at `slot` holds (`00559450`).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The counted pointer at `slot` made holding `object` (`00633c90`).
fn pointer_init(e: &mut Engine, slot: u32, object: u32) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(slot), Ptr::new(object))
    );
}

/// The counted pointer at `slot` assigned `object` (`0066b0d0`).
fn pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(object))
    );
}

/// The counted pointer at `slot` assigned what the one at `source` holds (`006e5cc0`).
fn pointer_copy(e: &mut Engine, slot: u32, source: u32) {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(slot), Ptr::new(source))
    );
}

/// The counted pointer at `slot` destroyed (`0045cec0`).
fn release_held(e: &mut Engine, slot: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(slot))
    );
}

/// `NiAVObject::SetAppCulled` (`00450f90`).
fn set_app_culled(e: &mut Engine, node: u32, culled: u8) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), culled)
    );
}

/// Child `index` of the cell's 3D (`00456fc0`).
fn cell_child(e: &mut Engine, cell: u32, index: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_6fc0,
        multibound::getters::cell_child(e, Ptr::new(cell), index)
    )
}

/// Whether the cell is an interior (`00425fd0`).
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

/// The shadow scene node `index` (`00450b80`).
fn shadow_scene_node(e: &mut Engine, index: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, index)
    )
}

/// The render target group of a rendered texture (`00b6b260`).
fn render_target_group(e: &mut Engine, texture: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x00b6_b260,
        scene::frame::render_target_group(e, Ptr::new(texture))
    )
}

/// The culling process's accumulator set (`004a0fd0`).
fn set_accumulator(e: &mut Engine, culling: u32, accumulator: u32) {
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, Ptr::new(culling), Ptr::new(accumulator))
    );
}

/// The shader manager's accumulator (`00b4f5c0`).
fn shader_accumulator(e: &mut Engine) -> u32 {
    typed_call!(
        render::FAMILY,
        0x00b4_f5c0,
        render::passes::shader_accumulator(e)
    )
}

/// The image space manager (`004e3270`).
fn image_space_manager(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x004e_3270,
        game_update::image_space::image_space_manager(e)
    )
}

fn render_target_holder(e: &mut Engine) -> u32 {
    e.call(RENDER_TARGET_HOLDER, &args![]).u32()
}

fn texture_manager(e: &mut Engine) -> u32 {
    e.call(TEXTURE_MANAGER, &args![]).u32()
}

/// The texture the counted pointer at `slot` holds made the render target: the group handed over
/// directly on the water's main pass, through [`render_into`] otherwise.
fn render_target(e: &mut Engine, main_pass: bool, slot: u32) {
    if main_pass {
        let texture = held(e, slot);
        let group = render_target_group(e, texture);
        e.call(SET_RENDER_TARGET, &args![TARGET_SLOT, group]);
    } else {
        let texture = held(e, slot);
        typed_call!(FAMILY, 0x0054_ede0, render_into(e, texture, TARGET_SLOT));
    }
}

fn end_pass(e: &mut Engine, main_pass: bool) {
    e.call(if main_pass { END_MAIN_PASS } else { END_PASS }, &args![]);
}

/// The node's flag bit 0 (`00456610`) when there is a node, the node then culled; 0 without one.
fn hide(e: &mut Engine, node: u32) -> u8 {
    if node == 0 {
        return 0;
    }
    let culled = e.call(NODE_CULLED, &args![node]).u8();
    set_app_culled(e, node, 1);
    culled
}

/// The node given back its flag, when there is a node.
fn show(e: &mut Engine, node: u32, culled: u8) {
    if node != 0 {
        set_app_culled(e, node, culled);
    }
}

/// The rendered texture of the picture in the counted pointer at `picture` (`004bc320` with index
/// 0) kept in the one at `texture`, the picture's texture slots emptied, the picture's pointer
/// destroyed.
fn keep_texture(e: &mut Engine, texture: u32, picture: u32) {
    let rendered = held(e, picture);
    let target = typed_call!(
        scene::FAMILY,
        0x004b_c320,
        scene::helpers::rendered_texture(e, Ptr::new(rendered), 0)
    );
    pointer_assign(e, texture, target);
    let rendered = held(e, picture);
    typed_call!(FAMILY, 0x0054_e710, clear_texture_slots(e, rendered));
    release_held(e, picture);
}

// Typed from 0054e640
/// `TESObjectCELL::GetExteriorLocalMapTexture` (the exe's string), `thiscall(cell, out)`, `RET 4`:
/// for an exterior cell the texture of its exterior picture, else none, into the counted pointer
/// `out`.
pub fn exterior_local_map_texture(e: &mut Engine, this: u32, out: u32) {
    e.with_stack(TEXTURE_FRAME, |e, frame| {
        let texture = local(frame, TEXTURE_FRAME, TEXTURE);
        let picture = local(frame, TEXTURE_FRAME, PICTURE);
        pointer_init(e, texture, 0);
        if !is_interior(e, this) {
            pointer_init(e, picture, 0);
            typed_call!(
                FAMILY,
                0x0054_ee80,
                take_exterior_local_map_picture(e, this, picture)
            );
            keep_texture(e, texture, picture);
        }
        pointer_copy(e, out, texture);
        release_held(e, texture);
    });
}

// Typed from 0054e710
/// The four counted texture slots of a rendered texture (+0x30) emptied (`thiscall(this)`).
pub fn clear_texture_slots(e: &mut Engine, this: u32) {
    for i in 0..TEXTURE_SLOT_COUNT {
        pointer_assign(e, this.wrapping_add(TEXTURE_SLOTS + 4 * i), 0);
    }
}

// Typed from 0054e750
/// `TESObjectCELL::GetInteriorLocalMapTexture` (Xbox PDB), `thiscall(cell, x, y, out)`, `RET 0xC`:
/// for an interior cell the texture of its picture at grid `(x, y)`, else none, into the counted
/// pointer `out`.
pub fn interior_local_map_texture(e: &mut Engine, this: u32, cell_x: i32, cell_y: i32, out: u32) {
    e.with_stack(TEXTURE_FRAME, |e, frame| {
        let texture = local(frame, TEXTURE_FRAME, TEXTURE);
        let picture = local(frame, TEXTURE_FRAME, PICTURE);
        pointer_init(e, texture, 0);
        if is_interior(e, this) {
            pointer_init(e, picture, 0);
            typed_call!(
                FAMILY,
                0x0054_f500,
                take_interior_local_map_picture(e, this, cell_x, cell_y, picture)
            );
            keep_texture(e, texture, picture);
        }
        pointer_copy(e, out, texture);
        release_held(e, texture);
    });
}

// Typed from 0054e830
/// `TESObjectCELL::TakeLocalMapPicture` (Xbox PDB), `thiscall(cell, camera, out)`, `RET 8`: under a
/// heap context scope, two textures from the texture manager (kinds 0x1e and 0x1c); with both, the
/// scene below `camera` (and the cell's child 6) accumulated and drawn into the first, and the image
/// space effect 0xe from the first into the second, the shader manager's accumulator, the holder's
/// clear colour, the shadow scene node's byte +0x130, the water node's flag and the trees' byte put
/// back afterwards. The second texture into the counted pointer `out`, the first handed back.
pub fn take_local_map_picture(e: &mut Engine, this: u32, camera: u32, out: u32) {
    e.with_stack(PICTURE_FRAME, |e, frame| {
        let at = |ebp_offset| local(frame, PICTURE_FRAME, ebp_offset);
        let (first, second, saved) = (at(FIRST), at(SECOND), at(SAVED_ACCUMULATOR));
        let (culling, scope, unused) = (at(CULLING), at(SCOPE), at(UNUSED));
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(
                e,
                Ptr::new(scope),
                SCOPE_CONTEXT,
                SCOPE_MODE,
                SOURCE_FILE,
                SOURCE_LINE
            )
        );
        let current = shader_accumulator(e);
        pointer_init(e, saved, current);
        e.call(CULLING_PROCESS_NEW, &args![culling, 0u32]);
        pointer_init(e, unused, 0);
        pointer_init(e, second, 0);
        pointer_init(e, first, 0);
        let holder = render_target_holder(e);
        let manager = texture_manager(e);
        let texture = e
            .call(
                TEXTURE_MANAGER_CREATE,
                &args![manager, holder, FIRST_KIND, 0u32, 0u32, 0u32],
            )
            .u32();
        pointer_assign(e, first, texture);
        let holder = render_target_holder(e);
        let manager = texture_manager(e);
        let texture = e
            .call(
                TEXTURE_MANAGER_CREATE_SHARED,
                &args![manager, holder, SECOND_KIND, 0u32, 0u32],
            )
            .u32();
        pointer_assign(e, second, texture);
        if held(e, second) != 0 && held(e, first) != 0 {
            draw_picture(e, this, camera, frame);
        }
        let texture = held(e, first);
        let manager = texture_manager(e);
        e.call(TEXTURE_MANAGER_RETURN, &args![manager, texture]);
        pointer_copy(e, out, second);
        let previous = held(e, saved);
        typed_call!(
            shader::FAMILY,
            0x00b5_4ac0,
            shader::tasks::set_accumulator(e, previous)
        );
        release_held(e, first);
        release_held(e, second);
        release_held(e, unused);
        typed_call!(
            scene::FAMILY,
            0x004a_0f60,
            scene::frame::culling_process_destruct(e, Ptr::new(culling))
        );
        release_held(e, saved);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, Ptr::new(scope))
        );
    });
}

/// [`take_local_map_picture`]'s draw, once both textures are there.
fn draw_picture(e: &mut Engine, this: u32, camera: u32, frame: Ptr) {
    let at = |ebp_offset| local(frame, PICTURE_FRAME, ebp_offset);
    let (first, second, culling) = (at(FIRST), at(SECOND), at(CULLING));
    let (saved_color, accumulator) = (at(SAVED_COLOR), at(ACCUMULATOR));
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, saved_color, 0.0, 0.0, 0.0, 0.0)
    );
    let holder = render_target_holder(e);
    e.vcall(holder, SLOT_GET_CLEAR_COLOR, &args![saved_color]);
    let holder = render_target_holder(e);
    let clear = typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, at(CLEAR_COLOR), 0.0, 0.0, 0.0, 1.0)
    );
    e.vcall(holder, SLOT_SET_CLEAR_COLOR, &args![clear]);
    let scene_node = shadow_scene_node(e, 0);
    let scene_node_flag = e.call(SCENE_NODE_FLAG, &args![scene_node]).u8();
    e.call(SCENE_NODE_SET_FLAG, &args![scene_node, 1u32]);
    let main_pass = e.call(WATER_MAIN_PASS, &args![]).bool();
    let water = e.call(WATER_NODE, &args![]).u32();
    let water_culled = hide(e, water);
    let trees_on = typed_call!(scene::FAMILY, 0x0054_ee20, scene::trees::trees_on(e));
    typed_call!(FAMILY, 0x0054_ee60, set_trees_on(e, 0));
    render_target(e, main_pass, first);
    let memory = e.call(ALLOCATE, &args![ACCUMULATOR_SIZE]).u32();
    let made = if memory != 0 {
        let [a, b, c] = ACCUMULATOR_WORDS;
        e.call(ACCUMULATOR_NEW, &args![memory, a, b, c]).u32()
    } else {
        0
    };
    pointer_init(e, accumulator, made);
    let object = held(e, accumulator);
    e.call(ACCUMULATOR_SET_SCENE_NODE, &args![object, scene_node]);
    let object = held(e, accumulator);
    set_accumulator(e, culling, object);
    let object = held(e, accumulator);
    e.call(ACCUMULATOR_SET_MODE, &args![object, ACCUMULATOR_MODE]);
    e.call(CULLING_BEGIN, &args![culling, CULLING_SCENE]);
    e.call(ACCUMULATE_SCENE, &args![camera, scene_node, culling]);
    e.call(CULLING_END, &args![culling]);
    if cell_child(e, this, CHILD_DRAWN) != 0 {
        e.call(CULLING_BEGIN, &args![culling, CULLING_CHILD]);
        let child = cell_child(e, this, CHILD_DRAWN);
        e.call(ACCUMULATE_SCENE, &args![camera, child, culling]);
        e.call(CULLING_END, &args![culling]);
    }
    let object = held(e, accumulator);
    e.call(SCENE_DRAW, &args![camera, object, 0u32]);
    set_accumulator(e, culling, 0);
    pointer_assign(e, accumulator, 0);
    end_pass(e, main_pass);
    typed_call!(FAMILY, 0x0054_ee60, set_trees_on(e, trees_on));
    show(e, water, water_culled);
    render_target(e, main_pass, second);
    let manager = image_space_manager(e);
    let effect = e
        .call(IMAGE_SPACE_EFFECT, &args![manager, EFFECT_KIND])
        .u32();
    let to = held(e, second);
    let from = held(e, first);
    let holder = render_target_holder(e);
    let manager = image_space_manager(e);
    e.call(
        IMAGE_SPACE_RENDER,
        &args![manager, effect, holder, from, to, 0u32, 0u32],
    );
    end_pass(e, main_pass);
    e.call(
        SCENE_NODE_SET_FLAG,
        &args![scene_node, u32::from(scene_node_flag)],
    );
    let current = shader_accumulator(e);
    e.call(ACCUMULATOR_SET_FLAG, &args![current, 1u32]);
    let holder = render_target_holder(e);
    e.vcall(holder, SLOT_SET_CLEAR_COLOR, &args![saved_color]);
    release_held(e, accumulator);
}

// Typed from 0054ede0
/// `cdecl(texture, flag)`: the render target group of `texture` (`00b6b260`; 0 for no texture)
/// handed to `00b6b7d0` with `flag`.
pub fn render_into(e: &mut Engine, texture: u32, flag: u32) {
    let group = if texture != 0 {
        render_target_group(e, texture)
    } else {
        0
    };
    e.call(SET_RENDER_TARGET_GROUP, &args![group, flag]);
}

/// A byte of the tree manager (`00664840(1)`, made when there is none) set.
fn set_tree_manager_byte(e: &mut Engine, offset: u32, value: u8) {
    let manager = typed_call!(scene::FAMILY, 0x0066_4840, scene::trees::tree_manager(e, 1));
    e.mem.set_u8(manager.addr().wrapping_add(offset), value);
}

// Typed from 0054ee60
/// The tree manager's byte +0x18, whether the trees are on (`cdecl(byte)`), set.
pub fn set_trees_on(e: &mut Engine, flag: u8) {
    set_tree_manager_byte(e, TREES_ON, flag);
}

/// The counted pointers of a picture's camera and node made: the camera (`NiCamera`, 0x114 bytes)
/// and the node (`NiNode`, 0xac bytes, no children) each allocated and constructed when the
/// allocation succeeded.
fn camera_and_node(e: &mut Engine, camera_slot: u32, node_slot: u32) {
    let memory = e.call(ALLOCATE, &args![CAMERA_SIZE]).u32();
    let camera = if memory != 0 {
        typed_call!(
            culling::FAMILY,
            0x00a7_12f0,
            culling::camera::camera_new(e, Ptr::new(memory))
        )
        .addr()
    } else {
        0
    };
    pointer_init(e, camera_slot, camera);
    let memory = e.call(ALLOCATE, &args![NODE_SIZE]).u32();
    let node = if memory != 0 {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, Ptr::new(memory), NODE_CHILDREN)
        )
        .addr()
    } else {
        0
    };
    pointer_init(e, node_slot, node);
}

/// The frustum at `frustum`: the near plane, ortho, the four planes of the picture's width.
fn frustum_planes(e: &mut Engine, frustum: u32) {
    let left = x87_quiet_bits(e.global::<u32>(NEGATIVE_HALF_WIDTH));
    e.mem.set_u32(frustum + FRUSTUM_LEFT, left);
    let right = x87_quiet_bits(e.global::<u32>(HALF_WIDTH));
    e.mem.set_u32(frustum + FRUSTUM_RIGHT, right);
    let top = x87_quiet_bits(e.global::<u32>(HALF_WIDTH));
    e.mem.set_u32(frustum + FRUSTUM_TOP, top);
    let bottom = x87_quiet_bits(e.global::<u32>(NEGATIVE_HALF_WIDTH));
    e.mem.set_u32(frustum + FRUSTUM_BOTTOM, bottom);
}

/// The frustum's far plane: the camera's height (`FLD dword`) less the lowest point (`FSUB dword`)
/// plus the double at `depth`, at the thread's precision, stored as a float.
fn frustum_far(e: &mut Engine, frustum: u32, height: u32, lowest: u32, depth: u32) {
    let height = x87_load32(e.mem.u32(height));
    let span = x87_sub(height, x87_m32(e.mem.u32(lowest)));
    let far = x87_add(span, e.global::<f64>(depth));
    e.mem.set_u32(frustum + FRUSTUM_FAR, x87_store32(far));
}

/// The frustum constructed (`00a71b70` with 0), its near plane and its ortho byte set.
fn new_frustum(e: &mut Engine, frustum: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a7_1b70,
        culling::camera::frustum_new(e, Ptr::new(frustum), 0)
    );
    let near = x87_quiet_bits(e.global::<u32>(NEAR_PLANE));
    e.mem.set_u32(frustum + FRUSTUM_NEAR, near);
    e.mem.set_u8(frustum + FRUSTUM_ORTHO, 1);
}

/// The position at `position` starting as the default vector.
fn default_position(e: &mut Engine, position: u32) {
    for i in 0..3 {
        let word = e.global::<u32>(DEFAULT_VECTOR + 4 * i);
        e.mem.set_u32(position + 4 * i, word);
    }
}

/// The node under the picture's camera attached to the scene root at the camera's position.
fn place_node(e: &mut Engine, scene_root: u32, node_slot: u32, camera_slot: u32, position: u32) {
    let node = held(e, node_slot);
    let camera = held(e, camera_slot);
    e.vcall(node, SLOT_ATTACH_CHILD, &args![camera, 1u32]);
    let node = held(e, node_slot);
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, Ptr::new(node), Ptr::new(position))
    );
    let node = held(e, node_slot);
    e.vcall(scene_root, SLOT_ATTACH_CHILD, &args![node, 1u32]);
}

/// The camera's rotation and frustum set, then the node and the camera updated, each with fresh
/// update data (time 0).
fn aim_camera(e: &mut Engine, slots: [u32; 2], matrix: u32, frustum: u32, updates: [u32; 2]) {
    let [node_slot, camera_slot] = slots;
    let camera = held(e, camera_slot);
    e.call(NODE_SET_ROTATE, &args![camera, matrix]);
    let camera = held(e, camera_slot);
    typed_call!(
        culling::FAMILY,
        0x00a6_faf0,
        culling::camera::set_view_frustum(e, Ptr::new(camera), Ptr::new(frustum))
    );
    for (slot, update) in [node_slot, camera_slot].into_iter().zip(updates) {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, update, 0.0, 0, 0)
        );
        let object = held(e, slot);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(object), update)
        );
    }
}

/// The picture's node detached from the scene root, the node's and the camera's counted pointers
/// emptied, the picture copied to `out`, and the picture's, the node's and the camera's destroyed.
fn take_down(e: &mut Engine, scene_root: u32, slots: [u32; 3], out: u32) {
    let [node_slot, camera_slot, picture] = slots;
    let node = held(e, node_slot);
    e.vcall(scene_root, SLOT_DETACH_CHILD, &args![node]);
    pointer_assign(e, node_slot, 0);
    pointer_assign(e, camera_slot, 0);
    pointer_copy(e, out, picture);
    release_held(e, picture);
    release_held(e, node_slot);
    release_held(e, camera_slot);
}

// Typed from 0054ee80
/// `TESObjectCELL::TakeExteriorLocalMapPicture` (Xbox PDB), `thiscall(cell, out)`, `RET 4`: an
/// interior cell only empties the counted pointer `out`. For an exterior one a node under the scene
/// root holds a camera looking down (-pi/2 about x and y, pi/2 about z, an orthographic frustum
/// 4352 wide), at `grid * 4096 + 0x880` (y less 32) and 20000 above the land's highest point; the
/// trees are set for the picture (`0054f4d0`, `006652e0` and the cell's walk `005570d0`), the
/// cell's children 0 to 2, the sky's node, the precipitation's node and the grass node culled, and
/// the picture taken (`0054e830`) with fading off; all of it is put back afterwards.
///
/// The exe culls the precipitation's node when the sky's node exists, whether or not the
/// precipitation's does; kept.
pub fn take_exterior_local_map_picture(e: &mut Engine, this: u32, out: u32) {
    if is_interior(e, this) {
        pointer_assign(e, out, 0);
        return;
    }
    e.with_stack(EXTERIOR_FRAME, |e, frame| {
        let at = |ebp_offset| local(frame, EXTERIOR_FRAME, ebp_offset);
        let scene_root = shadow_scene_node(e, 0);
        let heights = at(EXTERIOR_HEIGHTS);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heights));
        let position = at(EXTERIOR_POSITION);
        default_position(e, position);
        let matrix = at(EXTERIOR_MATRIX);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let back = x87_quiet(e.global::<f32>(QUARTER_TURN_BACK));
        let turn = x87_quiet(e.global::<f32>(QUARTER_TURN));
        e.call(MATRIX_FROM_EULER, &args![matrix, back, back, turn]);
        let frustum = at(EXTERIOR_FRUSTUM);
        new_frustum(e, frustum);
        let land = e.call(CELL_LAND, &args![this]).u32();
        let answer = e
            .call(LAND_MIN_MAX_HEIGHT, &args![land, at(EXTERIOR_LAND_HEIGHTS)])
            .u32();
        let lowest = e.mem.u32(answer);
        let highest = e.mem.u32(answer + 4);
        e.mem.set_u32(heights, lowest);
        e.mem.set_u32(heights + 4, highest);
        e.mem.set_u32(at(EXTERIOR_UNREAD), UNREAD_WORD);
        let cell_x = typed_call!(
            game_update::FAMILY,
            0x0054_4c30,
            game_update::frame::cell_grid_x(e, this)
        );
        let x = cell_x
            .wrapping_shl(CELL_SHIFT)
            .wrapping_add(EXTERIOR_OFFSET);
        e.mem.set_f32(position, to_float(f64::from(x)));
        let cell_y = typed_call!(
            game_update::FAMILY,
            0x0054_4c60,
            game_update::frame::cell_grid_y(e, this)
        );
        let y = cell_y
            .wrapping_shl(CELL_SHIFT)
            .wrapping_add(EXTERIOR_OFFSET);
        let y = x87_sub(f64::from(y), e.global::<f64>(EXTERIOR_Y_OFFSET));
        e.mem.set_u32(position + 4, x87_store32(y));
        let highest = x87_load32(e.mem.u32(heights + 4));
        let z = x87_add(highest, e.global::<f64>(EXTERIOR_HEIGHT));
        e.mem.set_u32(position + 8, x87_store32(z));
        frustum_planes(e, frustum);
        frustum_far(e, frustum, position + 8, heights, EXTERIOR_DEPTH);

        let (camera_slot, node_slot) = (at(EXTERIOR_CAMERA), at(EXTERIOR_NODE));
        camera_and_node(e, camera_slot, node_slot);
        place_node(e, scene_root, node_slot, camera_slot, position);
        aim_camera(
            e,
            [node_slot, camera_slot],
            matrix,
            frustum,
            [at(EXTERIOR_NODE_UPDATE), at(EXTERIOR_CAMERA_UPDATE)],
        );

        typed_call!(FAMILY, 0x0054_f4d0, set_trees_for_picture(e, 1));
        let camera = held(e, camera_slot);
        typed_call!(
            scene::FAMILY,
            0x0066_52e0,
            scene::tree_wind::update(e, camera, 1)
        );
        e.call(CELL_TREE_WALK, &args![this]);

        let child_0 = cell_child(e, this, CHILD_0);
        let child_0_culled = hide(e, child_0);
        let child_1 = cell_child(e, this, CHILD_1);
        let child_1_culled = hide(e, child_1);
        let child_2 = cell_child(e, this, CHILD_2);
        let child_2_culled = hide(e, child_2);
        let sky = typed_call!(
            game_update::FAMILY,
            0x0046_dd00,
            game_update::cell_frame::sky_instance(e)
        );
        let sky_node = typed_call!(
            ai_queries::FAMILY,
            0x007f_a950,
            ai_queries::queries::held_package(e, sky)
        );
        let sky_culled = hide(e, sky_node);
        let precipitation = typed_call!(FAMILY, 0x0054_f4f0, precipitation_node(e));
        let mut precipitation_culled = 0;
        if sky_node != 0 {
            precipitation_culled = e.call(NODE_CULLED, &args![precipitation]).u8();
            set_app_culled(e, precipitation, 1);
        }
        let grass = typed_call!(FAMILY, 0x0054_f4c0, grass_node(e));
        let grass_culled = hide(e, grass);

        let picture = at(EXTERIOR_PICTURE);
        take_picture(e, this, camera_slot, picture);

        show(e, grass, grass_culled);
        show(e, precipitation, precipitation_culled);
        show(e, sky_node, sky_culled);
        show(e, child_0, child_0_culled);
        show(e, child_1, child_1_culled);
        show(e, child_2, child_2_culled);
        let restore = e.call(TREES_RESTORE_CAMERA, &args![]).u32();
        typed_call!(
            scene::FAMILY,
            0x0066_52e0,
            scene::tree_wind::update(e, restore, 1)
        );
        typed_call!(FAMILY, 0x0054_f4d0, set_trees_for_picture(e, 0));
        e.call(CELL_TREE_WALK, &args![this]);
        take_down(e, scene_root, [node_slot, camera_slot, picture], out);
    });
}

/// The picture taken (`0054e830`) with the camera of the counted pointer at `camera_slot` into the
/// one at `picture` (made empty first), with fading off for it.
fn take_picture(e: &mut Engine, this: u32, camera_slot: u32, picture: u32) {
    let fade = typed_call!(FAMILY, 0x0054_f4b0, fade_enabled(e));
    e.call(SET_FADE_ENABLED, &args![0u32]);
    pointer_init(e, picture, 0);
    let camera = held(e, camera_slot);
    typed_call!(
        FAMILY,
        0x0054_e830,
        take_local_map_picture(e, this, camera, picture)
    );
    e.call(SET_FADE_ENABLED, &args![u32::from(fade)]);
}

// Typed from 0054f4b0
/// `BSFadeNode::bFadeEnabled` (no words, `AL`).
pub fn fade_enabled(e: &mut Engine) -> u8 {
    e.global::<u8>(FADE_ENABLED)
}

// Typed from 0054f4c0
/// The grass node, the word at `011ca438` (no words).
pub fn grass_node(e: &mut Engine) -> u32 {
    e.global::<u32>(GRASS_NODE)
}

// Typed from 0054f4d0
/// The tree manager's byte +0x1b (`cdecl(byte)`), which the exterior picture sets for its duration,
/// set.
pub fn set_trees_for_picture(e: &mut Engine, flag: u8) {
    set_tree_manager_byte(e, TREES_FOR_PICTURE, flag);
}

// Typed from 0054f4f0
/// The precipitation's node, held by the counted pointer at `011deda4` (no words, `00559450`).
pub fn precipitation_node(e: &mut Engine) -> u32 {
    held(e, PRECIPITATION_NODE)
}

// Typed from 0054f500
/// The interior picture (`thiscall(cell, x, y, out)`, `RET 0xC`): a cell that is not an interior, or
/// has no 3D, only empties the counted pointer `out`. Otherwise a node under the scene root holds a
/// camera looking down (-pi/2 about x and y, pi/2 about z, each pi over 2.0; turned by the z angle of
/// the cell's first reference of the base form at `011ca254` when that is not 0.0), an orthographic
/// frustum 4352 wide, at `grid * 4096 + 0x1080` and 40000 above the highest point of the 3D's world
/// bound, the position through `AdjustCoordForNorthRotation`; the cell's children 0 and 1 and the
/// water's node are culled, the picture taken (`0054e830`) with fading off, and all of it put back.
pub fn take_interior_local_map_picture(
    e: &mut Engine,
    this: u32,
    cell_x: i32,
    cell_y: i32,
    out: u32,
) {
    let cell_3d = |e: &mut Engine| {
        typed_call!(
            multibound::FAMILY,
            0x0054_5cb0,
            multibound::getters::cell_3d(e, Ptr::new(this))
        )
    };
    if !is_interior(e, this) || cell_3d(e) == 0 {
        pointer_assign(e, out, 0);
        return;
    }
    e.with_stack(INTERIOR_FRAME, |e, frame| {
        let at = |ebp_offset| local(frame, INTERIOR_FRAME, ebp_offset);
        let scene_root = shadow_scene_node(e, 0);
        let heights = at(INTERIOR_HEIGHTS);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heights));
        let position = at(INTERIOR_POSITION);
        default_position(e, position);
        let matrix = at(INTERIOR_MATRIX);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let [z, y, x] = [false, true, true].map(|negative| {
            let half_turn = x87_load32(e.global::<u32>(HALF_TURN));
            let half_turn = if negative { -half_turn } else { half_turn };
            f32::from_bits(x87_store32(x87_div(half_turn, e.global::<f64>(TWO))))
        });
        e.call(MATRIX_FROM_EULER, &args![matrix, x, y, z]);
        let frustum = at(INTERIOR_FRUSTUM);
        new_frustum(e, frustum);

        let root = cell_3d(e);
        let world_bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
        let bound = at(INTERIOR_BOUND);
        for i in 0..4 {
            let word = e.mem.u32(world_bound + 4 * i);
            e.mem.set_u32(bound + 4 * i, word);
        }
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        let radius = typed_call!(
            scripts::FAMILY,
            0x0084_d030,
            scripts::run::float_at_c(e, Ptr::new(bound))
        );
        let lowest = x87_sub(x87_m32(e.mem.u32(center + 8)), radius);
        e.mem.set_u32(heights, x87_store32(lowest));
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        let radius = typed_call!(
            scripts::FAMILY,
            0x0084_d030,
            scripts::run::float_at_c(e, Ptr::new(bound))
        );
        let highest = x87_add(radius, x87_m32(e.mem.u32(center + 8)));
        e.mem.set_u32(heights + 4, x87_store32(highest));
        e.mem.set_u32(at(INTERIOR_UNREAD), UNREAD_WORD);
        let x = cell_x
            .wrapping_shl(CELL_SHIFT)
            .wrapping_add(INTERIOR_OFFSET);
        e.mem.set_f32(position, to_float(f64::from(x)));
        let y = cell_y
            .wrapping_shl(CELL_SHIFT)
            .wrapping_add(INTERIOR_OFFSET);
        e.mem.set_f32(position + 4, to_float(f64::from(y)));
        let highest = x87_load32(e.mem.u32(heights + 4));
        let z = x87_add(highest, e.global::<f64>(INTERIOR_HEIGHT));
        e.mem.set_u32(position + 8, x87_store32(z));
        e.call(ADJUST_FOR_NORTH, &args![this, position, position, 0u32]);
        frustum_planes(e, frustum);
        frustum_far(e, frustum, position + 8, heights, INTERIOR_DEPTH);

        let (camera_slot, node_slot) = (at(INTERIOR_CAMERA), at(INTERIOR_NODE));
        camera_and_node(e, camera_slot, node_slot);
        place_node(e, scene_root, node_slot, camera_slot, position);
        turn_to_north(e, this, matrix, at(INTERIOR_NORTH), at(INTERIOR_PRODUCT));
        aim_camera(
            e,
            [node_slot, camera_slot],
            matrix,
            frustum,
            [at(INTERIOR_NODE_UPDATE), at(INTERIOR_CAMERA_UPDATE)],
        );

        let child_0 = cell_child(e, this, CHILD_0);
        let child_0_culled = hide(e, child_0);
        let child_1 = cell_child(e, this, CHILD_1);
        let child_1_culled = hide(e, child_1);
        cell_child(e, this, CHILD_DRAWN);
        let water = e.call(WATER_NODE, &args![]).u32();
        let water_culled = hide(e, water);

        let picture = at(INTERIOR_PICTURE);
        take_picture(e, this, camera_slot, picture);

        show(e, water, water_culled);
        show(e, child_0, child_0_culled);
        show(e, child_1, child_1_culled);
        take_down(e, scene_root, [node_slot, camera_slot, picture], out);
    });
}

/// The camera's rotation at `matrix` turned by the z angle of the cell's first reference of the
/// north form when it is not 0.0 (`FCOMP qword` with the double at `01012060`; a NaN turns it): the
/// rotation about z (`004a0c90`) from the identity at `north`, times the matrix (`0043f8d0`) into
/// `product`, copied back.
fn turn_to_north(e: &mut Engine, this: u32, matrix: u32, north: u32, product: u32) {
    let form = e.global::<u32>(NORTH_FORM);
    let reference = e.call(FIRST_REFERENCE_OF, &args![this, form, 1u32]).u32();
    let mut angle = 0;
    if reference != 0 {
        let angles = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, reference)
        );
        angle = x87_quiet_bits(e.mem.u32(angles + ANGLE_Z));
    }
    #[allow(clippy::float_cmp)]
    let turned = x87_load32(angle) != e.global::<f64>(ZERO);
    if !turned {
        return;
    }
    for i in 0..MATRIX_WORDS {
        let word = e.global::<u32>(IDENTITY_MATRIX + 4 * i);
        e.mem.set_u32(north + 4 * i, word);
    }
    e.call(MATRIX_FROM_ANGLE, &args![north, f32::from_bits(angle)]);
    let result = typed_call!(
        dispatch::FAMILY,
        0x0043_f8d0,
        dispatch::math::multiply(e, Ptr::new(north), Ptr::new(product), Ptr::new(matrix))
    )
    .addr();
    for i in 0..MATRIX_WORDS {
        let word = e.mem.u32(result + 4 * i);
        e.mem.set_u32(matrix + 4 * i, word);
    }
}
