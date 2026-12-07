//! Tests of the land remapping at its seams, as the land loaders' translations ask them, and of
//! its reload and reset (5.28's `LandRemapping.cpp`).

use super::*;
use crate::systems::test_forms::*;
use nvse::plugins::msg;

const LAND_ID: u32 = 0x0001_2345;
const WORLD_ID: u32 = 0x0000_003c;

/// Every seam of the land remapping.
fn every_site() -> Vec<u32> {
    let mut all: Vec<u32> = IS_REMAPPED_SITES.iter().map(|s| s.addr()).collect();
    all.extend([WORLD_SITE.addr(), Y_SITE.addr(), X_SITE.addr()]);
    all
}

/// A world space (type 0x41) with id `id`.
fn world(e: &mut Engine, id: u32) -> u32 {
    let vtable = class(e, false, false);
    form(e, vtable, 0x41, id)
}

/// The cell coordinates pack as `TESObjectCELL::GetCoord` packs them: X in the high half, Y in
/// the low, each read back with its sign.
#[test]
fn a_remap_packs_its_coordinates() {
    let d = LandData::new(WORLD_ID, -2, -3);
    assert_eq!(d.coords, 0xfffe_fffd);
    assert_eq!((d.x(), d.y()), (-2, -3));
    let d = LandData::new(WORLD_ID, 7, 0x7fff);
    assert_eq!(d.coords, 0x0007_7fff);
    assert_eq!((d.x(), d.y()), (7, 0x7fff));
}

/// Not installed: no seam has a handler (every one runs the exe's path), there is no map to
/// remap into, and a new game reloads nothing.
#[test]
fn not_installed_no_land_seam_answers() {
    let (mut e, _) = engine(false);
    let calls = land_game(&mut e);
    for at in every_site() {
        assert!(e.site_owners(at).is_empty(), "{at:08x}");
        assert_eq!(e.site(at, &[0x1000]), None, "{at:08x}");
    }
    let w = world(&mut e, WORLD_ID);
    remap(&mut e, LAND_ID, w, 1, 2);
    assert_eq!(get(&e, LAND_ID), None);
    assert!(!has_data_to_save(&e));
    crate::systems::on_message(&mut e, msg::NEW_GAME);
    assert!(calls.borrow().is_empty());
}

/// Installed: each seam is JohnnyGuitar's.
#[test]
fn installed_every_land_seam_is_johnnyguitars() {
    let (e, _) = engine(true);
    for at in every_site() {
        assert_eq!(
            e.site_owners(at),
            vec![engine_core::extend::Owner::JohnnyGuitar],
            "{at:08x}"
        );
    }
}

/// A land not remapped: every seam lets the loader's own call answer. Remapped: it counts as one
/// of a world space's land file, at the remap's world space and cell (X and Y sign-extended); a
/// remap without a world space takes it away.
#[test]
fn the_seams_place_a_remapped_land_at_its_remap() {
    let (mut e, _) = engine(true);
    let (land, _) = new_land(&mut e, LAND_ID, 0, false);
    let w = world(&mut e, WORLD_ID);
    forms_by_id(&mut e, &[(LAND_ID, land), (WORLD_ID, w)]);
    for at in every_site() {
        assert_eq!(e.site(at, &[land]), None, "{at:08x}");
    }
    remap(&mut e, LAND_ID, w, -4, 6);
    assert_eq!(get(&e, LAND_ID), Some(LandData::new(WORLD_ID, -4, 6)));
    for slot in IS_REMAPPED_SITES {
        assert_eq!(e.site(slot.addr(), &[land]), Some(1));
    }
    assert_eq!(e.site(WORLD_SITE.addr(), &[land]), Some(w));
    assert_eq!(e.site(X_SITE.addr(), &[land]), Some(-4i32 as u32));
    assert_eq!(e.site(Y_SITE.addr(), &[land]), Some(6));
    remap(&mut e, LAND_ID, 0, 0, 0);
    assert_eq!(get(&e, LAND_ID), None);
    for at in every_site() {
        assert_eq!(e.site(at, &[land]), None, "{at:08x}");
    }
}

/// The remap's world space, when its id names no world space (another form, or none): no world
/// space (the loader then reads nothing).
#[test]
fn a_remap_to_a_form_that_is_no_world_space_answers_none() {
    let (mut e, _) = engine(true);
    let (land, _) = new_land(&mut e, LAND_ID, 0, false);
    let w = world(&mut e, WORLD_ID);
    let vtable = class(&mut e, false, false);
    let other = form(&mut e, vtable, 0x2a, 0x0000_0777);
    remap(&mut e, LAND_ID, other, 1, 1);
    forms_by_id(&mut e, &[(0x0000_0777, other), (WORLD_ID, w)]);
    assert_eq!(e.site(WORLD_SITE.addr(), &[land]), Some(0));
    remap(&mut e, LAND_ID, w, 1, 1);
    forms_by_id(&mut e, &[]);
    assert_eq!(e.site(WORLD_SITE.addr(), &[land]), Some(0));
}

/// A reload: the land's tall grass, each quadrant node's texture percent data and decal node,
/// the cell's MOPP and the vertices taken down; then the vertices loaded, the meshes attached, the
/// cell's MOPP set up and the grass around the camera updated (`UpdateGrass` with the camera's
/// position, the unit Y direction and 1 by value). Without `load`, only the taking down.
#[test]
fn a_reload_takes_the_model_down_and_builds_it_again() {
    let (mut e, _) = engine(true);
    let calls = land_game(&mut e);
    let cell = e.mem.alloc(0x40);
    let (land, node) = new_land(&mut e, LAND_ID, cell, true);
    reload_model(&mut e, land, true);
    assert_eq!(*calls.borrow(), reload_calls(&e, land, node, cell));
    calls.borrow_mut().clear();
    reload_model(&mut e, land, false);
    assert_eq!(*calls.borrow(), reload_calls(&e, land, node, cell)[..9]);
    // No loaded data, no cell, vertices that do not load: the grass, the vertices, the camera.
    calls.borrow_mut().clear();
    let (bare, _) = new_land(&mut e, LAND_ID + 1, 0, false);
    e.register(LAND_LOAD, |_, _| Ret::default());
    reload_model(&mut e, bare, true);
    let called: Vec<u32> = calls.borrow().iter().map(|c| c.0).collect();
    assert_eq!(
        called,
        vec![
            LAND_GET_DATA_X,
            LAND_GET_DATA_Y,
            GRASS_REMOVE,
            LAND_UNLOAD,
            ROOT_CAMERA,
            UPDATE_GRASS
        ]
    );
}

/// A new game (and a load about to start) takes every remap away and reloads the remapped lands
/// that have loaded data, at their own place (the map already cleared when they reload).
#[test]
fn a_new_game_takes_the_remaps_away_and_reloads_the_loaded_lands() {
    let (mut e, _) = engine(true);
    let calls = land_game(&mut e);
    let cell = e.mem.alloc(0x40);
    let (loaded, node) = new_land(&mut e, LAND_ID, cell, true);
    let (unloaded, _) = new_land(&mut e, LAND_ID + 1, cell, false);
    let w = world(&mut e, WORLD_ID);
    forms_by_id(
        &mut e,
        &[(LAND_ID, loaded), (LAND_ID + 1, unloaded), (WORLD_ID, w)],
    );
    remap(&mut e, LAND_ID, w, 1, 2);
    remap(&mut e, LAND_ID + 1, w, 3, 4);
    // A remapped id whose form is gone.
    remap(&mut e, 0x0005_0000, w, 5, 6);
    assert!(has_data_to_save(&e));
    crate::systems::on_message(&mut e, msg::PRE_LOAD_GAME);
    assert!(!has_data_to_save(&e));
    assert_eq!(*calls.borrow(), reload_calls(&e, loaded, node, cell));
    assert_eq!(e.site(IS_REMAPPED_SITES[0].addr(), &[loaded]), None);
}
