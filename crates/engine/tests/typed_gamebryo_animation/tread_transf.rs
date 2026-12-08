//! Differential tests for `BSTreadTransfInterpolator`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{tread_transf, ANIMATION};

const LINKS: u32 = 0xc;
const NUM_LINKS: u32 = 0x10;
const CURR_LERP: u32 = 0x14;
const DIFF_LERP: u32 = 0x18;
const LAST_LERP_INDEX: u32 = 0x1c;
const LERP_DATA: u32 = 0x20;
const LAST_TIME: u32 = 0x8;
const LINK_INFO_SIZE: u32 = 0x44;
const LINK_NAME: u32 = 0x40;
const DATA_NUM_KEYS: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_KEY_SIZE: u32 = 0x14;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x0500_0008;
const FRESH_TRANSLATE: u32 = 0x011a_8400;
const FRESH_ROTATE: u32 = 0x011f_3704;
const FRESH_SCALE: u32 = 0x0109_6b8c;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Maps the globals a link constructor reads: the empty string handle and the fresh transform,
/// whose scale word is `scale`.
fn map_globals(e: &mut Engine, scale: u32) {
    e.map(0x0109_b000, 0x1000);
    e.set_global(FIXED_STRING_EMPTY, EMPTY_HANDLE);
    e.map(0x011a_8000, 0x1000);
    e.map(0x011f_3000, 0x1000);
    e.map(0x0109_6000, 0x1000);
    for i in 0..3 {
        e.mem.set_u32(FRESH_TRANSLATE + 4 * i, 0x1000 + i);
    }
    for i in 0..4 {
        e.mem.set_u32(FRESH_ROTATE + 4 * i, 0x2000 + i);
    }
    e.mem.set_u32(FRESH_SCALE, scale);
}

/// A pooled string handle with its count word at `handle - 8`.
fn tread_string(e: &mut Engine, count: u32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(block, count);
    block + 8
}

/// A reference-counted object whose `DeleteThis` (vtable +4) is `delete_this`.
fn tread_object(e: &mut Engine, count: u32, delete_this: u32) -> u32 {
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable + 4, delete_this);
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

/// Doubles for the two interlocked counters, counting in memory as the originals do.
fn counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

/// The allocator, the vector constructor iterator (which runs the element constructor it is
/// given) and the memory manager's free.
fn allocating(e: &mut Engine) {
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x0040_1050, |e, a| {
        for i in 0..a[2] {
            e.call(a[3], &[a[0] + i * a[1]]);
        }
        Ret::default()
    });
}

#[test]
fn key_content_is_6_for_channels_but_0() {
    Diff::new(entry!(0x00a4_3350, tread_transf::get_key_content(Ptr, u16) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0xffff, 0x1_0000])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x24);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn factory_builds_an_empty_interpolator_or_answers_null() {
    Diff::new(entry!(0x00a4_3370, tread_transf::create() -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    assert_eq!(a[0], 0x24);
                    e.mem.alloc(a[0]).into_ret()
                });
            }
            e.register(0x00a3_ca10, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                a[0].into_ret()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn link_constructor_copies_the_fresh_transform_twice() {
    Diff::new(entry!(0x00a4_33b0, tread_transf::construct_link(Ptr) -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x8000_0000])])
        .setup(|e, case| {
            map_globals(e, case.word(0));
            let item = e.mem.alloc(LINK_INFO_SIZE);
            vec![item]
        })
        .run()
        .assert_same();
}

#[test]
fn register_streamables_registers_names_and_the_data() {
    Diff::new(entry!(0x00a4_3450, tread_transf::register_streamables(Ptr, Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 2]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            let count = case.word(0);
            // The base's answer: false when this + 4 is set.
            e.register(0x00aa_0ad0, |e, a| (e.mem.u32(a[0] + 4) == 0).into_ret());
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 4, case.word(1));
            let links = e.mem.alloc(4 + LINK_INFO_SIZE * count.max(1)) + 4;
            e.mem.set_u32(links - 4, count);
            e.mem.set_u32(this + LINKS, links);
            e.mem.set_u32(this + NUM_LINKS, count);
            if case.word(2) != 0 {
                let data = e.mem.alloc(0x18);
                let data_vtable = e.mem.alloc(0x58);
                e.mem.set_u32(data, data_vtable);
                e.mem.set_u32(data_vtable + 0x54, 0x0270_0054);
                e.register(0x0270_0054, |_, _| Ret::default());
                e.mem.set_u32(this + LERP_DATA, data);
            }
            let stream = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x24);
            e.mem.set_u32(stream, vtable);
            e.mem.set_u32(vtable + 0x20, 0x0270_0020);
            e.register(0x0270_0020, |_, _| Ret::default());
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn update_tracks_the_lerp_and_its_wrap() {
    Diff::new(entry!(0x00a4_34b0, tread_transf::update(Ptr, f32, u32, u32) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[0x3f80_0000, 0x4040_0000, 0x7f80_0001]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 0x3fc0_0000, 0x4020_0000]),
            Input::Of(&[0xbf00_0000, 0x7f80_0001, 0x3f40_0000]),
            Input::Of(&[0, 7]),
            Input::Of(&[0xbe00_0000, 0x3f00_0000, 0x3fa0_0000, 0x7fc0_0000]),
        ])
        .max_cases(800)
        .setup(|e, case| {
            let this = e.mem.alloc(0x24);
            let data = e.mem.alloc(0x18);
            e.mem.set_u32(this + LERP_DATA, data);
            e.mem.set_u32(data + DATA_NUM_KEYS, case.word(1));
            e.mem.set_u32(data + DATA_KEYS, 0x4000);
            e.mem.set_u32(data + DATA_TYPE, 1);
            e.mem.set_u8(data + DATA_KEY_SIZE, 8);
            e.mem.set_u32(this + LAST_TIME, case.word(2));
            e.mem.set_u32(this + CURR_LERP, case.word(3));
            e.mem.set_u32(this + LAST_LERP_INDEX, case.word(4));
            let value = case.word(5);
            e.register_double(0x00a2_6b40, move |e, a| {
                let index = e.mem.u32(a[4]).wrapping_add(1);
                e.mem.set_u32(a[4], index);
                Ret {
                    st0: f64::from(f32::from_bits(value)),
                    ..Ret::default()
                }
            });
            vec![this, case.word(0), 0x1234, 0x5678]
        })
        .run()
        .assert_same();
}

/// An interpolator with float data (5 keys of type 1, key size 8) when `data` is set.
fn key_data(e: &mut Engine, data: bool) -> u32 {
    let this = e.mem.alloc(0x24);
    if data {
        let data = e.mem.alloc(0x18);
        e.mem.set_u32(data + DATA_NUM_KEYS, 5);
        e.mem.set_u32(data + DATA_KEYS, 0x4000);
        e.mem.set_u32(data + DATA_TYPE, 1);
        e.mem.set_u8(data + DATA_KEY_SIZE, 8);
        e.mem.set_u32(this + LERP_DATA, data);
    }
    this
}

#[test]
fn key_count_answers_only_for_channel_0_with_data() {
    Diff::new(entry!(0x00a4_3560, tread_transf::get_key_count(Ptr, u16) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            let this = key_data(e, case.word(1) != 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn key_type_answers_only_for_channel_0_with_data() {
    Diff::new(entry!(0x00a4_3580, tread_transf::get_key_type(Ptr, u16) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            let this = key_data(e, case.word(1) != 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn key_array_answers_only_for_channel_0_with_data() {
    Diff::new(entry!(0x00a4_35a0, tread_transf::get_key_array(Ptr, u16) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            let this = key_data(e, case.word(1) != 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn key_stride_answers_only_for_channel_0_with_data() {
    Diff::new(entry!(0x00a4_35c0, tread_transf::get_key_stride(Ptr, u16) -> u8))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            let this = key_data(e, case.word(1) != 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn channel_posed_asks_its_slot_and_answers_false() {
    Diff::new(entry!(0x00a4_35e0, tread_transf::get_channel_posed(Ptr, u32) -> bool))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x24);
            let vtable = e.mem.alloc(0xe4);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0xe0, 0x0270_00e0);
            if case.word(0) != 0 {
                let data = e.mem.alloc(0x18);
                e.mem.set_u32(this + LERP_DATA, data);
            }
            e.register(0x0270_00e0, |_, a| a[1].into_ret());
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_binary_writes_the_links_and_the_data_link() {
    Diff::new(entry!(0x00a4_3600, tread_transf::save_binary(Ptr, Ptr)))
        .goes_by_address(&[0x00a9_5ca0])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            // The base SaveBinary is a folded thunk to 0x00a724d0; then the link writers.
            e.register(0x00a7_24d0, |_, _| Ret::default());
            e.register(0x00a6_41f0, |_, _| Ret::default());
            e.register(0x00a3_8b60, |_, _| Ret::default());
            let this = e.mem.alloc(0x24);
            let count = case.word(0);
            let links = e.mem.alloc(4 + LINK_INFO_SIZE * count.max(1)) + 4;
            e.mem.set_u32(links - 4, count);
            e.mem.set_u32(this + LINKS, links);
            e.mem.set_u32(this + NUM_LINKS, count);
            if case.word(1) != 0 {
                let data = e.mem.alloc(0x18);
                e.mem.set_u32(this + LERP_DATA, data);
            }
            // The stream: an output stream (+0x250) whose write function appends at +0x100.
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x120);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 4, 0x10);
            e.mem.set_u32(output + 0xc, 0x0270_000c);
            e.register(0x0270_000c, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + 0x100 + i, byte);
                }
                a[2].into_ret()
            });
            let vtable = e.mem.alloc(0x34);
            e.mem.set_u32(stream, vtable);
            e.mem.set_u32(vtable + 0x30, 0x0270_0030);
            e.register(0x0270_0030, |_, _| Ret::default());
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_members_rebuilds_the_links_and_shares_names_and_data() {
    const DELETE_THIS: u32 = 0x0300_0010;
    Diff::new(entry!(
        0x00a4_3690,
        tread_transf::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        map_globals(e, 0x3f80_0000);
        counting(e);
        allocating(e);
        e.register(0x00aa_0ab0, |_, _| Ret::default());
        e.register(DELETE_THIS, |_, _| Ret::default());
        let count = case.word(0);
        // Source: `count` links, the first named, the second unnamed.
        let this = e.mem.alloc(0x24);
        let source = e.mem.alloc(4 + LINK_INFO_SIZE * count.max(1)) + 4;
        e.mem.set_u32(source - 4, count);
        for i in 0..count {
            let item = source + LINK_INFO_SIZE * i;
            for word in 0..16 {
                e.mem.set_u32(item + 4 * word, 0x1000 + 4 * i + word);
            }
            let name = if i % 2 == 0 {
                tread_string(e, 1)
            } else {
                EMPTY_HANDLE
            };
            e.mem.set_u32(item + LINK_NAME, name);
        }
        e.mem.set_u32(this + LINKS, source);
        e.mem.set_u32(this + NUM_LINKS, count);
        e.mem.set_u32(this + CURR_LERP, case.f32(4).to_bits());
        e.mem.set_u32(this + DIFF_LERP, case.f32(5).to_bits());
        if case.word(3) != 0 {
            let data = tread_object(e, 1, DELETE_THIS);
            e.mem.set_u32(this + LERP_DATA, data);
        }
        // Destination: one old link holding a counted name, and old lerp data.
        let dest = e.mem.alloc(0x24);
        if case.word(1) != 0 {
            let old_name = tread_string(e, 2);
            let old_links = e.mem.alloc(4 + LINK_INFO_SIZE) + 4;
            e.mem.set_u32(old_links - 4, 1);
            e.mem.set_u32(old_links + LINK_NAME, old_name);
            e.mem.set_u32(dest + LINKS, old_links);
        }
        if case.word(2) != 0 {
            let old_data = tread_object(e, 1, DELETE_THIS);
            e.mem.set_u32(dest + LERP_DATA, old_data);
        }
        vec![this, dest, 0x7000]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_links_and_data_then_runs_the_base() {
    const DELETE_THIS: u32 = 0x0300_0010;
    Diff::new(entry!(0x00a4_3840, tread_transf::destruct(Ptr)))
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 2])])
        .setup(|e, case| {
            map_globals(e, 0x3f80_0000);
            counting(e);
            e.register(DELETE_THIS, |_, _| Ret::default());
            e.register(0x00a3_ca30, |_, _| Ret::default());
            let this = e.mem.alloc(0x24);
            if case.word(0) != 0 {
                let count = case.word(2);
                let links = e.mem.alloc(4 + LINK_INFO_SIZE * count.max(1)) + 4;
                e.mem.set_u32(links - 4, count);
                for i in 0..count {
                    let name = tread_string(e, 3 - i);
                    e.mem.set_u32(links + LINK_INFO_SIZE * i + LINK_NAME, name);
                }
                e.mem.set_u32(this + LINKS, links);
            }
            if case.word(1) != 0 {
                let data = tread_object(e, 2, DELETE_THIS);
                e.mem.set_u32(this + LERP_DATA, data);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_binary_reads_the_count_then_each_link_and_the_data() {
    Diff::new(entry!(0x00a4_38d0, tread_transf::load_binary(Ptr, Ptr)))
        .goes_by_address(&[0x00aa_0ac0])
        .inputs(&[Input::Of(&[0, 2]), Input::Flag])
        .setup(|e, case| {
            map_globals(e, 0x3f80_0000);
            counting(e);
            e.register(0x00a5_d610, |_, _| Ret::default());
            e.register(0x00a6_4df0, |_, _| Ret::default());
            e.register(0x00a3_8bb0, |_, _| Ret::default());
            let count = case.word(0);
            let data = if case.word(1) != 0 {
                tread_object(e, 0, 0)
            } else {
                0
            };
            e.register_double(0x00a6_4620, move |_, _| data.into_ret());
            let reader = e.mem.alloc(0xc);
            e.mem.set_u32(reader + 4, 0x10);
            e.mem.set_u32(reader + 8, 0x0270_0008);
            e.register_double(0x0270_0008, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                e.mem.set_u32(a[1], count);
                4u32.into_ret()
            });
            let stream = e.mem.alloc(0x250);
            e.mem.set_u32(stream + 0x24c, reader);
            let this = e.mem.alloc(0x24);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn create_clone_copies_into_a_new_object_or_into_null() {
    const DELETE_THIS: u32 = 0x0300_0010;
    Diff::new(entry!(0x00a4_39e0, tread_transf::create_clone(Ptr, Ptr) -> Ptr))
        .goes_by_address(&[0x00a4_3690])
        .translation_calls_plainly(&[0x00a4_3690])
        .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            map_globals(e, 0x3f80_0000);
            counting(e);
            allocating(e);
            e.register(0x00aa_0ab0, |_, _| Ret::default());
            e.register(DELETE_THIS, |_, _| Ret::default());
            if case.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
                // The copy still runs, into address 0, as the exe's does.
                e.map(0, 0x100);
            } else {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register(0x00a3_ca10, |_, _| Ret::default());
            let count = case.word(1);
            let this = e.mem.alloc(0x24);
            let source = e.mem.alloc(4 + LINK_INFO_SIZE * count.max(1)) + 4;
            e.mem.set_u32(source - 4, count);
            for i in 0..count {
                let name = tread_string(e, 1);
                e.mem.set_u32(source + LINK_INFO_SIZE * i + LINK_NAME, name);
            }
            e.mem.set_u32(this + LINKS, source);
            e.mem.set_u32(this + NUM_LINKS, count);
            if case.word(2) != 0 {
                let data = tread_object(e, 0, DELETE_THIS);
                e.mem.set_u32(this + LERP_DATA, data);
            }
            vec![this, 0x7000]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor_frees_only_with_bit_0() {
    Diff::new(entry!(0x00a4_3a50, tread_transf::scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x00a4_3840])
        .translation_calls_plainly(&[0x00a4_3840])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            map_globals(e, 0x3f80_0000);
            counting(e);
            e.register(0x00a3_ca30, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            let this = e.mem.alloc(0x24);
            if case.word(1) != 0 {
                let links = e.mem.alloc(4 + LINK_INFO_SIZE) + 4;
                e.mem.set_u32(links - 4, 1);
                let name = tread_string(e, 1);
                e.mem.set_u32(links + LINK_NAME, name);
                e.mem.set_u32(this + LINKS, links);
            }
            if case.word(2) != 0 {
                let data = tread_object(e, 1, 0x0300_0010);
                e.mem.set_u32(this + LERP_DATA, data);
            }
            e.register(0x0300_0010, |_, _| Ret::default());
            vec![this, case.word(0)]
        })
        .goes_by_address(&[0x00aa_1460])
        .run()
        .assert_same();
}
