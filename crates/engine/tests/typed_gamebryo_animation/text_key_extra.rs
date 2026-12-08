//! Differential coverage for `NiTextKeyExtraData`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::text_key_extra::{self, NiTextKeyExtraData};
use engine_typed::animation::ANIMATION;

/// The class's `NiRTTI` record, whose first word the viewer strings read.
const RTTI: u32 = 0x011f_3f28;
/// The `"Text"` viewer-string name.
const TEXT_NAME_TEXT: u32 = 0x0109_8320;

#[test]
fn register_streamables_registers_every_key() {
    Diff::new(entry!(
        0x00a4_6b10,
        text_key_extra::register_streamables(Ptr<NiTextKeyExtraData>, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| {
        let this = e.new_object::<NiTextKeyExtraData>();
        let keys = e.mem.alloc(24);
        e.set(this, NiTextKeyExtraData::m_uiNumKeys, case.word(0));
        e.set(this, NiTextKeyExtraData::m_pKeys, keys);
        e.register(0x00a7_b290, |_, a| (a[1] == 0x77).into_ret());
        e.register(0x00a5_7850, |_, _| Ret::default());
        vec![this.addr(), if case.word(1) == 1 { 0x77 } else { 0x78 }]
    })
    .run()
    .assert_same();
}

#[test]
fn text_key_construct_sets_the_empty_text() {
    Diff::new(entry!(
        0x00a4_6b50,
        text_key_extra::text_key_construct(Ptr) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x9000])])
    .setup(|e, case| {
        e.map(0x0109_b000, 0x1000);
        e.mem.set_u32(0x0109_b220, case.word(0));
        let key = e.mem.alloc(8);
        e.mem.set_u32(key, 7);
        vec![key]
    })
    .run()
    .assert_same();
}

#[test]
fn create_builds_an_empty_object() {
    Diff::new(entry!(
        0x00a4_6b70,
        text_key_extra::create() -> Ptr<NiTextKeyExtraData>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        if case.word(0) == 1 {
            e.register(0x00aa_13e0, |e, a| {
                let block = e.mem.alloc(a[0]);
                e.mem.write(block, &[0xee; 0x14]);
                block.into_ret()
            });
        } else {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        e.register(0x00a7_b2e0, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            0u32.into_ret()
        });
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_counts_times_and_texts() {
    Diff::new(entry!(
        0x00a4_6bb0,
        text_key_extra::is_equal(Ptr<NiTextKeyExtraData>, Ptr<NiTextKeyExtraData>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
    .setup(|e, case| {
        let a = e.mem.alloc(0x14);
        let b = e.mem.alloc(0x14);
        let ka = e.mem.alloc(16);
        let kb = e.mem.alloc(16);
        for (object, keys) in [(a, ka), (b, kb)] {
            e.mem.set_u32(object.wrapping_add(0xc), 2);
            e.mem.set_u32(object.wrapping_add(0x10), keys);
            for i in 0..2 {
                let offset = 8 * i;
                e.mem.set_f32(keys.wrapping_add(offset), 1.0 + i as f32);
                e.mem
                    .set_u32(keys.wrapping_add(offset).wrapping_add(4), 0x100 + i);
            }
        }
        match case.word(0) {
            0 => return vec![a, 0],
            1 => {}
            2 => e.mem.set_u32(b.wrapping_add(0xc), 1),
            3 => e.mem.set_f32(kb, 2.0),
            4 => {
                e.mem.set_u32(ka, 0x7f80_0001);
                e.mem.set_u32(kb, 0x7f80_0001);
            }
            5 => e.mem.set_u32(kb.wrapping_add(4), 0x200),
            _ => {
                e.mem.set_u32(a.wrapping_add(0xc), 0);
                e.mem.set_u32(b.wrapping_add(0xc), 0);
            }
        }
        let base = case.word(1) == 1;
        e.register_double(0x00a5_d470, move |_, _| base.into_ret());
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_members_copies_the_keys_of_a_text_key_object() {
    Diff::new(entry!(
        0x00a4_6c20,
        text_key_extra::copy_members(Ptr<NiTextKeyExtraData>, Ptr<NiTextKeyExtraData>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 0x55]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x14);
        let clone = e.mem.alloc(0x14);
        let block = e.mem.alloc(4 + 16);
        e.mem.set_u32(block, 2);
        let keys = block.wrapping_add(4);
        for i in 0..2 {
            let offset = 8 * i;
            e.mem.set_u32(
                keys.wrapping_add(offset),
                if i == 0 { case.word(3) } else { 0x4020_0000 },
            );
            e.mem
                .set_u32(keys.wrapping_add(offset).wrapping_add(4), 0x100 + i);
        }
        e.mem.set_u32(this.wrapping_add(0xc), case.word(0));
        e.mem.set_u32(this.wrapping_add(0x10), keys);
        e.mem.set_u32(clone.wrapping_add(0xc), 0x77);
        e.mem.set_u32(clone.wrapping_add(0x10), 0x88);
        e.put_vtable(0x0300_0000, &[0, 0, 0x0300_0008]);
        e.mem.set_u32(this, 0x0300_0000);
        let matching = case.word(1) == 1;
        e.register_double(0x0300_0008, move |_, _| {
            if matching { RTTI } else { 0 }.into_ret()
        });
        e.register(0x00a7_b330, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |e, a| {
            for i in 0..a[2] {
                e.mem
                    .set_u32(a[0].wrapping_add(i * a[1]).wrapping_add(4), 0x9000);
            }
            Ret::default()
        });
        e.register(0x00a5_7890, |e, a| {
            let text = e.mem.u32(a[1]);
            e.mem.set_u32(a[0].wrapping_add(4), text);
            Ret::default()
        });
        vec![this, clone, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_binary_writes_the_count_and_each_key() {
    Diff::new(entry!(
        0x00a4_6cf0,
        text_key_extra::save_binary(Ptr<NiTextKeyExtraData>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = e.new_object::<NiTextKeyExtraData>();
        let keys = e.mem.alloc(16);
        e.set(this, NiTextKeyExtraData::m_uiNumKeys, case.word(0));
        e.set(this, NiTextKeyExtraData::m_pKeys, keys);
        let stream = e.mem.alloc(0x254);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream.wrapping_add(0x250), output);
        e.mem.set_u32(output.wrapping_add(0xc), 0x0300_0010);
        e.register(0x00a7_b2c0, |_, _| Ret::default());
        e.register(0x00a5_7930, |_, _| Ret::default());
        e.register(0x0300_0010, |e, a| {
            assert_eq!(e.mem.u32(a[3]), 4);
            e.mem.u32(a[3]).into_ret()
        });
        vec![this.addr(), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_destroys_the_keys_last_first() {
    Diff::new(entry!(
        0x00a4_6d50,
        text_key_extra::destruct(Ptr<NiTextKeyExtraData>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case| {
        let this = e.new_object::<NiTextKeyExtraData>();
        e.mem.set_u32(this.addr(), 0x1234);
        if case.word(1) == 1 {
            let block = e.mem.alloc(4 + 24);
            e.mem.set_u32(block, case.word(0));
            e.set(this, NiTextKeyExtraData::m_pKeys, block.wrapping_add(4));
        }
        e.register(0x00a5_7870, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        e.register(0x00a7_b300, |_, _| Ret::default());
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn create_clone_builds_and_copies() {
    Diff::new(entry!(
        0x00a4_6da0,
        text_key_extra::create_clone(Ptr<NiTextKeyExtraData>, Ptr) -> Ptr<NiTextKeyExtraData>
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_6c20])
    .inputs(&[Input::Of(&[0, 0x66])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x14);
        let block = e.mem.alloc(4 + 16);
        e.mem.set_u32(block, 2);
        let keys = block.wrapping_add(4);
        for i in 0..2 {
            let offset = 8 * i;
            e.mem
                .set_f32(keys.wrapping_add(offset), if i == 0 { 1.0 } else { 2.5 });
            e.mem
                .set_u32(keys.wrapping_add(offset).wrapping_add(4), 0x100 + i);
        }
        e.mem.set_u32(this.wrapping_add(0xc), 2);
        e.mem.set_u32(this.wrapping_add(0x10), keys);
        e.put_vtable(0x0300_0000, &[0, 0, 0x0300_0008]);
        e.mem.set_u32(this, 0x0300_0000);
        e.register(0x0300_0008, |_, _| RTTI.into_ret());
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00a7_b2e0, |_, _| Ret::default());
        e.register(0x00a7_b330, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x00a5_7890, |_, _| Ret::default());
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_count_and_each_key() {
    Diff::new(entry!(
        0x00a4_6e00,
        text_key_extra::load_binary(Ptr<NiTextKeyExtraData>, Ptr)
    ))
    // `00a578d0` (the text key's load) is a family member now, so this test keeps its
    // stand-in for it and does not turn the family on.
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        let this = e.new_object::<NiTextKeyExtraData>();
        e.set(this, NiTextKeyExtraData::m_uiNumKeys, 0x77);
        e.set(this, NiTextKeyExtraData::m_pKeys, 0x88);
        let stream = e.mem.alloc(0x254);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream.wrapping_add(0x24c), input);
        e.mem.set_u32(input.wrapping_add(8), 0x0300_0100);
        let count = case.word(0);
        e.register_double(0x0300_0100, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            e.mem.set_u32(a[1], count);
            4u32.into_ret()
        });
        e.register(0x00a7_b4a0, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x00a5_78d0, |_, _| Ret::default());
        vec![this.addr(), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a4_6ed0,
        text_key_extra::scalar_deleting_destructor(
            Ptr<NiTextKeyExtraData>,
            u32,
        ) -> Ptr<NiTextKeyExtraData>
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_6d50])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let this = e.new_object::<NiTextKeyExtraData>();
        e.register(0x00a7_b300, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![this.addr(), case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings_lists_each_key() {
    Diff::new(entry!(
        0x00a4_6ef0,
        text_key_extra::get_viewer_strings(Ptr<NiTextKeyExtraData>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3fc0_0000, 0x7f80_0001, 0x7fc1_2345]),
        Input::Of(&[0, 0x0600_0003]),
        Input::Flag,
        Input::Of(&[0, 0x4321]),
    ])
    .setup(|e, case| {
        let (capacity, size) = match case.word(0) {
            0 | 1 => (16, 8),
            2 => (16, 16),
            _ => (0, 0),
        };
        let strings = e.mem.alloc(0x10);
        let base = e.mem.alloc(0x100);
        e.mem.set_u32(strings.wrapping_add(4), base);
        e.mem.set_u16(strings.wrapping_add(8), capacity);
        e.mem.set_u16(strings.wrapping_add(0xa), size);
        e.mem.set_u16(strings.wrapping_add(0xc), 5);
        e.mem.set_u16(strings.wrapping_add(0xe), 1);
        for index in 0..64 {
            e.mem.set_u32(base.wrapping_add(4 * index), case.word(4));
        }
        let this = e.mem.alloc(0x14);
        let keys = e.mem.alloc(16);
        e.mem.set_u32(
            this.wrapping_add(0xc),
            if case.word(0) == 0 { 0 } else { 1 },
        );
        e.mem.set_u32(this.wrapping_add(0x10), keys);
        e.mem.set_u32(keys, case.word(1));
        e.mem.set_u32(keys.wrapping_add(4), 0x0700_0000);
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(RTTI, 0x0555_0000);
        e.register(0x00a7_b580, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| 0x0600_0001.into_ret());
        e.register(0x00a7_d510, |_, _| 0x0600_0002.into_ret());
        let time_text = c_string(e, "Time");
        let text_text = c_string(e, "Text");
        e.register_double(0x00a7_d550, move |_, _| time_text.into_ret());
        let entry = case.word(2);
        e.register_double(0x00a7_d5e0, move |_, a| {
            if a[0] == TEXT_NAME_TEXT {
                text_text
            } else {
                entry
            }
            .into_ret()
        });
        e.register(0x00aa_1070, |_, _| 0x0800_0000.into_ret());
        e.register(0x00a3_05b0, |_, _| Ret::default());
        let grow = case.word(3) == 1;
        e.register_double(0x0096_ad30, move |e, a| {
            if grow {
                e.mem.set_u16(a[0].wrapping_add(8), a[1] as u16);
                e.mem.set_u16(a[0].wrapping_add(0xa), a[1] as u16);
            }
            Ret::default()
        });
        let scratch = e.mem.alloc(4);
        e.register_double(0x0096_ae90, move |e, a| {
            e.mem.set_u32(scratch, e.mem.u32(a[2]));
            Ret::default()
        });
        e.register(0x00aa_10f0, |_, _| Ret::default());
        vec![this, strings]
    })
    .run()
    .assert_same();
}

/// A NUL-terminated copy of `text` in the engine's memory.
fn c_string(e: &mut Engine, text: &str) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text.as_bytes());
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}
