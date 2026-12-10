//! The cell's small members (`0054ddd0` to `00552380`) against their translations.
//!
//! The world of a seed: a cell filled with `0x6b`, its flags byte (+0x24) from a table (interior or
//! not, with or without the has-temp-data bit), its form flags (+8), its word at +0xc0, its interior
//! data (none or a block), its exterior data's grid and a vtable whose slot 0x130 answers its name.
//!
//! `GetScaleBasedOnLocation` runs on a cell whose region list holds up to five regions from the
//! seed: form flag 0x20 or not, a data list that has the data of the type asked or not, the data
//! enabled or not, with or without its priority byte, priorities 0 to 3 (ties included), its type 2,
//! 6 or another, and up to four areas whose scales (as `ST0`) lie below, at and above 0 and 1, a NaN
//! among them. The query (none, or one of kind 0, 1 or 2 with or without its forms) and the tests
//! against it answer from the seed.
//!
//! `SetLowestProcessToMiddleLow` runs on a cell whose extra data list (+0x28) is the extra list
//! world's, with or without its type 9 entry, and whose references are up to six of two classes (an
//! actor the cast finds, another it does not), each with its flags, process and process level. The
//! extra data list's lookup, add and remove, the cell's lock and the cast run as their natives and
//! translations.
//!
//! What stands in: the region list, the priority byte, the area's scale, the
//! data handler's groups and their slots, the two query tests, the interior data, the memory
//! manager's allocation and the type 9 entry's constructor, the actor's process level, the process
//! lists' add, the editor id's length, set and text, the interior cell's name, the C runtime's
//! `sqrt`, and every virtual slot. The list leaves, the interior flag and grid, the square root, the
//! float max and min, the region's words and the data's flag byte run as their families' natives
//! and translations; `sprintf` (`00406f60`) runs as its translation, with the C runtime's `vsprintf`
//! a formatter of the three conversions it is handed and the string object's assignment keeping the
//! text, so the detailed string is compared as the text it writes.

use super::{extra_data, extra_world, ret, Draw, ExtraListCase, Rtti};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_core::units::crt::set_x87_control_word;
use engine_typed::cell_refs::{cell_members, CELL_REFS};
use engine_typed::{ai, dispatch, draw_f, forms, game_update, pathing};

/// Where the stand-in slots are registered (`M_VT_FN + slot`) and the stand-ins' counts.
const M_VT_FN: u32 = 0x00ff_e000;
const M_CONTROL: u32 = 0x0350_0000;
const C_SCALE: u32 = 0;
const C_TEST_QUERY: u32 = 1;
const C_TEST_IDS: u32 = 2;
const C_TEMP_CHANGE: u32 = 3;
const C_SET_EDITOR_ID: u32 = 4;
const C_PRIORITY: u32 = 5;
const COUNTS: usize = 6;
/// Whether the allocation is refused, the extra data vtable the entry's constructor sets, and the
/// actors the process lists' add was handed.
const NO_BLOCK: u32 = M_CONTROL + 0x80;
const ENTRY_VTABLE: u32 = M_CONTROL + 0x84;
const TEMP_CHANGE_LOG: u32 = M_CONTROL + 0x100;

/// The globals and constants the members read.
const TRACKED_CELL: u32 = 0x011c_7a60;
const UNIT_WORD: u32 = 0x011d_5c44;
const CELL_WIDTH: u32 = 0x0101_7a10;
const FLOAT_MAX: u32 = 0x0101_6970;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const EXTERIOR_NAME_SETTING: u32 = 0x011c_a130;
const FORMAT_INTERIOR: u32 = 0x0102_f0d8;
const FORMAT_EXTERIOR: u32 = 0x0102_f0a8;
const FORMAT_NO_WORLD: u32 = 0x0102_f088;
const PAGES: [u32; 9] = [
    0x011c_7000,
    0x011d_5000,
    0x0101_7000,
    0x0101_6000,
    0x0101_2000,
    0x011c_3000,
    0x011c_a000,
    0x0102_f000,
    M_CONTROL,
];

/// The callees by address.
const CELL_INTERIOR_DATA: u32 = 0x0054_4600;
const CELL_EXTERIOR_DATA: u32 = 0x0054_45d0;
const CELL_GET_REGION_LIST: u32 = 0x0054_7110;
const REGION_DATA_PRIORITY: u32 = 0x005b_b4d0;
const REGION_AREA_SCALE: u32 = 0x004f_8560;
const DATA_HANDLER_GROUPS: u32 = 0x0074_0940;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MIDDLE_LOW_NEW: u32 = 0x0040_f410;
/// The cast's two types (`TESObjectREFR`, `Actor`) and where their records go.
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const RTTI_ACTOR: u32 = 0x0118_4920;
const M_RTTI: u32 = 0x0352_0000;
const ACTOR_PROCESS_LEVEL: u32 = 0x0093_1850;
const PROCESS_LISTS_ADD_TEMP_CHANGE: u32 = 0x0096_e870;
const TEXT_LENGTH: u32 = 0x0044_a670;
const SET_EDITOR_ID: u32 = 0x0041_c6f0;
const EDITOR_ID_TEXT: u32 = 0x0041_c7c0;
const INTERIOR_NAME: u32 = 0x0045_1cb0;
const STRING_ASSIGN: u32 = 0x0040_37f0;
/// The C runtime's `vsprintf`, which the game's formatter hands its stack buffer.
const VSPRINTF: u32 = 0x00ec_6cc4;
/// The C runtime's `sqrt` (`cdecl(double)`), which the square root's translation calls.
const CRT_SQRT: u32 = 0x00ec_6054;
const ROOT_ROUNDED: u32 = 0x0040_19d0;

/// Every object's size, and the cell's words: flags byte, extra data list (whose words +4 and +8
/// the getters answer), exterior data, the reference list's node (+0xac), its word at +0xc0, and
/// the stand-ins' answers.
const OBJECT_SIZE: u32 = 0x100;
const FORM_FLAGS: u32 = 8;
const FORM_ID: u32 = 0xc;
const CELL_FLAGS: u32 = 0x24;
const CELL_LIST: u32 = 0x28;
const LIST_ENTRY: u32 = 4;
const LIST_TEXT: u32 = 8;
const CELL_LOCK: u32 = 0x80;
/// The list's type bitmap (+8) and size; an extra data's next (+8); the thread's cache of the last
/// lookup in its TLS block (the list, and the entries by type).
const LIST_BITMAP: u32 = 8;
const LIST_SIZE: u32 = 0x20;
const EXTRA_NEXT: u32 = 8;
const CACHE_LIST: u32 = 8;
const CACHE_ENTRIES: u32 = 0x10;
const EXTRA_MIDDLE_LOW: u8 = 9;
const CELL_DATA: u32 = 0x48;
const CELL_REFERENCES: u32 = 0xac;
const CELL_WORD_C0: u32 = 0xc0;
const A_NAME: u32 = 0xe0;
const A_INTERIOR_DATA: u32 = 0xe4;
const A_REGIONS: u32 = 0xe8;
const A_INTERIOR_NAME: u32 = 0xec;
/// A region's data list (+0x18) and areas (+0x1c); a data list's item (+0) and next (+4); a
/// data's flag byte (+4), priority byte (+6), and its slots' answers; an area's id (+0x20) and scale
/// (a double, +0x30); the query's slots' answers; a group's answer; a tested object's answer.
const REGION_DATA_LIST: u32 = 0x18;
const REGION_AREAS: u32 = 0x1c;
const DATA_FLAG: u32 = 4;
const DATA_PRIORITY: u32 = 6;
const D_TYPE: u32 = 0x20;
const D_ENABLED: u32 = 0x24;
const D_GROUP: u32 = 0x28;
const AREA_ID: u32 = 0x20;
const AREA_SCALE: u32 = 0x30;
const Q_KIND: u32 = 0x20;
const Q_MAIN: u32 = 0x24;
const Q_LINKED: u32 = 0x28;
const G_TESTED: u32 = 0x20;
const T_ANSWER: u32 = 0x20;
/// A reference's process (+0x68) and process level.
const R_PROCESS: u32 = 0x68;
const R_LEVEL: u32 = 0x24;
/// The type 9 entry's count.
const ENTRY_COUNT: u32 = 0xc;
/// The groups object the data handler's +0x624 stands for, kept in the handler's block.
const H_GROUPS: u32 = 0x10;

/// The flags bytes a cell takes: interior or not, with and without the has-temp-data bit.
const CELL_FLAG_BYTES: [u8; 8] = [0, 1, 0x6b, 0x6a, 0xff, 0xfe, 0x11, 0x10];

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];
/// A word argument: zero, one, a pointer-like word, all ones.
const WORDS: &[u32] = &[0, 1, 0x1234_5678, u32::MAX];
/// A byte argument: 0, 1, a byte with its high bit, and a word whose low byte is 0.
const BYTES: &[u32] = &[0, 1, 0x80, 0x100];

fn count(e: &mut Engine, k: u32) {
    let at = M_CONTROL + 4 * k;
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(b + i, 0x6b6b_6b6b);
    }
    b
}

/// A stand-in slot or callee: the answer its first argument keeps at `AT`.
fn answer_at<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

/// A vtable whose slots `slots` are stand-ins.
fn vtable(e: &mut Engine, slots: &[u32]) -> u32 {
    let vt = block(e, 0x200);
    for &slot in slots {
        e.mem.set_u32(vt + slot, M_VT_FN + slot);
    }
    vt
}

/// A text in guest memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.write(at, s.as_bytes());
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

/// The pages, constants and stand-ins every member's world shares.
fn members_stand_ins(e: &mut Engine) {
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(CELL_WIDTH, 4096f64.to_bits());
    e.mem.set_u32(FLOAT_MAX, f32::MAX.to_bits());
    e.mem.set_u64(DOUBLE_ZERO, 0f64.to_bits());
    e.mem.set_u64(DOUBLE_ONE, 1f64.to_bits());
    for (at, s) in [
        (FORMAT_INTERIOR, "'%s' (%08X)"),
        (
            FORMAT_EXTERIOR,
            "'%s' (%08X) (%i, %i) in WorldSpace '%s' (%08X)",
        ),
        (FORMAT_NO_WORLD, "'%s' (%08X) Invalid WorldSpace"),
    ] {
        e.mem.write(at, s.as_bytes());
        e.mem.set_u8(at + s.len() as u32, 0);
    }
    e.register(M_VT_FN + 0x130, answer_at::<A_NAME>);
    e.register(CELL_INTERIOR_DATA, answer_at::<A_INTERIOR_DATA>);
    e.register(INTERIOR_NAME, answer_at::<A_INTERIOR_NAME>);
}

/// A cell from the draw: flags byte, form flags, word at +0xc0, interior data, grid, name.
fn cell(e: &mut Engine, d: &mut Draw) -> u32 {
    let c = block(e, OBJECT_SIZE);
    let vt = vtable(e, &[0x130]);
    e.mem.set_u32(c, vt);
    e.mem
        .set_u8(c + CELL_FLAGS, CELL_FLAG_BYTES[d.next(8) as usize]);
    e.mem.set_u32(
        c + FORM_FLAGS,
        [0, 0x400, 0x6b6b_6b6b, 0xffff_fbff, 0x0040_0400][d.next(5) as usize],
    );
    e.mem.set_u32(c + FORM_ID, 0x0001_0000 + d.next(0x1_0000));
    e.mem.set_u32(c + CELL_WORD_C0, 0x0c0c_0000 + d.next(0x100));
    let interior = if d.next(4) == 0 {
        0
    } else {
        let data = block(e, 0x40);
        e.mem.set_u32(data + 0x28, 0x0228_0000 + d.next(0x100));
        data
    };
    e.mem.set_u32(c + A_INTERIOR_DATA, interior);
    let grid = block(e, 8);
    e.mem
        .set_u32(grid, GRID[d.next(GRID.len() as u32) as usize]);
    e.mem
        .set_u32(grid + 4, GRID[d.next(GRID.len() as u32) as usize]);
    e.mem.set_u32(c + CELL_DATA, grid);
    c
}

/// Grid coordinates: zero, small of both signs, and ones whose `<< 12` has more than 24 bits or
/// wraps.
const GRID: [u32; 8] = [
    0,
    1,
    0xffff_fffd,
    0x0000_0bcd,
    0x0007_ffff,
    0xfff8_0001,
    0x7fff_ffff,
    0x8000_0001,
];

/// What every Diff of a cell's flags and words names.
trait CellCase {
    fn cell_case(self) -> Diff;
    /// The member on a seed's cell.
    fn on_cell(self) -> Diff;
    /// A setter of a seed's cell with each of `values`.
    fn on_cell_with(self, values: &'static [u32]) -> Diff;
}

impl CellCase for Diff {
    fn cell_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family(&game_update::GAME_UPDATE)
            // The grid's native reads the exterior data in place, where its translation calls
            // `005445d0`.
            .ignore_calls(&[CELL_EXTERIOR_DATA])
    }

    fn on_cell(self) -> Diff {
        self.cell_case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| {
                members_stand_ins(e);
                let mut d = Draw(case.word(0) ^ 0x0054_ddd0);
                vec![cell(e, &mut d)]
            })
    }

    fn on_cell_with(self, values: &'static [u32]) -> Diff {
        self.cell_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(values)])
            .max_cases(SEEDS.len() * values.len())
            .setup(|e, case| {
                members_stand_ins(e);
                let mut d = Draw(case.word(0) ^ 0x0054_ddd0);
                vec![cell(e, &mut d), case.word(1)]
            })
    }
}

#[test]
fn world_space() {
    Diff::new(entry!(0x0054_ddd0, cell_members::world_space(u32) -> u32))
        .on_cell()
        .run()
        .assert_same();
}

#[test]
fn set_world_space() {
    Diff::new(entry!(0x0054_de10, cell_members::set_world_space(u32, u32)))
        .on_cell_with(WORDS)
        .run()
        .assert_same();
}

#[test]
fn interior_word_c0() {
    Diff::new(entry!(0x0054_de40, cell_members::interior_word_c0(u32) -> u32))
        .on_cell()
        .run()
        .assert_same();
}

#[test]
fn set_interior_word_c0() {
    Diff::new(entry!(
        0x0054_de80,
        cell_members::set_interior_word_c0(u32, u32)
    ))
    .on_cell_with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn interior_data_word_28() {
    Diff::new(entry!(0x0054_deb0, cell_members::interior_data_word_28(u32) -> u32))
        .on_cell()
        .run()
        .assert_same();
}

#[test]
fn set_interior_data_word_28() {
    Diff::new(entry!(
        0x0054_def0,
        cell_members::set_interior_data_word_28(u32, u32)
    ))
    .on_cell_with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn has_temp_data() {
    Diff::new(entry!(0x0055_1420, cell_members::has_temp_data(u32) -> bool))
        .on_cell()
        .run()
        .assert_same();
}

#[test]
fn set_has_temp_data() {
    Diff::new(entry!(
        0x0055_1440,
        cell_members::set_has_temp_data(u32, u8)
    ))
    .on_cell_with(BYTES)
    .run()
    .assert_same();
}

#[test]
fn is_persistent() {
    Diff::new(entry!(0x0055_16c0, cell_members::is_persistent(u32) -> bool))
        .on_cell()
        .run()
        .assert_same();
}

#[test]
fn set_persistent_cell() {
    Diff::new(entry!(
        0x0055_16f0,
        cell_members::set_persistent_cell(u32, u8)
    ))
    .on_cell_with(BYTES)
    .run()
    .assert_same();
}

/// The unit's two statics, each set to a word of its own.
#[test]
fn tracked_cell() {
    Diff::new(entry!(0x0055_10f0, cell_members::tracked_cell() -> u32))
        .cell_case()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            members_stand_ins(e);
            e.mem.set_u32(TRACKED_CELL, case.word(0) ^ 0x0a60_0000);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_tracked_cell() {
    Diff::new(entry!(0x0055_1100, cell_members::set_tracked_cell(u32)))
        .cell_case()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            members_stand_ins(e);
            e.mem.set_u32(TRACKED_CELL, 0x6b6b_6b6b);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn unit_word() {
    Diff::new(entry!(0x0055_2380, cell_members::unit_word() -> u32))
        .cell_case()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            members_stand_ins(e);
            e.mem.set_u32(UNIT_WORD, case.word(0) ^ 0x5c44_0000);
            vec![]
        })
        .run()
        .assert_same();
}

/// The thread's TLS block with its bytes around +0x25d distinct, the one read from the table.
fn tls_bytes(e: &mut Engine, value: u32) {
    let block = e.tls();
    e.mem.set_u32(block + 0x25c, 0x6b6b_6b6b);
    e.mem.set_u8(block + 0x25d, value.to_le_bytes()[0]);
}

#[test]
fn thread_byte_25d() {
    Diff::new(entry!(0x0055_1680, cell_members::thread_byte_25d() -> u8))
        .cell_case()
        .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
        .setup(|e, case| {
            tls_bytes(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_thread_byte_25d() {
    Diff::new(entry!(0x0055_16a0, cell_members::set_thread_byte_25d(u8)))
        .cell_case()
        .inputs(&[Input::Of(BYTES)])
        .setup(|e, case| {
            tls_bytes(e, 0x6b);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// A seed's cell whose extra data list (embedded at +0x28) is the extra list world's chain and
/// bitmap, with or without a type 9 entry (at the head or second, its count from the table), the
/// thread's cache moved with the list; the cell's lock free.
fn cell_with_entry(e: &mut Engine, seed: u32) -> u32 {
    members_stand_ins(e);
    let w = extra_world(e, seed);
    let mut d = Draw(seed ^ 0x0055_1620);
    let c = cell(e, &mut d);
    let vt = e.mem.u32(w.loose);
    e.mem.set_u32(ENTRY_VTABLE, vt);
    let entry = if d.next(3) == 0 {
        0
    } else {
        let entry = extra_data(e, vt, u32::from(EXTRA_MIDDLE_LOW), 0x99);
        e.mem.set_u32(
            entry + ENTRY_COUNT,
            [1, 2, 0, u32::MAX, 0x6b6b_6b6b][d.next(5) as usize],
        );
        let head = e.mem.u32(w.list + LIST_ENTRY);
        if head != 0 && d.next(2) == 0 {
            let next = e.mem.u32(head + EXTRA_NEXT);
            e.mem.set_u32(entry + EXTRA_NEXT, next);
            e.mem.set_u32(head + EXTRA_NEXT, entry);
        } else {
            e.mem.set_u32(entry + EXTRA_NEXT, head);
            e.mem.set_u32(w.list + LIST_ENTRY, entry);
        }
        let bits = e.mem.u8(w.list + LIST_BITMAP + 1) | 1 << 1;
        e.mem.set_u8(w.list + LIST_BITMAP + 1, bits);
        entry
    };
    let list = c + CELL_LIST;
    for at in (0..LIST_SIZE).step_by(4) {
        let word = e.mem.u32(w.list + at);
        e.mem.set_u32(list + at, word);
    }
    let cache = e.tls();
    if e.mem.u32(cache + CACHE_LIST) == w.list {
        e.mem.set_u32(cache + CACHE_LIST, list);
        if w.cache_state == 1 {
            e.mem.set_u32(
                cache + CACHE_ENTRIES + 4 * u32::from(EXTRA_MIDDLE_LOW),
                entry,
            );
        }
    }
    e.mem.set_u32(c + CELL_LOCK, 0);
    e.mem.set_u32(c + CELL_LOCK + 4, 0);
    c
}

#[test]
fn lowest_process_middle_low() {
    Diff::new(entry!(
        0x0055_1620,
        cell_members::lowest_process_middle_low(u32) -> bool
    ))
    .extra_list_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![cell_with_entry(e, case.word(0))])
    .run()
    .assert_same();
}

/// The editor id's callees as stand-ins: the text's length (its first word), the set (kept in the
/// list's word +8, counted) and the text (the list's word +8); the interior cell's name.
fn editor_id_stand_ins(e: &mut Engine) {
    e.register(TEXT_LENGTH, |e, a| ret(e.mem.u32(a[0])));
    e.register(SET_EDITOR_ID, |e, a| {
        count(e, C_SET_EDITOR_ID);
        e.mem.set_u32(a[0] + LIST_TEXT, a[1]);
        Ret::default()
    });
    e.register(EDITOR_ID_TEXT, |e, a| ret(e.mem.u32(a[0] + LIST_TEXT)));
}

/// The editor id's families not named, and their callees standing in: the text's length (the forms
/// family's) and the extra data's set and text (the extra data family's), each tested with its
/// family.
const EDITOR_ID_BY_ADDRESS: &[u32] = &[TEXT_LENGTH, SET_EDITOR_ID, EDITOR_ID_TEXT];

/// `(cell, text)`: a text of length 0, 1 or long.
#[test]
fn set_editor_id() {
    Diff::new(entry!(0x0055_1650, cell_members::set_editor_id(u32, u32) -> bool))
        .cell_case()
        .goes_by_address(EDITOR_ID_BY_ADDRESS)
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x40, 0x100])])
        .max_cases(SEEDS.len() * 4)
        .setup(|e, case| {
            members_stand_ins(e);
            editor_id_stand_ins(e);
            let mut d = Draw(case.word(0) ^ 0x0055_1650);
            let c = cell(e, &mut d);
            let t = block(e, 0x10);
            e.mem.set_u32(t, case.word(1));
            vec![c, t]
        })
        .run()
        .assert_same();
}

/// A seed's cell with or without an editor id in its list, the exterior cells' setting's text and
/// the interior cell's name distinct.
#[test]
fn editor_id() {
    Diff::new(entry!(0x0055_1740, cell_members::editor_id(u32) -> u32))
        .cell_case()
        .goes_by_address(EDITOR_ID_BY_ADDRESS)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            members_stand_ins(e);
            editor_id_stand_ins(e);
            let mut d = Draw(case.word(0) ^ 0x0055_1740);
            let c = cell(e, &mut d);
            let id = [0, 0x0e1d_0000 + d.next(0x100)][d.next(2) as usize];
            e.mem.set_u32(c + CELL_LIST + LIST_TEXT, id);
            e.mem
                .set_u32(c + A_INTERIOR_NAME, 0x0e1e_0000 + d.next(0x100));
            e.mem
                .set_u32(EXTERIOR_NAME_SETTING + 4, 0x0e1f_0000 + case.word(0));
            vec![c]
        })
        .run()
        .assert_same();
}

/// The string object's assignment (`(string, text, 0)`): the text copied into a fresh block of
/// `0x6b`, kept with its length in the string's two words.
fn string_assign(e: &mut Engine, a: &[u32]) -> Ret {
    let mut length = 0;
    while e.mem.u8(a[1] + length) != 0 {
        length += 1;
    }
    let copy = block(e, length + 4);
    for i in 0..=length {
        let c = e.mem.u8(a[1] + i);
        e.mem.set_u8(copy + i, c);
    }
    e.mem.set_u32(a[0], copy);
    e.mem.set_u32(a[0] + 4, length);
    Ret::default()
}

/// The C runtime's `vsprintf` (`(buffer, format, arguments)`) for the conversions the formats use:
/// `%s`, `%08X` and `%i`.
fn vsprintf(e: &mut Engine, a: &[u32]) -> Ret {
    let format = e.mem.cstr(a[1]);
    let mut words = (0u32..).map(|i| a[2] + 4 * i);
    let mut out = Vec::new();
    let mut i = 0;
    while i < format.len() {
        if format[i] != b'%' {
            out.push(format[i]);
            i += 1;
            continue;
        }
        let spec: Vec<u8> = format[i + 1..]
            .iter()
            .copied()
            .take_while(|c| !c.is_ascii_alphabetic())
            .collect();
        let conversion = format[i + 1 + spec.len()];
        let at = words.next().unwrap();
        let word = e.mem.u32(at);
        match (spec.as_slice(), conversion) {
            (b"", b's') => out.extend(e.mem.cstr(word)),
            (b"08", b'X') => out.extend(format!("{word:08X}").bytes()),
            (b"", b'i') => out.extend(format!("{}", word as i32).bytes()),
            other => panic!("conversion {other:?} not modelled"),
        }
        i += 2 + spec.len();
    }
    e.mem.set_cstr(a[0], &out);
    ret(out.len() as u32)
}

/// A seed's cell for the detailed string: its name a text from the table, an exterior cell with
/// a world space (named and with an id of its own) or without one, written into a string object
/// of `0x6b` whose assignment keeps the text.
#[test]
fn form_detailed_string() {
    Diff::new(entry!(
        0x0055_1790,
        cell_members::form_detailed_string(u32, u32)
    ))
    .cell_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        members_stand_ins(e);
        e.register(STRING_ASSIGN, string_assign);
        e.register(VSPRINTF, vsprintf);
        let mut d = Draw(case.word(0) ^ 0x0055_1790);
        let c = cell(e, &mut d);
        let names = ["Goodsprings", "", "%d 100%", "Wasteland"];
        let name = text(e, names[d.next(4) as usize]);
        e.mem.set_u32(c + A_NAME, name);
        let world = if d.next(3) == 0 {
            0
        } else {
            let w = block(e, OBJECT_SIZE);
            let vt = vtable(e, &[0x130]);
            e.mem.set_u32(w, vt);
            e.mem.set_u32(w + FORM_ID, 0x00da_0000 + d.next(0x1000));
            let wname = text(e, ["WastelandNV", "Zion"][d.next(2) as usize]);
            e.mem.set_u32(w + A_NAME, wname);
            w
        };
        e.mem.set_u32(c + CELL_WORD_C0, world);
        vec![c, block(e, 8)]
    })
    .run()
    .assert_same();
}

/// Float arguments of the distance: the next float above 1, a square below the float range that
/// rounds twice under the main thread's 24 bits (`0x1eb5052c`), 2^31 and -2^31 that cancel, an
/// ordinary value, a signalling NaN, a denormal, the largest float, 4096.
const X_FLOATS: &[u32] = &[
    0x3f80_0001,
    0x1eb5_052c,
    0x4f00_0000,
    0xc2c8_1234,
    0x7fa0_0001,
    0x0000_0003,
    0x7f7f_ffff,
    0x4580_0000,
];
const Y_FLOATS: &[u32] = &[
    0x0000_0000,
    0xcf00_0000,
    0x3f80_0000,
    0x4f00_0000,
    0x1eb5_052c,
    0xbf80_0001,
    0xff80_0000,
    0x4580_0001,
];

/// The C runtime's `sqrt` (its tables aren't mapped here).
fn crt_sqrt(_: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    }
}

#[test]
fn distance_2d() {
    Diff::new(entry!(
        0x0054_fb20,
        cell_members::distance_2d(f32, f32, f32, f32) -> f32
    ))
    .family(&CELL_REFS)
    .family(&pathing::PATHING)
    .inputs(&[
        Input::Of(X_FLOATS),
        Input::Of(Y_FLOATS),
        Input::Of(Y_FLOATS),
        Input::Of(X_FLOATS),
    ])
    // Every combination: the double rounding of a square below the float range shows only where
    // the other square is 0 (both `y` the same), which no single-argument variation gives.
    .max_cases(X_FLOATS.len().pow(2) * Y_FLOATS.len().pow(2))
    // The native square root takes `FSQRT` where the translation calls the C runtime's `sqrt`,
    // through `004019d0` as a plain Rust call.
    .ignore_calls(&[CRT_SQRT])
    .translation_calls_plainly(&[ROOT_ROUNDED])
    .float_sweep(128)
    .setup(|e, case| {
        e.register(CRT_SQRT, crt_sqrt);
        case.words()
    })
    .run()
    .assert_same();
}

/// The square of `0x1eb5052c` lies below the float range: the main thread's `FMUL` rounds it to
/// 24 bits first, onto a tie the store then rounds to even, one float below the square rounded
/// once (the other threads). The translation and the native side each store that square.
#[test]
fn distance_2d_squares_round_by_thread() {
    let dx = f32::from_bits(0x1eb5_052c);
    let once = (f64::from(dx) * f64::from(dx)) as f32;
    let twice = f32::from_bits(once.to_bits() - 1);
    for (control, square) in [(MAIN_THREAD, twice), (OTHER_THREADS, once)] {
        let mut e = Engine::new_untyped_for_test();
        e.register(CRT_SQRT, crt_sqrt);
        set_x87_control_word(&mut e, control);
        let root = e.call(0x0054_fb20, &args![dx, 0f32, 0f32, 0f32]).f32();
        assert_eq!(root, square.sqrt(), "control word {control:#06x}");
    }
}

/// The grid pairs of the square distance: the origin, small of both signs, large ones whose corners
/// have more than 24 bits, and ones whose `<< 12` wraps.
const SQUARE_GRIDS: [[u32; 2]; 5] = [
    [0, 0],
    [1, 0xffff_fffd],
    [0x0000_0bcd, 0x0000_0001],
    [0x0007_ffff, 0xfff8_0001],
    [0x7fff_ffff, 0x8000_0001],
];
/// Where a coordinate lies against the square's two edges `low` and `high`: outside below,
/// on the low edge, inside, on the high edge, outside above, a quiet NaN, a signalling NaN, and
/// just inside the high edge.
fn coordinate(low: f32, high: f32, choice: u32) -> u32 {
    match choice {
        0 => (low - 1.5).to_bits(),
        1 => low.to_bits(),
        2 => (low + 1234.5).to_bits(),
        3 => high.to_bits(),
        4 => (high + 3.75).to_bits(),
        5 => 0x7fc0_1234,
        6 => 0xffa0_0001,
        _ => (high - 0.25).to_bits(),
    }
}

/// `(cell, position)`: an exterior cell on a grid of the table (or an interior one, whose grid is
/// 0), the point's `x` and `y` each one of [`coordinate`]'s against the square.
#[test]
fn distance_to_square() {
    let choices: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(
        0x0054_fb70,
        cell_members::distance_to_square(u32, u32) -> f32
    ))
    .cell_case()
    .family(&pathing::PATHING)
    .ignore_calls(&[CRT_SQRT])
    .translation_calls_plainly(&[ROOT_ROUNDED])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(choices),
        Input::Of(choices),
    ])
    .max_cases(6 * 8 * 8)
    .setup(|e, case| {
        members_stand_ins(e);
        e.register(CRT_SQRT, crt_sqrt);
        let mut d = Draw(case.word(0) ^ 0x0054_fb70);
        let c = cell(e, &mut d);
        let (flags, [gx, gy]) = match case.word(0) as usize {
            5 => (0x6b, [0, 0]),
            k => (0x6a, SQUARE_GRIDS[k]),
        };
        e.mem.set_u8(c + CELL_FLAGS, flags);
        let grid = e.mem.u32(c + CELL_DATA);
        e.mem.set_u32(grid, gx);
        e.mem.set_u32(grid + 4, gy);
        let left = (gx << 12) as i32 as f32;
        let bottom = (gy << 12) as i32 as f32;
        let position = block(e, 0x10);
        let x = coordinate(left, left + 4096.0, case.word(1));
        let y = coordinate(bottom, bottom + 4096.0, case.word(2));
        e.mem.set_u32(position, x);
        e.mem.set_u32(position + 4, y);
        vec![c, position]
    })
    .run()
    .assert_same();
}

/// The scales an area gives (doubles, as `ST0`): a quarter, three quarters, 1, 1.5 (cut to 1),
/// 1 + 2^-40 (above 1 as a double, 1 once stored to a float), -0.5, 0, a NaN, 0.1, 2^-130 (a denormal
/// float), 0.999999999 (1 as a float), -0.
const SCALES: [u64; 12] = [
    0x3fd0_0000_0000_0000,
    0x3fe8_0000_0000_0000,
    0x3ff0_0000_0000_0000,
    0x3ff8_0000_0000_0000,
    0x3ff0_0000_0010_0000,
    0xbfe0_0000_0000_0000,
    0,
    0x7ff8_0000_0000_1234,
    0x3fb9_9999_9999_999a,
    0x37d0_0000_0000_0000,
    0x3fef_ffff_ffbb_4180,
    0x8000_0000_0000_0000,
];
/// An area's word at +0x20 handed on as a float: small, all ones and two that round.
const AREA_IDS: [u32; 4] = [0x10, u32::MAX, 0x0100_0001, 0x7fff_ffbf];

/// The stand-ins of the regions' world: the region list, the priority byte (high bits of junk),
/// the area's scale, the data handler's groups and the data and query slots. The groups'
/// getters count the two query paths; the returned lists run the real searches.
fn region_stand_ins(e: &mut Engine) {
    e.register(CELL_GET_REGION_LIST, answer_at::<A_REGIONS>);
    e.register(REGION_DATA_PRIORITY, |e, a| {
        count(e, C_PRIORITY);
        ret(0x6b6b_6b00 | u32::from(e.mem.u8(a[0] + DATA_PRIORITY)))
    });
    e.register(REGION_AREA_SCALE, |e, a| {
        count(e, C_SCALE);
        Ret {
            st0: f64::from_bits(e.mem.u64(a[0] + AREA_SCALE)),
            ..Ret::default()
        }
    });
    e.register(DATA_HANDLER_GROUPS, answer_at::<H_GROUPS>);
    e.register(M_VT_FN + 0x10, answer_at::<D_TYPE>);
    e.register(M_VT_FN + 0x20, answer_at::<D_ENABLED>);
    e.register(M_VT_FN, answer_at::<Q_KIND>);
    e.register(M_VT_FN + 4, answer_at::<Q_MAIN>);
    e.register(M_VT_FN + 0xc, answer_at::<Q_LINKED>);
    // The groups' slots 8 and 0x18 (`(groups, data)`): the data's group.
    for slot in [8, 0x18] {
        e.register(M_VT_FN + slot, |e, a| ret(e.mem.u32(a[1] + D_GROUP)));
    }
    for (slot, counter) in [(0x28, C_TEST_QUERY), (0x2c, C_TEST_IDS)] {
        e.register_double(M_VT_FN + slot, move |e, a| {
            count(e, counter);
            ret(e.mem.u32(a[0] + G_TESTED))
        });
    }
}

/// A form with an id of its own.
fn form(e: &mut Engine, d: &mut Draw) -> u32 {
    let f = block(e, 0x20);
    e.mem.set_u32(f + FORM_ID, 0x000f_0000 + d.next(0x1_0000));
    f
}

/// A region from the draw: its form flags, data list, data and areas.
fn region(e: &mut Engine, d: &mut Draw, data_type: u32) -> u32 {
    let r = block(e, 0x40);
    e.mem.set_u32(
        r + FORM_FLAGS,
        [0, 0x6b6b_6b4b, 0x20, 0x400, 0][d.next(5) as usize],
    );
    let list = block(e, 8);
    let asked = if d.next(6) == 0 {
        data_type ^ 1
    } else {
        data_type
    };
    let data = if d.next(8) == 0 {
        0
    } else {
        let data = block(e, 0x40);
        let vt = vtable(e, &[0x10, 0x20]);
        e.mem.set_u32(data, vt);
        e.mem
            .set_u8(data + DATA_FLAG, [0, 1, 0x6b, 1][d.next(4) as usize]);
        e.mem.set_u8(data + DATA_PRIORITY, d.next(4) as u8);
        d.next(6);
        e.mem.set_u32(data + D_TYPE, asked);
        e.mem
            .set_u32(data + D_ENABLED, [1, 1, 1, 0, 0x100][d.next(5) as usize]);
        let group = block(e, 0x40);
        let vt = vtable(e, &[0x28, 0x2c]);
        e.mem.set_u32(group, vt);
        let tested = block(e, 0x40);
        e.mem.set_u32(
            tested + T_ANSWER,
            [1, 0, 0x100, 0x6b6b_6b01, 1][d.next(5) as usize],
        );
        e.mem.set_u32(group + G_TESTED, tested);
        e.mem.set_u32(data + D_GROUP, group);
        data
    };
    e.mem.set_u32(list, data);
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(r + REGION_DATA_LIST, list);
    let n = d.next(5);
    let mut head = 0;
    for i in 0..n {
        let area = if i == 0 && d.next(6) == 0 {
            0
        } else {
            let area = block(e, 0x40);
            e.mem.set_u32(area + AREA_ID, AREA_IDS[d.next(4) as usize]);
            e.mem.set_u64(
                area + AREA_SCALE,
                SCALES[d.next(SCALES.len() as u32) as usize],
            );
            area
        };
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, area);
        e.mem.set_u32(node + 4, head);
        head = node;
    }
    e.mem.set_u32(r + REGION_AREAS, head);
    r
}

/// The world of a seed for `GetScaleBasedOnLocation` with the data type asked: `(cell, target,
/// type, query)`.
fn region_world(e: &mut Engine, seed: u32, data_type: u32) -> Vec<u32> {
    members_stand_ins(e);
    region_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x0054_fd70);
    let c = cell(e, &mut d);
    e.mem.set_u8(
        c + CELL_FLAGS,
        [0x6a, 0x10, 0, 0x6a, 0x10, 0, 0x6a, 1][d.next(8) as usize],
    );
    let regions = if d.next(8) == 0 {
        0
    } else {
        let list = block(e, 0x10);
        let n = 1 + d.next(5);
        let mut node = list + 4;
        for i in 0..n {
            let item = if i + 1 == n && d.next(4) == 0 {
                0
            } else {
                region(e, &mut d, data_type)
            };
            e.mem.set_u32(node, item);
            let next = if i + 1 < n { block(e, 8) } else { 0 };
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        list
    };
    e.mem.set_u32(c + A_REGIONS, regions);
    let handler = block(e, 0x20);
    let groups = block(e, 0x20);
    let vt = vtable(e, &[8, 0x18]);
    e.mem.set_u32(groups, vt);
    e.mem.set_u32(handler + H_GROUPS, groups);
    e.mem.set_u32(DATA_HANDLER_POINTER, handler);
    let query = if d.next(4) == 0 {
        0
    } else {
        let q = block(e, 0x40);
        let vt = vtable(e, &[0, 4, 0xc]);
        e.mem.set_u32(q, vt);
        e.mem
            .set_u32(q + Q_KIND, [0, 1, 2, 0x100][d.next(4) as usize]);
        let main = if d.next(5) == 0 { 0 } else { form(e, &mut d) };
        e.mem.set_u32(q + Q_MAIN, main);
        let linked = if d.next(2) == 0 { 0 } else { form(e, &mut d) };
        e.mem.set_u32(q + Q_LINKED, linked);
        q
    };
    let mut node = if regions == 0 { 0 } else { regions + 4 };
    while node != 0 && e.mem.u32(node) != 0 {
        let region = e.mem.u32(node);
        let list = e.mem.u32(region + REGION_DATA_LIST);
        let data = e.mem.u32(list);
        if data != 0 {
            let group = e.mem.u32(data + D_GROUP);
            let tested = e.mem.u32(group + G_TESTED);
            let matches = e.mem.u8(tested + T_ANSWER) != 0 && query != 0;
            e.mem.set_u32(tested + 4, 0);
            e.mem.set_u32(tested + 8, 0);
            if matches && data_type == 2 {
                e.mem.set_u32(tested + 4, query);
            } else if matches && data_type == 6 {
                let item = block(e, 0x40);
                let vt = vtable(e, &[4, 0xc]);
                e.mem.set_u32(item, vt);
                e.mem.set_u32(item + Q_MAIN, e.mem.u32(query + Q_MAIN));
                e.mem.set_u32(item + Q_LINKED, e.mem.u32(query + Q_LINKED));
                e.mem.set_u32(tested + 4, item);
            }
        }
        node = e.mem.u32(node + 4);
    }
    vec![c, 0x7a00_0000 + seed, data_type, query]
}

/// The data types asked: the two the query tests and another.
const DATA_TYPES: &[u32] = &[2, 6, 0x6b];

#[test]
fn scale_based_on_location() {
    Diff::new(entry!(
        0x0054_fd70,
        cell_members::scale_based_on_location(u32, u32, u32, u32) -> f32
    ))
    .cell_case()
    .family(&ai::AI)
    .family(&pathing::PATHING)
    .family(&dispatch::DISPATCH)
    .family(&draw_f::DRAW_F)
    .family(&forms::FORMS)
    .inputs(&[Input::Of(SEEDS), Input::Of(DATA_TYPES)])
    .max_cases(SEEDS.len() * DATA_TYPES.len())
    .setup(|e, case| region_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
}

/// The seeds of [`scale_based_on_location`] reach every branch, on the translation: an interior
/// cell and one without regions (0), regions passed over, scales cut to 1, both query tests either
/// way, a best priority chosen, and results of 0, between 0 and 1, and 1.
#[test]
fn scale_based_on_location_seeds_reach_every_branch() {
    let (mut zero, mut between, mut one) = (0, 0, 0);
    let mut counts = [0u32; COUNTS];
    for &seed in SEEDS {
        for &data_type in DATA_TYPES {
            let mut e = Engine::new_untyped_for_test();
            let args = region_world(&mut e, seed, data_type);
            let scale = e.call(0x0054_fd70, &args).f32();
            if scale == 0.0 {
                zero += 1;
            } else if scale == 1.0 {
                one += 1;
            } else {
                between += 1;
            }
            for (k, n) in counts.iter_mut().enumerate() {
                *n += e.mem.u32(M_CONTROL + 4 * k as u32);
            }
        }
    }
    assert!(zero > 0 && between > 0 && one > 0, "{zero} {between} {one}");
    for k in [C_SCALE, C_TEST_QUERY, C_TEST_IDS, C_PRIORITY] {
        assert!(
            counts[k as usize] > 0,
            "count {k} never reached: {counts:?}"
        );
    }
}

/// The stand-ins of the type 9 entry's world: the memory manager's allocation (a block of `0x6b`,
/// or none when the control page says so), the entry's constructor (the world's extra data vtable,
/// type 9, no next, a count of 0), the actor's process level (its word), and the process lists' add (counted, the actor kept in a log).
fn middle_low_stand_ins(e: &mut Engine) {
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        ret(if e.mem.u32(NO_BLOCK) != 0 {
            0
        } else {
            block(e, a[1])
        })
    });
    e.register(MIDDLE_LOW_NEW, |e, a| {
        let vt = e.mem.u32(ENTRY_VTABLE);
        e.mem.set_u32(a[0], vt);
        e.mem.set_u32(a[0] + 4, u32::from(EXTRA_MIDDLE_LOW));
        e.mem.set_u32(a[0] + EXTRA_NEXT, 0);
        e.mem.set_u32(a[0] + ENTRY_COUNT, 0);
        ret(a[0])
    });
    e.register(ACTOR_PROCESS_LEVEL, answer_at::<R_LEVEL>);
    e.register(PROCESS_LISTS_ADD_TEMP_CHANGE, |e, a| {
        let n = e.mem.u32(M_CONTROL + 4 * C_TEMP_CHANGE);
        e.mem.set_u32(TEMP_CHANGE_LOG + 4 * (n % 0x40), a[1]);
        count(e, C_TEMP_CHANGE);
        Ret::default()
    });
}

/// The RTTI records of the cell's references: a class the cast to `Actor` finds at the object
/// itself and one it does not find, each a vtable of its own; answers the two vtables.
fn reference_classes(e: &mut Engine) -> [u32; 2] {
    let mut rtti = Rtti::new(e, M_RTTI, 0x1000);
    Rtti::name_types(e, &[RTTI_TES_OBJECT_REFR, RTTI_ACTOR]);
    let actor = rtti.class(e, &[(RTTI_ACTOR, 0)], &[RTTI_TES_OBJECT_REFR]);
    let other = rtti.class(e, &[], &[RTTI_TES_OBJECT_REFR]);
    [actor, other].map(|class| {
        let vt = block(e, 0x20) + 4;
        Rtti::give(e, vt, class);
        vt
    })
}

/// A reference of the cell from the draw: an actor or not, its form flags, process and process
/// level.
fn middle_low_reference(e: &mut Engine, d: &mut Draw, classes: [u32; 2]) -> u32 {
    let r = block(e, 0x80);
    e.mem.set_u32(r, classes[usize::from(d.next(5) == 0)]);
    e.mem.set_u32(
        r + FORM_FLAGS,
        [0, 0x800, 0x6b6b_636b, 0x6b6b_6b6b, 0][d.next(5) as usize],
    );
    e.mem.set_u32(
        r + R_PROCESS,
        [0, 0x0068_0000 + d.next(0x100)][d.next(4).min(1) as usize],
    );
    e.mem
        .set_u32(r + R_LEVEL, [3, 2, 0x103, 3, 0][d.next(5) as usize]);
    r
}

/// The world of a seed for `SetLowestProcessToMiddleLow`: a cell with or without its entry, up to
/// six references (now and then a null item, which ends the walk), and whether the allocation is
/// refused.
fn middle_low_world(e: &mut Engine, seed: u32) -> u32 {
    let c = cell_with_entry(e, seed);
    middle_low_stand_ins(e);
    let classes = reference_classes(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0055_1480);
    let refused = d.next(6) == 0;
    e.mem.set_u32(NO_BLOCK, u32::from(refused));
    // A refused block makes no entry, and `AddExtra` of the null entry reads its type at address
    // 4 (the exe's too): the page is there for that branch to run.
    if refused {
        e.map(0, 0x10);
    }
    let n = d.next(7);
    let mut node = c + CELL_REFERENCES;
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 4, 0);
    for i in 0..n {
        let item = if i > 0 && d.next(8) == 0 {
            0
        } else {
            middle_low_reference(e, &mut d, classes)
        };
        e.mem.set_u32(node, item);
        let next = if i + 1 < n { block(e, 8) } else { 0 };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    c
}

/// The actor's process level and the process lists' add (the AI family's) stand in; each has its
/// own test.
const MIDDLE_LOW_BY_ADDRESS: &[u32] = &[ACTOR_PROCESS_LEVEL, PROCESS_LISTS_ADD_TEMP_CHANGE];

#[test]
fn set_lowest_process_to_middle_low() {
    Diff::new(entry!(
        0x0055_1480,
        cell_members::set_lowest_process_to_middle_low(u32, u8)
    ))
    .extra_list_case()
    .family(&game_update::GAME_UPDATE)
    .goes_by_address(MIDDLE_LOW_BY_ADDRESS)
    .inputs(&[Input::Of(SEEDS), Input::Of(BYTES)])
    .max_cases(SEEDS.len() * BYTES.len())
    .setup(|e, case| vec![middle_low_world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

/// The seeds of [`set_lowest_process_to_middle_low`] reach every branch, on the translation: the
/// entry made (and a refused block) and the actors walked (some put on the temp change list, more
/// than one in a walk), the count up and down, and the entry removed.
#[test]
fn set_lowest_process_to_middle_low_seeds_reach_every_branch() {
    let (mut made, mut refused, mut removed, mut counted, mut most) = (0, 0, 0, 0, 0);
    for &seed in SEEDS {
        for &flag in BYTES {
            let mut e = Engine::new_untyped_for_test();
            let c = middle_low_world(&mut e, seed);
            let before = e.call(0x0055_1620, &args![c]).bool();
            e.call(0x0055_1480, &args![c, flag]);
            let after = e.call(0x0055_1620, &args![c]).bool();
            let walked = e.mem.u32(M_CONTROL + 4 * C_TEMP_CHANGE);
            most = most.max(walked);
            let no_block = e.mem.u32(NO_BLOCK) != 0;
            made += u32::from(!before && flag & 0xff != 0 && !no_block);
            refused += u32::from(!before && flag & 0xff != 0 && no_block);
            removed += u32::from(before && !after);
            counted += u32::from(before && after);
        }
    }
    assert!(made > 0 && refused > 0, "made {made}, refused {refused}");
    assert!(
        removed > 0 && counted > 0,
        "removed {removed}, counted {counted}"
    );
    assert!(most > 1, "no walk puts two actors on the list");
}
