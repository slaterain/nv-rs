//! The one check on a path a mod's script gives the file commands before the game opens it
//! ([`confined`]): the textures' `FileFinder::GetFile`, `PlaySoundFile`'s media player and
//! `PlaySoundFromPath`'s audio open what they are given relative to the game's folder (or its
//! `Data`), and nothing in the game keeps such a path inside it. JohnnyGuitar passes the script's
//! text on as it is; the port refuses, as the mods' files seam (`engine_core::mod_files`) refuses
//! a name, a path that could leave that folder or name a device, and the command then answers as
//! for a file that is not there. The commands that read a file whole (`MD5File`, `SHA1File`,
//! `GetPixelFromBMP`) go through that seam instead, which refuses the same names itself
//! ([`game_folder_file`]).

use engine_core::prelude::*;

/// `MAX_PATH`: the commands' path buffers.
pub(crate) const MAX_PATH: usize = 260;

/// The bytes of the file `path` names in the game's folder, as JohnnyGuitar opens it: the
/// executable's path (`GetModuleFileNameA`, a `MAX_PATH` buffer) with the text after its last `\`
/// replaced by `path` (`strcpy_s` into what is left of the buffer), read through the mods' files
/// seam ([`engine_core::mod_files::read`]: what a mod wrote, else the game's own; a name that
/// leaves the game's folder or names a device is refused there and reads as missing). `None` for
/// a file that is not there or cannot be read. A `path` too long for the rest of the buffer
/// stops the port, as 5.28's `strcpy_s` (its invalid-parameter handler) stops the game; the
/// executable's folder is the game's current directory, where the game is started.
pub(crate) fn game_folder_file(e: &Engine, path: &[u8], command: &str) -> Option<Vec<u8>> {
    let folder = &e.kernel.current_directory;
    let prefix = folder.len() + usize::from(!folder.ends_with(b"\\"));
    assert!(
        path.len() < MAX_PATH.saturating_sub(prefix),
        "{command}: a path of {} bytes runs past the {MAX_PATH}-byte buffer JohnnyGuitar puts the \
         game's folder and the path in: the port stops here",
        path.len()
    );
    engine_core::mod_files::read(e, path)
}

/// Whether `path` stays inside the folder the game reads it from: no `\` or `/` at its start (the
/// root of the drive), no `:` (a drive or a file's stream), no part that names a DOS device
/// ([`engine_core::mod_files::is_device`]), no part of dots and spaces alone but `.` and `..`
/// (which Windows reads as another), and no `..` that climbs above where the path starts.
pub(crate) fn confined(path: &[u8]) -> bool {
    if path.starts_with(b"\\") || path.starts_with(b"/") || path.contains(&b':') {
        return false;
    }
    let mut depth = 0u32;
    for part in path.split(|&b| b == b'\\' || b == b'/') {
        match part {
            b"" | b"." => {}
            b".." => match depth.checked_sub(1) {
                Some(up) => depth = up,
                None => return false,
            },
            _ if part.iter().all(|&b| b == b'.' || b == b' ') => return false,
            _ if engine_core::mod_files::is_device(part) => return false,
            _ => depth += 1,
        }
    }
    true
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;
