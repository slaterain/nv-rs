//! The acoustic space unit of `fallout shared` (batch forms-002): `BGSAcousticSpace::InitItem`,
//! which resolves the sound and region form ids of a `BGSAcousticSpace` form.
//!
//! **Native.** The field reads and writes are done in place; the calls outside this batch stay
//! calls by address, exactly as the translation makes them: the form flag test and setter
//! (`004013e0`, `00484ab0`), `TESForm::GetFile` and `AddCompileIndex` (`00484e60`, `00485d50`),
//! the form lookup and cast (`004839c0`, `00ec43fb`) and the warning printer (`005b5e40`).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run this too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `004013e0` (`thiscall`): whether bit 3 (0x8) of the form's flag word at +8 is set.
const FORM_FLAG_8_SET: u32 = 0x0040_13e0;
/// `00484ab0` (`thiscall`, one byte): sets (non-zero) or clears bit 3 of the form's flag word at
/// +8.
const FORM_SET_FLAG_8: u32 = 0x0048_4ab0;
/// `TESForm::GetFile` (`00484e60`, engine map; `thiscall`, one word).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (`00485d50`, engine map; `cdecl`: `&form_id`, file).
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// The form lookup by form id (`004839c0`, `cdecl`).
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor `.?AVTESForm@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// RTTI type descriptor `.?AVTESSound@@`.
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
/// RTTI type descriptor `.?AVTESRegion@@`.
const TYPE_TES_REGION: u32 = 0x0118_99b4;
/// The form's name: its vtable slot +0x130.
const NAME_SLOT: u32 = 0x130;
/// The warning printer (`005b5e40`, `cdecl`, format and arguments).
const PRINT_WARNING: u32 = 0x005b_5e40;

/// The resolved fields in the exe's order: offset, target type, the "MASTERFILE: Could not find
/// ... (%08X) for activator '%s' (%08X)." format.
const SOUNDS: [(u32, u32, u32); 6] = [
    (0x34, TYPE_TES_SOUND, 0x0103_2400),
    (0x38, TYPE_TES_SOUND, 0x0103_23b8),
    (0x3c, TYPE_TES_SOUND, 0x0103_2370),
    (0x40, TYPE_TES_SOUND, 0x0103_2320),
    (0x48, TYPE_TES_REGION, 0x0103_22d0),
    (0x44, TYPE_TES_SOUND, 0x0103_2280),
];

// Typed from 005899f0
/// `BGSAcousticSpace::InitItem` (Xbox PDB), `thiscall`: unless the form's flag bit 0x8 is set,
/// resolves the form ids of the dawn, noon, dusk and night sounds, the sound region and the walla
/// sound (in that order): each non-zero id gets the form's file compile index, is looked up and
/// cast (`TESSound`, `TESRegion` for the region); a missing one (null) is reported with the
/// form's name and form id. Then the flag bit is set.
pub fn bgs_acoustic_space_init_item(e: &mut Engine, this: Ptr) {
    if e.call(FORM_FLAG_8_SET, &args![this]).bool() {
        return;
    }
    e.with_stack(4, |e, form_id| {
        for (offset, target, format) in SOUNDS {
            let field = this.addr() + offset;
            let id = e.mem.u32(field);
            e.mem.set_u32(form_id.addr(), id);
            if id == 0 {
                continue;
            }
            let file = e.call(FORM_GET_FILE, &args![this, -1i32]).u32();
            e.call(FORM_ADD_COMPILE_INDEX, &args![form_id, file]);
            let id = e.mem.u32(form_id.addr());
            let form = e.call(LOOKUP_FORM_BY_ID, &args![id]).u32();
            let cast = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
                )
                .u32();
            e.mem.set_u32(field, cast);
            if e.mem.u32(field) == 0 {
                let own_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let name = e.vcall(this.addr(), NAME_SLOT, &args![]).u32();
                e.call(PRINT_WARNING, &args![format, id, name, own_id]);
            }
        }
    });
    e.call(FORM_SET_FLAG_8, &args![this, 1u32]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0058_99f0, bgs_acoustic_space_init_item(Ptr))]
}
