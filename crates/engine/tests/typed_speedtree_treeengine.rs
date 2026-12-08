//! SpeedTree's tree engine, leaf reduction, and checked vectors against their translations.
//! Each comparison uses both x87 control words with the same guest memory and callees.
use engine as _;

#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;

#[path = "speedtree/exit_fixture.rs"]
mod exit_fixture;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;

#[path = "speedtree/parse_error.rs"]
mod parse_error;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::speedtree::{self, checked_vectors, leaf_reduction, treeengine};
use engine_typed::{crt, forms, scene};

/// The lock-free family's helpers this file's typed code reaches with `typed_call!`; their own
/// differential tests are in `typed_lockfree.rs`.
const LOCKFREE_HELPERS: &[u32] = &[
    0x0044_ccd0,
    0x0044_cd00,
    0x0044_d580,
    0x0044_d600,
    0x0044_e010,
    0x0044_e360,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn write_words(e: &Engine, address: u32, values: &[u32]) {
    for (index, word) in (0u32..).zip(values) {
        e.mem.set_u32(address + index * 4, *word);
    }
}

/// `__getptd_noexit` (`00ed1165`, in the crt family) finding `block` in the FLS slot: the getter in
/// the TLS slot (`TlsGetValue`) hands it back, and `GetLastError` and `SetLastError` keep the last
/// error, so `_getptd` (`00ed11de`, a crt member) answers `block`.
fn thread_data(e: &mut Engine, block: u32) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    e.map(0x011c_1000, 0x1000);
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| ret(block));
}

fn block(e: &mut Engine, size: u32, values: &[u32]) -> u32 {
    let address = e.mem.alloc(size);
    write_words(e, address, values);
    address
}

fn allocators(e: &mut Engine) {
    e.register_double(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    e.register_double(0x0040_1030, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| panic!("invalid parameter"));
    e.map(0x0101_7000, 0x1000);
    e.mem.set_cstr(0x0101_73c4, b"vector<T> too long");
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.register_double(0x00ec_7894, |_, a| {
        assert_eq!(a[1], 0x0114_0cb0);
        panic!("vector length error");
    });
    e.register_double(0x0044_d670, |e, _| ret(e.mem.alloc(8)));
    e.register_double(0x00ec_7ce3, |e, a| {
        let data = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &data);
        Ret::default()
    });
}

fn vector(e: &mut Engine, address: u32, stride: u32, values: &[u32], spare: u32) -> u32 {
    let bytes = 4 * values.len() as u32;
    let capacity = bytes + spare * stride;
    let storage = if capacity == 0 {
        0
    } else {
        block(e, capacity, values)
    };
    let proxy = block(e, 8, &[address, 0]);
    e.mem.set_u32(address, proxy);
    write_words(
        e,
        address + 0x0c,
        &[storage, storage + bytes, storage + capacity],
    );
    storage
}

fn bit_vector(e: &mut Engine) -> (u32, u32, u32) {
    allocators(e);
    let this = block(e, 0x24, &[]);
    let data = vector(e, this + 0x0c, 4, &[u32::MAX; 3], 0);
    let proxy = block(e, 8, &[this, 0]);
    write_words(e, this, &[proxy, 0, 70]);
    (this, proxy, data)
}

fn bit_iterator(e: &mut Engine, proxy: u32, data: u32, index: u32) -> u32 {
    block(e, 12, &[proxy, data + (index / 32) * 4, index % 32])
}

#[test]
fn bit_iterator_advance_checks_both_ends_and_crosses_words() {
    Diff::new(entry!(0x00b4_2a60, checked_vectors::advance_bit_iterator(Ptr, i32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            let (_, proxy, data) = bit_vector(e);
            let (proxy, index, step) = match c.word(0) {
                0 => (0, 0, 0),
                1 => (proxy, 31, 1),
                2 => (proxy, 32, -1),
                3 => (proxy, 35, -1),
                4 => (proxy, 69, 1),
                5 => (proxy, 70, 1),
                6 => (proxy, 0, -1),
                7 => (0, 0, 1),
                _ => (proxy, 0, 1),
            };
            let iterator = bit_iterator(e, proxy, data, index);
            if c.word(0) == 8 {
                e.mem.set_u32(iterator + 4, 0);
            }
            vec![iterator, step as u32]
        })
        .expect_stops(|c| c.word(0) >= 5)
        .run()
        .assert_same();
}

#[test]
fn bit_iterator_copy_uses_its_containers_proxy() {
    Diff::new(entry!(0x00b4_2be0, checked_vectors::copy_bit_iterator(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let (container, proxy, data) = bit_vector(e);
            let alternate_proxy = block(e, 8, &[container, 0]);
            let it = bit_iterator(
                e,
                if c.word(0) != 0 { alternate_proxy } else { 0 },
                data,
                34,
            );
            let out = if c.word(1) != 0 {
                it
            } else {
                block(e, 12, &[])
            };
            assert_ne!(alternate_proxy, proxy);
            vec![out, it]
        })
        .expect_stops(|c| c.word(0) == 0)
        .run()
        .assert_same();
}

#[test]
fn bit_iterator_base_checks_the_word_range() {
    Diff::new(entry!(0x00b4_2c60, checked_vectors::first_bit_word(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let (container, proxy, data) = bit_vector(e);
            let mode = c.word(0);
            let mut iterator_proxy = proxy;
            if mode >= 2 {
                e.map(0, 0x1000);
            }
            match mode {
                1 => e.mem.set_u32(container + 0x1c, data - 4),
                2 => iterator_proxy = 0,
                3 => e.mem.set_u32(proxy, 0xffff_fff4),
                _ => {}
            }
            vec![bit_iterator(e, iterator_proxy, data, 30)]
        })
        .expect_stops(|c| matches!(c.word(0), 1 | 3))
        .run()
        .assert_same();
}

fn pair_iterator(e: &mut Engine, case: &Case) -> Vec<u32> {
    allocators(e);
    let this = block(e, 0x18, &[]);
    let storage = vector(e, this, 8, &[1, 2, 3, 4], 0);
    let proxy = e.mem.u32(this);
    let (proxy, cursor, amount) = match case.word(0) {
        0 => (proxy, storage, 1),
        1 => (proxy, storage + 8, 1),
        2 => (proxy, storage + 16, -1i32 as u32),
        3 => (proxy, storage, -1i32 as u32),
        4 => (proxy, storage + 16, 1),
        _ => (0, storage, 1),
    };
    vec![block(e, 8, &[proxy, cursor]), amount]
}

#[test]
fn pair_iterator_advance_checks_the_start_and_end() {
    Diff::new(entry!(0x00b4_2ce0, checked_vectors::advance_pair_iterator(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(pair_iterator)
        .expect_stops(|c| c.word(0) >= 3)
        .run()
        .assert_same();
}

#[test]
fn bit_increment_crosses_the_boundary_and_rejects_the_end() {
    Diff::new(entry!(
        0x00b4_3120,
        checked_vectors::increment_bit_iterator(Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 31, 69, 70, 71, 72])])
    .setup(|e, c| {
        let (_, proxy, data) = bit_vector(e);
        let index = c.word(0);
        let iterator = bit_iterator(e, if index == 71 { 0 } else { proxy }, data, index);
        if index == 72 {
            e.mem.set_u32(iterator + 4, 0);
        }
        vec![iterator]
    })
    .expect_stops(|c| c.word(0) >= 70)
    .run()
    .assert_same();
}

#[test]
fn fill_clears_and_sets_bits_across_a_word_boundary() {
    Diff::new(entry!(
        0x00b4_2ed0,
        checked_vectors::fill_bits(u32, u32, u32, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        let (_, proxy, data) = bit_vector(e);
        let end = 31 + c.word(0);
        let value = block(e, 4, &[c.word(1)]);
        vec![
            proxy,
            data,
            31,
            proxy,
            data + 4 * (end / 32),
            end % 32,
            value,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn move_words_accepts_empty_and_reversed_ranges() {
    Diff::new(entry!(0x00b4_2e50, checked_vectors::move_words(u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            allocators(e);
            let storage = block(e, 24, &[1, 2, 3, 4, 5, 6]);
            let (first, last) = match c.word(0) {
                0 => (storage, storage),
                1 => (storage + 4, storage + 20),
                _ => (storage + 8, storage),
            };
            vec![first, last, storage]
        })
        .run()
        .assert_same();
}

#[test]
fn allocation_checks_the_pair_count_before_multiplying() {
    Diff::new(entry!(0x00b4_2df0, checked_vectors::allocate_pairs(u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 2, 0x2000_0000])])
        .setup(|e, c| {
            allocators(e);
            e.register_double(0x00ec_78f1, |_, a| ret(a[0]));
            e.register_double(0x00ec_7894, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0x0101_76f8);
                assert_eq!(a[1], 0x0114_0ef8);
                panic!("bad allocation");
            });
            vec![c.word(0), 0]
        })
        .expect_stops(|c| c.word(0) == 0x2000_0000)
        .run()
        .assert_same();
}

fn copy_pairs(e: &mut Engine, c: &Case) -> (u32, u32, u32) {
    let storage = block(e, 32, &[1, 2, 3, 4, 5, 6, 7, 8]);
    (storage, storage + c.word(0) * 8, storage + 8)
}

#[test]
fn backward_pair_copy_preserves_an_overlapping_source() {
    Diff::new(entry!(
        0x00b4_3090,
        checked_vectors::copy_pairs_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        let (first, last, dest) = copy_pairs(e, c);
        vec![first, last, dest + last - first, 1, 2, 3]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_2da0, checked_vectors::move_pairs_backward(u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            let (first, last, dest) = copy_pairs(e, c);
            vec![first, last, dest + last - first]
        })
        .run()
        .assert_same();
}

fn forward_pair_copy(e: &mut Engine, c: &Case) -> Vec<u32> {
    let (dest, last, first) = copy_pairs(e, c);
    vec![first, last + 8, if c.word(1) == 0 { 0 } else { dest }, 9]
}

#[test]
fn forward_pair_copy_skips_null_destinations() {
    Diff::new(
        entry!(0x00b4_3230, checked_vectors::copy_pairs(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 3]), Input::Flag])
    .setup(|e, c| {
        if c.word(0) == 3 && c.word(1) == 0 {
            e.map(0, 0x1000);
        }
        let mut args = forward_pair_copy(e, c);
        args.extend([2, 4]);
        args
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_3010, checked_vectors::copy_pair_tail(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[1])])
        .setup(forward_pair_copy)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_31e0, checked_vectors::copy_pair_range(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[1])])
        .setup(forward_pair_copy)
        .run()
        .assert_same();
}

#[test]
fn pair_fill_copies_the_whole_element() {
    Diff::new(entry!(
        0x00b4_2f40,
        checked_vectors::fill_pairs(u32, u32, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 1, 3, 4]), Input::Flag])
    .setup(|e, c| {
        e.map(0, 0x1000);
        let dest = if c.word(1) == 0 {
            0
        } else {
            block(e, 24, &[0; 6])
        };
        let value = if c.word(0) == 4 {
            0x0700_0000
        } else {
            block(e, 8, &[0x1122_3344, 0x5566_7788])
        };
        vec![dest, c.word(0), value, 0, 0, 0]
    })
    .expect_stops(|c| c.word(0) == 4)
    .run()
    .assert_same();
}

#[test]
fn pair_vector_constructor_initializes_storage_and_owner() {
    Diff::new(entry!(0x00b4_16d0, leaf_reduction::construct_pair_vector(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            allocators(e);
            if c.word(0) == 0 {
                e.register_double(0x0044_d670, |_, _| ret(0));
            }
            vec![block(e, 24, &[0x6b6b_6b6b; 6])]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_pair_storage_checks_empty_and_oversized_requests() {
    Diff::new(entry!(0x00b4_1c80, leaf_reduction::allocate_pair_storage(Ptr, u32) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .family(&crt::CRT)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::Of(&[0, 3, 0x2000_0000])])
        .setup(|e, c| {
            allocators(e);
            vec![block(e, 24, &[0, 0, 0, 10, 20, 30]), c.word(0)]
        })
        .expect_stops(|c| c.word(0) > 3)
        .run()
        .assert_same();
}

#[test]
fn pair_insert_grows_or_shifts_the_tail() {
    Diff::new(entry!(
        0x00b4_2180,
        leaf_reduction::insert_leaf_pairs(Ptr, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&forms::FORMS)
    .family(&crt::CRT)
    .ignore_calls(STRING_IN_PLACE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        allocators(e);
        let mode = c.word(0);
        let this = block(e, 24, &[]);
        let data = if mode == 6 {
            vector(e, this, 8, &[], 0)
        } else {
            vector(
                e,
                this,
                8,
                &[1, 2, 3, 4, 5, 6],
                if mode < 3 { 0 } else { 4 },
            )
        };
        let (index, count) = match mode {
            0 => (1, 0),
            1 => (1, 0x2000_0000),
            2 => (1, 2),
            3 => (1, 1),
            4 => (2, 3),
            5 => (3, 2),
            7 => (1, 2), // Exactly two elements follow the insertion point.
            _ => (0, 1),
        };
        let value = if mode == 3 {
            data
        } else {
            block(e, 8, &[0x100, 0x200])
        };
        vec![this, e.mem.u32(this), data + index * 8, count, value]
    })
    .expect_stops(|c| c.word(0) == 1)
    .run()
    .assert_same();
}

#[test]
fn checked_pair_insert_honors_the_iterator_and_returns_its_new_location() {
    Diff::new(
        entry!(0x00b4_1b50, leaf_reduction::insert_leaf_pair(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        allocators(e);
        let this = block(e, 24, &[]);
        let data = if c.word(0) == 0 {
            vector(e, this, 8, &[], 0)
        } else {
            vector(e, this, 8, &[1, 2, 3, 4], 0) + 8
        };
        let proxy = match c.word(0) {
            0 | 1 => e.mem.u32(this),
            2 => 0,
            _ => block(e, 8, &[this]),
        };
        let out = block(e, 8, &[]);
        let value = block(e, 8, &[0x3333, 0x4444]);
        vec![this, out, proxy, data, value]
    })
    .expect_stops(|c| c.word(0) >= 2)
    .run()
    .assert_same();
}

#[test]
fn push_pair_uses_free_capacity_or_checked_insert() {
    Diff::new(entry!(
        0x00b4_17b0,
        leaf_reduction::push_leaf_pair(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        allocators(e);
        let this = block(e, 24, &[]);
        vector(e, this, 8, &[1, 2], c.word(0));
        let value = block(e, 8, &[3, 4]);
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn begin_is_the_first_word_and_the_proxy() {
    Diff::new(entry!(0x00b4_1a50, leaf_reduction::bit_begin(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let (this, _, data) = bit_vector(e);
            match c.word(0) {
                0 => {}
                1 => write_words(e, this + 0x18, &[0, 0, 0]),
                2 => e.mem.set_u32(this + 0x1c, data - 4),
                _ => e.map(0, 0x1000),
            }
            let out = block(e, 12, &[]);
            vec![
                match c.word(0) {
                    3 => 0,
                    4 => 0xffff_fff4,
                    _ => this,
                },
                out,
            ]
        })
        .expect_stops(|c| c.word(0) >= 2)
        .run()
        .assert_same();
}

fn reference_case(e: &mut Engine, c: &Case) -> Vec<u32> {
    let (_, proxy, data) = bit_vector(e);
    let index = c.word(0);
    let iterator = bit_iterator(e, if index == 71 { 0 } else { proxy }, data, index);
    if index == 72 {
        e.mem.set_u32(iterator + 4, 0);
    }
    vec![iterator]
}

#[test]
fn bit_reference_rejects_an_invalid_bit() {
    Diff::new(entry!(0x00b4_20f0, leaf_reduction::bit_word(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 31, 32, 69, 70, 71, 72, 73])])
        .setup(|e, c| {
            if c.word(0) != 73 {
                return reference_case(e, c);
            }
            // A returning invalid-parameter handler allows the null-owner path to continue.
            let (_, _, data) = bit_vector(e);
            e.map(0, 0x1000);
            e.mem.set_u32(8, 32);
            write_words(e, 0x18, &[data, data + 4]);
            e.register_double(0x00ec_7c56, run_noop);
            vec![bit_iterator(e, 0, data, 0)]
        })
        .expect_stops(|c| (70..=72).contains(&c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn assignment_toggles_only_the_referenced_bit() {
    Diff::new(entry!(0x00b4_1ae0, leaf_reduction::assign_bit(Ptr, u8) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 31, 69]), Input::Of(&[0, 1, 255])])
        .setup(|e, c| {
            let mut args = reference_case(e, c);
            if c.word(1) != 0 {
                let storage = e.mem.u32(args[0] + 4);
                e.mem.set_u32(storage, 0x4000_0000);
            }
            args.push(c.word(1));
            args
        })
        .run()
        .assert_same();
}

#[test]
fn pair_increment_refuses_missing_proxy_and_end_iterator() {
    Diff::new(entry!(0x00b4_1d40, leaf_reduction::increment_pair_iterator(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            allocators(e);
            let this = block(e, 24, &[]);
            let storage = vector(e, this, 8, &[1, 2], 0);
            if c.word(0) == 3 {
                e.map(0, 0x1000);
                e.mem.set_u32(0x10, storage + 16);
                e.register_double(0x00ec_7c56, run_noop);
            }
            let proxy = if c.word(0) >= 2 { 0 } else { e.mem.u32(this) };
            vec![block(e, 8, &[proxy, storage + 8 * (c.word(0) & 1)])]
        })
        .expect_stops(|c| matches!(c.word(0), 1 | 2))
        .run()
        .assert_same();
}

#[test]
fn word_distance_checks_container_identity() {
    Diff::new(entry!(0x00b4_20a0, leaf_reduction::word_distance(Ptr, Ptr) -> i32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            allocators(e);
            let this = block(e, 24, &[]);
            let data = vector(e, this, 4, &[4, 5, 6, 7], 0);
            let proxy = e.mem.u32(this);
            let first = block(e, 8, &[if c.word(0) == 2 { 0 } else { proxy }, data + 4]);
            let other = block(
                e,
                8,
                &[
                    if c.word(0) == 3 { 0 } else { proxy },
                    data + 12 * c.word(0),
                ],
            );
            vec![first, other]
        })
        .expect_stops(|c| c.word(0) >= 2)
        .run()
        .assert_same();
}

#[test]
fn bit_storage_fills_and_masks_the_last_word() {
    Diff::new(entry!(0x00b4_18b0, leaf_reduction::construct_bit_vector(Ptr, u32, u8) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .inputs(&[Input::Of(&[0, 31, 32, 40, 64]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocators(e);
            if c.word(2) == 0 {
                e.register_double(0x0044_d670, |_, _| ret(0));
            }
            vec![block(e, 0x24, &[0x6b6b_6b6b; 9]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bit_words_construct_with_or_without_storage() {
    Diff::new(entry!(0x00b4_2030, leaf_reduction::construct_bit_words(Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            allocators(e);
            vec![
                block(e, 24, &[0x6b6b_6b6b; 6]),
                c.word(0),
                block(e, 4, &[0x1234_5678]),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn bit_count_erases_excess_words_and_retains_the_remaining_bits() {
    Diff::new(entry!(0x00b4_1db0, leaf_reduction::set_bit_count(Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 32, 40, 64, 70, 96, 127])])
        .setup(|e, c| {
            let (this, _, _) = bit_vector(e);
            vec![this, c.word(0)]
        })
        .expect_stops(|c| c.word(0) == 127)
        .run()
        .assert_same();
}

#[test]
fn bit_vector_destructor_deletes_both_proxies() {
    Diff::new(entry!(0x00b4_19c0, leaf_reduction::destroy_bit_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (this, _, _) = bit_vector(e);
            if c.word(0) == 0 {
                write_words(e, this + 0x18, &[0, 0, 0]);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

const ONE_BITS: u32 = 0x3f80_0000;
const HALF_BITS: u32 = 0x3f00_0000;
// With both strength and the first factor at 1 + 2^-23, the wind Y product leaves
// 0x4334_0002 at 24-bit precision and 0x4334_0003 at 53-bit precision.
const ROUNDING_BY_THREAD: [u32; 3] = [0x3f80_0001, 0x3f00_0003, 0x0080_0001];

fn float_constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0101_b000,
        0x0101_e000,
        0x0102_0000,
        0x0102_2000,
        0x0102_e000,
        0x0107_d000,
        0x0108_c000,
        0x010a_5000,
        0x011a_d000,
        0x011f_8000,
        0x011f_9000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_6248, 0.5),
        (0x0101_6410, 100.0),
        (0x0101_6970, f32::MAX),
        (0x0101_62c0, 2.0),
        (0x0108_cb00, 1_000_000.0),
        (0x0107_d9a0, 1100.0),
        (0x0107_dd24, 2147483648.0),
        (0x0101_b268, 50.0),
        (0x0101_2054, -1.0),
        (0x0101_7b78, 10.0),
        (0x0101_e2bc, 0.1),
        (0x010a_5664, 8.0),
        (0x010a_5668, 180.0),
    ] {
        e.mem.set_f32(address, value);
    }
    for (address, value) in [
        (0x0101_1588, 0.5f64),
        (0x0101_e568, 255.0),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_a6b0, -1.0),
        (0x0102_0758, 10.0),
        (0x0102_29b8, 1.0 / 2147483648.0),
        (0x0102_e430, 128.0),
        (0x010a_57e0, 499.0),
        (0x010a_5990, 2147483648.0),
    ] {
        e.mem.set_u64(address, value.to_bits());
    }
}

fn shuffle_table(e: &Engine, sample: f32) {
    e.mem.set_u8(0x011f_8eb8, 1);
    e.mem.set_f64(0x011f_9120, 1.0);
    for i in 0..128 {
        e.mem.set_f32(0x011f_8f20 + 4 * i, sample);
    }
}

fn leaf_reduction_world(e: &mut Engine) {
    allocators(e);
    float_constants(e);
    exit_fixture::install_exit_table(e);
    registers_only(e, 0x00fd_c740);
    shuffle_table(e, 0.75);
}

/// `atexit` registers no function but `destructor`. With no thread block, `__encode_pointer` (a crt
/// member) finds `KERNEL32.DLL`'s `EncodePointer` (`GetProcAddress` answers it for that name, and
/// nothing for `DecodePointer`): a stand-in that passes each pointer unchanged and checks it is
/// `destructor` or the exit table's next end, the two words `__onexit` stores.
fn registers_only(e: &mut Engine, destructor: u32) {
    const ENCODE_POINTER: u32 = 0x0e7e_0010;
    const ENCODE_POINTER_NAME: u32 = 0x010f_29d8;
    const ONEXIT_END: u32 = 0x0127_1a88;
    e.register(0x00fd_f0ac, |_, a| {
        ret(if a[1] == ENCODE_POINTER_NAME {
            ENCODE_POINTER
        } else {
            0
        })
    });
    e.register_double(ENCODE_POINTER, move |e, a| {
        let next_end = e.mem.u32(ONEXIT_END) + 4;
        assert!(
            a[0] == destructor || a[0] == next_end,
            "atexit registered {:08x}",
            a[0]
        );
        ret(a[0])
    });
}

fn leaf_scene(e: &mut Engine, mode: u32) -> (u32, u32, Vec<u32>) {
    leaf_reduction_world(e);
    let this = block(e, 0x28, &[]);
    let texture_info = block(e, 0x58, &[]);
    let tex = vector(e, texture_info + 0x10, 0x54, &[0; 21], 0);
    e.mem.set_u32(tex + 0x34, ROUNDING_BY_THREAD[0]);
    e.mem.set_u32(tex + 0x4c, ROUNDING_BY_THREAD[1]);
    write_words(
        e,
        this + 0x18,
        &[
            2.0f32.to_bits(),
            if mode == 2 { ONE_BITS } else { HALF_BITS },
            texture_info,
            ROUNDING_BY_THREAD[2],
        ],
    );
    if mode == 3 {
        e.mem.set_u32(0x011f_8f08, 1);
    }
    let xs: &[f32] = match mode {
        0 => &[],
        1 => &[0.0, 1.5, 0.75, 4.0],
        2 => &[0.0, 3.0, 6.0],
        3 => &[1.0, 2.0, 1.5, 1.25, 0.75],
        _ => &[0.0, 2.0, 4.0],
    };
    let leaves = xs
        .iter()
        .map(|x| {
            let leaf = block(e, 0x4c, &[]);
            e.mem.set_u32(leaf + 0x14, 0xff70_5030);
            e.mem.set_u8(leaf + 0x18, 123);
            write_words(
                e,
                leaf + 4,
                &[x.to_bits(), ROUNDING_BY_THREAD[0], ROUNDING_BY_THREAD[2]],
            );
            write_words(
                e,
                leaf + 0x10,
                &[ROUNDING_BY_THREAD[1], ONE_BITS, HALF_BITS],
            );
            leaf
        })
        .collect();
    (this, texture_info, leaves)
}

fn vector_words(e: &Engine, address: u32) -> Vec<u32> {
    (0..6).map(|i| e.mem.u32(address + i * 4)).collect()
}

#[test]
fn tree_info_defaults_are_loaded_as_floats() {
    Diff::new(entry!(0x00b4_0a60, leaf_reduction::construct_tree_info(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            float_constants(e);
            e.mem.set_u32(0x0107_d9a0, c.f32(0).to_bits());
            vec![block(e, 0x34, &[u32::MAX; 13])]
        })
        .run()
        .assert_same();
}

#[test]
fn reducer_constructor_quiets_all_float_arguments() {
    Diff::new(
        entry!(0x00b4_0ad0, leaf_reduction::construct_leaf_reducer(Ptr, Ptr, f32, f32, f32) -> Ptr),
    )
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[
        Input::F32,
        Input::F32Swept(0x7f80_0001),
        Input::F32Swept(0xff80_0002),
    ])
    .float_sweep(12)
    .setup(|e, c| {
        allocators(e);
        let mut args = vec![block(e, 0x28, &[0x6b6b_6b6b; 10]), block(e, 0x58, &[])];
        args.extend(c.words());
        args
    })
    .run()
    .assert_same();
}

#[test]
fn pairing_keeps_the_nearest_later_leaf_and_skips_used_candidates() {
    Diff::new(entry!(
        0x00b4_1110,
        leaf_reduction::find_leaf_pairs(Ptr, leaf_reduction::LeafVectorWords)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&forms::FORMS)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (this, _, leaves) = leaf_scene(e, if mode < 6 { mode } else { 0 });
        vector(e, this, 8, &[], 0);
        let argument = block(e, 24, &[]);
        vector(e, argument, 4, &leaves, 0);
        let mut args = vec![this];
        let mut words = vector_words(e, argument);
        match mode {
            5 => words[1] = 1,
            6 => words[0] = 0,
            7 => words[0] = 0x0700_0000,
            8 => words[0] = block(e, 8, &[0]),
            9 => words[0] = block(e, 8, &[0x0700_0000]),
            _ => {}
        }
        args.extend(words);
        args
    })
    .expect_stops(|c| matches!(c.word(0), 6 | 7))
    .run()
    .assert_same();
}

#[test]
fn merge_tests_the_draw_and_keeps_both_thread_precisions() {
    Diff::new(entry!(0x00b4_0c80, leaf_reduction::merge_leaf_pairs(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let (this, info, leaves) = leaf_scene(e, c.word(0));
            let texture = e.mem.u32(info + 0x1c);
            // The final lift is 0x3f0a905e at 24 bits and 0x3f0a905d at 53 bits.
            // The leaf Z midpoint is subnormal, so it leaves those stored bits intact.
            e.mem.set_u32(this + 0x24, 0x3fcc_f07c);
            e.mem.set_u32(texture + 0x34, 0x3f74_58ee);
            e.mem.set_u32(texture + 0x4c, 0x3fbe_6c23);
            if c.word(0) == 6 {
                // With the exe's 0.5, rounding the first product can move to the next multiply.
                // A synthetic 0.75 exposes that step: 0x3ebb0785 on main and 0x3ebb0784 on the loader.
                e.mem.set_f64(0x0101_1588, 0.75);
            }
            if c.word(0) == 7 {
                // This small origin needs rounding when subtracting 0.5 on main.
                // The stored lift is 0xbf18710c on main and 0xbf18710b on the loader.
                e.mem.set_u32(texture + 0x34, 0x3408_0000);
            }
            if c.word(0) == 5 {
                // Texture number 2 selects entry 1, beyond the single texture.
                e.mem.set_u8(leaves[0] + 0x40, 2);
            }
            let pairs: Vec<_> = leaves.chunks_exact(2).flatten().copied().collect();
            vector(e, this, 8, &pairs, 0);
            if c.word(0) == 4 {
                e.mem.set_u32(this + 0x1c, 0x7fc0_0001);
            }
            vec![this, block(e, 24, &[])]
        })
        .expect_stops(|c| c.word(0) == 5)
        .run()
        .assert_same();
}

#[test]
fn reducer_uses_the_in_place_argument_then_builds_a_new_result() {
    Diff::new(entry!(
        0x00b4_0b30,
        leaf_reduction::compute_leaf_reduction(Ptr, Ptr, leaf_reduction::LeafVectorWords) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&crt::CRT)
    .family(&forms::FORMS)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (this, _, leaves) = leaf_scene(e, c.word(0));
        vector(e, this, 8, &[], 4);
        let argument = block(e, 24, &[]);
        vector(e, argument, 4, &leaves, 0);
        let mut args = vec![this, block(e, 24, &[])];
        args.extend(vector_words(e, argument));
        args
    })
    .run()
    .assert_same();
}

fn run_noop(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn leaf_lod_array(e: &mut Engine, count: u32) -> u32 {
    let block = block(e, 4 + 24 * count, &[count]);
    for i in 0..count {
        vector(e, block + 4 + 24 * i, 4, &[], 2);
    }
    block + 4
}

fn vector_arrays(e: &mut Engine) {
    e.register_double(0x00ec_782f, |e, a| {
        for row in 0..a[2] {
            let at = a[0] + a[1] * row;
            e.call(a[3], &[at]);
        }
        Ret::default()
    });
}

fn tree(e: &mut Engine) -> u32 {
    allocators(e);
    vector_arrays(e);
    let this = block(e, 0x128, &[]);
    for offset in [0x60, 0x7c, 0xa4] {
        vector(e, this + offset, 4, &[], 0);
    }
    e.mem.set_f32(this + 0x18, -1.0);
    e.mem.set_u32(this + 0x3c, 15);
    this
}

fn teardown_world(e: &mut Engine) -> u32 {
    let this = tree(e);
    e.register_double(0x00aa_7830, run_noop);
    this
}

#[test]
fn tree_destructor_destroys_components() {
    Diff::new(entry!(0x00b2_ae90, treeengine::destroy_tree_engine(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .setup(|e, _| vec![teardown_world(e)])
        .run()
        .assert_same();
}

#[test]
fn tree_delete_frees_the_object_only_for_the_deleting_flag() {
    Diff::new(entry!(0x00b2_ae60, treeengine::delete_tree_engine(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![teardown_world(e), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn leaf_vector_delete_handles_a_scalar_and_an_array() {
    Diff::new(entry!(0x00b2_b490, treeengine::delete_leaf_lod_vectors(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .family(&crt::CRT)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            allocators(e);
            vector_arrays(e);
            let flags = c.word(0);
            let this = if flags & 2 != 0 {
                leaf_lod_array(e, 2)
            } else {
                let this = block(e, 24, &[]);
                vector(e, this, 4, &[4, 5], 0);
                this
            };
            vec![this, flags]
        })
        .run()
        .assert_same();
}

#[test]
fn free_transient_destroys_populated_and_null_entries_then_clears_the_flag() {
    Diff::new(entry!(0x00b2_b940, treeengine::free_transient_data(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .family(&crt::CRT)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let this = teardown_world(e);
            let mode = c.word(0);
            e.mem.set_u8(this + 0x21, u8::from(mode != 0));
            if mode >= 2 {
                let branch = block(e, 0x50, &[]);
                e.mem.set_u32(this + 0x58, branch);
                let info = block(e, 0x7c, &[]);
                vector(e, this + 0x60, 4, &[info, 0], 0);
            }
            e.mem.set_u32(this + 0xd8, if mode == 4 { 0 } else { 2 });
            if mode == 3 {
                e.put_vtable(0x0200_0000, &[0x0200_1000]);
                e.register_double(0x0200_1000, |e, a| {
                    assert_eq!(a[1], 1);
                    e.mem.free(a[0]);
                    ret(a[0])
                });
                let leaf = block(e, 0x44, &[0x0200_0000]);
                let array = leaf_lod_array(e, 2);
                e.mem.set_u32(array + 0x10, e.mem.u32(array + 0x0c) + 8);
                write_words(e, e.mem.u32(array + 0x0c), &[leaf, 0]);
                e.mem.set_u32(this + 0xec, array);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tidy_pair_vector_handles_null_empty_and_nonempty_storage() {
    Diff::new(entry!(0x00b2_e1b0, treeengine::tidy_pair_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            allocators(e);
            let this = block(e, 24, &[]);
            let mode = c.word(0);
            vector(
                e,
                this,
                8,
                if mode == 2 { &[1, 2, 3, 4] } else { &[] },
                mode & 1,
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_pair_vector_frees_proxy_after_storage() {
    Diff::new(entry!(0x00b2_cb50, treeengine::destroy_pair_vector(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            allocators(e);
            let this = block(e, 24, &[]);
            vector(
                e,
                this,
                8,
                if c.word(0) == 1 { &[0x55, 0x66] } else { &[] },
                0,
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn erase_word_moves_the_suffix_and_checks_the_resulting_iterator() {
    Diff::new(entry!(0x00b2_def0, treeengine::erase_word(Ptr, Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            allocators(e);
            let mode = c.word(0);
            let this = if mode == 5 {
                e.map(0, 0x1000);
                0
            } else {
                block(e, 24, &[])
            };
            let data = vector(e, this, 4, &[10, 20, 30], 2);
            let position = (data - 4) + mode.min(4) * 4;
            vec![this, block(e, 8, &[1, 2]), 0, position]
        })
        .expect_stops(|c| matches!(c.word(0), 0 | 4 | 5))
        .run()
        .assert_same();
}

#[test]
fn size_getter_copies_each_field_through_the_float_stack() {
    Diff::new(entry!(0x00b2_bcf0, treeengine::get_size(Ptr, Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, c| {
            let this = block(e, 0x128, &[]);
            write_words(e, this + 0x4c, &[c.f32(0).to_bits(), 0xff80_0001]);
            let size = if c.word(1) != 0 {
                this + 0x50
            } else {
                block(e, 4, &[])
            };
            let variance = block(e, 4, &[]);
            vec![this, size, variance]
        })
        .run()
        .assert_same();
}

#[test]
fn size_setter_quiets_signalling_nans_and_preserves_signed_zero() {
    Diff::new(entry!(0x00b2_bd20, treeengine::set_size(Ptr, f32, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::F32, Input::F32Swept(0x7f80_0001)])
        .float_sweep(12)
        .setup(|e, c| {
            let mut args = vec![block(e, 0x128, &[])];
            args.extend(c.words());
            args
        })
        .run()
        .assert_same();
}

#[test]
fn lod_distances_go_to_their_distinct_fields() {
    Diff::new(entry!(
        0x00b2_bdc0,
        treeengine::set_lod_distances(Ptr, f32, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .inputs(&[Input::F32Swept(0xff80_0001), Input::F32])
    .float_sweep(12)
    .setup(|e, c| {
        let mut args = vec![block(e, 0x128, &[])];
        args.extend(c.words());
        args
    })
    .run()
    .assert_same();
}

#[test]
fn wind_strength_rounds_each_product_and_keeps_the_nan_payload() {
    Diff::new(entry!(0x00b2_bc70, treeengine::set_wind_strength(Ptr, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[
            Input::F32,
            Input::Of(&[0, 1, 2]),
            Input::F32Swept(0x3f80_0001),
        ])
        .float_sweep(32)
        .setup(|e, c| {
            float_constants(e);
            let this = block(e, 0x128, &[]);
            let values = match c.word(1) {
                0 => [ROUNDING_BY_THREAD[0], ROUNDING_BY_THREAD[1]],
                1 => [0x7fc0_0003, 0xff80_0004],
                _ => [c.f32(2).to_bits(), ROUNDING_BY_THREAD[2]],
            };
            write_words(e, this + 0x10c, &values);
            vec![this, c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

// String members implemented inline by the Forms natives.
const STRING_IN_PLACE: &[u32] = &[
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
    0x0082_5c00,
    0x0065_f7f0,
    0x0044_a7b0,
    0x0044_a7d0,
    0x0065_de30,
    0x0068_15c0,
];

fn string_world(e: &mut Engine) {
    e.map(0x0101_7000, 0x1000);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.register_double(0x0044_ccd0, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}

fn inline_string(e: &Engine, address: u32, bytes: &[u8]) {
    e.mem.write(address + 4, bytes);
    e.mem.set_u8(address + 4 + bytes.len() as u32, 0);
    write_words(e, address + 0x14, &[bytes.len() as u32, 15]);
}

fn string_case(e: &mut Engine, c: &Case) -> Vec<u32> {
    string_world(e);
    let this = block(e, 28, &[]);
    let other = block(e, 28, &[]);
    inline_string(e, this, b"old");
    inline_string(e, other, if c.word(0) == 0 { b"" } else { b"branches" });
    vec![this, other]
}

#[test]
fn copy_string_constructs_the_destination_from_the_source() {
    Diff::new(entry!(0x00b2_b8d0, treeengine::copy_string(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::Flag])
        .setup(string_case)
        .run()
        .assert_same();
}

#[test]
fn assign_string_copies_the_whole_source() {
    Diff::new(entry!(0x00b2_b910, treeengine::assign_string(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let mut args = string_case(e, c);
            if c.word(0) == 0 {
                args[1] = args[0];
            }
            args
        })
        .run()
        .assert_same();
}

fn seed_world(e: &mut Engine) {
    float_constants(e);
    shuffle_table(e, 0.378_192);
    crt_fixture::install_clock(e, |_| 1000);
}

#[test]
fn seed_zero_draws_one_and_seed_one_preserves_the_old_word() {
    Diff::new(entry!(0x00b2_c0c0, treeengine::set_seed(Ptr, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX]), Input::Flag])
        .setup(|e, c| {
            seed_world(e);
            e.mem.set_u32(0x0127_0a6c, c.word(1));
            let this = block(e, 0x128, &[]);
            e.mem.set_u32(this + 0x48, 42);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

fn file(e: &mut Engine, bytes: &[u8]) -> u32 {
    let source = e.mem.alloc(bytes.len() as u32 + 4);
    e.mem.write(source, bytes);
    let this = block(e, 0x20, &[]);
    let end = source + bytes.len() as u32;
    write_words(e, this + 0x10, &[source, end, end]);
    this
}

fn file_words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

fn parse_world(e: &mut Engine) -> u32 {
    let this = tree(e);
    seed_world(e);
    string_world(e);
    parse_error::configure(e);
    let header = block(e, 8, &[0x0074_7073]);
    e.mem.set_u32(0x011a_d36c, header);
    for address in [
        0x010a_56b8,
        0x010a_5698,
        0x010a_5678,
        0x010a_56d4,
        0x010a_54cc,
        0x010a_5710,
        0x010a_56f8,
        0x010a_572c,
        0x010a_5748,
        0x010a_5764,
    ] {
        e.mem.write(address, b"bad\0");
    }
    e.register_double(0x00ec_7894, |e, a| {
        assert_eq!(a[1], 0x0117_0384);
        assert_eq!(e.mem.cstr(a[0] + 0x10), b"bad []");
        panic!("malformed tree section");
    });
    e.register_double(0x00ac_9da0, |e, a| {
        let left = e.mem.bytes(a[0] + 4, e.mem.u32(a[0] + 0x14));
        let right = e.mem.bytes(a[1] + 4, e.mem.u32(a[1] + 0x14));
        ret(u32::from(left != right))
    });
    e.map(0x0101_8000, 0x1000);
    e.mem.set_f32(0x0101_8f5c, 30.0);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0103_0000, 0x1000);
    e.mem.set_f64(0x0101_e568, 255.0);
    this
}

#[test]
fn tree_parser_checks_the_header_and_checks_for_a_leaf_section_after_the_end() {
    Diff::new(entry!(0x00b2_b550, treeengine::parse_tree(Ptr, Ptr) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let this = parse_world(e);
            let mode = c.word(0);
            let mut data = file_words(&[if mode == 0 { 0x3e7 } else { 0x3e8 }, 3]);
            data.extend(if mode == 1 { b"bad" } else { b"spt" });
            let fields: &[u32] = match mode {
                2 => &[0x701],
                3 => &[
                    0x3ea,
                    0x7d1,
                    0x42c8_0000,
                    0x3eb,
                    0x3ec,
                    0xbb9,
                    2,
                    0x3ed,
                    0x3f3,
                    5005,
                    HALF_BITS,
                    0x3f4,
                    0x3e9,
                ],
                4 => &[0x3ec, 0xbb9, 2, 0x3ed, 0x3e9, 0x1b58, 0, 0x1b59],
                _ => &[0x3ec, 0xbb9, 2, 0x3ed, 0x3e9, 0x1b57],
            };
            data.extend(file_words(fields));
            if mode == 3 {
                write_words(e, this + 0x18, &[2.0f32.to_bits(), HALF_BITS]);
            }
            vec![this, file(e, &data)]
        })
        .expect_stops(|c| c.word(0) <= 2)
        .run()
        .assert_same();
}

#[test]
fn tree_info_parser_accepts_each_defined_tag() {
    Diff::new(entry!(0x00b2_bde0, treeengine::parse_tree_info(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(STRING_IN_PLACE)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = parse_world(e);
            let data = match c.word(0) {
                0 => {
                    let mut data = file_words(&[0x7d0, 4]);
                    data.extend(b"tree");
                    data.extend(file_words(&[
                        0x3f6, 2, 0x3f8, 0x1778, 9, 0x3f9, 0x3f8, 0x1779, 7, 0x3f9, 0x3f7, 0x7d1,
                        ONE_BITS, 0x7d2,
                    ]));
                    data.push(1);
                    data.extend(file_words(&[
                        0x7d3,
                        HALF_BITS,
                        0x7d4,
                        123,
                        0x7d5,
                        0,
                        0x7d6,
                        0x7f80_0001,
                        0x7d7,
                        0x8000_0000,
                        0x3eb,
                    ]));
                    data
                }
                1 => file_words(&[0x3ed]),
                _ => file_words(&[0x7d8]),
            };
            vec![this, file(e, &data)]
        })
        .expect_stops(|c| c.word(0) != 0)
        .run()
        .assert_same();
}

#[test]
fn branch_info_parser_replaces_the_old_range_and_requires_its_end() {
    Diff::new(entry!(
        0x00b2_c790,
        treeengine::parse_branch_infos(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&forms::FORMS)
    .family(&leaf::LEAVES)
    .ignore_calls(STRING_IN_PLACE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = parse_world(e);
        let old = block(e, 0x78, &[]);
        vector(e, this + 0x60, 4, &[old], 2);
        let words = match c.word(0) {
            0 => &[0, 0x3f7][..],
            1 => &[
                3, 0x3f8, 0x1778, 3, 0x3f9, 0x3f8, 0x1779, 5, 0x3f9, 0x3f8, 0x1778, 7, 0x3f9, 0x3f7,
            ],
            _ => &[1, 0x3f8, 0x1778, 5, 0x3f9, 0x3f6],
        };
        vec![this, file(e, &file_words(words))]
    })
    .expect_stops(|c| c.word(0) == 2)
    .run()
    .assert_same();
}

#[test]
fn leaf_cluster_parser_replaces_the_array_and_checks_every_delimiter() {
    Diff::new(entry!(
        0x00b2_cbc0,
        treeengine::parse_leaf_clusters(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&forms::FORMS)
    .ignore_calls(STRING_IN_PLACE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let this = parse_world(e);
        let mode = c.word(0);
        if mode == 1 {
            let old = leaf_lod_array(e, 1);
            e.mem.set_u32(this + 0xec, old);
        }
        let words: &[u32] = match mode {
            0 => &[0, 0x1b59],
            1 => &[
                2, 0x1b5a, 0x1b5c, 0x1b65, 17, 0x1b5d, 0x1b5c, 0x1b65, 29, 0x1b5d, 0x1b5b, 0x1b5a,
                0x1b5b, 0x1b59,
            ],
            2 => &[0, 0x1b5a],
            3 => &[1, 0x1b5d],
            4 => &[1, 0x1b5a, 0x1b5d],
            _ => &[u32::MAX, 0x1b59],
        };
        if mode == 5 {
            e.register_double(0x00aa_3e40, |_, a| {
                assert_eq!(a[1], u32::MAX);
                ret(0)
            });
        }
        vec![this, file(e, &file_words(words))]
    })
    .expect_stops(|c| (2..=4).contains(&c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn lod_info_parser_defaults_only_zero_reduction() {
    Diff::new(entry!(0x00b2_ceb0, treeengine::parse_lod_info(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7f80_0001]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let this = parse_world(e);
            let data = if c.word(1) != 0 {
                file_words(&[0x2331])
            } else {
                file_words(&[
                    0x232f,
                    4,
                    0x2330,
                    HALF_BITS,
                    0x2332,
                    c.word(0),
                    0x2333,
                    2,
                    0x2334,
                    ONE_BITS,
                    0x2335,
                    0x0000_0001,
                    0x2336,
                    0x3eaa_aaab,
                    0x232e,
                ])
            };
            vec![this, file(e, &data)]
        })
        .expect_stops(|c| c.word(1) != 0)
        .run()
        .assert_same();
}

fn parser_infos(e: &mut Engine, count: u32) -> u32 {
    let this = parse_world(e);
    let infos: Vec<_> = (0..count).map(|_| block(e, 0x78, &[])).collect();
    vector(e, this + 0x60, 4, &infos, 0);
    this
}

#[test]
fn texture_control_parser_checks_each_token_and_visits_each_branch() {
    Diff::new(entry!(
        0x00b2_d090,
        treeengine::parse_texture_controls(Ptr, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .family(&speedtree::SPEEDTREE)
    .goes_by_address(&[0x0040_1000])
    .family(&forms::FORMS)
    .ignore_calls(STRING_IN_PLACE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let count = u32::from(mode != 0) * 2;
        let this = parser_infos(e, count);
        let mut data = Vec::new();
        for index in 0..count {
            data.extend(file_words(&[if mode == 2 { 0 } else { 0x3a9a }]));
            data.push(u8::from(index == 1));
            data.extend(file_words(&[
                if mode == 3 { 0 } else { 0x3a9b },
                ROUNDING_BY_THREAD[index as usize],
            ]));
        }
        data.extend(file_words(&[if mode == 4 { 0 } else { 0x3a99 }]));
        vec![this, file(e, &data)]
    })
    .expect_stops(|c| c.word(0) >= 2)
    .run()
    .assert_same();
}

#[test]
fn flare_parser_checks_every_tag_and_reads_integer_and_float_fields() {
    Diff::new(entry!(0x00b2_d2e0, treeengine::parse_flare_info(Ptr, Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[
            0, 1, 0x3e81, 0x3e82, 0x3e83, 0x3e84, 0x3e85, 0x3e86, 0x3e87, 0x3e88, 0x3e89, 0x3e8a,
            0x3e8b, 0x3e8c,
        ])])
        .setup(|e, c| {
            let mode = c.word(0);
            let count = u32::from(mode != 0) * 2;
            let this = parser_infos(e, count);
            let mut data = Vec::new();
            for index in 0..count {
                for tag in 0x3e82..=0x3e8c {
                    let value = if tag == 0x3e83 {
                        3
                    } else {
                        ROUNDING_BY_THREAD[index as usize] ^ ((tag - 0x3e82) << 12)
                    };
                    data.extend(file_words(&[if tag == mode { 0 } else { tag }, value]));
                }
            }
            data.extend(file_words(&[if mode == 0x3e81 { 0 } else { 0x3e81 }]));
            vec![this, file(e, &data)]
        })
        .expect_stops(|c| c.word(0) > 1)
        .run()
        .assert_same();
}

fn texture_vector(e: &mut Engine, count: u32, capacity: u32) -> u32 {
    let this = block(e, 24, &[]);
    let values = vec![0; (count * 21) as usize];
    let data = vector(e, this, 0x54, &values, capacity - count);
    for index in 0..count {
        let texture = data + index * 0x54;
        e.mem.set_u32(texture + 0x2c, 15);
        e.mem.set_u32(texture + 0x48, ONE_BITS + index);
    }
    this
}

#[test]
fn leaf_texture_assignment_reuses_or_reallocates_storage_as_needed() {
    Diff::new(entry!(0x00b2_db10, treeengine::assign_leaf_textures(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .ignore_calls(STRING_IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            allocators(e);
            string_world(e);
            let (len, cap, source) = match c.word(0) {
                0 => (1, 1, 1),
                1 => (1, 1, 0),
                2 => (1, 3, 3),
                3 | 7 => (1, 1, 3),
                4 => (3, 3, 1),
                5 => (0, 0, 1),
                _ => (2, 3, 2),
            };
            let this = texture_vector(e, len, cap);
            let other = if c.word(0) == 0 {
                this
            } else {
                texture_vector(e, source, source)
            };
            if c.word(0) == 7 {
                // Simulate the release callback draining the source before the count is reread.
                let old_storage = e.mem.u32(this + 0x0c);
                e.register_double(0x0040_1030, move |e, a| {
                    if a[0] != 0 {
                        e.mem.free(a[0]);
                    }
                    if a[0] == old_storage {
                        e.mem.set_u32(other + 0x10, e.mem.u32(other + 0x0c));
                    }
                    Ret::default()
                });
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

fn geometry(e: &mut Engine, levels: u32) -> u32 {
    let wind = block(e, 0x44, &[]);
    let geom = block(e, 0x190, &[]);
    e.call(0x00b2_e810, &args![geom, wind, 0u32]);
    if levels != 0 {
        e.call(0x00b2_fb30, &args![geom, levels]);
    }
    geom
}

fn branch_reduction_world(e: &mut Engine) -> u32 {
    let this = tree(e);
    seed_world(e);
    e.register_double(0x00aa_7830, run_noop);
    e.mem.set_f32(this + 0xf4, 0.125);
    e.mem.set_f32(this + 0xf8, 1.0);
    e.mem.set_f32(this + 0x100, 0.75);
    e.mem.set_f32(this + 0x104, 0.125);
    this
}

#[test]
fn branch_reduction_moves_large_branches_and_fills_each_detail_level() {
    Diff::new(entry!(0x00b2_c130, treeengine::reduce_branches(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            let this = branch_reduction_world(e);
            let mode = c.word(0);
            let levels = match mode {
                0 => 0,
                1 => 1,
                8 | 9 => 4,
                _ => 3,
            };
            let geom = geometry(e, levels);
            e.mem.set_u32(this + 0x5c, geom);
            e.mem.set_u32(this + 0x78, levels);
            if mode >= 2 {
                let root = block(e, 0x50, &[]);
                e.call(0x00b1_0dc0, &args![root, 0u32]);
                e.mem.set_u32(
                    root + 0x30,
                    match mode {
                        6 | 8 => 0x4000_0001,
                        7 => 0x4000_0002,
                        9 => 0x3ea9_e403,
                        _ => 2.0f32.to_bits(),
                    },
                );
                let child_volume = match mode {
                    4 => 0xbf80_0000,
                    5 => 0x7fc0_0001,
                    6 => 0x4000_0000,
                    7 => 0x3f80_0005,
                    8 => 0x3f99_9991,
                    9 => 0x3e8e_5a00,
                    _ => ONE_BITS,
                };
                let child_count = if mode == 9 { 6 } else { 1 };
                let mut children = Vec::new();
                for _ in 0..child_count {
                    let child = block(e, 0x50, &[]);
                    e.call(0x00b1_0dc0, &args![child, root]);
                    e.mem.set_u32(child + 0x30, child_volume);
                    children.extend([0, HALF_BITS, child]);
                }
                vector(e, root + 8, 12, &children, 0);
                if mode != 2 {
                    vector(e, geom + 0x88, 4, &[0, 0, 0], 0);
                }
                e.mem.set_u32(this + 0x58, root);
                if mode >= 8 {
                    for branch in
                        std::iter::once(root).chain(children.chunks_exact(3).map(|row| row[2]))
                    {
                        e.mem.set_u32(branch + 0x24, 2);
                        e.mem.set_u16(branch + 0x28, 2);
                    }
                }
                let draw = match mode {
                    // The product rounds up to the child's volume on main. The loader's
                    // product stays below it, so the child moves to the large-branch list.
                    6 => {
                        e.mem.set_u32(this + 0x104, 0x3400_0000);
                        0.25
                    }
                    // The stored fuzzy volume is 0x3fa00006 on main and 0x3fa00005 on the loader.
                    7 => {
                        e.mem.set_u32(this + 0x104, 0);
                        f32::from_bits(0x3e80_0001)
                    }
                    // This case exercises rounding in the target multiplication.
                    8 => {
                        e.mem.set_u32(this + 0x104, 0);
                        e.mem.set_u32(this + 0xf8, 0x3eff_fff6);
                        e.mem.set_u32(this + 0xf4, 0x3dff_fff8);
                        0.25
                    }
                    // At level one, the interpolation gives 0x3e29e404 on main and
                    // 0x3e29e403 on the loader. The total volume is 2.0, so the target
                    // exceeds the largest branch's volume on main only, adding a second strip.
                    9 => {
                        e.mem.set_u32(this + 0x104, 0);
                        e.mem.set_u32(this + 0xf8, 0x3dc1_4c34);
                        e.mem.set_u32(this + 0xf4, 0x3e9e_2feb);
                        0.25
                    }
                    _ => 0.25,
                };
                shuffle_table(e, draw / e.mem.f32(this + 0x100));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn leaf_lod_builder_reduces_the_previous_level_and_handles_empty_textures() {
    Diff::new(entry!(0x00b2_c890, treeengine::reduce_leaves(Ptr, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .family(&scene::SCENE)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32Swept(0x3f00_0003)])
        .float_sweep(12)
        .setup(|e, c| {
            let this = tree(e);
            let (_, _, leaves) = leaf_scene(e, 1);
            let mode = c.word(0);
            e.mem.set_u32(this + 0xbc, ROUNDING_BY_THREAD[0]);
            e.mem.set_u32(this + 0xfc, HALF_BITS);
            if mode >= 1 {
                let levels = if mode == 1 { 1 } else { 3 };
                let lods = leaf_lod_array(e, levels);
                e.mem.set_u32(this + 0xec, lods);
                e.mem.set_u32(this + 0xd8, levels);
                vector(e, this + 0x7c, 4, &leaves, 0);
            }
            if mode >= 2 {
                let data = vector(e, this + 0xa4, 0x54, &[0; 42], 0);
                write_words(e, data + 0x48, &[ONE_BITS, HALF_BITS]);
                write_words(
                    e,
                    data + 0x54 + 0x48,
                    &[
                        ONE_BITS,
                        if mode == 3 {
                            ROUNDING_BY_THREAD[1]
                        } else {
                            0x7fc0_0001
                        },
                    ],
                );
            }
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn compute_builds_the_root_and_preserves_parsed_leaf_levels() {
    Diff::new(entry!(0x00b2_af80, treeengine::compute_tree(Ptr, f32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .family(&speedtree::SPEEDTREE)
        .goes_by_address(&[0x0040_1000])
        .family(&forms::FORMS)
        .family(&scene::SCENE)
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        // The indexed geometry native gives the resize its argument by value. The translation
        // uses the original argument area. Compare their effects while allowing the row locals
        // to be placed differently, as in the indexed geometry's own differential test.
        // The ignored calls insert and tidy the temporary rows. The strip row uses 00b17f50.
        .translation_calls_plainly(&[0x00b3_2880, 0x00b3_2de0])
        .ignore_calls(&[0x00b3_3bd0, 0x00b3_4d90, 0x00b3_4450, 0x00b1_7f50])
        .local_at(0x00b3_36a0, 0, 0x18)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32Swept(0x3f00_0003)])
        .float_sweep(12)
        .setup(|e, c| {
            let this = branch_reduction_world(e);
            let mode = c.word(0);
            e.map(0x0106_b000, 0x1000);
            e.mem.set_f32(0x010a_54a0, -180.0);
            e.mem.set_f32(0x0106_b158, 180.0);

            let ptd = block(e, 0x214, &[]);
            thread_data(e, ptd);
            e.mem.set_u32(0x011f_8e14, 1);
            e.mem.set_f32(0x010a_57dc, 1.0 / 499.0);
            let spline = block(e, 0x84, &[ONE_BITS, ONE_BITS, 0]);
            vector(e, spline + 0x54, 0x18, &[0; 500 * 6], 0);
            let frond = block(e, 0x50, &[]);
            e.mem.set_u32(0x011f_8c00, frond);

            vector(e, 0x011f_8c50, 4, &[], 2);
            vector(e, 0x011f_8c68, 4, &[], 4);
            vector(e, 0x011f_8c18, 4, &[], 4);
            let mut infos = vec![];
            if mode != 3 {
                // A branch with one vertex. The branch computation returns before emitting strips.
                let info = block(e, 0x78, &[]);
                write_words(e, info + 0x50, &[spline; 9]);
                infos.push(info);
            }
            vector(e, this + 0x60, 4, &infos, 0);
            let geom = geometry(e, 0);
            e.mem.set_u32(this + 0x5c, geom);
            e.mem.set_u32(this + 0x78, 1);
            e.mem.set_u32(this + 0xd8, 1);
            write_words(e, this + 0x48, &[44, ROUNDING_BY_THREAD[0], HALF_BITS, 222]);
            if [1, 4].contains(&mode) {
                let tex = vector(e, this + 0xa4, 0x54, &[0; 21], 0);
                write_words(
                    e,
                    tex + 0x3c,
                    &[ROUNDING_BY_THREAD[1], ROUNDING_BY_THREAD[2]],
                );
            }
            if mode == 4 {
                // A product rounded to a subnormal at FSTP: 0x0040_0002 on main
                // and 0x0040_0003 on the loader threads.
                e.mem.set_u32(this + 0x4c, 0x0080_0001);
                let tex = e.mem.u32(this + 0xa4 + 0x0c);
                e.mem.set_u32(tex + 0x3c, 0x3f00_0004);
            }
            if mode == 2 {
                let lods = leaf_lod_array(e, 1);
                e.mem.set_u32(this + 0xec, lods);
                e.mem.set_u8(this + 0xf0, 1);
                e.mem.set_u32(this + 0x4c, 0);
            }
            if mode == 3 {
                e.register_double(0x00aa_3e40, |e, a| {
                    ret(if a[1] == 0x50 || a[1] == 28 {
                        0
                    } else {
                        e.mem.alloc(a[1].max(4))
                    })
                });
            }
            vec![this, c.f32(1).to_bits()]
        })
        .expect_stops(|c| c.word(0) == 3)
        .run()
        .assert_same();
}
