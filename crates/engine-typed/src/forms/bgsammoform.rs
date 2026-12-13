//! The ammo form unit of `fallout shared` (batch forms-002): `BGSAmmoForm`'s `InitItem`,
//! `IsRockItLauncher`, save, copy and compare, each as the exe does it.
//!
//! `BGSAmmoForm` is 8 bytes: a `BaseFormComponent` and the ammo form at +4 (a form id until
//! `InitItem`).
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: `TESForm::GetFile`/`AddCompileIndex` (`00484e60`, `00485d50`), the form lookup
//! (`004839c0`), the form type byte (`00401170`), the name length (`00474cb0`), the ammo list
//! (`00474a40`, `00500940`), the cast (`00ec43fb`), the logger (`005b5e40`) and the chunk writer
//! (`00485910`).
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
/// `00401170` (`ECX` = form): the byte at +4 (`TESForm::cFormType`).
const FORM_TYPE: u32 = 0x0040_1170;
/// `00474cb0` (`ECX` = form): the length of the name from the form's virtual slot `0x130`, or 0.
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
/// `005b5e40` (`cdecl` format, ...): the log print.
const PRINT: u32 = 0x005b_5e40;
/// The form's name virtual slot, as `00474cb0` reads it.
const NAME_SLOT: u32 = 0x130;

/// The two form types the ammo may have (form type bytes 0x29 and 0x55).
const FORM_TYPE_FIRST: u32 = 0x29;
const FORM_TYPE_SECOND: u32 = 0x55;

/// `"MASTERFILE: Unable to find ammo (%08X) on unknown owner."`
const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_a3c8;
/// `"MASTERFILE: Unable to find ammo (%08X) on owner object (%08X)."`
const MESSAGE_OWNER_ID: u32 = 0x0101_a404;
/// `"MASTERFILE: Unable to find ammo (%08X) on owner object \"%s\"."`
const MESSAGE_OWNER_NAME: u32 = 0x0101_a444;

/// The ammo form at +4 of a `BGSAmmoForm`.
const AMMO: u32 = 0x04;

/// `00474a40` (`thiscall`, no stack word): the ammo form (the word at +4 when its form type is
/// 0x55), or null.
const GET_AMMO_FORM: u32 = 0x0047_4a40;
/// `00500940` (`thiscall`, no stack word; the terminal unit).
const AMMO_ENTRY_LIST: u32 = 0x0050_0940;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors of the cast: from `TESForm` (`01183028`) to `TESAmmo` (`011840c4`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
const TES_AMMO_TYPE: u32 = 0x0118_40c4;

/// `00485910` (`cdecl`: chunk signature, word): saves a chunk holding one word.
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
/// The chunk signature `NAM0` (`0x304d414e`).
const CHUNK_NAM0: u32 = 0x304d_414e;
/// The cast's type descriptors: from `BaseFormComponent` (`01183040`) to `BGSAmmoForm`
/// (`01186890`).
const BASE_FORM_COMPONENT_TYPE: u32 = 0x0118_3040;
const BGS_AMMO_FORM_TYPE: u32 = 0x0118_6890;

/// `__RTDynamicCast` of `other` from `BaseFormComponent` to `BGSAmmoForm`.
fn cast_to_ammo_form(e: &mut Engine, other: Ptr) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![
            other,
            0u32,
            BASE_FORM_COMPONENT_TYPE,
            BGS_AMMO_FORM_TYPE,
            0u32
        ],
    )
    .u32()
}

// Typed from 00474bc0
/// `BGSAmmoForm::InitItem` (Xbox PDB; `RET 4`, `owner` the form being loaded): turns the form id in
/// `pFormAmmo` into the form (the id adjusted by the owner's file with `TESForm::AddCompileIndex`,
/// then looked up). A form whose type byte is neither 0x29 nor 0x55 is dropped. When nothing is
/// left, a `MASTERFILE` message names the owner: unknown (null owner), by name (when `00474cb0`
/// finds one) or by form id. `GetFile` is called on `owner` even when it is null.
pub fn bgs_ammo_form_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    let loaded = e.mem.u32(this.addr() + AMMO);
    if loaded == 0 {
        return;
    }
    let adjusted = e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        let file = e
            .call(TES_FORM_GET_FILE, &args![owner, 0xffff_ffffu32])
            .u32();
        e.call(TES_FORM_ADD_COMPILE_INDEX, &args![id, file]);
        e.mem.u32(id.addr())
    });
    let form = e.call(FORM_BY_ID, &args![adjusted]).u32();
    e.mem.set_u32(this.addr() + AMMO, form);
    if form != 0
        && e.call(FORM_TYPE, &args![form]).u32() != FORM_TYPE_FIRST
        && e.call(FORM_TYPE, &args![form]).u32() != FORM_TYPE_SECOND
    {
        e.mem.set_u32(this.addr() + AMMO, 0);
    }
    if e.mem.u32(this.addr() + AMMO) == 0 {
        if owner.is_null() {
            e.call(PRINT, &args![MESSAGE_UNKNOWN_OWNER, adjusted]);
        } else if e.call(FORM_NAME_LENGTH, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), NAME_SLOT, &[]).u32();
            e.call(PRINT, &args![MESSAGE_OWNER_NAME, adjusted, name]);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(PRINT, &args![MESSAGE_OWNER_ID, adjusted, owner_id]);
        }
    }
}

// Typed from 00474a80
/// `BGSAmmoForm::IsRockItLauncher` (Xbox PDB; `thiscall`, no stack word): true when the ammo form
/// (`00474a40`) is set and the first entry of its list (`00500940`, then `006815c0`) is set and is
/// not a `TESAmmo` (`__RTDynamicCast` from `TESForm` gives null); false otherwise.
pub fn bgs_ammo_form_is_rock_it_launcher(e: &mut Engine, this: Ptr) -> bool {
    if e.call(GET_AMMO_FORM, &args![this]).u32() == 0 {
        return false;
    }
    let ammo = e.call(GET_AMMO_FORM, &args![this]).u32();
    let list = e.call(AMMO_ENTRY_LIST, &args![ammo]).u32();
    let holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    let entry = e.mem.u32(holder);
    if entry == 0 {
        return false;
    }
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![entry, 0u32, TES_FORM_TYPE, TES_AMMO_TYPE, 0u32],
        )
        .u32();
    cast == 0
}

// Typed from 00474af0
/// `BGSAmmoForm::Save` (Xbox PDB; `thiscall`, no stack word): when an ammo form is set, saves its
/// form id (`0084e3a0`) in a `NAM0` chunk (`00485910`).
pub fn bgs_ammo_form_save(e: &mut Engine, this: Ptr) {
    let ammo = e.mem.u32(this.addr() + AMMO);
    if ammo == 0 {
        return;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, ammo));
    e.call(ADD_CHUNK_WORD, &args![CHUNK_NAM0, id]);
}

// Typed from 00474b30
/// `BGSAmmoForm::CopyComponent` (Xbox PDB; `RET 4`): casts `other` to a `BGSAmmoForm`
/// (`__RTDynamicCast`) and, when it is one, copies its ammo form.
pub fn bgs_ammo_form_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let cast = cast_to_ammo_form(e, other);
    if cast == 0 {
        return;
    }
    let ammo = e.mem.u32(cast + AMMO);
    e.mem.set_u32(this.addr() + AMMO, ammo);
}

// Typed from 00474b70
/// `BGSAmmoForm::CompareComponent` (Xbox PDB; `RET 4`, result in `AL`): true ("differs") when
/// `other` is not a `BGSAmmoForm` or holds another ammo form, false when both hold the same one.
pub fn bgs_ammo_form_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let cast = cast_to_ammo_form(e, other);
    if cast == 0 {
        return true;
    }
    e.mem.u32(this.addr() + AMMO) != e.mem.u32(cast + AMMO)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00474bc0, bgs_ammo_form_init_item(Ptr, Ptr)),
        entry!(0x0047_4a80, bgs_ammo_form_is_rock_it_launcher(Ptr) -> bool),
        entry!(0x0047_4af0, bgs_ammo_form_save(Ptr)),
        entry!(0x0047_4b30, bgs_ammo_form_copy_component(Ptr, Ptr)),
        entry!(0x0047_4b70, bgs_ammo_form_compare_component(Ptr, Ptr) -> bool),
    ]
}
