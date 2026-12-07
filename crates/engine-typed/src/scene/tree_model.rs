//! `BSTreeModel`, the game's wrapper around a SpeedTree (`CSpeedTreeRT`): the branch and leaf geometry
//! of each level of detail, their shader properties and textures, and the tree's collision body.
//!
//! The per-frame level of detail is in [`super::trees`].

use super::{helpers, FAMILY};
use crate::{animation, crt, dispatch, draw_f, image};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The Ni allocator (`cdecl(size)`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
/// `CSpeedTreeRT::~CSpeedTreeRT`.
const SPEED_TREE_DESTRUCT: u32 = 0x00b0_3b30;
/// `NiPointer::~NiPointer`, as the vector iterators take it.
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `NiAlphaProperty`'s constructor and setters.
const ALPHA_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_SET_BLENDING: u32 = 0x0049_ed90;
const ALPHA_SET_TESTING: u32 = 0x0043_93c0;
const ALPHA_SET_TEST_MODE: u32 = 0x0043_93e0;
const ALPHA_SET_TEST_REFERENCE: u32 = 0x0094_db80;

/// `BSTreeModel::eType` of a model made from another one.
const TYPE_INSTANCE: u32 = 2;
/// `NiAlphaProperty::TEST_GREATER`, and the alpha a tree's texels are tested against.
const TEST_GREATER: u32 = 4;
const TREE_TEST_REFERENCE: u32 = 0x54;

image! {
    /// `BSTreeModel` (Xbox PDB), an `NiRefObject`.
    pub struct BSTreeModel / TreeModelImage: 0x50 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// 0 empty, 1 base, [`TYPE_INSTANCE`].
        0x08 eType: u32,
        /// The `CSpeedTreeRT`.
        0x0C pSpeedTree: Ptr = u32,
        /// `NiPointer<BSTreeModel>`: the base an instance was made from.
        0x10 spTreeParent: Ptr = u32,
        /// An array of `NiPointer<NiTriStripsData>`, its count in the word before it.
        0x14 pspBranchData: Ptr = u32,
        /// An array of `NiPointer<NiTriShapeData>`, its count in the word before it.
        0x18 pspLeafData: Ptr = u32,
        /// `NiPointer<NiTriShape>`.
        0x1C spBillboard: Ptr = u32,
        /// `NiPointer<STLSPData>`.
        0x20 spLeafShaderData: Ptr = u32,
        /// Arrays of shader property pointers.
        0x24 pspBranchShaderProperties: Ptr = u32,
        0x28 pspLeafShaderProperties: Ptr = u32,
        /// `NiPointer<BSShaderTextureSet>`.
        0x2C spBranchTextureSet: Ptr = u32,
        /// `NiPointer<NiSourceTexture>`.
        0x30 spLeafFrondTexture: Ptr = u32,
        /// `NiPointer<BSShaderTextureSet>`.
        0x34 spBillboardTextureSet: Ptr = u32,
        /// `NiPointer<bhkRigidBody>`.
        0x38 spRigidBody: Ptr = u32,
        0x3C fCurveScalar: f32 = f32,
        0x40 iSeed: u32,
        0x44 bInitialized: u8,
        0x48 fTrunkHeight: f32 = f32,
        0x4C fTrunkWidth: f32 = f32,
    }
}

/// What the counted pointer at `at` holds (`NiPointer`'s getter).
pub(super) fn pointer(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

/// `NiPointer`'s assignment from an object.
pub(super) fn assign(e: &mut Engine, at: u32, object: u32) {
    typed_call!(
        FAMILY,
        0x0066_b0d0,
        helpers::pointer_assign(e, Ptr::new(at), Ptr::new(object))
    );
}

/// `NiPointer::~NiPointer`.
pub(super) fn release_pointer(e: &mut Engine, at: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(at))
    );
}

pub(super) fn operator_delete(e: &mut Engine, block: Ptr) {
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, block)
    );
}

// Typed from 00666910
/// `CSpeedTreeRT`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_speed_tree(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SPEED_TREE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

// Typed from 00666f00
/// Whether the model is an instance of another one (`thiscall(this)`).
pub fn is_instance(e: &mut Engine, this: Ptr<BSTreeModel>) -> bool {
    e.get(this, BSTreeModel::eType) == TYPE_INSTANCE
}

// Typed from 00667120
/// The vector deleting destructor of a counted pointer array (`thiscall(this, flags)`, `RET 4`):
/// `flags` bit 1 says `this` is an array with its count in the word before it, bit 0 frees the block.
/// Returns the block's start.
pub fn delete_pointer_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let block = if flags & 2 != 0 {
        let block = this.addr().wrapping_sub(4);
        let count = e.mem.u32(block);
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                this,
                4,
                crt::signed(count),
                POINTER_DESTRUCT
            )
        );
        block
    } else {
        release_pointer(e, this.addr());
        this.addr()
    };
    if flags & 1 != 0 {
        operator_delete(e, Ptr::new(block));
    }
    Ptr::new(block)
}

// Typed from 006694e0
/// `NiPointer`'s default constructor (`thiscall(this)`).
pub fn construct_pointer(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, this, Ptr::NULL)
    )
}

// Typed from 006698f0
/// `BSTreeModel::CreateAlphaProperty` (`cdecl`, no words): alpha testing without blending. The exe
/// sets up the property even when its allocation failed.
pub fn create_alpha_property(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x1cu32]).u32();
    let property = if block == 0 {
        0
    } else {
        e.call(ALPHA_CONSTRUCT, &args![block]).u32()
    };
    e.call(ALPHA_SET_BLENDING, &args![property, 0u32]);
    e.call(ALPHA_SET_TESTING, &args![property, 1u32]);
    e.call(ALPHA_SET_TEST_MODE, &args![property, TEST_GREATER]);
    e.call(
        ALPHA_SET_TEST_REFERENCE,
        &args![property, TREE_TEST_REFERENCE],
    );
    Ptr::new(property)
}

// Typed from 0066a630
/// The model's rigid body (`thiscall(this)`).
pub fn rigid_body(e: &mut Engine, this: Ptr<BSTreeModel>) -> u32 {
    pointer(e, this.addr() + BSTreeModel::spRigidBody.off)
}
