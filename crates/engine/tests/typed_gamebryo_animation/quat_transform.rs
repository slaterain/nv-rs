//! Differential tests for `NiQuatTransform`'s binary save and load and its viewer strings
//! (`engine_typed::animation::quat_transform`), each against its translation.
//!
//! The world: a transform (0x20 bytes) whose checked words are the case's; a `NiStream` (0x260
//! bytes) with its NIF file version (+0xd8) and its input (+0x24c) or output (+0x250) binary
//! stream; and stand-ins for the binary stream's read and write functions and for the
//! viewer-string helpers, which store what they are handed so the compared memory shows it.
//!
//! What stands in: every callee the translations call (the three- and four-float readers and
//! writers, the viewer-string makers, the array's growth and store). Nothing is called as a typed
//! function, so no family is named. Each comparison runs under both threads' control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::quat_transform;
use std::collections::VecDeque;

/// The `-FLT_MAX` marker and NaNs (a signalling one included) for the words copied through the
/// x87 and compared as floats.
const ODD_WORDS: [u32; 4] = [0xff7f_ffff, 0x7f80_0001, 0x7fc1_2345, 0x3f80_0000];

#[test]
fn save_binary_writes_translation_rotation_and_scale() {
    Diff::new(entry!(0x00a3_8b60, quat_transform::save_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&ODD_WORDS),
            Input::Of(&[0, 3, 0xffff_fffd]),
            Input::Of(&[0, 4, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            e.register(0x00a6_9780, |_, _| Ret::default());
            e.register(0x00a6_e4a0, |_, _| Ret::default());
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(stream.wrapping_add(0x250), output);
            e.mem.set_u32(output.wrapping_add(0xc), 0x0300_0104);
            e.mem.set_u32(output.wrapping_add(4), case.word(1));
            let destination = e.mem.alloc(4);
            e.mem.set_u32(output.wrapping_add(0x10), destination);
            let done = case.word(2);
            e.register_double(0x0300_0104, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                assert_eq!(a[2], 4);
                assert_eq!(a[4], 1);
                let at = e.mem.u32(a[0].wrapping_add(0x10));
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1].wrapping_add(i));
                    e.mem.set_u8(at.wrapping_add(i), byte);
                }
                done.into_ret()
            });
            let this = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem
                    .set_u32(this.wrapping_add(4 * i), 0x1111_1111u32.wrapping_mul(i + 1));
            }
            e.mem.set_u32(this.wrapping_add(0x1c), case.word(0));
            vec![this, stream]
        })
        .local_at(0x0300_0104, 3, 4)
        .control_words(&[OTHER_THREADS, MAIN_THREAD])
        .run()
        .assert_same();
}

#[test]
fn load_binary_reads_the_parts_and_old_set_flags() {
    // The version; the three set flags; the scale word; the input's position; the unset marker.
    Diff::new(entry!(0x00a3_8bb0, quat_transform::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0x0a01_006d, 0x0a01_006e, 0x0a00_0000, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&ODD_WORDS),
            Input::Of(&[0, 5, 0xffff_fffe]),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(900)
        .setup(|e, case| {
            e.map(0x0109_6000, 0x1000);
            e.mem.set_u32(0x0109_6b8c, ODD_WORDS[case.word(4) as usize]);
            e.register(0x00a5_9be0, |e, a| {
                for i in 0..3u32 {
                    e.mem.set_u32(a[0].wrapping_add(4 * i), 0x0101_0101 + i);
                }
                Ret::default()
            });
            e.register(0x00a6_9800, |e, a| {
                for i in 0..4u32 {
                    e.mem.set_u32(a[0].wrapping_add(4 * i), 0x0202_0202 + i);
                }
                Ret::default()
            });
            let stream = e.mem.alloc(0x260);
            let input = e.mem.alloc(0x20);
            e.mem.set_u32(stream.wrapping_add(0x24c), input);
            e.mem.set_u32(stream.wrapping_add(0xd8), case.word(0));
            e.mem.set_u32(input.wrapping_add(8), 0x0300_0100);
            e.mem.set_u32(input.wrapping_add(4), case.word(3));
            let flags = case.word(1);
            let mut answers = VecDeque::from(vec![
                case.word(2),
                flags & 1,
                (flags >> 1) & 1,
                (flags >> 2) & 1,
            ]);
            e.register_double(0x0300_0100, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), a[2]);
                let value = answers.pop_front().unwrap();
                e.mem.write(a[1], &value.to_le_bytes()[..a[2] as usize]);
                a[2].into_ret()
            });
            let this = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem.set_u32(this.wrapping_add(4 * i), 0x3333_3333);
            }
            vec![this, stream]
        })
        .local_at(0x0300_0100, 3, 4)
        .control_words(&[OTHER_THREADS, MAIN_THREAD])
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_lists_the_set_parts() {
    // The translation's x, the rotation's X and the scale; the array's shape.
    Diff::new(entry!(
        0x00a3_8cb0,
        quat_transform::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&ODD_WORDS),
        Input::Of(&ODD_WORDS),
        Input::Of(&ODD_WORDS),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.map(0x0102_4000, 0x1000);
        e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
        e.map(0x0300_0000, 0x1000);
        let strings = e.mem.alloc(0x10);
        let base = e.mem.alloc(0x100);
        e.mem.set_u32(strings.wrapping_add(4), base);
        let (capacity, size) = [(16u16, 8u16), (16, 16), (0, 0), (2, 3)][case.word(3) as usize];
        e.mem.set_u16(strings.wrapping_add(8), capacity);
        e.mem.set_u16(strings.wrapping_add(0xa), size);
        e.mem.set_u16(strings.wrapping_add(0xe), 1);
        e.register(0x00a7_d330, |_, a| (a[0] ^ 0x1000).into_ret());
        e.register(0x00a5_9af0, |_, a| (a[0] ^ 0x2000).into_ret());
        e.register(0x00a6_e190, |_, a| (a[0] ^ 0x3000).into_ret());
        e.register(0x00a7_d550, |e, a| {
            e.mem.set_u32(0x0300_0100, a[1]);
            (a[0] ^ 0x4000).into_ret()
        });
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0].wrapping_add(8), a[1] as u16);
            e.mem.set_u16(a[0].wrapping_add(0xa), a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let index = a[1];
            let text = e.mem.u32(a[2]);
            let array = e.mem.u32(a[0].wrapping_add(4));
            e.mem.set_u32(array.wrapping_add(4 * index), text);
            e.mem
                .set_u16(a[0].wrapping_add(0xa), (index as u16).wrapping_add(1));
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        for i in 0..8u32 {
            e.mem.set_u32(this.wrapping_add(4 * i), 0x4444_4444);
        }
        e.mem.set_u32(this, case.word(0));
        e.mem.set_u32(this.wrapping_add(0x10), case.word(1));
        e.mem.set_u32(this.wrapping_add(0x1c), case.word(2));
        vec![this, strings]
    })
    .local_at(0x0096_ae90, 2, 4)
    .control_words(&[OTHER_THREADS, MAIN_THREAD])
    .run()
    .assert_same();
}
