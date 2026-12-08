//! The reference's small members (`0056a860` to `0056c8b0`) against their translations.
//!
//! The world of a seed: four references (the first the one under test, the last the player), each
//! filled with `0x6b` and given form flags, a base form (none, or a container, NPC, creature or
//! other type with its respawn flags, id, actor-base test, template answer and bound size), loaded
//! data or none, and the words its extra data list's getters answer (enable state parent, merchant
//! container, the parent's flag, a package start location whose form is a world space, a cell or
//! another type, a leveled creature and its original base, a radio data record). The four link up
//! as enable state parents (with the cast and form-by-id answers each link gives), the first has a
//! tree of enable state children two deep, and a 3D whose node holds decal nodes and other
//! children. Its class is `TESObjectREFR`'s actor test (`0047c850`), the actors' (`008d0360`) or a
//! stand-in's. Each reference's persistence is the state `GetRefPersists` (`005653d0`, which runs
//! as itself) reads: its form flag `0x400` and its file, or none.
//!
//! What stands in: the extra data list's getters (each answers its word of the list) and setters
//! (each keeps the words it was handed in the list), the visited set of
//! `CheckEnableParentLoop` (a link is seen on its second test), `SetDisabled` (it sets the flag),
//! `ForceChange`, the form lookup by id, the cast, the template, respawn flag and exact type tests,
//! the bound size, the two large object tests, the `NiPointer` and the joined list's add, and every
//! virtual slot but the actor test's two exe bodies, and `GetRefPersists`' two callees with no
//! native body (the data handler's test and `TESFile::GetMaster`). A node's children (`0043b480`, `0043b4a0`)
//! and the parent list's clear (`0050f5a0`) run as their translations.

use super::{answer_of, float_ret, give_persistence, persistence_stand_ins, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{refr_members, CELL_REFS};

/// Where the stand-in slots are registered (`R_VT_FN + slot`) and where the stand-ins count.
const R_VT_FN: u32 = 0x00ff_d800;
const R_CONTROL: u32 = 0x0340_0000;
const C_SET_CHILD: u32 = 0;
const C_SET_DISABLED: u32 = 1;
const C_VISITED_ADD: u32 = 2;
const C_VISITED_TEST: u32 = 3;
const C_FORM_BY_ID: u32 = 4;
const C_SETTERS: u32 = 5;
const C_SLOT_48: u32 = 6;
const C_SLOT_4C: u32 = 7;
const C_BASE_10: u32 = 8;
const C_FORCE_CHANGE: u32 = 9;
const C_LIST_ADD: u32 = 10;
/// The word the joined list's `NiPointer` held when it was released.
const RELEASED: u32 = R_CONTROL + 0x80;

/// A reference's (and every object's) size, fields and answers.
const OBJECT_SIZE: u32 = 0x140;
const FLAGS: u32 = 8;
const BASE: u32 = 0x20;
const LIST: u32 = 0x44;
const LOADED: u32 = 0x64;
const RECORD_80: u32 = 0x80;
/// The words of the extra data list the getters answer (from the list), and where the setters keep
/// what they were handed.
const L_PARENT: u32 = 0x50;
const L_CHILDREN: u32 = 0x54;
const L_MERCHANT: u32 = 0x58;
const L_FLAG_0: u32 = 0x5c;
const L_START: u32 = 0x60;
const L_LEVELED: u32 = 0x64;
const L_ORIGINAL: u32 = 0x68;
const L_RADIO: u32 = 0x6c;
const L_SET: u32 = 0x70;
/// The words the stand-ins answer from their object.
const A_NOT_DROPPABLE: u32 = 0x104;
const A_3D: u32 = 0x108;
const A_AS_NODE: u32 = 0x10c;
const A_POSITION: u32 = 0x110;
const A_BASE_TEST: u32 = 0x114;
const A_IS_ACTOR: u32 = 0x118;
const A_CAST: u32 = 0x11c;
const A_RTTI: u32 = 0x120;
const A_LOADED: u32 = 0x124;
const A_BY_ID: u32 = 0x128;
const A_LARGE_1: u32 = 0x12c;
const A_LARGE_2: u32 = 0x130;
const A_VISITS: u32 = 0x134;
const A_VISITED: u32 = 0x138;
const A_SHRINKS: u32 = 0x13c;
/// A base form's type, id, actor base data's flags (+0x30 + 4), container flags, bound size and the
/// template answer.
const B_TYPE: u32 = 4;
const B_ID: u32 = 0xc;
const B_ACTOR_FLAGS: u32 = 0x34;
const B_CONTAINER_FLAGS: u32 = 0x98;
const B_BOUND: u32 = 0x9c;
const B_TEMPLATE: u32 = 0xa0;
/// A node's children (the items at +0xa0, the count a 16-bit word at +0xa6).
const NODE_ITEMS: u32 = 0xa0;
const NODE_COUNT: u32 = 0xa6;

/// The globals and constants the members read.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const LARGE_SIZE: u32 = 0x0103_00a8;
const DECAL_NODE_RTTI: u32 = 0x011c_7d34;

/// The `typed_call!`s into families these Diffs do not name: the extra data list's getters and
/// setters, the forms family's, the dispatch family's node children and `NiPointer` release, the
/// exact type test, the created-id test, the `NiPointer` constructor, `TESObjectREFR`'s actor
/// test, and what `GetRefPersists` asks of other families (`TESForm::GetFile`, `bClearingData`).
/// Each has its own test; here they go to their stand-ins or translations.
const BY_ADDRESS: &[u32] = &[
    // The form flag 8 test (`dispatch`), stood in for below.
    0x0040_13e0,
    0x0042_1400,
    0x0042_1430,
    0x0041_da10,
    0x0041_da40,
    0x0041_dda0,
    0x0041_db00,
    0x0041_db50,
    0x0041_dca0,
    0x0041_e000,
    0x0041_de40,
    0x0041_8b70,
    0x0041_ad00,
    0x0042_16d0,
    0x0042_16f0,
    0x0042_1750,
    0x0041_82e0,
    0x0050_f5a0,
    0x0048_39c0,
    0x0048_4af0,
    0x0048_4b90,
    0x0047_cdb0,
    0x0050_ebf0,
    0x0043_b480,
    0x0043_b4a0,
    0x0045_cec0,
    0x0045_bad0,
    0x0046_9860,
    0x0063_3c90,
    0x0047_c850,
    0x0048_4e60,
    0x0042_26e0,
];

/// Read in place: the reference's extra data list and a form's type.
const IN_PLACE: &[u32] = &[0x005d_43c0, 0x0040_1170];

fn count(e: &mut Engine, k: u32) {
    let at = R_CONTROL + 4 * k;
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n + 1);
}

fn counted<const K: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    count(e, K);
    Ret::default()
}

/// An extra data list getter: the list's word at `AT`.
fn list_word<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

/// An extra data list setter: the words it was handed past the list kept in the list.
fn list_set(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, C_SETTERS);
    for (i, &w) in (0u32..).zip(&a[1..]) {
        e.mem.set_u32(a[0] + L_SET + 4 * i, w);
    }
    Ret::default()
}

/// The visited set's test (`(set, link, seen)`): a link tested before is seen; on its first test
/// the link's word answers (bit 0 the result, bit 1 the byte).
fn visited_test(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, C_VISITED_TEST);
    let times = e.mem.u32(a[1] + A_VISITED) + 1;
    e.mem.set_u32(a[1] + A_VISITED, times);
    let answer = if times >= 2 {
        3
    } else {
        e.mem.u32(a[1] + A_VISITS)
    };
    e.mem.set_u8(a[2], ((answer >> 1) & 1) as u8);
    ret(answer & 1)
}

/// A node's slot 0xf8 (`(node, index, child)`): the child stored, and the count one less when the
/// node says so.
fn set_child(e: &mut Engine, a: &[u32]) -> Ret {
    count(e, C_SET_CHILD);
    let items = e.mem.u32(a[0] + NODE_ITEMS);
    e.mem.set_u32(items + 4 * a[1], a[2]);
    if e.mem.u32(a[0] + A_SHRINKS) != 0 {
        let n = e.mem.u16(a[0] + NODE_COUNT);
        e.mem.set_u16(a[0] + NODE_COUNT, n.wrapping_sub(1));
    }
    Ret::default()
}

fn stand_ins(e: &mut Engine) {
    e.map(R_CONTROL, 0x1000);
    for page in [0x011c_3000, 0x011d_e000, 0x0103_0000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(LARGE_SIZE, 700.0);
    persistence_stand_ins(e);
    e.register(R_VT_FN + 0xc, answer_of::<A_AS_NODE>);
    e.register(R_VT_FN + 0x10, counted::<C_BASE_10>);
    e.register(R_VT_FN + 0x48, counted::<C_SLOT_48>);
    e.register(R_VT_FN + 0x4c, counted::<C_SLOT_4C>);
    e.register(R_VT_FN + 0xf8, answer_of::<A_BASE_TEST>);
    e.register(R_VT_FN + 0x100, answer_of::<A_IS_ACTOR>);
    e.register(R_VT_FN + 0x160, answer_of::<A_NOT_DROPPABLE>);
    e.register(R_VT_FN + 0x1d0, answer_of::<A_3D>);
    e.register(R_VT_FN + 0x1f4, answer_of::<A_POSITION>);
    e.register(R_VT_FN + 0x1f8, set_child);
    e.register(0x0041_da10, list_word::<L_PARENT>);
    e.register(0x0041_dca0, list_word::<L_CHILDREN>);
    e.register(0x0042_1400, list_word::<L_MERCHANT>);
    e.register(0x0041_db00, list_word::<L_FLAG_0>);
    e.register(0x0041_8b70, list_word::<L_START>);
    e.register(0x0042_16d0, list_word::<L_LEVELED>);
    e.register(0x0042_16f0, list_word::<L_ORIGINAL>);
    e.register(0x0041_82e0, list_word::<L_RADIO>);
    for addr in [
        0x0042_1430,
        0x0041_da40,
        0x0041_dda0,
        0x0041_db50,
        0x0041_e000,
        0x0041_de40,
        0x0041_ad00,
        0x0042_1750,
    ] {
        e.register(addr, list_set);
    }
    e.register(0x0040_13e0, answer_of::<A_LOADED>);
    e.register(0x0048_39c0, |e, a| {
        count(e, C_FORM_BY_ID);
        ret(e.mem.u32(a[0] + A_BY_ID))
    });
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + A_CAST)
        })
    });
    e.register(0x0057_c470, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0084_d310, |e, a| {
        count(e, C_VISITED_ADD);
        let n = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, n.wrapping_add(a[2]));
        Ret::default()
    });
    e.register(0x0057_c850, visited_test);
    e.register(0x0057_c8d0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xd00d);
        Ret::default()
    });
    e.register(0x0045_bad0, |e, a| {
        ret(u32::from(e.mem.u32(a[1] + A_RTTI) == a[0]))
    });
    e.register(0x0048_4af0, |e, a| {
        count(e, C_SET_DISABLED);
        let flags = e.mem.u32(a[0] + FLAGS);
        let flags = if a[1] & 0xff != 0 {
            flags | 0x800
        } else {
            flags & !0x800
        };
        e.mem.set_u32(a[0] + FLAGS, flags);
        Ret::default()
    });
    e.register(0x0048_4b90, counted::<C_FORCE_CHANGE>);
    // The template test of the base form's `TESActorBaseData` (+0x30): the base form's word.
    e.register(0x0047_cdb0, |e, a| ret(e.mem.u32(a[0] - 0x30 + B_TEMPLATE)));
    // The actor base data's flag test: its flags word (+4) against the bit.
    e.register(0x0046_1580, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 4) & a[1] != 0))
    });
    e.register(0x0046_9860, |_, a| ret(u32::from(a[1] >= 0xff00_0000)));
    e.register(0x0050_ebf0, |e, a| float_ret(e.mem.u32(a[0] + B_BOUND)));
    e.register(0x0056_4e60, answer_of::<A_LARGE_1>);
    e.register(0x0044_4ed0, answer_of::<A_LARGE_2>);
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        let held = e.mem.u32(a[0]);
        e.mem.set_u32(RELEASED, held);
        Ret::default()
    });
    e.register(0x0057_c590, |e, a| {
        count(e, C_LIST_ADD);
        let held = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], held);
        Ret::default()
    });
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A vtable with every slot the members call a stand-in; slot 0xf8 a node's set (`set_child`) when
/// `node`, and slot 0x100 one of `TESObjectREFR`'s (`0047c850`), the actors' (`008d0360`) or the
/// stand-in.
fn vtable(e: &mut Engine, node: bool, actor_slot: u32) -> u32 {
    let vt = e.mem.alloc(0x200);
    for slot in [0xc, 0x10, 0x48, 0x4c, 0xf8, 0x100, 0x160, 0x1d0, 0x1f4] {
        e.mem.set_u32(vt + slot, R_VT_FN + slot);
    }
    if node {
        e.mem.set_u32(vt + 0xf8, R_VT_FN + 0x1f8);
    }
    e.mem.set_u32(vt + 0x100, actor_slot);
    vt
}

struct Vtables {
    references: [u32; 3],
    node: u32,
}

fn vtables(e: &mut Engine) -> Vtables {
    Vtables {
        references: [
            vtable(e, false, R_VT_FN + 0x100),
            vtable(e, false, 0x0047_c850),
            vtable(e, false, 0x008d_0360),
        ],
        node: vtable(e, true, R_VT_FN + 0x100),
    }
}

/// Floats a record holds: the next float above 1, a signalling NaN, -100, the smallest denormal.
const FLOATS: [u32; 4] = [0x3f80_0001, 0x7fa0_0001, 0xc2c8_0000, 0x0000_0001];

/// A base form from the draw.
fn base_form(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let b = block(e, OBJECT_SIZE);
    e.mem.set_u32(b, vt);
    e.mem.set_u8(
        b + B_TYPE,
        [0x1b, 0x2a, 0x2b, 0x29, 0x2c, 0x23][d.next(6) as usize],
    );
    e.mem.set_u32(
        b + B_ID,
        [0x0001_2345, 0xff00_0000, 0xfeff_ffff, 0xff00_1234][d.next(4) as usize],
    );
    e.mem.set_u32(
        b + B_ACTOR_FLAGS,
        [0, 8, 0xffff_fff7, 0x6b6b_6b6b][d.next(4) as usize],
    );
    e.mem.set_u8(
        b + B_CONTAINER_FLAGS,
        [0, 2, 0xfd, 0x82][d.next(4) as usize],
    );
    e.mem.set_u32(b + A_BASE_TEST, u32::from(d.next(4) != 0));
    e.mem.set_u32(b + B_TEMPLATE, d.next(2));
    // 700 itself, the floats either side of it, a NaN, minus infinity, a large size.
    e.mem.set_u32(
        b + B_BOUND,
        [
            0x442f_0000,
            0x442f_0001,
            0x442e_ffff,
            0x7fc0_0000,
            0xff80_0000,
            0x4e6e_6b28,
        ][d.next(6) as usize],
    );
    b
}

/// A form of the package start location: a world space (0x41), a cell (0x39) or another type.
fn start_location(e: &mut Engine, d: &mut Draw) -> u32 {
    let record = block(e, 0x20);
    let form = match d.next(5) {
        0 => 0,
        n => {
            let f = block(e, 0x10);
            e.mem
                .set_u8(f + B_TYPE, [0x41, 0x39, 0x40, 0x3a][n as usize - 1]);
            f
        }
    };
    e.mem.set_u32(record, form);
    record
}

/// A radio data record: its word at +4 zero for most.
fn radio(e: &mut Engine, d: &mut Draw) -> u32 {
    let record = block(e, 0x10);
    e.mem.set_u32(record, FLOATS[d.next(4) as usize]);
    e.mem
        .set_u32(record + 4, [0, 0, 1, 0x8000_0000][d.next(4) as usize]);
    e.mem.set_u32(record + 8, FLOATS[d.next(4) as usize]);
    e.mem.set_u32(record + 0xc, 0x0c00_0000 + d.next(0x100));
    record
}

/// A 3D root whose node holds 0 to 4 children: none, decal nodes, or nodes of another type.
fn root_3d(e: &mut Engine, d: &mut Draw, vt: &Vtables) -> u32 {
    let root = block(e, OBJECT_SIZE);
    e.mem.set_u32(root, vt.references[0]);
    let node = if d.next(4) == 0 {
        0
    } else {
        let node = block(e, OBJECT_SIZE);
        e.mem.set_u32(node, vt.node);
        let n = d.next(5);
        let items = block(e, 4 * n.max(1));
        for i in 0..n {
            let child = match d.next(4) {
                0 => 0,
                k => {
                    let c = block(e, OBJECT_SIZE);
                    let rtti = if k == 3 { 0x011c_7d30 } else { DECAL_NODE_RTTI };
                    e.mem.set_u32(c + A_RTTI, rtti);
                    c
                }
            };
            e.mem.set_u32(items + 4 * i, child);
        }
        e.mem.set_u32(node + NODE_ITEMS, items);
        e.mem.set_u16(node + NODE_COUNT, n as u16);
        e.mem.set_u32(node + A_SHRINKS, u32::from(d.next(3) == 0));
        node
    };
    e.mem.set_u32(root + A_AS_NODE, node);
    root
}

/// A reference from the draw.
fn reference(e: &mut Engine, d: &mut Draw, vt: &Vtables) -> u32 {
    let r = block(e, OBJECT_SIZE);
    e.mem.set_u32(r, vt.references[d.next(3) as usize]);
    e.mem.set_u32(
        r + FLAGS,
        [0, 0x800, 0x0800_0000, 0x0800_0800, 0x6b6b_6b6b][d.next(5) as usize],
    );
    let base = if d.next(5) == 0 {
        0
    } else {
        let vt = vt.references[0];
        base_form(e, d, vt)
    };
    e.mem.set_u32(r + BASE, base);
    let loaded = if d.next(3) == 0 { 0 } else { block(e, 0x20) };
    e.mem.set_u32(r + LOADED, loaded);
    e.mem.set_u32(
        r + RECORD_80,
        [0, 0x0a80_0000 + d.next(0x100)][d.next(2) as usize],
    );
    let list = r + LIST;
    e.mem.set_u32(list + L_PARENT, 0);
    e.mem.set_u32(list + L_CHILDREN, 0);
    e.mem.set_u32(
        list + L_MERCHANT,
        [0, 0x0b00_0000 + d.next(0x100)][d.next(2) as usize],
    );
    e.mem.set_u32(list + L_FLAG_0, d.next(2));
    let start = if d.next(4) == 0 {
        0
    } else {
        start_location(e, d)
    };
    e.mem.set_u32(list + L_START, start);
    e.mem.set_u32(list + L_LEVELED, u32::from(d.next(3) == 0));
    e.mem.set_u32(
        list + L_ORIGINAL,
        [0, 0x0d00_0000 + d.next(0x100)][d.next(3).min(1) as usize],
    );
    let radio = if d.next(4) == 0 { 0 } else { radio(e, d) };
    e.mem.set_u32(list + L_RADIO, radio);
    // Its persistence, which `GetRefPersists` reads as itself.
    give_persistence(e, r, d.next(8));
    e.mem
        .set_u32(r + A_NOT_DROPPABLE, u32::from(d.next(4) == 0));
    e.mem.set_u32(r + A_3D, 0);
    e.mem.set_u32(r + A_POSITION, 0x0e00_0000 + d.next(0x100));
    e.mem.set_u32(r + A_IS_ACTOR, u32::from(d.next(3) == 0));
    e.mem.set_u32(r + A_LOADED, d.next(2));
    e.mem.set_u32(r + A_LARGE_1, u32::from(d.next(4) == 0));
    e.mem.set_u32(r + A_LARGE_2, u32::from(d.next(4) == 0));
    e.mem.set_u32(r + A_VISITS, d.next(4));
    e.mem.set_u32(r + A_VISITED, 0);
    r
}

/// A list of 0 to 3 enable state children (nodes of item and next), each a reference with a list
/// of its own while `depth` lasts; now and then a null item.
fn children(e: &mut Engine, d: &mut Draw, vt: &Vtables, depth: u32) -> u32 {
    let n = d.next(4);
    let mut head = 0;
    for _ in 0..n {
        let item = if d.next(5) == 0 {
            0
        } else {
            let child = reference(e, d, vt);
            if depth > 0 {
                let list = children(e, d, vt, depth - 1);
                e.mem.set_u32(child + LIST + L_CHILDREN, list);
            }
            child
        };
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, head);
        head = node;
    }
    head
}

/// The world of a seed: the reference under test and the three others.
struct World {
    pool: [u32; 4],
}

impl World {
    fn r(&self) -> u32 {
        self.pool[0]
    }

    /// The word for a reference argument: none (0) or one of the pool.
    fn pick(&self, k: u32) -> u32 {
        if k == 0 {
            0
        } else {
            self.pool[k as usize % 4]
        }
    }
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0056_a860);
    let vt = vtables(e);
    let pool = [
        reference(e, &mut d, &vt),
        reference(e, &mut d, &vt),
        reference(e, &mut d, &vt),
        reference(e, &mut d, &vt),
    ];
    let w = World { pool };
    e.set_global(PLAYER_POINTER, pool[3]);
    // The enable state parents: each one of the pool or none, with its form by id and cast.
    for &r in &pool {
        let parent = w.pick(d.next(5));
        e.mem.set_u32(r + LIST + L_PARENT, parent);
        let by_id = w.pick(d.next(5));
        e.mem.set_u32(r + A_BY_ID, by_id);
        let cast = w.pick(d.next(5));
        e.mem.set_u32(r + A_CAST, cast);
    }
    let r = w.r();
    let list = children(e, &mut d, &vt, 1);
    e.mem.set_u32(r + LIST + L_CHILDREN, list);
    let root = if d.next(4) == 0 {
        0
    } else {
        root_3d(e, &mut d, &vt)
    };
    e.mem.set_u32(r + A_3D, root);
    w
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
];

/// What every member's Diff names and leaves to stand-ins.
trait MembersCase {
    fn members_case(self) -> Diff;
    /// The member on the world's reference, over the seeds.
    fn on_reference(self) -> Diff;
    /// A setter of the reference with another of the pool, or none.
    fn with_other(self) -> Diff;
}

impl MembersCase for Diff {
    fn members_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
    }

    fn on_reference(self) -> Diff {
        self.members_case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).r()])
    }

    fn with_other(self) -> Diff {
        self.members_case()
            .inputs(&[Input::Of(SEEDS), Input::Of(PICKS)])
            .max_cases(SEEDS.len() * PICKS.len())
            .setup(|e, case| {
                let w = world(e, case.word(0));
                vec![w.r(), w.pick(case.word(1))]
            })
    }
}

/// A word for a word argument: zero, one, a pointer-like word, all ones.
const WORDS: &[u32] = &[0, 1, 0x1234_5678, u32::MAX];
/// A byte argument: 0, 1, a byte with its high bit, and a word whose low byte is 0.
const BYTES: &[u32] = &[0, 1, 0x80, 0x100];
/// A reference argument: none, then one of the pool ([`World::pick`]).
const PICKS: &[u32] = &[0, 1, 2, 3];

#[test]
fn has_word_80() {
    Diff::new(entry!(0x0056_a860, refr_members::has_word_80(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn word_80_or_default() {
    Diff::new(entry!(0x0056_a880, refr_members::word_80_or_default(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn default_record() {
    Diff::new(entry!(0x0056_a8c0, refr_members::default_record() -> u32))
        .members_case()
        .run()
        .assert_same();
}

#[test]
fn drop_decal_nodes() {
    Diff::new(entry!(0x0056_a8d0, refr_members::drop_decal_nodes(u32)))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn merchant_container() {
    Diff::new(entry!(0x0056_a990, refr_members::merchant_container(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_merchant_container() {
    Diff::new(entry!(
        0x0056_a9b0,
        refr_members::set_merchant_container(u32, u32)
    ))
    .with_other()
    .run()
    .assert_same();
}

#[test]
fn enable_state_parent() {
    Diff::new(entry!(0x0056_a9f0, refr_members::enable_state_parent(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_enable_state_parent() {
    Diff::new(entry!(
        0x0056_aa10,
        refr_members::set_enable_state_parent(u32, u32)
    ))
    .with_other()
    .run()
    .assert_same();
}

#[test]
fn parent_flag_0() {
    Diff::new(entry!(0x0056_aa70, refr_members::parent_flag_0(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_parent_flag_0() {
    Diff::new(entry!(
        0x0056_aa90,
        refr_members::set_parent_flag_0(u32, u8)
    ))
    .members_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(BYTES)])
    .max_cases(SEEDS.len() * BYTES.len())
    .setup(|e, case| vec![world(e, case.word(0)).r(), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn check_enable_parent_loop() {
    Diff::new(entry!(0x0056_aac0, refr_members::check_enable_parent_loop(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn update_enable_state_children_flags() {
    Diff::new(entry!(
        0x0056_ac00,
        refr_members::update_enable_state_children_flags(u32)
    ))
    .on_reference()
    .run()
    .assert_same();
}

#[test]
fn enable_children() {
    Diff::new(entry!(0x0056_ac90, refr_members::enable_children(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

/// `(holder, item)`: each none or one of the pool (the last is the player).
#[test]
fn add_dropped_item() {
    Diff::new(entry!(
        0x0056_acb0,
        refr_members::add_dropped_item(u32, u32)
    ))
    .members_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(PICKS), Input::Of(PICKS)])
    .max_cases(SEEDS.len() * PICKS.len() * PICKS.len())
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.pick(case.word(1)), w.pick(case.word(2))]
    })
    .run()
    .assert_same();
}

#[test]
fn package_start_location_world() {
    Diff::new(entry!(
        0x0056_ad30,
        refr_members::package_start_location_world(u32) -> u32
    ))
    .on_reference()
    .run()
    .assert_same();
}

#[test]
fn package_start_location_interior_cell() {
    Diff::new(entry!(
        0x0056_ad80,
        refr_members::package_start_location_interior_cell(u32) -> u32
    ))
    .on_reference()
    .run()
    .assert_same();
}

#[test]
fn package_start_location_coord() {
    Diff::new(entry!(
        0x0056_add0,
        refr_members::package_start_location_coord(u32) -> u32
    ))
    .on_reference()
    .run()
    .assert_same();
}

/// The words handed on as they are and the z rotation through the x87 (its signalling NaN quiet).
#[test]
fn set_package_start_location() {
    Diff::new(entry!(
        0x0056_ae10,
        refr_members::set_package_start_location(u32, u32, u32, u32, f32)
    ))
    .members_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(WORDS),
        Input::Of(WORDS),
        Input::Of(WORDS),
        Input::F32,
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let mut words = case.words();
        words[0] = w.r();
        words
    })
    .run()
    .assert_same();
}

#[test]
fn base_respawns() {
    Diff::new(entry!(0x0056_ae60, refr_members::base_respawns(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

/// On the base form's actor base data (+0x30) of the world's reference, or of a fresh base form.
#[test]
fn actor_base_respawns() {
    Diff::new(entry!(0x0056_af00, refr_members::actor_base_respawns(u32) -> bool))
        .members_case()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0));
            let mut base = e.mem.u32(w.r() + BASE);
            if base == 0 {
                let mut d = Draw(case.word(0));
                base = base_form(e, &mut d, 0);
            }
            vec![base + 0x30]
        })
        .run()
        .assert_same();
}

/// On a container whose flags byte is each of the bytes that tell bit 2 and the sign apart.
#[test]
fn container_respawns() {
    Diff::new(entry!(0x0056_af20, refr_members::container_respawns(u32) -> bool))
        .members_case()
        .inputs(&[Input::Of(&[0, 2, 0xfd, 0x82, 0x80, 0x7f])])
        .setup(|e, case| {
            let b = block(e, OBJECT_SIZE);
            e.mem.set_u8(b + B_CONTAINER_FLAGS, case.word(0) as u8);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn leveled_or_templated() {
    Diff::new(entry!(0x0056_af40, refr_members::leveled_or_templated(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn has_leveled_creature() {
    Diff::new(entry!(0x0056_afc0, refr_members::has_leveled_creature(u32) -> u8))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_leveled_creature() {
    const BOTH: &[u32] = &[0, 0x0abc_0001];
    Diff::new(entry!(
        0x0056_b020,
        refr_members::set_leveled_creature(u32, u32, u32)
    ))
    .members_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(BOTH), Input::Of(BOTH)])
    .max_cases(SEEDS.len() * 4)
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.r(), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn restore_leveled_creature_original_base() {
    Diff::new(entry!(
        0x0056_b0b0,
        refr_members::restore_leveled_creature_original_base(u32)
    ))
    .on_reference()
    .run()
    .assert_same();
}

#[test]
fn radio_data_c() {
    Diff::new(entry!(0x0056_b140, refr_members::radio_data_c(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn radio_data_0() {
    Diff::new(entry!(0x0056_b190, refr_members::radio_data_0(u32) -> f32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn radio_data_8() {
    Diff::new(entry!(0x0056_b1d0, refr_members::radio_data_8(u32) -> f32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn radio_data_4() {
    Diff::new(entry!(0x0056_b210, refr_members::radio_data_4(u32) -> u32))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn is_large_object() {
    Diff::new(entry!(0x0056_b250, refr_members::is_large_object(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn form_flag_8000000() {
    Diff::new(entry!(0x0056_c760, refr_members::form_flag_8000000(u32) -> bool))
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn set_form_flag_8000000() {
    Diff::new(entry!(
        0x0056_c780,
        refr_members::set_form_flag_8000000(u32, u8)
    ))
    .members_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(BYTES)])
    .max_cases(SEEDS.len() * BYTES.len())
    .setup(|e, case| vec![world(e, case.word(0)).r(), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn set_fade_node_reference() {
    Diff::new(entry!(
        0x0056_c7d0,
        refr_members::set_fade_node_reference(u32, u32)
    ))
    .members_case()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(WORDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.r(), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn add_joined_multi_bound() {
    Diff::new(entry!(
        0x0056_c810,
        refr_members::add_joined_multi_bound(u32, u32)
    ))
    .members_case()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(PICKS)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.r(), w.pick(case.word(1))]
    })
    .run()
    .assert_same();
}

/// Masks: none, one bit, the high bit, all.
const MASKS: &[u32] = &[0, 0x10, 0x8000_0000, u32::MAX];

#[test]
fn set_loaded_flags() {
    Diff::new(entry!(
        0x0056_c880,
        refr_members::set_loaded_flags(u32, u32, u8)
    ))
    .members_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(MASKS), Input::Of(BYTES)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.r(), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn loaded_data_set_flags() {
    Diff::new(entry!(
        0x0056_c8b0,
        refr_members::loaded_data_set_flags(u32, u32, u8)
    ))
    .members_case()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(MASKS), Input::Of(BYTES)])
    .max_cases(2 * MASKS.len() * BYTES.len())
    .setup(|e, case| vec![block(e, 0x20), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

/// The seeds' worlds reach every branch of the members with a loop or several outcomes, checked
/// on the translations with the Diffs' own seeds: the decal walk clears children (in a node that
/// shrinks too), the parent loop walks several links, ends both ways, and resolves a link by id,
/// the children's update recurses, the respawn test answers true for a container and an actor
/// base, the leveled test answers true both ways, the restore replaces a base, and the large
/// object test answers true on the bound size alone.
#[test]
fn the_member_seeds_reach_every_branch() {
    let mut cleared_many = 0;
    let (mut loops, mut acyclic, mut cyclic, mut by_id) = (0, 0, 0, 0);
    let mut nested = 0;
    let (mut container, mut actor_base) = (0, 0);
    let (mut leveled, mut templated) = (0, 0);
    let mut restored = 0;
    let mut by_size = [0u32; 2];
    for &seed in SEEDS {
        let run = |f: &dyn Fn(&mut Engine, u32) -> u32| {
            let mut e = Engine::new_untyped_for_test();
            let r = world(&mut e, seed).r();
            let answer = f(&mut e, r);
            (e, r, answer)
        };
        let (e, _, _) = run(&|e, r| e.call(0x0056_a8d0, &args![r]).u32());
        cleared_many += u32::from(e.mem.u32(R_CONTROL + 4 * C_SET_CHILD) >= 2);
        let (e, _, answer) = run(&|e, r| u32::from(e.call(0x0056_aac0, &args![r]).bool()));
        loops += u32::from(e.mem.u32(R_CONTROL + 4 * C_VISITED_ADD) >= 2);
        acyclic += answer;
        cyclic += 1 - answer;
        by_id += e.mem.u32(R_CONTROL + 4 * C_FORM_BY_ID);
        let (e, _, _) = run(&|e, r| e.call(0x0056_ac00, &args![r]).u32());
        nested += u32::from(e.mem.u32(R_CONTROL + 4 * C_SET_DISABLED) >= 2);
        let (e, r, answer) = run(&|e, r| u32::from(e.call(0x0056_ae60, &args![r]).bool()));
        let base = e.mem.u32(r + BASE);
        if answer != 0 {
            match e.mem.u8(base + B_TYPE) {
                0x1b => container += 1,
                _ => actor_base += 1,
            }
        }
        let (e, r, answer) = run(&|e, r| u32::from(e.call(0x0056_af40, &args![r]).bool()));
        if answer != 0 {
            if e.mem.u32(r + LIST + L_LEVELED) != 0 {
                leveled += 1;
            } else {
                templated += 1;
            }
        }
        let (e, r, _) = run(&|e, r| e.call(0x0056_b0b0, &args![r]).u32());
        restored += u32::from(e.mem.u32(R_CONTROL + 4 * C_BASE_10) > 0)
            + u32::from(e.mem.u32(r + BASE) != 0 && e.mem.u32(r + BASE) >> 24 == 0x0d);
        let (e, r, answer) = run(&|e, r| u32::from(e.call(0x0056_b250, &args![r]).bool()));
        if e.mem.u32(r + A_LARGE_1) == 0 && e.mem.u32(r + BASE) != 0 {
            by_size[answer as usize] += 1;
        }
    }
    assert!(cleared_many > 0, "no seed clears two decal nodes");
    assert!(loops > 0, "no seed walks two links of enable state parents");
    assert!(
        acyclic > 0 && cyclic > 0,
        "the parent loop ends one way only"
    );
    assert!(by_id > 0, "no seed resolves a link by id");
    assert!(nested > 0, "no seed updates two children");
    assert!(container > 0, "no container respawns");
    assert!(actor_base > 0, "no actor base respawns");
    assert!(
        leveled > 0 && templated > 0,
        "leveled or templated: one way only"
    );
    assert!(restored > 0, "no seed restores the original base");
    assert!(
        by_size[0] > 0 && by_size[1] > 0,
        "the bound size decides one way only: {by_size:?}"
    );
}

/// `0056acb0`'s stand-in setters each see their call: holder's list, then the item's, then the
/// item's slot 0x48, on a seed that reaches the end.
#[test]
fn add_dropped_item_reaches_the_end() {
    let reached = SEEDS.iter().any(|&seed| {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed);
        e.call(0x0056_acb0, &args![w.pick(1), w.pick(2)]);
        e.mem.u32(R_CONTROL + 4 * C_SETTERS) == 2 && e.mem.u32(R_CONTROL + 4 * C_SLOT_48) == 1
    });
    assert!(reached, "no seed drops an item");
}

/// The joined list's add sees the `NiPointer` to the multi-bound, which is released after.
#[test]
fn add_joined_multi_bound_hands_on_the_pointer() {
    let mut e = Engine::new_untyped_for_test();
    let w = world(&mut e, 3);
    e.call(0x0056_c810, &args![w.r(), w.pick(2)]);
    assert_eq!(e.mem.u32(w.r() + 0xd0), w.pick(2));
    assert_eq!(e.mem.u32(RELEASED), w.pick(2));
    assert_eq!(e.mem.u32(R_CONTROL + 4 * C_LIST_ADD), 1);
}
