//! Differential tests for the grab IK note.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{grab_ik_note, ANIMATION};

#[test]
fn register_streamables_answers_the_base_registration() {
    Diff::new(entry!(
        0x00a4_3f10,
        grab_ik_note::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let note = e.mem.alloc(0x1c);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(note + 8, case.word(0));
        e.register(0x00a5_d2f0, |e, a| {
            let answer = e.mem.u32(a[0] + 8) & 1;
            e.mem.set_u32(a[1], answer);
            answer.into_ret()
        });
        vec![note, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_compares_arm_gain_and_state() {
    Diff::new(entry!(0x00a4_4310, grab_ik_note::is_equal(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::F32,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::F32,
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let a = e.mem.alloc(0x1c);
            let b = e.mem.alloc(0x1c);
            for (object, base) in [(a, 0), (b, 3)] {
                e.mem.set_u32(object + 0x10, case.word(base));
                e.mem.set_u32(object + 0x14, case.f32(base + 1).to_bits());
                e.mem.set_u32(object + 0x18, case.word(base + 2));
            }
            e.mem.set_u32(a + 4, case.word(6));
            e.register(0x00a5_d470, |e, a| e.mem.u32(a[0] + 4).into_ret());
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a4_4360,
        grab_ik_note::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let note = e.mem.alloc(0x1c);
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![note, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn factory_builds_the_note() {
    Diff::new(entry!(0x00a4_4380, grab_ik_note::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x1c);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a5_d3a0, |e, a| {
                e.mem.set_u32(a[0], 0x9999);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn clone_copies_the_note_members() {
    Diff::new(entry!(0x00a4_43c0, grab_ik_note::create_clone(Ptr, Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::F32, Input::Of(&[0, 1, 2])])
        .expect_stops(|case| case.word(0) == 0)
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register(0x00a5_d3a0, |_, _| Ret::default());
            e.register(0x00a5_d450, |_, _| Ret::default());
            let original = e.mem.alloc(0x1c);
            e.mem.set_u32(original + 8, 0x1234);
            e.mem.set_u32(original + 0xc, 0x5678);
            e.mem.set_u32(original + 0x10, case.word(2));
            e.mem.set_u32(original + 0x14, case.f32(1).to_bits());
            e.mem.set_u32(original + 0x18, case.word(2));
            vec![original, 0x200]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn parse_text_key_reads_arm_gain_and_state() {
    // One text key of each shape: arm right or left, no arm, another class, a bad gain, no state.
    Diff::new(entry!(
        0x00a4_4430,
        grab_ik_note::parse_text_key(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let texts = [
            "GrabIK R 0.50 Start",
            "GrabIK L 1.25 Stop",
            "GrabIK X 0.50",
            "LookIK 0.50",
            "GrabIK R x.yz Stop",
            "GrabIK R 0.50 Xxxx",
        ];
        let text = texts[case.word(0) as usize];
        for (address, string) in [
            (0x0109_7dc4, "GrabIK"),
            (0x0104_77f4, "Start"),
            (0x0106_39ec, "Stop"),
        ] {
            e.map(address & !0xfff, 0x1000);
            for (i, byte) in string.bytes().enumerate() {
                e.mem.set_u8(address + i as u32, byte);
            }
            e.mem.set_u8(address + string.len() as u32, 0);
        }
        e.register(0x00ec_8a19, |e, a| {
            let chars = |e: &Engine, at: u32, n: u32| {
                let mut out = vec![];
                for i in 0..n {
                    let byte = e.mem.u8(at + i);
                    if byte == 0 {
                        break;
                    }
                    out.push(byte);
                }
                out
            };
            u32::from(chars(e, a[0], a[2]) != chars(e, a[1], a[2])).into_ret()
        });
        e.register(0x00ec_c7b0, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            a[0].into_ret()
        });
        e.register(0x00a8_8b80, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x00a8_8c00, |e, a| {
            let at = e.mem.u32(a[0]);
            let mut bytes = vec![];
            loop {
                let byte = e.mem.u8(at + bytes.len() as u32);
                if byte == 0 {
                    break;
                }
                bytes.push(byte);
            }
            match String::from_utf8(bytes)
                .ok()
                .and_then(|s| s.parse::<f32>().ok())
            {
                Some(value) => {
                    e.mem.set_f32(a[1], value);
                    1u32.into_ret()
                }
                None => 0u32.into_ret(),
            }
        });
        e.register(0x00a8_8bc0, |_, _| Ret::default());
        let chars = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(chars + i as u32, byte);
        }
        let key = e.mem.alloc(8);
        e.mem.set_u32(key, 0x3f80_0000);
        e.mem.set_u32(key + 4, chars);
        let this = e.mem.alloc(0x1c);
        vec![this, key]
    })
    .run()
    .assert_same();
}

/// The stream the note binary tests use: its input and output objects over a source and a
/// destination buffer, with non-capturing read and write functions.
fn note_stream(e: &mut Engine, source_words: &[u32]) -> (u32, u32, u32) {
    let stream = e.mem.alloc(0x260);
    let input = e.mem.alloc(0x20);
    let output = e.mem.alloc(0x20);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    e.mem.set_u32(input + 8, 0x0270_0100);
    e.mem.set_u32(output + 0xc, 0x0270_0104);
    let source = e.mem.alloc(32);
    let destination = e.mem.alloc(32);
    e.mem.set_u32(input + 0x10, source);
    e.mem.set_u32(output + 0x10, destination);
    for (i, word) in (0u32..).zip(source_words) {
        e.mem.set_u32(source + 4 * i, *word);
    }
    e.register(0x0270_0100, |e, a| {
        let at = e.mem.u32(a[0] + 0x10) + e.mem.u32(a[0] + 4);
        for i in 0..a[2] {
            let byte = e.mem.u8(at + i);
            e.mem.set_u8(a[1] + i, byte);
        }
        a[2].into_ret()
    });
    e.register(0x0270_0104, |e, a| {
        let at = e.mem.u32(a[0] + 0x10) + e.mem.u32(a[0] + 4);
        for i in 0..a[2] {
            let byte = e.mem.u8(a[1] + i);
            e.mem.set_u8(at + i, byte);
        }
        a[2].into_ret()
    });
    e.register(0x00a5_d610, |_, _| Ret::default());
    e.register(0x00a8_9af0, |_, _| Ret::default());
    (stream, source, destination)
}

#[test]
fn load_binary_reads_the_three_fields() {
    Diff::new(entry!(0x00a4_4530, grab_ik_note::load_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .stack_bytes(0)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (stream, _, _) = note_stream(
                e,
                &[
                    0x1111_1111,
                    0x2222_2222,
                    case.word(0),
                    case.f32(1).to_bits(),
                    case.word(2),
                ],
            );
            let this = e.mem.alloc(0x1c);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_the_three_fields() {
    Diff::new(entry!(0x00a4_45c0, grab_ik_note::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .stack_bytes(0)
        .goes_by_address(&[0x00a8_9af0])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (stream, _, _) = note_stream(e, &[]);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this + 8, 0x1111_1111);
            e.mem.set_u32(this + 0xc, 0x2222_2222);
            e.mem.set_u32(this + 0x10, case.word(0));
            e.mem.set_u32(this + 0x14, case.f32(1).to_bits());
            e.mem.set_u32(this + 0x18, case.word(2));
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_falls_through_the_switches() {
    Diff::new(entry!(
        0x00a4_4650,
        grab_ik_note::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .family(&engine_typed::process::PROCESS)
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[0, 1, 2, 5])])
    .setup(|e, case| {
        e.register(0x00a5_d6e0, |_, _| Ret::default());
        e.register(0x00a7_d550, |_, a| a[0].into_ret());
        e.register(0x00a7_d5e0, |_, a| a[0].into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        let storage = e.mem.alloc(0x10);
        e.mem.set_u32(strings + 4, storage);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 4);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this + 0x10, case.word(0));
        e.mem.set_u32(this + 0x14, 0x3f00_0000);
        e.mem.set_u32(this + 0x18, case.word(1));
        vec![this, strings]
    })
    .run()
    .assert_same();
}
