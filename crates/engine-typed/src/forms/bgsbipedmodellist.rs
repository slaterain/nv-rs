//! The biped model list unit of `fallout shared` (batch forms-002): `BGSBipedModelList`'s
//! `InitItem`, `GetFormAsBipedModelList`, save, copy and compare, each as the exe does it.
//!
//! `BGSBipedModelList` is 8 bytes: a `BaseFormComponent` and the list form at +4 (a form id until
//! `InitItem`).
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: `TESForm::GetFile`/`AddCompileIndex`, the form lookup and cast, the name length,
//! the logger, the list head (`00500940`), the biped model getters (`00480db0`, `00480d50`), the
//! form type byte (`00401170`), the chunk writer and the word setter (`006ecd40`).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `TESForm::GetFile` (Xbox PDB name of `00484e60`; `ECX` = form, the index).
const TES_FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB name of `00485d50`; `cdecl`: address of a form id, file).
const TES_FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// `004839c0` (`cdecl`, a form id): the loaded form with that id, or 0.
const FORM_BY_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`: object, vfptr offset, source type, target type,
/// is-reference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `00474cb0` (`ECX` = form): the length of the name from the form's virtual slot `0x130`, or 0.
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
/// `005b5e40` (`cdecl` format, ...): the log print.
const PRINT: u32 = 0x005b_5e40;
/// The form's name virtual slot, as `00474cb0` reads it.
const NAME_SLOT: u32 = 0x130;
/// `00500940` (`ECX` = a `BGSListForm`): the address of its list head, the form plus `0x18`.
const LIST_HEAD: u32 = 0x0050_0940;
/// `TESBipedModelForm::GetFormAsBipedModel` (Xbox PDB name of `00480db0`; `cdecl`, a form): the
/// form's biped model component, or 0.
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
/// `00480d50` (`ECX` = biped model component, a byte): sets bit 0x10 of the byte at +8 when the
/// argument is non-zero, clears it otherwise.
const SET_FLAG_10: u32 = 0x0048_0d50;

/// The `TESForm` type descriptor (`.?AVTESForm@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The `BGSListForm` type descriptor (`.?AVBGSListForm@@`).
const TYPE_BGS_LIST_FORM: u32 = 0x0118_63d4;

/// `"MASTERFILE: Unable to find biped model list (%08X) for unknown owner."`
const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_a558;
/// `"MASTERFILE: Unable to find biped model list (%08X) for owner object (%08X)."`
const MESSAGE_OWNER_ID: u32 = 0x0101_a5a0;
/// `"MASTERFILE: Unable to find biped model list (%08X) for owner object \"%s\"."`
const MESSAGE_OWNER_NAME: u32 = 0x0101_a5f0;
/// `"MASTERFILE: Form '%s' (%08X) in form list '%s' (%08X) is not a biped model. BipedModelList
/// on '%s' (%08X) will be cleared."`
const MESSAGE_NOT_A_BIPED_MODEL: u32 = 0x0101_a4d8;

/// The list form at +4 of a `BGSBipedModelList`.
const LIST: u32 = 0x04;

/// `00401170` (unnamed in the engine map): `thiscall` getter, the form type byte at `this + 4`.
const FORM_TYPE_GETTER: u32 = 0x0040_1170;

/// `00485910` (`cdecl`: chunk signature, word): saves a chunk holding one word.
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
/// The chunk signature `BIPL` (`0x4c504942`).
const CHUNK_BIPL: u32 = 0x4c50_4942;
/// The `BaseFormComponent` and `BGSBipedModelList` type descriptors (`01183040`, `011868b0`).
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_BIPED_MODEL_LIST: u32 = 0x0118_68b0;
/// `006ecd40` (`ECX` = object, `RET 4`): stores its argument at +4 (the engine map names it
/// `CombatProcedureAttackMelee::Initialize`, a folded body).
const SET_WORD_4: u32 = 0x006e_cd40;

/// `__RTDynamicCast` of `other` from `BaseFormComponent` to `BGSBipedModelList`.
fn cast_to_biped_model_list(e: &mut Engine, other: Ptr) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![
            other,
            0u32,
            TYPE_BASE_FORM_COMPONENT,
            TYPE_BGS_BIPED_MODEL_LIST,
            0u32
        ],
    )
    .u32()
}

// Typed from 00474da0
/// `BGSBipedModelList::InitItem` (Xbox PDB; `RET 4`, `owner` the form being loaded, possibly
/// null): turns the form id in `pListForm` into the form list (the id adjusted by the owner's
/// file, 0 without an owner, with `TESForm::AddCompileIndex`, looked up and cast to
/// `BGSListForm`). When nothing is left, a `MASTERFILE` message names the owner: unknown (null
/// owner), by name (when `00474cb0` finds one) or by form id. When the list was found, every item
/// on it is turned into its biped model component and that component's `0x10` flag is set; the
/// first item that has no biped model prints a message (owner, list and item, by id and name) and
/// clears the component's list, ending the walk. The walk also ends at the first empty node. The
/// owner is used without a null check on that path.
pub fn bgs_biped_model_list_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    let loaded = e.mem.u32(this.addr() + LIST);
    if loaded == 0 {
        return;
    }
    let file = if owner.is_null() {
        0
    } else {
        e.call(TES_FORM_GET_FILE, &args![owner, 0xffff_ffffu32])
            .u32()
    };
    let adjusted = e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        e.call(TES_FORM_ADD_COMPILE_INDEX, &args![id, file]);
        e.mem.u32(id.addr())
    });
    let form = e.call(FORM_BY_ID, &args![adjusted]).u32();
    let list = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_BGS_LIST_FORM, 0u32],
        )
        .u32();
    e.mem.set_u32(this.addr() + LIST, list);
    if list == 0 {
        if owner.is_null() {
            e.call(PRINT, &args![MESSAGE_UNKNOWN_OWNER, adjusted]);
        } else if e.call(FORM_NAME_LENGTH, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            e.call(PRINT, &args![MESSAGE_OWNER_NAME, adjusted, name]);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(PRINT, &args![MESSAGE_OWNER_ID, adjusted, owner_id]);
        }
        return;
    }
    let mut node = e.call(LIST_HEAD, &args![list]).u32();
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            return;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let biped_model = e.call(GET_FORM_AS_BIPED_MODEL, &args![item]).u32();
        if biped_model == 0 {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            let owner_name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            let list_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
            let list_name = e.vcall(list, NAME_SLOT, &[]).u32();
            let item_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            let item_name = e.vcall(item, NAME_SLOT, &[]).u32();
            e.call(
                PRINT,
                &args![
                    MESSAGE_NOT_A_BIPED_MODEL,
                    item_name,
                    item_id,
                    list_name,
                    list_id,
                    owner_name,
                    owner_id
                ],
            );
            e.mem.set_u32(this.addr() + LIST, 0);
            return;
        }
        e.call(SET_FLAG_10, &args![biped_model, 1u32]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00475020
/// `BGSBipedModelList::GetFormAsBipedModelList` (Xbox PDB): `cdecl`, one stack word. For a
/// non-null form, answers its biped model list part by the form's type byte (`00401170`): type
/// 0x18 at `form + 0x164`, type 0x28 at `form + 0xe0`; null for any other type or a null form.
/// (The exe tests the form for null again inside each case; those tests cannot fail and are kept.)
pub fn bgs_biped_model_list_get_form_as_biped_model_list(e: &mut Engine, form: Ptr) -> Ptr {
    let mut result = 0;
    if !form.is_null() {
        let part_at = |offset: u32| {
            if form.is_null() {
                0
            } else {
                form.addr().wrapping_add(offset)
            }
        };
        match e.call(FORM_TYPE_GETTER, &args![form]).u32() {
            0x18 => result = part_at(0x164),
            0x28 => result = part_at(0xe0),
            _ => {}
        }
    }
    Ptr::new(result)
}

// Typed from 00474d60
/// `BGSBipedModelList::Save` (Xbox PDB; `thiscall`, no stack word): when a list is set, saves its
/// form id (`0084e3a0`) in a `BIPL` chunk (`00485910`).
pub fn bgs_biped_model_list_save(e: &mut Engine, this: Ptr) {
    let list = e.mem.u32(this.addr() + LIST);
    if list == 0 {
        return;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
    e.call(ADD_CHUNK_WORD, &args![CHUNK_BIPL, id]);
}

// Typed from 00474f70
/// `BGSBipedModelList::CopyComponent` (Xbox PDB; `RET 4`): casts `other` to a
/// `BGSBipedModelList` and, when it is one, copies its list: the word at +4 read through
/// `00726070` and stored through `006ecd40`.
pub fn bgs_biped_model_list_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let cast = cast_to_biped_model_list(e, other);
    if cast == 0 {
        return;
    }
    let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    e.call(SET_WORD_4, &args![this, list]);
}

// Typed from 00474fc0
/// `BGSBipedModelList::CompareComponent` (Xbox PDB; `RET 4`, result in `AL`): true ("differs")
/// when `other` is not a `BGSBipedModelList` or its list (the word at +4, through `00726070`) is
/// another than this one's.
pub fn bgs_biped_model_list_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let cast = cast_to_biped_model_list(e, other);
    if cast == 0 {
        return true;
    }
    let theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    let ours = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    theirs != ours
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0047_5020,
            bgs_biped_model_list_get_form_as_biped_model_list(Ptr) -> Ptr
        ),
        entry!(0x00474da0, bgs_biped_model_list_init_item(Ptr, Ptr)),
        entry!(0x0047_4d60, bgs_biped_model_list_save(Ptr)),
        entry!(0x0047_4f70, bgs_biped_model_list_copy_component(Ptr, Ptr)),
        entry!(
            0x0047_4fc0,
            bgs_biped_model_list_compare_component(Ptr, Ptr) -> bool
        ),
    ]
}
