//! `JG/functions/fn_mediaset.cpp` (JohnnyGuitar NVSE 5.28): a cell's acoustic space
//! (`GetAcousticSpace`, `SetAcousticSpace`).

use crate::commands::fn_form::VTBL_CELL;
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_ACOUSTIC_SPACE, get_acoustic_space, None),
    (SET_ACOUSTIC_SPACE, set_acoustic_space, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_ACOUSTIC_SPACE: u32 = 0x322a;
pub(crate) const SET_ACOUSTIC_SPACE: u32 = 0x322b;

/// `TESObjectCELL::extraDataList` (+0x28), `BaseExtraList::GetByType` (`00410220`, `thiscall`:
/// the list, the type), the type of `ExtraCellAcousticSpace` and its space (+0xC).
const CELL_EXTRA_LIST: u32 = 0x28;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_ACOUSTIC_SPACE: u32 = 0x81;
const EXTRA_VALUE: u32 = 0xc;

/// The game's setter of a cell's acoustic space (`0041C090`, `thiscall` on the extra data list:
/// the space; none removes the extra data).
const SET_EXTRA_ACOUSTIC_SPACE: u32 = 0x0041_c090;

/// `TESForm::iFormID` (+0xC).
const FORM_ID: u32 = 0xc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_GetAcousticSpace_Execute.
/// The form id of the cell's acoustic space (0 for none) as the form result, echoed
/// `GetAcousticSpace  >> 0x%lx` in the console. Not a cell or a failed read: the result 0.
fn get_acoustic_space(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let cell = read.form(0);
    if read.ok && cell != 0 && e.mem.u32(cell) == VTBL_CELL {
        let extra = e
            .call(
                EXTRA_GET_BY_TYPE,
                &args![cell + CELL_EXTRA_LIST, EXTRA_ACOUSTIC_SPACE],
            )
            .u32();
        let space = if extra == 0 {
            0
        } else {
            e.mem.u32(extra + EXTRA_VALUE)
        };
        let id = if space == 0 {
            0
        } else {
            e.mem.u32(space + FORM_ID)
        };
        a.set_form_result(e, id);
        console_echo(e, "GetAcousticSpace  >> 0x%lx", &[id]);
    }
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_mediaset.cpp:
// Cmd_SetAcousticSpace_Execute.
/// The cell's acoustic space removed (the game's setter, given none); a form that is not a cell
/// is echoed `SetAcousticSpace >> Passed an invalid cell`. The result 0 always. JohnnyGuitar
/// hands the reader its null `pAcousticSpace` pointer itself, not the pointer's address, so a
/// line that gives a space writes through null there: here such a line does nothing, and its
/// check of the space's type is never reached.
fn set_acoustic_space(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let cell = read.form(0);
    if read.ok && read.args.len() == 1 && cell != 0 {
        if e.mem.u32(cell) == VTBL_CELL {
            e.call(
                SET_EXTRA_ACOUSTIC_SPACE,
                &args![cell + CELL_EXTRA_LIST, 0u32],
            );
        } else {
            console_echo(e, "SetAcousticSpace >> Passed an invalid cell", &[]);
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "acoustic_space_tests.rs"]
mod tests;
