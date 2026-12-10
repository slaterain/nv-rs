//! Differential tests for the sky family under the main thread's x87 control word.

use engine as _;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::sky::{runs, SKY};

const NODE_DESTRUCT: u32 = 0x0047_02f0;
const EXTRADATA_CONSTRUCT: u32 = 0x0041_68a0;

#[test]
fn scales_a_point_component_by_component() {
    Diff::new(entry!(0x0063_3b40, runs::scale_point(Ptr, Ptr, f32) -> Ptr))
        .family(&SKY)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let point = e.mem.alloc(12);
            for (i, value) in [1.5f32, -2.0, 0.25].into_iter().enumerate() {
                e.mem.set_f32(point + 4 * i as u32, value);
            }
            let result = e.mem.alloc(12);
            let mut words = vec![point, result];
            words.extend(case.words());
            words
        })
        .allow_nan_payloads()
        .run()
        .assert_same();
}

#[test]
fn sets_and_clears_flag_bits() {
    Diff::new(entry!(0x0063_3ba0, runs::set_flag_bits(Ptr, bool, u16)))
        .family(&SKY)
        .inputs(&[Input::Flag, Input::Of(&[0x2000, 0x2001, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u16(this + 0x18, 0x0001);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tests_flag_bit_0x20() {
    Diff::new(entry!(0x0063_66b0, runs::test_flag_0x20(Ptr) -> u32))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x20, 0x10, 0x0, 0xffff_ffff])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(object + 0x30, case.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn stores_the_float_quieted() {
    Diff::new(entry!(0x0063_f790, runs::store_float_at_0c(Ptr, f32)))
        .family(&SKY)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, 0x1111_2222);
            let mut words = vec![this];
            words.extend(case.words());
            words
        })
        .run()
        .assert_same();
}

#[test]
fn pops_the_first_node_of_the_chain() {
    Diff::new(entry!(0x0063_f7b0, runs::pop_first_node(Ptr)))
        .family(&SKY)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, 9);
            e.register(NODE_DESTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                a[0].into_ret()
            });
            if case.word(0) != 0 {
                let first = e.mem.alloc(8);
                let second = e.mem.alloc(8);
                e.mem.set_u32(first, 2);
                e.mem.set_u32(first + 4, second);
                e.mem.set_u32(second, 3);
                e.mem.set_u32(container, 1);
                e.mem.set_u32(container + 4, first);
            }
            vec![container]
        })
        .run()
        .assert_same();
}

#[test]
fn passes_four_floats_to_the_member() {
    Diff::new(entry!(
        0x0064_04b0,
        runs::extra_data_floats(Ptr, u32, u32, u32, u32)
    ))
    .family(&SKY)
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0xbfc0_0000, 0x0000_0001]),
        Input::Of(&[0x7fc0_1234, 0x3f00_0000]),
        Input::Of(&[0xff80_0000, 0x0000_0000]),
    ])
    .setup(|e, case| {
        e.register(EXTRADATA_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}
