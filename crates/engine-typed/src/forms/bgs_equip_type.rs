//! `BGSEquipType`'s functions (the Xbox PDB's `bgsequiptype` source unit), each as the exe does
//! it.
//!
//! The equip type is a word at +4. The one-line bodies the exe calls are done in place (the form
//! type `00401170`); the word getter (`00726070`) is the leaves family's typed call, the chunk
//! writer (`00485910`) is this family's, and the word setter (`006ecd40`), the string text
//! (`00408da0`) and `__RTDynamicCast` (`00ec43fb`) are called by address.
//!
//! No floats.

use super::{tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The equip type.
const EQUIP_TYPE: u32 = 4;
/// The `ETYP` chunk.
const CHUNK_ETYP: u32 = 0x5059_5445;
/// The `BaseFormComponent` and `BGSEquipType` type descriptors (`01183040`, `01183290`).
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_EQUIP_TYPE: u32 = 0x0118_3290;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `006ecd40` (`ECX` = object, `RET 4`): stores its argument at +4.
const SET_WORD_4: u32 = 0x006e_cd40;
/// `00408da0` (`ECX` = string holder): its text, or the empty string `01011584`.
const STRING_TEXT: u32 = 0x0040_8da0;
const EMPTY_STRING: u32 = 0x0101_1584;
/// The table of default menu icons (`011c4b54`) and its length.
const DEFAULT_MENU_ICONS: u32 = 0x011c_4b54;
const EQUIP_TYPE_COUNT: i32 = 14;

/// `other` cast from `BaseFormComponent` to `BGSEquipType`, 0 when it is not one.
fn cast_to_equip_type(e: &mut Engine, other: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![
            other,
            0u32,
            TYPE_BASE_FORM_COMPONENT,
            TYPE_BGS_EQUIP_TYPE,
            0u32
        ],
    )
    .u32()
}

// Typed from 00479350
/// `BGSEquipType::Save`: the equip type word in an `ETYP` chunk.
pub fn save(e: &mut Engine, this: u32) {
    let equip_type = e.mem.u32(this + EQUIP_TYPE);
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, CHUNK_ETYP, equip_type)
    );
}

// Typed from 00479380
/// `BGSEquipType::CopyComponent` (`RET 4`): when `other` is a `BGSEquipType`, its equip type
/// copied to this one (through the leaf getter and the word setter).
pub fn copy_component(e: &mut Engine, this: u32, other: u32) {
    let cast = cast_to_equip_type(e, other);
    if cast == 0 {
        return;
    }
    let equip_type = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    e.call(SET_WORD_4, &args![this, equip_type]);
}

// Typed from 004793d0
/// `BGSEquipType::CompareComponent` (`RET 4`, the answer in `AL`): true ("differs") when
/// `other` is not a `BGSEquipType` or its equip type differs from this one's.
pub fn compare_component(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_to_equip_type(e, other);
    if cast == 0 {
        return true;
    }
    let ours = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    let theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
    ours != theirs
}

// Typed from 00479430
/// `BGSEquipType::GetEquipType` (a form): -1 for null; otherwise the equip type word of the
/// component its form type names (0x18 +0x154, 0x1a +0x14c, 0x1d +0x8c, 0x28 +0xc4, 0x2f +0x9c),
/// -1 for any other type.
pub fn get_equip_type(e: &mut Engine, form: u32) -> u32 {
    if form == 0 {
        return u32::MAX;
    }
    let form_type = form_type_form_type(e, form);
    let component = match form_type.wrapping_sub(0x18) {
        0x00 => 0x154,
        0x02 => 0x14c,
        0x05 => 0x8c,
        0x10 => 0xc4,
        0x17 => 0x9c,
        _ => return u32::MAX,
    };
    typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, form.wrapping_add(component))
    )
}

/// `00401170` (`ECX` = object): the form type. Done in place: the byte at +4 of the object, which
/// here is the form's type byte (the form's first word is its vtable).
fn form_type_form_type(e: &Engine, form: u32) -> u32 {
    u32::from(e.mem.u8(form + 4))
}

// Typed from 00479510
/// The default menu icon of `equip_type`: the entry of the table at `011c4b54`, 0 for a type
/// outside 0..14 (signed compare).
pub fn default_menu_icon(e: &mut Engine, equip_type: i32) -> u32 {
    if equip_type > -1 && equip_type < EQUIP_TYPE_COUNT {
        e.mem
            .u32(DEFAULT_MENU_ICONS.wrapping_add((equip_type as u32).wrapping_mul(4)))
    } else {
        0
    }
}

// Typed from 00479540
/// `BGSEquipType::GetEquipTypeIconFilename`: the icon file name of the equip type's default menu
/// icon (`00408da0` on the icon's string at +0x18), or the empty string when there is no icon.
pub fn get_equip_type_icon_filename(e: &mut Engine, equip_type: i32) -> u32 {
    let icon = default_menu_icon(e, equip_type);
    if icon == 0 {
        return EMPTY_STRING;
    }
    e.call(STRING_TEXT, &args![icon + 0x18]).u32()
}
