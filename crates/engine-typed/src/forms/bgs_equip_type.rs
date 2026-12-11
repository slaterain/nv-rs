//! `BGSEquipType`'s functions (the Xbox PDB's `bgsequiptype` source unit), each as the exe does
//! it.
//!
//! The equip type is a word at +4. The one-line bodies the exe calls are done in place (the form
//! type `00401170`); the word getter (`00726070`) is the leaves family's typed call, the chunk
//! writer (`00485910`) is this family's, and the word setter (`006ecd40`), the string text
//! (`00408da0`) and `__RTDynamicCast` (`00ec43fb`) are called by address.
//!
//! No floats.

use super::{debug_string, tesform, FAMILY};
use crate::crt;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The equip type.
const EQUIP_TYPE: u32 = 4;
/// The `ETYP` chunk.
const CHUNK_ETYP: u32 = 0x5059_5445;
/// The `BaseFormComponent` and `BGSEquipType` type descriptors (`01183040`, `01183290`).
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_EQUIP_TYPE: u32 = 0x0118_3290;
/// `.?AVTESForm@@` and `.?AVBGSMenuIcon@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_MENU_ICON: u32 = 0x0118_63f0;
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
/// The menu icon name's static (`011c4ba0`), its length (`011c4b9c`) and the three strings.
const NAME_GUARD: u32 = 0x011c_4ba0;
const NAME_LENGTH: u32 = 0x011c_4b9c;
const MENU_ICON_PREFIX: u32 = 0x0101_aa48;
const ICON_PATH_PREFIX: u32 = 0x0101_aa2c;
const ICON_PATH_SUFFIX: u32 = 0x0101_aa24;
/// The fourteen equip type names (`011869bc`).
const EQUIP_TYPE_NAMES: u32 = 0x0118_69bc;
/// The first equip type menu icon's form id (0x258, one per type after it).
const FIRST_ICON_ID: u32 = 0x258;
/// `BGSMenuIcon::BGSMenuIcon` (`00590210`).
const MENU_ICON_CTOR: u32 = 0x0059_0210;
/// `strcpy_s` and `strcat_s` (cdecl: destination, size, source).
const STRCPY_S: u32 = 0x0040_6d30;
const STRCAT_S: u32 = 0x0040_6d50;
/// `TESSoundFile::SetSoundFile`'s body (`00489100`): copies a C string into the `BSStringT` at
/// `this + 4`.
const SET_STRING: u32 = 0x0048_9100;
/// The data handler (`011c3f2c`) and its `AddFormToDataHandler` (`004603b0`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;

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
    let icon = typed_call!(FAMILY, 0x0047_9510, default_menu_icon(e, equip_type));
    if icon == 0 {
        return EMPTY_STRING;
    }
    e.call(STRING_TEXT, &args![icon + 0x18]).u32()
}

// Typed from 00479570
/// `BGSEquipType::GenerateDefaultMenuIcons`, no words: the first time (bit 0 of `011c4ba0`) the
/// length of `"MenuIconEquipType"` is kept in `011c4b9c`; then for each of the fourteen equip
/// types the menu icon form `0x258 + type` is looked up and cast to `BGSMenuIcon`. A missing
/// one is made (0x24 bytes and its constructor, null when the allocation fails) with that form
/// id (slot +0x128 with 1), the editor id `"MenuIconEquipType"` + the type's name (slot
/// +0x134), the texture `"hot_keys_icon_"` + name + `".dds"` in the `"TypeIcons"` folder
/// (`00489100` on +0x18),
/// built in a 0x104-byte stack buffer, and is filed in the data handler. The icon (found or
/// made) is kept in `011c4b54 + type * 4`.
pub fn generate_default_menu_icons(e: &mut Engine) {
    let guard = e.global::<u32>(NAME_GUARD);
    if guard & 1 == 0 {
        e.set_global(NAME_GUARD, guard | 1);
        let length = typed_call!(
            FAMILY,
            0x0044_a670,
            debug_string::text_length(e, MENU_ICON_PREFIX)
        );
        e.set_global(NAME_LENGTH, length);
    }
    e.with_stack(0x104, |e, name| {
        for equip_type in 0..EQUIP_TYPE_COUNT as u32 {
            let id = equip_type + FIRST_ICON_ID;
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
            let mut icon = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, TYPE_MENU_ICON, 0u32],
                )
                .u32();
            if icon == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crt::crt_a::operator_new(e, 0x24)
                )
                .addr();
                icon = if block != 0 {
                    e.call(MENU_ICON_CTOR, &args![block]).u32()
                } else {
                    0
                };
                e.vcall(icon, 0x128, &args![id, 1u32]);
                let type_name = e.global::<u32>(EQUIP_TYPE_NAMES + equip_type * 4);
                e.call(STRCPY_S, &args![name, 0x104u32, MENU_ICON_PREFIX]);
                e.call(STRCAT_S, &args![name, 0x104u32, type_name]);
                e.vcall(icon, 0x134, &args![name]);
                e.call(STRCPY_S, &args![name, 0x104u32, ICON_PATH_PREFIX]);
                let type_name = e.global::<u32>(EQUIP_TYPE_NAMES + equip_type * 4);
                e.call(STRCAT_S, &args![name, 0x104u32, type_name]);
                e.call(STRCAT_S, &args![name, 0x104u32, ICON_PATH_SUFFIX]);
                e.call(SET_STRING, &args![icon + 0x18, name]);
                let data_handler = e.global::<u32>(DATA_HANDLER);
                e.call(ADD_FORM_TO_DATA_HANDLER, &args![data_handler, icon]);
            }
            e.set_global(DEFAULT_MENU_ICONS + equip_type * 4, icon);
        }
    });
}
