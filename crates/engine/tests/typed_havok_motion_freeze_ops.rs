//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkswepttransformutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{motion_freeze_ops, HAVOK};

    #[test]
    fn hk_swept_transform_util_freeze_motion_state() {
        Diff::new(entry!(
            0x00cf_1d50,
            motion_freeze_ops::hkswepttransformutil::hk_swept_transform_util_freeze_motion_state(
                f32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0109_24a8, 0.0f64);
            e.set_global(0x0101_de30, 1.0f64);
            e.set_global(0x0101_1588, 0.5f64);
            e.set_global(0x0101_6ff0, 1.5f64);
            e.set_global(0x0101_2070, 1.0f64);
            e.set_global(0x0101_6248, 0.5f32);
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_7718, 3.0f32);
            for lane in 0..4u32 {
                e.set_global(0x010e_c7f0 + 4 * lane, 1.0f32);
            }
            let state = e.mem.alloc(0xb0);
            e.mem.set_f32(state + 0x40, 4.0);
            e.mem.set_f32(state + 0x50, 8.0);
            e.mem.set_f32(state + 0x4c, 1.0);
            e.mem.set_f32(state + 0x5c, 0.25);
            e.mem.set_f32(state + 0x6c, 1.0);
            e.mem.set_f32(state + 0x70, 1.0);
            args![2.0f32, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
