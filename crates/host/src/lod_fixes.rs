//! Every shape of an object LOD block drawn (`NV_LOD_FIXES_INSTALLED`, off in every preset,
//! [`crate::fixes::OFF_IN_EVERY_PRESET`]): **not 1:1 with FalloutNV.exe**; without the row nothing
//! here runs. LOD Fixes and Improvements' idea (by WallSoGB, LGPL-2.1; none of its code: built
//! from the exe's two functions below and the plugin's public description, "it can contain
//! multiple shader properties, geometries").
//!
//! **What the original does.** An object LOD block's file is a node whose children are its
//! shapes; the load task keeps the node and its first child as the block's mesh
//! (`BGSDistantObjectBlockLoadTask::Run`, `006f71e0`, its `0045bc00(node, 0)`). Only the mesh is
//! prepared (`006f66e0`: its LOD alpha property, its shader property's flags and clone, its
//! shader, its updates, handed to the renderer) and only the mesh's segments are shown and
//! hidden over the loaded cells (`BGSTerrainNode::UpdateBlockVisibility`, `006fee90`). A shape
//! without a shader is never drawn, so of a block with several shapes (generated LOD has one per
//! texture atlas) only the first appears.
//!
//! **What this does.** It takes two seams (`engine_core::extend::SITES`): at `006f67d7`, the start
//! of `006f66e0`'s mesh part, the block's other shapes (its node's other children that are
//! geometry) are prepared as the mesh is, before it; at `006feeea` in `006fee90`, after the mesh's
//! shape is asked for, the other shapes' segments are shown and hidden as the mesh's are, after it.
//! Both the translation and the native `distant_terrain` family keep the seams, so the row works
//! with `NV_TYPED` on or off. A block with one shape draws as before.

use crate::fixes::Fix;
use engine::prelude::*;
use engine_core::extend::{Owner, SiteSlot};

/// The row's variable, also its owner name in the seam table.
const ENV: &str = "NV_LOD_FIXES_INSTALLED";

/// The seams: the block's prepare (`006f66e0`) and its node's visibility update (`006fee90`).
const SEAMS: [SiteSlot; 2] = [
    SiteSlot::new(Owner::Row(ENV), 0x006f_67d7),
    SiteSlot::new(Owner::Row(ENV), 0x006f_eeea),
];

pub const FIX: Fix = Fix {
    name: "LOD Fixes and Improvements built in (for testing)",
    env: ENV,
    addresses: &[],
    summary: "for testing, off in every preset: every shape of a distant object LOD block gets its shader and its segments, as with LOD Fixes and Improvements, so generated LOD with a shape for each texture atlas draws whole",
    install,
};

fn install(e: &mut Engine) {
    for seam in SEAMS {
        e.on_site(seam, every_shape);
    }
}

/// Takes the seam: the block's other shapes too.
fn every_shape(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixes::{install as install_fixes, Choice};

    /// The row takes both seams, its own alone; with the fixes preset alone, neither has a
    /// handler.
    #[test]
    fn the_row_takes_both_seams() {
        let mut e = Engine::new();
        (FIX.install)(&mut e);
        for seam in SEAMS.map(SiteSlot::addr) {
            assert_eq!(e.site_owners(seam), [Owner::Row(ENV)], "{seam:08x}");
            assert_eq!(e.site(seam, &[0, 0, 0]), Some(1));
        }
        let mut e = Engine::new();
        install_fixes(&mut e, &Choice::from_parts(None, |_| None).unwrap());
        for seam in SEAMS.map(SiteSlot::addr) {
            assert!(e.site_owners(seam).is_empty(), "{seam:08x}");
        }
    }
}
