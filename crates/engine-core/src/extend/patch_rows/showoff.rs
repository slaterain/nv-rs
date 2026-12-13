//! ShowOff NVSE's seams and wraps (`SHOWOFF-NVSE/MiscHooks.cpp`, `HandleHooks::HandleGameHooks`,
//! written as its DLL loads, and the patches a command puts in place for its call only), step
//! "showoff": owner `super::SHOW_OFF`; the handlers are `crates/showoff`'s, in while ShowOff
//! answers "installed" (a command's patch: answering only while the command runs).

use super::super::Entry;
use super::SHOW_OFF;

const fn row(addr: u32) -> Entry {
    Entry {
        addr,
        owners: SHOW_OFF,
        step: "showoff",
    }
}

/// The seams (by address).
pub(in super::super) const SITES: &[Entry] = &[
    // `Cmd_DisableAlt_Execute` (`functions/SO_fn_Misc.h`): `WriteRelJump(0x5C465D, 0x5C4740)`
    // around its call of the game's `Disable` (`Script::DisableFunction` 005c45e0), undone with
    // `WriteRelJe` after it: the branch on the reference's enable parent taken as if it had none.
    row(0x005c_465d),
    // `SetItemHotkeyIconPath::WriteHooks`: `ReplaceCall(0x77DCE0, ..)` and `ReplaceCall(0x77DFD4,
    // ..)`, the two icon calls (`004be200`) of `HUDMainMenu::UpdateHotkeysWheel` 0077da60 (the
    // gamepad wheel's highlighted item, then a pressed hotkey's).
    row(0x0077_dce0),
    row(0x0077_dfd4),
];

/// The wraps (none yet).
pub(in super::super) const WRAPS: &[Entry] = &[];
