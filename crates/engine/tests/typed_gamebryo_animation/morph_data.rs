//! Differential coverage for `NiMorphData` (`crates/engine-typed/src/animation/morph_data.rs`):
//! each typed function against its translation in `nimorphdata.rs`, on the same memory and call
//! words, under both x87 control words (the animation family runs on main and the AI threads).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{morph_data, ANIMATION};

const EMPTY: u32 = 0x0109_b220;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const VECTOR_ITERATOR: u32 = 0x0040_1050;
const OBJECT_LOAD: u32 = 0x00a5_d610;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_REGISTER: u32 = 0x00a5_d2f0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_VIEWER: u32 = 0x00a5_d6e0;
const OBJECT_SAVE: u32 = 0x00a8_9af0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const CSTRING_FIXED: u32 = 0x00a6_4ea0;
const FIXED_STRING: u32 = 0x00a6_4df0;
const SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const FLOAT_INTERP_CONSTRUCT: u32 = 0x00a3_c340;
const REPLACE_KEYS: u32 = 0x0052_ce40;
const SPRINTF: u32 = 0x00a3_05b0;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const COLOR_LOAD: u32 = 0x00a5_9be0;
const KEY_SIZE_TABLE: u32 = 0x011f_3758;
const KEY_LOAD_TABLE: u32 = 0x011f_3db0;
const KEY_AFTER_TABLE: u32 = 0x011f_3780;
const VIEWER_GROW: u32 = 0x0096_ad30;
const VIEWER_SET_AT: u32 = 0x0096_ae90;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const VIEWER_STRING_FIXED: u32 = 0x00a7_d5e0;
const RTTI: u32 = 0x011f_3e74;
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_REGISTER_FIXED: u32 = 0x20;

/// Stand-in callees of the test's own.
const READ: u32 = 0x00ee_0400;
const WRITE: u32 = 0x00ee_0500;
const DELETE_THIS: u32 = 0x00ee_0600;
const COLLAPSE: u32 = 0x00ee_0700;
const LOAD_KEYS: u32 = 0x00ee_0800;
const AFTER_LOAD: u32 = 0x00ee_0900;
const REGISTER_FIXED: u32 = 0x00ee_0a00;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The interlocked import slots, counting in memory as the exe's do.
fn interlocked(e: &mut Engine) {
    e.register_double(INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.register_double(DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
}

/// The empty fixed string's handle at `EMPTY`.
fn empty_string(e: &mut Engine) {
    e.map(EMPTY, 4);
    e.mem.set_u32(EMPTY, 0x0900_0008);
}

/// A counted fixed string: its handle, with its count at handle - 8.
fn counted_name(e: &mut Engine, count: u32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(block, count);
    block + 8
}

/// An interpolator object: its vtable (slot 4 deletes it, slot 0xbc collapses it), its count.
fn interpolator(e: &mut Engine, count: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + SLOT_DELETE_THIS, DELETE_THIS);
    e.mem.set_u32(vtable + SLOT_COLLAPSE, COLLAPSE);
    let object = e.mem.alloc(0x18);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

/// The doubles of the interpolators' virtual calls.
fn interpolator_doubles(e: &mut Engine) {
    e.register(DELETE_THIS, |_, _| Ret::default());
    e.register(COLLAPSE, |_, _| Ret::default());
}

/// Morph data with `count` targets (names `name + index`, `verts` 12-byte vertices each whose
// first float is `vertex`).
fn morph_data(e: &mut Engine, count: u32, verts: u32, name: u32, vertex: u32) -> u32 {
    let data = e.mem.alloc(0x18);
    let targets = e.mem.alloc(0x10 * count.max(1));
    for i in 0..count {
        let vertices = e.mem.alloc(12 * verts.max(1));
        for k in 0..3 * verts {
            e.mem
                .set_u32(vertices + 4 * k, (k as f32).to_bits().wrapping_add(vertex));
        }
        e.mem.set_u32(targets + 0x10 * i, vertices);
        e.mem.set_u32(targets + 0x10 * i + 4, name + i);
    }
    e.mem.set_u32(data + 0x08, count);
    e.mem.set_u32(data + 0x0c, verts);
    e.mem.set_u32(data + 0x10, targets);
    data
}

/// A stream whose input reads from a captured file: each read copies what is left of the file
/// into the buffer (up to 0x100 bytes), advances the cursor by the whole size and answers it.
fn input_stream(e: &mut Engine, version: u32, file: Vec<u8>) -> u32 {
    let stream = e.mem.alloc(0x260);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(input + 0x8, READ);
    let mut at = 0u32;
    e.register_double(READ, move |e, a| {
        let size = a[2];
        for i in 0..size.min(0x100) {
            let byte = file.get(at.wrapping_add(i) as usize).copied().unwrap_or(0);
            e.mem.set_u8(a[1].wrapping_add(i), byte);
        }
        at = at.wrapping_add(size);
        ret(size)
    });
    stream
}

/// A stream whose output writes into `sink`, one write after another.
fn output_stream(e: &mut Engine, sink: u32) -> u32 {
    let stream = e.mem.alloc(0x260);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x250, output);
    e.mem.set_u32(output + 0xc, WRITE);
    let mut at = 0u32;
    e.register_double(WRITE, move |e, a| {
        for i in 0..a[2].min(0x100) {
            let byte = e.mem.u8(a[1].wrapping_add(i));
            e.mem.set_u8(sink.wrapping_add(at).wrapping_add(i), byte);
        }
        at = at.wrapping_add(a[2]);
        ret(a[2])
    });
    stream
}

fn push_word(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

#[test]
fn morph_target_construct_clears_the_target() {
    Diff::new(entry!(
        0x00a4_15f0,
        morph_data::morph_target_construct(Ptr<_>) -> Ptr
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        e.map(EMPTY, 4);
        e.mem.set_u32(EMPTY, 0x5550);
        let target = e.mem.alloc(0x10);
        e.mem.write(target, &[0xaa; 0x10]);
        vec![target]
    })
    .run()
    .assert_same();
}

#[test]
fn morph_target_destruct_frees_releases_and_uncounts() {
    // Bit 0: the name is the empty string; bit 1: an interpolator, whose count bit 2 says.
    Diff::new(entry!(
        0x00a4_1610,
        morph_data::morph_target_destruct(Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 6, 7])])
    .setup(|e, case| {
        let kind = case.word(0);
        empty_string(e);
        interlocked(e);
        interpolator_doubles(e);
        e.register(DEALLOCATE, |_, _| Ret::default());
        let interpolator = interpolator(e, kind >> 2 & 1);
        let name = if kind & 1 != 0 {
            counted_name(e, 3)
        } else {
            e.mem.u32(EMPTY)
        };
        let target = e.mem.alloc(0x10);
        e.mem.set_u32(target, 0x4000);
        e.mem.set_u32(target + 4, name);
        e.mem
            .set_u32(target + 0xc, if kind & 2 != 0 { interpolator } else { 0 });
        vec![target]
    })
    .run()
    .assert_same();
}

#[test]
fn morph_target_vector_deleting_destructor_destroys_each_target() {
    // The flags; the element count; per element the name (bit i: empty), the interpolator (bit
    // i+1) and its count (bit i+3).
    Diff::new(entry!(
        0x00a4_1660,
        morph_data::morph_target_vector_deleting_destructor(Ptr<_>, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .setup(|e, case| {
        let (flags, count, pattern) = (case.word(0), case.word(1), case.word(2));
        empty_string(e);
        interlocked(e);
        interpolator_doubles(e);
        e.register(DEALLOCATE, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + SLOT_DELETE_THIS, DELETE_THIS);
        let block = e.mem.alloc(4 + 0x10 * count.max(1));
        e.mem.set_u32(block, count);
        let array = block + 4;
        for i in 0..count.max(1) {
            let element = array + 0x10 * i;
            e.mem.set_u32(element, 0x3000 + i);
            let name = if pattern >> i & 1 != 0 {
                e.mem.u32(EMPTY)
            } else {
                counted_name(e, 2)
            };
            e.mem.set_u32(element + 4, name);
            if pattern >> (i + 1) & 1 != 0 {
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, vtable);
                e.mem.set_u32(object + 4, pattern >> (i + 3) & 1);
                e.mem.set_u32(element + 0xc, object);
            }
        }
        vec![array, flags]
    })
    .run()
    .assert_same();
}

#[test]
fn register_streamables_registers_every_target_name() {
    // The base's answer; the target count.
    Diff::new(entry!(
        0x00a4_1710,
        morph_data::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(OBJECT_REGISTER, move |_, _| ret(answer));
        e.register(REGISTER_FIXED, |_, _| ret(1));
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + SLOT_REGISTER_FIXED, REGISTER_FIXED);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, vtable);
        let count = case.word(1);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, count);
        let targets = e.mem.alloc(0x10 * count.max(1));
        e.mem.set_u32(this + 0x10, targets);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_read_floats_reads_in_one_call() {
    // The float count (one that wraps the byte size too).
    Diff::new(entry!(
        0x00a4_1770,
        morph_data::stream_read_floats(Ptr<_>, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3, 0x4000_0000])])
    .setup(|e, case| {
        let count = case.word(0);
        let stream = input_stream(e, 0, Vec::new());
        let floats = e.mem.alloc(0x40);
        e.mem.write(floats, &[0xcc; 0x40]);
        let _ = count;
        vec![stream, floats, count]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_write_floats_writes_in_one_call() {
    // The float count (one that wraps the byte size too).
    Diff::new(entry!(
        0x00a4_17b0,
        morph_data::stream_write_floats(Ptr<_>, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3, 0x4000_0000])])
    .setup(|e, case| {
        let count = case.word(0);
        let sink = e.mem.alloc(0x100);
        let stream = output_stream(e, sink);
        let floats = e.mem.alloc(0x40);
        for i in 0..0x10u32 {
            e.mem.set_u32(floats + 4 * i, 0x3f00_0000 + i);
        }
        vec![stream, floats, count]
    })
    .run()
    .assert_same();
}

#[test]
fn morph_target_is_equal_compares_vertices_and_names() {
    // The vertex count; whether the names differ; one swept float; a mask on the second lane.
    Diff::new(entry!(
        0x00a4_17f0,
        morph_data::morph_target_is_equal(Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::F32,
        Input::Of(&[0, 1, 0x8000_0000]),
    ])
    .setup(|e, case| {
        let count = case.word(0);
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        let n = count.max(1);
        let ours = e.mem.alloc(12 * n);
        let theirs = e.mem.alloc(12 * n);
        for k in 0..3 * n {
            let bits = if k == 0 {
                case.f32(2).to_bits()
            } else {
                (k as f32).to_bits()
            };
            e.mem.set_u32(ours + 4 * k, bits);
            let other = if k == 1 { bits ^ case.word(3) } else { bits };
            e.mem.set_u32(theirs + 4 * k, other);
        }
        e.mem.set_u32(this, ours);
        e.mem.set_u32(other, theirs);
        e.mem.set_u32(this + 4, 0x100);
        e.mem
            .set_u32(other + 4, if case.word(1) != 0 { 0x200 } else { 0x100 });
        vec![this, other, count]
    })
    .run()
    .assert_same();
}

#[test]
fn is_equal_checks_counts_flags_and_targets() {
    // The base's answer; both target counts; a vertex-count, relative-byte, name or vertex
    // difference.
    Diff::new(entry!(
        0x00a4_18a0,
        morph_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_17f0])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(OBJECT_IS_EQUAL, move |_, _| ret(answer));
        let name = if case.word(5) != 0 { 0x101 } else { 0x100 };
        let vertex = if case.word(6) != 0 { 1 } else { 0 };
        let a = morph_data(e, case.word(1), 2, 0x100, 0);
        let b = morph_data(e, case.word(2), 2 + case.word(3), name, vertex);
        if case.word(4) != 0 {
            e.mem.set_u8(b + 0x14, 1);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn morph_target_load_binary_reads_name_weight_and_vertices() {
    // The file version; the vertex count (one that overflows its byte size).
    Diff::new(entry!(
        0x00a4_1940,
        morph_data::morph_target_load_binary(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[
            0x0a01_0067,
            0x0a01_0068,
            0x1401_0001,
            0x1401_0002,
            0x1401_0003,
            0x1402_0007,
        ]),
        Input::Of(&[0, 1, 3, 0x5555_5555]),
    ])
    .setup(|e, case| {
        let (version, count) = (case.word(0), case.word(1));
        let stream = input_stream(e, version, vec![0x11; 0x40]);
        e.register(FIXED_STRING, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            Ret::default()
        });
        e.register(CSTRING_FIXED, |e, a| {
            e.mem.set_u32(a[1], 0x5678);
            Ret::default()
        });
        let vertices = e.mem.alloc(0x80);
        e.register_double(ALLOCATE, move |_, _| ret(vertices));
        let target = e.mem.alloc(0x10);
        e.mem.write(target, &[0xaa; 0x10]);
        vec![target, stream, count]
    })
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor_destroys_the_targets() {
    // The flags; whether the target array is there; its element count.
    Diff::new(entry!(
        0x00a4_1a00,
        morph_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a4_1660])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Of(&[1, 2])])
    .setup(|e, case| {
        let (flags, present, count) = (case.word(0), case.word(1), case.word(2));
        empty_string(e);
        interlocked(e);
        interpolator_doubles(e);
        e.register(DEALLOCATE, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this, 0x1111);
        if present != 0 {
            let block = e.mem.alloc(4 + 0x10 * count);
            e.mem.set_u32(block, count);
            for i in 0..count {
                let element = block + 4 + 0x10 * i;
                e.mem.set_u32(element, 0x3000 + i);
                let name = if i == 0 {
                    e.mem.u32(EMPTY)
                } else {
                    counted_name(e, 2)
                };
                e.mem.set_u32(element + 4, name);
                if i == 0 {
                    let object = interpolator(e, 1);
                    e.mem.set_u32(element + 0xc, object);
                }
            }
            e.mem.set_u32(this + 0x10, block + 4);
        }
        vec![this, flags]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

/// `LoadBinary`'s setup: a stream of `count` targets of `verts` vertices with a file version, a
/// relative byte, a key count and type, and a name and interpolator allocation choice.
fn load_binary_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    let version = case.word(0);
    let count = case.word(1);
    let verts = case.word(2);
    let relative = case.word(3);
    let key_count = case.word(4);
    let key_type = case.word(5);
    let name_kind = case.word(6);
    let interp_fails = case.word(7);

    empty_string(e);
    interlocked(e);
    interpolator_doubles(e);
    e.register(OBJECT_LOAD, |_, _| Ret::default());

    // The file: the header, then each target's weight (new files in range) or keys (old files)
    // and vertices.
    let mut file = Vec::new();
    push_word(&mut file, count);
    push_word(&mut file, verts);
    file.push(relative as u8);
    for _ in 0..count {
        if version >= 0x0a01_0068 {
            if (0x0a01_0068..0x1401_0003).contains(&version) {
                push_word(&mut file, 0x3f00_0000);
            }
        } else {
            push_word(&mut file, key_count);
            push_word(&mut file, key_type);
        }
        for k in 0..verts.wrapping_mul(12).min(0x100) {
            file.push(k as u8);
        }
    }
    let stream = input_stream(e, version, file);
    e.register(FIXED_STRING, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        Ret::default()
    });
    e.register(CSTRING_FIXED, |e, a| {
        e.mem.set_u32(a[1], 0x5678);
        Ret::default()
    });

    // The targets array: each target constructed (the empty name), the first with an
    // interpolator to release.
    let old_interpolator = interpolator(e, 1);
    let empty = e.mem.u32(EMPTY);
    e.register_double(VECTOR_ITERATOR, move |e, a| {
        for i in 0..a[2] {
            let target = a[0] + 0x10 * i;
            e.mem.set_u32(target, 0);
            e.mem.set_u32(target + 4, empty);
            e.mem.set_u32(target + 8, 0);
            e.mem
                .set_u32(target + 0xc, if i == 0 { old_interpolator } else { 0 });
        }
        Ret::default()
    });

    // Allocations: the target array first, then each vertex array.
    e.register_double(ALLOCATE, move |e, a| {
        let size = if a[1] > 0x1000 { 0x1000 } else { a[1].max(4) };
        ret(e.mem.alloc(size))
    });

    // The old targets' keys: the tables hold this key type's entries.
    e.map(KEY_SIZE_TABLE, 0x10);
    e.map(KEY_LOAD_TABLE, 0x40);
    e.map(KEY_AFTER_TABLE, 0x40);
    e.mem.set_u8(KEY_SIZE_TABLE + key_type, 0x0c);
    e.mem.set_u32(KEY_LOAD_TABLE + 4 * key_type, LOAD_KEYS);
    e.mem.set_u32(KEY_AFTER_TABLE + 4 * key_type, AFTER_LOAD);
    e.register(LOAD_KEYS, |_, _| ret(0x6000));
    e.register(AFTER_LOAD, |_, _| Ret::default());

    // The interpolator the keys go into: none when the allocation fails (its collapse then runs
    // through the null vtable at 0, which the setup maps to the same stand-in).
    e.map(0, 0x1000);
    e.mem.set_u32(0, 0);
    e.mem.set_u32(0xbc, COLLAPSE);
    let block = interpolator(e, 0);
    e.register_double(NI_ALLOCATE, move |_, _| {
        ret(if interp_fails != 0 { 0 } else { block })
    });
    e.register_double(FLOAT_INTERP_CONSTRUCT, |_, a| ret(a[0]));
    e.register(REPLACE_KEYS, |_, _| Ret::default());

    // The names: the empty one or a counted one (the first target already has it).
    let name = if name_kind != 0 {
        counted_name(e, 1)
    } else {
        empty
    };
    e.register_double(SPRINTF, |e, a| {
        let text = format!("MT {}", a[3]);
        e.mem.write(a[0], text.as_bytes());
        e.mem.set_u8(a[0] + text.len() as u32, 0);
        ret(0)
    });
    e.register_double(GET_FIXED_STRING, move |_, _| ret(name));
    // A vertex colour reads its 12 bytes through the same stream read function, as
    // `NiColor::LoadBinary` does.
    let color_buffer = e.mem.alloc(12);
    let color_slot = e.mem.alloc(4);
    e.mem.set_u32(color_slot, 4);
    e.register_double(COLOR_LOAD, move |e, a| {
        let input = e.mem.u32(a[1] + 0x24c);
        let read = e.mem.u32(input + 8);
        e.call(read, &args![input, color_buffer, 12u32, color_slot, 1u32]);
        e.mem.set_u32(a[0], 0x3f80_0000);
        Ret::default()
    });

    let this = e.mem.alloc(0x18);
    e.mem.write(this, &[0xaa; 0x18]);
    vec![this, stream]
}

#[test]
fn load_binary_loads_targets_from_new_and_old_files() {
    // The file version; the target count; theirs of vertices; the relative byte; a key count and
    // type; the name kind; whether the interpolator's allocation fails.
    Diff::new(entry!(0x00a4_1a40, morph_data::load_binary(Ptr<_>, Ptr<_>)))
        .family(&ANIMATION)
        .translation_calls_plainly(&[0x00a4_1940])
        .inputs(&[
            Input::Of(&[0x0a01_0067, 0x0a01_0068, 0x1402_0007]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 2]),
            Input::Flag,
            Input::Flag,
        ])
        .max_cases(1024)
        .setup(load_binary_setup)
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_counts_flag_names_and_vertices() {
    // The target count; theirs of vertices; the relative byte.
    Diff::new(entry!(0x00a4_1d90, morph_data::save_binary(Ptr<_>, Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, case| {
            let sink = e.mem.alloc(0x100);
            let stream = output_stream(e, sink);
            e.register(OBJECT_SAVE, |_, _| Ret::default());
            e.register(SAVE_FIXED_STRING, |_, _| Ret::default());
            let this = morph_data(e, case.word(0), case.word(1), 0x100, 0);
            e.mem.set_u8(this + 0x14, case.word(2) as u8);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_lists_counts_and_names() {
    // The target count; theirs of vertices; the strings' capacity and size; the name answer;
    // an existing slot's word; the size the grow leaves.
    Diff::new(entry!(
        0x00a4_1ea0,
        morph_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x1234]),
        Input::Of(&[0, 0x77]),
        Input::Of(&[0, 8]),
    ])
    .setup(|e, case| {
        let (count, verts) = (case.word(0), case.word(1));
        let (capacity, size) = (case.word(2), case.word(3));
        let (name, slot_word, grown) = (case.word(4), case.word(5), case.word(6));
        e.map(RTTI, 4);
        e.mem.set_u32(RTTI, 0x0155_0000);
        e.register(OBJECT_VIEWER, |_, _| Ret::default());
        e.register(VIEWER_STRING, |_, a| ret(a[0]));
        e.register(VIEWER_STRING_UNSIGNED, |_, a| ret(a[0].wrapping_add(a[1])));
        e.register_double(VIEWER_STRING_FIXED, move |_, _| ret(name));
        e.register_double(VIEWER_GROW, move |e, a| {
            e.mem.set_u16(a[0] + 8, 16);
            e.mem.set_u16(a[0] + 0xa, grown as u16);
            Ret::default()
        });
        e.register(VIEWER_SET_AT, |_, _| Ret::default());
        let this = morph_data(e, count, verts, 0x100, 0);
        let strings = e.mem.alloc(0x10);
        let slots = e.mem.alloc(0x40);
        for i in 0..0x10u32 {
            e.mem.set_u32(slots + 4 * i, slot_word);
        }
        e.mem.set_u32(strings + 4, slots);
        e.mem.set_u16(strings + 8, capacity as u16);
        e.mem.set_u16(strings + 0xa, size as u16);
        e.mem.set_u16(strings + 0xe, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn morph_target_register_streamables_registers_the_name() {
    // The stream slot's answer.
    Diff::new(entry!(
        0x00a5_7850,
        morph_data::morph_target_register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(REGISTER_FIXED, move |_, _| ret(answer));
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + SLOT_REGISTER_FIXED, REGISTER_FIXED);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, vtable);
        let this = e.mem.alloc(0x10);
        vec![this, stream]
    })
    .run()
    .assert_same();
}
