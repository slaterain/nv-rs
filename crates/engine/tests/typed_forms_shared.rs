//! The differential tests of the `fallout shared` functions of forms-028 (`engine_typed::forms::
//! fallout_shared`) against their translations: one `Diff` per registered function, each in a
//! `#[test]`, with the fixtures built from scratch.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::fallout_shared;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The cases every test starts from: the leaves (the family the typed code calls through
/// `typed_call!`, which runs by address in the middle run and direct in the last).
trait Cases {
    fn cases(self) -> Diff;
}

impl Cases for Diff {
    fn cases(self) -> Diff {
        self.family(&leaf::LEAVES)
    }
}

fn alloc_words(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let block = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *word);
    }
    block
}

// ---------------------------------------------------------------------------
// run_0051b5f0
// ---------------------------------------------------------------------------

const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_STAT: u32 = 0x0118_6568;
const COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
const FTOL2: u32 = 0x00ec_62c0;

/// The cast double: a form whose byte at +0xc is 0 answers itself, any other answers 0.
fn cast_double(e: &mut Engine) {
    e.register(RT_DYNAMIC_CAST, |e, a| {
        assert_eq!(a[1..], [0, TYPE_TES_FORM, TYPE_TES_OBJECT_STAT, 0]);
        let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
        ret(form)
    });
}

#[test]
fn fs_0051b5f0_copy_from_a_static() {
    Diff::new(entry!(0x0051_b5f0, fallout_shared::copy_from(u32, u32)))
        .cases()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            cast_double(e);
            e.register(COPY_ALL_COMPONENTS, |_, _| Ret::default());
            let this = e.mem.alloc(0x60);
            let other = e.mem.alloc(0x60);
            e.mem.set_u32(other + 0xc, case.word(0));
            e.mem.set_u32(other + 0x54, 0x5454);
            e.mem.set_u8(other + 0x50, 0x50);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b650_differs_from_a_static() {
    Diff::new(entry!(0x0051_b650, fallout_shared::differs_from(u32, u32) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            cast_double(e);
            e.register(COMPARE_ALL_COMPONENTS, |e, a| ret(e.mem.u32(a[1] + 0x10)));
            let this = e.mem.alloc(0x60);
            let other = e.mem.alloc(0x60);
            e.mem.set_u32(other + 0xc, 0);
            e.mem.set_u8(other + 0x50, 0x80);
            e.mem.set_u32(other + 0x54, 1);
            e.mem.set_u32(other + 0x10, case.word(1));
            e.mem.set_u8(this + 0x50, (case.word(0) * 0x80) as u8);
            e.mem.set_u32(this + 0x54, 0);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b6d0_thunk_to_the_deleting_destructor() {
    Diff::new(entry!(0x0051_b6d0, fallout_shared::thunk_to_deleting_destructor_1(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0x30, 0x1000]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x0051_b1d0, |e, a| ret(e.mem.u32(a[0]) ^ a[1]));
            let object = alloc_words(e, 0x10, &[case.word(0), 0x1234]);
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b6e0_constructs_the_tree() {
    Diff::new(entry!(0x0051_b6e0, fallout_shared::construct_tree(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.map(0x0101_0000, 0x20000);
            e.map(0x011f_4000, 0x1000);
            for (global, bits) in [
                (0x0101_84f4, 0x1000_0000),
                (0x0101_712c, 0x1000_0001),
                (0x0102_bc30, 0x1000_0002),
                (0x0101_6248, 0x1000_0003),
                (0x0101_8238, 0x1000_0004),
                (0x011f_4980, 0x1000_0005),
                (0x011f_4984, 0x1000_0006),
            ] {
                e.mem.set_u32(global, bits);
            }
            for address in [
                0x0050_f7a0,
                0x0047_5350,
                0x0047_4790,
                0x004f_15a0,
                0x0048_8f50,
                0x0048_e270,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x94);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b990_forwards_this() {
    Diff::new(entry!(
        0x0051_b990,
        fallout_shared::forward_to_tree_base(u32)
    ))
    .cases()
    .setup(|e, _| {
        e.register(0x0040_2c40, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0051b930_constructs_the_member() {
    Diff::new(entry!(0x0051_b930, fallout_shared::construct_member_30(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.register(0x0048_8f50, |e, a| ret(e.mem.u32(a[0]) + 1));
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b970_constructs_the_member() {
    Diff::new(entry!(0x0051_b970, fallout_shared::construct_member_48(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.register(0x0048_e270, |e, a| ret(e.mem.u32(a[0]) + 2));
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b860_reads_float_70() {
    Diff::new(entry!(0x0051_b860, fallout_shared::float_70(u32) -> f32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let bits = [0x3f80_0000, 0x7f80_0001, 0xff80_0002, 0x8000_0000];
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x70, bits[case.word(0) as usize]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b9b0_constructs_the_texture() {
    Diff::new(entry!(0x0051_b9b0, fallout_shared::construct_texture_1024(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.register(0x0048_e270, |e, a| ret(e.mem.u32(a[0]) + 3));
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b840_stores_float_6c() {
    Diff::new(entry!(0x0051_b840, fallout_shared::set_float_6c(u32, f32)))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x7c);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b8c0_stores_float_84() {
    Diff::new(entry!(0x0051_b8c0, fallout_shared::set_float_84(u32, f32)))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x90);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b8e0_reads_float_88() {
    Diff::new(entry!(0x0051_b8e0, fallout_shared::float_88(u32) -> f32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let bits = [0x3f80_0000, 0x7f80_0001, 0xff80_0002, 0x7fc1_2345];
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x88, bits[case.word(0) as usize]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b950_destroys_the_member() {
    Diff::new(entry!(0x0051_b950, fallout_shared::destroy_member_30(u32)))
        .cases()
        .setup(|e, _| {
            e.register(0x0048_9070, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b9d0_destructs_the_tree() {
    Diff::new(entry!(0x0051_b9d0, fallout_shared::destruct_tree(u32)))
        .cases()
        .setup(|e, _| {
            for address in [
                0x0048_3710,
                0x0047_3f00,
                0x0047_5380,
                0x0040_2c40,
                0x0048_9070,
                0x0050_f7f0,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x94);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b900_deletes_on_bit_zero() {
    Diff::new(entry!(0x0051_b900, fallout_shared::deleting_destruct_tree(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            for address in [
                0x0048_3710,
                0x0047_3f00,
                0x0047_5380,
                0x0040_2c40,
                0x0048_9070,
                0x0050_f7f0,
                0x0040_1030,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x94);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051bb80_resolves_once() {
    Diff::new(entry!(0x0051_bb80, fallout_shared::init_item(u32)))
        .cases()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0040_13e0, |e, a| ret(e.mem.u32(a[0] + 0x100)));
            e.register(0x0047_8be0, |_, _| Ret::default());
            e.register(0x0048_4ab0, |_, _| Ret::default());
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this + 0x100, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// A seed array at +0x5c: the base at +0x60 and the count (a half word) at +0x66, and a vtable
/// whose slot 0x190 answers 0x777.
fn seed_object(e: &mut Engine, seeds: &[u32]) -> u32 {
    let this = e.mem.alloc(0x94);
    let base = e.mem.alloc(4 * seeds.len() as u32 + 4);
    for (i, seed) in seeds.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, *seed);
    }
    e.mem.set_u32(this + 0x60, base);
    e.mem.set_u16(this + 0x66, seeds.len() as u16);
    e.register(0x0065_8930, |e, a| {
        u32::from(e.mem.u16(a[0] + 0xa)).into_ret()
    });
    e.put_vtable(0x0f00_9000, &[0; 0x65]);
    e.mem.set_u32(0x0f00_9190, 0x0f00_9400);
    e.register(0x0f00_9400, |_, _| 0x777u32.into_ret());
    e.mem.set_u32(this, 0x0f00_9000);
    this
}

#[test]
fn fs_0051ba90_finds_a_seed() {
    Diff::new(entry!(0x0051_ba90, fallout_shared::seed_index(u32, u32) -> u8))
        .cases()
        .inputs(&[Input::Of(&[10, 20, 30, 99])])
        .setup(|e, case| vec![seed_object(e, &[10, 20, 30, 20]), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn fs_0051baf0_answers_the_seed_at_an_index() {
    Diff::new(entry!(0x0051_baf0, fallout_shared::seed_at(u32, u8) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0xff, 0, 1, 2, 7])])
        .setup(|e, case| vec![seed_object(e, &[10, 20, 30]), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn fs_0051baf0_an_empty_array_answers_the_slot() {
    Diff::new(entry!(0x0051_baf0, fallout_shared::seed_at(u32, u8) -> u32))
        .cases()
        .setup(|e, _| vec![seed_object(e, &[]), 3])
        .run()
        .assert_same();
}

#[test]
fn fs_0051b830_answers_400() {
    Diff::new(entry!(0x0051_b830, fallout_shared::answer_400(u32) -> u32))
        .cases()
        .setup(|e, _| vec![e.mem.alloc(4)])
        .run()
        .assert_same();
}

#[test]
fn fs_0051b880_reads_the_count_as_a_float() {
    Diff::new(entry!(0x0051_b880, fallout_shared::count_as_float(u32) -> f64))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x80, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051b8a0_truncates_a_float_into_the_count() {
    Diff::new(entry!(
        0x0051_b8a0,
        fallout_shared::set_count_from_float(u32, f32)
    ))
    .cases()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        e.register(FTOL2, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            ret(value as i32 as u32)
        });
        let this = e.mem.alloc(0x84);
        vec![this, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_0051d740
// ---------------------------------------------------------------------------

/// The ten components of the weapon at their slots: slot 0 a constructor-double, slot 4 a
/// clear-double.
const WEAPON_VTABLE: u32 = 0x0e00_0000;
const COMPONENT_CONSTRUCT: u32 = 0x0e00_0100;
const COMPONENT_CLEAR: u32 = 0x0e00_0104;

/// A weapon's world: the component vtables and the doubles of every callee of its constructor,
/// its start values and its destructor.
fn weapon_world(e: &mut Engine) {
    e.put_vtable(WEAPON_VTABLE, &[COMPONENT_CONSTRUCT, COMPONENT_CLEAR]);
    e.register(COMPONENT_CONSTRUCT, |_, _| Ret::default());
    e.register(COMPONENT_CLEAR, |_, _| Ret::default());
    for address in [
        0x0050_e820,
        0x0040_2d00,
        0x0048_a3d0,
        0x0040_2c20,
        0x0048_cc50,
        0x0048_30a0,
        0x0048_e7a0,
        0x0048_eac0,
        0x0048_71d0,
        0x0047_fdc0,
        0x0047_48f0,
        0x0047_50b0,
        0x0047_5350,
        0x0047_b850,
        0x0047_9320,
        0x004f_9d90,
        0x0047_a130,
        0x0047_4d10,
        0x0047_b4f0,
        0x0048_8f50,
        0x0040_37b0,
        0x004f_15a0,
        0x0041_fd00,
        0x0040_37f0,
        0x0040_37d0,
        0x0048_a490,
        0x0048_9070,
        0x0047_b520,
        0x0047_4d40,
        0x0047_a1a0,
        0x0047_b880,
        0x0047_5380,
        0x0047_50e0,
        0x0047_fdf0,
        0x0048_7200,
        0x0048_eaf0,
        0x0048_e7d0,
        0x0040_2c40,
        0x0059_1300,
        0x0050_e9f0,
        0x0040_1030,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
}

#[test]
fn fs_0051d760_thunks_to_the_tree_destructor() {
    Diff::new(
        entry!(0x0051_d760, fallout_shared::thunk_to_tree_deleting_destructor(u32, u32) -> u32),
    )
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        for address in [
            0x0048_3710,
            0x0047_3f00,
            0x0047_5380,
            0x0040_2c40,
            0x0048_9070,
            0x0050_f7f0,
            0x0040_1030,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let object = e.mem.alloc(0x94);
        vec![object + 0x30, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0051d770_constructs_the_weapon() {
    Diff::new(entry!(0x0051_d770, fallout_shared::construct_weapon(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.map(0x0101_0000, 0x10000);
            e.map(0x0102_0000, 0x10000);
            weapon_world(e);
            let this = e.mem.alloc(0x388);
            for offset in [
                0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
            ] {
                e.mem.set_u32(this + offset, WEAPON_VTABLE);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051ddf0_sets_the_weapon_defaults() {
    Diff::new(entry!(
        0x0051_ddf0,
        fallout_shared::init_weapon_defaults(u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 0x13, 0x80])])
    .setup(|e, case| {
        e.map(0x0101_0000, 0x10000);
        e.map(0x0102_0000, 0x10000);
        for (global, bits) in [
            (0x0101_712c, 0x4020_0000),
            (0x0101_7b78, 0x4100_0000),
            (0x0101_3d84, 0x4380_0000),
            (0x0101_3970, 0x4480_0000),
            (0x0101_6248, 0x3f00_0000),
            (0x0102_6994, 0x7f80_0001),
            (0x0101_e2bc, 0x3dcc_cccd),
        ] {
            e.mem.set_u32(global, bits);
        }
        weapon_world(e);
        let this = e.mem.alloc(0x388);
        for offset in [
            0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
        ] {
            e.mem.set_u32(this + offset, WEAPON_VTABLE);
        }
        e.mem.set_u8(this + 0x103, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0051dad0_deletes_the_weapon() {
    Diff::new(entry!(0x0051_dad0, fallout_shared::deleting_destruct_weapon(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            weapon_world(e);
            let this = e.mem.alloc(0x388);
            for offset in [
                0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
            ] {
                e.mem.set_u32(this + offset, WEAPON_VTABLE);
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051e2a0_picks_the_weapon_byte() {
    Diff::new(entry!(0x0051_e2a0, fallout_shared::weapon_byte_plus_b1(u32, u8) -> i32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 0x100])])
        .setup(|e, case| {
            let block = e.mem.alloc(0x200);
            let bytes_103 = [0x0cu8, 0x13, 0x00, 0xff];
            let bytes_1a1 = [0x05u8, 0xff, 0x80, 0x7f];
            let pick = case.word(0) as usize;
            e.mem.set_u8(block + 0x103, bytes_103[pick]);
            e.mem.set_u8(block + 0x1a1, bytes_1a1[pick]);
            vec![block, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051e300_clears_the_weapon_components() {
    Diff::new(entry!(
        0x0051_e300,
        fallout_shared::clear_weapon_components(u32)
    ))
    .cases()
    .setup(|e, _| {
        weapon_world(e);
        let this = e.mem.alloc(0x388);
        for offset in [
            0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
        ] {
            e.mem.set_u32(this + offset, WEAPON_VTABLE);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0051db00_destructs_the_weapon() {
    Diff::new(entry!(0x0051_db00, fallout_shared::destruct_weapon(u32)))
        .cases()
        .setup(|e, _| {
            weapon_world(e);
            let this = e.mem.alloc(0x388);
            for offset in [
                0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
            ] {
                e.mem.set_u32(this + offset, WEAPON_VTABLE);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0051dab0_reads_the_name_table_by_signed_byte() {
    Diff::new(entry!(0x0051_dab0, fallout_shared::weapon_name(u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 0xff, 0x80])])
        .setup(|e, case| {
            e.map(0x0118_a000, 0x1000);
            e.mem.set_u32(0x0118_a870, 0x0100_0000);
            e.mem.set_u32(0x0118_a878, 0x0100_0008);
            e.mem.set_u32(0x0118_a86c, 0x00ff_fffcu32);
            let this = e.mem.alloc(0x100);
            e.mem.set_u8(this + 0xf4, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// run_00525a90, run_00525c00
// ---------------------------------------------------------------------------

#[test]
fn fs_00525c00_thunks_to_0051dad0() {
    Diff::new(
        entry!(0x0052_5c00, fallout_shared::thunk_to_weapon_deleting_destructor(u32, u32) -> u32),
    )
    .cases()
    .inputs(&[Input::Of(&[0x3c, 0x1000]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x0051_dad0, |e, a| ret(e.mem.u32(a[0]) ^ a[1]));
        let object = alloc_words(e, 0x10, &[case.word(0), 0x1234]);
        vec![object, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00525c10_thunks_to_00523080() {
    Diff::new(entry!(0x0052_5c10, fallout_shared::thunk_to_3080(u32, u32)))
        .cases()
        .inputs(&[Input::Of(&[0x84, 0x1000]), Input::Of(&[0, 1, 0x77])])
        .setup(|e, case| {
            e.register(0x0052_3080, |e, a| {
                let at = a[0];
                e.mem.set_u32(at, a[1]);
                Ret::default()
            });
            let object = e.mem.alloc(0x90);
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00525c20_thunks_to_00523020() {
    Diff::new(entry!(0x0052_5c20, fallout_shared::thunk_to_3020(u32, u32) -> u16))
        .cases()
        .inputs(&[Input::Of(&[0x84, 0x1000]), Input::Of(&[0, 1, 0x1234])])
        .setup(|e, case| {
            e.register(0x0052_3020, |_, a| Ret {
                eax: a[1] & 0xffff,
                ..Ret::default()
            });
            let object = e.mem.alloc(0x90);
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00525c30_thunks_to_005230b0() {
    Diff::new(entry!(
        0x0052_5c30,
        fallout_shared::thunk_to_30b0(u32, u32, u32)
    ))
    .cases()
    .inputs(&[
        Input::Of(&[0x84, 0x1000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        e.register(0x0052_30b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[2]);
            Ret::default()
        });
        let object = e.mem.alloc(0x90);
        vec![object, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_00528cb0, run_00528e10
// ---------------------------------------------------------------------------

#[test]
fn fs_00528cb0_stores_and_counts_the_target() {
    Diff::new(entry!(0x0052_8cb0, fallout_shared::store_counted(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 0x4321])])
        .setup(|e, case| {
            e.register(0x0092_c870, |_, _| Ret::default());
            let slot = e.mem.alloc(4);
            vec![slot, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00528e10_deletes_the_map_on_bit_zero() {
    Diff::new(entry!(0x0052_8e10, fallout_shared::deleting_destruct_map(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x0052_8be0, |e, a| {
                e.mem.set_u32(a[0], 0x5a5a);
                Ret::default()
            });
            e.register(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x24);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00529000_clears_the_hazard_slots() {
    Diff::new(entry!(0x0052_9000, fallout_shared::clear_hazard_slots(u32)))
        .cases()
        .setup(|e, _| {
            let cursor = e.mem.alloc(0x1c);
            let slots = e.mem.alloc(0xc);
            e.mem.write(slots, &[0xff; 12]);
            for i in 0..3 {
                e.mem.set_u32(cursor + 4 + 4 * i, slots + 4 * i);
            }
            vec![cursor]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// run_0052a980
// ---------------------------------------------------------------------------

#[test]
fn fs_0052a980_formats_the_temp_text() {
    Diff::new(entry!(0x0052_a980, fallout_shared::format_temp(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0x9000, 0x9100])])
        .setup(|e, case| {
            e.register(0x0040_6d00, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            vec![0x1234, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052a9b0_appends_an_item() {
    Diff::new(entry!(0x0052_a9b0, fallout_shared::append_item(u32, u32)))
        .cases()
        .inputs(&[Input::Of(&[0x33, 0x44]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            let (last_has_item, refuse) = (case.word(1), case.word(2));
            e.register_double(0x0082_2510, move |_, _| ret(refuse));
            e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0063_17f0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(0x006e_5cc0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            e.mem.set_u32(first, 0x11);
            e.mem.set_u32(first + 4, second);
            e.mem.set_u32(second, last_has_item);
            e.mem.set_u32(second + 4, 0);
            vec![first, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052aa80_compares_the_first_word() {
    Diff::new(entry!(0x0052_aa80, fallout_shared::word_differs(u32, u32) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let object = alloc_words(e, 4, &[case.word(1)]);
            vec![object, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052aaa0_constructs_the_climate() {
    Diff::new(entry!(0x0052_aaa0, fallout_shared::construct_climate(u32) -> u32))
        .cases()
        .setup(|e, _| {
            for address in [
                0x0048_3370,
                0x0048_8f50,
                0x0058_22c0,
                0x00ec_782f,
                0x004f_15a0,
                0x0040_3d30,
                0x004a_8f20,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x58);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052ab50_deletes_the_climate() {
    Diff::new(entry!(0x0052_ab50, fallout_shared::deleting_destruct_climate(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            for address in [
                0x0048_3710,
                0x00ec_5fce,
                0x0058_2320,
                0x0048_9070,
                0x0048_3630,
                0x0040_1030,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x58);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052ab80_destructs_the_climate() {
    Diff::new(entry!(0x0052_ab80, fallout_shared::destruct_climate(u32)))
        .cases()
        .setup(|e, _| {
            for address in [
                0x0048_3710,
                0x00ec_5fce,
                0x0058_2320,
                0x0048_9070,
                0x0048_3630,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x58);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052ac20_initialises_the_climate() {
    Diff::new(entry!(0x0052_ac20, fallout_shared::init_climate(u32)))
        .cases()
        .setup(|e, _| {
            e.register(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret::default()
            });
            e.register(0x004a_8f20, |_, a| ret(a[0] & a[1]));
            let this = e.mem.alloc(0x58);
            e.mem.set_u8(this + 0x55, 0xff);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0052ac50_keeps_the_top_bits() {
    Diff::new(entry!(
        0x0052_ac50,
        fallout_shared::set_climate_flag_bits(u32, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 3, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x004a_8f20, |_, a| ret(a[0] & a[1] ^ 0x10005));
        let this = e.mem.alloc(0x58);
        e.mem.set_u8(this + 0x55, 0x7f);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_0052b6a0
// ---------------------------------------------------------------------------

const TYPE_TES_IMAGE_SPACE: u32 = 0x0118_4154;
const COPY_BYTES: u32 = 0x0040_1460;
const MEMCMP: u32 = 0x00ec_4835;

/// The cast to `TESImageSpace`: as [`cast_double`], for its own target type.
fn image_space_cast(e: &mut Engine) {
    e.register(RT_DYNAMIC_CAST, |e, a| {
        assert_eq!(a[1..], [0, TYPE_TES_FORM, TYPE_TES_IMAGE_SPACE, 0]);
        let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
        ret(form)
    });
}

#[test]
fn fs_0052b780_sets_the_image_space_defaults() {
    Diff::new(entry!(
        0x0052_b780,
        fallout_shared::set_image_space_defaults(u32)
    ))
    .cases()
    .setup(|e, _| {
        e.map(0x0101_6000, 0x1000);
        e.map(0x0101_8000, 0x1000);
        e.map(0x0101_d000, 0x1000);
        e.map(0x0102_1000, 0x1000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0102_d000, 0x1000);
        for (global, bits) in [
            (0x0101_6248, 0x3f00_0000),
            (0x0101_8f98, 0x40e0_0000),
            (0x0102_2154, 0x4010_0000),
            (0x0102_212c, 0x3e66_6666),
            (0x0101_6088, 0x3fc0_0000),
            (0x0102_1c9c, 0x3cf5_c28f),
            (0x0101_df44, 0x3e4c_cccd),
            (0x0101_8238, 0x3f33_3333),
            (0x0102_d934, 0x3ca3_d70a),
            (0x0101_84f4, 0x4020_0000),
            (0x0102_d930, 0x3e57_0a3d),
            (0x0102_d92c, 0x7f80_0001),
        ] {
            e.mem.set_u32(global, bits);
        }
        let this = e.mem.alloc(0xb0);
        e.mem.write(this, &[0xaa; 0xb0]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0052b6a0_copies_an_image_space() {
    Diff::new(entry!(
        0x0052_b6a0,
        fallout_shared::copy_image_space(u32, u32)
    ))
    .cases()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        image_space_cast(e);
        e.register(COPY_ALL_COMPONENTS, |_, _| Ret::default());
        e.register(COPY_BYTES, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, e.mem.u8(a[1] + i));
            }
            Ret::default()
        });
        let this = e.mem.alloc(0xb0);
        let other = e.mem.alloc(0xb0);
        e.mem.set_u32(other + 0xc, case.word(0));
        for i in 0..0x20 {
            e.mem.set_u8(other + 0x18 + i, (i + 1) as u8);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0052b700_compares_an_image_space() {
    Diff::new(entry!(0x0052_b700, fallout_shared::image_space_differs(u32, u32) -> bool))
        .cases()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            image_space_cast(e);
            e.register(COMPARE_ALL_COMPONENTS, |e, a| ret(e.mem.u32(a[1] + 0x10)));
            e.register(MEMCMP, |e, a| {
                let mut order = 0u32;
                for i in 0..a[2] {
                    let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
                    if x != y {
                        order = u32::from(x) - u32::from(y);
                        break;
                    }
                }
                ret(order)
            });
            let this = e.mem.alloc(0xb0);
            let other = e.mem.alloc(0xb0);
            e.mem.set_u32(other + 0xc, case.word(0));
            e.mem.set_u32(other + 0x10, case.word(1));
            e.mem.set_u32(this + 0x18, case.word(2));
            e.mem.set_u32(other + 0x18, 0);
            vec![this, other]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// run_00531720
// ---------------------------------------------------------------------------

/// Four floats at `at`, from the case's words: each the bit pattern at `FLOATS[index]`.
const FLOATS: [u32; 6] = [
    0x3f80_0000,
    0xbfc0_0000,
    0x0000_0000,
    0x7f80_0001,
    0x7fc1_2345,
    0x8000_0000,
];

/// A four-float block of the case's picks.
fn four_floats(e: &mut Engine, picks: [u32; 4]) -> u32 {
    let block = e.mem.alloc(0x10);
    for (i, pick) in picks.iter().enumerate() {
        e.mem
            .set_u32(block + 4 * i as u32, FLOATS[*pick as usize % FLOATS.len()]);
    }
    block
}

#[test]
fn fs_00532e40_adds_four_floats() {
    Diff::new(entry!(0x0053_2e40, fallout_shared::add_four(u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, case| {
            let pick = case.word(0);
            let a = four_floats(e, [pick, pick + 1, pick + 2, pick + 3]);
            let b = four_floats(e, [pick + 3, pick + 2, pick + 1, pick]);
            let out = e.mem.alloc(0x10);
            if case.word(1) == 0 {
                vec![a, out, b]
            } else {
                // The sum into the second operand itself.
                vec![a, b, b]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00532ec0_subtracts_four_floats() {
    Diff::new(entry!(0x0053_2ec0, fallout_shared::subtract_four(u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let pick = case.word(0);
            let a = four_floats(e, [pick, pick + 1, pick + 2, pick + 3]);
            let b = four_floats(e, [pick + 3, pick + 2, pick + 1, pick]);
            let out = e.mem.alloc(0x10);
            vec![a, out, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00532f60_multiplies_four_floats() {
    Diff::new(entry!(0x0053_2f60, fallout_shared::multiply_four(u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&FLOATS)])
        .setup(|e, case| {
            let pick = case.word(0);
            let a = four_floats(e, [pick, pick + 1, pick + 2, pick + 3]);
            let out = e.mem.alloc(0x10);
            vec![a, out, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00532f40_scales_four_floats() {
    Diff::new(entry!(0x0053_2f40, fallout_shared::scale_four(u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            let value = four_floats(e, [1, 2, 0, 3]);
            let answer = e.mem.alloc(0x10);
            vec![answer, case.word(0), value]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00532fd0_scales_into_the_answer() {
    Diff::new(entry!(0x0053_2fd0, fallout_shared::scale_four_into(u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            let answer = e.mem.alloc(0x10);
            e.register(0x004a4f40, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[0] + 4 * i) ^ a[2]);
                }
                Ret::default()
            });
            vec![answer, case.word(0), e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00532ff0_answers_the_object() {
    Diff::new(entry!(0x0053_2ff0, fallout_shared::modifier_default() -> u32))
        .cases()
        .setup(|e, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn fs_005330a0_resets_the_modifier() {
    Diff::new(entry!(0x0053_30a0, fallout_shared::reset_modifier(u32)))
        .cases()
        .setup(|e, _| {
            e.map(0x0102_1000, 0x1000);
            e.mem.set_f32(0x0102_1d84, 0.75);
            e.put_vtable(0x0e01_0000, &[0x0e01_0100, 0, 0, 0, 0, 0x0e01_0114]);
            e.register(0x0e01_0100, |_, _| Ret::default());
            e.register(0x0e01_0114, |_, _| Ret::default());
            e.register(0x004f5d90, |_, _| Ret::default());
            let this = e.mem.alloc(0x704);
            e.mem.set_u32(this, 0x0e01_0000);
            e.mem.set_u32(this + 0x700, 0x8800);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00533000_reads_the_member_object() {
    Diff::new(entry!(0x0053_3000, fallout_shared::read_member_outputs(u32, u32, u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            let outs = e.mem.alloc(0xc);
            let object = e.mem.alloc(0x18);
            e.mem.set_u32(object + 8, 8);
            e.mem.set_u32(object + 0xc, 0xc);
            e.mem.set_u32(object + 0x10, 0x10);
            e.mem.set_u8(object + 0x14, 0x14);
            e.mem
                .set_u32(this + 0x10, if case.word(0) == 0 { 0 } else { object });
            vec![this, outs, outs + 4, outs + 8]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00533060_writes_the_member_outputs() {
    Diff::new(entry!(0x0053_3060, fallout_shared::member_outputs(u32, u32, u32, u32) -> u32))
        .cases()
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            for (offset, value) in [(8u32, 0x11u32), (0xc, 0x22), (0x10, 0x33), (0x14, 0x44)] {
                e.mem.set_u32(this + offset, value);
            }
            let outs = e.mem.alloc(0xc);
            vec![this, outs, outs + 4, outs + 8]
        })
        .run()
        .assert_same();
}

const BLEND_INTERPOLATOR_VTABLE: u32 = 0x0e10_0000;
const BLEND_VALUE_SLOT: u32 = 0x0e10_1000;
const BLEND_COLOR_SLOT: u32 = 0x0e10_2000;
const BLEND_OBJECT_VTABLE: u32 = 0x0e10_3000;
const BLEND_OBJECT_SLOT_BC: u32 = 0x0e10_4000;

/// The world of `00532220`: the interpolators' vtable (slot 0x9c writes a value, 0x90 a colour),
/// the manager, an object's vtable, the point operators and a double for every manager call.
fn blend_world(e: &mut Engine) {
    e.map(0x0101_1000, 0x1000);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.map(0x0101_8000, 0x1000);
    e.mem.set_f32(0x0101_8f98, 3.0);
    let mut slots = vec![0u32; 0x28];
    slots[0x90 / 4] = BLEND_COLOR_SLOT;
    slots[0x9c / 4] = BLEND_VALUE_SLOT;
    e.put_vtable(BLEND_INTERPOLATOR_VTABLE, &slots);
    e.register(BLEND_VALUE_SLOT, |e, a| {
        e.mem.set_f32(a[3], 2.0);
        Ret::default()
    });
    e.register(BLEND_COLOR_SLOT, |e, a| {
        e.mem.set_f32(a[3] + 0xc, 2.0);
        Ret::default()
    });
    e.register(0x004e_3270, |_, _| 0x9900u32.into_ret());
    let mut object_slots = vec![0u32; 0x30];
    object_slots[0xbc / 4] = BLEND_OBJECT_SLOT_BC;
    e.put_vtable(BLEND_OBJECT_VTABLE, &object_slots);
    e.register(BLEND_OBJECT_SLOT_BC, |_, _| Ret::default());
    e.register(0x0045_2dc0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register(0x004a_4f40, |_, a| a[1].into_ret());
    e.register(0x004e_8880, |e, a| {
        e.mem.set_u32(a[1], e.mem.u32(a[0]) ^ e.mem.u32(a[2]));
        e.mem
            .set_u32(a[1] + 4, e.mem.u32(a[0] + 4) ^ e.mem.u32(a[2] + 4));
        a[1].into_ret()
    });
    e.register(0x004d_fe30, |e, a| {
        e.mem
            .set_u32(a[1], e.mem.u32(a[0]).wrapping_add(e.mem.u32(a[2])));
        e.mem.set_u32(
            a[1] + 4,
            e.mem.u32(a[0] + 4).wrapping_add(e.mem.u32(a[2] + 4)),
        );
        a[1].into_ret()
    });
    for address in [
        0x0041_4430,
        0x00b8_cb30,
        0x00b8_b540,
        0x00b8_b610,
        0x00b8_af10,
        0x00b8_afb0,
        0x00b8_b000,
        0x00b8_b760,
        0x00b8_b0d0,
        0x00b8_b8d0,
        0x00b8_af60,
        0x00b8_b1c0,
        0x00b8_bb70,
        0x0053_30e0,
    ] {
        e.register(address, |_, _| Ret::default());
    }
}

/// A modifier: 42 pair interpolators, two colours and eleven singles, all of the test vtable;
/// its time position on, a length of 4 and the byte at +0x101 as `flag`.
fn blend_modifier(e: &mut Engine, flag: u8) -> u32 {
    let this = e.mem.alloc(0x700);
    for index in 0..0x2a {
        e.mem
            .set_u32(this + 0x114 + 0x18 * index, BLEND_INTERPOLATOR_VTABLE);
    }
    for offset in [
        0x534u32, 0x558, 0x504, 0x51c, 0x57c, 0x594, 0x5ac, 0x5c4, 0x5dc, 0x5f4, 0x60c, 0x624,
        0x63c,
    ] {
        e.mem.set_u32(this + offset, BLEND_INTERPOLATOR_VTABLE);
    }
    e.mem.set_u8(this + 0x20, 1);
    e.mem.set_f32(this + 0x24, 4.0);
    e.mem.set_u8(this + 0x101, flag);
    this
}

#[test]
fn fs_00532220_blends_the_modifiers() {
    Diff::new(entry!(
        0x0053_2220,
        fallout_shared::blend_modifiers(u32, u32, u32, u32, u32, u32, u32)
    ))
    .cases()
    .inputs(&[
        // The position, the flags (bit 0: null first, bit 1: null second, bit 2: an object),
        // the strength's start and end.
        Input::Of(&[0, 0x3f00_0000, 0x3f80_0000, 0x7f80_0001]),
        Input::Of(&[0, 1, 2, 3, 4, 7]),
        Input::Of(&[0x3f80_0000, 0x4000_0000]),
        Input::Of(&[0x4040_0000, 0x4080_0000]),
    ])
    .setup(|e, case| {
        blend_world(e);
        // The global modifier the null ones stand for: every offset a vtable.
        e.map(0x011c_9000, 0x1000);
        for offset in (0..0x700).step_by(4) {
            e.mem
                .set_u32(0x011c_9750 + offset, BLEND_INTERPOLATOR_VTABLE);
        }
        let first = if case.word(1) & 1 == 0 {
            blend_modifier(e, 1)
        } else {
            0
        };
        let second = if case.word(1) & 2 == 0 {
            blend_modifier(e, 0x7f)
        } else {
            0
        };
        let object = if case.word(1) & 4 != 0 {
            let object = e.mem.alloc(0x30);
            e.mem.set_u32(object, BLEND_OBJECT_VTABLE);
            object
        } else {
            0
        };
        vec![
            case.word(0),
            first,
            second,
            case.word(2),
            case.word(3),
            object,
            object,
        ]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_00555be0
// ---------------------------------------------------------------------------

#[test]
fn fs_00556850_reads_bit_0_at_0x25() {
    Diff::new(entry!(0x0055_6850, fallout_shared::cell_skip_flag(u32) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 0xfe, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x28);
            e.mem.set_u8(this + 0x25, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00555be0_clears_the_seen_data() {
    Diff::new(entry!(0x0055_5be0, fallout_shared::clear_seen_data(u32)))
        .cases()
        .setup(|e, _| {
            e.register(0x0046_10d0, |_, a| ret(a[0] + 0x44));
            e.register(0x0042_1940, |_, _| Ret::default());
            e.put_vtable(0x0e02_0000, &[0; 0x14]);
            e.mem.set_u32(0x0e02_004c, 0x0e02_004c);
            e.register(0x0e02_004c, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this, 0x0e02_0000);
            e.mem.set_u8(this + 0x25, 0xff);
            vec![this]
        })
        .run()
        .assert_same();
}

/// The world of the seen-data update: the player and last-position pages, the seen distance
/// (200), and the doubles of every callee. `distance_at` holds the seen distance's float.
fn seen_world(e: &mut Engine) -> u32 {
    e.map(0x011d_e000, 0x1000);
    e.map(0x011c_a000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_f64(0x0101_7a10, 4096.0);
    let distance = e.mem.alloc(4);
    e.mem.set_f32(distance, 200.0);
    e.register_double(0x0040_3e20, move |_, _| ret(distance));
    e.register(0x0040_6d90, |_, a| ret(f32::from_bits(a[0]) as i32 as u32));
    e.register(0x0045_2dc0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        ret(a[0])
    });
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register(0x0040_1050, |_, _| Ret::default());
    e.register(0x0042_5fd0, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 0x30) == 1))
    });
    distance
}

#[test]
fn fs_00555f60_updates_a_cell() {
    Diff::new(entry!(
        0x0055_5f60,
        fallout_shared::update_cell_seen_data(u32, u32)
    ))
    .cases()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        seen_world(e);
        let interior = case.word(0) != 0;
        let skip = case.word(1) != 0;
        let has_seen = case.word(2) != 0;
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 0x30, u8::from(interior));
        e.mem.set_u8(this + 0x25, u8::from(skip));
        let position = e.mem.alloc(0xc);
        e.mem.set_f32(position, 2100.0);
        e.mem.set_f32(position + 4, 3000.0);
        e.mem.set_f32(position + 8, 1.0);
        e.put_vtable(0x0e03_0000, &[0; 0x13]);
        e.mem.set_u32(0x0e03_0048, 0x0e03_0100);
        e.register(0x0e03_0100, |_, _| Ret::default());
        e.mem.set_u32(this, 0x0e03_0000);
        e.register(0x0055_5ad0, |_, _| Ret::default());
        e.register(0x0055_5b10, |_, _| Ret::default());
        e.register(0x0055_6ef0, |_, a| ret(0x5000u32.wrapping_add(a[1] << 4)));
        e.register(0x0045_2dc0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[2]);
            ret(a[0])
        });
        e.register_double(0x0055_5bc0, move |_, _| {
            ret(if has_seen { 0x6000 } else { 0 })
        });
        e.register(0x0040_1000, |_, _| ret(0x6100));
        e.register(0x0087_9940, |_, a| ret(a[0] + 1));
        e.register(0x0046_10d0, |_, a| ret(a[0] + 0x44));
        e.register(0x0042_1940, |_, _| Ret::default());
        e.register(0x0054_4c30, |_, _| ret(2));
        e.register(0x0054_4c60, |_, _| ret(3));
        e.register(0x0087_9ad0, |_, _| ret(1));
        e.register(0x0055_5be0, |_, _| Ret::default());
        e.register(0x0054_4440, |_, _| Ret::default());
        vec![this, position]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_0055a240
// ---------------------------------------------------------------------------

#[test]
fn fs_0055a290_forwards_this() {
    Diff::new(entry!(
        0x0055_a290,
        fallout_shared::forward_to_member_destructor(u32)
    ))
    .cases()
    .setup(|e, _| {
        e.register(0x0055_a2b0, |_, _| Ret::default());
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0055a240_deletes_the_object() {
    Diff::new(entry!(0x0055_a240, fallout_shared::deleting_destructor(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x0055_a2b0, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0055a270_constructs_the_member() {
    Diff::new(entry!(0x0055_a270, fallout_shared::construct_member(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.register(0x0054_acf0, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0055a2b0_destroys_the_member() {
    Diff::new(entry!(0x0055_a2b0, fallout_shared::destruct_member_8(u32)))
        .cases()
        .setup(|e, case| {
            e.register(0x0062_08d0, |e, a| {
                e.mem.set_u32(a[0], 0x4321);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0055a2d0_closes_the_handle() {
    Diff::new(entry!(0x0055_a2d0, fallout_shared::close_handle_4(u32)))
        .cases()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x00fd_f07c, |e, a| {
                e.mem.set_u32(0x0300_0000, a[0]);
                ret(1)
            });
            e.map(0x0300_0000, 0x1000);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// run_00564e00, run_00565090
// ---------------------------------------------------------------------------

const EXTRA_TYPE: u32 = 0x92;
const SET_FLAGS: u32 = 0x0040_3550;
const FIND_EXTRA: u32 = 0x0052_7080;
const EXTRA_LIST: u32 = 0x005d_43c0;
const ADD_EXTRA: u32 = 0x0040_ff60;
const REMOVE_EXTRA: u32 = 0x0041_0140;
const EXTRA_CONSTRUCT: u32 = 0x0041_1e40;
const SET_EXTRA_FLAGS: u32 = 0x0041_fd00;

/// An object with a related object at +0x20 (or none), its word at +8 and a vtable whose slot
/// 0x48 is a double.
fn related_object(e: &mut Engine, flags: u32, related_flags: u32, has_related: bool) -> u32 {
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 8, flags);
    if has_related {
        let other = e.mem.alloc(0x10);
        e.mem.set_u32(other + 8, related_flags);
        e.mem.set_u32(this + 0x20, other);
    }
    e.put_vtable(0x0e04_0000, &[0; 0x13]);
    e.mem.set_u32(0x0e04_0048, 0x0e04_0100);
    e.register(0x0e04_0100, |_, _| Ret::default());
    e.mem.set_u32(this, 0x0e04_0000);
    this
}

#[test]
fn fs_00564e00_tests_the_related_object() {
    Diff::new(entry!(0x0056_4e00, fallout_shared::related_flagged(u32) -> bool))
        .cases()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| vec![related_object(e, 0x1234, case.word(1), case.word(0) != 0)])
        .run()
        .assert_same();
}

#[test]
fn fs_00564e40_tests_bit_8000() {
    Diff::new(entry!(0x0056_4e40, fallout_shared::flag_8000(u32) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 0x8000, 0x7fff, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00564e60_tests_the_flag_or_the_related_object() {
    Diff::new(entry!(0x0056_4e60, fallout_shared::flag_8000_or_related(u32) -> bool))
        .cases()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            vec![related_object(
                e,
                case.word(0) * 0x8000,
                case.word(1),
                case.word(2) != 0,
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00564eb0_sets_bit_8000() {
    Diff::new(entry!(0x0056_4eb0, fallout_shared::set_flag_8000(u32, u8)))
        .cases()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(SET_FLAGS, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, 0x1234_8001);
            let _ = case;
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00564f00_tests_extra_flag_2() {
    Diff::new(entry!(0x0056_4f00, fallout_shared::extra_flag_2(u32) -> bool))
        .cases()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let extra = e.mem.alloc(0x14);
            e.mem.set_u32(extra + 0xc, case.word(1));
            let present = case.word(0) != 0;
            e.register_double(FIND_EXTRA, move |_, _| ret(if present { extra } else { 0 }));
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

/// The world of the extra-data setters: the reference object, its extra list and the doubles
/// that keep the extra in the object's word at +0x50.
fn extra_setter_world(e: &mut Engine, existing: u32, flags: u32) -> u32 {
    let this = e.mem.alloc(0x60);
    e.put_vtable(0x0e05_0000, &[0; 0x13]);
    e.mem.set_u32(0x0e05_0048, 0x0e05_0100);
    e.register(0x0e05_0100, |_, _| Ret::default());
    e.mem.set_u32(this, 0x0e05_0000);
    e.mem.set_u32(this + 0x50, existing);
    e.register(FIND_EXTRA, |e, a| ret(e.mem.u32(a[0] + 0x50)));
    e.register(EXTRA_LIST, |_, a| ret(a[0] + 0x44));
    e.register(ADD_EXTRA, |e, a| {
        e.mem.set_u32(a[0] - 0x44 + 0x50, a[1]);
        ret(a[1])
    });
    e.register(REMOVE_EXTRA, |e, a| {
        e.mem.set_u32(a[0] - 0x44 + 0x50, 0);
        Ret::default()
    });
    e.register(0x0040_1000, |e, _| ret(e.mem.alloc(0x14)));
    e.register(EXTRA_CONSTRUCT, |_, a| ret(a[0]));
    e.register(SET_EXTRA_FLAGS, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    if existing != 0 {
        e.mem.set_u32(existing + 0xc, flags);
    }
    this
}

#[test]
fn fs_00564f40_sets_extra_flag_2() {
    Diff::new(entry!(
        0x0056_4f40,
        fallout_shared::set_extra_flag_2(u32, u8)
    ))
    .cases()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let existing = if case.word(0) != 0 {
            e.mem.alloc(0x14)
        } else {
            0
        };
        let this = extra_setter_world(e, existing, case.word(1));
        vec![this, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00565090_tests_extra_flag_8() {
    Diff::new(entry!(0x0056_5090, fallout_shared::extra_flag_8(u32) -> bool))
        .cases()
        .inputs(&[Input::Flag, Input::Of(&[0, 8, 0x10, 0xff])])
        .setup(|e, case| {
            let extra = e.mem.alloc(0x14);
            e.mem.set_u32(extra + 0xc, case.word(1));
            let present = case.word(0) != 0;
            e.register_double(FIND_EXTRA, move |_, _| ret(if present { extra } else { 0 }));
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005651e0_tests_form_flag_80000() {
    Diff::new(entry!(0x0056_51e0, fallout_shared::form_flag_80000(u32) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 0x80000, 0x7ffff, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005650d0_sets_extra_flag_8() {
    Diff::new(entry!(
        0x0056_50d0,
        fallout_shared::set_extra_flag_8(u32, u8)
    ))
    .cases()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let existing = if case.word(0) != 0 {
            e.mem.alloc(0x14)
        } else {
            0
        };
        let this = extra_setter_world(e, existing, case.word(1));
        vec![this, 8]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// run_0057cb20, run_0057cbe0
// ---------------------------------------------------------------------------

#[test]
fn fs_0057cb20_releases_the_array() {
    Diff::new(entry!(
        0x0057_cb20,
        fallout_shared::release_havok_array(u32, u32)
    ))
    .cases()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x0062_6870, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        e.register(0x0062_a100, |e, a| ret(e.mem.u32(a[0] + 8) & 0x3fff_ffff));
        e.register(0x0057_cc10, |_, _| Ret::default());
        let array = e.mem.alloc(0xc);
        e.mem.set_u32(array, 0x5000);
        e.mem
            .set_u32(array + 8, if case.word(0) != 0 { 8 } else { 0x8000_0004 });
        vec![array, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0057cc10_frees_through_slot_10() {
    Diff::new(entry!(
        0x0057_cc10,
        fallout_shared::free_block(u32, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.put_vtable(0x0e06_0000, &[0, 0, 0, 0, 0x0e06_0100]);
        e.register(0x0e06_0100, |_, _| Ret::default());
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, 0x0e06_0000);
        vec![this, 0x6000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0057cc40_removes_the_tail() {
    Diff::new(entry!(0x0057_cc40, fallout_shared::remove_tail(u32, u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.register(0x0055_9a40, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register(0x004a_4930, |e, a| {
                e.mem.set_u32(a[1], 0xdead);
                Ret::default()
            });
            e.register(0x0045_cec0, |e, a| {
                e.mem.set_u32(a[0], 0xbeef);
                Ret::default()
            });
            let list = e.mem.alloc(0xc);
            let answer = e.mem.alloc(4);
            e.mem.set_u32(list + 8, case.word(0));
            if case.word(0) != 0 {
                let first = e.mem.alloc(0xc);
                let second = e.mem.alloc(0xc);
                e.mem.set_u32(first, second);
                e.mem.set_u32(second + 4, first);
                e.mem.set_u32(second + 8, 0x2222);
                e.mem.set_u32(list, first);
                e.mem.set_u32(list + 4, second);
            }
            vec![list, answer]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057ce60_reads_the_size_word() {
    Diff::new(entry!(0x0057_ce60, fallout_shared::size_word() -> u32))
        .cases()
        .setup(|e, _| {
            e.map(0x011c_9000, 0x1000);
            e.mem.set_u32(0x011c_9f6c, 0x1234_5678);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057ce70_stores_the_float_pair() {
    Diff::new(entry!(
        0x0057_ce70,
        fallout_shared::set_float_pair(u32, u32)
    ))
    .cases()
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        e.map(0x0120_0000, 0x1000);
        vec![case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0057ce90_releases_users() {
    Diff::new(entry!(0x0057_ce90, fallout_shared::release_user(u32)))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x011c_9000, 0x2000);
            e.mem.set_u32(0x011c_a444, case.word(0));
            e.mem.set_u32(0x011c_a43c, 0x5000);
            e.mem.set_u32(0x011c_a440, 0x6000);
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057cd10_makes_users() {
    Diff::new(entry!(0x0057_cd10, fallout_shared::make_user(u32) -> u32))
        .cases()
        .setup(|e, _| {
            e.map(0x011c_9000, 0x2000);
            e.map(0x0120_0000, 0x1000);
            e.mem.set_u32(0x011c_9f6c, 4);
            e.mem.set_u32(0x011c_a444, 0);
            let divisor = e.mem.alloc(4);
            e.mem.set_i32(divisor, 0x80);
            e.register_double(0x0043_d4d0, move |_, _| ret(divisor));
            let first = e.mem.alloc(4);
            let second = e.mem.alloc(4);
            e.mem.set_f32(first, 2.0);
            e.mem.set_f32(second, 3.0);
            e.register_double(0x0040_3e20, move |_, a| {
                ret(if a[0] == 0x011c_a510 { first } else { second })
            });
            e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0040_1050, |_, _| Ret::default());
            vec![0x5000]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// run_0057d090
// ---------------------------------------------------------------------------

#[test]
fn fs_0057d090_reads_the_word() {
    Diff::new(entry!(0x0057_d090, fallout_shared::word_source() -> u32))
        .cases()
        .setup(|e, _| {
            e.map(0x011c_6000, 0x1000);
            e.mem.set_u32(0x011c_6224, 0x1234_5678);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057dd70_wraps_the_sqrt() {
    Diff::new(entry!(0x0057_dd70, fallout_shared::sqrt_estimate(f32) -> f32))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.register(0x00ec_a590, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057dd90_rounds_the_sqrt() {
    Diff::new(entry!(0x0057_dd90, fallout_shared::sqrt_rounded(f32) -> f32))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.register(0x00ec_a590, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057ddb0_packs_the_point() {
    Diff::new(entry!(0x0057_ddb0, fallout_shared::point_key(u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.register(0x0040_4040, |_, a| Ret {
                st0: f32::from_bits(a[0]) as f64,
                ..Ret::default()
            });
            e.register(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                ret(value as i32 as u32)
            });
            let point = e.mem.alloc(12);
            let floats = [
                (3.7f32, -2.2f32),
                (-1.0, 70000.0),
                (f32::NAN, f32::INFINITY),
                (0.0, -0.0),
                (f32::MAX, f32::MIN),
            ];
            let (x, y) = floats[case.word(0) as usize % floats.len()];
            e.mem.set_f32(point, x);
            e.mem.set_f32(point + 4, y);
            vec![point]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057e960_wraps_the_table_index() {
    Diff::new(entry!(0x0057_e960, fallout_shared::table_value(f32) -> f32))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.map(0x0102_8000, 0x1000);
            e.map(0x011c_a000, 0x1000);
            e.map(0x011f_4000, 0x2000);
            e.mem.set_f64(0x0102_8338, 512.0);
            e.mem.set_f32(0x011c_a4bc, 512.0);
            for i in 0..512u32 {
                e.mem.set_u32(0x011f_4ae0 + 4 * i, 0x3f00_0000 ^ i);
            }
            e.mem.set_u32(0x011f_4ae0 + 4, 0x7f80_0001);
            e.register(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                ret(value as i32 as u32)
            });
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057e9c0_writes_the_water_defaults() {
    Diff::new(entry!(
        0x0057_e9c0,
        fallout_shared::water_shader_defaults(u32)
    ))
    .cases()
    .setup(|e, _| {
        e.map(0x0101_0000, 0x10000);
        e.map(0x0102_0000, 0x10000);
        e.map(0x0103_1000, 0x1000);
        for (i, addr) in [
            0x0101_e2bcu32,
            0x0102_49d8,
            0x0101_6248,
            0x0101_b268,
            0x0103_13d4,
            0x0101_3974,
            0x0101_8180,
            0x0102_31a4,
            0x0101_62c0,
            0x0101_3ea4,
            0x0102_31a8,
            0x0101_7b78,
            0x0101_81bc,
            0x0101_6410,
            0x0101_b2d0,
            0x0102_2958,
            0x0101_3d84,
        ]
        .iter()
        .enumerate()
        {
            e.mem.set_u32(*addr, 0x3f00_0000 + i as u32);
        }
        e.mem.set_u32(0x0102_49d8, 0x7f80_0001);
        let this = e.mem.alloc(0xc4);
        e.mem.write(this, &[0xaa; 0xc4]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00540b70_releases_the_buffer() {
    Diff::new(entry!(
        0x0054_0b70,
        fallout_shared::release_buffer(u32, u32)
    ))
    .cases()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x0062_a120, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        e.register(0x0062_a100, |e, a| ret(e.mem.u32(a[0] + 8) & 0x3fff_ffff));
        e.register(0x0054_0c20, |_, _| Ret::default());
        let this = e.mem.alloc(0xc);
        e.mem.set_u32(this, 0x0abc_0000);
        e.mem.set_u32(this + 4, 7);
        e.mem.set_u32(
            this + 8,
            if case.word(0) != 0 {
                0x4000_0020
            } else {
                0x8000_0020
            },
        );
        vec![this, 0x0555_0000]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00540c20_calls_slot_10() {
    Diff::new(entry!(
        0x0054_0c20,
        fallout_shared::release_slot(u32, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.put_vtable(0x0e07_0000, &[0, 0, 0, 0, 0x0e07_0100]);
        e.register(0x0e07_0100, |_, _| Ret::default());
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, 0x0e07_0000);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00541570_reads_byte_1c() {
    Diff::new(entry!(0x0054_1570, fallout_shared::byte_1c(u32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 0x81, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1c, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00541590_reads_byte_1f() {
    Diff::new(entry!(0x0054_1590, fallout_shared::byte_1f(u32) -> u8))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 0x42, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1f, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_0057d4f0_places_a_cell() {
    Diff::new(entry!(
        0x0057_d4f0,
        fallout_shared::place_cell(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32)
    ))
    .cases()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x011c_9000, 0x2000);
        e.mem.set_u32(0x011c_a534, case.word(0));
        e.mem.set_u32(0x011c_9f6c, 8);
        e.register(0x0096_a2d0, |_, _| Ret::default());
        e.register(0x0053_a510, |_, _| Ret::default());
        e.register(0x0046_ffb0, |_, _| Ret::default());
        vec![
            0,
            0x1000,
            0,
            0,
            0,
            0,
            0,
            0,
            100.0f32.to_bits(),
            500.0f32.to_bits(),
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_0057de00_scatters_points() {
    Diff::new(entry!(
        0x0057_de00,
        fallout_shared::scatter_points_entry(
            u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, u16, u32, f32,
            u8, u8
        )
    ))
    .cases()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        for page in [
            0x0101_1000,
            0x0101_4000,
            0x0102_1000,
            0x0102_3000,
            0x0102_8000,
            0x0103_0000,
            0x0103_1000,
            0x011c_9000,
            0x011c_a000,
            0x011d_e000,
            0x011f_4000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f32(0x0101_45a8, 1.0);
        e.mem.set_f64(0x0102_1928, 3.0);
        e.mem
            .set_f64(0x0102_3128, f64::from_bits(0x3f91_df46_a000_0000));
        e.mem.set_f64(0x0102_8338, 512.0);
        e.mem.set_f64(0x0103_10c0, 0.0);
        e.mem.set_f64(0x0103_1140, 32768.0);
        e.mem.set_f64(0x0103_1148, 0.01);
        e.mem.set_f64(0x0103_0ec0, 100.0);
        e.mem.set_f64(0x0103_1138, 0.3);
        e.mem.set_f64(0x0103_1130, 0.6);
        e.mem.set_f64(0x0103_1128, 0.1);
        e.mem.set_f32(0x011c_a4bc, 512.0);
        e.mem.set_u32(0x011d_ea10, 0x1234);
        let points = e.mem.alloc(0x100);
        let shades = e.mem.alloc(0x100);
        e.mem.set_u32(0x011c_a43c, points);
        e.mem.set_u32(0x011c_a440, shades);
        let known = case.word(0);
        e.register_double(0x00b6_1940, move |_, _| ret(known));
        e.register(0x0053_94a0, |_, _| ret(1));
        e.register(0x0043_d4d0, |_, _| ret(0x0300_0000));
        e.map(0x0300_0000, 0x1000);
        e.mem.set_i32(0x0300_0000, 512);
        e.register(0x0053_a510, |_, _| Ret::default());
        let scratch = e.mem.alloc(0x40);
        e.register_double(0x0043_9e90, move |_, _| ret(scratch));
        e.register(0x0040_6d90, |_, a| ret(f32::from_bits(a[0]) as i32 as u32));
        e.register(0x0094_4460, |_, _| ret(0));
        e.register(0x004d_fea0, |_, _| Ret::default());
        e.register(0x0040_4040, |_, a| Ret {
            st0: f32::from_bits(a[0]) as f64,
            ..Ret::default()
        });
        e.register(0x0053_b550, |_, _| ret(1));
        e.register(0x0045_72e0, |e, a| {
            e.mem.set_f32(a[2], 0.0);
            Ret::default()
        });
        e.register(0x0053_caf0, |_, _| Ret::default());
        e.register(0x0045_73f0, |_, _| Ret::default());
        e.register(0x004a_0c10, |_, _| Ret::default());
        e.register(0x0041_4430, |e, a| {
            for word in 0..4 {
                e.mem.set_u32(a[0] + 4 * word, a[1 + word as usize]);
            }
            Ret::default()
        });
        e.register(0x0053_fa10, |_, _| Ret::default());
        e.register(0x00b6_2de0, |_, _| Ret::default());
        e.register(0x0063_3c90, |_, _| Ret::default());
        e.register(0x0045_cec0, |_, _| Ret::default());
        e.register(0x0040_4eb0, |_, _| Ret::default());
        e.register(0x0040_4ee0, |_, _| Ret::default());
        e.register(0x00ec_62c0, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            ret(value as i32 as u32)
        });
        let entry = e.mem.alloc(0x40);
        e.mem.set_f32(entry + 8, 1024.0);
        let heights = e.mem.alloc(9 * 4);
        for i in 0..9 {
            e.mem.set_f32(heights + 4 * i, 1.0);
        }
        let point = e.mem.alloc(0x20);
        vec![
            0,
            0,
            0,
            0,
            0,
            point,
            0,
            0,
            0,
            0,
            entry,
            heights,
            0,
            100.0f32.to_bits(),
            0,
            0,
            0.0f32.to_bits(),
            0,
            0,
        ]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// forms-029: run_00590d00 (the message form, BGSMusicType, BGSRadiationStage)
// ---------------------------------------------------------------------------

use std::cell::RefCell;
use std::rc::Rc;

/// A `BSSimpleList`-shaped list with its head at `head`: each item is its own node at a heap
/// address, except a null item, which stays a zero word.
fn f29_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut next = 0;
    for &item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    if items.is_empty() {
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
    } else {
        e.mem.set_u32(head, e.mem.u32(next));
        e.mem.set_u32(head + 4, e.mem.u32(next + 4));
    }
}

/// The list's count: the nodes up to the first null one with a zero item.
fn f29_list_count(e: &Engine, head: u32) -> u32 {
    let mut count = 0;
    let mut node = head;
    while node != 0 && e.mem.u32(node) != 0 {
        count += 1;
        node = e.mem.u32(node + 4);
    }
    count
}

/// A message form with the items `(text word, condition word)`, each in a node.
fn f29_message(e: &mut Engine, items: &[(u32, u32)]) -> u32 {
    let mut next = 0;
    for &(text, condition) in items.iter().rev() {
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(item, text);
        e.mem.set_u32(item + 8, condition);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form + 0x30, next);
    form
}

/// Takes the head node off the list at `a[0]`: the next node's words move up, or both clear.
fn f29_remove_head(e: &mut Engine) {
    e.register_double(0x0063_f7b0, |e, a| {
        let head = a[0];
        let next = e.mem.u32(head + 4);
        if next == 0 {
            e.mem.set_u32(head, 0);
            e.mem.set_u32(head + 4, 0);
        } else {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(head, item);
            e.mem.set_u32(head + 4, after);
        }
        Ret::default()
    });
}

/// The radiation stage doubles: the stages' list at its globals, `DATA` at +0x18 of a stage and
/// the pointer allocator.
fn f29_stages(e: &mut Engine, thresholds: &[u32]) -> Vec<u32> {
    e.map(0x011c_a000, 0x1000);
    let array = e.mem.alloc(4 * thresholds.len().max(1) as u32);
    let mut out = Vec::new();
    for (i, threshold) in thresholds.iter().enumerate() {
        let stage = e.mem.alloc(0x20);
        e.mem.set_u32(stage + 0x18, *threshold);
        e.mem.set_u32(array + 4 * i as u32, stage);
        out.push(stage);
    }
    e.set_global(0x011c_a87c, thresholds.len() as u32);
    e.set_global(0x011c_a880, array);
    e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
    e.register(0x0040_24e0, |e, a| ret(e.mem.alloc(4 * a[0].max(1))));
    e.register(0x0040_1030, |_, _| Ret::default());
    out
}

/// A file whose chunks are `chunks` (type, first data word), answered in order.
fn f29_file(e: &mut Engine, form_type: u32, chunks: Vec<(u32, u32)>, swap: bool) -> u32 {
    let file = e.mem.alloc(0x10);
    let state = Rc::new(RefCell::new((chunks, 0usize)));
    e.register_double(0x0047_2660, move |_, _| ret(form_type));
    let s = state.clone();
    e.register_double(0x0047_26b0, move |_, _| {
        let s = s.borrow();
        ret(s.0.get(s.1).map_or(0, |x| x.0))
    });
    let s = state.clone();
    e.register_double(0x0047_26f0, move |_, _| {
        let mut s = s.borrow_mut();
        s.1 += 1;
        ret(u32::from(s.1 < s.0.len()))
    });
    let s = state.clone();
    e.register_double(0x0047_27f0, move |e, a| {
        let s = s.borrow();
        e.mem.set_u32(a[1], s.0[s.1].1);
        Ret::default()
    });
    let s = state;
    e.register_double(0x0047_2890, move |e, a| {
        let s = s.borrow();
        e.mem.set_u32(a[1], s.0[s.1].1);
        Ret::default()
    });
    e.register(0x0040_1660, |_, _| ret(8));
    e.register_double(0x0040_1680, move |_, _| ret(u32::from(swap)));
    file
}

/// A form whose vtable slots +0x18, +0xE0 and +0x134 are doubles, and whose component at +0x18
/// has a vtable with slot +0x10 a double.
fn f29_form(e: &mut Engine, size: u32) -> u32 {
    let this = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x140);
    for slot in [0x18u32, 0xe0, 0x134] {
        e.mem.set_u32(vtable + slot, 0x0e00_0000 + slot);
        e.register(0x0e00_0000 + slot, |_, _| Ret::default());
    }
    e.mem.set_u32(this, vtable);
    this
}

// The message form's flag tests and setters.

#[test]
fn fs_00590d00_reads_flag_bit_0() {
    Diff::new(entry!(0x0059_0d00, fallout_shared::message_flag_0(u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x38, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00590ed0_reads_flag_bit_1() {
    Diff::new(entry!(0x0059_0ed0, fallout_shared::message_flag_1(u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x38, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00590e80_sets_flag_bit_0() {
    Diff::new(entry!(
        0x0059_0e80,
        fallout_shared::set_message_flag_0(u32, u8)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 0x100, 0xff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0xf0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00590ef0_sets_flag_bit_1() {
    Diff::new(entry!(
        0x0059_0ef0,
        fallout_shared::set_message_flag_1(u32, u8)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 0x100, 0xff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0xf0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// The message form's list.

#[test]
fn fs_005910d0_clears_the_items() {
    Diff::new(entry!(
        0x0059_10d0,
        fallout_shared::clear_message_items(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        f29_remove_head(e);
        e.register(0x0059_1140, |e, a| {
            e.mem.set_u32(a[0], 0xdead_0000 ^ a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        f29_list(e, this + 0x30, &[first, 0, second]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591170_destroys_the_members() {
    Diff::new(entry!(
        0x0059_1170,
        fallout_shared::destruct_message_items(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0068_08b0, |e, a| {
            e.mem.set_u32(a[0], 0x1111_2222);
            Ret::default()
        });
        e.register(0x0040_37d0, |e, a| {
            e.mem.set_u32(a[0], 0x3333_4444);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_005911d0_adds_the_item() {
    Diff::new(entry!(
        0x0059_11d0,
        fallout_shared::add_message_item(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 0x5000])])
    .setup(|e, case| {
        e.register(0x0090_5820, |e, a| {
            let item = e.mem.u32(a[1]);
            let head = a[0];
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, e.mem.u32(head + 4));
            e.mem.set_u32(head + 4, node);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// BGSMusicType.

#[test]
fn fs_00591200_constructs_the_music_type() {
    Diff::new(entry!(0x0059_1200, fallout_shared::construct_music_type(u32) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0048_3370, |e, a| {
                e.mem.set_u32(a[0] + 0x30, 3);
                Ret::default()
            });
            e.register(0x0059_12d0, |e, a| {
                e.mem.set_u32(a[0], 0x5555);
                ret(a[0])
            });
            e.register(0x0096_a2d0, |e, a| {
                e.mem.set_u32(a[0], 4);
                Ret::default()
            });
            e.register(0x004f_15a0, |e, a| {
                e.mem.set_u32(a[0] + 0x3c, a[1]);
                Ret::default()
            });
            e.map(0x0103_3000, 0x1000);
            e.mem.set_u32(0x0103_395c, 0x7f80_0001);
            let this = e.mem.alloc(0x34);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005912d0_constructs_the_component() {
    Diff::new(entry!(0x0059_12d0, fallout_shared::construct_music_component(u32) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0040_2d30, |e, a| {
                e.mem.set_u32(a[0] + 8, 1);
                Ret::default()
            });
            e.register(0x0040_37b0, |e, a| {
                e.mem.set_u32(a[0] + 0x10, 2);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591140_deletes_on_bit_0() {
    Diff::new(entry!(
        0x0059_1140,
        fallout_shared::deleting_destruct_music_component(u32, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x0059_1170, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_005912a0_deletes_on_bit_0() {
    Diff::new(entry!(
        0x0059_12a0,
        fallout_shared::deleting_destruct_music_type(u32, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x0059_1320, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591bf0_deletes_on_bit_0() {
    Diff::new(entry!(
        0x0059_1bf0,
        fallout_shared::deleting_destruct_radiation_stage(u32, u32) -> u32
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x0059_1c20, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591300_destroys_the_string() {
    Diff::new(entry!(
        0x0059_1300,
        fallout_shared::destruct_music_component(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0040_37d0, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591320_destroys_the_music_type() {
    Diff::new(entry!(
        0x0059_1320,
        fallout_shared::destruct_music_type(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0059_13b0, |e, a| {
            e.mem.set_u32(a[0] + 0x28, 0x6000);
            Ret::default()
        });
        e.register(0x0046_ffb0, |e, a| {
            e.mem.set_u32(a[0], 0x7777);
            Ret::default()
        });
        e.register(0x0059_1300, |e, a| {
            e.mem.set_u32(a[0], 0x8888);
            Ret::default()
        });
        e.register(0x0048_3630, |e, a| {
            e.mem.set_u32(a[0] + 8, 0x9999);
            Ret::default()
        });
        let this = e.mem.alloc(0x34);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_005913b0_frees_the_files() {
    Diff::new(entry!(0x0059_13b0, fallout_shared::clear_music_files(u32)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            f29_remove_head(e);
            e.register(0x0040_1030, |e, a| {
                if a[0] != 0 {
                    e.mem.free(a[0]);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x34);
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            f29_list(e, this + 0x28, &[first, second]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591410_inits_the_music_type() {
    Diff::new(entry!(0x0059_1410, fallout_shared::music_init_item(u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let scenario = case.word(0);
            let text = e.mem.alloc(0x40);
            e.mem.write(text, b"Explore\\Song.mp3\0");
            e.register_double(0x0040_13e0, move |_, _| ret(u32::from(scenario == 5)));
            e.register_double(0x0040_8da0, move |_, _| ret(text));
            e.register_double(0x0048_cee0, move |_, _| {
                ret(match scenario {
                    0 => 5,
                    1 => 8,
                    2 => 2,
                    3 => 4,
                    _ => 12,
                })
            });
            e.register(0x0059_17b0, |e, a| {
                e.mem.set_u32(a[0] + 0x2c, 0xabc);
                Ret::default()
            });
            e.register(0x0040_6d00, |e, a| {
                e.mem.set_u32(a[0], a[4]);
                Ret::default()
            });
            e.register(0x005a_e380, |_, _| ret(3));
            e.register(0x0094_4460, |_, a| {
                assert_eq!(a, &[0, 2]);
                ret(7)
            });
            e.register(0x0048_4ab0, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x34);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0e00_0010);
            e.mem.set_u32(this + 0x18, vtable);
            e.register(0x0e00_0010, |e, a| {
                e.mem.set_u32(a[0] + 0x20, 0xeeee);
                Ret::default()
            });
            if scenario == 4 {
                e.mem.set_u32(this + 0x28, 1);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591550_reads_the_music_chunks() {
    Diff::new(entry!(0x0059_1550, fallout_shared::music_load(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0048_5110, |e, a| {
                e.mem.set_u32(a[0] + 0x14, a[1]);
                Ret::default()
            });
            e.register(0x0048_4ab0, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            let file = f29_file(
                e,
                0,
                vec![
                    (0x4449_4445, 1),
                    (0x444e_424f, 0),
                    (0x4d41_4e46, 0x6f6c),
                    (0x4d41_4e41, 0x7f80_0001),
                    (0x4154_4144, 0),
                ],
                false,
            );
            let this = f29_form(e, 0x34);
            let component = e.mem.alloc(0x20);
            e.mem.set_u32(component + 0x10, 0x0e00_0010);
            e.mem.set_u32(this + 0x18, component);
            e.register(0x0e00_0010, |e, a| {
                e.mem.set_u32(a[0] + 0x30, 0xdddd);
                Ret::default()
            });
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005917b0_scans_the_folder() {
    Diff::new(entry!(0x0059_17b0, fallout_shared::music_scan_folder(u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0040_4eb0, |e, a| {
                e.mem.set_u32(a[0], 0x5151);
                Ret::default()
            });
            e.register(0x0040_4ee0, |e, a| {
                e.mem.set_u32(a[0], 0x5252);
                Ret::default()
            });
            e.register(0x0040_6d00, |_, _| Ret::default());
            let name = e.mem.alloc(0x40);
            e.mem.set_cstr(name, b"Dungeon\\");
            e.register_double(0x0040_8da0, move |_, _| ret(name));
            e.register(0x00b0_0820, |e, a| {
                e.mem.set_u32(a[0], 0x1111);
                Ret::default()
            });
            let step = Rc::new(RefCell::new(0u32));
            let s = step.clone();
            e.register_double(0x00b0_0720, move |e, a| {
                *s.borrow_mut() += 1;
                if *s.borrow() == 5 {
                    e.mem.set_u8(a[1], 1);
                } else {
                    e.mem.set_u8(a[1], 0);
                }
                Ret::default()
            });
            let s = step.clone();
            e.register_double(0x0059_1a20, move |_, _| ret(u32::from(*s.borrow() == 1)));
            let s = step.clone();
            e.register_double(0x0043_6aa0, move |_, _| {
                let n = *s.borrow();
                ret(if n == 2 { 0 } else { 0x0300_0000 + n })
            });
            e.map(0x0300_0000, 0x1000);
            e.register(0x0046_2d40, |e, a| {
                e.mem.set_u32(a[7], 0x6d70_332e);
                Ret::default()
            });
            let s = step;
            e.register_double(0x0040_4dc0, move |_, a| {
                assert_eq!(a[1], 0x0103_3ad8);
                ret(u32::from(*s.borrow() != 4))
            });
            let fails = case.word(0) != 0;
            e.register_double(0x0040_1000, move |e, a| {
                if fails {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[0]))
                }
            });
            e.register(0x0059_1a00, |_, a| ret(a[0]));
            e.register(0x005a_e3d0, |e, a| {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, e.mem.u32(a[1]));
                e.mem.set_u32(node + 4, e.mem.u32(a[0] + 4));
                e.mem.set_u32(a[0] + 4, node);
                Ret::default()
            });
            e.register(0x00b0_0860, |e, a| {
                e.mem.set_u32(a[0], 0x6161);
                Ret::default()
            });
            let this = e.mem.alloc(0x34);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591a00_constructs_the_entry() {
    Diff::new(entry!(0x0059_1a00, fallout_shared::construct_file_entry(u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0040_46f0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1].wrapping_add(1));
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591a20_reads_bit_10() {
    Diff::new(entry!(0x0059_1a20, fallout_shared::file_entry_rejected(u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x10, 0x20, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005916b0_saves_the_music_type() {
    Diff::new(entry!(0x0059_16b0, fallout_shared::save_music_type(u32)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            for target in [0x0048_55a0, 0x0048_5680, 0x0048_cea0, 0x0048_5910] {
                e.register(target, |_, _| Ret::default());
            }
            e.register(0x0048_5910, |e, a| {
                e.mem.set_u32(0x0300_0100, a[0] ^ a[1]);
                Ret::default()
            });
            e.map(0x0300_0100, 0x1000);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x24, 0x7f80_0001);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_005916f0_copies_the_music_type() {
    Diff::new(entry!(
        0x0059_16f0,
        fallout_shared::copy_music_type(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00ec_43fb, |e, a| {
            assert_eq!(a[1..], [0, 0x0118_3028, 0x0118_40fc, 0]);
            let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
            ret(form)
        });
        e.register(0x0048_51b0, |e, a| {
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x30);
        let other = e.mem.alloc(0x30);
        e.mem.set_u32(other + 0xc, case.word(0));
        e.mem.set_u32(
            other + 0x24,
            if case.word(0) == 0 {
                0x7f80_0001
            } else {
                0x4020_0000
            },
        );
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591740_compares_the_music_type() {
    Diff::new(entry!(0x0059_1740, fallout_shared::compare_music_type(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x00ec_43fb, |e, a| {
                assert_eq!(a[1..], [0, 0x0118_3028, 0x0118_40fc, 0]);
                let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
                ret(form)
            });
            e.register(0x0048_5270, |e, a| ret(e.mem.u32(a[1] + 0x10)));
            let this = e.mem.alloc(0x30);
            let other = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x24, 0x3f80_0000);
            e.mem.set_u32(
                other + 0x24,
                match case.word(0) {
                    0 => 0x3f80_0000,
                    1 => 0x7f80_0001,
                    2 => 0xbf80_0000,
                    _ => 0x3f80_0000,
                },
            );
            e.mem.set_u32(other + 0xc, u32::from(case.word(0) == 3));
            e.mem.set_u32(other + 0x10, u32::from(case.word(0) == 0));
            vec![this, other]
        })
        .run()
        .assert_same();
}

// BGSRadiationStage.

#[test]
fn fs_00591b70_constructs_the_radiation_stage() {
    Diff::new(entry!(0x0059_1b70, fallout_shared::construct_radiation_stage(u32) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0048_3370, |e, a| {
                e.mem.set_u32(a[0] + 0x30, 3);
                Ret::default()
            });
            e.register(0x0040_19f0, |e, a| {
                e.mem.set_u32(a[0], 0x1111);
                Ret::default()
            });
            e.register(0x004f_15a0, |e, a| {
                e.mem.set_u32(a[0] + 0x3c, a[1]);
                Ret::default()
            });
            e.register(0x0040_1b20, |e, a| {
                e.mem.set_u32(a[0] + 0x1c, 0x2222);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591c20_destroys_the_radiation_stage() {
    Diff::new(entry!(
        0x0059_1c20,
        fallout_shared::destruct_radiation_stage(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0059_1c80, |e, a| {
            e.mem.set_u32(a[0] + 0x1c, 0x4444);
            Ret::default()
        });
        e.register(0x0048_3630, |e, a| {
            e.mem.set_u32(a[0] + 8, 0x5555);
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591c80_removes_the_stage() {
    Diff::new(entry!(
        0x0059_1c80,
        fallout_shared::remove_radiation_stage_from_list(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0059_2110, |e, a| {
            e.mem.set_u32(a[0] + 0x1c, 0x6666);
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591ca0_inits_the_radiation_stage() {
    Diff::new(entry!(
        0x0059_1ca0,
        fallout_shared::radiation_stage_init_item(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let scenario = case.word(0);
        e.map(0x0300_0000, 0x1000);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, 1000);
        e.register_double(0x0040_13e0, move |_, _| ret(u32::from(scenario == 2)));
        e.register_double(0x0044_1110, move |_, _| {
            ret(if scenario == 1 { 0 } else { 0x42 })
        });
        e.register(0x0048_4e60, |_, _| ret(0x4400));
        e.register(0x0048_5d50, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register(0x0048_39c0, |_, a| ret(a[0] & 0xffff));
        e.register(0x00ec_43fb, |_, a| ret(a[0] + 1));
        e.register(0x0050_f9a0, |e, a| {
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        e.register(0x0048_4ab0, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            Ret::default()
        });
        e.register(0x0059_2010, |e, a| {
            let count = e.mem.u32(0x0300_0000);
            e.mem.set_u32(0x0300_0020 + 4 * count, a[0]);
            e.mem.set_u32(0x0300_0000, count + 1);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591ec0_reads_the_radiation_chunks() {
    Diff::new(entry!(0x0059_1ec0, fallout_shared::radiation_stage_load(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0048_5110, |e, a| {
                e.mem.set_u32(a[0] + 0x14, a[1]);
                Ret::default()
            });
            e.register(0x0048_4ab0, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            e.register(0x0048_61f0, |e, a| {
                e.mem.set_u32(a[2], a[3]);
                Ret::default()
            });
            e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
            e.register(0x0046_2230, |e, a| {
                e.mem.set_u32(a[0], 0x7777);
                Ret::default()
            });
            let file = f29_file(
                e,
                0x5a,
                vec![(0x4154_4144, 0), (0x4449_4445, 0), (0x444e_424f, 0)],
                true,
            );
            let this = f29_form(e, 0x20);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591ec0_refuses_another_record_type() {
    Diff::new(entry!(0x0059_1ec0, fallout_shared::radiation_stage_load(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let file = f29_file(e, 0x58, vec![(0x4154_4144, 0)], false);
            let this = f29_form(e, 0x20);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00592010_inserts_by_threshold() {
    Diff::new(entry!(
        0x0059_2010,
        fallout_shared::insert_radiation_stage(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let listed: &[u32] = if case.word(0) == 2 {
            &[]
        } else {
            &[900, 500, 100]
        };
        f29_stages(e, listed);
        let stage = e.mem.alloc(0x20);
        e.mem
            .set_u32(stage + 0x18, [600, 50, 1000, 500][case.word(0) as usize]);
        vec![stage]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00592110_removes_a_listed_stage() {
    Diff::new(entry!(
        0x0059_2110,
        fallout_shared::remove_radiation_stage(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let stages = f29_stages(e, &[900, 500, 100]);
        let stage = match case.word(0) {
            0 | 2 => stages[1],
            1 => 0x1234,
            _ => stages[0],
        };
        if case.word(0) == 2 {
            e.register(0x0040_24e0, |_, _| ret(0));
        }
        if case.word(0) == 3 {
            e.set_global(0x011c_a87c, 0u32);
        }
        vec![stage]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591d30_copies_the_radiation_stage() {
    Diff::new(entry!(
        0x0059_1d30,
        fallout_shared::copy_radiation_stage(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00ec_43fb, |e, a| {
            assert_eq!(a[1..], [0, 0x0118_3028, 0x0118_6180, 0]);
            let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
            ret(form)
        });
        e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
        e.register(0x0048_51b0, |e, a| {
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        e.register(0x0040_1460, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x30);
        let other = e.mem.alloc(0x30);
        e.mem.set_u32(other + 0xc, case.word(0));
        e.mem.set_u32(other + 0x18, 0x1234_5678);
        e.mem.set_u32(other + 0x1c, 0x9abc_def0);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591d90_compares_the_radiation_stage() {
    Diff::new(entry!(0x0059_1d90, fallout_shared::compare_radiation_stage(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x00ec_43fb, |e, a| {
                assert_eq!(a[1..], [0, 0x0118_3028, 0x0118_6180, 0]);
                let form = if e.mem.u32(a[0] + 0xc) == 0 { a[0] } else { 0 };
                ret(form)
            });
            e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
            e.register(0x0048_5270, |e, a| ret(e.mem.u32(a[1] + 0x10)));
            e.register(0x00ec_4835, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
            });
            let this = e.mem.alloc(0x30);
            let other = e.mem.alloc(0x30);
            e.mem.set_u32(other + 0xc, u32::from(case.word(0) == 3));
            e.mem.set_u32(other + 0x10, u32::from(case.word(0) == 1));
            e.mem
                .set_u32(other + 0x18, if case.word(0) == 2 { 1 } else { 0 });
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00591e10_saves_the_radiation_stage() {
    Diff::new(entry!(
        0x0059_1e10,
        fallout_shared::save_radiation_stage(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        for target in [
            0x0048_55a0,
            0x0048_5680,
            0x0050_f9a0,
            0x0046_2230,
            0x0048_5e20,
        ] {
            e.register(target, |_, _| Ret::default());
        }
        e.register(0x0050_f9a0, |e, a| {
            e.mem.set_u32(a[0] + 0x24, a[1]);
            Ret::default()
        });
        e.register(0x0046_2230, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ 0x5555);
            Ret::default()
        });
        e.register(0x0048_5e20, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            Ret::default()
        });
        e.register(0x0044_1110, |e, a| ret(e.mem.u32(a[0] + 0x24)));
        let swaps = case.word(0);
        e.register_double(0x0040_1500, move |_, _| ret(swaps));
        let this = e.mem.alloc(0x30);
        let record = e.mem.alloc(0x20);
        e.mem.set_u32(record + 0xc, 7);
        e.mem.set_u32(this + 0x24, record);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591e10_saves_a_stage_without_a_record_form() {
    Diff::new(entry!(
        0x0059_1e10,
        fallout_shared::save_radiation_stage(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        for target in [
            0x0048_55a0,
            0x0048_5680,
            0x0050_f9a0,
            0x0046_2230,
            0x0048_5e20,
            0x0044_1110,
            0x0040_1500,
        ] {
            e.register(target, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x30);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fs_00591a40_picks_a_file() {
    Diff::new(entry!(0x0059_1a40, fallout_shared::music_file_to_play(u32) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let scenario = case.word(0);
            let (items, drawn, last): (&[u32], u32, u32) = match scenario {
                0 => (&[], 0, 0),
                1 => (&[0x5000], 0, 0),
                2 => (&[0x5000, 0x6000, 0x7000], 2, 0),
                3 => (&[0x5000, 0x6000, 0x7000], 2, 2),
                4 => (&[0x5000, 0x6000, 0x7000], 0, 0),
                5 => (&[0x5000, 0x6000, 0x7000], 3, 0),
                _ => (&[0x5000, 0, 0x7000], 1, 0),
            };
            let name = e.mem.alloc(0x40);
            e.register_double(0x0040_8da0, move |_, _| ret(name));
            let count = items.len() as u32;
            e.register_double(0x005a_e380, move |_, _| ret(count));
            e.register_double(0x0094_4460, move |_, a| {
                assert_eq!(a[0], 0);
                ret(drawn)
            });
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x30, last);
            let items: Vec<u32> = items.to_vec();
            f29_list(e, this + 0x28, &items);
            vec![this]
        })
        .run()
        .assert_same();
}

// The message form's copy and comparison.

#[test]
fn fs_00590d20_copies_a_message() {
    Diff::new(entry!(0x0059_0d20, fallout_shared::copy_message(u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            // A failed item allocation leaves the null item's fields at 0 and 8.
            e.map(0, 0x1000);
            let vib = e.mem.alloc(0x20);
            e.mem.set_u32(vib + 0x18, 0x0090_0018);
            e.register(0x0090_0018, |_, _| Ret::default());
            e.register(0x0055_b980, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(0x0086_cf00, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register(0x0059_0d00, |e, a| ret(e.mem.u32(a[0] + 0x38) & 1));
            e.register(0x0059_0e80, |e, a| {
                let flags = e.mem.u32(a[0] + 0x38);
                let flags = if a[1] != 0 { flags | 1 } else { flags & !1 };
                e.mem.set_u32(a[0] + 0x38, flags);
                Ret::default()
            });
            e.register(0x0059_0ed0, |e, a| ret(e.mem.u32(a[0] + 0x38) & 2));
            e.register(0x0059_0ef0, |e, a| {
                let flags = e.mem.u32(a[0] + 0x38);
                let flags = if a[1] != 0 { flags | 2 } else { flags & !2 };
                e.mem.set_u32(a[0] + 0x38, flags);
                Ret::default()
            });
            e.register(0x0063_9b40, |e, a| ret(e.mem.u32(a[0] + 8)));
            e.register(0x0040_9480, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            e.register(0x0043_6aa0, |e, a| ret(e.mem.u32(a[0] + 0x30)));
            let fails = case.word(0) != 0;
            e.register_double(0x0040_1000, move |e, a| {
                if fails {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[0]))
                }
            });
            e.register(0x0059_0b60, |e, a| {
                e.mem.set_u32(a[0], 0xa000);
                ret(a[0])
            });
            e.register(0x0050_1c10, |e, a| {
                if a[0] != 0 {
                    e.mem.set_u32(a[0], e.mem.u32(a[1]));
                }
                Ret::default()
            });
            e.register(0x0068_0a70, |e, a| {
                if a[0] != 0 {
                    e.mem.set_u32(a[0], e.mem.u32(a[1]));
                }
                Ret::default()
            });
            e.register(0x0059_11d0, |e, a| {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, a[1]);
                e.mem.set_u32(node + 4, e.mem.u32(a[0] + 0x30));
                e.mem.set_u32(a[0] + 0x30, node);
                Ret::default()
            });
            e.register(0x0048_51b0, |e, a| {
                e.mem.set_u32(a[0] + 0x20, a[1]);
                Ret::default()
            });
            let source = f29_message(e, &[(1, 2), (3, 4)]);
            e.mem.set_u32(source + 4, 0x44);
            e.mem.set_u32(source + 8, 0x88);
            e.mem.set_u32(source + 0x38, 2);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this, vib);
            e.mem.set_u32(this + 0x38, 0x11);
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn fs_00590f40_compares_messages() {
    Diff::new(entry!(0x0059_0f40, fallout_shared::compare_messages(u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, case| {
            let scenario = case.word(0);
            e.register(0x0055_b980, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(0x0063_9b40, |e, a| ret(e.mem.u32(a[0] + 8)));
            e.register(0x0043_6aa0, |e, a| ret(e.mem.u32(a[0] + 0x30)));
            e.register(0x005a_e380, |e, a| ret(f29_list_count(e, a[0])));
            e.register(0x0050_1c30, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
            });
            e.register(0x0068_0b70, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
            });
            e.register(0x0048_5270, |e, a| ret(e.mem.u32(a[1] + 0x10)));
            e.register(0x0059_0d00, |e, a| ret(e.mem.u32(a[0] + 0x38) & 1));
            e.register(0x0059_0ed0, |e, a| ret(e.mem.u32(a[0] + 0x38) & 2));
            let this = f29_message(e, &[(1, 2), (3, 4)]);
            if scenario == 0 {
                return vec![this, 0];
            }
            let other = match scenario {
                6 => f29_message(e, &[(1, 2), (3, 4), (5, 6)]),
                7 => f29_message(e, &[(1, 2), (9, 4)]),
                8 => f29_message(e, &[(1, 9), (3, 4)]),
                _ => f29_message(e, &[(1, 2), (3, 4)]),
            };
            match scenario {
                2 => e.mem.set_u32(other + 4, 1),
                3 => e.mem.set_u32(other + 8, 1),
                4 => e.mem.set_u32(other + 0x38, 1),
                5 => e.mem.set_u32(other + 0x38, 2),
                9 => e.mem.set_u32(other + 0x10, 1),
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}
