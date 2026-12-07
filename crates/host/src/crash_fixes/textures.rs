//! The crash and leak fixes of the texture list (`BSTexturePalette`, [`super`]).
//!
//! Written from the exe's own palette code (FalloutNV.exe 1.4.0.525, `00a61670`, `00a61890`,
//! `00a61a60`, `00a61cd0`, `00a61f30`, `0043c4c0`) and a play log of the stop it causes.

use super::Part;
use engine::prelude::*;
use engine::units::nimain::bstexturepalette::{
    bs_tex_map_remove_with_its_entries, fn_00a61a60_locked, BSEntryMap, BSTexMap,
};
pub use engine::units::nimain::bstexturepalette::{ENTRY_MAP_FIND, TEX_MAP_REMOVE};

/// A purged texture's entry left behind by the file-entry index.
///
/// The texture list keeps each texture in a slot of its size class and, beside it, an index from
/// a file entry to the slot. When two loading threads load one file at once, two slots carry its
/// file entry. Removing a slot (the purge, `RemoveTexture`) takes the index's first entry for the
/// file entry (`00a61670`), which can be the other slot's, and the removed slot is freed with its
/// own entry still in the index; the next load of that file by its file entry (`0043c4c0`, a
/// queued texture) takes the destroyed texture, and the game frees it again when the load is
/// done. With the part, `BSTexMap::Remove` (`00a61890`, which frees every slot that leaves the
/// list while the index is in use) first drops any entry still on the slot it frees
/// (`bs_tex_map_remove_with_its_entries`).
pub const TEXTURE_ENTRIES: Part = Part {
    name: "texture list stale entries",
    env: "NV_CRASH_FIX_TEXTURE_ENTRIES",
    addresses: &[TEX_MAP_REMOVE],
    summary: "a texture the game drops from its texture list after a loading screen no longer leaves a lookup pointing at it, so a texture two loading threads loaded at once is no longer freed twice (the game stopped after the loading screen)",
    install: install_texture_entries,
};

fn install_texture_entries(e: &mut Engine) {
    let (at, f) = entry!(
        0x00a6_1890,
        bs_tex_map_remove_with_its_entries(Ptr<BSTexMap>, u32)
    );
    debug_assert_eq!(at, TEX_MAP_REMOVE);
    e.register(at, f);
}

/// A texture found by its file entry while a purge frees it.
///
/// The lookup by file entry (`0043c4c0`, from `QueuedTexture::Run` and
/// `ModelLoader::QueueTexture_ov2`, through `00a61a60`) takes no lock, while the purge removes,
/// under the texture list's lock, each texture only the list holds. A loading thread can read a
/// slot, the purge on another thread then frees the slot and its texture, and the loading thread
/// takes a reference on the destroyed texture and frees it again when its load is done. With the
/// part the lookup and its reference are made under the list's lock (`fn_00a61a60_locked`), so a
/// texture a lookup found counts that reference before any purge can test it.
pub const TEXTURE_LOOKUPS: Part = Part {
    name: "texture lookups locked",
    env: "NV_CRASH_FIX_TEXTURE_LOOKUPS",
    addresses: &[ENTRY_MAP_FIND],
    summary: "a loading thread that finds a texture in the texture list while the game drops unused textures no longer takes one that is being destroyed (the game could stop after a loading screen)",
    install: install_texture_lookups,
};

fn install_texture_lookups(e: &mut Engine) {
    let (at, f) = entry!(
        0x00a6_1a60,
        fn_00a61a60_locked(Ptr<BSEntryMap>, u32, u32, u32) -> bool
    );
    debug_assert_eq!(at, ENTRY_MAP_FIND);
    e.register(at, f);
}
