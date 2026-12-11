//! The differential tests of the animation family's `BSAnimGroupSequence`
//! (`engine_typed::animation::anim_group_sequence`) against its translations.
//!
//! The world: a sequence of 0x80 bytes with its interpolator items and ID tags, an owner with a
//! target whose vtable slots are stand-ins answering the case's words, and doubles for the
//! callees that have no native body here. Everything else runs: translated on one side, native on
//! the other.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation;

const VTABLE: u32 = 0x7000_0000;
const SLOT_8C: u32 = 0x7100_008c;
const SLOT_90: u32 = 0x7100_0090;
const SLOT_98: u32 = 0x7100_0098;
const SLOT_9C: u32 = 0x7100_009c;

/// The `typed_call!` addresses that go by address in these tests: their direct branches run in
/// other tests of the families they belong to.
const BY_ADDRESS: &[u32] = &[
    0x0045_cec0, // dispatch: the pointer release
    0x0055_9450, // leaf: the word getters
    0x0066_b0d0, // scene: the pointer assignment
    0x0041_3f40, // extra data: the plane center
    0x0068_15c0, // leaf
    0x0043_b370, // scene: the flag set
    0x005f_36f0, // ai
    0x0096_11e0, // ai
    0x00a5_c570, // scene: the controller lookup
    0x0084_e3a0, // leaf
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn slots(e: &mut Engine) {
    let mut table = vec![0u32; 0xa0 / 4];
    table[0x8c / 4] = SLOT_8C;
    table[0x90 / 4] = SLOT_90;
    table[0x98 / 4] = SLOT_98;
    table[0x9c / 4] = SLOT_9C;
    e.put_vtable(VTABLE, &table);
}

/// A sequence: the vtable, a count of items, the item and ID tag arrays, and words at the fields
/// the tests read.
fn sequence(e: &mut Engine, count: u32) -> u32 {
    slots(e);
    let this = e.mem.alloc(0x80);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this + 0xc, count);
    let items = e.mem.alloc(0x10 * count.max(1));
    for i in 0..count {
        e.mem.set_u32(items + 0x10 * i, VTABLE);
        e.mem
            .set_u8(items + 0x10 * i + 0xd, (i as u8).wrapping_add(3));
    }
    e.mem.set_u32(this + 0x14, items);
    let tags = e.mem.alloc(0x14 * count.max(1));
    e.mem.set_u32(this + 0x18, tags);
    this
}

#[test]
fn anim_group_sequence_destructor() {
    Diff::new(entry!(
        0x004e_eb00,
        animation::anim_group_sequence::destructor(u32)
    ))
    // The base destructor and the pointer release are stand-ins here: their direct
    // branches run in the animation family's own tests.
    .goes_by_address(&[0x0045_cec0, 0x00a3_5640])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x0300_0000, 0x1000);
        e.register_double(0x0045_cec0, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            Ret::default()
        });
        e.register_double(0x00a3_5640, |e, a| {
            e.mem.set_u32(0x0300_0004, a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this, 0xdead_beef);
        e.mem
            .set_u32(this + 0x74, if case.word(0) != 0 { 0x5000 } else { 0 });
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_make_sequence() {
    Diff::new(entry!(
        0x004e_eb60,
        animation::anim_group_sequence::make_sequence(u32, u32, Ptr)
    ))
    .goes_by_address(&[
        0x0063_3c90,
        0x00a3_5700,
        0x00aa_13e0,
        0x004e_e9f0,
        0x0066_b0d0,
        0x0045_cec0,
    ])
    .local_at(0x0063_3c90, 0, 4)
    .local_at(0x00a3_5700, 2, 4)
    .local_at(0x0045_cec0, 0, 4)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let heap = case.word(0);
        e.register_double(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], 0x5555);
            Ret::default()
        });
        e.register_double(0x00a3_5700, |e, a| {
            e.mem.set_u32(a[2], 0x6666);
            Ret::default()
        });
        e.register_double(0x00aa_13e0, move |e, a| {
            ret(if heap != 0 { e.mem.alloc(a[0]) } else { 0 })
        });
        e.register_double(0x004e_e9f0, |_, a| ret(a[0]));
        e.register_double(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[1])
        });
        e.register_double(0x0045_cec0, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        let result = e.mem.alloc(4);
        vec![0x1111, 0x2222, result]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_create_clone() {
    Diff::new(entry!(
        0x004e_ec20,
        animation::anim_group_sequence::create_clone(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a3_44f0])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register_double(0x00a3_44f0, move |_, a| ret(a[1] ^ 0x55));
        vec![case.word(0), case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_get_viewer_strings() {
    Diff::new(entry!(
        0x004e_ec40,
        animation::anim_group_sequence::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a3_4540])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register_double(0x00a3_4540, move |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            e.mem.set_u32(0x0300_0004, a[1]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        vec![case.word(0), case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_get_scaled_time() {
    Diff::new(entry!(
        0x004e_ec60,
        animation::anim_group_sequence::get_scaled_time(u32, f32) -> f32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff]),
        Input::Of(&[0, 0x3f80_0000, 0x7f80_0001, 0x4040_0000]),
    ])
    .setup(|e, case| {
        // The unset marker the scaled time compares against (a double) and the sequence.
        e.map(0x0102_4000, 0x1000);
        e.mem.set_u32(0x0102_41b0, 0xe000_0000);
        e.mem.set_u32(0x0102_41b4, 0xc7ef_ffff);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x44, case.word(0));
        e.mem.set_u32(this + 0x48, case.word(1));
        e.mem.set_u32(this + 0x34, case.word(0));
        // A cycle type that is not a loop: no fmod.
        e.mem.set_u32(this + 0x24, 1);
        let time = case.word(1);
        vec![this, time]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_rebind_by_tags() {
    // The invalid blend index byte lives at 01096968.
    Diff::new(entry!(
        0x004e_ecb0,
        animation::anim_group_sequence::rebind_by_tags(Ptr)
    ))
    .goes_by_address(&[0x0053_7bd0, 0x0041_3f40, 0x0066_b0d0])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let target = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x40);
        let log = e.mem.alloc(0x40);
        let root = case.word(0);
        let lookup = case.word(1);
        let base = case.word(2);
        e.mem.set_u32(target, VTABLE);
        e.mem.set_u32(holder, VTABLE);
        e.register_double(0x0053_7bd0, move |_, _| ret(target));
        e.register_double(0x0041_3f40, move |_, _| ret(root));
        e.register_double(0x0066_b0d0, move |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[1])
        });
        e.register_double(SLOT_8C, move |_, _| ret(lookup));
        e.register_double(SLOT_98, move |_, _| ret(holder));
        e.register_double(SLOT_9C, move |e, a| {
            e.mem.set_u32(log, a[0]);
            ret(base)
        });
        e.register_double(SLOT_90, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            e.mem.set_u32(0x0300_0004, a[1]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u8(0x0109_6968, 0x5a);
        let this = sequence(e, 3);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x40, owner);
        e.mem
            .set_u32(this + 0x60, if root != 0 { 0x700 } else { 0 });
        e.mem.set_u32(this + 0x5c, 0x1234);
        let tags = e.mem.u32(this + 0x18);
        for i in 0..3 {
            e.mem.set_u32(tags + 0x14 * i, 0x2000 + i);
        }
        vec![this]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_id_tag_tread_test() {
    Diff::new(entry!(
        0x004e_edd0,
        animation::anim_group_sequence::id_tag_tread_test(Ptr, u32, u32) -> u32
    ))
    .goes_by_address(&[0x0053_7bd0, 0x00a3_1910])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register_double(0x0053_7bd0, |_, _| ret(0x4444));
        e.register_double(0x00a3_1910, |_, a| ret(u32::from(a[1] & 1 != 0)));
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x40, 0x3333);
        vec![this, case.word(0), case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_rebind_by_names() {
    Diff::new(entry!(
        0x004e_ee00,
        animation::anim_group_sequence::rebind_by_names(Ptr)
    ))
    .goes_by_address(&[0x0053_7bd0, 0x0043_b1b0, 0x0066_b0d0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let target = e.mem.alloc(0x40);
        let lookup = case.word(0);
        e.mem.set_u32(target, VTABLE);
        e.register_double(0x0053_7bd0, move |_, _| ret(target));
        e.register_double(0x0043_b1b0, |_, a| ret(u32::from(a[0] != 0)));
        e.register_double(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[1])
        });
        e.register_double(SLOT_8C, move |_, _| ret(lookup));
        // The invalid blend index byte lives at 01096968.
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u8(0x0109_6968, 0x5a);
        let this = sequence(e, 2);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x40, owner);
        e.mem
            .set_u32(this + 0x60, if case.word(1) != 0 { 0x700 } else { 0 });
        e.mem.set_u32(this + 0x5c, 0x1234);
        let tags = e.mem.u32(this + 0x18);
        e.mem.set_u32(tags, 0x2000);
        e.mem.set_u32(tags + 0x14, 0);
        vec![this]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_set_flag() {
    Diff::new(entry!(
        0x004e_f970,
        animation::anim_group_sequence::set_flag_20000(Ptr, u32)
    ))
    .goes_by_address(&[0x0043_b370])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register_double(0x0043_b370, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            e.mem.set_u32(0x0300_0004, a[1]);
            e.mem.set_u32(0x0300_0008, a[2]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        vec![case.word(0), case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_global_word() {
    Diff::new(entry!(
        0x004e_f990,
        animation::anim_group_sequence::global_word() -> u32
    ))
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        e.map(0x011c_6000, 0x1000);
        e.mem.set_u32(0x011c_61c8, case.word(0));
        vec![]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_get_priority() {
    Diff::new(entry!(
        0x004e_f9a0,
        animation::anim_group_sequence::get_priority(Ptr, u32, Ptr) -> u8
    ))
    .goes_by_address(&[0x0043_b1b0, 0x0041_3f40, 0x0040_4dc0, 0x005b_5e40])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let name = case.word(0);
        e.register_double(0x0043_b1b0, |_, a| ret(u32::from(a[0] != 0)));
        e.register_double(0x0041_3f40, |_, _| ret(0x3333));
        e.register_double(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
        e.register_double(0x005b_5e40, |e, a| {
            e.mem.set_u32(0x0300_0000, a[1]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        e.map(0x0109_6000, 0x1000);
        e.mem.set_u8(0x0109_6968, 0x5a);
        let this = sequence(e, 3);
        let tags = e.mem.u32(this + 0x18);
        for i in 0..3 {
            e.mem.set_u32(tags + 0x14 * i, 0x2000 + i);
        }
        // The first tag has no characters.
        e.mem.set_u32(tags, 0);
        let index_out = if case.word(1) != 0 { e.mem.alloc(4) } else { 0 };
        vec![this, name, index_out]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_clear_interpolators() {
    Diff::new(entry!(
        0x004e_fa50,
        animation::anim_group_sequence::clear_interpolators(u32)
    ))
    .inputs(&[Input::Of(&[0, 2, 5])])
    .setup(|e, case| {
        let count = case.word(0);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0xc, count);
        let items = e.mem.alloc(0x10 * count.max(1));
        for i in 0..count {
            e.mem.set_u32(items + 0x10 * i + 8, 0xaaaa_aaaa);
        }
        e.mem.set_u32(this + 0x14, items);
        vec![this]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_save_size() {
    Diff::new(entry!(
        0x004e_faa0,
        animation::anim_group_sequence::save_size() -> u16
    ))
    .inputs(&[Input::Of(&[0x70, 0x71, 0x72, 0])])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        e.mem.set_u32(0x011d_e45c, 0x5000);
        e.register_double(0x008d_f040, |e, a| ret(e.mem.u32(a[0])));
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, case.word(0));
        e.mem.set_u32(0x011d_e45c, object);
        vec![]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_save_size_this() {
    Diff::new(entry!(
        0x004e_fb10,
        animation::anim_group_sequence::save_size_this(u32) -> u16
    ))
    .translation_calls_plainly(&[0x004e_faa0])
    .inputs(&[Input::Of(&[0x70, 0x71, 0])])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, case.word(0));
        e.mem.set_u32(0x011d_e45c, object);
        e.register_double(0x008d_f040, move |e, a| ret(e.mem.u32(a[0])));
        vec![case.word(0)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_save() {
    Diff::new(entry!(
        0x004e_fb20,
        animation::anim_group_sequence::save(u32, f32)
    ))
    .inputs(&[
        Input::Of(&[0, 0x71, 0x70]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x4040_0000]),
    ])
    .setup(|e, case| {
        let version = case.word(0);
        e.map(0x011d_e000, 0x1000);
        e.mem.set_u32(0x011d_e45c, 0x5000);
        e.register_double(0x008d_f040, move |_, _| ret(version));
        let log = e.mem.alloc(0x100);
        e.register_double(0x0085_79b0, move |e, a| {
            let at = e.mem.u32(0x0300_0000);
            e.mem.set_u32(at, a[0]);
            e.mem.set_u32(at + 4, a[1]);
            e.mem.set_u32(at + 8, a[2]);
            e.mem.set_u32(0x0300_0000, at + 12);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        e.mem.set_u32(0x0300_0000, log);
        let this = e.mem.alloc(0x60);
        for field in [0x34u32, 0x38, 0x44, 0x48, 0x54] {
            e.mem.set_u32(this + field, 0x1000 + field);
        }
        vec![this, case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_load() {
    Diff::new(entry!(
        0x004e_fbc0,
        animation::anim_group_sequence::load(u32, f32)
    ))
    .inputs(&[
        Input::Of(&[0, 0x71, 0x70]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x4040_0000]),
    ])
    .setup(|e, case| {
        let version = case.word(0);
        e.map(0x011d_e000, 0x1000);
        e.mem.set_u32(0x011d_e45c, 0x5000);
        e.register_double(0x008d_f040, move |_, _| ret(version));
        e.register_double(0x0085_79e0, |e, a| {
            for i in 0..a[2] {
                e.mem
                    .set_u8(a[1] + i, (i as u8).wrapping_mul(7).wrapping_add(1));
            }
            Ret::default()
        });
        e.map(0x0102_3000, 0x1000);
        e.map(0x0102_4000, 0x1000);
        e.mem.set_f32(0x0102_3850, f32::MAX);
        // The double -FLT_MAX the scaled time compares against.
        e.mem.set_u32(0x0102_41b0, 0xe000_0000);
        e.mem.set_u32(0x0102_41b4, 0xc7ef_ffff);
        let this = e.mem.alloc(0x60);
        for field in [0x34u32, 0x38, 0x44, 0x48, 0x54] {
            e.mem.set_u32(this + field, 0x1000 + field);
        }
        vec![this, case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_load_from_buffer() {
    Diff::new(entry!(
        0x004e_fd10,
        animation::anim_group_sequence::load_from_buffer(u32, Ptr, f32)
    ))
    .inputs(&[
        Input::Word,
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x4040_0000]),
    ])
    .setup(|e, case| {
        e.register_double(0x0086_4980, |e, a| {
            for i in 0..a[2] {
                e.mem
                    .set_u8(a[1] + i, (i as u8).wrapping_mul(5).wrapping_add(2));
            }
            Ret::default()
        });
        e.map(0x0102_3000, 0x1000);
        e.map(0x0102_4000, 0x1000);
        e.mem.set_f32(0x0102_3850, f32::MAX);
        // The double -FLT_MAX the scaled time compares against.
        e.mem.set_u32(0x0102_41b0, 0xe000_0000);
        e.mem.set_u32(0x0102_41b4, 0xc7ef_ffff);
        let this = e.mem.alloc(0x60);
        for field in [0x34u32, 0x38, 0x44, 0x48, 0x54] {
            e.mem.set_u32(this + field, 0x1000 + field);
        }
        let buffer = e.mem.alloc(0x40);
        vec![this, buffer, case.word(1)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_save_game() {
    Diff::new(entry!(
        0x004e_fc90,
        animation::anim_group_sequence::save_game(Ptr, Ptr, f32)
    ))
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001])])
    .setup(|e, case| {
        let times = case.word(0);
        e.register_double(0x0086_5e50, move |e, a| {
            let at = e.mem.u32(0x0300_0000);
            e.mem.set_u32(at, a[0]);
            e.mem.set_u32(at + 4, a[1]);
            e.mem.set_u32(at + 8, a[2]);
            e.mem.set_u32(0x0300_0000, at + 12);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        e.mem.set_u32(0x0300_0000, 0x0300_0100);
        let this = e.mem.alloc(0x60);
        for field in [0x34u32, 0x38, 0x44, 0x48, 0x54] {
            e.mem.set_u32(this + field, 0x1000 + field);
        }
        let buffer = e.mem.alloc(0x10);
        vec![this, buffer, times]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn anim_group_sequence_deactivate() {
    Diff::new(entry!(
        0x004e_fdc0,
        animation::anim_group_sequence::deactivate(Ptr, f32, u32) -> u8
    ))
    .goes_by_address(&[0x00a5_c570, 0x005f_36f0, 0x0096_11e0, 0x00a3_5030])
    .inputs(&[Input::Of(&[0x17, 0x1a, 0x18]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let kind = case.word(0);
        let group = e.mem.alloc(0x40);
        e.mem.set_u16(group + 0x10, kind as u16);
        e.register_double(0x00a5_c570, |_, a| {
            ret(if a[1] == 0x011f_36bc { 0 } else { 0x5000 })
        });
        e.register_double(0x005f_36f0, |_, _| ret(1));
        e.register_double(0x0096_11e0, |_, _| ret(0x7000));
        e.register_double(0x00a3_5030, |e, a| {
            e.mem.set_u32(0x0300_0008, a[1]);
            e.mem.set_u32(0x0300_000c, a[2]);
            ret(0x42)
        });
        e.map(0x0300_0000, 0x1000);
        let this = e.mem.alloc(0x90);
        e.mem
            .set_u32(this + 0x60, if case.word(1) != 0 { 0x4000 } else { 0 });
        e.mem.set_u32(this + 0x74, group);
        e.mem.set_u32(this + 0x34, 0x3f80_0000);
        vec![this, 0x4040_0000, case.word(2)]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    // The group's type is done in place by the native `kind`.
    .ignore_calls(&[0x005f_2440])
    .run()
    .assert_same();
}
