//! How a [`BSTreeModel`] is made: empty, then either from a tree form's SpeedTree file or as an instance
//! of a model that was.

use super::tree_geometry::{get_textures, Textures};
use super::tree_manager::{in_heap_scope, LOCK_ENTER, LOCK_LEAVE};
use super::tree_model::{
    append_path, assign, copy_path, copy_pointer, hold, new_object, new_pointer_array, BSTreeModel,
    GET_MODEL, MODEL_VTABLE, PATH_SIZE, SOURCE_FILE, TEXTURES_CONSTRUCT, TEXTURES_DESTRUCT,
    TREE_MODEL, TYPE_INSTANCE,
};
use super::tree_wind::MINUS_ONE;
use super::trees::pointer;
use super::{tree_manager, tree_model, trees, FAMILY};
use crate::speedtree::geometry;
use crate::speedtree::speedtreert::{self, CSpeedTreeRT};
use crate::{crt, dispatch, speedtree};
use engine_core::ptr::{Layout, Ptr};
use engine_core::x87::{x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `BSTreeModel::ApplyBaseObject`'s and `CreateGeometry`'s slots, both `(form)`.
const SLOT_APPLY_FORM: u32 = 0x10;
const SLOT_CREATE_GEOMETRY: u32 = 0x18;
/// [`BSTreeModel`]'s `eType` of a model with a SpeedTree of its own.
const TYPE_BASE: u32 = 1;

/// The `BSCriticalSection` around a model made an instance.
const INSTANCE_LOCK: u32 = 0x011d_5df8;
/// `NiCloningProcess`, its constructor (with the scale) and destructor, and `NiObject::Clone` with one
/// and without.
const CLONING_PROCESS_SIZE: u32 = 0x34;
const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTRUCT: u32 = 0x004a_d270;
const CLONE_WITH: u32 = 0x00a5_d2c0;
const CLONE: u32 = 0x00a5_d680;
/// The byte that is set while a billboard is cloned.
const CLONING_BILLBOARD: u32 = 0x011f_4404;

/// The folder of the SpeedTree files, and the warning about a tree with too many leaf maps.
const TREES_FOLDER: u32 = 0x0106_68a0;
const TOO_MANY_LEAF_MAPS: u32 = 0x0106_6840;
const WARN: u32 = 0x005b_5e40;
/// `CSpeedTreeRT`'s constructor, and the setter of its `m_eLeafLodMethod`, which shares its code with
/// the combat goals' type setter.
const SPEED_TREE_CONSTRUCT: u32 = 0x00b0_2ef0;
const SET_LEAF_LOD_METHOD: u32 = 0x0098_4f60;
/// Up to this many leaf maps the leaves rock in two groups, and more than this many bring the warning.
const TWO_GROUPS_LEAF_MAPS: u32 = 3;
const MAX_LEAF_MAPS: u32 = 6;

/// `new BSTreeModel`; null when the allocation fails.
pub(super) fn new_model(e: &mut Engine) -> u32 {
    new_object(e, BSTreeModel::SIZE, |e, block| {
        typed_call!(FAMILY, 0x0066_6650, construct(e, Ptr::new(block))).addr()
    })
}

// Typed from 00666650
/// `BSTreeModel::BSTreeModel` (`thiscall(this)`): an empty model with seed 1.
pub fn construct(e: &mut Engine, this: Ptr<BSTreeModel>) -> Ptr<BSTreeModel> {
    typed_call!(
        dispatch::FAMILY,
        0x0049_68b0,
        dispatch::refs::ref_object_new(e, this.cast())
    );
    e.set(this, BSTreeModel::vtable, MODEL_VTABLE);
    for held in [
        BSTreeModel::spTreeParent.off,
        BSTreeModel::spBillboard.off,
        BSTreeModel::spLeafShaderData.off,
        BSTreeModel::spBranchTextureSet.off,
        BSTreeModel::spLeafFrondTexture.off,
        BSTreeModel::spBillboardTextureSet.off,
        BSTreeModel::spRigidBody.off,
    ] {
        hold(e, this.addr() + held, 0);
    }
    e.set(this, BSTreeModel::pSpeedTree, Ptr::NULL);
    e.set(this, BSTreeModel::eType, 0);
    e.set(this, BSTreeModel::pspBranchData, Ptr::NULL);
    e.set(this, BSTreeModel::pspLeafData, Ptr::NULL);
    assign(e, this.addr() + BSTreeModel::spBillboard.off, 0);
    assign(e, this.addr() + BSTreeModel::spLeafShaderData.off, 0);
    e.set(this, BSTreeModel::pspBranchShaderProperties, Ptr::NULL);
    e.set(this, BSTreeModel::pspLeafShaderProperties, Ptr::NULL);
    assign(e, this.addr() + BSTreeModel::spBranchTextureSet.off, 0);
    assign(e, this.addr() + BSTreeModel::spLeafFrondTexture.off, 0);
    assign(e, this.addr() + BSTreeModel::spBillboardTextureSet.off, 0);
    e.set(this, BSTreeModel::fCurveScalar, 0.0);
    e.set(this, BSTreeModel::iSeed, 1);
    e.set(this, BSTreeModel::bInitialized, 0);
    e.set(this, BSTreeModel::fTrunkHeight, 0.0);
    e.set(this, BSTreeModel::fTrunkWidth, 0.0);
    this
}

// Typed from 006652c0
/// `bInitialized`'s setter (`thiscall(this, initialized)`, `RET 4`).
pub fn set_initialized(e: &mut Engine, this: Ptr<BSTreeModel>, initialized: u8) {
    e.set(this, BSTreeModel::bInitialized, initialized);
}

// Typed from 0066a650
/// `BSTreeModel::InitAsInstance` (`thiscall(this, base)`, `RET 4`): makes an empty model an instance of
/// `base`, sharing its geometry and textures, with clones of its shader properties, billboard and rigid
/// body. Whether it did: not for a `base` that is an instance itself or has no SpeedTree.
pub fn init_as_instance(e: &mut Engine, this: Ptr<BSTreeModel>, base: Ptr<BSTreeModel>) -> bool {
    e.call(LOCK_ENTER, &args![INSTANCE_LOCK, 0u32]);
    in_heap_scope(e, (0x1f, SOURCE_FILE, 0x411), |e| {
        let made = make_instance(e, this, base);
        e.call(LOCK_LEAVE, &args![INSTANCE_LOCK]);
        made
    })
}

fn make_instance(e: &mut Engine, this: Ptr<BSTreeModel>, base: Ptr<BSTreeModel>) -> bool {
    if base.is_null()
        || e.get(base, BSTreeModel::pSpeedTree).is_null()
        || typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, base))
        || e.get(this, BSTreeModel::eType) != 0
    {
        return false;
    }
    let base_tree = e.get(base, BSTreeModel::pSpeedTree);
    let tree = typed_call!(
        speedtree::FAMILY,
        0x00b0_5210,
        speedtreert::make_instance(e, base_tree.cast())
    );
    e.set(this, BSTreeModel::pSpeedTree, tree.cast());
    if tree.is_null() {
        return false;
    }
    let (to, from) = (this.addr(), base.addr());
    assign(e, to + BSTreeModel::spTreeParent.off, from);
    e.set(this, BSTreeModel::eType, TYPE_INSTANCE);
    for held in [
        BSTreeModel::spBranchTextureSet.off,
        BSTreeModel::spLeafFrondTexture.off,
        BSTreeModel::spBillboardTextureSet.off,
        BSTreeModel::spLeafShaderData.off,
    ] {
        copy_pointer(e, to + held, from + held);
    }
    let seed = e.get(base, BSTreeModel::iSeed);
    e.set(this, BSTreeModel::iSeed, seed);
    for field in [
        BSTreeModel::fCurveScalar,
        BSTreeModel::fTrunkHeight,
        BSTreeModel::fTrunkWidth,
    ] {
        let value = e.get(base, field);
        e.set(this, field, x87_quiet(value));
    }
    clone_rigid_body(e, to, from);

    let levels = typed_call!(
        FAMILY,
        0x0066_9990,
        trees::model_branch_levels(e, this.cast())
    );
    copy_levels(
        e,
        (to, from),
        BSTreeModel::pspBranchData.off,
        BSTreeModel::pspBranchShaderProperties.off,
        levels,
    );
    let levels = typed_call!(
        FAMILY,
        0x0066_99d0,
        trees::model_leaf_levels(e, this.cast())
    );
    copy_levels(
        e,
        (to, from),
        BSTreeModel::pspLeafData.off,
        BSTreeModel::pspLeafShaderProperties.off,
        levels,
    );

    let billboard = BSTreeModel::spBillboard.off;
    if pointer(e, from + billboard) != 0 {
        e.set_global(CLONING_BILLBOARD, 1u8);
        clone_pointer(e, to + billboard, from + billboard);
        e.set_global(CLONING_BILLBOARD, 0u8);
    }
    true
}

/// Gives the `NiPointer` at `to` a clone of what the one at `from` holds.
fn clone_pointer(e: &mut Engine, to: u32, from: u32) {
    let object = pointer(e, from);
    let clone = e.call(CLONE, &args![object]).u32();
    assign(e, to, clone);
}

/// Gives the model at `to` a clone of the rigid body of the one at `from`, if that has one.
fn clone_rigid_body(e: &mut Engine, to: u32, from: u32) {
    let [to, from] = [to, from].map(|model| model + BSTreeModel::spRigidBody.off);
    if pointer(e, from) == 0 {
        assign(e, to, 0);
        return;
    }
    e.with_stack(CLONING_PROCESS_SIZE, |e, process| {
        e.call(CLONING_PROCESS_CONSTRUCT, &args![process, 1.0f32]);
        let body = pointer(e, from);
        let clone = e.call(CLONE_WITH, &args![body, process]).u32();
        assign(e, to, clone);
        e.call(CLONING_PROCESS_DESTRUCT, &args![process]);
    });
}

/// Shares the geometry of each level of detail in the array at `data` and clones its shader property in
/// the array at `properties`, when the model at `from` has both.
fn copy_levels(e: &mut Engine, (to, from): (u32, u32), data: u32, properties: u32, levels: u16) {
    if levels == 0 || e.mem.u32(from + data) == 0 || e.mem.u32(from + properties) == 0 {
        return;
    }
    for array in [data, properties] {
        let made = new_pointer_array(e, levels);
        e.mem.set_u32(to + array, made.addr());
    }
    for level in 0..u32::from(levels) {
        let source = level_at(e, from + data, level);
        let target = level_at(e, to + data, level);
        copy_pointer(e, target, source);
        let source = level_at(e, from + properties, level);
        if pointer(e, source) == 0 {
            let target = level_at(e, to + properties, level);
            assign(e, target, 0);
        } else {
            let property = pointer(e, source);
            let clone = e.call(CLONE, &args![property]).u32();
            let target = level_at(e, to + properties, level);
            assign(e, target, clone);
        }
    }
}

/// The address of a level's pointer in the array kept at `array`.
fn level_at(e: &Engine, array: u32, level: u32) -> u32 {
    e.mem.u32(array) + 4 * level
}

// Typed from 0066ac40
/// `BSTreeModel::InitFromBase` (`thiscall(this, form, seed)`, `RET 8`): gives an empty model the
/// SpeedTree of a tree form's file, computed with `seed`, and the geometry made from it. False when the
/// file does not load or the tree does not compute; true as well when there was nothing to do.
pub fn init_from_base(e: &mut Engine, this: Ptr<BSTreeModel>, form: Ptr, seed: u32) -> bool {
    if form.is_null() || model_path(e, form) == 0 {
        return true;
    }
    let path = model_path(e, form);
    if e.mem.u8(path) == 0 || e.get(this, BSTreeModel::eType) != 0 {
        return true;
    }
    in_heap_scope(e, (0x1f, SOURCE_FILE, 0x473), |e| {
        let Some(tree) = load_speed_tree(e, form) else {
            return false;
        };
        set_up_speed_tree(e, tree, form);
        e.set(this, BSTreeModel::eType, TYPE_BASE);
        e.set(this, BSTreeModel::pSpeedTree, tree.cast());
        e.vcall(this.addr(), SLOT_APPLY_FORM, &args![form]);
        compute_speed_tree(e, this, form, tree, seed)
    })
}

fn model_path(e: &mut Engine, form: Ptr) -> u32 {
    e.vcall(form.addr() + TREE_MODEL, GET_MODEL, &args![]).u32()
}

/// A new SpeedTree from the form's file in the trees folder. The exe loads into it even when its
/// allocation failed.
fn load_speed_tree(e: &mut Engine, form: Ptr) -> Option<Ptr<CSpeedTreeRT>> {
    e.with_stack(PATH_SIZE, |e, name| {
        copy_path(e, name.addr(), TREES_FOLDER);
        let path = model_path(e, form);
        append_path(e, name.addr(), path);
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, CSpeedTreeRT::SIZE)
        );
        let tree: Ptr<CSpeedTreeRT> = if block.is_null() {
            Ptr::NULL
        } else {
            e.call(SPEED_TREE_CONSTRUCT, &args![block]).ptr()
        };
        if typed_call!(
            speedtree::FAMILY,
            0x00b0_5420,
            speedtreert::load_tree(e, tree, name.addr())
        ) != 0
        {
            return Some(tree);
        }
        if !tree.is_null() {
            typed_call!(
                FAMILY,
                0x0066_6910,
                tree_model::delete_speed_tree(e, tree.cast(), 1)
            );
        }
        None
    })
}

/// Sizes the tree in the game's units and leaves its wind and lighting to the shaders.
fn set_up_speed_tree(e: &mut Engine, tree: Ptr<CSpeedTreeRT>, form: Ptr) {
    e.with_stack(Textures::SIZE, |e, textures| {
        let textures = textures.cast();
        e.call(TEXTURES_CONSTRUCT, &args![textures]);
        get_textures(e, tree, textures);
        let leaf_maps = e.get(textures, Textures::m_uiLeafTextureCount);
        let groups = if leaf_maps <= TWO_GROUPS_LEAF_MAPS {
            2
        } else {
            1
        };
        typed_call!(
            speedtree::FAMILY,
            0x00b0_71f0,
            speedtreert::set_num_leaf_rocking_groups(e, tree, groups)
        );
        if leaf_maps > MAX_LEAF_MAPS {
            let path = model_path(e, form);
            e.call(WARN, &args![TOO_MANY_LEAF_MAPS, path]);
        }
        typed_call!(
            speedtree::FAMILY,
            0x00b0_71c0,
            speedtreert::set_leaf_rocking(e, tree, 1)
        );
        scale_speed_tree(e, tree);
        let unchanged = f32::from_bits(x87_quiet_bits(e.global(MINUS_ONE)));
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7b00,
            speedtreert::set_wind_strength(e, tree, 0.0, unchanged, unchanged)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_8050,
            speedtreert::set_local_matrices(e, tree, 0, 4)
        );
        e.call(SET_LEAF_LOD_METHOD, &args![tree, 1u32]);
        typed_call!(
            speedtree::FAMILY,
            0x00b0_76e0,
            speedtreert::set_branch_wind_method(e, tree, 0)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7900,
            speedtreert::set_frond_wind_method(e, tree, 0)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_7510,
            speedtreert::set_leaf_wind_method(e, tree, 0)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_6660,
            speedtreert::set_branch_lighting_method(e, tree, 0)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_69c0,
            speedtreert::set_frond_lighting_method(e, tree, 0)
        );
        typed_call!(
            speedtree::FAMILY,
            0x00b0_6810,
            speedtreert::set_leaf_lighting_method(e, tree, 0)
        );
        let far = typed_call!(FAMILY, 0x0066_55c0, tree_manager::far_distance(e));
        let near = typed_call!(FAMILY, 0x0066_5570, tree_manager::near_distance(e));
        typed_call!(
            speedtree::FAMILY,
            0x00b0_8500,
            speedtreert::set_lod_distances(e, tree, near, far)
        );
        e.call(TEXTURES_DESTRUCT, &args![textures]);
    });
}

/// Scales the size and size variance the file gave the tree.
fn scale_speed_tree(e: &mut Engine, tree: Ptr<CSpeedTreeRT>) {
    let [size, variance] = e.with_stack(8, |e, locals| {
        let [size, variance] = [locals.addr(), locals.addr() + 4];
        typed_call!(
            speedtree::FAMILY,
            0x00b0_6260,
            speedtreert::get_tree_size(e, tree, size, variance)
        );
        let mut scaled = |at: u32| {
            let scale = typed_call!(FAMILY, 0x0066_b0b0, tree_manager::tree_size_conversion(e));
            let product = x87_mul(f64::from(scale), x87_m32(e.mem.u32(at)));
            f32::from_bits(x87_store32(product))
        };
        let variance = scaled(variance);
        [scaled(size), variance]
    });
    typed_call!(
        speedtree::FAMILY,
        0x00b0_6280,
        speedtreert::set_tree_size(e, tree, size, variance)
    );
}

/// Computes the tree, makes the model's geometry from it and drops what only the computation needed.
fn compute_speed_tree(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    form: Ptr,
    tree: Ptr<CSpeedTreeRT>,
    seed: u32,
) -> bool {
    if typed_call!(
        speedtree::FAMILY,
        0x00b0_44a0,
        speedtreert::compute(e, tree, Ptr::NULL, seed, true)
    ) == 0
    {
        return false;
    }
    typed_call!(
        speedtree::FAMILY,
        0x00b0_87d0,
        speedtreert::delete_transient_geometry(e, tree)
    );
    let used_seed = typed_call!(
        speedtree::FAMILY,
        0x00b0_6440,
        speedtreert::branch_wind_level(e, tree)
    );
    e.set(this, BSTreeModel::iSeed, used_seed);
    let height = typed_call!(
        speedtree::FAMILY,
        0x00b0_7440,
        speedtreert::trunk_length(e, tree)
    );
    e.set(this, BSTreeModel::fTrunkHeight, height);
    let width = typed_call!(
        speedtree::FAMILY,
        0x00b0_73f0,
        speedtreert::trunk_width(e, tree)
    );
    e.set(this, BSTreeModel::fTrunkWidth, width);
    e.vcall(this.addr(), SLOT_CREATE_GEOMETRY, &args![form]);
    typed_call!(
        speedtree::FAMILY,
        0x00b0_53e0,
        speedtreert::delete_transient_data(e, tree)
    );
    typed_call!(
        speedtree::FAMILY,
        0x00b0_88d0,
        speedtreert::delete_branch_geometry(e, tree)
    );
    typed_call!(
        speedtree::FAMILY,
        0x00b0_a7a0,
        geometry::delete_frond_geometry(e, tree)
    );
    true
}
