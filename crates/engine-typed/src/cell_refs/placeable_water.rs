//! `TESObjectREFR::InitHavokForPlaceableWater` (`0056c8f0`, Xbox PDB): the static Havok rigid body
//! a placeable water reference gets, so the world's collision sees the water volume, and the
//! rotation of a node's local transform as a quaternion (`0056d230`) it asks for the reference's 3D
//! root.
//!
//! **Native.** The exe's order of reads, stores and calls stays the exe's. Typed calls: the
//! reference's parent cell (`008d6f30`), the cell's Havok world (`004543c0`) and grid (`00544c30`,
//! `00544c60`), the base form (`007af430`), the point and vector constructors (`00416870`,
//! `006815c0`), the point in Havok's units (`004a3e00`), the collision object's body (`006fa820`),
//! its shape (`0043b560`, `00559450`) and the shape's word at +0xc (`0043b230`), the form id
//! (`0084e3a0`), the root's extra data by name (`00a5bdd0`), the 3D root when slot 0x1d0 holds
//! `TESObjectREFR::Get3D`, the quaternion of a rotation (`00a6df40`) and, from
//! [`super::havok_members`], Havok's allocation, the identity quaternion, the creation info's
//! setters, the body's and its collision object's constructors and the body's add to the world.
//! Called by address: the game's allocation, the other Havok constructors, the creation info's
//! destructor, the log (`005b5e40`, which a fix or built-in may replace), and every virtual call
//! but slot 0x1d0.
//!
//! The exe's stack locals the callees fill (a 0xe0-byte `bhkRigidBodyCinfo`, 12- and 16-byte
//! vectors) sit at their `ebp` offsets in one guest stack frame of the exe's size, whose `ebp` is
//! 16-byte aligned as the exe's prologue aligns it.
//!
//! **Which thread.** The cell's load: main, and the loading thread. **Floats.** The cell's centre
//! is an integer loaded with `FILD` and stored with `FSTP dword` (rounded to the nearest float on
//! either thread); the water height less 500 is one `FSUB qword` at the running thread's precision
//! (`x87_sub`, 24 bits under the main thread's word) stored with `FSTP dword`.

use super::queue::parent_cell;
use super::{base_form, havok_members, slot_3d, FAMILY};
use crate::native::to_float;
use crate::{collision, dispatch, distant_terrain, game_update, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_c8f0, init_havok_for_placeable_water(u32)),
        entry!(0x0056_d230, local_rotation_quaternion(u32, u32)),
    ]
}

/// `TESObjectREFR` vtable slots: the bounds' two corners (0x1d8, 0x1dc) and the position (0x1f4).
const SLOT_BOUNDS_MIN: u32 = 0x1d8;
const SLOT_BOUNDS_MAX: u32 = 0x1dc;
const SLOT_POSITION: u32 = 0x1f4;
/// `bhkRigidBody`'s slot the box body is flagged through, with 1.
const SLOT_BODY_FLAG: u32 = 0xe4;
const BODY_FLAG: u32 = 1;
/// Whether the base object is a water type whose body is the cell's box (`thiscall(form)`, `AL`).
const BASE_IS_CELL_WATER: u32 = 0x0045_2440;
/// `bhkBoxShape`'s constructor (`thiscall(this, half extents, radius)`) and its size.
const BOX_SHAPE_NEW: u32 = 0x00c9_ddb0;
const BOX_SHAPE_SIZE: u32 = 0x30;
/// The shape's material (`thiscall(this)`) and its size.
const MATERIAL_NEW: u32 = 0x0056_d5f0;
const MATERIAL_SIZE: u32 = 0x10;
/// The shape wrapper the body gets (`thiscall(this, shape, material)`) and its size.
const SHAPE_WRAPPER_NEW: u32 = 0x00c9_d990;
const SHAPE_WRAPPER_SIZE: u32 = 0x1c;
/// `bhkRigidBodyCinfo`: its constructor and destructor (`thiscall(this)`), its collision filter
/// info (+0) and shape (+4), and its motion type 5.
const CINFO_NEW: u32 = 0x00c8_f510;
const CINFO_DROP: u32 = 0x0056_d730;
const CINFO_FILTER_INFO: u32 = 0;
const CINFO_SHAPE: u32 = 4;
const MOTION_FIXED: u32 = 5;
/// The collision filter info every placeable-water body gets: layer 0xb in the group bits 0x50000.
const WATER_FILTER_INFO: u32 = 0x0005_0000 | 0xb;
/// A quaternion's constructor (`thiscall(this)`) and one from a node's quaternion (`cdecl(out,
/// quaternion)`).
const QUATERNION_NEW: u32 = 0x0062_40d0;
const QUATERNION_FROM_NODE: u32 = 0x0056_1500;
/// The cell's water height (`thiscall(cell)`, `ST0`).
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
/// The box's half extents: 2048 across (`01018bfc`) and 500 high (`01013d84`), both in `.rdata`,
/// so the `FLD`/`FSTP dword` that pushes each passes it unchanged; the radius (`011b153c`, in
/// `.data`, 0.05 in the exe), which the same pair quiets when it is a signalling NaN.
const HALF_WIDTH: u32 = 0x0101_8bfc;
const HALF_HEIGHT: u32 = 0x0101_3d84;
const BOX_RADIUS: u32 = 0x011b_153c;
/// The box's depth below the water height (`010301a8`, the double 500.0).
const WATER_DEPTH: u32 = 0x0103_01a8;
/// A cell's size in world units as a shift (4096), and its half.
const CELL_SHIFT: u32 = 12;
const HALF_CELL: i32 = 1 << (CELL_SHIFT - 1);
/// The sizes of the body and of its collision object.
const BODY_SIZE: u32 = 0x1c;
const COLLISION_SIZE: u32 = 0x14;
/// The name of the `BSXFlags` extra data (`cdecl()`), `BSXFlags`'s constructor (`thiscall(this)`,
/// size 0x10), the node's extra data added (`thiscall(node, extra)`) and the flags' bit set
/// (`thiscall(this, bit, on)`).
const BSX_FLAGS_NAME: u32 = 0x0044_8a80;
const BSX_FLAGS_NEW: u32 = 0x00c4_2f70;
const BSX_FLAGS_SIZE: u32 = 0x10;
const NODE_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const BSX_FLAGS_SET: u32 = 0x0051_9230;
const BSX_FLAG_HAVOK: u32 = 2;
const BSX_FLAG_ON: u32 = 1;
/// The collision object's body set (`thiscall(collision, body)`) and the body's node and its owner
/// set (`thiscall(body, node, 0)`).
const COLLISION_SET_BODY: u32 = 0x00c6_b980;
const BODY_SET_NODE: u32 = 0x00c8_5c10;
/// The 3D root's collision object (`cdecl(node)`).
const NODE_COLLISION: u32 = 0x004a_8b00;
/// The shape kind (`0043b230`'s answer) the exe makes no body for.
const SHAPE_KIND_SKIPPED: u32 = 0x1b;
/// The log (`cdecl(format, ...)`) and its two messages ("No collision object for placeable water
/// object %08X." and "No shape for placeable water object %08X's collision object.").
const LOG: u32 = 0x005b_5e40;
const NO_COLLISION: u32 = 0x0103_016c;
const NO_SHAPE: u32 = 0x0103_012c;
/// `NiAVObject::m_kLocal.m_Rotate`, the 3x3 rotation of a node's local transform.
const NODE_LOCAL_ROTATE: u32 = 0x34;
/// The exe's frame below `ebp` (`sub esp, 0x350` after four words pushed), and the alignment of
/// `ebp` (`and esp, 0xfffffff0` at `0056c8f6`): the vectors the creation info's setters copy with
/// `MOVAPS` (`004a3f29`) are 16-byte-aligned locals.
const FRAME: u32 = 0x360;
const FRAME_ALIGN: u32 = 0x10;
/// The locals the box's callees get, by their `ebp` offsets: the bounds' two corners, the half
/// extents and their vector, the creation info, the position vector, the rotation and the position.
const BOX_BOUNDS_MIN: u32 = 0x2c;
const BOX_BOUNDS_MAX: u32 = 0x38;
const BOX_EXTENTS: u32 = 0x44;
const BOX_EXTENTS_VECTOR: u32 = 0x60;
const BOX_CINFO: u32 = 0x170;
const BOX_POSITION_VECTOR: u32 = 0x180;
const BOX_ROTATION: u32 = 0x190;
const BOX_POSITION: u32 = 0x19c;
/// The own shape's locals, by their `ebp` offsets: the creation info, the position vector, the
/// node's local rotation and the rotation.
const OWN_CINFO: u32 = 0x2f0;
const OWN_POSITION_VECTOR: u32 = 0x300;
const OWN_LOCAL_ROTATION: u32 = 0x310;
const OWN_ROTATION: u32 = 0x320;

/// The vector constructor (`006815c0`, which answers `this`).
#[inline]
pub(super) fn vector_new(e: &mut Engine, vector: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
}

/// The point in Havok's units as a vector (`004a3e00`, `cdecl(vector, point)`).
#[inline]
fn havok_vector(e: &mut Engine, vector: u32, point: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, Ptr::new(vector), Ptr::new(point))
    );
}

/// The form id the log names (`0084e3a0`, the word at +0xc).
#[inline]
fn form_id(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference))
}

/// The creation info at `cinfo` made from a shape wrapper around `shape` (its material made first),
/// filled in as the body of a fixed water volume up to its position and rotation.
fn cinfo_for(e: &mut Engine, cinfo: u32, shape: u32) {
    let raw = typed_call!(
        FAMILY,
        0x0056_d280,
        havok_members::havok_allocate(e, MATERIAL_SIZE)
    );
    let material = if raw != 0 {
        e.call(MATERIAL_NEW, &args![raw]).u32()
    } else {
        0
    };
    let raw = typed_call!(
        FAMILY,
        0x0056_d280,
        havok_members::havok_allocate(e, SHAPE_WRAPPER_SIZE)
    );
    let wrapper = if raw != 0 {
        e.call(SHAPE_WRAPPER_NEW, &args![raw, shape, material])
            .u32()
    } else {
        0
    };
    e.call(CINFO_NEW, &args![cinfo]);
    e.mem.set_u32(cinfo + CINFO_SHAPE, wrapper);
    typed_call!(
        FAMILY,
        0x0056_d360,
        havok_members::cinfo_set_byte_d4(e, Ptr::new(cinfo), MOTION_FIXED)
    );
}

/// The body made from `cinfo` (its position and rotation set, then the filter info), its
/// collision object around the reference's 3D root, the root's `BSXFlags` (made and added when it
/// has none) with the Havok bit set, and the two linked. Returns the body.
fn water_body(e: &mut Engine, me: u32, cinfo: u32, position: u32, rotation: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0056_d300,
        havok_members::cinfo_set_position(e, Ptr::new(cinfo), Ptr::new(position))
    );
    typed_call!(
        FAMILY,
        0x0056_d320,
        havok_members::cinfo_set_rotation(e, Ptr::new(cinfo), Ptr::new(rotation))
    );
    e.mem.set_u32(cinfo + CINFO_FILTER_INFO, WATER_FILTER_INFO);
    let raw = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, BODY_SIZE)
    );
    let body = if raw != 0 {
        typed_call!(
            FAMILY,
            0x0056_d380,
            havok_members::rigid_body_new(e, Ptr::new(raw), Ptr::new(cinfo))
        )
        .addr()
    } else {
        0
    };
    let raw = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, COLLISION_SIZE)
    );
    let collision = if raw != 0 {
        let node = slot_3d(e, me);
        typed_call!(
            FAMILY,
            0x0056_d580,
            havok_members::collision_object_new(e, Ptr::new(raw), Ptr::new(node))
        )
        .addr()
    } else {
        0
    };
    let name = e.call(BSX_FLAGS_NAME, &args![]).u32();
    let node = slot_3d(e, me);
    let mut flags = typed_call!(
        scene::FAMILY,
        0x00a5_bdd0,
        scene::extra::get_extra_data(e, Ptr::new(node), Ptr::new(name))
    )
    .addr();
    if flags == 0 {
        let raw = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, BSX_FLAGS_SIZE)
        );
        flags = if raw != 0 {
            e.call(BSX_FLAGS_NEW, &args![raw]).u32()
        } else {
            0
        };
        let node = slot_3d(e, me);
        e.call(NODE_ADD_EXTRA_DATA, &args![node, flags]);
    }
    e.call(BSX_FLAGS_SET, &args![flags, BSX_FLAG_HAVOK, BSX_FLAG_ON]);
    e.call(COLLISION_SET_BODY, &args![collision, body]);
    let node = slot_3d(e, me);
    e.call(BODY_SET_NODE, &args![body, node, 0u32]);
    body
}

/// The box body under a water type's cell: half extents 2048 by 2048 by 500, at the cell's centre
/// and 500 below its water height, flagged through the body's slot 0xe4.
fn cell_box(e: &mut Engine, ebp: u32, me: u32, world: u32) {
    let bounds_min = ebp - BOX_BOUNDS_MIN;
    e.vcall(me, SLOT_BOUNDS_MIN, &args![bounds_min]);
    let bounds_max = ebp - BOX_BOUNDS_MAX;
    e.vcall(me, SLOT_BOUNDS_MAX, &args![bounds_max]);
    let extents = ebp - BOX_EXTENTS;
    let half_width = e.global::<f32>(HALF_WIDTH);
    let half_height = e.global::<f32>(HALF_HEIGHT);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, extents, half_width, half_width, half_height)
    );
    let extents_vector = ebp - BOX_EXTENTS_VECTOR;
    vector_new(e, extents_vector);
    havok_vector(e, extents_vector, extents);
    let raw = typed_call!(
        FAMILY,
        0x0056_d280,
        havok_members::havok_allocate(e, BOX_SHAPE_SIZE)
    );
    let box_shape = if raw != 0 {
        let radius = x87_quiet(e.global::<f32>(BOX_RADIUS));
        e.call(BOX_SHAPE_NEW, &args![raw, extents_vector, radius])
            .u32()
    } else {
        0
    };
    let cinfo = ebp - BOX_CINFO;
    cinfo_for(e, cinfo, box_shape);
    let position_vector = ebp - BOX_POSITION_VECTOR;
    vector_new(e, position_vector);
    let rotation = ebp - BOX_ROTATION;
    e.call(QUATERNION_NEW, &args![rotation]);
    typed_call!(
        FAMILY,
        0x0056_d250,
        havok_members::set_identity_quaternion(e, Ptr::new(rotation))
    );
    let position = ebp - BOX_POSITION;
    vector_new(e, position);
    let cell = parent_cell(e, me);
    let cell_x = typed_call!(
        game_update::FAMILY,
        0x0054_4c30,
        game_update::frame::cell_grid_x(e, cell)
    );
    let x = cell_x.wrapping_shl(CELL_SHIFT).wrapping_add(HALF_CELL);
    e.mem.set_f32(position, to_float(f64::from(x)));
    let cell = parent_cell(e, me);
    let cell_y = typed_call!(
        game_update::FAMILY,
        0x0054_4c60,
        game_update::frame::cell_grid_y(e, cell)
    );
    let y = cell_y.wrapping_shl(CELL_SHIFT).wrapping_add(HALF_CELL);
    e.mem.set_f32(position + 4, to_float(f64::from(y)));
    let cell = parent_cell(e, me);
    let water_height = e.call(CELL_WATER_HEIGHT, &args![cell]).f64();
    let z = x87_sub(water_height, e.global::<f64>(WATER_DEPTH));
    e.mem.set_u32(position + 8, x87_store32(z));
    havok_vector(e, position_vector, position);
    let body = water_body(e, me, cinfo, position_vector, rotation);
    e.vcall(body, SLOT_BODY_FLAG, &args![BODY_FLAG]);
    typed_call!(
        FAMILY,
        0x0056_d2c0,
        havok_members::world_add(e, Ptr::new(world), Ptr::new(body))
    );
    e.call(CINFO_DROP, &args![cinfo]);
}

/// The body around the shape of the reference's own collision object, at the 3D root's local
/// rotation and the reference's position. Nothing without a collision object or a shape (each
/// logged with the form id), nor for a shape of kind 0x1b.
fn own_shape(e: &mut Engine, ebp: u32, me: u32, world: u32) {
    let node = slot_3d(e, me);
    let collision = e.call(NODE_COLLISION, &args![node]).u32();
    if collision == 0 {
        let id = form_id(e, me);
        e.call(LOG, &args![NO_COLLISION, id]);
        return;
    }
    let rigid = typed_call!(
        distant_terrain::FAMILY,
        0x006f_a820,
        distant_terrain::runs::held_at_10(e, Ptr::new(collision))
    );
    let shape_slot = typed_call!(
        dispatch::FAMILY,
        0x0043_b560,
        dispatch::scene::loaded_handle(e, Ptr::new(rigid))
    );
    let shape = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, shape_slot));
    if shape == 0 {
        let id = form_id(e, me);
        e.call(LOG, &args![NO_SHAPE, id]);
        return;
    }
    let kind = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(shape))
    )
    .addr();
    if kind == SHAPE_KIND_SKIPPED {
        return;
    }
    let cinfo = ebp - OWN_CINFO;
    cinfo_for(e, cinfo, shape);
    let position_vector = ebp - OWN_POSITION_VECTOR;
    vector_new(e, position_vector);
    let local_rotation = ebp - OWN_LOCAL_ROTATION;
    vector_new(e, local_rotation);
    let rotation = ebp - OWN_ROTATION;
    e.call(QUATERNION_NEW, &args![rotation]);
    let node = slot_3d(e, me);
    typed_call!(
        FAMILY,
        0x0056_d230,
        local_rotation_quaternion(e, node, local_rotation)
    );
    let position = e.vcall(me, SLOT_POSITION, &args![]).u32();
    havok_vector(e, position_vector, position);
    e.call(QUATERNION_FROM_NODE, &args![rotation, local_rotation]);
    let body = water_body(e, me, cinfo, position_vector, rotation);
    typed_call!(
        FAMILY,
        0x0056_d2c0,
        havok_members::world_add(e, Ptr::new(world), Ptr::new(body))
    );
    e.call(CINFO_DROP, &args![cinfo]);
}

// Typed from 0056c8f0
/// `TESObjectREFR::InitHavokForPlaceableWater` (Xbox PDB), `thiscall(reference)`: a fixed Havok
/// body for a placeable water reference, added to its parent cell's Havok world. Nothing without a
/// parent cell, a Havok world or a base object. A base object `00452440` accepts gets the cell's
/// box; any other the shape of the 3D root's collision object.
pub fn init_havok_for_placeable_water(e: &mut Engine, this: u32) {
    let world = if parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        typed_call!(
            game_update::FAMILY,
            0x0045_43c0,
            game_update::cell_frame::cell_havok_world(e, cell)
        )
    } else {
        0
    };
    if world == 0 || base_form(e, this) == 0 {
        return;
    }
    let base = base_form(e, this);
    e.with_stack(FRAME + FRAME_ALIGN, |e, frame| {
        let ebp = (frame.addr() + FRAME + FRAME_ALIGN - 1) & !(FRAME_ALIGN - 1);
        if e.call(BASE_IS_CELL_WATER, &args![base]).bool() {
            cell_box(e, ebp, this, world);
        } else {
            own_shape(e, ebp, this, world);
        }
    });
}

// Typed from 0056d230
/// The quaternion of a node's local rotation (`thiscall(node, out)`, `RET 4`): `00a6df40` into
/// `out` from `m_kLocal.m_Rotate` (+0x34).
pub fn local_rotation_quaternion(e: &mut Engine, this: u32, out: u32) {
    typed_call!(
        collision::FAMILY,
        0x00a6_df40,
        collision::body::quaternion_from_rotation(
            e,
            Ptr::new(out),
            Ptr::new(this.wrapping_add(NODE_LOCAL_ROTATE))
        )
    );
}
