//! Differential tests of the speedtree-002 batch: the SpeedTree units `camera`, `fileaccess`,
//! `leafinfo`, `leaflod`, `lightingengine`, `projectedshadow`, `billboardleaf` and `branchinfo`, and
//! the `run_*` files `run_00b0d5d0`, `run_00b0d7a0`, `run_00b0dae0`, `run_00b0dce0`, `run_00b0e1a0`,
//! `run_00b156b0`, `run_00b169c0`, `run_00b1e3e0`, `run_00b1e750`, `run_00b1e970`, `run_00b1eb00` and
//! `run_00b1f590`, each against its translation.
//!
//! The family runs on the main and the other threads ([`speedtree::SPEEDTREE`] is
//! `Threads::Both`), so every comparison runs under both control words unless a test says which.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::speedtree::run_00b0eca0::StlVector;
use engine_typed::speedtree::{
    self, billboardleaf, branchinfo, camera, fileaccess, leafinfo, leaflod, lightingengine,
    projectedshadow, run_00b0_units, run_00b1_units,
};
use engine_typed::{crt, forms};

// ============================================================================
// Shared world
// ============================================================================

/// The CRT's invalid-parameter handler, the string's character append and
/// `std::string::npos`; the tables page holds the constants.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const STRING_APPEND_CHARS: u32 = 0x00aa_deb0;
const STRING_NPOS: u32 = 0x0101_73f0;

/// Calls inlined by the Forms family's string tidy and assign.
const FORMS_IN_PLACE: [u32; 10] = [
    0x0044_a7b0,
    0x0044_a7d0,
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0068_15c0,
    0x0082_5c00, // string length
    0x0044_a8d0, // grow
];

/// Maps the constant range, writes `npos` and installs doubles for the invalid-parameter
/// report and the character append (which appends nothing, so both sides see the same string).
fn init_world(e: &mut Engine) {
    e.map(0x0100_0000, 0x0020_0000);
    e.mem.set_u32(STRING_NPOS, u32::MAX);
    e.register(INVALID_PARAMETER, |_, _| Ret::default());
    e.register(STRING_APPEND_CHARS, |_, _| Ret::default());
}

/// A `CTreeFileAccess` over `bytes`, the cursor at `index`.
fn tree_file(e: &mut Engine, bytes: &[u8], index: u32) -> u32 {
    let file = e.mem.alloc(0x18);
    let memory = e.mem.alloc(bytes.len().max(1) as u32 + 16);
    e.mem.write(memory, bytes);
    e.mem.set_u32(file, index);
    e.mem.set_u32(file + 0x10, memory);
    e.mem.set_u32(file + 0x14, memory + bytes.len() as u32);
    file
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn push_word(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

// ============================================================================
// camera (1 function)
// ============================================================================

#[test]
fn cidv_camera_assign_matches() {
    Diff::new(entry!(
        0x00b3_f0c0,
        camera::cidv_camera_assign(
            Ptr<camera::CIdvCamera>,
            Ptr<camera::CIdvCamera>,
        ) -> Ptr<camera::CIdvCamera>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x1111_0000);
        e.mem.set_u32(other, 0x2222_0000);
        let seed = case.word(0).wrapping_mul(0x0101_0101);
        for offset in [4u32, 8, 0xc] {
            e.mem.set_u32(this + offset, seed ^ offset);
            e.mem
                .set_u32(other + offset, seed.wrapping_add(offset).rotate_left(8));
        }
        // The last case copies onto itself.
        let second = if case.word(1) == 0 { this } else { other };
        vec![this, second]
    })
    .run()
    .assert_same();
}

// ============================================================================
// fileaccess (5 functions)
// ============================================================================

#[test]
fn c_tree_file_access_parse_float_matches() {
    Diff::new(entry!(
        0x00b3_ed20,
        fileaccess::c_tree_file_access_parse_float(Ptr<fileaccess::CTreeFileAccess>) -> f32
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 4, 12])])
    .setup(|e, case| {
        init_world(e);
        // A normal float, a signalling NaN (quieted by the x87 load) and a negative.
        let bytes = words(&[0x3f80_0000, 0x7f80_0001, 0xc040_0000]);
        vec![tree_file(e, &bytes, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn c_tree_file_access_parse_int_matches() {
    Diff::new(entry!(
        0x00b3_ed80,
        fileaccess::c_tree_file_access_parse_int(Ptr<fileaccess::CTreeFileAccess>) -> i32
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 4, 12])])
    .setup(|e, case| {
        init_world(e);
        let bytes = words(&[7, 0x8000_0001, 0xffff_fffe]);
        vec![tree_file(e, &bytes, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b3ede0_matches() {
    Diff::new(entry!(
        0x00b3_ede0,
        fileaccess::fn_00b3ede0(Ptr<fileaccess::CTreeFileAccess>) -> i32
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 4, 12])])
    .setup(|e, case| {
        init_world(e);
        let bytes = words(&[7, 8, 9, 10]);
        vec![tree_file(e, &bytes, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn c_tree_file_access_parse_vector3_matches() {
    Diff::new(entry!(
        0x00b3_ef80,
        fileaccess::c_tree_file_access_parse_vector3(Ptr<fileaccess::CTreeFileAccess>, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 4]), Input::Word])
    .setup(|e, case| {
        init_world(e);
        let bytes = words(&[0x3f80_0000, 0x7f80_0001, 0xc040_0000]);
        let file = tree_file(e, &bytes, case.word(0));
        let out = e.mem.alloc(12);
        e.mem
            .write(out, &words(&[case.word(1), case.word(1), case.word(1)]));
        vec![file, out]
    })
    .run()
    .assert_same();
}

#[test]
fn c_tree_file_access_parse_string_matches() {
    Diff::new(entry!(
        0x00b3_ee40,
        fileaccess::c_tree_file_access_parse_string(Ptr<fileaccess::CTreeFileAccess>, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        init_world(e);
        // The count first, then the bytes: 0, three over "abc", five over the same (running out),
        // and a negative count (nothing).
        let mut bytes = match case.word(0) {
            0 => words(&[0]),
            1 | 2 | 3 => words(&[if case.word(0) == 2 { 5 } else { 3 }]),
            _ => words(&[0xffff_ffff]),
        };
        if case.word(0) != 0 && case.word(0) != 4 {
            bytes.extend_from_slice(b"abc");
        }
        let file = tree_file(e, &bytes, 0);
        let out = e.mem.alloc(0x1c);
        e.mem.write(out, &[0u8; 0x1c]);
        vec![file, out]
    })
    .run()
    .assert_same();
}

// ============================================================================
// run_00b0_units (17 functions)
// ============================================================================

const DEALLOCATE: u32 = 0x00aa_4060;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const CHAR_ALLOCATE: u32 = 0x0065_fa30;
const PROXY_ALLOCATE: u32 = 0x0044_d670;
const COPY_WORDS: u32 = 0x00b4_2e50;
/// The proxy word every test vector carries at `+0`.
const PROXY: u32 = 0x5000_0001;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Doubles for the allocator and CRT helpers the vector code calls by address.
fn init_vectors(e: &mut Engine) {
    e.register(INVALID_PARAMETER, |_, _| Ret::default());
    e.register(DEALLOCATE, |_, _| Ret::default());
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(CHAR_ALLOCATE, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(COPY_WORDS, |e, a| {
        if a[1] > a[0] {
            let data = e.mem.bytes(a[0], a[1] - a[0]);
            e.mem.write(a[2], &data);
        }
        ret(a[2])
    });
    e.register(MEMMOVE_S, |e, a| {
        if a[1] != 0 {
            let data = e.mem.bytes(a[2], a[1]);
            e.mem.write(a[0], &data);
        }
        Ret::default()
    });
    e.register(PROXY_ALLOCATE, |e, _| {
        let block = e.mem.alloc(4);
        ret(block)
    });
    e.register(0x00fd_f094, |_, _| ret(0));
}

/// A vector of `size`-byte elements at `values`, with `capacity` elements of storage.
fn vector(e: &mut Engine, size: u32, values: &[u32], capacity: u32) -> (u32, u32) {
    let at = e.mem.alloc(0x18);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    if capacity == 0 {
        return (at, 0);
    }
    let data = e.mem.alloc(size * capacity);
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(data + size * i as u32, *value);
    }
    e.mem.set_u32(at + 0x0c, data);
    e.mem.set_u32(at + 0x10, data + size * values.len() as u32);
    e.mem.set_u32(at + 0x14, data + size * capacity);
    (at, data)
}

/// A vector with no storage at all.
fn empty_vector(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(0x18);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    at
}

#[test]
fn fn_00b0d5d0_matches() {
    Diff::new(entry!(0x00b0_d5d0, run_00b0_units::fn_00b0d5d0(Ptr) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let block = e.mem.alloc(0x70);
            e.mem
                .set_u32(block + 0x68, case.word(0).wrapping_mul(0x9e37_79b9));
            vec![block]
        })
        .run()
        .assert_same();
}

fn flag_world(e: &mut Engine, case: &Case) {
    e.map(0x011f_8000, 0x1000);
    e.mem.set_u32(0x011f_8b79, case.word(0));
}

#[test]
fn texture_flag_getter_and_setter_match() {
    Diff::new(entry!(0x00b0_d7a0, run_00b0_units::fn_00b0d7a0() -> u8))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            flag_world(e, case);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_d7b0, run_00b0_units::fn_00b0d7b0(u8)))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            flag_world(e, case);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00b0e1a0_matches() {
    Diff::new(entry!(0x00b0_e1a0, run_00b0_units::fn_00b0e1a0(Ptr)))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            init_vectors(e);
            let object = e.mem.alloc(4);
            e.mem
                .set_u32(object, if case.word(0) == 0 { 0 } else { 0x3333 });
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn tidy_int_and_struct_vectors_match() {
    Diff::new(entry!(
        0x00b0_e7f0,
        run_00b0_units::fn_00b0e7f0(Ptr<StlVector>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_vectors(e);
        let v = if case.word(0) == 1 {
            vector(e, 4, &[1, 2], 2).0
        } else {
            empty_vector(e)
        };
        vec![v]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b0_ea80,
        run_00b0_units::fn_00b0ea80(Ptr<StlVector>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_vectors(e);
        let v = if case.word(0) == 1 {
            vector(e, 0x1c, &[1, 2], 2).0
        } else {
            empty_vector(e)
        };
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b0dce0_matches() {
    Diff::new(entry!(
        0x00b0_dce0,
        run_00b0_units::fn_00b0dce0(Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_vectors(e);
        if case.word(0) == 0 {
            e.register(PROXY_ALLOCATE, |_, _| Ret::default());
        }
        let v = e.mem.alloc(0x18);
        e.mem.set_u32(v + 0x0c, 0x1111);
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b0ddc0_matches() {
    Diff::new(entry!(
        0x00b0_ddc0,
        run_00b0_units::fn_00b0ddc0(Ptr<StlVector>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_vectors(e);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 0x1234_5678);
        let v = match case.word(0) {
            0 => vector(e, 4, &[1, 2], 4).0,
            1 => vector(e, 4, &[1, 2, 3, 4], 4).0,
            _ => empty_vector(e),
        };
        vec![v, value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b0df00_matches() {
    Diff::new(entry!(
        0x00b0_df00,
        run_00b0_units::fn_00b0df00(Ptr<StlVector>, Ptr, u32, u32) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_vectors(e);
        let (v, data) = vector(e, 4, &[10, 20, 30, 40], 4);
        let out = e.mem.alloc(8);
        let position = match case.word(0) {
            0 => data + 4,
            1 => data + 16,
            _ => data + 24,
        };
        vec![v, out, 0, position]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b0e200_matches() {
    Diff::new(entry!(
        0x00b0_e200,
        run_00b0_units::fn_00b0e200(Ptr<StlVector>, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_vectors(e);
        let (v, _) = vector(e, 1, &[1, 2, 3, 4], 8);
        let new_size = match case.word(0) {
            0 => 7,
            1 => 4,
            _ => 2,
        };
        vec![v, new_size, 0x5a]
    })
    .run()
    .assert_same();
}

/// One single-element vector insert, over a vector with room, an empty vector, a foreign proxy
/// and a vector without storage.
fn insert_one_world(e: &mut Engine, case: &Case, size: u32) -> Vec<u32> {
    init_vectors(e);
    let value = e.mem.alloc(size);
    for word in 0..size / 4 {
        e.mem.set_u32(value + 4 * word, 0x100 + word);
    }
    let out = e.mem.alloc(8);
    let v = match case.word(0) {
        0 => vector(e, size, &[1, 2], 8).0,
        1 => vector(e, size, &[], 8).0,
        2 => vector(e, size, &[1, 2], 8).0,
        _ => empty_vector(e),
    };
    let first = e.mem.u32(v + 0x0c);
    let own = e.mem.u32(v);
    let proxy = if case.word(0) == 2 {
        own.wrapping_add(4)
    } else {
        own
    };
    let position = if case.word(0) == 1 || case.word(0) == 3 {
        first
    } else {
        first.wrapping_add(size)
    };
    vec![v, out, proxy, position, value]
}

#[test]
fn fn_00b0e3e0_matches() {
    Diff::new(entry!(
        0x00b0_e3e0,
        run_00b0_units::fn_00b0e3e0(Ptr<StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| insert_one_world(e, case, 1))
    .run()
    .assert_same();
}

#[test]
fn fn_00b0e600_matches() {
    Diff::new(entry!(
        0x00b0_e600,
        run_00b0_units::fn_00b0e600(Ptr<StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| insert_one_world(e, case, 4))
    .run()
    .assert_same();
}

#[test]
fn fn_00b0e880_matches() {
    Diff::new(entry!(
        0x00b0_e880,
        run_00b0_units::fn_00b0e880(Ptr<StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| insert_one_world(e, case, 0x1c))
    .run()
    .assert_same();
}

#[test]
fn fn_00b0e510_matches() {
    Diff::new(entry!(
        0x00b0_e510,
        run_00b0_units::fn_00b0e510(Ptr<StlVector>, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_vectors(e);
        let (v, data) = vector(e, 1, &[], 8);
        e.mem.write(data, b"ABCDEF");
        let out = e.mem.alloc(8);
        let (first, last) = match case.word(0) {
            0 => (data + 1, data + 4),
            1 => (data + 2, data + 2),
            _ => (data + 9, data),
        };
        vec![v, out, 0, first, 0, last]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b0dae0_matches() {
    Diff::new(entry!(0x00b0_dae0, run_00b0_units::fn_00b0dae0(Ptr, Ptr)))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            init_vectors(e);
            let value = e.mem.alloc(4);
            e.mem.set_u8(value, 0xab);
            let v = match case.word(0) {
                0 => vector(e, 1, &[], 4).0,
                1 => vector(e, 1, &[1, 2], 4).0,
                2 => vector(e, 1, &[1, 2, 3, 4], 4).0,
                _ => empty_vector(e),
            };
            vec![v, value]
        })
        .run()
        .assert_same();
}

/// One storage set-up, over a count of 0, a small count and a larger one.
fn buy_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    init_vectors(e);
    let v = e.mem.alloc(0x18);
    for offset in [0x0c, 0x10, 0x14] {
        e.mem.set_u32(v + offset, 0x99);
    }
    vec![v, case.word(0)]
}

#[test]
fn fn_00b0e730_matches() {
    Diff::new(entry!(
        0x00b0_e730,
        run_00b0_units::fn_00b0e730(Ptr<StlVector>, u32) -> bool
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 3, 0x100])])
    .setup(buy_world)
    .run()
    .assert_same();
}

#[test]
fn fn_00b0e9c0_matches() {
    Diff::new(entry!(
        0x00b0_e9c0,
        run_00b0_units::fn_00b0e9c0(Ptr<StlVector>, u32) -> bool
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 3, 0x100])])
    .setup(buy_world)
    .run()
    .assert_same();
}

// ============================================================================
// leaflod (1 function)
// ============================================================================

#[test]
fn fn_00b429d0_matches() {
    Diff::new(entry!(0x00b4_29d0, leaflod::fn_00b429d0(Ptr)))
        .family(&speedtree::SPEEDTREE)
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .ignore_calls(&[
            0x0068_15c0, // empty allocator constructor
            0x0044_a7b0,
            0x0044_a7d0, // empty string proxy constructors
            0x0082_5c00, // string length
            0x0044_a880,
            0x0044_a8c0, // string length and terminator stores
            0x0044_a970,
            0x0044_a9d0,
            0x0044_ab90, // data, max size, and overlap checks
            0x0065_f7f0, // allocator max size
            0x0044_a8d0, // grow
        ])
        .expect_stops(|_| true)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x010a_5000, 0x1000);
            e.mem.write(0x010a_5950, b"vector<bool> too long\0");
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
            e.register(0x00ec_7894, |_, _| panic!("cxx throw"));
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

// ============================================================================
// leafinfo (4 functions)
// ============================================================================

#[test]
fn fn_00b3d720_matches() {
    Diff::new(entry!(
        0x00b3_d720,
        leafinfo::fn_00b3d720(Ptr<leafinfo::SIdvLeafTexture>) -> Ptr<leafinfo::SIdvLeafTexture>
    ))
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .ignore_calls(&FORMS_IN_PLACE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.map(0x0100_0000, 0x0020_0000);
        e.mem.set_u32(0x0103_0ff0, 0.8f32.to_bits());
        e.mem.set_u32(0x0101_df44, 0.2f32.to_bits());
        e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
        e.mem.set_u32(0x010a_587c, 0.125f32.to_bits());
        e.mem.set_u32(0x0101_7b78, 10.0f32.to_bits());
        let texture = e.mem.alloc(0x54);
        for offset in (0..0x54).step_by(4) {
            e.mem.set_u32(texture + offset, 0xdead_beef ^ offset);
        }
        // A string with an allocated buffer: the unbuilt tidy leaves it alone.
        if case.word(0) == 1 {
            e.mem.set_u32(texture + 0x18, 0x0101_0101);
            e.mem.set_u32(texture + 0x14, 0x1234_5678);
        }
        vec![texture]
    })
    .run()
    .assert_same();
}

#[test]
fn sidv_leaf_info_init_tables_matches() {
    Diff::new(entry!(
        0x00b3_cf40,
        leafinfo::sidv_leaf_info_init_tables(Ptr<leafinfo::SIdvLeafInfo>, i32)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        e.map(0x0100_0000, 0x0020_0000);
        e.map(0x011f_8000, 0x1000);
        // The generator is already seeded: the constructor does nothing.
        e.mem.set_u8(0x011f_8eb8, 1);
        e.mem.set_u32(0x0102_2958, 10000.0f32.to_bits());
        e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(1))));
        e.register(0x00aa_7830, |_, _| Ret::default());
        let info = e.mem.alloc(0x58);
        e.mem.set_u32(info + 0x40, case.word(0)); // rocking groups
        e.mem.set_u32(info + 0x44, 2); // leaf LOD levels
        vec![info, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sidv_leaf_info_parse_matches() {
    Diff::new(entry!(
        0x00b3_d1b0,
        leafinfo::sidv_leaf_info_parse(
            Ptr<leafinfo::SIdvLeafInfo>,
            Ptr<fileaccess::CTreeFileAccess>,
        )
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let info = e.mem.alloc(0x58);
        let mut bytes = if case.word(0) == 0 {
            words(&[0xbb8, 0x3f80_0000, 0x3ed])
        } else {
            words(&[0xbbf, 0x4000_0000, 0xbb9, 7, 0x3ed])
        };
        bytes.extend_from_slice(&[0u8; 8]);
        let file = tree_file(e, &bytes, 0);
        vec![info, file]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_vector_resize_matches() {
    let mut inputs = vec![Input::Of(&[0, 1, 2])];
    inputs.extend(std::iter::repeat_n(Input::Of(&[0x1111_1111]), 21));
    Diff::new(entry!(
        0x00b3_d910,
        leafinfo::texture_vector_resize(Ptr, u32, leafinfo::LeafTextureArg)
    ))
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .ignore_calls(&FORMS_IN_PLACE)
    .inputs(&inputs)
    .setup(|e, case| {
        let vector = e.mem.alloc(0x18);
        let data = e.mem.alloc(0x54 * 4);
        e.mem.set_u32(vector, 0x7000_0001);
        e.mem.set_u32(vector + 0x0c, data);
        e.mem.set_u32(vector + 0x10, data + 0x54 * 2);
        e.mem.set_u32(vector + 0x14, data + 0x54 * 4);
        e.register(0x00b3_dbd0, |_, _| Ret::default());
        e.register(0x00b3_e390, |_, _| Ret::default());
        e.register(0x00b2_e250, |_, _| Ret::default());
        let new_size = match case.word(0) {
            0 => 4, // grows
            1 => 2, // the same
            _ => 1, // shrinks
        };
        let mut result = vec![vector, new_size];
        for word in 0..21u32 {
            result.push(match word {
                10 => 0,      // the string's length
                11 => 0x000f, // its inline reserve
                _ => 0x1000 + word,
            });
        }
        result
    })
    .run()
    .assert_same();
}

// ============================================================================
// lightingengine (3 functions)
// ============================================================================

#[test]
fn fn_00b2a1c0_matches() {
    Diff::new(entry!(0x00b2_a1c0, lightingengine::fn_00b2a1c0(Ptr, Ptr) -> Ptr))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let this = e.mem.alloc(12);
            let other = e.mem.alloc(12);
            let first = [
                [0x3f80_0000u32, 0x4000_0000, 0xbf00_0000],
                [0x7f80_0001, 0x0000_0001, 0x8000_0000],
                [0xffff_ffff, 0x7fc0_1234, 0x0000_0000],
            ][case.word(0) as usize];
            let second = [
                [0x4000_0000u32, 0x3f00_0000, 0x0000_0000],
                [0x7f80_0001, 0xbf80_0000, 0x0000_0000],
                [0x3f80_0000, 0x0000_0000, 0x7f80_0002],
            ][case.word(1) as usize];
            for axis in 0..3u32 {
                e.mem.set_u32(this + 4 * axis, first[axis as usize]);
                e.mem.set_u32(other + 4 * axis, second[axis as usize]);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn c_lighting_engine_parse_matches() {
    Diff::new(entry!(
        0x00b2_a940,
        lightingengine::c_lighting_engine_parse(Ptr<lightingengine::CLightingEngine>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let lighting = e.mem.alloc(0xB0);
        for offset in (0..0xB0).step_by(4) {
            e.mem.set_u32(lighting + offset, 0xdead_0000 + offset);
        }
        let mut bytes = match case.word(0) {
            0 => words(&[8002, 5, 8001]),
            1 => words(&[8004, 6, 8006, 0x3f40_0000, 8007, 3, 8008, 9, 8001]),
            _ => {
                let mut bytes = words(&[8003]);
                for value in 1..=13u32 {
                    bytes.extend(words(&[0x3f80_0000 + value]));
                }
                bytes.extend(words(&[8009]));
                for value in 1..=13u32 {
                    bytes.extend(words(&[0x4000_0000 + value]));
                }
                bytes.extend(words(&[8001]));
                bytes
            }
        };
        bytes.extend_from_slice(&[0u8; 8]);
        let file = tree_file(e, &bytes, 0);
        vec![lighting, file]
    })
    .run()
    .assert_same();
}

#[test]
fn c_lighting_engine_compute_leaf_static_lighting_matches() {
    Diff::new(entry!(
        0x00b2_a210,
        lightingengine::c_lighting_engine_compute_leaf_static_lighting(
            Ptr<lightingengine::CLightingEngine>,
            u32,
            u32,
            i32,
        )
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let lighting = e.mem.alloc(0xB0);
        let (method, style) = match case.word(0) {
            0 => (0, 3),
            1 => (1, 0),
            _ => (1, 3),
        };
        e.mem.set_u32(lighting + 0x38, method);
        e.mem.set_u32(lighting + 0x74, style);
        let centre = e.mem.alloc(12);
        let lists = e.mem.alloc(0x18);
        vec![lighting, centre, lists, 0]
    })
    .run()
    .assert_same();
}

// ============================================================================
// projectedshadow (3 functions)
// ============================================================================

/// Three floats at `at`.
fn put_floats(e: &mut Engine, at: u32, values: [f32; 3]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *value);
    }
}

#[test]
fn c_projected_shadow_closest_point_matches() {
    Diff::new(entry!(
        0x00b3_ec40,
        projectedshadow::c_projected_shadow_closest_point(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .goes_by_address(&[0x00ec_6054])
    .setup(|e, case| {
        e.register(0x00ec_6054, |_, a| Ret {
            st0: f64::take(a, &mut 0).sqrt(),
            ..Ret::default()
        });
        let out = e.mem.alloc(12);
        let a = e.mem.alloc(12);
        let b = e.mem.alloc(12);
        let p = e.mem.alloc(12);
        match case.word(0) {
            0 => {
                put_floats(e, a, [0.0, 0.0, 0.0]);
                put_floats(e, b, [2.0, 0.0, 0.0]);
                put_floats(e, p, [1.0, 5.0, 0.0]);
            }
            1 => {
                put_floats(e, a, [1.0, 2.0, 3.0]);
                put_floats(e, b, [4.0, 6.0, 9.0]);
                put_floats(e, p, [-1.0, 0.5, 2.0]);
            }
            2 => {
                // Equal end points: the first point is copied.
                put_floats(e, a, [1.5, -0.0, 7.0]);
                put_floats(e, b, [1.5, 0.0, 7.0]);
                put_floats(e, p, [9.0, 9.0, 9.0]);
            }
            _ => {
                // Two coordinates equal, the third not: the line path runs.
                put_floats(e, a, [1.0, 2.0, 3.0]);
                put_floats(e, b, [1.0, 2.0, 4.0]);
                put_floats(e, p, [1.0, 1.0, 1.0]);
            }
        }
        vec![0, out, a, b, p]
    })
    .run()
    .assert_same();
}

#[test]
fn c_projected_shadow_compute_tex_coords_matches() {
    Diff::new(entry!(
        0x00b3_ea10,
        projectedshadow::c_projected_shadow_compute_tex_coords(Ptr, Ptr, u32, u32, u32, f32, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::F32,
        Input::Flag,
    ])
    .goes_by_address(&[0x00ec_6054])
    .setup(|e, case| {
        e.map(0x011f_8000, 0x1000);
        e.register(0x00ec_6054, |_, a| Ret {
            st0: f64::take(a, &mut 0).sqrt(),
            ..Ret::default()
        });
        // The shadow's three axes: the identity.
        let shadow = e.mem.alloc(0x40);
        put_floats(e, shadow, [1.0, 0.0, 0.0]);
        put_floats(e, shadow + 0x0c, [0.0, 1.0, 0.0]);
        put_floats(e, shadow + 0x18, [0.0, 0.0, 1.0]);
        // Two vertex coordinates.
        let geometry = e.mem.alloc(0x190);
        let coords = e.mem.alloc(24);
        put_floats(e, coords, [1.0, 0.0, 0.0]);
        put_floats(e, coords + 12, [-2.0, 2.0, 5.0]);
        e.mem.set_u32(geometry + 0x88 + 0x0c, coords);
        e.mem.set_u32(geometry + 0x88 + 0x10, coords + 24);
        e.mem.set_u32(geometry + 0x88 + 0x14, coords + 24);
        e.register_double(0x00b3_0f80, move |_, a| ret(coords + 12 * a[1]));
        e.register(0x00b0_4d40, |e, a| {
            let mut sum = 0.0f64;
            for axis in 0..3 {
                let d =
                    f64::from(e.mem.f32(a[0] + 4 * axis)) - f64::from(e.mem.f32(a[1] + 4 * axis));
                sum += d * d;
            }
            Ret {
                st0: sum.sqrt(),
                ..Ret::default()
            }
        });
        // The second texture coordinate vector: proxy and 8 elements of storage.
        let vector = geometry + 0x148;
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, vector);
        e.mem.set_u32(vector, proxy);
        let storage = e.mem.alloc(16);
        e.mem.set_u32(vector + 0x0c, storage);
        e.mem.set_u32(vector + 0x10, storage);
        e.mem.set_u32(vector + 0x14, storage + 16);
        let rectangle = if case.word(6) == 1 {
            let block = e.mem.alloc(0x18);
            for (i, value) in [10.0f32, 30.0, 4.0, 0.0, 0.0, 6.0].iter().enumerate() {
                e.mem.set_f32(block + 4 * i as u32, *value);
            }
            block
        } else {
            0
        };
        let radius = case.f32(5);
        vec![
            shadow,
            geometry,
            0x3f80_0000,
            0xc000_0000,
            0x0000_0000,
            radius.to_bits(),
            rectangle,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn c_projected_shadow_parse_matches() {
    Diff::new(entry!(
        0x00b3_e750,
        projectedshadow::c_projected_shadow_parse(Ptr, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .ignore_calls(&FORMS_IN_PLACE)
    .goes_by_address(&[0x00ec_6130, 0x00ec_6370])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x0101_7000, 0x1000);
        e.mem.set_u32(0x0101_73f0, u32::MAX);
        let shadow = e.mem.alloc(0x40);
        let mut bytes = match case.word(0) {
            0 => words(&[0x4652]),
            1 => {
                let mut bytes = words(&[0x4655, 2]);
                bytes.extend_from_slice(b"ab");
                bytes
            }
            _ => words(&[0x4654]),
        };
        if case.word(0) != 1 {
            for value in [1.5f32, -2.0, 0.25] {
                bytes.extend(words(&[value.to_bits()]));
            }
            bytes.extend(words(&[0x4651]));
        } else {
            bytes.extend(words(&[0x4651]));
        }
        let file = tree_file(e, &bytes, 0);
        vec![shadow, file]
    })
    .run()
    .assert_same();
}

// ============================================================================
// billboardleaf (9 functions)
// ============================================================================

const CAMERA_CONSTRUCTOR: u32 = 0x00b3_f030;
const CAMERA_DESTRUCTOR: u32 = 0x00b3_f0a0;
const COS: u32 = 0x00ec_9f30;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const FTOL: u32 = 0x00ec_62c0;

/// The constants the leaf reads and a truncating `_ftol2_sse`.
fn init_leaf(e: &mut Engine) {
    e.map(0x0100_0000, 0x0020_0000);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.register(FTOL, |_, a| Ret {
        eax: f64::take(a, &mut 0) as i32 as u32,
        ..Ret::default()
    });
}

#[test]
fn billboard_leaf_destructor_and_constructor_match() {
    Diff::new(entry!(
        0x00b3_f070,
        billboardleaf::cbillboard_leaf_scalar_deleting_destructor(
            Ptr<billboardleaf::CBillboardLeaf>,
            u32,
        ) -> Ptr<
            billboardleaf::CBillboardLeaf,
        >
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        e.register(CAMERA_DESTRUCTOR, |_, _| Ret::default());
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x4c);
        vec![this, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_0150,
        billboardleaf::fn_00b40150(
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        e.register(CAMERA_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, 0x1111_1111);
            Ret::default()
        });
        let this = e.mem.alloc(0x4c);
        for offset in (0..0x4c).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef ^ offset);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b402d0_matches() {
    Diff::new(entry!(
        0x00b4_02d0,
        billboardleaf::fn_00b402d0(
            Ptr<billboardleaf::CBillboardLeaf>,
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        let other = e.mem.alloc(0x4c);
        for offset in (0..0x4c).step_by(4) {
            e.mem.set_u32(this + offset, 0xaaaa_0000 ^ offset);
            e.mem
                .set_u32(other + offset, case.word(1).wrapping_add(offset));
        }
        // A signalling NaN wind weight.
        e.mem.set_u32(other + 0x44, 0x7f80_0001);
        let second = if case.word(0) == 0 { this } else { other };
        vec![this, second]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b403a0_matches() {
    Diff::new(entry!(
        0x00b4_03a0,
        billboardleaf::fn_00b403a0(
            Ptr<billboardleaf::CBillboardLeaf>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        e.register(CAMERA_CONSTRUCTOR, |_, _| Ret::default());
        e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
        let original = e.mem.alloc(0x4c);
        for offset in (0..0x4c).step_by(4) {
            e.mem.set_u32(original + offset, 0x1234_0000 + offset);
        }
        vec![original]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_leaf_colour_matches() {
    Diff::new(entry!(
        0x00b4_0430,
        billboardleaf::cbillboard_leaf_get_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        init_leaf(e);
        let this = e.mem.alloc(0x4c);
        e.mem.set_u32(this + 0x14, case.word(0));
        let result = e.mem.alloc(12);
        vec![this, result]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_04c0,
        billboardleaf::cbillboard_leaf_set_color(Ptr<billboardleaf::CBillboardLeaf>, Ptr, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        init_leaf(e);
        let this = e.mem.alloc(0x4c);
        e.mem.set_u8(this + 0x18, 51);
        let color = e.mem.alloc(12);
        for axis in 0..3u32 {
            e.mem
                .set_f32(color + 4 * axis, case.f32(1) * (axis as f32 + 1.0));
        }
        vec![this, color, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cbillboard_leaf_adjust_static_lighting_matches() {
    Diff::new(entry!(
        0x00b4_0210,
        billboardleaf::cbillboard_leaf_adjust_static_lighting(
            Ptr<billboardleaf::CBillboardLeaf>,
            Ptr,
            Ptr,
            f32,
        )
    ))
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x00ec_6054, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
    .inputs(&[Input::Of(&[0, 1]), Input::F32])
    .setup(|e, case| {
        init_leaf(e);
        e.register(COS, |_, a| Ret {
            st0: f64::take(a, &mut 0).cos(),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x4c);
        e.mem.set_u8(this + 0x18, 255);
        e.mem.set_u32(this + 0x14, 0xff40_8020);
        let a = e.mem.alloc(12);
        let b = e.mem.alloc(12);
        for axis in 0..3u32 {
            e.mem
                .set_f32(a + 4 * axis, case.word(0) as f32 + axis as f32);
            e.mem.set_f32(b + 4 * axis, 1.5 - axis as f32);
        }
        vec![this, a, b, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn cbillboard_leaf_parse_matches() {
    Diff::new(entry!(
        0x00b4_05c0,
        billboardleaf::cbillboard_leaf_parse(
            Ptr<fileaccess::CTreeFileAccess>,
        ) -> Ptr<billboardleaf::CBillboardLeaf>
    ))
    .family(&speedtree::SPEEDTREE)
    .family(&forms::FORMS)
    .ignore_calls(&FORMS_IN_PLACE)
    .goes_by_address(&[0x00ec_6130])
    .inputs(&[Input::Of(&[0, 1])])
    .expect_stops(|case| case.word(0) == 1)
    .setup(|e, case| {
        init_leaf(e);
        e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
        e.register(CAMERA_CONSTRUCTOR, |_, _| Ret::default());
        e.register(CXX_THROW_EXCEPTION, |_, _| panic!("cxx throw"));
        let mut bytes = Vec::new();
        if case.word(0) == 0 {
            // The byte fields advance the cursor by one, the word fields by four.
            push_word(&mut bytes, 0x1b5e);
            push_word(&mut bytes, 0x1122_3344);
            // The word reader also skips the next word.
            push_word(&mut bytes, 0);
            push_word(&mut bytes, 0x1b5f);
            bytes.push(3);
            push_word(&mut bytes, 0x1b60);
            bytes.push(0);
            push_word(&mut bytes, 0x1b62);
            for value in [1.0f32, 2.0, 3.0] {
                push_word(&mut bytes, value.to_bits());
            }
            push_word(&mut bytes, 0x1b63);
            bytes.push(0);
            push_word(&mut bytes, 0x1b64);
            bytes.push(0);
            push_word(&mut bytes, 0x1b65);
            push_word(&mut bytes, 0);
            push_word(&mut bytes, 0x1b67);
            for value in [4.0f32, 5.0, 6.0] {
                push_word(&mut bytes, value.to_bits());
            }
            push_word(&mut bytes, 0x1b68);
            push_word(&mut bytes, 0);
            push_word(&mut bytes, 0x1b5d);
        } else {
            // An unknown tag throws.
            push_word(&mut bytes, 0x1b61);
        }
        bytes.extend_from_slice(&[0u8; 8]);
        let file = tree_file(e, &bytes, 0);
        vec![file]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b40800_matches() {
    Diff::new(entry!(
        0x00b4_0800,
        billboardleaf::fn_00b40800(Ptr<fileaccess::CTreeFileAccess>) -> u8
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 2, 3, 4])])
    .setup(|e, case| {
        e.register(INVALID_PARAMETER, |_, _| Ret::default());
        let bytes = [10u8, 20, 30];
        let file = tree_file(e, &bytes, case.word(0));
        vec![file]
    })
    .run()
    .assert_same();
}

// ============================================================================
// branchinfo (12 functions)
// ============================================================================

const SPLINE_CONSTRUCTOR: u32 = 0x00b3_7590;
const VECTOR_FLOAT_TIDY: u32 = 0x00b1_fe80;

/// The branch info's default constants and the doubles of its curve construction.
fn init_branch_info(e: &mut Engine) {
    for page in [0x0101_6000, 0x0101_7000, 0x0101_8000, 0x0101_e000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_7870, 0.3f32.to_bits());
    e.mem.set_u32(0x0101_8f5c, 30.0f32.to_bits());
    e.mem.set_u32(0x0101_7b78, 10.0f32.to_bits());
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
    e.mem.set_u32(0x0101_622c, 0.25f32.to_bits());
    e.mem.set_u32(0x0101_e2bc, 0.1f32.to_bits());
    e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    e.register(SPLINE_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(VECTOR_FLOAT_TIDY, |_, _| Ret::default());
}

#[test]
fn fn_00b3f310_matches() {
    Diff::new(entry!(
        0x00b3_f310,
        branchinfo::fn_00b3f310(Ptr<branchinfo::SIdvBranchInfo>) -> Ptr<branchinfo::SIdvBranchInfo>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_branch_info(e);
        if case.word(0) == 0 {
            e.register(OPERATOR_NEW, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x74);
        for offset in (0..0x74).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef ^ offset);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn sidv_branch_info_destructor_matches() {
    Diff::new(entry!(
        0x00b3_f620,
        branchinfo::sidv_branch_info_destructor(Ptr<branchinfo::SIdvBranchInfo>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_branch_info(e);
        let this = e.mem.alloc(0x74);
        if case.word(0) != 0 {
            // Zeroed splines: their vectors are empty and their proxies null.
            for offset in [0x50u32, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70] {
                if case.word(0) == 2 && offset == 0x54 {
                    continue;
                }
                if case.word(0) == 3 && offset != 0x50 {
                    continue;
                }
                let spline = e.mem.alloc(0x84);
                e.mem.set_u32(this + offset, spline);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn branch_info_setters_match() {
    Diff::new(entry!(
        0x00b3_fc80,
        branchinfo::sidv_branch_info_set_disturbance(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x50))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_fcf0,
        branchinfo::sidv_branch_info_set_gravity(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x54))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_fd60,
        branchinfo::sidv_branch_info_set_flexibility(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x58))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_fdd0,
        branchinfo::sidv_branch_info_set_flexibility_scale(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x5c))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_fe40,
        branchinfo::sidv_branch_info_set_length(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x60))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_feb0,
        branchinfo::sidv_branch_info_set_radius(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x64))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_ff20,
        branchinfo::sidv_branch_info_set_radius_scale(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x68))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_ff90,
        branchinfo::sidv_branch_info_set_start_angle(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x6c))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_0000,
        branchinfo::sidv_branch_info_set_angle_profile(Ptr<branchinfo::SIdvBranchInfo>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| setter_world(e, case, 0x70))
    .run()
    .assert_same();
}

/// The words of one curve setter: the branch info and the new curve, the old one at `offset`.
fn setter_world(e: &mut Engine, case: &Case, offset: u32) -> Vec<u32> {
    init_branch_info(e);
    let this = e.mem.alloc(0x74);
    let old = if case.word(0) == 0 {
        0
    } else {
        let block = e.mem.alloc(0x84);
        e.mem.set_u32(this + offset, block);
        block
    };
    let new = match case.word(0) {
        0 => 0x4000,
        1 => 0x4000,
        2 => old,
        _ => 0,
    };
    vec![this, new]
}

#[test]
fn sidv_branch_info_parse_matches() {
    Diff::new(entry!(
        0x00b3_f8e0,
        branchinfo::sidv_branch_info_parse(Ptr) -> Ptr<branchinfo::SIdvBranchInfo>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        init_branch_info(e);
        let mut bytes = Vec::new();
        if case.word(0) == 0 {
            for word in [
                0x3f8,
                0x1778,
                11,
                0x1779,
                22,
                0x177a,
                0x3f80_0000,
                0x177b,
                0x4000_0000,
            ] {
                push_word(&mut bytes, word);
            }
            // The tile flags are single bytes, so the tags after them are unaligned.
            push_word(&mut bytes, 0x177f);
            bytes.push(1);
            push_word(&mut bytes, 0x1780);
            bytes.push(0);
            push_word(&mut bytes, 0x3f9);
        } else {
            for word in [0x3f8, 0x177e, 0x3f00_0000, 0x3f9] {
                push_word(&mut bytes, word);
            }
        }
        let file = tree_file(e, &bytes, 0);
        vec![file]
    })
    .run()
    .assert_same();
}

// ============================================================================
// run_00b1_units (41 functions)
// ============================================================================

const BUY_0C_ELEMENTS: u32 = 0x00b1_fbe0;
const TIDY_18_ELEMENTS: u32 = 0x00b1_fe80;
const INSERT_0C_ELEMENT: u32 = 0x00b1_fab0;
const ERASE_RANGE: u32 = 0x00b1_ffd0;
const FREE_00401030: u32 = 0x0040_1030;
const ALLOCATE_0038: u32 = 0x00b2_3980;
const ALLOCATE_0018: u32 = 0x00b2_3aa0;
const ADVANCE_WORDS: u32 = 0x00b2_e330;
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const COPY_RANGE: u32 = 0x00b2_48c0;

/// Doubles for the vector helpers the `run_00b1` code calls by address.
fn init_run_00b1(e: &mut Engine) {
    e.register(INVALID_PARAMETER, |_, _| Ret::default());
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(PROXY_ALLOCATE, |e, _| ret(e.mem.alloc(4)));
    e.register(MEMMOVE_S, |e, a| {
        if a[1] != 0 {
            let data = e.mem.bytes(a[2], a[1]);
            e.mem.write(a[0], &data);
        }
        Ret::default()
    });
}

#[test]
fn fn_00b1e3e0_matches() {
    Diff::new(entry!(
        0x00b1_e3e0,
        run_00b1_units::fn_00b1e3e0(Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_run_00b1(e);
        if case.word(0) == 0 {
            e.register(PROXY_ALLOCATE, |_, _| Ret::default());
        }
        e.register(BUY_0C_ELEMENTS, |_, _| Ret::default());
        let v = e.mem.alloc(0x18);
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b1e4c0_matches() {
    Diff::new(entry!(
        0x00b1_e4c0,
        run_00b1_units::fn_00b1e4c0(Ptr<StlVector>, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        e.register(INSERT_0C_ELEMENT, |_, _| Ret::default());
        let value = e.mem.alloc(0x0c);
        for word in 0..3u32 {
            e.mem.set_u32(value + 4 * word, 0x1000 + word);
        }
        let v = match case.word(0) {
            0 => vector(e, 0x0c, &[1, 2], 8).0,
            1 => vector(e, 0x0c, &[1, 2], 2).0,
            _ => empty_vector(e),
        };
        vec![v, value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b1e5d0_matches() {
    Diff::new(entry!(
        0x00b1_e5d0,
        run_00b1_units::fn_00b1e5d0(Ptr<StlVector>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        init_run_00b1(e);
        e.register(TIDY_18_ELEMENTS, |_, _| Ret::default());
        let v = e.mem.alloc(0x18);
        e.mem.set_u32(v, 0x7777);
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b1e750_matches() {
    Diff::new(entry!(0x00b1_e750, run_00b1_units::fn_00b1e750(Ptr)))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            init_run_00b1(e);
            e.register(ERASE_RANGE, |_, _| Ret::default());
            let v = e.mem.alloc(0x18);
            let proxy = e.mem.alloc(4);
            e.mem.set_u32(proxy, v);
            e.mem.set_u32(v, proxy);
            let data = e.mem.alloc(0x30);
            e.mem.set_u32(v + 0x0c, data);
            // A broken vector when the flag is 0: first after last.
            e.mem
                .set_u32(v + 0x10, if case.word(0) == 1 { data + 0x30 } else { data });
            if case.word(0) == 0 {
                e.mem.set_u32(v + 0x0c, data + 8);
            }
            vec![v]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00b1e970_matches() {
    Diff::new(entry!(0x00b1_e970, run_00b1_units::fn_00b1e970(Ptr)))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            init_run_00b1(e);
            let v = e.mem.alloc(0x18);
            if case.word(0) == 1 {
                let data = e.mem.alloc(0x38 * 3);
                e.mem.set_u32(v + 0x0c, data);
                e.mem.set_u32(v + 0x10, data + 0x38 * 2);
                e.mem.set_u32(v + 0x14, data + 0x38 * 3);
            }
            vec![v]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00b1eb00_matches() {
    Diff::new(entry!(
        0x00b1_eb00,
        run_00b1_units::fn_00b1eb00(Ptr<StlVector>, u32) -> bool
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 3, 0x100])])
    .setup(|e, case| {
        init_run_00b1(e);
        e.register(ALLOCATE_0038, |e, a| ret(e.mem.alloc(a[0].max(1))));
        let v = e.mem.alloc(0x18);
        for offset in [0x0c, 0x10, 0x14] {
            e.mem.set_u32(v + offset, 0x99);
        }
        vec![v, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b1ebc0_and_ec70_match() {
    Diff::new(entry!(
        0x00b1_ebc0,
        run_00b1_units::fn_00b1ebc0(Ptr, u32, u32)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let data = e.mem.alloc(0x38 * 2);
        e.mem.set_u32(data, 0x7001);
        e.mem.set_u32(data + 0x38, 0x7002);
        let count = case.word(0);
        vec![0, data, data + 0x38 * count]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_ec70,
        run_00b1_units::fn_00b1ec70(Ptr<StlVector>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        if case.word(0) == 1 {
            let data = e.mem.alloc(0x38 * 3);
            e.mem.set_u32(data, 0x7001);
            e.mem.set_u32(v + 0x0c, data);
            e.mem.set_u32(v + 0x10, data + 0x38);
            e.mem.set_u32(v + 0x14, data + 0x38 * 3);
        }
        vec![v]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b1f590_matches() {
    Diff::new(entry!(0x00b1_f590, run_00b1_units::fn_00b1f590(Ptr, u32) -> bool))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 3, 0x100])])
        .setup(|e, case| {
            init_run_00b1(e);
            e.register(ALLOCATE_0018, |e, a| ret(e.mem.alloc(a[0].max(1))));
            let v = e.mem.alloc(0x18);
            for offset in [0x0c, 0x10, 0x14] {
                e.mem.set_u32(v + offset, 0x99);
            }
            vec![v, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00b156b0_matches() {
    Diff::new(entry!(
        0x00b1_56b0,
        run_00b1_units::fn_00b156b0(Ptr<StlVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        e.register(ADVANCE_WORDS, |e, a| {
            let at = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, at + a[1] * 4);
            Ret::default()
        });
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 42);
        let (v, _) = vector(e, 4, &[1, 2, 3, 4, 5], 8);
        let out = e.mem.alloc(8);
        let first = e.mem.u32(v + 0x0c);
        let position = match case.word(0) {
            0 => first + 8,
            1 => first,
            _ => first,
        };
        vec![v, out, e.mem.u32(v), position, value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b157e0_matches() {
    Diff::new(entry!(
        0x00b1_57e0,
        run_00b1_units::fn_00b157e0(Ptr<StlVector>, u32, u32, u32, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_run_00b1(e);
        let value = e.mem.alloc(0x18);
        for word in 0..6u32 {
            e.mem.set_u32(value + 4 * word, 0x90 + word);
        }
        let (v, data) = match case.word(0) {
            0 => vector(e, 0x18, &[10, 20, 30], 3),          // growth
            1 => vector(e, 0x18, &[10, 20, 30, 40, 50], 10), // room, long tail
            2 => vector(e, 0x18, &[10, 20, 30], 10),         // room, short tail
            _ => vector(e, 0x18, &[], 0),                    // empty
        };
        let position = if case.word(0) == 3 { 0 } else { data + 0x18 };
        vec![v, 0, position, 2, value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b16070_matches() {
    Diff::new(entry!(
        0x00b1_6070,
        run_00b1_units::fn_00b16070(Ptr<StlVector>, u32, u32, u32, Ptr)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_run_00b1(e);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 0x9090);
        let (v, data) = match case.word(0) {
            0 => vector(e, 4, &[10, 20, 30], 3),          // growth
            1 => vector(e, 4, &[10, 20, 30, 40, 50], 10), // room, long tail
            2 => vector(e, 4, &[10, 20, 30], 10),         // room, short tail
            _ => vector(e, 4, &[], 0),                    // empty
        };
        let position = if case.word(0) == 3 { 0 } else { data + 4 };
        vec![v, 0, position, 2, value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b167e0_matches() {
    Diff::new(entry!(
        0x00b1_67e0,
        run_00b1_units::fn_00b167e0(Ptr, u32, u32, Ptr) -> u32
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        init_run_00b1(e);
        let dest = e.mem.alloc(16);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, 0x1234_5678);
        vec![0, dest, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b16830_matches() {
    Diff::new(entry!(
        0x00b1_6830,
        run_00b1_units::fn_00b16830(Ptr, Ptr) -> bool
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, v);
        let this = e.mem.alloc(8);
        let other = e.mem.alloc(8);
        let (this_proxy, this_pos, other_proxy, other_pos) = match case.word(0) {
            0 => (proxy, 0x1000, proxy, 0x1000),
            1 => (proxy, 0x1000, proxy, 0x1004),
            2 => (proxy, 0x1000, proxy + 4, 0x1000),
            _ => (0, 0x1000, proxy, 0x1000),
        };
        e.mem.set_u32(this, this_proxy);
        e.mem.set_u32(this + 4, this_pos);
        e.mem.set_u32(other, other_proxy);
        e.mem.set_u32(other + 4, other_pos);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b16890_matches() {
    Diff::new(entry!(
        0x00b1_6890,
        run_00b1_units::fn_00b16890(Ptr, u32) -> Ptr
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        let proxy = e.mem.alloc(4);
        e.mem.set_u32(proxy, v);
        e.mem.set_u32(v, proxy);
        let data = e.mem.alloc(0x60);
        e.mem.set_u32(v + 0x0c, data);
        e.mem.set_u32(v + 0x10, data + 0x30);
        let iterator = e.mem.alloc(8);
        match case.word(0) {
            0 => {
                e.mem.set_u32(iterator, proxy);
                e.mem.set_u32(iterator + 4, data + 8);
            }
            1 => {
                // The target past the end: the invalid path.
                e.mem.set_u32(iterator, proxy);
                e.mem.set_u32(iterator + 4, data + 0x30);
            }
            2 => {
                // Past the end.
                e.mem.set_u32(iterator, proxy);
                e.mem.set_u32(iterator + 4, data + 0x34);
            }
            _ => {
                // Before the first element.
                e.mem.set_u32(iterator, proxy);
                e.mem.set_u32(iterator + 4, data - 8);
            }
        }
        vec![iterator, 2]
    })
    .run()
    .assert_same();
}

/// An array of element pointers whose elements carry `keys` at `+0x34`.
fn key_array(e: &mut Engine, keys: &[f32]) -> u32 {
    let at = e.mem.alloc(4 * keys.len() as u32);
    for (i, key) in keys.iter().enumerate() {
        let element = e.mem.alloc(0x40);
        e.mem.set_f32(element + 0x34, *key);
        e.mem.set_u32(at + 4 * i as u32, element);
    }
    at
}

/// The keys the sort tests use: distinct, with repeats.
fn sort_keys(count: u32) -> Vec<f32> {
    (0..count).map(|i| ((i * 37) % 101) as f32).collect()
}

#[test]
fn fn_00b16b60_matches() {
    Diff::new(entry!(
        0x00b1_6b60,
        run_00b1_units::fn_00b16b60(u32, u32, i32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[7, 40, 60]), Input::Of(&[100, 0])])
    .setup(|e, case| {
        init_run_00b1(e);
        let count = case.word(0);
        let array = key_array(e, &sort_keys(count));
        vec![array, array + 4 * count, case.word(1), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00b16f70_matches() {
    Diff::new(entry!(0x00b1_6f70, run_00b1_units::fn_00b16f70(Ptr, u32, u32, u8) -> Ptr))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[3, 45])])
        .setup(|e, case| {
            init_run_00b1(e);
            let count = case.word(0);
            let array = key_array(e, &sort_keys(count));
            let out = e.mem.alloc(8);
            vec![out, array, array + 4 * count, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn heap_and_median_helpers_match() {
    Diff::new(entry!(
        0x00b1_74c0,
        run_00b1_units::fn_00b174c0(u32, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[1, 7, 40])])
    .setup(|e, case| {
        init_run_00b1(e);
        let count = case.word(0);
        let array = key_array(e, &sort_keys(count));
        vec![array, array + 4 * count, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7530,
        run_00b1_units::fn_00b17530(u32, u32, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[3, 100])])
    .setup(|e, case| {
        init_run_00b1(e);
        let count = case.word(0);
        let array = key_array(e, &sort_keys(count));
        vec![array, array + 4 * (count / 2), array + 4 * (count - 1), 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7630,
        run_00b1_units::fn_00b17630(u32, u32, u32, u32)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 5, 33])])
    .setup(|e, case| {
        init_run_00b1(e);
        let count = case.word(0);
        let array = key_array(e, &sort_keys(count));
        vec![array, array + 4 * count, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7850,
        run_00b1_units::fn_00b17850(u32, u32, u32, u32)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        init_run_00b1(e);
        let keys: &[f32] = match case.word(0) {
            0 => &[1.0, 5.0, 3.0],
            1 => &[2.0, 2.0, 2.0],
            2 => &[f32::NAN, 1.0, 2.0],
            3 => &[5.0, 1.0, 3.0],
            _ => &[1.0, 2.0, 3.0],
        };
        let array = key_array(e, keys);
        vec![array, array + 4, array + 8, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7980,
        run_00b1_units::fn_00b17980(u32, i32, i32, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let array = key_array(e, &sort_keys(6));
        let value = e.mem.alloc(0x40);
        e.mem.set_f32(value + 0x34, 0.5);
        let hole = case.word(0);
        vec![array, hole, 6, value, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7a60,
        run_00b1_units::fn_00b17a60(u32, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[1, 6])])
    .setup(|e, case| {
        init_run_00b1(e);
        let count = case.word(0);
        let array = key_array(e, &sort_keys(count));
        vec![array, array + 4 * count, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7d10,
        run_00b1_units::fn_00b17d10(u32, i32, i32, u32, u8)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let array = key_array(e, &sort_keys(6));
        let value = e.mem.alloc(0x40);
        e.mem.set_f32(value + 0x34, 0.25);
        let hole = case.word(0);
        vec![array, hole, 0, value, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn range_copy_helpers_match() {
    Diff::new(entry!(0x00b1_69c0, run_00b1_units::fn_00b169c0(u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x40);
            for word in 0..16u32 {
                e.mem.set_u32(source + 4 * word, word + 1);
            }
            let dest = e.mem.alloc(0x40);
            let last = match case.word(0) {
                0 => source,
                1 => source + 0x18,
                _ => source + 0x30,
            };
            vec![source, last, dest]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_6a10, run_00b1_units::fn_00b16a10(u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x40);
            for word in 0..16u32 {
                e.mem.set_u32(source + 4 * word, word + 1);
            }
            let dest = e.mem.alloc(0x40);
            let last = match case.word(0) {
                0 => source,
                1 => source + 0x18,
                _ => source + 0x30,
            };
            vec![source, last, dest + 0x40]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_6a60, run_00b1_units::fn_00b16a60(u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(backward_copy_world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_7ac0, run_00b1_units::fn_00b17ac0(u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(backward_copy_world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_6b00, run_00b1_units::fn_00b16b00(u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            init_run_00b1(e);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

/// A 8-word block, the range `[first, last)` chosen by the case, and a destination end.
fn backward_copy_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    init_run_00b1(e);
    let block = e.mem.alloc(0x20);
    for word in 0..8u32 {
        e.mem.set_u32(block + 4 * word, word + 1);
    }
    let (first, last) = match case.word(0) {
        0 => (block, block),
        1 => (block, block + 12),
        _ => (block + 12, block),
    };
    vec![first, last, block + 0x20]
}

#[test]
fn uninitialised_copy_helpers_match() {
    Diff::new(entry!(
        0x00b1_6cd0,
        run_00b1_units::fn_00b16cd0(u32, u32, u32, u32, u32, u32)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let value = e.mem.alloc(0x18);
        for word in 0..6u32 {
            e.mem.set_u32(value + 4 * word, 0xa0 + word);
        }
        let dest = e.mem.alloc(0x30);
        let (dest, count) = match case.word(0) {
            0 => (dest, 2),
            1 => (0, 1),
            _ => (dest, 0),
        };
        vec![dest, count, value, 0, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b1_6dc0, run_00b1_units::fn_00b16dc0(u32, u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x30);
            for word in 0..12u32 {
                e.mem.set_u32(source + 4 * word, word + 1);
            }
            let dest = e.mem.alloc(0x30);
            let last = match case.word(0) {
                0 => source,
                1 => source + 0x0c,
                _ => source + 0x18,
            };
            vec![source, last, dest, 0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_6e40, run_00b1_units::fn_00b16e40(u32, u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x60);
            for word in 0..24u32 {
                e.mem.set_u32(source + 4 * word, word + 1);
            }
            let dest = e.mem.alloc(0x60);
            let last = match case.word(0) {
                0 => source,
                1 => source + 0x18,
                _ => source + 0x30,
            };
            vec![source, last, dest, 0]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b1_6ec0, run_00b1_units::fn_00b16ec0(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let source = e.mem.alloc(0x60);
        for word in 0..24u32 {
            e.mem.set_u32(source + 4 * word, word + 1);
        }
        let dest_end = e.mem.alloc(0x60) + 0x60;
        let last = match case.word(0) {
            0 => source,
            1 => source + 0x18,
            _ => source + 0x30,
        };
        vec![source, last, dest_end, 0, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b1_7740, run_00b1_units::fn_00b17740(u32, u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x30);
            let dest = e.mem.alloc(0x30);
            let last = if case.word(0) == 0 {
                source
            } else {
                source + 0x18
            };
            vec![source, last, dest, 0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_7790, run_00b1_units::fn_00b17790(u32, u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x60);
            let dest = e.mem.alloc(0x60);
            let last = if case.word(0) == 0 {
                source
            } else {
                source + 0x30
            };
            vec![source, last, dest, 0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b1_77e0, run_00b1_units::fn_00b177e0(u32, u32, u32, u32) -> u32))
        .family(&speedtree::SPEEDTREE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            init_run_00b1(e);
            let source = e.mem.alloc(0x20);
            let dest = e.mem.alloc(0x20);
            let last = match case.word(0) {
                0 => source,
                1 => source + 8,
                _ => source + 12,
            };
            vec![source, last, dest, 0]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b1_7b40, run_00b1_units::fn_00b17b40(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let source = e.mem.alloc(0x30);
        for word in 0..12u32 {
            e.mem.set_u32(source + 4 * word, word + 1);
        }
        let dest = e.mem.alloc(0x30);
        let last = match case.word(0) {
            0 => source,
            1 => source + 0x0c,
            _ => source + 0x18,
        };
        vec![source, last, dest, 0, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b1_7c20, run_00b1_units::fn_00b17c20(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        init_run_00b1(e);
        let source = e.mem.alloc(0x60);
        for word in 0..24u32 {
            e.mem.set_u32(source + 4 * word, word + 1);
        }
        let dest = e.mem.alloc(0x60);
        let last = match case.word(0) {
            0 => source,
            1 => source + 0x18,
            _ => source + 0x30,
        };
        vec![source, last, dest, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn word_vector_helpers_match() {
    Diff::new(entry!(
        0x00b1_7db0,
        run_00b1_units::fn_00b17db0(Ptr<StlVector>) -> Ptr<StlVector>
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        vec![v]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7e90,
        run_00b1_units::fn_00b17e90(Ptr<StlVector>, u32) -> bool
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Of(&[0, 3, 0x100])])
    .setup(|e, case| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        for offset in [0x0c, 0x10, 0x14] {
            e.mem.set_u32(v + offset, 0x99);
        }
        vec![v, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b1_7f50,
        run_00b1_units::fn_00b17f50(Ptr<StlVector>)
    ))
    .family(&speedtree::SPEEDTREE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        init_run_00b1(e);
        let v = e.mem.alloc(0x18);
        if case.word(0) == 1 {
            let data = e.mem.alloc(16);
            e.mem.set_u32(v + 0x0c, data);
            e.mem.set_u32(v + 0x10, data + 8);
            e.mem.set_u32(v + 0x14, data + 16);
        }
        vec![v]
    })
    .run()
    .assert_same();
}
