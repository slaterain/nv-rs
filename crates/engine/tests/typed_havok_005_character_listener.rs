//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCharacterListener`: the two deleting destructors, the constructor, the contact point
//! callbacks, the support-height update and the interaction callback, each native version
//! against its translation on the same memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

mod character_listener {
    use super::*;
    use engine_typed::havok::character_listener as cl;

    const HEAP_FREE: u32 = 0x00aa_4060;
    const UNSET_HEIGHT: u32 = 0x0102_efc4;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const REFERENCE_VELOCITY: u32 = 0x0126_7e30;
    const ABS_MASK: u32 = 0x0101_7d10;
    const VELOCITY_TOLERANCE: u32 = 0x0101_3ea4;
    const ZERO: u32 = 0x0101_1d78;
    const THREE: u32 = 0x0101_7718;
    const HALF: u32 = 0x0101_6248;
    const UNSET_POINT: u32 = 0x011f_426c;
    const GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
    const PROXY_SET_LINEAR_VELOCITY: u32 = 0x0092_6980;
    const CRT_00EC9F70: u32 = 0x00ec_9f70;
    const CRT_00ECA0A0: u32 = 0x00ec_a0a0;

    fn listener(e: &mut Engine) -> u32 {
        e.mem.alloc(0x70)
    }

    fn lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    #[test]
    fn proxy_listener_deleting_destructor_frees_with_bit_0() {
        Diff::new(entry!(
            0x00c6_c770,
            cl::hkp_character_proxy_listener_scalar_deleting_destructor(
                Ptr<cl::BhkCharacterListener>,
                u8,
            ) -> Ptr<
                cl::BhkCharacterListener,
            >
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 0x101])])
        .setup(|e, c| {
            e.register(HEAP_FREE, nothing);
            vec![listener(e), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_frees_the_aligned_block() {
        Diff::new(entry!(
            0x00c6_cb70,
            cl::bhk_character_listener_scalar_deleting_destructor(
                Ptr<cl::BhkCharacterListener>,
                u8,
            )
                -> Ptr<cl::BhkCharacterListener>
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            e.register(HEAP_FREE, nothing);
            let this = listener(e);
            e.mem.set_u8(this - 1, 0xc);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_sets_the_slope_and_cast_depth() {
        Diff::new(entry!(
            0x00c6_c7a0,
            cl::bhk_character_listener_ctor(
                Ptr<cl::BhkCharacterListener>,
                u32,
                f32,
                f32,
            ) -> Ptr<cl::BhkCharacterListener>
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Word,
            Input::Of(&[0x3f00_0000u32, 0x4000_0000]),
            Input::Of(&[0x4120_0000u32, 0xbf80_0000]),
        ])
        .setup(|e, c| {
            e.map(UNSET_HEIGHT, 4);
            e.mem.set_u32(UNSET_HEIGHT, 0x0080_0000);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.register_double(CRT_00EC9F70, |_, a| Ret {
                st0: f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0])) * 0.5,
                ..Ret::default()
            });
            e.register_double(CRT_00ECA0A0, |_, _| Ret {
                st0: 4.0,
                ..Ret::default()
            });
            let up = e.mem.alloc(0x10);
            lanes(e, up, [0.0, 1.0, 0.0, 0.0]);
            let this = listener(e);
            e.mem.set_u32(this + 0x6c, 9);
            vec![this, up, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn contact_added_counts_the_layer_and_stops_a_sticky_proxy() {
        Diff::new(entry!(
            0x00c6_c840,
            cl::bhk_character_listener_contact_point_added_callback(
                Ptr<cl::BhkCharacterListener>,
                u32,
                u32,
            )
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            let scenario = c.word(0);
            e.register(PROXY_SET_LINEAR_VELOCITY, nothing);
            let event = e.mem.alloc(0x60);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(event + 0x48, object);
            e.mem
                .set_u32(object + 0x1c, if scenario == 2 { 0x1f } else { 0x9e });
            let this = listener(e);
            e.mem.set_u8(this + 0x69, u8::from(scenario == 1));
            e.mem.set_u32(this + 0x6c, 5);
            vec![this, 0, event]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn contact_removed_counts_down_to_zero() {
        Diff::new(entry!(
            0x00c6_c870,
            cl::bhk_character_listener_contact_point_removed_callback(
                Ptr<cl::BhkCharacterListener>,
                u32,
                u32,
            )
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            let event = e.mem.alloc(0x60);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(event + 0x48, object);
            e.mem.set_u32(object + 0x1c, 0x1e);
            let this = listener(e);
            e.mem.set_u32(this + 0x6c, c.word(0));
            vec![this, 0, event]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn support_heights_take_the_nearer_corners() {
        Diff::new(entry!(
            0x00c6_c890,
            cl::fn_00c6c890(Ptr<cl::BhkCharacterListener>, u32, u32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1])])
        .setup(|e, c| {
            e.map(UNSET_HEIGHT, 4);
            e.mem.set_u32(UNSET_HEIGHT, 0x0080_0000);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            let corners = e.mem.alloc(0x40);
            for (i, corner) in [[0.0f32, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 1.0]]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(corners + 0x10 * i as u32, corner[0]);
                e.mem.set_f32(corners + 0x10 * i as u32 + 4, corner[1]);
                e.mem
                    .set_f32(corners + 0x10 * i as u32 + 8, 1000.0 * i as f32);
            }
            let point = e.mem.alloc(0x10);
            lanes(e, point, [1.0, 7.0, 2.0, 0.0]);
            let this = listener(e);
            for slot in 0..4u32 {
                let value = if c.word(0) == 0 || slot == 3 {
                    0x0080_0000
                } else {
                    3.0f32.to_bits()
                };
                e.mem.set_u32(this + 0x50 + 4 * slot, value);
            }
            vec![this, corners, point]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interaction_pushes_the_other_proxy_along_the_normal() {
        Diff::new(entry!(
            0x00c6_ca30,
            cl::bhk_character_listener_character_interaction_callback(u32, u32, u32, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2, 3])])
        .setup(|e, c| {
            let scenario = c.word(0);
            for (address, words) in [
                (REFERENCE_VELOCITY, [0.0f32; 4]),
                (ABS_MASK, [f32::from_bits(0x7fff_ffff); 4]),
            ] {
                e.map(address, 0x10);
                lanes(e, address, words);
            }
            e.map(VELOCITY_TOLERANCE, 4);
            e.set_global(VELOCITY_TOLERANCE, 0.01f32);
            for (address, value) in [(ZERO, 0.0f32), (THREE, 3.0), (HALF, 0.5)] {
                e.map(address, 4);
                e.set_global(address, value);
            }
            e.map(UNSET_POINT, 0x10);
            e.register(GET_LINEAR_VELOCITY, |_, a| answer(a[0] + 0x10));
            let proxy = e.mem.alloc(0x20);
            let other = e.mem.alloc(0x20);
            let contact = e.mem.alloc(0x20);
            lanes(e, proxy + 0x10, [2.0, 3.0, 4.0, 5.0]);
            lanes(e, other + 0x10, [1.0; 4]);
            match scenario {
                0 => lanes(e, contact + 0x10, [3.0, 4.0, 9.0, 2.0]),
                1 => {
                    // Within the tolerance in x, y and z: resting.
                    lanes(e, proxy + 0x10, [0.005, 0.005, 0.005, 9.0]);
                    lanes(e, contact + 0x10, [3.0, 4.0, 9.0, 2.0]);
                }
                2 => {
                    lanes(e, proxy + 0x10, [f32::NAN, 3.0, 4.0, 5.0]);
                    lanes(e, contact + 0x10, [3.0, 4.0, 9.0, 2.0]);
                }
                _ => {
                    // A zero normal: the refined estimate is masked to 0.
                    lanes(e, contact + 0x10, [0.0, 0.0, 9.0, 2.0]);
                }
            }
            vec![0, proxy, other, contact]
        })
        .run()
        .assert_same();
    }
}
