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
    for page in [0x011c_3000, 0x011d_d000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(DATA_HANDLER, 0x0123_4560);
    e.register(APPEND, |e, a| {
        log(e, 0x5570, a[0]);
        let bytes = e.mem.u32(a[1]) & 0x00ff_ffff;
        log(e, 0x5571, bytes);
        log(e, 0x5572, a[2]);
        log(e, 0x5573, a[3]);
        ret(0)
    });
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
    block(e, 0x14, &[0x0108_2324, 0, 0, 0, 0])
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

/// The bucket-table initializers and the wrappers `BGSSaveLoadReferencesMap`'s constructor builds,
/// and the item delete. Every function is straight-line integer and pointer work: one case per
/// function reaches everywhere; the bucket count is swept over none, one, two and the game's 0x25.
mod references_map_tests {
    use super::*;

    const ALLOCATE: u32 = 0x00aa_1070;
    const MEMSET: u32 = 0x0040_3d30;
    const ITEM_DELETE: u32 = 0x006b_8310;
    const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
    const FREE: u32 = 0x00aa_10f0;
    const OPERATOR_DELETE: u32 = 0x0040_1030;

    /// The allocator and `memset` the bucket tables call, the item's release and the destructors'
    /// map-empty, free and `operator delete`.
    fn doubles(e: &mut Engine) {
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMSET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, (a[1] & 0xff) as u8);
            }
            Ret::default()
        });
        e.register(ITEM_DELETE, |_, _| Ret::default());
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(FREE, |_, _| Ret::default());
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
    }

    /// A 0x40-byte object whose word at +0xc starts as `pre`.
    fn object(e: &mut Engine, pre: u32) -> u32 {
        doubles(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, pre);
        this
    }

    /// (the object, the bucket count).
    fn bucket_table_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        let this = object(e, case.word(1));
        vec![this, case.word(0)]
    }

    /// (the object).
    fn single_word(e: &mut Engine, case: &Case) -> Vec<u32> {
        vec![object(e, case.word(0))]
    }

    /// (the object, the item): the item's word at +8 starts as the case's.
    fn delete_item_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        doubles(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, case.word(1));
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(item + 8, case.word(0));
        vec![this, item]
    }

    const BUCKETS: &[u32] = &[0, 1, 2, 0x25];
    const PRES: &[u32] = &[0, 5, 0xffff_ffff];

    #[test]
    fn delete_item_clears_and_releases() {
        Diff::new(entry!(
            0x0085_3240,
            references_map::delete_item(Ptr<_>, Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff]), Input::Of(&[0, 7])])
        .setup(delete_item_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_bucket_table_88() {
        Diff::new(entry!(
            0x0085_30c0,
            references_map::new_bucket_table_88(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_bucket_table_a8() {
        Diff::new(entry!(
            0x0085_3270,
            references_map::new_bucket_table_a8(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_bucket_table_c8() {
        Diff::new(entry!(
            0x0085_3370,
            references_map::new_bucket_table_c8(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_map_28() {
        Diff::new(entry!(
            0x0085_2fa0,
            references_map::new_map_28(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_map_48() {
        Diff::new(entry!(
            0x0085_2fd0,
            references_map::new_map_48(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_map_68() {
        Diff::new(entry!(
            0x0085_3000,
            references_map::new_map_68(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(BUCKETS), Input::Of(PRES)])
        .setup(bucket_table_words)
        .run()
        .assert_same();
    }

    #[test]
    fn new_cell_numeric_id_array_map() {
        Diff::new(entry!(
            0x0085_2810,
            references_map::new_cell_numeric_id_array_map(Ptr<_>) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(PRES)])
        .setup(single_word)
        .run()
        .assert_same();
    }

    #[test]
    fn new_references_map() {
        Diff::new(entry!(
            0x0085_2a70,
            references_map::new_references_map(Ptr<_>) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(PRES)])
        .setup(single_word)
        .run()
        .assert_same();
    }

    /// A 0x10-byte object whose bucket-table word at +8 starts as the case's.
    fn destroy_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        doubles(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, case.word(0));
        vec![this]
    }

    const TABLES: &[u32] = &[0, 0x7700, 0xffff_ffff];

    #[test]
    fn destroy_bucket_table_88() {
        Diff::new(entry!(
            0x0085_3210,
            references_map::destroy_bucket_table_88(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES)])
        .setup(destroy_words)
        .run()
        .assert_same();
    }

    #[test]
    fn destroy_bucket_table_a8() {
        Diff::new(entry!(
            0x0085_3340,
            references_map::destroy_bucket_table_a8(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES)])
        .setup(destroy_words)
        .run()
        .assert_same();
    }

    #[test]
    fn destroy_bucket_table_c8() {
        Diff::new(entry!(
            0x0085_3440,
            references_map::destroy_bucket_table_c8(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES)])
        .setup(destroy_words)
        .run()
        .assert_same();
    }

    #[test]
    fn destroy_map_28() {
        Diff::new(entry!(0x0085_31b0, references_map::destroy_map_28(Ptr<_>)))
            .family(&save::SAVE)
            .inputs(&[Input::Of(TABLES)])
            .setup(destroy_words)
            .run()
            .assert_same();
    }

    #[test]
    fn destroy_map_48() {
        Diff::new(entry!(0x0085_32e0, references_map::destroy_map_48(Ptr<_>)))
            .family(&save::SAVE)
            .inputs(&[Input::Of(TABLES)])
            .setup(destroy_words)
            .run()
            .assert_same();
    }

    #[test]
    fn destroy_map_68() {
        Diff::new(entry!(0x0085_33e0, references_map::destroy_map_68(Ptr<_>)))
            .family(&save::SAVE)
            .inputs(&[Input::Of(TABLES)])
            .setup(destroy_words)
            .run()
            .assert_same();
    }

    /// (the object, the flags): the object's bucket-table word at +8 starts as the case's; bit 0 of
    /// the flags makes the scalar deleting destructor delete it, the other bits don't.
    fn scalar_delete_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        doubles(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, case.word(0));
        vec![this, case.word(1)]
    }

    /// The flags: none, bit 0, another bit, and bit 0 with another set.
    const FLAGS: &[u32] = &[0, 1, 2, 3];

    #[test]
    fn delete_cell_numeric_id_array_map() {
        Diff::new(entry!(
            0x0085_2840,
            references_map::delete_cell_numeric_id_array_map(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_map_28() {
        Diff::new(entry!(
            0x0085_3030,
            references_map::delete_map_28(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_map_48() {
        Diff::new(entry!(
            0x0085_3060,
            references_map::delete_map_48(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_map_68() {
        Diff::new(entry!(
            0x0085_3090,
            references_map::delete_map_68(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_bucket_table_88() {
        Diff::new(entry!(
            0x0085_3470,
            references_map::delete_bucket_table_88(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_bucket_table_a8() {
        Diff::new(entry!(
            0x0085_34a0,
            references_map::delete_bucket_table_a8(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    #[test]
    fn delete_bucket_table_c8() {
        Diff::new(entry!(
            0x0085_34d0,
            references_map::delete_bucket_table_c8(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(FLAGS)])
        .setup(scalar_delete_words)
        .run()
        .assert_same();
    }

    // ---- The references map's own destructors and the cell load ----

    const CELL_ARRAY_MAP_REMOVE_ALL: u32 = 0x0085_28d0;
    const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
    const CELL_DATA_X: u32 = 0x0054_4c30;
    const CELL_DATA_Y: u32 = 0x0054_4c60;
    const KEY_FOR_WORLD_COORD: u32 = 0x0058_7410;
    const CELL_WORLD: u32 = 0x0054_ddd0;
    const MAP_VALUE: u32 = 0x009a_4250;
    const MAP_REMOVE_KEY: u32 = 0x0040_5430;
    const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
    const MAP_NEXT_ENTRY: u32 = 0x006b_7f20;

    /// The three bucket tables of `BGSSaveLoadReferencesMap`, at +8, +0x18 and +0x28; the third
    /// map's walk is empty so the destructors stop after the first position.
    fn references_map_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        doubles(e);
        e.register(CELL_ARRAY_MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(MAP_FIRST_POSITION, |_, _| ret(0));
        e.register(MAP_NEXT_ENTRY, |_, _| ret(0));
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, case.word(0));
        e.mem.set_u32(this + 0x18, case.word(1));
        e.mem.set_u32(this + 0x28, case.word(2));
        vec![this]
    }

    /// One cell array map: only its bucket table at +8 matters to its destructor.
    fn cell_array_map_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        doubles(e);
        e.register(CELL_ARRAY_MAP_REMOVE_ALL, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, case.word(0));
        vec![this]
    }

    #[test]
    fn destroy_cell_numeric_id_array_map() {
        Diff::new(entry!(
            0x0085_2870,
            references_map::destroy_cell_numeric_id_array_map(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES)])
        .setup(cell_array_map_words)
        .run()
        .assert_same();
    }

    #[test]
    fn clear_references_map() {
        Diff::new(entry!(
            0x0085_2b60,
            references_map::clear_references_map(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            doubles(e);
            e.register(CELL_ARRAY_MAP_REMOVE_ALL, |_, _| Ret::default());
            let first = case.word(0);
            // A value object whose vtable slot 0 is the test's deleting destructor.
            let value = e.mem.alloc(0x10);
            let value_vtable = e.mem.alloc(4);
            e.mem.set_u32(value_vtable, VT_FN);
            e.mem.set_u32(value, value_vtable);
            e.register(VT_FN, |_, _| ret(0));
            e.register_double(MAP_FIRST_POSITION, move |_, _| ret(first));
            e.register_double(MAP_NEXT_ENTRY, move |e, a| {
                let position = e.mem.u32(a[1]);
                let value = if position == 1 { value } else { 0 };
                e.mem.set_u32(a[3], value);
                e.mem.set_u32(a[1], if position == 1 { 2 } else { 0 });
                ret(0)
            });
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroy_references_map() {
        Diff::new(entry!(
            0x0085_2ae0,
            references_map::destroy_references_map(Ptr<_>)
        ))
        .family(&save::SAVE)
        .inputs(&[Input::Of(TABLES), Input::Of(TABLES), Input::Of(TABLES)])
        .setup(references_map_words)
        .run()
        .assert_same();
    }

    /// A map at `at` (vtable `vt`, a table at +8 and a node for each `entries` pair) as
    /// `NiTMapBase` lays one out. The compare reads `at + 0x40`.
    fn put_map(e: &mut Engine, at: u32, vt: u32, entries: &[(u32, u32)]) {
        e.mem.set_u32(at, vt);
        let table = e.mem.alloc(4);
        e.mem.set_u32(at + 8, table);
        let mut next = 0;
        for &(key, value) in entries {
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node, next);
            e.mem.set_u32(node + 4, key);
            e.mem.set_u32(node + 8, value);
            next = node;
        }
        e.mem.set_u32(table, next);
    }

    /// A cell entry list: its vtable's slot 0 the deleting destructor `VT_FN`, the element base at
    /// +4 (what `00877a30` adds `4 * index` to) and the count at +8 (what `0044ddc0` reads).
    fn put_list(e: &mut Engine, entries: &[u32]) -> u32 {
        let list = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(4);
        e.mem.set_u32(vtable, VT_FN);
        e.mem.set_u32(list, vtable);
        let data = e.mem.alloc(4 * entries.len() as u32 + 4);
        for (i, value) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *value);
        }
        e.mem.set_u32(list + 4, data);
        e.mem.set_u32(list + 8, entries.len() as u32);
        list
    }

    /// The world a cell load sees: the case picks interior or exterior, whether the cell's key is
    /// found in the map, the list and its size, and whether the world's map holds the cell's map.
    fn load_references_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        stand_ins(e);
        e.register(VT_FN, |_, _| ret(0));
        let vt = other_vtable(e);
        e.register(CELL_IS_INTERIOR, |e, a| {
            (e.mem.u32(a[0] + 0x10) != 0).into_ret()
        });
        e.register(CELL_DATA_Y, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
        e.register(CELL_DATA_X, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(KEY_FOR_WORLD_COORD, |_, a| (a[0] ^ (a[1] << 8)).into_ret());
        e.register(CELL_WORLD, |e, a| e.mem.u32(a[0] + 0x1c).into_ret());
        e.register(MAP_VALUE, |_, _| ret(0));
        e.register(MAP_REMOVE_KEY, |_, _| ret(0));
        // A zero list's count (`0044ddc0` on null) reads the word at 8.
        e.map(0, 0x1000);
        e.mem.set_u32(8, 0);
        let this = e.mem.alloc(0x100);
        let cell = e.mem.alloc(0x20);
        let world = e.mem.alloc(0x10);
        e.mem.set_u32(cell + 0xc, case.word(4));
        e.mem.set_u32(cell + 0x14, case.word(5));
        e.mem.set_u32(cell + 0x18, case.word(6));
        e.mem.set_u32(world + 0xc, case.word(7));
        e.mem.set_u32(cell + 0x1c, world);
        let interior = case.word(0) == 0;
        e.mem.set_u32(cell + 0x10, u32::from(interior));
        let list = if case.word(2) == 0 {
            0
        } else {
            put_list(
                e,
                &(0..case.word(1)).map(|i| 0x1000 + i).collect::<Vec<_>>(),
            )
        };
        if interior {
            put_map(e, this + 0x10, vt, &[(case.word(4), list)]);
            e.mem.set_u32(this + 0x50, case.word(3));
        } else {
            let cells = e.mem.alloc(0x44);
            put_map(e, cells, vt, &[(case.word(4), list)]);
            e.mem.set_u32(cells + 0x40, case.word(3));
            put_map(e, this + 0x20, vt, &[(case.word(7), cells)]);
            e.mem.set_u32(this + 0x60, case.word(8));
        }
        vec![this, cell, case.word(9)]
    }

    #[test]
    fn load_references_for_cell() {
        Diff::new(entry!(
            0x0085_2d20,
            references_map::load_references_for_cell(Ptr<_>, Ptr<_>, u32)
        ))
        .families()
        .translation_calls_plainly(&[0x0085_3130])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x55, 0xaa]),
            Input::Of(&[0x12]),
            Input::Of(&[0x34]),
            Input::Of(&[0x77]),
            Input::Flag,
            Input::Of(&[0x99, 0x1122_3344]),
        ])
        .setup(load_references_words)
        .run()
        .assert_same();
    }

    // ---- The cell array map: remove, add and load one reference ----

    const OPERATOR_NEW: u32 = 0x0040_1000;
    const ARRAY_MOVE_ITEMS: u32 = 0x009a_4320;
    const COORDINATE_KEY: u32 = 0x0058_7440;
    const ARRAY_MAP_ADD: u32 = 0x0085_2950;

    const WORLD_KEYS: &[u32] = &[7, 8, 0xffff_ffff];
    const WORLD_REFERENCES: &[u32] = &[0x55, 0x66];

    /// A one-bucket map at `this` (vtable `vt`) holding one node (the key's value an array) when
    /// `found` is set, its compare (`other_vtable`'s, at `this + 0x40`) answering `found`; the
    /// reference's cell-array map, which holds the reference when `holds` is set.
    fn cell_array_words(e: &mut Engine, case: &Case) -> (u32, u32) {
        stand_ins(e);
        let vt = other_vtable(e);
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 8, case.word(3));
        e.mem.set_u32(buffer, case.word(1));
        let map = e.mem.alloc(0x44);
        let entries: Vec<(u32, u32)> = if case.word(4) != 0 {
            vec![(case.word(0), array)]
        } else {
            Vec::new()
        };
        put_map(e, map, vt, &entries);
        e.mem.set_u32(map + 0x40, case.word(2));
        (map, array)
    }

    fn remove_reference_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        let (map, _array) = cell_array_words(e, case);
        e.register(ARRAY_MOVE_ITEMS, |_, _| Ret::default());
        vec![map, case.word(0), case.word(1)]
    }

    /// `00852a10`: the map's compare finds a node (or not) and its array holds the reference (or
    /// is empty), so the lookup's failure, the array's miss and the `_MoveItems` move all run.
    #[test]
    fn native_00852a10_remove_reference_from_cell_array_map() {
        Diff::new(entry!(
            0x0085_2a10,
            references_map::remove_reference_from_cell_array_map(Ptr<_>, u32, u32)
        ))
        .families()
        .translation_calls_plainly(&[0x0085_3130])
        .ignore_calls(&[0x009a_3830])
        .inputs(&[
            Input::Of(WORLD_KEYS),
            Input::Of(WORLD_REFERENCES),
            Input::Flag,
            Input::Of(&[0, 1, 3]),
            Input::Flag,
        ])
        .setup(remove_reference_words)
        .run()
        .assert_same();
    }

    fn add_reference_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        stand_ins(e);
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(MEMSET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, (a[1] & 0xff) as u8);
            }
            Ret::default()
        });
        let vt = other_vtable(e);
        let this = e.mem.alloc(0x80);
        let entries: Vec<(u32, u32)> = if case.word(3) != 0 {
            vec![(case.word(0), 0x4400)]
        } else {
            Vec::new()
        };
        put_map(e, this + 0x20, vt, &entries);
        e.mem.set_u32(this + 0x60, case.word(3));
        let fails = case.word(4) == 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if fails {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(COORDINATE_KEY, |_, a| (a[0] + 1).into_ret());
        e.register(ARRAY_MAP_ADD, |_, _| Ret::default());
        vec![this, case.word(0), case.word(1), case.word(2)]
    }

    /// `00852c00`: the map at +0x20 has the key (an existing cell map) or not; a new map is built
    /// and set (or, when `00401000` answers 0, null is set); the coordinate key's add always runs.
    #[test]
    fn native_00852c00_add_reference_to_world_cell_array_map() {
        Diff::new(entry!(
            0x0085_2c00,
            references_map::add_reference_to_world_cell_array_map(Ptr<_>, u32, u32, u32)
        ))
        .families()
        .translation_calls_plainly(&[0x0085_3130])
        .inputs(&[
            Input::Of(WORLD_KEYS),
            Input::Of(WORLD_REFERENCES),
            Input::Of(&[0x30, 0x40]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(add_reference_words)
        .run()
        .assert_same();
    }

    fn remove_reference_exterior_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        stand_ins(e);
        let vt = other_vtable(e);
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 8, 1);
        e.mem.set_u32(buffer, case.word(1));
        let inner = e.mem.alloc(0x44);
        put_map(e, inner, vt, &[(0x31, array)]);
        e.mem.set_u32(inner + 0x40, case.word(4));
        let this = e.mem.alloc(0x80);
        let entries: Vec<(u32, u32)> = if case.word(3) != 0 {
            vec![(case.word(0), inner)]
        } else {
            Vec::new()
        };
        put_map(e, this + 0x20, vt, &entries);
        e.mem.set_u32(this + 0x60, case.word(3));
        e.register(COORDINATE_KEY, |_, a| (a[0] + 1).into_ret());
        e.register(ARRAY_MOVE_ITEMS, |_, _| Ret::default());
        vec![this, case.word(0), case.word(1), case.word(2)]
    }

    /// `00852cd0`: the world map has the key and the cell map has the cell's key (so the reference
    /// is found and moved) or not (nothing to remove).
    #[test]
    fn native_00852cd0_remove_reference_from_world_cell_array_map() {
        Diff::new(entry!(
            0x0085_2cd0,
            references_map::remove_reference_from_world_cell_array_map(Ptr<_>, u32, u32, u32)
        ))
        .families()
        .translation_calls_plainly(&[0x0085_3130])
        .ignore_calls(&[0x009a_3830])
        .inputs(&[
            Input::Of(WORLD_KEYS),
            Input::Of(WORLD_REFERENCES),
            Input::Of(&[0x30, 0x40]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(remove_reference_exterior_words)
        .run()
        .assert_same();
    }

    const CHANGE_KIND: u32 = 0x0084_e730;
    const INITIAL_DATA_CONSTRUCT: u32 = 0x0084_9280;
    const ADVANCED_BUFFER: u32 = 0x0086_6390;
    const LOAD_INITIAL_DATA: u32 = 0x0084_e930;
    const CREATE_REFERENCE: u32 = 0x0084_f8e0;
    const LOAD_FORM: u32 = 0x0084_95d0;
    const ORIGINAL_CELL_AND_WORLD: u32 = 0x0084_e6a0;
    const RECONSTRUCT_ADD_REFERENCE: u32 = 0x0084_3750;
    const RECONSTRUCT_ADD_REFERENCE_IN_WORLD: u32 = 0x0084_38b0;

    /// The changes map's entry for the id: the word `first`, then the buffer word (0 or a mapped
    /// buffer). The case picks whether the entry is there, its kind, whether the buffer is, whether
    /// creation succeeds and whether the original location is found with a cell.
    fn load_changed_reference_words(e: &mut Engine, case: &Case) -> Vec<u32> {
        stand_ins(e);
        e.map(0x6000, 0x10);
        e.mem.set_u32(SAVE_LOAD_GAME, 0x6000);
        e.mem.set_u32(0x6000, 0x7000);
        let buffer = e.mem.alloc(0x10);
        e.mem.set_u32(buffer, 0x1234);
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, 0x1234);
        e.mem
            .set_u32(entry + 4, if case.word(3) != 0 { buffer } else { 0 });
        let present = case.word(1) != 0;
        e.register_double(MAP_VALUE, move |_, _| {
            (if present { entry } else { 0 }).into_ret()
        });
        let kind = case.word(2);
        e.register_double(CHANGE_KIND, move |_, _| kind.into_ret());
        e.register(0x0084_5cc0, |_, _| Ret::default());
        e.register(INITIAL_DATA_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 8, 0xaa);
            e.mem.set_u32(a[0] + 0xc, 0xbb);
            e.mem.set_u32(a[0] + 0x10, 0xcc);
            Ret::default()
        });
        e.register(ADVANCED_BUFFER, |_, _| 0x8800u32.into_ret());
        e.register(LOAD_INITIAL_DATA, |_, _| Ret::default());
        let created = case.word(4) != 0;
        e.register_double(CREATE_REFERENCE, move |_, _| {
            (if created { 0x4321 } else { 0 }).into_ret()
        });
        e.register(LOAD_FORM, |_, _| Ret::default());
        let found = case.word(5) != 0;
        let cell = case.word(6) != 0;
        e.register_double(ORIGINAL_CELL_AND_WORLD, move |e, a| {
            if found {
                e.mem.set_u32(a[1], if cell { 0x3300 } else { 0 });
                e.mem.set_u32(a[2], 0x4400);
            }
            u32::from(found).into_ret()
        });
        e.register(RECONSTRUCT_ADD_REFERENCE, |_, _| Ret::default());
        e.register(RECONSTRUCT_ADD_REFERENCE_IN_WORLD, |_, _| Ret::default());
        vec![0u32, case.word(0), 0x3000u32]
    }

    /// `00852e40`: no entry, a kind that is neither 5 nor 6, no unloaded buffer, a created
    /// reference (with and without `LoadForm`), and a moved one (found or not, with and without a
    /// cell).
    #[test]
    fn native_00852e40_load_changed_reference() {
        Diff::new(entry!(
            0x0085_2e40,
            references_map::load_changed_reference(Ptr<_>, u32, u32)
        ))
        .families()
        .inputs(&[
            Input::Of(&[0x500]),
            Input::Flag,
            Input::Of(&[4, 5, 6]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(load_changed_reference_words)
        .run()
        .assert_same();
    }
}
