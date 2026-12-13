//! The cell's records in the master files and its temp data (`00550280` to `005510b0`) against
//! their translations.
//!
//! The file world of a seed: a cell (filled with `0x6b`, interior or exterior, with or without its
//! temp data, its state, its interior data's offset, its world space or offset word, its grid and
//! up to three files) and three files: none, a file that is not a master, or a master (with or
//! without masters of its own, its offset and `FindForm` answers, now and then no file for the
//! thread). Each master file reads a script of records from a seed, standing at its first: the
//! cell's record (its own form id or another), its children group (type 6, another type, or a
//! record the cell does not hold), its persistent children (type 8, skipped) and its temp children
//! (type 9, now and then twice), then references, actors, land and groups of the cell or another,
//! with form ids whose bits decide the file's want, the form table and the loader's knowledge, and
//! record flags 0x20 or none; the script ends with a record the cell does not hold or runs out.
//! The children group's size counts exactly some of the records after it, or one byte more or less.
//!
//! The reference world of a seed: a cell whose list holds none to six references (each with the
//! form flag `0x400` that makes it persist or not, a file that is none, a master or not, which
//! `GetRefPersists` (`005653d0`, the family's) also reads, an actor answer and process type, the
//! loader's answers, the flag 0x20, a base form of type 0x23 or an actor's with flag `0x40000000`
//! or not, and a leveled creature's original base that is none, its base or another), the player
//! among them now and then, its land (none, or with a file of either kind) and its nav meshes (none,
//! or an array of up to four with files of either kind).
//!
//! What stands in: `TESFile`'s calls (the script's), the form type of a tag, the cell child tests,
//! the form lookup, the loader's tests, flag and unload, the data handler's load (an answer bit
//! per call from a seed) and its test `004516b0` (false; its `bClearingData` at +0x61d is clear
//! and read as itself), the save object's flag and its setter, the cell's lock, state and slot
//! 0x88, the form's files, the list's removals (doing them), the loaded references, the actor's
//! process, the garbage collector, the land's setter, the nav mesh array's element, release and
//! removal (doing it), the profile scope, the leveled creature's getter and setter, the time
//! check, `SetObjectReference` (it sets the base form) and the template. The cell's own small
//! functions (its world space, offsets, temp data flag and tracked cell) run as themselves.

use super::{answer_of, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{cell_file, CELL_REFS};

/// The stand-ins' counts and records (`F_CONTROL + 4 * K` counts, `+ 0x80 + 4 * K` the last word),
/// the forms the loader unloaded in order, and the game's time now.
const F_CONTROL: u32 = 0x0380_0000;
const UNLOAD_LOG: u32 = F_CONTROL + 0x200;
const TIME_NOW: u32 = F_CONTROL + 0x300;
/// Where the stand-in slots are registered: `F_VT_FN + slot`.
const F_VT_FN: u32 = 0x00ff_e000;

const C_NEXT: u32 = 0;
const C_SKIP: u32 = 1;
const C_SET_OFFSET: u32 = 2;
const C_FIND_CELL: u32 = 3;
const C_LOAD_FORM: u32 = 4;
const C_SLOT_88: u32 = 5;
const C_SAVE_FLAG: u32 = 6;
const C_LOCK: u32 = 7;
const C_UNLOCK: u32 = 8;
const C_BEFORE_UNLOAD: u32 = 9;
const C_LOADED_REMOVE: u32 = 10;
const C_LEAVE_PROCESS: u32 = 11;
const C_SAVE_DROP: u32 = 12;
const C_UNLOAD_FORM: u32 = 13;
const C_DROP_23: u32 = 14;
const C_COLLECT: u32 = 15;
const C_SET_LAND: u32 = 16;
const C_NAV_GET: u32 = 17;
const C_NAV_DROP: u32 = 18;
const C_NAV_REMOVE: u32 = 19;
const C_SCOPE: u32 = 20;
const C_SCOPE_LEAVE: u32 = 21;
const C_SET_3D: u32 = 22;
const C_SET_BASE: u32 = 23;
const C_BASE_10: u32 = 24;
const C_APPLY: u32 = 25;
const C_SLOT_4C: u32 = 26;
const C_LEVELED: u32 = 27;
const C_REMOVE_ITEM: u32 = 28;
const C_POP: u32 = 29;
const C_LOADING: u32 = 30;
const C_FIND_FORM: u32 = 31;

/// The tags (`CELL`, `GRUP`, `REFR`, `ACHR`, `LAND`, `NAVM`), their globals, and the form types
/// the stand-ins give them.
const TAG_CELL: u32 = 0x4c4c_4543;
const TAG_GRUP: u32 = 0x5055_5247;
const TAG_REFR: u32 = 0x5246_4552;
const TAG_ACHR: u32 = 0x5248_4341;
const TAG_LAND: u32 = 0x444e_414c;
const TAG_NAVM: u32 = 0x4d56_414e;
const CELL_TAG_GLOBAL: u32 = 0x0118_72b4;
const GROUP_TAG_GLOBAL: u32 = 0x0118_7020;
const TYPE_CELL: u32 = 0x39;
const TYPE_REFR: u32 = 0x3a;
const TYPE_ACHR: u32 = 0x3b;
const TYPE_LAND: u32 = 0x42;
const TYPE_NAVM: u32 = 0x43;

/// The globals: the data handler, the cell it loads for, the game loader, the save object, the
/// loaded references, the player, the unit's two cell pointers.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const TEMP_DATA_CELL: u32 = 0x011c_3f30;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const CLEARED_CELL_POINTER: u32 = 0x011c_a080;
const TRACKED_CELL_POINTER: u32 = 0x011c_7a60;
const PAGES: [u32; 8] = [
    0x0118_7000,
    0x011c_3000,
    0x011c_7000,
    0x011c_9000,
    0x011c_a000,
    0x011d_d000,
    0x011d_e000,
    F_CONTROL,
];

/// Every object's size (filled with `0x6b`).
const OBJECT_SIZE: u32 = 0x140;
/// A file's fields: the record header (+0x240, its form id or group type at +0x24c), the form
/// type the stand-in answers, whether the thread gets no file, the offset and `FindForm` answers,
/// the script's cursor, length and records, the master flag and the master list.
const FILE_SIZE: u32 = 0x400;
const F_HEADER: u32 = 0x240;
const F_TYPE: u32 = 0x260;
const F_NO_THREAD: u32 = 0x2e0;
const F_OFFSET_OK: u32 = 0x2e4;
const F_FOUND: u32 = 0x2e8;
const F_CURSOR: u32 = 0x2f0;
const F_LENGTH: u32 = 0x2f4;
const F_RECORDS: u32 = 0x2f8;
const F_MASTER: u32 = 0x3e8;
const F_MASTERS: u32 = 0x3ec;
/// A form's id, its files (`GetFile(i)` for i < 3) and the file of any index.
const FORM_ID: u32 = 0xc;
const GF_FILES: u32 = 0x12c;
const GF_ANY: u32 = 0x13c;
/// The cell's flags, state, data, nav meshes, list, world space or offset; the words the stand-ins
/// answer: its count of files (its file list is +0x10, the count `+0xf0` past it), grid and land.
const CELL_FLAGS: u32 = 0x24;
const CELL_STATE: u32 = 0x26;
const CELL_DATA: u32 = 0x48;
const CELL_NAV_MESHES: u32 = 0x64;
const CELL_LIST: u32 = 0xac;
const CELL_WORLD_OR_OFFSET: u32 = 0xc0;
const CELL_FILE_COUNT: u32 = 0x100;
const CELL_X: u32 = 0x104;
const CELL_Y: u32 = 0x108;
const CELL_LAND: u32 = 0x10c;
/// A reference's flags, base form, extra list and the words its stand-ins answer.
const R_FLAGS: u32 = 8;
const R_BASE: u32 = 0x20;
const R_LIST: u32 = 0x44;
const R_IS_ACTOR: u32 = 0x104;
const R_PROCESS: u32 = 0x108;
const R_TEST: u32 = 0x10c;
const R_MOVED: u32 = 0x110;
const R_22C: u32 = 0x114;
const R_TIME_OK: u32 = 0x118;
/// The leveled creature's original base, in the extra list.
const L_ORIGINAL: u32 = 0x9c;
/// A base form's type, flags, actor base test and template answer.
const B_TYPE: u32 = 4;
const B_FLAGS: u32 = 0x48;
const B_ACTOR: u32 = 0x100;
const B_TEMPLATE: u32 = 0x104;
const ACTOR_BASE_DATA: u32 = 0x30;
/// The data handler's answer bits for its loads, and the loader's word and flag byte.
const H_ANSWERS: u32 = 0x10;
const H_CLEARING_DATA: u32 = 0x61d;
const LOADER_WORD: u32 = 0x244;
const LOADER_FLAG: u32 = 0x100;
const SAVE_FLAG: u32 = 4;
/// A nav mesh array's data and count.
const ARRAY_DATA: u32 = 4;
const ARRAY_COUNT: u32 = 8;

/// The `typed_call!`s into families these Diffs do not name: the game update family's cell lock,
/// interior test and grid, the forms family's files, lookup, tag and template, the draw and
/// dispatch families' save flag and setter, file list, flags word and count, the extra data
/// family's loader flag, nav mesh pointer and leveled creature, the AI family's process type and
/// save drop, the multibound family's nav meshes, the scene family's scope and the pathing family's
/// nav mesh removal. Each has its own test; here they run as their translations or stand-ins.
const BY_ADDRESS: &[u32] = &[
    0x0042_5fd0,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_1ac0,
    0x0054_1ae0,
    0x0048_4e60,
    0x0048_39c0,
    0x0048_6890,
    0x0047_cdb0,
    0x0047_ce10,
    0x0047_c850,
    0x0042_26e0,
    0x0045_34f0,
    0x0046_0140,
    0x008c_71b0,
    0x0062_0b80,
    0x0042_ce10,
    0x0042_fa40,
    0x0042_16f0,
    0x0042_1750,
    0x0093_1850,
    0x008d_0370,
    0x0070_ec90,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0069_bc50,
];

/// Read in place: the file's record, its form id and master list, the cell's list, a reference's
/// extra data list and a form's type.
const IN_PLACE: &[u32] = &[
    0x0046_2270,
    0x008d_8ac0,
    0x0046_4df0,
    0x0096_04f0,
    0x005d_43c0,
    0x0040_1170,
];

fn count(e: &mut Engine, k: u32) -> u32 {
    let at = F_CONTROL + 4 * k;
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
    n
}

fn counted<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, K);
    e.mem
        .set_u32(F_CONTROL + 0x80 + 4 * K, a.get(1).copied().unwrap_or(a[0]));
    Ret::default()
}

fn counts(e: &Engine, k: u32) -> u32 {
    e.mem.u32(F_CONTROL + 4 * k)
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// One record of a script: tag, size, flags or label, form id or group type, form type.
type Record = [u32; 5];

fn set_header(e: &mut Engine, file: u32, r: Record) {
    for (i, w) in (0u32..).zip(&r[..4]) {
        e.mem.set_u32(file + F_HEADER + 4 * i, *w);
    }
    e.mem.set_u32(file + F_TYPE, r[4]);
}

/// `TESFile::NextForm` and the group skip: the script's next record, or false at its end.
fn next_form<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, K);
    let file = a[0];
    let cursor = e.mem.u32(file + F_CURSOR);
    if cursor >= e.mem.u32(file + F_LENGTH) {
        return ret(0);
    }
    let at = e.mem.u32(file + F_RECORDS) + 20 * cursor;
    let r: Record = std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32));
    set_header(e, file, r);
    e.mem.set_u32(file + F_CURSOR, cursor + 1);
    ret(1)
}

fn tag_type(tag: u32) -> u32 {
    match tag {
        TAG_CELL => TYPE_CELL,
        TAG_REFR => TYPE_REFR,
        TAG_ACHR => TYPE_ACHR,
        TAG_LAND => TYPE_LAND,
        TAG_NAVM => TYPE_NAVM,
        _ => 0,
    }
}

/// A list's removal of the first node holding `*item`, from `node` on (`BSSimpleList`, the head
/// embedded: a removed head takes its next node's words).
fn remove_item(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, C_REMOVE_ITEM);
    let item = e.mem.u32(a[1]);
    let (mut previous, mut node) = (0, a[0]);
    while node != 0 {
        if e.mem.u32(node) == item {
            let next = e.mem.u32(node + 4);
            if previous != 0 {
                e.mem.set_u32(previous + 4, next);
            } else {
                pop_front(e, &[node]);
            }
            break;
        }
        previous = node;
        node = e.mem.u32(node + 4);
    }
    Ret::default()
}

fn pop_front(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, C_POP);
    let next = e.mem.u32(a[0] + 4);
    let (item, after) = if next == 0 {
        (0, 0)
    } else {
        (e.mem.u32(next), e.mem.u32(next + 4))
    };
    e.mem.set_u32(a[0], item);
    e.mem.set_u32(a[0] + 4, after);
    Ret::default()
}

fn stand_ins(e: &mut Engine) {
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(CELL_TAG_GLOBAL, TAG_CELL);
    e.mem.set_u32(GROUP_TAG_GLOBAL, TAG_GRUP);
    // `TESFile`.
    e.register(0x0047_2150, next_form::<C_NEXT>);
    e.register(0x0047_3660, next_form::<C_SKIP>);
    e.register(0x0047_2660, answer_of::<F_TYPE>);
    e.register(0x0047_1c20, |e, a| ret(e.mem.u32(a[0] + F_MASTER) & 1));
    e.register(0x0047_23a0, |e, a| {
        counted::<C_SET_OFFSET>(e, a);
        ret(e.mem.u32(a[0] + F_OFFSET_OK))
    });
    e.register(0x0047_34d0, |e, a| {
        counted::<C_FIND_FORM>(e, a);
        ret(e.mem.u32(a[0] + F_FOUND))
    });
    e.register(0x0047_39b0, |e, a| {
        ret(if a[0] == 0 || e.mem.u32(a[0] + F_NO_THREAD) != 0 {
            0
        } else {
            a[0]
        })
    });
    e.register(0x0058_54f0, counted::<C_FIND_CELL>);
    e.register(0x0047_3ff0, |_, a| ret(u32::from(a[0] & 0x10 == 0)));
    // The records the cell holds, and the types it holds under it.
    e.register(0x0055_4810, |e, a| {
        let tag = e.mem.u32(a[0]);
        ret(u32::from(matches!(
            tag,
            TAG_GRUP | TAG_REFR | TAG_ACHR | TAG_LAND
        )))
    });
    e.register(0x0055_48a0, |_, a| {
        ret(u32::from(matches!(a[0], TYPE_REFR | TYPE_ACHR | TYPE_LAND)))
    });
    e.register(0x0048_6890, |_, a| ret(tag_type(a[0])));
    e.register(0x0048_39c0, |_, a| {
        ret(if a[0] & 0x08 != 0 {
            0x0c00_0000 | a[0]
        } else {
            0
        })
    });
    e.register(0x0084_9cc0, |_, a| ret(u32::from(a[1] & 0x40 != 0)));
    e.register(0x0046_23f0, |e, a| {
        count(e, C_LOADING);
        let old = e.mem.u8(a[0] + LOADER_FLAG);
        e.mem.set_u8(a[0] + LOADER_FLAG, a[1] as u8);
        ret(u32::from(old))
    });
    e.register(0x0046_7bd0, |e, a| {
        let n = count(e, C_LOAD_FORM);
        e.mem.set_u32(F_CONTROL + 0x80 + 4 * C_LOAD_FORM, a[3]);
        ret((e.mem.u32(a[0] + H_ANSWERS) >> (n % 32)) & 1)
    });
    // The cell.
    e.register(0x0045_0fd0, |e, a| {
        ret(i32::from(e.mem.u8(a[0] + CELL_STATE) as i8) as u32)
    });
    e.register(0x005a_e380, |e, a| ret(e.mem.u32(a[0] + 0xf0)));
    e.register(0x0054_4c30, answer_of::<CELL_X>);
    e.register(0x0054_4c60, answer_of::<CELL_Y>);
    e.register(0x0054_1ac0, counted::<C_LOCK>);
    e.register(0x0054_1ae0, counted::<C_UNLOCK>);
    e.register(0x0048_4e60, |e, a| {
        ret(match a[1] {
            u32::MAX => e.mem.u32(a[0] + GF_ANY),
            i @ 0..=2 => e.mem.u32(a[0] + GF_FILES + 4 * i),
            _ => 0,
        })
    });
    e.register(0x0047_c850, |e, a| ret(e.mem.u32(a[0] + SAVE_FLAG) & 1));
    e.register(0x0045_34f0, counted::<C_SAVE_FLAG>);
    e.register(F_VT_FN + 0x88, counted::<C_SLOT_88>);
    // The unload.
    e.register(0x0055_76c0, counted::<C_BEFORE_UNLOAD>);
    // The data handler's test `GetRefPersists` asks first.
    e.register(0x0045_16b0, |_, _| ret(0));
    e.register(0x0090_5330, remove_item);
    e.register(0x0063_f7b0, pop_front);
    e.register(0x0052_70b0, counted::<C_LOADED_REMOVE>);
    e.register(F_VT_FN + 0x100, answer_of::<R_IS_ACTOR>);
    e.register(0x0093_1850, answer_of::<R_PROCESS>);
    e.register(0x0088_1d10, counted::<C_LEAVE_PROCESS>);
    e.register(0x008d_0370, counted::<C_SAVE_DROP>);
    e.register(0x0084_9730, |e, a| {
        let n = count(e, C_UNLOAD_FORM);
        e.mem.set_u32(UNLOAD_LOG + 4 * (n % 0x40), a[1]);
        Ret::default()
    });
    e.register(0x0084_a700, |e, a| {
        ret(e.mem.u32(a[1] + R_TEST) & u32::from(a[2] == 8))
    });
    e.register(0x0056_1ef0, answer_of::<R_MOVED>);
    e.register(0x0045_2440, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + B_FLAGS) & 0x4000_0000 != 0))
    });
    e.register(0x0055_8ba0, counted::<C_DROP_23>);
    e.register(0x0086_7f90, counted::<C_COLLECT>);
    e.register(0x0054_6fb0, answer_of::<CELL_LAND>);
    e.register(0x0054_70a0, counted::<C_SET_LAND>);
    e.register(0x0046_4f60, |e, a| {
        counted::<C_NAV_GET>(e, &[a[0], a[2]]);
        let data = e.mem.u32(a[0] + ARRAY_DATA);
        let item = e.mem.u32(data + 4 * a[2]);
        e.mem.set_u32(a[1], item);
        ret(a[1])
    });
    e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0042_fa40, |e, a| {
        let held = e.mem.u32(a[0]);
        counted::<C_NAV_DROP>(e, &[a[0], held]);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0069_bc50, |e, a| {
        counted::<C_NAV_REMOVE>(e, a);
        let data = e.mem.u32(a[0] + ARRAY_DATA);
        let n = e.mem.u32(a[0] + ARRAY_COUNT);
        for i in a[1]..n - 1 {
            let next = e.mem.u32(data + 4 * (i + 1));
            e.mem.set_u32(data + 4 * i, next);
        }
        e.mem.set_u32(a[0] + ARRAY_COUNT, n - 1);
        Ret::default()
    });
    e.register(0x0040_4eb0, |e, a| {
        counted::<C_SCOPE>(e, a);
        e.mem.set_u32(a[0], a[1] ^ a[4]);
        ret(a[0])
    });
    e.register(0x0040_4ee0, counted::<C_SCOPE_LEAVE>);
    // The leveled creatures' restore.
    e.register(0x0086_7e30, |e, _| ret(e.mem.u32(TIME_NOW)));
    e.register(F_VT_FN + 0xf8, answer_of::<B_ACTOR>);
    e.register(F_VT_FN + 0x10, counted::<C_BASE_10>);
    e.register(F_VT_FN + 0x22c, answer_of::<R_22C>);
    e.register(F_VT_FN + 0x1cc, counted::<C_SET_3D>);
    e.register(F_VT_FN + 0x4c, counted::<C_SLOT_4C>);
    e.register(0x0042_16f0, answer_of::<L_ORIGINAL>);
    e.register(0x0088_1c90, |e, a| {
        ret(e.mem.u32(a[0] + R_TIME_OK) & u32::from(a[1] == e.mem.u32(TIME_NOW)))
    });
    e.register(0x0057_5690, |e, a| {
        counted::<C_SET_BASE>(e, a);
        e.mem.set_u32(a[0] + R_BASE, a[1]);
        Ret::default()
    });
    e.register(0x0042_1750, counted::<C_LEVELED>);
    e.register(0x0047_cdb0, |e, a| {
        ret(e.mem.u32(a[0] - ACTOR_BASE_DATA + B_TEMPLATE) & 1)
    });
    e.register(0x0047_ce10, counted::<C_APPLY>);
}

/// A vtable whose slots are all stand-ins.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x300);
    for slot in (0..0x300).step_by(4) {
        e.mem.set_u32(vt + slot, F_VT_FN + slot);
    }
    vt
}

/// The game's objects every world has: the data handler, the game loader and the save object.
fn globals(e: &mut Engine, d: &mut Draw) {
    let handler = block(e, 0x700);
    e.mem
        .set_u32(handler + H_ANSWERS, d.next(0x1_0000) * 0x1_0001);
    // Not clearing its data (`bClearingData`, which `GetRefPersists` reads).
    e.mem.set_u8(handler + H_CLEARING_DATA, 0);
    e.set_global(DATA_HANDLER_POINTER, handler);
    e.set_global(TEMP_DATA_CELL, 0x6b6b_6b6bu32);
    let loader = block(e, 0x300);
    e.mem.set_u32(
        loader + LOADER_WORD,
        [0, 2, 0x6b6b_6b6b, 0x6b6b_6b69][d.next(4) as usize],
    );
    e.mem
        .set_u8(loader + LOADER_FLAG, [0, 1, 0x6b][d.next(3) as usize]);
    e.set_global(GAME_LOADER_POINTER, loader);
    let save = block(e, 0x10);
    e.mem.set_u32(save + SAVE_FLAG, d.next(2));
    e.set_global(SAVE_GAME_POINTER, save);
}

/// A cell (filled with `0x6b`, its list empty).
fn cell(e: &mut Engine, d: &mut Draw, seed: u32) -> u32 {
    let c = block(e, OBJECT_SIZE);
    let vt = vtable(e);
    e.mem.set_u32(c, vt);
    e.mem.set_u32(c + FORM_ID, 0x0100_4200 + seed);
    e.mem.set_u8(
        c + CELL_FLAGS,
        [0, 1, 0x6a, 0x6b, 0x10, 0x11][d.next(6) as usize],
    );
    e.mem
        .set_u8(c + CELL_STATE, [0, 1, 2, 3, 0xff, 0x80][d.next(6) as usize]);
    let data = block(e, 0x30);
    e.mem
        .set_u32(data + 0x28, [0, 0x0d00_0040][d.next(2) as usize]);
    e.mem.set_u32(c + CELL_DATA, data);
    e.mem.set_u32(
        c + CELL_WORLD_OR_OFFSET,
        [0, 0x0d00_0080, 0x6b6b_6b6b][d.next(3) as usize],
    );
    e.mem.set_u32(c + CELL_X, 0x0000_0010 + d.next(8));
    e.mem.set_u32(c + CELL_Y, 0xffff_fff0 - d.next(8));
    e.mem.set_u32(c + CELL_NAV_MESHES, 0);
    e.mem.set_u32(c + CELL_LIST, 0);
    e.mem.set_u32(c + CELL_LIST + 4, 0);
    c
}

/// The records a master file reads from its first on, for the cell `id`; `closed` ends it with a
/// record the cell does not hold.
fn script(d: &mut Draw, id: u32, closed: bool) -> Vec<Record> {
    let group = |size, label, kind| [TAG_GRUP, size, label, kind, 0];
    let mut s = Vec::new();
    let mut temp = true;
    match d.next(8) {
        0..=4 => {
            let own = if d.next(6) == 0 { id ^ 0x10 } else { id };
            s.push([TAG_CELL, 0x80, 0, own, TYPE_CELL]);
            match d.next(6) {
                0 => {
                    s.push([TAG_NAVM, 0x40, 0, 0x0100_0777, TYPE_NAVM]);
                    temp = false;
                }
                1 => s.push(group(0x200, id, 7)),
                _ => s.push(group(0x200, id, 6)),
            }
            match d.next(5) {
                0 => s.push([TAG_REFR, 0x30, 0, 0x0100_0888, TYPE_REFR]),
                1 | 2 => {
                    s.push(group(0x100, id, 8));
                    if d.next(5) == 0 {
                        s.push([TAG_NAVM, 0x40, 0, 0x0100_0999, TYPE_NAVM]);
                    } else {
                        s.push(group(0x300, id, 9));
                    }
                }
                _ => s.push(group(0x300, id, 9)),
            }
        }
        5 => s.push(group(0x300, id, 9)),
        6 => s.push(group(0x300, id, 8)),
        _ => s.push([TAG_REFR, 0x30, 0, 0x0100_0aaa, TYPE_REFR]),
    }
    if temp {
        if d.next(3) == 0 {
            s.push(group(0x300, id, 9));
        }
        for _ in 0..d.next(10) {
            let form_id = (0x0100_0000 + 0x100 * d.next(4)) | d.next(0x80);
            let flags = [0, 0x20, 0x6b6b_6b6b, 0x6b6b_6b4b][d.next(4) as usize];
            let size = 0x20 + d.next(0x40);
            s.push(match d.next(9) {
                0 => group(0x200, [id, id ^ 1][d.next(2) as usize], 9),
                1 => group(0x200, id, 10),
                2 => [TAG_LAND, size, flags, form_id, TYPE_LAND],
                3 | 4 => [TAG_ACHR, size, flags, form_id, TYPE_ACHR],
                _ => [TAG_REFR, size, flags, form_id, TYPE_REFR],
            });
        }
    }
    if closed || d.next(2) == 0 {
        s.push([TAG_NAVM, 0x40, 0, 0x0100_0bbb, TYPE_NAVM]);
    }
    // The children group's size: exactly the records after it up to one of them, one byte more,
    // or one less.
    if s.len() >= 2 && s[1][0] == TAG_GRUP {
        let rest = &s[2..];
        let k = d.next(rest.len() as u32 + 1) as usize;
        let sum: u32 = rest[..k]
            .iter()
            .map(|r| if r[0] == TAG_GRUP { 0x18 } else { r[1] + 0x18 })
            .sum();
        s[1][1] = (0x18 + sum).wrapping_add([0, 1, u32::MAX][d.next(3) as usize]);
    }
    s
}

/// A file: none, not a master, or a master standing at the first record of its script.
fn file(e: &mut Engine, d: &mut Draw, id: u32, closed: bool) -> u32 {
    let kind = d.next(6);
    if kind == 0 {
        return 0;
    }
    let f = block(e, FILE_SIZE);
    e.mem.set_u32(
        f + F_MASTER,
        if kind == 1 { 0x6b6b_6b6a } else { 0x6b6b_6b6b },
    );
    e.mem.set_u32(f + F_NO_THREAD, u32::from(d.next(6) == 0));
    let masters = if d.next(2) == 0 { 0x0a00_0001 } else { 0 };
    e.mem.set_u32(f + F_MASTERS, masters);
    e.mem.set_u32(f + F_MASTERS + 4, 0);
    e.mem.set_u32(f + F_OFFSET_OK, u32::from(d.next(3) != 0));
    e.mem.set_u32(f + F_FOUND, u32::from(d.next(3) != 0));
    let s = script(d, id, closed);
    set_header(e, f, s[0]);
    let records = e.mem.alloc(20 * s.len() as u32);
    for (i, r) in (0u32..).zip(&s) {
        for (j, w) in (0u32..).zip(r) {
            e.mem.set_u32(records + 20 * i + 4 * j, *w);
        }
    }
    e.mem.set_u32(f + F_RECORDS, records);
    e.mem.set_u32(f + F_CURSOR, 1);
    e.mem.set_u32(f + F_LENGTH, s.len() as u32);
    f
}

/// The file world of a seed: the cell and its three files.
struct FileWorld {
    cell: u32,
    files: [u32; 3],
}

fn file_world(e: &mut Engine, seed: u32, closed: bool) -> FileWorld {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x2545_f491) ^ 0x0055_0280);
    globals(e, &mut d);
    let c = cell(e, &mut d, seed);
    let id = e.mem.u32(c + FORM_ID);
    let files = [
        file(e, &mut d, id, closed),
        file(e, &mut d, id, closed),
        file(e, &mut d, id, closed),
    ];
    for (i, f) in (0u32..).zip(files) {
        e.mem.set_u32(c + GF_FILES + 4 * i, f);
    }
    e.mem.set_u32(c + CELL_FILE_COUNT, d.next(4));
    FileWorld { cell: c, files }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];
/// Which of the world's three files.
const FILE_PICKS: &[u32] = &[0, 1, 2];
/// Which record after the children group's header the key names (with another top byte), or none.
const KEY_PICKS: &[u32] = &[0, 1, 2, 3, 6, 0x40];

/// What every Diff of the module names and leaves to stand-ins.
trait FileCase {
    fn file_case(self) -> Diff;
    /// `(cell, file)` over the seeds and the world's files.
    fn on_cell_and_file(self) -> Diff;
    /// `(file)` over the seeds and the world's files, the scripts closed.
    fn on_closed_file(self) -> Diff;
}

impl FileCase for Diff {
    fn file_case(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
    }

    fn on_cell_and_file(self) -> Diff {
        self.file_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(FILE_PICKS)])
            .max_cases(SEEDS.len() * FILE_PICKS.len())
            .setup(|e, case| {
                let w = file_world(e, case.word(0), false);
                vec![w.cell, w.files[case.word(1) as usize]]
            })
    }

    fn on_closed_file(self) -> Diff {
        self.file_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(FILE_PICKS)])
            .max_cases(SEEDS.len() * FILE_PICKS.len())
            .setup(|e, case| {
                let w = file_world(e, case.word(0), true);
                vec![w.files[case.word(1) as usize]]
            })
    }
}

#[test]
fn find_in_master_file() {
    Diff::new(entry!(
        0x0055_0280,
        cell_file::find_in_master_file(u32, u32) -> bool
    ))
    .on_cell_and_file()
    .run()
    .assert_same();
}

#[test]
fn load_all_temp_data() {
    Diff::new(entry!(0x0055_0340, cell_file::load_all_temp_data(u32) -> bool))
        .file_case()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![file_world(e, case.word(0), false).cell])
        .run()
        .assert_same();
}

#[test]
fn file_count() {
    Diff::new(entry!(0x0055_04e0, cell_file::file_count(u32) -> i32))
        .file_case()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![file_world(e, case.word(0), false).cell])
        .run()
        .assert_same();
}

#[test]
fn load_temp_data_from_file() {
    Diff::new(entry!(
        0x0055_0500,
        cell_file::load_temp_data_from_file(u32, u32) -> bool
    ))
    .on_cell_and_file()
    .run()
    .assert_same();
}

#[test]
fn set_loading_temp_data() {
    Diff::new(entry!(
        0x0055_0890,
        cell_file::set_loading_temp_data(u32, u8)
    ))
    .file_case()
    .inputs(&[Input::Of(&[0, 1, 0x80, 0x1ff])])
    .setup(|e, case| vec![block(e, 0x700), case.word(0)])
    .run()
    .assert_same();
}

/// `(file, key)`: the key the form id of a record of the group (another top byte), or one no
/// record has.
#[test]
fn group_holds_form_id() {
    Diff::new(entry!(
        0x0055_0e10,
        cell_file::group_holds_form_id(u32, u32) -> bool
    ))
    .file_case()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(FILE_PICKS),
        Input::Of(KEY_PICKS),
    ])
    .max_cases(SEEDS.len() * FILE_PICKS.len() * KEY_PICKS.len())
    .setup(|e, case| {
        let w = file_world(e, case.word(0), false);
        let f = w.files[case.word(1) as usize];
        vec![f, key_of(e, f, case.word(2))]
    })
    .run()
    .assert_same();
}

/// The form id of the `k`th record after the children group's header with its top byte changed,
/// or a form id no record has.
fn key_of(e: &Engine, file: u32, k: u32) -> u32 {
    if file == 0 {
        return 0x00ab_cdef;
    }
    let at = 2 + k;
    if at >= e.mem.u32(file + F_LENGTH) {
        return 0x0a7f_fff0;
    }
    let records = e.mem.u32(file + F_RECORDS);
    e.mem.u32(records + 20 * at + 12) ^ 0x0a00_0000
}

#[test]
fn find_land_data_in_file() {
    Diff::new(entry!(
        0x0055_0f60,
        cell_file::find_land_data_in_file(u32) -> bool
    ))
    .on_closed_file()
    .run()
    .assert_same();
}

/// `(cell)`: none, each of the two cells the unit's pointers hold, or another.
#[test]
fn forget_cell() {
    let picks: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0055_10b0, cell_file::forget_cell(u32)))
        .file_case()
        .inputs(&[Input::Of(picks), Input::Of(&[0, 1, 2, 3])])
        .max_cases(16)
        .setup(|e, case| {
            stand_ins(e);
            let cells = [0, 0x0d00_1000, 0x0d00_2000, 0x0d00_3000];
            // Which cells the two pointers hold: both the same, each its own, or neither.
            let (cleared, tracked) = [(1, 1), (1, 2), (2, 1), (3, 3)][case.word(1) as usize];
            e.set_global(CLEARED_CELL_POINTER, cells[cleared]);
            e.set_global(TRACKED_CELL_POINTER, cells[tracked]);
            vec![cells[case.word(0) as usize]]
        })
        .run()
        .assert_same();
}

/// `f` on a file world of a seed, on the translation: its answer's low byte, the engine and the
/// world.
fn file_run(
    seed: u32,
    closed: bool,
    f: impl Fn(&mut Engine, &FileWorld) -> u32,
) -> (u32, Engine, FileWorld) {
    let mut e = Engine::new_untyped_for_test();
    let w = file_world(&mut e, seed, closed);
    let answer = f(&mut e, &w) & 0xff;
    (answer, e, w)
}

/// The seeds reach each exit of the temp data's load from one file, and its loop runs with loads
/// that fail and succeed, ending both when the file runs out and at a record the cell does not
/// hold; `LoadAllTempData` runs with no files and with two master files positioned, loads all and
/// fails.
#[test]
fn the_file_seeds_reach_every_branch() {
    let (mut loaded, mut failed, mut ran_out, mut stopped, mut loads) = (0, 0, 0, 0, 0);
    let (mut all, mut not_all, mut none, mut many) = (0, 0, 0, 0);
    for &seed in SEEDS {
        for k in 0..3 {
            let (answer, e, w) = file_run(seed, false, |e, w| {
                e.call(0x0055_0500, &args![w.cell, w.files[k]]).u32()
            });
            let f = w.files[k];
            if f == 0 || e.mem.u32(f + F_MASTER) & 1 == 0 {
                continue;
            }
            if counts(&e, C_LOADING) == 2 {
                loads += counts(&e, C_LOAD_FORM);
                loaded += u32::from(answer == 1);
                failed += u32::from(answer == 0);
                let at_end = e.mem.u32(f + F_CURSOR) >= e.mem.u32(f + F_LENGTH);
                ran_out += u32::from(at_end && e.mem.u32(f + F_HEADER) != TAG_NAVM);
                stopped += u32::from(e.mem.u32(f + F_HEADER) == TAG_NAVM);
            }
        }
        let (answer, e, w) = file_run(seed, false, |e, w| {
            e.call(0x0055_0340, &args![w.cell]).u32()
        });
        let files = e.mem.u32(w.cell + CELL_FILE_COUNT);
        none += u32::from(files == 0);
        let positioned = counts(&e, C_SET_OFFSET) + counts(&e, C_FIND_FORM);
        many += u32::from(files >= 2 && positioned >= 2);
        all += u32::from(answer == 1 && counts(&e, C_SLOT_88) == 1);
        not_all += u32::from(answer == 0);
    }
    assert!(
        loaded > 0 && failed > 0 && loads > 0,
        "loaded {loaded}, failed {failed}, loads {loads}"
    );
    assert!(
        ran_out > 0 && stopped > 0,
        "ran out {ran_out}, stopped {stopped}"
    );
    assert!(
        all > 0 && not_all > 0 && none > 0 && many > 0,
        "all {all}, not all {not_all}, no files {none}, two positioned {many}"
    );
}

/// The group search finds a key, misses one at the group's size (records left in the file) and
/// misses one when the file runs out; the land's search finds land and misses it after reading
/// forms.
#[test]
fn the_group_seeds_reach_every_branch() {
    let (mut found, mut at_size, mut ran_out) = (0, 0, 0);
    let (mut land, mut no_land) = (0, 0);
    for &seed in SEEDS {
        for k in 0..3 {
            for &pick in KEY_PICKS {
                let (answer, e, w) = file_run(seed, false, |e, w| {
                    let f = w.files[k];
                    let key = key_of(e, f, pick);
                    e.call(0x0055_0e10, &args![f, key]).u32()
                });
                if counts(&e, C_NEXT) < 2 {
                    continue;
                }
                let f = w.files[k];
                let left = e.mem.u32(f + F_CURSOR) < e.mem.u32(f + F_LENGTH);
                found += u32::from(answer == 1);
                at_size += u32::from(answer == 0 && left);
                ran_out += u32::from(answer == 0 && !left);
            }
            let (answer, e, _) = file_run(seed, true, |e, w| {
                e.call(0x0055_0f60, &args![w.files[k]]).u32()
            });
            if counts(&e, C_NEXT) >= 4 {
                land += u32::from(answer == 1);
                no_land += u32::from(answer == 0);
            }
        }
    }
    assert!(
        found > 0 && at_size > 0 && ran_out > 0,
        "found {found}, at the size {at_size}, ran out {ran_out}"
    );
    assert!(land > 0 && no_land > 0, "land {land}, none {no_land}");
}

/// A base form from the draw: an actor's or type 0x23, its flag `0x40000000` or not.
fn base(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let b = block(e, OBJECT_SIZE);
    e.mem.set_u32(b, vt);
    e.mem
        .set_u8(b + B_TYPE, [0x23, 0x2a, 0x2b, 0x23][d.next(4) as usize]);
    e.mem.set_u32(
        b + B_FLAGS,
        [0x4000_0000, 0, 0x6b6b_6b6b, 0x2b6b_6b6b][d.next(4) as usize],
    );
    e.mem.set_u32(b + B_ACTOR, u32::from(d.next(4) != 0));
    e.mem.set_u32(b + B_TEMPLATE, d.next(2));
    b
}

/// The reference world of a seed: the cell, its references, land and nav meshes.
fn ref_world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x0055_08b0);
    globals(e, &mut d);
    e.mem.set_u32(TIME_NOW, 0x0e00_0000 + d.next(0x100));
    e.set_global(LOADED_REFERENCES, 0x0e10_0000u32);
    let c = cell(e, &mut d, seed);
    let vt = vtable(e);
    let files = [0, block(e, FILE_SIZE), block(e, FILE_SIZE)];
    e.mem.set_u32(files[1] + F_MASTER, 0x6b6b_6b6b);
    e.mem.set_u32(files[2] + F_MASTER, 0x6b6b_6b6a);
    let bases = [
        base(e, &mut d, vt),
        base(e, &mut d, vt),
        base(e, &mut d, vt),
    ];
    let n = d.next(7);
    let mut node = c + CELL_LIST;
    let mut player = 0x0e20_0000;
    for i in 0..n {
        let r = block(e, OBJECT_SIZE);
        e.mem.set_u32(r, vt);
        e.mem.set_u32(
            r + R_FLAGS,
            [0, 0x20, 0x6b6b_6b6b, 0x6b6b_6b4b][d.next(4) as usize],
        );
        let own = bases[d.next(3) as usize];
        e.mem.set_u32(r + R_BASE, own);
        e.mem.set_u32(r + GF_ANY, files[d.next(3) as usize]);
        // Persistent by its form flag `0x400` (`GetRefPersists` reads it after the file's master).
        if d.next(4) == 0 {
            let flags = e.mem.u32(r + R_FLAGS);
            e.mem.set_u32(r + R_FLAGS, flags | 0x400);
        }
        e.mem.set_u32(r + R_IS_ACTOR, d.next(2));
        e.mem.set_u32(r + R_PROCESS, [0, 1, 3][d.next(3) as usize]);
        e.mem.set_u32(r + R_TEST, d.next(2));
        e.mem.set_u32(r + R_MOVED, d.next(2));
        e.mem.set_u32(r + R_22C, u32::from(d.next(4) == 0));
        e.mem.set_u32(r + R_TIME_OK, u32::from(d.next(4) != 0));
        let original = match d.next(4) {
            0 => 0,
            1 => own,
            k => bases[(k as usize + 1) % 3],
        };
        e.mem.set_u32(r + R_LIST + L_ORIGINAL, original);
        if d.next(5) == 0 {
            player = r;
        }
        e.mem.set_u32(node, r);
        e.mem.set_u32(node + 4, 0);
        if i + 1 < n {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    e.set_global(PLAYER_POINTER, player);
    let land = if d.next(4) == 0 {
        0
    } else {
        let l = block(e, OBJECT_SIZE);
        e.mem.set_u32(l + GF_ANY, files[d.next(3) as usize]);
        l
    };
    e.mem.set_u32(c + CELL_LAND, land);
    if d.next(4) != 0 {
        let array = block(e, 0x10);
        let n = d.next(5);
        let data = block(e, 4 * n.max(1));
        for i in 0..n {
            let nav_mesh = block(e, OBJECT_SIZE);
            e.mem.set_u32(nav_mesh + GF_ANY, files[d.next(3) as usize]);
            e.mem.set_u32(data + 4 * i, nav_mesh);
        }
        e.mem.set_u32(array + ARRAY_DATA, data);
        e.mem.set_u32(array + ARRAY_COUNT, n);
        e.mem.set_u32(c + CELL_NAV_MESHES, array);
    }
    c
}

const REF_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73,
    74, 75, 76, 77, 78, 79,
];

#[test]
fn unload_temp_data() {
    Diff::new(entry!(0x0055_08b0, cell_file::unload_temp_data(u32)))
        .file_case()
        .inputs(&[Input::Of(REF_SEEDS)])
        .setup(|e, case| vec![ref_world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn restore_leveled_bases() {
    Diff::new(entry!(
        0x0055_0c60,
        cell_file::restore_leveled_bases(u32, u32)
    ))
    .file_case()
    .inputs(&[Input::Of(REF_SEEDS), Input::Of(&[0, 0x6b6b_6b6b])])
    .max_cases(REF_SEEDS.len() * 2)
    .setup(|e, case| vec![ref_world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

/// The unload's walk keeps and removes references at the list's head and after a kept one, leaves
/// actors' processes, keeps a moved reference from the collector, hands type 0x23 on, collects;
/// its land goes and stays; its nav meshes are removed and kept. The restore sets bases, runs the
/// old base's slot 0x10 and the template, and a failed time check skips a reference.
#[test]
fn the_reference_seeds_reach_every_branch() {
    let steps = [
        C_POP,
        C_REMOVE_ITEM,
        C_LEAVE_PROCESS,
        C_DROP_23,
        C_COLLECT,
        C_SET_LAND,
        C_NAV_REMOVE,
        C_NAV_DROP,
        C_SCOPE,
    ];
    let mut reached = [0u32; 9];
    let (mut kept_nav, mut moved, mut kept_land) = (0, 0, 0);
    let (mut restored, mut applied, mut base_10, mut skipped) = (0, 0, 0, 0);
    for &seed in REF_SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let c = ref_world(&mut e, seed);
        let land = e.mem.u32(c + CELL_LAND);
        let navs = e.mem.u32(c + CELL_NAV_MESHES);
        let n_navs = if navs == 0 {
            0
        } else {
            e.mem.u32(navs + ARRAY_COUNT)
        };
        e.call(0x0055_08b0, &args![c]);
        for (n, k) in reached.iter_mut().zip(steps) {
            *n += counts(&e, k);
        }
        if navs != 0 {
            kept_nav += u32::from(e.mem.u32(navs + ARRAY_COUNT) > 0);
            assert_eq!(
                counts(&e, C_NAV_REMOVE) + e.mem.u32(navs + ARRAY_COUNT),
                n_navs
            );
        }
        kept_land += u32::from(land != 0 && counts(&e, C_SET_LAND) == 0);
        let unloaded = counts(&e, C_LOADED_REMOVE);
        moved += u32::from(counts(&e, C_COLLECT) < unloaded);

        let mut e = Engine::new_untyped_for_test();
        let c = ref_world(&mut e, seed);
        e.call(0x0055_0c60, &args![c, 0u32]);
        restored += counts(&e, C_SET_BASE);
        applied += counts(&e, C_APPLY);
        base_10 += counts(&e, C_BASE_10);
        // A reference whose bases differ and whose time check fails keeps its base.
        let mut node = c + CELL_LIST;
        while node != 0 && e.mem.u32(node) != 0 {
            let r = e.mem.u32(node);
            let original = e.mem.u32(r + R_LIST + L_ORIGINAL);
            let base = e.mem.u32(r + R_BASE);
            skipped += u32::from(
                original != 0
                    && original != base
                    && e.mem.u32(base + B_ACTOR) != 0
                    && e.mem.u32(r + R_FLAGS) & 0x20 == 0
                    && e.mem.u32(r + R_22C) == 0,
            );
            node = e.mem.u32(node + 4);
        }
    }
    for (n, k) in reached.iter().zip(steps) {
        assert!(*n > 0, "no seed reaches step {k}: {reached:?}");
    }
    assert!(
        kept_nav > 0 && moved > 0 && kept_land > 0,
        "nav meshes kept {kept_nav}, moved {moved}, land kept {kept_land}"
    );
    assert!(
        restored > 0 && applied > 0 && base_10 > 0 && skipped > 0,
        "restored {restored}, applied {applied}, slot 0x10 {base_10}, skipped {skipped}"
    );
}
