//! `JG/functions/fn_ui.cpp` (JohnnyGuitar NVSE 5.28), the map commands: a world space's map
//! texture path (`GetWorldSpaceMapTexture`, `SetWorldSpaceMapTexture`), the player's custom map
//! marker (`GetCustomMapMarker`) and a map marker's icon path (`GetCustomMapMarkerIcon`, read from
//! [`crate::systems::marker_icons`], which `SetCustomMapMarkerIcon` fills).

use super::{EXTRA_MAP_MARKER, IS_REFERENCE, MAP_MARKER_ID, MAX_PATH, REFR_BASE};
use crate::commands::fn_form::cells::VTBL_WORLDSPACE;
use crate::commands::{console_echo, Handlers};
use crate::systems::{form_id, marker_icons, vtable};
use engine_core::prelude::*;
use nvse::commands::string::assign_to_string_var;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_WORLD_SPACE_MAP_TEXTURE, get_world_space_map_texture, None),
    (GET_CUSTOM_MAP_MARKER, get_custom_map_marker, None),
    (SET_WORLD_SPACE_MAP_TEXTURE, set_world_space_map_texture, None),
    (GET_CUSTOM_MAP_MARKER_ICON, get_custom_map_marker_icon, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_WORLD_SPACE_MAP_TEXTURE: u32 = 0x310e;
pub(crate) const GET_CUSTOM_MAP_MARKER: u32 = 0x3136;
pub(crate) const SET_WORLD_SPACE_MAP_TEXTURE: u32 = 0x316c;
pub(crate) const GET_CUSTOM_MAP_MARKER_ICON: u32 = 0x3235;

/// A world space's `TESTexture` (+0x24, where its constructor `00582C20` puts the `TESTexture`
/// vtable) and its `strTextureName` (a `BSString` at the texture's +4: the text, its length
/// (+4) as a short).
const WORLD_SPACE_TEXTURE_NAME: u32 = 0x24 + 4;
const STRING_LENGTH: u32 = 4;
/// `BSStringT<char>::Set` (`004037F0`, `thiscall`: the text, a minimum capacity of 0), what
/// `TESTexture::SetTextureName` (`00489100`) calls on the texture's string.
const STRING_SET: u32 = 0x0040_37f0;

/// The player (`PlayerCharacter::GetSingleton`, `0x11DEA3C`) and the reference of the custom map
/// marker the player placed (`0077A400`, `thiscall` on the player; none when there is none).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MARKER_REFERENCE: u32 = 0x0077_a400;

/// A reference's extra data list (`TESObjectREFR::extraDataList`, +0x44),
/// `BaseExtraList::GetExtraData` (`00410220`, `thiscall`: the list, the type), the marker data of
/// an `ExtraMapMarker` (`pData`, +0xC) and the marker's kind in it (`MapMarkerData::usType`,
/// +0xE).
const REFR_EXTRA: u32 = 0x44;
const GET_EXTRA_DATA: u32 = 0x0041_0220;
const MARKER_DATA: u32 = 0xc;
const MARKER_KIND: u32 = 0xe;

/// `text` and its 0 on the stack, echoed with `format` (its one `%s`) in console mode.
fn echo_text(e: &mut Engine, format: &str, text: &[u8]) {
    let size = (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, at| {
        e.mem.write(at.addr(), text);
        e.mem.set_u8(at.addr() + text.len() as u32, 0);
        console_echo(e, format, &[at.addr()]);
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetCustomMapMarker_Execute.
/// The custom map marker the player placed as the form result (its id in the result's low word);
/// none: the result 0.
fn get_custom_map_marker(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let player = e.mem.u32(PLAYER);
    let marker = e.call(PLAYER_MARKER_REFERENCE, &args![player]).u32();
    if marker != 0 {
        let id = form_id(e, marker);
        a.set_form_result(e, id);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_SetWorldSpaceMapTexture_Execute.
/// The world space's map texture path set to the text (`TESTexture::SetTextureName`: the game's
/// `BSStringT::Set`, an empty text leaving none); the result 1. Not a world space or a failed
/// read: the result 0.
fn set_world_space_map_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let space = read.form(0);
    let path = nvse::commands::arg_in_buffer(e, &read, 1, MAX_PATH, "SetWorldSpaceMapTexture");
    if read.ok && space != 0 && vtable(e, space) == VTBL_WORLDSPACE {
        let string = space + WORLD_SPACE_TEXTURE_NAME;
        let size = (path.len() as u32 + 1).next_multiple_of(4);
        e.with_stack(size, |e, at| {
            e.mem.write(at.addr(), &path);
            e.mem.set_u8(at.addr() + path.len() as u32, 0);
            e.call(STRING_SET, &args![string, at, 0u32]);
        });
        a.set_result(e, 1.0);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetWorldSpaceMapTexture_Execute.
/// The world space's map texture path as the string result, echoed
/// `GetWorldSpaceMapTexture >> %s` in console mode. Not a world space, a failed read or a path of
/// length 0 (`BSString::GetLength`: the length short, the text's own length when that is 0xFFFF):
/// the result 0, nothing assigned. A length with no text answers "" (`GetTextureName`). 5.28
/// copies the path into a `MAX_PATH` buffer with `strcpy_s`, which a path of 260 bytes or more
/// overruns (its invalid-parameter handler): the port stops there.
fn get_world_space_map_texture(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let space = read.form(0);
    if !(read.ok && space != 0 && vtable(e, space) == VTBL_WORLDSPACE) {
        return handled(true);
    }
    let string = space + WORLD_SPACE_TEXTURE_NAME;
    let data = e.mem.u32(string);
    let length = match e.mem.u16(string + STRING_LENGTH) {
        0xffff => e.mem.cstr(data).len(),
        length => usize::from(length),
    };
    if length == 0 {
        return handled(true);
    }
    let path = if data == 0 {
        Vec::new()
    } else {
        e.mem.cstr(data)
    };
    assert!(
        path.len() < MAX_PATH,
        "GetWorldSpaceMapTexture: a path of {} bytes runs past JohnnyGuitar's {MAX_PATH}-byte \
         buffer: the port stops here",
        path.len()
    );
    assign_to_string_var(e, &a, &path);
    echo_text(e, "GetWorldSpaceMapTexture >> %s", &path);
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_ui.cpp:
// Cmd_GetCustomMapMarkerIcon_Execute.
/// The calling map marker's icon path as the string result ([`marker_icons::path`]: its own, else
/// the game's for its kind), echoed `GetCustomMapMarkerIcon >> %s` in console mode. No calling
/// reference, not a reference, a base other than the map marker static (none too, which 5.28 reads
/// unchecked), no `ExtraMapMarker` or no marker data in it: nothing assigned, the result left as
/// it was.
fn get_custom_map_marker_icon(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let marker = a.this_obj;
    if marker == 0 || !e.vcall(marker, IS_REFERENCE, &args![]).bool() {
        return handled(true);
    }
    let base = e.mem.u32(marker + REFR_BASE);
    if base == 0 || form_id(e, base) != MAP_MARKER_ID {
        return handled(true);
    }
    let extra = e
        .call(
            GET_EXTRA_DATA,
            &args![marker + REFR_EXTRA, EXTRA_MAP_MARKER],
        )
        .u32();
    if extra == 0 {
        return handled(true);
    }
    let data = e.mem.u32(extra + MARKER_DATA);
    if data == 0 {
        return handled(true);
    }
    let kind = e.mem.u16(data + MARKER_KIND);
    let path = marker_icons::path(e, marker, kind);
    assign_to_string_var(e, &a, &path);
    echo_text(e, "GetCustomMapMarkerIcon >> %s", &path);
    handled(true)
}

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
