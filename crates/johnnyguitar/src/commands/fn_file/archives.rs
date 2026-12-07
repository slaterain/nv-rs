//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), whether an archive is loaded
//! (`IsBSALoaded`): its name looked up among the game's open archives
//! (`ArchiveManager::GetArchiveByName`), which compares names and opens no file.

use super::paths::MAX_PATH;
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_BSA_LOADED, is_bsa_loaded, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_BSA_LOADED: u32 = 0x3204;

/// `ArchiveManager::GetArchiveByName` (`00AF5320`, cdecl: the name; the archive or null).
const GET_ARCHIVE_BY_NAME: u32 = 0x00af_5320;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_IsBSALoaded_Execute.
/// An archive's file name (a `MAX_PATH` buffer). The result 0; with the read and a name, 1 when
/// the game has `DATA\<name>` open (`snprintf` into a `MAX_PATH` buffer: cut at 259 bytes).
fn is_bsa_loaded(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, "IsBSALoaded");
    if !read.ok || name.is_empty() {
        return handled(true);
    }
    let mut full = [&b"DATA\\"[..], &name].concat();
    full.truncate(MAX_PATH - 1);
    let archive = e.with_stack(MAX_PATH as u32, |e, buffer| {
        e.mem.set_cstr(buffer.addr(), &full);
        e.call(GET_ARCHIVE_BY_NAME, &args![buffer]).u32()
    });
    if archive != 0 {
        a.set_result(e, 1.0);
    }
    handled(true)
}

#[cfg(test)]
#[path = "archives_tests.rs"]
mod tests;
