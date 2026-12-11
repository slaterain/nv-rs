//! `TelekinesisEffect` (`magic::telekinesis_effect`) against its translation.
//!
//! What stands in: the spring pointer's helpers, the player's controls and process getters,
//! the settings, the hit effect constructor and the save buffer. The leaf family's one-word
//! getters and point helpers run as the game's, and so do this family's own functions.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, telekinesis_effect as tk};

const REFERENCE: u32 = 0x58;
const THROW: u32 = 0x5c;
const FIRST_UPDATE: u32 = 0x5d;
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const CONTROLS: u32 = 0x011d_ea0c;
const SLOT_POSITION: u32 = 0x1f4;
const POSITION_FN: u32 = 0x0ef5_0000;
const SLOT_44: u32 = 0x44;
const COPY_DATA_FN: u32 = 0x0ef5_0010;
const ACTOR_SLOT_2C_FN: u32 = 0x0ef5_0020;
const PROCESS_SLOT_FN: u32 = 0x0ef5_0030;
const HIT_C4_FN: u32 = 0x0ef5_0050;
const HIT_DELETE_FN: u32 = 0x0ef5_0060;
const NODE_FN: u32 = 0x0ef5_0070;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// The globals mapped, the player (0x700 bytes) in place, its grab object, the settings with
/// values at +4, and every non-family callee a stand-in.
fn world(e: &mut Engine) {
    for page in [
        0x011d_e000,
        0x011d_1000,
        0x0101_f000,
        0x0101_2000,
        0x0102_2000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    let player = e.mem.alloc(0x700);
    e.set_global(PLAYER, player);
    e.set_global(SAVE_LOAD_GAME, 0x4444u32);
    e.set_global(CONTROLS, 0x4500u32);
    let grab = e.mem.alloc(0x20);
    e.mem.set_u32(player + 0x634, grab);
    e.mem.set_u32(grab + 0x18, 0x4600);
    e.mem.set_u32(player + 0x644, 12.0f32.to_bits());
    for setting in [
        0x011d_17e8u32,
        0x011d_1cf4,
        0x011d_1a3c,
        0x011d_1cac,
        0x011d_1d24,
        0x011d_15e0,
        0x011d_18fc,
    ] {
        e.mem.set_f32(setting + 4, 2.0);
    }
    e.set_global::<f32>(0x0101_ffa0, 0.5);
    e.set_global::<f32>(0x0102_2958, 64.0);
    e.set_global::<f32>(0x0101_2054, -1.0);
    e.register(0x0040_3e20, |_, a| (a[0] + 4).into_ret());
    e.register(0x0070_3390, |_, _| 0u32.into_ret());
    e.register(0x0082_5c00, |_, _| 0x6800u32.into_ret());
    e.register(0x0040_3e80, |_, _| 0u32.into_ret());
    e.register(0x0058_6150, |_, _| 0u32.into_ret());
    e.register(0x0040_3ea0, |_, _| 0x21u32.into_ret());
    e.register(0x0040_3e60, |_, _| 0u32.into_ret());
    e.register(0x004a_e750, |_, a| (a[0] + 0x10).into_ret());
    e.register(0x0096_11e0, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register(0x004b_5a80, |_, a| a[0].into_ret());
    e.register(0x0087_7720, |_, _| 0x4700u32.into_ret());
    e.register(0x00a2_4660, |_, a| u32::from(a[1] == 4).into_ret());
    e.register(0x008d_6f30, |_, a| (a[0] + 0x40).into_ret());
    e.register(0x0045_43c0, |_, a| (a[0] + 0x80).into_ret());
    e.register(0x0049_5460, |_, _| 4.0f64.into_ret());
    e.register(0x0040_1170, |_, _| 0x10u32.into_ret());
    e.register(0x004b_5260, |_, _| 0x4800u32.into_ret());
    e.register(0x006f_a820, |_, _| 0x4900u32.into_ret());
    e.register(0x0043_b4f0, |_, a| (a[1] + 1).into_ret());
    e.register(0x0043_b4d0, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(0x0065_3270, |_, _| 0x5500u32.into_ret());
    e.register(0x0089_f4e0, |_, a| (a[0] + 0x100).into_ret());
    e.register(0x0045_43c0, |_, a| (a[0] + 0x80).into_ret());
    e.register(0x00ec_6f20, |_, _| Ret::default());
    quiet(
        e,
        &[
            POSITION_FN,
            COPY_DATA_FN,
            ACTOR_SLOT_2C_FN,
            PROCESS_SLOT_FN,
            0x0080_3d30,
            0x0082_bbe0,
            0x0082_c000,
            0x0082_c660,
            0x0082_c810,
            0x0080_2d90,
            0x0080_2db0,
            0x0080_2dd0,
            0x0082_cd10,
            0x0080_d930,
            0x0063_3c90,
            0x0066_b0d0,
            0x0045_cec0,
            0x0040_1000,
            0x0040_1030,
            0x0080_4210,
            0x007d_f1d0,
            0x0040_7820,
            0x0070_3390,
            0x0097_3fd0,
            0x0097_4a50,
            0x008d_f040,
            0x0085_7a10,
            0x0085_7aa0,
            0x0085_79b0,
            0x0085_79e0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0080_7ac0,
            0x0080_7790,
            0x00b4_dec0,
            0x0096_1280,
            0x0095_f930,
            0x008a_ff80,
            0x0045_8620,
            0x0043_9ef0,
            0x0043_9180,
            0x00a5_9660,
            0x0043_9f50,
            0x0045_bb20,
            0x004a_3e00,
            0x005d_bf20,
            0x0062_7920,
            0x0081_82d0,
            0x0043_0830,
            0x00aa_13e0,
            0x0081_f580,
            0x0096_0520,
        ],
    );
    let hit = e.mem.alloc(0x6c);
    let hit_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(hit_vtable, HIT_DELETE_FN);
    e.mem.set_u32(hit_vtable + 0xc4, HIT_C4_FN);
    e.mem.set_u32(hit, hit_vtable);
    e.register_double(0x00aa_13e0, move |_, _| hit.into_ret());
    e.register(HIT_C4_FN, |_, _| 1u32.into_ret());
    e.register(HIT_DELETE_FN, |_, _| Ret::default());
    e.call_log = Some(vec![]);
}

/// A telekinesis effect at a fresh block, with the world's reference at +0x58.
fn effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x60);
    let reference = e.mem.alloc(0x100);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + SLOT_POSITION, POSITION_FN);
    e.mem.set_u32(vtable + 0x1d0, NODE_FN);
    e.register(NODE_FN, |_, _| 0x5300u32.into_ret());
    e.mem.set_u32(reference, vtable);
    e.mem.set_u32(reference + 0x20, 0x5000);
    e.mem.set_u32(this + REFERENCE, reference);
    e.mem.set_u32(this + 0x28, 0x5100);
    this
}

#[test]
fn copy_data_forwards() {
    Diff::new(entry!(0x0082_a650, tk::tk_copy_data(Ptr, Ptr)))
        .family(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x60), e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
}

#[test]
fn object_word_getters() {
    Diff::new(entry!(0x0082_aee0, tk::tk_object_word_18(Ptr) -> u32))
        .family(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0x18, 0x4600);
            if c.word(0) != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aeb0, tk::tk_object_word_18_passed(Ptr) -> u32))
        .family(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn constructor_destructors_and_factory() {
    Diff::new(entry!(
        0x0082_a460,
        tk::tk_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x60);
        for i in 0..24 {
            e.mem.set_u32(this + 4 * i, 0xcccc_cccc);
        }
        let effect = e.mem.alloc(0x4c);
        vec![this, c.word(0), c.word(1), effect]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_a540, tk::tk_destroy(Ptr)))
        .family(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
    for words in [&[0u32][..], &[1], &[3]] {
        Diff::new(entry!(0x0082_a510, tk::tk_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&magic::MAGIC)
            .inputs(&[Input::Of(words)])
            .setup(|e, c| {
                world(e);
                vec![e.mem.alloc(0x60), c.word(0)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0082_b110, tk::tk_make(u32, u32, u32) -> u32))
        .family(&magic::MAGIC)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_makes_a_new_effect_and_fills_it() {
    Diff::new(entry!(0x0082_a5a0, tk::tk_copy(Ptr) -> u32))
        .family(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let this = e.mem.alloc(0x60);
            let vtable = e.mem.alloc(0x50);
            e.mem.set_u32(vtable + SLOT_44, COPY_DATA_FN);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x28, 0xa);
            e.mem.set_u32(this + 8, 0xb);
            e.mem.set_u32(this + 0xc, 0xc);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_takes_the_interface_reference() {
    for reference in [true, false] {
        Diff::new(entry!(0x0082_a670, tk::tk_start(Ptr)))
            .family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .inputs(&[])
            .setup(move |e, _| {
                world(e);
                let real = e.mem.alloc(0x100);
                let real_vtable = e.mem.alloc(0x200);
                e.mem.set_u32(real_vtable + SLOT_POSITION, POSITION_FN);
                e.mem.set_u32(real_vtable + 0x1d0, 0x0ef5_0040);
                e.register(0x0ef5_0040, |_, _| 0u32.into_ret());
                e.mem.set_u32(real, real_vtable);
                if reference {
                    e.register_double(0x0070_3390, move |_, _| real.into_ret());
                }
                let this = effect(e);
                e.mem.set_u8(this + FIRST_UPDATE, 1);
                e.mem.set_u32(this + REFERENCE, 0x99);
                vec![this]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create_spring_with_and_without_an_object() {
    // One bit per branch: 1 no reference, 2 no caster, 4 form type 0x1b, 8 no node,
    // 16 no collision object, 32 the kind is 5, 64 the kind is 3, 128 0047c850 true,
    // 256 a hit shader (its slot +0xc4 false: deleted), 512 that slot true (added).
    let words: &'static [u32] = &[0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 768, 896, 928];
    Diff::new(entry!(0x0082_a6a0, tk::tk_create_spring(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let word = c.word(0);
            let this = effect(e);
            if word & 1 != 0 {
                e.mem.set_u32(this + REFERENCE, 0);
            }
            if word & 2 != 0 {
                e.mem.set_u32(this + 0x28, 0);
            }
            e.register_double(0x0040_1170, move |_, _| {
                (if word & 4 != 0 { 0x1b } else { 0x10 }).into_ret()
            });
            e.register_double(NODE_FN, move |_, _| {
                (if word & 8 != 0 { 0 } else { 0x5300 }).into_ret()
            });
            e.register_double(0x004b_5260, move |_, _| {
                (if word & 16 != 0 { 0 } else { 0x4800 }).into_ret()
            });
            // 0043b4f0 hands out a model word whose 0043b4d0 is 4 or 5: 4 passes on the
            // first check, 5 only on the second, 3 on neither.
            let kind = if word & 64 != 0 {
                3
            } else if word & 32 != 0 {
                5
            } else {
                4
            };
            let kind_word = e.mem.alloc(4);
            e.mem.set_u32(kind_word, kind);
            e.register_double(0x0043_b4f0, move |_, _| kind_word.into_ret());
            e.register_double(0x0047_c850, move |_, _| {
                u32::from(word & 128 != 0).into_ret()
            });
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            if word & 256 != 0 {
                e.register(0x007d_f1d0, |_, _| 0x4600u32.into_ret());
                e.register(0x0040_7820, |_, _| 0x4700u32.into_ret());
                e.register(0x0081_f580, |_, a| a[0].into_ret());
                e.register_double(HIT_C4_FN, move |_, _| u32::from(word & 512 != 0).into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn small_helpers() {
    Diff::new(entry!(0x0082_aa90, tk::tk_player_slot_634(Ptr) -> u32))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x700);
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aa50, tk::tk_offset_to_object(Ptr, u32)))
        .family(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x20), e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aab0, tk::tk_store_player_float(Ptr, f32)))
        .family(&magic::MAGIC)
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, c| {
            world(e);
            let object = e.mem.alloc(0x700);
            vec![object, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_af20, tk::tk_word_63c(Ptr) -> u32))
        .family(&magic::MAGIC)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let object = e.mem.alloc(0x700);
            e.mem.set_u32(object + 0x63c, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_af40, tk::tk_float_644(Ptr) -> f32))
        .family(&magic::MAGIC)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let object = e.mem.alloc(0x700);
            e.mem.set_u32(object + 0x644, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn update_follows_the_controls_and_the_countdown() {
    // Bits: 1 the process type is 3, 2 the caster's and player's process words agree (both
    // 0x1234), 4 control 4 is down, 8 control 6 is down, 16 the velocity starts at 10.
    let words: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 23, 31];
    Diff::new(entry!(0x0082_aad0, tk::tk_update(Ptr, f32)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words), Input::F32])
        .setup(|e, c| {
            world(e);
            let word = c.word(0);
            let this = effect(e);
            let player: u32 = e.global(PLAYER);
            e.mem
                .set_u32(player + 0x63c, if word & 1 != 0 { 3 } else { 0 });
            e.mem.set_u32(this + REFERENCE, player + 0x100);
            // The word-18 chain reads grab+0x28: 004ae750 answers grab+0x10 and 009611e0
            // +0x18, so the grab object gets one there.
            let grab = e.mem.alloc(0x40);
            e.mem.set_u32(grab + 0x28, 0x4600);
            e.mem.set_u32(player + 0x634, grab);
            // The caster's slot +0x2c answers the player, so the two process words agree
            // when 004543c0 is the test's one answer, and the process type (+0x63c) decides
            // whether the effect is dispelled.
            let caster = e.mem.alloc(0x40);
            let caster_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(caster, caster_vtable);
            e.mem.set_u32(caster_vtable + 0x2c, ACTOR_SLOT_2C_FN);
            e.register(ACTOR_SLOT_2C_FN, |e, _| e.global::<u32>(PLAYER).into_ret());
            e.mem.set_u32(this + 0x28, caster);
            if word & 2 != 0 {
                e.register(0x0045_43c0, |_, _| 0x1234u32.into_ret());
            }
            // Controls 4 and 6 follow the case word, so every branch of the move velocity runs.
            e.register_double(0x00a2_4660, move |_, a| {
                let down = match a[1] {
                    4 => word & 4 != 0,
                    6 => word & 8 != 0,
                    _ => false,
                };
                u32::from(down).into_ret()
            });
            e.mem.set_u32(
                this + 0x54,
                if word & 16 != 0 { 10.0f32.to_bits() } else { 0 },
            );
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_lets_go_and_ends_the_hit_effect() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_af60, tk::tk_finish(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let this = effect(e);
            e.mem.set_u8(this + THROW, u8::from(c.word(0) & 1 != 0));
            if c.word(0) & 2 != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_afa0, tk::tk_let_go(Ptr)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let this = effect(e);
            e.mem.set_u8(this + THROW, u8::from(c.word(0) & 1 != 0));
            if c.word(0) & 2 != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_load_and_finish_init() {
    let setup = |e: &mut Engine, _c: &engine_core::typed::diff::Case| {
        world(e);
        let this = effect(e);
        e.mem.set_u32(this + 0x50, 0x1111_2222);
        vec![this, 9]
    };
    Diff::new(entry!(0x0082_b190, tk::tk_get_save_size(Ptr, u32) -> u16))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b200, tk::tk_save_game(Ptr, u32)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b290, tk::tk_load_game(Ptr, u32)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    for id in [0u32, 1] {
        Diff::new(entry!(0x0082_b300, tk::tk_finish_init_load_game(Ptr, u32)))
            .family(&magic::MAGIC)
            .inputs(&[])
            .setup(move |e, _| {
                world(e);
                let this = effect(e);
                e.mem.set_u32(this + REFERENCE, id);
                vec![this, 9]
            })
            .run()
            .assert_same();
    }
}
