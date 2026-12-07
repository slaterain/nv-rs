//! `BSTreeModel`, the game's wrapper around a SpeedTree (`CSpeedTreeRT`): the branch and leaf geometry
//! of each level of detail, their shader properties and textures, and the tree's collision body.
//!
//! The geometry itself is built in [`super::tree_geometry`], the per-frame level of detail is in
//! [`super::trees`].

use super::tree_manager::setting;
use super::{helpers, tree_geometry, FAMILY};
use crate::speedtree::speedtreert::{self, CSpeedTreeRT};
use crate::{ai, animation, crt, dispatch, draw_f, forms, image, speedtree};
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The Ni allocator (`cdecl(size)`) and its sized free (`cdecl(block, size)`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
pub(super) const NI_FREE: u32 = 0x00aa_1460;
/// `CSpeedTreeRT::~CSpeedTreeRT`.
const SPEED_TREE_DESTRUCT: u32 = 0x00b0_3b30;
/// The vector constructor iterator with a destructor (`stdcall(array, size, count, constructor,
/// destructor)`), and `NiPointer`'s constructor and destructor as the vector iterators take them.
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `NiAlphaProperty`'s constructor and setters.
pub(super) const ALPHA_CONSTRUCT: u32 = 0x0043_91c0;
pub(super) const ALPHA_SET_BLENDING: u32 = 0x0049_ed90;
pub(super) const ALPHA_SET_TESTING: u32 = 0x0043_93c0;
pub(super) const ALPHA_SET_TEST_MODE: u32 = 0x0043_93e0;
pub(super) const ALPHA_SET_TEST_REFERENCE: u32 = 0x0094_db80;

/// `BSTreeModel`'s vtable.
pub(super) const MODEL_VTABLE: u32 = 0x0106_6768;

/// `fTreeForceCS`, `fTreeForceBranchDimming`, `fTreeForceLeafDimming`, `fTreeForceMinBudAngle` and
/// `fTreeForceMaxBudAngle` (`:SpeedTree`, each -1.0 by default, which leaves the form's value).
const FORCE_CURVE_SCALAR: u32 = 0x011d_5d14;
const FORCE_BRANCH_DIMMING: u32 = 0x011d_5db8;
const FORCE_LEAF_DIMMING: u32 = 0x011d_5d24;
const FORCE_MIN_BUD_ANGLE: u32 = 0x011d_5c9c;
const FORCE_MAX_BUD_ANGLE: u32 = 0x011d_5c80;

/// The `TESObjectTREE` slots that answer the same five values, and its leaf texture (+0x48) and
/// model (+0x30) components.
const TREE_CURVE_SCALAR: u32 = 0x194;
const TREE_MIN_BUD_ANGLE: u32 = 0x19c;
const TREE_MAX_BUD_ANGLE: u32 = 0x1a4;
const TREE_BRANCH_DIMMING: u32 = 0x1ac;
const TREE_LEAF_DIMMING: u32 = 0x1b4;
const TREE_LEAF_TEXTURE: u32 = 0x48;
pub(super) const TREE_MODEL: u32 = 0x30;

/// `strcpy_s` and `strcat_s` wrappers (`cdecl(target, size, source)`) and the size of a path.
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;
pub(super) const PATH_SIZE: u32 = 0x104;

/// The memory context of the textures' scope, its source file name and line.
const TEXTURE_CONTEXT: u32 = 0x1e;
pub(super) const SOURCE_FILE: u32 = 0x0106_67b8;
const TEXTURE_LINE: u32 = 0x91;
/// `CSpeedTreeRT::STextures`' constructor and destructor.
pub(super) const TEXTURES_CONSTRUCT: u32 = 0x00b0_2e20;
pub(super) const TEXTURES_DESTRUCT: u32 = 0x00b0_2e80;
/// The branch and leaf texture folders and `"_n"`.
const BRANCHES_FOLDER: u32 = 0x0106_679c;
const LEAVES_FOLDER: u32 = 0x0106_6784;
const NORMAL_MAP_SUFFIX: u32 = 0x0101_f6b8;
/// `BSShaderManager::GetModifiedTextureFilename` (`cdecl(out, name, suffix, flag)`).
const MODIFIED_TEXTURE_NAME: u32 = 0x00b4_f5e0;
/// `BSShaderTextureSet`'s constructor and its `SetTexture(index, name)` slot.
const TEXTURE_SET_CONSTRUCT: u32 = 0x0051_d0d0;
const SET_TEXTURE: u32 = 0x94;
/// A `TESTexture`'s length and name.
const TEXTURE_NAME_LENGTH: u32 = 0x0048_cee0;
const TEXTURE_NAME: u32 = 0x0040_8da0;
/// The `TES` object's pointer, `TES::CreateTextureImage` and
/// `TESObjectTREE::GetBillboardTextureFilename`.
pub(super) const TES: u32 = 0x011d_ea10;
pub(super) const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const BILLBOARD_TEXTURE_NAME: u32 = 0x0051_c3b0;

/// Whether the form has a billboard, and `TESModel::GetModel`'s slot.
const HAS_BILLBOARD: u32 = 0x0051_d250;
pub(super) const GET_MODEL: u32 = 0x14;
/// The folder of the collision files and `".NIF"`.
const COLLISION_FOLDER: u32 = 0x0106_6818;
const COLLISION_EXTENSION: u32 = 0x0106_6810;
/// `FileFinder::Exist(name, 0, 6, 1)`.
const FILE_EXISTS: u32 = 0x0045_6a20;
/// `BSStream`: constructor, `Load(name, 0)`, object count, object at an index, destructor.
const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;
const STREAM_LOAD: u32 = 0x00c3_a8a0;
const STREAM_OBJECT_COUNT: u32 = 0x0043_b1e0;
const STREAM_OBJECT: u32 = 0x0043_b200;
const STREAM_DESTRUCT: u32 = 0x0043_d090;
/// `NiAVObject`'s RTTI, an object's collision object and its rigid body.
const AV_OBJECT_RTTI: u32 = 0x011f_4280;
const COLLISION_OBJECT: u32 = 0x004a_8b00;
const COLLISION_BODY: u32 = 0x006f_a820;
/// `bhkUtilFunctions::CreateTree(height, radius)`.
pub(super) const CREATE_TREE_BODY: u32 = 0x00c8_1380;

/// The exe's doubles 0.0, 1.0, 90.0 (degrees), 64.0 and 2.0.
pub(super) const ZERO: u32 = 0x0101_2060;
pub(super) const ONE: u32 = 0x0101_2070;
const WIDEST_BUD_ANGLE: u32 = 0x0106_6808;
const LEAST_TRUNK_HEIGHT: u32 = 0x0102_40c0;
pub(super) const TWO: u32 = 0x0101_1590;

/// `BSTreeModel::eType` of a model made from another one.
pub(super) const TYPE_INSTANCE: u32 = 2;
/// `NiAlphaProperty::TEST_GREATER`, and the alpha a tree's texels are tested against.
pub(super) const TEST_GREATER: u32 = 4;
pub(super) const TREE_TEST_REFERENCE: u32 = 0x54;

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

/// The address of a field.
pub(super) fn at<T>(this: Ptr<BSTreeModel>, field: Field<BSTreeModel, T>) -> u32 {
    this.addr() + field.off
}

/// `NiPointer`'s constructor from an object.
pub(super) fn hold(e: &mut Engine, at: u32, object: u32) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(at), Ptr::new(object))
    );
}

/// `NiPointer`'s copy assignment.
pub(super) fn copy_pointer(e: &mut Engine, to: u32, from: u32) {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(to), Ptr::new(from))
    );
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

/// What the form's `slot` answers, stored as a float.
pub(super) fn form_value(e: &mut Engine, form: Ptr, slot: u32) -> f32 {
    f32::from_bits(x87_store32(e.vcall(form.addr(), slot, &args![]).f64()))
}

/// Whether `value` is from 0 to `most`; a NaN is not, and [`outside`] does not name it either.
fn inside(e: &Engine, value: f32, most: u32) -> bool {
    let value = f64::from(value);
    value >= e.global::<f64>(ZERO) && value <= e.global::<f64>(most)
}
fn outside(e: &Engine, value: f32, most: u32) -> bool {
    let value = f64::from(value);
    value < e.global::<f64>(ZERO) || value > e.global::<f64>(most)
}

/// A new object of `size` bytes from the Ni allocator, made by `make`; null when the
/// allocation fails.
pub(super) fn new_object(
    e: &mut Engine,
    size: u32,
    make: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![size]).u32();
    if block == 0 {
        0
    } else {
        make(e, block)
    }
}

/// A new array of null counted pointers, the count in the word before it; null when the allocation
/// fails.
pub(super) fn new_pointer_array(e: &mut Engine, count: u16) -> Ptr {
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

/// Deletes the pointer array the field holds and clears the field.
pub(super) fn drop_array(e: &mut Engine, this: Ptr<BSTreeModel>, field: Field<BSTreeModel, Ptr>) {
    let array = e.get(this, field);
    if !array.is_null() {
        typed_call!(FAMILY, 0x0066_7120, delete_pointer_array(e, array, 3));
        e.set(this, field, Ptr::NULL);
    }
}

// Typed from 006667d0
/// `BSTreeModel`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete(e: &mut Engine, this: Ptr<BSTreeModel>, flags: u32) -> Ptr<BSTreeModel> {
    typed_call!(FAMILY, 0x0066_6800, destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0x50u32]);
    }
    this
}

// Typed from 00666800
/// `BSTreeModel::~BSTreeModel` (`thiscall(this)`).
pub fn destruct(e: &mut Engine, this: Ptr<BSTreeModel>) {
    e.set(this, BSTreeModel::vtable, MODEL_VTABLE);
    typed_call!(FAMILY, 0x0066_6fc0, clear(e, this));
    let tree = e.get(this, BSTreeModel::pSpeedTree);
    if !tree.is_null() {
        typed_call!(FAMILY, 0x0066_6910, delete_speed_tree(e, tree, 1));
        e.set(this, BSTreeModel::pSpeedTree, Ptr::NULL);
    }
    for held in [
        BSTreeModel::spRigidBody,
        BSTreeModel::spBillboardTextureSet,
        BSTreeModel::spLeafFrondTexture,
        BSTreeModel::spBranchTextureSet,
        BSTreeModel::spLeafShaderData,
        BSTreeModel::spBillboard,
        BSTreeModel::spTreeParent,
    ] {
        release_pointer(e, at(this, held));
    }
    typed_call!(
        dispatch::FAMILY,
        0x0049_6910,
        dispatch::refs::ref_object_drop(e, this.cast())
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

/// A dimming value: the forced one, or the form's when that is out of range. Nothing when the value
/// taken is not in the range either.
fn dimming(e: &mut Engine, form: Ptr, forced: f32, slot: u32) -> Option<f32> {
    let value = if outside(e, forced, ONE) {
        form_value(e, form, slot)
    } else {
        forced
    };
    inside(e, value, ONE).then_some(value)
}

/// The wrappers' `strcpy_s` and `strcat_s` into a path.
pub(super) fn copy_path(e: &mut Engine, path: u32, text: u32) {
    e.call(STRING_COPY, &args![path, PATH_SIZE, text]);
}
pub(super) fn append_path(e: &mut Engine, path: u32, text: u32) {
    e.call(STRING_APPEND, &args![path, PATH_SIZE, text]);
}

fn text_length(e: &mut Engine, text: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0044_a670,
        forms::debug_string::text_length(e, text)
    )
}

/// Gives `slot` a new `BSShaderTextureSet`.
fn new_texture_set(e: &mut Engine, slot: u32) {
    let set = new_object(e, 0x38, |e, block| {
        e.call(TEXTURE_SET_CONSTRUCT, &args![block]).u32()
    });
    assign(e, slot, set);
}

fn set_texture(e: &mut Engine, slot: u32, index: u32, name: u32) {
    let set = pointer(e, slot);
    e.vcall(set, SET_TEXTURE, &args![index, name]);
}

// Typed from 00666940
/// `BSTreeModel::ApplyBaseObject` (`thiscall(this, tree form)`, `RET 4`): the form's dimming, curve
/// scalar and bud angles, each unless its setting forces another, and the textures the model does not
/// hold yet. A value outside its range is not taken at all.
pub fn apply_base_object(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    e.with_stack(4, |e, held| {
        // The exe constructs and releases this pointer without putting anything into it.
        hold(e, held.addr(), 0);
        if !form.is_null()
            && !e.get(this, BSTreeModel::pSpeedTree).is_null()
            && !typed_call!(FAMILY, 0x0066_6f00, is_instance(e, this))
        {
            apply_numbers(e, this, form);
            apply_textures(e, this, form);
        }
        release_pointer(e, held.addr());
    });
}

fn apply_numbers(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    let forced = typed_call!(FAMILY, 0x0066_6f40, forced_branch_dimming(e));
    if let Some(value) = dimming(e, form, forced, TREE_BRANCH_DIMMING) {
        let tree = speed_tree(e, this);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7390,
            speedtreert::set_leaf_info_08(e, tree, value)
        );
    }
    let forced = typed_call!(FAMILY, 0x0066_6f60, forced_leaf_dimming(e));
    if let Some(value) = dimming(e, form, forced, TREE_LEAF_DIMMING) {
        let tree = speed_tree(e, this);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_73c0,
            speedtreert::set_leaf_dimming_scalar(e, tree, value)
        );
    }

    let mut curve = typed_call!(FAMILY, 0x0066_6f20, forced_curve_scalar(e));
    if f64::from(curve) < e.global::<f64>(ZERO) {
        curve = form_value(e, form, TREE_CURVE_SCALAR);
    }
    if f64::from(curve) >= e.global::<f64>(ZERO) {
        e.set(this, BSTreeModel::fCurveScalar, curve);
    }

    let mut least = typed_call!(FAMILY, 0x0066_6f80, forced_min_bud_angle(e));
    let mut most = typed_call!(FAMILY, 0x0066_6fa0, forced_max_bud_angle(e));
    if outside(e, least, WIDEST_BUD_ANGLE) || outside(e, most, WIDEST_BUD_ANGLE) || most < least {
        least = form_value(e, form, TREE_MIN_BUD_ANGLE);
        most = form_value(e, form, TREE_MAX_BUD_ANGLE);
    }
    if inside(e, least, WIDEST_BUD_ANGLE) && inside(e, most, WIDEST_BUD_ANGLE) && most >= least {
        let tree = speed_tree(e, this);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7490,
            speedtreert::set_leaf_info_38(e, tree, least)
        );
        let tree = speed_tree(e, this);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_74c0,
            speedtreert::set_leaf_info_3c(e, tree, most)
        );
    }
}

fn apply_textures(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    e.with_stack(0x440, |e, locals| {
        let scope = locals;
        let names: Ptr<tree_geometry::Textures> = locals.byte_add(0x10).cast();
        let [branch, normal_map, leaf, billboard] =
            [0x30, 0x134, 0x238, 0x33c].map(|path| locals.addr() + path);
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            helpers::scope_enter(e, scope, TEXTURE_CONTEXT, 1, SOURCE_FILE, TEXTURE_LINE)
        );

        let branch_set = at(this, BSTreeModel::spBranchTextureSet);
        if pointer(e, branch_set) == 0 {
            e.call(TEXTURES_CONSTRUCT, &args![names]);
            let tree = speed_tree(e, this);
            tree_geometry::get_textures(e, tree, names);
            copy_path(e, branch, BRANCHES_FOLDER);
            let name = e.get(names, tree_geometry::Textures::m_pBranchTextureFilename);
            append_path(e, branch, name);
            // SpeedTree names its source image; the game ships a `.dds`.
            let end = branch.wrapping_add(text_length(e, branch));
            for (back, letter) in [(3, b'd'), (2, b'd'), (1, b's')] {
                e.mem.set_u8(end.wrapping_sub(back), letter);
            }
            e.call(
                MODIFIED_TEXTURE_NAME,
                &args![normal_map, branch, NORMAL_MAP_SUFFIX, 1u32],
            );
            new_texture_set(e, branch_set);
            set_texture(e, branch_set, 0, branch);
            set_texture(e, branch_set, 1, normal_map);
            e.call(TEXTURES_DESTRUCT, &args![names]);
        }

        let frond_texture = at(this, BSTreeModel::spLeafFrondTexture);
        let leaf_texture = form.addr() + TREE_LEAF_TEXTURE;
        if pointer(e, frond_texture) == 0
            && e.call(TEXTURE_NAME_LENGTH, &args![leaf_texture]).u32() != 0
        {
            copy_path(e, leaf, LEAVES_FOLDER);
            let name = e.call(TEXTURE_NAME, &args![leaf_texture]).u32();
            append_path(e, leaf, name);
            let tes = e.global::<u32>(TES);
            e.call(
                CREATE_TEXTURE_IMAGE,
                &args![tes, leaf, frond_texture, 1u32, 0u32],
            );
        }

        let billboard_set = at(this, BSTreeModel::spBillboardTextureSet);
        if pointer(e, billboard_set) == 0 {
            e.call(BILLBOARD_TEXTURE_NAME, &args![form, billboard]);
            new_texture_set(e, billboard_set);
            set_texture(e, billboard_set, 0, billboard);
        }
        typed_call!(FAMILY, 0x0040_4ee0, helpers::scope_leave(e, scope));
    });
}

/// The model's `CSpeedTreeRT`.
pub(super) fn speed_tree(e: &mut Engine, this: Ptr<BSTreeModel>) -> Ptr<CSpeedTreeRT> {
    e.get(this, BSTreeModel::pSpeedTree).cast()
}

// Typed from 00666f00
/// Whether the model is an instance of another one (`thiscall(this)`).
pub fn is_instance(e: &mut Engine, this: Ptr<BSTreeModel>) -> bool {
    e.get(this, BSTreeModel::eType) == TYPE_INSTANCE
}

// Typed from 00666f20
/// `fTreeForceCS` (`cdecl`, no words).
pub fn forced_curve_scalar(e: &mut Engine) -> f32 {
    setting(e, FORCE_CURVE_SCALAR)
}

// Typed from 00666f40
/// `fTreeForceBranchDimming` (`cdecl`, no words).
pub fn forced_branch_dimming(e: &mut Engine) -> f32 {
    setting(e, FORCE_BRANCH_DIMMING)
}

// Typed from 00666f60
/// `fTreeForceLeafDimming` (`cdecl`, no words).
pub fn forced_leaf_dimming(e: &mut Engine) -> f32 {
    setting(e, FORCE_LEAF_DIMMING)
}

// Typed from 00666f80
/// `fTreeForceMinBudAngle` (`cdecl`, no words).
pub fn forced_min_bud_angle(e: &mut Engine) -> f32 {
    setting(e, FORCE_MIN_BUD_ANGLE)
}

// Typed from 00666fa0
/// `fTreeForceMaxBudAngle` (`cdecl`, no words).
pub fn forced_max_bud_angle(e: &mut Engine) -> f32 {
    setting(e, FORCE_MAX_BUD_ANGLE)
}

// Typed from 00666fc0
/// `BSTreeModel::ClearModel` (`thiscall(this)`): everything made from the SpeedTree and the form,
/// not the SpeedTree itself.
pub fn clear(e: &mut Engine, this: Ptr<BSTreeModel>) {
    if !e.get(this, BSTreeModel::pspBranchData).is_null() {
        // The exe does not use the answer.
        typed_call!(FAMILY, 0x0066_6f00, is_instance(e, this));
    }
    drop_array(e, this, BSTreeModel::pspBranchData);
    drop_array(e, this, BSTreeModel::pspLeafData);
    assign(e, at(this, BSTreeModel::spBillboard), 0);
    assign(e, at(this, BSTreeModel::spLeafShaderData), 0);
    drop_array(e, this, BSTreeModel::pspBranchShaderProperties);
    drop_array(e, this, BSTreeModel::pspLeafShaderProperties);
    for held in [
        BSTreeModel::spBranchTextureSet,
        BSTreeModel::spLeafFrondTexture,
        BSTreeModel::spBillboardTextureSet,
        BSTreeModel::spRigidBody,
    ] {
        assign(e, at(this, held), 0);
    }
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

// Typed from 00667190
/// `BSTreeModel::CreateGeometry` (`thiscall(this, tree form)`, `RET 4`): the branches, the leaves, the
/// billboard and the rigid body. The body comes from a collision file beside the tree's; without one a
/// trunk that is high enough gets a body of its own measures.
pub fn create_geometry(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr) {
    if e.get(this, BSTreeModel::pSpeedTree).is_null()
        || typed_call!(FAMILY, 0x0066_6f00, is_instance(e, this))
    {
        return;
    }
    typed_call!(FAMILY, 0x0066_7470, tree_geometry::create_branches(e, this));
    typed_call!(
        FAMILY,
        0x0066_8500,
        tree_geometry::create_leaves(e, this, form)
    );
    if e.call(HAS_BILLBOARD, &args![form]).bool() {
        typed_call!(
            FAMILY,
            0x0066_9500,
            tree_geometry::create_billboard(e, this, form)
        );
    }
    let body = at(this, BSTreeModel::spRigidBody);
    assign(e, body, 0);
    e.with_stack(0x7e0, |e, locals| {
        let path = locals.addr();
        let [collision_path, stream] = [0x104, 0x208].map(|local| path + local);
        let model = form.addr() + TREE_MODEL;
        let name = e.vcall(model, GET_MODEL, &args![]).u32();
        copy_path(e, path, name);
        let length = text_length(e, path);
        if crt::signed(length) > 4 {
            e.mem.set_u8(path.wrapping_add(length).wrapping_sub(4), 0);
        }
        e.call(STREAM_CONSTRUCT, &args![stream]);
        copy_path(e, collision_path, COLLISION_FOLDER);
        append_path(e, collision_path, path);
        append_path(e, collision_path, COLLISION_EXTENSION);
        let exists = e
            .call(FILE_EXISTS, &args![collision_path, 0u32, 6u32, 1u32])
            .u32();
        if exists != 0
            && e.call(STREAM_LOAD, &args![stream, collision_path, 0u32])
                .bool()
            && e.call(STREAM_OBJECT_COUNT, &args![stream]).u32() == 1
        {
            let loaded = collision_body(e, stream);
            if loaded != 0 {
                assign(e, body, loaded);
            }
        }
        if pointer(e, body) == 0 {
            let height = e.get(this, BSTreeModel::fTrunkHeight).to_bits();
            if x87_load32(height) > e.global::<f64>(LEAST_TRUNK_HEIGHT) {
                let width = x87_load32(e.get(this, BSTreeModel::fTrunkWidth).to_bits());
                let radius = x87_store32(x87_div(width, e.global::<f64>(TWO)));
                let made = e
                    .call(CREATE_TREE_BODY, &args![x87_quiet_bits(height), radius])
                    .u32();
                assign(e, body, made);
            }
        }
        e.call(STREAM_DESTRUCT, &args![stream]);
    });
}

/// The rigid body of the collision file's one object, null without one.
fn collision_body(e: &mut Engine, stream: u32) -> u32 {
    let object = e.call(STREAM_OBJECT, &args![stream, 0u32]).u32();
    let object = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, AV_OBJECT_RTTI, object)
    );
    let collision = e.call(COLLISION_OBJECT, &args![object]).u32();
    if collision == 0 {
        0
    } else {
        e.call(COLLISION_BODY, &args![collision]).u32()
    }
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
