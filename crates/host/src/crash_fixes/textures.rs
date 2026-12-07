//! The crash and leak fixes of the texture list (`BSTexturePalette`, [`super`]).
//!
//! Written from the exe's own palette code (FalloutNV.exe 1.4.0.525, `00a61670`, `00a61890`,
//! `00a61cd0`, `00a61f30`, `0043c4c0`) and a play log of the stop it causes.

use super::Part;
use engine::prelude::*;
pub use engine::units::nimain::bstexturepalette::TEX_MAP_REMOVE;
use engine::units::nimain::bstexturepalette::{bs_tex_map_remove_with_its_entries, BSTexMap};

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
