//! The differential test of the scene family's hash maps (`engine_typed::scene::string_maps`)
//! against their translations.
//!
//! The world: a map filled with `0x6b6b6b6b` with four buckets from a seed (empty, one item, a
//! chain of three), its keys owned or not, and its vtable's hash, compare and fill slots standing
//! in (the hash the key's low two bits, the compare true on equal low halves in `AL` only, the fill
//! storing the key and value). What stands in: the map's removal of every item, the block free,
//! the allocator, `strcpy_s`, the string hash's step, and the memory manager's allocate.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::scene::{string_maps, SCENE};
use engine_typed::{crt, save};

const SEEDS: &[u32] = &[0, 1, 2, 3];
const FILL: u32 = 0x6b6b_6b6b;

/// The callees that stand in.
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE: u32 = 0x00aa_10f0;
const ALLOCATE: u32 = 0x00aa_1070;
const COPY_STRING: u32 = 0x0040_4d80;
const HASH_STEP: u32 = 0x0065_9210;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// Where the map's stand-in slots are registered: `SLOT_FN + slot`.
const SLOT_FN: u32 = 0x00ff_7000;
const SLOT_HASH: u32 = 4;
const SLOT_EQUAL: u32 = 8;
const SLOT_SET_VALUE: u32 = 0xc;
/// A page of the test's own for a stand-in's count.
const COMPARES: u32 = 0x0302_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, FILL);
    }
    at
}

fn stand_ins(e: &mut Engine) {
    for addr in [REMOVE_ALL, FREE, COPY_STRING] {
        e.register(addr, nothing);
    }
    e.register(ALLOCATE, |e, a| ret(patterned(e, a[0].max(1))));
    e.register(MEMORY_ALLOCATE, |e, a| ret(patterned(e, a[1].max(1))));
    // The step: a rotate and a mix, so every byte and its order count.
    e.register(HASH_STEP, |_, a| {
        ret(a[2].rotate_left(5) ^ a[1].wrapping_mul(0x9e37_79b9))
    });
    e.register(SLOT_FN + SLOT_HASH, |_, a| ret(a[1] & 3));
    e.register(SLOT_FN + SLOT_EQUAL, |_, a| {
        ret(u32::from(a[1] & 0xffff == a[2] & 0xffff) | 0x4400)
    });
    e.register(SLOT_FN + SLOT_SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
}

/// A key string of `len` bytes, distinct by `tag`, every other byte with its high bit set.
fn key_string(e: &mut Engine, len: u32, tag: u32) -> u32 {
    let at = patterned(e, len + 4);
    for i in 0..len {
        let byte = (0x41 + tag * 7 + i * 3) | (0x80 * (i & 1));
        e.mem.set_u8(at + i, byte.to_le_bytes()[0]);
    }
    e.mem.set_u8(at + len, 0);
    at
}

/// A map of a seed: bucket count 4 (seed 3: 3), keys owned on odd seeds; bucket `seed & 3` empty,
/// the next one item, the one after a chain of three. Each item's key is a word whose low two bits
/// are its bucket, or a string when `strings`.
fn map(e: &mut Engine, seed: u32, strings: bool) -> u32 {
    let vtable = patterned(e, 0x10);
    for slot in [SLOT_HASH, SLOT_EQUAL, SLOT_SET_VALUE] {
        e.mem.set_u32(vtable + slot, SLOT_FN + slot);
    }
    let map = patterned(e, 0x14);
    let buckets = patterned(e, 0x10);
    e.mem.set_u32(map, vtable);
    e.mem.set_u32(map + 4, if seed == 3 { 3 } else { 4 });
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(map + 0xc, 0x30 + seed);
    e.mem.set_u8(map + 0x10, (seed & 1) as u8);
    for bucket in 0..4u32 {
        let items = (bucket + 4 - (seed & 3)) % 4;
        let items = [0, 1, 3, 2][items as usize];
        let mut link = buckets + 4 * bucket;
        for i in 0..items {
            let item = patterned(e, 0xc);
            let key = if strings {
                key_string(e, i + 1, bucket)
            } else {
                0x1000 * (i + 1) + bucket
            };
            e.mem.set_u32(item + 4, key);
            e.mem.set_u32(item + 8, 0x7800_0000 + 0x10 * bucket + i);
            e.mem.set_u32(link, item);
            link = item;
        }
        e.mem.set_u32(link, 0);
    }
    map
}

/// The settings the tests share: the families the code reaches, and the worlds of a kind of
/// function.
trait World {
    fn families(self) -> Diff;
    fn destructor(self) -> Diff;
}

impl World for Diff {
    fn families(self) -> Diff {
        self.family(&SCENE).family(&save::SAVE).family(&crt::CRT)
    }

    fn destructor(self) -> Diff {
        self.families()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| {
                stand_ins(e);
                vec![map(e, case.word(0), true)]
            })
    }
}

/// Keys: one in each bucket's chain (the head, the second, the third; two equal to their item's
/// key only in the low half), and two in none.
const KEYS: &[u32] = &[0x1000, 0x5_2001, 0x3002, 0xa_1003, 0x5000, 0x6003];

#[test]
fn set_at() {
    Diff::new(entry!(0x0047_0200, string_maps::set_at(Ptr, u32, u32)))
        .families()
        .inputs(&[Input::Of(SEEDS), Input::Of(KEYS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![
                map(e, case.word(0), false),
                case.word(1),
                0x7900_0000 + case.word(0),
            ]
        })
        .run()
        .assert_same();
}

/// `SetAt` replaces in place for a key it holds, and adds a head item for one it lacks; the
/// compare runs once per item it passes.
#[test]
fn set_at_replaces_or_adds() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    // The compare counts its calls on a page of its own.
    e.map(COMPARES, 0x1000);
    e.register(SLOT_FN + SLOT_EQUAL, |e, a| {
        let n = e.mem.u32(COMPARES);
        e.mem.set_u32(COMPARES, n + 1);
        ret(u32::from(a[1] == a[2]))
    });
    let map = map(&mut e, 0, false);
    e.call(0x0047_0200, &args![map, 0x3002u32, 0x55u32]);
    assert_eq!(e.mem.u32(COMPARES), 3);
    assert_eq!(e.mem.u32(map + 0xc), 0x30);
    let third = e.mem.u32(e.mem.u32(e.mem.u32(e.mem.u32(map + 8) + 8)));
    assert_eq!(e.mem.u32(third + 8), 0x55);
    e.call(0x0047_0200, &args![map, 0x6002u32, 0x66u32]);
    assert_eq!(e.mem.u32(map + 0xc), 0x31);
    let head = e.mem.u32(e.mem.u32(map + 8) + 8);
    assert_eq!((e.mem.u32(head + 4), e.mem.u32(head + 8)), (0x6002, 0x66));
}

#[test]
fn key_to_hash_index() {
    // Key lengths: empty, one byte, five bytes with high bits set.
    Diff::new(entry!(0x0048_6df0, string_maps::key_to_hash_index(Ptr, u32) -> u32))
        .families()
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            stand_ins(e);
            let map = map(e, case.word(0), false);
            vec![map, key_string(e, case.word(1), case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn set_value() {
    Diff::new(entry!(
        0x0048_6ae0,
        string_maps::set_value(Ptr, u32, u32, u32)
    ))
    .families()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 6])])
    .setup(|e, case| {
        stand_ins(e);
        let map = map(e, case.word(0), true);
        let item = patterned(e, 0xc);
        let key = key_string(e, case.word(1), 2);
        vec![map, item, key, 0x7a00_0000 + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn string_map_destruct_outer() {
    Diff::new(entry!(
        0x0048_6c80,
        string_maps::string_map_destruct_outer(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn string_map_destruct() {
    Diff::new(entry!(0x0048_6ca0, string_maps::string_map_destruct(Ptr)))
        .destructor()
        .run()
        .assert_same();
}

/// An owning map frees each of its six keys, bucket by bucket and down each chain.
#[test]
fn string_map_destruct_frees_every_key() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let map = map(&mut e, 1, true);
    let mut keys = vec![];
    for bucket in 0..4 {
        let mut item = e.mem.u32(e.mem.u32(map + 8) + 4 * bucket);
        while item != 0 {
            keys.push(e.mem.u32(item + 4));
            item = e.mem.u32(item);
        }
    }
    e.call_log = Some(vec![]);
    e.call(0x0048_6ca0, &args![map]);
    let freed: Vec<u32> = e
        .call_log
        .take()
        .unwrap()
        .iter()
        .filter(|(at, _)| *at == FREE)
        .map(|(_, w)| w[0])
        .collect();
    assert_eq!(keys.len(), 6);
    assert_eq!(freed[..6], keys[..]);
    assert_eq!(freed.len(), 7);
}

#[test]
fn form_map_destruct() {
    Diff::new(entry!(0x0048_6d60, string_maps::form_map_destruct(Ptr)))
        .destructor()
        .run()
        .assert_same();
}

#[test]
fn form_map_base_destruct() {
    Diff::new(entry!(
        0x0048_6dc0,
        string_maps::form_map_base_destruct(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn texture_map_destruct() {
    Diff::new(entry!(0x004a_9850, string_maps::texture_map_destruct(Ptr)))
        .destructor()
        .run()
        .assert_same();
}

#[test]
fn texture_map_base_destruct() {
    Diff::new(entry!(
        0x004a_98b0,
        string_maps::texture_map_base_destruct(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn cell_map_base_destruct() {
    Diff::new(entry!(
        0x004a_99d0,
        string_maps::cell_map_base_destruct(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}
