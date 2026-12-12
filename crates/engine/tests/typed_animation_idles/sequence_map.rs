//! The map the animation keeps its loaded sequences in (`pAnimSequenceMap`'s class,
//! `engine_typed::animation::sequence_map`): its construction and destruction and the `NiTMapBase`
//! operations the group slots and the special idle queue go through — `SetAt`, `GetAt`, the
//! position walk and a node's `SetValue`.
//!
//! The maps are real: their vtables are the executable's slots (the hash — the key mod the bucket
//! count —, the compare, the no-op clear, the node allocator and the node free all run as
//! themselves on both sides; `SetValue`, a family function, runs translated on one side), over
//! maps of 1, 5 and 37 buckets holding none, some or many keys, the key looked up at the head,
//! inside or at the end of its chain, or absent. A second vtable whose slots are stand-ins checks
//! the calls through the vtable for any other map (the hash answers bucket 0, the compare the
//! map's word at `+0x40`, `SetValue` stores, the allocator hands out fresh nodes; each call
//! logged). The list removal runs on a list of plain words: the element at the head, in the
//! middle, at the tail, alone or absent.
//!
//! The base destructor's test keeps the map empty: the base vtable's node slots are `_purecall`,
//! and the exe only reaches them through the derived destructor, which empties the map first.

use super::{block, dirty, log, ret, words, world, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::sequence_map;

/// The map's vtables, copied from the executable's: the `NiTPointerMap` instance's
/// (`0101ded0`: the scalar deleting destructor, the hash, the compare, `SetValue`, the no-op
/// clear, the node allocator, the node free) and the `NiTMapBase`'s (`0101def0`: its own
/// deleting destructor, the same middle, and `_purecall` twice).
const SEQUENCE_MAP_SLOTS: [u32; 7] = [
    0x0049_c080,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x0048_6a90,
    0x0066_6050,
];
const MAP_BASE_SLOTS: [u32; 7] = [
    0x0049_c5a0,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x00ec_60fa,
    0x00ec_60fa,
];

/// The stand-in vtable's slots: past `.text`, one function per slot.
const VT_FN: u32 = 0x00ff_2000;

/// The keys the maps hold, the first `n` of them: four share a bucket of the 37-bucket map
/// (0, 37, 74, 111) and two another (1, 38), so a chain has a head, a middle and an end.
const KEYS: &[u32] = &[0, 1, 5, 37, 38, 74, 111, 0xffff, 0xff00];
/// The keys looked up: present ones at every place in a chain, absent ones in a full bucket
/// (148) and in an empty one (2).
const LOOKED_UP: &[u32] = &[0, 1, 111, 5, 2, 148, 0xffff, 0xff00];

fn entries(n: u32) -> Vec<(u32, u32)> {
    KEYS[..n as usize]
        .iter()
        .map(|&k| (k, k ^ 0x5a5a))
        .collect()
}

/// Both vtables at their true addresses (the page the executable holds them on, mapped and
/// filled with the slots above); the derived one's address back.
fn map_vtables(e: &mut Engine) -> u32 {
    e.map(0x0101_d000, 0x1000);
    words(e, 0x0101_ded0, &SEQUENCE_MAP_SLOTS);
    words(e, 0x0101_def0, &MAP_BASE_SLOTS);
    0x0101_ded0
}

/// A map of `buckets` buckets holding `entries`, its vtable `vt`, with room for the stand-ins'
/// answer word at `+0x40`.
fn map_at(e: &mut Engine, vt: u32, buckets: u32, entries: &[(u32, u32)]) -> u32 {
    let m = dirty(e, 0x44);
    fill_map(e, m, vt, buckets, entries);
    m
}

/// The map's parts at `map`: the vtable, the bucket count, the bucket array and the nodes
/// (next, key, value), each put at the head of its key's bucket.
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

/// The stand-in vtable: every slot `VT_FN`'s.
fn stand_in_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x20);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// The stand-in slots' answers: the hash logs the key and answers the map's word at `+0x44` (the
/// bucket the walk and the set land in); the compare logs both keys and answers the map's word at
/// `+0x40`; `SetValue` logs the node and stores the key and value; the allocator logs the map and
/// hands out a fresh node.
fn stand_in_slots(e: &mut Engine) {
    e.register(VT_FN + 4, |e, a| {
        log(e, 4, a[1]);
        ret(e.mem.u32(a[0] + 0x44))
    });
    e.register(VT_FN + 8, |e, a| {
        log(e, 8, a[1]);
        log(e, 9, a[2]);
        ret(e.mem.u32(a[0] + 0x40) & 1)
    });
    e.register(VT_FN + 0xc, |e, a| {
        log(e, 0xc, a[1]);
        e.mem.set_u16(a[1] + 4, a[2] as u16);
        e.mem.set_u32(a[1] + 8, a[3]);
        ret(0)
    });
    e.register(VT_FN + 0x14, |e, a| {
        let item = e.mem.alloc(0xc);
        log(e, 0x14, a[0]);
        ret(item)
    });
}

// ---- Construction and destruction ----

/// `NiTPointerMap`'s constructor: the base constructor runs (the base vtable, the hash size, the
/// count, the bucket array from the allocator, zeroed) and the derived vtable goes in last.
#[test]
fn map_new_zeros_the_buckets() {
    Diff::new(entry!(
        0x0049_c050,
        sequence_map::map_new(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[1, 2, 5, 37, 0x100])])
    .setup(|e, case| {
        world(e);
        let m = dirty(e, 0x10);
        vec![m, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The base constructor alone: the same, with the base vtable left in place.
#[test]
fn map_base_construct_zeros_the_buckets() {
    Diff::new(entry!(
        0x0049_c100,
        sequence_map::map_base_construct(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[1, 2, 5, 37, 0x100])])
    .setup(|e, case| {
        world(e);
        let m = dirty(e, 0x10);
        vec![m, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The derived destructor: sets its vtable, empties the map through `RemoveAll` (each node's
/// clear is the no-op slot and its free returns it to the pool) and destroys the base (whose
/// second `RemoveAll` finds the buckets empty and frees the array). An empty map skips the walk.
#[test]
fn map_destruct_empties_and_frees() {
    Diff::new(entry!(0x0049_c510, sequence_map::map_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[1, 5, 37]), Input::Of(&[0, 4, 9])])
        .setup(|e, case| {
            world(e);
            let vt = map_vtables(e);
            let m = map_at(e, vt, case.word(0), &entries(case.word(1)));
            vec![m]
        })
        .run()
        .assert_same();
}

/// The base destructor on the empty map it exists for: the vtable goes to the base, the second
/// `RemoveAll` finds nothing, and the bucket array goes back.
#[test]
fn map_base_destruct_frees_the_buckets() {
    Diff::new(entry!(0x0049_c570, sequence_map::map_base_destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[1, 5, 37])])
        .setup(|e, case| {
            world(e);
            let vt = map_vtables(e);
            let table = e.mem.alloc(4 * case.word(0).max(1));
            let m = block(e, 0x10, &[vt, case.word(0), table, 0]);
            vec![m]
        })
        .run()
        .assert_same();
}

/// The scalar deleting destructors: the destruction runs, and bit 0 of the flags sends the map's
/// memory to `operator delete` (the memory manager's free, a no-op here).
#[test]
fn map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0049_c080,
        sequence_map::map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[5]), Input::Of(&[0, 1]), Input::Of(&[0, 4])])
    .setup(|e, case| {
        world(e);
        let vt = map_vtables(e);
        let m = map_at(e, vt, case.word(0), &entries(case.word(2)));
        vec![m, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The base one, on an empty map.
#[test]
fn map_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0049_c5a0,
        sequence_map::map_base_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[5]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let vt = map_vtables(e);
        let m = map_at(e, vt, case.word(0), &[]);
        vec![m, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- SetAt and GetAt ----

/// `SetAt` on the real vtable: a present key's value replaced (at the head, inside, at the end of
/// its chain), an absent key added at the head of its bucket with the count up, in maps of 1, 5
/// and 37 buckets.
#[test]
fn set_at_real_slots() {
    Diff::new(entry!(0x0049_c170, sequence_map::set_at(Ptr<_>, u16, u32)))
        .common()
        .inputs(&[
            Input::Of(&[1, 5, 37]),
            Input::Of(LOOKED_UP),
            Input::Of(&[0, 4, 9]),
            Input::Of(&[0, 0x1234_5678]),
        ])
        .setup(|e, case| {
            world(e);
            let vt = map_vtables(e);
            let m = map_at(e, vt, case.word(0), &entries(case.word(2)));
            vec![m, case.word(1), case.word(3)]
        })
        .run()
        .assert_same();
}

/// `SetAt` through the stand-ins' slots: 0, 1 or 3 nodes in the one bucket, the compare's answer
/// from the map's word at `+0x40`, the key replaced or added, each call logged.
#[test]
fn set_at_stand_in_slots() {
    Diff::new(entry!(0x0049_c170, sequence_map::set_at(Ptr<_>, u16, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Of(&[0, 0x1234, 0xffff]),
        ])
        .setup(|e, case| {
            world(e);
            stand_in_slots(e);
            let vt = stand_in_vtable(e);
            let keys: Vec<(u32, u32)> = (0..case.word(0)).map(|i| (7 * i, i)).collect();
            let m = map_at(e, vt, 1, &keys);
            e.mem.set_u32(m + 0x40, case.word(1));
            e.mem.set_u32(m + 0x44, 0);
            vec![m, case.word(2), 0x00c0_ffee]
        })
        .run()
        .assert_same();
}

/// `SetAt` through a vtable that mixes the real slots and the stand-ins: bit i of the mask makes
/// slot i (hash, compare, `SetValue`, allocator) a stand-in, so each slot decides by its own
/// target.
#[test]
fn set_at_mixed_slots() {
    Diff::new(entry!(0x0049_c170, sequence_map::set_at(Ptr<_>, u16, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 8, 0xf]),
            Input::Of(&[0, 3]),
            Input::Of(&[1, 2, 0xffff]),
        ])
        .setup(|e, case| {
            world(e);
            stand_in_slots(e);
            let vt = map_vtables(e);
            let mask = case.word(0);
            for (i, slot) in [4u32, 8, 0xc, 0x14].into_iter().enumerate() {
                if mask & (1 << i) != 0 {
                    e.mem.set_u32(vt + slot, VT_FN + slot);
                }
            }
            let m = map_at(e, vt, 1, &entries(case.word(1)));
            e.mem.set_u32(m + 0x40, 0);
            e.mem.set_u32(m + 0x44, 0);
            vec![m, case.word(2), 0x00c0_ffee]
        })
        .run()
        .assert_same();
}

/// `GetAt` on the real vtable: a hit at every place in a chain and a miss in a full and in an
/// empty bucket, the value through the out word (dirty when the key is absent).
#[test]
fn get_at_real_slots() {
    Diff::new(entry!(
        0x0049_c390,
        sequence_map::get_at(Ptr<_>, u16, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 5, 37]),
        Input::Of(LOOKED_UP),
        Input::Of(&[0, 4, 9]),
    ])
    .setup(|e, case| {
        world(e);
        let vt = map_vtables(e);
        let m = map_at(e, vt, case.word(0), &entries(case.word(2)));
        let out = dirty(e, 4);
        vec![m, case.word(1), out]
    })
    .run()
    .assert_same();
}

/// `GetAt` through the stand-ins: the compare's answer decides, the hit copies the node's value
/// and the miss leaves the out word dirty.
#[test]
fn get_at_stand_in_slots() {
    Diff::new(entry!(
        0x0049_c390,
        sequence_map::get_at(Ptr<_>, u16, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        world(e);
        stand_in_slots(e);
        let vt = stand_in_vtable(e);
        let keys: Vec<(u32, u32)> = (0..case.word(1)).map(|i| (7 * i, 0x100 + i)).collect();
        let m = map_at(e, vt, 1, &keys);
        e.mem.set_u32(m + 0x40, case.word(0));
        e.mem.set_u32(m + 0x44, 0);
        let out = dirty(e, 4);
        vec![m, 0x1234, out]
    })
    .run()
    .assert_same();
}

// ---- The position walk ----

/// A five-bucket map holding bucket 1's chain 1, 6, 11, bucket 3's 3 and bucket 4's 4.
fn walk_map(e: &mut Engine) -> u32 {
    let vt = map_vtables(e);
    map_at(e, vt, 5, &[(11, 1), (6, 2), (1, 3), (3, 4), (4, 5)])
}

/// The node of `key` in the map, walked the way the code walks a bucket.
fn node_of(e: &mut Engine, map: u32, key: u32) -> u32 {
    let table = e.mem.u32(map + 8);
    let mut node = e.mem.u32(table + 4 * (key % e.mem.u32(map + 4)));
    while node != 0 && e.mem.u16(node + 4) != key as u16 {
        node = e.mem.u32(node);
    }
    node
}

/// `GetNext`: from a node it copies the key and value out and moves the position along the same
/// bucket, then to the first node of the next nonempty bucket, then to null past the end.
#[test]
fn get_next_walks_the_buckets() {
    Diff::new(entry!(
        0x0049_c410,
        sequence_map::get_next(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[1, 6, 11, 3, 4])])
    .setup(|e, case| {
        world(e);
        let m = walk_map(e);
        let node = node_of(e, m, case.word(0));
        let position = block(e, 4, &[node]);
        let key_out = dirty(e, 4);
        let value_out = dirty(e, 4);
        vec![m, position, key_out, value_out]
    })
    .run()
    .assert_same();
}

/// `GetNext` on the stand-ins' vtable: three nodes in bucket 0 and one more in bucket 2, the
/// hash answering the map's word at `+0x44`, so from the last node of bucket 0 the walk continues
/// in the bucket the hash names: bucket 1 or 2 finds the extra node, bucket 3 or 4 runs to null.
#[test]
fn get_next_stand_in_slots() {
    Diff::new(entry!(
        0x0049_c410,
        sequence_map::get_next(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        stand_in_slots(e);
        let vt = stand_in_vtable(e);
        let keys: Vec<(u32, u32)> = (0..3).map(|i| (7 * i, 0x100 + i)).collect();
        let m = map_at(e, vt, 3, &keys);
        e.mem.set_u32(m + 0x44, case.word(0));
        let extra = block(e, 0xc, &[0, 0x1234, 0x00c0_ffee]);
        e.mem.set_u32(e.mem.u32(m + 8) + 8, extra);
        let position = block(
            e,
            4,
            &[{
                let mut node = e.mem.u32(e.mem.u32(m + 8));
                while e.mem.u32(node) != 0 {
                    node = e.mem.u32(node);
                }
                node
            }],
        );
        let key_out = dirty(e, 4);
        let value_out = dirty(e, 4);
        vec![m, position, key_out, value_out]
    })
    .run()
    .assert_same();
}

// ---- SetValue and the list removal ----

/// A node's `SetValue` (the map's slot `0xc`): the key as a `u16` at `+4` and the value at `+8`;
/// the `this` the slot receives plays no part.
#[test]
fn set_value_writes_the_node() {
    Diff::new(entry!(
        0x0049_c4e0,
        sequence_map::set_value(Ptr<_>, Ptr<_>, u16, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 0x1234, 0xffff]),
        Input::Of(&[0, 0x1234_5678]),
    ])
    .setup(|e, case| {
        world(e);
        let node = dirty(e, 0xc);
        vec![node, node, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// A doubly-linked list of plain words: head, tail and count at the list, and the nodes (next,
/// prev, element).
fn list(e: &mut Engine, elements: &[u32]) -> u32 {
    let nodes: Vec<u32> = elements.iter().map(|_| e.mem.alloc(0xc)).collect();
    for (i, &v) in elements.iter().enumerate() {
        let next = if i + 1 < nodes.len() { nodes[i + 1] } else { 0 };
        let prev = if i > 0 { nodes[i - 1] } else { 0 };
        words(e, nodes[i], &[next, prev, v]);
    }
    let head = nodes.first().copied().unwrap_or(0);
    let tail = nodes.last().copied().unwrap_or(0);
    block(e, 0xc, &[head, tail, elements.len() as u32])
}

/// The list removal: the node whose element matches the word at `item` is unlinked (its
/// neighbours relinked, the head and tail updated, the count down, the node back in the pool) and
/// its element returned; with no match the word at `item` comes back unchanged.
#[test]
fn list_remove_item_unlinks_the_node() {
    Diff::new(entry!(
        0x0049_c0b0,
        sequence_map::list_remove_item(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x1234]), Input::Of(&[1, 3, 5])])
    .setup(|e, case| {
        world(e);
        let elements: Vec<u32> = (0..case.word(1)).map(|i| 0x100 + i).collect();
        let l = list(e, &elements);
        // The element to remove: the case picks the head, the tail or a middle one, or one the
        // list does not hold.
        let value = match case.word(0) {
            0 => *elements.first().unwrap_or(&0x1234),
            1 => *elements.last().unwrap_or(&0x1234),
            2 => elements[elements.len() / 2],
            3 => *elements
                .iter()
                .find(|&&v| v == 0x100 + 1)
                .unwrap_or(&0x1234),
            _ => 0x1234,
        };
        let item = block(e, 4, &[value]);
        vec![l, item]
    })
    .run()
    .assert_same();
}

/// The removal from an empty list: nothing to find, the word at `item` comes back.
#[test]
fn list_remove_item_of_an_empty_list() {
    Diff::new(entry!(
        0x0049_c0b0,
        sequence_map::list_remove_item(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        world(e);
        let l = list(e, &[]);
        let item = block(e, 4, &[case.word(0)]);
        vec![l, item]
    })
    .run()
    .assert_same();
}

// ---- The folded name ----

/// The getter the map names `NiQuatTransform::SetTranslate`: three members out and the word at
/// `+0x20` back, on a block of junk.
#[test]
fn transform_get_reads_the_members() {
    Diff::new(entry!(
        0x0058_cb60,
        sequence_map::transform_get(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0xffff, 0x1234]), Input::Word])
    .setup(|e, case| {
        world(e);
        let this = dirty(e, 0x24);
        e.mem.set_u16(this + 8, case.word(0) as u16);
        e.mem.set_u32(this + 0x10, case.word(1));
        e.mem.set_u32(this + 0x1c, case.word(0) | 0x0100_0000);
        e.mem.set_u32(this + 0x20, case.word(1) ^ 0x5a5a_5a5a);
        let out_a = dirty(e, 4);
        let out_b = dirty(e, 4);
        let out_c = dirty(e, 4);
        vec![this, out_a, out_b, out_c]
    })
    .run()
    .assert_same();
}
