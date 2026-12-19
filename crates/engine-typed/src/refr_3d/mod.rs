//! The `TESObjectREFR` 3D, collision, light and weapon management family
//! (`NV_TYPED=refr_3d`): the Havok collision builders of a reference from its
//! primitive extra, its `Set3D` and the detach pass that runs when a 3D is
//! dropped, orientation and bound getters, the model and biped attachers,
//! `RemoveWeapon`, and the light, distance and state queries of the unit.
//!
//! Both threads run this code (`Threads::Both`). The floating-point math is
//! plain `f32` where the original stores a float on the main thread and
//! `f64`-rounded-to-`f32` where other threads' x87 precision applies.

use engine_core::typed::{leaf, Family, FamilyId, Threads};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

pub mod collision;
pub mod detach;
pub mod equip;
pub mod queries;
pub mod set_3d;

/// This family's bit: what each `typed_call!` of it names. Id 55: the next
/// free after distant_terrain (54).
pub const FAMILY: FamilyId = FamilyId::new(55);

pub static REFR_3D: Family = Family {
    name: "refr_3d",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // collision.rs
        entry!(0x0056_ea40, collision::fn_0056ea40(Ptr) -> Ptr),
        entry!(
            0x0056_ea60,
            collision::bhk_sphere_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0056_ea90, collision::fn_0056ea90(Ptr)),
        entry!(0x0056_eab0, collision::fn_0056eab0(Ptr)),
        entry!(0x0056_f0f0, collision::fn_0056f0f0(Ptr, u32)),
        entry!(0x0056_f110, collision::fn_0056f110(Ptr, u32)),
        entry!(0x0056_f140, collision::fn_0056f140(Ptr)),
        entry!(0x0056_f690, collision::fn_0056f690(Ptr) -> Ptr),
        entry!(0x0056_f6b0, collision::fn_0056f6b0(Ptr) -> bool),
        entry!(0x0056_f700, collision::fn_0056f700(Ptr)),
        entry!(
            0x0056_fa00,
            collision::tes_object_refr_get_orientation(Ptr, Ptr) -> Ptr
        ),
        entry!(
            0x0056_fa90,
            collision::tes_object_refr_set_orientation(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x0056_fac0,
            collision::tes_object_refr_multiple_matrix_by_race(Ptr, Ptr, Ptr) -> Ptr
        ),
        entry!(0x0056_fb10, collision::fn_0056fb10(Ptr, Ptr) -> Ptr),
        entry!(0x0056_fba0, collision::fn_0056fba0(Ptr, Ptr) -> Ptr),
        entry!(0x0056_fc30, collision::tes_object_refr_get_bound_max(Ptr, u32) -> Ptr),
        // detach.rs
        entry!(0x0056_fcb0, detach::fn_0056fcb0(Ptr)),
        // set_3d.rs
        entry!(0x0057_02e0, set_3d::tes_object_refr_set_3d(Ptr, u32, bool)),
        entry!(0x0057_0ea0, set_3d::fn_00570ea0(Ptr) -> bool),
        entry!(0x0057_0ec0, set_3d::fn_00570ec0(Ptr) -> bool),
        entry!(0x0057_0ee0, set_3d::fn_00570ee0(Ptr) -> bool),
        entry!(0x0057_0f60, set_3d::fn_00570f60() -> u32),
        entry!(0x0057_0f70, set_3d::fn_00570f70(Ptr, u32)),
        entry!(
            0x0057_1080,
            set_3d::tes_object_refr_set_3d_very_simple(Ptr, u32)
        ),
        entry!(0x0057_10c0, set_3d::fn_005710c0(Ptr) -> bool),
        entry!(0x0057_1530, set_3d::fn_00571530(Ptr, u32, u32) -> u32),
        entry!(0x0057_1550, set_3d::fn_00571550() -> u32),
        entry!(
            0x0057_1560,
            set_3d::tes_object_refr_clear_interpolators(Ptr)
        ),
        entry!(0x0057_15d0, set_3d::tes_object_refr_get_model(Ptr) -> u32),
        entry!(0x0057_1600, set_3d::tes_object_refr_get_model_bound_size(Ptr) -> f32),
        entry!(0x0057_1630, set_3d::tes_object_refr_get_tes_model(Ptr) -> u32),
        // equip.rs
        entry!(0x0057_1760, equip::fn_00571760(Ptr, u32)),
        entry!(0x0057_1b50, equip::tes_object_refr_remove_weapon(Ptr)),
        // queries.rs
        entry!(0x0057_2160, queries::fn_00572160(Ptr)),
        entry!(0x0057_2220, queries::fn_00572220(u8)),
        entry!(0x0057_2230, queries::tes_object_refr_mark_as_picked_up(Ptr)),
        entry!(0x0057_2270, queries::tes_object_refr_mark_as_deleted(Ptr)),
        entry!(0x0057_22c0, queries::tes_object_refr_is_dead(Ptr, u32) -> bool),
        entry!(0x0057_2380, queries::fn_00572380(Ptr, u32) -> f32),
        entry!(
            0x0057_23b0,
            queries::tes_object_refr_get_distance_from_reference(Ptr, Ptr, u8, u8) -> f32
        ),
        entry!(
            0x0057_2500,
            queries::tes_object_refr_get_delta_for_angle(Ptr, Ptr, f32) -> Ptr
        ),
        entry!(0x0057_26c0, queries::fn_005726c0(Ptr) -> Ptr),
        entry!(0x0057_2610, queries::fn_00572610(Ptr, u32)),
        entry!(
            0x0057_26e0,
            queries::tes_object_refr_set_light(Ptr, u32, u8)
        ),
        entry!(0x0057_2750, queries::tes_object_refr_get_spell_effect_light(Ptr) -> u32),
        entry!(0x0057_2770, queries::fn_00572770(Ptr, u32)),
        entry!(0x0057_2820, queries::fn_00572820(Ptr)),
        entry!(0x0057_28c0, queries::fn_005728c0(Ptr, u8)),
        entry!(0x0057_29e0, queries::tes_object_refr_remove_light(Ptr, u8)),
        entry!(0x0057_2a50, queries::tes_object_refr_kill_light(Ptr, u8)),
        entry!(0x0057_2b00, queries::fn_00572b00(Ptr, Ptr) -> Ptr),
        entry!(0x0057_2b30, queries::fn_00572b30(Ptr, Ptr) -> Ptr),
        entry!(0x0057_2b60, queries::fn_00572b60(Ptr, u32, u32, u32)),
        entry!(0x0057_2c80, queries::fn_00572c80(Ptr) -> bool),
    ]
}

// ── Shared constants ────────────────────────────────────────────────────────

/// `ExtraDataList` of a reference: `this + 0x44` (`005d43c0`).
const GET_EXTRA_LIST: u32 = 0x005d_43c0;
/// `cFormType`, the byte at `+4` of a form (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;
/// Parent cell of a reference, the word at `+0x40` (`008d6f30`).
const GET_PARENT_CELL: u32 = 0x008d_6f30;
/// The reference's 3D (`0043fcd0`).
const GET_3D: u32 = 0x0043_fcd0;
/// The word at `+0x18` of a node, its parent (`009611e0`).
const NODE_PARENT: u32 = 0x0096_11e0;
/// `operator new` of the `Ni` allocator (`00aa13e0`).
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `operator delete` of the `Ni` allocator (`00aa1460`, pointer and size).
const NI_OPERATOR_DELETE: u32 = 0x00aa_1460;
/// Aligned allocation of the Havok objects (`0056d280`, cdecl).
const HAVOK_ALLOCATE: u32 = 0x0056_d280;
/// `ExtraDataList::GetPrimitive` (`0041fbe0`).
const GET_PRIMITIVE: u32 = 0x0041_fbe0;
/// `TESObjectREFR::GetScale` (`00567400`), the scale in `ST0`.
const GET_SCALE: u32 = 0x0056_7400;
/// `ModelLoader::CancelReference` (`00445570`), on the model loader.
const CANCEL_REFERENCE: u32 = 0x0044_5570;
/// `NiObjectNET::GetExtraData` (`00a5bdd0`).
const NODE_GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// `NiObjectNET::AddExtraData_ov2` (`00a5bca0`).
const NODE_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
/// Update of a node with an `NiUpdateData` (`00a59c60`).
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `NiMatrix3::FromEulerAnglesXYZ` (`00a59540`).
const MATRIX_FROM_EULER: u32 = 0x00a5_9540;
/// `NiMatrix3::ToEulerAnglesXYZ` (`00a592c0`).
const MATRIX_TO_EULER: u32 = 0x00a5_92c0;
/// `NiUpdateData` constructor (`0043d410`).
const UPDATE_DATA_CONSTRUCTOR: u32 = 0x0043_d410;
/// Constructor of the local pair (matrix + vector) at `ebp-0xc0` (`00476a80`).
const MATRIX_CONSTRUCTOR: u32 = 0x0047_6a80;
/// Constructor of the 16-byte local (`006240d0`).
const QUATERNION_CONSTRUCTOR: u32 = 0x0062_40d0;
/// Converts the `NiPoint3` at the source into Havok units (`004a3e00`).
const CONVERT_VECTOR: u32 = 0x004a_3e00;
/// Copies the four components of the source into the destination (`00561500`).
const CONVERT_ROTATION: u32 = 0x0056_1500;
/// The model loader pointer.
const GLOBAL_MODEL_LOADER: u32 = 0x011c_3b3c;
/// `PlayerCharacter *`.
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
/// The object `TES::GetCellPriority` uses as `this`.
const GLOBAL_TES: u32 = 0x011d_ea10;
/// The object whose `0042ce10` flag says "loading".
const GLOBAL_LOADING_OBJECT: u32 = 0x011d_df38;
/// `ProcessLists`.
const OBJECT_PROCESS_LISTS: u32 = 0x011e_0e80;
/// `TESDataHandler *`.
const GLOBAL_DATA_HANDLER: u32 = 0x011c_3f2c;
/// `TESSaveLoadGame *`.
const GLOBAL_SAVE_LOAD: u32 = 0x011d_e45c;
/// The zero `NiPoint3` the game keeps for "no bound".
const ZERO_VECTOR: u32 = 0x011f_426c;
/// Scratch `NiPoint3` the min-corner getter fills.
const SCRATCH_BOUND_MIN: u32 = 0x011c_a3b8;
/// Scratch `NiPoint3` the max-corner getters fill.
const SCRATCH_BOUND_MAX: u32 = 0x011c_a3d4;
/// Base object forms that mark rooms and portals.
pub(crate) const GLOBAL_ROOM_MARKER_BASE: u32 = 0x011c_a238;
/// Base object forms that mark portals.
pub(crate) const GLOBAL_PORTAL_MARKER_BASE: u32 = 0x011c_a23c;
/// Base object forms that mark multibounds.
pub(crate) const GLOBAL_MULTIBOUND_BASE: u32 = 0x011c_a234;

// ── Shared helpers ──────────────────────────────────────────────────────────

/// `ExtraDataList` of a reference: `this + 0x44`.
pub(crate) fn extra_list(e: &mut Engine, refr: u32) -> u32 {
    e.call(GET_EXTRA_LIST, &args![refr]).u32()
}

/// Base object of a reference, the word at `+0x20`.
pub(crate) fn base_form(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr))
}

/// `cFormType`, the byte at `+4` of a form.
pub(crate) fn form_type(e: &mut Engine, form: u32) -> u32 {
    e.call(FORM_TYPE, &args![form]).u32()
}

/// Parent cell of a reference, the word at `+0x40`.
pub(crate) fn parent_cell(e: &mut Engine, refr: u32) -> u32 {
    e.call(GET_PARENT_CELL, &args![refr]).u32()
}

/// The reference's 3D node.
pub(crate) fn get_3d(e: &mut Engine, refr: u32) -> u32 {
    e.call(GET_3D, &args![refr]).u32()
}

/// `IsActor` (virtual at +0x100).
pub(crate) fn is_actor(e: &mut Engine, refr: u32) -> bool {
    e.vcall(refr, 0x100, &args![]).bool()
}

/// The reference's node (virtual at +0x1d0).
pub(crate) fn node_of(e: &mut Engine, refr: u32) -> u32 {
    e.vcall(refr, 0x1d0, &args![]).u32()
}

/// Copies `words` dwords from `from` to `to`.
pub(crate) fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    let bytes = e.mem.bytes(from, words * 4);
    e.mem.write(to, &bytes);
}

/// The model loader (`this` of the `ModelLoader::` methods).
pub(crate) fn model_loader(e: &Engine) -> u32 {
    e.global::<u32>(GLOBAL_MODEL_LOADER)
}

/// One zeroed block standing for the stack frame of a function that keeps
/// many locals and passes some of them by address.
pub(crate) struct Frame(u32);

/// Bytes of the block, and where `ebp` sits in it.
const FRAME_SIZE: u32 = 0x300;
const FRAME_EBP: i32 = 0x2c0;

impl Frame {
    /// The address of the local at `ebp + offset`.
    pub(crate) fn at(&self, offset: i32) -> u32 {
        (self.0 as i32 + FRAME_EBP + offset) as u32
    }
}

/// Runs `f` with a zeroed [`Frame`].
pub(crate) fn with_frame<R>(e: &mut Engine, f: impl FnOnce(&mut Engine, &Frame) -> R) -> R {
    e.with_stack(FRAME_SIZE, |e, block| f(e, &Frame(block.addr())))
}

/// The item of a list node (`006815c0` returns the address of the node's item slot).
pub(crate) fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The bound corner of a 3D node.
pub(crate) fn bound_corner(e: &mut Engine, out: u32, node: u32, corner: u32, scratch: u32) -> u32 {
    if node != 0 {
        let name = e.call(0x0050_ea90, &args![]).u32();
        let bound = e.call(NODE_GET_EXTRA_DATA, &args![node, name]).u32();
        if bound != 0 {
            e.call(corner, &args![bound, scratch]);
            copy_words(e, out, scratch, 3);
            return out;
        }
    }
    copy_words(e, out, ZERO_VECTOR, 3);
    out
}
