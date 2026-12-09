//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCollisionFilter`: the layer pair and multi-layer setters, `InitFlags`, `GetDebugColor`,
//! the longest `isCollisionEnabled` entry and the viewer strings, each native version against
//! its translation on the same memory and inputs.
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

mod collision_filter {
    use super::*;
    use engine_typed::havok::collision_filter as cf;

    const IS_COLLISION_ENABLED: u32 = 0x00c8_4740;
    const FORMAT: u32 = 0x0040_6d00;
    const VIEWER_STRING_OF_TEXT: u32 = 0x00a7_d5e0;
    const VIEWER_STRING_OF_BOOL: u32 = 0x00a7_d370;
    const VIEWER_STRING_OF_INT: u32 = 0x00a7_d510;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const LAYER_NAMES: u32 = 0x011b_0810;
    const PART_NAMES: u32 = 0x011b_08c0;
    const DEFAULT_DEBUG_COLOR: u32 = 0x011a_9b7c;
    const MEMSET: u32 = 0x00ec_61c0;
    const SHIFT_LEFT_64: u32 = 0x00ec_7810;
    const LAYER_FLAGS: u32 = 0x0126_7f20;
    const PART_FLAGS: u32 = 0x0126_8078;
    const LAYER_GROUPS: u32 = 0x0126_7e70;
    const FILTER_HAS_BIPED_PARTS: u32 = 0x0062_4070;

    /// `__allshl(1, shift)` for the layer bit.
    fn shift_left(e: &mut Engine) {
        e.register(SHIFT_LEFT_64, |_, a| {
            let value = u64::from(a[0]) | (u64::from(a[1]) << 32);
            let shifted = value << a[2];
            Ret {
                eax: shifted as u32,
                edx: (shifted >> 32) as u32,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn pair_collision_sets_or_clears_both_masks() {
        Diff::new(entry!(0x00c8_27f0, cf::fn_00c827f0(u32, u32, u8)))
            .family(&engine_typed::havok::HAVOK)
            .inputs(&[
                Input::Of(&[1u32, 2, 3]),
                Input::Of(&[2u32, 3]),
                Input::Of(&[0u32, 1]),
            ])
            .setup(|e, c| {
                shift_left(e);
                e.map(LAYER_FLAGS, 0x158);
                for word in 0..0x158 / 4 {
                    e.mem.set_u32(LAYER_FLAGS + 4 * word, 0x1111_2222 + word);
                }
                vec![c.word(0), c.word(1), c.word(2)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn multi_layer_collision_stores_the_mask_and_sets_the_layer_bit() {
        Diff::new(entry!(
            0x00c8_2870,
            cf::bhk_collision_filter_set_multi_layer_collision(u32, u32, u32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Of(&[0u32, 1, 2]),
            Input::Of(&[0u32, 0x0000_0004]),
            Input::Of(&[0u32, 0x0000_1000]),
        ])
        .setup(|e, c| {
            shift_left(e);
            e.map(LAYER_FLAGS, 0x158);
            for word in 0..0x158 / 4 {
                e.mem.set_u32(LAYER_FLAGS + 4 * word, 0x1111_2222 + word);
            }
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_flags_fills_the_tables_and_clears_the_pairs() {
        Diff::new(entry!(0x00c8_28f0, cf::bhk_collision_filter_init_flags()))
            .family(&engine_typed::havok::HAVOK)
            .max_calls(4000)
            .setup(|e, _| {
                shift_left(e);
                e.register(MEMSET, |e, a| {
                    for byte in 0..a[2] {
                        e.mem.set_u8(a[0] + byte, a[1] as u8);
                    }
                    Ret::default()
                });
                e.map(LAYER_FLAGS, 0x158);
                e.map(PART_FLAGS, 0x80);
                e.map(LAYER_GROUPS, 0xac);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn debug_color_writes_the_layer_color_or_the_default() {
        Diff::new(entry!(
            0x00c8_4470,
            cf::bhk_collision_filter_get_debug_color(u32, Ptr) -> Ptr
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[
            Input::Of(&[1u32, 2, 4, 8, 13, 24, 30, 31, 0x28, 0x7f]),
            Input::Word,
        ])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            for address in [
                0x0101_77e8u32,
                0x0101_9de0,
                0x0101_45a8,
                0x0101_6264,
                0x0101_8238,
                0x0101_8180,
                0x0101_e2bc,
                0x010c_5818,
                0x010c_5814,
                0x010c_5810,
                0x0103_0ff0,
                0x010c_580c,
                0x010c_5808,
                0x010c_5804,
                0x010c_5800,
                0x0108_aff0,
                0x010c_57fc,
                0x010c_57f8,
                0x010c_57f4,
                0x0108_da38,
                0x0104_e2b8,
                0x010c_57f0,
                0x0102_05fc,
                0x010c_57ec,
                0x010c_57e8,
                0x0102_d92c,
            ] {
                e.mem.set_u32(address, 0x7fc0_0000 + address);
            }
            let color = e.mem.alloc(0x10);
            vec![c.word(0), color]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn longest_is_collision_enabled_entry_compares_the_body_roots() {
        Diff::new(entry!(
            0x00c8_4960,
            cf::fn_00c84960(Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32, u32) -> Ptr
        ))
        .family(&engine_typed::havok::HAVOK)
        .ignore_calls(&[SHIFT_LEFT_64])
        .inputs(&[
            Input::Word,
            Input::Of(&[
                0x0000_0806u32,
                0x0001_0806,
                0x0000_8008,
                0x0000_4010,
                0x0000_0809,
            ]),
            Input::Of(&[0x0000_0806u32, 0x0002_0806, 0x0000_8008]),
        ])
        .setup(|e, c| {
            shift_left(e);
            e.map(LAYER_FLAGS, 0x158);
            e.map(PART_FLAGS, 0x80);
            for word in 0..0x158 / 4 {
                e.mem.set_u32(LAYER_FLAGS + 4 * word, 0xffff_ffff);
            }
            for word in 0..0x80 / 4 {
                e.mem.set_u32(PART_FLAGS + 4 * word, 0xffff_ffff);
            }
            // The two bodies' parent chains end at the two roots.
            let root_a = e.mem.alloc(0x20);
            let root_b = e.mem.alloc(0x20);
            e.mem.set_u32(root_a + 0x1c, c.word(1));
            e.mem.set_u32(root_b + 0x1c, c.word(2));
            let body_a = e.mem.alloc(0x20);
            let body_b = e.mem.alloc(0x20);
            e.mem.set_u32(body_a + 0xc, root_a);
            e.mem.set_u32(body_b + 0xc, root_b);
            let out = e.mem.alloc(4);
            vec![0, out, 0, body_a, body_b, 0, 0, 0, 0]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_name_every_field() {
        Diff::new(entry!(
            0x00c8_49b0,
            cf::c_filter_get_viewer_strings(Ptr, Ptr)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2, 3])])
        .setup(|e, c| {
            e.map(LAYER_NAMES, 0x100);
            e.map(PART_NAMES, 0x100);
            for word in 0..0x40 {
                e.mem.set_u32(LAYER_NAMES + 4 * word, 0x7000 + word);
                e.mem.set_u32(PART_NAMES + 4 * word, 0x7100 + word);
            }
            let info = [0x1234_0801u32, 0x0000_8028, 0x0000_401d, 0x0000_0837][c.word(0) as usize];
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, info);
            let strings = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x100);
            e.mem.set_u32(strings + 4, base);
            e.mem.set_u16(strings + 8, 8);
            e.mem.set_u16(strings + 0xa, 0);
            e.mem.set_u16(strings + 0xe, 4);
            e.register(FORMAT, nothing);
            e.register(VIEWER_STRING_OF_TEXT, |_, a| answer(a[0]));
            e.register(VIEWER_STRING_OF_BOOL, |_, a| answer(a[0]));
            e.register(VIEWER_STRING_OF_INT, |_, a| answer(a[0]));
            e.register(STRING_ARRAY_SET_SIZE, nothing);
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}
