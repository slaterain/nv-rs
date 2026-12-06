//! `BSTreeManager` and the tree settings.

use super::*;
use engine_typed::scene::tree_manager;

/// The float settings' objects; a setting's value is at `+4`.
const NEAR_DISTANCE_BASE: u32 = 0x011d_5d64;
const FAR_DISTANCE_BASE: u32 = 0x011d_5d74;
const LOD_MULTIPLIER: u32 = 0x011f_9158;
const TREE_SIZE_CONVERSION: u32 = 0x011d_5d30;

/// A function of the four settings, each a float of the case.
fn of_the_settings(entry: (u32, AbiFn)) {
    Diff::new(entry)
        .trees()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            for (i, setting) in [
                NEAR_DISTANCE_BASE,
                FAR_DISTANCE_BASE,
                LOD_MULTIPLIER,
                TREE_SIZE_CONVERSION,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_u32(setting + 4, case.f32(i).to_bits());
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_distances() {
    of_the_settings(entry!(0x0066_5570, tree_manager::near_distance() -> f32));
    of_the_settings(entry!(0x0066_55a0, tree_manager::near_distance_base() -> f32));
    of_the_settings(entry!(0x0066_55c0, tree_manager::far_distance() -> f32));
    of_the_settings(entry!(0x0066_55f0, tree_manager::far_distance_base() -> f32));
    of_the_settings(entry!(0x0066_b0b0, tree_manager::tree_size_conversion() -> f32));
}
