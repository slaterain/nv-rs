//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), the commands that read files or play them
//! by path, by topic in its submodules. A script's path reaches no file but through the game's
//! own file access or the mods' files seam, after the one check in [`paths`].

pub mod archives;
pub mod bitmap;
pub mod hash;
pub mod paths;
pub mod sounds;
pub mod textures;

#[cfg(test)]
mod test_files;
