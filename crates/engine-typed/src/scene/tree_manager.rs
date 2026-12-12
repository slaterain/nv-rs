//! `BSTreeManager`, the singleton that keeps one model per tree form, the trees the loader threads
//! finished, the canopy shadow texture and the wind, with the settings the trees are made with.
//!
//! The switches the update and the culling read are in [`super::trees`], the per-frame update and the
//! wind in [`super::tree_wind`].

use super::tree_init::new_model;
use super::tree_model::{
    assign, copy_pointer, hold, new_object, new_pointer_array, operator_delete, release_pointer,
    BSTreeModel, ALPHA_CONSTRUCT, ALPHA_SET_BLENDING, ALPHA_SET_TESTING, ALPHA_SET_TEST_MODE,
    ALPHA_SET_TEST_REFERENCE, CREATE_TEXTURE_IMAGE, GET_MODEL, TES, TEST_GREATER, TREE_MODEL,
    TREE_TEST_REFERENCE,
};
use super::trees::pointer;
use super::{helpers, maths, tree_init, tree_model, tree_wind, trees, FAMILY};
use crate::{
    ai, ai_queries, crt, dispatch, game_update, image, lockfree, multibound, pathing, save,
    speedtree,
};
use engine_core::ptr::{Layout, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The manager's `BSTreeManager *`.
const MANAGER: u32 = 0x011d_5c48;
/// The `BSCriticalSection` around the model map, with its enter and leave.
const MODEL_LOCK: u32 = 0x011d_5cc0;
pub(super) const LOCK_ENTER: u32 = 0x0045_38a0;
pub(super) const LOCK_LEAVE: u32 = 0x0045_38c0;
/// The path of the manager's source file, for the heap context scopes.
const SOURCE_FILE: u32 = 0x0106_6398;

/// `bForceFullLOD:SpeedTree` and `iCanopyShadowScale:SpeedTree`.
const FORCE_FULL_LOD: u32 = 0x011d_5d00;
const CANOPY_SHADOW_SCALE: u32 = 0x011d_5d98;

/// The constructors of `NiMaterialProperty` and `BSXFlags`, and `NiMaterialProperty::SetEmittance`.
const MATERIAL_CONSTRUCT: u32 = 0x00a7_5650;
const FLAGS_CONSTRUCT: u32 = 0x00c4_2ff0;
pub(super) const SET_EMITTANCE: u32 = 0x004b_c450;
/// The setters of the canopy shadow mask (the `NiPointer` at `011f95e8`) and of the byte that has it
/// made again (`01189184`), and the function that empties the `NiPointer`s at `011c7f0c` and
/// `011c7ef8`.
const SET_CANOPY_SHADOW_MASK: u32 = 0x0045_1570;
const SET_RECREATE_CANOPY_SHADOW_MASK: u32 = 0x0045_1520;
const EMPTY_STATIC_POINTERS: u32 = 0x004f_3310;

/// The shader's copy of the canopy shadow texture, an `NiPointer<NiTexture>`.
const SHADER_CANOPY_SHADOW: u32 = 0x011f_95e4;
/// The path of the canopy shadow's texture, and the name of the white texture made without it.
const CANOPY_SHADOW_PATH: u32 = 0x0106_63fc;
const CANOPY_SHADOW_NAME: u32 = 0x0106_63e8;
/// `TES::RemoveTextureImage`.
const REMOVE_TEXTURE_IMAGE: u32 = 0x0045_6800;
/// `NiPixelData`'s constructor, pixels and `MarkAsChanged`, and the RGB24 `NiPixelFormat`.
const PIXEL_DATA_CONSTRUCT: u32 = 0x00a7_c190;
const PIXEL_DATA_PIXELS: u32 = 0x0064_dac0;
const PIXEL_DATA_CHANGED: u32 = 0x004f_31b0;
const PIXEL_FORMAT_RGB24: u32 = 0x011a_a2e8;
/// `NiSourceTexture::Create` from pixel data, and the default `FormatPrefs`.
const SOURCE_TEXTURE_CREATE: u32 = 0x00a5_ff10;
const FORMAT_PREFERENCES: u32 = 0x011a_9598;
/// `NiFixedString` from a C string, its C string and its destructor.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
/// `NiObjectNET::SetName`.
const SET_NAME: u32 = 0x00a5_b950;

/// The vtables of `NiTPointerMap<TESObjectTREE *, NiPointer<BSTreeModel> *>` and its `NiTMapBase`.
const MODEL_MAP_VTABLE: u32 = 0x0106_6434;
const MODEL_MAP_BASE_VTABLE: u32 = 0x0106_64c4;
/// The bucket count of the model map and of the background-loaded tree map.
const BUCKETS: u32 = 0x25;
/// `NiTMapBase::RemoveAll` and `RemoveAt`, and the Ni allocator the bucket table comes from.
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const NI_MALLOC: u32 = 0x00aa_1070;

/// A `LockFreeMap`'s slots.
const SLOT_FIND: u32 = 0x08;
const SLOT_INSERT: u32 = 0x10;
const SLOT_REMOVE: u32 = 0x14;
/// `BSTreeModel::CreateArt`'s slot.
const SLOT_CREATE_ART: u32 = 0x0c;
/// Whether a tree form's `TESModel` has a model, and a reference's tree seed and scale.
const MODEL_PRESENT: u32 = 0x0048_cee0;
const REFERENCE_TREE_SEED: u32 = 0x0056_92d0;
/// Deletes a tree node a loader thread made.
const RELEASE_TREE: u32 = 0x00c4_5830;

image! {
    /// `BSTreeManager` (Xbox PDB).
    pub struct BSTreeManager / TreeManagerImage: 0x20 {
        /// From a `TESObjectTREE *` to its array of one `NiPointer<BSTreeModel>`; null until the
        /// first tree.
        0x00 pModelMap: Ptr = u32,
        /// `NiPointer<NiTexture>`.
        0x04 spCanopyShadow: Ptr = u32,
        /// `NiPointer<NiMaterialProperty>`.
        0x08 spBillboardMatProp: Ptr = u32,
        /// `NiPointer<NiAlphaProperty>`.
        0x0C spDistantAlphaProp: Ptr = u32,
        /// `NiPointer<BSXFlags>`.
        0x10 spHavokFlags: Ptr = u32,
        0x14 fWindSpeed: f32 = f32,
        0x18 bShowTrees: u8,
        0x19 bShowLeaves: u8,
        0x1A bForceCompute: u8,
        0x1B m_bForceFullLOD: u8,
        /// `LockFreeMap<TESObjectREFR *, BSTreeNode *> *`.
        0x1C pBackgroundLoadedTreeMap: Ptr = u32,
    }
}

image! {
    /// `NiTMapBase`.
    pub struct ModelMap / ModelMapImage: 0x10 {
        0x00 vtable: u32,
        0x04 m_uiHashSize: u32,
        0x08 m_ppkHashTable: Ptr = u32,
        0x0C m_uiCount: u32,
    }
}

/// `fTreeNearDistanceBase`, `fTreeFarDistanceBase`, `fLODMultTrees:LOD` and `fTreeSizeConversion`.
const NEAR_DISTANCE_BASE: u32 = 0x011d_5d64;
const FAR_DISTANCE_BASE: u32 = 0x011d_5d74;
const LOD_MULTIPLIER: u32 = 0x011f_9158;
const TREE_SIZE_CONVERSION: u32 = 0x011d_5d30;

/// The bits of the float setting at `setting`.
pub(super) fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(value)
}

/// The float setting at `at` as `FLD` leaves it.
pub(super) fn setting(e: &mut Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(setting_bits(e, at)))
}

/// `base` times the distances' shared multiplier.
fn multiplied(e: &mut Engine, base: f32) -> f32 {
    let multiplier = x87_load32(setting_bits(e, LOD_MULTIPLIER));
    f32::from_bits(x87_store32(x87_mul(multiplier, x87_m32(base.to_bits()))))
}

// Typed from 00665570
/// The distance at which a tree's level of detail starts to fall (`cdecl`, no words; `ST0`).
pub fn near_distance(e: &mut Engine) -> f32 {
    let base = typed_call!(FAMILY, 0x0066_55a0, near_distance_base(e));
    multiplied(e, base)
}

// Typed from 006655a0
/// `fTreeNearDistanceBase` (`cdecl`, no words; `ST0`).
pub fn near_distance_base(e: &mut Engine) -> f32 {
    setting(e, NEAR_DISTANCE_BASE)
}

// Typed from 006655c0
/// The distance at which a tree's level of detail is lowest (`cdecl`, no words; `ST0`).
pub fn far_distance(e: &mut Engine) -> f32 {
    let base = typed_call!(FAMILY, 0x0066_55f0, far_distance_base(e));
    multiplied(e, base)
}

// Typed from 006655f0
/// `fTreeFarDistanceBase` (`cdecl`, no words; `ST0`).
pub fn far_distance_base(e: &mut Engine) -> f32 {
    setting(e, FAR_DISTANCE_BASE)
}

// Typed from 0066b0b0
/// `fTreeSizeConversion` (`cdecl`, no words; `ST0`): the game's units to a SpeedTree unit.
pub fn tree_size_conversion(e: &mut Engine) -> f32 {
    setting(e, TREE_SIZE_CONVERSION)
}

/// The manager, made when there is none. The exe calls for it again at every use.
pub(super) fn manager(e: &mut Engine) -> Ptr<BSTreeManager> {
    typed_call!(FAMILY, 0x0066_4840, trees::tree_manager(e, 1)).cast()
}

/// Runs `body` in a heap context scope: `(context, source file, line)`.
pub(super) fn in_heap_scope<T>(
    e: &mut Engine,
    (context, file, line): (u32, u32, u32),
    body: impl FnOnce(&mut Engine) -> T,
) -> T {
    e.with_stack(4, |e, scope| {
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            helpers::scope_enter(e, scope, context, 1, file, line)
        );
        let result = body(e);
        typed_call!(FAMILY, 0x0040_4ee0, helpers::scope_leave(e, scope));
        result
    })
}

fn operator_new(e: &mut Engine, size: u32) -> Ptr {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size))
}

/// `iCanopyShadowScale` given to the shader.
pub(super) fn apply_canopy_shadow_scale(e: &mut Engine) {
    let value = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(CANOPY_SHADOW_SCALE))
    );
    let scale = e.mem.u32(value);
    typed_call!(
        FAMILY,
        0x0066_4720,
        tree_wind::set_canopy_shadow_scale(e, scale)
    );
}

// Typed from 00664440
/// `BSTreeManager::BSTreeManager` (`thiscall(this)`): the billboards' white material, the distant
/// trees' alpha property and the collision flags, SpeedTree's wind matrix count and leaf switches,
/// and the map of background-loaded trees. The exe sets up the properties even when their
/// allocations failed.
pub fn construct(e: &mut Engine, this: Ptr<BSTreeManager>) -> Ptr<BSTreeManager> {
    let member = |offset: u32| this.addr() + offset;
    for pointer in [
        BSTreeManager::spCanopyShadow.off,
        BSTreeManager::spBillboardMatProp.off,
        BSTreeManager::spDistantAlphaProp.off,
        BSTreeManager::spHavokFlags.off,
    ] {
        hold(e, member(pointer), 0);
    }
    e.set(this, BSTreeManager::pModelMap, Ptr::NULL);
    e.set(this, BSTreeManager::fWindSpeed, 0.0);
    e.set(this, BSTreeManager::bShowLeaves, 1);
    e.set(this, BSTreeManager::bShowTrees, 1);
    e.set(this, BSTreeManager::bForceCompute, 0);
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, FORCE_FULL_LOD)
    );
    let full_lod = e.mem.u8(value);
    e.set(this, BSTreeManager::m_bForceFullLOD, full_lod);

    let material = new_object(e, 0x4c, |e, at| {
        e.call(MATERIAL_CONSTRUCT, &args![at]).u32()
    });
    let held = member(BSTreeManager::spBillboardMatProp.off);
    assign(e, held, material);
    e.with_stack(0x24, |e, colours| {
        for index in 0..3 {
            let white = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, colours.addr() + 0xc * index, 1.0, 1.0, 1.0)
            );
            let material = pointer(e, held);
            set_material_colour(e, index, material, white);
        }
    });

    let alpha = new_object(e, 0x1c, |e, at| e.call(ALPHA_CONSTRUCT, &args![at]).u32());
    let held = member(BSTreeManager::spDistantAlphaProp.off);
    assign(e, held, alpha);
    for (setter, value) in [
        (ALPHA_SET_TESTING, 1),
        (ALPHA_SET_TEST_MODE, TEST_GREATER),
        (ALPHA_SET_TEST_REFERENCE, TREE_TEST_REFERENCE),
        (ALPHA_SET_BLENDING, 0),
    ] {
        let alpha = pointer(e, held);
        e.call(setter, &args![alpha, value]);
    }

    let flags = new_object(e, 0x10, |e, at| {
        e.call(FLAGS_CONSTRUCT, &args![at, 3u32]).u32()
    });
    assign(e, member(BSTreeManager::spHavokFlags.off), flags);

    typed_call!(
        speedtree::FAMILY,
        0x00b0_7db0,
        speedtree::speedtreert::set_num_wind_matrices(e, 4)
    );
    typed_call!(
        speedtree::FAMILY,
        0x00b0_84f0,
        speedtree::speedtreert::set_discrete_leaf_lod(e, 1)
    );
    typed_call!(
        speedtree::FAMILY,
        0x00b0_d7b0,
        speedtree::geometry_access::set_texture_flip(e, 1)
    );
    apply_canopy_shadow_scale(e);

    let block = operator_new(e, 0x40);
    let map = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            lockfree::FAMILY,
            0x0066_5cb0,
            lockfree::map::construct_tree_node_map(e, block.cast(), 2, BUCKETS, 0xc)
        )
        .cast()
    };
    e.set(this, BSTreeManager::pBackgroundLoadedTreeMap, map);
    this
}

/// `NiMaterialProperty`'s ambient, diffuse and emittance setters by `index`: this build dropped the
/// first two, and both calls go to one empty function.
pub(super) fn set_material_colour(e: &mut Engine, index: u32, material: u32, colour: u32) {
    if index < 2 {
        typed_call!(
            dispatch::FAMILY,
            0x0045_34f0,
            dispatch::refs::nothing_2(e, material, colour)
        );
    } else {
        e.call(SET_EMITTANCE, &args![material, colour]);
    }
}

// Typed from 00664740
/// `BSTreeManager::~BSTreeManager` (`thiscall(this)`).
pub fn destruct(e: &mut Engine, this: Ptr<BSTreeManager>) {
    typed_call!(FAMILY, 0x0066_4cd0, clear_models(e, 0));
    typed_call!(FAMILY, 0x0066_4820, set_shader_canopy_shadow(e, 0));
    e.call(SET_CANOPY_SHADOW_MASK, &args![0u32]);
    e.call(SET_RECREATE_CANOPY_SHADOW_MASK, &args![1u32]);
    e.call(EMPTY_STATIC_POINTERS, &args![]);
    let map = e.get(this, BSTreeManager::pBackgroundLoadedTreeMap);
    if !map.is_null() {
        e.vcall(map.addr(), 0, &args![1u32]);
    }
    for pointer in [
        BSTreeManager::spHavokFlags.off,
        BSTreeManager::spDistantAlphaProp.off,
        BSTreeManager::spBillboardMatProp.off,
        BSTreeManager::spCanopyShadow.off,
    ] {
        release_pointer(e, this.addr() + pointer);
    }
}

// Typed from 00664820
/// Gives the shader its canopy shadow texture (`cdecl(texture)`).
pub fn set_shader_canopy_shadow(e: &mut Engine, texture: u32) {
    assign(e, SHADER_CANOPY_SHADOW, texture);
}

// Typed from 00664870
/// Makes the singleton (`cdecl(replace)`); one that exists stays unless `replace` is set.
pub fn create(e: &mut Engine, replace: u8) {
    in_heap_scope(e, (0x1f, SOURCE_FILE, 0xb1), |e| {
        if e.global::<u32>(MANAGER) != 0 {
            if replace == 0 {
                return;
            }
            typed_call!(FAMILY, 0x0066_4940, destroy(e));
        }
        let block = operator_new(e, 0x20);
        let manager = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x0066_4440, construct(e, block.cast()))
        };
        e.set_global(MANAGER, manager.addr());
    });
}

// Typed from 00664940
/// Deletes the singleton (`cdecl`, no words).
pub fn destroy(e: &mut Engine) {
    let manager = e.global::<u32>(MANAGER);
    if manager != 0 {
        typed_call!(FAMILY, 0x0066_4990, delete(e, Ptr::new(manager), 1));
        e.set_global(MANAGER, 0u32);
    }
}

// Typed from 00664990
/// `BSTreeManager`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete(e: &mut Engine, this: Ptr<BSTreeManager>, flags: u32) -> Ptr<BSTreeManager> {
    typed_call!(FAMILY, 0x0066_4740, destruct(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this.cast());
    }
    this
}

// Typed from 006649c0
/// `BSTreeManager::GetModelArray` (`thiscall(this, form)`, `RET 4`): the tree form's array of one
/// `NiPointer<BSTreeModel>`, made with the map when missing.
pub fn model_array(e: &mut Engine, this: Ptr<BSTreeManager>, form: u32) -> u32 {
    in_heap_scope(e, (0x1e, SOURCE_FILE, 0xd8), |e| {
        if form == 0 {
            return 0;
        }
        if e.get(this, BSTreeManager::pModelMap).is_null() {
            let block = operator_new(e, ModelMap::SIZE);
            let map = if block.is_null() {
                Ptr::NULL
            } else {
                typed_call!(
                    FAMILY,
                    0x0066_5c50,
                    construct_model_map(e, block.cast(), BUCKETS)
                )
                .cast()
            };
            e.set(this, BSTreeManager::pModelMap, map);
        }
        e.with_stack(4, |e, found| {
            let map = e.get(this, BSTreeManager::pModelMap);
            if typed_call!(
                dispatch::FAMILY,
                0x0085_3130,
                dispatch::refs::map_lookup(e, map, form, found.cast())
            ) != 0
            {
                return e.mem.u32(found.addr());
            }
            let array = new_pointer_array(e, 1).addr();
            let map = e.get(this, BSTreeManager::pModelMap);
            typed_call!(
                save::FAMILY,
                0x0084_4700,
                save::refs::set_at(e, map, form, array)
            );
            array
        })
    })
}

// Typed from 00664b50
/// `BSTreeManager::GetModel` (`thiscall(this, form, seed, out)`, `RET 0xc`): the form's model into
/// the `NiPointer` at `out`. A form keeps one model, so `seed` only matters for a missing one: a new
/// model is the caller's to initialise, and a model of another seed is given out as it is.
pub fn model(e: &mut Engine, this: Ptr<BSTreeManager>, form: u32, seed: u32, out: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0045_38a0,
        game_update::tes_helpers::enter_lock(e, Ptr::new(MODEL_LOCK), 0u32)
    );
    e.with_stack(4, |e, found| {
        let found = found.addr();
        hold(e, found, 0);
        if form != 0 {
            let slot = typed_call!(FAMILY, 0x0066_49c0, model_array(e, this, form));
            let kept = pointer(e, slot);
            if kept == 0 {
                let made = new_model(e);
                assign(e, found, made);
                copy_pointer(e, slot, found);
            } else {
                let is_asked_for = typed_call!(
                    ai_queries::FAMILY,
                    0x008d_6f30,
                    ai_queries::queries::word_at_40(e, kept)
                ) == seed;
                if is_asked_for {
                    assign(e, found, kept);
                }
                if !is_asked_for || pointer(e, found) == 0 {
                    copy_pointer(e, found, slot);
                }
            }
        }
        typed_call!(
            game_update::FAMILY,
            0x0045_38c0,
            game_update::tes_helpers::leave_lock(e, Ptr::new(MODEL_LOCK))
        );
        copy_pointer(e, out, found);
        release_pointer(e, found);
    });
}

fn model_map(e: &mut Engine) -> Ptr {
    let manager = manager(e);
    e.get(manager, BSTreeManager::pModelMap)
}

fn first_item(e: &mut Engine) -> u32 {
    let map = model_map(e);
    typed_call!(FAMILY, 0x004b_9ba0, maths::map_first(e, map))
}

fn delete_array(e: &mut Engine, array: u32) {
    typed_call!(
        FAMILY,
        0x0066_7120,
        tree_model::delete_pointer_array(e, Ptr::new(array), 3)
    );
}

/// Empties the array's slot when only the array holds the model; whether the slot is empty now.
fn empty_unreferenced(e: &mut Engine, slot: u32) -> bool {
    if pointer(e, slot) == 0 {
        return true;
    }
    let model = pointer(e, slot);
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, model)) > 1 {
        return false;
    }
    assign(e, slot, 0);
    true
}

// Typed from 00664cd0
/// Drops the models (`cdecl(only_unreferenced)`): all of them, or only those nothing else holds. The
/// map goes too when it ends up empty.
pub fn clear_models(e: &mut Engine, only_unreferenced: u8) {
    if model_map(e).is_null() {
        return;
    }
    typed_call!(
        game_update::FAMILY,
        0x0045_38a0,
        game_update::tes_helpers::enter_lock(e, Ptr::new(MODEL_LOCK), 0u32)
    );
    e.with_stack(0xc, |e, locals| {
        let (iterator, key, value) = (locals, locals.byte_add(4), locals.byte_add(8));
        let first = first_item(e);
        e.mem.set_u32(iterator.addr(), first);
        while e.mem.u32(iterator.addr()) != 0 {
            let map = model_map(e);
            typed_call!(
                pathing::FAMILY,
                0x006b_7f20,
                pathing::navmesh_info_map::map_step(e, map, iterator, key, value)
            );
            let array = e.mem.u32(value.addr());
            if array == 0 {
                continue;
            }
            if only_unreferenced == 0 {
                delete_array(e, array);
            } else if empty_unreferenced(e, array) {
                delete_array(e, array);
                e.mem.set_u32(value.addr(), 0);
                let form = e.mem.u32(key.addr());
                let map = model_map(e);
                typed_call!(
                    ai::FAMILY,
                    0x0040_5430,
                    ai::combat_threat_map::remove_at(e, map, form)
                );
                // The removal leaves the iterator's item invalid.
                let first = first_item(e);
                e.mem.set_u32(iterator.addr(), first);
            }
        }
        if only_unreferenced != 0 {
            let map = model_map(e);
            if !typed_call!(
                pathing::FAMILY,
                0x0069_b080,
                pathing::vertex_map::map_is_empty(e, map)
            ) {
                return;
            }
        }
        let map = model_map(e);
        e.call(MAP_REMOVE_ALL, &args![map]);
        let map = model_map(e);
        if !map.is_null() {
            e.vcall(map.addr(), 0, &args![1u32]);
        }
        let manager = manager(e);
        e.set(manager, BSTreeManager::pModelMap, Ptr::NULL);
    });
    typed_call!(
        game_update::FAMILY,
        0x0045_38c0,
        game_update::tes_helpers::leave_lock(e, Ptr::new(MODEL_LOCK))
    );
}

// Typed from 00664f50
/// Makes the tree node of a tree `form` (`thiscall(this, reference, form)`, `RET 8`), at the scale of
/// `reference` when there is one, or takes the one a loader thread made for it. Null with the trees
/// switched off, for a form without a model, and for a reference of another form.
pub fn create_tree(e: &mut Engine, this: Ptr<BSTreeManager>, reference: u32, form: u32) -> u32 {
    in_heap_scope(e, (0x1e, SOURCE_FILE, 0x1ce), |e| {
        e.with_stack(4, |e, held| {
            hold(e, held.addr(), 0);
            let tree = tree_for(e, this, reference, form, held.addr()).unwrap_or(0);
            release_pointer(e, held.addr());
            tree
        })
    })
}

/// [`create_tree`]'s tree; `held` is the `NiPointer` that keeps the form's model meanwhile.
fn tree_for(
    e: &mut Engine,
    this: Ptr<BSTreeManager>,
    reference: u32,
    form: u32,
    held: u32,
) -> Option<u32> {
    if typed_call!(FAMILY, 0x0051_d740, trees::trees_setting(e)) == 0 || form == 0 {
        return None;
    }
    let form_model = form + TREE_MODEL;
    if e.vcall(form_model, GET_MODEL, &args![]).u32() == 0
        || e.call(MODEL_PRESENT, &args![form_model]).u32() == 0
    {
        return None;
    }
    if reference != 0
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != form
    {
        return None;
    }
    if let Some(tree) = take_background_loaded(e, this, reference) {
        return Some(tree);
    }
    let seed = if reference == 0 {
        1
    } else {
        e.call(REFERENCE_TREE_SEED, &args![reference]).u32()
    };
    let singleton = manager(e);
    typed_call!(FAMILY, 0x0066_4b50, model(e, singleton, form, seed, held));
    if pointer(e, held) == 0 {
        return None;
    }
    let tree_model = model_to_draw(e, form, seed, held)?;
    let scale = if reference == 0 {
        1.0
    } else {
        f32::from_bits(x87_store32(f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, reference)
        ))))
    };
    let tree = e
        .vcall(tree_model.addr(), SLOT_CREATE_ART, &args![scale])
        .u32();
    if tree != 0 {
        let path = e.vcall(form_model, GET_MODEL, &args![]).u32();
        e.with_stack(4, |e, name| {
            let name_at = e.call(FIXED_STRING_CONSTRUCT, &args![name, path]).u32();
            e.call(SET_NAME, &args![tree, name_at]);
            e.call(FIXED_STRING_DESTRUCT, &args![name]);
        });
    }
    typed_call!(
        FAMILY,
        0x0066_52c0,
        tree_init::set_initialized(e, tree_model, 1)
    );
    Some(tree)
}

/// The form's model held at `held`, loaded the first time; a model that another tree uses already
/// gives a new instance of itself.
fn model_to_draw(e: &mut Engine, form: u32, seed: u32, held: u32) -> Option<Ptr<BSTreeModel>> {
    let kept = pointer(e, held);
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, kept)) > 2 {
        let instance: Ptr<BSTreeModel> = Ptr::new(new_model(e));
        let base = pointer(e, held);
        if typed_call!(
            FAMILY,
            0x0066_a650,
            tree_init::init_as_instance(e, instance, Ptr::new(base))
        ) {
            return Some(instance);
        }
        if !instance.is_null() {
            e.vcall(instance.addr(), 0, &args![1u32]);
        }
        return None;
    }
    let base = pointer(e, held);
    typed_call!(
        FAMILY,
        0x0066_ac40,
        tree_init::init_from_base(e, Ptr::new(base), Ptr::new(form), seed)
    )
    .then(|| Ptr::new(pointer(e, held)))
}

// Typed from 00665610
/// `BSTreeManager::GetCanopyShadow` (`cdecl`, no words): the texture, loaded or else made white the
/// first time, and given to the shader.
pub fn canopy_shadow(e: &mut Engine) -> u32 {
    in_heap_scope(e, (0x1e, SOURCE_FILE, 0x275), |e| {
        if kept_canopy_shadow(e) == 0 {
            if e.global::<u32>(TES) != 0 {
                let slot = canopy_shadow_slot(e);
                let tes = e.global::<u32>(TES);
                e.call(
                    CREATE_TEXTURE_IMAGE,
                    &args![tes, CANOPY_SHADOW_PATH, slot, 1u32, 0u32],
                );
            } else {
                let slot = canopy_shadow_slot(e);
                assign(e, slot, 0);
            }
            share_canopy_shadow(e);
        }
        if kept_canopy_shadow(e) == 0 {
            make_white_canopy_shadow(e);
            share_canopy_shadow(e);
        }
        kept_canopy_shadow(e)
    })
}

fn canopy_shadow_slot(e: &mut Engine) -> u32 {
    manager(e).addr() + BSTreeManager::spCanopyShadow.off
}

fn kept_canopy_shadow(e: &mut Engine) -> u32 {
    let slot = canopy_shadow_slot(e);
    pointer(e, slot)
}

fn share_canopy_shadow(e: &mut Engine) {
    let texture = kept_canopy_shadow(e);
    typed_call!(FAMILY, 0x0066_4820, set_shader_canopy_shadow(e, texture));
}

/// A 16 by 16 texture of `0xff` bytes, three to a pixel.
fn make_white_canopy_shadow(e: &mut Engine) {
    const SIDE: u32 = 0x10;
    let data = new_object(e, 0x74, |e, at| {
        e.call(
            PIXEL_DATA_CONSTRUCT,
            &args![at, SIDE, SIDE, PIXEL_FORMAT_RGB24, 1u32, 1u32],
        )
        .u32()
    });
    let pixels = e.call(PIXEL_DATA_PIXELS, &args![data, 0u32, 0u32]).u32();
    e.mem.write(pixels, &[0xff; (SIDE * SIDE * 3) as usize]);
    e.call(PIXEL_DATA_CHANGED, &args![data]);
    e.with_stack(4, |e, name| {
        let name_at = e
            .call(FIXED_STRING_CONSTRUCT, &args![name, CANOPY_SHADOW_NAME])
            .u32();
        let text = e.call(FIXED_STRING_TEXT, &args![name_at]).u32();
        let texture = e
            .call(
                SOURCE_TEXTURE_CREATE,
                &args![data, text, FORMAT_PREFERENCES],
            )
            .u32();
        let slot = canopy_shadow_slot(e);
        assign(e, slot, texture);
        e.call(FIXED_STRING_DESTRUCT, &args![name]);
    });
}

// Typed from 00665860
/// `BSTreeManager::ClearCanopyShadow` (`cdecl`, no words).
pub fn clear_canopy_shadow(e: &mut Engine) {
    if kept_canopy_shadow(e) != 0 {
        let slot = canopy_shadow_slot(e);
        assign(e, slot, 0);
        typed_call!(FAMILY, 0x0066_4820, set_shader_canopy_shadow(e, 0));
        let tes = e.global::<u32>(TES);
        e.call(REMOVE_TEXTURE_IMAGE, &args![tes, CANOPY_SHADOW_PATH, 0u32]);
    }
}

/// The tree a loader thread made for `reference`, taken out of the map.
fn take_background_loaded(e: &mut Engine, this: Ptr<BSTreeManager>, reference: u32) -> Option<u32> {
    e.with_stack(4, |e, found| {
        let map = e.get(this, BSTreeManager::pBackgroundLoadedTreeMap);
        if !e
            .vcall(map.addr(), SLOT_FIND, &args![reference, found])
            .bool()
        {
            return None;
        }
        let map = e.get(this, BSTreeManager::pBackgroundLoadedTreeMap);
        e.vcall(map.addr(), SLOT_REMOVE, &args![reference]);
        Some(e.mem.u32(found.addr()))
    })
}

// Typed from 00665b80
/// Keeps the tree a loader thread made for `reference` (`thiscall(this, reference, tree)`, `RET 8`),
/// or deletes it when the map does not take it.
pub fn add_background_loaded_tree(
    e: &mut Engine,
    this: Ptr<BSTreeManager>,
    reference: u32,
    tree: u32,
) {
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), tree);
        let map = e.get(this, BSTreeManager::pBackgroundLoadedTreeMap);
        let taken = e
            .vcall(map.addr(), SLOT_INSERT, &args![reference, held, 0u32])
            .bool();
        let tree = e.mem.u32(held.addr());
        if !taken && tree != 0 {
            e.vcall(tree, 0, &args![1u32]);
        }
    });
}

// Typed from 00665be0
/// `BSTreeManager::RemoveBackgroundLoadedTree` (`thiscall(this, reference)`, `RET 4`).
pub fn remove_background_loaded_tree(e: &mut Engine, this: Ptr<BSTreeManager>, reference: u32) {
    if let Some(tree) = take_background_loaded(e, this, reference) {
        if tree != 0 {
            e.call(RELEASE_TREE, &args![tree]);
        }
    }
}

// Typed from 00665c50
/// The model map's constructor (`thiscall(this, buckets)`, `RET 4`).
pub fn construct_model_map(e: &mut Engine, this: Ptr<ModelMap>, buckets: u32) -> Ptr<ModelMap> {
    typed_call!(
        FAMILY,
        0x0066_5f50,
        construct_model_map_base(e, this, buckets)
    );
    e.set(this, ModelMap::vtable, MODEL_MAP_VTABLE);
    this
}

// Typed from 00665c80
/// The model map's scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete_model_map(e: &mut Engine, this: Ptr<ModelMap>, flags: u32) -> Ptr<ModelMap> {
    typed_call!(FAMILY, 0x0066_5fc0, destruct_model_map(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this.cast());
    }
    this
}

// Typed from 00665f50
/// The constructor of the model map's `NiTMapBase` (`thiscall(this, buckets)`, `RET 4`).
pub fn construct_model_map_base(
    e: &mut Engine,
    this: Ptr<ModelMap>,
    buckets: u32,
) -> Ptr<ModelMap> {
    e.set(this, ModelMap::vtable, MODEL_MAP_BASE_VTABLE);
    e.set(this, ModelMap::m_uiHashSize, buckets);
    e.set(this, ModelMap::m_uiCount, 0);
    let table = e.call(NI_MALLOC, &args![buckets << 2]).ptr();
    e.set(this, ModelMap::m_ppkHashTable, table);
    let size = e.get(this, ModelMap::m_uiHashSize) << 2;
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, table, 0, size)
    );
    this
}

// Typed from 00665fc0
/// The model map's destructor (`thiscall(this)`).
pub fn destruct_model_map(e: &mut Engine, this: Ptr<ModelMap>) {
    e.set(this, ModelMap::vtable, MODEL_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(
        FAMILY,
        0x0066_6020,
        trees::model_map_base_drop(e, this.cast())
    );
}

// Typed from 00666270
/// The scalar deleting destructor of the model map's `NiTMapBase` (`thiscall(this, flags)`, `RET 4`).
pub fn delete_model_map_base(e: &mut Engine, this: Ptr<ModelMap>, flags: u32) -> Ptr<ModelMap> {
    typed_call!(
        FAMILY,
        0x0066_6020,
        trees::model_map_base_drop(e, this.cast())
    );
    if flags & 1 != 0 {
        operator_delete(e, this.cast());
    }
    this
}
