//! The differential tests of `engine_typed::cell_refs::tes_p2` (batch cell-025, `00457a00` to
//! `00459100`): the geometry-copy helpers, the loading-menu glue, `TES::SetWorldSpace`, the pick
//! code and its vector helpers, the `TES::DeadCount` list and the debug temp node, each against
//! its translation.
//!
//! Every test builds its world from scratch: the globals a function reads are mapped and set, the
//! objects it follows are allocated with their fields written, and every callee it hands work to
//! is either a stand-in registered in the setup or a translation that runs as itself. `CONTROL`
//! is a mapped page of words the stand-ins answer from: a `fn` item can't capture the setup's
//! allocations, so the setup writes what they should answer there.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::tes::TES;
use engine_typed::cell_refs::tes_p2;
use engine_typed::cell_refs::CELL_REFS;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A page of words the stand-ins read, written by each setup.
const CONTROL: u32 = 0x0300_0000;

/// Float bit patterns for a swept argument.
const FLOAT_WORDS: &[u32] = &[0x3f80_0000, 0x4000_0000, 0x7fc0_0000, 0x8000_0000];

fn zero(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn one(_: &mut Engine, _: &[u32]) -> Ret {
    ret(1)
}

fn two(_: &mut Engine, _: &[u32]) -> Ret {
    ret(2)
}

/// Answers its first argument (what a plain identity does).
fn same_first(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

/// The stored pointer of the `NiPointer` at its first argument.
fn read_cell(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]))
}

/// The word at `+0x20` of its first argument.
fn read_20(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 0x20))
}

/// The word at `+4` of its first argument.
fn read_4(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 4))
}

/// The word at `+0xc` of its first argument.
fn read_c(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 0xc))
}

/// Writes the second argument into the first (a constructor or assignment of a `NiPointer`).
fn store_second_in_first(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    Ret::default()
}

/// The value of an INI setting: the word after the setting object.
fn setting_value(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0] + 4)
}

fn answer_control(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL))
}

fn answer_control_4(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 4))
}

fn answer_control_8(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 8))
}

fn answer_control_12(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 12))
}

fn answer_control_16(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 16))
}

fn answer_control_20(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 20))
}

fn answer_control_24(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 24))
}

fn answer_control_28(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 28))
}

fn answer_control_32(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 32))
}

/// The word `CONTROL` holds, stored at the first argument.
fn write_control(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], e.mem.u32(CONTROL));
    Ret::default()
}

/// The word `CONTROL + 8` holds, stored at the second argument (a copy constructor's target).
fn write_second_control_8(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[1], e.mem.u32(CONTROL + 8));
    Ret::default()
}

/// Child `index` of a child list: child 1 from `CONTROL + 8`, child 0 null.
fn child_at_control(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] == 1 { e.mem.u32(CONTROL + 8) } else { 0 })
}

/// `CONTROL + 4` when the argument is `CONTROL` (a shape's data for its geometry), else 0.
fn shape_of_geometry(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[0] == e.mem.u32(CONTROL) {
        e.mem.u32(CONTROL + 4)
    } else {
        0
    })
}

/// Copies the 16 bytes at the second argument to the first (a `hkVector4` copy).
fn copy_vector(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..4u32 {
        let value = e.mem.u32(a[1] + 4 * i);
        e.mem.set_u32(a[0] + 4 * i, value);
    }
    Ret::default()
}

/// The absolute value of the first argument.
fn abs_answer(_: &mut Engine, a: &[u32]) -> Ret {
    ret((a[0] as i32).wrapping_abs() as u32)
}

/// The exe's rounded float-to-int: nearest, ties away from zero.
fn rounded_answer(_: &mut Engine, a: &[u32]) -> Ret {
    ret((f32::from_bits(a[0]).round() as i32) as u32)
}

/// Writes three words at the second argument from `CONTROL + 0x40` and answers it (a vector
/// difference).
fn subtract_answer(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..3u32 {
        let value = e.mem.u32(CONTROL + 0x40 + 4 * i);
        e.mem.set_u32(a[1] + 4 * i, value);
    }
    ret(a[1])
}

/// The shared zero vector: `CONTROL + 0x800`, which setups leave zeroed.
fn zero_vector(_: &mut Engine, _: &[u32]) -> Ret {
    ret(CONTROL + 0x800)
}

/// Maps every page these functions' globals and settings live in.
fn map_common(e: &mut Engine) {
    for page in [
        0x0101_7000,
        0x011a_d000,
        0x011c_3000,
        0x011c_6000,
        0x011d_9000,
        0x011d_a000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
}

/// A `TES` object of its own with the fields these tests set.
fn tes_object(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xc4);
    let grid = e.mem.alloc(0x28);
    e.mem.set_u32(this + 0x08, grid);
    this
}

/// A vtable object with `slot` set to `target`.
fn vtable_with(e: &mut Engine, size: u32, slot: u32, target: u32) -> u32 {
    let vtable = e.mem.alloc(size);
    e.mem.set_u32(vtable + slot, target);
    vtable
}

/// Registers a do-nothing double at each address.
fn silence(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register(addr, zero);
    }
}

/// Writes a float's bits at `at`.
fn put_f32(e: &mut Engine, at: u32, value: f32) {
    e.mem.set_f32(at, value);
}

// ---------------------------------------------------------------------------
// The geometry-copy helpers.
// ---------------------------------------------------------------------------

#[test]
fn fn_00457b80_masks_the_word_at_e() {
    Diff::new(entry!(0x0045_7b80, tes_p2::fn_00457b80(Ptr) -> u16))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let object = e.mem.alloc(0x20);
            e.mem.set_u16(object + 0xe, case.word(0) as u16);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn make_new_geom_data_copies_or_installs_the_geometry() {
    Diff::new(entry!(0x0045_7a00, tes_p2::make_new_geom_data(Ptr)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450, 0x007a_f430])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(CONTROL, 0x1000);
            if case.word(0) == 0 {
                return vec![0];
            }
            let node = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x30);
            e.mem.set_u32(node, vtable);
            let geometry = e.mem.alloc(0x10);
            let geometry_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(geometry, geometry_vtable);
            e.mem.set_u32(geometry_vtable + 0xe4, 0x00ff_6000);
            e.register(0x00ff_6000, zero);
            let object = e.mem.alloc(0x30);
            e.mem.set_u32(CONTROL, geometry);
            e.mem.set_u32(CONTROL + 4, object);
            e.mem.set_u32(CONTROL + 8, 0x7200);
            e.register(0x0054_95f0, shape_of_geometry);
            e.register(0x0063_3c90, store_second_in_first);
            e.register(0x0045_cec0, zero);
            e.register(0x0066_b0d0, store_second_in_first);
            e.register(0x00a5_d510, write_second_control_8);
            e.register(0x0055_9450, read_cell);
            e.register(0x007a_f430, read_20);
            match case.word(0) {
                1..=3 => {
                    e.mem.set_u32(vtable + 0x18, 0x00ff_6010);
                    e.register(0x00ff_6010, answer_control);
                    if case.word(0) == 2 {
                        e.mem.set_u32(object + 0x20, 0x1234);
                    }
                    if case.word(0) == 3 {
                        e.mem.set_u16(object + 0xe, 0x7000);
                    }
                }
                _ => {
                    let children = e.mem.alloc(0x20);
                    let child = e.mem.alloc(0x20);
                    let child_vtable = e.mem.alloc(0x30);
                    e.mem.set_u32(child, child_vtable);
                    e.mem.set_u32(child_vtable + 0xc, 0x00ff_6020);
                    e.mem.set_u32(child_vtable + 0x18, 0x00ff_6020);
                    e.register(0x00ff_6020, zero);
                    e.mem.set_u32(vtable + 0xc, 0x00ff_6030);
                    e.register(0x00ff_6030, answer_control_4);
                    e.mem.set_u32(vtable + 0x18, 0x00ff_6020);
                    e.mem.set_u32(CONTROL + 4, children);
                    e.mem.set_u32(CONTROL + 8, child);
                    e.register(0x0043_b480, two);
                    e.register(0x0043_b4a0, child_at_control);
                }
            }
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_create_deep_copy_same_textures_clones_and_copies() {
    Diff::new(entry!(
        0x0045_7ba0,
        tes_p2::tes_create_deep_copy_same_textures(Ptr<TES>, Ptr, u32) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        e.map(CONTROL, 0x1000);
        let clone = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x30);
        e.mem.set_u32(clone, vtable);
        e.mem.set_u32(vtable + 0xc, 0x00ff_6040);
        e.mem.set_u32(vtable + 0x18, 0x00ff_6040);
        e.register(0x00ff_6040, zero);
        e.mem.set_u32(CONTROL, clone);
        e.register(0x00a5_d2c0, answer_control);
        e.register(0x0063_3c90, store_second_in_first);
        e.register(0x0045_cec0, zero);
        let node = if case.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        let this = tes_object(e);
        vec![this, node, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The loading-menu glue.
// ---------------------------------------------------------------------------

/// The loading-menu world: the singleton, the HUD menu, the state object and every callee.
fn loading_world(e: &mut Engine) -> u32 {
    map_common(e);
    let menu = e.mem.alloc(0x240);
    e.set_global(0x011d_a0c0, menu);
    let hud = e.mem.alloc(0x200);
    e.mem.set_u32(hud + 0x1c4, 0x18);
    e.set_global(0x011d_96c0, hud);
    let state = e.mem.alloc(0x100);
    let state_vtable = vtable_with(e, 0x40, 0x30, 0x00ff_6100);
    e.mem.set_u32(state, state_vtable);
    e.register(0x00ff_6100, zero);
    e.mem.set_u32(CONTROL + 4, state);
    e.register(0x00af_f100, answer_control_4);
    e.register(0x0045_7fe0, |_, _| ret(0x1000));
    e.register(0x0070_5e80, answer_control_8);
    e.register(0x0070_5e00, zero);
    e.register(0x0070_5e30, zero);
    e.register(0x0077_1700, zero);
    e.register(0x0063_e010, zero);
    e.register(0x0045_3a70, |_, _| ret(0x9000));
    e.register(0x00ad_8780, zero);
    e.register(0x0045_1530, answer_control_12);
    e.register(0x0040_1170, answer_control_16);
    e.register(0x0042_5fd0, answer_control_20);
    e.register(0x0054_ddd0, zero);
    e.register(0x008d_6f30, zero);
    e.register(0x0057_5d70, zero);
    e.register(0x0078_8ab0, zero);
    menu
}

#[test]
fn fn_00457ff0_moves_the_state_word_to_two() {
    Diff::new(entry!(0x0045_7ff0, tes_p2::fn_00457ff0(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x5c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458010_moves_the_state_word_to_one() {
    Diff::new(entry!(0x0045_8010, tes_p2::fn_00458010(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x5c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458030_reads_the_hud_menu_mode() {
    Diff::new(entry!(0x0045_8030, tes_p2::fn_00458030() -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x200);
                e.mem.set_u32(menu + 0x1c4, 0x18);
                e.set_global(0x011d_96c0, menu);
            } else {
                e.set_global(0x011d_96c0, 0u32);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458060_sets_the_loading_menu_bit() {
    Diff::new(entry!(0x0045_8060, tes_p2::fn_00458060(u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 0x400])])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x240);
                e.mem.set_u16(menu + 0x222, case.word(2) as u16);
                e.set_global(0x011d_a0c0, menu);
            } else {
                e.set_global(0x011d_a0c0, 0u32);
            }
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458080_sets_or_clears_a_bit() {
    Diff::new(entry!(0x0045_8080, tes_p2::fn_00458080(Ptr, u32, u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 3, 10, 31, 32]), Input::Word, Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x240);
            e.mem.set_u16(this + 0x222, case.word(1) as u16);
            vec![this, case.word(0), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004580e0_reads_bit_ten() {
    Diff::new(entry!(0x0045_80e0, tes_p2::fn_004580e0() -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x400, 0x800])])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x240);
                e.mem.set_u16(menu + 0x222, case.word(1) as u16);
                e.set_global(0x011d_a0c0, menu);
            } else {
                e.set_global(0x011d_a0c0, 0u32);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458110_reads_a_bit() {
    Diff::new(entry!(0x0045_8110, tes_p2::fn_00458110(Ptr, u32) -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x240);
            e.mem.set_u16(this + 0x222, case.word(0) as u16);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458140_reads_bit_three() {
    Diff::new(entry!(0x0045_8140, tes_p2::fn_00458140() -> bool))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag, Input::Of(&[0, 8, 0x400])])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x240);
                e.mem.set_u16(menu + 0x222, case.word(1) as u16);
                e.set_global(0x011d_a0c0, menu);
            } else {
                e.set_global(0x011d_a0c0, 0u32);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458180_forms_the_menu_bit() {
    Diff::new(entry!(0x0045_8180, tes_p2::fn_00458180(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x240);
                e.mem
                    .set_u32(menu + 0x1e8, if case.word(2) != 0 { 5 } else { 0 });
                e.set_global(0x011d_a0c0, menu);
            } else {
                e.set_global(0x011d_a0c0, 0u32);
            }
            e.register(0x0078_8ab0, zero);
            let form = if case.word(1) != 0 {
                e.mem.alloc(0x10)
            } else {
                0
            };
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004581c0_sets_the_menu_bit() {
    Diff::new(entry!(0x0045_81c0, tes_p2::fn_004581c0(u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag, Input::Of(&[0, 8])])
        .setup(|e, case| {
            map_common(e);
            if case.word(0) != 0 {
                let menu = e.mem.alloc(0x240);
                e.mem.set_u16(menu + 0x222, case.word(1) as u16);
                e.set_global(0x011d_a0c0, menu);
            } else {
                e.set_global(0x011d_a0c0, 0u32);
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004581e0_answers_the_setting_value() {
    Diff::new(entry!(0x0045_81e0, tes_p2::fn_004581e0(u32, u32) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0040_8d60, |_, a| ret(0x0500_0000 + a[0]));
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004583f0_stores_the_world_space_flag() {
    Diff::new(entry!(0x0045_83f0, tes_p2::fn_004583f0(u8)))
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
fn fn_00458400_reads_the_world_space_word() {
    Diff::new(entry!(0x0045_8400, tes_p2::fn_00458400(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0xd0, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00457d70_runs_the_loading_menu_paths() {
    Diff::new(entry!(
        0x0045_7d70,
        tes_p2::fn_00457d70(Ptr<TES>, u8, Ptr, u8) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x1000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        e.map(CONTROL, 0x1000);
        let menu = loading_world(e);
        e.mem.set_u16(menu + 0x222, case.word(1) as u16);
        e.mem
            .set_u32(0x011c_3efc, if case.word(0) == 0 { 0x2000 } else { 0 });
        e.mem.set_u32(CONTROL + 8, case.word(0));
        e.mem.set_u32(CONTROL + 12, 0);
        let this = tes_object(e);
        let form = if case.word(2) != 0 {
            let form = e.mem.alloc(0x100);
            e.mem.set_u8(form + 4, 0x39);
            form
        } else {
            0
        };
        vec![this, case.word(0), form, case.word(3)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// `TES::SetWorldSpace`.
// ---------------------------------------------------------------------------

#[test]
fn tes_set_world_space_switches_the_world() {
    Diff::new(entry!(
        0x0045_8200,
        tes_p2::tes_set_world_space(Ptr<TES>, Ptr)
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 5]),
        Input::Of(&[0, 0x123]),
        Input::Of(&[0]),
        Input::Flag,
    ])
    .setup(|e, case| {
        map_common(e);
        e.map(CONTROL, 0x1000);
        e.map(0x011f_4000, 0x1000);
        e.map(0x011c_7000, 0x1000);
        e.mem.set_u8(0x011c_3d44, case.word(0) as u8);
        e.register(0x0040_8d60, setting_value);
        let this = tes_object(e);
        let old = e.mem.alloc(0x100);
        let new = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x88, old);
        e.mem.set_u32(new + 0xd0, case.word(3));
        e.register(0x005f_36f0, answer_control_4);
        e.mem
            .set_u32(CONTROL + 4, if case.word(1) != 0 { 0x2000 } else { 0 });
        e.register(0x0045_3940, zero);
        // The exterior buffer: one zeroed slot, and no world space for the trailing terrain step.
        let exterior_buffer = e.mem.alloc(16);
        e.mem.set_u32(this + 0x3c, exterior_buffer);
        e.register(0x004f_d3e0, zero);
        e.register(0x0052_6270, zero);
        e.register(0x0067_33e0, |_, _| ret(0x8800));
        e.register(0x0058_eeb0, zero);
        e.register(0x0045_0d80, zero);
        e.register(0x0070_43c0, zero);
        e.register(0x0070_9d20, zero);
        e.mem.set_u8(CONTROL + 0x100, case.word(4) as u8);
        e.register(0x0040_8da0, |_, _| ret(CONTROL + 0x100));
        e.register(0x0040_4eb0, zero);
        e.register(0x0040_4ee0, zero);
        e.register(0x0063_3c90, store_second_in_first);
        e.register(0x0045_cec0, zero);
        e.register(0x0070_ec90, |_, _| ret(0x9100));
        e.register(0x0052_d3b0, zero);
        e.register(0x0058_62e0, answer_control_12);
        e.mem.set_u32(CONTROL + 12, case.word(5));
        e.mem.set_u32(0x011d_ea10, this);
        e.mem.set_u8(0x011c_70e9, 1);
        e.register(0x005d_4a40, zero);
        e.register(0x0040_fbf0, zero);
        e.register(0x0040_fba0, zero);
        e.register(0x0066_4cd0, zero);
        e.register(0x00a6_1cd0, zero);
        vec![this, new]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The pick code.
// ---------------------------------------------------------------------------

#[test]
fn tes_pick_runs_the_cell_pick() {
    Diff::new(entry!(0x0045_8420, tes_p2::tes_pick(Ptr<TES>, Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = tes_object(e);
            e.register(0x005f_36f0, |_, _| ret(0x2000));
            e.register(0x0055_3ee0, |_, a| ret(a[1] & 0xffff));
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_pick_ov2_chooses_the_pick() {
    Diff::new(entry!(
        0x0045_8440,
        tes_p2::tes_pick_ov2(Ptr<TES>, Ptr, u8) -> u32
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0084_e3a0, 0x0055_9450])
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        map_common(e);
        e.map(CONTROL, 0x1000);
        put_f32(e, 0x011c_3d18, 1.5);
        put_f32(e, 0x0101_7d00, 0.001);
        e.mem.set_u32(0x011c_63d0, 2);
        e.register(0x0043_d4d0, setting_value);
        let this = tes_object(e);
        e.register(0x005f_36f0, answer_control);
        e.mem
            .set_u32(CONTROL, if case.word(2) != 0 { 0x2000 } else { 0 });
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, 0x3000);
        e.mem.set_u32(CONTROL + 20, slot);
        e.register(0x004b_a490, answer_control_20);
        e.register(0x0055_3ee0, |_, a| ret(a[1] & 0xff));
        // The pick-data world of the NiPick path.
        let pick = e.mem.alloc(0xa0);
        for i in 0..4u32 {
            e.mem.set_u32(pick + 4 * i, 0x3f80_0000 + i);
            e.mem.set_u32(pick + 0x10 + 4 * i, 0x4000_0000 + i);
        }
        e.mem.set_u32(CONTROL + 0x40, 0x1111_1111);
        e.mem.set_u32(CONTROL + 0x44, 0x2222_2222);
        e.mem.set_u32(CONTROL + 0x48, 0x3333_3333);
        e.register(0x0068_15c0, same_first);
        e.register(0x004a_3c90, copy_vector);
        e.register(0x0043_9ef0, subtract_answer);
        e.register(0x00e9_8f20, zero);
        e.register(0x0084_e3a0, read_c);
        e.register(0x0070_5fc0, zero);
        e.register(0x00e9_8e20, |_, _| ret(0));
        e.register(0x00e9_8fa0, zero);
        e.register(0x0045_8b20, zero_vector);
        vec![this, pick, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_pick_ni_picks_over_the_scene() {
    Diff::new(entry!(
        0x0045_84d0,
        tes_p2::tes_pick_ni(Ptr<TES>, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0084_e3a0, 0x0055_9450])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(CONTROL, 0x1000);
        map_common(e);
        put_f32(e, 0x011c_3d18, 1.5);
        put_f32(e, 0x0101_7d00, 0.001);
        let this = tes_object(e);
        let root = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, root);
        let pick = e.mem.alloc(0xa0);
        for i in 0..4u32 {
            e.mem.set_u32(pick + 4 * i, 0x3f80_0000 + i);
            e.mem.set_u32(pick + 0x10 + 4 * i, 0x4000_0000 + i);
        }
        // The length vector: zero (the CalcTo early out) or not.
        if case.word(0) != 0 {
            e.mem.set_u32(pick + 0x90, 0x4000_0000);
        }
        e.register(0x0068_15c0, same_first);
        e.register(0x004a_3c90, copy_vector);
        e.register(0x0043_9ef0, subtract_answer);
        e.register(0x00e9_8f20, zero);
        e.register(0x0084_e3a0, read_c);
        e.register(0x0070_5fc0, zero);
        e.mem.set_u32(CONTROL + 8, u32::from(case.word(0) != 0));
        e.register(0x00e9_8e20, answer_control_8);
        let results = e.mem.alloc(8);
        e.mem.set_u32(CONTROL + 20, results);
        e.register(0x0050_0940, answer_control_20);
        let result_object = e.mem.alloc(4);
        e.mem.set_u32(result_object, 0x9900);
        e.mem.set_u32(CONTROL + 24, result_object);
        e.register(0x0096_8670, answer_control_24);
        e.register(0x0055_9450, read_cell);
        e.register(0x00e9_8fa0, zero);
        e.register(0x0045_8b20, zero_vector);
        vec![this, pick]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The SSE vector helpers.
// ---------------------------------------------------------------------------

#[test]
fn fn_004585f0_scales_the_from_vector() {
    Diff::new(entry!(0x0045_85f0, tes_p2::fn_004585f0(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
        ])])
        .setup(|e, case| {
            map_common(e);
            put_f32(e, 0x011c_3d18, 1.5);
            e.register(0x0068_15c0, same_first);
            e.register(0x004a_3c90, copy_vector);
            let this = e.mem.alloc(16);
            let out = e.mem.alloc(12);
            for i in 0..4u32 {
                e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
            }
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458620_scales_three_lanes() {
    Diff::new(entry!(0x0045_8620, tes_p2::fn_00458620(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0x3f80_0000, 0x4000_0000, 0x4040_0000])])
        .setup(|e, case| {
            map_common(e);
            put_f32(e, 0x011c_3d18, 1.5);
            e.register(0x004a_3c90, copy_vector);
            let vector = e.mem.alloc(16);
            let out = e.mem.alloc(12);
            for i in 0..4u32 {
                e.mem.set_u32(vector + 4 * i, case.word(0).wrapping_add(i));
            }
            vec![out, vector]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004586d0_reads_the_first_lane() {
    Diff::new(entry!(0x0045_86d0, tes_p2::fn_004586d0(Ptr) -> f32))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0xbfc0_0000,
            0x7fc0_0000,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458700_broadcasts_a_lane() {
    Diff::new(entry!(0x0045_8700, tes_p2::fn_00458700(Ptr, Ptr, i32) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[
            Input::Of(&[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000]),
            Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            e.register(0x004a_3c90, copy_vector);
            let this = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
            }
            vec![this, out, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004587d0_scales_a_float() {
    Diff::new(entry!(0x0045_87d0, tes_p2::fn_004587d0(f32) -> f32))
        .family(&CELL_REFS)
        .inputs(&[Input::F32])
        .float_sweep(64)
        .setup(|e, _| {
            map_common(e);
            put_f32(e, 0x011c_3d18, 1.5);
            vec![0x3f80_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004587f0_scales_the_to_vector() {
    Diff::new(entry!(0x0045_87f0, tes_p2::fn_004587f0(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_common(e);
            e.map(CONTROL, 0x1000);
            e.register(0x0045_8b20, zero_vector);
            put_f32(e, 0x011c_3d18, 1.5);
            put_f32(e, 0x0101_7d00, 0.001);
            e.register(0x0068_15c0, same_first);
            e.register(0x004a_3c90, copy_vector);
            let pick = e.mem.alloc(0xa0);
            let out = e.mem.alloc(12);
            for i in 0..4u32 {
                e.mem.set_u32(pick + 4 * i, 0x3f80_0000 + i);
                e.mem.set_u32(pick + 0x10 + 4 * i, 0x4000_0000 + i);
            }
            if case.word(0) != 0 {
                e.mem.set_u32(pick + 0x90, 0x4000_0000);
            }
            vec![pick, out]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458820_completes_the_to_vector() {
    Diff::new(entry!(0x0045_8820, tes_p2::fn_00458820(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_common(e);
            e.map(CONTROL, 0x1000);
            e.register(0x0045_8b20, zero_vector);
            e.register(0x0068_15c0, same_first);
            put_f32(e, 0x0101_7d00, 0.001);
            let pick = e.mem.alloc(0xa0);
            if case.word(0) != 0 {
                e.mem.set_u32(pick + 0x90, 0x4000_0000);
            }
            vec![pick]
        })
        .run()
        .assert_same();
}

#[test]
fn bhk_pick_data_calc_to_adds_the_length() {
    Diff::new(entry!(0x0045_8840, tes_p2::bhk_pick_data_calc_to(Ptr)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_common(e);
            e.map(CONTROL, 0x1000);
            e.register(0x0045_8b20, zero_vector);
            e.register(0x0068_15c0, same_first);
            put_f32(e, 0x0101_7d00, 0.001);
            let pick = e.mem.alloc(0xa0);
            for i in 0..4u32 {
                e.mem.set_u32(pick + 4 * i, 0x3f80_0000 + i);
                e.mem.set_u32(pick + 0x10 + 4 * i, 0x4000_0000 + i);
            }
            if case.word(0) != 0 {
                e.mem.set_u32(pick + 0x90, 0x4000_0000);
            }
            vec![pick]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458880_adds_two_vectors() {
    Diff::new(entry!(0x0045_8880, tes_p2::fn_00458880(Ptr, Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x7fc0_0000,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(a + 4 * i, case.word(0).wrapping_add(i));
                e.mem
                    .set_u32(b + 4 * i, case.word(0).wrapping_mul(3).wrapping_sub(i));
            }
            vec![this, a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004588d0_tests_the_length_vector() {
    Diff::new(entry!(0x0045_88d0, tes_p2::fn_004588d0(Ptr) -> bool))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_common(e);
            e.map(CONTROL, 0x1000);
            e.register(0x0045_8b20, zero_vector);
            e.register(0x0068_15c0, same_first);
            put_f32(e, 0x0101_7d00, 0.001);
            let pick = e.mem.alloc(0xa0);
            if case.word(0) != 0 {
                e.mem.set_u32(pick + 0x90, 0x4000_0000);
            }
            vec![pick]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458900_compares_within_a_tolerance() {
    Diff::new(entry!(0x0045_8900, tes_p2::fn_00458900(Ptr, Ptr, f32) -> bool))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0])
        .inputs(&[
            Input::Of(&[0x3f80_0000, 0x4000_0000, 0x7fc0_0000, 0x8000_0000]),
            Input::Of(&[0x3f80_0000, 0xbfc0_0000, 0x3f00_0000, 0x8000_0000]),
            Input::Of(FLOAT_WORDS),
        ])
        .setup(|e, case| {
            map_common(e);
            e.mem.set_u32(0x0101_7d10, 0x7fff_ffff);
            e.mem.set_u32(0x0101_7d14, 0x7fff_ffff);
            e.mem.set_u32(0x0101_7d18, 0x7fff_ffff);
            e.mem.set_u32(0x0101_7d1c, 0x7fff_ffff);
            e.register(0x0068_15c0, same_first);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(a + 4 * i, case.word(0).wrapping_add(i));
                e.mem.set_u32(b + 4 * i, case.word(1).wrapping_sub(i));
            }
            vec![a, b, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458990_collects_sign_bits() {
    Diff::new(entry!(0x0045_8990, tes_p2::fn_00458990(Ptr, u32) -> bool))
        .family(&CELL_REFS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 0x8000_0000]),
            Input::Of(&[0, 1, 3, 7, 0xf]),
        ])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(this + 4 * i, case.word(0).wrapping_shl(i));
            }
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_004589c0_broadcasts_the_tolerance() {
    Diff::new(entry!(0x0045_89c0, tes_p2::fn_004589c0(Ptr, f32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(FLOAT_WORDS)])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458a10_subtracts_two_vectors() {
    Diff::new(entry!(0x0045_8a10, tes_p2::fn_00458a10(Ptr, Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x7fc0_0000,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(a + 4 * i, case.word(0).wrapping_add(i));
                e.mem
                    .set_u32(b + 4 * i, case.word(0).wrapping_mul(3).wrapping_sub(i));
            }
            vec![this, a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458a60_compares_lanes() {
    Diff::new(entry!(0x0045_8a60, tes_p2::fn_00458a60(Ptr, Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x7fc0_0000,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            let this = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(this + 4 * i, case.word(0).wrapping_add(i));
                e.mem.set_u32(b + 4 * i, case.word(0).wrapping_sub(i));
            }
            vec![this, out, b]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00458ad0_takes_absolute_values() {
    Diff::new(entry!(0x0045_8ad0, tes_p2::fn_00458ad0(Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x7fc0_0000,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            map_common(e);
            for i in 0..4u32 {
                e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
            }
            let this = e.mem.alloc(16);
            let source = e.mem.alloc(16);
            for i in 0..4u32 {
                e.mem.set_u32(source + 4 * i, case.word(0).wrapping_add(i));
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// `TES::InitModelsToLoad`.
// ---------------------------------------------------------------------------

#[test]
fn tes_init_models_to_load_walks_the_grid() {
    Diff::new(entry!(
        0x0045_7be0,
        tes_p2::tes_init_models_to_load(Ptr<TES>, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        e.map(CONTROL, 0x1000);
        loading_world(e);
        let this = tes_object(e);
        e.mem.set_u32(this + 0x88, 0x5000);
        e.mem.set_u32(0x011c_63d0, 2);
        e.register(0x0043_d4d0, setting_value);
        e.mem.set_u32(CONTROL, case.word(1));
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, 0x3000);
        e.mem.set_u32(CONTROL + 32, slot);
        e.mem.set_u32(CONTROL + 8, 0x5000);
        e.mem
            .set_u32(CONTROL + 12, if case.word(2) == 0 { 0x4000 } else { 0 });
        e.mem.set_u32(CONTROL + 16, 0x4100);
        e.mem.set_u32(CONTROL + 20, u32::from(case.word(2) == 2));
        e.mem.set_u32(CONTROL + 24, 0);
        e.mem.set_u32(CONTROL + 28, 0);
        e.register(0x004b_a5a0, answer_control);
        e.register(0x004b_a490, answer_control_32);
        e.register(0x004f_d3e0, answer_control_8);
        e.register(0x0058_5b30, answer_control_12);
        e.register(0x0046_1c20, answer_control_16);
        e.register(0x0045_0fb0, answer_control_20);
        e.register(0x005a_e380, two);
        e.register(0x0070_5e80, answer_control_28);
        e.register(0x0045_1530, answer_control_24);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The small accessors and the debug temp node.
// ---------------------------------------------------------------------------

#[test]
fn fn_00458b30_stores_a_byte() {
    Diff::new(entry!(0x0045_8b30, tes_p2::fn_00458b30(Ptr, u8)))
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
fn fn_00458b50_reads_the_ni_pointer() {
    Diff::new(entry!(0x0045_8b50, tes_p2::fn_00458b50(Ptr) -> u32))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0055_9450, read_cell);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_get_map_name_for_location_asks_the_world_space() {
    Diff::new(entry!(
        0x0045_8b70,
        tes_p2::tes_get_map_name_for_location(Ptr<TES>, u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        map_common(e);
        e.map(CONTROL, 0x1000);
        let this = tes_object(e);
        let world_space = e.mem.alloc(0x200);
        let vtable = vtable_with(e, 0x140, 0x138, 0x00ff_6300);
        e.mem.set_u32(world_space, vtable);
        e.register(0x00ff_6300, answer_control);
        e.mem.set_u32(CONTROL, 0x77);
        e.mem
            .set_u32(CONTROL + 4, if case.word(1) != 0 { world_space } else { 0 });
        e.register(0x004f_d3e0, answer_control_4);
        let argument = if case.word(0) != 0 { world_space } else { 0 };
        vec![this, 1, 2, 3, 4, argument]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_get_cell_priority_classes_a_cell() {
    Diff::new(entry!(
        0x0045_8be0,
        tes_p2::tes_get_cell_priority(Ptr<TES>, Ptr, Ptr) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word, Input::Word])
    .setup(|e, case| {
        map_common(e);
        e.map(CONTROL, 0x1000);
        e.mem.set_u32(0x011c_63d0, 2);
        e.register(0x0043_d4d0, setting_value);
        let this = tes_object(e);
        let cell = e.mem.alloc(0x100);
        if case.word(0) == 3 {
            e.set_global(0x011c_3f04, cell);
            e.set_global(0x011c_3f00, 7u32);
        } else {
            e.set_global(0x011c_3f04, 0u32);
            e.set_global(0x011c_3f00, 0u32);
        }
        e.mem.set_u32(CONTROL, u32::from(case.word(0) == 1));
        e.mem.set_u32(CONTROL + 4, case.word(1));
        e.mem.set_u32(CONTROL + 8, case.word(2));
        e.register(0x0042_5fd0, answer_control);
        e.register(0x0054_4c30, answer_control_4);
        e.register(0x0054_4c60, answer_control_8);
        e.register(0x0040_6d90, rounded_answer);
        e.register(0x00ec_7d40, abs_answer);
        let position = if case.word(0) == 2 {
            let position = e.mem.alloc(8);
            e.mem.set_f32(position, case.word(1) as f32);
            e.mem.set_f32(position + 4, case.word(2) as f32);
            position
        } else {
            0
        };
        vec![this, cell, position]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_add_temp_debug_object_hangs_a_node() {
    Diff::new(entry!(
        0x0045_8e20,
        tes_p2::tes_add_temp_debug_object(Ptr<TES>, Ptr, f32)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, case| {
        map_common(e);
        e.map(CONTROL, 0x1000);
        let this = tes_object(e);
        let node = if case.word(0) != 0 {
            e.mem.alloc(0x40)
        } else {
            0
        };
        let memory = e.mem.alloc(0xb0);
        e.mem.set_u32(CONTROL, memory);
        e.register(0x00aa_13e0, answer_control);
        e.register(0x00a5_ecb0, zero);
        e.mem.set_u32(0x0101_7d24 + 0xdc, 0x00ff_6200);
        e.register(0x00ff_6200, zero);
        let parent = e.mem.alloc(0x40);
        let parent_vtable = vtable_with(e, 0x100, 0xdc, 0x00ff_6210);
        e.mem.set_u32(parent, parent_vtable);
        e.register(0x00ff_6210, zero);
        e.mem.set_u32(CONTROL + 4, parent);
        e.register(0x0096_11e0, answer_control_4);
        e.register(0x00a5_a040, zero);
        vec![this, node, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00458ef0_builds_the_temp_node() {
    Diff::new(entry!(0x0045_8ef0, tes_p2::fn_00458ef0(Ptr, f32) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0xb0);
            e.register(0x00a5_ecb0, zero);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn bs_temp_node_get_rtti_answers_the_rtti() {
    Diff::new(entry!(0x0045_8f20, tes_p2::bs_temp_node_get_rtti(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let this = e.mem.alloc(8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bs_temp_node_scalar_deleting_destructor_frees_when_asked() {
    Diff::new(entry!(
        0x0045_8f30,
        tes_p2::bs_temp_node_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0xb0);
        e.register(0x00a5_e930, zero);
        e.register(0x00aa_1460, zero);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00458f70_runs_the_temp_node_destructor() {
    Diff::new(entry!(0x0045_8f70, tes_p2::fn_00458f70(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let this = e.mem.alloc(0xb0);
            e.register(0x00a5_e930, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The `TES::DeadCount` list.
// ---------------------------------------------------------------------------

/// A `TES` whose `+0x9C` list holds two 8-byte entries (form, count) through one heap node.
fn dead_count_world(e: &mut Engine) -> (u32, u32) {
    let this = tes_object(e);
    let list = this + 0x9c;
    let first = e.mem.alloc(8);
    let node = e.mem.alloc(8);
    e.mem.set_u32(list, first);
    e.mem.set_u32(list + 4, node);
    e.mem.set_u32(node, 0x8888);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(first, 0x1234);
    e.mem.set_u16(first + 4, 5);
    let second = e.mem.alloc(8);
    e.mem.set_u32(node, second);
    e.mem.set_u32(second, 0x4321);
    e.mem.set_u16(second + 4, 9);
    e.register(0x0068_15c0, same_first);
    e.register(0x0072_6070, read_4);
    (this, first)
}

#[test]
fn fn_00458f90_empties_the_dead_count_list() {
    Diff::new(entry!(0x0045_8f90, tes_p2::fn_00458f90(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0, 0x0072_6070])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let (this, _) = dead_count_world(e);
            if case.word(0) == 0 {
                e.mem.set_u32(this + 0x9c, 0);
                e.mem.set_u32(this + 0xa0, 0);
            }
            e.register(0x0040_1030, zero);
            e.register(0x0047_0470, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00459000_finds_a_form_count() {
    Diff::new(entry!(
        0x0045_9000,
        tes_p2::fn_00459000(Ptr<TES>, u32) -> u16
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0072_6070])
    .inputs(&[Input::Of(&[0, 0x1234, 0x4321, 0x9999])])
    .setup(|e, case| {
        let (this, _) = dead_count_world(e);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00459060_adds_or_inserts_a_count() {
    Diff::new(entry!(
        0x0045_9060,
        tes_p2::fn_00459060(Ptr<TES>, u32, i16) -> ()
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0072_6070])
    .inputs(&[
        Input::Of(&[0, 0x1234, 0x4321, 0x9999]),
        Input::Of(&[1, 0xffff]),
    ])
    .setup(|e, case| {
        let (this, _) = dead_count_world(e);
        e.map(CONTROL, 0x1000);
        let entry = e.mem.alloc(8);
        e.mem.set_u32(CONTROL, entry);
        e.register(0x0040_1000, answer_control);
        e.register(0x005a_e3d0, zero);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The save size.
// ---------------------------------------------------------------------------

#[test]
fn fn_00459100_counts_the_save_size() {
    Diff::new(entry!(0x0045_9100, tes_p2::fn_00459100(Ptr<TES>) -> u16))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0040_fbe0])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Word])
        .setup(|e, case| {
            map_common(e);
            e.map(CONTROL, 0x1000);
            let this = tes_object(e);
            let save = e.mem.alloc(0x100);
            e.set_global(0x011d_e45c, save);
            e.mem.set_u8(0x011d_e4ec, case.word(2) as u8);
            e.register(0x0040_8d60, setting_value);
            e.mem.set_u32(CONTROL, u32::from(case.word(0) != 0));
            e.register(0x0086_2110, answer_control);
            let list = e.mem.alloc(8);
            e.mem.set_u32(CONTROL + 4, list);
            e.register(0x0050_d100, answer_control_4);
            e.mem.set_u32(CONTROL + 8, case.word(3));
            e.register(0x005a_e380, answer_control_8);
            e.mem
                .set_u32(CONTROL + 12, if case.word(1) != 0 { 0x32 } else { 0x10 });
            e.register(0x008d_f040, answer_control_12);
            let world_space = e.mem.alloc(0x20);
            e.mem.set_u32(CONTROL + 16, world_space);
            e.register(0x004f_d3e0, answer_control_16);
            let form = e.mem.alloc(0x40);
            let form_vtable = vtable_with(e, 0x140, 0x130, 0x00ff_6400);
            e.mem.set_u32(form, form_vtable);
            e.mem.set_u32(CONTROL + 20, form);
            e.register(0x0048_39c0, answer_control_20);
            e.register(0x00ff_6400, answer_control_24);
            e.mem.set_u32(CONTROL + 24, 0x5555);
            e.mem.set_u32(world_space, 0x66);
            e.mem.set_u32(world_space + 5, 0x77);
            e.register(0x0040_fbe0, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// cell-026: `00459230` to `0045cac0`.
// ---------------------------------------------------------------------------

/// Maps the page the batch's stand-ins read (the file's `CONTROL`) and the pages its globals
/// live in.
fn batch_pages(e: &mut Engine) {
    map_common(e);
    e.map(CONTROL, 0x1000);
    e.map(0x011c_a000, 0x1000);
}

#[test]
fn fn_00459470_reads_the_exterior_buffer_slot() {
    Diff::new(entry!(
        0x0045_9470,
        tes_p2::fn_00459470(Ptr<TES>, u32) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x3c, buffer);
        for slot in 0..4u32 {
            e.mem.set_u32(buffer + 4 * slot, 0x1111_0000 + slot);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0045a140_stores_the_word_at_bc() {
    Diff::new(entry!(0x0045_a140, tes_p2::fn_0045a140(Ptr, u16)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1234, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a190_reads_the_addon_parent() {
    Diff::new(entry!(0x0045_a190, tes_p2::fn_0045a190() -> u32))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let value = if case.word(0) != 0 { 0x1234_5678 } else { 0 };
            e.set_global(0x011d_ed58, value);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a1a0_reads_the_word_at_58() {
    Diff::new(entry!(0x0045_a1a0, tes_p2::fn_0045a1a0(Ptr) -> u16))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1234, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x60);
            e.mem.set_u16(this + 0x58, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a330_adds_the_list_head_offset() {
    Diff::new(entry!(0x0045_a330, tes_p2::fn_0045a330(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn fn_0045a730_adds_the_water_list_offset() {
    Diff::new(entry!(0x0045_a730, tes_p2::fn_0045a730(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn fn_0045bc40_assigns_the_ni_pointer() {
    Diff::new(entry!(0x0045_bc40, tes_p2::fn_0045bc40(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.register(0x0066_b0d0, store_second_in_first);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045bc60_clears_the_list() {
    Diff::new(entry!(0x0045_bc60, tes_p2::fn_0045bc60(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x004a_4650, zero);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c4a0_clears_the_word_at_40() {
    Diff::new(entry!(0x0045_c4a0, tes_p2::fn_0045c4a0(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x40, 0x1234_5678);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c4c0_reads_the_target_pointer() {
    Diff::new(entry!(0x0045_c4c0, tes_p2::fn_0045c4c0(Ptr) -> u32))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x110);
            let value = if case.word(0) != 0 { 0x00ab_cdef } else { 0 };
            e.mem.set_u32(this + 0x104, value);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c650_adds_the_tracked_list_offset() {
    Diff::new(entry!(0x0045_c650, tes_p2::fn_0045c650(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn tes_ranged_node_visibility_changed_cb_calls_shown_or_hidden() {
    Diff::new(entry!(
        0x0045_c680,
        tes_p2::tes_ranged_node_visibility_changed_cb(u32, u8)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        e.register(0x0057_8060, zero);
        e.register(0x0057_8170, zero);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0045c6b0_maps_the_form_type_to_a_lod_class() {
    Diff::new(entry!(0x0045_c6b0, tes_p2::fn_0045c6b0(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0x2a, 0x2b, 0x18, 0x19, 0x74, 0x17, 0x33, 0x75])])
        .setup(|e, case| {
            batch_pages(e);
            e.mem.set_u32(CONTROL, case.word(0));
            e.register(0x0040_1170, answer_control);
            vec![0x1000]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_frustum_planes_constructs_the_planes() {
    Diff::new(entry!(
        0x0045_c620,
        tes_p2::ni_frustum_planes_ni_frustum_planes(Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x80);
        e.register(0x0040_1050, zero);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The word at `+8` of the first argument (a list entry's next link).
fn read_8(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 8))
}

/// Stores the second argument in the word at `+8` of the first (a link's set).
fn set_8(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 8, a[1]);
    Ret::default()
}

/// Copies the word the second argument points at to the first (a `NiPointer` copy assignment).
fn copy_cell(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], e.mem.u32(a[1]));
    Ret::default()
}

/// Whether both words at the first argument are zero (an empty list node).
fn both_zero(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
}

/// A list iterator: the item at the position cell, the cell moved to the item's next word.
fn iterate(e: &mut Engine, a: &[u32]) -> Ret {
    let item = e.mem.u32(a[1]);
    if item == 0 {
        return ret(0);
    }
    e.mem.set_u32(a[1], e.mem.u32(item + 4));
    ret(item)
}

/// A fresh block each call, from a counter at `CONTROL + 4`, at `CONTROL + 0x1000`.
fn bump_block(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(CONTROL + 4);
    e.mem.set_u32(CONTROL + 4, n + 1);
    ret(CONTROL + 0x1000 + n * 0x10)
}

/// A position that advances by `CONTROL + 8` bytes each call, from `CONTROL + 0x20`.
fn next_position(e: &mut Engine, _: &[u32]) -> Ret {
    let at = e.mem.u32(CONTROL + 0x20);
    e.mem.set_u32(CONTROL + 0x20, at + e.mem.u32(CONTROL + 8));
    ret(at)
}

#[test]
fn fn_0045a120_walks_the_addon_node_list() {
    Diff::new(entry!(0x0045_a120, tes_p2::fn_0045a120(Ptr) -> u32))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0x1000, 0x2000])])
        .setup(|e, case| {
            batch_pages(e);
            e.mem.set_u32(CONTROL, 7);
            e.register(0x0065_8930, answer_control);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a160_vcalls_the_attach_slot() {
    Diff::new(entry!(0x0045_a160, tes_p2::fn_0045a160(Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            let vtable = vtable_with(e, 0x100, 0xdc, 0x00ff_7000);
            e.mem.set_u32(this, vtable);
            e.register(0x00ff_7000, zero);
            let child = if case.word(0) != 0 {
                e.mem.alloc(0x10)
            } else {
                0
            };
            vec![this, child]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a1c0_clears_the_preloaded_addon_nodes() {
    Diff::new(entry!(0x0045_a1c0, tes_p2::fn_0045a1c0(Ptr<TES>)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc4);
            let old = e.mem.alloc(0x10);
            e.mem
                .set_u32(this + 0xa4, if case.word(0) != 0 { old } else { 0 });
            e.register(0x00fd_f1c4, zero);
            e.register(0x0044_dd60, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a350_clears_the_preloaded_forms() {
    Diff::new(entry!(0x0045_a350, tes_p2::fn_0045a350(Ptr<TES>)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc4);
            let old = e.mem.alloc(0x10);
            e.mem
                .set_u32(this + 0xac, if case.word(0) != 0 { old } else { 0 });
            e.register(0x00fd_f1c4, zero);
            e.register(0x0044_dd60, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a5e0_releases_the_model() {
    Diff::new(entry!(0x0045_a5e0, tes_p2::fn_0045a5e0(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0044_5300, zero);
            vec![0x1000, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045aee0_stores_the_purge_flag() {
    Diff::new(entry!(0x0045_aee0, tes_p2::fn_0045aee0(Ptr<TES>, u8)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc4);
            e.mem.set_u8(this + 0xb5, 0x55);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045b020_calls_the_setup_routines() {
    Diff::new(entry!(0x0045_b020, tes_p2::fn_0045b020()))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            silence(
                e,
                &[
                    0x0064_9e40,
                    0x0065_c570,
                    0x0066_2760,
                    0x004f_92e0,
                    0x004e_0050,
                    0x004d_e580,
                ],
            );
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045b050_calls_the_teardown_routines() {
    Diff::new(entry!(0x0045_b050, tes_p2::fn_0045b050()))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            silence(
                e,
                &[
                    0x0064_9ec0,
                    0x0065_c5f0,
                    0x0066_27e0,
                    0x004f_9360,
                    0x004e_00d0,
                ],
            );
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045ab30_builds_the_cache_entry() {
    Diff::new(entry!(0x0045_ab30, tes_p2::fn_0045ab30(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0063_3c90, store_second_in_first);
            e.register(0x0066_b0d0, store_second_in_first);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x1234);
            e.mem.set_u32(this + 4, 0x5678);
            e.mem.set_u32(this + 8, 0x9abc);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045ae50_destroys_the_cache_entry() {
    Diff::new(entry!(0x0045_ae50, tes_p2::fn_0045ae50(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0066_b0d0, store_second_in_first);
            e.register(0x0066_7120, zero);
            e.register(0x0045_cec0, zero);
            let this = e.mem.alloc(0x10);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 4, 0x2000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045ae20_deletes_the_cache_entry() {
    Diff::new(entry!(0x0045_ae20, tes_p2::fn_0045ae20(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x0066_b0d0, store_second_in_first);
            e.register(0x0066_7120, zero);
            e.register(0x0045_cec0, zero);
            e.register(0x0040_1030, zero);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0x2000);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c5f0_destructs_and_maybe_frees() {
    Diff::new(entry!(0x0045_c5f0, tes_p2::fn_0045c5f0(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x00c4_7770, zero);
            e.register(0x0040_1030, zero);
            let this = e.mem.alloc(0x10);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c4e0_replaces_the_object() {
    Diff::new(entry!(0x0045_c4e0, tes_p2::fn_0045c4e0(Ptr, u32)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x00c4_7770, zero);
            e.register(0x0040_1030, zero);
            let this = e.mem.alloc(0x100);
            // 0: no current; 1: current == value; 2: current != value; 3: no current, value 0.
            let (current, value) = match case.word(0) {
                0 => (0, 0x2000),
                1 => (0x2000, 0x2000),
                2 => (0x2000, 0x3000),
                _ => (0, 0),
            };
            e.mem.set_u32(this + 0xcc, current);
            vec![this, value]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045c520_frees_the_object() {
    Diff::new(entry!(0x0045_c520, tes_p2::fn_0045c520(Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00c4_7770, zero);
            e.register(0x0040_1030, zero);
            let this = e.mem.alloc(0x100);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0xcc, 0x2000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The first link of a `this` at `CONTROL`, or 0: `CONTROL + 4` when the argument is the object.
fn first_link(e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[0] == e.mem.u32(CONTROL) {
        e.mem.u32(CONTROL + 4)
    } else {
        0
    })
}

#[test]
fn fn_0045c570_sets_the_link_word() {
    Diff::new(entry!(0x0045_c570, tes_p2::fn_0045c570(Ptr, u32)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0x100);
            let first = e.mem.alloc(0x10);
            let node = e.mem.alloc(0x10);
            e.mem.set_u32(CONTROL, this);
            e.mem.set_u32(CONTROL + 4, first);
            e.mem.set_u32(first + 0xc, node);
            e.register(0x0066_29f0, first_link);
            e.register(0x0043_b230, read_c);
            if case.word(0) != 0 {
                let item = e.mem.alloc(0x10);
                let item_node = e.mem.alloc(0x10);
                e.mem.set_u32(item + 0xc, item_node);
                let list_node = e.mem.alloc(0x10);
                e.mem.set_u32(list_node, item);
                e.mem.set_u32(list_node + 4, 0);
                e.mem.set_u32(this + 0xd0, list_node);
                e.register(0x0057_cbe0, iterate);
            } else {
                e.mem.set_u32(this + 0xd0, 0);
            }
            vec![this, 0x9999]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_get_unused_cached_particle_object_finds_a_free_object() {
    Diff::new(entry!(
        0x0045_aba0,
        tes_p2::tes_get_unused_cached_particle_object(Ptr<TES>, u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        let out = e.mem.alloc(0x10);
        let entry = e.mem.alloc(0x10);
        let cells = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xb0, entry);
        e.mem.set_u32(entry, 0x1000);
        e.mem
            .set_u32(entry + 4, if case.word(0) == 0 { 0 } else { cells });
        e.mem.set_u32(entry + 8, 0);
        for index in 0..3u32 {
            e.mem.set_u32(cells + 4 * index, 0x2000 + index * 0x10);
        }
        // The key the entry holds; for variant 2 the second cached object has no parent.
        e.mem.set_u32(CONTROL, 0x1234);
        e.mem
            .set_u32(CONTROL + 4, if case.word(0) == 2 { 0 } else { 0x99 });
        e.register(0x0066_b0d0, store_second_in_first);
        e.register(0x0082_2510, |_, a| ret(u32::from(a[1] == 0x1234)));
        e.register(0x0044_ddc0, read_8);
        e.register(0x0096_11e0, answer_control_4);
        e.register(0x006e_5cc0, copy_cell);
        vec![this, 0x1234, out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00459840_empties_the_dead_count_list() {
    Diff::new(entry!(0x0045_9840, tes_p2::fn_00459840(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0, 0x0072_6070])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0x9c, 0);
            e.mem.set_u32(this + 0x48, 0x1111);
            e.mem.set_u32(this + 0x4c, 0x2222);
            e.register(0x0047_0470, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_create_furniture_list_fills_the_list() {
    Diff::new(entry!(
        0x0045_9870,
        tes_p2::tes_create_furniture_list(Ptr<TES>)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        let grid = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x08, grid);
        e.mem.set_u32(CONTROL + 0x100, 1);
        e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
        let cell = e.mem.alloc(0x10);
        let slot = e.mem.alloc(0x10);
        e.mem.set_u32(slot, cell);
        e.mem.set_u32(CONTROL + 8, slot);
        e.register(0x004b_a490, answer_control_8);
        e.register(0x0054_ca00, zero);
        if case.word(0) != 0 {
            let interior = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34, interior);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00459920_queues_the_ready_cells() {
    Diff::new(entry!(0x0045_9920, tes_p2::fn_00459920(Ptr<TES>)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let grid = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x08, grid);
            e.mem.set_u32(CONTROL + 0x100, 1);
            e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
            let cell = e.mem.alloc(0x10);
            let slot = e.mem.alloc(0x10);
            e.mem.set_u32(slot, cell);
            e.mem.set_u32(CONTROL + 8, slot);
            e.register(0x004b_a490, answer_control_8);
            let interior = e.mem.alloc(0x10);
            if case.word(0) == 0 {
                e.set_global(0x011c_3f2c, 0u32);
            } else {
                e.set_global(0x011c_3f2c, 0x5000u32);
                e.mem
                    .set_u32(CONTROL, if case.word(0) == 2 { interior } else { 0 });
                e.mem
                    .set_u32(CONTROL + 4, if case.word(0) == 2 { 0 } else { 1 });
                e.register(0x005f_36f0, answer_control);
                e.register(0x0045_0ff0, answer_control_4);
            }
            e.register(0x0055_71a0, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00459a00_walks_the_ready_cells() {
    Diff::new(entry!(0x0045_9a00, tes_p2::fn_00459a00(Ptr<TES>)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let grid = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x08, grid);
            e.mem.set_u32(CONTROL + 0x100, 1);
            e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
            let cell = e.mem.alloc(0x10);
            let slot = e.mem.alloc(0x10);
            e.mem.set_u32(slot, cell);
            e.mem.set_u32(CONTROL + 8, slot);
            e.register(0x004b_a490, answer_control_8);
            let interior = e.mem.alloc(0x10);
            if case.word(0) == 0 {
                e.set_global(0x011c_3f2c, 0u32);
            } else {
                e.set_global(0x011c_3f2c, 0x5000u32);
                e.mem
                    .set_u32(CONTROL, if case.word(0) == 2 { interior } else { 0 });
                e.mem
                    .set_u32(CONTROL + 4, if case.word(0) == 2 { 0 } else { 1 });
                e.register(0x005f_36f0, answer_control);
                e.register(0x0045_0ff0, answer_control_4);
            }
            e.register(0x0055_73e0, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_init_distant_texture_blending_refreshes_scene_objects() {
    Diff::new(entry!(
        0x0045_cac0,
        tes_p2::tes_init_distant_texture_blending(Ptr<TES>)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        let grid = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x08, grid);
        e.mem.set_u32(CONTROL + 0x100, 1);
        e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
        let cell = e.mem.alloc(0x10);
        let slot = e.mem.alloc(0x10);
        e.mem
            .set_u32(slot, if case.word(0) == 0 { 0 } else { cell });
        e.mem.set_u32(CONTROL + 8, slot);
        e.register(0x004b_a490, answer_control_8);
        e.mem.set_u32(CONTROL, 0x6000);
        e.mem.set_u32(CONTROL + 4, u32::from(case.word(0) == 1));
        e.register(0x0054_6fb0, answer_control);
        e.register(0x0045_cb90, answer_control_4);
        e.register(0x0054_00e0, zero);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_get_nav_mesh_info_map_creates_once() {
    Diff::new(entry!(
        0x0045_af00,
        tes_p2::tes_get_nav_mesh_info_map(Ptr<TES>) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        if case.word(0) == 0 {
            e.mem.set_u32(this + 0xbc, 0x7000);
        }
        e.set_global(0x011c_3f2c, if case.word(0) == 1 { 0 } else { 0x5000 });
        e.mem.set_u32(CONTROL, u32::from(case.word(0) == 2));
        e.mem.set_u32(CONTROL + 4, 0x8000);
        e.mem.set_u32(CONTROL + 8, 0x9000);
        e.register(0x0045_16b0, answer_control);
        e.register(0x0040_1000, answer_control_4);
        e.register(0x006b_5c30, answer_control_8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_set_nav_mesh_info_map_replaces_the_old_one() {
    Diff::new(entry!(
        0x0045_afb0,
        tes_p2::tes_set_nav_mesh_info_map(Ptr<TES>, Ptr)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xc4);
        let old = e.mem.alloc(0x20);
        let vtable = vtable_with(e, 0x40, 0x10, 0x00ff_7010);
        e.mem.set_u32(old, vtable);
        e.register(0x00ff_7010, zero);
        e.register(0x005b_5e40, zero);
        if case.word(0) & 1 != 0 {
            e.mem.set_u32(this + 0xbc, old);
        }
        let map = if case.word(0) & 2 != 0 { old } else { 0 };
        vec![this, map]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0045a520_releases_the_preloaded_models() {
    Diff::new(entry!(0x0045_a520, tes_p2::fn_0045a520(Ptr<TES>)))
        .family(&CELL_REFS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u8(CONTROL + 0x100, u8::from(case.word(0) != 0));
            e.register(0x0040_3df0, |_, _| ret(CONTROL + 0x100));
            e.register(0x0044_5300, zero);
            e.register(0x0066_b0d0, store_second_in_first);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a370_queues_the_default_models() {
    Diff::new(entry!(0x0045_a370, tes_p2::fn_0045a370(Ptr<TES>)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u8(CONTROL + 0x100, u8::from(case.word(0) != 0));
            e.register(0x0040_3df0, |_, _| ret(CONTROL + 0x100));
            e.register(0x0040_4eb0, zero);
            e.register(0x0040_4ee0, zero);
            e.register(0x0044_4040, zero);
            e.register(0x0040_6d00, zero);
            e.register(0x0045_68c0, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_preload_forms_queues_the_form_files() {
    Diff::new(entry!(0x0045_a1e0, tes_p2::tes_preload_forms(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450, 0x0040_b460, 0x0082_56d0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let old = e.mem.alloc(0x10);
            e.mem
                .set_u32(this + 0xac, if case.word(0) != 0 { old } else { 0 });
            e.register(0x0040_4eb0, zero);
            e.register(0x0040_4ee0, zero);
            e.register(0x0040_1000, bump_block);
            e.register(0x00c3_c590, same_first);
            e.register(0x0044_dd60, zero);
            e.register(0x00fd_f1c4, zero);
            e.register(0x0040_b460, zero);
            let handler = e.mem.alloc(0x200);
            e.set_global(0x011c_3f2c, handler);
            e.mem.set_u32(handler + 0x180, 0);
            e.set_global(0x011c_a278, 0u32);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0045a600_preloads_the_water_textures() {
    Diff::new(entry!(0x0045_a600, tes_p2::fn_0045a600(Ptr<TES>)))
        .goes_by_address(&[
            0x0055_9450,
            0x0082_56d0,
            0x0045_a730,
            0x0068_15c0,
            0x0072_6070,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let handler = e.mem.alloc(0x200);
            e.set_global(0x011c_3f2c, handler);
            e.mem.set_u8(CONTROL + 0x100, u8::from(case.word(0) != 0));
            e.register(0x0040_8d60, |_, _| ret(CONTROL + 0x100));
            e.register(0x0070_ec90, zero);
            e.register(0x0040_4eb0, zero);
            e.register(0x0040_4ee0, zero);
            let node = e.mem.alloc(0x10);
            e.mem.set_u32(handler + 0x130, node);
            e.mem.set_u32(node, 0x8000);
            e.mem.set_u32(node + 4, 0);
            e.register(0x0082_56d0, both_zero);
            e.mem.set_u32(CONTROL, 1);
            e.mem.set_u32(CONTROL + 4, 0x9000);
            e.register(0x0058_0080, answer_control);
            e.register(0x0063_3c90, store_second_in_first);
            e.register(0x0058_00a0, answer_control_4);
            e.register(0x0045_68c0, zero);
            e.register(0x0058_00c0, zero);
            e.register(0x0045_cec0, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

/// Whether a cache entry (its first argument) holds the key at `CONTROL`.
fn holds_key(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.u32(a[0]) == e.mem.u32(CONTROL)))
}

/// The world of the temporary particle cache's entry functions: the loader's doubles and the
/// allocation helpers.
fn particle_cache_world(e: &mut Engine) {
    batch_pages(e);
    e.map(CONTROL + 0x1000, 0x1000);
    e.register(0x0040_1000, bump_block);
    e.register(0x0063_3c90, store_second_in_first);
    e.register(0x0066_b0d0, store_second_in_first);
    e.register(0x00ec_782f, zero);
    e.register(0x00a5_d680, same_first_plus_100);
    e.register(0x0082_2510, holds_key);
}

/// The first argument plus 0x100 (a clone's stand-in).
fn same_first_plus_100(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0].wrapping_add(0x100))
}

#[test]
fn tes_add_temporary_particle_object_to_cache_links_an_entry() {
    Diff::new(entry!(
        0x0045_a9a0,
        tes_p2::tes_add_temporary_particle_object_to_cache(Ptr<TES>, u32)
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0044_ddc0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        particle_cache_world(e);
        let this = e.mem.alloc(0xc4);
        let object = e.mem.alloc(0x200);
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x1111);
        e.mem.set_u32(CONTROL, object);
        if case.word(0) == 2 {
            e.mem.set_u32(this + 0xb0, entry);
            e.mem.set_u32(entry, object);
            e.mem.set_u32(entry + 8, 0);
        }
        vec![this, if case.word(0) == 0 { 0 } else { object }]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_setup_temporary_particle_cache_fills_once() {
    Diff::new(entry!(
        0x0045_a750,
        tes_p2::tes_setup_temporary_particle_cache(Ptr<TES>)
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0044_ddc0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        particle_cache_world(e);
        let this = e.mem.alloc(0xc4);
        e.mem.set_u8(0x011c_3f08, u8::from(case.word(0) != 0));
        e.register(0x0040_4eb0, zero);
        e.register(0x0040_4ee0, zero);
        e.mem.set_u8(CONTROL + 0x100, 1);
        e.register(0x0040_3df0, |_, _| ret(CONTROL + 0x100));
        let loader = e.mem.alloc(0x10);
        e.set_global(0x011c_3b3c, loader);
        e.mem.set_u32(CONTROL + 8, 0x9000);
        e.register(0x0044_7080, answer_control_8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0045ac80_empties_the_particle_cache() {
    Diff::new(entry!(0x0045_ac80, tes_p2::fn_0045ac80(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0044_ddc0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            particle_cache_world(e);
            let this = e.mem.alloc(0xc4);
            let entry = e.mem.alloc(0x10);
            let cells = e.mem.alloc(0x10);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0xb0, entry);
                e.mem.set_u32(entry + 4, cells);
                e.mem.set_u32(entry + 8, 0);
            }
            e.mem.set_u8(CONTROL + 0x100, u8::from(case.word(0) != 0));
            e.register(0x0040_3df0, |_, _| ret(CONTROL + 0x100));
            let loader = e.mem.alloc(0x10);
            e.set_global(0x011c_3b3c, loader);
            e.register(0x0045_cec0, zero);
            e.register(0x0066_7120, zero);
            e.register(0x0040_1030, zero);
            e.register(0x0044_5300, zero);
            vec![this]
        })
        .run()
        .assert_same();
}

/// More stand-ins answering the word at `CONTROL + 4 * index`.
macro_rules! control_answers {
    ($($name:ident => $index:expr),* $(,)?) => {
        $(fn $name(e: &mut Engine, _: &[u32]) -> Ret { ret(e.mem.u32(CONTROL + 4 * $index)) })*
    };
}
control_answers!(
    answer_control_36 => 9,
    answer_control_40 => 10,
    answer_control_44 => 11,
    answer_control_48 => 12,
    answer_control_260 => 65,
    answer_control_264 => 66,
    answer_control_268 => 67,
    answer_control_272 => 68,
);

/// A tick count that advances: the counter at `CONTROL + 0x40`, answered from `CONTROL + 0x44`.
fn tick(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(CONTROL + 0x40);
    e.mem.set_u32(CONTROL + 0x40, n + 1);
    ret(e.mem.u32(CONTROL + 0x44).wrapping_add(n))
}

/// The grid array slot at `CONTROL + 0x104 + 4 * (x * grids + y)`, grids at `CONTROL + 0x100`.
fn grid_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let grids = e.mem.u32(CONTROL + 0x100);
    ret(e.mem.u32(CONTROL + 0x104) + 4 * (a[1] * grids + a[2]))
}

/// Reads bytes: a four-byte read (the grid side) writes `uGridsToLoad` into the buffer.
fn read_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    if a[2] == 4 {
        e.mem.set_u32(a[1], e.mem.u32(CONTROL + 0x100));
    }
    Ret::default()
}

/// Writes `CONTROL + 0x104` into the second argument (a form id read out).
fn form_id_out(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[1], e.mem.u32(CONTROL + 0x108));
    Ret::default()
}

#[test]
fn tes_save_game_writes_this_class() {
    Diff::new(entry!(0x0045_9230, tes_p2::tes_save_game(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0068_15c0, 0x0072_6070, 0x0084_e3a0, 0x0040_fbe0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let save = e.mem.alloc(0x40);
            e.set_global(0x011d_e45c, save);
            e.mem
                .set_u8(CONTROL + 0x100, u8::from(case.word(0) & 2 != 0));
            e.register(0x0040_8d60, |_, _| ret(CONTROL + 0x100));
            e.mem.set_u32(CONTROL, u32::from(case.word(0) & 1 != 0));
            e.register(0x0086_2110, answer_control);
            e.mem
                .set_u32(CONTROL + 8, if case.word(0) == 3 { 0x8000 } else { 0x20 });
            let positions = e.mem.alloc(0x28000);
            e.mem.set_u32(CONTROL + 0x20, positions);
            e.register(0x0082_5c00, next_position);
            e.register(0x0085_79b0, zero);
            e.register(0x0085_7a10, zero);
            e.mem
                .set_u32(CONTROL + 0x18, if case.word(0) >= 1 { 0x32 } else { 0x31 });
            e.register(0x008d_f040, answer_control_24);
            e.register(0x0040_fbe0, zero);
            e.register(0x005b_5e40, zero);
            e.register(0x004f_d3e0, zero);
            let list = e.mem.alloc(0x20);
            e.mem.set_u32(CONTROL + 0x10, list);
            e.register(0x0050_d100, answer_control_16);
            e.mem.set_u32(CONTROL + 0x14, 2);
            e.register(0x005a_e380, answer_control_20);
            let entry = e.mem.alloc(0x10);
            let form = e.mem.alloc(0x10);
            e.mem.set_u32(form + 0xc, 0x1234);
            e.mem
                .set_u32(entry, if case.word(0) == 1 { 0 } else { form });
            let node = e.mem.alloc(0x10);
            e.mem.set_u32(node, entry);
            e.mem.set_u32(node + 4, 0);
            e.mem
                .set_u32(list, if case.word(0) & 4 != 0 { node } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_save_game_ov2_writes_the_grid() {
    Diff::new(entry!(
        0x0045_9490,
        tes_p2::tes_save_game_ov2(Ptr<TES>, Ptr)
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x0068_15c0, 0x0072_6070, 0x0084_e3a0])
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        let grid = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x08, grid);
        let grids = case.word(0);
        e.mem.set_u32(CONTROL + 0x100, grids);
        e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
        let buffer = e.mem.alloc(0x10);
        e.register(0x0086_5f20, |_, _| ret(0x1111));
        e.register(0x0086_5df0, zero);
        e.register(0x0086_5e50, zero);
        e.register(0x0086_5ff0, zero);
        e.register(0x0086_5db0, zero);
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, 0x9000);
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node, entry);
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(this + 0x9c, node);
        e.mem.set_u32(CONTROL + 0x104, CONTROL + 0x200);
        e.register(0x004b_a490, grid_slot);
        for index in 0..grids * grids {
            let cell = if index % 2 == 0 {
                0
            } else {
                let cell = e.mem.alloc(0x10);
                e.mem.set_u32(cell + 0xc, 0xa000 + index);
                cell
            };
            e.mem.set_u32(CONTROL + 0x200 + 4 * index, cell);
        }
        e.set_global(0x011c_3f2c, 0x5000);
        e.mem.set_u32(CONTROL + 0x28, 1);
        e.register(0x0046_9860, answer_control_40);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_load_game_reads_this_class() {
    Diff::new(entry!(0x0045_95e0, tes_p2::tes_load_game(Ptr<TES>, Ptr)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0084_e3a0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            e.map(0x011d_d000, 0x1000);
            e.map(CONTROL + 0x1000, 0x1000);
            e.set_global(0x011d_df38, 0x5000u32);
            let this = e.mem.alloc(0xc4);
            let grid = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x08, grid);
            let buffer = e.mem.alloc(0x10);
            e.mem.set_u32(CONTROL, 2);
            e.register(0x0086_4a60, answer_control);
            e.register(0x0040_1000, bump_block);
            e.mem.set_u32(CONTROL + 0x10, 0x1234);
            e.register(0x0086_48a0, answer_control_16);
            e.mem.set_u32(CONTROL + 0x14, 0x2000);
            e.register(0x0048_39c0, answer_control_20);
            e.mem.set_u32(CONTROL + 0x18, 0x3000);
            e.register(0x00ec_43fb, answer_control_24);
            e.mem.set_u32(CONTROL + 0x100, 1);
            e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
            e.register(0x0086_4980, read_bytes);
            e.mem.set_u32(CONTROL + 0x108, 0x7000);
            e.register(0x0086_48e0, form_id_out);
            e.register(0x005a_e3d0, zero);
            e.mem.set_u32(CONTROL + 0x104, CONTROL + 0x200);
            e.register(0x004b_a490, grid_slot);
            let cell = e.mem.alloc(0x20);
            e.mem.set_u32(cell + 0xc, 0xb000);
            let vtable = vtable_with(e, 0x140, 0x128, 0x00ff_7020);
            e.mem.set_u32(cell, vtable);
            e.register(0x00ff_7020, zero);
            e.mem.set_u32(CONTROL + 0x200, cell);
            e.set_global(0x011c_3f2c, 0x5000u32);
            e.mem.set_u32(CONTROL + 0x28, u32::from(case.word(0) != 0));
            e.register(0x0046_9860, answer_control_40);
            e.register(0x0084_a9c0, zero);
            vec![this, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00459750_finishes_the_buffered_cells() {
    Diff::new(entry!(0x0045_9750, tes_p2::fn_00459750(Ptr<TES>)))
        .family(&CELL_REFS)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            batch_pages(e);
            let this = e.mem.alloc(0xc4);
            let interior = e.mem.alloc(0x10);
            let exterior = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x38, interior);
            e.mem.set_u32(this + 0x3c, exterior);
            let cell = e.mem.alloc(0x30);
            e.mem
                .set_u8(cell + 0x26, if case.word(0) != 0 { 6 } else { 2 });
            e.mem.set_u32(interior, cell);
            e.mem.set_u32(exterior, cell);
            e.mem.set_u32(CONTROL, cell);
            e.mem.set_u32(CONTROL + 0x100, 2);
            e.register(0x0043_d4d0, |_, _| ret(CONTROL + 0x100));
            e.register(0x0054_ba00, zero);
            e.register(0x0062_8da0, zero);
            e.mem
                .set_u32(this + 0xc0, if case.word(0) != 0 { 0x1234 } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_test_cell_logs_and_loads() {
    Diff::new(entry!(
        0x0045_9d20,
        tes_p2::tes_test_cell(Ptr<TES>, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x0040_fbe0, 0x0084_e3a0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        e.map(0x011e_0000, 0x1000);
        e.map(0x0120_2000, 0x1000);
        let this = e.mem.alloc(0xc4);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(cell + 0x18, 0x8000);
        e.mem.set_u32(cell + 0xc, 0xc000);
        e.mem.set_u32(CONTROL, 0x9000);
        e.mem.set_u32(CONTROL + 4, u32::from(case.word(0) == 1));
        e.mem.set_u32(CONTROL + 8, 3);
        e.mem.set_u32(CONTROL + 12, 4);
        e.mem.set_u32(CONTROL + 0x40, 0);
        e.mem.set_u32(CONTROL + 0x44, 0x1000);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f32(0x0101_7e70, 0.5);
        e.mem.set_u32(CONTROL + 0x40, 0);
        e.mem.set_u32(CONTROL + 0x44, 0x1000);
        e.register(0x0045_7fe0, tick);
        e.register(0x0040_8da0, answer_control);
        e.register(0x0084_e3a0, read_c);
        e.register(0x0040_fbe0, zero);
        e.register(0x0042_5fd0, answer_control_4);
        e.register(0x0054_4c30, answer_control_8);
        e.register(0x0054_4c60, answer_control_12);
        e.register(0x0093_db60, zero);
        e.set_global(0x011d_ea3c, 0x5000u32);
        e.set_global(0x0120_2d98, 0x6000u32);
        e.register(0x0045_6520, zero);
        e.register(0x0086_7a40, zero);
        e.register(0x0096_eb40, zero);
        e.register(0x0096_d810, zero);
        e.register(0x0086_1f20, zero);
        e.set_global(0x011d_e7b8, 0u32);
        e.set_global(0x011e_0e80, 0u32);
        let cell = if case.word(0) == 0 { 0 } else { cell };
        vec![this, cell, 4, 0x1000]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_run_cell_test_walks_the_world_spaces() {
    Diff::new(entry!(
        0x0045_9ae0,
        tes_p2::tes_run_cell_test(Ptr<TES>, u32)
    ))
    .goes_by_address(&[
        0x0040_fbe0,
        0x0082_56d0,
        0x0068_15c0,
        0x0072_6070,
        0x0084_e3a0,
        0x0045_9d20,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        let this = e.mem.alloc(0xc4);
        let handler = e.mem.alloc(0x200);
        if case.word(0) != 0 {
            e.set_global(0x011c_3f2c, handler);
            let node = e.mem.alloc(0x10);
            e.mem.set_u32(node, if case.word(0) == 2 { 0 } else { 0 });
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(CONTROL + 0x20, node);
            e.register(0x0046_0140, answer_control_32);
            e.register(0x0082_56d0, both_zero);
            e.register(0x0046_19b0, zero);
            e.mem.set_u32(CONTROL + 0x24, 1);
            e.register(0x0046_1960, answer_control_36);
            e.register(0x0046_1980, |_, _| ret(0));
        } else {
            e.set_global(0x011c_3f2c, 0u32);
            e.register(0x0046_0140, zero);
            e.register(0x0082_56d0, both_zero);
            e.register(0x0046_19b0, zero);
            e.register(0x0046_1960, zero);
            e.register(0x0046_1980, |_, _| ret(0));
        }
        e.register(0x0095_26a0, zero);
        e.register(0x0040_fbe0, zero);
        e.register(0x0070_37e0, zero);
        e.mem.set_u32(CONTROL + 0x40, 0);
        e.mem.set_u32(CONTROL + 0x44, 0x1000);
        e.register(0x0045_7fe0, tick);
        vec![this, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_preload_addon_nodes_loads_the_models() {
    Diff::new(entry!(
        0x0045_9f10,
        tes_p2::tes_preload_addon_nodes(Ptr<TES>)
    ))
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0055_9450, 0x0040_b460])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        batch_pages(e);
        e.map(CONTROL + 0x1000, 0x1000);
        e.mem.set_u32(CONTROL + 4, 0);
        let this = e.mem.alloc(0xc4);
        let old = e.mem.alloc(0x10);
        e.mem
            .set_u32(this + 0xa4, if case.word(0) == 0 { old } else { 0 });
        e.register(0x0040_4eb0, zero);
        e.register(0x0040_4ee0, zero);
        e.register(0x0040_1000, bump_block);
        e.register(0x00c3_c590, same_first);
        e.register(0x0044_dd60, zero);
        e.register(0x00fd_f1c4, zero);
        e.register(0x0040_b460, zero);
        let handler = e.mem.alloc(0x200);
        e.set_global(0x011c_3f2c, handler);
        e.mem.set_u32(CONTROL + 0x100, 1);
        e.register(0x0065_8930, answer_control);
        let node = e.mem.alloc(0x60);
        e.mem.set_u32(node + 0x58, 0x1234);
        let sub = e.mem.alloc(0x20);
        let sub_vtable = vtable_with(e, 0x40, 0x14, 0x00ff_7030);
        e.mem.set_u32(sub, sub_vtable);
        e.mem.set_u32(node + 0x30, sub);
        e.register(0x00ff_7030, answer_control_264);
        e.mem.set_u32(CONTROL + 0x110, node);
        e.register(0x0046_17e0, answer_control_272);
        e.mem.set_u32(CONTROL + 0x104, u32::from(case.word(0) == 1));
        e.register(0x0044_8bf0, answer_control_260);
        let loader = e.mem.alloc(0x10);
        e.set_global(0x011c_3b3c, loader);
        e.mem.set_u32(CONTROL + 0x10c, CONTROL + 0x800);
        e.register(0x0044_7080, answer_control_268);
        e.register(0x0044_5300, zero);
        e.register(0x0044_3d30, zero);
        e.register(0x0068_a830, answer_control_44);
        e.register(0x0040_30d0, zero);
        e.register(0x0059_e300, answer_control_44);
        e.register(0x0070_5b10, zero);
        // The scene root the model attaches to.
        let root = e.mem.alloc(0x100);
        let root_vtable = vtable_with(e, 0x100, 0xdc, 0x00ff_7040);
        e.mem.set_u32(root, root_vtable);
        e.register(0x00ff_7040, zero);
        e.set_global(0x011d_ed58, root);
        vec![this]
    })
    .run()
    .assert_same();
}
