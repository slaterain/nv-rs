//! The differential tests of the save family's `BGSSaveLoadGame` functions
//! (`engine_typed::save::game`) against their translations in
//! `engine-fallout-misc/src/units/fallout_misc/bgssaveloadgame.rs`.
//!
//! The world: the globals the object reads, stand-in callees that log and answer from their
//! object, and real map objects (a vtable, a bucket array and item chains) where the code walks
//! one.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save;

const LOG: u32 = 0x0300_0000;
const OPS: u32 = 0x0300_4000;
/// Vtable slots the stand-ins live at.
const VT: u32 = 0x00ff_2000;

const DATA_HANDLER: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const MANAGER: u32 = 0x011d_e134;
const PLAYER: u32 = 0x011d_ea3c;
const WORLD: u32 = 0x011d_ea10;
const IO_MANAGER: u32 = 0x0120_2d98;
const MENU_OBJECT: u32 = 0x011d_aac0;
const CALENDAR: u32 = 0x011d_e7b8;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The pages and globals every case has.
fn world(e: &mut Engine) {
    e.map(LOG, 0x1000);
    e.map(OPS, 0x4000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_a000, 0x1000);
    e.map(0x011d_d000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x011a_2000, 0x2000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0107_f000, 0x1000);
    e.mem.set_u32(LOG, 0);
    e.mem.set_u32(DATA_HANDLER, OPS + 0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, OPS + 0x200);
    e.mem.set_u32(MANAGER, OPS + 0x300);
    e.mem.set_u32(PLAYER, OPS + 0x400);
    e.mem.set_u32(WORLD, OPS + 0x500);
    e.mem.set_u32(IO_MANAGER, OPS + 0x600);
    e.mem.set_u32(MENU_OBJECT, 0);
    e.mem.set_u32(CALENDAR, OPS + 0x700);
}

/// The answer a stand-in reads when it answers from memory.
const ANSWER: u32 = OPS + 0x1000;

fn ret_zero(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(0)
}

fn ret_answer(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWER))
}

fn answer_0x40(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(0x40)
}

fn allocate_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0].max(4)))
}

fn memory_set(e: &mut Engine, a: &[u32]) -> Ret {
    let byte = u8::try_from(a[1] & 0xff).unwrap();
    for i in 0..a[2] {
        e.mem.set_u8(a[0].wrapping_add(i), byte);
    }
    ret(a[0])
}

fn recording(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(OPS) & 1)
}

fn form_flag_4000(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(8)) & 0x4000)
}

fn has_flags(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(a[2] & 1)
}

fn entry_for(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(if a[1] % 2 == 0 { OPS + 0xd00 } else { 0 })
}

fn lookup_even(e: &mut Engine, a: &[u32]) -> Ret {
    let found = a[1] % 2 == 0;
    if found {
        e.mem.set_u32(a[2], a[1] ^ 0x99);
    }
    ret(u32::from(found))
}

fn hash_mod_7(_e: &mut Engine, a: &[u32]) -> Ret {
    // The first word is `this`; the key follows it.
    ret(a[1] % 7)
}

fn keys_equal(_e: &mut Engine, a: &[u32]) -> Ret {
    // The first word is `this`: the two keys follow it.
    ret(u32::from(a[1] == a[3] && a[2] == a[4]))
}

/// The form the test put in [`FORM_SLOT`], for a lookup stand-in.
const FORM_SLOT: u32 = OPS + 0x1004;

fn lookup_form_by_key(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(FORM_SLOT))
}

fn form_type(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(4)))
}

fn object_slot_f0(e: &mut Engine, _a: &[u32]) -> Ret {
    let o = e.mem.u32(LOG + 0x100);
    ret(e.mem.u32(o + 0x300 + 0xf0) & 1)
}

fn object_slot_224(e: &mut Engine, _a: &[u32]) -> Ret {
    let o = e.mem.u32(LOG + 0x100);
    ret(e.mem.u32(o + 0x300 + 0x224) & 1)
}

fn object_slot_324(e: &mut Engine, _a: &[u32]) -> Ret {
    let o = e.mem.u32(LOG + 0x100);
    ret(e.mem.u32(o + 0x300 + 0x324) & 1)
}

// ---- The map classes ------------------------------------------------------

#[test]
fn game_0084b450() {
    Diff::new(entry!(0x0084b450, save::game::fn_0084b450(Ptr) -> u8))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let block = e.mem.alloc(0x20);
            e.mem.set_u8(block + 1, 0x5a);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, block);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b470() {
    Diff::new(entry!(0x0084b470, save::game::fn_0084b470(Ptr, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_5430, ret_zero);
            let this = e.mem.alloc(0x40);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b490() {
    Diff::new(entry!(0x0084b490, save::game::fn_0084b490(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            // The references map at +0x10 is embedded: its vtable slots are stand-ins, so the
            // lookup finds nothing.
            let this = e.mem.alloc(0x40);
            let map = this + 0x10;
            let vtable = e.mem.alloc(0x20);
            e.register(VT + 4, hash_mod_7);
            e.register(VT + 8, keys_equal);
            for slot in (0..0x20).step_by(4) {
                e.mem.set_u32(vtable + slot, VT + slot);
            }
            e.mem.set_u32(map, vtable);
            e.mem.set_u32(map + 4, 7);
            let buckets = e.mem.alloc(7 * 4);
            e.mem.set_u32(map + 8, buckets);
            vec![this, c.word(0), c.word(0) ^ 0x55]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b4b0() {
    Diff::new(entry!(0x0084b4b0, save::game::fn_0084b4b0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00aa_1070, allocate_bytes);
            e.register(0x0040_3d30, memory_set);
            let this = e.mem.alloc(0x40);
            vec![this, (c.word(0) & 7) + 1]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b4e0() {
    Diff::new(entry!(0x0084b4e0, save::game::fn_0084b4e0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00aa_1070, allocate_bytes);
            e.register(0x0040_3d30, memory_set);
            let this = e.mem.alloc(0x40);
            vec![this, (c.word(0) & 7) + 1]
        })
        .run()
        .assert_same();
}

/// A queue object with a vtable whose slots 4 (hash) and 8 (compare) are stand-ins, and a
/// bucket array holding one item of key `key`.
fn queue_with_item(e: &mut Engine, key: (u32, u32), value: u32) -> u32 {
    let vtable = e.mem.alloc(0x20);
    e.register(VT + 4, hash_mod_7);
    e.register(VT + 8, keys_equal);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(vtable + slot, VT + slot);
    }
    let buckets = e.mem.alloc(7 * 4);
    let item = e.mem.alloc(0x18);
    e.mem.set_u32(item + 8, key.0);
    e.mem.set_u32(item + 0xc, key.1);
    e.mem.set_u32(item + 0x10, value);
    e.mem.set_u32(buckets + (key.0 % 7) * 4, item);
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 4, 7);
    e.mem.set_u32(this + 8, buckets);
    e.mem.set_u32(this + 0xc, 1);
    this
}

/// A `NiTMap<unsigned int, unsigned int>` object with the word map's real vtable and 7 empty
/// buckets.
fn word_map(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x20);
    for (slot, target) in [
        (0u32, 0x006e_20b0u32),
        (4, 0x006c_6a60),
        (8, 0x006b_81d0),
        (0xc, 0x0086_3840),
        (0x14, 0x0084_4a70),
        (0x18, 0x0085_3240),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 4, 7);
    let buckets = e.mem.alloc(7 * 4);
    e.mem.set_u32(this + 8, buckets);
    e.mem.set_u32(this + 0xc, 0);
    this
}

#[test]
fn game_0084b8b0() {
    Diff::new(entry!(0x0084b8b0, save::game::fn_0084b8b0(Ptr, u32, u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let key = c.word(0) % 9;
            let this = queue_with_item(e, (key, key ^ 3), 0x1234);
            let out = e.mem.alloc(4);
            vec![this, key, key ^ 3, out]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b990() {
    Diff::new(entry!(
        0x0084b990,
        save::game::fn_0084b990(Ptr, u32, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x10);
        let item = e.mem.alloc(0x18);
        let w = c.word(0);
        vec![this, item, w, w ^ 0x100, w.wrapping_add(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084b6c0() {
    Diff::new(entry!(0x0084b6c0, save::game::fn_0084b6c0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x0084_b720, ret_zero);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b650() {
    Diff::new(entry!(0x0084b650, save::game::fn_0084b650(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00aa_1070, allocate_bytes);
            e.register(0x0040_3d30, memory_set);
            let this = e.mem.alloc(0x40);
            vec![this, (c.word(0) & 7) + 1]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b750() {
    Diff::new(entry!(0x0084b750, save::game::fn_0084b750(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x00aa_1070, allocate_bytes);
            e.register(0x0040_3d30, memory_set);
            let this = e.mem.alloc(0x40);
            vec![this, (c.word(0) & 7) + 1]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b9c0() {
    Diff::new(entry!(0x0084b9c0, save::game::fn_0084b9c0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x00aa_10f0, ret_zero);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, OPS + 0x800);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084ba20() {
    Diff::new(entry!(0x0084ba20, save::game::fn_0084ba20(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x00aa_10f0, ret_zero);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, OPS + 0x800);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084bb30() {
    Diff::new(entry!(0x0084bb30, save::game::fn_0084bb30(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084ba50() {
    Diff::new(entry!(0x0084ba50, save::game::fn_0084ba50(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084ba70() {
    Diff::new(entry!(0x0084ba70, save::game::fn_0084ba70(Ptr, u32)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x20);
            let item = e.mem.alloc(0x18);
            e.register(0x006b_8310, ret_zero);
            vec![this, item]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084baa0() {
    Diff::new(entry!(0x0084baa0, save::game::fn_0084baa0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x40);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084bad0() {
    Diff::new(entry!(0x0084bad0, save::game::fn_0084bad0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_b720, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084bb00() {
    Diff::new(entry!(0x0084bb00, save::game::fn_0084bb00(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x00aa_10f0, ret_zero);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, OPS + 0x800);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b510() {
    Diff::new(entry!(0x0084b510, save::game::fn_0084b510(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x0084_b720, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b540() {
    Diff::new(entry!(0x0084b540, save::game::fn_0084b540(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            e.register(0x00aa_10f0, ret_zero);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, OPS + 0x800);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b570() {
    Diff::new(entry!(0x0084b570, save::game::fn_0084b570(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x006b_3eb0, ret_zero);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084b5a0() {
    Diff::new(entry!(0x0084b5a0, save::game::fn_0084b5a0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_54f0, ret_zero);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084bc20() {
    Diff::new(entry!(0x0084bc20, save::game::fn_0084bc20(u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0086_43b0, ret_zero);
            e.register(0x0084_5d20, ret_zero);
            e.register(0x0086_4740, ret_zero);
            e.register(0x0084_be40, ret_zero);
            e.register(0x0086_46f0, ret_zero);
            vec![OPS + 0x900, c.word(0) % 3]
        })
        .run()
        .assert_same();
}

// ---- The flags and small accessors ---------------------------------------

#[test]
fn game_00847570() {
    Diff::new(entry!(0x00847570, save::game::bgssaveloadgame_get_current_minor_version(Ptr) -> u8))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x250);
            e.mem.set_u8(this + 0x248, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848ca0() {
    Diff::new(entry!(0x00848ca0, save::game::fn_00848ca0(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x244, 0x55);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848cf0() {
    Diff::new(entry!(0x00848cf0, save::game::fn_00848cf0(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x244, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848d10() {
    Diff::new(entry!(0x00848d10, save::game::fn_00848d10()))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_bfb0, ret_zero);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848d30() {
    Diff::new(entry!(0x00848d30, save::game::fn_00848d30()))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_c110, ret_zero);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848d50() {
    Diff::new(entry!(
        0x00848d50,
        save::game::bgsloadgamebuffer_delete_buffer(Ptr)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, 0x20);
        e.mem.set_u32(this + 0xc, 0x10);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn game_00848d90() {
    Diff::new(entry!(0x00848d90, save::game::fn_00848d90(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, 0x55);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848dd0() {
    Diff::new(entry!(0x00848dd0, save::game::fn_00848dd0(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848df0() {
    Diff::new(entry!(0x00848df0, save::game::fn_00848df0(Ptr, u8)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x630);
            e.mem.set_u8(this + 0x621, 0x11);
            vec![this, c.word(0) & 0xff]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848e10() {
    Diff::new(entry!(0x00848e10, save::game::fn_00848e10(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0047_0470, ret_zero);
            let player = e.mem.alloc(0xe00);
            e.mem.set_u32(player + 0xd68, 0x1234);
            vec![player]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848e40() {
    Diff::new(entry!(0x00848e40, save::game::fn_00848e40(u8)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(MENU_OBJECT, OPS + 0x900);
            e.register(0x0075_f6f0, |e, a| {
                log(e, 0x75f6f0, a[0]);
                log(e, 0x75f6f1, a[1]);
                log(e, 0x75f6f2, a[2]);
                ret(0)
            });
            vec![c.word(0) & 0xff]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849220() {
    Diff::new(entry!(0x00849220, save::game::fn_00849220(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let buffer = e.mem.alloc(0x30);
            e.mem.set_u8(buffer, c.word(0) as u8);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, buffer);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849240() {
    Diff::new(entry!(0x00849240, save::game::fn_00849240(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, 0x55);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849280() {
    Diff::new(entry!(0x00849280, save::game::fn_00849280(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849540() {
    Diff::new(entry!(0x00849540, save::game::fn_00849540(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x244, 0x55);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849590() {
    Diff::new(entry!(0x00849590, save::game::fn_00849590(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_008495b0() {
    Diff::new(entry!(0x008495b0, save::game::fn_008495b0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x80);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849a50() {
    Diff::new(entry!(0x00849a50, save::game::fn_00849a50(Ptr, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            // The word map's own vtable and a bucket array, so SetAt walks an empty chain.
            let vtable = e.mem.alloc(0x20);
            for (slot, target) in [
                (0u32, 0x006e_20b0u32),
                (4, 0x006c_6a60),
                (8, 0x006b_81d0),
                (0xc, 0x0086_3840),
                (0x14, 0x0084_4a70),
                (0x18, 0x0085_3240),
            ] {
                e.mem.set_u32(vtable + slot, target);
            }
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 4, 7);
            let buckets = e.mem.alloc(7 * 4);
            e.mem.set_u32(this + 8, buckets);
            e.mem.set_u32(this + 0xc, 0);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849a70() {
    Diff::new(entry!(0x00849a70, save::game::fn_00849a70(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0085_2950, ret_zero);
            let this = e.mem.alloc(0x40);
            vec![this, c.word(0), c.word(0) ^ 0x11]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849c00() {
    Diff::new(entry!(0x00849c00, save::game::fn_00849c00(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(4), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849c80() {
    Diff::new(entry!(0x00849c80, save::game::fn_00849c80(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_3bb0, answer_0x40);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849ca0() {
    Diff::new(entry!(0x00849ca0, save::game::fn_00849ca0(Ptr, u32) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_3330, ret_answer);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849cc0() {
    Diff::new(entry!(0x00849cc0, save::game::fn_00849cc0(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            // The map lookup: found when the key is even.
            e.register(0x0085_3130, lookup_even);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x10, OPS + 0xb00);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849ce0() {
    Diff::new(entry!(0x00849ce0, save::game::fn_00849ce0(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0085_3130, lookup_even);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00849a90() {
    Diff::new(entry!(0x00849a90, save::game::fn_00849a90(Ptr, Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let flags = c.word(0);
            let form = e.mem.alloc(0x340);
            e.mem.set_u32(form + 8, flags);
            // A vtable whose slots answer from the object's own words.
            let vtable = e.mem.alloc(0x340);
            e.mem.set_u32(vtable + 0xf0, VT + 0xf0);
            e.register(VT + 0xf0, object_slot_f0);
            e.mem.set_u32(vtable + 0x224, VT + 0x224);
            e.register(VT + 0x224, object_slot_224);
            e.mem.set_u32(vtable + 0x324, VT + 0x324);
            e.register(VT + 0x324, object_slot_324);
            e.mem.set_u32(form, vtable);
            e.mem.set_u32(LOG + 0x100, form);
            let this = e.mem.alloc(0x250);
            vec![this, form]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a360() {
    Diff::new(entry!(0x0084a360, save::game::fn_0084a360(Ptr, bool)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, 0x55);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a740() {
    Diff::new(entry!(0x0084a740, save::game::fn_0084a740(Ptr, Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(OPS, c.word(0));
            e.register(0x0057_0f00, recording);
            let form = e.mem.alloc(0x40);
            e.mem.set_u32(form + 8, c.word(0) >> 1);
            e.register(0x0040_77c0, form_flag_4000);
            vec![e.mem.alloc(0x250), form]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a780() {
    Diff::new(entry!(0x0084a780, save::game::fn_0084a780(Ptr, Ptr, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(OPS, c.word(0));
            e.register(0x0057_0f00, recording);
            e.register(0x0040_77c0, form_flag_4000);
            e.register(0x0084_5a80, ret_zero);
            let form = e.mem.alloc(0x40);
            e.mem.set_u32(form + 8, c.word(0) >> 1);
            e.mem.set_u32(form + 0xc, c.word(0));
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this, OPS + 0xc00);
            vec![this, form, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a6d0() {
    Diff::new(entry!(0x0084a6d0, save::game::bgssaveloadgame_get_change(Ptr, Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_5720, has_flags);
            let form = e.mem.alloc(0x40);
            e.mem.set_u32(form + 0xc, c.word(0));
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this, OPS + 0xc00);
            vec![this, form, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a700() {
    Diff::new(entry!(0x0084a700, save::game::fn_0084a700(Ptr, Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_5720, has_flags);
            let form = e.mem.alloc(0x40);
            e.mem.set_u32(form + 0xc, c.word(0));
            let this = e.mem.alloc(0x250);
            e.mem
                .set_u32(this + 4, if c.word(0) % 2 == 0 { OPS + 0xc00 } else { 0 });
            vec![this, form, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a7c0() {
    Diff::new(entry!(
        0x0084a7c0,
        save::game::bgssaveloadgame_remove_changes(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x009a_4250, entry_for);
        e.register(0x0084_5a20, ret_zero);
        let form = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0xc, c.word(0));
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this, OPS + 0xc00);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084a810() {
    Diff::new(entry!(
        0x0084a810,
        save::game::bgssaveloadgame_queue_sub_buffer(Ptr, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0086_52f0, ret_zero);
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this + 0x14, OPS + 0xe00);
        vec![this, c.word(0), c.word(0) ^ 1, c.word(0) ^ 2]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084a9f0() {
    Diff::new(entry!(
        0x0084a9f0,
        save::game::bgssaveloadgame_delete_form(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x250);
        let form = if c.word(0) != 0 { e.mem.alloc(0x40) } else { 0 };
        if form != 0 {
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, VT + 0x10);
            e.register(VT + 0x10, ret_zero);
            e.mem.set_u32(form, vtable);
        }
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084aa30() {
    Diff::new(entry!(
        0x0084aa30,
        save::game::bgssaveloadgame_add_changed_form_id(Ptr, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        // GetAt finds an existing mapping for odd keys.
        e.register(0x0085_3130, lookup_even);
        e.register(0x0084_5cc0, ret_zero);
        let this = e.mem.alloc(0x250);
        let map = word_map(e);
        e.mem.set_u32(this + 0x18, map);
        vec![this, c.word(0), c.word(0) ^ 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084aa90() {
    Diff::new(entry!(0x0084aa90, save::game::fn_0084aa90(Ptr, u32) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0085_3130, lookup_even);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this + 0x18, OPS + 0xe00);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084aad0() {
    Diff::new(entry!(0x0084aad0, save::game::fn_0084aad0(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x009a_4250, entry_for);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this, OPS + 0xc00);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084ab00() {
    Diff::new(entry!(
        0x0084ab00,
        save::game::bgssaveloadgame_save_game_warning_function(Ptr, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0084_e020, |e, a| {
            log(e, 0xe020, a[0]);
            log(e, 0xe021, a[1]);
            log(e, 0xe022, a[2]);
            ret(0)
        });
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this + 0x1c, OPS + 0xe00);
        vec![this, c.word(0), c.word(0) ^ 5]
    })
    .run()
    .assert_same();
}

// ---- The object's construction and destruction ----------------------------

/// A game object whose owned pointers are all null, with a vtable for the one object the
/// destructor deletes virtually.
fn empty_game(e: &mut Engine, with_map: bool) -> u32 {
    e.register(0x0043_8af0, ret_zero);
    e.register(0x0084_b720, ret_zero);
    e.register(0x0084_54f0, ret_zero);
    let object = e.mem.alloc(0x24c);
    if with_map {
        let map = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, VT);
        e.register(VT, ret_zero);
        e.mem.set_u32(map, vtable);
        e.mem.set_u32(object, map);
    }
    object
}

#[test]
fn game_00846f30() {
    Diff::new(entry!(0x00846f30, save::game::bgssaveloadgame_bgssaveloadgame(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            for address in [
                0x0084_b570u32,
                0x0084_b4b0,
                0x0084_5550,
                0x0084_6b60,
                0x0085_2a70,
                0x0086_51d0,
                0x006e_2080,
                0x0084_ded0,
                0x0084_33d0,
                0x007d_6bd0,
            ] {
                e.register(address, ret_zero);
            }
            e.register(0x0040_3d30, memory_set);
            vec![e.mem.alloc(0x24c)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_008471f0() {
    Diff::new(entry!(0x008471f0, save::game::fn_008471f0(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![empty_game(e, c.word(0) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_008473c0() {
    Diff::new(entry!(0x008473c0, save::game::fn_008473c0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_6be0, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_008473f0() {
    Diff::new(entry!(0x008473f0, save::game::fn_008473f0(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0085_2ae0, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847420() {
    Diff::new(entry!(0x00847420, save::game::fn_00847420(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0086_5220, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847450() {
    Diff::new(entry!(0x00847450, save::game::fn_00847450(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0084_df30, ret_zero);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847480() {
    Diff::new(entry!(0x00847480, save::game::bgssaveloadgame_create()))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_6f30, ret_zero);
            e.register(0x0085_35e0, ret_zero);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847500() {
    Diff::new(entry!(0x00847500, save::game::fn_00847500()))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = empty_game(e, c.word(0) != 0);
            e.mem
                .set_u32(SAVE_LOAD_GAME, if c.word(0) != 0 { object } else { 0 });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847540() {
    Diff::new(entry!(0x00847540, save::game::fn_00847540(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = empty_game(e, c.word(0) != 0);
            vec![object, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847cd0() {
    Diff::new(entry!(0x00847cd0, save::game::fn_00847cd0(Ptr, Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x008c_71b0, ret_zero);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, c.word(0));
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x1111);
            vec![this, out, c.word(0) ^ 0xf0]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847d50() {
    Diff::new(entry!(0x00847d50, save::game::fn_00847d50(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0040_3d30, memory_set);
            let this = e.mem.alloc(0x70);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847d70() {
    Diff::new(entry!(0x00847d70, save::game::fn_00847d70(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_bb50, ret_answer);
            e.mem.set_u32(ANSWER, 0x33);
            vec![OPS + 0x900]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00847d90() {
    Diff::new(entry!(0x00847d90, save::game::fn_00847d90(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_bb50, ret_answer);
            e.mem.set_u32(ANSWER, 0x44);
            vec![OPS + 0x900]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a580() {
    Diff::new(entry!(
        0x0084a580,
        save::game::bgssaveloadgame_cancel_init_package_locations(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0040_5430, ret_zero);
        let this = e.mem.alloc(0x250);
        let actor = e.mem.alloc(0x40);
        e.mem.set_u32(actor + 0xc, c.word(0));
        vec![this, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084a5b0() {
    Diff::new(entry!(0x0084a5b0, save::game::fn_0084a5b0(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, ret_zero);
            // An empty package location map at +0x34.
            let this = e.mem.alloc(0x250);
            let map = this + 0x34;
            e.mem.set_u32(map + 4, 7);
            let buckets = e.mem.alloc(7 * 4);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(map + 0xc, 0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn game_0084a9c0() {
    Diff::new(entry!(
        0x0084a9c0,
        save::game::bgssaveloadgame_clear_form_id(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0048_39c0, lookup_form_by_key);
        e.register(0x0040_1170, form_type);
        e.register(0x0046_9800, ret_answer);
        e.mem.set_u32(ANSWER, c.word(0) ^ 0x1234);
        let form = e.mem.alloc(0x140);
        e.mem.set_u32(form + 4, 0x39);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(vtable + 0x128, VT + 0x128);
        e.register(VT + 0x128, ret_zero);
        e.mem.set_u32(form, vtable);
        e.mem.set_u32(FORM_SLOT, form);
        let this = e.mem.alloc(0x250);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_0084a880() {
    Diff::new(entry!(
        0x0084a880,
        save::game::bgssaveloadgame_clear_form(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0040_1170, form_type);
        e.register(0x0046_9800, ret_answer);
        e.register(0x0046_12b0, ret_zero);
        e.register(0x0084_5cc0, ret_zero);
        e.mem.set_u32(ANSWER, 0x77);
        let form = e.mem.alloc(0x140);
        e.mem.set_u32(form + 4, c.word(0) % 0x70);
        e.mem.set_u32(form + 0xc, c.word(0));
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(vtable + 0x10, VT + 0x10);
        e.register(VT + 0x10, ret_zero);
        e.mem.set_u32(vtable + 0x128, VT + 0x128);
        e.register(VT + 0x128, ret_zero);
        e.mem.set_u32(form, vtable);
        let this = e.mem.alloc(0x250);
        vec![this, form]
    })
    .run()
    .assert_same();
}

// ---- The plugin list and the save game -----------------------------------

fn ret_one(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(1)
}

/// A map position that exists once, then ends.
fn one_then_zero(e: &mut Engine, _a: &[u32]) -> Ret {
    let seen = e.mem.u32(ANSWER + 0x10);
    e.mem.set_u32(ANSWER + 0x10, seen + 1);
    ret(u32::from(seen == 0))
}

/// The map's next entry: a key and the value block the test made.
fn map_next(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[2], 0x77);
    e.mem.set_u32(a[3], e.mem.u32(ANSWER + 0xc));
    // The position ends after this entry.
    e.mem.set_u32(a[1], 0);
    ret(0)
}

fn count_from_answer(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWER))
}

fn compiled_file(_e: &mut Engine, a: &[u32]) -> Ret {
    ret(OPS + 0x1100 + (a[1] % 4) * 0x10)
}

fn compiled_file_name(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]))
}

fn load_count_byte(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem
        .set_u8(a[1], u8::try_from(e.mem.u32(ANSWER) & 0xff).unwrap());
    ret(0)
}

fn load_name(e: &mut Engine, a: &[u32]) -> Ret {
    let which = e.mem.u32(ANSWER + 8);
    e.mem.set_u32(ANSWER + 8, which + 1);
    let name: &[u8] = if which % 2 == 0 {
        b"plugin.esm"
    } else {
        b"other.esm"
    };
    e.mem.set_cstr(a[1], name);
    ret(0)
}

fn compare_ignore_case(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
}

#[test]
fn game_00847590() {
    Diff::new(entry!(
        0x00847590,
        save::game::bgssaveloadgame_save_plugin_list(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(ANSWER, c.word(0) % 3);
        e.register(0x0086_5bd0, ret_zero);
        e.register(0x0051_f550, count_from_answer);
        e.register(0x0046_5010, compiled_file);
        e.register(0x0089_1170, compiled_file_name);
        e.register(0x0086_5e50, ret_zero);
        e.register(0x0086_5e70, ret_zero);
        e.register(0x0086_5c40, ret_zero);
        e.register(0x0086_5c10, ret_zero);
        for i in 0..4u32 {
            let name = e.mem.alloc(0x10);
            e.mem.set_u32(OPS + 0x1100 + i * 0x10, name);
            e.mem.set_cstr(name, b"plugin.esm");
        }
        vec![e.mem.alloc(0x250), OPS + 0x900]
    })
    .run()
    .assert_same();
}

#[test]
fn game_00847660() {
    Diff::new(entry!(0x00847660, save::game::bgssaveloadgame_load_plugin_list(Ptr, Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(ANSWER, c.word(0) % 3);
            e.mem.set_u32(ANSWER + 8, 0);
            e.register(0x0086_46b0, ret_zero);
            e.register(0x0086_4740, ret_zero);
            e.register(0x0040_3d30, memory_set);
            e.register(0x0086_4980, load_count_byte);
            e.register(0x0051_f550, count_from_answer);
            e.register(0x0046_5010, compiled_file);
            e.register(0x0089_1170, compiled_file_name);
            e.register(0x0040_4dc0, compare_ignore_case);
            e.register(0x0084_5cc0, ret_zero);
            e.register(0x0086_46f0, ret_zero);
            for i in 0..4u32 {
                let name = e.mem.alloc(0x10);
                e.mem.set_u32(OPS + 0x1100 + i * 0x10, name);
                if i % 2 == 0 {
                    e.mem.set_cstr(name, b"plugin.esm");
                } else {
                    e.mem.set_cstr(name, b"other.esm");
                }
            }
            vec![e.mem.alloc(0x250), OPS + 0x900]
        })
        .run()
        .assert_same();
}

fn copy_file_name(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_cstr(a[2], b"save1");
    ret(0)
}

fn version_info(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_cstr(a[1], b"v1");
    ret(0)
}

fn minor_version(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(0x1b)
}

fn rising_position(e: &mut Engine, _a: &[u32]) -> Ret {
    let n = e.mem.u32(ANSWER + 4);
    e.mem.set_u32(ANSWER + 4, n + 0x10);
    ret(n)
}

#[test]
fn game_00847850() {
    Diff::new(entry!(
        0x00847850,
        save::game::bgssaveloadgame_save_game(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        for address in [
            0x0084_7d00u32,
            0x0084_5d00,
            0x0086_5bd0,
            0x0086_5e50,
            0x0086_5e70,
            0x0086_5c40,
            0x0086_5c10,
            0x0086_6200,
            0x0086_59c0,
            0x0084_7db0,
            0x0084_7dd0,
            0x0084_6330,
            0x0084_6440,
            0x0084_bb50,
            0x0084_6e00,
            0x0084_e0d0,
            0x0084_dff0,
        ] {
            e.register(address, ret_zero);
        }
        e.register(0x0084_fec0, copy_file_name);
        e.register(0x0085_1120, version_info);
        e.register(0x0085_1110, minor_version);
        e.register(0x0051_f550, ret_zero);
        e.register(0x0084_6400, rising_position);
        e.register(0x0040_3d30, memory_set);
        e.register(0x004b_9ba0, one_then_zero);
        e.register(0x006b_7f20, map_next);
        e.mem.set_u32(ANSWER + 4, 0x1000);
        // One changes-map entry, of an unloaded form (its stored buffer word set).
        let value = e.mem.alloc(0x10);
        e.mem.set_u32(value, 0x55);
        e.mem.set_u32(value + 4, OPS + 0x1200);
        e.mem.set_u32(ANSWER + 0xc, value);
        e.mem.set_u32(ANSWER + 0x10, 0);
        let this = e.mem.alloc(0x250);
        e.mem.set_u32(this + 0x1c, OPS + 0x700);
        vec![this, OPS + 0x900]
    })
    .run()
    .assert_same();
}

// ---- Loading and unloading ----------------------------------------------

#[test]
fn game_00847df0() {
    Diff::new(entry!(0x00847df0, save::game::bgssaveloadgame_load_game(Ptr, Ptr, bool) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            for address in [
                0x0084_6300u32, // file read
                0x0084_6400,    // position
                0x0084_6440,    // seek set
                0x0084_6490,    // seek current
                0x0084_6330,    // write
                0x0084_5d00,
                0x0084_5d20,
                0x0085_1120, // version info
                0x0085_1110, // minor version
                0x0084_fec0, // copy file name
                0x0085_0b40, // build save name
                0x0085_0c20, // start load
                0x0085_2b60, // references reset
                0x00c3_e310, // io pause
                0x0086_46b0, // load buffer ctor
                0x0086_4740, // load buffer
                0x0086_4980, // load bytes
                0x0086_46f0, // load buffer dtor
                0x0051_f550, // compiled file count
                0x0040_4dc0, // compare ignore case
                0x0084_5cc0, // warning
                0x0084_ded0, // history ctor
                0x0084_dff0, // history note
                0x0084_df30, // history dtor
                0x0084_e190, // history load
                0x0084_e2c0, // history add
                0x0084_6b60, // form id map ctor
                0x0084_6e70, // form id map load
                0x0084_6e00, // form id map save
                0x0084_c270, // global data reset
                0x0084_bc20, // load global block
                0x0084_bfb0, // load global data a
                0x0084_c110, // load global data b
                0x0084_5550, // changes map ctor
                0x0084_7db0, // save form buffer reset
                0x0084_7dd0, // save form buffer dtor
                0x0042_ce10, // loading flag test
                0x0084_5a20, // changes map remove
                0x0084_1120, // combine change flags
                0x0084_a3a0, // handle unrevertible changes (doubled here)
                0x0084_3630, // reconstruct add form
                0x0084_39e0, // reconstruct finish a
                0x0084_35a0, // reconstruct finish b
                0x0042_ce50, // set loaded
                0x00b6_0040, // after load finish
                0x0084_9d00, // check initial data (doubled here)
                0x0084_a5b0, // after load pass
                0x0043_8af0, // changed form id map flush
                0x0084_54f0, // array clear
                0x0084_b5c0, // array set reserved size
                0x007c_b2e0, // array add
                0x006a_7ad0, // array element address
                0x0081_db60, // load buffer delete
                0x0081_db90, // load buffer destruct
                0x0084_7d00, // saving flag
                0x0084_7d50, // header clear (doubled; its own test covers it)
                0x0084_7d70,
                0x0084_7d90,
                0x0084_7cd0,
                0x0084_92b0,
                0x0086_7a20, // calendar mark stale
                0x0040_3d30, // memset
                0x0040_1000, // allocator
            ] {
                e.register(address, ret_zero);
            }
            e.register(0x0084_fec0, copy_file_name);
            e.register(0x0085_1120, version_info);
            e.register(0x0085_1110, minor_version);
            e.register(0x0084_6400, rising_position);
            e.mem.set_u32(ANSWER + 4, 0x1000);
            let this = e.mem.alloc(0x250);
            // An old changes map, deleted virtually after the global loads.
            let old = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, VT);
            e.register(VT, ret_zero);
            e.mem.set_u32(old, vtable);
            e.mem.set_u32(this, old);
            e.mem.set_u32(this + 0x10, OPS + 0x800);
            vec![this, OPS + 0x900, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_00848e70() {
    Diff::new(entry!(0x00848e70, save::game::fn_00848e70(Ptr, Ptr, Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x004b_9ba0, ret_zero);
            e.register(0x0084_5550, ret_zero);
            e.register(0x0084_39e0, ret_zero);
            e.register(0x0084_35a0, ret_zero);
            let this = e.mem.alloc(0x250);
            let old = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, VT);
            e.register(VT, ret_zero);
            e.mem.set_u32(old, vtable);
            e.mem.set_u32(this, old);
            let map = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
            let id_map = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
            vec![this, map, id_map]
        })
        .run()
        .assert_same();
}

#[test]
fn game_008495d0() {
    Diff::new(entry!(
        0x008495d0,
        save::game::bgssaveloadgame_load_form(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0042_ce10, ret_zero);
        e.register(0x009a_4250, ret_zero);
        let this = e.mem.alloc(0x250);
        let form = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0xc, c.word(0));
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn game_00849730() {
    Diff::new(entry!(
        0x00849730,
        save::game::bgssaveloadgame_unload_form(Ptr, Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register(0x0040_4eb0, ret_zero);
        e.register(0x0040_4ee0, ret_zero);
        e.register(0x0042_ce10, ret_zero);
        e.register(0x0042_26e0, ret_zero);
        e.register(0x0084_9a90, ret_one);
        e.register(0x009a_4250, ret_zero);
        let this = e.mem.alloc(0x250);
        let form = e.mem.alloc(0x40);
        vec![this, form, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_00849b10() {
    Diff::new(entry!(
        0x00849b10,
        save::game::bgssaveloadgame_load_cell(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0042_ce10, ret_zero);
        e.register(0x009a_4250, ret_zero);
        e.register(0x0084_33d0, ret_zero);
        e.register(0x0085_2d20, ret_zero);
        e.register(0x0084_39e0, ret_zero);
        e.register(0x0084_3bb0, ret_zero);
        e.register(0x0084_34d0, ret_zero);
        let this = e.mem.alloc(0x250);
        let cell = e.mem.alloc(0x40);
        e.mem.set_u32(cell + 0xc, c.word(0));
        vec![this, cell]
    })
    .run()
    .assert_same();
}

#[test]
fn game_00849d00() {
    Diff::new(entry!(0x00849d00, save::game::bgssaveloadgame_check_initial_data(Ptr, Ptr, Ptr, Ptr) -> u32))
        .family(&leaf::LEAVES)
        // 5 and 6 are the created and moved kinds; the rest take the second half.
        .inputs(&[Input::Of(&[5, 6, 0, 1, 2, 3, 4, 7])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(ANSWER, c.word(0) % 8);
            e.mem.set_u32(ANSWER + 4, 6);
            e.mem.set_u32(ANSWER + 8, 0);
            e.register(0x0086_65b0, ret_zero);
            e.register(0x0042_8110, header_flags);
            e.register(0x0042_ce30, old_flags);
            e.register(0x0044_edb0, buffer_form_id);
            e.register(0x0084_e730, initial_data_kind);
            e.register(0x0084_e850, ret_zero);
            e.register(0x0084_e610, location_cell_and_world);
            e.register(0x0084_e6a0, location_cell_and_world);
            e.register(0x0084_f8e0, ret_zero);
            e.register(0x0084_5cc0, ret_zero);
            e.register(0x0084_3630, ret_zero);
            e.register(0x0084_3750, ret_zero);
            e.register(0x0084_38b0, ret_zero);
            e.register(0x0042_8130, ret_zero);
            e.register(0x0086_cf00, ret_zero);
            e.register(0x0070_37c0, ret_zero);
            e.register(0x0042_ce50, ret_zero);
            e.register(0x0084_5760, ret_zero);
            e.register(0x008c_71b0, ret_zero);
            e.register(0x0058_7550, ret_zero);
            let this = e.mem.alloc(0x250);
            e.mem.set_u32(this, OPS + 0x800);
            e.mem.set_u32(this + 8, OPS + 0x820);
            e.mem.set_u32(this + 0x10, OPS + 0x840);
            e.mem.set_u32(this + 0x20, OPS + 0x860);
            let buffer = e.mem.alloc(0x30);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, VT + 4);
            e.register(VT + 4, ret_zero);
            e.mem.set_u32(buffer, vtable);
            vec![this, OPS + 0x900, buffer, 0]
        })
        .run()
        .assert_same();
}

fn header_flags(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[1], e.mem.u32(ANSWER + 0x10));
    ret(a[1])
}

fn old_flags(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[1], e.mem.u32(ANSWER + 0x14));
    ret(a[1])
}

fn buffer_form_id(e: &mut Engine, _a: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWER + 0x18))
}

fn initial_data_kind(e: &mut Engine, _a: &[u32]) -> Ret {
    let n = e.mem.u32(ANSWER + 8);
    e.mem.set_u32(ANSWER + 8, n + 1);
    ret(if n == 0 {
        e.mem.u32(ANSWER)
    } else {
        e.mem.u32(ANSWER + 4)
    })
}

fn location_cell_and_world(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[1], 0);
    e.mem.set_u32(a[2], 0);
    ret(0)
}

#[test]
fn game_0084a3a0() {
    Diff::new(entry!(0x0084a3a0, save::game::bgssaveloadgame_handle_unrevertible_changes(Ptr, Ptr, u32, bool) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0042_80f0, flags_test);
            e.register(0x0046_9860, ret_zero);
            e.register(0x0056_1ef0, ret_one);
            e.register(0x0056_2210, flags_clear);
            e.register(0x0084_5cc0, ret_zero);
            e.register(0x0047_4cb0, ret_zero);
            e.register(0x0055_d520, ret_zero);
            e.register(0x0046_12b0, ret_zero);
            e.register(0x0041_81e0, ret_zero);
            let player = e.mem.u32(PLAYER);
            let form = if c.word(0) % 3 == 0 {
                player
            } else {
                let form = e.mem.alloc(0x340);
                let vtable = e.mem.alloc(0x340);
                for slot in [0xf0u32, 0x100] {
                    e.mem.set_u32(vtable + slot, VT + slot);
                    e.register(VT + slot, ret_zero);
                }
                e.mem.set_u32(form, vtable);
                e.mem.set_u32(form + 0xc, c.word(0));
                form
            };
            let form_slot = e.mem.alloc(4);
            e.mem.set_u32(form_slot, form);
            let this = e.mem.alloc(0x250);
            vec![this, form_slot, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

fn flags_test(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]) & a[1])
}

fn flags_clear(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[0]) & !a[1];
    e.mem.set_u32(a[0], value);
    ret(0)
}

#[test]
fn game_0084a520() {
    Diff::new(entry!(
        0x0084a520,
        save::game::bgssaveloadgame_queue_init_package_locations(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0041_81e0, process_of_actor);
        e.register(0x0084_4700, ret_zero);
        let actor = e.mem.alloc(0x40);
        e.mem.set_u32(actor + 0xc, c.word(0));
        let process = OPS + 0x900;
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, VT + 0xc);
        e.register(VT + 0xc, process_value);
        e.mem.set_u32(process + 0x100, vtable);
        let this = e.mem.alloc(0x250);
        vec![this, actor]
    })
    .run()
    .assert_same();
}

fn process_of_actor(_e: &mut Engine, _a: &[u32]) -> Ret {
    ret(OPS + 0x900)
}

fn process_value(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret {
        st0: 1.5,
        ..Ret::default()
    }
}

#[test]
fn game_0084a840() {
    Diff::new(entry!(0x0084a840, save::game::fn_0084a840(Ptr)))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0084_c270, ret_zero);
            e.register(0x0084_5550, ret_zero);
            e.register(0x004b_9ba0, ret_zero);
            e.register(0x0084_39e0, ret_zero);
            e.register(0x0084_35a0, ret_zero);
            e.register(0x0043_8af0, ret_zero);
            let this = e.mem.alloc(0x250);
            let old = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, VT);
            e.register(VT, ret_zero);
            e.mem.set_u32(old, vtable);
            e.mem.set_u32(this, old);
            vec![this]
        })
        .run()
        .assert_same();
}
