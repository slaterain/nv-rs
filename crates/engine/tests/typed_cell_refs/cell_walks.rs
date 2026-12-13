//! The cell's walks (`0054d090` to `00552390`) run on a cell from a seed: an exterior cell at grid
//! (1, 2) or an interior one, its list of references (each with a base form of a type from a
//! table or one of the marker forms, form flags, a position inside or outside the cell, teleport
//! data leading to a world space, an interior cell, an exterior one or nowhere, a distance, and the
//! answers its stand-in slots and tests give), an interior cell its doors may lead into, and the
//! door walk's static state.
//!
//! What stands in: the cell's lock, the reference classes' slots, the teleport data, the land and
//! water, the distance tests, the callback, the containers of the door walk, the array and list
//! appends, the extra data list's getters, the reattach check's tests and steps, the allocator and
//! the reference's setters, the scene node's children and their tests. They answer words kept in
//! the objects and count their calls in the control page, so what the walks reach shows.
//! Translations run for the cell's interior and point tests (`00425fd0`, `00550200`), its world
//! space (`0054ddd0`), the reference's parent cell (`008d6f30`), the rotation's address
//! (`00430830`), the list step (`0057cbe0`), the point maths (`00439ef0`, `004a7290`), the
//! game loader's flag (`0042ce10`) and the data handler's id test (`00469860`).
//!
//! The reference's members the walks call run as themselves, on each reference's state: its
//! persistence (`005653d0`: its form flag `0x400`, its file and the file's master, from
//! [`super::give_persistence`]; `TESForm::GetFile` and the save object's and data handler's tests
//! as their translations), its persistent flag (`00565450`), its encounter zone (`00567d20`: the
//! extra data's zone, the parent cell's and the world space's stand in) and the marker's owner set
//! (`00567ad0`: the extra data's owner set stands in and counts, the reference's slot 0x48 too).

use super::{give_persistence, persistence_stand_ins, ret, Draw, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::cell_refs::{cell_walks, CELL_REFS};

/// The control page: the counts of the stand-ins (`COUNTS + 4 * K`), the last word each was
/// handed past `this` (`LAST + 4 * K`), and the answers the world keeps outside its objects.
const W: u32 = 0x0340_0000;
const COUNTS: u32 = W;
const LAST: u32 = W + 0x200;
const NOW: u32 = W + 0x400;
const DELAY: u32 = W + 0x404;
const JIP_LIST: u32 = W + 0x408;
const BLOCKS: u32 = W + 0x40c;
/// The vtable every reference shares, which the reference's constructor gives a new one.
const REF_VT: u32 = W + 0x410;

/// What the counts are kept for.
const LOCKED: u32 = 0;
const UNLOCKED: u32 = 1;
const CALLBACKS: u32 = 2;
const WORLD_WALKS: u32 = 3;
const LIST_ADDS: u32 = 4;
const APPENDS: u32 = 5;
const FRONT_INSERTS: u32 = 6;
const PERSISTENT: u32 = 7;
const RESETS: u32 = 8;
const DELETED: u32 = 9;
const RESURRECTED: u32 = 10;
const LOCATED: u32 = 11;
const ROTATED: u32 = 12;
const LOCKED_AGAIN: u32 = 13;
const DESTROYED: u32 = 14;
const FLAGGED_2000: u32 = 15;
const EMPTIED: u32 = 16;
const ACTION_FLAGS: u32 = 17;
const DROPPED_CLEARED: u32 = 18;
const DROPPED_REMOVED: u32 = 19;
const POPPED: u32 = 20;
const SITES: u32 = 21;
const TAKEN: u32 = 22;
const PICKED_UP: u32 = 23;
const SYNCHRONIZED: u32 = 24;
const DETACH_CLEARED: u32 = 25;
const ATEXITS: u32 = 26;
const DROPS: u32 = 27;
const CLEARS: u32 = 28;
const DISTANCES: u32 = 29;
const ADDED: u32 = 30;
const OWNED: u32 = 31;
const MARKED_CHANGED: u32 = 32;
const STEPS: usize = 33;

/// The exe's globals the walks read.
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
const FLT_MAX_FLOAT: u32 = 0x0101_6970;
const COC_MARKERS: [u32; 3] = [0x011c_a24c, 0x011c_a244, 0x011c_a248];
const EXCLUDED_DOOR: u32 = 0x011c_a258;
const WALK_GUARD: u32 = 0x011c_a204;
const WALK_DEPTH: u32 = 0x011c_a1e8;
const WALK_VISITED: u32 = 0x011c_a1f8;
const ORIGIN: u32 = 0x011f_426c;
const MARKER_FORM: u32 = 0x011c_3f40;
const GAME_LOADER: u32 = 0x011d_df38;
const PLAYER: u32 = 0x011d_ea3c;
const PAGES: [u32; 9] = [
    0x0102_3000,
    0x0101_6000,
    0x011c_a000,
    0x011c_3000,
    0x0118_b000,
    0x011f_4000,
    0x011d_d000,
    0x011d_e000,
    W,
];

/// A cell: its flags (interior bit), exterior data, land, water height (a double), detach time,
/// encounter zone and world space.
const CELL_SIZE: u32 = 0x100;
const CELL_FLAGS: u32 = 0x24;
const CELL_DATA: u32 = 0x48;
const CELL_LAND: u32 = 0x60;
const CELL_WATER: u32 = 0x68;
const CELL_DETACH: u32 = 0x70;
const CELL_ZONE: u32 = 0x74;
const CELL_LIST: u32 = 0xac;
const CELL_WORLD: u32 = 0xc0;
/// A reference: its form flags, id, base form, parent cell, extra list, actor part, and the words
/// its stand-ins answer.
const REF_SIZE: u32 = 0x1c0;
const R_FLAGS: u32 = 8;
const R_ID: u32 = 0xc;
const R_BASE: u32 = 0x20;
const R_CELL: u32 = 0x40;
const R_EXTRA: u32 = 0x44;
const R_PART: u32 = 0xac;
const R_YES: u32 = 0x100;
const R_IS_ACTOR: u32 = 0x104;
const R_DELETED: u32 = 0x108;
const R_START_CELL: u32 = 0x10c;
const R_START_WORLD: u32 = 0x110;
const R_SHOULD_DELETE: u32 = 0x114;
const R_TELEPORT: u32 = 0x118;
const R_DISTANCE: u32 = 0x120;
const R_TIME_OK: u32 = 0x12c;
const R_HELD: u32 = 0x130;
const R_DESTRUCTIBLE: u32 = 0x134;
const R_ZONE: u32 = 0x138;
const R_DEAD: u32 = 0x13c;
const R_WORLD_SPACE: u32 = 0x140;
const R_DIALOGUE: u32 = 0x144;
const R_POSITION: u32 = 0x150;
const R_START: u32 = 0x160;
const R_ROTATION: u32 = 0x16c;
const R_MODEL: u32 = 0x180;
const R_DROPPED: u32 = 0x184;
const R_ASH: u32 = 0x188;
const R_CHANGES: u32 = 0x18c;
const R_COUNT: u32 = 0x190;
/// A base form: its vtable, type, the word `0046f070` and the filter answer, its destruction, its
/// cast, the actor base data's flag answer and the container's flags byte.
const BASE_SIZE: u32 = 0xa0;
const B_TYPE: u32 = 4;
const B_TEST: u32 = 0x40;
const B_DESTRUCTION: u32 = 0x44;
const B_CAST: u32 = 0x48;
const B_ACTOR_FLAG: u32 = 0x4c;
const B_CONTAINER_FLAGS: u32 = 0x98;
/// Teleport data: the target reference, the position, the world space and the cell.
const T_TARGET: u32 = 0;
const T_POSITION: u32 = 4;
const T_WORLD: u32 = 0x10;
const T_CELL: u32 = 0x14;

/// The callback the walks hand references to.
const CALLBACK: u32 = 0x00a1_0000;
/// The world spaces doors lead to.
const WORLDS: [u32; 2] = [0x0712_0000, 0x0712_0100];

/// The base form types the seeds pick from: doors, containers, the reattach check's types, the
/// fallback of the centre-on-cell placement, actors' and others.
const KINDS: [u8; 12] = [
    0x1c, 0x1c, 0x1b, 0x1b, 0x1d, 0x26, 0x20, 0x2a, 0x2b, 0x1e, 0x15, 0x29,
];
/// The limits the range walks are given (bits): `FLT_MAX`, ordinary, 2^24 (whose room after a
/// distance of `0.5 + 2^-40` rounds differently at 24 and 53 bits), a signalling and a quiet NaN.
const LIMITS: &[u32] = &[
    0x7f7f_ffff,
    0x461c_4000,
    0x4b80_0000,
    0x7f80_0001,
    0x7fc0_0000,
];
/// The distances (`ST0`) the references keep.
const DISTANCES_BITS: [u64; 4] = [
    0x3fe0_0000_0000_1000, // 0.5 + 2^-40
    0x4059_1000_0000_0001,
    0x4008_0000_0000_0000,
    0x4202_a05f_2000_0000,
];
/// The positions' x and y: inside the cell at grid (1, 2) or not.
const XS: [u32; 4] = [0x459c_4400, 0x460c_a100, 0xc2c8_0000, 0x4580_0000];
const YS: [u32; 2] = [0x460c_a300, 0x463b_8000];

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
];

fn junk(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for at in (0..size).step_by(4) {
        e.mem.set_u32(block + at, 0x6b6b_0000 | at);
    }
    block
}

fn words(e: &mut Engine, at: u32, values: &[u32]) {
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *v);
    }
}

fn count<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(COUNTS + 4 * K);
    e.mem.set_u32(COUNTS + 4 * K, n + 1);
    e.mem
        .set_u32(LAST + 4 * K, a.get(1).copied().unwrap_or(a[0]));
    Ret::default()
}

fn counted(e: &Engine, k: u32) -> u32 {
    e.mem.u32(COUNTS + 4 * k)
}

/// A stand-in answering the word at `this + AT`.
fn at<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(AT)))
}

/// A stand-in on a reference's extra data list answering the reference's word at `AT`.
fn of_list<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_sub(R_EXTRA).wrapping_add(AT)))
}

/// The containers of the door walk and the cell's linked lists: nodes `{next, 0x6b, item}` from
/// the head at the container's first word.
fn push_node(e: &mut Engine, list: u32, item: u32) {
    let node = junk(e, 12);
    let head = e.mem.u32(list);
    words(e, node, &[head]);
    e.mem.set_u32(node + 8, item);
    e.mem.set_u32(list, node);
}

fn stand_ins(e: &mut Engine) {
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.register(0x0054_1ac0, count::<LOCKED>);
    e.register(0x0054_1ae0, count::<UNLOCKED>);
    for slot in [0x100, 0x160, 0x298, 0x294, 0x22c] {
        let answer: engine_core::AbiFn = match slot {
            0x100 => at::<R_IS_ACTOR>,
            0x160 => at::<R_DELETED>,
            0x298 => at::<R_START_CELL>,
            0x294 => at::<R_START_WORLD>,
            _ => at::<R_SHOULD_DELETE>,
        };
        e.register(VT_FN + slot, answer);
    }
    e.register(VT_FN + 0x1f4, |_, a| ret(a[0] + R_POSITION));
    e.register(VT_FN + 0x208, count::<PERSISTENT>);
    e.register(VT_FN + 0xc4, count::<RESETS>);
    e.register(VT_FN + 0x324, count::<RESURRECTED>);
    e.register(VT_FN + 0x170, |e, a| {
        for i in 0..3 {
            let v = e.mem.u32(a[0] + R_START + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        Ret::default()
    });
    e.register(VT_FN + 0x16c, |e, a| {
        for i in 0..3 {
            let v = e.mem.u32(a[0] + R_ROTATION + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    // The base forms' slot 0xf8 (leveled or templated): never.
    e.register(VT_FN + 0xf8, |_, _| ret(0));
    // The cast object's part (+0x3c) slot 4: its word at +4.
    e.register(VT_FN + 4, at::<4>);
    // Teleport data.
    e.register(0x0056_8e50, at::<R_TELEPORT>);
    e.register(0x0071_7e50, |_, a| ret(a[0] + T_POSITION));
    e.register(0x0043_a320, at::<T_WORLD>);
    e.register(0x0043_a2b0, at::<T_CELL>);
    // The land, its height (`(land, point, out)`) and the cell's water height.
    e.register(0x0054_6fb0, at::<CELL_LAND>);
    e.register(0x0053_f180, |e, a| {
        let h = e.mem.u32(a[0]);
        e.mem.set_u32(a[2], h);
        Ret::default()
    });
    e.register(0x0054_71e0, |e, a| Ret {
        st0: f64::from_bits(e.mem.u64(a[0] + CELL_WATER)),
        ..Ret::default()
    });
    // The distance test (`cdecl(position, point, radius)`): out of range (0 or 1) when the x is
    // above the radius; the radius kept.
    e.register(0x004b_5440, |e, a| {
        count::<DISTANCES>(e, &[a[0], a[2]]);
        let x = e.mem.f32(a[0]);
        let radius = f32::from_bits(a[2]);
        ret(if x > radius {
            1
        } else if x == radius {
            0
        } else {
            u32::MAX
        })
    });
    e.register(0x0043_90c0, |e, a| {
        ret(u32::from((0..3).all(|i| {
            e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i)
        })))
    });
    e.register(0x0057_2380, |e, a| Ret {
        st0: f64::from_bits(e.mem.u64(a[0] + R_DISTANCE)),
        ..Ret::default()
    });
    e.register(CALLBACK, |e, a| {
        count::<CALLBACKS>(e, a);
        ret(e.mem.u32(a[0] + R_YES) ^ (a[1] & 1))
    });
    // The door walk's containers.
    e.register(0x0048_f200, |e, a| {
        words(e, a[0], &[0, 0, 0]);
        ret(a[0])
    });
    e.register(0x0055_97d0, |e, a| {
        count::<LIST_ADDS>(e, a);
        let item = e.mem.u32(a[1]);
        push_node(e, a[0], item);
        Ret::default()
    });
    e.register(0x0049_c680, |e, a| {
        let wanted = e.mem.u32(a[1]);
        let mut node = e.mem.u32(a[0]);
        while node != 0 && e.mem.u32(node + 8) != wanted {
            node = e.mem.u32(node);
        }
        ret(node)
    });
    e.register(0x0055_9c30, |e, a| {
        count::<CLEARS>(e, a);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0055_9810, |e, a| {
        count::<DROPS>(e, a);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x00ec_658f, |e, a| {
        count::<ATEXITS>(e, a);
        ret(0)
    });
    e.register(0x0058_85f0, count::<WORLD_WALKS>);
    // The door lists: the array's append (`{data, capacity, size}`), the flags test, the filter
    // and the linked list's front insert.
    e.register(0x007c_b2e0, |e, a| {
        count::<APPENDS>(e, a);
        let size = e.mem.u32(a[0] + 8);
        let item = e.mem.u32(a[1]);
        let data = e.mem.u32(a[0]);
        e.mem.set_u32(data + 4 * (size % 8), item);
        e.mem.set_u32(a[0] + 8, size + 1);
        Ret::default()
    });
    e.register(0x0043_7b90, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + R_FLAGS) & 0x820 != 0))
    });
    e.register(0x0051_94d0, at::<B_TEST>);
    e.register(0x005a_e3d0, |e, a| {
        count::<FRONT_INSERTS>(e, a);
        let item = e.mem.u32(a[1]);
        push_node(e, a[0], item);
        Ret::default()
    });
    // The reattach check.
    e.register(0x0086_7e30, |e, _| ret(e.mem.u32(NOW)));
    e.register(0x0054_6af0, at::<CELL_DETACH>);
    e.register(0x0054_6b10, |e, a| {
        count::<DETACH_CLEARED>(e, a);
        e.mem.set_u32(a[0] + CELL_DETACH, a[1] | a[2]);
        Ret::default()
    });
    e.register(0x0054_6c20, at::<CELL_ZONE>);
    e.register(0x0052_6100, |e, _| ret(e.mem.u32(DELAY)));
    e.register(0x0052_62a0, at::<0>);
    e.register(0x0052_6120, at::<4>);
    // `GetRefPersists`' callees with no native body, and a data handler that is not clearing.
    persistence_stand_ins(e);
    e.register(0x0088_1c90, |e, a| {
        ret(e.mem.u32(a[0] + R_TIME_OK) & u32::from(a[1] == e.mem.u32(NOW)))
    });
    e.register(0x0057_7de0, at::<R_HELD>);
    e.register(0x0045_2370, at::<R_DESTRUCTIBLE>);
    e.register(0x0047_5400, at::<B_DESTRUCTION>);
    e.register(0x0047_7090, count::<DESTROYED>);
    // `GetEncounterZone`'s callees: the extra data's zone (the reference's word), the reference's
    // world space (its word) and the world space's zone (the world space's first word). The parent
    // cell's runs as its translation, the cell's zone stands in above.
    e.register(0x0042_1c30, of_list::<R_ZONE>);
    e.register(0x0057_5d70, at::<R_WORLD_SPACE>);
    e.register(0x0045_8400, at::<0>);
    e.register(0x0087_f4a0, at::<R_DEAD>);
    e.register(0x0057_2270, count::<DELETED>);
    e.register(0x0057_5830, |e, a| {
        count::<LOCATED>(e, a);
        let x = e.mem.u32(a[1]);
        e.mem.set_u32(LAST + 4 * LOCATED, x);
        Ret::default()
    });
    e.register(0x0057_5700, |e, a| {
        count::<ROTATED>(e, a);
        words(e, LAST + 4 * ROTATED, &a[1..4]);
        Ret::default()
    });
    e.register(0x0056_9250, count::<LOCKED_AGAIN>);
    // The dropped item list's pop: the next node's words into the head, or the head emptied.
    e.register(0x0063_f7b0, |e, a| {
        count::<POPPED>(e, a);
        let next = e.mem.u32(a[0] + 4);
        let (item, after) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + 4))
        };
        words(e, a[0], &[item, after]);
        Ret::default()
    });
    e.register(0x00ec_43fb, |e, a| ret(e.mem.u32(a[0] + B_CAST)));
    e.register(0x005a_c750, count::<ACTION_FLAGS>);
    e.register(0x0046_1580, |e, a| {
        ret(e.mem.u32(a[0] - 0x30 + B_ACTOR_FLAG) & a[1])
    });
    // `ScriptLocals` of a list: the word after the list's own.
    e.register(0x0041_8830, |e, a| ret(e.mem.u32(a[0] + 4)));
    // The extra data list's getters and steps.
    e.register(0x0042_e250, of_list::<R_MODEL>);
    e.register(0x0041_df90, of_list::<R_DROPPED>);
    e.register(0x0041_de40, count::<DROPPED_CLEARED>);
    e.register(0x0041_dfd0, count::<DROPPED_REMOVED>);
    e.register(0x0041_e310, of_list::<R_ASH>);
    e.register(0x0041_8520, of_list::<R_CHANGES>);
    e.register(0x0042_cde0, at::<0>);
    e.register(0x0041_8770, of_list::<R_COUNT>);
    e.register(0x0048_4610, count::<FLAGGED_2000>);
    e.register(0x0048_4580, count::<EMPTIED>);
    // The marker reference: its block (one a test reference fills, as the stand-ins keep their
    // words past the exe's 0x68 bytes), its constructor (the shared vtable, no teleport data or
    // link), its base form set, the owner set on its extra data list (the owner kept) and its
    // slot 0x48 (the owner set's mark of the change).
    e.register(0x0040_1000, |e, a| {
        let n = e.mem.u32(BLOCKS);
        e.mem.set_u32(BLOCKS, n + 1);
        ret(if n % 3 == 2 {
            0
        } else {
            junk(e, a[0].max(REF_SIZE))
        })
    });
    e.register(0x0055_a2f0, |e, a| {
        let vt = e.mem.u32(REF_VT);
        e.mem.set_u32(a[0], vt);
        e.mem.set_u32(a[0] + R_TELEPORT, 0);
        ret(a[0])
    });
    e.register(0x0057_5690, |e, a| {
        e.mem.set_u32(LAST + 4 * OWNED + 0x80, a[1]);
        Ret::default()
    });
    e.register(0x0041_9700, count::<OWNED>);
    e.register(VT_FN + 0x48, count::<MARKED_CHANGED>);
    e.register(0x0054_8230, count::<ADDED>);
    e.register(0x0046_f070, at::<B_TEST>);
    e.register(0x0048_1f30, |_, a| ret(a[0] & 1));
    e.register(0x0057_4b30, |e, a| {
        count::<TAKEN>(e, a);
        words(e, LAST + 4 * TAKEN + 0x80, &a[2..5]);
        Ret::default()
    });
    e.register(0x0057_2230, count::<PICKED_UP>);
    // The scene node: its count and children (`{count, children...}`), the child's reference, its
    // flag and the actor part's two bytes.
    e.register(0x0043_b480, at::<0>);
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register(0x0056_f930, at::<0>);
    e.register(0x0055_2470, at::<4>);
    e.register(0x0055_2490, at::<0>);
    e.register(0x0055_24b0, at::<4>);
    e.register(0x0093_3840, at::<R_DIALOGUE>);
    e.register(0x00c6_c3d0, count::<SYNCHRONIZED>);
}

/// A seed's world.
struct World {
    cell: u32,
    refs: Vec<u32>,
    other: u32,
}

fn cell(e: &mut Engine, interior: bool, world: u32) -> u32 {
    let c = junk(e, CELL_SIZE);
    e.mem.set_u8(c + CELL_FLAGS, u8::from(interior) | 0x6a);
    let data = junk(e, 0x10);
    words(e, data, &[1, 2]);
    e.mem.set_u32(c + CELL_DATA, data);
    e.mem.set_u32(c + CELL_WORLD, world);
    // No encounter zone ([`world`] gives the main cell one).
    e.mem.set_u32(c + CELL_ZONE, 0);
    words(e, c + CELL_LIST, &[0, 0]);
    c
}

/// The cell's list of `items` (the first node in the cell).
fn set_list(e: &mut Engine, c: u32, items: &[u32]) {
    let mut node = c + CELL_LIST;
    words(e, node, &[0, 0]);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = junk(e, 8);
            e.mem.set_u32(node + 4, next);
            node = next;
        } else {
            e.mem.set_u32(node + 4, 0);
        }
    }
}

fn base(e: &mut Engine, d: &mut Draw, kind: u8) -> u32 {
    let b = junk(e, BASE_SIZE);
    let vtable = junk(e, 0x100);
    e.mem.set_u32(vtable + 0xf8, VT_FN + 0xf8);
    e.mem.set_u32(b, vtable);
    e.mem.set_u8(b + B_TYPE, kind);
    e.mem.set_u32(b + B_TEST, d.next(2));
    e.mem.set_u32(b + B_DESTRUCTION, 0x0713_0000 + d.next(16));
    e.mem.set_u32(b + B_ACTOR_FLAG, [0, 8][d.next(2) as usize]);
    e.mem
        .set_u8(b + B_CONTAINER_FLAGS, [0x6d, 2, 0x6f][d.next(3) as usize]);
    let cast = if d.next(3) == 0 {
        0
    } else {
        let object = junk(e, 0x50);
        let part_vtable = junk(e, 0x10);
        e.mem.set_u32(part_vtable + 4, VT_FN + 4);
        e.mem.set_u32(object + 0x3c, part_vtable);
        e.mem.set_u32(object + 0x40, d.next(2));
        object
    };
    e.mem.set_u32(b + B_CAST, cast);
    b
}

/// The stand-in vtable every reference shares.
fn ref_vtable(e: &mut Engine) -> u32 {
    let vt = junk(e, 0x400);
    for slot in (0..0x400).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// One reference from the draw: `markers` are the bases of the marker globals, `cells` the cells
/// its teleport may lead to.
fn reference(e: &mut Engine, d: &mut Draw, vt: u32, markers: &[u32], cells: [u32; 2]) -> u32 {
    let r = junk(e, REF_SIZE);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(
        r + R_FLAGS,
        [0, 0, 0, 0x20, 0x800, 0x6b00][d.next(6) as usize],
    );
    e.mem.set_u32(
        r + R_ID,
        [0x0001_2345, 0xff00_0042, 0x0002_0001][d.next(3) as usize],
    );
    let b = if d.next(4) == 0 {
        markers[d.next(markers.len() as u32) as usize]
    } else {
        let kind = KINDS[d.next(KINDS.len() as u32) as usize];
        base(e, d, kind)
    };
    e.mem.set_u32(r + R_BASE, b);
    e.mem
        .set_u32(r + R_CELL, [cells[0], cells[1], 0][d.next(3) as usize]);
    // The extra list's `ScriptLocals`: none, or ones with an action list.
    let locals = if d.next(3) == 0 {
        let l = junk(e, 0x10);
        e.mem.set_u32(l + 8, 1);
        l
    } else {
        0
    };
    e.mem.set_u32(r + R_EXTRA + 4, locals);
    let v = [6, 4, 2, 3, 4, 5, 2, 2, 4, 4].map(|n| d.next(n));
    for (offset, v) in [
        (R_YES, v[0]),
        (R_DELETED, v[1]),
        (R_SHOULD_DELETE, v[2]),
        (R_TIME_OK, v[4]),
        (R_HELD, v[5]),
        (R_DESTRUCTIBLE, v[6]),
        (R_DEAD, v[7]),
        (R_DIALOGUE, v[9]),
    ] {
        e.mem.set_u32(r + offset, u32::from(v == 1));
    }
    // What `GetRefPersists` (`005653d0`) and the persistent flag (`00565450`) read: the form flag
    // `0x400` (one in four), and no file, a file whose master is none (it persists by its file) or
    // one whose master is set (its flag decides).
    let file = [0, 2, 6][v[3] as usize];
    give_persistence(e, r, file | u32::from(v[8] == 1));
    // No world space of its own ([`world`] gives the cell's references theirs).
    e.mem.set_u32(r + R_WORLD_SPACE, 0);
    e.mem.set_u32(r + R_IS_ACTOR, u32::from(d.next(3) == 0));
    e.mem
        .set_u32(r + R_START_CELL, [cells[0], 0][d.next(2) as usize]);
    e.mem.set_u32(
        r + R_START_WORLD,
        [WORLDS[0], WORLDS[1]][d.next(2) as usize],
    );
    e.mem.set_u32(
        r + R_ZONE,
        [0, 0x0714_0000, 0x0714_0100][d.next(3) as usize],
    );
    e.mem
        .set_u64(r + R_DISTANCE, DISTANCES_BITS[d.next(4) as usize]);
    words(
        e,
        r + R_POSITION,
        &[XS[d.next(4) as usize], YS[d.next(2) as usize], 0x4120_0001],
    );
    words(
        e,
        r + R_START,
        &[XS[d.next(4) as usize], YS[d.next(2) as usize], 0x4220_0003],
    );
    words(e, r + R_ROTATION, &[0x3f00_0005, 0x3e00_0007, 0x3d00_0009]);
    e.mem.set_u32(r + R_MODEL, d.next(2));
    e.mem
        .set_u32(r + R_ASH, [0, 0x0715_0000][d.next(2) as usize]);
    let changes = if d.next(4) == 0 {
        0
    } else {
        let c = junk(e, 8);
        e.mem.set_u32(c, u32::from(d.next(3) == 0));
        c
    };
    e.mem.set_u32(r + R_CHANGES, changes);
    e.mem
        .set_u32(r + R_COUNT, [1, 0xfffe, 0x0001_8003][d.next(3) as usize]);
    let dropped = dropped_list(e, d, vt);
    e.mem.set_u32(r + R_DROPPED, dropped);
    let part = if d.next(4) == 0 {
        0
    } else {
        let p = junk(e, 8);
        words(e, p, &[d.next(3).min(1), u32::from(d.next(3) == 0)]);
        p
    };
    e.mem.set_u32(r + R_PART, part);
    let teleport = match d.next(5) {
        0 | 1 => 0,
        n => {
            let t = junk(e, 0x20);
            words(
                e,
                t + T_POSITION,
                &[XS[d.next(4) as usize], YS[d.next(2) as usize], 0x4100_0011],
            );
            e.mem.set_u32(t + T_TARGET, 0);
            e.mem.set_u32(
                t + T_WORLD,
                if n == 2 {
                    WORLDS[d.next(2) as usize]
                } else {
                    0
                },
            );
            e.mem.set_u32(
                t + T_CELL,
                if n == 3 { cells[d.next(2) as usize] } else { 0 },
            );
            t
        }
    };
    e.mem.set_u32(r + R_TELEPORT, teleport);
    r
}

/// A dropped item list: none, or one to three items (`{item, next}` nodes).
fn dropped_list(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let n = [0, 0, 1, 3][d.next(4) as usize];
    if n == 0 {
        return 0;
    }
    let mut next = 0;
    for _ in 0..n {
        let item = junk(e, REF_SIZE);
        e.mem.set_u32(item, vt);
        e.mem.set_u32(item + R_DELETED, d.next(2));
        let node = junk(e, 8);
        words(e, node, &[item, next]);
        next = node;
    }
    next
}

/// The world of `seed`: the cell (interior when `interior`), its references, an interior cell its
/// doors may lead into (with references of its own), and the globals.
fn world(e: &mut Engine, seed: u32, interior: bool) -> World {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x0d4b);
    e.set_global(FLT_MAX_DOUBLE, f64::from(f32::MAX));
    e.set_global(FLT_MAX_FLOAT, f32::MAX.to_bits());
    words(e, ORIGIN, &[0x3f80_0001, 0x4000_0003, 0x4040_0005]);
    e.mem.set_u32(NOW, 1000);
    e.mem.set_u32(DELAY, 100);
    let vt = ref_vtable(e);
    e.mem.set_u32(REF_VT, vt);
    let markers: Vec<u32> = (0..5)
        .map(|i| {
            let kind = [0x20, 0x1c, 0x1e, 0x1c, 0x20][i];
            base(e, &mut d, kind)
        })
        .collect();
    for (global, form) in COC_MARKERS.iter().zip(&markers) {
        e.set_global(*global, *form);
    }
    e.set_global(EXCLUDED_DOOR, markers[3]);
    e.set_global(MARKER_FORM, markers[4]);
    let loader = junk(e, 0x250);
    e.mem
        .set_u32(loader + 0x244, [0, 1, 4, 2][d.next(4) as usize] | 0x100);
    e.set_global(GAME_LOADER, loader);
    let main = cell(e, interior, WORLDS[0]);
    let other = cell(e, true, 0);
    let cells = [other, main];
    let count = 1 + d.next(7);
    let refs: Vec<u32> = (0..count)
        .map(|_| {
            if d.next(10) == 0 {
                0
            } else {
                reference(e, &mut d, vt, &markers, cells)
            }
        })
        .collect();
    set_list(e, main, &refs);
    // Teleports whose target is another reference with teleport data of its own.
    for (i, r) in refs.iter().enumerate() {
        if *r == 0 {
            continue;
        }
        let t = e.mem.u32(r + R_TELEPORT);
        if t != 0 && d.next(2) == 0 {
            let target = refs[(i + 1) % refs.len()];
            e.mem.set_u32(t + T_TARGET, target);
        }
    }
    let inner: Vec<u32> = (0..d.next(3))
        .map(|_| reference(e, &mut d, vt, &markers, cells))
        .collect();
    set_list(e, other, &inner);
    let player = junk(e, REF_SIZE);
    e.mem.set_u32(player, vt);
    e.mem.set_u32(player + R_BASE, markers[2]);
    e.mem
        .set_u32(player + R_CELL, [main, 0][d.next(2) as usize]);
    words(
        e,
        player + R_POSITION,
        &[0x4500_0013, 0x4500_0015, 0x4500_0017],
    );
    e.set_global(PLAYER, player);
    // The cell's land, water, detach time and zone.
    let land = if d.next(3) == 0 {
        0
    } else {
        let l = junk(e, 8);
        e.mem.set_u32(
            l,
            [0x4120_0000, 0xc2c8_0000, 0x4348_0001][d.next(3) as usize],
        );
        l
    };
    e.mem.set_u32(main + CELL_LAND, land);
    e.mem.set_u64(
        main + CELL_WATER,
        [
            0x4024_0000_0000_0001,
            0xc059_0000_0000_0000,
            0x7ff0_0000_0000_0001,
        ][d.next(3) as usize],
    );
    e.mem.set_u32(
        main + CELL_DETACH,
        [0, u32::MAX, 950, 800, 1100][d.next(5) as usize],
    );
    let zone = if d.next(2) == 0 {
        0
    } else {
        let z = junk(e, 8);
        words(e, z, &[d.next(2), 0x6b00 | d.next(2)]);
        z
    };
    e.mem.set_u32(main + CELL_ZONE, zone);
    // A zone of the references' own, whose test fails or holds by seed.
    let own_zone = junk(e, 8);
    e.mem.set_u32(own_zone, d.next(2));
    // A world space `GetEncounterZone` falls back to when a reference's extra data and cell give no
    // zone: its zone the references' own or none.
    let world_space = junk(e, 8);
    e.mem
        .set_u32(world_space, [own_zone, 0][d.next(2) as usize]);
    for r in refs.iter().filter(|r| **r != 0) {
        let picked = match e.mem.u32(r + R_ZONE) {
            0x0714_0100 => zone,
            0x0714_0000 => own_zone,
            _ => 0,
        };
        e.mem.set_u32(r + R_ZONE, picked);
        e.mem
            .set_u32(r + R_WORLD_SPACE, [0, world_space][d.next(2) as usize]);
    }
    World {
        cell: main,
        refs,
        other,
    }
}

/// The cell's list without its null items: the walks that read each item's flags at once
/// (`0054d090`, `0054da20`, `0054df30`) meet none in the game.
fn without_nulls(e: &mut Engine, w: &World) {
    let items: Vec<u32> = w.refs.iter().copied().filter(|r| *r != 0).collect();
    set_list(e, w.cell, &items);
}

/// What every Diff of the walks names and leaves to the translations.
trait WalksCase {
    fn walks_case(self) -> Diff;
}

impl WalksCase for Diff {
    fn walks_case(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .family(&leaf::LEAVES)
            // The other families' functions run as their translations or stand in.
            .goes_by_address(&[
                0x0054_1ac0,
                0x0054_1ae0,
                0x0042_5fd0,
                0x0055_0200,
                0x0043_0830,
                0x0042_ce10,
                0x0041_df90,
                0x0041_de40,
                0x0041_dfd0,
                0x0041_e310,
                0x0041_8520,
                0x0042_cde0,
                0x0042_e250,
                0x0041_8770,
                0x004b_5440,
                0x0057_cbe0,
                0x0056_f930,
                0x00ec_658f,
                0x00ec_43fb,
                0x0049_c680,
                0x0043_b480,
                0x0043_b4a0,
                0x0043_9ef0,
                0x004a_7290,
                0x0048_4610,
                0x0048_4580,
                0x0046_9860,
                0x008d_6f30,
                0x0093_3840,
                0x0040_1000,
                // `GetRefPersists`' file, save object test and data handler test.
                0x0048_4e60,
                0x0047_c850,
                0x0042_26e0,
                // `GetEncounterZone`'s extra data zone and `SetOwner`'s owner set.
                0x0042_1c30,
                0x0041_9700,
            ])
            // Read in place: the cell's list, a form's type, the reference's extra list.
            .ignore_calls(&[0x0096_04f0, 0x0040_1170, 0x005d_43c0])
    }
}

/// The two points of a range walk: the same point twice, or two of the same value, or apart.
fn points(e: &mut Engine, shape: u32) -> (u32, u32) {
    let a = junk(e, 12);
    words(e, a, &[0x4580_0001, 0x460c_a003, 0x4100_0005]);
    let b = match shape {
        0 => a,
        1 => {
            let b = junk(e, 12);
            words(e, b, &[0x4580_0001, 0x460c_a003, 0x4100_0005]);
            b
        }
        _ => {
            let b = junk(e, 12);
            words(e, b, &[0x4590_0001, 0x460c_a003, 0x4100_0005]);
            b
        }
    };
    (a, b)
}

/// The arguments of a range walk: the cell, the points and limits, the callback and context.
fn range_args(e: &mut Engine, case: &engine_core::typed::diff::Case, cell: u32) -> Vec<u32> {
    let (a, b) = points(e, case.word(3));
    vec![
        cell,
        a,
        case.word(1),
        b,
        case.word(2),
        case.word(4),
        case.word(5),
    ]
}

const SHAPES: &[u32] = &[0, 1, 2];
const CALLBACKS_GIVEN: &[u32] = &[CALLBACK, 0];
const CONTEXTS: &[u32] = &[0x0071_0000, 0x0071_0001];

/// `0054da20` against its translation: the seeds' cells, every pair of limits (unset, set,
/// NaNs), the points the same, equal or apart, a null callback and both contexts.
#[test]
fn references_in_range() {
    Diff::new(entry!(
        0x0054_da20,
        cell_walks::references_in_range(u32, u32, f32, u32, f32, u32, u32) -> bool
    ))
    .walks_case()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(LIMITS),
        Input::Of(LIMITS),
        Input::Of(SHAPES),
        Input::Of(CALLBACKS_GIVEN),
        Input::Of(CONTEXTS),
    ])
    .max_cases(1200)
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        without_nulls(e, &w);
        range_args(e, case, w.cell)
    })
    .run()
    .assert_same();
}

/// The door walk's static state: the guard, the depth, and a visited cell already in its
/// container.
const STATES: &[u32] = &[0, 1, 2, 3];

fn walk_state(e: &mut Engine, state: u32, w: &World) {
    e.set_global(WALK_GUARD, [0u32, 3, 1, 3][state as usize]);
    e.set_global(WALK_DEPTH, u32::from(state == 2));
    words(e, WALK_VISITED, &[0, 0, 0]);
    if state == 3 {
        push_node(e, WALK_VISITED, w.other);
    }
}

/// `0054d4b0` against its translation: the seeds' cells (and a null one), the limits, the points,
/// the callback and the door walk's static state.
#[test]
fn references_in_range_through_doors() {
    Diff::new(entry!(
        0x0054_d4b0,
        cell_walks::references_in_range_through_doors(u32, u32, f32, u32, f32, u32, u32) -> bool
    ))
    .walks_case()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(LIMITS),
        Input::Of(LIMITS),
        Input::Of(SHAPES),
        Input::Of(CALLBACKS_GIVEN),
        Input::Of(CONTEXTS),
        Input::Of(STATES),
    ])
    .max_cases(1200)
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        walk_state(e, case.word(6), &w);
        let cell = if case.word(0) % 11 == 7 { 0 } else { w.cell };
        range_args(e, case, cell)
    })
    .run()
    .assert_same();
}

/// The room a door leaves at 2^24 less `0.5 + 2^-40`, under each thread's control word: the native
/// side stores what the translation stores.
#[test]
fn references_in_range_through_doors_rounds_the_room_by_thread() {
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x0054_d4b0,
            cell_walks::references_in_range_through_doors(u32, u32, f32, u32, f32, u32, u32) -> bool
        ))
        .walks_case()
        .control_words(&[control])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            walk_state(e, 0, &w);
            for r in w.refs.iter().filter(|r| **r != 0) {
                e.mem.set_u64(r + R_DISTANCE, DISTANCES_BITS[0]);
            }
            let (a, b) = points(e, 2);
            vec![
                w.cell,
                a,
                0x4b80_0000,
                b,
                0x7f7f_ffff,
                CALLBACK,
                0x0071_0000,
            ]
        })
        .run()
        .assert_same();
    }
}

/// The counts the translation of `f` reaches on each seed's world.
fn reached(seed: u32, interior: bool, f: impl Fn(&mut Engine, &World)) -> [u32; STEPS] {
    let mut e = Engine::new_untyped_for_test();
    let w = world(&mut e, seed, interior);
    f(&mut e, &w);
    std::array::from_fn(|k| counted(&e, k as u32))
}

fn sum(steps: impl Iterator<Item = [u32; STEPS]>) -> [u32; STEPS] {
    steps.fold([0; STEPS], |mut acc, s| {
        for (a, n) in acc.iter_mut().zip(s) {
            *a += n;
        }
        acc
    })
}

/// The range walks' seeds reach the callback many times, the distance test with each limit, the
/// door walk's world space walk, its adds to the visited and door containers, its recursion into
/// an interior cell (more locks than calls) and the containers' drops.
#[test]
fn range_walk_seeds_reach_every_branch() {
    let mut deeper = 0;
    let total = sum(SEEDS.iter().map(|&seed| {
        let steps = reached(seed, false, |e, w| {
            walk_state(e, 0, w);
            let (a, b) = points(e, 2);
            e.call(
                0x0054_d4b0,
                &args![w.cell, a, 0x461c_4000u32, b, 0x7f7f_ffffu32, CALLBACK, 0u32],
            );
        });
        deeper += u32::from(steps[LOCKED as usize] > 1);
        steps
    }));
    assert!(total[CALLBACKS as usize] > 40, "{total:?}");
    assert!(total[DISTANCES as usize] > 40, "{total:?}");
    assert!(total[WORLD_WALKS as usize] > 0, "{total:?}");
    assert!(total[LIST_ADDS as usize] > SEEDS.len() as u32, "{total:?}");
    assert!(total[DROPS as usize] > SEEDS.len() as u32, "{total:?}");
    assert_eq!(total[ATEXITS as usize], SEEDS.len() as u32);
    assert!(
        deeper > 0,
        "no walk goes through a door into the interior cell"
    );
    assert_eq!(total[LOCKED as usize], total[UNLOCKED as usize]);
}

/// `0054da00` against its translation.
#[test]
fn visited_cells_drop() {
    Diff::new(entry!(0x0054_da00, cell_walks::visited_cells_drop(u32)))
        .walks_case()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            let list = junk(e, 12);
            if case.word(0) == 1 {
                push_node(e, list, 0x0717_0000);
            }
            vec![list]
        })
        .run()
        .assert_same();
}

/// The door lists' arguments: the cell, an array (`{data, capacity, size}`) or list, or none.
fn door_list(e: &mut Engine, given: u32) -> u32 {
    if given == 0 {
        return 0;
    }
    let array = junk(e, 12);
    let data = junk(e, 0x20);
    words(e, array, &[data, 8, given - 1]);
    array
}

/// `0054db50` against its translation over the seeds' cells.
#[test]
fn door_references() {
    Diff::new(entry!(0x0054_db50, cell_walks::door_references(u32, u32)))
        .walks_case()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            vec![w.cell, door_list(e, 1)]
        })
        .run()
        .assert_same();
}

/// The radii the near doors are found within: 0, ordinary, one between two positions, a NaN, and
/// `0x1c802ff7`, whose square is 514 float denormal steps at 24 bits and 513 at 53.
const RADII: &[u32] = &[0, 0x4500_0001, 0x4600_0003, 0x7fc0_0000, 0x1c80_2ff7];

/// `0054dc00` against its translation over the seeds' cells, the radii, two points and an array
/// or none.
#[test]
fn door_references_near() {
    Diff::new(entry!(
        0x0054_dc00,
        cell_walks::door_references_near(u32, u32, f32, u32) -> u32
    ))
    .walks_case()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(RADII),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        let point = junk(e, 12);
        let p = if case.word(2) == 0 {
            [0x4580_0001, 0x460c_a003, 0x4100_0005]
        } else {
            [0x459c_4400, 0x460c_a300, 0x4120_0001]
        };
        words(e, point, &p);
        vec![w.cell, point, case.word(1), door_list(e, case.word(3))]
    })
    .run()
    .assert_same();
}

/// The squared radius at its tie, under each thread's control word: a door whose squared distance
/// is 513 float denormal steps is near on the main thread only, on both sides.
#[test]
fn door_references_near_squares_the_radius_by_thread() {
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x0054_dc00,
            cell_walks::door_references_near(u32, u32, f32, u32) -> u32
        ))
        .walks_case()
        .control_words(&[control])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            // Each reference at (2^-70, 2^-75, 2^-75) from the origin: its squared distance is
            // exactly 513 float denormal steps.
            let point = junk(e, 12);
            words(e, point, &[0, 0, 0]);
            for r in w.refs.iter().filter(|r| **r != 0) {
                words(e, r + R_POSITION, &[0x1c80_0000, 0x1a00_0000, 0x1a00_0000]);
            }
            vec![w.cell, point, 0x1c80_2ff7, door_list(e, 1)]
        })
        .run()
        .assert_same();
    }
}

/// `0054dcf0` against its translation over the seeds' cells and a list or none.
#[test]
fn usable_door_references() {
    Diff::new(entry!(
        0x0054_dcf0,
        cell_walks::usable_door_references(u32, u32)
    ))
    .walks_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        let list = if case.word(1) == 0 { 0 } else { junk(e, 12) };
        if list != 0 {
            words(e, list, &[0]);
        }
        vec![w.cell, list]
    })
    .run()
    .assert_same();
}

/// The door lists' seeds append doors (and not every reference), insert at the list's front, and
/// skip the excluded door, the flagged ones and those without teleport data.
#[test]
fn door_list_seeds_reach_every_branch() {
    let total = sum(SEEDS.iter().map(|&seed| {
        reached(seed, false, |e, w| {
            let array = door_list(e, 1);
            e.call(0x0054_db50, &args![w.cell, array]);
            let list = junk(e, 12);
            words(e, list, &[0]);
            e.call(0x0054_dcf0, &args![w.cell, list]);
        })
    }));
    let references: u32 = SEEDS
        .iter()
        .map(|&seed| {
            let mut e = Engine::new_untyped_for_test();
            world(&mut e, seed, false).refs.len() as u32
        })
        .sum();
    assert!(total[APPENDS as usize] > 5, "{total:?}");
    assert!(
        total[FRONT_INSERTS as usize] > total[APPENDS as usize],
        "{total:?}"
    );
    assert!(total[FRONT_INSERTS as usize] < references, "{total:?}");
}

/// `0054d090` against its translation: the seeds' cells exterior and interior.
#[test]
fn determine_coc_placement() {
    Diff::new(entry!(
        0x0054_d090,
        cell_walks::determine_coc_placement(u32, u32, u32)
    ))
    .walks_case()
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        without_nulls(e, &w);
        vec![w.cell, junk(e, 12), junk(e, 12)]
    })
    .run()
    .assert_same();
}

/// The placement's seeds take each kind of reference: the markers with their rotation, the
/// teleport's position, the fallback type and any reference; and raise the height to the land's
/// or the water's.
#[test]
fn coc_seeds_reach_every_branch() {
    let mut picked = [0u32; 5];
    let mut raised = 0;
    for &seed in SEEDS {
        for interior in [false, true] {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed, interior);
            without_nulls(&mut e, &w);
            let (position, rotation) = (junk(&mut e, 12), junk(&mut e, 12));
            e.call(0x0054_d090, &args![w.cell, position, rotation]);
            let x = e.mem.u32(position);
            let from = w
                .refs
                .iter()
                .find(|r| **r != 0 && e.mem.u32(*r + R_POSITION) == x);
            let rotated = e.mem.u32(rotation) != 0x6b6b_0000;
            let teleported = w.refs.iter().any(|r| {
                let t = if *r == 0 {
                    0
                } else {
                    e.mem.u32(r + R_TELEPORT)
                };
                t != 0 && e.mem.u32(t + T_POSITION) == x
            });
            match (from, rotated, teleported) {
                (Some(_), true, _) => picked[0] += 1,
                (_, false, true) => picked[1] += 1,
                (Some(_), false, _) => picked[2] += 1,
                (None, false, false) if x == 0x6b6b_0000 => picked[3] += 1,
                _ => picked[4] += 1,
            }
            let z = e.mem.u32(position + 8);
            raised += u32::from(!interior && ![0x6b6b_0008, 0x4120_0001, 0x4100_0011].contains(&z));
        }
    }
    assert!(picked[..4].iter().all(|n| *n > 0), "{picked:?}");
    assert!(raised > 0);
}

/// The JIP LN sites in `0054df30`: off, on with no answer, on with an answer.
const JIP: &[u32] = &[0, 1, 2];

fn jip(e: &mut Engine, mode: u32) {
    if mode == 0 {
        return;
    }
    use engine_core::extend::jip_patches;
    e.set_jip_patches(jip_patches::FIXES | jip_patches::NPC_WEAPON_MODS);
    // The respawn's extra list: a reference of its own with one dropped item.
    let other = junk(e, REF_SIZE);
    let item = junk(e, REF_SIZE);
    let vt = ref_vtable(e);
    e.mem.set_u32(item, vt);
    e.mem.set_u32(item + R_DELETED, 0);
    let node = junk(e, 8);
    words(e, node, &[item, 0]);
    e.mem.set_u32(other + R_DROPPED, node);
    e.mem.set_u32(JIP_LIST, other + R_EXTRA);
    if mode == 1 {
        e.on_site_for_test(0x0054_e2a4, |e, a| {
            count::<SITES>(e, a);
            None
        });
        e.on_site_for_test(0x0054_e421, |e, a| {
            count::<SITES>(e, a);
            None
        });
        e.on_site_for_test(0x0054_e4e1, |e, a| {
            count::<SITES>(e, &[a[0], a[1]]);
            None
        });
    } else {
        e.on_site_for_test(0x0054_e2a4, |e, a| {
            count::<SITES>(e, a);
            Some(e.mem.u32(JIP_LIST))
        });
        e.on_site_for_test(0x0054_e421, |e, a| {
            count::<SITES>(e, a);
            Some(1)
        });
        e.on_site_for_test(0x0054_e4e1, |e, a| {
            count::<SITES>(e, &[a[0], a[1]]);
            Some(0)
        });
    }
}

/// `0054df30` against its translation: the seeds' cells with each detach time, zone and game
/// loader word, and JIP LN's three sites off, on without an answer and on with one.
#[test]
fn reattach_references() {
    Diff::new(entry!(0x0054_df30, cell_walks::reattach_references(u32) -> u8))
        .walks_case()
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(JIP),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            let detach = [0, u32::MAX, 950, 800, 1100][case.word(2) as usize];
            e.mem.set_u32(w.cell + CELL_DETACH, detach);
            without_nulls(e, &w);
            jip(e, case.word(1));
            vec![w.cell]
        })
        .run()
        .assert_same();
}

/// The reattach check's seeds reach every step: the persistent marks, the resets of forever
/// detached references, the respawn (placed back and rotated), the deletion with its ash pile and
/// dropped items, the containers locked again, the destruction and its model swap flag, the
/// emptied forms, the action flags, and each JIP LN site with and without its answer.
#[test]
fn reattach_seeds_reach_every_branch() {
    for mode in JIP {
        let total = sum(SEEDS.iter().flat_map(|&seed| {
            (0..5).map(move |detach| {
                reached(seed, false, |e, w| {
                    let time = [0, u32::MAX, 950, 800, 1100][detach];
                    e.mem.set_u32(w.cell + CELL_DETACH, time);
                    without_nulls(e, w);
                    jip(e, *mode);
                    e.call(0x0054_df30, &args![w.cell]);
                })
            })
        }));
        for k in [
            PERSISTENT,
            RESETS,
            DELETED,
            RESURRECTED,
            LOCATED,
            ROTATED,
            LOCKED_AGAIN,
            DESTROYED,
            FLAGGED_2000,
            ACTION_FLAGS,
            DROPPED_CLEARED,
            DROPPED_REMOVED,
            POPPED,
            DETACH_CLEARED,
        ] {
            assert!(
                total[k as usize] > 0,
                "mode {mode}: step {k} never reached: {total:?}"
            );
        }
        if *mode == 2 {
            assert_eq!(
                total[EMPTIED as usize], 0,
                "JIP's handler takes the type 0x26 forms"
            );
        } else {
            assert!(total[EMPTIED as usize] > 0, "mode {mode}: {total:?}");
        }
        assert_eq!(
            total[SITES as usize] > 0,
            *mode != 0,
            "mode {mode}: {total:?}"
        );
    }
}

/// `00551110` against its translation over the seeds' cells, with the marker form now and then
/// first.
#[test]
fn first_marker_reference() {
    Diff::new(entry!(0x0055_1110, cell_walks::first_marker_reference(u32) -> u32))
        .walks_case()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            vec![w.cell]
        })
        .run()
        .assert_same();
}

/// The sources of the marker reference: none, one in the cell, one elsewhere.
const SOURCES: &[u32] = &[0, 1, 2];

/// `00551180` against its translation: the seeds' cells, a source in the cell, elsewhere or none,
/// the player in the cell or not, and the allocator's block or none. With no block (the seeds whose
/// remainder by 3 is 2) the exe goes on with a null reference, and `SetOwner` (`00567ad0`, run as
/// itself) reads its vtable: both sides stop there, as the exe would crash.
#[test]
fn new_marker_reference() {
    Diff::new(entry!(
        0x0055_1180,
        cell_walks::new_marker_reference(u32, u32) -> u32
    ))
    .walks_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(SOURCES), Input::Flag])
    .expect_stops(|case| case.word(0) % 3 == 2)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        without_nulls(e, &w);
        e.mem.set_u32(BLOCKS, case.word(0) % 3);
        let source = match case.word(1) {
            0 => 0,
            n => {
                let s = junk(e, REF_SIZE);
                let vt = ref_vtable(e);
                e.mem.set_u32(s, vt);
                e.mem
                    .set_u32(s + R_CELL, if n == 1 { w.cell } else { w.other });
                words(e, s + R_POSITION, &[0x4600_0019, 0x4600_001b, 0x4600_001d]);
                s
            }
        };
        vec![w.cell, source]
    })
    .run()
    .assert_same();
}

/// `005512f0` against its translation: the seeds' cells and a target with the marker form, another
/// form, or none.
#[test]
fn marker_takes_items() {
    Diff::new(entry!(
        0x0055_12f0,
        cell_walks::marker_takes_items(u32, u32)
    ))
    .walks_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        let target = match case.word(1) {
            0 => 0,
            n => {
                let t = junk(e, REF_SIZE);
                let form = if n == 1 {
                    e.global::<u32>(MARKER_FORM)
                } else {
                    e.global::<u32>(COC_MARKERS[0])
                };
                e.mem.set_u32(t + R_BASE, form);
                t
            }
        };
        vec![w.cell, target]
    })
    .run()
    .assert_same();
}

/// The marker's take reaches items taken (with a negative count) and skipped.
#[test]
fn marker_seeds_reach_every_branch() {
    let total = sum(SEEDS.iter().map(|&seed| {
        reached(seed, false, |e, w| {
            let t = junk(e, REF_SIZE);
            let form = e.global::<u32>(MARKER_FORM);
            e.mem.set_u32(t + R_BASE, form);
            e.call(0x0055_12f0, &args![w.cell, t]);
        })
    }));
    assert!(total[TAKEN as usize] > 3, "{total:?}");
    assert_eq!(total[TAKEN as usize], total[PICKED_UP as usize]);
}

/// A scene node whose children are the seed's references' 3D: `{count, children...}`, each child
/// `{reference, flag}`.
fn scene_node(e: &mut Engine, d: &mut Draw, w: &World) -> u32 {
    let refs: Vec<u32> = w.refs.iter().copied().filter(|r| *r != 0).collect();
    let node = junk(e, 4 + 4 * (refs.len() as u32 + 1));
    e.mem.set_u32(node, refs.len() as u32 + 1);
    for (i, r) in refs.iter().enumerate() {
        let child = junk(e, 8);
        words(
            e,
            child,
            &[[*r, 0][usize::from(d.next(6) == 0)], d.next(4) / 3],
        );
        e.mem.set_u32(node + 4 + 4 * i as u32, child);
    }
    e.mem.set_u32(node + 4 + 4 * refs.len() as u32, 0);
    node
}

/// `00552390` against its translation over the seeds' references as a node's children.
#[test]
fn sync_actor_nodes_to_havok() {
    Diff::new(entry!(
        0x0055_2390,
        cell_walks::sync_actor_nodes_to_havok(u32)
    ))
    .walks_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        let mut d = Draw(case.word(0) ^ 0x2390);
        for r in w.refs.iter().filter(|r| **r != 0) {
            e.mem.set_u32(r + R_IS_ACTOR, d.next(3).min(1));
        }
        vec![scene_node(e, &mut d, &w)]
    })
    .run()
    .assert_same();
}

/// The node walk's seeds synchronise some children and not others.
#[test]
fn node_seeds_reach_every_branch() {
    let (mut synced, mut children) = (0, 0);
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed, false);
        let mut d = Draw(seed ^ 0x2390);
        for r in w.refs.iter().filter(|r| **r != 0) {
            e.mem.set_u32(r + R_IS_ACTOR, d.next(3).min(1));
        }
        let node = scene_node(&mut e, &mut d, &w);
        e.call(0x0055_2390, &args![node]);
        synced += counted(&e, SYNCHRONIZED);
        children += e.mem.u32(node);
    }
    assert!(
        synced > 3 && synced * 2 < children,
        "{synced} of {children}"
    );
}
