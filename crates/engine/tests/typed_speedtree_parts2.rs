//! Differential tests of SpeedTree's file readers, geometry, lighting, wind and containers.

use engine as _;

#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;

#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;

#[path = "speedtree/parse_error.rs"]
mod parse_error;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::speedtree::{
    self, bezier_defaults, camera, cvec, file_access, file_error, geometry_access, leafinfo,
    lightingengine, projectedshadow, tree_setup, vector_storage, wind,
};
use engine_typed::{crt, forms, scene};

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

const LOG: u32 = 0x0301_0000;
const SQRT_IN_PLACE: &[u32] = &[0x00ed_27c5, 0x00ec_605d];
/// `acos`'s x87 body (`00eca228`), which `acos`, a CRT member, reaches plainly in its translation:
/// a test naming the CRT family that reaches `acos` runs it as itself, whose `typed_call!` to the
/// body shows.
const ACOS_BODY: &[u32] = &[0x00ec_a228];
const ALLOCATE: u32 = 0x00aa_3e40;
const DELETE: u32 = 0x0040_1030;
const FILE_TOKENS: &[u32] = &[0, 1, 2];
const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
/// Forms implements these helpers in place when it builds or assigns a string.
const STRING_IN_PLACE: &[u32] = &[
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0044_a7b0,
    0x0044_a7d0,
    0x0065_de30,
    0x0065_f7f0,
    0x0068_15c0,
    0x0082_5c00,
];

trait SpeedTreeDiff {
    fn speedtree(self) -> Self;
    fn strings(self) -> Self;
}

impl SpeedTreeDiff for Diff {
    fn speedtree(self) -> Self {
        self.family(&speedtree::SPEEDTREE)
            .family(&leaf::LEAVES)
            .goes_by_address(&[0x0040_1000])
            .max_calls(6000)
    }

    fn strings(self) -> Self {
        self.speedtree()
            .family(&forms::FORMS)
            .ignore_calls(STRING_IN_PLACE)
            .goes_by_address(&[0x00ec_44d0, 0x00ec_4520, 0x00ec_6130])
    }
}

fn words(e: &mut Engine, at: u32, values: &[u32]) {
    for (&word, offset) in values.iter().zip((0..).step_by(4)) {
        e.mem.set_u32(at + offset, word);
    }
}

fn object(e: &mut Engine, size: u32, values: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    words(e, at, values);
    at
}

fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

fn world(e: &mut Engine) {
    for page in [
        LOG,
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_b000,
        0x0101_d000,
        0x0101_e000,
        0x0102_0000,
        0x0102_2000,
        0x0102_e000,
        0x0103_0000,
        0x0107_d000,
        0x010a_5000,
        0x010f_2000,
        0x011a_d000,
        0x011f_8000,
        0x011f_9000,
        0x0126_f000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (at, value) in [
        (0x0101_2054, -1.0),
        (0x0101_6248, 0.5),
        (0x0101_6410, 100.0),
        (0x0101_b268, 50.0),
        (0x0101_622c, 0.25),
        (0x0101_6264, 0.5),
        (0x0101_7870, 0.3),
        (0x0101_81bc, 0.05),
        (0x0101_df44, 0.2),
        (0x0102_2958, 10_000.0),
        (0x0103_0ff0, 0.8),
        (0x0107_d9a0, 1100.0),
        (0x010a_587c, 1.0),
        (0x0101_7b78, 10.0),
    ] {
        e.mem.set_f32(at, value);
    }
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_a6b0, -1.0);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_f64(0x0102_29b8, 1.0 / 2147483648.0);
    e.mem.set_f64(0x0102_e430, 128.0);
    e.mem.set_f64(0x010a_5990, 2147483648.0);
    e.mem.set_f64(0x010f_2a90, 1.0);
    e.mem.set_u16(0x010f_2a98, OTHER_THREADS);
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_f64(0x011f_9120, 1.0);
    for i in 0..128 {
        e.mem.set_f32(0x011f_8f20 + 4 * i, (i + 1) as f32 / 129.0);
    }
    // Keep the CRT's nonfinite result without entering the host errno path.
    e.mem.set_u32(0x0126_fd90, 1);
    e.mem.set_u32(0x0127_0a6c, 1);
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(DELETE, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    invalid_parameter_fixture::install_invalid_parameter(e, |e, _| {
        e.mem.set_u32(LOG, e.mem.u32(LOG) + 1);
        Ret::default()
    });
}

/// A thread's data block (the CRT's 0x214 bytes) that `_getptd` (a crt member) finds in the FLS
/// slot: the getter in the TLS slot (`TlsGetValue`) hands it back, and `GetLastError` and
/// `SetLastError` keep the last error.
fn thread_data(e: &mut Engine) -> u32 {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    let block = e.mem.alloc(0x214);
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| Ret::default());
    e.register(0x00fd_f1dc, |_, _| Ret::default());
    e.register(0x00fd_f044, |_, _| FLS_GETTER.into_ret());
    e.register_double(FLS_GETTER, move |_, _| block.into_ret());
    block
}

fn file(e: &mut Engine, bytes: &[u8], end: u32, start: u32) -> u32 {
    let storage = e.mem.alloc(u32::try_from(bytes.len()).unwrap().max(1));
    e.mem.write(storage, bytes);
    let this = object(e, 0x1c, &[start, 0, 0, 0]);
    words(e, this + 0x10, &[storage, storage + end, storage + end]);
    this
}

fn word_file(e: &mut Engine, values: &[u32]) -> u32 {
    let bytes: Vec<u8> = values.iter().flat_map(|word| word.to_le_bytes()).collect();
    file(e, &bytes, u32::try_from(bytes.len()).unwrap(), 0)
}

/// The cursor can be valid or beyond the logical end. The storage covers those reads when the
/// invalid-parameter handler returns, including when it moves the cursor.
fn read_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let bytes: Vec<u8> = [
        0x1234_5678u32,
        c.f32(1).to_bits(),
        0x8000_0000,
        0x0000_0001,
        42,
        0,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect();
    let this = file(e, &bytes, 8, 4 * c.word(0) + 4);
    if c.word(0) == 2 {
        invalid_parameter_fixture::install_invalid_parameter(e, move |e, _| {
            e.mem.set_u32(this, 8);
            Ret::default()
        });
    }
    vec![this]
}

#[test]
fn float_and_integer_readers() {
    let inputs = &[Input::Of(FILE_TOKENS), Input::F32];
    Diff::new(entry!(
        0x00b3_ed20,
        file_access::parse_float(Ptr<file_access::FileAccess>) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(read_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_ed80,
        file_access::parse_int(Ptr<file_access::FileAccess>) -> i32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(read_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_ede0,
        file_access::parse_int_and_skip(Ptr<file_access::FileAccess>) -> i32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(read_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_efe0,
        file_access::peek_int(Ptr<file_access::FileAccess>) -> i32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(read_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_ef80,
        file_access::parse_vector(Ptr<file_access::FileAccess>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1]), Input::F32])
    .setup(|e, c| {
        let mut args = read_setup(e, c);
        args.push(e.mem.alloc(12));
        args
    })
    .run()
    .assert_same();
}

#[test]
fn counted_strings() {
    Diff::new(entry!(
        0x00b3_ee40,
        file_access::parse_string(Ptr<file_access::FileAccess>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .inputs(&[Input::Of(&[0, 3, 21, u32::MAX])])
    .setup(|e, c| {
        world(e);
        let count = c.word(0);
        let mut bytes = count.to_le_bytes().to_vec();
        bytes.extend_from_slice(b"twenty one characters");
        let end = if count == 3 { 6 } else { 25 };
        let reader = file(e, &bytes, end, 0);
        vec![reader, e.mem.alloc(0x1c)]
    })
    .run()
    .assert_same();
}

fn vector(e: &mut Engine, this: u32, width: u32, len: u32, cap: u32) -> (u32, u32) {
    let proxy = object(e, 4, &[this]);
    let first = if cap == 0 {
        0
    } else {
        e.mem.alloc(width * cap)
    };
    e.mem.set_u32(this, proxy);
    words(
        e,
        this + 0x0c,
        &[first, first + width * len, first + width * cap],
    );
    (proxy, first)
}

fn storage_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let this = object(e, 0x18, &[42; 6]);
    e.register(0x00ec_7894, |_, a| {
        assert_eq!(a[1], 0x0114_0cb0);
        panic!("vector length error");
    });
    vec![this, c.word(0)]
}

#[test]
fn vector_storage_counts() {
    Diff::new(entry!(0x00b1_fbe0, vector_storage::buy_triples(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .inputs(&[Input::Of(&[0, 3, 0x1555_5556])])
        .setup(storage_setup)
        .expect_stops(|c| c.word(0) > 3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_f590, vector_storage::buy_records(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .inputs(&[Input::Of(&[0, 3, 0x0aaa_aaab])])
        .setup(storage_setup)
        .expect_stops(|c| c.word(0) > 3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_eb00, vector_storage::buy_nested_records(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .inputs(&[Input::Of(&[0, 3, 0x0492_4925])])
        .setup(storage_setup)
        .expect_stops(|c| c.word(0) > 3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b2_e080, vector_storage::buy_string_records(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .inputs(&[Input::Of(&[0, 3, 0x030c_30c4])])
        .setup(storage_setup)
        .expect_stops(|c| c.word(0) > 3)
        .run()
        .assert_same();
}

fn vector_constructor(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    if c.word(0) == 0 {
        e.register(0x0044_d670, |_, _| Ret::default());
    }
    vec![object(e, 0x18, &[42; 6])]
}

#[test]
fn vector_constructors() {
    Diff::new(entry!(0x00b0_dce0, vector_storage::construct_words(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(vector_constructor)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e3e0, vector_storage::construct_triples(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(vector_constructor)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_d830, vector_storage::construct_string_records(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(vector_constructor)
        .run()
        .assert_same();
}

fn record_range_setup(e: &mut Engine, c: &Case, width: u32) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x18);
    let len = c.word(0);
    vector(e, this, width, len.saturating_sub(1), len);
    vec![this]
}

#[test]
fn vector_tidy() {
    Diff::new(entry!(0x00b1_fca0, vector_storage::tidy_triples(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| record_range_setup(e, c, 12))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_fe80, vector_storage::tidy_records(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| record_range_setup(e, c, 24))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e5d0, vector_storage::destroy_records(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| record_range_setup(e, c, 24))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b1_ec70,
        vector_storage::tidy_nested_records(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(FILE_TOKENS)])
    .setup(|e, c| record_range_setup(e, c, 56))
    .run()
    .assert_same();
}

#[test]
fn checked_vector_ranges() {
    Diff::new(entry!(
        0x00b1_ebc0,
        vector_storage::destroy_nested_range(Ptr, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(FILE_TOKENS)])
    .setup(|e, c| {
        world(e);
        let first = e.mem.alloc(112);
        for offset in [0, 56] {
            vector(e, first + offset, 4, 0, 0);
        }
        vec![0, first, first + c.word(0) * 56]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b2_e140,
        vector_storage::destroy_string_range(Ptr, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .inputs(&[Input::Of(FILE_TOKENS)])
    .setup(|e, c| {
        world(e);
        let first = object(e, 168, &[0; 42]);
        vec![0, first, first + c.word(0) * 84]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b3_d800, vector_storage::destroy_string_record(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .setup(|e, _| {
            world(e);
            vec![object(e, 84, &[0; 21])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b2_df90,
        vector_storage::clear_string_records(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .inputs(&[Input::Of(FILE_TOKENS)])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x18);
        let (_, first) = vector(e, this, 84, c.word(0), c.word(0));
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x10, first - 84);
            invalid_parameter_fixture::install_invalid_parameter(e, |_, _| {
                panic!("reversed string-vector range")
            });
        }
        vec![this]
    })
    .expect_stops(|c| c.word(0) == 2)
    .run()
    .assert_same();
}

fn insert_setup(e: &mut Engine, c: &Case, width: u32) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x18);
    let mode = c.word(0);
    let count = u32::from(mode != 0) * 2;
    let (own, first) = vector(e, this, width, count, count);
    let value = object(e, width, &[123, 456, 789]);
    let proxy = match mode {
        2 => 0,
        3 => object(e, 4, &[this]),
        _ => own,
    };
    if width == 24 {
        vector(e, value, 4, 0, 0);
        for index in 0..count {
            vector(e, first + width * index, 4, 0, 0);
        }
    }
    vec![
        this,
        e.mem.alloc(8),
        proxy,
        first + width * u32::from(count > 0),
        value,
    ]
}

#[test]
fn vector_insert_offsets() {
    Diff::new(entry!(0x00b1_fab0, vector_storage::insert_triple(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| insert_setup(e, c, 12))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_fd50, vector_storage::insert_record(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .goes_by_address(&[0x0044_9fd0, 0x0044_a240])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| insert_setup(e, c, 24))
        .run()
        .assert_same();
}

fn push_setup(e: &mut Engine, c: &Case, width: u32) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x18);
    let mode = c.word(0);
    let (_, first) = vector(e, this, width, u32::from(mode != 0), mode);
    if mode == 2 {
        e.mem.set_u32(first, 17);
    }
    vec![this, object(e, width, &[42])]
}

#[test]
fn append_and_erase() {
    Diff::new(entry!(0x00b0_ddc0, vector_storage::push_word(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| push_setup(e, c, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_e4c0, vector_storage::push_triple(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| push_setup(e, c, 12))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_df00, vector_storage::erase_word(Ptr, Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(FILE_TOKENS)])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x18);
            let (proxy, first) = vector(e, this, 4, 3, 3);
            words(e, first, &[1, 2, 3]);
            let index = c.word(0);
            vec![this, e.mem.alloc(8), proxy, first + 4 * index]
        })
        .run()
        .assert_same();
}

fn checked_iterator_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x18);
    let (proxy, first) = vector(e, this, 4, 2, 2);
    let mode = c.word(0);
    let iterator = if mode == 0 || mode == 4 {
        [0, first]
    } else {
        [proxy, first + 4 * (mode - 1)]
    };
    if mode == 0 {
        invalid_parameter_fixture::install_invalid_parameter(e, |_, _| panic!("unbound iterator"));
    }
    if mode == 4 {
        e.map(0, 0x1000);
        e.mem.set_u32(0x10, first + 8);
    }
    vec![object(e, 8, &iterator)]
}

#[test]
fn checked_word_iterators() {
    Diff::new(entry!(0x00b2_ab50, tree_setup::iterator_deref(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(checked_iterator_setup)
        .expect_stops(|c| c.word(0) == 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b2_abc0, tree_setup::iterator_next(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(checked_iterator_setup)
        .expect_stops(|c| c.word(0) == 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b2_ac30, tree_setup::iterators_equal(Ptr, Ptr) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let mode = c.word(0);
            let this = object(e, 8, &[u32::from(mode != 0), 4]);
            let other = object(
                e,
                8,
                &[if mode == 2 { 2 } else { 1 }, if mode == 3 { 8 } else { 4 }],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

fn strip_geometry(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x1c0);
    let mode = c.word(0);
    let (_, levels) = vector(e, this + 0x58, 24, mode, 3);
    for level in 0..mode {
        let (_, strips) = vector(e, levels + 24 * level, 4, level + 1, level + 1);
        for strip in 0..=level {
            let array = e.mem.alloc(4);
            e.mem.set_u32(strips + 4 * strip, array);
        }
    }
    vec![this]
}

#[test]
fn strip_release() {
    Diff::new(entry!(
        0x00b3_0c80,
        geometry_access::release_lod_strips(Ptr, u16)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(FILE_TOKENS), Input::Of(FILE_TOKENS)])
    .setup(|e, c| {
        let mut args = strip_geometry(e, c);
        args.push(c.word(1));
        args
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_0da0,
        geometry_access::release_all_strips(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(FILE_TOKENS)])
    .setup(strip_geometry)
    .run()
    .assert_same();
}

fn coordinate_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x1c0);
    let count = 6 * c.word(0);
    vector(e, this + 0x88, 4, count, 6);
    vector(e, this + 0x100, 4, count, 6);
    vec![this, c.word(1)]
}

#[test]
fn vertex_coordinate_addresses() {
    let inputs = &[Input::Flag, Input::Word];
    Diff::new(entry!(0x00b3_0f80, geometry_access::coordinates(Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(coordinate_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_0fd0, geometry_access::texture_coordinates(Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(coordinate_setup)
        .run()
        .assert_same();
}

#[test]
fn texture_orientation() {
    Diff::new(entry!(0x00b0_d7a0, geometry_access::texture_flip() -> u8))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011f_8b79, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_d7b0, geometry_access::set_texture_flip(u8)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011f_8b79, 0x1234_5678);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

fn camera_setup(e: &mut Engine, _: &Case) -> Vec<u32> {
    vec![object(e, 0x10, &[0xdead_beef; 4])]
}

#[test]
fn camera_assignment_preserves_raw_position_words_and_vtable() {
    Diff::new(entry!(0x00b3_f0c0, camera::assign_camera_position(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = object(
                e,
                0x14,
                &[
                    0x010a_5890,
                    0xa5a5_a5a5,
                    0x6b6b_6b6b,
                    0x1234_5678,
                    0xd3c2_b1a0,
                ],
            );
            let other = object(
                e,
                0x10,
                &[0x010a_58fc, 0x7f80_1234, 0x8000_0000, 0x3f80_0001],
            );
            match case.word(0) {
                0 => vec![this, other],
                1 => vec![this, this],
                2 => vec![this + 4, this],
                _ => vec![this, this + 4],
            }
        })
        .run()
        .assert_same();
}

#[test]
fn camera_and_leaf_constructors() {
    Diff::new(entry!(0x00b3_f030, camera::construct_camera(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(camera_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_f0a0, camera::destroy_camera(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(camera_setup)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b4_0070, camera::construct_billboard_leaf(Ptr, Ptr, u8, u8, f32, u32) -> Ptr),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .max_cases(64)
    .inputs(&[Input::F32, Input::Word, Input::Word])
    .setup(|e, c| {
        let this = object(e, 0x4c, &[0xdead_beef; 19]);
        let location = object(e, 12, &[0x7f80_1234, 0x8000_0000, 0x3f80_0000]);
        vec![
            this,
            location,
            c.word(1),
            c.word(2),
            c.f32(0).to_bits(),
            678,
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b2_ac80, tree_setup::construct(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .family(&crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            if c.word(0) == 1 {
                e.mem.set_u32(0x0101_2054, 0x7f80_5678);
                e.mem.set_u8(0x011f_8eb8, 0);
                crt_fixture::install_clock(e, |_| 1000);
            }
            let this = object(e, 0x128, &[0xdead_beef; 74]);
            vec![this, 0x1234_0000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b2_daf0,
        tree_setup::parse_tree_word(Ptr, Ptr<file_access::FileAccess>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![e.mem.alloc(0x58), word_file(e, &[c.word(0)])]
    })
    .run()
    .assert_same();
}

fn exception(e: &mut Engine) -> u32 {
    world(e);
    e.register(0x00ec_79a1, |e, a| {
        e.mem.set_u32(LOG + 4, e.mem.u32(a[0]));
        Ret::default()
    });
    e.register(0x00ec_7944, |e, a| {
        copy_words(e, a[1] + 4, a[0] + 4, 2);
        a[0].into_ret()
    });
    object(e, 0x28, &[0; 10])
}

#[test]
fn file_exception_lifetimes() {
    Diff::new(entry!(0x00b3_c3b0, file_error::destruct(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .setup(|e, _| vec![exception(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_c3f0, file_error::deleting_destructor(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![exception(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_c440, file_error::copy_construct(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .setup(|e, _| {
            let this = exception(e);
            let other = object(e, 0x28, &[0; 10]);
            e.mem.set_u32(other + 0x24, 15);
            e.mem.set_u32(other + 0x20, 3);
            e.mem.write(other + 0x10, b"oak\0");
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn cvec_construction_and_length() {
    Diff::new(entry!(0x00b3_c470, cvec::construct(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(|e, _| vec![object(e, 24, &[0xdead_beef; 6])])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_c4b0, cvec::construct_sized(Ptr, i32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 3, 5, 6, u32::MAX])])
        .setup(|e, c| vec![object(e, 24, &[0xdead_beef; 6]), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_c5a0, cvec::length(Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .family(&crt::CRT)
        .ignore_calls(SQRT_IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2, 5, u32::MAX]), Input::F32])
        .setup(|e, c| {
            world(e);
            vec![object(
                e,
                24,
                &[
                    0x3f57_354a,
                    c.f32(1).to_bits(),
                    0x7f80_aaa1,
                    0x2000_0001,
                    0x8000_0000,
                    c.word(0),
                ],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn cvec_length_rounding_by_thread() {
    Diff::new(entry!(0x00b3_c5a0, cvec::length(Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .family(&crt::CRT)
        .ignore_calls(SQRT_IN_PLACE)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x0127_0000, 0x1000);
            e.mem.set_u32(0x0127_0a6c, 1);
            // Square then add crosses different sides of the rounding midpoint in the two modes.
            let (a, b) = if c.word(0) == 1 {
                (0x3f57_354a, 0x3f00_c9f3)
            } else {
                (0x1c80_0021, 0x2000_0001)
            };
            vec![object(e, 24, &[a, b, 0, 0, 0, 2])]
        })
        .run()
        .assert_same();
}

#[test]
fn wind_setup() {
    Diff::new(entry!(0x00b3_7570, wind::set_local_matrices(Ptr, u32, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| vec![e.mem.alloc(0x30), c.word(0), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_0850, wind::construct_info(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x0101_6248, c.f32(0).to_bits());
            vec![object(e, 0x1c, &[0xdead_beef; 7])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_7590, bezier_defaults::construct_spline(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .strings()
        .setup(|e, _| {
            world(e);
            vec![object(e, 0x84, &[0xdead_beef; 33])]
        })
        .run()
        .assert_same();
}

fn malformed(e: &mut Engine) {
    parse_error::configure(e);
    for (at, text) in [
        (0x010a_5924, b"general wind\0".as_slice()),
        (0x010a_5630, b"lighting\0".as_slice()),
        (0x010a_5834, b"general leaf\0".as_slice()),
        (0x010a_5858, b"single leaf\0".as_slice()),
    ] {
        e.mem.write(at, text);
    }
    e.register(0x00ec_7894, |_, _| panic!("malformed chunk"));
}

#[test]
fn wind_chunk() {
    Diff::new(entry!(
        0x00b4_08b0,
        wind::parse_info(Ptr, Ptr<file_access::FileAccess>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .max_cases(32)
    .inputs(&[Input::Of(FILE_TOKENS), Input::F32])
    .setup(|e, c| {
        world(e);
        malformed(e);
        let mut values = Vec::new();
        if c.word(0) == 0 {
            for tag in [5000, 5001, 5002, 5003, 5004] {
                let offset = tag - 5000;
                values.extend([
                    tag,
                    c.f32(1).to_bits() ^ (offset << 12),
                    0x8000_0001 + offset,
                    0x3f00_0001 + offset,
                ]);
            }
            values.extend([5005, c.f32(1).to_bits(), 5006]);
        } else {
            values.push(if c.word(0) == 1 { 0x3f4 } else { 7000 });
        }
        let mut bytes: Vec<_> = values.into_iter().flat_map(u32::to_le_bytes).collect();
        if c.word(0) == 0 {
            bytes.push(u8::from(c.f32(1).to_bits() & 1 != 0));
            append_word(&mut bytes, 0x3f4);
        }
        let count = u32::try_from(bytes.len()).unwrap();
        vec![e.mem.alloc(0x1c), file(e, &bytes, count, 0)]
    })
    .expect_stops(|c| c.word(0) != 0)
    .run()
    .assert_same();
}

fn append_word(bytes: &mut Vec<u8>, word: u32) {
    bytes.extend(word.to_le_bytes());
}

#[test]
fn shadow_chunk() {
    Diff::new(entry!(
        0x00b3_e750,
        projectedshadow::parse(Ptr, Ptr<file_access::FileAccess>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .family(&crt::CRT)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        world(e);
        malformed(e);
        // `vsprintf` runs (the CRT's) in the thread's data block, over a format that is the
        // message itself.
        let ptd = thread_data(e);
        printf_fixture::install_printf(e, ptd);
        e.mem.set_cstr(0x010a_558c, b"bad");
        let mut bytes = Vec::new();
        if c.word(0) == 1 {
            for axis in 0x4652..=0x4654 {
                for word in [
                    axis,
                    c.f32(1).to_bits() ^ ((axis - 0x4652) << 12),
                    0x8000_0001 + axis,
                    0x3f00_0001 + axis,
                ] {
                    append_word(&mut bytes, word);
                }
            }
            append_word(&mut bytes, 0x4655);
            append_word(&mut bytes, 8);
            bytes.extend_from_slice(b"tree/oak");
        }
        append_word(&mut bytes, 0x4651);
        let this = e.mem.alloc(0x40);
        e.mem.write(this, &[0x6b; 0x24]);
        e.mem.set_u32(this + 0x3c, 15);
        vec![
            this,
            file(e, &bytes, u32::try_from(bytes.len()).unwrap(), 0),
        ]
    })
    .expect_stops(|c| c.word(0) == 0)
    .run()
    .assert_same();
}

#[test]
fn closest_point_on_shadow_axis() {
    Diff::new(entry!(0x00b3_ec40, projectedshadow::closest_point(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .family(&crt::CRT)
        .ignore_calls(SQRT_IN_PLACE)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32])
        .setup(|e, c| {
            world(e);
            let mut a = [0x8000_0000, 0x3f80_0000, 0];
            let mut b = [0, a[1], a[2]];
            let mut point = [0x3eaa_aaab, 0x3f57_354a, 0x3f00_c9f3];
            if c.word(0) == 4 {
                a = [0; 3];
                b = [0x3f67_a661, 0x3ed9_f04c, 0];
                point = [0x0082_9584, 0, 0];
            } else if c.word(0) != 0 {
                b[usize::try_from(c.word(0) - 1).unwrap()] = c.f32(1).to_bits();
            }
            vec![
                0,
                e.mem.alloc(12),
                object(e, 12, &a),
                object(e, 12, &b),
                object(e, 12, &point),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn shadow_texture_projection() {
    Diff::new(entry!(
        0x00b3_ea10,
        projectedshadow::compute_tex_coords(Ptr, Ptr, u32, u32, u32, f32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .family(&scene::SCENE)
    .family(&crt::CRT)
    .ignore_calls(SQRT_IN_PLACE)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3f00_c9f3, 0x3f57_354a, 0, 0x0000_0001, 0x7f80_0123]),
    ])
    .setup(|e, c| {
        world(e);
        let mode = c.word(0);
        let geometry = e.mem.alloc(0x1c0);
        let count = if mode == 0 { 0 } else { 6 };
        let (_, coords) = vector(e, geometry + 0x88, 4, count, 6);
        vector(e, geometry + 0x148, 4, 0, 4);
        words(
            e,
            coords,
            &[0x3eaa_aaab, 0x3f00_0001, 0, 0x3f40_1234, 0xbe80_0001, 0],
        );
        e.mem.set_u16(geometry + 0x22, 99);
        e.mem.set_u8(0x011f_8b79, u8::from(mode == 3));
        let bounds = if mode < 2 {
            0
        } else {
            object(
                e,
                24,
                &[0x3f57_354a, 0x3ea8_cf32, 0xbec5_c3a1, 0, 0, 0x3eaa_aaab],
            )
        };
        let axes = object(e, 0x40, &[0x3f80_0000, 0, 0, 0, 0x3f80_0000, 0]);
        vec![
            axes,
            geometry,
            0x3e80_0000,
            0x3ea0_0000,
            0,
            c.word(1),
            bounds,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_addition_rounding() {
    Diff::new(entry!(0x00b2_a1c0, lightingengine::add_vector(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .control_words(&ROUNDING_BY_THREAD)
        .max_cases(64)
        .inputs(&[Input::F32, Input::F32])
        .setup(|e, c| {
            let this = object(e, 12, &[c.f32(0).to_bits(), 0x7f80_1234, 0x007f_ffff]);
            let rhs = object(e, 12, &[c.f32(1).to_bits(), 0x7fc0_789a, 0x8000_0001]);
            vec![this, rhs]
        })
        .run()
        .assert_same();
}

#[test]
fn static_leaf_lighting() {
    Diff::new(entry!(
        0x00b2_a210,
        lightingengine::compute_leaf_lighting(Ptr<lightingengine::CLightingEngine>, u32, u32, i32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .family(&scene::SCENE)
    .family(&crt::CRT)
    .ignore_calls(SQRT_IN_PLACE)
    .translation_calls_plainly(ACOS_BODY)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
        Input::Of(&[0x3eaa_aaab, 0x3f00_c9f3, 0x7f80_4321, 1]),
    ])
    .setup(|e, c| {
        world(e);
        let mode = c.word(0);
        let lighting = e.mem.alloc(0xb0);
        e.mem.set_u32(lighting + 0x38, u32::from(mode != 0));
        e.mem.set_u32(
            lighting + 0x74,
            match mode {
                1 => 0,
                5 => 1,
                6 => 2,
                8 => 4,
                _ => 3,
            },
        );
        e.mem.set_u32(lighting + 0x70, c.word(1));
        words(e, lighting + 0x48, &[0x3f00_0000, 0x3f00_c9f3, 0x3f57_354a]);
        words(e, lighting + 0x60, &[0x4000_0000, 0xc000_0000, 0x3d4c_cccd]);
        let lods = e.mem.alloc(48);
        vector(e, lods, 4, 0, 0);
        let active = if mode == 3 { 0 } else { 2 };
        let (_, entries) = vector(e, lods + 24, 4, active, 2);
        for (index, normal) in [0x3f80_0000, 0xbf80_0000].into_iter().enumerate() {
            let leaf = e.mem.alloc(0x4c);
            e.mem.set_u32(leaf + 0x14, 0xff70_5030);
            e.mem.set_u8(leaf + 0x18, 123);
            words(e, leaf + 4, &[0x3e80_0000, 0xbeaa_aaab, 0]);
            words(e, leaf + 0x1c, &[normal, 0, 0]);
            e.mem
                .set_u32(entries + 4 * u32::try_from(index).unwrap(), leaf);
        }
        if mode >= 5 {
            for (i, kind, direction, coeffs) in [
                (0, 0u32, [0x3f80_0000, 0, 0], [0, 0, 0]),
                (2, 0x3f80_0000, [0x4000_0000, 0x3f80_0000, 0], [0, 0, 0]),
                (
                    7,
                    0x3f80_0000,
                    [0xbf80_0000, 0, 0],
                    [0x3eaa_aaab, 0x3f00_c9f3, 0x3f57_354a],
                ),
            ] {
                let light = 0x011a_d168 + 64 * i;
                e.mem.set_u8(0x011f_8d50 + i, 1);
                let mut direction = direction;
                if mode == 10 && i == 7 {
                    direction[0] = 0x7f80_4321;
                }
                words(e, light, &direction);
                words(e, light + 0x0c, &[0x3dcc_cccd, 0x3eaa_aaab, 0x3f57_354a]);
                words(e, light + 0x18, &[0x3eaa_aaab, 0x3f00_c9f3, 0x3f57_354a]);
                words(e, light + 0x30, &[kind, coeffs[0], coeffs[1], coeffs[2]]);
            }
        }
        if mode == 9 {
            // This diffuse product stores 0x007629c8 under 0x007f and 0x007629c9 under 0x027f.
            e.mem.set_u32(lighting + 0x48, 0x0082_9584);
            e.mem.set_u32(0x011a_d168 + 0x18, 0x3f67_a661);
            e.mem.set_u32(0x011a_d168 + 0x0c, 0);
            e.mem.set_u32(lighting + 0x60, 0);
            e.mem.set_u8(0x011f_8d50 + 2, 0);
            e.mem.set_u8(0x011f_8d50 + 7, 0);
        }
        vec![
            lighting,
            e.mem.alloc(12),
            lods,
            if mode == 2 { 0 } else { 2 },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_chunk() {
    Diff::new(entry!(
        0x00b2_a940,
        lightingengine::parse(Ptr<lightingengine::CLightingEngine>, Ptr<file_access::FileAccess>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .max_cases(32)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, c| {
        world(e);
        malformed(e);
        let bits = c.f32(1).to_bits();
        let mut values = Vec::new();
        if c.word(0) == 1 {
            for tag in 8002..=8009 {
                values.push(tag);
                let count = if [8003, 8005, 8009].contains(&tag) {
                    13
                } else {
                    1
                };
                values.extend((0..count).map(|field| bits ^ ((tag - 8002) << 16) ^ field));
            }
        }
        values.push(8001);
        let this = e.mem.alloc(0xb0);
        e.mem.write(this, &[0x6b; 0xb0]);
        vec![this, word_file(e, &values)]
    })
    .expect_stops(|c| c.word(0) == 0)
    .run()
    .assert_same();
}

const TEXTURE: u32 = 84;

#[test]
fn leaf_table_allocations() {
    Diff::new(entry!(
        0x00b3_cf40,
        leafinfo::init_tables(Ptr<leafinfo::SIdvLeafInfo>, i32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .family(&crt::CRT)
    .inputs(&[
        Input::Of(&[0, 1, 2, u32::MAX]),
        Input::Of(&[0, 1, 2, u32::MAX]),
        Input::Of(&[0, 1, 2, u32::MAX]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(ALLOCATE, |e, a| {
            if a[1] == u32::MAX {
                e.mem.set_u32(LOG + 8, e.mem.u32(LOG + 8) + 1);
                return e.mem.alloc(4).into_ret();
            }
            e.mem.alloc(a[1].max(1)).into_ret()
        });
        e.register(0x00aa_7830, |_, _| Ret::default());
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this + 0x40, c.word(0));
        e.mem.set_u32(this + 0x44, c.word(1));
        vec![this, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn leaf_texture_constructor() {
    Diff::new(entry!(
        0x00b3_d720,
        leafinfo::construct_texture(
            Ptr<leafinfo::SIdvLeafTexture>,
        ) -> Ptr<leafinfo::SIdvLeafTexture>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(0x0103_0ff0, c.f32(0).to_bits());
        vec![object(e, TEXTURE, &[0xdead_beef; 21])]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_leaf_textures() {
    Diff::new(entry!(
        0x00b3_d910,
        leafinfo::resize_textures(Ptr, u32, leafinfo::LeafTextureArg)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(FILE_TOKENS)])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(24);
        let (_, first) = vector(e, this, TEXTURE, c.word(0), c.word(0));
        for i in 0..c.word(0) {
            words(
                e,
                first + i * TEXTURE + 0x14,
                &[0, 0x6b616f, 0, 0, 0, 3, 15],
            );
        }
        if c.word(0) == 3 {
            e.mem.set_u32(this + 0x10, first - TEXTURE);
            invalid_parameter_fixture::install_invalid_parameter(e, |_, _| {
                panic!("reversed string-vector range")
            });
        }
        let mut args = vec![this, c.word(1)];
        let mut texture = [0; 21];
        texture[1] = 0x3f80_0000;
        texture[11] = 15;
        args.extend(texture);
        args
    })
    .expect_stops(|c| c.word(0) == 3)
    .run()
    .assert_same();
}

#[test]
fn leaf_chunks() {
    Diff::new(entry!(
        0x00b3_d1b0,
        leafinfo::parse(Ptr<leafinfo::SIdvLeafInfo>, Ptr<file_access::FileAccess>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .strings()
    .family(&crt::CRT)
    .max_cases(32)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
    .setup(|e, c| {
        world(e);
        malformed(e);
        let mode = c.word(0);
        let value = c.f32(1).to_bits();
        let mut bytes = Vec::new();
        if mode == 0 {
            for tag in 0xbb8..=0xbc2 {
                append_word(&mut bytes, tag);
                if [0xbbb, 0xbbe, 0xbc1].contains(&tag) {
                    bytes.push(u8::from(tag != 0xbbe));
                } else {
                    append_word(&mut bytes, value ^ ((tag - 0xbb8) << 12));
                }
            }
        }
        if mode != 2 {
            let count = u32::from(mode != 1);
            for word in [0x3f1, 0, count] {
                append_word(&mut bytes, word);
            }
            if count != 0 {
                append_word(&mut bytes, 0);
                if mode == 3 {
                    append_word(&mut bytes, 0xffff);
                } else {
                    for tag in 0xfa0..=0xfa7 {
                        append_word(&mut bytes, tag);
                        match tag {
                            0xfa0 => bytes.push(1),
                            0xfa3 => {
                                append_word(&mut bytes, 8);
                                bytes.extend_from_slice(b"tree/oak");
                            }
                            0xfa1 | 0xfa4..=0xfa6 => {
                                for word in [
                                    value ^ ((tag - 0xfa0) << 12),
                                    0x8000_0001 + tag,
                                    0x3f00_0001 + tag,
                                ] {
                                    append_word(&mut bytes, word);
                                }
                            }
                            _ => append_word(&mut bytes, value ^ ((tag - 0xfa0) << 12)),
                        }
                    }
                }
                append_word(&mut bytes, 0x3f0);
            }
            append_word(&mut bytes, 0x3f2);
        }
        append_word(&mut bytes, 0x3ed);
        let this = e.mem.alloc(0x58);
        e.mem.write(this, &[0x6b; 0x10]);
        vector(e, this + 0x10, TEXTURE, 0, 0);
        vec![
            this,
            file(e, &bytes, u32::try_from(bytes.len()).unwrap(), 0),
        ]
    })
    .expect_stops(|c| c.word(0) >= 2)
    .run()
    .assert_same();
}
