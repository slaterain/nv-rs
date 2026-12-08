//! The collision of a tree's leaves: the phantom `MakeHavokLeaves` makes from the collision objects of
//! the SpeedTree, and the Havok wrapper classes (`bhk*`) and construction infos only trees use.

use super::tree_model::new_object;
use super::tree_node::{BSTreeNode, SET_WORLD_OBJECT};
use super::trees::{pointer, SLOT_LEAF_NODE};
use super::{tree_manager, FAMILY};
use crate::speedtree::{self, speedtreert::CSpeedTreeRT};
use crate::{dispatch, havok};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `bhkNiCollisionObject`'s constructors, without and with the object it collides for, and its
/// destructor.
const COLLISION_OBJECT_CONSTRUCT: u32 = 0x00c6_b910;
const COLLISION_OBJECT_CONSTRUCT_FOR: u32 = 0x00c6_b950;
const COLLISION_OBJECT_DESTRUCT: u32 = 0x00c6_c290;
/// The bases' constructors of `bhkMultiSphereShape`, `bhkTransformShape` and `bhkCapsuleShape`
/// (`bhkSphereRepShape`, `bhkShape`, `bhkConvexShape`), and the classes' `Init`s and destructors.
const SPHERE_REP_SHAPE_CONSTRUCT: u32 = 0x0056_e6c0;
const SHAPE_CONSTRUCT: u32 = 0x0056_e6f0;
const CONVEX_SHAPE_CONSTRUCT: u32 = 0x0056_e690;
const MULTI_SPHERE_INIT: u32 = 0x00cb_7b80;
const TRANSFORM_INIT: u32 = 0x00c8_c5b0;
const CAPSULE_INIT: u32 = 0x00ca_b820;
const MULTI_SPHERE_DESTRUCT: u32 = 0x00cb_78b0;
const TRANSFORM_DESTRUCT: u32 = 0x00c8_bed0;
const CAPSULE_DESTRUCT: u32 = 0x00ca_acf0;
/// `bhkSphereShape`'s constructor from a radius (its second word says whether the radius is in the
/// game's units), and `bhkBoxShape`'s from the half extents.
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0056_e950;
const BOX_SHAPE_CONSTRUCT: u32 = 0x0056_e610;
/// `bhkSimpleShapePhantom`'s constructor, and its construction info's constructor and destructor.
const PHANTOM_CONSTRUCT: u32 = 0x0056_e2d0;
const PHANTOM_INFO_CONSTRUCT: u32 = 0x0056_e090;
const PHANTOM_INFO_DESTRUCT: u32 = 0x0056_ea90;
/// A collision filter word's constructor (layer, group, flags).
const FILTER_CONSTRUCT: u32 = 0x0062_2290;
/// The constructors of the shape infos' bases; the convex one sets the default convex radius.
const SHAPE_INFO_CONSTRUCT: u32 = 0x004b_5020;
const SPHERE_REP_INFO_CONSTRUCT: u32 = 0x0056_e900;
const CONVEX_INFO_CONSTRUCT: u32 = 0x0056_e8d0;
/// `hkTransform`'s constructor and identity.
const TRANSFORM_CONSTRUCT: u32 = 0x0056_e270;
const TRANSFORM_SET_IDENTITY: u32 = 0x0056_e120;
/// `hkVector4`'s constructors, its set, and a copy lane by lane.
const VECTOR_CONSTRUCT: u32 = 0x004b_4fa0;
const VECTOR_CONSTRUCT_FROM: u32 = 0x0055_32a0;
const VECTOR_SET: u32 = 0x004b_4ff0;
const VECTOR_COPY_LANES: u32 = 0x004b_4db0;
/// `hkArray`'s constructor, and its allocator (`thiscall(byte, array)`).
const ARRAY_CONSTRUCT: u32 = 0x0062_99a0;
const ARRAY_ALLOCATOR: u32 = 0x004a_4840;
/// Whether a boolean setting has a value.
const SETTING_IS: u32 = 0x0050_e620;
/// The game's warning (`cdecl(message)`).
const WARN: u32 = 0x005b_5e40;

/// `bTreeTops:HAVOK`.
const TREE_TOPS: u32 = 0x011d_5e84;
/// `"HAVOK: Multiple bounding volumes around a tree must all be spheres."`
const TEXT_NOT_SPHERES: u32 = 0x0106_6a80;

/// The vtables of `bhkCollisionObject`, `bhkPCollisionObject` and `bhkSPCollisionObject`.
const COLLISION_OBJECT_VTABLE: u32 = 0x0103_046c;
const P_COLLISION_OBJECT_VTABLE: u32 = 0x0106_6b94;
const SP_COLLISION_OBJECT_VTABLE: u32 = 0x0106_6acc;
const P_COLLISION_OBJECT_RTTI: u32 = 0x0126_8168;
const SP_COLLISION_OBJECT_RTTI: u32 = 0x0126_83d0;
/// Each shape class: its vtable, its `NiRTTI` and how many of it there are.
const MULTI_SPHERE_VTABLE: u32 = 0x0106_6c5c;
const MULTI_SPHERE_RTTI: u32 = 0x0126_83e0;
const MULTI_SPHERE_COUNT: u32 = 0x0126_83dc;
const TRANSFORM_VTABLE: u32 = 0x0106_6d44;
const TRANSFORM_RTTI: u32 = 0x0126_81b4;
const TRANSFORM_COUNT: u32 = 0x0126_81b0;
const CAPSULE_VTABLE: u32 = 0x0106_6e2c;
const CAPSULE_RTTI: u32 = 0x0126_832c;
const CAPSULE_COUNT: u32 = 0x0126_8324;

/// The bytes of the collision objects and of the shape wrappers, and of the phantom.
const WRAPPER_SIZE: u32 = 0x14;
const PHANTOM_SIZE: u32 = 0x18;

/// `bhkTransformShapeCinfo`: the child's `hkpShape` and the transform, whose last vector is the
/// translation.
const TRANSFORM_INFO_SIZE: u32 = 0x50;
const TRANSFORM_INFO_CHILD: u32 = 4;
const TRANSFORM_INFO_TRANSFORM: u32 = 0x10;
const TRANSFORM_INFO_TRANSLATION: u32 = 0x40;
/// `bhkCapsuleShapeCinfo`: the radius and the two ends.
const CAPSULE_INFO_SIZE: u32 = 0x30;
const CAPSULE_INFO_RADIUS: u32 = 4;
const CAPSULE_INFO_ENDS: [u32; 2] = [0x10, 0x20];
/// `bhkMultiSphereShapeCinfo`: an `hkArray` of spheres, each a centre with the radius in `w`.
const SPHERES_INFO_ARRAY: u32 = 4;
/// `bhkSimpleShapePhantomCinfo`: the filter word and the `hkpShape`.
const PHANTOM_INFO_SIZE: u32 = 0x60;
const PHANTOM_INFO_SHAPE: u32 = 4;

/// The collision filter word of a tree's leaves.
const LAYER_TREES: u32 = 9;
const GROUP_LEAVES: u32 = 4;

/// A collision object as `CSpeedTreeRT::GetCollisionObject` gives it: its kind, its position and its
/// size (a sphere's radius; a capsule's radius and height; a box's extents).
const OBJECT_SIZE: u32 = 0x1c;
const OBJECT_POSITION: u32 = 4;
const OBJECT_EXTENT: u32 = 0x10;
const OBJECT_FLOATS: [u32; 6] = [4, 8, 0xc, 0x10, 0x14, 0x18];
const KIND_SPHERE: u32 = 0;
const KIND_CAPSULE: u32 = 1;
const KIND_BOX: u32 = 2;

// Typed from 0066b640
/// `bhkCollisionObject::bhkCollisionObject` (`thiscall(this)`).
pub fn construct_collision_object(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(COLLISION_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), COLLISION_OBJECT_VTABLE);
    this
}

// Typed from 0066d3a0
/// `bhkSPCollisionObject::bhkSPCollisionObject` (`thiscall(this, object)`, `RET 4`).
pub fn construct_sp_collision_object(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0066_d3d0,
        construct_p_collision_object(e, this, object)
    );
    e.mem.set_u32(this.addr(), SP_COLLISION_OBJECT_VTABLE);
    this
}

// Typed from 0066d3d0
/// `bhkPCollisionObject::bhkPCollisionObject` (`thiscall(this, object)`, `RET 4`).
pub fn construct_p_collision_object(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    e.call(COLLISION_OBJECT_CONSTRUCT_FOR, &args![this, object]);
    e.mem.set_u32(this.addr(), P_COLLISION_OBJECT_VTABLE);
    this
}

// Typed from 0066d400
/// `bhkPCollisionObject::GetRTTI` (`thiscall(this)`).
pub fn p_collision_object_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    P_COLLISION_OBJECT_RTTI
}

// Typed from 0066d410
/// `bhkPCollisionObject::~bhkPCollisionObject` (`thiscall(this)`).
pub fn destruct_p_collision_object(e: &mut Engine, this: Ptr) {
    e.call(COLLISION_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 0066d430
/// `bhkSPCollisionObject::GetRTTI` (`thiscall(this)`).
pub fn sp_collision_object_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    SP_COLLISION_OBJECT_RTTI
}

/// A scalar deleting destructor's end: bit 0 of `flags` frees the wrapper.
fn free_wrapper(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), WRAPPER_SIZE)
        );
    }
    this
}

// Typed from 0066d440
/// `bhkSPCollisionObject`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_sp_collision_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_d470, destruct_sp_collision_object(e, this));
    free_wrapper(e, this, flags)
}

// Typed from 0066d470
/// `bhkSPCollisionObject::~bhkSPCollisionObject` (`thiscall(this)`).
pub fn destruct_sp_collision_object(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0066_d410, destruct_p_collision_object(e, this));
}

/// A shape wrapper's constructor: `base`, the vtable, `init` with the construction info, and one more
/// counted at `count`.
fn construct_shape(
    e: &mut Engine,
    this: Ptr,
    info: u32,
    [base, vtable, init, count]: [u32; 4],
) -> Ptr {
    e.call(base, &args![this]);
    e.mem.set_u32(this.addr(), vtable);
    e.call(init, &args![this, info]);
    let shapes = e.mem.u32(count).wrapping_add(1);
    e.mem.set_u32(count, shapes);
    this
}

// Typed from 0066d490
/// `bhkMultiSphereShape::bhkMultiSphereShape` (`thiscall(this, info)`, `RET 4`).
pub fn construct_multi_sphere(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let class = [
        SPHERE_REP_SHAPE_CONSTRUCT,
        MULTI_SPHERE_VTABLE,
        MULTI_SPHERE_INIT,
        MULTI_SPHERE_COUNT,
    ];
    construct_shape(e, this, info, class)
}

// Typed from 0066d510
/// `bhkMultiSphereShape::GetRTTI` (`thiscall(this)`).
pub fn multi_sphere_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MULTI_SPHERE_RTTI
}

// Typed from 0066d520
/// `bhkMultiSphereShape`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_multi_sphere(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(MULTI_SPHERE_DESTRUCT, &args![this]);
    free_wrapper(e, this, flags)
}

// Typed from 0066d550
/// `bhkTransformShapeCinfo`'s constructor (`thiscall(this)`).
pub fn construct_transform_info(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SHAPE_INFO_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + TRANSFORM_INFO_CHILD, 0);
    let transform = this.addr() + TRANSFORM_INFO_TRANSFORM;
    e.call(TRANSFORM_CONSTRUCT, &args![transform]);
    e.call(TRANSFORM_SET_IDENTITY, &args![transform]);
    this
}

// Typed from 0066d590
/// `bhkTransformShape::bhkTransformShape` (`thiscall(this, info)`, `RET 4`).
pub fn construct_transform_shape(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let class = [
        SHAPE_CONSTRUCT,
        TRANSFORM_VTABLE,
        TRANSFORM_INIT,
        TRANSFORM_COUNT,
    ];
    construct_shape(e, this, info, class)
}

// Typed from 0066d610
/// `bhkTransformShape::GetRTTI` (`thiscall(this)`).
pub fn transform_shape_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    TRANSFORM_RTTI
}

// Typed from 00622430
/// `bhkTransformShape::QCinfoSize` (`thiscall(this)`).
pub fn transform_info_size(_e: &mut Engine, _this: Ptr) -> u32 {
    TRANSFORM_INFO_SIZE
}

// Typed from 0066d620
/// `bhkTransformShape`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_transform_shape(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TRANSFORM_DESTRUCT, &args![this]);
    free_wrapper(e, this, flags)
}

// Typed from 0066d650
/// `bhkCapsuleShapeCinfo`'s constructor (`thiscall(this)`): the second end at `x` 1.
pub fn construct_capsule_info(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(CONVEX_INFO_CONSTRUCT, &args![this]);
    let [first, second] = CAPSULE_INFO_ENDS.map(|end| this.addr() + end);
    e.call(VECTOR_CONSTRUCT, &args![first]);
    e.call(VECTOR_CONSTRUCT, &args![second]);
    e.call(VECTOR_SET, &args![second, 1.0f32, 0.0f32, 0.0f32, 0.0f32]);
    this
}

// Typed from 0066d6a0
/// `bhkCapsuleShape::bhkCapsuleShape` (`thiscall(this, info)`, `RET 4`).
pub fn construct_capsule(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    let class = [
        CONVEX_SHAPE_CONSTRUCT,
        CAPSULE_VTABLE,
        CAPSULE_INIT,
        CAPSULE_COUNT,
    ];
    construct_shape(e, this, info, class)
}

// Typed from 0066d720
/// `bhkCapsuleShape::GetRTTI` (`thiscall(this)`).
pub fn capsule_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    CAPSULE_RTTI
}

// Typed from 0066d730
/// `bhkCapsuleShape::QCinfoSize` (`thiscall(this)`).
pub fn capsule_info_size(_e: &mut Engine, _this: Ptr) -> u32 {
    CAPSULE_INFO_SIZE
}

// Typed from 0066d740
/// `bhkCapsuleShape`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_capsule(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(CAPSULE_DESTRUCT, &args![this]);
    free_wrapper(e, this, flags)
}

// Typed from 0066d770
/// `bhkMultiSphereShapeCinfo`'s constructor (`thiscall(this)`).
pub fn construct_spheres_info(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SPHERE_REP_INFO_CONSTRUCT, &args![this]);
    e.call(ARRAY_CONSTRUCT, &args![this.addr() + SPHERES_INFO_ARRAY]);
    this
}

// Typed from 0066d7a0
/// `bhkMultiSphereShapeCinfo`'s destructor (`thiscall(this)`).
pub fn destruct_spheres_info(e: &mut Engine, this: Ptr) {
    let spheres = Ptr::new(this.addr() + SPHERES_INFO_ARRAY);
    typed_call!(FAMILY, 0x0066_da50, destruct_vectors(e, spheres));
}

// Typed from 0066d9b0
/// `hkArray<hkVector4>::pushBack` (`thiscall(this, value)`, `RET 4`; `value` is a vector's address).
pub fn push_vector(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    let allocator = e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0);
        e.call(ARRAY_ALLOCATOR, &args![byte, this]).u32()
    });
    typed_call!(
        havok::FAMILY,
        0x0066_d9e0,
        havok::arrays::append_element(e, this, allocator, value)
    )
}

// Typed from 0066da50
/// `hkArray<hkVector4>::~hkArray` (`thiscall(this)`).
pub fn destruct_vectors(e: &mut Engine, this: Ptr) {
    typed_call!(
        havok::FAMILY,
        0x0066_dab0,
        havok::arrays::release_with_allocator(e, this)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr())
    );
}

/// The Havok object of a wrapper, 0 without one.
fn wrapped(e: &mut Engine, wrapper: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, Ptr::new(wrapper))
    )
}

pub(super) fn construct_vector(e: &mut Engine, at: u32, [x, y, z, w]: [u32; 4]) {
    e.call(VECTOR_CONSTRUCT_FROM, &args![at, x, y, z, w]);
}

/// Reads collision object `index` of the tree into `object`.
fn read_object(e: &mut Engine, tree: Ptr<CSpeedTreeRT>, index: u32, object: u32) {
    typed_call!(
        speedtree::FAMILY,
        0x00b0_a2a0,
        speedtree::tree_file::get_collision_object(
            e,
            tree,
            index,
            object,
            object + OBJECT_POSITION,
            object + OBJECT_EXTENT
        )
    );
}

/// The collision object's floats at `offsets`, in Havok's units and times `factor`.
fn scaled<const N: usize>(e: &mut Engine, object: u32, offsets: [u32; N], factor: u32) -> [u32; N] {
    offsets.map(|offset| {
        let value = f32::from_bits(x87_quiet_bits(e.mem.u32(object + offset)));
        let value = typed_call!(
            dispatch::FAMILY,
            0x004a_3e90,
            dispatch::math::havok_scale(e, value)
        );
        x87_store32(x87_mul(x87_load32(value.to_bits()), x87_m32(factor)))
    })
}

/// The frame of [`make_havok_leaves`], one shape's locals in it: the phantom's info, the filter word, a
/// collision object, the shape's info and two vectors.
#[derive(Clone, Copy)]
struct Locals(u32);

impl Locals {
    const SIZE: u32 = 0xf0;

    fn phantom_info(self) -> u32 {
        self.0
    }

    fn shape_info(self) -> u32 {
        self.0 + PHANTOM_INFO_SIZE
    }

    fn vectors(self) -> [u32; 2] {
        let first = self.shape_info() + TRANSFORM_INFO_SIZE;
        [first, first + 0x10]
    }

    fn object(self) -> u32 {
        self.vectors()[1] + 0x10
    }

    fn filter(self) -> u32 {
        self.object() + OBJECT_SIZE
    }
}

// Typed from 0066cb40
/// `BSTreeNode::MakeHavokLeaves` (`thiscall(this, tree, scale)`, `RET 8`): with `bTreeTops` set, a
/// phantom on the leaf node in the shape of the tree's collision objects. One object may be a sphere,
/// a capsule or a box; several must all be spheres.
pub fn make_havok_leaves(
    e: &mut Engine,
    this: Ptr<BSTreeNode>,
    tree: Ptr<CSpeedTreeRT>,
    scale: f32,
) {
    if !e.call(SETTING_IS, &args![TREE_TOPS, 1u32]).bool() {
        return;
    }
    let count = typed_call!(
        speedtree::FAMILY,
        0x00b0_a260,
        speedtree::tree_file::collision_object_count(e, tree)
    ) as u32;
    if count == 0 {
        return;
    }
    let conversion = typed_call!(FAMILY, 0x0066_b0b0, tree_manager::tree_size_conversion(e));
    let factor = x87_store32(x87_mul(
        x87_load32(conversion.to_bits()),
        x87_m32(scale.to_bits()),
    ));
    let leaves = e.vcall(this.addr(), SLOT_LEAF_NODE, &args![]).u32();
    e.with_stack(Locals::SIZE, |e, frame| {
        let locals = Locals(frame.addr());
        let info = locals.phantom_info();
        e.call(PHANTOM_INFO_CONSTRUCT, &args![info]);
        let shape = if count == 1 {
            single_shape(e, locals, tree, factor)
        } else {
            Some(spheres_shape(e, locals, tree, count, factor))
        };
        if let Some(shape) = shape {
            e.mem.set_u32(info + PHANTOM_INFO_SHAPE, shape);
        }
        let filter = locals.filter();
        e.call(
            FILTER_CONSTRUCT,
            &args![filter, LAYER_TREES, GROUP_LEAVES, 0u32],
        );
        let filter = pointer(e, filter);
        e.mem.set_u32(info, filter);
        let phantom = new_object(e, PHANTOM_SIZE, |e, block| {
            e.call(PHANTOM_CONSTRUCT, &args![block, info]).u32()
        });
        let collision = new_object(e, WRAPPER_SIZE, |e, block| {
            typed_call!(
                FAMILY,
                0x0066_d3a0,
                construct_sp_collision_object(e, Ptr::new(block), leaves)
            )
            .addr()
        });
        e.call(SET_WORLD_OBJECT, &args![collision, phantom]);
        e.call(PHANTOM_INFO_DESTRUCT, &args![info]);
    });
}

/// The `hkpShape` of the tree's only collision object, none for an unknown kind.
fn single_shape(
    e: &mut Engine,
    locals: Locals,
    tree: Ptr<CSpeedTreeRT>,
    factor: u32,
) -> Option<u32> {
    let object = locals.object();
    read_object(e, tree, 0, object);
    let floats = scaled(e, object, OBJECT_FLOATS, factor);
    match e.mem.u32(object) {
        KIND_SPHERE => Some(sphere_shape(e, locals, floats)),
        KIND_CAPSULE => Some(capsule_shape(e, locals, floats)),
        KIND_BOX => Some(box_shape(e, locals, floats)),
        _ => None,
    }
}

fn sphere_shape(e: &mut Engine, locals: Locals, [x, y, z, radius, ..]: [u32; 6]) -> u32 {
    let info = Ptr::new(locals.shape_info());
    let [translation, _] = locals.vectors();
    typed_call!(FAMILY, 0x0066_d550, construct_transform_info(e, info));
    construct_vector(e, translation, [x, y, z, 0]);
    moved_shape(e, info.addr(), translation, |e, block| {
        e.call(SPHERE_SHAPE_CONSTRUCT, &args![block, radius, 0u32])
            .u32()
    })
}

/// The position is the middle of the box's bottom.
fn box_shape(e: &mut Engine, locals: Locals, [x, y, z, extents @ ..]: [u32; 6]) -> u32 {
    let info = Ptr::new(locals.shape_info());
    let [translation, half_extents] = locals.vectors();
    typed_call!(FAMILY, 0x0066_d550, construct_transform_info(e, info));
    let [a, b, c] = extents.map(|extent| x87_store32(x87_mul(x87_load32(extent), 0.5)));
    let centre = x87_store32(x87_add(x87_load32(z), x87_m32(c)));
    construct_vector(e, translation, [x, y, centre, 0]);
    construct_vector(e, half_extents, [a, b, c, 0]);
    moved_shape(e, info.addr(), translation, |e, block| {
        e.call(BOX_SHAPE_CONSTRUCT, &args![block, half_extents])
            .u32()
    })
}

/// The `hkpShape` of a `bhkTransformShape` around a new wrapper that `construct` makes.
fn moved_shape(
    e: &mut Engine,
    info: u32,
    translation: u32,
    construct: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    e.call(
        VECTOR_COPY_LANES,
        &args![info + TRANSFORM_INFO_TRANSLATION, translation],
    );
    let child = new_object(e, WRAPPER_SIZE, construct);
    let child = wrapped(e, child);
    e.mem.set_u32(info + TRANSFORM_INFO_CHILD, child);
    let shape = new_object(e, WRAPPER_SIZE, |e, block| {
        typed_call!(
            FAMILY,
            0x0066_d590,
            construct_transform_shape(e, Ptr::new(block), info)
        )
        .addr()
    });
    wrapped(e, shape)
}

/// The position is the capsule's lowest point.
fn capsule_shape(e: &mut Engine, locals: Locals, [x, y, z, radius, height, _]: [u32; 6]) -> u32 {
    let info = Ptr::new(locals.shape_info());
    typed_call!(FAMILY, 0x0066_d650, construct_capsule_info(e, info));
    let low = x87_add(x87_load32(z), x87_m32(radius));
    let high = x87_sub(x87_add(x87_load32(z), x87_m32(height)), x87_m32(radius));
    for (end, z) in CAPSULE_INFO_ENDS.into_iter().zip([low, high]) {
        let end = info.addr() + end;
        e.call(VECTOR_SET, &args![end, x, y, x87_store32(z), 0.0f32]);
    }
    e.mem.set_u32(info.addr() + CAPSULE_INFO_RADIUS, radius);
    let shape = new_object(e, WRAPPER_SIZE, |e, block| {
        typed_call!(
            FAMILY,
            0x0066_d6a0,
            construct_capsule(e, Ptr::new(block), info.addr())
        )
        .addr()
    });
    wrapped(e, shape)
}

/// The `hkpShape` of the spheres among the tree's collision objects; each other one is a warning.
fn spheres_shape(
    e: &mut Engine,
    locals: Locals,
    tree: Ptr<CSpeedTreeRT>,
    count: u32,
    factor: u32,
) -> u32 {
    let info = Ptr::new(locals.shape_info());
    let spheres = Ptr::new(info.addr() + SPHERES_INFO_ARRAY);
    let [sphere, _] = locals.vectors();
    let object = locals.object();
    typed_call!(FAMILY, 0x0066_d770, construct_spheres_info(e, info));
    for index in 0..count {
        read_object(e, tree, index, object);
        if e.mem.u32(object) == KIND_SPHERE {
            let [x, y, z, radius, ..] = OBJECT_FLOATS;
            let floats = scaled(e, object, [x, y, z, radius], factor);
            construct_vector(e, sphere, floats);
            typed_call!(FAMILY, 0x0066_d9b0, push_vector(e, spheres, sphere));
        } else {
            e.call(WARN, &args![TEXT_NOT_SPHERES]);
        }
    }
    let shape = new_object(e, WRAPPER_SIZE, |e, block| {
        typed_call!(
            FAMILY,
            0x0066_d490,
            construct_multi_sphere(e, Ptr::new(block), info.addr())
        )
        .addr()
    });
    let shape = wrapped(e, shape);
    typed_call!(FAMILY, 0x0066_d7a0, destruct_spheres_info(e, info));
    shape
}
