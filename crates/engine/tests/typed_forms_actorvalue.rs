//! The differential tests of the actor value functions of forms-001
//! (`engine_typed::forms::actorvalue`) against their translations: one `Diff` per registered
//! function, each in a `#[test]`, with the fixtures built from scratch.
//!
//! A world maps the unit's globals (the actor value info table, the registered flag, the float
//! constants, the empty string and the badge textures) and a scratch page the setups write into;
//! `0066e920` (the info lookup) runs for real, since it only reads the table. Callees outside the
//! batch are doubles; the ones the native code reaches through `typed_call!` are named families
//! where their real function is cheap to run, and `goes_by_address` where the test only needs the
//! translation's answer.

use engine as _;
use engine_core::extend::{Hook, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{actorvalue, FORMS};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

// The unit's globals.
const INFO_TABLE: u32 = 0x011d_61c8;
const REGISTERED: u32 = 0x011d_6154;
const HUNDRED: u32 = 0x0101_6410;
const TEN: u32 = 0x0101_7b78;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// A scratch page the setups use (flag words, float words, stand-in strings).
const SCRATCH: u32 = 0x0300_0000;

// Callees outside the batch.
const COMPONENT_NAME: u32 = 0x0040_8da0;
const HAS_FLAG: u32 = 0x0040_6d70;
const MIN_FLOAT: u32 = 0x0040_ebd0;
const MAX_FLOAT: u32 = 0x0040_4010;
const FTOL: u32 = 0x00ec_62c0;
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const MIN_INT: u32 = 0x004a_8f20;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const WORD_AT_0: u32 = 0x0055_9450;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_ICON: u32 = 0x4e4f_4349;

/// Maps the unit's globals and the scratch page, and sets the constants the exe reads.
fn world(e: &mut Engine) {
    e.map(0x011d_6000, 0x1000);
    e.map(0x0101_1000, 0x2000);
    e.map(0x0101_6000, 0x2000);
    e.map(0x0106_7000, 0x1000);
    e.map(SCRATCH, 0x1000);
    e.mem.set_f32(HUNDRED, 100.0);
    e.mem.set_f32(TEN, 10.0);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
}

/// An `ActorValueInfo` block in the table.
fn info(e: &mut Engine, index: u32) -> u32 {
    let info = e.mem.alloc(0xc4);
    e.mem.set_u32(INFO_TABLE + 4 * index, info);
    info
}

// ---------------------------------------------------------------------------
// The actor value getters and the section tables
// ---------------------------------------------------------------------------

#[test]
fn av_0066e950_get_actor_value_name() {
    Diff::new(entry!(
        0x0066_e950,
        actorvalue::actor_value_get_actor_value_name(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x0044_a670])
    .setup(|e, case| {
        world(e);
        let info = info(e, 1);
        e.mem.set_u32(info + 0x38, 0x5555);
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abc\0");
        let empty = e.mem.alloc(4);
        e.mem.set_u32(
            info + 0x18,
            match case.word(0) {
                1 => text,
                2 => empty,
                _ => 0,
            },
        );
        e.register(COMPONENT_NAME, |e, a| ret(e.mem.u32(a[0])));
        vec![u32::from(case.word(0) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066e9b0_get_actor_value_desc() {
    Diff::new(entry!(
        0x0066_e9b0,
        actorvalue::actor_value_get_actor_value_desc(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 1 {
            let info = info(e, 1);
            let vtable = e.mem.alloc(0x14);
            e.mem.set_u32(info + 0x24, vtable);
            e.mem.set_u32(vtable + 0x10, 0x00ab_0010);
            e.register(0x00ab_0010, |_, a| ret(a[2]));
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066e9f0_get_actor_value_icon() {
    Diff::new(entry!(
        0x0066_e9f0,
        actorvalue::actor_value_get_actor_value_icon(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 1 {
            let info = info(e, 1);
            e.mem.set_u32(info + 0x2c, SCRATCH + 0x200);
            e.mem.set_u32(SCRATCH + 0x200, 0x42);
        }
        e.register(COMPONENT_NAME, |e, a| ret(e.mem.u32(a[0]) + 1));
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066ea20_weapon_type_badge() {
    Diff::new(entry!(
        0x0066_ea20,
        actorvalue::actor_value_get_item_weapon_type_badge(u32) -> u32
    ))
    .inputs(&[Input::Of(&[
        0x21,
        0x22,
        0x23,
        0x24,
        0x25,
        0x26,
        0x27,
        0x28,
        0x29,
        0x2a,
        0x2c,
        0x2d,
        0x2e,
        0,
        0x20,
        0xffff_ffff,
    ])])
    .run()
    .assert_same();
}

#[test]
fn av_0066eac0_get_actor_value_script_name() {
    Diff::new(entry!(
        0x0066_eac0,
        actorvalue::actor_value_get_actor_value_script_name(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 1 {
            let info = info(e, 1);
            e.mem.set_u32(info + 0x38, 0x7777);
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066eb00_get_actor_value_abbreviation() {
    Diff::new(entry!(
        0x0066_eb00,
        actorvalue::actor_value_get_actor_value_abbreviation(u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 1 {
            let info = info(e, 1);
            e.mem.set_u32(info + 0x3c, SCRATCH + 0x100);
            e.mem.set_u32(SCRATCH + 0x100, 0x1234);
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066eb40_find_by_script_name() {
    Diff::new(entry!(0x0066_eb40, actorvalue::fn_0066eb40(u32) -> u32))
        .inputs(&[Input::Of(&[0x7000, 0x7007, 0x9999])])
        .setup(|e, case| {
            world(e);
            for i in 0..0x4d {
                let info = e.mem.alloc(0xc4);
                e.mem.set_u32(INFO_TABLE + 4 * i, info);
                e.mem.set_u32(info + 0x38, 0x7000 + i);
            }
            e.register(STRING_COMPARE, |_, a| ret(u32::from(a[0] != a[1])));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066eba0_resistance_validity() {
    Diff::new(entry!(0x0066_eba0, actorvalue::fn_0066eba0(u32) -> bool))
        .inputs(&[Input::Of(&[
            0x11,
            0x12,
            0x13,
            0x14,
            0x15,
            0x33,
            0x34,
            0x35,
            0x39,
            0x3a,
            0x3b,
            0x3c,
            0x3d,
            0x3e,
            0,
            0xffff_ffff,
        ])])
        .run()
        .assert_same();
}

#[test]
fn av_0066ec10_to_actor_value() {
    Diff::new(entry!(
        0x0066_ec10,
        actorvalue::actor_value_to_actor_value(u32, i8) -> i32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 1, 5, 0x7f, 0x80, 0xff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn av_0066ec80_section_entry() {
    Diff::new(entry!(
        0x0066_ec80,
        actorvalue::fn_0066ec80(u32, u32) -> u8
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0, 3, 5, 0x20, 0xffff_ffff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn av_0066ecf0_section_count() {
    Diff::new(entry!(
        0x0066_ecf0,
        actorvalue::actor_value_get_section_count(u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xffff_ffff])])
    .run()
    .assert_same();
}

#[test]
fn av_0066ed60_derive_actor_value() {
    Diff::new(entry!(
        0x0066_ed60,
        actorvalue::fn_0066ed60(u32, u32, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, 0xdead_beef);
        if case.word(0) != 0 {
            let info = info(e, 5);
            if case.word(0) == 2 {
                e.mem.set_u32(info + 0x4c, 0x00ab_004c);
                e.register(0x00ab_004c, |_, a| st0(f64::from(a[0] + a[1])));
            }
        }
        vec![0x100, 5, result]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066edc0_dependent_actor_values() {
    Diff::new(entry!(
        0x0066_edc0,
        actorvalue::actor_value_get_dependent_actor_values(u32, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let count = e.mem.alloc(4);
        e.mem.set_u32(count, 7);
        if case.word(0) == 1 {
            let info = info(e, 6);
            e.mem.set_u32(info + 0x58, 3);
        }
        vec![6, count]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066ee10_has_modified_callback() {
    Diff::new(entry!(0x0066_ee10, actorvalue::fn_0066ee10(u32) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                let info = info(e, 3);
                if case.word(0) == 2 {
                    e.mem.set_u32(info + 0x54, 0x00ab_0054);
                }
            }
            vec![3]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066ee50_modified_callback_seam() {
    Diff::new(entry!(
        0x0066_ee50,
        actorvalue::fn_0066ee50(u32, u32, f32, f32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001]),
        Input::Of(&[0xbfc0_0000]),
        Input::Word,
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        let mode = case.word(0);
        e.set_jg_events(case.word(4) != 0);
        e.on_site(
            SiteSlot::new(Owner::JohnnyGuitar, 0x0066_ee50),
            |e, words| {
                e.mem.set_u32(SCRATCH + 4, words[4]);
                e.mem.set_u32(SCRATCH + 8, words[2]);
                Some(1)
            },
        );
        e.mem.set_u32(SCRATCH, mode);
        let info = info(e, 6);
        if mode & 4 != 0 {
            e.mem.set_u32(info + 0x54, 0x00ab_0054);
            e.register(0x00ab_0054, |_, _| Ret::default());
        }
        e.on_site(SiteSlot::new(Owner::Jip, 0x0066_ee72), |e, _| {
            if e.mem.u32(SCRATCH) & 2 != 0 {
                Some(0)
            } else {
                None
            }
        });
        e.add_hook_user(Hook::DamageActorValue, mode & 1 != 0);
        vec![0x1111, 6, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066eea0_clamp_damage_modifier() {
    Diff::new(entry!(
        0x0066_eea0,
        actorvalue::actor_value_check_clamp_damage_modifier(u32, u32, f32) -> f32
    ))
    .inputs(&[Input::Of(&[0, 0x20]), Input::F32])
    .float_sweep(48)
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SCRATCH, case.word(0));
        e.mem.set_f32(SCRATCH + 4, 10.0);
        e.mem.set_f32(SCRATCH + 8, -4.0);
        e.put_vtable(0x0207_0000, &[0, 0x0090_0004, 0, 0, 0, 0x0090_0014]);
        e.register(0x0090_0004, |e, _| st0(f64::from(e.mem.f32(SCRATCH + 4))));
        e.register(0x0090_0014, |e, _| st0(f64::from(e.mem.f32(SCRATCH + 8))));
        e.register(HAS_FLAG, |e, a| {
            ret(u32::from(e.mem.u32(SCRATCH) & a[1] != 0))
        });
        let owner = e.mem.alloc(4);
        e.mem.set_u32(owner, 0x0207_0000);
        let words = case.words();
        vec![owner, words[0], words[1]]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The owner's clamped values and the float clamp
// ---------------------------------------------------------------------------

#[test]
fn av_0066ef20_clamped_actor_value() {
    Diff::new(entry!(
        0x0066_ef20,
        actorvalue::actor_value_owner_get_clamped_actor_value(u32, u32) -> i32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .goes_by_address(&[0x0066_ef50])
    .setup(|e, case| {
        world(e);
        e.mem.set_f32(SCRATCH + 4, 150.5);
        e.mem.set_f32(SCRATCH + 8, -2.25);
        e.register(0x0066_ef50, |e, a| {
            st0(f64::from(e.mem.f32(SCRATCH + 4 * a[1])))
        });
        e.register(0x0040_6ce0, |_, a| st0(f64::from(f32::from_bits(a[0]))));
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            ret(value as i32 as u32)
        });
        let owner = e.mem.alloc(4);
        vec![owner, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066ef50_clamped_actor_float_value() {
    Diff::new(entry!(
        0x0066_ef50,
        actorvalue::actor_value_owner_get_clamped_actor_float_value(u32, u32) -> f64
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        e.mem
            .set_u32(SCRATCH, [0u32, 0x10, 0x8008][case.word(0) as usize]);
        e.register(HAS_FLAG, |e, a| {
            ret(u32::from(e.mem.u32(SCRATCH) & a[1] != 0))
        });
        e.register(MIN_FLOAT, |_, a| {
            st0(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
        });
        e.register(MAX_FLOAT, |_, a| {
            st0(f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))))
        });
        e.put_vtable(0x0207_0000, &[0, 0, 0, 0x0090_000c]);
        e.register(0x0090_000c, |_, _| st0(150.5));
        let owner = e.mem.alloc(4);
        e.mem.set_u32(owner, 0x0207_0000);
        vec![owner, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066ef90_clear_first_4d_words() {
    Diff::new(entry!(0x0066_ef90, actorvalue::fn_0066ef90(u32) -> u32))
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            for i in 0..0x50 {
                e.mem.set_u32(this + i * 4, 0xffff_ffff);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066efd0_unregister_all() {
    Diff::new(entry!(0x0066_efd0, actorvalue::fn_0066efd0(u32)))
        .family(&FORMS)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(REGISTERED, 1);
            e.put_vtable(0x0207_0000, &[0, 0, 0, 0, 0x0090_0010]);
            e.register(0x0090_0010, |_, _| Ret::default());
            for i in [0u32, 3, 0x4c] {
                let info = e.mem.alloc(0xc4);
                e.mem.set_u32(info, 0x0207_0000);
                e.mem.set_u32(INFO_TABLE + 4 * i, info);
            }
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066efe0_register_one() {
    Diff::new((
        0x0066_efe0,
        actorvalue::register_actor_value_variadic as AbiFn,
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 4, 5, 6, 8])])
    .goes_by_address(&[0x0066_fe40])
    .setup(|e, case| {
        world(e);
        // The writes of a failed allocation land at the null info's fields.
        e.map(0, 0x1000);
        let mode = case.word(0);
        e.register_double(ALLOCATE, move |e, a| {
            if mode & 2 != 0 {
                ret(0)
            } else {
                let block = e.mem.alloc(a[0]);
                ret(block)
            }
        });
        e.register(MIN_INT, |_, a| ret((a[0] as i32).min(a[1] as i32) as u32));
        e.register(0x0066_fe40, |_, a| ret(a[0]));
        if mode & 1 != 0 {
            e.mem.set_u32(INFO_TABLE + 4 * 7, 0x1234);
        }
        let count = if mode & 4 != 0 {
            0xffff_fffe
        } else if mode & 8 != 0 {
            16
        } else {
            3
        };
        let mut words = vec![7, 0x2000, 0, 0x8009, 1, 2, 3, count];
        words.extend(0x10..0x20);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn av_0066f110_unregister_actor_values() {
    Diff::new(entry!(0x0066_f110, actorvalue::fn_0066f110()))
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(REGISTERED, 1);
            e.put_vtable(0x0207_0000, &[0, 0, 0, 0, 0x0090_0010]);
            e.register(0x0090_0010, |_, _| Ret::default());
            for i in [0u32, 5, 0x4c] {
                let info = e.mem.alloc(0xc4);
                e.mem.set_u32(info, 0x0207_0000);
                e.mem.set_u32(INFO_TABLE + 4 * i, info);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066f190_clamp_actor_value() {
    Diff::new(entry!(
        0x0066_f190,
        actorvalue::actor_value_clamp_actor_value(u32, f32) -> f64
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::F32])
    .float_sweep(64)
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(
            SCRATCH,
            [0u32, 0x10, 8, 0x8008, 0x18, 0x8000][case.word(0) as usize],
        );
        e.register(HAS_FLAG, |e, a| {
            ret(u32::from(e.mem.u32(SCRATCH) & a[1] != 0))
        });
        e.register(MIN_FLOAT, |_, a| {
            st0(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
        });
        e.register(MAX_FLOAT, |_, a| {
            st0(f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))))
        });
        let words = case.words();
        vec![3, words[1]]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The registration of the actor values
// ---------------------------------------------------------------------------

#[test]
fn av_0066f260_register_actor_values() {
    Diff::new(entry!(
        0x0066_f260,
        actorvalue::actor_value_register_actor_values()
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(REGISTERED, case.word(0) as u8);
        // The four values with enumeration names.
        for i in [0u32, 1, 4, 0x39] {
            let info = e.mem.alloc(0xc4);
            e.mem.set_u32(INFO_TABLE + 4 * i, info);
        }
        e.register(0x0066_efe0, |_, _| Ret::default());
        e.register(0x0067_0120, |_, _| Ret::default());
        vec![]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Sections, form ids, constructor, destructors
// ---------------------------------------------------------------------------

#[test]
fn av_0066fd20_section_of() {
    Diff::new(entry!(0x0066_fd20, actorvalue::fn_0066fd20(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SCRATCH, 0x30);
            e.register(0x005d_1260, |e, a| {
                ret(u32::from(e.mem.u32(SCRATCH) == a[0]))
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066fd90_is_special_section() {
    Diff::new(entry!(0x0066_fd90, actorvalue::fn_0066fd90(u32) -> bool))
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn av_0066fdc0_is_primary_section() {
    Diff::new(entry!(0x0066_fdc0, actorvalue::fn_0066fdc0(u32) -> bool))
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn av_0066fdf0_form_id() {
    Diff::new(entry!(0x0066_fdf0, actorvalue::fn_0066fdf0(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SCRATCH, 0x30);
            e.register(0x005d_1260, |e, a| {
                ret(u32::from(e.mem.u32(SCRATCH) == a[0]))
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0066fe40_construct_actor_value_info() {
    Diff::new(entry!(
        0x0066_fe40,
        actorvalue::fn_0066fe40(u32, u32, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .goes_by_address(&[0x0066_fdf0, 0x0048_3370, 0x0048_5c10])
    .local_at(0x0040_6d00, 0, 0x64)
    .local_at(0x0040_1290, 1, 0x64)
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0xc4);
        e.mem.write(this, &[0xcd; 0xc4]);
        e.mem.set_u32(SCRATCH, case.word(2));
        e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0066_ff57), |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                Some(a[1])
            } else {
                None
            }
        });
        for address in [0x0048_3370, 0x0048_5c10] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x0066_fdf0, |_, a| ret(a[0] + 1000));
        for address in [
            0x0040_2d00,
            0x0048_2c50,
            0x0040_2c20,
            0x0040_37b0,
            0x004f_15a0,
            0x0040_6d00,
            0x0040_1290,
            0x0043_8390,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let id = if case.word(0) == 0 { 0xffff_ffff } else { 7 };
        let name = if case.word(1) == 0 { 0 } else { 0x2000_0000 };
        vec![this, id, name]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0067_0050_deleting_destructor() {
    Diff::new(entry!(
        0x0067_0050,
        actorvalue::fn_00670050(u32, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x0067_0080])
    .setup(|e, case| {
        let this = e.mem.alloc(0xc4);
        e.register(0x0067_0080, |_, a| ret(a[0]));
        e.register(FREE, |_, _| Ret::default());
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0067_0080_destructor() {
    Diff::new(entry!(0x0067_0080, actorvalue::fn_00670080(u32)))
        .goes_by_address(&[0x0059_1300, 0x0048_3630])
        .setup(|e, _| {
            let this = e.mem.alloc(0xc4);
            e.register(0x0059_1300, |_, _| Ret::default());
            e.register(0x0048_3630, |_, _| Ret::default());
            e.register(0x0040_37d0, |_, _| Ret::default());
            e.register(0x0040_2c40, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn av_0067_0120_enum_names() {
    Diff::new((0x0067_0120, actorvalue::set_enum_names_variadic as AbiFn))
        .inputs(&[Input::Of(&[0, 1, 2, 10, 11, 12])])
        .setup(|e, case| {
            let info = e.mem.alloc(0xc4);
            e.register(MIN_INT, |_, a| ret((a[0] as i32).min(a[1] as i32) as u32));
            let mut words = vec![info, case.word(0)];
            for i in 0..12 {
                words.push(0x9000 + i);
            }
            words
        })
        .run()
        .assert_same();
}

#[test]
fn av_0067_01a0_info_load() {
    use std::cell::RefCell;
    use std::rc::Rc;
    Diff::new(entry!(
        0x0067_01a0,
        actorvalue::actor_value_info_load(u32, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
    .local_at(0x0047_2890, 1, 0x10)
    .local_at(0x0043_8390, 1, 0x10)
    .local_at(0x00ab_0134, 0, 0x10)
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0xc4);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x134, 0x00ab_0134);
        e.mem.set_u32(vtable + 0xe0, 0x00ab_00e0);
        e.register(0x00ab_0134, |_, _| Ret::default());
        e.register(0x00ab_00e0, |_, _| Ret::default());
        e.register(0x0048_5110, |_, _| Ret::default());
        e.register(0x0048_4ab0, |_, _| Ret::default());
        e.register(0x0048_7050, |_, _| Ret::default());
        e.register(0x0048_2d50, |_, _| Ret::default());
        e.register(0x0048_e3d0, |_, _| Ret::default());
        e.register(0x0043_8390, |_, _| Ret::default());
        e.register(0x0047_2890, |_, _| Ret::default());
        let form_type = if case.word(0) == 0 { 0x58 } else { 0x59 };
        e.register_double(0x0047_2660, move |_, _| ret(form_type));
        let chunks: Vec<u32> = match case.word(0) {
            1 => vec![
                CHUNK_FULL,
                CHUNK_DESC,
                CHUNK_EDID,
                CHUNK_OBND,
                CHUNK_ANAM,
                CHUNK_ICON,
                0x1234_5678,
            ],
            _ => vec![CHUNK_ANAM],
        };
        let anam_size = if case.word(0) == 2 { 0 } else { 4 };
        let queue = Rc::new(RefCell::new(chunks));
        let q = queue.clone();
        e.register_double(0x0047_26b0, move |_, _| {
            ret(q.borrow().first().copied().unwrap_or(0))
        });
        let q = queue.clone();
        e.register_double(0x0047_26f0, move |_, _| {
            q.borrow_mut().remove(0);
            ret(u32::from(!q.borrow().is_empty()))
        });
        let q = queue.clone();
        e.register_double(0x0040_1660, move |_, _| {
            let chunk = q.borrow().first().copied().unwrap_or(0);
            ret(match chunk {
                CHUNK_EDID => 8,
                CHUNK_ANAM => anam_size,
                _ => 8,
            })
        });
        vec![this, 0x7000]
    })
    .run()
    .assert_same();
}

#[test]
fn av_0067_03b0_info_save() {
    Diff::new(entry!(0x0067_03b0, actorvalue::actor_value_info_save(u32)))
        .inputs(&[Input::Of(&[0, 3])])
        .goes_by_address(&[0x0048_55a0, 0x0048_56f0, 0x0048_5680, 0x0055_9450])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc4);
            for address in [
                0x0048_55a0,
                0x0048_56f0,
                0x0048_5680,
                0x0048_7010,
                0x0048_2cb0,
                0x0048_e370,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register(WORD_AT_0, |_, a| ret(a[0] + 0x100));
            let length = case.word(0);
            e.register_double(0x0040_48e0, move |_, _| ret(length));
            vec![this]
        })
        .run()
        .assert_same();
}
