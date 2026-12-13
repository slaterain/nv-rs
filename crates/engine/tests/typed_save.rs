//! The differential test of every typed function of the save family (`engine_typed::save`) against
//! its translation: the form id map a save writes every form reference through, the word maps'
//! `SetAt` with its item functions, the three-byte index and the save buffer's two `SaveFormID`s.
//!
//! The maps are real: `NiTMap<unsigned int, unsigned int>`'s slots (the hash `006c6a60`, the compare
//! `006b81d0`, `SetValue` `00863840`, the new item `00844a70`) run translated on one side and typed
//! on the other, over maps of 1, 5 and 37 buckets holding none, some or many of the keys, the key
//! looked up at the head, inside or at the end of its chain, or absent. A second vtable whose slots
//! are this test's stand-ins checks the calls through the vtable for any other map.
//!
//! What stands in: the save buffer's append (`00865570`, logged with the three bytes it is given) and
//! the other vtable's slots. The allocator (`00401000`) runs as it is, on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save::{self, references_map, refs};

/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
/// The other vtable's slots: past `.text`, one function per slot.
const VT_FN: u32 = 0x00ff_2000;
/// The data handler and the save/load game's pointers.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// The save buffer's append.
const APPEND: u32 = 0x0086_5570;

/// `NiTMap<unsigned int, unsigned int>`'s vtable (`0106cf68`) as the exe holds it: the scalar
/// deleting destructor, the hash, the compare, `SetValue`, `ClearValue`, the new item, the delete.
const WORD_MAP_SLOTS: [u32; 7] = [
    0x006e_20b0,
    0x006c_6a60,
    0x006b_81d0,
    0x0086_3840,
    0x0045_34f0,
    0x0084_4a70,
    0x0085_3240,
];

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

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// The pages and stand-ins every case has: the log, the globals, the append and the other
/// vtable's slots (hash: bucket 0; compare: the map's word at `+0x40`; `SetValue`: the key and value
/// stored, logged; new item: a fresh 12-byte block, logged).
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [0x011c_3000, 0x011d_d000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(DATA_HANDLER, 0x0123_4560);
    let mode = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_e134, mode);
    e.register(VT_FN + 4, |e, a| {
        log(e, 4, a[1]);
        ret(0)
    });
    e.register(VT_FN + 8, |e, a| {
        log(e, 8, a[1]);
        log(e, 9, a[2]);
        ret(e.mem.u32(a[0] + 0x40) & 1)
    });
    e.register(VT_FN + 0xc, |e, a| {
        log(e, 0xc, a[1]);
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        ret(0)
    });
    e.register(VT_FN + 0x14, |e, a| {
        let item = e.mem.alloc(0xc);
        log(e, 0x14, a[0]);
        ret(item)
    });
}

/// The word map's vtable, as the exe's.
fn word_map_vtable(e: &mut Engine) -> u32 {
    block(e, 0x1c, &WORD_MAP_SLOTS)
}

/// A vtable whose slots are this test's stand-ins.
fn other_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x20);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// A word map at `map` (0x10 bytes, and a word at +0x40 for the stand-ins' compare when there is
/// room) with vtable `vt`, `buckets` buckets and a node (next, key, value) for each entry, put at
/// the head of its key's bucket, as `SetAt` puts them.
fn fill_map(e: &mut Engine, map: u32, vt: u32, buckets: u32, entries: &[(u32, u32)]) {
    let table = e.mem.alloc(4 * buckets.max(1));
    words(e, map, &[vt, buckets, table, entries.len() as u32]);
    for &(k, v) in entries {
        let at = table + 4 * (k % buckets.max(1));
        let head = e.mem.u32(at);
        let node = block(e, 0xc, &[head, k, v]);
        e.mem.set_u32(at, node);
    }
}

/// The keys the maps hold, the first `n` of them: chains at the head, inside and at the end in a
/// 37-bucket map (0, 37, 74 and 111 share a bucket), the largest key and created forms' ids.
const KEYS: &[u32] = &[0, 1, 5, 37, 38, 74, 111, 0xffff_ffff, 0xff00_0004];

/// The keys looked up: present ones (at every place in a chain), absent ones in a full bucket and in
/// an empty one, and the created-id boundary.
const LOOKED_UP: &[u32] = &[0, 1, 37, 74, 111, 2, 148, 0xfeff_ffff, 0xff00_0000];

fn entries(n: u32) -> Vec<(u32, u32)> {
    KEYS[..n as usize]
        .iter()
        .map(|&k| (k, k ^ 0x5a5a))
        .collect()
}

/// The families this test runs with: this one, the dispatch family's lookup, the pathing family's
/// hash and compare, and the leaves.
trait Families {
    fn families(self) -> Diff;
}

impl Families for Diff {
    fn families(self) -> Diff {
        self.family(&save::SAVE)
            .family(&engine_typed::dispatch::DISPATCH)
            .family(&engine_typed::pathing::PATHING)
            .family(&leaf::LEAVES)
    }
}

// ---- SetAt ----

/// The word map: the bucket count, the key, how many keys the map holds, the value.
fn set_at_word_map_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let vt = word_map_vtable(e);
    let map = e.mem.alloc(0x44);
    fill_map(e, map, vt, case.word(0), &entries(case.word(2)));
    vec![map, case.word(1), case.word(3)]
}

/// `SetAt` on the word map: a present key's value replaced (at the head, inside, at the end of its
/// chain), an absent key added at the head of its bucket with the count up; every slot typed.
#[test]
fn set_at_word_map() {
    Diff::new(entry!(0x0084_4700, refs::set_at(Ptr<_>, u32, u32)))
        .families()
        .inputs(&[
            Input::Of(&[1, 5, 37]),
            Input::Of(LOOKED_UP),
            Input::Of(&[0, 4, 9]),
            Input::Of(&[0, 0x1234_5678]),
        ])
        .setup(set_at_word_map_words)
        .run()
        .assert_same();
}

/// Any other map: the stand-ins' slots through the vtable, in the exe's order: 0, 1 or 3 nodes in
/// the bucket, equal (the map's word at +0x40) or not.
fn set_at_other_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let vt = other_vtable(e);
    let map = e.mem.alloc(0x44);
    let keys: Vec<(u32, u32)> = (0..case.word(0)).map(|i| (7 * i, i)).collect();
    fill_map(e, map, vt, 1, &keys);
    e.mem.set_u32(map + 0x40, case.word(1));
    vec![map, case.word(2), 0x00c0_ffee]
}

#[test]
fn set_at_other_slots() {
    Diff::new(entry!(0x0084_4700, refs::set_at(Ptr<_>, u32, u32)))
        .families()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Word])
        .setup(set_at_other_words)
        .run()
        .assert_same();
}

/// A map whose slots mix the word map's and the stand-ins': each slot decides by its own target.
fn set_at_mixed_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let vt = word_map_vtable(e);
    // Bit i of the case's mask: slot (hash, compare, set value, new item) i is the stand-in's.
    let mask = case.word(0);
    for (i, slot) in [4u32, 8, 0xc, 0x14].into_iter().enumerate() {
        if mask & (1 << i) != 0 {
            e.mem.set_u32(vt + slot, VT_FN + slot);
        }
    }
    let map = e.mem.alloc(0x44);
    fill_map(e, map, vt, 1, &entries(case.word(1)));
    e.mem.set_u32(map + 0x40, 0);
    vec![map, case.word(2), 0x00c0_ffee]
}

#[test]
fn set_at_mixed_slots() {
    Diff::new(entry!(0x0084_4700, refs::set_at(Ptr<_>, u32, u32)))
        .families()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 8, 0xf]),
            Input::Of(&[0, 3]),
            Input::Of(&[1, 2, 0xffff_ffff]),
        ])
        .setup(set_at_mixed_words)
        .run()
        .assert_same();
}

// ---- The form id map ----

/// A form id map (`BGSSaveLoadFormIDMap`, 0x24 bytes): forward and reverse word maps of `buckets`
/// buckets holding the first `n` keys (index i for key i in the list order, and back), the next
/// index `next`.
fn form_id_map(e: &mut Engine, buckets: u32, n: u32, next: u32) -> u32 {
    let vt = word_map_vtable(e);
    let map = e.mem.alloc(0x24);
    let forward: Vec<(u32, u32)> = (0u32..)
        .zip(&KEYS[..n as usize])
        .map(|(i, &k)| (k, i))
        .collect();
    let reverse: Vec<(u32, u32)> = forward.iter().map(|&(k, i)| (i, k)).collect();
    fill_map(e, map, vt, buckets, &forward);
    fill_map(e, map + 0x10, vt, buckets, &reverse);
    e.mem.set_u32(map + 0x20, next);
    map
}

/// The form id map's inputs: buckets, the id or index, the keys held, the next index.
fn form_id_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[1, 37]),
        Input::Of(LOOKED_UP),
        Input::Of(&[0, 4, 9]),
        Input::Of(&[9, 0x7f_ffff, 0xffff_ffff]),
    ]
}

fn form_id_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let map = form_id_map(e, case.word(0), case.word(2), case.word(3));
    vec![map, case.word(1)]
}

/// Get-or-add: a created form's id is its own index; a held id gives its index; a new one gets the
/// next index (also at the counter's wrap), put in both maps.
#[test]
fn get_or_add_index() {
    Diff::new(entry!(
        0x0084_6c90,
        refs::get_or_add_index(Ptr<_>, u32) -> u32
    ))
    .families()
    .inputs(&form_id_inputs())
    .setup(form_id_words)
    .run()
    .assert_same();
}

/// Resolve: a created form's id stands for itself; a held index gives its id; an absent one 0.
#[test]
fn resolve_index() {
    Diff::new(entry!(0x0084_6d20, refs::resolve_index(Ptr<_>, u32) -> u32))
        .families()
        .inputs(&form_id_inputs())
        .setup(form_id_words)
        .run()
        .assert_same();
}

#[test]
fn is_created_id() {
    Diff::new(entry!(
        0x0046_9860,
        refs::is_created_id(Ptr<_>, u32) -> bool
    ))
    .families()
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0xfeff_ffff, 0xff00_0000, 0xff00_0001, 0xffff_ffff]),
    ])
    .run()
    .assert_same();
}

// ---- The three-byte index ----

/// The save/load game with the form id map at `+8`.
fn with_game(e: &mut Engine, map: u32) {
    let game = block(e, 0x20, &[0, 0, map]);
    e.mem.set_u32(SAVE_LOAD_GAME, game);
}

/// The index's three bytes (high first) in a 4-byte block whose fourth byte is 0xee.
fn index_block(e: &mut Engine, index: u32) -> u32 {
    let [_, high, middle, low] = index.to_be_bytes();
    block(e, 4, &[u32::from_le_bytes([high, middle, low, 0xee])])
}

#[test]
fn get_numeric_id() {
    Diff::new(entry!(0x0085_3500, refs::get_numeric_id(Ptr<_>) -> u32))
        .families()
        .inputs(&[
            Input::Of(&[
                0, 1, 3, 8, 0x7f_ffff, 0x80_0000, 0x80_0004, 0xff_ffff, 0x12_3456,
            ]),
            Input::Of(&[0, 9]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let map = form_id_map(e, 37, case.word(1), 9);
            with_game(e, map);
            vec![index_block(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn set_numeric_id() {
    Diff::new(entry!(0x0085_3570, refs::set_numeric_id(Ptr<_>, u32)))
        .families()
        .inputs(&[
            Input::Of(LOOKED_UP),
            Input::Of(&[0, 9]),
            Input::Of(&[9, 0x80_0000, 0xfe_ffff]),
        ])
        .setup(|e, case| {
            stand_ins(e);
            let map = form_id_map(e, 37, case.word(1), case.word(2));
            with_game(e, map);
            vec![index_block(e, 0xab_cdef), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn index_new() {
    Diff::new(entry!(0x0084_eaf0, refs::index_new(Ptr<_>) -> Ptr<_>))
        .families()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            stand_ins(e);
            vec![block(e, 4, &[case.word(0)])]
        })
        .run()
        .assert_same();
}

// ---- The save buffer's form ids ----

fn save_form_id_world(e: &mut Engine, case: &Case) -> u32 {
    stand_ins(e);
    let map = form_id_map(e, 37, case.word(1), 9);
    with_game(e, map);
    let data = e.mem.alloc(0x1000);
    block(e, 0x14, &[0x0108_2324, data, 0x1000, 0, 0])
}

#[test]
fn save_numeric_form_id() {
    Diff::new(entry!(
        0x0086_5db0,
        refs::save_numeric_form_id(Ptr<_>, u32, u32)
    ))
    .families()
    .inputs(&[Input::Of(LOOKED_UP), Input::Of(&[0, 9]), Input::Word])
    .setup(|e, case| {
        let buffer = save_form_id_world(e, case);
        vec![buffer, case.word(0), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_form_id() {
    Diff::new(entry!(0x0086_5df0, refs::save_form_id(Ptr<_>, Ptr<_>, u32)))
        .families()
        .inputs(&[
            Input::Of(&[0, 1, 37, 2, 0xff00_0000, 0xffff_ffff]),
            Input::Of(&[0, 9]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let buffer = save_form_id_world(e, case);
            // Flag 0: no form (a null pointer); else a form with the id at +0xc.
            let form = if case.word(2) == 0 {
                0
            } else {
                block(e, 0x10, &[0, 0, 0, case.word(0)])
            };
            vec![buffer, form, 0]
        })
        .run()
        .assert_same();
}

// ---- The item functions ----

fn a_map(e: &mut Engine, _case: &Case) -> Vec<u32> {
    stand_ins(e);
    vec![e.mem.alloc(0x10)]
}

#[test]
fn new_item() {
    Diff::new(entry!(0x0084_4a70, refs::new_item(Ptr<_>) -> Ptr<_>))
        .families()
        .inputs(&[Input::Flag])
        .setup(a_map)
        .run()
        .assert_same();
}

#[test]
fn allocate_item() {
    Diff::new(entry!(0x006f_99e0, refs::allocate_item(Ptr<_>) -> Ptr<_>))
        .families()
        .inputs(&[Input::Flag])
        .setup(a_map)
        .run()
        .assert_same();
}

#[test]
fn set_value() {
    Diff::new(entry!(
        0x0086_3840,
        refs::set_value(Ptr<_>, Ptr<_>, u32, u32)
    ))
    .families()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        let item = block(e, 0xc, &[0x1111, 0x2222, 0x3333]);
        vec![0x0bad_0000, item, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The form ids a whole save's worth of writes gives: repeats, 0, created forms (0xff prefix), and
/// more distinct ids than a 37-bucket map has buckets, so chains fill; the last one is new.
fn save_ids() -> Vec<u32> {
    let mut ids: Vec<u32> = (0..300u32)
        .map(|i| match i % 7 {
            0 => 0xff00_0000 | i,
            1 => i / 2,
            2 => 0,
            _ => 0x0001_0000 + (i * 37) % 211,
        })
        .collect();
    ids.push(0x0002_0000);
    ids
}

/// A whole save's worth of form ids written through `SaveFormID` (`00865db0`) by address, so that
/// the loop runs the translation on one side and the typed functions on the other. Two bodies that
/// differ only in a hint the calls never see, so the harness has two functions to compare.
fn save_loop_typed(e: &mut Engine, buffer: Ptr, _unused: u32) {
    for id in save_ids() {
        e.call(0x0086_5db0, &args![buffer, id, 0u32]);
    }
}

fn save_loop_translated(e: &mut Engine, buffer: Ptr, _unused: u32) {
    std::hint::black_box(1u32);
    for id in save_ids() {
        e.call(0x0086_5db0, &args![buffer, id, 0u32]);
    }
}

/// The loop under test: 301 ids written through `SaveFormID` into a map growing from empty (or
/// from four held keys), every id looked up, the new ones added (the last one against the grown
/// map); the maps, the counter and every appended index (the append's log) compare.
#[test]
fn many_form_ids_through_one_map() {
    Diff::new(entry!(0x00ff_4000, save_loop_typed(Ptr<_>, u32)))
        .translation(entry!(0x00ff_4000, save_loop_translated(Ptr<_>, u32)).1)
        .families()
        .inputs(&[Input::Of(&[37, 1]), Input::Of(&[0, 4])])
        .setup(|e, case| {
            stand_ins(e);
            let map = form_id_map(e, case.word(0), case.word(1), case.word(1).max(1));
            with_game(e, map);
            vec![block(e, 0x14, &[0x0108_2324, 0, 0, 0, 0]), 0]
        })
        .max_calls(1_000_000)
        .run()
        .assert_same();
}

/// What one save-then-load gives with the family on or off: the three-byte indices `SaveFormID`
/// wrote, the map's own `Save` (`00846e00`) bytes, and the ids `GetNumericID` reads back for each
/// index after the map's own `Load` (`00846e70`) into a fresh map.
fn save_and_load(mut e: Engine) -> (Vec<[u8; 3]>, Vec<u8>, Vec<u32>) {
    use std::cell::RefCell;
    use std::rc::Rc;
    for page in [0x011c_3000, 0x011d_d000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(DATA_HANDLER, 0x0123_4560);
    // The save/load manager (not only sizing), the saved bytes and the read position.
    e.map(0x011d_e000, 0x1000);
    let manager = block(&mut e, 0x10, &[0, 0, 0, 0]);
    e.mem.set_u32(0x011d_e134, manager);
    let file = Rc::new(RefCell::new((Vec::<u8>::new(), 0usize)));
    let f = Rc::clone(&file);
    e.register_double(0x0084_5d00, move |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]).to_vec();
        f.borrow_mut().0.extend_from_slice(&bytes);
        ret(a[2])
    });
    let f = Rc::clone(&file);
    e.register_double(0x0084_5d20, move |e, a| {
        let (data, at) = &mut *f.borrow_mut();
        let n = (a[2] as usize).min(data.len() - *at);
        let bytes = data[*at..*at + n].to_vec();
        *at += n;
        e.mem.write(a[1], &bytes);
        ret(n as u32)
    });
    // The save/load game: the form id map at +8, the load order table at +0x44 (the same order).
    let game = e.mem.alloc(0x250);
    for i in 0..0xffu32 {
        e.mem.set_u8(game + 0x44 + i, i as u8);
    }
    e.mem.set_u32(0x011d_df38, game);
    // A fresh form id map of 37 buckets with index 0 kept for the null id, as its constructor
    // (`00846b60`) leaves it.
    let map = form_id_map(&mut e, 37, 0, 0);
    e.call(0x0084_6c90, &args![map, 0u32]);
    e.mem.set_u32(game + 8, map);
    let buffer = block(&mut e, 0x14, &[0x0108_2324, 0, 0, 0, 0]);
    for (i, id) in save_ids().into_iter().enumerate() {
        if i % 11 == 5 {
            // Through a form (and a null form now and then).
            let form = if i % 22 == 5 {
                0
            } else {
                block(&mut e, 0x10, &[0, 0, 0, id])
            };
            e.call(0x0086_5df0, &args![buffer, form, 0u32]);
        } else {
            e.call(0x0086_5db0, &args![buffer, id, 0u32]);
        }
    }
    e.call(0x0084_6e00, &args![map, 0u32]);
    let loaded = form_id_map(&mut e, 37, 0, 0);
    e.call(0x0084_6e70, &args![loaded, 0u32]);
    e.mem.set_u32(game + 8, loaded);
    let index = e.mem.alloc(4);
    // The indices the buffer holds: three bytes and the separator each.
    let data = e.mem.u32(buffer + 4);
    let length = e.mem.u32(buffer + 0xc);
    let written: Vec<[u8; 3]> = e
        .mem
        .bytes(data, length)
        .chunks(4)
        .map(|c| [c[0], c[1], c[2]])
        .collect();
    let ids = written
        .iter()
        .map(|b| {
            e.mem.write(index, b);
            e.call(0x0085_3500, &args![index]).u32()
        })
        .collect();
    let saved = file.borrow().0.clone();
    (written, saved, ids)
}

/// A save-then-load round trip through the save's own map functions, with the save family off (the
/// translations) and on: the same indices written, the same saved bytes, and every index read back
/// as the id that was written (a null form as 0).
#[test]
fn save_then_load_gives_the_same_ids_with_the_family_on_and_off() {
    let off = save_and_load(Engine::new_untyped_for_test());
    let on = save_and_load(Engine::new());
    assert_eq!(off.0, on.0, "the indices SaveFormID wrote");
    assert_eq!(off.1, on.1, "the map's saved bytes");
    assert_eq!(off.2, on.2, "the ids read back");
    let expected: Vec<u32> = save_ids()
        .into_iter()
        .enumerate()
        .map(|(i, id)| if i % 22 == 5 { 0 } else { id })
        .collect();
    assert_eq!(on.2, expected, "every index reads back as the id written");
    assert!(on.1.len() > 4 * 40, "more than 37 ids were saved");
}

// ---- The reference maps ----

/// The references map (`references_map`): the game's maps as the exe lays them out, with its vtables,
/// so the hash, the compare, the walk, the removal and the arrays' own functions all run as they are.
/// What stands in: the two heaps, and the save/load functions `LoadChangedReference` hands a
/// reference to, which answer from the words they are given.
mod references_map_tests {
    use super::*;

    /// The maps' vtables: the scalar deleting destructor, the hash, the compare, `SetValue`,
    /// `ClearValue`, the new item and the delete (pure calls in the three bases).
    const MAP_VTABLES: [(u32, [u32; 7]); 7] = [
        (CELL_MAP, map_slots(0x0085_2840, 0x0084_4a70, 0x0085_3240)),
        (
            0x0108_0028,
            map_slots(0x0085_3030, 0x0084_4a70, 0x0085_3240),
        ),
        (WORD_MAP, map_slots(0x0085_3060, 0x0048_6a90, 0x0066_6050)),
        (WORLD_MAP, map_slots(0x0085_3090, 0x0048_6a90, 0x0066_6050)),
        (
            0x0108_0088,
            map_slots(0x0085_3470, 0x00ec_60fa, 0x00ec_60fa),
        ),
        (
            0x0108_00a8,
            map_slots(0x0085_34a0, 0x00ec_60fa, 0x00ec_60fa),
        ),
        (
            0x0108_00c8,
            map_slots(0x0085_34d0, 0x00ec_60fa, 0x00ec_60fa),
        ),
    ];
    /// The vtables of the three maps of a references map.
    const WORD_MAP: u32 = 0x0108_0048;
    const CELL_MAP: u32 = 0x0107_fef4;
    const WORLD_MAP: u32 = 0x0108_0068;
    /// `BSSimpleArray<unsigned int,1024>`'s vtable: the scalar deleting destructor, the allocation,
    /// the free and the reallocation.
    const ARRAY: u32 = 0x0101_6024;
    const ARRAY_SLOTS: [u32; 4] = [0x0043_89d0, 0x0082_25d0, 0x006d_b090, 0x0084_b630];

    /// What uninitialised memory holds.
    const DIRTY: u32 = 0x6b6b_6b6b;
    /// Which allocation from the game's heap fails: 1 the next one, 0 none.
    const FAILS: u32 = LOG + 0x3ff0;

    const fn map_slots(delete: u32, new_item: u32, delete_item: u32) -> [u32; 7] {
        [
            delete,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            new_item,
            delete_item,
        ]
    }

    fn dirty(e: &mut Engine, size: u32) -> u32 {
        let a = e.mem.alloc(size.max(4));
        for at in (0..size.max(4)).step_by(4) {
            e.mem.set_u32(a + at, DIRTY);
        }
        a
    }

    /// The pages, the vtables, the two heaps (`00aa1070` and `00aa10f0`, the bucket tables';
    /// `00aa3e40` and `00aa4060`, the memory manager's, behind `operator new` and `delete`) and the
    /// pool the items of the word map and the world spaces' map come from.
    fn world(e: &mut Engine) {
        stand_ins(e);
        for page in [0x0101_6000, 0x0107_f000, 0x0108_0000, 0x011c_5000] {
            e.map(page, 0x1000);
        }
        for (vtable, slots) in MAP_VTABLES {
            words(e, vtable, &slots);
        }
        words(e, ARRAY, &ARRAY_SLOTS);
        e.register(0x00aa_1070, |e, a| ret(dirty(e, a[0])));
        e.register(0x00aa_10f0, |_, _| ret(0));
        e.register(0x00aa_3e40, |e, a| {
            let fails = e.mem.u32(FAILS);
            e.mem.set_u32(FAILS, fails.saturating_sub(1));
            ret(if fails == 1 { 0 } else { dirty(e, a[1]) })
        });
        e.register(0x00aa_4060, |_, _| ret(0));
        // The manager's reallocation, which the arrays ask for twice their size.
        e.register(0x00aa_4150, |e, a| {
            let old = e.mem.bytes(a[1], a[2] / 2);
            let block = dirty(e, a[2]);
            e.mem.write(block, &old);
            ret(block)
        });
        // `GetCurrentThreadId` and `InterlockedCompareExchange`, for the lock of the items' pool.
        e.register(0x00fd_f1d0, |_, _| ret(0x11));
        e.register(0x00fd_f1bc, |e, a| {
            let old = e.mem.u32(a[0]);
            if old == a[2] {
                e.mem.set_u32(a[0], a[1]);
            }
            ret(old)
        });
        // The pool's free items (`011c5f58`), each the next one's address and two dirty words.
        let mut free = 0;
        for _ in 0..4 {
            free = block(e, 0xc, &[free, DIRTY, DIRTY]);
        }
        e.mem.set_u32(0x011c_5f58, free);
    }

    /// An array holding `items`, with room for `capacity`.
    fn array(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let buffer = if capacity == 0 {
            0
        } else {
            let buffer = dirty(e, 4 * capacity);
            words(e, buffer, items);
            buffer
        };
        block(e, 0x10, &[ARRAY, buffer, items.len() as u32, capacity])
    }

    /// `n` keys with an array each, the second one null.
    fn arrays(e: &mut Engine, n: u32) -> Vec<(u32, u32)> {
        (0..n)
            .map(|i| {
                let value = if i == 1 {
                    0
                } else {
                    array(e, &[0x100 + i, 0x200 + i], 4)
                };
                (KEYS[i as usize], value)
            })
            .collect()
    }

    /// A cell map of `buckets` buckets over [`arrays`].
    fn cell_map(e: &mut Engine, buckets: u32, n: u32) -> u32 {
        let map = dirty(e, 0x10);
        let values = arrays(e, n);
        fill_map(e, map, CELL_MAP, buckets, &values);
        map
    }

    /// What the natives below these functions do in place: the memory manager's getter, a cell's
    /// exterior data, the placement `new`, `memmove` and the word compare.
    const IN_PLACE: [u32; 5] = [
        0x0040_1020,
        0x0054_45d0,
        0x006e_6da0,
        0x00ec_7230,
        0x009a_3830,
    ];

    trait MapFamilies {
        fn map_families(self) -> Diff;
        /// The families, the inputs and the setup of one comparison.
        fn over(self, inputs: &[Input], setup: fn(&mut Engine, &Case) -> Vec<u32>) -> Diff;
        /// [`Self::over`] without the save family, whose functions the world doubles instead.
        fn over_without_save(
            self,
            inputs: &[Input],
            setup: fn(&mut Engine, &Case) -> Vec<u32>,
        ) -> Diff;
    }

    impl MapFamilies for Diff {
        fn map_families(self) -> Diff {
            self.families()
                .family(&engine_typed::ai::AI)
                .family(&engine_typed::crt::CRT)
                .family(&engine_typed::draw_f::DRAW_F)
                .family(&engine_typed::extra_data::EXTRA_DATA)
                .family(&engine_typed::game_update::GAME_UPDATE)
                .family(&engine_typed::interface::INTERFACE)
                .family(&engine_typed::scene::SCENE)
                // The translated deleting destructor calls its array destructor in Rust.
                .translation_calls_plainly(&[0x0043_8690])
                .ignore_calls(&IN_PLACE)
        }

        fn over(self, inputs: &[Input], setup: fn(&mut Engine, &Case) -> Vec<u32>) -> Diff {
            self.map_families().inputs(inputs).setup(setup)
        }

        /// [`Self::over`] without the save family, whose functions the world doubles instead.
        fn over_without_save(
            self,
            inputs: &[Input],
            setup: fn(&mut Engine, &Case) -> Vec<u32>,
        ) -> Diff {
            self.family(&engine_typed::dispatch::DISPATCH)
                .family(&engine_typed::pathing::PATHING)
                .family(&leaf::LEAVES)
                .family(&engine_typed::ai::AI)
                .family(&engine_typed::crt::CRT)
                .family(&engine_typed::draw_f::DRAW_F)
                .family(&engine_typed::extra_data::EXTRA_DATA)
                .family(&engine_typed::game_update::GAME_UPDATE)
                .family(&engine_typed::interface::INTERFACE)
                .family(&engine_typed::scene::SCENE)
                .ignore_calls(&IN_PLACE)
                .inputs(inputs)
                .setup(setup)
        }
    }

    // ---- Constructors ----

    /// The six that take a bucket count: none, one, the game's, and a count whose size in bytes
    /// wraps to 4.
    #[test]
    fn constructors_with_a_bucket_count() {
        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, case| {
            world(e);
            vec![dirty(e, 0x20), case.word(0)]
        };
        Diff::new(entry!(
            0x0085_30c0,
            references_map::new_bucket_table_88(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3270,
            references_map::new_bucket_table_a8(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3370,
            references_map::new_bucket_table_c8(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_2fa0,
            references_map::new_map_28(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_2fd0,
            references_map::new_map_48(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3000,
            references_map::new_map_68(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[Input::Of(&[0, 1, 0x25, 0x4000_0001])], words)
        .run()
        .assert_same();
    }

    #[test]
    fn constructors() {
        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, _| {
            world(e);
            vec![dirty(e, 0x40)]
        };
        Diff::new(entry!(
            0x0085_2810,
            references_map::new_cell_numeric_id_array_map(Ptr<_>) -> Ptr<_>
        ))
        .over(&[], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_2a70,
            references_map::new_references_map(Ptr<_>) -> Ptr<_>
        ))
        .over(&[], words)
        .run()
        .assert_same();
    }

    // ---- Destructors ----

    /// A map with a wrong vtable and a wrong count: the destructor puts its own vtable in before it
    /// empties the map.
    fn dying_map(e: &mut Engine, buckets: u32, values: &[(u32, u32)]) -> u32 {
        let map = dirty(e, 0x10);
        fill_map(e, map, DIRTY, buckets, values);
        e.mem.set_u32(map + 0xc, 0x77);
        map
    }

    /// The flags of the scalar deleting destructors: bit 0 frees, the others do nothing.
    const FLAGS: Input = Input::Of(&[0, 1, 2, 3, 0xffff_fffe]);
    const BUCKETS: Input = Input::Of(&[1, 5, 37]);
    const COUNTS: Input = Input::Of(&[0, 1, 4, 7]);

    /// The bases' destructors: their delete slot is a pure call, so the map is empty by then.
    #[test]
    fn base_destructors() {
        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, case| {
            world(e);
            vec![dying_map(e, case.word(0), &[])]
        };
        Diff::new(entry!(
            0x0085_3210,
            references_map::destroy_bucket_table_88(Ptr<_>)
        ))
        .over(&[BUCKETS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3340,
            references_map::destroy_bucket_table_a8(Ptr<_>)
        ))
        .over(&[BUCKETS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3440,
            references_map::destroy_bucket_table_c8(Ptr<_>)
        ))
        .over(&[BUCKETS], words)
        .run()
        .assert_same();

        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, case| {
            world(e);
            vec![dying_map(e, case.word(0), &[]), case.word(1)]
        };
        Diff::new(entry!(
            0x0085_3470,
            references_map::delete_bucket_table_88(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, FLAGS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_34a0,
            references_map::delete_bucket_table_a8(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, FLAGS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_34d0,
            references_map::delete_bucket_table_c8(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, FLAGS], words)
        .run()
        .assert_same();
    }

    /// The maps' destructors over chains of every length; the cell map's deletes its arrays too.
    #[test]
    fn map_destructors() {
        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, case| {
            world(e);
            let values = arrays(e, case.word(1));
            vec![dying_map(e, case.word(0), &values)]
        };
        Diff::new(entry!(0x0085_31b0, references_map::destroy_map_28(Ptr<_>)))
            .over(&[BUCKETS, COUNTS], words)
            .run()
            .assert_same();
        Diff::new(entry!(0x0085_32e0, references_map::destroy_map_48(Ptr<_>)))
            .over(&[BUCKETS, COUNTS], words)
            .run()
            .assert_same();
        Diff::new(entry!(0x0085_33e0, references_map::destroy_map_68(Ptr<_>)))
            .over(&[BUCKETS, COUNTS], words)
            .run()
            .assert_same();
        Diff::new(entry!(
            0x0085_2870,
            references_map::destroy_cell_numeric_id_array_map(Ptr<_>)
        ))
        .over(&[BUCKETS, COUNTS], words)
        .run()
        .assert_same();

        let words: fn(&mut Engine, &Case) -> Vec<u32> = |e, case| {
            world(e);
            let values = arrays(e, case.word(1));
            vec![dying_map(e, case.word(0), &values), case.word(2)]
        };
        Diff::new(entry!(
            0x0085_3030,
            references_map::delete_map_28(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, COUNTS, FLAGS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3060,
            references_map::delete_map_48(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, COUNTS, FLAGS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_3090,
            references_map::delete_map_68(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, COUNTS, FLAGS], words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_2840,
            references_map::delete_cell_numeric_id_array_map(Ptr<_>, u32) -> Ptr<_>
        ))
        .over(&[BUCKETS, COUNTS, FLAGS], words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_item() {
        Diff::new(entry!(
            0x0085_3240,
            references_map::delete_item(Ptr<_>, Ptr<_>)
        ))
        .over(&[Input::Word], |e, case| {
            world(e);
            let map = cell_map(e, 5, 0);
            vec![map, block(e, 0x10, &[1, 2, case.word(0), 3])]
        })
        .run()
        .assert_same();
    }

    /// A references map with words, arrays and cell maps in its three maps; the second cell map is
    /// null.
    fn references_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        world(e);
        let this = dirty(e, 0x40);
        let buckets = case.word(0);
        fill_map(e, this, WORD_MAP, buckets, &entries(case.word(1)));
        let cells = arrays(e, case.word(2));
        fill_map(e, this + 0x10, CELL_MAP, buckets, &cells);
        let worlds: Vec<(u32, u32)> = (0..case.word(3))
            .map(|i| {
                let value = if i == 1 { 0 } else { cell_map(e, 5, i + 1) };
                (KEYS[i as usize], value)
            })
            .collect();
        fill_map(e, this + 0x20, WORLD_MAP, buckets, &worlds);
        vec![this]
    }

    #[test]
    fn clear_and_destroy_references_map() {
        Diff::new(entry!(
            0x0085_2b60,
            references_map::clear_references_map(Ptr<_>)
        ))
        .over(&[BUCKETS, COUNTS, COUNTS, COUNTS], references_words)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0085_2ae0,
            references_map::destroy_references_map(Ptr<_>)
        ))
        .over(&[BUCKETS, COUNTS, COUNTS, COUNTS], references_words)
        .run()
        .assert_same();
    }

    // ---- One reference added or removed ----

    /// The world space's id and another's in the same bucket, and the references of a cell.
    const WORLD: u32 = 0x3c;
    const OTHER_WORLD: u32 = WORLD + 37;
    const REFERENCES: [u32; 4] = [0x55, 0x66, 0x77, 0x88];

    /// The cell (-2, 3): the key of every point from (-8192, 12288) up to (-4096, 16384).
    const CELL_KEY: u32 = 0xfffe_0003;

    /// The points: two in the cell, one across each of its sides, and one that has no cell (a NaN),
    /// whose key is 0x7fff7fff.
    const POINTS: [[f32; 3]; 5] = [
        [-8192.0, 12288.0, 1.0],
        [-5000.0, 16000.0, -70.5],
        [-9000.0, 13000.0, 0.0],
        [-5000.0, 17000.0, 0.0],
        [f32::NAN, 13000.0, 0.0],
    ];

    fn point(e: &mut Engine, index: u32) -> u32 {
        let at = dirty(e, 0xc);
        words(e, at, &POINTS[index as usize].map(f32::to_bits));
        at
    }

    /// A cell map in which [`CELL_KEY`] has the first `n` references, with room for four, and the
    /// next key in its bucket and the key of no cell have arrays of their own.
    fn filled_cell_map(e: &mut Engine, n: u32) -> u32 {
        let map = dirty(e, 0x10);
        let cell = array(e, &REFERENCES[..n as usize], 4);
        let beside = array(e, &[0x66, 0x55], 4);
        let nowhere = array(e, &[0x55], 4);
        let values = [
            (CELL_KEY, cell),
            (CELL_KEY + 37, beside),
            (0x7fff_7fff, nowhere),
        ];
        fill_map(e, map, CELL_MAP, 37, &values);
        map
    }

    /// A references map whose world spaces' map holds `WORLD`'s cell map when `held`, and always
    /// another world space's.
    fn references_map_of(e: &mut Engine, held: bool, map: u32) -> u32 {
        let this = dirty(e, 0x40);
        let other = filled_cell_map(e, 2);
        let mut worlds = vec![(OTHER_WORLD, other)];
        if held {
            worlds.insert(0, (WORLD, map));
        }
        fill_map(e, this + 0x20, WORLD_MAP, 37, &worlds);
        this
    }

    /// The reference is first, inside, last or absent; the array is empty or the key is absent.
    #[test]
    fn remove_reference_from_cell_array_map() {
        Diff::new(entry!(
            0x0085_2a10,
            references_map::remove_reference_from_cell_array_map(Ptr<_>, u32, u32)
        ))
        .map_families()
        .inputs(&[
            Input::Of(&[CELL_KEY, CELL_KEY + 37, CELL_KEY + 74, 5]),
            Input::Of(&[0x55, 0x66, 0x77, 0x88, 0x99]),
            Input::Of(&[0, 1, 3, 4]),
        ])
        .setup(|e, case| {
            world(e);
            let map = filled_cell_map(e, case.word(2));
            vec![map, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_reference_from_world_cell_array_map() {
        Diff::new(entry!(
            0x0085_2cd0,
            references_map::remove_reference_from_world_cell_array_map(Ptr<_>, u32, u32, Ptr<_>)
        ))
        .map_families()
        .inputs(&[
            Input::Of(&[WORLD, OTHER_WORLD, 1]),
            Input::Of(&[0x55, 0x66, 0x77]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            let map = filled_cell_map(e, 3);
            let this = references_map_of(e, case.word(3) != 0, map);
            vec![this, case.word(0), case.word(1), point(e, case.word(2))]
        })
        .run()
        .assert_same();
    }

    /// The world space and the cell each held or not, the cell's array with room or full (it grows).
    /// The last input fails the allocation of the new cell map: the exe then stores null and adds to
    /// the map at address 0, so an empty one is there.
    #[test]
    fn add_reference_to_world_cell_array_map() {
        Diff::new(entry!(
            0x0085_2c00,
            references_map::add_reference_to_world_cell_array_map(Ptr<_>, u32, u32, Ptr<_>)
        ))
        .over(
            &[
                Input::Of(&[WORLD, OTHER_WORLD, 1]),
                Input::Of(&[0x55, 0xdead]),
                Input::Of(&[0, 1, 2, 3, 4]),
                Input::Flag,
                Input::Of(&[0, 3, 4]),
                Input::Flag,
            ],
            |e, case| {
                world(e);
                let map = filled_cell_map(e, case.word(4));
                let this = references_map_of(e, case.word(3) != 0, map);
                let held =
                    case.word(0) == OTHER_WORLD || case.word(0) == WORLD && case.word(3) != 0;
                if case.word(5) == 0 && !held {
                    e.map(0, 0x1000);
                    fill_map(e, 0, CELL_MAP, 37, &[]);
                    e.mem.set_u32(FAILS, 1);
                }
                vec![this, case.word(0), case.word(1), point(e, case.word(2))]
            },
        )
        .run()
        .assert_same();
    }

    // ---- The load of a cell's references ----

    /// The reference ids' places in the changes map, by what becomes of them.
    const ID_BASE: u32 = 0x0012_3400;
    /// For each id from [`ID_BASE`] on: the kind, whether the form's buffer is there, and the answer
    /// (kind 5: whether the reference is created; kind 6: not found, cell and world, world only,
    /// neither).
    const CHANGES: [(u32, bool, u32); 10] = [
        (5, true, 1),
        (6, true, 1),
        (6, true, 2),
        (5, true, 0),
        (6, true, 0),
        (6, true, 3),
        (4, true, 1),
        (7, true, 1),
        (5, false, 1),
        (6, false, 1),
    ];

    /// The save/load game with a changes map over [`CHANGES`] (an entry: the word the kind comes
    /// from, then the buffer), and the functions a changed reference goes through.
    fn changes(e: &mut Engine) {
        let values: Vec<(u32, u32)> = (0u32..)
            .zip(CHANGES)
            .map(|(i, (kind, buffer, answer))| {
                let buffer = if buffer {
                    block(e, 0x10, &[0x0080_0000 + (answer << 8) + i])
                } else {
                    0
                };
                (ID_BASE + i, block(e, 8, &[0x4000 + kind, buffer]))
            })
            .collect();
        let map = dirty(e, 0x10);
        fill_map(e, map, WORD_MAP, 5, &values);
        let game = block(e, 0x10, &[map]);
        e.mem.set_u32(SAVE_LOAD_GAME, game);
        // The kind (id, form type, the entry's first word).
        e.register(0x0084_e730, |_, a| ret(a[2] - 0x4000));
        // `SaveGameWarning`.
        e.register(0x0084_5cc0, |_, _| ret(0));
        // The initial data's constructor.
        e.register(0x0084_9280, |e, a| {
            words(e, a[0], &[DIRTY; 12]);
            ret(a[0])
        });
        // `GetAdvancedBuffer`: the buffer's first word.
        e.register(0x0086_6390, |e, a| {
            let buffer = e.mem.u32(a[0]);
            ret(e.mem.u32(buffer))
        });
        // `LoadInitialDataStruct` (the advanced buffer, the kind, the data): the answer at +0, the
        // location at +8 and the position from +0xc.
        e.register(0x0084_e930, |e, a| {
            e.mem.set_u32(a[2], (a[0] >> 8) & 0xff);
            words(e, a[2] + 8, &[a[0] + 1, a[0] + 2, a[0] + 3, a[0] + 4]);
            ret(0)
        });
        // `CreateReference` (id, data, 0).
        e.register(0x0084_f8e0, |e, a| {
            ret(if e.mem.u32(a[1]) != 0 { a[0] ^ 0xff } else { 0 })
        });
        // `LoadForm`.
        e.register(0x0084_95d0, |_, _| ret(0));
        // `GetOriginalLocationCellAndWorld` (data, cell out, world out), a `bool` in `AL`.
        e.register(0x0084_e6a0, |e, a| {
            let answer = e.mem.u32(a[0]);
            if answer == 1 {
                e.mem.set_u32(a[1], 0x3300);
            }
            if answer == 1 || answer == 2 {
                e.mem.set_u32(a[2], 0x4400);
            }
            ret(DIRTY << 8 | u32::from(answer != 0))
        });
        // The two `AddReference`s.
        e.register(0x0084_3750, |_, _| ret(0));
        e.register(0x0084_38b0, |_, _| ret(0));
    }

    /// Every entry of [`CHANGES`], and an id that has none.
    #[test]
    fn load_changed_reference() {
        const IDS: [u32; 11] = {
            let mut ids = [ID_BASE; 11];
            let mut i = 0;
            while i < 11 {
                ids[i] += i as u32;
                i += 1;
            }
            ids
        };
        Diff::new(entry!(
            0x0085_2e40,
            references_map::load_changed_reference(Ptr<_>, u32, u32)
        ))
        .over_without_save(&[Input::Of(&IDS), Input::Of(&[0x3000, 0])], |e, case| {
            world(e);
            changes(e);
            vec![dirty(e, 0x40), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    }

    const NO_LIST: u32 = u32::MAX;

    /// An interior and an exterior cell (its grid (-2, 3)), whose key or world space the maps hold or
    /// not, with an array of the first 0, 1, 3 or 10 ids of [`CHANGES`], or a null one ([`NO_LIST`];
    /// the exe reads its size at address 8).
    fn load_references_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        world(e);
        changes(e);
        let interior = case.word(0) != 0;
        let grid = block(e, 8, &[(-2i32) as u32, 3]);
        let world_space = dirty(e, 0x10);
        e.mem.set_u32(world_space + 0xc, WORLD);
        let cell = dirty(e, 0xe0);
        e.mem.set_u32(cell + 0xc, 0x1111);
        // Bit 0 of the flags and nothing else says interior.
        e.mem
            .set_u32(cell + 0x24, if interior { 0x01 } else { 0xfe });
        e.mem.set_u32(cell + 0x48, grid);
        e.mem.set_u32(cell + 0xc0, world_space);
        let list = if case.word(1) == NO_LIST {
            e.map(0, 0x1000);
            0
        } else {
            let ids: Vec<u32> = (0..case.word(1)).map(|i| ID_BASE + i).collect();
            array(e, &ids, 12)
        };
        let key = if interior { 0x1111 } else { CELL_KEY };
        let other = array(e, &[ID_BASE], 4);
        let mut held = vec![(key + 37, other)];
        if case.word(2) != 0 {
            held.insert(0, (key, list));
        }
        let cells = dirty(e, 0x10);
        fill_map(e, cells, CELL_MAP, 37, &held);
        let this = references_map_of(e, case.word(3) != 0, cells);
        fill_map(e, this + 0x10, CELL_MAP, 37, &held);
        vec![this, cell, case.word(4)]
    }

    #[test]
    fn load_references_for_cell() {
        Diff::new(entry!(
            0x0085_2d20,
            references_map::load_references_for_cell(Ptr<_>, Ptr<_>, u32)
        ))
        .family(&engine_typed::cell_refs::CELL_REFS)
        // `LoadChangedReference` is load_changed_reference's own test, direct.
        .goes_by_address(&[0x00852e40])
        .translation_calls_plainly(&[0x0043_8690])
        .over_without_save(
            &[
                Input::Flag,
                Input::Of(&[0, 1, 3, 10, NO_LIST]),
                Input::Flag,
                Input::Flag,
                Input::Of(&[0x3000, 0]),
            ],
            load_references_words,
        )
        .run()
        .assert_same();
    }
}

// ---- The save family's remaining natives ----

/// A `Ret` holding only an `f64` in `ST0`.
fn ret_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// A double at `addr` that logs its first `n` words under `tag` (then `tag + 1`, ...) and answers
/// `answer`.
fn logging_at(e: &mut Engine, addr: u32, tag: u32, n: usize, answer: u32) {
    e.register_double(addr, move |e, a| {
        for (i, word) in a.iter().take(n).enumerate() {
            log(e, tag + i as u32, *word);
        }
        ret(answer)
    });
}

/// Leaves `Ret::default` at every address.
fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, |_, _| Ret::default());
    }
}

/// The pages and the singleton pointers the save family's global data reads.
fn save_world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x1000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x0101_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x1000, 0);
    let tes = e.mem.alloc(0x100);
    let player = e.mem.alloc(0x100);
    let handler = e.mem.alloc(0x300);
    let manager = e.mem.alloc(0x10);
    let save_load = e.mem.alloc(0x30);
    e.mem.set_u32(0x011d_ea10, tes);
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_u32(0x011c_3f2c, handler);
    e.mem.set_u32(0x011f_1958, manager);
    e.mem.set_u32(0x011d_df38, save_load);
}

/// `SaveGameWarning` (cdecl, variadic): with a save/load game it hands the format and the argument
/// list to `0084ab00`, without one it does nothing; the list is freed either way.
#[test]
fn defines_00845cc0_save_game_warning() {
    Diff::new((0x0084_5cc0, save::defines::save_game_warning as AbiFn))
        .inputs(&[Input::Flag, Input::Word, Input::Word])
        .setup(|e, case| {
            e.map(LOG, 0x100);
            e.map(0x011d_d000, 0x1000);
            e.mem
                .set_u32(0x011d_df38, if case.word(0) == 0 { 0 } else { 0x011d_d100 });
            e.register(0x0084_ab00, |e, a| {
                log(e, 0xab00, a[0]);
                log(e, 0xab01, a[1]);
                log(e, 0xab02, e.mem.u32(a[2]));
                log(e, 0xab03, e.mem.u32(a[2] + 4));
                ret(0)
            });
            vec![0x0107_0000, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The print (variadic): the format and no value (a one-word list on the stack), then three values
/// (a three-word list), and the print's `EAX` passes on.
#[test]
fn global_data_0084cbd0_print_entry() {
    Diff::new((0x0084_cbd0, save::global_data::print_entry as AbiFn))
        .inputs(&[Input::Of(&[0x0107_0000, 0xffff_ffff])])
        .setup(|e, case| {
            e.map(LOG, 0x100);
            e.register(0x00ec_be60, |e, a| {
                log(e, 0xbe60, a[0]);
                ret(a[0] ^ 0x5a)
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new((0x0084_cbd0, save::global_data::print_entry as AbiFn))
        .inputs(&[
            Input::Of(&[0x0107_0000]),
            Input::Word,
            Input::Of(&[0, 0xffff_ffff]),
            Input::Word,
        ])
        .setup(|e, case| {
            e.map(LOG, 0x100);
            e.register(0x00ec_be60, |e, a| {
                log(e, 0xbe60, a[0]);
                for i in 0..3 {
                    log(e, 0xbe61 + i, e.mem.u32(a[1] + 4 * i));
                }
                ret(0)
            });
            case.words()
        })
        .run()
        .assert_same();
}

/// `SaveGameWarningFunction`: the history at +0x1c gets the format and the argument list.
#[test]
fn game_0084ab00_save_game_warning_function() {
    Diff::new(entry!(
        0x0084ab00,
        save::game::bgssaveloadgame_save_game_warning_function(Ptr, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        logging_at(e, 0x0084_e020, 0xe020, 3, 0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x1c, case.word(0));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `CancelInitPackageLocations`: the actor's form id (the leaf's word at +0xc) removed from the
/// package location map at +0x34.
#[test]
fn game_0084a580_cancel_init_package_locations() {
    Diff::new(entry!(
        0x0084a580,
        save::game::bgssaveloadgame_cancel_init_package_locations(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        logging_at(e, 0x0040_5430, 0x5430, 2, 0);
        let this = e.mem.alloc(0x40);
        let actor = e.mem.alloc(0x10);
        e.mem.set_u32(actor + 0xc, case.word(0));
        vec![this, actor]
    })
    .run()
    .assert_same();
}

/// `QueueSubBuffer`: the map at +0x14 gets the three words.
#[test]
fn game_0084a810_queue_sub_buffer() {
    Diff::new(entry!(
        0x0084a810,
        save::game::bgssaveloadgame_queue_sub_buffer(Ptr, u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        logging_at(e, 0x0086_52f0, 0x52f0, 4, 0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x14, case.word(0));
        vec![this, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// `AddChangedFormID`: the old id mapped to the new one, with a warning (and the old value read)
/// when it was already mapped.
#[test]
fn game_0084aa30_add_changed_form_id() {
    Diff::new(entry!(
        0x0084aa30,
        save::game::bgssaveloadgame_add_changed_form_id(Ptr, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        let found = case.word(0) & 1;
        e.register_double(0x0085_3130, move |e, a| {
            log(e, 0x3130, a[1]);
            if found != 0 {
                e.mem.set_u32(a[2], 0xdead_0000 ^ a[1]);
            }
            ret(found)
        });
        logging_at(e, 0x0084_4700, 0x4700, 3, 0);
        logging_at(e, 0x0084_5cc0, 0x5cc0, 4, 0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, 0x7000);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `QueueInitPackageLocations`: the actor's process value at slot 0xc is above 0.0 (or not, or a
/// NaN) and the actor is put in the package location map under its form id.
#[test]
fn game_0084a520_queue_init_package_locations() {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const VT: u32 = 0x00ff_3000;
    Diff::new(entry!(
        0x0084a520,
        save::game::bgssaveloadgame_queue_init_package_locations(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[
        0,
        0x3ff0_0000,
        0x8000_0000,
        0x7ff8_0000,
        0xbf80_0000,
    ])])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_u32(ZERO_DOUBLE, 0);
        e.mem.set_u32(ZERO_DOUBLE + 4, 0);
        logging_at(e, 0x0084_4700, 0x4700, 3, 0);
        let process = e.mem.alloc(0x120);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(process + 0x100, vtable);
        e.mem.set_u32(vtable + 0xc, VT + 0xc);
        let value = f64::from_bits(u64::from(case.word(0)) << 32);
        e.register_double(VT + 0xc, move |e, a| {
            log(e, 0x100c, a[1]);
            ret_st0(value)
        });
        e.register_double(0x0041_81e0, move |e, a| {
            log(e, 0x81e0, a[0]);
            ret(process)
        });
        let actor = e.mem.alloc(0x10);
        e.mem.set_u32(actor + 0xc, 0x1234);
        vec![e.mem.alloc(0x40), actor]
    })
    .run()
    .assert_same();
}

/// `SavePluginList`: the compiled file count as one byte and each file's name, through the save
/// game buffer, then the buffer saved to the file and destroyed.
#[test]
fn game_00847590_save_plugin_list() {
    Diff::new(entry!(
        0x00847590,
        save::game::bgssaveloadgame_save_plugin_list(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, case| {
        e.map(LOG, 0x100);
        e.map(0x011c_3000, 0x1000);
        let count = case.word(0);
        let buffer = e.mem.alloc(0x20);
        let handler = e.mem.alloc(0x10);
        e.mem.set_u32(0x011c_3f2c, handler);
        e.register_double(0x0086_5bd0, move |e, a| {
            log(e, 0x5bd0, a[0]);
            e.mem.set_u32(a[0], 0x5b);
            ret(buffer)
        });
        e.register_double(0x0051_f550, move |e, a| {
            log(e, 0xf550, a[0]);
            ret(count)
        });
        e.register(0x0086_5e50, |e, a| {
            log(e, 0x5e50, a[0]);
            log(e, 0x5e51, u32::from(e.mem.u8(a[1])));
            log(e, 0x5e52, a[2]);
            ret(0)
        });
        e.register(0x0046_5010, |e, a| {
            log(e, 0x5010, a[1]);
            ret(0x6000 + a[1])
        });
        e.register(0x0089_1170, |e, a| {
            log(e, 0x1170, a[0]);
            ret(0x6100 + a[0])
        });
        e.register(0x0086_5e70, |e, a| {
            log(e, 0x5e70, a[1]);
            ret(0)
        });
        e.register(0x0086_5c40, |e, a| {
            log(e, 0x5c40, a[0]);
            log(e, 0x5c41, a[1]);
            ret(0)
        });
        e.register(0x0086_5c10, |e, a| {
            log(e, 0x5c10, a[0]);
            ret(0)
        });
        vec![e.mem.alloc(0x40), case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BGSSaveGameBuffer::SaveData` for a rotation: the quaternion `00a6df40` makes from the matrix
/// on the stack, saved as 16 bytes through `00865e50`.
#[test]
fn savegame_buffer_00865ee0_save_data() {
    Diff::new(entry!(
        0x00865ee0,
        save::savegame_buffer::bgs_save_game_buffer_save_data(Ptr, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        stand_ins(e);
        e.register(APPEND, |e, a| {
            log(e, 0x5570, a[0]);
            log(e, 0x5571, e.mem.u32(a[1]));
            log(e, 0x5572, a[2]);
            ret(0)
        });
        e.register(0x00a6_df40, |e, a| {
            log(e, 0xdf40, a[1]);
            for i in 0..4 {
                e.mem.set_u32(a[0] + 4 * i, a[1] ^ (0x1111_1111 * (i + 1)));
            }
            Ret::default()
        });
        vec![e.mem.alloc(0x20), case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The world of the two `NiTMap` scalar deleting destructors: a map with a bucket table, the
/// remove-all and the frees doubled.
fn global_map_destructor_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    e.map(LOG, 0x100);
    logging_at(e, 0x0043_8af0, 0x8af0, 1, 0);
    logging_at(e, 0x00aa_10f0, 0x10f0, 1, 0);
    logging_at(e, 0x0040_1030, 0x1030, 1, 0);
    let this = e.mem.alloc(0x20);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(this + 8, table);
    vec![this, case.word(0)]
}

/// `NiTMap<TESGlobal *,bool>`'s and its base's scalar deleting destructors: the map emptied, the
/// table freed, and the block freed when bit 0 of the flags is set.
#[test]
fn global_map_scalar_deleting_destructors() {
    Diff::new(entry!(
        0x0084d270,
        save::global_data::ni_t_map_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(global_map_destructor_words)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084d480,
        save::global_data::ni_t_map_base_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(global_map_destructor_words)
    .run()
    .assert_same();
}

/// The world of `UnloadForm`: the form's vtable and id, the game's two maps, an entry of the
/// changes map, and a double for each callee whose answer a scenario picks.
///
/// The scenarios: 0 the load flag set without force (return); 1 with force but the data handler
/// clearing (return); 2 `00849a90` says no (return); 3 no entry (return); 4 an entry with a stored
/// buffer (warning); 5 remaining flags already known and cleared (return); 6 the same flags but
/// not cleared (saved); 7 a reference kind 5 with a cell that passes the test; 8 kind 6 (the id
/// also set in the references map); 9 kind 5 without a cell but with a worldspace; 10 kind 6 the
/// same; 11 kind 5 with a cell that fails the test and no worldspace (warning); 12 a non-reference
/// with no flags left.
fn unload_form_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    // (loading, force, clearing, can unload, entry, header flags, clear answer, kind, cell,
    // cell test, worldspace)
    let scenario = match case.word(0) {
        0 => (1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0),
        1 => (1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0),
        2 => (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        3 => (0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0),
        4 => (0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0),
        5 => (0, 0, 0, 1, 2, 1, 1, 0, 0, 0, 0),
        6 => (0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 0),
        7 => (0, 0, 0, 1, 2, 0, 0, 5, 1, 1, 0),
        8 => (0, 0, 0, 1, 2, 0, 0, 6, 1, 1, 0),
        9 => (0, 0, 0, 1, 2, 0, 0, 5, 0, 0, 1),
        10 => (0, 0, 0, 1, 2, 0, 0, 6, 0, 0, 1),
        11 => (0, 0, 0, 1, 2, 0, 0, 5, 1, 0, 0),
        _ => (0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0),
    };
    let (loading, force, clearing, can_unload, entry, header, clear, kind, cell, cell_test, world) =
        scenario;
    e.map(LOG, 0x100);
    for page in [0x011c_3000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    let handler = e.mem.alloc(0x10);
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(0x011c_3f2c, handler);
    e.mem.set_u32(0x011d_e134, manager);
    let header_word = e.mem.alloc(4);
    e.mem.set_u32(header_word, header);
    let entry_block = e.mem.alloc(0x10);
    e.mem
        .set_u32(entry_block, if header == 0 { 0 } else { 0x55 });
    if entry == 1 {
        e.mem.set_u32(entry_block + 4, 0x1234);
    }
    let this = e.mem.alloc(0x300);
    let changes = e.mem.alloc(0x10);
    let refs_map = e.mem.alloc(0x30);
    e.mem.set_u32(this, changes);
    e.mem.set_u32(this + 0x10, refs_map);
    let vtable = e.mem.alloc(0x200);
    e.register(0x00ff_4054, |e, a| {
        log(e, 0x4054, a[0]);
        ret(0)
    });
    e.register(0x00ff_4080, |e, a| {
        log(e, 0x4080, a[0]);
        ret(0)
    });
    e.register(0x00ff_4130, |e, a| {
        log(e, 0x4130, a[0]);
        ret(0x9000)
    });
    e.register(0x00ff_41f4, |e, a| {
        log(e, 0x41f4, a[0]);
        ret(0x9100)
    });
    for slot in [0x54u32, 0x80, 0x130, 0x1f4] {
        e.mem.set_u32(vtable + slot, 0x00ff_4000 + slot);
    }
    let form = e.mem.alloc(0x20);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, 0x321);

    logging_at(e, 0x0040_4eb0, 0x4eb0, 2, 0);
    logging_at(e, 0x0040_4ee0, 0x4ee0, 1, 0);
    e.register_double(0x0042_ce10, move |e, a| {
        log(e, 0xce10, a[0]);
        ret(loading)
    });
    e.register_double(0x0042_26e0, move |e, a| {
        log(e, 0x26e0, a[0]);
        ret(clearing)
    });
    e.register_double(0x0084_9a90, move |e, a| {
        log(e, 0x9a90, a[0]);
        log(e, 0x9a91, a[1]);
        ret(can_unload)
    });
    let entry_answer = if entry == 0 { 0 } else { entry_block };
    e.register_double(0x009a_4250, move |e, a| {
        log(e, 0x4250, a[0]);
        log(e, 0x4251, a[1]);
        ret(entry_answer)
    });
    logging_at(e, 0x0084_5cc0, 0x5cc0, 4, 0);
    logging_at(e, 0x0086_59c0, 0x59c0, 1, 0);
    logging_at(e, 0x0085_1110, 0x1110, 1, 7);
    logging_at(e, 0x0040_1170, 0x1170, 1, 0x39);
    logging_at(e, 0x0086_5ad0, 0x5ad0, 5, 0);
    logging_at(e, 0x0050_f9c0, 0xf9c0, 2, 0);
    e.register_double(0x0042_8110, move |e, a| {
        log(e, 0x8110, a[0]);
        e.mem.set_u32(a[1], header_word);
        ret(header_word)
    });
    e.register(0x008c_71b0, |e, a| {
        log(e, 0x71b0, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register_double(0x0084_5a80, move |e, a| {
        log(e, 0x5a80, a[1]);
        log(e, 0x5a81, a[2]);
        ret(clear)
    });
    e.register_double(0x0084_eb80, move |e, a| {
        log(e, 0xeb80, a[0]);
        ret(kind)
    });
    logging_at(e, 0x0086_6570, 0x6570, 2, 0);
    let cell_block = e.mem.alloc(0x10);
    e.mem.set_u32(cell_block + 0xc, 0x456);
    e.register_double(0x008d_6f30, move |e, a| {
        log(e, 0x6f30, a[0]);
        ret(if cell == 0 { 0 } else { cell_block })
    });
    let world_block = e.mem.alloc(0x10);
    e.mem.set_u32(world_block + 0xc, 0x789);
    e.register_double(0x0057_5d70, move |e, a| {
        log(e, 0x5d70, a[0]);
        ret(if world == 0 { 0 } else { world_block })
    });
    e.register_double(0x0042_5fd0, move |e, a| {
        log(e, 0x5fd0, a[0]);
        ret(cell_test)
    });
    logging_at(e, 0x0085_2c00, 0x2c00, 4, 0);
    logging_at(e, 0x0084_4700, 0x4700, 3, 0);
    logging_at(e, 0x0085_2950, 0x2950, 3, 0);
    logging_at(e, 0x0086_5c10, 0x5c10, 1, 0);
    vec![this, form, force]
}

#[test]
fn game_00849730_unload_form() {
    Diff::new(entry!(
        0x00849730,
        save::game::bgssaveloadgame_unload_form(Ptr, Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .setup(unload_form_words)
    .run()
    .assert_same();
}

/// The doubles of one location save: the buffer's two writers, the `TES` getters, the player's
/// world and position.
fn location_doubles(e: &mut Engine) {
    e.register(0x0086_5e50, |e, a| {
        log(e, 0x5e50, e.mem.u32(a[1]));
        log(e, 0x5e51, a[2]);
        ret(0)
    });
    e.register(0x0086_5df0, |e, a| {
        log(e, 0x5df0, a[1]);
        ret(0)
    });
    e.register(0x004f_d3e0, |e, a| {
        log(e, 0xd3e0, a[0]);
        ret(0x5100)
    });
    e.register(0x0059_bb30, |e, a| {
        log(e, 0xbb30, a[0]);
        ret(0x5200)
    });
    e.register(0x0057_5d70, |_, _| ret(0));
    e.register(0x008d_6f30, |_, _| ret(0x5300));
    let position = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem.set_u32(position + 4 * i, 0x500 + i);
    }
    e.register_double(0x0043_6aa0, move |e, a| {
        log(e, 0x6aa0, a[0]);
        ret(position)
    });
    e.register(0x0078_d6b0, |e, a| {
        log(e, 0xd6b0, a[0]);
        Ret::default()
    });
}

/// `SaveLocationData`: the handler's word at +0x208, the worldspace and `TES` words, the player's
/// worldspace (or its saved form when it has none) and position, then the loading menu's save.
#[test]
fn global_data_0084c490_save_location_data() {
    Diff::new(entry!(
        0x0084c490,
        save::global_data::bgs_save_load_global_data_save_location_data(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 0x6000]),
        Input::Of(&[0, 0x6100]),
        Input::Of(&[0, 0x6200]),
    ])
    .setup(|e, case| {
        save_world(e);
        let handler = e.mem.u32(0x011c_3f2c);
        e.mem.set_u32(handler + 0x208, case.word(0));
        location_doubles(e);
        let world = case.word(1);
        let player_world = case.word(2);
        let saved = case.word(3);
        e.register_double(0x004f_d3e0, move |e, a| {
            log(e, 0xd3e0, a[0]);
            ret(world)
        });
        e.register_double(0x0057_5d70, move |e, a| {
            log(e, 0x5d70, a[0]);
            ret(player_world)
        });
        e.register_double(0x008d_6f30, move |e, a| {
            log(e, 0x6f30, a[0]);
            ret(saved)
        });
        let buffer = e.mem.alloc(0x40);
        vec![buffer]
    })
    .run()
    .assert_same();
}

/// The world of the global data dispatchers: every handler of the save and load matches doubled,
/// the buffer functions, the lists walked empty, and the singletons.
fn global_data_world(e: &mut Engine) {
    save_world(e);
    quiet(
        e,
        &[
            0x004d_5fa0,
            0x0045_9490,
            0x0097_5840,
            0x0099_32d0,
            0x0070_66d0,
            0x0063_eb70,
            0x0066_e6d0,
            0x0083_66e0,
            0x0082_ec40,
            0x0045_34f0,
            0x004d_6020,
            0x0045_95e0,
            0x0097_5930,
            0x0099_3440,
            0x0070_6860,
            0x0063_ecb0,
            0x0066_e750,
            0x0083_68b0,
            0x0082_ec60,
            0x0086_5f20,
            0x0086_5ff0,
            0x0086_4a60,
            0x00aa_1070,
            0x0040_3d30,
            0x0043_8af0,
            0x00aa_10f0,
            0x004b_9ba0,
            0x0040_5430,
        ],
    );
    e.register(0x0046_dd00, |_, _| ret(0x6800));
    e.register(0x0046_1190, |_, _| ret(0));
    e.register(0x0043_b5d0, |_, _| ret(0));
    logging_at(e, 0x0084_5cc0, 0x5cc0, 2, 0);
    location_doubles(e);
}

/// `LoadGlobalData`: each type's handler called (the location, globals and effects loads run
/// their bodies: one saved cell, empty lists), and an unknown type reported and answered false.
#[test]
fn global_data_0084be40_load_global_data() {
    Diff::new(entry!(
        0x0084be40,
        save::global_data::bgs_save_load_global_data_load_global_data(u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 1000, 99])])
    .setup(|e, case| {
        global_data_world(e);
        // Type 1's location load: a cell (type 0x39) and the position saved for it.
        let location = block(e, 0x10, &[0, 0, 0, 0]);
        e.mem.set_u8(location + 4, 0x39);
        let world = block(e, 0x10, &[0, 0, 0, 0]);
        let mut data = std::rc::Rc::new(std::cell::RefCell::new(
            vec![7u32, 3, 4, 10, 20, 30].into_iter(),
        ));
        let data = std::rc::Rc::get_mut(&mut data).unwrap().clone();
        e.register_double(0x0086_4980, move |e, a| {
            for i in 0..a[2] / 4 {
                let w = data.borrow_mut().next().unwrap();
                e.mem.set_u32(a[1] + 4 * i, w);
            }
            Ret::default()
        });
        let ids = std::rc::Rc::new(std::cell::RefCell::new(vec![world, location].into_iter()));
        e.register_double(0x0086_48a0, move |_, _| {
            ret(ids.borrow_mut().next().unwrap())
        });
        e.register(0x0048_39c0, |_, a| {
            ret(if a[0] == 0x000d_a726 { 0 } else { a[0] })
        });
        e.register(0x00ec_43fb, |_, a| ret(a[0]));
        e.register(0x0078_d770, |_, _| Ret::default());
        e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
        e.register(0x008d_6f30, |e, a| ret(e.mem.u32(0x1000) ^ a[0]));
        e.register(0x0043_0830, |e, _| {
            let at = e.mem.alloc(0xc);
            for i in 0..3 {
                e.mem.set_u32(at + 4 * i, 0x11 * (i as u32 + 1));
            }
            ret(at)
        });
        quiet(
            e,
            &[
                0x0093_c200,
                0x0093_cce0,
                0x0093_db60,
                0x0045_8200,
                0x0070_37c0,
                0x0061_cc40,
                0x0045_2580,
                0x0045_7d70,
                0x0054_5cb0,
                0x0054_ca90,
                0x0045_4450,
                0x0045_39a0,
                0x0086_8d70,
                0x00c4_59d0,
                0x0095_f530,
                0x0040_3df0,
                0x00ec_8d08,
                0x00ec_be60,
                0x0040_6d90,
                0x0040_8d60,
                0x0058_6260,
                0x0058_7510,
                0x0058_5b30,
                0x0046_1330,
                0x0046_1c20,
                0x0040_8da0,
                0x0048_cee0,
                0x00ec_7750,
                0x0045_5600,
            ],
        );
        e.register(0x0058_7510, |_, _| ret(0));
        e.register(0x0058_6260, |_, _| ret(0));
        e.register(0x0046_1c20, |_, a| {
            ret(if a[4] == 1 { 0x0c00_0000 } else { 0 })
        });
        e.register(0x0054_5cb0, |_, _| ret(1));
        vec![case.word(0), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();
}

/// `SaveGlobalData`: each type's handler called (the location, globals and effects saves run
/// their bodies: an empty list each), and an unknown type reported and answered false.
#[test]
fn global_data_0084bcd0_save_global_data() {
    Diff::new(entry!(
        0x0084bcd0,
        save::global_data::bgs_save_load_global_data_save_global_data(u32, u32) -> bool
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 1000, 99])])
    .setup(|e, case| {
        global_data_world(e);
        vec![case.word(0), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();
}
