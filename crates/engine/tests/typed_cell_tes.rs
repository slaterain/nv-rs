//! The differential tests of `engine_typed::cell_refs::tes` (the batch cell-024, `004523e0` to
//! `00457910`): the grid update and cell loading, the cell buffers, the cell switches, the
//! test-all-cells run, the texture-image cache and the land helpers, each against its translation.
//!
//! Every test builds its world from scratch: the globals a function reads are mapped and set, the
//! objects it follows are allocated with their fields written, and every callee it hands work to
//! is either a stand-in registered in the setup or a translation that runs as itself.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::tes;
use engine_typed::cell_refs::CELL_REFS;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// Maps every page these functions' globals and settings live in.
fn map_common(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0118_6000,
        0x0118_9000,
        0x0119_b000,
        0x011a_9000,
        0x011a_d000,
        0x011a_f000,
        0x011c_3000,
        0x011c_5000,
        0x011c_6000,
        0x011c_7000,
        0x011c_9000,
        0x011c_a000,
        0x011c_c000,
        0x011d_5000,
        0x011d_8000,
        0x011d_d000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_1000,
        0x011f_4000,
        0x011f_6000,
        0x011f_9000,
        0x0120_2000,
        0x0126_7000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
}

/// Puts a setting object's value at its `+4`.
fn put_setting(e: &mut Engine, setting: u32, value: u32) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_u32(setting + 4, value);
}

fn put_setting_f32(e: &mut Engine, setting: u32, value: f32) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_f32(setting + 4, value);
}

fn put_setting_u8(e: &mut Engine, setting: u32, value: u8) {
    e.map(setting & !0xfff, 0x1000);
    e.mem.set_u8(setting + 4, value);
}

/// A `TES` object of its own with every field these tests set.
fn tes_object(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xc4);
    let grid = e.mem.alloc(0x28);
    let interior = e.mem.alloc(0x40);
    let exterior = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x08, grid);
    e.mem.set_u32(this + 0x38, interior);
    e.mem.set_u32(this + 0x3c, exterior);
    this
}

// ---------------------------------------------------------------------------
// The small tests of a form's flags and the texture clean-up.
// ---------------------------------------------------------------------------

#[test]
fn fn_00452420_reads_the_loaded_data_flags() {
    Diff::new(entry!(0x0045_2420, tes::fn_00452420(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0x10, case.word(0));
            vec![data, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004523e0_tests_the_reference_loaded_data() {
    Diff::new(entry!(0x0045_23e0, tes::fn_004523e0(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let refr = e.mem.alloc(0x80);
            let loaded = if case.word(0) % 3 == 0 {
                0
            } else {
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 0x10, case.word(0));
                data
            };
            e.mem.set_u32(refr + 0x64, loaded);
            vec![refr, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452460_tests_a_form_flags_word() {
    Diff::new(entry!(0x0045_2460, tes::fn_00452460(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let form = e.mem.alloc(0x50);
            e.mem.set_u32(form + 0x48, case.word(0));
            vec![form, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452440_tests_the_no_attach_flag() {
    Diff::new(entry!(0x0045_2440, tes::fn_00452440(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let form = e.mem.alloc(0x50);
            e.mem.set_u32(form + 0x48, case.word(0));
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452480_reads_its_global() {
    Diff::new(entry!(0x0045_2480, tes::fn_00452480() -> u8))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            e.set_global(0x0119_b8c8, 0x5au8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004524f0_reads_the_purge_flag() {
    Diff::new(entry!(0x0045_24f0, tes::fn_004524f0(Ptr<tes::TES>) -> u8))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            map_common(e);
            let this = tes_object(e);
            e.mem.set_u8(this + 0xb5, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452510_takes_the_lock() {
    Diff::new(entry!(0x0045_2510, tes::fn_00452510()))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            e.register(0x0040_fbf0, nothing);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452530_releases_the_lock() {
    Diff::new(entry!(0x0045_2530, tes::fn_00452530()))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            e.register(0x0040_fba0, nothing);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452540_decides_whether_purging_is_allowed() {
    Diff::new(entry!(0x0045_2540, tes::fn_00452540(Ptr<tes::TES>) -> u8))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_common(e);
            e.mem.set_u8(0x011c_70e9, case.word(0) as u8);
            e.register(0x005d_4a40, |_, _| ret(0));
            let this = tes_object(e);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_clean_up_unused_textures_purges_when_allowed() {
    Diff::new(entry!(
        0x0045_2490,
        tes::tes_clean_up_unused_textures(Ptr<tes::TES>, u8)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_common(e);
        e.mem.set_u8(0x011c_70e9, 1);
        e.register(0x005d_4a40, |_, _| ret(0));
        e.register(0x0066_4cd0, nothing);
        e.register(0x00a6_1cd0, nothing);
        let this = tes_object(e);
        e.mem.set_u8(this + 0xb5, case.word(0) as u8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The grid helpers and the small accessors.
// ---------------------------------------------------------------------------

/// Words that make the two float pairs equal, different, and one NaN.
const FLOAT_WORDS: &[u32] = &[0x3f80_0000, 0x4000_0000, 0x7fc0_0000, 0x8000_0000];

/// A page the free stand-ins answer from (the setup writes what each case needs).
const CONTROL: u32 = 0x0300_0000;

fn answer_at_control(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL).wrapping_add(a[0] & 0xf))
}

fn flags_at_control(_: &mut Engine, _: &[u32]) -> Ret {
    ret(CONTROL + 0x100)
}

fn answer_control(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL))
}

/// A fixed slot address the grid-array stand-in answers.
const SLOT: u32 = CONTROL + 0x200;

fn answer_slot(_: &mut Engine, _: &[u32]) -> Ret {
    ret(SLOT)
}

#[test]
fn fn_00452df0_compares_two_float_pairs() {
    Diff::new(entry!(0x0045_2df0, tes::fn_00452df0(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS), Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let a = e.mem.alloc(8);
            let b = e.mem.alloc(8);
            e.mem.set_u32(a, case.word(0));
            e.mem.set_u32(a + 4, case.word(1));
            e.mem.set_u32(b, case.word(1));
            e.mem.set_u32(b + 4, case.word(0));
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e40_stores_its_global() {
    Diff::new(entry!(0x0045_2e40, tes::fn_00452e40(u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            map_common(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e50_sets_the_grid_string_flag() {
    Diff::new(entry!(0x0045_2e50, tes::fn_00452e50(Ptr<tes::TES>)))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            let this = tes_object(e);
            e.mem.set_u8(this + 0x7d, 0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e70_reads_one_of_two_floats() {
    Diff::new(entry!(0x0045_2e70, tes::fn_00452e70(u8) -> f32))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_common(e);
            e.mem.set_f32(0x011f_940c, 1.5);
            e.mem.set_f32(0x011f_9410, -2.25);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00452e90_tests_the_script_context_flag() {
    Diff::new(entry!(0x0045_2e90, tes::fn_00452e90(Ptr) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x244, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_cancel_exterior_cell_loads_calls_the_loader() {
    Diff::new(entry!(
        0x0045_2eb0,
        tes::tes_cancel_exterior_cell_loads(Ptr<tes::TES>)
    ))
    .family(&CELL_REFS)
    .inputs(&[])
    .setup(|e, _| {
        map_common(e);
        let loader = e.mem.alloc(0x20);
        e.set_global(0x011c_9618, loader);
        e.register(0x0052_8540, nothing);
        let this = tes_object(e);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004536e0_reads_the_wind_speed() {
    Diff::new(entry!(0x0045_36e0, tes::fn_004536e0(Ptr) -> f32))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(sky + 0xcc, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453700_reads_the_wind_angle() {
    Diff::new(entry!(0x0045_3700, tes::fn_00453700(Ptr) -> f32))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(sky + 0xd0, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453720_finds_or_makes_the_collision_listener() {
    Diff::new(entry!(0x0045_3720, tes::fn_00453720() -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                e.set_global(0x011c_c224, 0x6000_0000u32);
            } else {
                e.set_global(0x011c_c224, 0u32);
                e.register(0x0040_1000, |_, _| ret(0x6100_0000));
                e.register(0x0062_3430, |_, a| ret(a[0] + 0x40));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454380_stores_a_byte() {
    Diff::new(entry!(0x0045_4380, tes::fn_00454380(Ptr, u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004543a0_reads_a_location_name() {
    Diff::new(entry!(0x0045_43a0, tes::fn_004543a0(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            e.register(0x0040_8da0, |_, a| ret(a[0] + 0x10));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454400_counts_the_reference_list() {
    Diff::new(entry!(0x0045_4400, tes::fn_00454400(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.map(CONTROL, 0x1000);
            e.mem.set_u32(CONTROL, case.word(0));
            e.register(0x005a_e380, answer_at_control);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454420_reads_an_interior_buffer_slot() {
    Diff::new(entry!(
        0x0045_4420,
        tes::fn_00454420(Ptr<tes::TES>, i32) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        let this = tes_object(e);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, buffer);
        for i in 0..4u32 {
            e.mem.set_u32(buffer + 4 * i, 0x1000 + i);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454440_stores_its_global() {
    Diff::new(entry!(0x0045_4440, tes::fn_00454440(u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            map_common(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454ae0_reads_the_havok_debug_setting() {
    Diff::new(entry!(0x0045_4ae0, tes::fn_00454ae0() -> u8))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            put_setting_u8(e, 0x0126_7b28, 1);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454af0_reads_a_setting_byte() {
    Diff::new(entry!(0x0045_4af0, tes::fn_00454af0(u32) -> u8))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            map_common(e);
            put_setting_u8(e, 0x0126_7b28, 0);
            vec![0x0126_7b28]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454b10_tests_the_cell_flag() {
    Diff::new(entry!(0x0045_4b10, tes::fn_00454b10(Ptr) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let cell = e.mem.alloc(0x40);
            e.mem.set_u8(cell + 0x24, case.word(0) as u8);
            vec![cell]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454b48_is_the_int3_padding() {
    Diff::new(entry!(0x0045_4b48, tes::fn_00454b48()))
        .family(&CELL_REFS)
        .inputs(&[])
        .expect_stops(|_| true)
        .run()
        .assert_same();
}

#[test]
fn fn_00454b50_reads_a_world_space_name() {
    Diff::new(entry!(0x0045_4b50, tes::fn_00454b50(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[])
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            e.register(0x0040_8da0, |_, a| ret(a[0] + 0x10));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454b70_tests_a_word() {
    Diff::new(entry!(0x0045_4b70, tes::fn_00454b70(Ptr) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 4, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The interior and exterior cell buffers.
// ---------------------------------------------------------------------------

/// A `TES` whose interior and exterior buffers have `interior` and `exterior` slots, the two
/// settings reading those counts, and the data handler a pointer.
fn buffered_tes(e: &mut Engine, interior: u32, exterior: u32) -> u32 {
    map_common(e);
    put_setting(e, 0x011c_3e38, interior);
    put_setting(e, 0x011c_3c90, exterior);
    e.set_global(0x011c_3f2c, 0x7000_0000u32);
    let this = tes_object(e);
    let interior_buffer = e.mem.alloc(4 * interior.max(1));
    let exterior_buffer = e.mem.alloc(4 * exterior.max(1));
    e.mem.set_u32(this + 0x38, interior_buffer);
    e.mem.set_u32(this + 0x3c, exterior_buffer);
    this
}

fn map_cell(e: &mut Engine, cell: u32) {
    if cell != 0 {
        e.map(cell, 0x1000);
    }
}

fn fill_slots(e: &mut Engine, slots: u32, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(slots + 4 * i as u32, *value);
    }
}

#[test]
fn fn_00454bd0_finds_a_cell_in_the_interior_buffer() {
    Diff::new(entry!(
        0x0045_4bd0,
        tes::fn_00454bd0(Ptr<tes::TES>, Ptr) -> bool
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x9999])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454c20_moves_or_inserts_in_the_interior_buffer() {
    Diff::new(entry!(0x0045_4c20, tes::fn_00454c20(Ptr<tes::TES>, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0x1000, 0x2000, 0x4000])])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 4);
            let buffer = e.mem.u32(this + 0x38);
            fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0]);
            e.register(0x0046_2290, nothing);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00454d50_unloads_unpinned_interior_cells() {
    Diff::new(entry!(
        0x0045_4d50,
        tes::fn_00454d50(Ptr<tes::TES>, u8) -> i32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        e.mem.set_u32(this + 0x34, 0x2000);
        let buffer = e.mem.u32(this + 0x38);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0]);
        e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x3000)));
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454e20_finds_a_cell_in_the_exterior_buffer() {
    Diff::new(entry!(
        0x0045_4e20,
        tes::fn_00454e20(Ptr<tes::TES>, Ptr) -> bool
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x9999])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454e70_inserts_into_the_exterior_buffer() {
    Diff::new(entry!(0x0045_4e70, tes::fn_00454e70(Ptr<tes::TES>, Ptr)))
        .family(&CELL_REFS)
        .translation_calls_plainly(&[0x0045_23c0])
        .inputs(&[Input::Of(&[0x1000, 0x3000, 0x4000])])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 9);
            put_setting(e, 0x011c_63cc, 3);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x28, 0);
            e.mem.set_u32(this + 0x2c, 0);
            e.mem.set_u32(this + 0x30, 0);
            let buffer = e.mem.u32(this + 0x3c);
            fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0, 0, 0, 0, 0, 0]);
            for cell in [0x1000u32, 0x2000, 0x3000, 0x4000] {
                map_cell(e, cell);
                let state = if cell == 0x2000 { 6 } else { 4 };
                e.mem.set_u8(cell + 0x26, state);
            }
            e.register(0x0046_2290, nothing);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_sort_exterior_buffer_moves_near_cells_first() {
    Diff::new(entry!(
        0x0045_4fc0,
        tes::tes_sort_exterior_buffer(Ptr<tes::TES>)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 9);
        put_setting(e, 0x011c_63cc, 1);
        e.mem.set_u32(this + 0x24, 0);
        e.mem.set_u32(this + 0x28, 0);
        e.mem
            .set_u32(this + 0x2c, if case.word(0) != 0 { 0 } else { 1 });
        e.mem.set_u32(this + 0x30, 0);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0, 0x1000, 0x2000, 0x3000, 0x4000, 0, 0, 0, 0]);
        for (cell, x) in [(0x1000u32, 0i32), (0x2000, 1), (0x3000, 2), (0x4000, 3)] {
            map_cell(e, cell);
            e.mem.set_u32(cell + 0x28, x as u32);
        }
        // The x getter reads the cell's own word, the y getter a constant.
        e.register(0x0054_4c30, |e, a| ret(e.mem.u32(a[0] + 0x28)));
        e.register(0x0054_4c60, |_, _| ret(0));
        e.register(0x00ec_7230, nothing);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455130_moves_a_cell_to_the_end_of_its_run() {
    Diff::new(entry!(0x0045_5130, tes::fn_00455130(Ptr<tes::TES>, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1000, 0x2000, 0x4000])])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 5);
            let buffer = e.mem.u32(this + 0x3c);
            fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0, 0]);
            for cell in [0x1000u32, 0x2000, 0x3000] {
                map_cell(e, cell);
                e.mem.set_u8(cell + 0x26, 4);
            }
            e.register(0x0045_0ff0, |_, a| ret(u32::from(a[0] == 0x2000)));
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455200_unloads_the_exterior_buffer() {
    Diff::new(entry!(
        0x0045_5200,
        tes::fn_00455200(Ptr<tes::TES>, u8, Ptr) -> i32
    ))
    .family_with_doubles(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_11e0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        let buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, buffer, &[0x1000, 0x2000, 0, 0x3000]);
        for cell in [0x1000u32, 0x2000, 0x3000] {
            map_cell(e, cell);
            e.mem
                .set_u8(cell + 0x26, if cell == 0x1000 { 6 } else { 4 });
        }
        e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x3000)));
        e.register(0x0054_ddd0, |_, _| ret(0));
        e.register(0x0046_2290, nothing);
        vec![this, case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455330_removes_a_cell_from_the_interior_buffer() {
    Diff::new(entry!(0x0045_5330, tes::fn_00455330(Ptr<tes::TES>, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 4);
            let buffer = e.mem.u32(this + 0x38);
            fill_slots(e, buffer, &[0x1000, 0x2000, 0x3000, 0x4000]);
            e.register(0x0046_2290, nothing);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_add_to_buffer_chooses_the_buffer() {
    Diff::new(entry!(
        0x0045_4b90,
        tes::tes_add_to_buffer(Ptr<tes::TES>, Ptr)
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_23c0])
    .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 9);
        put_setting(e, 0x011c_63cc, 1);
        let interior_buffer = e.mem.u32(this + 0x38);
        let exterior_buffer = e.mem.u32(this + 0x3c);
        fill_slots(e, interior_buffer, &[0, 0, 0, 0]);
        fill_slots(e, exterior_buffer, &[0; 9]);
        let cell = case.word(0);
        if cell != 0 {
            map_cell(e, cell);
            e.mem.set_u8(cell + 0x24, u8::from(cell == 0x1000));
            e.mem.set_u8(cell + 0x26, 4);
        }
        e.register(0x0046_2290, nothing);
        vec![this, cell]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00455400_chooses_the_sky_mode() {
    Diff::new(entry!(0x0045_5400, tes::fn_00455400(Ptr<tes::TES>, Ptr)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x008d_8520])
        .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
        .setup(|e, case| {
            let this = tes_object(e);
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x68, sky);
            e.mem.set_u32(sky + 0xf8, 1);
            let cell = case.word(0);
            if cell != 0 {
                map_cell(e, cell);
                e.mem.set_u8(cell + 0x24, 0x81);
            }
            e.register(0x008d_8520, |_, a| ret(a[0]));
            e.register(0x0047_6c90, |_, a| ret(a[0]));
            e.register(0x0063_a3f0, nothing);
            vec![this, cell]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455600_answers_the_list_head() {
    Diff::new(entry!(0x0045_5600, tes::fn_00455600(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x140);
            vec![this.wrapping_add(case.word(0) & 0xf)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455620_tests_a_quest_flag() {
    Diff::new(entry!(0x0045_5620, tes::fn_00455620(Ptr) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x80);
            e.map(CONTROL, 0x1000);
            e.mem.set_u8(CONTROL + 0x100, case.word(0) as u8);
            e.register(0x005a_8080, flags_at_control);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The grid: the world every grid function runs in.
// ---------------------------------------------------------------------------

/// Registers a do-nothing double at each address.
fn silence(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register(addr, nothing);
    }
}

/// The TES singleton's world: settings, a `TES` with a grid and buffers, the exterior loader, the
/// script context, the player and a world space. Returns the `TES`.
fn grid_world(e: &mut Engine) -> u32 {
    map_common(e);
    put_setting(e, 0x011c_63cc, 5);
    put_setting(e, 0x011c_3e38, 4);
    put_setting(e, 0x011c_3c90, 9);
    put_setting(e, 0x011c_3ea4, 1);
    put_setting(e, 0x011c_9670, 1);
    put_setting(e, 0x011c_3d40, 0);
    put_setting_f32(e, 0x011c_5724, 1.0);
    put_setting_f32(e, 0x011c_3e7c, 1.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_7a10, 4096.0);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_7a3c, 4096.0);
    e.mem.set_f32(0x0101_7a38, 3072.0);
    e.mem.set_f32(0x011f_940c, 1.5);
    e.mem.set_f32(0x011f_9410, 2.5);
    e.mem.set_f32(0x011f_4980, 0.0);
    e.mem.set_f32(0x011f_4984, 0.0);
    let context = e.mem.alloc(0x300);
    e.set_global(0x011d_df38, context);
    e.set_global(0x011d_ea10, 0);
    let this = tes_object(e);
    e.mem.set_u32(this + 0x24, 0);
    e.mem.set_u32(this + 0x28, 0);
    e.mem.set_u32(this + 0x2c, 0);
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u32(this + 0x48, 0x7fff_ffff);
    e.mem.set_u32(this + 0x4c, 0x7fff_ffff);
    e.mem.set_u32(this + 0x88, 0x7200_0000);
    let grid = e.mem.u32(this + 0x08);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(grid, vtable);
    e.mem.set_u32(vtable + 0x10, 0x00ff_4100);
    e.register(0x00ff_4100, nothing);
    let loader = e.mem.alloc(0x40);
    e.set_global(0x011c_9618, loader);
    e.set_global(0x011c_3f2c, 0x7000_0000);
    e.set_global(0x011d_ea10, this);
    let player = e.mem.alloc(0x40);
    e.set_global(0x011d_ea3c, player);
    let player_vtable = e.mem.alloc(0x210);
    e.mem.set_u32(player, player_vtable);
    e.mem.set_u32(player_vtable + 0x1f4, 0x00ff_4200);
    e.register(0x00ff_4200, |_, _| ret(0x7300_0000));
    e.set_global(0x011f_11a0, 0x7600_0000);
    e.map(0x7500_0000, 0x1000);
    e.map(0x7700_0000, 0x1000);
    e.mem.set_u32(0x011c_a0d8, 0x7700_0000);
    e.mem.set_u32(0x7700_0000, 0x7800_0000);
    this
}

/// The doubles a grid function's work is handed to.
const GRID_DOUBLES: &[u32] = &[
    0x0054_ca00,
    0x0047_0470,
    0x0045_c840,
    0x0045_c780,
    0x0062_8da0,
    0x0062_71b0,
    0x0040_6d90,
    0x0070_5e80,
    0x0052_85a0,
    0x0052_8110,
    0x0052_81f0,
    0x0052_82d0,
    0x0046_0140,
    0x0040_fbf0,
    0x0040_fba0,
    0x00ec_17c0,
    0x0070_2680,
    0x0086_ff70,
    0x0054_6c20,
    0x0052_6270,
    0x0054_7610,
    0x0058_eeb0,
    0x00b5_ddf0,
    0x00b5_fd60,
    0x00b5_d180,
    0x00b4_f5c0,
    0x00b4_f9a0,
    0x00b6_5570,
    0x00b6_31d0,
    0x00b6_2a20,
    0x0045_3940,
    0x0095_0bb0,
    0x00b5_cbd0,
    0x008d_7dc0,
    0x00c3_dfa0,
    0x0045_cda0,
    0x0070_0960,
    0x0097_5f90,
    0x0097_2d30,
    0x0097_2bb0,
    0x0046_0360,
    0x0054_5cf0,
    0x00a5_a040,
    0x00a5_9c60,
    0x0054_ba80,
    0x004b_aec0,
    0x0070_38b0,
    0x006c_0720,
    0x006c_39c0,
    0x0066_4cd0,
    0x00a6_1cd0,
    0x0047_6c90,
    0x00c6_6300,
    0x00c6_6310,
    0x00c6_b540,
    0x00c6_8f00,
    0x0068_a830,
    0x0062_f460,
    0x006f_ca90,
    0x0058_6170,
    0x004f_d3e0,
    0x0045_bb80,
    0x005f_36f0,
    0x0042_ce10,
    0x004b_a490,
    0x0058_75a0,
    0x0047_c850,
    0x0086_1ea0,
    0x0087_27b0,
    0x0085_8af0,
    0x0085_f850,
    0x0084_92b0,
    0x005a_e3d0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0042_5fd0,
    0x0055_7090,
    0x0054_ddd0,
    0x006f_ce00,
];

/// A pointer to two floats (a position).
fn position(e: &mut Engine, x: f32, y: f32) -> u32 {
    let pos = e.mem.alloc(8);
    e.mem.set_f32(pos, x);
    e.mem.set_f32(pos + 4, y);
    pos
}

#[test]
fn fn_00452580_follows_the_position_across_the_grid() {
    Diff::new(entry!(
        0x0045_2580,
        tes::tes_update_current_grid_cell(Ptr<tes::TES>, Ptr, u8) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .translation_calls_plainly(&[0x0045_1900, 0x0045_15a0, 0x0045_23c0])
    .goes_by_address(&[0x008d_8520])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(e, GRID_DOUBLES);
        e.map(0x7000_0000, 0x1000);
        e.map(0x7400_0000, 0x1000);
        e.register(0x004f_d3e0, |_, _| ret(0));
        e.register(0x0046_0140, |_, _| ret(0x7400_0000));
        e.register(0x004ba490, |_, _| ret(0x7500_0000));
        e.register(0x005a_c740, |_, _| ret(0));
        let (pos, flag) = match case.word(0) {
            0 => (position(e, 2048.0, 2048.0), 0),
            1 => {
                e.mem.set_u32(this + 0x24, 0x7fff_ffff);
                e.mem.set_u32(this + 0x28, 0x7fff_ffff);
                (position(e, 2048.0, 2048.0), 0)
            }
            _ => (position(e, 7000.0, 7000.0), 1),
        };
        vec![this, pos, flag]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452ed0_tests_all_cells_loaded() {
    Diff::new(entry!(
        0x0045_2ed0,
        tes::tes_all_cells_in_grid_loaded(Ptr<tes::TES>) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(
            e,
            &[
                0x004f_d3e0,
                0x004b_a490,
                0x0058_75a0,
                0x0042_5fd0,
                0x0054_ddd0,
            ],
        );
        e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
        e.map(CONTROL, 0x1000);
        e.register(0x004b_a490, answer_slot);
        match case.word(0) {
            0 => e.mem.set_u32(SLOT, 0),
            1 => {
                let cell = e.mem.alloc(0x40);
                e.mem.set_u8(cell + 0x26, 6);
                e.mem.set_u32(SLOT, cell);
                let buffer = e.mem.u32(this + 0x3c);
                e.mem.set_u32(buffer, cell);
            }
            _ => {
                let cell = e.mem.alloc(0x40);
                e.mem.set_u8(cell + 0x26, 4);
                e.mem.set_u32(SLOT, cell);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00452ff0_loads_the_grid_array() {
    Diff::new(entry!(0x0045_2ff0, tes::tes_grid_array_load(Ptr<tes::TES>)))
        .family_with_doubles(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .translation_calls_plainly(&[
            0x0045_1010,
            0x0045_34f0,
            0x0045_1a50,
            0x0045_0fd0,
            0x0045_1570,
            0x0045_1520,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = grid_world(e);
            put_setting(e, 0x011c_63cc, 0);
            silence(e, GRID_DOUBLES);
            e.mem.set_u32(0x011c_3f2c, 0x7000_0000);
            let handler = e.mem.alloc(0x20);
            e.set_global(0x011c_3f2c, handler);
            e.map(0x7500_0000, 0x1000);
            e.register(0x004f_d3e0, |_, _| ret(0));
            e.register(0x0046_1c20, |_, _| ret(0));
            e.register(0x004ba490, |_, _| ret(0x7500_0000));
            e.map(CONTROL, 0x1000);
            e.set_global(CONTROL, case.word(0));
            e.register(0x0070_5e80, answer_control);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453550_updates_the_world() {
    Diff::new(entry!(0x0045_3550, tes::fn_00453550(Ptr<tes::TES>, f32)))
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = grid_world(e);
            silence(e, GRID_DOUBLES);
            silence(
                e,
                &[
                    0x00c4_68c0,
                    0x00c7_4550,
                    0x0045_3860,
                    0x0055_1890,
                    0x004b_a9a0,
                    0x0045_37b0,
                    0x0087_aa90,
                    0x0062_3640,
                    0x0070_50d0,
                    0x0084_d030,
                    0x0063_ac70,
                    0x0097_5080,
                    0x0096_11e0,
                    0x00a5_9c60,
                    0x0043_d410,
                ],
            );
            let sky = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x68, sky);
            e.map(CONTROL, 0x1000);
            e.set_global(CONTROL, u32::from(case.f32(0) != 0.0));
            e.register(0x0070_50d0, answer_control);
            vec![this, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_update_cell_main_thread_updates_the_sky_and_temp_nodes() {
    Diff::new(entry!(
        0x0045_37c0,
        tes::tes_update_cell_main_thread(Ptr<tes::TES>)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(
            e,
            &[
                0x0070_50d0,
                0x0084_d030,
                0x0045_3850,
                0x0063_ac70,
                0x0096_11e0,
                0x00a5_9c60,
                0x0043_d410,
            ],
        );
        e.mem.set_u32(0x011f_6394, 0x7900_0000);
        e.mem.set_f32(0x011c_3c08, 0.25);
        let sky = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x68, sky);
        e.map(CONTROL, 0x1000);
        e.set_global(CONTROL, case.word(0));
        e.register(0x0070_50d0, answer_control);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The cell switches and the debug run.
// ---------------------------------------------------------------------------

fn interior_word(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(0x34)))
}

/// The exe's rounded float-to-int, as a stand-in: nearest, ties to even.
fn rounded_answer(_: &mut Engine, a: &[u32]) -> Ret {
    let value = f32::from_bits(a[0]) as f64;
    ret(value.round() as i32 as u32)
}

fn land_height_answer(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_f32(a[2], 12.5);
    ret(1)
}

#[test]
fn tes_get_current_cell_finds_the_centre_cell() {
    Diff::new(entry!(
        0x0045_7070,
        tes::tes_get_current_cell(Ptr<tes::TES>) -> u32
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900, 0x0045_34f0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = grid_world(e);
        grid_lookup(e, 0);
        e.register(0x005f_36f0, interior_word);
        match case.word(0) {
            0 => {}
            1 => e.mem.set_u32(this + 0x24, 0x7fff_ffff),
            _ => e.mem.set_u32(this + 0x34, 0x5500_0000),
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004570d0_asks_the_loaded_cells() {
    Diff::new(entry!(
        0x0045_70d0,
        tes::fn_004570d0(Ptr<tes::TES>, Ptr, u32, u32, f32) -> u8
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, CONTROL])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, 1);
        e.register(0x005f_36f0, interior_word);
        e.register(0x004b_a490, answer_slot);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(SLOT, cell);
        e.register(0x0055_3bf0, answer_control);
        vec![this, case.word(0), 1, 2, 0.5f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004571c0_picks_and_asks_the_loaded_cells() {
    Diff::new(entry!(
        0x0045_71c0,
        tes::fn_004571c0(Ptr<tes::TES>, Ptr, u32, u32, f32, u8) -> bool
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, CONTROL]), Input::Flag])
    .setup(|e, case| {
        let this = grid_world(e);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, 1);
        e.register(0x005f_36f0, interior_word);
        e.register(0x004b_a490, answer_slot);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(SLOT, cell);
        e.register(0x0055_3d00, answer_control);
        silence(e, &[0x0070_5fc0, 0x00e9_8e20]);
        vec![this, case.word(0), 1, 2, 0.5f32.to_bits(), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004572e0_reads_the_land_height() {
    Diff::new(entry!(
        0x0045_72e0,
        tes::fn_004572e0(Ptr<tes::TES>, Ptr, Ptr) -> bool
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900, 0x0045_11e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_f180, land_height_answer);
        let pos = position(e, 1.5, -2.5);
        let out = e.mem.alloc(4);
        e.mem.set_f32(0x0101_7824, -1.0e30);
        vec![this, pos, out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004573f0_reads_a_land_point() {
    Diff::new(entry!(
        0x0045_73f0,
        tes::fn_004573f0(Ptr<tes::TES>, Ptr, Ptr, u32) -> bool
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900, 0x0045_11e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_d2e0, |_, _| ret(1));
        let pos = position(e, 1.5, -2.5);
        let out = e.mem.alloc(12);
        vec![this, pos, out, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00457520_asks_the_land_with_one_output() {
    Diff::new(entry!(
        0x0045_7520,
        tes::fn_00457520(Ptr<tes::TES>, Ptr, u32) -> u8
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900, 0x0045_11e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_f570, |_, _| ret(0x42));
        let pos = position(e, 1.5, -2.5);
        vec![this, pos, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00457620_asks_the_land() {
    Diff::new(entry!(
        0x0045_7620,
        tes::fn_00457620(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900, 0x0045_11e0])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        map_cell(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_f0e0, |_, _| ret(0x77));
        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00457720_caches_the_land_query() {
    Diff::new(entry!(
        0x0045_7720,
        tes::fn_00457720(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_a5e0, |_, _| ret(0x55));
        e.mem.set_u32(0x0118_608c, 0);
        e.mem.set_u32(0x011c_3ef8, 0);
        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00457880_reads_the_cached_query_byte() {
    Diff::new(entry!(
        0x0045_7880,
        tes::fn_00457880(Ptr<tes::TES>, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_1900])
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|e, case| {
        let this = grid_world(e);
        e.register(0x0040_6d90, rounded_answer);
        grid_lookup(e, case.word(0));
        e.register(0x0054_6fb0, |_, _| ret(0x5000_0000));
        e.register(0x0053_a5e0, |_, _| ret(0x55));
        e.register(0x0054_1570, |_, _| ret(9));
        let pos = position(e, 1.5, -2.5);
        vec![this, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004578c0_subtracts_two_points() {
    Diff::new(entry!(
        0x0045_78c0,
        tes::fn_004578c0(
            Ptr<engine_typed::culling::layout::NiPoint3>,
            Ptr<engine_typed::culling::layout::NiPoint3>,
        ) -> Ptr<engine_typed::culling::layout::NiPoint3>
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(FLOAT_WORDS), Input::Of(FLOAT_WORDS)])
    .setup(|e, case| {
        let a = e.mem.alloc(12);
        let b = e.mem.alloc(12);
        for i in 0..3u32 {
            e.mem.set_u32(a + 4 * i, case.word(0).wrapping_add(i));
            e.mem.set_u32(b + 4 * i, case.word(1).wrapping_sub(i));
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_point3_unitize_get_length_scales_a_vector() {
    Diff::new(entry!(
        0x0045_7910,
        tes::ni_point3_unitize_get_length(Ptr<engine_typed::culling::layout::NiPoint3>) -> f32
    ))
    .family(&CELL_REFS)
    .translation_calls_plainly(&[0x0045_7990])
    .inputs(&[Input::Of(FLOAT_WORDS)])
    .setup(|e, case| {
        map_common(e);
        e.mem.set_f64(0x0101_7cf8, 1.0e-6);
        e.register(0x0045_79e0, |_, a: &[u32]| Ret {
            st0: f64::from(f32::from_bits(a[0])).sqrt(),
            ..Ret::default()
        });
        let point = e.mem.alloc(12);
        e.mem.set_u32(point, case.word(0));
        e.mem.set_u32(point + 4, case.word(0) / 2);
        e.mem.set_u32(point + 8, case.word(0) / 3);
        vec![point]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_004567e0_reads_a_count() {
    Diff::new(entry!(0x0045_67e0, tes::fn_004567e0(Ptr) -> u16))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x50);
            e.mem.set_u16(this + 0x40, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004567b0_reads_the_geometry_count() {
    Diff::new(entry!(0x0045_67b0, tes::fn_004567b0(Ptr) -> u16))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[])
        .setup(|e, _| {
            let this = e.mem.alloc(0xc0);
            let data = e.mem.alloc(0x50);
            e.map(0x5100_0000, 0x1000);
            e.mem.set_u32(this + 0xb8, data);
            e.mem.set_u32(data, 0x5100_0000);
            e.mem.set_u16(0x5100_0040, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_get_face_count_walks_the_children() {
    Diff::new(entry!(
        0x0045_6670,
        tes::tes_get_face_count(Ptr<tes::TES>, Ptr, u8) -> i32
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = tes_object(e);
        let node = e.mem.alloc(0x20);
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.register(0x0043_b480, child_count_answer);
        e.register(0x0043_b4a0, child_at_answer);
        e.register(0x0063_3c90, nothing);
        e.register(0x0045_cec0, nothing);
        e.register(0x0045_6610, answer_control);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(CONTROL, node);
        e.mem.set_u32(CONTROL + 4, a);
        e.mem.set_u32(CONTROL + 8, b);
        // Both children answer a node vtable slot 0xc; b is a geometry (slot 0x1c) with faces.
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(a, vtable);
        e.mem.set_u32(b, vtable);
        e.mem.set_u32(vtable + 0xc, 0x00ff_4300);
        e.mem.set_u32(vtable + 0x1c, 0x00ff_4310);
        e.register(0x00ff_4300, |_, a| ret(a[0]));
        e.register(0x00ff_4310, |_, a| ret(a[0]));
        let data = e.mem.alloc(0x50);
        e.map(0x5200_0000, 0x1000);
        e.mem.set_u32(b + 0xb8, data);
        e.mem.set_u32(data, 0x5200_0000);
        e.mem.set_u16(0x5200_0040, 7);
        vec![this, node, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_remove_texture_image_removes_a_lone_texture() {
    Diff::new(entry!(
        0x0045_6800,
        tes::tes_remove_texture_image(Ptr<tes::TES>, Ptr, u32) -> bool
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0055_9450, 0x0072_6070])
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        let this = tes_object(e);
        let name = e.mem.alloc(0x10);
        e.register(0x0063_3c90, nothing);
        e.register(0x0045_cec0, nothing);
        e.register(0x00a6_1b90, |e, a| {
            let found = e.mem.u32(CONTROL);
            e.mem.set_u32(a[1], found);
            Ret::default()
        });
        e.register(0x00a6_1f30, nothing);
        e.map(CONTROL, 0x1000);
        let texture = e.mem.alloc(8);
        e.mem.set_u32(CONTROL, texture);
        e.mem.set_u32(texture + 4, case.word(0));
        vec![this, name, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_create_texture_image_makes_or_finds_a_texture() {
    Diff::new(entry!(
        0x0045_68c0,
        tes::tes_create_texture_image(Ptr<tes::TES>, Ptr, Ptr, u8, u8)
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        map_common(e);
        let this = tes_object(e);
        e.map(CONTROL, 0x1000);
        let name = e.mem.alloc(0x10);
        let out = e.mem.alloc(8);
        e.mem.set_u32(CONTROL, case.word(0));
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(CONTROL));
            Ret::default()
        });
        e.register(0x00a6_1b90, |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(CONTROL));
            Ret::default()
        });
        e.register(0x0045_6a20, |_, _| ret(1));
        e.register(0x0043_8170, |_, a| ret(a[0]));
        e.register(0x00a5_fd70, |_, _| ret(0x5300_0000));
        e.register(0x0043_81b0, nothing);
        e.register(0x00a6_1c50, nothing);
        e.register(0x005b_5e40, nothing);
        e.mem.set_u32(0x011a_9598, 0);
        vec![this, name, out, case.word(1), 0]
    })
    .run()
    .assert_same();
}

const ANSWERS: u32 = CONTROL + 0x100;

fn child_count_answer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[0] == e.mem.u32(CONTROL) { 2 } else { 0 })
}

fn child_at_answer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] == 0 {
        e.mem.u32(CONTROL + 4)
    } else {
        e.mem.u32(CONTROL + 8)
    })
}

fn answer_answers(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS))
}

/// The world the real `00451900` reads: the grid slot holds `cell`, the world space is set and
/// the data handler's lookup answers 0.
fn grid_lookup(e: &mut Engine, cell: u32) {
    e.map(CONTROL, 0x1000);
    e.register(0x004b_a490, answer_slot);
    e.mem.set_u32(SLOT, cell);
    e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
    e.register(0x0046_1c20, |_, _| ret(0));
}

#[test]
fn fn_00453dc0_switches_the_loaded_cell() {
    Diff::new(entry!(
        0x0045_3dc0,
        tes::fn_00453dc0(Ptr<tes::TES>, Ptr, Ptr)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .translation_calls_plainly(&[
        0x0045_1010,
        0x0045_15a0,
        0x0045_23c0,
        0x0045_0b80,
        0x0045_0dd0,
    ])
    .goes_by_address(&[0x008d_8520])
    .expect_stops(|case| case.word(0) == 1)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(e, GRID_DOUBLES);
        e.map(0x7000_0000, 0x1000);
        e.map(CONTROL, 0x1000);
        e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
        e.register(0x004ba490, |_, _| ret(0x7500_0000));
        e.register(0x0045_1530, |_, _| ret(0));
        e.register(0x005f_36f0, answer_answers);
        let cell = e.mem.alloc(0x100);
        e.mem.set_u8(cell + 0x24, 1);
        e.mem
            .set_u32(CONTROL + 0x100, if case.word(0) == 0 { cell } else { 0 });
        let pos = position(e, 2048.0, 2048.0);
        vec![this, cell, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00454450_leaves_the_interior() {
    Diff::new(entry!(0x0045_4450, tes::fn_00454450(Ptr<tes::TES>, Ptr)))
        .family_with_doubles(&CELL_REFS)
        .translation_calls_plainly(&[0x0045_1900, 0x0045_1010, 0x0045_1590, 0x0045_1cf0])
        .goes_by_address(&[
            0x008d_8520,
            0x0055_9450,
            0x0044_ddc0,
            0x0084_e3a0,
            0x0041_6870,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            let this = grid_world(e);
            silence(e, GRID_DOUBLES);
            e.map(0x7000_0000, 0x1000);
            e.register(0x004f_d3e0, |_, _| ret(0x7200_0000));
            e.register(0x004ba490, |_, _| ret(0x7500_0000));
            e.register(0x005f_36f0, |_, _| ret(0));
            e.register(0x0045_1530, |_, _| ret(0));
            e.register(0x0070_ec90, |_, _| ret(0x5a00_0000));
            silence(
                e,
                &[
                    0x0067_33e0,
                    0x0058_eeb0,
                    0x00b5_8070,
                    0x006f_cdb0,
                    0x0045_c840,
                    0x0045_c780,
                    0x0045_cda0,
                    0x0057_d0a0,
                    0x0097_5f90,
                    0x0097_2d30,
                    0x0097_2bb0,
                    0x0044_edb0,
                    0x0063_ddb0,
                    0x0082_5c00,
                    0x00a5_a040,
                    0x0070_38b0,
                    0x0040_8da0,
                    0x0052_d3b0,
                    0x006c_0720,
                    0x006c_39c0,
                    0x0070_0960,
                ],
            );
            e.map(0x7400_0000, 0x1000);
            e.register(0x0058_6170, |_, _| ret(0x7400_0000));
            e.register(0x0040_8da0, |_, _| ret(0x7400_0000));
            let shadow_node = e.mem.alloc(0x100);
            e.mem.set_u32(0x011f_91c8, shadow_node);
            let pos = position(e, 2048.0, 2048.0);
            vec![this, pos]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_test_all_cells_starts_and_stops_the_run() {
    Diff::new(entry!(
        0x0045_56d0,
        tes::tes_test_all_cells(Ptr<tes::TES>, i32)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0xffff_ffff, 0])])
    .setup(|e, case| {
        let this = grid_world(e);
        silence(e, &[0x0043_b2b0]);
        e.mem.set_u8(this + 0x51, 0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

fn interior_from_control(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(a[0] != 0 && e.mem.u32(CONTROL) != 0))
}

#[test]
fn fn_00453490_tests_the_cell_in_the_buffer() {
    Diff::new(entry!(
        0x0045_3490,
        tes::fn_00453490(Ptr<tes::TES>, Ptr) -> u8
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x1000]), Input::Flag])
    .setup(|e, case| {
        let this = buffered_tes(e, 4, 4);
        map_cell(e, 0x1000);
        e.map(CONTROL, 0x1000);
        e.set_global(CONTROL, case.word(1));
        let interior = e.mem.u32(this + 0x38);
        let exterior = e.mem.u32(this + 0x3c);
        e.mem.set_u32(interior, 0x1000);
        e.mem.set_u32(exterior, 0x1000);
        e.register(0x0042_5fd0, interior_from_control);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00453500_sets_or_clears_the_script_context_bit() {
    Diff::new(entry!(0x0045_3500, tes::fn_00453500(Ptr, u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x244, 0x31);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00453a80_takes_a_cell_to_unload() {
    Diff::new(entry!(0x0045_3a80, tes::fn_00453a80(Ptr<tes::TES>) -> bool))
        .family(&CELL_REFS)
        .translation_calls_plainly(&[0x0045_11e0])
        .goes_by_address(&[0x0084_e3a0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = buffered_tes(e, 4, 5);
            put_setting(e, 0x011c_63cc, 5);
            e.mem
                .set_u32(this + 0x34, if case.word(0) != 0 { 0x3000 } else { 0 });
            let interior = e.mem.u32(this + 0x38);
            let exterior = e.mem.u32(this + 0x3c);
            fill_slots(e, interior, &[0x1000, 0x2000, 0, 0]);
            fill_slots(e, exterior, &[0x4000, 0x5000, 0, 0, 0]);
            for cell in [0x1000u32, 0x2000, 0x3000, 0x4000, 0x5000] {
                map_cell(e, cell);
                e.mem.set_u8(cell + 0x26, 4);
            }
            e.register(0x0055_7090, |_, a| ret(u32::from(a[0] == 0x5000)));
            e.register(0x0046_2290, nothing);
            e.register(0x004f_d3e0, |_, _| ret(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00455490_runs_the_script_pass_once() {
    Diff::new(entry!(0x0045_5490, tes::fn_00455490(Ptr<tes::TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0, 0x0072_6070])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = grid_world(e);
            e.mem.set_u8(0x011c_3ed1, 0);
            e.map(CONTROL, 0x1000);
            e.set_global(CONTROL, case.word(0));
            e.register(0x005a_c740, answer_control);
            e.register(0x0040_fbf0, nothing);
            e.register(0x0040_fba0, nothing);
            e.register(0x0054_c740, nothing);
            e.register(0x0056_5870, nothing);
            let handler = e.mem.alloc(0x200);
            e.set_global(0x011c_3f2c, handler);
            let player = e.mem.alloc(0x40);
            e.set_global(0x011d_ea3c, player);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x34, 0x5500_0000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
