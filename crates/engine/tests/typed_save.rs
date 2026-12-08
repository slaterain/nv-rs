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
//! What stands in: the other vtable's slots. The save buffer's append (`00865570`) and the
//! allocator (`00401000`) run as they are, on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save::{self, refs};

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
    e.register(0x0042_4940, |_, _| ret(0));
    e.mem.set_u32(DATA_HANDLER, 0x0123_4560);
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

// ---- The references map ----

/// The references map's extra callees: the allocator, memset, the maps' RemoveAll, the free, the
/// array helpers and the world-coordinate key.
fn references_stand_ins(e: &mut Engine) {
    stand_ins(e);
    for address in [
        0x00aa_1070u32,
        0x0040_3d30,
        0x0043_8af0,
        0x00aa_10f0,
        0x0085_28d0,
        0x0085_2950,
        0x009a_4320,
        0x0058_7440,
        0x0040_5430,
        0x0042_5fd0,
        0x004b_9ba0,
        0x0054_4c30,
        0x0054_4c60,
        0x0054_ddd0,
        0x0058_7410,
        0x006a_7ad0,
        0x006b_8310,
    ] {
        e.register(address, extra_slot);
    }
    e.register(0x00aa_1070, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1000).max(4)))
    });
    e.register(0x0040_1000, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1000).max(4)))
    });
    // The initializers store the game's real vtable addresses: mapped, with the stand-ins in
    // their slots, so a map they made can be used.
    for vtable in [
        0x0107_fef4u32,
        0x0108_0028,
        0x0108_0048,
        0x0108_0068,
        0x0108_0088,
        0x0108_00a8,
        0x0108_00c8,
    ] {
        e.map(vtable & !0xfff, 0x1000);
        for slot in [0u32, 4, 8, 0xc, 0x14] {
            e.mem.set_u32(vtable + slot, VT_FN + slot);
        }
    }
    // The references map's vtable: slot 0 deletes, the hash is the key's low bit (bucket 0 or 1)
    // and the compare is key equality.
    e.register(VT_FN, |_, _| Ret::default());
    e.register(VT_FN + 4, |_, a| ret(a[1] & 1));
    e.register(VT_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    // The third map's walk: one position, then the end, with a value to delete.
    e.register(0x006b_7f20, |e, a| {
        if e.mem.u32(a[1]) != 0 {
            e.mem.set_u32(a[3], e.mem.u32(OBJECT));
        }
        e.mem.set_u32(a[1], 0);
        Ret::default()
    });
}

/// The stand-in for the references map's other callees: logs its first word, answers the
/// object kept at [`OBJECT`] (a mapped block with a vtable).
fn extra_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xee, a.first().copied().unwrap_or(0));
    ret(e.mem.u32(OBJECT))
}

/// The word the callees answer from: a mapped object.
const OBJECT: u32 = LOG + 0x3000;
/// A word a double leaves for another to read in the same run.
const MARK: u32 = LOG + 0x2000;

/// A mapped object with a vtable of stand-in slots; its +0xc word is 1, the key the maps hold.
fn object(e: &mut Engine) -> u32 {
    let vt = other_vtable(e);
    block(e, 0x40, &[vt, 0, 0, 1, 0, 0, 0, 0])
}

/// An array (or list) of `entries`: the vtable at +0, the buffer at +4, the count at +8.
fn array(e: &mut Engine, entries: &[u32]) -> u32 {
    let vt = other_vtable(e);
    let buffer = block(e, 4 * entries.len().max(1) as u32, entries);
    block(e, 0x10, &[vt, buffer, entries.len() as u32, 0])
}

/// A map of 0x25 buckets with one entry in bucket 1 (the hash is the key's low bit): `key` to
/// `value`.
fn references_hash_map(e: &mut Engine, vt: u32, key: u32, value: u32) -> u32 {
    let map = block(e, 0x10, &[vt, 0x25, 0, 1]);
    let table = e.mem.alloc(4 * 0x25);
    e.mem.set_u32(map + 8, table);
    let node = block(e, 0xc, &[0, key, value]);
    e.mem.set_u32(table + 4, node);
    map
}

/// A references map: at +0 and +0x10 the maps holding arrays, at +0x20 the worlds map whose
/// world holds a cells map whose cell holds an empty list.
fn references_map(e: &mut Engine) -> u32 {
    let kept = object(e);
    e.mem.set_u32(OBJECT, kept);
    let vt = other_vtable(e);
    let list = array(e, &[]);
    let cells = references_hash_map(e, vt, 1, list);
    let worlds = references_hash_map(e, vt, 1, cells);
    let this = block(e, 0x30, &[0; 12]);
    let first_array = array(e, &[0]);
    let first = references_hash_map(e, vt, 1, first_array);
    let second_array = array(e, &[0]);
    let second = references_hash_map(e, vt, 1, second_array);
    for (offset, map) in [(0u32, first), (0x10, second), (0x20, worlds)] {
        for word in 0..4 {
            let w = e.mem.u32(map + 4 * word);
            e.mem.set_u32(this + offset + 4 * word, w);
        }
    }
    this
}

#[test]
fn references_map_00852840() {
    Diff::new(entry!(
        0x00852840,
        save::references_map::fn_00852840(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853030() {
    Diff::new(entry!(
        0x00853030,
        save::references_map::fn_00853030(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853060() {
    Diff::new(entry!(
        0x00853060,
        save::references_map::fn_00853060(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853090() {
    Diff::new(entry!(
        0x00853090,
        save::references_map::fn_00853090(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853470() {
    Diff::new(entry!(
        0x00853470,
        save::references_map::fn_00853470(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_008534a0() {
    Diff::new(entry!(
        0x008534a0,
        save::references_map::fn_008534a0(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_008534d0() {
    Diff::new(entry!(
        0x008534d0,
        save::references_map::fn_008534d0(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852a10() {
    Diff::new(entry!(
        0x00852a10,
        save::references_map::bgs_cell_numeric_id_array_map_remove_reference(Ptr, u32, u32)
    ))
    .family(&save::SAVE)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0), c.word(1)]
    })
    .ignore_calls(&[0x009a_3830])
    .run()
    .assert_same();
}

#[test]
fn references_map_00852c00() {
    Diff::new(entry!(
        0x00852c00,
        save::references_map::fn_00852c00(Ptr, u32, u32, u32)
    ))
    .family(&save::SAVE)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852cd0() {
    Diff::new(entry!(
        0x00852cd0,
        save::references_map::bgs_save_load_references_map_remove_reference(Ptr, u32, u32, u32)
    ))
    .family(&save::SAVE)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852e40() {
    Diff::new(entry!(
        0x00852e40,
        save::references_map::bgs_save_load_references_map_load_changed_reference(Ptr, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let game = block(e, 0x20, &[0x8000, 0, 0, 0, 0, 0, 0, 0x1234]);
        e.mem.set_u32(SAVE_LOAD_GAME, game);
        // An entry per id class: none for the ids past 6, a missing buffer for 4.
        let entries = e.mem.alloc(0x70);
        for id in 0..7u32 {
            e.mem.set_u32(entries + id * 0x10, 0x1234);
            e.mem
                .set_u32(entries + id * 0x10 + 4, if id == 4 { 0 } else { 0x9000 });
        }
        e.register_double(0x009a_4250, move |e, a| {
            let id = a[1];
            e.mem.set_u32(MARK, id);
            if id < 7 { entries + id * 0x10 } else { 0 }.into_ret()
        });
        // 1 and 4 are created references, 2, 5 and 6 moved ones, 3 another kind.
        e.register(0x0084_e730, |e, a| {
            let _ = a;
            match e.mem.u32(MARK) {
                1 | 4 => 5u32,
                3 => 4,
                _ => 6,
            }
            .into_ret()
        });
        e.register(0x0086_6390, |_, _| 0x8800u32.into_ret());
        e.register(0x0084_e930, |_, _| Ret::default());
        e.register(0x0084_f8e0, |e, _| {
            if e.mem.u32(MARK) == 1 { 0x4321u32 } else { 0 }.into_ret()
        });
        // The reference LoadForm gets is readable, with an id the changes map doesn't hold.
        e.map(0x4000, 0x1000);
        e.mem.set_u32(0x4321 + 0xc, 8);
        e.register(0x0042_ce10, |_, _| 0u32.into_ret());
        // 0084e020 is native now: its notes setting is off, so it adds nothing.
        let notes_setting = e.mem.alloc(4);
        e.mem.set_u8(notes_setting, 0);
        e.register_double(0x0040_8d60, move |_, _| notes_setting.into_ret());
        e.register(0x0084_e6a0, |e, a| {
            let id = e.mem.u32(MARK);
            e.mem.set_u32(a[1], if id == 6 { 0 } else { 0x700 });
            e.mem.set_u32(a[2], 0x710);
            (id != 5).into_ret()
        });
        e.register(0x0084_3750, |_, _| Ret::default());
        e.register(0x0084_38b0, |_, _| Ret::default());
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853240() {
    Diff::new(entry!(
        0x00853240,
        save::references_map::delete_item(Ptr, Ptr)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let item = block(e, 0x10, &[c.word(0), 0, 0, 0]);
        vec![this, item]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853270() {
    Diff::new(entry!(
        0x00853270,
        save::references_map::fn_00853270(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853370() {
    Diff::new(entry!(
        0x00853370,
        save::references_map::fn_00853370(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_008530c0() {
    Diff::new(entry!(
        0x008530c0,
        save::references_map::fn_008530c0(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852fa0() {
    Diff::new(entry!(
        0x00852fa0,
        save::references_map::fn_00852fa0(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852fd0() {
    Diff::new(entry!(
        0x00852fd0,
        save::references_map::fn_00852fd0(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00853000() {
    Diff::new(entry!(
        0x00853000,
        save::references_map::fn_00853000(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        let _ = c;
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn references_map_00852810() {
    Diff::new(entry!(0x00852810, save::references_map::fn_00852810(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00852a70() {
    Diff::new(entry!(0x00852a70, save::references_map::fn_00852a70(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00853210() {
    Diff::new(entry!(0x00853210, save::references_map::fn_00853210(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00853340() {
    Diff::new(entry!(0x00853340, save::references_map::fn_00853340(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00853440() {
    Diff::new(entry!(0x00853440, save::references_map::fn_00853440(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_008531b0() {
    Diff::new(entry!(0x008531b0, save::references_map::fn_008531b0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_008532e0() {
    Diff::new(entry!(0x008532e0, save::references_map::fn_008532e0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_008533e0() {
    Diff::new(entry!(0x008533e0, save::references_map::fn_008533e0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00852870() {
    Diff::new(entry!(0x00852870, save::references_map::fn_00852870(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00852b60() {
    Diff::new(entry!(0x00852b60, save::references_map::fn_00852b60(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00852ae0() {
    Diff::new(entry!(0x00852ae0, save::references_map::fn_00852ae0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, c| {
            references_stand_ins(e);
            let this = references_map(e);
            let _ = c;
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn references_map_00852d20() {
    Diff::new(entry!(
        0x00852d20,
        save::references_map::bgs_save_load_references_map_load_references_for_cell(Ptr, Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        references_stand_ins(e);
        let this = references_map(e);
        e.register(0x0042_5fd0, |_, _| false.into_ret());
        e.register(0x0054_4c30, |_, _| 3u32.into_ret());
        e.register(0x0054_4c60, |_, _| 4u32.into_ret());
        e.register(0x0058_7410, |_, _| 1u32.into_ret());
        e.register(0x0054_ddd0, |e, _| e.mem.u32(OBJECT).into_ret());
        e.register(0x0058_7440, |_, _| 1u32.into_ret());
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
