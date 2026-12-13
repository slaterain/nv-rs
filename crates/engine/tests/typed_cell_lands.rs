//! The differential tests of `engine_typed::cell_refs::tesland` (the batch cell-028, `00533120`
//! to `00539500`): `TESObjectLAND`'s constructor, destructors and statics, the cell accessors and
//! flag bits, the vertex, normal and colour readers, the record loaders, the mesh builders, the
//! Havok MOPP code and the save writer, each against its translation.
//!
//! Every test builds its world from scratch: the globals a function reads are mapped and set, the
//! objects it follows are allocated with their fields written, and every callee it hands work to
//! is either a stand-in registered in the setup or a translation that runs as itself.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::cell_refs::tesland;
use engine_typed::cell_refs::CELL_REFS;

/// Fixed objects of the mesh-builder test.
const SCHEDULER: u32 = 0x0301_0000;
const RENDERER: u32 = 0x0301_0100;
const ROOT: u32 = 0x0301_0200;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn zero(_: &mut Engine, _: &[u32]) -> Ret {
    ret(0)
}

fn one(_: &mut Engine, _: &[u32]) -> Ret {
    ret(1)
}

/// Maps every page of this unit's globals, constants, strings and vtables.
fn map_unit(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0101_e000,
        0x0102_3000,
        0x0102_d000,
        0x0102_e000,
        0x0118_7000,
        0x0118_a000,
        0x0118_b000,
        0x011a_9000,
        0x011c_3000,
        0x011c_9000,
        0x011c_a000,
        0x011f_4000,
        0x0301_0000,
        0x0301_1000,
    ] {
        e.map(page, 0x1000);
    }
}

/// A table of virtual slots: a block whose slot `n` holds `targets[n / 4]`.
fn vtable(e: &mut Engine, size: u32, targets: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(size);
    for (slot, target) in targets {
        e.mem.set_u32(table + slot, *target);
    }
    table
}

/// The allocator: a fresh block of the asked size.
fn allocate(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0].max(4)))
}

/// `memcpy`: really copies.
fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
    // A null side is left alone: the game would fault, but the comparison of the calls still
    // sees that both sides asked for the same copy.
    if a[0] != 0 && a[1] != 0 {
        let bytes: Vec<u8> = (0..a[2]).map(|i| e.mem.u8(a[1] + i)).collect();
        for (i, byte) in bytes.iter().enumerate() {
            e.mem.set_u8(a[0] + i as u32, *byte);
        }
    }
    Ret::default()
}

/// `memset`: really fills.
fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        e.mem.set_u8(a[0] + i, a[1] as u8);
    }
    Ret::default()
}

/// `NiPoint2(x, y)`: stores the two floats at `this` and returns it.
fn point2_construct(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    e.mem.set_u32(a[0] + 4, a[2]);
    ret(a[0])
}

/// `NiColorA(r, g, b, a)`: stores the four floats at `this` and returns it.
fn color_construct(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..4 {
        e.mem.set_u32(a[0] + 4 * i as u32, a[1 + i as usize]);
    }
    ret(a[0])
}

/// `NiColorA`'s default constructor: zeroes the four floats.
fn color_default_construct(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..4 {
        e.mem.set_u32(a[0] + 4 * i, 0);
    }
    ret(a[0])
}

/// The shared default blocks the allocators copy from, at their globals.
fn default_blocks(e: &mut Engine) {
    let block = e.mem.alloc(0x10000);
    for (global, offset) in [
        (0x011c_9ed4, 0u32),
        (0x011c_9ed8, 0x2000),
        (0x011c_9edc, 0x4000),
        (0x011c_9ee0, 0x6000),
        (0x011c_9eec, 0x8000),
        (0x011c_9ef0, 0x9000),
        (0x011c_9ef8, 0xa000),
    ] {
        e.set_global(global, block + offset);
    }
    let texture = e.mem.alloc(0x40);
    e.set_global(0x011c_9f04, texture);
}

/// `WorldSpace::FindLandDataInFile`: the file in the answer cell and the offset.
fn find_land_data(e: &mut Engine, a: &[u32]) -> Ret {
    let file = e.mem.u32(0x0301_0400);
    e.mem.set_u32(a[3], file);
    e.mem.set_u32(a[4], 0x30);
    ret(1)
}

/// The word a stand-in answers from a fixed mapped cell.
fn answer0(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(0x0301_0400))
}

/// The word in the second answer cell.
fn answer1(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(0x0301_0404))
}

/// The word in the third answer cell.
fn answer2(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(0x0301_0408))
}

/// A land object of its own.
fn land(e: &mut Engine) -> u32 {
    e.mem.alloc(0x2c)
}

/// A loaded-data object of its own.
fn loaded(e: &mut Engine) -> u32 {
    e.mem.alloc(0xa4)
}

// ---------------------------------------------------------------------------
// The flags and the small accessors.
// ---------------------------------------------------------------------------

#[test]
fn fn_00533240_stores_the_child_cell_vtable() {
    Diff::new(entry!(0x0053_3240, tesland::fn_00533240(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x1234_5678])])
        .setup(|e, _| {
            map_unit(e);
            vec![land(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005331f0_reads_the_parent_cell() {
    Diff::new(entry!(0x0053_31f0, tesland::fn_005331f0(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            let parent = if case.word(0) % 3 == 0 {
                0
            } else {
                e.mem.alloc(0x40)
            };
            e.mem.set_u32(this + 0x20, parent);
            vec![this + 0x18]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534140_reads_the_world_space_flag() {
    Diff::new(entry!(0x0053_4140, tesland::fn_00534140(u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x3ff, 0x400, 0x800, 0x401, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534160_sets_or_clears_the_world_space_flag() {
    Diff::new(entry!(0x0053_4160, tesland::fn_00534160(u32, bool)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x400, 0x800, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005341a0_sets_or_clears_the_mopp_flag() {
    Diff::new(entry!(0x0053_41a0, tesland::fn_005341a0(u32, bool)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x400, 0x800, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005341e0_reads_the_edited_flag() {
    Diff::new(entry!(0x0053_41e0, tesland::fn_005341e0(u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x10, 0x8, 0x18, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534200_sets_or_clears_the_edited_flag() {
    Diff::new(entry!(0x0053_4200, tesland::fn_00534200(u32, bool)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x10, 0x8, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00539460_checks_the_data_flags() {
    Diff::new(entry!(0x0053_9460, tesland::fn_00539460(u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8, 0x10, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005394a0_reads_the_loaded_flag() {
    Diff::new(entry!(0x0053_94a0, tesland::fn_005394a0(u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 8, 7, 0x10, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005394c0_sets_or_clears_the_loaded_flag() {
    Diff::new(entry!(0x0053_94c0, tesland::fn_005394c0(u32, bool)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 8, 0xf, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00535ae0_reads_the_default_land_texture() {
    Diff::new(entry!(0x0053_5ae0, tesland::fn_00535ae0() -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.set_global(0x011c_9f04, 0x1000u32 + case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_additional_geometry_data_get_rtti_answers_the_rtti() {
    Diff::new(entry!(
        0x0053_7ca0,
        tesland::ni_additional_geometry_data_get_rtti() -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        map_unit(e);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_packed_additional_geometry_data_get_rtti_answers_the_rtti() {
    Diff::new(entry!(
        0x0053_7d00,
        tesland::bs_packed_additional_geometry_data_get_rtti() -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[])
    .setup(|e, _| {
        map_unit(e);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00538e30_stores_the_base_object_vtable() {
    Diff::new(entry!(0x0053_8e30, tesland::fn_00538e30(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, _| {
            map_unit(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00538f20_stores_the_base_object_vtable() {
    Diff::new(entry!(0x0053_8f20, tesland::fn_00538f20(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00538f40_clears_four_words() {
    Diff::new(entry!(0x0053_8f40, tesland::fn_00538f40(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            let this = e.mem.alloc(0x20);
            for i in 0..6 {
                e.mem.set_u32(this + 4 * i, 0x1111_1111 + i);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537d40_stores_the_vtable_and_destructs() {
    Diff::new(entry!(0x0053_7d40, tesland::fn_00537d40(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x00a7_3080, nothing);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537ce0_runs_the_member_destructor() {
    Diff::new(entry!(0x0053_7ce0, tesland::fn_00537ce0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0054_0800, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00533fd0_reads_the_cell_x() {
    Diff::new(entry!(0x0053_3fd0, tesland::fn_00533fd0(u32) -> i32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0054_4c30, |e, a| ret(e.mem.u32(a[0] + 0x30)));
            let this = land(e);
            match case.word(0) % 4 {
                0 => {}
                1 => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x98, -7);
                    e.mem.set_u32(this + 0x28, data);
                }
                2 => {
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x30, 0x99);
                    e.mem.set_u32(this + 0x20, cell);
                }
                _ => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x98, 5);
                    e.mem.set_u32(this + 0x28, data);
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x30, 7);
                    e.mem.set_u32(this + 0x20, cell);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534010_reads_the_cell_y() {
    Diff::new(entry!(0x0053_4010, tesland::fn_00534010(u32) -> i32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0054_4c60, |e, a| ret(e.mem.u32(a[0] + 0x34)));
            let this = land(e);
            match case.word(0) % 4 {
                0 => {}
                1 => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x9c, -9);
                    e.mem.set_u32(this + 0x28, data);
                }
                2 => {
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x34, 0x66);
                    e.mem.set_u32(this + 0x20, cell);
                }
                _ => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x9c, 4);
                    e.mem.set_u32(this + 0x28, data);
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x34, 8);
                    e.mem.set_u32(this + 0x20, cell);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534050_returns_the_cell_corner_x() {
    Diff::new(entry!(0x0053_4050, tesland::fn_00534050(u32) -> f64))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x7fff, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            match case.word(0) % 3 {
                0 => {}
                1 => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x98, case.word(0) as i32);
                    e.mem.set_u32(this + 0x28, data);
                }
                _ => {
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x30, case.word(0));
                    e.mem.set_u32(this + 0x20, cell);
                    e.register(0x0054_4c30, |e, a| ret(e.mem.u32(a[0] + 0x30)));
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534080_returns_the_cell_corner_y() {
    Diff::new(entry!(0x0053_4080, tesland::fn_00534080(u32) -> f64))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x7fff, 0xffff_ffff])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            match case.word(0) % 3 {
                0 => {}
                1 => {
                    let data = loaded(e);
                    e.mem.set_i32(data + 0x9c, case.word(0) as i32);
                    e.mem.set_u32(this + 0x28, data);
                }
                _ => {
                    let cell = e.mem.alloc(0x100);
                    e.mem.set_u32(cell + 0x34, case.word(0));
                    e.mem.set_u32(this + 0x20, cell);
                    e.register(0x0054_4c60, |e, a| ret(e.mem.u32(a[0] + 0x34)));
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005340b0_reads_the_parent_world_space() {
    Diff::new(entry!(0x0053_40b0, tesland::fn_005340b0(u32) -> u32))
        .family_with_doubles(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0054_ddd0, |e, a| ret(e.mem.u32(a[0] + 0x10)));
            let this = land(e);
            if case.word(0) != 0 {
                let cell = e.mem.alloc(0x40);
                e.mem.set_u32(cell + 0x10, 0x1234_0000 + case.word(0));
                e.mem.set_u32(this + 0x20, cell);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_object_land_set_cell_stores_the_cell_and_the_flag() {
    Diff::new(entry!(
        0x0053_40e0,
        tesland::tes_object_land_set_cell(u32, u32)
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0054_ddd0, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        e.register(0x0058_6390, |e, a| ret(e.mem.u32(a[0] + 0x14)));
        let this = land(e);
        e.mem.set_u32(this + 0x1c, case.word(1) << 2);
        let cell = if case.word(0) == 0 {
            0
        } else {
            let cell = e.mem.alloc(0x40);
            let world_space = e.mem.alloc(0x40);
            e.mem.set_u32(cell + 0x10, world_space);
            e.mem.set_u32(world_space + 0x14, case.word(1));
            cell
        };
        vec![this, cell]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_object_land_tes_object_land_builds_the_form() {
    Diff::new(entry!(
        0x0053_3120,
        tesland::tes_object_land_tes_object_land(u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, _case| {
        map_unit(e);
        e.set_global(0x011c_9efc, 1u8);
        e.set_global(0x011c_9f00, 7u32);
        e.register(0x0048_3370, nothing);
        e.register(0x0052_8cb0, nothing);
        e.register(0x0040_3d30, mem_set);
        e.register(0x004f_15a0, nothing);
        vec![land(e)]
    })
    .run()
    .assert_same();
}

/// The world of the destructor and the deleting destructor: a land with no loaded data (so the
/// unload is short), its queued-texture slot and, for the statics branch, the shared blocks.
fn destructor_world(e: &mut Engine, lands_in_use: u32, statics: bool) -> u32 {
    e.set_global(0x011c_9f00, lands_in_use);
    e.register(0x0040_1030, nothing);
    e.register(0x0066_b0d0, nothing);
    e.register(0x0048_3710, nothing);
    e.register(0x0048_3630, nothing);
    if statics {
        for block in [
            0x011c_9ee8,
            0x011c_9eec,
            0x011c_9ef0,
            0x011c_9ef4,
            0x011c_9ef8,
        ] {
            e.set_global(block, block + 0x100);
        }
        for quadrant in 0..4 {
            e.set_global(0x011c_9ed4 + 4 * quadrant, 0x2000 + quadrant);
        }
        e.set_global(0x011c_9efc, 1u8);
        let property_vtable = vtable(e, 0x20, &[(0x10, 0x00e0_0100)]);
        let property = e.mem.alloc(0x20);
        e.mem.set_u32(property, property_vtable);
        e.set_global(0x011c_a000, property);
        let texture_vtable = vtable(e, 0x20, &[(0x10, 0x00e0_0104)]);
        let texture = e.mem.alloc(0x20);
        e.mem.set_u32(texture, texture_vtable);
        e.set_global(0x011c_9f04, texture);
        let set_vtable = vtable(e, 0x20, &[(0x10, 0x00e0_0108)]);
        let set = e.mem.alloc(0x20);
        e.mem.set_u32(set, set_vtable);
        e.set_global(0x011c_9f08, set);
        e.register(0x00e0_0100, nothing);
        e.register(0x00e0_0104, nothing);
        e.register(0x00e0_0108, nothing);
    }
    let this = land(e);
    this
}

#[test]
fn tes_object_land_destructor_releases_the_land() {
    Diff::new(entry!(
        0x0053_3260,
        tesland::tes_object_land_destructor(u32)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_unit(e);
        let this = destructor_world(e, if case.word(0) == 0 { 1 } else { 3 }, true);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_object_land_scalar_deleting_destructor_frees_when_asked() {
    Diff::new(entry!(
        0x0053_3210,
        tesland::tes_object_land_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        let this = destructor_world(e, 3, false);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// InitializeStatics, and the texturing property setters it uses.
// ---------------------------------------------------------------------------

/// Where the stand-in allocator of the statics test hands its blocks out, and the fixed objects.
const BUMP: u32 = 0x0300_0000;
const STATICS_OBJECTS: u32 = 0x0301_0000;
const STATICS_VTABLE: u32 = STATICS_OBJECTS;
const STATICS_TEXTURE: u32 = STATICS_OBJECTS + 0x100;
const STATICS_STRING: u32 = STATICS_OBJECTS + 0x200;
const STATICS_FLOAT_SETTING: u32 = STATICS_OBJECTS + 0x300;

/// A bump allocator over the mapped page at [`BUMP`], recording nothing else.
fn bump_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    let current = e.mem.u32(BUMP);
    let size = (a[0] + 0xf) & !0xf;
    e.mem.set_u32(BUMP, current + size);
    ret(current)
}

/// The `NiAllocateObject` of the statics test: [`bump_allocate`], and the two objects whose fields
/// the code then reads are given the shapes they need (the texture set's base at +0x30 answers
/// slot 0x90; the texturing property's table at +0x1c finds a mapped element).
fn statics_ni_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    let current = e.mem.u32(BUMP);
    let size = (a[0] + 0xf) & !0xf;
    e.mem.set_u32(BUMP, current + size);
    match a[0] {
        0xa0 => e.mem.set_u32(current + 0x30, STATICS_VTABLE),
        0x30 => e.mem.set_u32(current + 0x20, STATICS_OBJECTS + 0x400),
        _ => {}
    }
    ret(current)
}

/// The texture-set slot 0x90: stores a texture into the diffuse smart pointer.
fn statics_diffuse_texture(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[2], STATICS_TEXTURE);
    Ret::default()
}

/// `sprintf`-ish: writes the format address at the buffer's start.
fn format_string(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[2]);
    Ret::default()
}

/// The texturing property assignment: stores the value in the slot.
fn store_slot(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    Ret::default()
}

/// The array element assignment `(table, index, &value)`: stores the value.
fn array_set(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[2]);
    e.mem.set_u32(a[0] + 4 * a[1], value);
    Ret::default()
}

#[test]
fn fn_00533fb0_sets_the_property_mode() {
    Diff::new(entry!(0x0053_3fb0, tesland::fn_00533fb0(u32, u16)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0043_9360, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00533f40_sets_the_first_map_of_the_table() {
    Diff::new(entry!(0x0053_3f40, tesland::fn_00533f40(u32, u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0096_ae90, array_set);
            let this = e.mem.alloc(0x40);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x20, array);
            if case.word(0) % 2 == 0 {
                let object_vtable = vtable(e, 0x10, &[(0, 0x00e0_0200)]);
                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object, object_vtable);
                e.mem.set_u32(array, object);
                e.register(0x00e0_0200, nothing);
            }
            let map = if case.word(0) == 2 { 0 } else { 0x1234_5000 };
            vec![this, map]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_object_land_initialize_statics_builds_the_shared_blocks() {
    Diff::new(entry!(
        0x0053_3420,
        tesland::tes_object_land_initialize_statics()
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_unit(e);
        e.map(BUMP, 0x10000);
        e.map(STATICS_OBJECTS, 0x1000);
        e.mem.set_u32(BUMP, BUMP + 0x1000);
        e.set_global(0x011c_9efc, 0u8);
        e.set_global(0x011c_3f2c, STATICS_OBJECTS + 0x500);
        e.mem.set_u32(STATICS_VTABLE + 0x90, 0x00e0_0300);
        e.mem.set_f32(
            STATICS_FLOAT_SETTING,
            if case.word(0) == 0 { 0.0 } else { 2.5 },
        );
        e.register(0x0040_4eb0, nothing);
        e.register(0x0040_4ee0, nothing);
        e.register(0x00aa_13e0, statics_ni_allocate);
        e.register(0x0040_1000, bump_allocate);
        e.register(0x0059_22e0, |_, a| ret(a[0]));
        e.register(0x0040_3df0, |_, _| ret(STATICS_STRING));
        e.register(0x0040_6d00, format_string);
        e.register(0x0059_2cc0, nothing);
        e.register(0x0051_0130, nothing);
        e.register(0x0054_0c50, |_, a| ret(a[0]));
        e.register(0x0098_4f60, nothing);
        e.register(0x0063_3c90, store_slot);
        e.register(0x00e0_0300, statics_diffuse_texture);
        e.register(0x00a6_9e00, |_, a| ret(a[0]));
        e.register(0x00a6_aa40, |_, a| ret(a[0]));
        e.register(0x0066_b0d0, store_slot);
        e.register(0x0043_9360, nothing);
        e.register(0x0040_3e20, |_, _| ret(STATICS_FLOAT_SETTING));
        e.register(0x005b_5e40, nothing);
        e.register(0x004a_7800, color_default_construct);
        e.register(0x0045_2dc0, point2_construct);
        e.register(0x0045_cec0, nothing);
        vec![]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The vertex, normal and colour readers and the lock.
// ---------------------------------------------------------------------------

/// The word at its first argument, a stand-in getter (0 for a null one).
fn first_word(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] == 0 {
        ret(0)
    } else {
        ret(e.mem.u32(a[0]))
    }
}

/// The word at +4 of its first argument.
fn second_word(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 4))
}

/// The word at +8 of its first argument.
fn third_word(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 8))
}

/// The word at +0xc of its first argument.
fn fourth_word(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 0xc))
}

fn float_512(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret {
        st0: 512.0,
        ..Ret::default()
    }
}

fn float_64(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret {
        st0: 64.0,
        ..Ret::default()
    }
}

fn float_321_5(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret {
        st0: 321.5,
        ..Ret::default()
    }
}

fn float_half(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret {
        st0: 0.5,
        ..Ret::default()
    }
}

/// A lock's constructor: zeroes the three words.
fn lock_construct(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..3 {
        e.mem.set_u32(a[0] + 4 * i, 0);
    }
    Ret::default()
}

/// A lock's index check: reads the words so a bad one shows.
fn lock_check_index(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn fn_00534550_constructs_a_lock() {
    Diff::new(entry!(0x0053_4550, tesland::fn_00534550(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0054_0720, lock_construct);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534570_reads_a_vertex_from_a_lock() {
    Diff::new(entry!(0x0053_4570, tesland::fn_00534570(u32, i32, u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0045_34f0, lock_check_index);
            let lock = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x100);
            let stride = 12 + 4 * (case.word(0) % 3);
            e.mem.set_u32(lock, base);
            e.mem.set_u32(lock + 4, stride);
            e.mem.set_u8(lock + 8, (case.word(0) % 2) as u8);
            for i in 0..24 {
                e.mem.set_u32(base + 4 * i, 0x1000 + i);
            }
            let out = e.mem.alloc(0x10);
            vec![lock, case.word(1), out]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534780_reads_a_locked_colour() {
    Diff::new(entry!(0x0053_4780, tesland::fn_00534780(u32, i32, u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_unit(e);
            e.set_global(0x0101_e568, 255.0f64);
            e.register(0x0045_34f0, lock_check_index);
            let lock = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x100);
            let stride = 4 + 8 * (case.word(0) % 2);
            e.mem.set_u32(lock, base);
            e.mem.set_u32(lock + 4, stride);
            e.mem.set_u8(lock + 8, (case.word(0) / 2 % 2) as u8);
            for i in 0..24 {
                e.mem.set_u32(base + 4 * i, 0x80a0_3040 + i);
            }
            let out = e.mem.alloc(0x10);
            vec![lock, case.word(1), out]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00534240_reads_a_vertex_position() {
    Diff::new(entry!(
        0x0053_4240,
        tesland::fn_00534240(u32, u32, i32, u32)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        let this = land(e);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(out + 8, 0x3f80_0000);
        let has_arrays = case.word(0) % 3 != 0;
        e.register(0x0045_cb90, if has_arrays { one } else { zero });
        e.register(0x0053_a550, float_512);
        e.register(0x0043_b4a0, first_word);
        e.register(0x0049_ec60, first_word);
        if has_arrays {
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            e.mem.set_f32(data + 0xa0, 100.0);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(data + 4, array);
            if case.word(0) % 2 == 1 {
                let block = e.mem.alloc(0x121 * 12);
                for i in 0..0x121 {
                    e.mem.set_u32(block + 12 * i, 0x2000 + i);
                    e.mem.set_u32(block + 12 * i + 4, 0x3000 + i);
                    e.mem.set_u32(block + 12 * i + 8, 0x4000 + i);
                }
                e.mem.set_u32(array, block);
            } else {
                let mesh = e.mem.alloc(0x20);
                let geometry = e.mem.alloc(0x20);
                let positions = e.mem.alloc(0x121 * 12);
                for i in 0..0x121 {
                    e.mem.set_u32(positions + 12 * i, 0x5000 + i);
                }
                e.mem.set_u32(mesh, geometry);
                e.mem.set_u32(geometry, positions);
                let meshes = e.mem.alloc(0x10);
                e.mem.set_u32(meshes, mesh);
                e.mem.set_u32(data, meshes);
            }
        }
        vec![this, case.word(1) % 4, case.word(1), out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00534390_reads_a_vertex_normal() {
    Diff::new(entry!(
        0x0053_4390,
        tesland::fn_00534390(u32, u32, i32, u32)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        let this = land(e);
        let out = e.mem.alloc(0x10);
        let has_arrays = case.word(0) % 3 != 0;
        e.register(0x0045_cb90, if has_arrays { one } else { zero });
        e.register(0x004a_0c10, nothing);
        e.register(0x0043_b4a0, first_word);
        e.register(0x004a_8030, third_word);
        e.register(0x0054_95f0, second_word);
        e.register(0x004a_8a90, first_word);
        e.register(0x0054_0720, lock_construct);
        e.register(0x0045_34f0, lock_check_index);
        e.register(0x00a6_7360, one);
        e.register(0x00a6_75b0, nothing);
        e.register(0x00a6_73d0, nothing);
        if has_arrays {
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(data + 8, array);
            let mesh = e.mem.alloc(0x20);
            let geometry = e.mem.alloc(0x20);
            let geometry_data = e.mem.alloc(0x20);
            let owner_vtable = vtable(e, 0xa0, &[(0x8c, 0x00e0_0400)]);
            let owner = e.mem.alloc(0x20);
            e.mem.set_u32(owner, owner_vtable);
            e.mem.set_u32(geometry_data, owner);
            e.mem.set_u32(mesh, geometry);
            e.mem.set_u32(geometry, 0);
            e.mem.set_u32(geometry + 4, geometry_data);
            let meshes = e.mem.alloc(0x10);
            e.mem.set_u32(meshes, mesh);
            e.mem.set_u32(data, meshes);
            match case.word(0) % 2 {
                0 => {
                    let block = e.mem.alloc(0x121 * 12);
                    for i in 0..0x121 {
                        e.mem.set_u32(block + 12 * i, 0x6000 + i);
                    }
                    e.mem.set_u32(array, block);
                }
                1 => {
                    // The geometry's normal stream.
                    let block = e.mem.alloc(0x121 * 12);
                    e.mem.set_u32(geometry + 8, block);
                }
                _ => {}
            }
            e.register(0x00e0_0400, one);
        }
        vec![this, case.word(1) % 4, case.word(1), out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005345c0_reads_a_vertex_colour() {
    Diff::new(entry!(
        0x0053_45c0,
        tesland::fn_005345c0(u32, u32, i32, u32)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        let this = land(e);
        let out = e.mem.alloc(0x10);
        let has_arrays = case.word(0) % 3 != 0;
        e.register(0x0045_cb90, if has_arrays { one } else { zero });
        e.register(0x0043_b4a0, first_word);
        e.register(0x004a_8030, third_word);
        e.register(0x004a_8050, fourth_word);
        e.register(0x0054_95f0, second_word);
        e.register(0x004a_8a90, first_word);
        e.register(0x0054_0720, lock_construct);
        e.register(0x0045_34f0, lock_check_index);
        e.register(0x00a6_7360, one);
        e.register(0x00a6_7660, nothing);
        e.register(0x00a6_73d0, nothing);
        if has_arrays {
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(data + 0xc, array);
            let mesh = e.mem.alloc(0x20);
            let geometry = e.mem.alloc(0x20);
            let geometry_data = e.mem.alloc(0x20);
            let owner_vtable = vtable(e, 0xa0, &[(0x8c, 0x00e0_0500)]);
            let owner = e.mem.alloc(0x20);
            e.mem.set_u32(owner, owner_vtable);
            e.mem.set_u32(geometry_data, owner);
            e.mem.set_u32(mesh, geometry);
            e.mem.set_u32(geometry, 1);
            e.mem.set_u32(geometry + 4, geometry_data);
            let meshes = e.mem.alloc(0x10);
            e.mem.set_u32(meshes, mesh);
            e.mem.set_u32(data, meshes);
            match case.word(0) % 2 {
                0 => {
                    let block = e.mem.alloc(0x121 * 16);
                    for i in 0..0x121 * 4 {
                        e.mem.set_u32(block + 4 * i, 0x7000 + i);
                    }
                    e.mem.set_u32(array, block);
                }
                1 => {
                    let colors = e.mem.alloc(0x121 * 16);
                    e.mem.set_u32(geometry, colors);
                    let colors = e.mem.alloc(0x121 * 16);
                    e.mem.set_u32(geometry + 4, colors);
                }
                _ => {}
            }
            e.register(0x00e0_0500, one);
        }
        vec![this, case.word(1) % 4, case.word(1), out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00534880_looks_a_land_up() {
    Diff::new(entry!(0x0053_4880, tesland::fn_00534880(u32, u32, u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x42])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0048_67a0, |_, a| ret(a[2]));
            e.register(0x00ec_43fb, |e, a| {
                if a[0] == 0 {
                    ret(0)
                } else {
                    ret(e.mem.u32(a[0] + 8))
                }
            });
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0x1000 + case.word(0));
            let form = e.mem.alloc(0x20);
            e.mem.set_u32(form + 8, 0x2000 + case.word(1));
            vec![this, case.word(1), form]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The small scene getters, the loaded-data destructors and the unload.
// ---------------------------------------------------------------------------

/// Byte swaps the 32-bit word at its first argument.
fn swap32(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[0]);
    e.mem.set_u32(a[0], value.swap_bytes());
    Ret::default()
}

/// Byte swaps the 16-bit word at its first argument.
fn swap16(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u16(a[0]);
    e.mem.set_u16(a[0], value.swap_bytes());
    Ret::default()
}

#[test]
fn fn_00535a60_swaps_a_texture_record() {
    Diff::new(entry!(0x0053_5a60, tesland::fn_00535a60(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0040_1080, swap32);
            e.register(0x0040_7a90, swap16);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x0102_0304);
            e.mem.set_u16(this + 6, 0x0506);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00535aa0_swaps_a_vertex_texture_entry() {
    Diff::new(entry!(0x0053_5aa0, tesland::fn_00535aa0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0040_1080, swap32);
            e.register(0x0040_7a90, swap16);
            let this = e.mem.alloc(0x10);
            e.mem.set_u16(this, 0x0708);
            e.mem.set_u32(this + 4, 0x090a_0b0c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00535af0_reads_a_quadrant_node() {
    Diff::new(entry!(0x0053_5af0, tesland::fn_00535af0(u32, i32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            map_unit(e);
            let this = land(e);
            let cell = if case.word(0) == 0 {
                0
            } else {
                let cell = e.mem.alloc(0x40);
                for i in 0..8 {
                    e.mem.set_u32(cell + 8 + 4 * i, 0x4000 + i);
                }
                e.mem.set_u32(this + 0x20, cell);
                cell
            };
            let _ = cell;
            e.register(0x0045_c9a0, |e, a| {
                ret(e
                    .mem
                    .u32(a[0].wrapping_add(8).wrapping_add(4u32.wrapping_mul(a[1]))))
            });
            vec![this, case.word(1).wrapping_sub(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_object_land_get_world_offset_for_block_writes_the_centre() {
    Diff::new(entry!(
        0x0053_5b30,
        tesland::tes_object_land_get_world_offset_for_block(u32, u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        e.set_global(0x0101_6968, 2048.0f64);
        e.register(0x0049_db00, float_321_5);
        let this = land(e);
        let data = loaded(e);
        e.mem.set_i32(data + 0x98, case.word(0) as i32 - 2);
        e.mem.set_i32(data + 0x9c, 3 - case.word(0) as i32);
        e.mem.set_u32(this + 0x28, data);
        let out = e.mem.alloc(0x10);
        vec![this, out, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00537130_destructs_the_loaded_data() {
    Diff::new(entry!(0x0053_7130, tesland::fn_00537130(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0045_cec0, nothing);
            e.register(0x00ec_5fce, nothing);
            e.register(0x0054_09b0, nothing);
            vec![loaded(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537100_frees_the_loaded_data_when_asked() {
    Diff::new(entry!(0x0053_7100, tesland::fn_00537100(u32, u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0045_cec0, nothing);
            e.register(0x00ec_5fce, nothing);
            e.register(0x0054_09b0, nothing);
            e.register(0x0040_1030, nothing);
            vec![loaded(e), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_object_land_un_load_vertices_frees_the_loaded_data() {
    Diff::new(entry!(
        0x0053_6d80,
        tesland::tes_object_land_un_load_vertices(u32) -> bool
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0040_1030, nothing);
        e.register(0x004b_9ba0, |_, _| ret(0));
        e.register(0x006b_7f20, nothing);
        e.register(0x0043_8af0, nothing);
        e.register(0x00c9_05b0, nothing);
        e.register(0x0045_cec0, nothing);
        e.register(0x00ec_5fce, nothing);
        e.register(0x0054_09b0, nothing);
        let this = land(e);
        if case.word(0) != 0 {
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            if case.word(0) == 2 {
                for field in [0x54, 0x64, 0x74, 0x84] {
                    e.mem.set_u32(data + field + 0xc, 1);
                }
                let array = e.mem.alloc(0x10);
                for quadrant in 0..4 {
                    e.mem.set_u32(array + 4 * quadrant, 0x5000 + quadrant);
                    e.mem.set_u32(data + 4 + 0x10 * 0 + 4 * quadrant, 0);
                }
                e.mem.set_u32(data + 4, array);
                e.mem.set_u32(data + 8, array);
                e.mem.set_u32(data + 0xc, array);
                e.mem.set_u32(data + 0x10, array);
                e.mem.set_u32(data + 0x40, 0);
                e.mem.set_u32(data + 0x50, 0);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The small getters and constructors around the MOPP code.
// ---------------------------------------------------------------------------

#[test]
fn fn_00537b10_reads_the_bound_object() {
    Diff::new(entry!(0x0053_7b10, tesland::fn_00537b10(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0046_0140, first_word);
            let this = e.mem.alloc(0x100);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(this + 0xb8, slot);
            e.mem.set_u32(slot, 0x9000 + case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537b30_reads_the_cell_mopp_holder() {
    Diff::new(entry!(0x0053_7b30, tesland::fn_00537b30(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, _case| {
            map_unit(e);
            e.register(0x0041_bb10, first_word);
            let this = e.mem.alloc(0x40);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(this + 0x28, holder);
            e.mem.set_u32(holder, 0x9100);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537b50_tests_the_reference_list() {
    Diff::new(entry!(0x0053_7b50, tesland::fn_00537b50(u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_unit(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0xac, case.word(0) & 1);
            e.mem.set_u32(this + 0xb0, case.word(0) >> 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537bb0_runs_the_base_constructor() {
    Diff::new(entry!(0x0053_7bb0, tesland::fn_00537bb0(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x004b_5020, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0x9999);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537b80_constructs_the_local() {
    Diff::new(entry!(0x0053_7b80, tesland::fn_00537b80(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x004b_5020, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00537bd0_reads_the_render_task() {
    Diff::new(entry!(0x0053_7bd0, tesland::fn_00537bd0(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _case| {
            map_unit(e);
            let this = e.mem.alloc(0x100);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(this + 0x78, slot);
            e.mem.set_u32(slot, 0x9200);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_additional_geometry_data_ni_additional_geometry_data_constructs() {
    Diff::new(entry!(
        0x0053_7bf0,
        tesland::ni_additional_geometry_data_ni_additional_geometry_data(u32, u16) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x00a5_d3a0, nothing);
        e.register(0x0054_0830, nothing);
        e.register(0x005e_03d0, nothing);
        vec![e.mem.alloc(0x40), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_additional_geometry_data_scalar_deleting_destructor_frees() {
    Diff::new(entry!(
        0x0053_7cb0,
        tesland::ni_additional_geometry_data_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x00a7_3080, nothing);
        e.register(0x00aa_1460, nothing);
        vec![e.mem.alloc(0x40), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_packed_additional_geometry_data_scalar_deleting_destructor_frees() {
    Diff::new(entry!(
        0x0053_7d10,
        tesland::bs_packed_additional_geometry_data_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x00a7_3080, nothing);
        e.register(0x00aa_1460, nothing);
        vec![e.mem.alloc(0x40), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00538d70_constructs_the_mopp_code() {
    Diff::new(entry!(0x0053_8d70, tesland::fn_00538d70(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0062_40d0, nothing);
            e.register(0x0062_99a0, nothing);
            e.register(0x0054_07b0, nothing);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00538e10_runs_the_base_destructor() {
    Diff::new(entry!(0x0053_8e10, tesland::fn_00538e10(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn hk_base_object_scalar_deleting_destructor_frees() {
    Diff::new(entry!(
        0x0053_8e50,
        tesland::hk_base_object_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0040_1030, nothing);
        vec![e.mem.alloc(0x20), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00538eb0_frees_through_the_havok_allocator() {
    Diff::new(entry!(0x0053_8eb0, tesland::fn_00538eb0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            let allocator_vtable = vtable(e, 0x20, &[(8, 0x00e0_0600)]);
            let allocator = e.mem.alloc(0x20);
            e.mem.set_u32(allocator, allocator_vtable);
            e.mem.set_u32(0x0301_0400, allocator);
            e.register(0x00c8_5750, |_, _| ret(0x5000));
            e.register(0x0044_edb0, answer0);
            e.register(0x00e0_0600, nothing);
            let object = e.mem.alloc(0x20);
            e.mem.set_u16(object + 4, 0x30);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00538ef0_constructs_the_referenced_object() {
    Diff::new(entry!(0x0053_8ef0, tesland::fn_00538ef0(u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00538e80_deletes_the_referenced_object() {
    Diff::new(entry!(0x0053_8e80, tesland::fn_00538e80(u32, u32) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            let allocator_vtable = vtable(e, 0x20, &[(8, 0x00e0_0600)]);
            let allocator = e.mem.alloc(0x20);
            e.mem.set_u32(allocator, allocator_vtable);
            e.mem.set_u32(0x0301_0400, allocator);
            e.register(0x00c8_5750, |_, _| ret(0x5000));
            e.register(0x0044_edb0, answer0);
            e.register(0x00e0_0600, nothing);
            let this = e.mem.alloc(0x20);
            e.mem.set_u16(this + 4, 0x30);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn hkp_mopp_code_scalar_deleting_destructor_frees() {
    Diff::new(entry!(
        0x0053_8f80,
        tesland::hkp_mopp_code_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0054_08e0, nothing);
        let allocator_vtable = vtable(e, 0x20, &[(8, 0x00e0_0600)]);
        let allocator = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, allocator_vtable);
        e.mem.set_u32(0x0301_0400, allocator);
        e.register(0x00c8_5750, |_, _| ret(0x5000));
        e.register(0x0044_edb0, answer0);
        e.register(0x00e0_0600, nothing);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x30);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The save-reference slots.
// ---------------------------------------------------------------------------

#[test]
fn fn_00539010_sets_the_form_flag_and_marks_the_cell() {
    Diff::new(entry!(0x0053_9010, tesland::fn_00539010(u32, u8)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0048_4730, |e, a| {
                e.mem.set_u32(a[0] + 0x30, a[1]);
                Ret::default()
            });
            let this = land(e);
            if case.word(0) != 0 {
                let cell_vtable = vtable(e, 0xd0, &[(0xc8, 0x00e0_0700)]);
                let cell = e.mem.alloc(0x20);
                e.mem.set_u32(cell, cell_vtable);
                e.mem.set_u32(this + 0x20, cell);
            }
            e.register(0x00e0_0700, nothing);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00539060_decides_whether_a_form_is_saved() {
    Diff::new(entry!(0x0053_9060, tesland::fn_00539060(u32, u32) -> u8))
        .family_with_doubles(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            map_unit(e);
            let kinds = [0x3au32, 0x40, 0x69, 0x43, 0x15, 0x3c];
            let kind = kinds[case.word(0) as usize % kinds.len()];
            e.register(0x0040_1170, second_word);
            e.register(0x0055_48a0, |_e, a| {
                ret(u32::from((0x3a..=0x43).contains(&a[0]) || a[0] == 0x69))
            });
            e.register(0x00ec_43fb, |e, a| {
                if a[0] == 0 {
                    ret(0)
                } else {
                    ret(e.mem.u32(a[0] + 8))
                }
            });
            e.register(0x0056_53d0, |e, a| ret(e.mem.u32(a[0] + 0x40)));
            let this = land(e);
            let child_cell = this + 0x18;
            let own_cell = e.mem.alloc(0x40);
            let other_cell = if case.word(0) % 2 == 0 {
                own_cell
            } else {
                e.mem.alloc(0x40)
            };
            let child_vtable = vtable(e, 0x8, &[(0, 0x00e0_0800)]);
            e.mem.set_u32(child_cell, child_vtable);
            let own_vtable = vtable(e, 0x120, &[(0x3c, 0x00e0_0804)]);
            e.mem.set_u32(own_cell, own_vtable);
            let other_vtable = vtable(e, 0x120, &[(0x3c, 0x00e0_0808)]);
            e.mem.set_u32(other_cell, other_vtable);
            let owner = e.mem.alloc(0x20);
            let owner_vtable = vtable(e, 0x8, &[(0, 0x00e0_080c)]);
            e.mem.set_u32(owner, owner_vtable);
            let form = e.mem.alloc(0x50);
            e.mem.set_u32(form + 4, kind);
            e.mem.set_u32(form + 8, owner);
            e.mem.set_u32(form + 0x40, case.word(0) % 2);
            e.register(0x00e0_0800, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.mem.set_u32(child_cell + 4, own_cell);
            e.register(0x00e0_0804, one);
            e.register(0x00e0_0808, zero);
            e.register(0x00e0_080c, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.mem.set_u32(owner + 4, other_cell);
            vec![this, form]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005391d0_reads_a_save_reference() {
    Diff::new(entry!(0x0053_91d0, tesland::fn_005391d0(u32, u32) -> u8))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_unit(e);
            e.set_global(0x0118_7020, 0xabcd_ef01u32);
            e.register(0x0048_39c0, first_word);
            e.register(0x00ec_43fb, |e, a| {
                if a[0] == 0 {
                    ret(0)
                } else {
                    ret(e.mem.u32(a[0] + 8))
                }
            });
            let this = land(e);
            let parent = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x20, parent);
            let cell = e.mem.alloc(0x40);
            let cell_vtable = vtable(e, 0x40, &[(0x38, 0x00e0_0900)]);
            e.mem.set_u32(cell, cell_vtable);
            e.mem.set_u32(parent, cell_vtable);
            e.mem.set_u32(parent + 0x20, cell);
            e.register(0x00e0_0900, one);
            let reference = e.mem.alloc(0x20);
            let marker = if case.word(0) == 3 {
                0x1111_2222
            } else {
                0xabcd_ef01
            };
            e.mem.set_u32(reference, marker);
            let kinds = [8u32, 9, 3, 8];
            e.mem
                .set_u32(reference + 0xc, kinds[case.word(0) as usize % kinds.len()]);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, cell);
            e.mem.set_u32(reference + 8, slot);
            vec![this, reference]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00539280_checks_a_save_reference() {
    Diff::new(entry!(
        0x0053_9280,
        tesland::fn_00539280(u32, u32, u8, u8) -> u8
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        map_unit(e);
        e.set_global(0x0118_7020, 0xabcd_ef01u32);
        e.register(0x0048_5be0, |e, a| ret(e.mem.u32(a[0] + 0x30) & 1));
        let this = land(e);
        let parent = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, parent);
        let cell = e.mem.alloc(0x120);
        let cell_vtable = vtable(e, 0x120, &[(0x110, 0x00e0_0a00)]);
        e.mem.set_u32(cell, cell_vtable);
        e.mem.set_u32(parent, cell_vtable);
        e.mem.set_u32(parent + 0x20, cell);
        e.mem.set_u32(cell + 0x30, case.word(0));
        e.register(0x00e0_0a00, one);
        let reference = e.mem.alloc(0x20);
        e.mem.set_u32(reference, 0xabcd_ef01);
        let kinds = [6u32, 8, 9, 3];
        e.mem
            .set_u32(reference + 0xc, kinds[case.word(0) as usize % kinds.len()]);
        e.mem.set_u32(reference + 8, 0x7000);
        vec![this, reference, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00539360_fills_a_save_reference_record() {
    Diff::new(entry!(0x0053_9360, tesland::fn_00539360(u32, u32, u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_unit(e);
            e.set_global(0x0118_7020, 0xabcd_ef01u32);
            e.register(0x0054_4210, first_word);
            let this = land(e);
            let parent = e.mem.alloc(0x40);
            e.mem.set_u32(parent, 0x9000);
            e.mem.set_u32(parent + 0xc, 0x0012_3457);
            let other = e.mem.alloc(4);
            e.mem.set_u32(other, 0x0012_3457);
            e.mem.set_u32(parent + 0x20, other);
            e.mem.set_u32(this + 0x20, parent);
            let reference = e.mem.alloc(0x20);
            let kinds = [3u32, 5, 6, 7];
            e.mem
                .set_u32(reference + 0xc, kinds[case.word(0) as usize % kinds.len()]);
            e.mem.set_u32(
                reference + 8,
                if case.word(0) % 2 == 0 {
                    other
                } else {
                    0x0012_3457
                },
            );
            let out = e.mem.alloc(0x20);
            for i in 0..6 {
                e.mem.set_u32(out + 4 * i, 0x5555_0000 + i);
            }
            vec![this, out, reference]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The MOPP builder, the loaded-data allocator and the land copy.
// ---------------------------------------------------------------------------

#[test]
fn fn_00538fb0_destructs_the_mopp_code() {
    Diff::new(entry!(0x0053_8fb0, tesland::fn_00538fb0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            map_unit(e);
            e.register(0x0054_08e0, nothing);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// The allocator of the MOPP builder: a fresh block, and the array at +0x20 gets a buffer when
/// its size is set.
fn mopp_array_set_size(e: &mut Engine, a: &[u32]) -> Ret {
    let buffer = e.mem.alloc(0x100);
    e.mem.set_u32(a[0], buffer);
    Ret::default()
}

#[test]
fn fn_00538c00_builds_a_mopp_object() {
    Diff::new(entry!(
        0x0053_8c00,
        tesland::fn_00538c00(u32, u32, u32, u32) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0056_d280, allocate);
        e.register(0x0054_0750, mopp_array_set_size);
        e.register(0x0040_1460, mem_copy);
        e.register(0x0062_40d0, nothing);
        e.register(0x0062_99a0, nothing);
        e.register(0x0054_07b0, nothing);
        // The object's vtable at slot 0, for the failure path.
        e.mem.set_u32(0x0102_e368, 0x00e0_0b00);
        e.register(0x00e0_0b00, nothing);
        let data = e.mem.alloc(0x40);
        for i in 0..16 {
            e.mem.set_u32(data + 4 * i, 0x1000 + i);
        }
        let out = e.mem.alloc(8);
        let sizes = [0u32, 0x10, 0x11, 0x20];
        let data_arg = if case.word(0) == 3 { 0 } else { data };
        vec![0, data_arg, sizes[case.word(0) as usize % sizes.len()], out]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00539500_allocates_the_loaded_data() {
    Diff::new(entry!(0x0053_9500, tesland::fn_00539500(u32, u32) -> bool))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0040_1000, allocate);
            e.register(0x0054_05a0, |_, a| ret(a[0]));
            e.register(0x0054_4c30, |_, _| ret(2));
            e.register(0x0054_4c60, |_, _| ret(3));
            e.register(0x0053_a550, float_64);
            e.register(0x004a_7800, color_default_construct);
            e.register(0x0040_3d30, mem_set);
            e.register(0x0040_1460, mem_copy);
            default_blocks(e);
            e.set_global(0x0102_dcc4, 512.0f32);
            let this = land(e);
            let cell = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x20, cell);
            if case.word(0) >= 2 {
                let existing = loaded(e);
                let array = e.mem.alloc(0x10);
                e.mem
                    .set_u32(existing + 4, if case.word(0) == 3 { array } else { 0 });
                e.mem.set_u32(this + 0x28, existing);
            }
            let source = if case.word(0) == 1 { 0 } else { land(e) };
            if source != 0 && case.word(0) == 2 {
                let source_data = loaded(e);
                e.mem.set_u32(source + 0x28, source_data);
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_005348c0_copies_another_land() {
    Diff::new(entry!(0x0053_48c0, tesland::fn_005348c0(u32, u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x00ec_43fb, |e, a| {
                if a[0] == 0 {
                    ret(0)
                } else {
                    ret(e.mem.u32(a[0] + 8))
                }
            });
            e.register(0x0040_1000, allocate);
            e.register(0x0054_05a0, |_, a| ret(a[0]));
            e.register(0x0054_4c30, |_, _| ret(2));
            e.register(0x0054_4c60, |_, _| ret(3));
            e.register(0x0053_a550, float_64);
            e.register(0x004a_7800, color_default_construct);
            e.register(0x0040_3d30, mem_set);
            e.register(0x0040_1460, mem_copy);
            default_blocks(e);
            e.set_global(0x0102_dcc4, 512.0f32);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            let form = if case.word(0) == 1 {
                0
            } else {
                let form = e.mem.alloc(0x40);
                let source = land(e);
                e.mem.set_u32(form + 8, source);
                e.mem.set_u32(source + 0x1c, 8);
                let cell = e.mem.alloc(0x40);
                e.mem.set_u32(source + 0x20, cell);
                let source_data = loaded(e);
                e.mem.set_u32(source + 0x28, source_data);

                for field in [4u32, 8, 0xc, 0x10] {
                    let array = e.mem.alloc(0x10);
                    e.mem.set_u32(source_data + field, array);
                    for i in 0..4 {
                        let block = e.mem.alloc(0x100);
                        e.mem.set_u32(array + 4 * i, block);
                    }
                }
                for quadrant in 0..4 {
                    let texture = e.mem.alloc(0x40);
                    e.mem.set_u32(source_data + 0x20 + 4 * quadrant, texture);
                    let layers = e.mem.alloc(0x100);
                    e.mem.set_u32(source_data + 0x30 + 4 * quadrant, layers);
                    let percent = e.mem.alloc(0x100);
                    e.mem.set_u32(source_data + 0x40 + 4 * quadrant, percent);
                }
                form
            };
            vec![this, form]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// Releasing and rebuilding the meshes.
// ---------------------------------------------------------------------------

#[test]
fn fn_00537eb0_releases_the_scene_objects() {
    Diff::new(entry!(0x0053_7eb0, tesland::fn_00537eb0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0045_43c0, first_word);
            e.register(0x0052_aa80, |_, _| ret(1));
            e.register(0x0053_80d0, nothing);
            e.register(0x0066_b0d0, store_slot);
            e.register(0x0045_0b80, |_, _| ret(0x5000));
            e.register(0x00b5_b1c0, nothing);
            e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
            e.register(0x0040_1030, nothing);
            e.register(0x00c9_05b0, nothing);
            let this = land(e);
            if case.word(0) != 0 {
                let data = loaded(e);
                e.mem.set_u32(this + 0x28, data);
                if case.word(0) >= 2 {
                    let meshes = e.mem.alloc(0x10);
                    e.mem.set_u32(data, meshes);
                    for quadrant in 0..4 {
                        let node = e.mem.alloc(0x200);
                        e.mem.set_u32(meshes + 4 * quadrant, node);
                        let node_vtable = vtable(e, 0x100, &[(0xf0, 0x00e0_0c00)]);
                        e.mem.set_u32(node, node_vtable);
                    }
                    let array = e.mem.alloc(0x10);
                    e.mem.set_u32(data + 4, array);
                    let array = e.mem.alloc(0x10);
                    e.mem.set_u32(data + 8, array);
                    let array = e.mem.alloc(0x10);
                    e.mem.set_u32(data + 0xc, array);
                    let cell = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 0x20, cell);
                    e.register(0x00e0_0c00, nothing);
                    let border = e.mem.alloc(0x20);
                    let owner = e.mem.alloc(0x20);
                    let owner_vtable = vtable(e, 0x100, &[(0xe8, 0x00e0_0c04)]);
                    e.mem.set_u32(owner, owner_vtable);
                    e.mem.set_u32(border + 0x18, owner);
                    e.mem.set_u32(data + 0x14, border);
                    e.register(0x00e0_0c04, nothing);
                } else {
                    e.mem.set_u32(data + 0x14, 0);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_object_land_make_land_tri_strips_builds_a_quadrant() {
    Diff::new(entry!(
        0x0053_71b0,
        tesland::tes_object_land_make_land_tri_strips(u32, u8) -> u32
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_unit(e);
        e.set_global(0x0101_6968, 2048.0f64);
        e.register(0x0040_1000, allocate);
        e.register(0x0040_1050, nothing);
        e.register(0x0040_1460, mem_copy);
        e.register(0x00aa_1070, allocate);
        e.register(0x00aa_13e0, allocate);
        e.register(0x00a7_1c40, |_, a| ret(a[0]));
        e.register(0x0044_0460, nothing);
        e.register(0x0040_6d00, format_string);
        e.register(0x0043_8170, |_, a| ret(a[0] + 8));
        e.register(0x00a5_b950, nothing);
        e.register(0x0043_81b0, nothing);
        e.register(0x0049_db00, float_321_5);
        let this = land(e);
        let data = loaded(e);
        e.mem.set_u32(this + 0x28, data);
        let vertices = e.mem.alloc(0x10);
        let normals = e.mem.alloc(0x10);
        let colors = e.mem.alloc(0x10);
        e.mem.set_u32(data + 4, vertices);
        e.mem.set_u32(data + 8, normals);
        e.mem.set_u32(data + 0xc, colors);
        for i in 0..4 {
            let block = e.mem.alloc(0x100);
            e.mem.set_u32(vertices + 4 * i, block);
            let block = e.mem.alloc(0x100);
            e.mem.set_u32(normals + 4 * i, block);
            let block = e.mem.alloc(0x100);
            e.mem.set_u32(colors + 4 * i, block);
        }
        let coordinates = e.mem.alloc(0x1000);
        e.set_global(0x011c_9ef4, coordinates);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005374f0_builds_and_hides_the_quadrant_meshes() {
    Diff::new(entry!(0x0053_74f0, tesland::fn_005374f0(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_unit(e);
            e.set_global(0x0101_6968, 2048.0f64);
            e.set_global(0x0101_ecb8, 1024.0f64);
            e.set_global(0x0101_1590, 2.0f64);
            e.set_global(0x0102_36e0, 1024.0f32);
            let property = e.mem.alloc(0x40);
            e.set_global(0x011c_a000, property);
            let coordinates = e.mem.alloc(0x1000);
            e.set_global(0x011c_9ef4, coordinates);
            e.register(0x0054_5cb0, one);
            e.register(0x0040_1000, allocate);
            e.register(0x0040_1050, nothing);
            e.register(0x0040_1460, mem_copy);
            e.register(0x00aa_1070, allocate);
            e.register(0x00aa_13e0, allocate);
            e.register(0x00a7_1c40, |_, a| ret(a[0]));
            e.register(0x0044_0460, nothing);
            e.register(0x0040_6d00, format_string);
            e.register(0x0043_8170, |_, a| ret(a[0] + 8));
            e.register(0x00a5_b950, nothing);
            e.register(0x0043_81b0, nothing);
            e.register(0x0045_c9a0, |e, a| {
                ret(e
                    .mem
                    .u32(a[0].wrapping_add(8).wrapping_add(4u32.wrapping_mul(a[1]))))
            });
            e.register(0x0045_6610, first_word);
            e.register(0x0045_0f90, |e, a| {
                e.mem.set_u8(a[0] + 0x10, a[1] as u8);
                Ret::default()
            });
            e.register(0x0043_9410, nothing);
            e.register(0x0045_6650, first_word);
            e.register(0x0049_ec60, first_word);
            e.register(0x0046_0140, first_word);
            e.register(0x00a7_ee30, nothing);
            e.register(0x0054_95f0, first_word);
            e.register(0x00a6_7090, nothing);
            e.register(0x0066_29f0, first_word);
            e.register(0x0043_b230, |_, _| ret(ROOT));
            e.register(0x0053_f390, |e, a| {
                e.mem.set_f32(a[1], 10.0);
                e.mem.set_f32(a[1] + 4, 20.0);
                Ret::default()
            });
            e.register(0x0043_9680, nothing);
            e.register(0x0041_bb10, first_word);
            e.register(0x0062_1e60, nothing);
            e.register(0x004b_5020, nothing);
            e.register(0x0062_1f60, nothing);
            e.register(0x0053_bc10, nothing);
            e.register(0x0053_aeb0, nothing);
            e.register(0x0053_9960, nothing);
            e.register(0x00a6_7050, nothing);
            e.register(0x0044_10f0, nothing);
            e.register(0x0044_10d0, nothing);
            e.register(0x00e7_4120, nothing);
            e.register(0x0043_d410, nothing);
            e.register(0x00a5_9c60, nothing);
            e.register(0x00a5_a040, nothing);
            e.register(0x0054_4590, one);
            e.register(0x0045_2dc0, point2_construct);
            let this = land(e);
            let cell = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x20, cell);
            e.mem.set_u32(cell + 0xac, case.word(0) & 1);
            e.mem.set_u32(cell + 0xb0, case.word(0) >> 1);
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            for field in [4u32, 8, 0xc] {
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(data + field, array);
                for quadrant in 0..4 {
                    let block = e.mem.alloc(0x100);
                    e.mem.set_u32(array + 4 * quadrant, block);
                }
            }
            if case.word(0) >= 2 {
                // The meshes exist: only the culled flags are set.
                let meshes = e.mem.alloc(0x10);
                e.mem.set_u32(data, meshes);
                for quadrant in 0..4 {
                    let node = e.mem.alloc(0x200);
                    e.mem.set_u32(meshes + 4 * quadrant, node);
                }
                e.mem
                    .set_u32(this + 0x1c, if case.word(0) == 3 { 0x400 } else { 0 });
            } else {
                // No meshes yet: the four are built.
                for quadrant in 0..4 {
                    let node = e.mem.alloc(0x200);
                    let node_vtable = vtable(e, 0x100, &[(0xf8, 0x00e0_0d00)]);
                    e.mem.set_u32(node, node_vtable);
                    e.mem.set_u32(cell + 8 + 4 * quadrant, node);
                }
                e.register(0x00e0_0d00, nothing);
                let root_vtable = vtable(e, 0xc0, &[(0xb8, 0x00e0_0d04)]);
                e.mem.set_u32(ROOT, root_vtable);
                e.register(0x00e0_0d04, nothing);
                e.mem.set_u32(SCHEDULER + 0x68, 3);
                e.register(0x0040_30b0, |_, _| ret(SCHEDULER));
                let renderer_vtable = vtable(e, 0x100, &[(0xec, 0x00e0_0d08)]);
                e.mem.set_u32(RENDERER, renderer_vtable);
                e.register(0x0043_c4b0, |_, _| ret(RENDERER));
                e.register(0x00e0_0d08, nothing);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// The two record loaders.
// ---------------------------------------------------------------------------

/// The chunk sequence the file doubles answer, and its cursor.
const CHUNKS: u32 = 0x0301_1000;
const CHUNK_CURSOR: u32 = 0x0301_1100;
const CHUNK_SOURCE: u32 = 0x0301_1200;

fn next_chunk(e: &mut Engine, _a: &[u32]) -> Ret {
    let at = e.mem.u32(CHUNK_CURSOR);
    let chunk = e.mem.u32(CHUNKS + 4 * at);
    e.mem.set_u32(CHUNK_CURSOR, at + 1);
    ret(chunk)
}

fn more_chunks(e: &mut Engine, _a: &[u32]) -> Ret {
    let at = e.mem.u32(CHUNK_CURSOR);
    ret(u32::from(e.mem.u32(CHUNKS + 4 * at) != 0))
}

fn chunk_data(e: &mut Engine, a: &[u32]) -> Ret {
    let source = e.mem.u32(a[0] + 0x10);
    let size = a[2].min(0x1000);
    let bytes: Vec<u8> = (0..size).map(|i| e.mem.u8(source + i)).collect();
    for (i, byte) in bytes.iter().enumerate() {
        e.mem.set_u8(a[1] + i as u32, *byte);
    }
    Ret::default()
}

/// `FLOAT_TO_INT` on a float's bits: truncation toward zero.
fn float_to_int(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(f32::from_bits(a[0]) as i32 as u32)
}

/// Sets the chunk sequence and returns its start's cursor.
fn chunks(e: &mut Engine, sequence: &[u32]) {
    for (i, chunk) in sequence.iter().enumerate() {
        e.mem.set_u32(CHUNKS + 4 * i as u32, *chunk);
    }
    e.mem.set_u32(CHUNK_CURSOR, 0);
}

#[test]
fn tes_object_land_load_reads_the_record() {
    Diff::new(entry!(
        0x0053_4ad0,
        tesland::tes_object_land_load(u32, u32) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        chunks(e, &[0x4154_4144, 0xdead_beef, 0]);
        e.register(0x0040_4eb0, nothing);
        e.register(0x0040_4ee0, nothing);
        e.register(0x0047_2660, second_word);
        e.register(0x0048_5110, nothing);
        e.register(0x0047_1d60, |e, a| ret(e.mem.u32(a[0] + 8)));
        e.register(0x0055_1680, zero);
        e.register(0x0047_26b0, next_chunk);
        e.register(0x0047_26f0, more_chunks);
        e.register(0x0047_2890, chunk_data);
        e.register(0x0040_1680, zero);
        e.register(0x0050_3210, swap32);
        e.register(0x0040_1000, allocate);
        e.register(0x0054_05a0, |_, a| ret(a[0]));
        e.register(0x0054_4c30, |_, _| ret(2));
        e.register(0x0054_4c60, |_, _| ret(3));
        e.register(0x0053_a550, float_64);
        e.register(0x004a_7800, color_default_construct);
        e.register(0x0040_3d30, mem_set);
        e.register(0x0040_1460, mem_copy);
        default_blocks(e);
        e.set_global(0x0102_dcc4, 512.0f32);
        let file = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x10);
        e.mem.set_u32(CHUNK_SOURCE, source);
        e.mem.set_u32(file + 0x10, source);
        e.mem.set_u32(source, 0x18);
        let this = land(e);
        e.mem.set_u32(this + 0x1c, case.word(0));
        e.mem
            .set_u32(file + 4, if case.word(0) == 0 { 0x41 } else { 0x42 });
        e.mem.set_u32(file + 8, u32::from(case.word(0) >= 2));
        e.mem.set_u32(file + 0xc, u32::from(case.word(0) == 3));
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_object_land_load_vertices_reads_the_arrays() {
    Diff::new(entry!(
        0x0053_5b90,
        tesland::tes_object_land_load_vertices(u32, bool) -> bool
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0040_4eb0, nothing);
        e.register(0x0040_4ee0, nothing);
        e.register(0x0070_5e80, |e, _| ret(e.mem.u32(0x0301_1300)));
        e.register(0x0048_4e60, zero);
        e.register(0x0040_1000, allocate);
        e.register(0x0054_05a0, |_, a| ret(a[0]));
        e.register(0x0054_4c30, |_, _| ret(2));
        e.register(0x0054_4c60, |_, _| ret(3));
        e.register(0x0053_a550, float_64);
        e.register(0x004a_7800, color_default_construct);
        e.register(0x0040_3d30, mem_set);
        e.register(0x0040_1460, mem_copy);
        default_blocks(e);
        e.set_global(0x0102_dcc4, 512.0f32);
        e.mem.set_u32(0x0301_1300, u32::from(case.word(0) == 3));
        let this = land(e);
        e.mem.set_u32(this + 0x1c, case.word(0));
        if case.word(0) >= 2 {
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            if case.word(0) == 3 {
                e.mem.set_u32(data, 0x6000);
            }
        }
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_object_land_load_vertices_into_arrays_reads_the_chunks() {
    Diff::new(entry!(
        0x0053_5d00,
        tesland::tes_object_land_load_vertices_into_arrays(u32) -> bool
    ))
    .family_with_doubles(&CELL_REFS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0040_b460])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_unit(e);
        e.register(0x0040_b460, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(0x0040_1000, allocate);
        e.register(0x0040_1030, nothing);
        e.register(0x0040_1050, nothing);
        e.register(0x0040_1460, mem_copy);
        e.register(0x0040_3d30, mem_set);
        e.register(0x0047_26b0, next_chunk);
        e.register(0x0047_26f0, more_chunks);
        e.register(0x0047_2890, chunk_data);
        e.register(0x0040_1680, zero);
        e.register(0x0050_3210, swap32);
        e.register(0x0040_6d90, float_to_int);
        e.register(0x0045_2dc0, point2_construct);
        e.register(0x004a_0c10, nothing);
        e.register(0x0041_4430, color_construct);
        e.register(0x005b_5e40, nothing);
        e.register(0x0043_b2b0, nothing);
        e.register(0x0089_1170, |_, _| ret(CHUNK_SOURCE));
        e.register(0x0047_34d0, one);
        e.register(0x0047_2660, second_word);
        e.register(0x0046_7bb0, |_, _| ret(0x30));
        e.register(0x0047_23a0, one);
        let form = e.mem.alloc(0x40);
        let cast = e.mem.alloc(0x40);
        e.mem.set_u32(form + 8, cast);
        e.mem.set_u32(0x0301_0404, form);
        e.register(0x0048_39c0, answer1);
        e.register(0x00ec_43fb, |e, a| {
            if a[0] == 0 {
                ret(0)
            } else {
                ret(e.mem.u32(a[0] + 8))
            }
        });
        e.register(0x0048_5d50, nothing);
        e.register(0x0053_a8a0, nothing);
        e.register(0x0053_a940, nothing);
        let queued = e.mem.alloc(0x40);
        e.mem.set_u32(0x0301_0408, queued);
        e.register(0x00c3_c590, answer2);
        e.register(0x0054_1540, nothing);
        e.register(0x0040_1660, |_, _| ret(16));
        e.register(0x0054_ddd0, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        let file = e.mem.alloc(0x40);
        e.mem.set_u32(file + 0x10, CHUNK_SOURCE);
        e.register(0x0058_5ee0, find_land_data);
        e.set_global(0x0101_1588, 0.5f64);
        e.set_global(0x0102_dfe0, 127.0f64);
        e.set_global(0x0101_e568, 255.0f64);
        e.set_global(0x0101_2070, 1.0f64);
        e.set_global(0x0101_7a40, 100.0f64);
        e.set_global(0x0101_6970, f32::MAX);
        e.set_global(0x0101_5f5c, f32::MIN);
        e.set_global(0x011c_9ec4, 0u32);
        e.set_global(0x011c_9eb4, 0u32);
        let file = e.mem.alloc(0x40);
        e.mem.set_u32(0x0301_0400, file);
        e.register(0x0048_4e60, answer0);
        e.register(0x0047_39b0, answer0);
        e.mem.set_u32(file + 4, 0x42);
        e.mem.set_u32(file + 0x10, CHUNK_SOURCE);
        e.mem.set_u32(CHUNK_SOURCE, 0x0000_0007);
        e.mem.set_u32(CHUNK_SOURCE + 4, 0x0000_0001);
        e.mem.set_u16(CHUNK_SOURCE + 6, 0);
        e.mem.set_u32(CHUNK_SOURCE + 8, 0x0000_0002);
        e.mem.set_u16(CHUNK_SOURCE + 0xc, 0);
        let this = land(e);

        e.mem.set_u32(this + 0x1c, case.word(0));
        let cell = e.mem.alloc(0x40);
        let world_space = e.mem.alloc(0x40);
        e.mem.set_u32(cell + 0x10, world_space);
        e.mem.set_u32(this + 0x20, cell);
        let data = loaded(e);
        e.mem.set_u32(this + 0x28, data);
        for field in [4u32, 8, 0xc] {
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(data + field, array);
            for quadrant in 0..4 {
                let block = e.mem.alloc(0x1000);
                e.mem.set_u32(array + 4 * quadrant, block);
            }
        }
        for field in [0x20u32, 0x30] {
            for quadrant in 0..4 {
                let block = e.mem.alloc(0x1000);
                e.mem.set_u32(data + field + 4 * quadrant, block);
            }
        }

        if case.word(0) == 3 {
            e.mem.set_u32(this + 0x1c, 0x400);
        }
        // The chunk sequence: DATA, VHGT, VNML, VCLR, BTXT, ATXT, VTXT.
        chunks(
            e,
            &[
                0x4154_4144,
                0x5447_4856,
                0x4c4d_4e56,
                0x524c_4356,
                0x5458_5442,
                0x5458_5441,
                0x5458_5456,
                0,
            ],
        );
        let _ = file;
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// The save writer.
// ---------------------------------------------------------------------------

/// `FTOL2`: the x87 truncation of the double in its two words.
fn ftol2(_e: &mut Engine, a: &[u32]) -> Ret {
    let value = f64::from_bits((a[0] as u64) | ((a[1] as u64) << 32));
    ret(engine_core::x87::fistp_chop(value) as u32)
}

/// The integer absolute value.
fn int_abs(_e: &mut Engine, a: &[u32]) -> Ret {
    let value = a[0] as i32;
    ret(value.wrapping_abs() as u32)
}

#[test]
fn tes_object_land_save_writes_the_record() {
    Diff::new(entry!(0x0053_8110, tesland::tes_object_land_save(u32)))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 8, 1, 2, 4, 7])])
        .setup(|e, case| {
            map_unit(e);
            e.register(0x0048_55a0, nothing);
            e.register(0x0048_5680, nothing);
            e.register(0x0048_3d70, nothing);
            e.register(0x0048_5990, nothing);
            e.register(0x0048_56f0, nothing);
            e.register(0x0040_1500, zero);
            e.register(0x0053_db20, nothing);
            e.register(0x0053_a830, float_half);
            e.register(0x00ec_7d40, int_abs);
            e.register(0x00ec_62c0, ftol2);
            e.register(0x0040_6d90, float_to_int);
            e.register(0x004a_0c10, nothing);
            e.register(0x0050_3210, swap32);
            e.register(0x005b_5e40, nothing);
            e.register(0x0053_a940, nothing);
            e.set_global(0x0102_dfe0, 127.0f64);
            e.set_global(0x0101_e568, 255.0f64);
            let this = land(e);
            e.mem.set_u32(this + 0x1c, case.word(0));
            let data = loaded(e);
            e.mem.set_u32(this + 0x28, data);
            for field in [4u32, 8, 0xc] {
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(data + field, array);
                for quadrant in 0..4 {
                    let block = e.mem.alloc(0x121 * 16);
                    for i in 0..0x121 {
                        e.mem
                            .set_f32(block + 12 * i, (i as f32) * 0.25 + quadrant as f32);
                        e.mem.set_f32(block + 12 * i + 4, 1.0);
                        e.mem
                            .set_f32(block + 12 * i + 8, (i as f32) * 0.5 - quadrant as f32);
                    }
                    e.mem.set_u32(array + 4 * quadrant, block);
                }
            }
            for quadrant in 0..4 {
                let texture = e.mem.alloc(0x40);
                e.mem.set_u32(data + 0x20 + 4 * quadrant, texture);
                let block = e.mem.alloc(0x100);
                e.mem.set_u32(data + 0x30 + 4 * quadrant, block);
                for layer in 0..6 {
                    let texture = e.mem.alloc(0x40);
                    e.mem.set_u32(texture + 0xc, 0x7100 + layer);
                    e.mem.set_u32(block + 4 * layer, texture);
                }
                let percent = e.mem.alloc(0x100);
                e.mem.set_u32(data + 0x40 + 4 * quadrant, percent);
            }
            let default_texture = e.mem.alloc(0x40);
            e.set_global(0x011c_9f04, default_texture);
            vec![this]
        })
        .run()
        .assert_same();
}
