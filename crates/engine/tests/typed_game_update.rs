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
use engine_typed::game_update::{self, cells, frame, image_space, scripts};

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
/// (+0x88), distance (+0x94), slot 0xfc (+0x98), the sound form (+0xa0). Its extra list at +0x44
/// holds, as the extra data stand-ins read it: the script (+4), locals (+8), "say to" (+0xc),
/// activate children (+0x10), their timer (+0x14), the locals' set (+0x18) and the copyable removal
/// (+0x1c).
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
    // The cell's node (+0x90), a node's owner (+0x20). The update record (`0043d410`) is this
    // family's own.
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
fn game_update_frame_scripts_and_caches() {
    Diff::new(entry!(0x0086_f670, scripts::frame_scripts(u32)))
        .common()
        // The pass (`00455490`) goes by address and runs its translation on both sides, whose
        // list readers are the leaf family's.
        .goes_by_address(&[0x0068_15c0, 0x0072_6070])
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
    assert_eq!(funcs.len(), 87);
    let mut addrs: Vec<u32> = funcs.iter().map(|(a, _)| *a).collect();
    addrs.sort_unstable();
    addrs.dedup();
    assert_eq!(addrs.len(), 87);
    // The script pass (`00455490`) is in `overridable.tsv` (a script or frame function may replace
    // it): every caller goes by address and no family registers it.
    assert!(!addrs.contains(&0x0045_5490));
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

// -------------------------------------------------------------------------------------------------
// `Main::OnIdle`'s steps and the image-space update (`frame`, `image_space`).

/// What the steps do in place: the family's getters (the manager, the clock, the apply switch) and
/// other families' one-instruction readers.
const STEP_IN_PLACE: &[u32] = &[
    0x004e_3270,
    0x0052_9990,
    0x0086_ff40,
    0x008d_6f30,
    0x0043_6aa0,
    0x0043_b5d0,
    0x0084_d030,
    0x004f_d3e0,
    0x0068_15c0,
    0x0055_9450,
    0x0072_6070,
    0x005f_36f0,
    0x0043_d4d0,
];

/// The other families' functions the steps call: by address here.
const STEP_OTHER: &[u32] = &[
    0x0070_9bc0,
    0x00b4_f5c0,
    0x006a_7ad0,
    0x0041_4430,
    0x0045_2dc0,
    0x00ec_44d0,
    0x00ec_61c0,
    0x00a3_c6d0,
    0x0045_cec0,
    0x0070_27e0,
    0x0070_2810,
    0x0070_2840,
    0x0043_d450,
];

/// The steps' own page: knobs, vtables and their slots' stand-ins.
const STEP: u32 = 0x0301_0000;
const STEP_FN: u32 = 0x00ff_6000;
const COLOR_FN: u32 = 0x00ff_7090;
const PLAYER_VT: u32 = STEP;
const KNOB_REQUEST: u32 = STEP + 0x300;
const KNOB_PIPBOY: u32 = STEP + 0x304;
const KNOB_VATS: u32 = STEP + 0x308;
const KNOB_GRID_CELL: u32 = STEP + 0x30c;
const KNOB_ACCUMULATOR: u32 = STEP + 0x310;
const VT_FORM: u32 = STEP + 0x400;
const VT_DOF: u32 = STEP + 0x4a0;
const VT_RB: u32 = STEP + 0x540;
const VT_DRB: u32 = STEP + 0x5e0;
const VT_FOREIGN: u32 = STEP + 0x680;
const VT_TEMP: u32 = STEP + 0x720;
const VT_TARGET: u32 = STEP + 0x800;
const VT_FLOAT_TYPED: u32 = STEP + 0x8c0;
const VT_FLOAT_OTHER: u32 = STEP + 0x960;
const VT_COLOR: u32 = STEP + 0xa00;
const VT_NODE: u32 = STEP + 0xaa0;
const VT_EFFECT: u32 = STEP + 0xb80;
/// The globals the steps read and write.
const IN_MENU: u32 = 0x011d_ea2b;
const MANAGER: u32 = 0x011f_91ac;
const CLOCK: u32 = 0x011c_96fc;
const APPLY_SWITCH: u32 = 0x0118_abb0;
const STEP_PAGES: &[u32] = &[
    0x0101_2000,
    0x0101_6000,
    0x0101_8000,
    0x0102_d000,
    0x0118_a000,
    0x011a_d000,
    0x011c_9000,
    0x011d_8000,
    0x011d_c000,
    0x011e_0000,
    0x011f_2000,
    0x011f_9000,
    0x011f_f000,
    0x0120_0000,
    0x0120_2000,
];

/// A step slot's stand-in: folds the slot, its object and words; the player's 3D (0x1d0) is its
/// word +0x78, a foreign instance's expiry (0x8c) its word +0x30, a float interpolator's value
/// (0x9c) its float +0xc plus the time into the out word (none when its word +0x10 is set), a
/// node's update (0xc0) folds the update record too.
fn step_slot(e: &mut Engine, a: &[u32], s: u32) -> Ret {
    let words: Vec<u32> = a.iter().take(4).copied().collect();
    fold(e, HASH, s ^ a[0], &words);
    match s {
        0x1d0 => ret(e.mem.u32(a[0] + 0x78)),
        0x8c => ret(e.mem.u32(a[0] + 0x30) & 1),
        0x9c => float_value(e, a),
        0xc0 => {
            let record = [e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)];
            fold(e, HASH, 0xc0, &record);
            ret(0)
        }
        _ => ret(0),
    }
}

/// A float interpolator's value at `t` (`thiscall(object, t, target, &out)`).
fn float_value(e: &mut Engine, a: &[u32]) -> Ret {
    if e.mem.u32(a[0] + 0x10) != 0 {
        return ret(0);
    }
    let value = e.mem.f32(a[0] + 0xc) + f32::from_bits(a[1]);
    e.mem.set_f32(a[3], value);
    ret(1)
}

macro_rules! step_slots {
    ($e:expr, $($s:literal),* $(,)?) => {
        $(
            $e.register(STEP_FN + $s, |e, a| step_slot(e, a, $s));
        )*
    };
}

/// A vtable at `at` with `slots` holding their targets.
fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
    for (slot, target) in slots {
        e.mem.set_u32(at + slot, *target);
    }
}

/// Batch 1's world and the steps': their pages, the constants, the vtables and every stand-in.
fn step_world(e: &mut Engine) {
    world(e);
    for page in STEP_PAGES {
        e.map(*page, 0x1000);
    }
    e.map(STEP, 0x1000);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0102_d268, -10000.0);
    e.mem.set_f32(0x0101_8f98, 0.75);
    e.mem.set_f32(0x0101_6248, 0.5);
    for k in 0..0x26u32 {
        e.mem.set_f32(0x011f_f940 + 4 * k, 0.125 * k as f32);
    }
    e.mem.set_f32(CLOCK, 10.0);
    e.mem.set_f32(0x011f_6394 + 0xc, 0.25);
    e.mem.set_f32(0x011d_ea30, 0.5);
    e.mem.set_u32(0x011c_3ea4 + 4, 2);
    e.mem.set_f32(KNOB_VATS, 1.0);
    vtable(
        e,
        PLAYER_VT,
        &[(0x1d0, STEP_FN + 0x1d0), (0x2f8, STEP_FN + 0x2f8)],
    );
    vtable(e, VT_FORM, &[(0x8c, 0x0052_97b0), (0x90, 0x0052_97e0)]);
    vtable(e, VT_DOF, &[(0x8c, 0x0052_a920), (0x90, 0x0052_a060)]);
    vtable(e, VT_RB, &[(0x8c, 0x0052_a920), (0x90, 0x0052_a330)]);
    vtable(e, VT_DRB, &[(0x8c, 0x0052_a920), (0x90, 0x0052_a670)]);
    vtable(
        e,
        VT_FOREIGN,
        &[(0x8c, STEP_FN + 0x8c), (0x90, STEP_FN + 0x90)],
    );
    vtable(e, VT_TEMP, &[(0x8c, 0x0052_a920), (0x90, STEP_FN + 0x90)]);
    vtable(e, VT_TARGET, &[(0xbc, STEP_FN + 0xbc)]);
    vtable(e, VT_FLOAT_TYPED, &[(0x9c, 0x00a3_c6d0)]);
    vtable(e, VT_FLOAT_OTHER, &[(0x9c, STEP_FN + 0x9c)]);
    vtable(e, VT_COLOR, &[(0x90, COLOR_FN)]);
    vtable(e, VT_NODE, &[(0xc0, STEP_FN + 0xc0)]);
    vtable(
        e,
        VT_EFFECT,
        &[
            (0x20, STEP_FN + 0x20),
            (0x24, STEP_FN + 0x24),
            (0x28, STEP_FN + 0x28),
        ],
    );
    step_slots!(e, 0x1d0, 0x2f8, 0x8c, 0x90, 0xbc, 0x9c, 0xc0, 0x20, 0x24, 0x28);
    // `NiFloatInterpolator::Update` (the animation family's) answers as the other float slot does.
    e.register(0x00a3_c6d0, |e, a| {
        fold(e, HASH, 0xc6d0, &[a[0], a[1], a[3]]);
        float_value(e, a)
    });
    // A colour interpolator's value: four floats from its float +0xc and the time.
    e.register(COLOR_FN, |e, a| {
        fold(e, HASH, COLOR_FN, &[a[0], a[1], a[3]]);
        let v = e.mem.f32(a[0] + 0xc);
        let t = f32::from_bits(a[1]);
        for (k, value) in [v, v * 0.5, v + t, 0.25 + v].into_iter().enumerate() {
            e.mem.set_f32(a[3] + 4 * k as u32, value);
        }
        ret(1)
    });
    e.register(0x0093_bea0, |e, a| {
        fold(e, HASH, 0xbea0, &[a[0]]);
        ret(e.mem.u32(KNOB_REQUEST))
    });
    e.register(0x0070_9bc0, |e, _| ret(e.mem.u32(KNOB_PIPBOY)));
    e.register(0x009c_8cc0, |e, a| {
        fold(e, HASH, 0x8cc0, &[a[0]]);
        ret_f(f64::from(e.mem.f32(KNOB_VATS)))
    });
    e.register(0x0054_ddd0, |e, a| {
        fold(e, HASH, 0xddd0, &[a[0]]);
        ret(0x0350_0000)
    });
    e.register(0x0046_1bc0, |e, a| {
        fold(e, HASH, 0x1bc0, &[a[0], a[1], a[2], a[3], a[4]]);
        ret(e.mem.u32(KNOB_GRID_CELL))
    });
    e.register(0x0045_0fb0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x60))));
    e.register(0x0054_7590, |e, a| {
        fold(e, HASH, 0x7590, &[a[0]]);
        ret(0x0360_0000)
    });
    e.register(0x00b4_f5c0, |e, _| ret(e.mem.u32(KNOB_ACCUMULATOR)));
    e.register(0x0045_a190, |_, _| ret(0x0370_0000));
    e.register(0x00c5_0610, |e, a| {
        let record = [e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)];
        fold(e, HASH, 0x0610, &[a[0], record[0], record[1], record[2]]);
        ret(0)
    });
    e.register(0x006a_7ad0, |e, a| ret(e.mem.u32(a[0]) + 4 * a[1]));
    // The held pointer of a removal: made, the node's item removed (the next item takes its node),
    // released.
    e.register(0x0063_3c90, |e, a| {
        fold(e, HASH, 0x3c90, &[a[0], a[1]]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0063_1620, |e, a| {
        fold(e, HASH, 0x1620, &[a[0], e.mem.u32(a[1])]);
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
    e.register(0x0045_cec0, |e, a| {
        fold(e, HASH, 0xcec0, &[a[0], e.mem.u32(a[0])]);
        ret(0)
    });
    // The modifier's point scaled into the answer.
    e.register(0x004a_4f40, |e, a| {
        let s = f32::from_bits(a[2]);
        let (x, y) = (e.mem.f32(a[0]) * s, e.mem.f32(a[0] + 4) * s);
        e.mem.set_f32(a[1], x);
        e.mem.set_f32(a[1] + 4, y);
        fold(e, HASH, 0x4f40, &[a[0], a[2]]);
        ret(a[1])
    });
    logged!(
        e,
        0x0094_81d0,
        0x0094_66d0,
        0x0045_2580,
        0x0045_7d70,
        0x0054_8230,
        0x00b6_55b0,
        0x0057_5d70,
        0x0097_46c0,
        0x0097_4420,
        0x0045_3550,
        0x0045_37c0,
        0x0070_27e0,
        0x0070_2810,
        0x0070_2840,
        0x0053_2220,
        0x00b8_b8d0,
        0x00b8_b760,
        0x00b8_b7d0,
        0x00b8_bc80,
    );
}

/// A target whose world bound (`0043d450`: its word +0x20) is set.
fn target(e: &mut Engine) -> u32 {
    let t = e.mem.alloc(0x40);
    e.mem.set_u32(t, VT_TARGET);
    e.mem.set_u32(t + 0x20, 0x0380_0000);
    t
}

/// An interpolator at `at` with `vtable` and value `value` (+0xc); `silent` makes the float ones
/// answer nothing.
fn interpolator(e: &mut Engine, at: u32, vtable: u32, value: f32, silent: bool) {
    e.mem.set_u32(at, vtable);
    e.mem.set_f32(at + 0xc, value);
    e.mem.set_u32(at + 0x10, u32::from(silent));
}

/// A modifier form: timed or not (length 4.0), its pairs, colours and singles (the typed float
/// slot on every third pair member and every other single, one member silent), its point and its
/// three bytes from `bytes` (bit 0 +0xe8, bit 1 +0x100, bit 2 +0x101).
fn modifier(e: &mut Engine, timed: bool, bytes: u32) -> u32 {
    let m = e.mem.alloc(0x700);
    e.mem.set_u8(m + 0x20, u8::from(timed));
    e.mem.set_f32(m + 0x24, 4.0);
    for k in 0..42u32 {
        let vt = if k % 3 == 0 {
            VT_FLOAT_TYPED
        } else {
            VT_FLOAT_OTHER
        };
        interpolator(e, m + 0x114 + 0x18 * k, vt, 0.0625 * k as f32 - 0.5, k == 7);
    }
    let singles = [
        0x504u32, 0x51c, 0x57c, 0x594, 0x5ac, 0x5c4, 0x5dc, 0x5f4, 0x60c, 0x624, 0x63c,
    ];
    for (k, offset) in singles.into_iter().enumerate() {
        let vt = if k % 2 == 0 {
            VT_FLOAT_TYPED
        } else {
            VT_FLOAT_OTHER
        };
        interpolator(e, m + offset, vt, 0.375 * k as f32 + 0.25, false);
    }
    interpolator(e, m + 0x534, VT_COLOR, 0.75, false);
    interpolator(e, m + 0x558, VT_COLOR, 1.5, false);
    e.mem.set_f32(m + 0xec, 0.3);
    e.mem.set_f32(m + 0xf0, -0.7);
    e.mem.set_u8(m + 0xe8, u8::from(bytes & 1 != 0));
    e.mem.set_u8(m + 0x100, u8::from(bytes & 2 != 0));
    e.mem.set_u8(m + 0x101, u8::from(bytes & 4 != 0));
    m
}

/// The image-space manager at `011f91ac`: its floats from +0x14 to +0x2f4 from `variant`, the two
/// modes and bytes, a block at +0xac or +0xb0 and its effect array (+8) of 13 effects (2, 7, 9, 10
/// and 11 empty) with their own floats; effect 4's pass array (+0x58).
fn manager(e: &mut Engine, variant: u32) -> u32 {
    let m = e.mem.alloc(0x300);
    for k in (0x14..0x2f8u32).step_by(4) {
        let value = match (variant + k / 4) % 5 {
            0 => 0.0,
            1 => 0.5 + k as f32 / 64.0,
            2 => -0.25 * k as f32 / 16.0,
            3 => 2.0,
            _ => 0.125,
        };
        e.mem.set_f32(m + k, value);
    }
    for k in [0x294u32, 0x298, 0x29c, 0x2a0, 0x2e4, 0x2e8] {
        e.mem.set_u32(m + k, 0x1000 + k);
    }
    e.mem.set_u32(m + 0x2c4, variant % 3);
    e.mem.set_u32(m + 0x2c8, 1 + variant * 2);
    e.mem.set_u32(m + 0x2ec, variant % 4);
    e.mem.set_u8(m + 0x2cc, (variant & 1) as u8);
    e.mem.set_u32(m + 0xa8, 0x77);
    // The blocks are pointers: none, or one of them.
    e.mem.set_u32(m + 0xac, 0);
    e.mem.set_u32(m + 0xb0, 0);
    if variant & 1 != 0 {
        let block = e.mem.alloc(0x98);
        e.mem.set_f32(block + 8, 3.5);
        let at = if variant & 2 != 0 { 0xb0 } else { 0xac };
        e.mem.set_u32(m + at, block);
    }
    let effects = e.mem.alloc(4 * 13);
    for index in 0..13u32 {
        if [2, 7, 9, 10, 11].contains(&index) {
            continue;
        }
        let effect = e.mem.alloc(0xa0);
        e.mem.set_u32(effect, VT_EFFECT);
        for k in (0x58..0xa0u32).step_by(4) {
            e.mem.set_f32(effect + k, 0.0625 * (k + index) as f32);
        }
        e.mem.set_u32(effect + 0x74, 1);
        e.mem.set_u32(effect + 0x58, variant % 3);
        e.mem.set_u32(effects + 4 * index, effect);
    }
    // Effect 4's pass array lies in it at +0x58 (`00b8bc20` hands `effect + 0x58` on): its bytes
    // (+4), size (+0xa) and count of set bytes (+0xc).
    let dof = e.mem.u32(effects + 16);
    let passes = dof + 0x58;
    let bytes = e.mem.alloc(8);
    e.mem.set_u32(bytes, 0x0001_0100);
    e.mem.set_u32(passes + 4, bytes);
    e.mem
        .set_u16(passes + 0xa, if variant == 2 { 2 } else { 4 });
    e.mem.set_u16(passes + 0xc, 1);
    e.mem.set_u32(m + 8, effects);
    e.mem.set_u32(MANAGER, m);
    m
}

/// A running instance of `kind` (0 form, 1 depth of field, 2 radial blur, 3 depth radial blur, 4
/// a temporary, 5 foreign) with `knobs`: bit 0 weather, bit 1 a target, bit 2 not started yet, bit
/// 3 strength 0 (and last strength 0), bit 4 a last modifier, bit 5 expired, bit 6 a modifier
/// (forms), bit 7 the modifier timed, bits 8-10 the modifier's bytes ([`modifier`]).
fn instance(e: &mut Engine, kind: u32, knobs: u32) -> u32 {
    let bit = |n: u32| knobs >> n & 1 != 0;
    let i = e.mem.alloc(0x48);
    let vt = [VT_FORM, VT_DOF, VT_RB, VT_DRB, VT_TEMP, VT_FOREIGN][kind as usize];
    e.mem.set_u32(i, vt);
    e.mem.set_u8(i + 8, u8::from(bit(0)));
    e.mem.set_f32(i + 0xc, if bit(3) { 0.0 } else { 0.8 });
    if bit(1) {
        let t = target(e);
        e.mem.set_u32(i + 0x10, t);
    }
    // The start: not started yet, long ago (past a form's modifier length 4.0) or 7.0.
    let start = if bit(2) {
        -20000.0
    } else if bit(5) {
        1.0
    } else {
        7.0
    };
    e.mem.set_f32(i + 0x14, start);
    if kind == 0 {
        if bit(6) {
            let m = modifier(e, bit(7), knobs >> 8);
            e.mem.set_u32(i + 0x1c, m);
        }
        if bit(4) {
            let last = modifier(e, true, 0);
            e.mem.set_u32(i + 0x20, last);
            let t = target(e);
            e.mem.set_u32(i + 0x28, t);
        }
        e.mem.set_f32(i + 0x24, if bit(3) { 0.0 } else { 0.4 });
        // The transition: past at the clock 10.0 when expired, ahead otherwise.
        e.mem.set_f32(i + 0x2c, if bit(5) { 2.0 } else { 6.0 });
    } else {
        // The duration: past (expired) or ahead.
        e.mem.set_f32(i + 0x1c, if bit(5) { 1.0 } else { 9.0 });
        for (k, offset) in (0x20..0x44u32).step_by(4).enumerate() {
            e.mem.set_f32(i + offset, 0.5 + k as f32);
        }
        e.mem.set_u32(i + 0x2c, 2 + knobs % 3);
        e.mem.set_u32(i + 0x40, 4 + knobs % 2);
    }
    e.mem.set_u32(i + 0x30, u32::from(bit(5)));
    i
}

/// `TES`'s list of running instances (+0x6c) holding `items`.
fn instances(e: &mut Engine, items: &[u32]) {
    let tes = e.mem.alloc(0x100);
    let head = list(e, items);
    e.mem.set_u32(tes + 0x6c, e.mem.u32(head));
    e.mem.set_u32(tes + 0x70, e.mem.u32(head + 4));
    e.mem.set_u32(TES_OBJECT, tes);
}

trait Steps {
    fn steps(self) -> Diff;
    /// [`Steps::steps`] for one of the getters done in place itself: its own call stays compared.
    fn steps_of(self, own: u32) -> Diff;
}

impl Steps for Diff {
    fn steps(self) -> Diff {
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(STEP_OTHER)
            .ignore_calls(STEP_IN_PLACE)
    }

    fn steps_of(self, own: u32) -> Diff {
        let in_place: Vec<u32> = STEP_IN_PLACE
            .iter()
            .copied()
            .filter(|a| *a != own)
            .collect();
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(STEP_OTHER)
            .ignore_calls(&in_place)
    }
}

#[test]
fn game_update_image_space_frame() {
    Diff::new(entry!(
        0x0086_fd90,
        image_space::update_image_space(u32, u8)
    ))
    .steps()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        step_world(e);
        manager(e, case.word(3));
        e.mem.set_u8(APPLY_SWITCH, case.word(2) as u8);
        let items = match case.word(0) {
            0 => vec![],
            // Every kind applying: weather forms with a timed modifier, with a last modifier,
            // past its transition; a form with its target; the temporaries; a foreign one.
            1 => vec![
                instance(e, 0, 0xc1 | 0x300),
                instance(e, 0, 0x51 | 0x100),
                instance(e, 0, 0x71),
                instance(e, 0, 0x42 | 0x700),
                instance(e, 0, 0x40 | 0x100),
                instance(e, 0, 0xc0 | 0x600),
                instance(e, 0, 0x40),
                instance(e, 1, 0x02),
                instance(e, 1, 0x00),
                instance(e, 2, 0x02),
                instance(e, 2, 0x04),
                instance(e, 3, 0x02),
                instance(e, 3, 0x00),
                instance(e, 5, 0x00),
                instance(e, 4, 0x00),
            ],
            // Weather instances past every fourth, with removals between: expired ones of each
            // expiry, a strengthless one, an empty node.
            2 => vec![
                instance(e, 0, 0x41),
                instance(e, 5, 0x21),
                instance(e, 0, 0x49),
                instance(e, 1, 0x21),
                instance(e, 0, 0x45),
                0,
                instance(e, 0, 0xc1 | 0x500),
                instance(e, 0, 0xe1),
                instance(e, 0, 0xc5),
                instance(e, 0, 0x01),
                instance(e, 2, 0x09),
                instance(e, 3, 0x01),
            ],
            // Four weather instances without strength: none positive.
            _ => vec![
                instance(e, 0, 0x49),
                instance(e, 1, 0x09),
                instance(e, 2, 0x09),
                instance(e, 3, 0x09),
                instance(e, 5, 0x01),
            ],
        };
        instances(e, &items);
        vec![0x0300_0f00, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Floats the setters and adders are handed: ordinary values, one larger than every manager field,
/// a negative one, zero, a quiet and a signalling NaN.
const STEP_FLOATS: &[u32] = &[
    0x3e80_0000,
    0x4120_0000,
    0xbf40_0000,
    0x0000_0000,
    0x7fc0_0000,
    0x7f80_0001,
];

/// A manager of each variant, then the case's words after it.
fn manager_pass(diff: Diff) -> Diff {
    diff.steps().setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let mut words = vec![m];
        words.extend(case.words().into_iter().skip(1));
        words
    })
}

#[test]
fn game_update_manager_steps() {
    let variants = [Input::Of(&[0, 1, 2, 3])];
    Diff::new(entry!(0x00b8_b500, image_space::manager_start_frame(u32)))
        .inputs(&variants)
        .pass(manager_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b9a0, image_space::manager_reset_values(u32)))
        .inputs(&variants)
        .pass(manager_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_aea0, image_space::manager_reset_blend(u32)))
        .inputs(&variants)
        .pass(manager_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_ccb0, image_space::manager_settle(u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .pass(manager_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_d020, image_space::manager_hand_out(u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .pass(manager_pass)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_b440,
        image_space::manager_set_globals(u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 0x100])])
    .pass(manager_pass)
    .run()
    .assert_same();
    Diff::new(entry!(0x004e_3270, image_space::image_space_manager() -> u32))
        .steps_of(0x004e_3270)
        .setup(|e, _| {
            step_world(e);
            manager(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_manager_effects() {
    // An effect's mode: the same as held, and each other mode.
    Diff::new(entry!(0x00b8_b210, image_space::effect_set_mode(u32, u32)))
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 7])])
        .pass(manager_pass)
        .setup(|e, case| {
            step_world(e);
            let m = manager(e, case.word(0));
            let effect = e.mem.u32(e.mem.u32(m + 8) + 20);
            vec![effect, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_bc20, image_space::effect_passes_on(u32)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .pass(manager_pass)
        .setup(|e, case| {
            step_world(e);
            let m = manager(e, case.word(0));
            vec![e.mem.u32(e.mem.u32(m + 8) + 16)]
        })
        .run()
        .assert_same();
    // The byte array's set-at: below and past its size, a set or clear byte over each.
    Diff::new(entry!(
        0x00b8_b270,
        image_space::byte_array_set(u32, u32, u32)
    ))
    .steps()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[2, 4]),
    ])
    .setup(|e, case| {
        step_world(e);
        let array = e.mem.alloc(0x10);
        let bytes = e.mem.alloc(8);
        e.mem.set_u32(bytes, 0x0001_0100);
        e.mem.set_u32(array + 4, bytes);
        e.mem.set_u16(array + 0xa, case.word(2) as u16);
        e.mem.set_u16(array + 0xc, 1);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, case.word(1));
        vec![array, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn game_update_manager_values() {
    let one = [Input::Of(&[0, 1, 2]), Input::Of(STEP_FLOATS)];
    Diff::new(entry!(
        0x00b8_af10,
        image_space::manager_keep_larger_25c(u32, f32)
    ))
    .inputs(&one)
    .pass(manager_pass)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_af40, image_space::manager_add_260(u32, f32)))
        .inputs(&one)
        .pass(manager_pass)
        .allow_nan_payloads()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_af60,
        image_space::manager_keep_larger_2f0(u32, f32)
    ))
    .inputs(&one)
    .pass(manager_pass)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_af90, image_space::manager_add_2f4(u32, f32)))
        .inputs(&one)
        .pass(manager_pass)
        .allow_nan_payloads()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_afb0,
        image_space::manager_keep_larger_264(u32, f32)
    ))
    .inputs(&one)
    .pass(manager_pass)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_afe0, image_space::manager_add_268(u32, f32)))
        .inputs(&one)
        .pass(manager_pass)
        .allow_nan_payloads()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_b000,
        image_space::manager_radial_blur(u32, f32, f32, f32, f32, f32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(STEP_FLOATS),
        Input::Of(&[0x3f00_0000, 0x7f80_0001]),
    ])
    .pass(manager_pass)
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let point = e.mem.alloc(8);
        e.mem.set_u32(point, 0x1234);
        e.mem.set_u32(point + 4, 0x5678);
        let w = case.word(2);
        vec![m, case.word(1), w, 0x4000_0000, w, 0xc000_0000, point]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b060,
        image_space::manager_depth_radial_blur(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(STEP_FLOATS),
        Input::Of(&[0x3f00_0000, 0x7f80_0001]),
    ])
    .pass(manager_pass)
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let point = e.mem.alloc(8);
        e.mem.set_u32(point, 0x1234);
        e.mem.set_u32(point + 4, 0x5678);
        let w = case.word(2);
        vec![m, case.word(1), 5, w, 0x4000_0000, w, 0xc000_0000, point]
    })
    .run()
    .assert_same();
    let dof = [
        Input::Of(&[0, 1, 2]),
        Input::Of(STEP_FLOATS),
        Input::Of(&[0, 2, 3, 5]),
        Input::Of(&[0x3f00_0000, 0x7f80_0001]),
    ];
    Diff::new(entry!(
        0x00b8_b0d0,
        image_space::manager_dof(u32, f32, u32, f32, f32, f32)
    ))
    .inputs(&dof)
    .pass(manager_pass)
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let w = case.word(3);
        vec![m, case.word(1), case.word(2), w, 0x4000_0000, w]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b130,
        image_space::manager_add_dof(u32, f32, u32, f32, f32, f32)
    ))
    .inputs(&dof)
    .pass(manager_pass)
    .allow_nan_payloads()
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let w = case.word(3);
        vec![m, case.word(1), case.word(2), w, 0x4000_0000, w]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b6e0,
        image_space::manager_add_radial_blur(u32, f32, f32, f32, f32, f32, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(STEP_FLOATS)])
    .pass(manager_pass)
    .allow_nan_payloads()
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, case.word(0));
        let point = e.mem.alloc(8);
        e.mem.set_f32(point, 0.75);
        e.mem.set_u32(point + 4, case.word(1));
        let w = case.word(1);
        vec![m, w, 0x4000_0000, w, 0xc000_0000, 0x3e00_0000, point]
    })
    .run()
    .assert_same();
}

/// A colour of four floats for the weighted sums and adders: its alpha from the case.
fn color_pass(diff: Diff) -> Diff {
    diff.steps()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x3f00_0000, 0x4040_0000, 0xbf80_0000, 0, 0x7fc0_0000]),
            Input::Flag,
        ])
        .allow_nan_payloads()
        .setup(|e, case| {
            step_world(e);
            let m = manager(e, case.word(0));
            // The colour: its own block, or (as `00b8ccb0` hands it) the manager's +0x224.
            let color = if case.word(2) != 0 {
                m + 0x224
            } else {
                e.mem.alloc(0x10)
            };
            e.mem.set_f32(color, 0.3);
            e.mem.set_f32(color + 4, -1.25);
            e.mem.set_f32(color + 8, 5.0);
            e.mem.set_u32(color + 0xc, case.word(1));
            vec![m, color]
        })
}

#[test]
fn game_update_manager_colors() {
    Diff::new(entry!(
        0x00b8_b540,
        image_space::manager_weigh_color(u32, Ptr)
    ))
    .pass(color_pass)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b610,
        image_space::manager_weigh_color_b(u32, Ptr)
    ))
    .pass(color_pass)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b5c0,
        image_space::manager_add_color(u32, Ptr)
    ))
    .pass(color_pass)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_b690,
        image_space::manager_add_color_b(u32, Ptr)
    ))
    .pass(color_pass)
    .run()
    .assert_same();
}

/// The table's calls: each kind (2 changes nothing in the add; the set's kind 2 reads address 0, a
/// case left out), indices, a pair and a factor. The pair's first float and the factor are any
/// float (denormals, low mantissa bits, NaNs), so the float sweep runs too.
fn table_pass(diff: Diff) -> Diff {
    diff.steps()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 2, 13]),
            Input::F32,
            Input::F32,
        ])
        .setup(|e, case| {
            step_world(e);
            let m = manager(e, case.word(0));
            let pair = e.mem.alloc(8);
            e.mem.set_u32(pair, case.f32(3).to_bits());
            e.mem.set_f32(pair + 4, -0.375);
            vec![m, case.word(1), case.word(2), pair, case.f32(4).to_bits()]
        })
}

#[test]
fn game_update_manager_tables() {
    Diff::new(entry!(
        0x00b8_cb30,
        image_space::manager_set_table(u32, u32, u32, Ptr, f32)
    ))
    .pass(table_pass)
    .float_sweep(64)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_cc20,
        image_space::manager_add_table(u32, u32, u32, Ptr, f32)
    ))
    .pass(table_pass)
    .float_sweep(64)
    .run()
    .assert_same();
    // Kinds the add leaves alone (the guard still set and put back).
    Diff::new(entry!(
        0x00b8_cc20,
        image_space::manager_add_table(u32, u32, u32, Ptr, f32)
    ))
    .steps()
    .inputs(&[Input::Of(&[2, 4, 0x8000_0001])])
    .setup(|e, case| {
        step_world(e);
        let m = manager(e, 1);
        let pair = e.mem.alloc(8);
        vec![m, case.word(0), 1, pair, 0x3f80_0000]
    })
    .run()
    .assert_same();
}

#[test]
fn game_update_clock_and_modifier_helpers() {
    Diff::new(entry!(0x0086_ff50, image_space::add_shader_time(f32)))
        .steps()
        .inputs(&[
            Input::Of(STEP_FLOATS),
            Input::Of(&[0x4120_0000, 0x4b80_0000]),
        ])
        .allow_nan_payloads()
        .setup(|e, case| {
            step_world(e);
            e.mem.set_u32(CLOCK, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_9990, image_space::clock() -> f64))
        .steps_of(0x0052_9990)
        .inputs(&[Input::Of(&[0x4120_0000, 0x7f80_0001])])
        .setup(|e, case| {
            step_world(e);
            e.mem.set_u32(CLOCK, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_ff40, image_space::instances_apply() -> u8))
        .steps_of(0x0086_ff40)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            step_world(e);
            e.mem.set_u8(APPLY_SWITCH, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
    // The clamp: below, inside and above the range, a NaN value and NaN bounds.
    Diff::new(entry!(0x0053_30e0, image_space::clamp(u32, u32, u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0xbf80_0000, 0x3f00_0000, 0x4000_0000, 0x7fc0_0000]),
            Input::Of(&[0, 0x7f80_0001]),
            Input::Of(&[0x3f80_0000, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            step_world(e);
            let at = e.mem.alloc(4);
            e.mem.set_u32(at, case.word(0));
            vec![at, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_21d0, image_space::scale_color(u32, f32) -> u32))
        .steps()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            step_world(e);
            let color = e.mem.alloc(0x10);
            for (k, v) in [0.3f32, -1.25, 5.0, 0.1].into_iter().enumerate() {
                e.mem.set_f32(color + 4 * k as u32, v);
            }
            vec![color, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    // A product below the float's normal range at main's precision: rounded to 24 bits, then to
    // the denormal grid (0x3f800001 times 0x00400002 stores 0x00400002; rounded once, 0x00400003).
    Diff::new(entry!(0x0053_21d0, image_space::scale_color(u32, f32) -> u32))
        .steps()
        .control_words(&[0x007f])
        .inputs(&[Input::Of(&[0x0040_0002, 0x0000_0003, 0x8040_0002])])
        .setup(|e, case| {
            step_world(e);
            let color = e.mem.alloc(0x10);
            let floats = [0x3f80_0001u32, 0x3f80_0003, 0x3fc0_0001, 0x3f00_0000];
            for (k, v) in floats.into_iter().enumerate() {
                e.mem.set_u32(color + 4 * k as u32, v);
            }
            vec![color, case.word(0)]
        })
        .run()
        .assert_same();
    // The modifier's expiry: untimed, not started, NaN start; a clock before, at and past the
    // length; at main's precision the elapsed time 2^24 + 0.5 rounds to the length.
    Diff::new(entry!(0x0053_16c0, image_space::modifier_is_expired(u32, f32) -> bool))
        .steps()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x40e0_0000, 0xc6a0_0000, 0x7fc0_0000, 0xbf00_0000]),
            Input::Of(&[0x4120_0000, 0x4130_0000, 0x4140_0000, 0x4b80_0000]),
            Input::Of(&[0x4080_0000, 0x4b80_0000]),
        ])
        .setup(|e, case| {
            step_world(e);
            let m = e.mem.alloc(0x40);
            e.mem.set_u8(m + 0x20, case.word(0) as u8);
            e.mem.set_u32(m + 0x24, case.word(3));
            e.mem.set_u32(CLOCK, case.word(2));
            vec![m, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_instance_expiry() {
    // A form instance: no modifier, an untimed or timed one, started long ago, lately, not yet.
    Diff::new(entry!(0x0052_97b0, image_space::form_instance_expired(u32) -> bool))
        .steps()
        .inputs(&[Input::Of(&[0x00, 0x40, 0xc0, 0xe0, 0xc4])])
        .setup(|e, case| {
            step_world(e);
            vec![instance(e, 0, case.word(0))]
        })
        .run()
        .assert_same();
    // A temporary: its duration 0.0, -0.0, NaN, below, at and above the elapsed time; the clock
    // 2^24 against the start -0.5 at both precisions.
    Diff::new(entry!(0x0052_a920, image_space::temp_instance_expired(u32) -> bool))
        .steps()
        .inputs(&[
            Input::Of(&[
                0,
                0x8000_0000,
                0x7fc0_0000,
                0x3f80_0000,
                0x4040_0000,
                0x4b80_0000,
            ]),
            Input::Of(&[0x40e0_0000, 0xbf00_0000]),
            Input::Of(&[0x4120_0000, 0x4b80_0000]),
        ])
        .setup(|e, case| {
            step_world(e);
            let i = instance(e, 1, 0);
            e.mem.set_u32(i + 0x1c, case.word(0));
            e.mem.set_u32(i + 0x14, case.word(1));
            e.mem.set_u32(CLOCK, case.word(2));
            vec![i]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_instance_apply() {
    // A form instance: strengthless (both), no modifier, a last modifier inside and past its
    // transition, not started yet, weather or with or without a target, the modifier's bytes.
    Diff::new(entry!(0x0052_97e0, image_space::form_instance_apply(u32)))
        .steps()
        .inputs(&[Input::Of(&[
            0x08,
            0x00,
            0x41,
            0x51,
            0x71,
            0x45,
            0xc1,
            0x42,
            0x40,
            0x5a,
            0x1c0 | 0x200,
            0x4c2,
            0x6c0,
        ])])
        .setup(|e, case| {
            step_world(e);
            manager(e, 1);
            vec![instance(e, 0, case.word(0))]
        })
        .run()
        .assert_same();
    // The strength of a strengthless form instance (only the last strength) still applies.
    Diff::new(entry!(0x0052_97e0, image_space::form_instance_apply(u32)))
        .steps()
        .inputs(&[Input::Of(&[0x7fc0_0000, 0xbf80_0000, 0])])
        .setup(|e, case| {
            step_world(e);
            manager(e, 2);
            let i = instance(e, 0, 0x41);
            e.mem.set_u32(i + 0xc, case.word(0));
            vec![i]
        })
        .run()
        .assert_same();
    let temporaries = [Input::Of(&[0x00, 0x02, 0x04, 0x08, 0x06, 0x0b])];
    Diff::new(entry!(0x0052_a060, image_space::dof_apply(u32)))
        .steps()
        .inputs(&temporaries)
        .setup(|e, case| {
            step_world(e);
            manager(e, 0);
            vec![instance(e, 1, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_a330, image_space::rb_apply(u32)))
        .steps()
        .inputs(&temporaries)
        .setup(|e, case| {
            step_world(e);
            manager(e, 1);
            vec![instance(e, 2, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_a670, image_space::drb_apply(u32)))
        .steps()
        .inputs(&temporaries)
        .setup(|e, case| {
            step_world(e);
            manager(e, 2);
            vec![instance(e, 3, case.word(0))]
        })
        .run()
        .assert_same();
}

/// A modifier's push: timed or not, its bytes, a target or none, the scale, the start.
fn modifier_pass(diff: Diff) -> Diff {
    diff.steps()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 7]),
            Input::Flag,
            Input::Of(&[0x3f00_0000, 0x4000_0000, 0x3dcc_cccd]),
            Input::Of(&[0x40e0_0000, 0x4110_0000, 0x4120_0000]),
        ])
        .setup(|e, case| {
            step_world(e);
            manager(e, 3);
            let m = modifier(e, case.word(0) != 0, case.word(1));
            let t = if case.word(2) != 0 { target(e) } else { 0 };
            vec![m, case.word(4), case.word(3), t]
        })
}

/// [`modifier_pass`] with the three words `00531d20` takes.
fn modifier_add_pass(diff: Diff) -> Diff {
    modifier_pass(diff).setup(|e, case| {
        step_world(e);
        manager(e, 3);
        let m = modifier(e, case.word(0) != 0, case.word(1));
        vec![m, case.word(4), case.word(3)]
    })
}

#[test]
fn game_update_modifier_values() {
    Diff::new(entry!(
        0x0053_1720,
        image_space::modifier_set_values(u32, f32, f32, u32)
    ))
    .pass(modifier_pass)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0053_1d20,
        image_space::modifier_add_values(u32, f32, f32)
    ))
    .pass(modifier_add_pass)
    .run()
    .assert_same();
}

/// The player's scene: the position request (bit 0), a menu (bit 1) without the Pipboy opening
/// (bit 2), the fly camera (bit 3), the player's 3D (bit 4), time frozen (bit 5); its cell (none,
/// interior, exterior holding the position, exterior not holding it, at the rounding's edge, an x
/// that is a signalling NaN); the
/// cell found at the position (none, in state 3, loaded, neither) and `TES`'s cell tests; the VATS
/// multiplier.
fn player_scene(e: &mut Engine, knobs: u32, place: u32, found: u32, vats: u32) -> u32 {
    step_world(e);
    let bit = |n: u32| knobs >> n & 1 != 0;
    e.mem.set_u32(KNOB_REQUEST, u32::from(bit(0)));
    e.mem.set_u8(IN_MENU, u8::from(bit(1)));
    e.mem.set_u32(KNOB_PIPBOY, u32::from(!bit(2)));
    e.mem.set_u32(KNOB_VATS, vats);
    let main = e.mem.alloc(0x40);
    e.mem.set_u8(main + 6, u8::from(bit(3)));
    e.mem.set_u8(main + 7, u8::from(bit(5)));
    let player = e.mem.alloc(0x600);
    e.mem.set_u32(player, PLAYER_VT);
    e.mem
        .set_u32(player + 0x78, if bit(4) { 0x0390_0000 } else { 0 });
    let (x, y) = match place {
        3 => (13000.0f32, -10000.0f32),
        4 => (12287.6, -8192.4),
        // An x that is a signalling NaN: the exe copies it through the x87 before 00461bc0.
        5 => (f32::from_bits(0x7f80_0001), -10000.0),
        _ => (9000.0, -10000.0),
    };
    e.mem.set_f32(player + 0x30, x);
    e.mem.set_f32(player + 0x34, y);
    e.mem.set_f32(player + 0x38, 55.0);
    if place != 0 {
        let cell = e.mem.alloc(0x80);
        e.mem.set_u8(cell + 0x24, u8::from(place == 1) | 0x10);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 2);
        e.mem.set_u32(data + 4, (-3i32) as u32);
        e.mem.set_u32(cell + 0x48, data);
        e.mem.set_u32(player + 0x40, cell);
    }
    e.mem.set_u32(PLAYER, player);
    let grid_cell = if found == 0 {
        0
    } else {
        let c = e.mem.alloc(0x80);
        e.mem.set_u8(c + 0x60, u8::from(found == 1));
        e.mem.set_u8(c + 0x26, if found == 2 { 6 } else { 4 });
        c
    };
    e.mem.set_u32(KNOB_GRID_CELL, grid_cell);
    let tes = e.mem.alloc(0x100);
    e.mem.set_u8(tes + 0x51, u8::from(found == 3));
    e.mem.set_u32(TES_OBJECT, tes);
    e.mem
        .set_u32(KNOB_ACCUMULATOR, if found == 3 { 0x03a0_0000 } else { 0 });
    main
}

#[test]
fn game_update_player() {
    Diff::new(entry!(0x0086_f940, frame::update_player(u32)))
        .steps()
        .ignore_calls(&[0x0055_0200])
        .inputs(&[
            Input::Of(&[0x10, 0x11, 0x02, 0x06, 0x18, 0x08, 0x00, 0x16, 0x30, 0x38]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x3f80_0000, 0x3eaa_aaab]),
        ])
        .setup(|e, case| {
            let main = player_scene(e, case.word(0), case.word(1), case.word(2), case.word(3));
            vec![main]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_frame_steps() {
    // The current grid cell's follow: a menu, the grid held, time frozen; `TES`'s cell tests, an
    // interior cell.
    Diff::new(entry!(0x0086_fbe0, frame::update_current_grid_cell(u32)))
        .steps()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let main = player_scene(e, 0x10, 2, 0, 0x3f80_0000);
            let k = case.word(0);
            e.mem.set_u8(IN_MENU, u8::from(k == 1));
            e.mem.set_u8(0x011d_8907, u8::from(k == 2));
            e.mem.set_u8(main + 7, u8::from(k == 3));
            let tes = e.mem.u32(TES_OBJECT);
            e.mem.set_u8(tes + 0x51, u8::from(k >= 4));
            e.mem.set_u8(tes + 0x52, u8::from(k == 6));
            e.mem.set_u32(tes + 0x34, u32::from(k == 5) * 0x0123_0000);
            vec![main]
        })
        .run()
        .assert_same();
    // The process lists' step: the interface flags, time frozen, one or several processors.
    Diff::new(entry!(0x0086_fc60, frame::update_process_lists(u32)))
        .steps()
        .inputs(&[
            Input::Of(&[0, 1, 3, 5, 7]),
            Input::Flag,
            Input::Of(&[1, 2, 0]),
        ])
        .setup(|e, case| {
            let main = player_scene(e, 0x10, 2, 0, 0x3f80_0000);
            let flags = case.word(0);
            for (k, at) in [0x011d_ea2bu32, 0x011d_ea2c, 0x011d_ea2d]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u8(at, (flags >> k & 1) as u8);
            }
            e.mem.set_u8(main + 7, case.word(1) as u8);
            e.mem.set_u32(0x011c_3ea4 + 4, case.word(2));
            vec![main]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_fd70, frame::menu_updates(u32)))
        .steps()
        .setup(|e, _| {
            step_world(e);
            vec![0x0300_0f00]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_fba0, frame::set_attaching(u8)))
        .steps()
        .inputs(&[Input::Of(&[0, 1, 0x1ff])])
        .setup(|e, case| {
            step_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_fbb0, frame::set_acoustic_space(u32)))
        .steps()
        .inputs(&[Input::Of(&[0, 0x0360_0000])])
        .setup(|e, case| {
            step_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_fbc0, frame::set_player_attaching(u32, u8)))
        .steps()
        .inputs(&[Input::Of(&[0, 1, 0x101])])
        .setup(|e, case| {
            step_world(e);
            let player = e.mem.alloc(0x600);
            vec![player, case.word(0)]
        })
        .run()
        .assert_same();
    // The parallel node update task: an entry with a node, an empty one.
    Diff::new(entry!(0x0087_cf50, frame::node_update_task(u32, u32)))
        .family(&game_update::GAME_UPDATE)
        .goes_by_address(STEP_OTHER)
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            step_world(e);
            let array = e.mem.alloc(0x10);
            let entries = e.mem.alloc(0xc);
            let node = e.mem.alloc(0x40);
            e.mem.set_u32(node, VT_NODE);
            e.mem.set_u32(entries, node);
            e.mem.set_u32(entries + 8, node);
            e.mem.set_u32(array, entries);
            vec![array, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d410, frame::update_data_new(u32, f32, u8, u8) -> u32))
        .steps()
        .inputs(&[
            Input::Of(&[0, 0x3f00_0000, 0x7f80_0001]),
            Input::Of(&[0, 1, 0x1ff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            step_world(e);
            let record = e.mem.alloc(0xc);
            e.mem.set_u32(record + 4, 0xffff_ffff);
            e.mem.set_u32(record + 8, 0xffff_ffff);
            vec![record, case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// A cell: interior (bit 0) or exterior with data (bit 1) at grid (2, -3), its other flag bits
/// set.
fn cell_reader_pass(diff: Diff) -> Diff {
    diff.steps()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xfe])])
        .setup(|e, case| {
            step_world(e);
            let cell = e.mem.alloc(0x80);
            e.mem.set_u8(cell + 0x24, (case.word(0) & 1) as u8 | 0x70);
            if case.word(0) & 2 != 0 {
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, 2);
                e.mem.set_u32(data + 4, (-3i32) as u32);
                e.mem.set_u32(cell + 0x48, data);
            }
            vec![cell]
        })
}

#[test]
fn game_update_cell_readers() {
    Diff::new(entry!(0x0042_5fd0, frame::cell_is_interior(u32) -> bool))
        .pass(cell_reader_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_45d0, frame::cell_exterior_data(u32) -> u32))
        .ignore_calls(&[0x0042_5fd0])
        .pass(cell_reader_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_4c30, frame::cell_grid_x(u32) -> i32))
        .ignore_calls(&[0x0042_5fd0, 0x0054_45d0])
        .pass(cell_reader_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_4c60, frame::cell_grid_y(u32) -> i32))
        .ignore_calls(&[0x0042_5fd0, 0x0054_45d0])
        .pass(cell_reader_pass)
        .run()
        .assert_same();
    // The point test: inside, past the cell, at the rounding's edge (12287.6 rounds to the next
    // cell), on a cell border, a NaN.
    Diff::new(entry!(0x0055_0200, frame::cell_holds_point(u32, u32) -> bool))
        .steps()
        .ignore_calls(&[
            0x0042_5fd0,
            0x0054_45d0,
            0x0054_4c30,
            0x0054_4c60,
            0x0040_6d90,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[
                0x460c_a000,
                0x464b_2000,
                0x463f_fe66,
                0x4600_0000,
                0x7fc0_0000,
            ]),
            Input::Of(&[0xc61c_4000, 0xc600_0000, 0xc5ff_fccd]),
        ])
        .setup(|e, case| {
            step_world(e);
            let cell = e.mem.alloc(0x80);
            e.mem.set_u8(cell + 0x24, u8::from(case.word(0) == 1));
            if case.word(0) != 2 {
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, 2);
                e.mem.set_u32(data + 4, (-3i32) as u32);
                e.mem.set_u32(cell + 0x48, data);
            }
            let point = e.mem.alloc(0xc);
            e.mem.set_u32(point, case.word(1));
            e.mem.set_u32(point + 4, case.word(2));
            vec![cell, point]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1530, frame::tes_running_cell_tests(u32) -> bool))
        .steps()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
        .setup(|e, case| {
            step_world(e);
            let tes = e.mem.alloc(0x100);
            e.mem.set_u8(tes + 0x51, (case.word(0) & 1) as u8);
            e.mem.set_u8(tes + 0x52, (case.word(0) >> 1 & 0x7f) as u8);
            e.mem.set_u8(tes + 0x50, (case.word(0) >> 8) as u8);
            vec![tes]
        })
        .run()
        .assert_same();
}
