//! Screen fades cover wide screens (`NV_FADER_COVER`), a fix of the `fixes` preset
//! ([`crate::fixes`]): **not 1:1 with FalloutNV.exe**; in the `vanilla` preset nothing here runs.
//!
//! **What the original does.** The fades to and from black (after a load, through a door) are the
//! `FaderManager`'s quads, as wide and high as the screen in pixels (`CreateFader`, `00700960`),
//! under the two roots `FaderManager::AddRoot` (`007006c0`) hangs in the interface's scene graph.
//! That graph's camera is orthographic, 960 units high (`0106f2dc`) and as wide as the screen's
//! shape makes it (`InterfaceManager::CreateSceneGraph`). `AddRoot` scales each root by 4/3 at
//! any shape but 4:3 and by `1280 / width`, which fits the quad to the view at 4:3 and 16:9 only.
//! On a wider screen the quad falls short of both edges: at 3440x1440 it covers the middle 74.4%
//! of the view, so each fade shows as a black box over the scene and the HUD.
//!
//! **What this does.** Registered over `007006c0`: the translation runs as it is, then the root it
//! made is scaled up to `960 / screen height` when its own scale is smaller, which makes the quad
//! exactly as high as the view and, the view having the screen's shape, as wide. At 4:3 and 16:9
//! that is the original's scale, and on screens narrower than 16:9 the original's larger quad is
//! kept, so only screens wider than 16:9 change.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_interface::fadermanager::{fader_manager_add_root, FaderManager};

/// `FaderManager::AddRoot` (Xbox PDB).
pub const ADD_ROOT: u32 = 0x0070_06c0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "screen fades cover wide screens",
    env: "NV_FADER_COVER",
    addresses: &[ADD_ROOT],
    summary: "the fades to and from black (loads and doors) cover the whole screen on screens wider than 16:9, instead of a black box in the middle",
    install,
};

const SCREEN_HEIGHT: u32 = 0x004d_c200;
const INTERFACE_VIEW_HEIGHT: u32 = 0x0106_f2dc;
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SCALE: u32 = 0x64;

/// Registers the row at [`ADD_ROOT`].
pub fn install(e: &mut Engine) {
    let (at, f) = engine::entry!(
        0x0070_06c0,
        add_root_covering_the_view(Ptr<FaderManager>, Ptr, f32, bool)
    );
    e.register(at, f);
}

fn add_root_covering_the_view(
    e: &mut Engine,
    this: Ptr<FaderManager>,
    graph: Ptr,
    distance: f32,
    below_menus: bool,
) {
    fader_manager_add_root(e, this, graph, distance, below_menus);
    let root = if below_menus {
        e.get(this, FaderManager::pRootBelowMenus)
    } else {
        e.get(this, FaderManager::pRootAboveMenus)
    }
    .addr();
    let height = e.call(SCREEN_HEIGHT, &args![]).i32() as f32;
    let covering = e.global::<f32>(INTERFACE_VIEW_HEIGHT) / height;
    if covering > e.mem.f32(root + NODE_SCALE) {
        e.call(NODE_SET_SCALE, &args![root, covering]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWENTY: u32 = 0x0102_fc70;
    const THREE_QUARTERS: u32 = 0x0101_de30;
    const WIDE_WIDTH: u32 = 0x0106_e960;
    const FOUR_THIRDS: u32 = 0x0106_e968;
    const SCREEN_WIDTH: u32 = 0x004d_c1f0;
    const FORCES_UNIT_SCALE: u32 = 0x004d_e070;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
    const LIGHT_CONSTRUCT: u32 = 0x00a7_5c20;
    const NODE_VTABLE: u32 = 0x0600_0000;
    const ATTACH: u32 = 0x0600_0400;

    fn root_scales(row: bool, width: u32, height: u32) -> [f32; 2] {
        let mut e = Engine::new();
        for page in [
            0x0101_d000,
            0x0102_f000,
            0x0106_e000,
            0x0106_f000,
            NODE_VTABLE,
        ] {
            e.map(page, 0x1000);
        }
        e.set_global(TWENTY, 20.0f64);
        e.set_global(THREE_QUARTERS, 0.75f64);
        e.set_global(WIDE_WIDTH, 1280.0f64);
        e.set_global(FOUR_THIRDS, 1.333_333_4f32);
        e.set_global(INTERFACE_VIEW_HEIGHT, 960.0f32);
        e.put_vtable(NODE_VTABLE, &[0u32; 60]);
        e.mem.set_u32(NODE_VTABLE + 0xdc, ATTACH);
        for addr in [
            0x0040_4eb0,
            0x0040_4ee0,
            0x0043_8170,
            0x0043_81b0,
            0x00a5_b950,
            0x004b_c280,
            0x00a8_9af0,
            0x0044_0460,
            ATTACH,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        for addr in [NODE_CONSTRUCT, LIGHT_CONSTRUCT] {
            e.register(addr, |e, a| {
                e.mem.set_u32(a[0], NODE_VTABLE);
                a[0].into_ret()
            });
        }
        e.register(NODE_SET_SCALE, |e, a| {
            e.mem.set_u32(a[0] + NODE_SCALE, a[1]);
            Ret::default()
        });
        e.register_double(SCREEN_WIDTH, move |_, _| width.into_ret());
        e.register_double(SCREEN_HEIGHT, move |_, _| height.into_ret());
        e.register(FORCES_UNIT_SCALE, |_, _| 0u32.into_ret());
        if row {
            install(&mut e);
        } else {
            let (at, f) = engine::entry!(
                0x0070_06c0,
                fader_manager_add_root(Ptr<FaderManager>, Ptr, f32, bool)
            );
            e.register(at, f);
        }
        let manager: Ptr<FaderManager> = e.new_object();
        let graph = e.mem.alloc(0x20);
        e.mem.set_u32(graph, NODE_VTABLE);
        for below_menus in [true, false] {
            e.call(ADD_ROOT, &args![manager, graph, 100.0f32, below_menus]);
        }
        [FaderManager::pRootBelowMenus, FaderManager::pRootAboveMenus].map(|field| {
            let root = e.get(manager, field).addr();
            e.mem.f32(root + NODE_SCALE)
        })
    }

    #[test]
    fn without_the_row_the_fade_falls_short_of_an_ultrawide_screen() {
        let scale = (1280.0f64 / 3440.0 * 1.333_333_4f32 as f64) as f32;
        assert_eq!(root_scales(false, 3440, 1440), [scale; 2]);
        assert!(1440.0 * scale < 960.0);
    }

    #[test]
    fn with_the_row_the_fade_covers_an_ultrawide_screen() {
        for (width, height) in [(3440, 1440), (2560, 1080), (5120, 1440)] {
            let scale = 960.0 / height as f32;
            assert_eq!(root_scales(true, width, height), [scale; 2]);
        }
    }

    #[test]
    fn screens_up_to_sixteen_by_nine_keep_the_original_scale() {
        for (width, height) in [
            (1280, 960),
            (1600, 1200),
            (1920, 1080),
            (1920, 1200),
            (1280, 1024),
        ] {
            assert_eq!(
                root_scales(true, width, height),
                root_scales(false, width, height)
            );
        }
    }

    #[test]
    fn the_rows_name_and_address() {
        assert_eq!(FIX.addresses, &[ADD_ROOT]);
        assert_eq!(FIX.env, "NV_FADER_COVER");
    }
}
