//! The player name entry menu unit (the Xbox PDB's `fallout/interface/menus/playernameentrymenu`
//! source): the menu's constructor body, its deleting destructor, the entered name cleared, and
//! the idle that takes an entered name. The translation is engine-fallout-interface's
//! `playernameentrymenu.rs`, which these functions replace at the same addresses.
//!
//! **Native.** The vtable word stored at the menu's start, the entered name at `011daed8` and the
//! menu's forwarded calls are done as the exe does them: the entered name's clear, its characters'
//! getter, the name's taker, the menu's set-up and the free stay calls by address.

use engine_core::prelude::*;

/// The menu's vtable (`010757fc`, RTTI `.?AVPlayerNameEntryMenu@@`).
const VTABLE: u32 = 0x0107_57fc;
/// The free `00401030` (`cdecl`, one word).
const FREE_00401030: u32 = 0x0040_1030;
/// The entered name (`011daed8`, a string) and its clear `00438390` (`thiscall`, one word).
const ENTERED_NAME: u32 = 0x011d_aed8;
const STRING_CLEAR_00438390: u32 = 0x0043_8390;
/// `00a1c520` (thiscall: the menu set up), `007ab810` (no words: the entered name's characters)
/// and `007ab9a0` (thiscall: a name taken).
const MENU_SETUP_00A1C520: u32 = 0x00a1_c520;
const ENTERED_NAME_007AB810: u32 = 0x007a_b810;
const TAKE_NAME_007AB9A0: u32 = 0x007a_b9a0;

// Typed from 007ab7a0
/// Stores the vtable at `+0` of `this` (`ECX`), then hands `this` to `00a1c520`. One word, plain
/// `RET`, returns nothing.
pub fn fn_007ab7a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(MENU_SETUP_00A1C520, &args![this]);
}

// Typed from 007ab770
/// `PlayerNameEntryMenu::_scalar_deleting_destructor_` (`thiscall`, `RET 4`: the flags): runs the
/// destructor body ([`fn_007ab7a0`]) and frees the menu (`00401030`) when bit 0 of the flags is
/// set. Returns `this`.
pub fn player_name_entry_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    fn_007ab7a0(e, this);
    if flags & 1 != 0 {
        e.call(FREE_00401030, &args![this]);
    }
    this
}

// Typed from 007ab7c0
/// Unnamed in the engine map (no words): clears the entered name at `011daed8` (`00438390` with
/// 0).
pub fn fn_007ab7c0(e: &mut Engine) {
    e.call(STRING_CLEAR_00438390, &args![ENTERED_NAME, 0u32]);
}

// Typed from 007ab7e0
/// `PlayerNameEntryMenu::DoIdle` (`thiscall`): when a name has been entered (`007ab810`), the
/// menu takes it (`007ab9a0`) and the entered name is cleared ([`fn_007ab7c0`]).
pub fn player_name_entry_menu_do_idle(e: &mut Engine, this: Ptr) {
    if e.call(ENTERED_NAME_007AB810, &args![]).u32() == 0 {
        return;
    }
    let name = e.call(ENTERED_NAME_007AB810, &args![]).u32();
    e.call(TAKE_NAME_007AB9A0, &args![this, name]);
    fn_007ab7c0(e);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007a_b7a0, fn_007ab7a0(Ptr)),
        entry!(
            0x007a_b770,
            player_name_entry_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x007a_b7c0, fn_007ab7c0()),
        entry!(0x007a_b7e0, player_name_entry_menu_do_idle(Ptr)),
    ]
}
