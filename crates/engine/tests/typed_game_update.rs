//! The differential test of the game update family (`engine_typed::game_update`) against the
//! translations: the frame's script pass and its walks (the quests, a cell's references, a
//! reference's scripts, the inventory's scripts, the activate children, the process lists' actors)
//! and the per-frame passes over the loaded cells (the animations, the references' sounds, the
//! grid's managed nodes and node updates, the land quadrants' marking, the cell's loaded test and
//! lock).
//!
//! Only this family is named: the other families' functions its typed calls reach go by address
//! here and stand in, with the engine below (the maps, the lists' removals, the sounds, the extra
//! data getters, `Script::Run`). The stand-ins answer from the objects' own words and fold every
//! call they get into a hash in memory, so a word handed on differently, or a call made in another
//! order, shows. The one-instruction readers the typed code does in place are left out of the
//! translations' calls (`ignore_calls`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::game_update::{self, cells, scripts};

/// Knobs and the stand-ins' hashes.
const CONFIG: u32 = 0x0300_0000;
const MENU_MODE: u32 = CONFIG;
const HASH: u32 = CONFIG + 0x10;
/// The inventory a script run dirties once (the stand-in of `Script::Run` sets its byte +0x10 when
/// the script's word +0x14 is set, the first time only).
const DIRTY_TARGET: u32 = CONFIG + 0x20;
/// Where the vtables and the stand-ins of their slots live.
const VTABLE_REFERENCE: u32 = CONFIG + 0x400;
const VTABLE_ACTOR: u32 = CONFIG + 0x800;
const VTABLE_OBJECT: u32 = CONFIG + 0xc00;
const SLOT_FN: u32 = 0x00ff_4000;
/// The map swap: a slot body ([`swap_mid_walk`]) that gives the cell at `SWAP_CELL` the loaded data
/// at `SWAP_DATA`, as a virtual call in the middle of a map walk could.
const SWAP_FN: u32 = SLOT_FN + 0x400;
const SWAP_CELL: u32 = CONFIG + 0x30;
const SWAP_DATA: u32 = CONFIG + 0x34;
/// The globals.
const PROCESS_SCRIPTS: u32 = 0x0118_c685;
const PASS_RUNNING: u32 = 0x011c_3ed1;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const CENTRE_ONLY: u32 = 0x011c_3c0c;
const ANIMATION_COUNT: u32 = 0x011c_56e8;
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const SCRATCH_REFERENCE: u32 = 0x011c_6444;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
const CONDITION_CACHE: u32 = 0x011c_aae8;
const TES_OBJECT: u32 = 0x011d_ea10;
const PLAYER: u32 = 0x011d_ea3c;
const FRAME_TIMER: u32 = 0x011f_6394;
const QUADRANT_FLAGS: u32 = 0x0101_7830;
const SOUND_DIVISOR: u32 = 0x0101_79e0;
const PAGES: &[u32] = &[
    0x0101_7000,
    0x0118_c000,
    0x011c_3000,
    0x011c_5000,
    0x011c_6000,
    0x011c_a000,
    0x011d_e000,
    0x011d_f000,
    0x011f_1000,
    0x011f_6000,
    0x0126_8000,
];

/// A reference's words the stand-ins read (the test's own layout past the real fields): the
/// inventory changes (+0x64), the process (+0x68), has-a-container (+0x70), the 3D (+0x74, what
/// `0043fcd0` answers), slot 0x1d0's answer (+0x78: the same 3D, or an override's own, as the
/// player's first-person node), destroyed (+0x7c), slots 0x21c and 0x22c (+0x80, +0x84), position
/// (+0x88), distance (+0x94), slot 0xfc (+0x98), the sound form (+0xa0). Its extra list at +0x44 holds, as the extra
/// data stand-ins read it: the script (+4), locals (+8), "say to" (+0xc), activate children
/// (+0x10), their timer (+0x14), the locals' set (+0x18) and the copyable removal (+0x1c).
const R_CHANGES: u32 = 0x64;
const R_PROCESS: u32 = 0x68;
const R_CONTAINER: u32 = 0x70;
const R_3D: u32 = 0x74;
const R_3D_SLOT: u32 = 0x78;
const R_DESTROYED: u32 = 0x7c;
const R_21C: u32 = 0x80;
const R_22C: u32 = 0x84;
const R_POSITION: u32 = 0x88;
const R_DISTANCE: u32 = 0x94;
const R_ACTOR_LIKE: u32 = 0x98;
const R_SOUND_FORM: u32 = 0xa0;
const X_SCRIPT: u32 = 4;
const X_LOCALS: u32 = 8;
const X_SAY_TO: u32 = 0xc;
const X_CHILDREN: u32 = 0x10;
const X_TIMER: u32 = 0x14;

/// The one-instruction readers the typed code does in place.
const IN_PLACE: &[u32] = &[
    0x005f_36f0,
    0x005a_c740,
    0x005a_8080,
    0x005d_43c0,
    0x0040_1170,
    0x0096_04f0,
    0x0093_1850,
    0x0043_d4d0,
    0x0068_15c0,
    0x0072_6070,
    0x0082_56d0,
    0x007a_f430,
    0x008d_8520,
    0x0045_cd60,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_ddc0,
    0x0084_e3a0,
    0x0055_9450,
];

/// `GridCellArray::Get`, which the grid walks' translations call as a plain function.
const GRID_GET: &[u32] = &[0x004b_a490];

/// The other families' functions the typed calls reach: by address here, standing in.
const OTHER_FAMILIES: &[u32] = &[
    // The grid getter's translation reads the side through the leaf.
    0x0084_e3a0,
    0x0040_fbf0,
    0x0040_fba0,
    0x0043_fcd0,
    0x004b_a490,
    0x0055_d310,
    0x0041_8800,
    0x0041_8830,
    0x0042_ede0,
    0x0041_eda0,
    0x0041_f020,
    0x0041_eff0,
    0x0084_d030,
    0x005d_e0f0,
    0x005b_e5c0,
    0x0096_8670,
    0x008d_0360,
    0x0047_c850,
    0x008d_6f30,
    0x0043_6aa0,
    0x0041_9f80,
    0x0041_1fd0,
    0x0044_1110,
    0x0048_3710,
    0x0045_bc00,
    0x0043_b4a0,
    0x00a5_9d30,
    0x0045_6fc0,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// Folds a call's words into the hash at `at`.
fn fold(e: &mut Engine, at: u32, tag: u32, words: &[u32]) {
    let mut h = e.mem.u32(at).rotate_left(5) ^ tag;
    for w in words {
        h = h.rotate_left(7) ^ w;
    }
    e.mem.set_u32(at, h);
}

/// A stand-in that folds its words into the shared hash and answers `answer`.
macro_rules! logged {
    ($e:expr, $($addr:literal),* $(,)?) => {
        $(
            $e.register($addr, |e, a| {
                let words: Vec<u32> = a.iter().take(6).copied().collect();
                fold(e, HASH, $addr, &words);
                ret(0)
            });
        )*
    };
}

/// A vtable slot's stand-in: it folds the slot, its object and words into the hash; slot 0x1f4
/// answers the object's position, the slots that answer read the object's word for them.
fn slot_body(e: &mut Engine, a: &[u32], s: u32) -> Ret {
    let words: Vec<u32> = a.iter().take(3).copied().collect();
    fold(e, HASH, s ^ a[0], &words);
    let field = match s {
        0xfc => R_ACTOR_LIKE,
        0x1d0 => R_3D_SLOT,
        0x21c => R_21C,
        0x22c => R_22C,
        0x18 => 0x10,
        0x1f4 => return ret(a[0] + R_POSITION),
        _ => return ret(0),
    };
    ret(e.mem.u32(a[0] + field))
}

/// Registers the slots' stand-ins at `SLOT_FN + slot`.
macro_rules! slots {
    ($e:expr, $($s:literal),* $(,)?) => {
        $(
            $e.register(SLOT_FN + $s, |e, a| slot_body(e, a, $s));
        )*
    };
}

/// A shared set-up applied to a Diff in its own statement (so the statement still reaches `.run()`).
trait Pass {
    fn pass(self, setup: fn(Diff) -> Diff) -> Diff;
}

impl Pass for Diff {
    fn pass(self, setup: fn(Diff) -> Diff) -> Diff {
        setup(self)
    }
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(OTHER_FAMILIES)
            .ignore_calls(IN_PLACE)
    }
}

/// The pages, the vtables and every stand-in.
fn world(e: &mut Engine) {
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    e.map(CONFIG, 0x1000);
    // Locks: a count at +4 and the call in the hash.
    e.register(0x0040_fbf0, |e, a| {
        fold(e, HASH, 0xfbf0, &[a[0], a[1]]);
        let n = e.mem.u32(a[0] + 4).wrapping_add(1);
        e.mem.set_u32(a[0] + 4, n);
        ret(0)
    });
    e.register(0x0040_fba0, |e, a| {
        fold(e, HASH, 0xfba0, &[a[0]]);
        let n = e.mem.u32(a[0] + 4).wrapping_sub(1);
        e.mem.set_u32(a[0] + 4, n);
        ret(0)
    });
    e.register(0x0070_2360, |e, _| ret(e.mem.u32(MENU_MODE)));
    // `Script::Run`: answers the script's word +0x10, dirties the inventory once when its +0x14 is
    // set.
    e.register(0x005a_c1e0, |e, a| {
        fold(e, HASH, 0xc1e0, &[a[0], a[1], a[2], a[3], a[4]]);
        let target = e.mem.u32(DIRTY_TARGET);
        if target != 0 && e.mem.u32(a[0] + 0x14) != 0 {
            e.mem.set_u8(target + 0x10, 1);
            e.mem.set_u32(DIRTY_TARGET, 0);
        }
        ret(e.mem.u32(a[0] + 0x10))
    });
    // The simple list's pop of its head and removal of the node after `previous`.
    e.register(0x0063_f7b0, |e, a| {
        fold(e, HASH, 0xf7b0, &[a[0]]);
        let next = e.mem.u32(a[0] + 4);
        let (item, after) = if next != 0 {
            (e.mem.u32(next), e.mem.u32(next + 4))
        } else {
            (0, 0)
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, after);
        ret(0)
    });
    e.register(0x0090_5330, |e, a| {
        fold(e, HASH, 0x5330, &[a[0], e.mem.u32(a[1])]);
        let node = e.mem.u32(a[0] + 4);
        if node != 0 {
            let after = e.mem.u32(node + 4);
            e.mem.set_u32(a[0] + 4, after);
        }
        ret(0)
    });
    // A reference's 3D, actor tests, container, inventory, destroyed.
    e.register(0x0043_fcd0, |e, a| ret(e.mem.u32(a[0] + R_3D)));
    e.register(0x0047_c850, |_, _| ret(0));
    e.register(0x008d_0360, |_, _| ret(1));
    e.register(0x0055_d310, |e, a| ret(e.mem.u32(a[0] + R_CONTAINER)));
    e.register(0x004b_f220, |e, a| {
        fold(e, HASH, 0xf220, &[a[0]]);
        ret(e.mem.u32(a[0] + R_CHANGES))
    });
    e.register(0x0047_7ba0, |e, a| ret(e.mem.u32(a[0] + R_DESTROYED)));
    // The extra data getters and setters, on the test's layout of a list.
    e.register(0x0041_8800, |e, a| ret(e.mem.u32(a[0] + X_SCRIPT)));
    e.register(0x0041_8830, |e, a| ret(e.mem.u32(a[0] + X_LOCALS)));
    e.register(0x0042_ede0, |e, a| ret(e.mem.u32(a[0] + X_SAY_TO)));
    e.register(0x0041_eda0, |e, a| ret(e.mem.u32(a[0] + X_CHILDREN)));
    e.register(0x0041_f020, |e, a| {
        ret_f(f64::from(e.mem.f32(a[0] + X_TIMER)))
    });
    e.register(0x0041_eff0, |e, a| {
        e.mem.set_u32(a[0] + X_TIMER, a[1]);
        ret(0)
    });
    e.register(0x0041_9f80, |e, a| {
        e.mem.set_u32(a[0] + 0x18, a[1] ^ 0x5a);
        ret(0)
    });
    e.register(0x0041_1fd0, |e, a| {
        let n = e.mem.u32(a[0] + 0x1c).wrapping_add(1 + a[1]);
        e.mem.set_u32(a[0] + 0x1c, n);
        ret(0)
    });
    e.register(0x0084_d030, |e, a| ret_f(f64::from(e.mem.f32(a[0] + 0xc))));
    e.register(0x0057_3170, |e, a| {
        fold(e, HASH, 0x3170, &[a[0], a[1], a[2], a[3], a[4]]);
        ret(0)
    });
    // The process lists' array: its items at the word +0, level 0 from +4 to +8.
    e.register(0x005d_e0f0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x005b_e5c0, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0096_8670, |e, a| {
        ret(e.mem.u32(e.mem.u32(a[0]) + 4 * a[1]))
    });
    // The inventory's run.
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(0x0043_6aa0, |_, a| ret(a[0] + 0x30));
    e.register(0x0040_13e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    logged!(
        e,
        0x0040_4eb0,
        0x0040_4ee0,
        0x0087_ce80,
        0x0049_eea0,
        0x0056_8bb0,
        0x0057_5690,
        0x0055_1890,
        0x0044_1130,
        0x00ad_8f20,
        0x00ad_8b60,
        0x00ad_9030,
        0x00ad_8830,
    );
    // The grid (`GridCellArray::Get`, `004ba490`) is the translation: its side at +0xc, its slots
    // from the word at +0x10.
    // The maps: the map's word +0 is its first node; a node is (next, key, value). The step folds
    // the map it is handed and follows the position.
    e.register(0x004b_9ba0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x006b_7f20, |e, a| {
        fold(e, HASH, 0x7f20, &[a[0]]);
        let node = e.mem.u32(a[1]);
        let (key, value, next) = (e.mem.u32(node + 4), e.mem.u32(node + 8), e.mem.u32(node));
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], value);
        e.mem.set_u32(a[1], next);
        ret(0)
    });
    // The update record, the cell's node (+0x90), a node's owner (+0x20).
    e.register(0x0043_d410, |e, a| {
        for (i, w) in a.iter().skip(1).take(3).enumerate() {
            e.mem.set_u32(a[0] + 4 * i as u32, *w);
        }
        ret(a[0])
    });
    e.register(0x0054_97a0, |e, a| ret(e.mem.u32(a[0] + 0x90)));
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register(SWAP_FN, |e, a| {
        fold(e, HASH, SWAP_FN, &[a[0]]);
        let cell = e.mem.u32(SWAP_CELL);
        let data = e.mem.u32(SWAP_DATA);
        e.mem.set_u32(cell + 0xc4, data);
        ret(0)
    });
    // The sounds.
    e.register(0x0044_1110, |e, a| ret(e.mem.u32(a[0] + R_SOUND_FORM)));
    e.register(0x004d_ff00, |e, a| {
        fold(e, HASH, 0xff00, &[a[0]]);
        ret(u32::from(f32::from_bits(a[0]) >= 0.25))
    });
    e.register(0x0051_1840, |e, a| ret(e.mem.u32(a[0] + 0x70)));
    e.register(0x0057_23b0, |e, a| {
        fold(e, HASH, 0x23b0, &[a[0], a[1], a[2], a[3]]);
        ret_f(f64::from(e.mem.f32(a[1] + R_DISTANCE)))
    });
    e.register(0x0045_3a70, |_, _| ret(0x0310_0000));
    e.register(0x00ad_73b0, |e, a| {
        fold(e, HASH, 0x73b0, &[a[0], a[2], a[3]]);
        e.mem.set_u32(a[1], a[2] ^ a[3]);
        ret(a[1])
    });
    e.register(0x0048_3710, |_, _| ret(0));
    e.register(0x004e_75d0, |e, a| {
        for i in 0..9 {
            let w = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(a[1])
    });
    // The quadrants: a cell's list 2 at +0x94, a node's children from +0x30, the marking context
    // and property.
    e.register(0x0045_6fc0, |e, a| ret(e.mem.u32(a[0] + 0x94)));
    for addr in [0x0045_bc00u32, 0x0043_b4a0] {
        e.register(addr, |e, a| {
            ret(if a[0] == 0 {
                0
            } else {
                e.mem.u32(a[0] + 0x30 + 4 * a[1])
            })
        });
    }
    e.register(0x0043_8220, |_, _| ret(0x77));
    e.register(0x00a5_9d30, |_, a| ret(a[0].wrapping_add(a[1])));
    // The vtables: every slot logs its object and words into the hash; the ones that answer read the object.
    slots!(e, 0x18, 0x48, 0x4c, 0xc0, 0xc4, 0xfc, 0x100, 0x140, 0x1d0, 0x1e0, 0x1f4, 0x21c, 0x22c);
    for s in (0..0x240).step_by(4) {
        for vtable in [VTABLE_REFERENCE, VTABLE_ACTOR, VTABLE_OBJECT] {
            e.mem.set_u32(vtable + s, SLOT_FN + s);
        }
    }
    e.mem.set_u32(VTABLE_REFERENCE + 0x100, 0x0047_c850);
    e.mem.set_u32(VTABLE_REFERENCE + 0x1d0, 0x0043_fcd0);
    e.mem.set_u32(VTABLE_ACTOR + 0x100, 0x008d_0360);
    e.mem.set_f64(SOUND_DIVISOR, 100.0);
    e.mem.set_f32(FRAME_TIMER + 0xc, 0.5);
}

/// A simple list of `items` (a head node, then one node each); an empty list's head holds two zero
/// words.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    head
}

/// A map of (key, value) pairs, as the map stand-ins walk it.
fn map_at(e: &mut Engine, map: u32, pairs: &[(u32, u32)]) {
    let mut next = 0;
    for (key, value) in pairs.iter().rev() {
        let node = e.mem.alloc(12);
        e.mem.set_u32(node, next);
        e.mem.set_u32(node + 4, *key);
        e.mem.set_u32(node + 8, *value);
        next = node;
    }
    e.mem.set_u32(map, next);
}

/// A base form of `kind` (its type byte at +4).
fn form(e: &mut Engine, kind: u8) -> u32 {
    let f = e.mem.alloc(0x80);
    e.mem.set_u8(f + 4, kind);
    f
}

/// A reference: `knobs` picks its kind and answers; bit by bit: 0 actor vtable, 1 deleted, 2 flag
/// 0x800, 3 a 3D, 4 a process at level 0, 5 has a container, 6 a script that runs, 7 locals, 8
/// "say to", 9 slot 0xfc true, 10 a process at level 1, 11 slot 0x1d0 answers the opposite of the 3D
/// (an override, as the player's); `kind` is its base form's type (0 for none).
fn reference(e: &mut Engine, knobs: u32, kind: u8) -> u32 {
    let r = e.mem.alloc(0x100);
    let bit = |n: u32| knobs >> n & 1 != 0;
    e.mem.set_u32(
        r,
        if bit(0) {
            VTABLE_ACTOR
        } else {
            VTABLE_REFERENCE
        },
    );
    let flags = if bit(1) { 0x20 } else { 0 } | if bit(2) { 0x800 } else { 0 };
    e.mem.set_u32(r + 8, flags);
    if kind != 0 {
        let base = form(e, kind);
        e.mem.set_u32(r + 0x20, base);
    }
    e.mem
        .set_u32(r + R_3D, if bit(3) { 0x0320_0000 } else { 0 });
    let slot_3d = match (bit(3), bit(11)) {
        (true, false) => 0x0320_0000,
        (false, true) => 0x0321_0000,
        _ => 0,
    };
    e.mem.set_u32(r + R_3D_SLOT, slot_3d);
    if bit(4) || bit(10) {
        let process = e.mem.alloc(0x40);
        e.mem.set_u32(process + 0x28, u32::from(!bit(4)));
        e.mem.set_u32(r + R_PROCESS, process);
    }
    e.mem.set_u32(r + R_CONTAINER, u32::from(bit(5)));
    let list = r + 0x44;
    if knobs & 0x1c0 != 0 {
        let script = e.mem.alloc(0x20);
        e.mem.set_u32(script + 0x10, u32::from(bit(6)));
        e.mem.set_u32(list + X_SCRIPT, script);
    }
    e.mem
        .set_u32(list + X_LOCALS, if bit(7) { 0x0330_0000 } else { 0 });
    e.mem
        .set_u32(list + X_SAY_TO, if bit(8) { 0x0340_0000 } else { 0 });
    e.mem.set_u32(r + R_ACTOR_LIKE, u32::from(bit(9)));
    r
}

/// A cell: loaded (state 6) or not, its references, loaded data with its own list and child
/// activates, its node.
fn cell(e: &mut Engine, loaded: bool, with_data: bool, refs: &[u32], children: &[u32]) -> u32 {
    let c = e.mem.alloc(0x100);
    e.mem.set_u8(c + 0x26, if loaded { 6 } else { 5 });
    let head = list(e, refs);
    e.mem.set_u32(c + 0xac, e.mem.u32(head));
    e.mem.set_u32(c + 0xb0, e.mem.u32(head + 4));
    if with_data {
        let data = e.mem.alloc(0x80);
        let own = list(e, refs);
        e.mem.set_u32(data + 0x4c, e.mem.u32(own));
        e.mem.set_u32(data + 0x50, e.mem.u32(own + 4));
        let kids = list(e, children);
        e.mem.set_u32(data + 0x54, e.mem.u32(kids));
        e.mem.set_u32(data + 0x58, e.mem.u32(kids + 4));
        e.mem.set_u32(c + 0xc4, data);
    }
    c
}

/// A grid of `side` x `side` slots holding `cells` in order (0 for an empty slot).
fn grid(e: &mut Engine, side: u32, cells: &[u32]) -> u32 {
    let g = e.mem.alloc(0x28);
    e.mem.set_u32(g + 0xc, side);
    let slots = e.mem.alloc(4 * side * side + 4);
    for (i, c) in cells.iter().enumerate() {
        e.mem.set_u32(slots + 4 * i as u32, *c);
    }
    e.mem.set_u32(g + 0x10, slots);
    g
}

/// A `TES` with a grid and, maybe, an interior cell.
fn tes(e: &mut Engine, grid: u32, interior: u32) -> u32 {
    let t = e.mem.alloc(0xc4);
    e.mem.set_u32(t + 8, grid);
    e.mem.set_u32(t + 0x34, interior);
    t
}

/// The script pass's scene: quests (running by `quests` bits), a grid of cells (the first loaded
/// one whose walk runs a script is where the pass stops) or an interior, and the player.
fn scene(e: &mut Engine, interior: bool, quests: u32, cells_kind: u32) -> u32 {
    world(e);
    e.mem.set_u32(GRIDS_TO_LOAD + 4, 2);
    let mut items = Vec::new();
    for i in 0..3 {
        let q = e.mem.alloc(0x80);
        e.mem.set_u8(q + 0x3c, (quests >> i & 1) as u8);
        let script = if quests >> (i + 3) & 1 != 0 {
            let s = e.mem.alloc(0x20);
            e.mem.set_u32(s + 0x10, 1);
            s
        } else {
            0
        };
        e.mem.set_u32(q + 0x1c, script);
        e.mem.set_u32(q + 0x5c, 0x0350_0000 + i);
        items.push(q);
    }
    items.insert(1, 0);
    let dh = e.mem.alloc(0x200);
    let head = list(e, &items);
    e.mem.set_u32(dh + 0x118, e.mem.u32(head));
    e.mem.set_u32(dh + 0x11c, e.mem.u32(head + 4));
    e.mem.set_u32(DATA_HANDLER, dh);
    let make = |e: &mut Engine, knobs: u32| reference(e, knobs, 0x30);
    let runs = make(e, 0x48);
    let idle = make(e, 0x08);
    let mut grid_cells = Vec::new();
    for i in 0..4u32 {
        let kind = cells_kind >> (2 * i) & 3;
        grid_cells.push(match kind {
            0 => 0,
            1 => cell(e, false, true, &[runs], &[]),
            2 => cell(e, true, true, &[idle], &[]),
            _ => cell(e, true, true, &[idle, runs], &[]),
        });
    }
    let g = grid(e, 2, &grid_cells);
    let inner = if interior {
        // First, a reference whose slot 0x1d0 answers a 3D that `0043fcd0` does not: the walk skips
        // it.
        let first_person = make(e, 0x841);
        cell(e, true, true, &[first_person, idle, runs], &[])
    } else {
        0
    };
    let t = tes(e, g, inner);
    let player = make(e, 0x48);
    e.mem.set_u32(PLAYER, player);
    t
}

#[test]
fn game_update_script_pass() {
    Diff::new(entry!(0x0045_5490, scripts::run_scripts_pass(u32)))
        .common()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x3f, 0x2d]),
            Input::Of(&[0, 0xff, 0x1e, 0xe6, 0x39]),
        ])
        .setup(|e, case| {
            let t = scene(e, case.word(2) != 0, case.word(3), case.word(4));
            e.mem.set_u8(PASS_RUNNING, case.word(0) as u8);
            e.mem.set_u8(PROCESS_SCRIPTS, 1 - case.word(1) as u8);
            vec![t]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_frame_scripts_and_caches() {
    Diff::new(entry!(0x0086_f670, scripts::frame_scripts(u32)))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[0x3f, 0x09])])
        .setup(|e, case| {
            let t = scene(e, case.word(0) != 0, case.word(1), 0xe6);
            e.mem.set_u8(PROCESS_SCRIPTS, 1);
            e.mem.set_u32(TES_OBJECT, t);
            for i in 0..16 {
                e.mem
                    .set_u32(CONDITION_CACHE + 4 * i, 0x0101_0101 * (i + 1));
            }
            for flag in [0x0126_82f8u32, 0x011d_f678, 0x011d_ea2a] {
                e.mem.set_u8(flag, 0xff);
            }
            vec![0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_38e0, scripts::clear_condition_caches()))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            for i in 0..16 {
                e.mem.set_u32(CONDITION_CACHE + 4 * i, case.word(0) + i);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_quest_run() {
    Diff::new(entry!(0x0060_d4d0, scripts::quest_run_script(u32)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let q = e.mem.alloc(0x80);
            if case.word(0) != 0 {
                let s = e.mem.alloc(0x20);
                e.mem.set_u32(q + 0x1c, s);
            }
            e.mem.set_u32(q + 0x5c, 0x0350_0000);
            vec![q]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_cell_run_scripts() {
    Diff::new(entry!(
        0x0054_c740,
        scripts::cell_run_scripts(u32, u8, u32) -> u8
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(MENU_MODE, case.word(2));
        // References: no 3D and no flag (skipped unless `all`), flag 0x800, a 3D whose script does
        // not run, a 3D whose script runs; an empty item between. Then the actor's vtable, whose
        // slot 0x1d0 answers otherwise than `0043fcd0` (as the player's in first person): a 3D
        // only through the slot (skipped), and a 3D only through `0043fcd0` (runs).
        let refs_by = [
            vec![reference(e, 0x40, 0x30), reference(e, 0x04, 0x30)],
            vec![reference(e, 0x08, 0x30), 0, reference(e, 0x48, 0x30)],
            vec![reference(e, 0x44, 0x30), reference(e, 0x48, 0x30)],
            vec![],
            vec![reference(e, 0x841, 0x30), reference(e, 0x48, 0x30)],
            vec![reference(e, 0x849, 0x30), reference(e, 0x48, 0x30)],
        ];
        let refs = refs_by[case.word(3) as usize].clone();
        // Child activates: references whose update keeps them (a pending child) or drops them.
        let child = |e: &mut Engine, pending: bool| {
            let r = reference(e, 0, 0x30);
            let record = e.mem.alloc(8);
            e.mem.set_u32(record, 0x0360_0000);
            e.mem.set_f32(record + 4, if pending { 9.0 } else { 0.25 });
            let kids = list(e, &[record]);
            e.mem.set_u32(r + 0x44 + X_CHILDREN, kids);
            r
        };
        let children = match case.word(4) {
            0 => vec![],
            1 => vec![child(e, false), child(e, true), child(e, false)],
            _ => vec![child(e, true), child(e, false)],
        };
        let c = cell(e, true, case.word(1) != 0, &refs, &children);
        vec![c, case.word(0), 0xdead_beef]
    })
    .max_cases(192)
    .run()
    .assert_same();
}

#[test]
fn game_update_reference_run_script() {
    Diff::new(entry!(0x0056_5870, scripts::reference_run_script(u32) -> bool))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x1b, 0x2a, 0x2b, 0x30]),
            Input::Of(&[0, 0x02, 0x11, 0x19, 0x418, 0x408]),
            Input::Of(&[0, 0x20, 0x40, 0xc0, 0x80, 0x140, 0x340]),
            Input::Flag,
            Input::Flag,
        ])
        .max_cases(420)
        .setup(|e, case| {
            world(e);
            let kind = case.word(0) as u8;
            let r = reference(e, case.word(1) | case.word(2), kind);
            if case.word(3) != 0 {
                let changes = e.mem.alloc(0x20);
                let extra = e.mem.alloc(0x40);
                let script = form(e, 0x11);
                e.mem.set_u32(script + 0x18, 1);
                e.mem.set_u32(script + 0x10, case.word(4));
                e.mem.set_u32(extra + X_SCRIPT, script);
                let lists = list(e, &[extra]);
                let entry = e.mem.alloc(0x10);
                e.mem.set_u32(entry, lists);
                let entries = list(e, &[entry]);
                e.mem.set_u32(changes, entries);
                e.mem.set_u32(r + R_CHANGES, changes);
                let cell = e.mem.alloc(0x100);
                e.mem.set_u32(r + 0x40, cell);
            }
            let scratch = e.mem.alloc(0x100);
            e.mem.set_u32(SCRATCH_REFERENCE, scratch);
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_inventory_run_scripts() {
    Diff::new(entry!(
        0x004d_2480,
        scripts::inventory_run_scripts(u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let changes = e.mem.alloc(0x20);
        e.mem.set_u8(changes + 0x10, 1);
        // Extra lists: no script, a script whose object test fails, a script form of another
        // type, a script that runs (dirtying the inventory when asked), one that does not.
        let extra = |e: &mut Engine, script_kind: u32| {
            let x = e.mem.alloc(0x40);
            if script_kind != 0 {
                let s = form(e, if script_kind == 2 { 0x12 } else { 0x11 });
                e.mem.set_u32(s + 0x18, u32::from(script_kind != 1));
                e.mem.set_u32(s + 0x10, u32::from(script_kind == 3));
                e.mem.set_u32(s + 0x14, u32::from(script_kind == 3));
                e.mem.set_u32(x + X_SCRIPT, s);
            }
            e.mem.set_u32(x + X_LOCALS, 0x0370_0000 ^ script_kind);
            x
        };
        // The inventories: every kind of list, then ones where no script runs, only scripts that run,
        // and only scripts that do not (so the answer shows which runs said so).
        let sets: [&[&[u32]]; 4] = [
            &[&[], &[0, 1, 2], &[3, 4], &[4, 3, 2]],
            &[&[0, 2], &[1]],
            &[&[3], &[0, 3]],
            &[&[4], &[4, 2]],
        ];
        let mut entries = Vec::new();
        for (i, shape) in sets[case.word(2) as usize].iter().enumerate() {
            let xs: Vec<u32> = shape.iter().map(|k| extra(e, *k)).collect();
            let lists = list(e, &xs);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(entry, lists);
            e.mem.set_u32(entry + 8, 0x0380_0000 + i as u32);
            entries.push(entry);
        }
        let head = list(e, &entries);
        e.mem.set_u32(changes, head);
        if case.word(3) != 0 {
            e.mem.set_u32(DIRTY_TARGET, changes);
        }
        let owner = if case.word(0) != 0 {
            let o = e.mem.alloc(0x100);
            if case.word(1) != 0 {
                let cell = e.mem.alloc(0x100);
                e.mem.set_u32(o + 0x40, cell);
            }
            o
        } else {
            0
        };
        let scratch = e.mem.alloc(0x100);
        e.mem.set_u32(SCRATCH_REFERENCE, scratch);
        vec![changes, owner]
    })
    .run()
    .assert_same();
}

#[test]
fn game_update_child_activates() {
    Diff::new(entry!(0x0056_a380, scripts::update_child_activates(u32) -> bool))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x3f00_0000, 0x4000_0000]),
            Input::Of(&[0, 0x3e80_0000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(FRAME_TIMER + 0xc, case.word(2));
            let r = reference(e, 0, 0x30);
            e.mem.set_u32(r + 0x44 + X_TIMER, case.word(1));
            // Records due before the timer, between the timer and the new timer, after it.
            let dues: &[f32] = match case.word(0) {
                0 => &[],
                1 => &[0.25, 0.75],
                2 => &[1.0, 2.25, 0.5],
                _ => &[9.0],
            };
            let mut records = Vec::new();
            for (i, due) in dues.iter().enumerate() {
                let record = e.mem.alloc(8);
                e.mem.set_u32(record, 0x0390_0000 + i as u32);
                e.mem.set_f32(record + 4, *due);
                records.push(record);
            }
            let kids = if records.is_empty() && case.word(0) == 0 {
                0
            } else {
                list(e, &records)
            };
            e.mem.set_u32(r + 0x44 + X_CHILDREN, kids);
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_run_actor_scripts() {
    Diff::new(entry!(0x0097_8550, scripts::run_actor_scripts(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let objects = [
                reference(e, 0x49, 0x2a),
                0,
                reference(e, 0x48, 0x30),
                reference(e, 0x59, 0x2b),
            ];
            let items = e.mem.alloc(0x20);
            for (i, o) in objects.iter().enumerate() {
                e.mem.set_u32(items + 4 * i as u32, *o);
            }
            // An object whose slot 0x100 is neither known body goes through the slot.
            if case.word(1) != 0 {
                e.mem.set_u32(VTABLE_ACTOR + 0x100, SLOT_FN + 0x100);
            }
            let lists = e.mem.alloc(0x40);
            e.mem.set_u32(lists + 4, items);
            e.mem.set_u32(lists + 8, case.word(0));
            e.mem.set_u32(lists + 12, 4);
            vec![lists]
        })
        .run()
        .assert_same();
}

/// The cells' world: the grid of 2 x 2 (or 3 x 3) slots with cells whose animated reference maps
/// and reference lists hold references of every kind for the passes.
fn cells_scene(e: &mut Engine, kinds: u32, side: u32) -> (u32, Vec<u32>) {
    world(e);
    let mut cs = Vec::new();
    for i in 0..side * side {
        let kind = kinds >> (2 * (i % 4)) & 3;
        if kind == 0 {
            cs.push(0);
            continue;
        }
        let refs: Vec<u32> = (0..11).map(|which| sound_reference(e, which)).collect();
        let c = cell(e, kind != 1, kind != 2, &refs, &[]);
        let data = e.mem.u32(c + 0xc4);
        let own = e.mem.alloc(0x40);
        e.mem.set_u32(own, VTABLE_OBJECT);
        e.mem.set_u32(c + 0x90, if kind == 3 { own } else { 0 });
        if data != 0 {
            let node = |e: &mut Engine, owner: u32| {
                let n = e.mem.alloc(0x40);
                e.mem.set_u32(n, VTABLE_OBJECT);
                e.mem.set_u32(n + 0x20, owner);
                n
            };
            let actor = reference(e, 0x01, 0x2a);
            let plain = reference(e, 0, 0x30);
            let skipped = reference(e, 0, 0x25);
            let baseless = reference(e, 0, 0);
            let pairs = [
                (actor, node(e, own)),
                (plain, node(e, 0x0400_0000)),
                (skipped, 0),
                (baseless, node(e, own)),
            ];
            map_at(e, data + 0xc, &pairs);
        }
        cs.push(c);
    }
    (grid(e, side, &cs), cs)
}

/// A reference for the sound pass, `which` of each gate: 0 starts a sound (with a 3D), 1 is too far,
/// 2 is flagged 0x800, 3 is destroyed, 4 is excluded (slots 0x21c and 0x22c true), 5 is not (slot
/// 0x22c false) and starts a sound with no 3D at a position whose y is a signalling NaN, 6's
/// holder's record lacks bit 1, 7 has no holder, 8's sound has an empty name, 9 has no sound form,
/// 10's form has no chance (bit 1 of +0x48 clear).
fn sound_reference(e: &mut Engine, which: u32) -> u32 {
    let knobs = match which {
        2 => 0x0c,
        5 => 0,
        _ => 0x08,
    };
    let r = reference(e, knobs, 0x30);
    e.mem.set_u32(r + R_DESTROYED, u32::from(which == 3));
    e.mem
        .set_u32(r + R_21C, u32::from(which == 4 || which == 5));
    e.mem.set_u32(r + R_22C, u32::from(which == 4));
    if which != 7 {
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 4, if which == 6 { 1 } else { 2 });
        e.mem.set_u32(r + 0x1c, holder);
    }
    let f = form(e, 0x30);
    e.mem
        .set_u32(f + 0x48, if which == 10 { 0xfffd } else { 2 });
    e.mem.set_i8(f + 0x68, 75);
    e.mem.set_u8(f + 0x45, 3);
    e.mem.set_u32(f + 0xc, 0x0012_3400 + which);
    let name = e.mem.alloc(8);
    e.mem.set_u8(name, if which == 8 { 0 } else { b'a' });
    e.mem.set_u32(f + 0x70, name);
    if which != 9 {
        e.mem.set_u32(r + R_SOUND_FORM, f);
    }
    e.mem
        .set_f32(r + R_DISTANCE, if which == 1 { 300.5 } else { 120.75 });
    e.mem.set_f32(r + R_POSITION, 1.5);
    if which == 5 {
        e.mem.set_u32(r + R_POSITION + 4, 0x7f80_0001);
    }
    e.mem.set_f32(r + R_POSITION + 8, -2.0);
    r
}

#[test]
fn game_update_tes_passes() {
    Diff::new(entry!(0x0045_5640, cells::run_animations(u32)))
        .pass(tes_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_5690, cells::update_ref_sounds_pass(u32)))
        .pass(tes_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_5680, cells::clear_animation_count()))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(ANIMATION_COUNT, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_grid_passes() {
    Diff::new(entry!(0x004b_aba0, cells::grid_animations(u32)))
        .pass(grid_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_ac20, cells::grid_ref_sounds(u32)))
        .pass(grid_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_aab0, cells::grid_node_updates(u32)))
        .pass(grid_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_a9a0, cells::grid_managed_nodes(u32, f32)))
        .common()
        .translation_calls_plainly(GRID_GET)
        .inputs(&[
            Input::Of(&[0xff, 0xe4, 0x10]),
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0, 1, 7]),
            Input::Flag,
            // The time: 0.25, and a signalling NaN the x87 hands on quiet.
            Input::Of(&[0x3e80_0000, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            let (g, _) = cells_scene(e, case.word(0), case.word(1));
            e.mem.set_u8(0x011c_642c, case.word(2) as u8);
            if case.word(3) != 0 {
                let world_object = e.mem.alloc(0x40);
                e.mem.set_u32(world_object, VTABLE_OBJECT);
                e.mem.set_u32(EXTERIOR_WORLD, world_object);
            }
            vec![g, case.word(4)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_4780, cells::exterior_world_step()))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                let world_object = e.mem.alloc(0x40);
                e.mem.set_u32(world_object, VTABLE_OBJECT);
                e.mem.set_u32(EXTERIOR_WORLD, world_object);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_cell_passes() {
    Diff::new(entry!(0x0055_3820, cells::cell_animations(u32)))
        .pass(cell_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_38e0, cells::cell_update_ref_sounds(u32)))
        .pass(cell_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_2840, cells::cell_node_update(u32)))
        .pass(cell_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0ff0, cells::cell_is_loaded(u32) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 5, 6, 7, 0x106])])
        .setup(|e, case| {
            world(e);
            let c = e.mem.alloc(0x100);
            e.mem.set_u32(c + 0x24, case.word(0) << 16);
            vec![c]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_1ac0, cells::cell_lock_enter(u32)))
        .pass(lock_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_1ae0, cells::cell_lock_leave(u32)))
        .pass(lock_pass)
        .run()
        .assert_same();
}

#[test]
fn game_update_sound_readers() {
    Diff::new(entry!(0x0055_3b60, cells::sound_chance(u32) -> i8))
        .common()
        .inputs(&[
            Input::Of(&[0, 2, 3, 0xfffd]),
            Input::Of(&[0, 0x7f, 0x80, 0xff]),
        ])
        .setup(|e, case| {
            world(e);
            let f = e.mem.alloc(0x80);
            e.mem.set_u32(f + 0x48, case.word(0));
            e.mem.set_u8(f + 0x68, case.word(1) as u8);
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_3b90, cells::sound_range(u32) -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0xff])])
        .setup(|e, case| {
            world(e);
            let f = e.mem.alloc(0x80);
            e.mem.set_u8(f + 0x45, case.word(0) as u8);
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_3bb0, cells::sound_record_flag(u32) -> bool))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 0xfffd])])
        .setup(|e, case| {
            world(e);
            let r = e.mem.alloc(0x80);
            if case.word(0) != 0 {
                let holder = e.mem.alloc(0x40);
                e.mem.set_u32(holder + 4, case.word(1));
                e.mem.set_u32(r + 0x1c, holder);
            }
            vec![r]
        })
        .run()
        .assert_same();
}

/// The quadrants' world: a 5 x 5 grid whose loaded cells have a quadrant list of four nodes, some
/// with a first child whose slot 0x18 object is found.
fn quadrants_scene(e: &mut Engine, grids: u32, shape: u32) -> u32 {
    world(e);
    e.mem.set_u32(GRIDS_TO_LOAD + 4, grids);
    for i in 0..50 {
        e.mem.set_u8(QUADRANT_FLAGS + i, (i * 7 % 3) as u8);
    }
    let mut cs = Vec::new();
    for i in 0..25u32 {
        if (i + shape) % 4 == 0 {
            cs.push(0);
            continue;
        }
        let c = e.mem.alloc(0x100);
        if (i + shape) % 3 != 0 {
            let quadrants = e.mem.alloc(0x40);
            for q in 0..4u32 {
                let node = if (i + q) % 5 == 0 {
                    0
                } else {
                    e.mem.alloc(0x40)
                };
                if node != 0 && (q + shape) % 3 != 0 {
                    let child = e.mem.alloc(0x40);
                    e.mem.set_u32(child, VTABLE_OBJECT);
                    e.mem
                        .set_u32(child + 0x10, if q == 2 { 0 } else { 0x0420_0000 + i });
                    e.mem.set_u32(node + 0x30, child);
                }
                e.mem.set_u32(quadrants + 0x30 + 4 * q, node);
            }
            e.mem.set_u32(c + 0x94, quadrants);
        }
        cs.push(c);
    }
    let g = grid(e, 5, &cs);
    tes(e, g, 0)
}

#[test]
fn game_update_quadrant_marking() {
    Diff::new(entry!(0x0045_c780, cells::mark_quadrants_first(u32)))
        .pass(quadrants_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_c840, cells::mark_quadrants_second(u32)))
        .pass(quadrants_pass)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0045_c8d0,
        cells::mark_cell_first(u32, u32, u32, u8)
    ))
    .pass(mark_cell_pass)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0045_c9e0,
        cells::mark_cell_second(u32, u32, u32, u8)
    ))
    .pass(mark_cell_pass)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_c9a0, cells::quadrant_node(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let c = e.mem.alloc(0x100);
            if case.word(0) != 0 {
                let quadrants = e.mem.alloc(0x40);
                for q in 0..4u32 {
                    e.mem.set_u32(quadrants + 0x30 + 4 * q, 0x0430_0000 + q);
                }
                e.mem.set_u32(c + 0x94, quadrants);
            }
            vec![c, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The family is reached: each address is registered by this family only, and the engine with every
/// family on holds this family's functions at their addresses.
#[test]
fn game_update_registrations() {
    let funcs = (game_update::GAME_UPDATE.funcs)();
    assert_eq!(funcs.len(), 31);
    let mut addrs: Vec<u32> = funcs.iter().map(|(a, _)| *a).collect();
    addrs.sort_unstable();
    addrs.dedup();
    assert_eq!(addrs.len(), 31);
    let _engine = Engine::new();
}

/// `TES`'s two passes over the interior cell or the grid.
fn tes_pass(diff: Diff) -> Diff {
    diff.common()
        .translation_calls_plainly(GRID_GET)
        .inputs(&[Input::Flag, Input::Of(&[0xff, 0xe4, 0x9b])])
        .setup(|e, case| {
            let (g, cs) = cells_scene(e, case.word(1), 2);
            let inner = if case.word(0) != 0 { cs[3] } else { 0 };
            e.mem.set_u32(ANIMATION_COUNT, 7);
            vec![tes(e, g, inner)]
        })
}

/// A grid's walks over its slots' cells.
fn grid_pass(diff: Diff) -> Diff {
    diff.common()
        .translation_calls_plainly(GRID_GET)
        .inputs(&[
            Input::Of(&[0xff, 0xe4, 0x9b, 0x10]),
            Input::Of(&[2, 3]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let (g, _) = cells_scene(e, case.word(0), case.word(1));
            e.mem.set_u8(0x011c_642d, case.word(2) as u8);
            vec![g]
        })
}

/// A cell's own passes: not loaded with data, loaded without, loaded with; and the map walks with a
/// visit that gives the cell new loaded data ([`swap_mid_walk`]).
fn cell_pass(diff: Diff) -> Diff {
    diff.common()
        .inputs(&[
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0x3f80_0000, 0x4080_0000]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let (_, cs) = cells_scene(e, case.word(0), 1);
            e.mem.set_f64(
                SOUND_DIVISOR,
                f64::from(f32::from_bits(case.word(1))) * 100.0,
            );
            if case.word(2) != 0 {
                swap_mid_walk(e, cs[0]);
            }
            vec![cs[0]]
        })
}

/// Makes the visit of the cell's second animated map entry (its reference's slot 0x1e0, its node's
/// slot 0xc0) give the cell new loaded data (`SWAP_FN`), as a virtual call could: the exe steps the
/// walk on through the new data's map, which it reads again before each step.
fn swap_mid_walk(e: &mut Engine, cell: u32) {
    let data = e.mem.u32(cell + 0xc4);
    if data == 0 {
        return;
    }
    let second = e.mem.u32(e.mem.u32(data + 0xc));
    for (object, vtable, slot) in [
        (e.mem.u32(second + 4), VTABLE_REFERENCE, 0x1e0),
        (e.mem.u32(second + 8), VTABLE_OBJECT, 0xc0),
    ] {
        let copy = e.mem.alloc(0x240);
        for s in (0..0x240).step_by(4) {
            let w = e.mem.u32(vtable + s);
            e.mem.set_u32(copy + s, w);
        }
        e.mem.set_u32(copy + slot, SWAP_FN);
        e.mem.set_u32(object, copy);
    }
    let other = e.mem.alloc(0x80);
    e.mem.set_u32(SWAP_CELL, cell);
    e.mem.set_u32(SWAP_DATA, other);
}

/// The cell's lock, at counts 0, 1 and 2.
fn lock_pass(diff: Diff) -> Diff {
    diff.common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let c = e.mem.alloc(0x100);
            e.mem.set_u32(c + 0x84, case.word(0));
            vec![c]
        })
}

/// The two quadrant passes over the 5 x 5 grid (or none at 3 grids).
fn quadrants_pass(diff: Diff) -> Diff {
    diff.common()
        .inputs(&[Input::Of(&[3, 5]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            let t = quadrants_scene(e, case.word(0), case.word(1));
            e.mem.set_u8(CENTRE_ONLY, case.word(2) as u8);
            vec![t]
        })
}

/// One cell's marking, in the grid and off it.
fn mark_cell_pass(diff: Diff) -> Diff {
    diff.common()
        .inputs(&[
            Input::Of(&[0, 2, 4, 5]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let t = quadrants_scene(e, 5, case.word(3));
            vec![t, case.word(0), case.word(1), case.word(2)]
        })
}
