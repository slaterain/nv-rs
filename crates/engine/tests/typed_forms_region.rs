use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_typed::forms::{region, FORMS};
use engine_typed::{crt, draw_f};

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
const SET_X: u32 = 0x0052_ce20;
const POINT_SIZE: u32 = 8;
const Y: u32 = 4;
const DATA_SIZE: u32 = 8;
const DATA_OVERRIDE: u32 = 4;
const DATA_IGNORE: u32 = 5;
const DATA_PRIORITY: u32 = 6;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const WEATHER_LIST_CONSTRUCT: u32 = 0x0058_22c0;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const SET_OVERRIDE: u32 = 0x004f_15a0;
const TEST_VTABLE: u32 = 0x0300_0000;
const TYPE_FN: u32 = 0x0300_1000;
const ITEM_TEST: u32 = 0x0300_1010;
const ITEM_NODE: u32 = 4;
const ITEM_COUNT: u32 = 8;
const ITEM_MODE: u32 = 0xc;

fn dirty_region(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    for offset in 0..size {
        e.mem.set_u8(object + offset, 0x6b);
    }
    object
}

fn install_lists(e: &mut Engine) {
    for address in [LIST_CONSTRUCT, WEATHER_LIST_CONSTRUCT] {
        e.register(address, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + Y, 0);
            a[0].into_ret()
        });
    }
}

#[test]
fn data_constructors_and_destructor_preserve_padding() {
    for function in [
        entry!(0x004f_1400, region::construct_data(Ptr) -> Ptr),
        entry!(0x004f_14a0, region::destruct_data(Ptr)),
        entry!(0x004f_3660, region::construct_manager(Ptr) -> Ptr),
        entry!(0x004f_1ed0, region::construct_imposter_data(Ptr) -> Ptr),
        entry!(0x004f_5040, region::construct_weather_data(Ptr) -> Ptr),
    ] {
        Diff::new(function)
            .family(&FORMS)
            .setup(|e, _| {
                install_lists(e);
                vec![dirty_region(e, 0x20)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn copy_construct_data_copies_independent_bytes_and_allows_aliasing() {
    Diff::new(entry!(0x004f_1460, region::copy_construct_data(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = dirty_region(e, DATA_SIZE);
            let source = if case.word(0) == 0 {
                dirty_region(e, DATA_SIZE)
            } else {
                this
            };
            e.mem.set_u32(source + DATA_OVERRIDE, 0xa735_91fe);
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_data_frees_only_when_low_flag_is_set() {
    Diff::new(entry!(0x004f_1430, region::delete_data(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .family(&draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, case| {
            e.register(DEALLOCATE, |_, _| Ret::default());
            vec![dirty_region(e, DATA_SIZE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_priority_includes_100_but_rejects_101_and_truncates_argument() {
    Diff::new(entry!(0x004f_15c0, region::set_priority(Ptr, u8) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 99, 100, 101, 255, 0x100, 0xffff_ff64])])
        .setup(|e, case| vec![dirty_region(e, DATA_SIZE), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn load_data_handles_null_header_and_override_side_effects() {
    Diff::new(entry!(0x004f_1560, region::load_data(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(SET_OVERRIDE, |e, a| {
                e.mem.set_u8(a[0] + DATA_OVERRIDE, a[1] as u8);
                // This call may be replaced by JIP and change the source before its next read.
                let source = e.mem.u32(a[0]);
                e.mem
                    .set_u8(source + DATA_IGNORE, e.mem.u8(source + DATA_IGNORE) ^ 1);
                Ret::default()
            });
            let this = dirty_region(e, DATA_SIZE);
            let source = dirty_region(e, DATA_SIZE);
            e.mem.set_u32(this, source);
            e.mem.set_u8(source + DATA_OVERRIDE, 0xe7);
            e.mem.set_u8(
                source + DATA_IGNORE,
                if case.word(0) == 2 { 100 } else { 99 },
            );
            e.mem.set_u8(source + DATA_PRIORITY, 31);
            vec![
                this,
                if case.word(0) == 0 {
                    0
                } else if case.word(0) == 3 {
                    this
                } else {
                    source
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_grass_list_stores_only_the_ownership_byte() {
    Diff::new(entry!(0x004f_5db0, region::construct_grass_list(Ptr, u8) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x1ff])])
        .setup(|e, case| {
            install_lists(e);
            vec![dirty_region(e, 0x14), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_grass_data_handles_allocation_failure_and_dirty_list() {
    Diff::new(entry!(0x004f_15f0, region::construct_grass_data(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_lists(e);
            if case.word(0) == 0 {
                e.register(ALLOCATE, |_, _| 0u32.into_ret());
            } else {
                e.register(ALLOCATE, |e, a| {
                    assert_eq!(a[1], 0x14);
                    dirty_region(e, a[1]).into_ret()
                });
            }
            vec![dirty_region(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_casts_test_the_virtual_type_and_null_data() {
    for function in [
        entry!(0x004f_38b0, region::as_objects(Ptr, Ptr) -> u32),
        entry!(0x004f_38e0, region::as_weather(Ptr, Ptr) -> u32),
        entry!(0x004f_3910, region::as_map(Ptr, Ptr) -> u32),
        entry!(0x004f_3940, region::as_landscape(Ptr, Ptr) -> u32),
        entry!(0x004f_3970, region::as_grass(Ptr, Ptr) -> u32),
        entry!(0x004f_39a0, region::as_sound(Ptr, Ptr) -> u32),
        entry!(0x004f_39d0, region::as_imposter(Ptr, Ptr) -> u32),
    ] {
        Diff::new(function)
            .family(&FORMS)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, u32::MAX])])
            .setup(|e, case| {
                e.put_vtable(TEST_VTABLE, &[0, 0, 0, 0, TYPE_FN]);
                e.register(TYPE_FN, |e, a| e.mem.u32(a[0] + DATA_OVERRIDE).into_ret());
                let data = dirty_region(e, DATA_SIZE);
                e.mem.set_u32(data, TEST_VTABLE);
                e.mem.set_u32(data + DATA_OVERRIDE, case.word(0));
                vec![
                    dirty_region(e, DATA_SIZE),
                    if case.word(0) == 0 { 0 } else { data },
                ]
            })
            .run()
            .assert_same();
    }
}

fn node_fixture(e: &mut Engine, mode: u32) -> Vec<u32> {
    let mut slots = [0; 9];
    slots[8] = ITEM_TEST;
    e.put_vtable(TEST_VTABLE, &slots);
    e.register(ITEM_TEST, |e, a| {
        let item = a[0];
        let count = e.mem.u32(item + ITEM_COUNT) + 1;
        e.mem.set_u32(item + ITEM_COUNT, count);
        let mode = e.mem.u32(item + ITEM_MODE);
        if mode == 4 && count == 2 {
            let node = e.mem.u32(item + ITEM_NODE);
            e.mem.set_u32(node, 0);
        }
        (mode >= 3 && !(mode == 3 && count == 2)).into_ret()
    });
    let node = e.mem.alloc(POINT_SIZE);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item, TEST_VTABLE);
    e.mem.set_u32(item + ITEM_NODE, node);
    e.mem.set_u32(item + ITEM_MODE, mode);
    e.mem.set_u32(node, if mode == 1 { 0 } else { item });
    // A different next node distinguishes rechecking this node from advancing it.
    let next = e.mem.alloc(POINT_SIZE);
    e.mem.set_u32(node + Y, next);
    vec![if mode == 0 { 0 } else { node }]
}

#[test]
fn test_node_rechecks_item_until_it_disappears_or_refuses() {
    Diff::new(entry!(0x004f_3610, region::test_node(u32) -> bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(24)
        .setup(|e, case| node_fixture(e, case.word(0)))
        .run()
        .assert_same();
    for (mode, count, expected) in [
        (0, 0, true),
        (1, 0, true),
        (2, 1, false),
        (3, 2, false),
        (4, 2, true),
    ] {
        let mut e = Engine::new();
        let args = node_fixture(&mut e, mode);
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x004f_3610, &args).bool(), expected);
        assert_eq!(
            e.call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|(address, _)| *address == ITEM_TEST)
                .count(),
            count
        );
    }
}

fn dirty_point(e: &mut Engine) -> u32 {
    let point = e.mem.alloc(POINT_SIZE);
    e.mem.set_u32(point, 0x6b6b_6b6b);
    e.mem.set_u32(point + Y, 0x6b6b_6b6b);
    point
}

fn install_x_setter(e: &mut Engine) {
    e.register(SET_X, |e, args| {
        e.mem.set_u32(args[0], args[1]);
        Ret::default()
    });
}

#[test]
fn set_second_float_preserves_first_word_and_quiets_nan() {
    Diff::new(entry!(0x004f_5d90, region::set_second_float(Ptr, f32)))
        .family(&FORMS)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x4020_0000, 0x8000_0000, 1, 0xff80_0001])])
        .setup(|e, case| vec![dirty_point(e), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn construct_point_initializes_both_coordinates() {
    Diff::new(entry!(0x004f_6fc0, region::construct_point(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .setup(|e, _| {
            install_x_setter(e);
            vec![dirty_point(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_point_from_floats_quiets_both_coordinates() {
    Diff::new(entry!(0x004f_7030, region::construct_point_from_floats(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .setup(|e, _| {
            install_x_setter(e);
            let source = dirty_point(e);
            e.mem.set_u32(source, 0xff80_0001);
            e.mem.set_u32(source + Y, 0x7f80_0100);
            vec![dirty_point(e), source]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_point_at_preserves_coordinate_order() {
    Diff::new(entry!(0x004f_7070, region::construct_point_at(Ptr, f32, f32) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x4020_0000, 0xff80_0001])])
        .setup(|e, case| {
            install_x_setter(e);
            vec![dirty_point(e), case.word(0), 0x8000_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_construct_point_copies_words_without_float_conversion() {
    Diff::new(entry!(0x004f_7000, region::copy_construct_point(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let source = dirty_point(e);
            e.mem.set_u32(source, 0xff80_0001);
            e.mem.set_u32(source + Y, 0x8000_0000);
            vec![dirty_point(e), source]
        })
        .run()
        .assert_same();
}

fn comparison_points(e: &mut Engine, case: u32) -> (u32, u32) {
    const TOLERANCE: u32 = 0x0101_7d00;
    const POINT_X: u32 = 0x006a_7f50;
    const POINT_Y: u32 = 0x006b_9130;
    const NEAR_EQUAL: u32 = 0x0040_eb10;
    e.map(TOLERANCE & !0xfff, 0x1000);
    e.set_global::<f32>(TOLERANCE, 0.125);
    e.register(POINT_X, |e, a| f64::from(e.mem.f32(a[0])).into_ret());
    e.register(POINT_Y, |e, a| f64::from(e.mem.f32(a[0] + Y)).into_ret());
    e.register(NEAR_EQUAL, |_, a| {
        let [a, b, t] = [a[0], a[1], a[2]].map(f32::from_bits);
        ((a - b).abs() <= t).into_ret()
    });
    let this = e.mem.alloc(POINT_SIZE + 4);
    e.mem.set_f32(this, 2.0);
    e.mem.set_f32(this + Y, -5.0);
    e.mem.set_f32(this + POINT_SIZE, 7.0);
    let other = dirty_point(e);
    e.mem.set_f32(other, if case == 1 { 3.0 } else { 2.125 });
    e.mem
        .set_f32(other + Y, if case == 2 { -7.0 } else { -4.875 });
    (this, other)
}

#[test]
fn points_match_checks_x_before_y() {
    Diff::new(entry!(0x004f_70b0, region::points_match(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (this, other) = comparison_points(e, case.word(0));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn point_and_value_match_rejects_null_or_mismatched_inputs() {
    Diff::new(entry!(0x004f_7620, region::point_and_value_match(Ptr, Ptr, f32) -> bool))
        .family(&FORMS)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let case = case.word(0);
            let (this, other) = comparison_points(e, case);
            let other = if case == 3 { 0 } else { other };
            let value = if case == 4 { 7.25f32 } else { 7.125 };
            vec![this, other, value.to_bits()]
        })
        .run()
        .assert_same();
}
