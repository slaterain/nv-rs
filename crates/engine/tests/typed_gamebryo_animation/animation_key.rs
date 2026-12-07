//! The differential tests of the animation keys family's common functions
//! (`engine_typed::animation::animation_key`) against their translations: the Euler rotation key's
//! constructor, `CopySequence` and `GuaranteeKeyAtStartAndEnd`.
//!
//! The world: the per-key-type tables of `.data` (key sizes, array makers, key copies and the
//! start/end functions) filled with stand-ins, the memory manager's allocate, the quaternion and
//! rotation key constructors; the keys and their times built in each test from the case's floats
//! (before, at and after the range, a NaN time, and the Euler sequences' empty and non-empty
//! cases). Each comparison runs under both threads' control words: the relative time of a copied
//! key is an x87 `FSUB` and store.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::animation_key;

const KEY_SIZES: u32 = 0x011f_3758;
const START_AND_END_FUNCTIONS: u32 = 0x011f_3810;
const ARRAY_FUNCTIONS: u32 = 0x011f_3930;
const COPY_FUNCTIONS: u32 = 0x011f_39c0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const QUATERNION_CONSTRUCTOR: u32 = 0x00a6_db50;
const ROTATION_KEY_BASE_CONSTRUCTOR: u32 = 0x00a2_9ad0;

/// The stand-ins the tables point at: the array maker, the key copy and the start/end function.
const MAKE: u32 = 0x7600_0000;
const COPY: u32 = 0x7600_0010;
const GUARANTEE: u32 = 0x7600_0020;

const EULER_KEY: u32 = 4;
const EULER_NUM_KEYS: u32 = 0x14;
const EULER_TYPES: u32 = 0x20;
const EULER_SIZES: u32 = 0x2c;
const EULER_KEYS: u32 = 0x30;
const EULER_LAST_INDEX: u32 = 0x3c;
const EULER_KEY_SIZE: u32 = 0x48;

/// The exe's data pages and the stand-ins: key sizes by table index (8 or 12 bytes), every table
/// entry an index may reach, the array maker (zeroed memory for `count` keys of 8 bytes), the copy
/// of both words of a key, the start/end function (it adds a key: the count grows), the memory
/// manager's allocate, and the constructors the Euler key's creation calls.
fn world(e: &mut Engine) {
    for page in [0x011f_3000, 0x011f_4000, 0x011f_6000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(MEMORY_MANAGER, MEMORY_MANAGER);
    for i in 0..24u32 {
        e.mem
            .set_u8(KEY_SIZES.wrapping_add(i), if i % 2 == 0 { 8 } else { 12 });
    }
    for i in 0..18u32 {
        e.mem.set_u32(ARRAY_FUNCTIONS + 4 * i, MAKE);
        e.mem.set_u32(COPY_FUNCTIONS + 4 * i, COPY);
        e.mem.set_u32(START_AND_END_FUNCTIONS + 4 * i, GUARANTEE);
    }
    e.register(MAKE, |e, a| e.mem.alloc(8 * a[0]).into_ret());
    e.register(COPY, |e, a| {
        for i in 0..2 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        Ret::default()
    });
    e.register(GUARANTEE, |e, a| {
        let count = e.mem.u32(a[2]).wrapping_add(1);
        e.mem.set_u32(a[2], count);
        Ret::default()
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(ROTATION_KEY_BASE_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], 0x1234_5678);
        Ret::default()
    });
    e.register(QUATERNION_CONSTRUCTOR, |e, a| {
        for i in 0..4usize {
            e.mem.set_u32(a[0] + 4 * i as u32, a[1 + i]);
        }
        Ret::default()
    });
}

/// `count` float keys of 8 bytes (time, then 10 times it) with times from the pattern: around the
/// range (before, at, after the end), a NaN, the ends alternating, or spread from begin to end.
fn float_keys(e: &mut Engine, count: u32, begin: f32, end: f32, pattern: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let keys = e.mem.alloc(8 * count);
    for k in 0..count {
        let time = match pattern {
            0 => [begin - 1.0, begin, end, end + 1.0, f32::NAN][k as usize % 5],
            1 => [f32::NAN, end, begin, begin - 1.0, end + 1.0][k as usize % 5],
            2 => {
                if k % 2 == 0 {
                    begin
                } else {
                    end
                }
            }
            _ => begin + (end - begin) * (k as f32 / 8.0),
        };
        e.mem.set_f32(keys + 8 * k, time);
        e.mem.set_f32(keys + 8 * k + 4, 10.0 * time);
    }
    keys
}

#[test]
fn animation_key_construct_euler_rot_key() {
    // Each sequence's keys selector (none or an array), count and type.
    Diff::new(entry!(
        0x00a3_d540,
        animation_key::construct_euler_rot_key(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, case| {
        world(e);
        let key = e.mem.alloc(EULER_KEY_SIZE);
        let mut words = vec![key];
        for i in 0..3u32 {
            let count = case.word(3 * i as usize + 1);
            let keys = if case.word(3 * i as usize) == 0 {
                0
            } else {
                e.mem.alloc(8 * count)
            };
            words.push(keys);
            words.push(count);
            words.push(case.word(3 * i as usize + 2));
        }
        words
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn animation_key_copy_sequence() {
    // The content and key type; the times' pattern; the count; the range's begin and end; whether
    // the Euler block's allocation fails; the Euler sequences' counts (a bit each: 0 or its index).
    Diff::new(entry!(
        0x00a3_d630,
        animation_key::copy_sequence(u32, u32, Ptr<_>, u32, f32, f32, Ptr<_>, Ptr<_>)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 8, 9]),
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        world(e);
        let content = case.word(0);
        let key_type = case.word(1);
        let count = case.word(3);
        let begin = case.f32(4);
        let end = case.f32(5);
        let keys = if key_type == EULER_KEY {
            let euler = e.mem.alloc(EULER_KEY_SIZE);
            for i in 0..3u32 {
                let sub_count = if (case.word(7) >> i) & 1 != 0 {
                    0
                } else {
                    1 + i
                };
                let sub_keys = float_keys(e, sub_count, begin, end, case.word(2));
                e.mem.set_u32(euler + EULER_NUM_KEYS + 4 * i, sub_count);
                e.mem.set_u32(euler + EULER_TYPES + 4 * i, 1);
                e.mem.set_u32(euler + EULER_KEYS + 4 * i, sub_keys);
            }
            euler
        } else {
            float_keys(e, count, begin, end, case.word(2))
        };
        if case.word(6) == 1 {
            e.map(0, 0x1000);
            e.register(MEMORY_MANAGER_ALLOCATE, |_, _| Ret::default());
        }
        let new_keys = e.mem.alloc(4);
        let new_count = e.mem.alloc(4);
        e.mem.set_u32(new_keys, 0x1234_5678);
        e.mem.set_u32(new_count, 0x9abc_def0);
        vec![
            content,
            key_type,
            keys,
            count,
            begin.to_bits(),
            end.to_bits(),
            new_keys,
            new_count,
        ]
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn animation_key_guarantee_key_at_start_and_end() {
    // The content and key type; the count; the range's begin and end; the pattern (bit 0: the one
    // key is at begin; the Euler sequences' counts, bit per sequence, and their first time at
    // begin with bit 2).
    Diff::new(entry!(
        0x00a3_d930,
        animation_key::guarantee_key_at_start_and_end(u32, u32, Ptr<_>, Ptr<_>, f32, f32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .max_cases(600)
    .setup(|e, case| {
        world(e);
        let content = case.word(0);
        let key_type = case.word(1);
        let count = case.word(2);
        let begin = case.f32(3);
        let end = case.f32(4);
        let pattern = case.word(5);
        let (keys_ref, count_ref) = if key_type == EULER_KEY {
            let euler = e.mem.alloc(EULER_KEY_SIZE);
            for i in 0..3u32 {
                let sub_count = if (pattern >> i) & 1 != 0 { 0 } else { count };
                let first = if pattern & 4 != 0 { begin } else { begin + 1.0 };
                let sub_keys = if sub_count == 0 {
                    0
                } else {
                    let keys = e.mem.alloc(8 * sub_count);
                    for k in 0..sub_count {
                        let time = if k == 0 { first } else { begin + k as f32 };
                        e.mem.set_f32(keys + 8 * k, time);
                        e.mem.set_f32(keys + 8 * k + 4, 10.0 * time);
                    }
                    keys
                };
                e.mem.set_u32(euler + EULER_NUM_KEYS + 4 * i, sub_count);
                e.mem.set_u32(euler + EULER_TYPES + 4 * i, 1);
                e.mem.set_u32(euler + EULER_KEYS + 4 * i, sub_keys);
                e.mem.set_u32(euler + EULER_LAST_INDEX + 4 * i, 7);
                e.mem.set_u8(euler + EULER_SIZES + i, 0xff);
            }
            let keys_ref = e.mem.alloc(4);
            e.mem.set_u32(keys_ref, euler);
            (keys_ref, 0)
        } else {
            let keys = if count == 0 {
                0
            } else {
                let keys = e.mem.alloc(8 * count);
                for k in 0..count {
                    let time = if k == 0 && pattern & 1 != 0 {
                        begin
                    } else {
                        begin + k as f32
                    };
                    e.mem.set_f32(keys + 8 * k, time);
                    e.mem.set_f32(keys + 8 * k + 4, 10.0 * time);
                }
                keys
            };
            let keys_ref = e.mem.alloc(4);
            let count_ref = e.mem.alloc(4);
            e.mem.set_u32(keys_ref, keys);
            e.mem.set_u32(count_ref, count);
            (keys_ref, count_ref)
        };
        vec![
            content,
            key_type,
            keys_ref,
            count_ref,
            begin.to_bits(),
            end.to_bits(),
        ]
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .run()
    .assert_same();
}
