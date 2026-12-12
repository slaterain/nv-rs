//! The differential tests of the face model file names and the statistics vector
//! (`engine_typed::facegen::model_files`) against their translations, one function at a time:
//! the leaves named, every `typed_call!` into the face family gone by address to its translation
//! on both sides.
//!
//! The C runtime's string functions, the strings (`BSStringT`'s set and format), the archive look-up
//! and every engine callee outside the face family are doubles that do their work on the test's
//! memory: the formats are written at their addresses, the look-up finds a file on the call the
//! case says. The statistics vector's chain runs on vectors of 0x3c-byte elements whose
//! destructors, allocator and `operator new` and `delete` are doubles. Each case compares the
//! answer, the calls with their words and the memory behind them, memory and the heap.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::model_files;

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[
    0x0040_6ce0,
    0x0040_6d30,
    0x0040_6d50,
    0x0044_10f0,
    0x0044_d670,
    0x0044_d6c0,
];

/// The test's words: counters, what the doubles saw, the file found on which look-up, the age.
const TEST: u32 = 0x0300_0000;
const CALLS: u32 = TEST;
const SEEN: u32 = TEST + 0x20;
const LOOKUPS: u32 = TEST + 0x40;
const FOUND_ON: u32 = TEST + 0x44;
const AGE: u32 = TEST + 0x48;
/// The objects' virtual table and its slots (doubles).
const VTABLE: u32 = TEST + 0x400;
const SLOT_INNER: u32 = TEST + 0x800;
const SLOT_SHADER: u32 = TEST + 0x804;
const SLOT_RENDER: u32 = TEST + 0x808;
const RENDERER: u32 = TEST + 0x900;
/// The file names the cases take, 0x40 bytes apart.
const NAMES: u32 = TEST + 0x1000;
const NAME_TEXTS: [&[u8]; 5] = [
    b"",
    b"Characters\\Head\\Bob.nif",
    b"NoDot",
    b"Hair_Long.b.nif",
    b"Head_50",
];
/// Texts the doubles answer.
const TEXTURE: u32 = TEST + 0x1200;
const NO_HAT: u32 = TEST + 0x1240;
const HAT: u32 = TEST + 0x1250;
/// The two classes the lists check.
const FIRST_LIST: u32 = 0x011d_5bb8;
const SECOND_LIST: u32 = 0x011d_5ba8;
/// The manager's word, the extra data's name and the model loader.
const MANAGER: u32 = 0x011d_59e8;
const EXTRA_DATA_NAME: u32 = 0x011d_5b8c;
const MODEL_LOADER: u32 = 0x011c_3b3c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn counted(e: &mut Engine, at: u32) {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

/// Notes `word` in the doubles' running mix at `SEEN + slot`.
fn seen(e: &mut Engine, slot: u32, word: u32) {
    let at = SEEN + 4 * slot;
    let mixed = e.mem.u32(at).rotate_left(5) ^ word;
    e.mem.set_u32(at, mixed);
}

/// The C string at `at` (a mapped one; an address not mapped reads as its tag).
fn text_at(e: &Engine, at: u32) -> Vec<u8> {
    if !e.mem.is_mapped(at) {
        return format!("<{at:08x}>").into_bytes();
    }
    let mut out = Vec::new();
    for i in 0..0x200 {
        let b = e.mem.u8(at + i);
        if b == 0 {
            break;
        }
        out.push(b);
    }
    out
}

fn put_text(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, b) in (0u32..).zip(text) {
        e.mem.set_u8(at + i, *b);
    }
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// `format` with `words`: `%s` a word's text, `%c` its low byte, `%d` it signed.
fn formatted(e: &Engine, format: u32, words: &[u32]) -> Vec<u8> {
    let format = text_at(e, format);
    let mut words = words.iter();
    let mut out = Vec::new();
    let mut at = 0;
    while at < format.len() {
        if format[at] == b'%' && at + 1 < format.len() {
            let word = words.next().copied().unwrap_or(0);
            match format[at + 1] {
                b's' => out.extend(text_at(e, word)),
                b'c' => out.push(word as u8),
                _ => out.extend((word as i32).to_string().into_bytes()),
            }
            at += 2;
        } else {
            out.push(format[at]);
            at += 1;
        }
    }
    out
}

/// A heap copy of `text`.
fn heap_text(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    put_text(e, at, text);
    at
}

/// The name of case `i` (0: none).
fn name(i: u32) -> u32 {
    if i == 0 {
        0
    } else {
        NAMES + 0x40 * i
    }
}

/// The formats and texts at their addresses, the C runtime's string functions, the strings and the
/// archive look-up.
fn strings(e: &mut Engine) {
    e.map(TEST, 0x2000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x0101_9000, 0x1000);
    e.map(0x0101_d000, 0x1000);
    e.map(0x0104_a000, 0x1000);
    e.map(0x0106_5000, 0x1000);
    e.map(0x0119_b000, 0x1000);
    let texts: &[(u32, &[u8])] = &[
        (0x0101_1584, b""),
        (0x0101_9710, b"Meshes\\%s"),
        (0x0101_d7fc, b"Textures\\"),
        (0x0104_aad0, b"FaceGenHair"),
        (0x0106_5720, b"Face.cpp"),
        (0x0106_5778, b"%s.egm"),
        (0x0106_5780, b"%s%s.egm"),
        (0x0106_578c, b"%s.nif"),
        (0x0106_5794, b"%s.tri"),
        (0x0106_579c, b"%s%s.tri"),
        (0x0106_57a8, b"%s.egt"),
        (0x0106_57b0, b"T\\%s%c%d.dds"),
        (0x0106_57c4, b"T\\%s%c%d.ddx"),
        (0x0106_57d8, b"%s_50.NIF"),
        (0x0106_5804, b"EyeDefault.dds"),
        (NO_HAT, b"NoHat"),
        (HAT, b"Hat"),
        (TEXTURE, b"Head\\Face.dds"),
    ];
    for &(at, text) in texts {
        put_text(e, at, text);
    }
    e.mem.set_u32(0x0119_b734, NO_HAT);
    e.mem.set_u32(0x0119_b738, HAT);
    for (i, text) in (0u32..).zip(NAME_TEXTS) {
        put_text(e, NAMES + 0x40 * i, text);
    }
    // strcpy_s, strcpy, strcat_s, strcat.
    e.register(0x0040_6d30, |e, a| {
        let text = text_at(e, a[2]);
        put_text(e, a[0], &text);
        Ret::default()
    });
    e.register(0x0040_46f0, |e, a| {
        let text = text_at(e, a[1]);
        put_text(e, a[0], &text);
        ret(a[0])
    });
    e.register(0x0040_6d50, |e, a| {
        let mut text = text_at(e, a[0]);
        text.extend(text_at(e, a[2]));
        put_text(e, a[0], &text);
        Ret::default()
    });
    e.register(0x00ec_6380, |e, a| {
        let mut text = text_at(e, a[0]);
        text.extend(text_at(e, a[1]));
        put_text(e, a[0], &text);
        ret(a[0])
    });
    // strrchr, strchr.
    e.register(0x0040_ab30, |e, a| {
        let text = text_at(e, a[0]);
        let at = text.iter().rposition(|b| u32::from(*b) == a[1] & 0xff);
        ret(at.map_or(0, |i| a[0] + i as u32))
    });
    e.register(0x0043_b9d0, |e, a| {
        let text = text_at(e, a[0]);
        let at = text.iter().position(|b| u32::from(*b) == a[1] & 0xff);
        ret(at.map_or(0, |i| a[0] + i as u32))
    });
    // sprintf_s.
    e.register(0x0040_6d00, |e, a| {
        let text = formatted(e, a[2], &a[3..]);
        put_text(e, a[0], &text);
        ret(text.len() as u32)
    });
    // BSStringT: constructor, destructor, set, format.
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0040_37d0, |e, a| {
        let text = e.mem.u32(a[0]);
        seen(e, 0, text);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0040_37f0, |e, a| {
        let text = text_at(e, a[1]);
        let copy = heap_text(e, &text);
        e.mem.set_u32(a[0], copy);
        e.mem.set_u32(a[0] + 4, text.len() as u32);
        ret(1)
    });
    e.register(0x0040_6f60, |e, a| {
        let text = formatted(e, a[1], &a[2..]);
        let copy = heap_text(e, &text);
        e.mem.set_u32(a[0], copy);
        e.mem.set_u32(a[0] + 4, text.len() as u32);
        Ret::default()
    });
    // The path's split and the archive look-up (found on the call `FOUND_ON` says).
    e.register(0x00af_d270, |e, a| {
        let length = text_at(e, a[0]).len() as u32;
        e.mem.set_u32(a[1], a[0]);
        e.mem.set_u32(a[2], length);
        Ret::default()
    });
    e.register(0x00af_6540, |e, a| {
        counted(e, LOOKUPS);
        seen(e, 1, a[0] ^ e.mem.u32(a[1]) ^ e.mem.u32(a[2]));
        ret(u32::from(e.mem.u32(LOOKUPS) == e.mem.u32(FOUND_ON)))
    });
}

/// The objects' doubles: `00607310` (the form's word), the virtual slots (an object's +4, a
/// shader's answer, the renderer's hand-over noted), the `NiPointer`'s constructor and destructor,
/// `NiDynamicCast` (the object when its +4 is the class), `GetExtraData` (the object and name
/// mixed; nothing for name 0).
fn objects(e: &mut Engine) {
    e.map(TEST, 0x2000);
    e.register(0x0060_7310, |e, a| {
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0]) })
    });
    e.register(SLOT_INNER, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(SLOT_SHADER, |_, a| ret(a[1] ^ a[2].rotate_left(8)));
    e.register(SLOT_RENDER, |e, a| {
        counted(e, CALLS);
        seen(e, 2, a[1] ^ a[2] ^ a[3] ^ a[4]);
        Ret::default()
    });
    for (slot, at) in [
        (0x94, SLOT_INNER),
        (0x1c, SLOT_INNER),
        (0x118, SLOT_SHADER),
        (0xec, SLOT_RENDER),
    ] {
        e.mem.set_u32(VTABLE + slot, at);
    }
    e.mem.set_u32(RENDERER, VTABLE);
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0065_3270, |e, a| {
        ret(if a[1] != 0 && e.mem.u32(a[1] + 4) == a[0] {
            a[1]
        } else {
            0
        })
    });
    e.register(0x00a5_bdd0, |_, a| {
        ret(if a[1] == 0 { 0 } else { a[0] ^ a[1] })
    });
    e.map(0x011d_5000, 0x1000);
}

/// A form for the morph getters: none (`how` 0), without an object (1), an object whose slot 0x94
/// answers nothing (2), an answer whose `NiPointer` owner is missing (3), a held object of the first
/// class (4) or the second (5), an owner holding nothing (6).
fn form(e: &mut Engine, how: u32) -> u32 {
    if how == 0 {
        return 0;
    }
    let form = e.mem.alloc(0x10);
    if how == 1 {
        return form;
    }
    let object = e.mem.alloc(8);
    e.mem.set_u32(form, object);
    e.mem.set_u32(object, VTABLE);
    if how == 2 {
        return form;
    }
    let inner = e.mem.alloc(0xc);
    e.mem.set_u32(object + 4, inner);
    if how == 3 {
        return form;
    }
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(inner + 8, owner);
    if how == 6 {
        return form;
    }
    let held = e.mem.alloc(8);
    e.mem.set_u32(owner + 0x1c, held);
    e.mem
        .set_u32(held + 4, if how == 4 { FIRST_LIST } else { SECOND_LIST });
    form
}

const FORMS: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6]);

#[test]
fn facegen_model_files_slot_answer() {
    Diff::new(entry!(0x0065_30e0, model_files::slot_answer(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[FORMS])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            vec![form(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_held_object() {
    Diff::new(entry!(0x0065_3120, model_files::held_object(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_3180])
        .inputs(&[FORMS])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            vec![form(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_pointer_object() {
    Diff::new(entry!(0x0065_3180, model_files::pointer_object(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        // No owner, an owner holding nothing, one holding an object.
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            let this = e.mem.alloc(0xc);
            if case.word(0) != 0 {
                let owner = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, owner);
                if case.word(0) == 2 {
                    e.mem.set_u32(owner + 0x1c, 0x0700_0010);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_in_first_list() {
    Diff::new(entry!(0x0065_3230, model_files::in_first_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_3120])
        .inputs(&[FORMS])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            vec![form(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_in_second_list() {
    Diff::new(entry!(0x0065_3300, model_files::in_second_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_3120])
        .inputs(&[FORMS])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            vec![form(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_cursor_store() {
    Diff::new(entry!(0x0065_33f0, model_files::cursor_store(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            let this = e.mem.alloc(4);
            let target = e.mem.alloc(0xc);
            e.mem.set_u32(this, target);
            let source = e.mem.alloc(0xc);
            for word in 0..3 {
                e.mem
                    .set_u32(source + 4 * word, 0x7f80_0001 + word + case.word(0));
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_extra_data() {
    Diff::new(entry!(0x0065_3430, model_files::extra_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_3460])
        .inputs(&[Input::Of(&[0, 0x0700_0100]), Input::Of(&[0, 0x0700_0042])])
        .setup(|e, case: &Case| {
            objects(e);
            e.mem.set_u32(EXTRA_DATA_NAME, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_extra_data_name() {
    Diff::new(entry!(0x0065_3460, model_files::extra_data_name() -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x0700_0042])])
        .setup(|e, case: &Case| {
            e.map(0x011d_5000, 0x1000);
            e.mem.set_u32(EXTRA_DATA_NAME, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_apply_weighted() {
    Diff::new(entry!(0x0065_3470, model_files::apply_weighted(u32, f32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_3300, 0x0065_3340])
        .inputs(&[
            // The geometry's form (see `form`); then its data refusing the lock, or no vertices.
            Input::Of(&[0, 1, 4, 5, 15, 25]),
            // 0.0, 0.5, -1.0, -0.0, a quiet and a signalling NaN.
            Input::Of(&[
                0,
                0x3f00_0000,
                0xbf80_0000,
                0x8000_0000,
                0x7fc0_0000,
                0x7f80_0001,
            ]),
        ])
        .setup(|e, case: &Case| {
            strings(e);
            objects(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            // The geometry's data (its +4), its lock's answer (+0) and vertices (+4).
            e.register(0x0054_95f0, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(0x00a6_7360, |e, a| ret(e.mem.u32(a[0]) & 0xff));
            e.register(0x0053_4550, |e, a| {
                for word in 0..4 {
                    e.mem.set_u32(a[0] + 4 * word, 0);
                }
                ret(a[0])
            });
            e.register(0x00a6_7410, |e, a| {
                let vertices = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[1], vertices);
                e.mem.set_u32(a[1] + 4, 0xc);
                ret(a[1])
            });
            e.register(0x0066_2460, |e, a| {
                counted(e, CALLS);
                seen(e, 3, a[0] ^ a[1] ^ a[2] ^ a[3]);
                Ret::default()
            });
            e.register(0x00a6_73d0, |e, _| {
                counted(e, CALLS + 4);
                Ret::default()
            });
            let how = case.word(0);
            let geometry = form(e, how % 10);
            if geometry != 0 {
                let data = e.mem.alloc(8);
                e.mem.set_u32(geometry + 4, data);
                e.mem.set_u32(data, u32::from(how / 10 != 1));
                if how / 10 != 2 {
                    let made = e.mem.alloc(0x30);
                    e.mem.set_u32(data + 4, made);
                }
            }
            vec![geometry, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The cases' file names and hat indices (-1, 0, 1, 2).
const FILE_NAMES: Input = Input::Of(&[0, 1, 2, 3, 4]);
const HATS: Input = Input::Of(&[0xffff_ffff, 0, 1, 2]);

/// A string (two words) for a result, holding an old text.
fn result_string(e: &mut Engine) -> u32 {
    let string = e.mem.alloc(8);
    let old = heap_text(e, b"old");
    e.mem.set_u32(string, old);
    string
}

#[test]
fn facegen_model_files_egm_file() {
    Diff::new(entry!(0x0065_3520, model_files::egm_file(u32, u32, i32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[FILE_NAMES, HATS])
        .setup(|e, case: &Case| {
            strings(e);
            vec![result_string(e), name(case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_tri_file() {
    Diff::new(entry!(0x0065_36d0, model_files::tri_file(u32, u32, i32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[FILE_NAMES, HATS])
        .setup(|e, case: &Case| {
            strings(e);
            vec![result_string(e), name(case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_egt_file() {
    Diff::new(entry!(0x0065_37d0, model_files::egt_file(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[FILE_NAMES])
        .setup(|e, case: &Case| {
            strings(e);
            vec![result_string(e), name(case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_nif_file() {
    Diff::new(entry!(0x0065_3620, model_files::nif_file(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[FILE_NAMES])
        .setup(|e, case: &Case| {
            strings(e);
            vec![result_string(e), name(case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_nif_before_underscore() {
    Diff::new(entry!(
        0x0065_3c40,
        model_files::nif_before_underscore(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .inputs(&[FILE_NAMES])
    .setup(|e, case: &Case| {
        strings(e);
        vec![result_string(e), name(case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_low_lod_file() {
    Diff::new(entry!(0x0065_3a10, model_files::low_lod_file(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        // The look-up finds the file, or not.
        .inputs(&[FILE_NAMES, Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            strings(e);
            e.mem.set_u32(FOUND_ON, case.word(1));
            vec![result_string(e), name(case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_nearest_detail_file() {
    Diff::new(entry!(
        0x0065_3880,
        model_files::nearest_detail_file(u32, i32, u8, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .inputs(&[
        // Male, female, past the sexes, negative.
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Of(&[0, 35, 100, 101]),
        Input::Of(&[0, 1, 2]),
        // The `.ddx` found, a `.dds` on the second or fifth look-up, none.
        Input::Of(&[1, 2, 5, 0]),
    ])
    .setup(|e, case: &Case| {
        strings(e);
        e.mem.set_u32(FOUND_ON, case.word(3));
        vec![
            result_string(e),
            case.word(0),
            case.word(1),
            name(case.word(2)),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_kind_index() {
    Diff::new(entry!(0x0065_3cf0, model_files::kind_index(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 0xffff_ffff])])
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_hair_name() {
    Diff::new(entry!(0x0065_7820, model_files::hair_name(u32, i32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[HATS])
        .setup(|e, case: &Case| {
            strings(e);
            vec![e.mem.alloc(0x40), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_precache_geometry() {
    Diff::new(entry!(
        0x0065_7010,
        model_files::precache_geometry(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .inputs(&[
        // No object, no geometry, no data, a geometry that declines, one without a shader, all.
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 9]),
    ])
    .setup(|e, case: &Case| {
        strings(e);
        objects(e);
        // The geometry's data (+4), its `0043fad0` (+8) and shader (+0xc); the data's precache and
        // consistency noted at its +8 and +0xc; the renderer and its finish; the property.
        e.register(0x0054_95f0, |e, a| ret(e.mem.u32(a[0] + 4)));
        e.register(0x0043_fad0, |e, a| ret(e.mem.u32(a[0] + 8)));
        e.register(0x0040_30b0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
        e.register(0x0044_10f0, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            Ret::default()
        });
        e.register(0x00a6_7050, |e, a| {
            e.mem.set_u32(a[0] + 0xc, a[1] + 0x10);
            Ret::default()
        });
        e.register(0x0043_c4b0, |_, _| ret(RENDERER));
        e.register(0x00e7_4120, |e, a| {
            counted(e, CALLS + 4);
            seen(e, 4, a[0]);
            Ret::default()
        });
        e.register(0x00a5_9d30, |_, a| ret(a[0] ^ (a[1] << 12)));
        let how = case.word(0);
        let object = if how == 0 { 0 } else { e.mem.alloc(8) };
        if how >= 1 {
            e.mem.set_u32(object, VTABLE);
        }
        if how >= 2 {
            let geometry = e.mem.alloc(0x10);
            e.mem.set_u32(object + 4, geometry);
            if how >= 3 {
                let made = e.mem.alloc(0x10);
                e.mem.set_u32(geometry + 4, made);
            }
            e.mem.set_u32(geometry + 8, u32::from(how == 3));
            if how == 5 {
                let shader = e.mem.alloc(4);
                e.mem.set_u32(shader, VTABLE);
                e.mem.set_u32(geometry + 0xc, shader);
            }
        }
        vec![object, 7, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_clear_body_textures() {
    Diff::new(entry!(0x0065_70e0, model_files::clear_body_textures(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x0700_0100, 0x0700_0200])])
        .setup(|e, case: &Case| {
            strings(e);
            e.register(0x004a_c110, |_, a| ret(a[0] + 0x10));
            e.register(0x0061_47e0, |e, a| {
                put_text(e, a[2], b"Body");
                seen(e, 0, a[0] ^ a[1]);
                Ret::default()
            });
            e.register(0x0061_48f0, |e, a| {
                let mut text = text_at(e, a[2]);
                text.extend_from_slice(b".dds");
                put_text(e, a[3], &text);
                seen(e, 1, a[0] ^ a[1]);
                Ret::default()
            });
            e.register(0x00a6_1fb0, |e, a| {
                counted(e, CALLS);
                let first = e.mem.u32(a[0]);
                seen(e, 2, first);
                Ret::default()
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The doubles of the face's queue: the scope (its words noted), the face-gen data (made zero,
/// filled from the NPC's +4 template for the NPC's sex at +0, destroyed counted), the race, the
/// control's value (the age at `AGE`), the round and `_ftol2`, a texture's name, the head part
/// texture (when the NPC's +8 says), the queues (noted), a model's check (its word +0) and the two
/// extra names.
fn queue_doubles(e: &mut Engine) {
    e.register(0x0040_4eb0, |e, a| {
        e.mem.set_u32(a[0], a[1] ^ a[4]);
        seen(e, 0, a[2] ^ a[3]);
        Ret::default()
    });
    e.register(0x0040_4ee0, |e, a| {
        let scope = e.mem.u32(a[0]);
        seen(e, 0, scope);
        Ret::default()
    });
    e.register(0x005d_d590, |e, a| {
        for word in 0..0x3c {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        ret(a[0])
    });
    e.register(0x005d_d6f0, |e, _| {
        counted(e, CALLS);
        Ret::default()
    });
    e.register(0x005f_0cc0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x004a_c110, |_, a| ret(a[0] + 0x10));
    e.register(0x0061_41f0, |e, a| {
        let template = e.mem.u32(a[1] + 4);
        for word in 0..0x3c {
            let v = e.mem.u32(template + 4 * word);
            e.mem.set_u32(a[2] + 4 * word, v);
        }
        e.mem.set_u32(a[2] + 0x90, a[3]);
        Ret::default()
    });
    e.register(0x00aa_bdb0, |e, _| Ret {
        st0: f64::from(e.mem.f32(AGE)),
        ..Ret::default()
    });
    e.register(0x0040_6ce0, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).round(),
        ..Ret::default()
    });
    e.register(0x00ec_62c0, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(value as i32 as u32)
    });
    e.register(0x0040_8da0, |e, a| {
        seen(e, 1, a[0]);
        ret(TEXTURE)
    });
    e.register(0x0060_4310, |e, a| {
        put_text(e, a[2], b"Part.dds");
        ret(e.mem.u32(a[0] + 8))
    });
    e.register(0x0044_36c0, |e, a| queued(e, 2, a));
    e.register(0x0044_3d30, |e, a| queued(e, 3, a));
    e.register(0x0044_7bf0, |e, a| queued(e, 4, a));
    e.register(0x0044_8080, |e, a| queued(e, 5, a));
    e.register(0x0048_cee0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0048_e660, |e, a| {
        let mut text = text_at(e, a[0]);
        text.extend_from_slice(b"_a");
        put_text(e, a[1], &text);
        Ret::default()
    });
    e.register(0x0048_e6c0, |e, a| {
        let mut text = text_at(e, a[0]);
        text.extend_from_slice(b"_b");
        put_text(e, a[1], &text);
        Ret::default()
    });
}

/// A queue's words and its file's text, noted at `slot`.
fn queued(e: &mut Engine, slot: u32, a: &[u32]) -> Ret {
    let mut mixed = a[0] ^ a[2].rotate_left(3) ^ a[3].rotate_left(7);
    for (i, w) in (0u32..).zip(&a[4..]) {
        mixed ^= w.rotate_left(11 + i);
    }
    for b in text_at(e, a[1]) {
        mixed = mixed.rotate_left(1) ^ u32::from(b);
    }
    seen(e, slot, mixed);
    Ret::default()
}

/// The ages the control gives: 30.4, -5.0, 100.6, 0.0.
const AGES: [u32; 4] = [0x41f3_3333, 0xc0a0_0000, 0x42c9_3333, 0];

/// A head part (or extra part) whose model check (its word +0, or +0x24 for an extra part)
/// answers `passes`.
fn part(e: &mut Engine, passes: bool) -> u32 {
    let part = e.mem.alloc(0x40);
    e.mem.set_u32(part, u32::from(passes));
    e.mem.set_u32(part + 0x24, u32::from(passes));
    part
}

#[test]
fn facegen_model_files_queue_face() {
    Diff::new(entry!(0x0065_7150, model_files::queue_face(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_2440, 0x0065_3880])
        .inputs(&[
            // Eyes, hair, the head part texture.
            Input::Flag,
            Input::Flag,
            Input::Flag,
            // The head parts: none; 0, 1, 3 and 6 with models and textures (3's model failing the
            // check); 0 with a texture but no model, 2 with a model but no texture.
            Input::Of(&[0, 1, 2]),
            // The data's byte +0xd4.
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
            // The extra parts: none, one passing, a list of three (the second failing, the third
            // null).
            Input::Of(&[0, 1, 2]),
            // The detail texture found on the first look-up, the second, none; the NPC's sex.
            Input::Of(&[1, 2, 0]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            strings(e);
            queue_doubles(e);
            e.map(0x011d_5000, 0x1000);
            let manager = e.mem.alloc(0x200);
            e.mem.set_u32(MANAGER, manager);
            e.map(0x011c_3000, 0x1000);
            e.mem.set_u32(MODEL_LOADER, 0x0700_1c3c);
            e.mem.set_u32(AGE, AGES[case.word(5) as usize]);
            e.mem.set_u32(FOUND_ON, case.word(7));
            let template = e.mem.alloc(0xf0);
            if case.word(0) == 1 {
                let made = e.mem.alloc(0x40);
                e.mem.set_u32(template + 0x8c, made);
            }
            if case.word(1) == 1 {
                let made = e.mem.alloc(0x60);
                e.mem.set_u32(template + 0x80, made);
            }
            let models = e.mem.alloc(0x20);
            let textures = e.mem.alloc(0x20);
            e.mem.set_u32(template + 0x98, models);
            e.mem.set_u32(template + 0xa8, textures);
            let parts: &[(u32, bool, bool)] = match case.word(3) {
                0 => &[],
                1 => &[
                    (0, true, true),
                    (1, true, true),
                    (3, false, true),
                    (6, true, true),
                ],
                _ => &[(0, false, true), (2, true, false)],
            };
            for &(index, model, texture) in parts {
                let at = part(e, index != 3);
                if model {
                    e.mem.set_u32(models + 4 * index, at);
                }
                if texture {
                    let made = e.mem.alloc(8);
                    e.mem.set_u32(textures + 4 * index, made);
                }
            }
            e.mem.set_u8(template + 0xd4, case.word(4) as u8);
            match case.word(6) {
                0 => {}
                1 => {
                    let at = part(e, true);
                    e.mem.set_u32(template + 0xe4, at);
                }
                _ => {
                    let at = part(e, true);
                    e.mem.set_u32(template + 0xe4, at);
                    let second = e.mem.alloc(8);
                    let failing = part(e, false);
                    e.mem.set_u32(second, failing);
                    e.mem.set_u32(template + 0xe8, second);
                    let third = e.mem.alloc(8);
                    e.mem.set_u32(second + 4, third);
                }
            }
            let npc = e.mem.alloc(0xc);
            e.mem.set_u32(npc, case.word(8));
            e.mem.set_u32(npc + 4, template);
            e.mem.set_u32(npc + 8, case.word(2));
            vec![npc, 0x0700_0002, 0x0700_0003]
        })
        .max_cases(200)
        .run()
        .assert_same();
}

// ------------------------------------------------------------------------------------------------
// The statistics vector
// ------------------------------------------------------------------------------------------------

/// The vector's doubles: the base constructor and destructor, the length error, the allocator's
/// deallocation and the iterator category (each noted), `operator new` (the heap), `operator
/// delete`, `std::bad_alloc` and its throw (counted), an element's string and matrix destructors
/// (noted) and `_invalid_parameter_noinfo` (counted).
fn vector_doubles(e: &mut Engine) {
    e.map(TEST, 0x1000);
    e.register(0x0065_d3a0, |e, a| {
        e.mem.set_u32(a[0], 0x0b0b_0b0b);
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(a[0])
    });
    e.register(0x0065_cfb0, |e, a| {
        e.mem.set_u32(a[0], 0);
        seen(e, 0, a[0]);
        Ret::default()
    });
    e.register(0x0065_f640, |e, _| {
        counted(e, CALLS);
        Ret::default()
    });
    e.register(0x0064_df10, |e, a| {
        seen(e, 1, a[0] ^ a[1] ^ a[2].rotate_left(16));
        Ret::default()
    });
    e.register(0x0065_e750, |e, a| {
        seen(e, 2, a[0] ^ a[1] ^ a[2]);
        ret(0x15a)
    });
    e.register(0x0040_1000, |e, a| {
        let block = e.mem.alloc(a[0].max(4));
        ret(block)
    });
    e.register(0x0040_1030, |e, a| {
        counted(e, CALLS + 4);
        seen(e, 3, a[0]);
        Ret::default()
    });
    e.register(0x0044_d6c0, |e, a| {
        e.mem.set_u32(a[0], 0x0bad_0000 | a[1]);
        ret(a[0])
    });
    e.register(0x00ec_7894, |e, a| {
        counted(e, CALLS + 8);
        seen(e, 4, a[1]);
        Ret::default()
    });
    e.register(0x0044_a540, |e, a| {
        seen(e, 5, a[0]);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0044_9680, |e, a| {
        seen(e, 6, a[0]);
        e.mem.set_u32(a[0] + 0xc, 0);
        Ret::default()
    });
    e.register(0x00ec_7c56, |e, _| {
        counted(e, CALLS + 0xc);
        Ret::default()
    });
}

/// An element: its words numbered from `salt`.
fn element_at(e: &mut Engine, at: u32, salt: u32) {
    for word in 0..15 {
        e.mem.set_u32(at + 4 * word, salt * 0x100 + word);
    }
}

/// A statistics vector of `count` elements with room for `room` more (none at all: its words 0).
fn vector(e: &mut Engine, count: u32, room: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this, 0x0d0d_0d0d);
    e.mem.set_u32(this + 4, 0x0e0e_0e0e);
    e.mem.set_u32(this + 8, 0x0f0f_0f0f);
    if count + room != 0 {
        let first = e.mem.alloc(0x3c * (count + room));
        for i in 0..count {
            element_at(e, first + 0x3c * i, i + 1);
        }
        e.mem.set_u32(this + 0xc, first);
        e.mem.set_u32(this + 0x10, first + 0x3c * count);
        e.mem.set_u32(this + 0x14, first + 0x3c * (count + room));
    }
    this
}

const COUNTS: Input = Input::Of(&[0, 1, 3]);
const ROOM: Input = Input::Of(&[0, 2]);

#[test]
fn facegen_model_files_statistics_construct() {
    Diff::new(entry!(
        0x0065_7960,
        model_files::statistics_construct(Ptr) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_7cd0])
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![vector(e, case.word(0), 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistics_destruct() {
    Diff::new(entry!(0x0065_79d0, model_files::statistics_destruct(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_7d50])
        .inputs(&[COUNTS, ROOM])
        .setup(|e, case: &Case| {
            vector_doubles(e);
            vec![vector(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_statistic_count() {
    Diff::new(entry!(0x0065_7a30, model_files::statistic_count(Ptr) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        // A vector of each count; then words whose last is before the first, or not a whole
        // element on.
        .inputs(&[Input::Of(&[0, 1, 3, 4, 5])])
        .setup(|e, case: &Case| {
            vector_doubles(e);
            let how = case.word(0);
            let this = vector(e, how.min(3), 0);
            if how == 4 {
                e.mem.set_u32(this + 0xc, 0x0700_0100);
                e.mem.set_u32(this + 0x10, 0x0700_0010);
            } else if how == 5 {
                e.mem.set_u32(this + 0xc, 0x0700_0000);
                e.mem.set_u32(this + 0x10, 0x0700_0050);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_statistic_at() {
    Diff::new(entry!(0x0065_7a50, model_files::statistic_at(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_7a30])
        .inputs(&[COUNTS, Input::Of(&[0, 2, 3, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            vector_doubles(e);
            vec![vector(e, case.word(0), 1), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_cursor_step() {
    Diff::new(entry!(0x0065_7be0, model_files::cursor_step(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .inputs(&[Input::Of(&[0, 0xc, 0xffff_fff4])])
        .setup(|e, case: &Case| {
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, 0x0700_0100);
            e.mem.set_u32(this + 4, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_statistics_reserve() {
    Diff::new(entry!(
        0x0065_7cd0,
        model_files::statistics_reserve(Ptr, u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_7fd0, 0x0065_8020])
    // None, some, past the largest count (the length error).
    .inputs(&[Input::Of(&[0, 1, 3, 0x0444_4445, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![vector(e, 2, 1), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistics_release() {
    Diff::new(entry!(0x0065_7d50, model_files::statistics_release(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0065_7ff0])
        .inputs(&[COUNTS, ROOM])
        .setup(|e, case: &Case| {
            vector_doubles(e);
            vec![vector(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_statistics_max_size() {
    Diff::new(entry!(
        0x0065_7fd0,
        model_files::statistics_max_size(Ptr) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_8100])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _: &Case| {
        vector_doubles(e);
        vec![vector(e, 0, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistics_destroy() {
    Diff::new(entry!(
        0x0065_7ff0,
        model_files::statistics_destroy(Ptr, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_8bd0])
    .inputs(&[COUNTS])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        let this = vector(e, case.word(0), 1);
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        vec![this, first, last]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistics_allocate() {
    Diff::new(entry!(
        0x0065_8020,
        model_files::statistics_allocate(Ptr, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_8c10])
    // None, some, two whose size overflows (`std::bad_alloc`, then the wrapped size).
    .inputs(&[Input::Of(&[0, 1, 3, 0x0444_4445, 0x0888_8889])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![vector(e, 0, 0) + 8, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_max_statistics() {
    Diff::new(entry!(0x0065_8100, model_files::max_statistics(Ptr) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .inputs(&[Input::Of(&[0, 0x0700_0008])])
        .run()
        .assert_same();
}

#[test]
fn facegen_model_files_destroy_range() {
    Diff::new(entry!(
        0x0065_8bd0,
        model_files::destroy_range(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_9260])
    .inputs(&[COUNTS])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        let this = vector(e, case.word(0), 1);
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        vec![first, last, this + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_allocate_statistics() {
    Diff::new(entry!(
        0x0065_8c10,
        model_files::allocate_statistics(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .inputs(&[Input::Of(&[0, 1, 3, 0x0444_4445, 0x0888_8889])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_destroy_each() {
    Diff::new(entry!(
        0x0065_9260,
        model_files::destroy_each(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_92f0])
    .inputs(&[COUNTS])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        let this = vector(e, case.word(0), 1);
        let (first, last) = (e.mem.u32(this + 0xc), e.mem.u32(this + 0x10));
        vec![first, last, this + 8, 0x5a]
    })
    .run()
    .assert_same();
}

/// An element of its own.
fn lone_element(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(0x3c);
    element_at(e, at, 7);
    at
}

#[test]
fn facegen_model_files_allocator_destroy() {
    Diff::new(entry!(
        0x0065_92f0,
        model_files::allocator_destroy(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .goes_by_address(&[0x0065_9360])
    .inputs(&[Input::Of(&[0, 0x0700_0008])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![case.word(0), lone_element(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_destroy_statistic() {
    Diff::new(entry!(
        0x0065_9360,
        model_files::destroy_statistic(Ptr) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .goes_by_address(&[0x0065_9380])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _: &Case| {
        vector_doubles(e);
        vec![lone_element(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistic_deleting_destructor() {
    Diff::new(entry!(
        0x0065_9380,
        model_files::statistic_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .goes_by_address(&[0x0065_93e0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        vector_doubles(e);
        vec![lone_element(e), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_files_statistic_destructor() {
    Diff::new(entry!(0x0065_93e0, model_files::statistic_destructor(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        // The matrix destructor (`00449680`, the face family's) goes by address to its double.
        .goes_by_address(&[0x0044_9680])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _: &Case| {
            vector_doubles(e);
            vec![lone_element(e)]
        })
        .run()
        .assert_same();
}
