//! Differential tests for SpeedTree's checked iterators, vectors, wind routines and length errors.
//!
//! `CWindEngine` cases compare both x87 thread control words, including inputs whose rounding
//! differs between 24-bit and 53-bit precision.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_typed::speedtree::{
    self, basic_vectors, frond_vectors, leaf_reduction, parts_layout,
    run_00b0eca0::{self, CheckedIterator, StlVector},
    run_00b32410::{self, WindEngine, WindInfo},
    vector_storage,
};
use engine_typed::{crt, forms};

/// The lock-free family's helpers this file's typed code reaches with `typed_call!`; their own
/// differential tests are in `typed_lockfree.rs`.
const LOCKFREE_HELPERS: &[u32] = &[
    0x0044_ccd0,
    0x0044_cd00,
    0x0044_d580,
    0x0044_d600,
    0x0044_d670,
    0x0044_e010,
    0x0044_e360,
];

const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const STRING_FROM_C_STRING: u32 = 0x0044_a4c0;
const LOGIC_ERROR_CONSTRUCT: u32 = 0x0044_a310;
const CHAR_VECTOR_TOO_LONG: u32 = 0x0065_f640;
const CHAR_ALLOCATE: u32 = 0x0065_fa30;
const ALLOCATE_PROXY: u32 = 0x0044_d670;
const ADVANCE_WORD_ITERATOR_INSERT: u32 = 0x00ac_1000;
const WORD_INSERT_N_ONE: u32 = 0x00ab_c320;

const DEFAULT_WIND_STRENGTH: u32 = 0x0101_622c;
const VECTOR_TOO_LONG_TEXT: u32 = 0x0101_73c4;
const LEAF_FREQUENCY_SCALE: u32 = 0x010a_5784;
const LEAF_THROW_SCALE: u32 = 0x010a_5788;
const WIND_TIME: u32 = 0x011f_8d80;

const STRUCT_SIZE: u32 = 0x1c;
const VECTOR_SIZE: u32 = 0x18;
/// Forms natives called through `typed_call!` from `00b0fb80`; left by address in tests that
/// enable only the `speedtree` family.
const FORMS_BY_ADDRESS: &[u32] = &[STRING_FROM_C_STRING, LOGIC_ERROR_CONSTRUCT];

const ROUNDING_BY_THREAD: [fn(Diff) -> Diff; 2] = [other_threads_exact, main_thread_exact];

fn other_threads_exact(d: Diff) -> Diff {
    d.control_words(&[OTHER_THREADS]).float_sweep(0)
}

fn main_thread_exact(d: Diff) -> Diff {
    d.control_words(&[MAIN_THREAD]).float_sweep(0)
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

trait DiffExt {
    fn speedtree(self) -> Diff;
    fn by(self, f: fn(Diff) -> Diff) -> Diff;
}

impl DiffExt for Diff {
    fn speedtree(self) -> Diff {
        self.family(&speedtree::SPEEDTREE)
            .goes_by_address(&[0x0040_1000])
    }

    fn by(self, f: fn(Diff) -> Diff) -> Diff {
        f(self)
    }
}

/// Maps the game's static/constant range, writes the wind constants and `"vector<T> too long"`,
/// and installs deterministic doubles for low-level CRT, allocator and out-of-batch vector
/// helpers so every test exercises our 83 functions cleanly.
fn init_world(e: &mut Engine) {
    e.map(0x0100_0000, 0x0020_0000);
    e.mem.set_u32(DEFAULT_WIND_STRENGTH, 0.25f32.to_bits());
    e.mem.set_u32(LEAF_FREQUENCY_SCALE, 8.0f32.to_bits());
    e.mem.set_u32(LEAF_THROW_SCALE, 180.0f32.to_bits());
    e.mem.set_u32(WIND_TIME, 1.5f32.to_bits());
    e.mem.write(VECTOR_TOO_LONG_TEXT, b"vector<T> too long\0");

    e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1].clamp(1, 0x2000))));
    e.register(DEALLOCATE, |e, a| {
        if a[1] != 0 {
            e.mem.free(a[1]);
        }
        Ret::default()
    });
    e.register(OPERATOR_DELETE, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    e.register(MEMMOVE_S, |e, a| {
        let data = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &data);
        Ret::default()
    });
    e.register(INVALID_PARAMETER, |_, _| Ret::default());
    e.register(CXX_THROW_EXCEPTION, |_, _| panic!("cxx throw"));
    e.register(EXCEPTION_FROM_MESSAGE, |e, a| {
        e.mem.set_u32(a[0], 0xdead_0001);
        e.mem.set_u32(a[0] + 4, e.mem.u32(a[1]));
        ret(a[0])
    });
    e.register(STRING_FROM_C_STRING, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(LOGIC_ERROR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xdead_0002);
        e.mem.set_u32(a[0] + 0x0c, e.mem.u32(a[1]));
        ret(a[0])
    });
    e.register(CHAR_VECTOR_TOO_LONG, |_, _| Ret::default());
    e.register(CHAR_ALLOCATE, |e, a| {
        ret(e.mem.alloc(a[0].clamp(1, 0x2000)))
    });
    e.register(ALLOCATE_PROXY, |e, a| {
        ret(e.mem.alloc(4 * a[0].clamp(1, 0x100)))
    });
    e.register(ADVANCE_WORD_ITERATOR_INSERT, |e, a| {
        let pos = e.mem.u32(a[0] + 4).wrapping_add(a[1].wrapping_mul(4));
        e.mem.set_u32(a[0] + 4, pos);
        ret(a[0])
    });
    e.register(WORD_INSERT_N_ONE, |e, a| {
        word_insert_stub(e, a[0], a[2], a[3], a[4]);
        Ret::default()
    });
}

fn word_insert_stub(e: &mut Engine, vec_addr: u32, pos: u32, count: u32, value_ptr: u32) {
    if count == 0 {
        return;
    }
    let val = e.mem.u32(value_ptr);
    let first = e.mem.u32(vec_addr + 0x0c);
    let last = e.mem.u32(vec_addr + 0x10);
    let len = last.wrapping_sub(first) / 4;
    let idx = if first == 0 {
        0
    } else {
        pos.wrapping_sub(first) / 4
    };
    let mut items = Vec::with_capacity((len + count) as usize);
    for i in 0..len {
        items.push(e.mem.u32(first + 4 * i));
    }
    for _ in 0..count {
        items.insert(idx as usize, val);
    }
    let new_cap = (items.len() as u32).max(1);
    let storage = e.mem.alloc(new_cap * 4);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(storage + 4 * i as u32, *item);
    }
    if first != 0 {
        e.mem.free(first);
    }
    e.mem.set_u32(vec_addr + 0x0c, storage);
    e.mem
        .set_u32(vec_addr + 0x10, storage + 4 * items.len() as u32);
    e.mem.set_u32(vec_addr + 0x14, storage + 4 * new_cap);
}

/// Allocates a vector header + proxy + backing storage of `capacity` elements of `elem_size` bytes
/// with `len` initialised slots. Returns `(vec_addr, data_addr, proxy_addr)`.
fn make_vector(e: &mut Engine, elem_size: u32, len: u32, capacity: u32) -> (u32, u32, u32) {
    let vec_addr = e.mem.alloc(VECTOR_SIZE);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, vec_addr);
    e.mem.set_u32(vec_addr, proxy);
    if capacity == 0 {
        e.mem.set_u32(vec_addr + 0x0c, 0);
        e.mem.set_u32(vec_addr + 0x10, 0);
        e.mem.set_u32(vec_addr + 0x14, 0);
        return (vec_addr, 0, proxy);
    }
    let data = e.mem.alloc(capacity * elem_size);
    e.mem.set_u32(vec_addr + 0x0c, data);
    e.mem.set_u32(vec_addr + 0x10, data + len * elem_size);
    e.mem.set_u32(vec_addr + 0x14, data + capacity * elem_size);
    (vec_addr, data, proxy)
}

fn make_short_vector(e: &mut Engine, values: &[u16], capacity: u32) -> (u32, u32, u32) {
    let (v, data, proxy) = make_vector(e, 2, values.len() as u32, capacity);
    for (i, &val) in values.iter().enumerate() {
        e.mem.set_u16(data + 2 * i as u32, val);
    }
    (v, data, proxy)
}

fn make_word_vector(e: &mut Engine, values: &[u32], capacity: u32) -> (u32, u32, u32) {
    let (v, data, proxy) = make_vector(e, 4, values.len() as u32, capacity);
    for (i, &val) in values.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, val);
    }
    (v, data, proxy)
}

fn init_short_vector_at(e: &mut Engine, at: u32, values: &[u16], capacity: u32) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    if capacity == 0 {
        e.mem.set_u32(at + 0x0c, 0);
        e.mem.set_u32(at + 0x10, 0);
        e.mem.set_u32(at + 0x14, 0);
        return;
    }
    let data = e.mem.alloc(capacity * 2);
    for (i, &val) in values.iter().enumerate() {
        e.mem.set_u16(data + 2 * i as u32, val);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + 2 * values.len() as u32);
    e.mem.set_u32(at + 0x14, data + 2 * capacity);
}

fn init_word_vector_at(e: &mut Engine, at: u32, values: &[u32], capacity: u32) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    if capacity == 0 {
        e.mem.set_u32(at + 0x0c, 0);
        e.mem.set_u32(at + 0x10, 0);
        e.mem.set_u32(at + 0x14, 0);
        return;
    }
    let data = e.mem.alloc(capacity * 4);
    for (i, &val) in values.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, val);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + 4 * values.len() as u32);
    e.mem.set_u32(at + 0x14, data + 4 * capacity);
}

fn write_struct_at(e: &mut Engine, at: u32, tag: u32) {
    for w in 0..7u32 {
        e.mem
            .set_u32(at + 4 * w, tag.wrapping_mul(16).wrapping_add(w));
    }
}

fn read_vector_words(e: &Engine, at: u32) -> [u32; 6] {
    [
        e.mem.u32(at),
        e.mem.u32(at + 4),
        e.mem.u32(at + 8),
        e.mem.u32(at + 0x0c),
        e.mem.u32(at + 0x10),
        e.mem.u32(at + 0x14),
    ]
}

// ============================================================================
// run_00b0eca0 (24 functions)
// ============================================================================

#[test]
fn checked_iterator_eq_matches() {
    Diff::new(entry!(
        0x00b0_eca0,
        run_00b0eca0::checked_iterator_eq(Ptr<CheckedIterator>, Ptr<CheckedIterator>) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let a = e.mem.alloc(8);
        let b = e.mem.alloc(8);
        match case.word(0) {
            0 => {
                e.mem.set_u32(a, 0x1000);
                e.mem.set_u32(a + 4, 0x2000);
                e.mem.set_u32(b, 0x1000);
                e.mem.set_u32(b + 4, 0x2000);
            }
            1 => {
                e.mem.set_u32(a, 0x1000);
                e.mem.set_u32(a + 4, 0x2000);
                e.mem.set_u32(b, 0x1000);
                e.mem.set_u32(b + 4, 0x2004);
            }
            2 => {
                e.mem.set_u32(a, 0);
                e.mem.set_u32(a + 4, 0x2000);
                e.mem.set_u32(b, 0);
                e.mem.set_u32(b + 4, 0x2000);
            }
            _ => {
                e.mem.set_u32(a, 0x1000);
                e.mem.set_u32(a + 4, 0x2000);
                e.mem.set_u32(b, 0x1004);
                e.mem.set_u32(b + 4, 0x2000);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn byte_vector_insert_n_matches() {
    Diff::new(entry!(
        0x00b0_ecf0,
        run_00b0eca0::byte_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .expect_stops(|case| case.word(0) == 8)
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(4);
        e.mem.set_u8(val, 0xaa);
        match case.word(0) {
            // count == 0
            0 => {
                let (v, data, p) = make_vector(e, 1, 2, 4);
                vec![v, p, data + 1, 0, val]
            }
            // length overflow -> CHAR_VECTOR_TOO_LONG
            1 => {
                let (v, data, p) = make_vector(e, 1, 4, 4);
                vec![v, p, data, 0xffff_fffe, val]
            }
            // growth from empty
            2 => {
                let (v, _, p) = make_vector(e, 1, 0, 0);
                vec![v, p, 0, 3, val]
            }
            // growth: 1.5x capacity (6) > needed (5)
            3 => {
                let (v, data, p) = make_vector(e, 1, 4, 4);
                e.mem.write(data, b"ABCD");
                vec![v, p, data + 2, 1, val]
            }
            // growth: needed (9) > 1.5x capacity (3)
            4 => {
                let (v, data, p) = make_vector(e, 1, 2, 2);
                e.mem.write(data, b"XY");
                vec![v, p, data + 1, 7, val]
            }
            // in-place shorter tail (tail=1 < count=3), aliasing value inside vector
            5 => {
                let (v, data, p) = make_vector(e, 1, 3, 8);
                e.mem.write(data, b"PQR");
                vec![v, p, data + 2, 3, data + 1]
            }
            // in-place longer tail (tail=3 >= count=2)
            6 => {
                let (v, data, p) = make_vector(e, 1, 4, 8);
                e.mem.write(data, b"WXYZ");
                vec![v, p, data + 1, 2, val]
            }
            // in-place tail as long as the count (tail=2 == count=2)
            7 => {
                let (v, data, p) = make_vector(e, 1, 4, 8);
                e.mem.write(data, b"WXYZ");
                vec![v, p, data + 2, 2, val]
            }
            // capacity-growth overflow arm at 00b0ee06: size=1, cap=0xb000_0000, count=0xb000_0000
            // overflows 1.5x to 0, then clamps to needed=0xb000_0001 and stops at CHAR_ALLOCATE.
            _ => {
                let (v, data, p) = make_vector(e, 1, 1, 4);
                e.mem.set_u32(v + 0x14, data.wrapping_add(0xb000_0000));
                e.register(CHAR_ALLOCATE, |_, _| panic!("stop at char allocate"));
                vec![v, p, data, 0xb000_0000, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn byte_uninit_fill_n_matches() {
    Diff::new(entry!(
        0x00b0_f3c0,
        run_00b0eca0::byte_uninit_fill_n(Ptr, u32, u32, Ptr) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(16);
        let val = e.mem.alloc(4);
        e.mem.set_u8(val, 0x5c);
        vec![0, dst, case.word(0), val]
    })
    .run()
    .assert_same();
}

/// A synthetic full vector whose byte span is negative when read as a signed distance.
/// The unsigned count reaches the growth overflow arm. The real allocator throws before
/// touching the synthetic range, and the trace compares the count it receives.
fn vector_insert_capacity_overflow(entry: (u32, AbiFn), element_size: u32) {
    const BYTE_SPAN: i32 = -0x5400_0000;
    Diff::new(entry)
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 1)
        .setup(move |e, c| {
            init_world(e);
            let (vector, first, proxy) = make_vector(e, element_size, 1, 1);
            let end = first.wrapping_add_signed(BYTE_SPAN);
            e.mem.set_u32(vector + 0x10, end);
            e.mem.set_u32(vector + 0x14, end);
            e.register(CXX_THROW_EXCEPTION, |_, a| {
                assert_eq!(a[1], 0x0114_0ef8);
                panic!("oversized vector allocation");
            });
            vec![vector, proxy, first, c.word(0), first]
        })
        .run()
        .assert_same();
}

#[test]
fn int_vector_insert_n_matches() {
    Diff::new(entry!(
        0x00b0_f410,
        run_00b0eca0::int_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0x1122_3344);
        match case.word(0) {
            0 => {
                let (v, data, p) = make_word_vector(e, &[1, 2], 4);
                vec![v, p, data + 4, 0, val]
            }
            // length overflow -> 00b0fb80 throw
            1 => {
                let (v, data, p) = make_word_vector(e, &[1, 2], 4);
                vec![v, p, data, 0x3fff_fffe, val]
            }
            // growth from empty
            2 => {
                let (v, _, p) = make_word_vector(e, &[], 0);
                vec![v, p, 0, 3, val]
            }
            // growth 1.5x > needed
            3 => {
                let (v, data, p) = make_word_vector(e, &[10, 20, 30, 40], 4);
                vec![v, p, data + 8, 1, val]
            }
            // growth needed > 1.5x
            4 => {
                let (v, data, p) = make_word_vector(e, &[10, 20], 2);
                vec![v, p, data + 4, 5, val]
            }
            // in-place shorter tail, aliasing value inside vector
            5 => {
                let (v, data, p) = make_word_vector(e, &[10, 20, 30], 8);
                vec![v, p, data + 8, 3, data + 4]
            }
            // in-place tail as long as the count
            6 => {
                let (v, data, p) = make_word_vector(e, &[10, 20, 30, 40], 8);
                vec![v, p, data + 8, 2, val]
            }
            // in-place longer tail
            _ => {
                let (v, data, p) = make_word_vector(e, &[10, 20, 30, 40], 8);
                vec![v, p, data + 4, 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn int_vector_insert_n_capacity_overflow_matches() {
    vector_insert_capacity_overflow(
        entry!(
            0x00b0_f410,
            run_00b0eca0::int_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)
        ),
        4,
    );
}

#[test]
fn append_byte_keeps_spare_bytes_and_grows_a_full_vector() {
    Diff::new(entry!(
        0x00b0_dae0,
        basic_vectors::append_byte(Ptr<parts_layout::StlVector>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        init_world(e);
        let mode = case.word(0);
        e.register(CHAR_ALLOCATE, |e, a| {
            let storage = e.mem.alloc(a[0]);
            e.mem.write(storage, &vec![0xa5; a[0] as usize]);
            ret(storage)
        });
        if mode == 6 {
            e.map(0, 0x1000);
            e.register(INVALID_PARAMETER, |_, _| {
                panic!("byte append has no vector")
            });
            return vec![0, 0];
        }
        let (len, cap) = [(0, 0), (0, 3), (2, 3), (3, 3), (3, 3), (0, 1)][mode as usize];
        let (vector, data, _) = make_vector(e, 1, len, cap);
        if mode == 0 {
            e.map(0, 0x1000);
            e.mem.set_u8(0, 0x6b);
            e.mem.set_u32(vector + 0x14, 0x6b6b_6b6b);
        }
        if cap != 0 {
            e.mem.write(data, &[0x35, 0x69, 0xa5][..cap as usize]);
        }
        let value = if mode == 4 {
            data + 1
        } else {
            let value = e.mem.alloc(4);
            e.mem.set_u32(value, 0x7f21_53d9);
            value
        };
        if mode == 5 {
            e.mem.set_u32(vector + 0x10, data - 1);
            e.register(INVALID_PARAMETER, |_, _| {
                panic!("byte append has a reversed range")
            });
        }
        vec![vector, value]
    })
    .expect_stops(|case| case.word(0) >= 5)
    .run()
    .assert_same();
}

#[test]
fn clear_cvec_vector_checks_end_then_erases_the_whole_range() {
    Diff::new(entry!(0x00b1_e750, frond_vectors::clear_cvec_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            init_world(e);
            let mode = case.word(0);
            if mode == 5 {
                e.map(0, 0x1000);
                e.register(INVALID_PARAMETER, |_, _| panic!("CVec clear has no vector"));
                return vec![0];
            }
            let (len, cap) = [(0, 0), (0, 2), (1, 3), (3, 3), (0, 1)][mode as usize];
            let (vector, data, _) = make_vector(e, 0x18, len, cap);
            if cap != 0 {
                for word in 0..6 * cap {
                    e.mem.set_u32(data + 4 * word, 0xa53d_0017 + word);
                }
            }
            if mode == 4 {
                e.mem.set_u32(vector + 0x10, data - 0x18);
                e.register(INVALID_PARAMETER, |_, _| {
                    panic!("CVec clear has a reversed range")
                });
            }
            vec![vector]
        })
        .expect_stops(|case| case.word(0) >= 4)
        .run()
        .assert_same();
}

#[test]
fn tidy_frond_vertices_releases_storage_but_keeps_the_proxy() {
    Diff::new(entry!(
        0x00b1_e970,
        vector_storage::tidy_frond_vertices(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let mode = case.word(0);
        let (len, cap) = [(0, 0), (0, 2), (1, 2), (3, 4)][mode as usize];
        let (vector, data, _) = make_vector(e, 0x38, len, cap);
        if cap != 0 {
            e.mem.write(data, &vec![0xa5; (0x38 * cap) as usize]);
        } else {
            e.mem.set_u32(vector + 0x10, 0x39a3_7411);
            e.mem.set_u32(vector + 0x14, 0x2b09_3480);
        }
        vec![vector]
    })
    .run()
    .assert_same();
}

// Forms implements these string helpers in place.
const LENGTH_ERROR_IN_PLACE: &[u32] = &[
    0x0068_15c0,
    0x0044_a7b0,
    0x0044_a7d0,
    0x0082_5c00,
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0065_f7f0,
];

fn length_error_callees(e: &mut Engine) {
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.register(0x0065_f7a0, |e, a| ret(e.mem.alloc(a[1])));
    e.register(0x0044_ccd0, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(0x00ec_78e0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
}

#[test]
fn bit_vector_too_long_throws_the_length_error_payload() {
    let reached = std::rc::Rc::new(std::cell::Cell::new(0));
    let observed = reached.clone();
    let report = Diff::new(entry!(
        0x00b4_29d0,
        leaf_reduction::throw_bit_vector_too_long(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .ignore_calls(LENGTH_ERROR_IN_PLACE)
    .expect_stops(|_| true)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        e.map(0x0101_7000, 0x1000);
        e.map(0x010a_5000, 0x1000);
        e.mem.write(0x010a_5950, b"vector<bool> too long\0");
        length_error_callees(e);
        let observed = observed.clone();
        e.register_double(CXX_THROW_EXCEPTION, move |e, a| {
            assert_eq!(a[1], 0x0114_0cb0);
            assert_eq!(e.mem.u32(a[0]), 0x0101_73dc);
            let message = e.mem.u32(a[0] + 0x10);
            assert_eq!(e.mem.cstr(message), b"vector<bool> too long");
            observed.set(observed.get() + 1);
            panic!("vector<bool> length_error");
        });
        let this = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0x24)
        };
        vec![this]
    })
    .run();
    report.assert_same();
    assert_eq!(
        reached.get(),
        2 * report.runs + report.direct_runs - report.direct_skipped
    );
}

#[test]
fn throw_vector_too_long_matches() {
    Diff::new(entry!(0x00b0_fb80, run_00b0eca0::throw_vector_too_long()))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .ignore_calls(LENGTH_ERROR_IN_PLACE)
        .expect_stops(|_| true)
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            e.mem.write(VECTOR_TOO_LONG_TEXT, b"vector<T> too long\0");
            length_error_callees(e);
            e.register(CXX_THROW_EXCEPTION, |_, _| panic!("cxx throw"));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn struct_vector_insert_n_matches() {
    Diff::new(entry!(
        0x00b0_fc00,
        run_00b0eca0::struct_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(STRUCT_SIZE);
        write_struct_at(e, val, 99);
        match case.word(0) {
            0 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 2, 4);
                write_struct_at(e, data, 1);
                write_struct_at(e, data + STRUCT_SIZE, 2);
                vec![v, p, data + STRUCT_SIZE, 0, val]
            }
            // length overflow -> 00b0fb80 throw
            1 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 2, 4);
                vec![v, p, data, 0x0924_9248, val]
            }
            // growth from empty
            2 => {
                let (v, _, p) = make_vector(e, STRUCT_SIZE, 0, 0);
                vec![v, p, 0, 2, val]
            }
            // growth 1.5x > needed
            3 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 4, 4);
                for i in 0..4u32 {
                    write_struct_at(e, data + i * STRUCT_SIZE, i + 1);
                }
                vec![v, p, data + 2 * STRUCT_SIZE, 1, val]
            }
            // growth needed > 1.5x
            4 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 2, 2);
                for i in 0..2u32 {
                    write_struct_at(e, data + i * STRUCT_SIZE, i + 1);
                }
                vec![v, p, data + STRUCT_SIZE, 4, val]
            }
            // in-place shorter tail, aliasing value inside vector
            5 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 3, 8);
                for i in 0..3u32 {
                    write_struct_at(e, data + i * STRUCT_SIZE, i + 10);
                }
                vec![v, p, data + 2 * STRUCT_SIZE, 3, data + STRUCT_SIZE]
            }
            // in-place tail as long as the count
            6 => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 4, 8);
                for i in 0..4u32 {
                    write_struct_at(e, data + i * STRUCT_SIZE, i + 30);
                }
                vec![v, p, data + 2 * STRUCT_SIZE, 2, val]
            }
            // in-place longer tail
            _ => {
                let (v, data, p) = make_vector(e, STRUCT_SIZE, 4, 8);
                for i in 0..4u32 {
                    write_struct_at(e, data + i * STRUCT_SIZE, i + 20);
                }
                vec![v, p, data + STRUCT_SIZE, 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn struct_vector_insert_n_capacity_overflow_matches() {
    vector_insert_capacity_overflow(
        entry!(
            0x00b0_fc00,
            run_00b0eca0::struct_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)
        ),
        STRUCT_SIZE,
    );
}

#[test]
fn checked_iterator_construct_matches() {
    Diff::new(entry!(
        0x00b1_0430,
        run_00b0eca0::checked_iterator_construct(
            Ptr<CheckedIterator>,
            u32,
            Ptr<StlVector>,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_world(e);
        let it = e.mem.alloc(8);
        e.mem.set_u32(it, 0xdead_beef);
        let (v, data, _) = make_word_vector(e, &[1, 2, 3], 4);
        match case.word(0) {
            0 => vec![it, data, v],
            1 => vec![it, data + 8, v],
            2 => vec![it, data + 12, v],
            3 => vec![it, data - 4, v],
            4 => vec![it, data + 16, v],
            // null vector -> invalid-parameter path at 00b1045c
            _ => {
                e.map(0x0000_0000, 0x1000);
                vec![it, 0, 0]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterator_ne_matches() {
    Diff::new(entry!(
        0x00b1_0490,
        run_00b0eca0::checked_iterator_ne(Ptr<CheckedIterator>, Ptr<CheckedIterator>) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let a = e.mem.alloc(8);
        let b = e.mem.alloc(8);
        let (pa, xa, pb, xb) = match case.word(0) {
            0 => (0x1000, 0x2000, 0x1000, 0x2000),
            1 => (0x1000, 0x2000, 0x1000, 0x2008),
            2 => (0, 0x2000, 0, 0x2000),
            _ => (0x1000, 0x2000, 0x1004, 0x2008),
        };
        e.mem.set_u32(a, pa);
        e.mem.set_u32(a + 4, xa);
        e.mem.set_u32(b, pb);
        e.mem.set_u32(b + 4, xb);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterator_advance_struct_matches() {
    Diff::new(entry!(
        0x00b1_04f0,
        run_00b0eca0::checked_iterator_advance_struct(
            Ptr<CheckedIterator>,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_world(e);
        let (v, data, p) = make_vector(e, STRUCT_SIZE, 3, 4);
        let it = e.mem.alloc(8);
        e.mem.set_u32(it, p);
        e.mem.set_u32(it + 4, data + STRUCT_SIZE);
        let step = match case.word(0) {
            0 => 0,
            1 => 2,
            2 => u32::MAX, // -1
            3 => 3,        // past end
            4 => (-2i32) as u32,
            _ => {
                // null proxy (still point owner at a mapped zero page to match exe)
                let _ = v;
                e.mem.set_u32(it, 0);
                e.map(0x0000_0000, 0x1000);
                0
            }
        };
        vec![it, step]
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterator_advance_int_matches() {
    Diff::new(entry!(
        0x00b1_05b0,
        run_00b0eca0::checked_iterator_advance_int(
            Ptr<CheckedIterator>,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        init_world(e);
        let (_, data, p) = make_word_vector(e, &[1, 2, 3, 4], 4);
        let it = e.mem.alloc(8);
        e.mem.set_u32(it, p);
        e.mem.set_u32(it + 4, data + 4);
        let step = match case.word(0) {
            0 => 0,
            1 => 2,
            2 => u32::MAX,
            3 => 5,
            _ => (-3i32) as u32,
        };
        vec![it, step]
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterator_advance_byte_matches() {
    Diff::new(entry!(
        0x00b1_0670,
        run_00b0eca0::checked_iterator_advance_byte(
            Ptr<CheckedIterator>,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        init_world(e);
        let (_, data, p) = make_vector(e, 1, 5, 8);
        let it = e.mem.alloc(8);
        e.mem.set_u32(it, p);
        e.mem.set_u32(it + 4, data + 2);
        let step = match case.word(0) {
            0 => 0,
            1 => 3,
            2 => (-2i32) as u32,
            3 => 6,
            _ => (-4i32) as u32,
        };
        vec![it, step]
    })
    .run()
    .assert_same();
}

#[test]
fn byte_copy_matches() {
    Diff::new(entry!(
        0x00b1_0730,
        run_00b0eca0::byte_copy(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(32);
        e.mem.write(buf, b"abcdefgh");
        match case.word(0) {
            0 => vec![buf, buf, buf + 16],
            1 => vec![buf, buf + 6, buf + 16],
            2 => vec![buf + 2, buf + 7, buf],
            // negative signed length -> skips memmove
            _ => vec![buf + 4, buf + 1, buf + 16],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn byte_copy_backward_matches() {
    Diff::new(entry!(
        0x00b1_07a0,
        run_00b0eca0::byte_copy_backward(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(32);
        e.mem.write(buf, b"12345678");
        match case.word(0) {
            0 => vec![buf, buf, buf + 16],
            1 => vec![buf, buf + 5, buf + 8],
            2 => vec![buf, buf + 4, buf + 20],
            _ => vec![buf + 5, buf + 2, buf + 16],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn int_allocate_matches() {
    Diff::new(entry!(
        0x00b1_0830,
        run_00b0eca0::int_allocate(u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 8, 0x4000_0000])])
    .expect_stops(|case| case.word(0) == 0x4000_0000)
    .setup(|e, case| {
        init_world(e);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn struct_copy_backward_forwarder_matches() {
    Diff::new(entry!(
        0x00b1_0890,
        run_00b0eca0::struct_copy_backward_forwarder(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(STRUCT_SIZE * 5);
        for i in 0..4u32 {
            write_struct_at(e, buf + i * STRUCT_SIZE, i + 1);
        }
        let n = case.word(0);
        vec![buf, buf + n * STRUCT_SIZE, buf + (n + 1) * STRUCT_SIZE]
    })
    .run()
    .assert_same();
}

#[test]
fn struct_allocate_matches() {
    Diff::new(entry!(
        0x00b1_08e0,
        run_00b0eca0::struct_allocate(u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 5, 0x0924_924a])])
    .expect_stops(|case| case.word(0) == 0x0924_924a)
    .setup(|e, case| {
        init_world(e);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn struct_uninit_copy_forwarder_matches() {
    Diff::new(entry!(
        0x00b1_0940,
        run_00b0eca0::struct_uninit_copy_forwarder(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(STRUCT_SIZE * 3);
        let dst = e.mem.alloc(STRUCT_SIZE * 3);
        for i in 0..3u32 {
            write_struct_at(e, src + i * STRUCT_SIZE, i + 1);
        }
        match case.word(0) {
            0 => vec![src, src, dst, 0],
            1 => vec![src, src + STRUCT_SIZE, dst, 0],
            2 => vec![src, src + 3 * STRUCT_SIZE, dst, 0],
            _ => vec![src, src + STRUCT_SIZE, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn struct_uninit_fill_n_matches() {
    Diff::new(entry!(
        0x00b1_0990,
        run_00b0eca0::struct_uninit_fill_n(u32, u32, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(STRUCT_SIZE);
        write_struct_at(e, val, 42);
        let dst = e.mem.alloc(STRUCT_SIZE * 3);
        match case.word(0) {
            0 => vec![dst, 0, val, 0, 0, 0],
            1 => vec![dst, 3, val, 0, 0, 0],
            _ => vec![0, 1, val, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn byte_uninit_copy_alt_matches() {
    Diff::new(entry!(
        0x00b1_0a60,
        run_00b0eca0::byte_uninit_copy_alt(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 6])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(16);
        let dst = e.mem.alloc(16);
        e.mem.write(src, b"abcdef");
        vec![src, src + case.word(0), dst, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn struct_uninit_copy_tail_forwarder_matches() {
    Diff::new(entry!(
        0x00b1_0b00,
        run_00b0eca0::struct_uninit_copy_tail_forwarder(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(STRUCT_SIZE * 2);
        let dst = e.mem.alloc(STRUCT_SIZE * 2);
        write_struct_at(e, src, 7);
        write_struct_at(e, src + STRUCT_SIZE, 8);
        match case.word(0) {
            0 => vec![src, src, dst, 0],
            1 => vec![src, src + 2 * STRUCT_SIZE, dst, 0],
            _ => vec![src, src + STRUCT_SIZE, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn struct_copy_backward_matches() {
    Diff::new(entry!(
        0x00b1_0b80,
        run_00b0eca0::struct_copy_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(STRUCT_SIZE * 5);
        for i in 0..4u32 {
            write_struct_at(e, buf + i * STRUCT_SIZE, i + 10);
        }
        let n = case.word(0);
        vec![
            buf,
            buf + n * STRUCT_SIZE,
            buf + (n + 1) * STRUCT_SIZE,
            0,
            0,
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn struct_uninit_copy_matches() {
    Diff::new(entry!(
        0x00b1_0c20,
        run_00b0eca0::struct_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(STRUCT_SIZE * 3);
        let dst = e.mem.alloc(STRUCT_SIZE * 3);
        for i in 0..3u32 {
            write_struct_at(e, src + i * STRUCT_SIZE, i + 5);
        }
        match case.word(0) {
            0 => vec![src, src, dst, 0, 0, 0],
            1 => vec![src, src + 3 * STRUCT_SIZE, dst, 0, 0, 0],
            _ => vec![src, src + STRUCT_SIZE, 0, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn byte_fill_n_matches() {
    Diff::new(entry!(
        0x00b1_0cf0,
        run_00b0eca0::byte_fill_n(u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(16);
        let val = e.mem.alloc(4);
        e.mem.set_u8(val, 0xab);
        vec![dst, case.word(0), val]
    })
    .run()
    .assert_same();
}

#[test]
fn byte_uninit_copy_matches() {
    Diff::new(entry!(
        0x00b1_0d60,
        run_00b0eca0::byte_uninit_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 7])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(16);
        let dst = e.mem.alloc(16);
        e.mem.write(src, b"1234567");
        vec![src, src + case.word(0), dst, 0]
    })
    .run()
    .assert_same();
}

// ============================================================================
// run_00b32410 (59 functions)
// ============================================================================

#[test]
fn short_vector_push_back_matches() {
    Diff::new(entry!(
        0x00b3_2410,
        run_00b32410::short_vector_push_back(Ptr<StlVector>, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, 0x1234);
        let (v, _, _) = match case.word(0) {
            0 => make_short_vector(e, &[1, 2], 4), // spare capacity fast path
            1 => make_short_vector(e, &[1, 2], 2), // full capacity slow path
            _ => make_short_vector(e, &[], 0),     // empty slow path
        };
        vec![v, val]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_clear_matches() {
    Diff::new(entry!(
        0x00b3_2540,
        run_00b32410::short_vector_clear(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = if case.word(0) == 0 {
            make_short_vector(e, &[], 0)
        } else {
            make_short_vector(e, &[10, 20, 30], 4)
        };
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_construct_fill_matches() {
    Diff::new(entry!(
        0x00b3_2600,
        run_00b32410::word_vector_construct_fill(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_word_vector(e, &[], 0);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0xabcd_0123);
        vec![v, case.word(0), val]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_construct_proxy_matches() {
    Diff::new(entry!(
        0x00b3_26e0,
        run_00b32410::vector_construct_proxy(Ptr<StlVector>, u32) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        if case.word(0) == 1 {
            e.register(ALLOCATE_PROXY, |_, _| ret(0));
        }
        let v = e.mem.alloc(VECTOR_SIZE);
        vec![v, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_construct_fill_matches() {
    Diff::new(entry!(
        0x00b3_2780,
        run_00b32410::short_vectors_construct_fill(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_vector(e, VECTOR_SIZE, 0, 0);
        let (elem, _, _) = make_short_vector(e, &[7, 8], 2);
        vec![v, case.word(0), elem]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_resize_matches() {
    Diff::new(entry!(
        0x00b3_2880,
        run_00b32410::short_vectors_resize(Ptr<StlVector>, u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[1, 2, 4])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 4);
        init_short_vector_at(e, data, &[1, 2], 2);
        init_short_vector_at(e, data + VECTOR_SIZE, &[3, 4], 2);
        let (val, _, _) = make_short_vector(e, &[9], 1);
        let w = read_vector_words(e, val);
        vec![outer, case.word(0), w[0], w[1], w[2], w[3], w[4], w[5]]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_erase_matches() {
    Diff::new(entry!(
        0x00b3_2ad0,
        run_00b32410::short_vectors_erase(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, p) = make_vector(e, VECTOR_SIZE, 3, 4);
        for i in 0..3u32 {
            init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 1], 2);
        }
        let out = e.mem.alloc(8);
        let (first, last) = match case.word(0) {
            0 => (data + VECTOR_SIZE, data + VECTOR_SIZE),
            1 => (data + VECTOR_SIZE, data + 2 * VECTOR_SIZE),
            _ => (data, data + 3 * VECTOR_SIZE),
        };
        vec![outer, out, p, first, p, last]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_destroy_range_matches() {
    Diff::new(entry!(
        0x00b3_2bb0,
        run_00b32410::short_vectors_destroy_range(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 2);
        init_short_vector_at(e, data, &[1, 2], 2);
        init_short_vector_at(e, data + VECTOR_SIZE, &[3], 1);
        vec![outer, data, data + case.word(0) * VECTOR_SIZE]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_tidy_matches() {
    Diff::new(entry!(
        0x00b3_2c60,
        run_00b32410::short_vectors_tidy(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        if case.word(0) == 0 {
            let (outer, _, _) = make_vector(e, VECTOR_SIZE, 0, 0);
            vec![outer]
        } else {
            let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 2);
            init_short_vector_at(e, data, &[5], 1);
            init_short_vector_at(e, data + VECTOR_SIZE, &[6, 7], 2);
            vec![outer]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_construct_fill_matches() {
    Diff::new(entry!(
        0x00b3_2ce0,
        run_00b32410::word_vectors_construct_fill(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_vector(e, VECTOR_SIZE, 0, 0);
        let (elem, _, _) = make_word_vector(e, &[11, 22], 2);
        vec![v, case.word(0), elem]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_resize_matches() {
    Diff::new(entry!(
        0x00b3_2de0,
        run_00b32410::word_vectors_resize(Ptr<StlVector>, u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[1, 2, 4])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 4);
        init_word_vector_at(e, data, &[10, 20], 2);
        init_word_vector_at(e, data + VECTOR_SIZE, &[30], 2);
        let (val, _, _) = make_word_vector(e, &[99], 1);
        let w = read_vector_words(e, val);
        vec![outer, case.word(0), w[0], w[1], w[2], w[3], w[4], w[5]]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_erase_matches() {
    Diff::new(entry!(
        0x00b3_3030,
        run_00b32410::word_vectors_erase(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, p) = make_vector(e, VECTOR_SIZE, 3, 4);
        for i in 0..3u32 {
            init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 100], 2);
        }
        let out = e.mem.alloc(8);
        let (first, last) = match case.word(0) {
            0 => (data, data),
            1 => (data + VECTOR_SIZE, data + 2 * VECTOR_SIZE),
            _ => (data, data + 3 * VECTOR_SIZE),
        };
        vec![outer, out, p, first, p, last]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_destroy_range_matches() {
    Diff::new(entry!(
        0x00b3_3110,
        run_00b32410::word_vectors_destroy_range(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 2);
        init_word_vector_at(e, data, &[1], 1);
        init_word_vector_at(e, data + VECTOR_SIZE, &[2, 3], 2);
        vec![outer, data, data + case.word(0) * VECTOR_SIZE]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_tidy_matches() {
    Diff::new(entry!(
        0x00b3_31c0,
        run_00b32410::word_vectors_tidy(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        if case.word(0) == 0 {
            let (outer, _, _) = make_vector(e, VECTOR_SIZE, 0, 0);
            vec![outer]
        } else {
            let (outer, data, _) = make_vector(e, VECTOR_SIZE, 2, 2);
            init_word_vector_at(e, data, &[4], 1);
            init_word_vector_at(e, data + VECTOR_SIZE, &[5, 6], 2);
            vec![outer]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_insert_one_matches() {
    Diff::new(entry!(
        0x00b3_3240,
        run_00b32410::word_vector_insert_one(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let out = e.mem.alloc(8);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0x7777);
        match case.word(0) {
            0 => {
                let (v, _, p) = make_word_vector(e, &[], 0);
                vec![v, out, p, 0, val]
            }
            1 => {
                let (v, data, p) = make_word_vector(e, &[1, 2, 3], 4);
                vec![v, out, p, data + 4, val]
            }
            2 => {
                let (v, data, _) = make_word_vector(e, &[1, 2], 4);
                vec![v, out, 0, data + 4, val]
            }
            _ => {
                let (v, data, _) = make_word_vector(e, &[1, 2], 4);
                vec![v, out, 0xdead_beef, data + 4, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_destroy_matches() {
    Diff::new(entry!(
        0x00b3_3370,
        run_00b32410::word_vector_destroy(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = if case.word(0) == 0 {
            make_word_vector(e, &[], 0)
        } else {
            make_word_vector(e, &[1, 2, 3], 4)
        };
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_resize_matches() {
    Diff::new(entry!(
        0x00b3_33e0,
        run_00b32410::word_vector_resize(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[1, 3, 5])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_word_vector(e, &[10, 20, 30], 4);
        vec![v, case.word(0), 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_erase_matches() {
    Diff::new(entry!(
        0x00b3_35c0,
        run_00b32410::word_vector_erase(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (v, data, p) = make_word_vector(e, &[1, 2, 3, 4], 4);
        let out = e.mem.alloc(8);
        let (first, last) = match case.word(0) {
            0 => (data + 4, data + 4),
            1 => (data + 4, data + 12),
            _ => (data, data + 16),
        };
        vec![v, out, p, first, p, last]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_default_construct_matches() {
    Diff::new(entry!(
        0x00b3_36a0,
        run_00b32410::short_vector_default_construct(Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        if case.word(0) == 1 {
            e.register(ALLOCATE_PROXY, |_, _| ret(0));
        }
        let v = e.mem.alloc(VECTOR_SIZE);
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_destroy_matches() {
    Diff::new(entry!(
        0x00b3_3780,
        run_00b32410::short_vector_destroy(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = if case.word(0) == 0 {
            make_short_vector(e, &[], 0)
        } else {
            make_short_vector(e, &[1, 2, 3], 4)
        };
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_resize_matches() {
    Diff::new(entry!(
        0x00b3_37f0,
        run_00b32410::short_vector_resize(Ptr<StlVector>, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[1, 3, 6])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_short_vector(e, &[10, 20, 30], 4);
        vec![v, case.word(0), 0x42]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_insert_one_matches() {
    Diff::new(entry!(
        0x00b3_39d0,
        run_00b32410::short_vector_insert_one(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_world(e);
        let out = e.mem.alloc(8);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, 0x5555);
        match case.word(0) {
            0 => {
                let (v, _, p) = make_short_vector(e, &[], 0);
                vec![v, out, p, 0, val]
            }
            1 => {
                let (v, data, p) = make_short_vector(e, &[1, 2, 3], 4);
                vec![v, out, p, data + 2, val]
            }
            2 => {
                let (v, data, _) = make_short_vector(e, &[1, 2], 4);
                vec![v, out, 0, data + 2, val]
            }
            _ => {
                let (v, data, _) = make_short_vector(e, &[1, 2], 4);
                vec![v, out, 0xdead_beef, data + 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_erase_matches() {
    Diff::new(entry!(
        0x00b3_3af0,
        run_00b32410::short_vector_erase(
            Ptr<StlVector>,
            Ptr<CheckedIterator>,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (v, data, p) = make_short_vector(e, &[1, 2, 3, 4], 4);
        let out = e.mem.alloc(8);
        let (first, last) = match case.word(0) {
            0 => (data + 2, data + 2),
            1 => (data + 2, data + 6),
            _ => (data, data + 8),
        };
        vec![v, out, p, first, p, last]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_insert_n_matches() {
    Diff::new(entry!(
        0x00b3_3bd0,
        run_00b32410::short_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_world(e);
        let (val, _, _) = make_short_vector(e, &[88, 99], 2);
        match case.word(0) {
            0 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 1, 2);
                init_short_vector_at(e, data, &[1], 1);
                vec![outer, p, data, 0, val]
            }
            1 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 1, 2);
                init_short_vector_at(e, data, &[1], 1);
                vec![outer, p, data, 0x0aaa_aaaa, val]
            }
            2 => {
                let (outer, _, p) = make_vector(e, VECTOR_SIZE, 0, 0);
                vec![outer, p, 0, 2, val]
            }
            3 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 4);
                for i in 0..4u32 {
                    init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 1], 1);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 1, val]
            }
            4 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 2, 2);
                for i in 0..2u32 {
                    init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 1], 1);
                }
                vec![outer, p, data + VECTOR_SIZE, 4, val]
            }
            // in-place shorter tail (releases the temporary's proxy, `00b39460`)
            5 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 3, 8);
                for i in 0..3u32 {
                    init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 10], 2);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 3, data + VECTOR_SIZE]
            }
            // in-place tail as long as the count
            6 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 8);
                for i in 0..4u32 {
                    init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 30], 2);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 2, val]
            }
            // in-place longer tail (uses OPERATOR_DELETE)
            _ => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 8);
                for i in 0..4u32 {
                    init_short_vector_at(e, data + i * VECTOR_SIZE, &[i as u16 + 20], 2);
                }
                vec![outer, p, data + VECTOR_SIZE, 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_insert_n_capacity_overflow_matches() {
    vector_insert_capacity_overflow(
        entry!(
            0x00b3_3bd0,
            run_00b32410::short_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
        ),
        VECTOR_SIZE,
    );
}

#[test]
fn word_vectors_insert_n_matches() {
    Diff::new(entry!(
        0x00b3_4450,
        run_00b32410::word_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_world(e);
        let (val, _, _) = make_word_vector(e, &[888, 999], 2);
        match case.word(0) {
            0 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 1, 2);
                init_word_vector_at(e, data, &[1], 1);
                vec![outer, p, data, 0, val]
            }
            1 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 1, 2);
                init_word_vector_at(e, data, &[1], 1);
                vec![outer, p, data, 0x0aaa_aaaa, val]
            }
            2 => {
                let (outer, _, p) = make_vector(e, VECTOR_SIZE, 0, 0);
                vec![outer, p, 0, 2, val]
            }
            3 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 4);
                for i in 0..4u32 {
                    init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 1], 1);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 1, val]
            }
            4 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 2, 2);
                for i in 0..2u32 {
                    init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 1], 1);
                }
                vec![outer, p, data + VECTOR_SIZE, 4, val]
            }
            5 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 3, 8);
                for i in 0..3u32 {
                    init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 10], 2);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 3, data + VECTOR_SIZE]
            }
            // in-place tail as long as the count
            6 => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 8);
                for i in 0..4u32 {
                    init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 30], 2);
                }
                vec![outer, p, data + 2 * VECTOR_SIZE, 2, val]
            }
            _ => {
                let (outer, data, p) = make_vector(e, VECTOR_SIZE, 4, 8);
                for i in 0..4u32 {
                    init_word_vector_at(e, data + i * VECTOR_SIZE, &[i + 20], 2);
                }
                vec![outer, p, data + VECTOR_SIZE, 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_insert_n_capacity_overflow_matches() {
    vector_insert_capacity_overflow(
        entry!(
            0x00b3_4450,
            run_00b32410::word_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
        ),
        VECTOR_SIZE,
    );
}

#[test]
fn short_vector_buy_matches() {
    Diff::new(entry!(
        0x00b3_4cd0,
        run_00b32410::short_vector_buy(Ptr<StlVector>, u32) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 5, 0x8000_0000])])
    .expect_stops(|case| case.word(0) == 0x8000_0000)
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = make_short_vector(e, &[], 0);
        vec![v, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_tidy_matches() {
    Diff::new(entry!(
        0x00b3_4d90,
        run_00b32410::short_vector_tidy(Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (v, _, _) = if case.word(0) == 0 {
            make_short_vector(e, &[], 0)
        } else {
            make_short_vector(e, &[1, 2, 3], 4)
        };
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_insert_n_matches() {
    Diff::new(entry!(
        0x00b3_4e10,
        run_00b32410::short_vector_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .goes_by_address(FORMS_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_world(e);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, 0xbeef);
        match case.word(0) {
            0 => {
                let (v, data, p) = make_short_vector(e, &[1, 2], 4);
                vec![v, p, data + 2, 0, val]
            }
            1 => {
                let (v, data, p) = make_short_vector(e, &[1, 2], 4);
                vec![v, p, data, 0x7fff_fffe, val]
            }
            2 => {
                let (v, _, p) = make_short_vector(e, &[], 0);
                vec![v, p, 0, 3, val]
            }
            3 => {
                let (v, data, p) = make_short_vector(e, &[1, 2, 3, 4], 4);
                vec![v, p, data + 4, 1, val]
            }
            4 => {
                let (v, data, p) = make_short_vector(e, &[1, 2], 2);
                vec![v, p, data + 2, 5, val]
            }
            5 => {
                let (v, data, p) = make_short_vector(e, &[10, 20, 30], 8);
                vec![v, p, data + 4, 3, data + 2]
            }
            // in-place tail as long as the count
            6 => {
                let (v, data, p) = make_short_vector(e, &[10, 20, 30, 40], 8);
                vec![v, p, data + 4, 2, val]
            }
            _ => {
                let (v, data, p) = make_short_vector(e, &[10, 20, 30, 40], 8);
                vec![v, p, data + 2, 2, val]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_insert_n_capacity_overflow_matches() {
    vector_insert_capacity_overflow(
        entry!(
            0x00b3_4e10,
            run_00b32410::short_vector_insert_n(Ptr<StlVector>, u32, u32, u32, u32)
        ),
        2,
    );
}

#[test]
fn short_uninit_fill_n_matches() {
    Diff::new(entry!(
        0x00b3_5580,
        run_00b32410::short_uninit_fill_n(Ptr<StlVector>, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(16);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, 0x3456);
        vec![0, dst, case.word(0), val]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_copy_construct_matches() {
    Diff::new(entry!(
        0x00b3_55d0,
        run_00b32410::word_vector_copy_construct(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(VECTOR_SIZE);
        let (src, _, _) = if case.word(0) == 0 {
            make_word_vector(e, &[], 0)
        } else {
            make_word_vector(e, &[100, 200, 300], 4)
        };
        vec![dst, src]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_copy_construct_matches() {
    Diff::new(entry!(
        0x00b3_57d0,
        run_00b32410::short_vector_copy_construct(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(VECTOR_SIZE);
        let (src, _, _) = if case.word(0) == 0 {
            make_short_vector(e, &[], 0)
        } else {
            make_short_vector(e, &[10, 20, 30], 4)
        };
        vec![dst, src]
    })
    .run()
    .assert_same();
}

#[test]
fn checked_iterator_advance_short_matches() {
    Diff::new(entry!(
        0x00b3_59d0,
        run_00b32410::checked_iterator_advance_short(
            Ptr<CheckedIterator>,
            u32,
        ) -> Ptr<CheckedIterator>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_world(e);
        let (_, data, p) = make_short_vector(e, &[1, 2, 3, 4], 4);
        let it = e.mem.alloc(8);
        e.mem.set_u32(it, p);
        e.mem.set_u32(it + 4, data + 2);
        let step = match case.word(0) {
            0 => 0,
            1 => 2,
            2 => u32::MAX,
            3 => 5,
            4 => (-3i32) as u32,
            _ => {
                e.mem.set_u32(it, 0);
                e.map(0x0000_0000, 0x1000);
                0
            }
        };
        vec![it, step]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_assign_range_matches() {
    Diff::new(entry!(
        0x00b3_5a90,
        run_00b32410::short_vectors_assign_range(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_short_vector_at(e, src, &[1, 2], 2);
        init_short_vector_at(e, src + VECTOR_SIZE, &[3], 2);
        init_short_vector_at(e, dst, &[9], 2);
        init_short_vector_at(e, dst + VECTOR_SIZE, &[8, 7, 6], 3);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_assign_range_matches() {
    Diff::new(entry!(
        0x00b3_5b60,
        run_00b32410::word_vectors_assign_range(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_word_vector_at(e, src, &[10, 20], 2);
        init_word_vector_at(e, src + VECTOR_SIZE, &[30], 2);
        init_word_vector_at(e, dst, &[90], 2);
        init_word_vector_at(e, dst + VECTOR_SIZE, &[80, 70], 2);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst]
    })
    .run()
    .assert_same();
}

#[test]
fn short_copy_matches() {
    Diff::new(entry!(
        0x00b3_5c30,
        run_00b32410::short_copy(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(32);
        for i in 0..4u32 {
            e.mem.set_u16(buf + 2 * i, (i + 1) as u16);
        }
        match case.word(0) {
            0 => vec![buf, buf, buf + 16],
            1 => vec![buf, buf + 8, buf + 16],
            _ => vec![buf + 6, buf + 2, buf + 16],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_uninit_fill_n_alloc_matches() {
    Diff::new(entry!(
        0x00b3_5ca0,
        run_00b32410::word_uninit_fill_n_alloc(u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(16);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0xcafe_babe);
        vec![dst, case.word(0), val, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_move_backward_matches() {
    Diff::new(entry!(
        0x00b3_5ce0,
        run_00b32410::short_vectors_move_backward(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(VECTOR_SIZE * 4);
        for i in 0..4u32 {
            init_short_vector_at(e, buf + i * VECTOR_SIZE, &[i as u16 + 1], 2);
        }
        let n = case.word(0);
        vec![buf, buf + n * VECTOR_SIZE, buf + (n + 1) * VECTOR_SIZE]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_move_backward_matches() {
    Diff::new(entry!(
        0x00b3_5da0,
        run_00b32410::word_vectors_move_backward(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(VECTOR_SIZE * 4);
        for i in 0..4u32 {
            init_word_vector_at(e, buf + i * VECTOR_SIZE, &[i + 1], 2);
        }
        let n = case.word(0);
        vec![buf, buf + n * VECTOR_SIZE, buf + (n + 1) * VECTOR_SIZE]
    })
    .run()
    .assert_same();
}

#[test]
fn short_copy_backward_matches() {
    Diff::new(entry!(
        0x00b3_5e60,
        run_00b32410::short_copy_backward(u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let buf = e.mem.alloc(32);
        for i in 0..4u32 {
            e.mem.set_u16(buf + 2 * i, (i + 10) as u16);
        }
        match case.word(0) {
            0 => vec![buf, buf, buf + 16],
            1 => vec![buf, buf + 6, buf + 10],
            _ => vec![buf + 6, buf + 2, buf + 16],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_allocate_matches() {
    Diff::new(entry!(
        0x00b3_5f00,
        run_00b32410::short_allocate(u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 4, 0x8000_0000])])
    .expect_stops(|case| case.word(0) == 0x8000_0000)
    .setup(|e, case| {
        init_world(e);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_assign_range_tagged_matches() {
    Diff::new(entry!(
        0x00b3_5f60,
        run_00b32410::short_vectors_assign_range_tagged(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_short_vector_at(e, src, &[1, 2], 2);
        init_short_vector_at(e, src + VECTOR_SIZE, &[3], 2);
        init_short_vector_at(e, dst, &[9], 2);
        init_short_vector_at(e, dst + VECTOR_SIZE, &[8], 2);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_assign_range_tagged_matches() {
    Diff::new(entry!(
        0x00b3_6000,
        run_00b32410::word_vectors_assign_range_tagged(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_word_vector_at(e, src, &[11, 22], 2);
        init_word_vector_at(e, src + VECTOR_SIZE, &[33], 2);
        init_word_vector_at(e, dst, &[99], 2);
        init_word_vector_at(e, dst + VECTOR_SIZE, &[88], 2);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_uninit_fill_n_matches() {
    Diff::new(entry!(
        0x00b3_60a0,
        run_00b32410::short_vectors_uninit_fill_n(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (val, _, _) = make_short_vector(e, &[5, 6], 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        match case.word(0) {
            0 => vec![dst, 0, val, 0, 0, 0],
            1 => vec![dst, 2, val, 0, 0, 0],
            _ => vec![0, 1, val, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_uninit_fill_n_matches() {
    Diff::new(entry!(
        0x00b3_61b0,
        run_00b32410::word_vectors_uninit_fill_n(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let (val, _, _) = make_word_vector(e, &[50, 60], 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        match case.word(0) {
            0 => vec![dst, 0, val, 0, 0, 0],
            1 => vec![dst, 2, val, 0, 0, 0],
            _ => vec![0, 1, val, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_uninit_copy_checked_matches() {
    Diff::new(entry!(
        0x00b3_62c0,
        run_00b32410::short_uninit_copy_checked(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(16);
        let dst = e.mem.alloc(16);
        for i in 0..3u32 {
            e.mem.set_u16(src + 2 * i, (i + 7) as u16);
        }
        vec![0, src, 0, src + 2 * case.word(0), dst, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_assign_matches() {
    Diff::new(entry!(
        0x00b3_6330,
        run_00b32410::word_vector_assign(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_world(e);
        match case.word(0) {
            // self-assign
            0 => {
                let (v, _, _) = make_word_vector(e, &[1, 2], 2);
                vec![v, v]
            }
            // empty source -> clear
            1 => {
                let (dst, _, _) = make_word_vector(e, &[1, 2], 4);
                let (src, _, _) = make_word_vector(e, &[], 0);
                vec![dst, src]
            }
            // grow realloc from empty
            2 => {
                let (dst, _, _) = make_word_vector(e, &[], 0);
                let (src, _, _) = make_word_vector(e, &[10, 20, 30], 3);
                vec![dst, src]
            }
            // grow realloc freeing old block
            3 => {
                let (dst, _, _) = make_word_vector(e, &[1], 2);
                let (src, _, _) = make_word_vector(e, &[10, 20, 30, 40], 4);
                vec![dst, src]
            }
            // grow in place (capacity sufficient)
            4 => {
                let (dst, _, _) = make_word_vector(e, &[1, 2], 6);
                let (src, _, _) = make_word_vector(e, &[10, 20, 30, 40], 4);
                vec![dst, src]
            }
            // shrink / equal size
            _ => {
                let (dst, _, _) = make_word_vector(e, &[1, 2, 3, 4], 4);
                let (src, _, _) = make_word_vector(e, &[77, 88], 2);
                vec![dst, src]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_assign_matches() {
    Diff::new(entry!(
        0x00b3_6600,
        run_00b32410::short_vector_assign(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        init_world(e);
        match case.word(0) {
            0 => {
                let (v, _, _) = make_short_vector(e, &[1, 2], 2);
                vec![v, v]
            }
            1 => {
                let (dst, _, _) = make_short_vector(e, &[1, 2], 4);
                let (src, _, _) = make_short_vector(e, &[], 0);
                vec![dst, src]
            }
            2 => {
                let (dst, _, _) = make_short_vector(e, &[], 0);
                let (src, _, _) = make_short_vector(e, &[10, 20, 30], 3);
                vec![dst, src]
            }
            3 => {
                let (dst, _, _) = make_short_vector(e, &[1], 2);
                let (src, _, _) = make_short_vector(e, &[10, 20, 30, 40], 4);
                vec![dst, src]
            }
            4 => {
                let (dst, _, _) = make_short_vector(e, &[1, 2], 6);
                let (src, _, _) = make_short_vector(e, &[10, 20, 30, 40], 4);
                vec![dst, src]
            }
            _ => {
                let (dst, _, _) = make_short_vector(e, &[1, 2, 3, 4], 4);
                let (src, _, _) = make_short_vector(e, &[77, 88], 2);
                vec![dst, src]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_uninit_copy_matches() {
    Diff::new(entry!(
        0x00b3_68d0,
        run_00b32410::short_vectors_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_short_vector_at(e, src, &[1, 2], 2);
        init_short_vector_at(e, src + VECTOR_SIZE, &[3], 1);
        match case.word(0) {
            0 => vec![src, src, dst, 0, 0, 0],
            1 => vec![src, src + 2 * VECTOR_SIZE, dst, 0, 0, 0],
            _ => vec![src, src + VECTOR_SIZE, 0, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_uninit_copy_matches() {
    Diff::new(entry!(
        0x00b3_69f0,
        run_00b32410::word_vectors_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_word_vector_at(e, src, &[10, 20], 2);
        init_word_vector_at(e, src + VECTOR_SIZE, &[30], 1);
        match case.word(0) {
            0 => vec![src, src, dst, 0, 0, 0],
            1 => vec![src, src + 2 * VECTOR_SIZE, dst, 0, 0, 0],
            _ => vec![src, src + VECTOR_SIZE, 0, 0, 0, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn word_fill_n_matches() {
    Diff::new(entry!(
        0x00b3_6b10,
        run_00b32410::word_fill_n(u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(20);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0x1357_9bdf);
        vec![dst, case.word(0), val]
    })
    .run()
    .assert_same();
}

#[test]
fn short_fill_n_matches() {
    Diff::new(entry!(
        0x00b3_6b80,
        run_00b32410::short_fill_n(u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        init_world(e);
        let dst = e.mem.alloc(16);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, 0x2468);
        vec![dst, case.word(0), val]
    })
    .run()
    .assert_same();
}

#[test]
fn short_vectors_uninit_move_matches() {
    Diff::new(entry!(
        0x00b3_6bf0,
        run_00b32410::short_vectors_uninit_move(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_short_vector_at(e, src, &[1, 2], 2);
        init_short_vector_at(e, src + VECTOR_SIZE, &[3], 1);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vectors_uninit_move_matches() {
    Diff::new(entry!(
        0x00b3_6d70,
        run_00b32410::word_vectors_uninit_move(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(VECTOR_SIZE * 2);
        let dst = e.mem.alloc(VECTOR_SIZE * 2);
        init_word_vector_at(e, src, &[10, 20], 2);
        init_word_vector_at(e, src + VECTOR_SIZE, &[30], 1);
        vec![src, src + case.word(0) * VECTOR_SIZE, dst, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn short_uninit_copy_matches() {
    Diff::new(entry!(
        0x00b3_6ef0,
        run_00b32410::short_uninit_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        init_world(e);
        let src = e.mem.alloc(16);
        let dst = e.mem.alloc(16);
        for i in 0..3u32 {
            e.mem.set_u16(src + 2 * i, (i + 1) as u16);
        }
        vec![src, src + 2 * case.word(0), dst, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_swap_matches() {
    Diff::new(entry!(
        0x00b3_6f60,
        run_00b32410::word_vector_swap(Ptr<StlVector>, Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (a, _, _) = make_word_vector(e, &[1, 2], 2);
        if case.word(0) == 0 {
            vec![a, a]
        } else {
            let (b, _, _) = make_word_vector(e, &[3, 4, 5], 4);
            vec![a, b]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn short_vector_swap_matches() {
    Diff::new(entry!(
        0x00b3_7190,
        run_00b32410::short_vector_swap(Ptr<StlVector>, Ptr<StlVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_world(e);
        let (a, _, _) = make_short_vector(e, &[1, 2], 2);
        if case.word(0) == 0 {
            vec![a, a]
        } else {
            let (b, _, _) = make_short_vector(e, &[3, 4, 5], 4);
            vec![a, b]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn wind_engine_construct_matches() {
    Diff::new(entry!(
        0x00b3_73c0,
        run_00b32410::wind_engine_construct(Ptr<WindEngine>) -> Ptr<WindEngine>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .control_words(&[OTHER_THREADS, MAIN_THREAD])
    .inputs(&[Input::Of(&[0x3e80_0000, 0x7f80_0001])])
    .setup(|e, case| {
        init_world(e);
        e.mem.set_u32(DEFAULT_WIND_STRENGTH, case.word(0));
        let w = e.mem.alloc(0x44);
        vec![w]
    })
    .run()
    .assert_same();
}

#[test]
fn wind_engine_set_strength_matches() {
    Diff::new(entry!(
        0x00b3_7470,
        run_00b32410::wind_engine_set_strength(Ptr<WindEngine>, f32, f32, f32) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .control_words(&[OTHER_THREADS, MAIN_THREAD])
    .float_sweep(24)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        init_world(e);
        let w = e.mem.alloc(0x44);
        e.mem.set_u32(w + 0x18, 0x3eaa_aaab);
        e.mem.set_u32(w + 0x1c, 0x3dcc_cccd);
        e.mem.set_u32(w + 0x30, 5);
        e.mem.set_u32(w + 0x34, 0x1234);
        vec![
            w,
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn wind_engine_set_strength_rounding_by_thread_matches() {
    // 180.0 * (1/3) * (1/3) rounds to 0x41a0_0000 in 24-bit precision (MAIN_THREAD) and
    // 0x41a0_0001 in 53-bit precision (OTHER_THREADS).
    for by_thread in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b3_7470,
            run_00b32410::wind_engine_set_strength(Ptr<WindEngine>, f32, f32, f32) -> f32
        ))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .by(by_thread)
        .setup(|e, _| {
            init_world(e);
            e.mem.set_u32(WIND_TIME, 1.7f32.to_bits());
            let w = e.mem.alloc(0x44);
            e.mem.set_u32(w + 0x18, 0x3eaa_aaab);
            e.mem.set_u32(w + 0x1c, 0x3eaa_aaab);
            vec![w, 0x3eaa_aaab, 0x3dcc_cccd, 0x3586_37bd]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn wind_engine_set_info_matches() {
    Diff::new(entry!(
        0x00b3_7510,
        run_00b32410::wind_engine_set_info(Ptr<WindEngine>, Ptr<WindInfo>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .control_words(&[OTHER_THREADS, MAIN_THREAD])
    .float_sweep(24)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        init_world(e);
        let w = e.mem.alloc(0x44);
        let info = e.mem.alloc(0x1c);
        e.mem.set_u32(info, case.f32(0).to_bits());
        e.mem.set_u32(info + 4, case.f32(1).to_bits());
        e.mem.set_u32(info + 0x18, case.f32(2).to_bits());
        vec![w, info]
    })
    .run()
    .assert_same();
}

#[test]
fn wind_engine_set_info_rounding_by_thread_matches() {
    // 180.0 * (1/3) * (1/3) rounds to 0x41a0_0000 in 24-bit precision (MAIN_THREAD) and
    // 0x41a0_0001 in 53-bit precision (OTHER_THREADS).
    for by_thread in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00b3_7510,
            run_00b32410::wind_engine_set_info(Ptr<WindEngine>, Ptr<WindInfo>)
        ))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .by(by_thread)
        .setup(|e, _| {
            init_world(e);
            let w = e.mem.alloc(0x44);
            let info = e.mem.alloc(0x1c);
            e.mem.set_u32(info, 0x3eaa_aaab);
            e.mem.set_u32(info + 4, 0x3dcc_cccd);
            e.mem.set_u32(info + 0x18, 0x3eaa_aaab);
            vec![w, info]
        })
        .run()
        .assert_same();
    }
}
