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
use engine_core::extend::controls_alt;
use engine_core::prelude::*;
use engine_core::real_threads::registered_behind_lock;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::game_update::{
    self, aim, cell_frame, cells, changes, controls, frame, grid_array, grid_cell_array,
    image_space, player, player_steps, readers, script_blocks, scripts,
};
use engine_typed::magic;

/// The forms and scene families' functions these tests reach through `typed_call!`: their own tests
/// run them, so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0045_6610, 0x0046_1130, 0x0046_ffb0];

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
    // The audio manager (`00453a70`, this family's: it reads the word).
    e.mem.set_u32(0x011f_6d98, 0x0310_0000);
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
    slots!(
        e, 0x18, 0x48, 0x4c, 0xa8, 0xc0, 0xc4, 0xfc, 0x100, 0x140, 0x1d0, 0x1e0, 0x1f4, 0x21c,
        0x22c
    );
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
        .goes_by_address(CF_OTHER)
        .ignore_calls(CF_IN_PLACE)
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
            let (g, cs) = cells_scene(e, case.word(0), case.word(1));
            // The cells' update (`00551890`, run in full) reads the base form's type of every
            // animated reference whose node it may update, as the exe does: the baseless one gets
            // a plain base here.
            for c in cs.into_iter().filter(|&c| c != 0) {
                let data = e.mem.u32(c + 0xc4);
                let mut node = if data == 0 { 0 } else { e.mem.u32(data + 0xc) };
                while node != 0 {
                    let r = e.mem.u32(node + 4);
                    if r != 0 && e.mem.u32(r + 0x20) == 0 {
                        let base = form(e, 0x30);
                        e.mem.set_u32(r + 0x20, base);
                    }
                    node = e.mem.u32(node);
                }
            }
            e.mem.set_u8(0x011c_642c, case.word(2) as u8);
            // The cells' update asks whether it runs on a special thread (`008c7aa0`): no.
            e.register(0x008c_7aa0, |_, _| ret(0));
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
    assert_eq!(funcs.len(), 293);
    let mut addrs: Vec<u32> = funcs.iter().map(|(a, _)| *a).collect();
    addrs.sort_unstable();
    addrs.dedup();
    assert_eq!(addrs.len(), 293);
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

/// The cell references family's world space getter (`0054ddd0`), which the player's update, its
/// last good position and border check and the cell's 3D update ask: its translation runs on the
/// cells' interior bit and world space (+0xc0). Naming that family would forbid the shared worlds'
/// doubles at its other members (`008d0360`, `0055d310`, `00a59d30`, `00b5d9f0`); its own tests run
/// the getter.
const CELL_WORLD_SPACE: &[u32] = &[0x0054_ddd0];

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
            .goes_by_address(CELL_WORLD_SPACE)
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
/// that is a signalling NaN); the cell found at the position (none, in state 3, loaded, neither)
/// and `TES`'s cell tests; the VATS multiplier.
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
        let cell = e.mem.alloc(0xc4);
        e.mem.set_u8(cell + 0x24, u8::from(place == 1) | 0x10);
        // The world space (`0054ddd0` answers it for an exterior cell).
        e.mem.set_u32(cell + 0xc0, 0x0350_0000);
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

// ---- Batch 3: the player's update (`0093e860`), its auto aim (`00964260`), the controls' state
// ---- and the small readers they ask every frame.

/// The player world's page: the case's seed the stand-ins answer from, the universal objects, the
/// vtable of slot stand-ins, the player, its cell and references, the controls, `Main`, `TES`, the
/// world root and the platform swap's object.
const PW: u32 = 0x0302_0000;
const PW_SEED: u32 = PW;
/// [`activation_world`]'s words: the state slot 0x214 answers, whether the player is under control
/// (`0093a740`), the class (`008a7570`), and how often the activation set the info for no
/// reference (`007062e0`).
const PW_STATE: u32 = PW + 4;
const PW_CONTROLLED: u32 = PW + 8;
const PW_CLASS: u32 = PW + 0xc;
const PW_INFO_CALLS: u32 = PW + 0x10;
/// Which stand-ins a run reached (one byte a tag's hash), for the reach test.
const PW_SEEN: u32 = PW + 0x100;
/// The universal object: vtable [`PW_VT`], every other word [`UNI2`]; and `UNI2`: the vtable, every
/// other word 0. A pointer the stand-ins answer is `UNI`, so two dereferences stay mapped.
const UNI: u32 = PW + 0x2000;
const UNI2: u32 = PW + 0x4000;
const PW_VT: u32 = PW + 0x6000;
const PW_SLOT_FN: u32 = 0x00ff_8000;
const PW_PLAYER: u32 = PW + 0x7000;
const PW_CELL: u32 = PW + 0x8000;
const PW_REFS: u32 = PW + 0x8400;
const PW_CONTROLS: u32 = PW + 0x9000;
const PW_MAIN: u32 = PW + 0xb000;
const PW_TES: u32 = PW + 0xb400;
const PW_HOLDER: u32 = PW + 0xb800;
const PW_SCREEN: u32 = PW + 0xbc00;
const PW_SIZE: u32 = 0xc000;
const PW_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_5000,
    0x0101_6000,
    0x0101_7000,
    0x0101_8000,
    0x0101_a000,
    0x0101_e000,
    0x0101_f000,
    0x0102_0000,
    0x0102_1000,
    0x0102_3000,
    0x0102_4000,
    0x0102_e000,
    0x0103_0000,
    0x0105_3000,
    0x0106_6000,
    0x0106_d000,
    0x0107_1000,
    0x0107_7000,
    0x0107_d000,
    0x0108_4000,
    0x0108_a000,
    0x0108_b000,
    0x0118_3000,
    0x0118_4000,
    0x0118_6000,
    0x011a_2000,
    0x011a_3000,
    0x011a_5000,
    0x011c_3000,
    0x011c_a000,
    0x011c_c000,
    0x011c_d000,
    0x011c_e000,
    0x011d_0000,
    0x011d_2000,
    0x011d_3000,
    0x011d_4000,
    0x011d_8000,
    0x011d_e000,
    0x011e_0000,
    0x011f_2000,
    0x011f_3000,
    0x011f_4000,
    0x011f_6000,
    0x0120_2000,
];

/// The one-instruction readers the batch's typed code does in place (and the batch 2 steps', for
/// the image-space update the player's update can reach).
const PW_IN_PLACE: &[u32] = &[
    0x00c6_fd20,
    0x00c6_fd40,
    0x00c6_fd60,
    0x0062_1270,
    0x007f_df30,
    0x0084_e3a0,
    0x007a_f430,
    0x0040_3e20,
    0x0040_8d60,
    0x0040_3df0,
    0x0043_d4d0,
    0x0045_3a70,
    0x0087_7720,
    0x0045_c670,
    0x008d_6f30,
    0x0043_6aa0,
    0x005d_43c0,
    0x0096_04f0,
    0x0040_1170,
    0x0084_d030,
    0x004e_af60,
    0x005a_03d0,
    0x005a_1e50,
    0x0057_21e0,
    0x004d_1360,
    0x0045_6c70,
    0x0052_5430,
    0x0052_4b60,
    0x0064_50c0,
    0x0050_d4a0,
    0x004a_d030,
    0x004b_9930,
    0x004b_7210,
    0x006a_9540,
    0x004f_8960,
    0x005a_2030,
    0x0088_b030,
    0x0096_11e0,
    0x0066_29f0,
    0x0044_ddc0,
    0x008d_8520,
    0x0055_9450,
    0x0068_15c0,
    0x0072_6070,
    0x0082_56d0,
    0x004e_3270,
    0x0052_9990,
    0x0086_ff40,
    0x0043_b5d0,
    0x004f_d3e0,
    0x005f_36f0,
];

/// The other families' functions the batch's typed calls reach: by address here, standing in (the
/// leaf family's point and bound and the C runtime's `_ftol2_sse` run their translations).
const PW_OTHER: &[u32] = &[
    // The reference's scale, the cell references'.
    0x0056_7400,
    // Whether an effect on the player harms its health.
    0x0082_2e00,
    // The player's steps' (batch 4).
    0x0093_06d0,
    0x008b_70d0,
    0x0043_fcd0,
    0x004a_e750,
    0x0065_8930,
    0x0087_7a30,
    0x0044_0d80,
    0x0044_1110,
    0x0041_81e0,
    0x0047_d3b0,
    0x0048_3710,
    0x0062_c430,
    0x0049_3bd0,
    0x0043_6aa0,
    0x0040_8840,
    0x0043_9180,
    0x0043_9ef0,
    0x0043_9e90,
    0x0045_7990,
    0x004a_7290,
    0x0058_9850,
    0x0063_c8a0,
    0x004a_0c10,
    0x0045_2dc0,
    0x0096_8670,
    0x004b_4500,
    0x0043_f8d0,
    0x0045_bb20,
    0x008c_71b0,
    0x0045_bb80,
    0x0045_0b80,
    0x0045_bc00,
    0x0048_39c0,
    0x0070_2360,
    0x0070_3350,
    0x0070_38a0,
    0x0070_50d0,
    0x0070_54f0,
    0x0070_5640,
    0x0070_5a00,
    0x0070_62e0,
    0x0070_9bc0,
    0x0070_9c40,
    0x0088_46e0,
    0x0088_6360,
    0x0096_e570,
    0x00b5_d9f0,
    0x0041_8940,
    0x0041_8a40,
    0x0041_a090,
    0x0041_cd70,
    0x0041_cda0,
    0x0043_01b0,
    0x0043_09e0,
    0x0040_4010,
    0x00ec_62c0,
    0x0041_6870,
    0x0043_d450,
    // The image-space update's (batch 2).
    0x00b4_f5c0,
    0x006a_7ad0,
    0x0041_4430,
    0x00ec_44d0,
    0x00ec_61c0,
    0x00a3_c6d0,
    0x0045_cec0,
    0x0070_27e0,
    0x0070_2810,
    0x0070_2840,
    0x0043_d450,
];

/// What a stand-in answers: nothing (Z), a flag (B), a rare flag (R, one case in eight), a small
/// integer or the universal object (I), a count 0 to 3 (C), a state 0 to 10 (S), any word (W), the
/// universal object (P), it or 0 (N), a float (F, in `ST0` and as the word), its first or second
/// word (T, O: a maths function's `this` or its out point), the word the case put at an address
/// (At: [`activation_world`]'s state, control and class), 1 (One).
#[derive(Clone, Copy)]
enum K {
    One,
    Z,
    B,
    R,
    I,
    C,
    S,
    W,
    P,
    N,
    F,
    T,
    O,
    At(u32),
}

const PW_INTS: &[u32] = &[
    0,
    1,
    2,
    3,
    4,
    5,
    6,
    7,
    8,
    9,
    0xa,
    0xb,
    0xc,
    0xc5,
    0xffff_ffff,
    UNI,
];
/// The floats the stand-ins answer and the player's fields and globals hold: ordinary values, and a
/// quiet NaN, a signalling NaN, both infinities and a denormal, so the float compares meet them.
/// A function, not a `const`: `f32::from_bits` is `const` only from Rust 1.83, past the MSRV.
fn pw_floats() -> [f32; 12] {
    [
        0.0,
        0.5,
        -1.0,
        2.0,
        100.0,
        -0.25,
        1.0,
        f32::NAN,
        f32::from_bits(0x7f80_0001),
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
    ]
}

fn mix(x: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^ (h >> 13)
}

/// A stand-in's answer: its words folded into the hash, the tag marked seen, the answer of its kind
/// from the case's seed and its tag (the same for every call in one run).
fn pw_answer(e: &mut Engine, a: &[u32], tag: u32, k: K) -> Ret {
    let words: Vec<u32> = a.iter().take(6).copied().collect();
    fold(e, HASH, tag, &words);
    e.mem.set_u8(PW_SEEN + (mix(tag) & 0xfff), 1);
    let r = mix(e.mem.u32(PW_SEED) ^ tag);
    let floats = pw_floats();
    let float = floats[(r >> 8) as usize % floats.len()];
    let eax = match k {
        K::Z => 0,
        K::One => 1,
        K::B => r & 1,
        K::R => u32::from(r & 7 == 0),
        K::I => PW_INTS[r as usize % PW_INTS.len()],
        K::C => r % 4,
        K::S => r % 11,
        K::W => r,
        K::P => UNI,
        K::N => {
            if r & 1 != 0 {
                UNI
            } else {
                0
            }
        }
        K::F => float.to_bits(),
        K::T => a[0],
        K::O => a[1],
        K::At(at) => e.mem.u32(at),
    };
    Ret {
        eax,
        st0: f64::from(float),
        ..Ret::default()
    }
}

macro_rules! pw_standins {
    ($e:expr, $($addr:literal $k:ident),* $(,)?) => {
        $( $e.register($addr, |e, a| pw_answer(e, a, $addr, K::$k)); )*
    };
}

macro_rules! pw_slots {
    ($e:expr, $($s:literal $k:ident),* $(,)?) => {
        $(
            $e.register(PW_SLOT_FN + $s, |e, a| pw_answer(e, a, 0x5000_0000 | $s, K::$k));
            $e.mem.set_u32(PW_VT + $s, PW_SLOT_FN + $s);
        )*
    };
}

/// Whether a run reached the stand-in with `tag`.
fn pw_seen(e: &Engine, tag: u32) -> bool {
    e.mem.u8(PW_SEEN + (mix(tag) & 0xfff)) != 0
}

/// The player's world for `seed`: batch 2's steps (the image-space manager included, for the quick
/// menu's image-space update), the universal objects, every callee and slot standing in, the
/// player's fields, its cell with two references, the controls, the globals and the settings.
/// Answers the player.
fn player_world(e: &mut Engine, seed: u32) -> u32 {
    step_world(e);
    manager(e, 0);
    instances(e, &[]);
    for page in PW_PAGES {
        e.map(*page, 0x1000);
    }
    e.map(PW, PW_SIZE);
    e.mem.set_u32(PW_SEED, seed);
    // A node's word +0x18 (`009611e0`, done in place by the auto aim): the real read, over the
    // scripts' world's stand-in.
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    let r = |n: u32| mix(seed.wrapping_mul(0x0100_0193) ^ n);
    let floats = pw_floats();
    let pick = |n: u32| floats[r(n) as usize % floats.len()];
    for k in 1..0x800u32 {
        e.mem.set_u32(UNI + 4 * k, UNI2);
    }
    e.mem.set_u32(UNI, PW_VT);
    e.mem.set_u32(UNI2, PW_VT);
    pw_slots!(
        e, 8 I, 0xc I, 0x14 Z, 0x18 Z, 0xb4 Z, 0xd4 Z, 0x100 B, 0x104 Z, 0x114 Z, 0x124 Z,
        0x148 N, 0x14c N, 0x180 I, 0x1d0 N, 0x1dc P, 0x1e0 Z, 0x1e4 I, 0x1f4 P, 0x20c I,
         0x214 S, 0x224 B, 0x228 B, 0x22c R, 0x230 B, 0x234 B, 0x254 Z, 0x27c I, 0x2a0 Z,
        0x2a8 Z, 0x2b0 B, 0x2b4 F, 0x2b8 B, 0x2bc F, 0x2c8 Z, 0x2e8 B, 0x310 Z, 0x340 Z,
        0x358 B, 0x3e4 I, 0x3f8 B, 0x40c I, 0x41c Z, 0x434 Z, 0x444 F, 0x448 B, 0x454 B,
        0x464 Z, 0x474 B, 0x47c Z, 0x4a4 Z, 0x4bc I, 0x4c8 I, 0x500 Z, 0x610 I, 0x618 I,
        0x61c Z, 0x658 Z, 0x65c F, 0x6b8 I, 0x6dc B, 0x708 Z, 0x764 F,
    );
    pw_standins!(
        e,
        0x0040_4010 F, 0x0040_4eb0 Z, 0x0040_4ee0 Z, 0x0040_8840 F, 0x0041_81e0 P, 0x0041_8900 Z,
        0x0041_8940 I, 0x0041_8a40 I, 0x0041_a090 Z, 0x0041_a250 Z, 0x0041_cd70 I, 0x0041_cda0 Z,
        0x0043_01b0 I, 0x0043_09e0 I, 0x0043_7bd0 B, 0x0043_7bf0 B, 0x0043_9180 T, 0x0043_9e90 O,
        0x0043_9ef0 O, 0x0043_9f50 Z, 0x0043_f8d0 O, 0x0044_6b50 Z, 0x0044_7950 B, 0x0045_0b80 I,
        0x0045_2dc0 T, 0x0045_78c0 Z, 0x0045_7990 F, 0x0045_81e0 Z, 0x0045_8420 N, 0x0045_8b20 I,
        0x0045_bb20 O, 0x0045_bb80 P, 0x0045_bc00 P, 0x0046_1130 P, 0x0046_4e10 I, 0x0046_ffb0 Z,
        0x0047_4a80 B, 0x0048_1610 Z, 0x0048_1680 Z, 0x0048_18e0 Z, 0x0048_21a0 Z, 0x0048_3710 Z,
        0x0048_39c0 I, 0x0048_3a00 I, 0x0048_f7f0 I, 0x0049_1040 I, 0x0049_74a0 Z, 0x0049_85f0 B,
        0x0049_94f0 Z, 0x004a_0c10 Z, 0x004a_0c90 Z, 0x004a_39f0 Z, 0x004a_3a20 I, 0x004a_3c20 Z,
        0x004a_3da0 Z, 0x004a_3eb0 Z, 0x004a_3f70 Z, 0x004a_4040 B, 0x004a_7290 F, 0x004b_3ab0 F,
        0x004b_3ae0 T, 0x004b_4500 O, 0x004b_da70 B, 0x004c_0c90 Z, 0x004e_44b0 F, 0x004f_e160 I,
        0x0050_8070 F, 0x0050_98e0 B, 0x0051_1840 I, 0x0051_9020 Z, 0x0052_4ac0 Z, 0x0052_5980 I,
        0x0052_99a0 Z, 0x0052_9c90 Z, 0x0054_44c0 B, 0x0054_74b0 I, 0x0054_a070 Z, 0x0055_5c20 Z,
        0x0056_10f0 Z, 0x0056_15d0 Z, 0x0056_20e0 Z, 0x0056_8680 B, 0x0056_9160 I, 0x0056_f930 P,
        0x0057_1760 Z, 0x0057_3170 B, 0x0057_5d10 B, 0x0057_b460 B, 0x0058_9850 F, 0x0059_5f50 F,
        0x0059_5fc0 F, 0x0059_ce80 Z, 0x0059_ceb0 Z, 0x0059_cee0 Z, 0x005b_e5c0 C, 0x005c_0880 I,
        0x005c_7870 B, 0x005d_2860 I, 0x005d_f510 Z, 0x005d_f560 Z, 0x005d_f5b0 P, 0x005e_2a70 N,
        0x005e_50f0 I, 0x005e_5190 B, 0x005e_58f0 Z, 0x005f_2420 I, 0x005f_2670 B, 0x005f_4db0 B,
        0x0061_55f0 Z, 0x0062_a190 Z, 0x0063_c8a0 T, 0x0063_f790 Z, 0x0066_b0d0 Z, 0x0068_a7d0 Z,
        0x0069_3ef0 Z, 0x006e_cd40 Z, 0x0070_2360 B, 0x0070_3350 N, 0x0070_38a0 I, 0x0070_3e80 Z,
        0x0070_50d0 B, 0x0070_52f0 Z, 0x0070_54f0 Z, 0x0070_5640 Z, 0x0070_5a00 B, 0x0070_62e0 B,
        0x0070_9430 F, 0x0070_9bc0 B, 0x0070_9be0 B, 0x0070_9c40 Z, 0x0070_c3b0 F, 0x0071_6440 F,
        0x0071_7a40 I, 0x0071_7e50 I, 0x0077_1700 Z, 0x0077_2d10 Z, 0x0077_8930 I, 0x0079_2760 F,
        0x007a_a720 B, 0x007b_8f10 I, 0x007d_0a70 Z, 0x007f_3b40 Z, 0x007f_52c0 B, 0x0080_fb00 Z,
        0x0082_2e00 B, 0x0082_ec10 I, 0x0085_09a0 Z, 0x0085_09f0 B, 0x0085_1230 B, 0x0085_12f0 B,
        0x0087_ce50 F, 0x0088_43a0 B, 0x0088_46e0 W, 0x0088_49c0 B, 0x0088_4f80 Z, 0x0088_5520 B,
        0x0088_6360 Z, 0x0088_8960 B, 0x0088_b880 B, 0x0088_c830 Z, 0x0088_d640 Z,
        0x0089_4900 B, 0x0089_4cc0 Z, 0x0089_4d60 B, 0x0089_4f90 Z, 0x0089_50f0 Z, 0x0089_5110 Z,
        0x0089_f4e0 I, 0x008a_0b10 F, 0x008a_16d0 B, 0x008a_1710 N, 0x008a_6840 Z, 0x008a_6970 B,
        0x008a_73e0 Z, 0x008a_7570 I, 0x008a_dcb0 N, 0x008b_3ef0 I, 0x008b_a600 Z, 0x008b_b650 Z,
        0x008b_bc10 B, 0x008b_bdb0 Z, 0x008b_c240 Z, 0x008c_3c40 Z, 0x008c_71b0 T, 0x008c_e390 I,
        0x008c_fbc0 N, 0x008d_3550 Z, 0x008d_51f0 B, 0x008d_5210 Z, 0x008f_ec10 R, 0x0092_2650 Z,
        0x0093_06d0 N, 0x0093_1850 I, 0x0093_1d70 F, 0x0093_1ed0 Z, 0x0093_a5d0 B, 0x0093_a5f0 Z,
        0x0093_a640 B, 0x0093_a6f0 Z, 0x0093_a740 R, 0x0093_dd80 Z, 0x0093_df50 Z, 0x0093_e750 Z,
        0x0093_e770 Z, 0x0093_e840 Z, 0x0094_4270 B, 0x0094_42c0 B, 0x0094_42e0 Z,
        0x0094_4300 F, 0x0094_4340 B, 0x0094_4360 B, 0x0094_4380 Z,
        0x0094_43c0 B, 0x0094_43f0 F, 0x0094_4400 B, 0x0094_4460 I, 0x0094_44a0 B,
        0x0094_45b0 B, 0x0094_62c0 Z, 0x0094_81d0 Z, 0x0094_8310 B,
        0x0094_ae40 Z, 0x0094_dbe0 Z, 0x0094_df80 Z, 0x0095_0090 B, 0x0095_00a0 Z,
        0x0095_0340 Z, 0x0095_1a10 Z, 0x0095_3c50 B,
        0x0095_3c80 B, 0x0095_de30 Z, 0x0095_f6a0 Z, 0x0095_f6c0 Z,
        0x0096_13c0 B, 0x0096_2190 Z,
        0x0096_3eb0 Z, 0x0096_4100 I, 0x0096_50a0 Z, 0x0096_5270 Z, 0x0096_6a20 F,
        0x0096_7090 N, 0x0096_73d0 Z, 0x0096_7ae0 B,
        0x0096_7da0 I, 0x0096_8670 N, 0x0096_9c30 Z, 0x0096_a2d0 Z, 0x0096_e570 Z, 0x0097_3de0 Z,
        0x0097_4af0 Z, 0x0097_64a0 B, 0x009a_9350 F, 0x009a_b9a0 Z, 0x009b_b080 Z, 0x009c_71c0 N,
        0x009c_8950 Z, 0x009c_a1f0 Z, 0x009e_a360 Z, 0x00a2_34c0 B, 0x00a2_35f0 I,
        0x00a7_05f0 Z, 0x00a7_1080 Z, 0x00aa_4db0 Z, 0x00ad_73b0 I, 0x00ad_7480 I, 0x00ad_7550 I,
        0x00ad_7c80 F, 0x00ad_7da0 Z, 0x00ad_7ec0 Z, 0x00ad_8830 Z, 0x00ad_88f0 Z, 0x00ad_8930 B,
        0x00ad_8ce0 B, 0x00ad_8da0 Z, 0x00b5_d9f0 Z, 0x00c3_dfa0 Z, 0x00c6_6230 Z, 0x00ca_1410 Z,
        0x00ec_43fb N, 0x00ec_7d40 I, 0x00fd_f060 I,
    );
    // Batch 4: what the player's steps reach by address, and the slots they ask.
    pw_standins!(
        e,
        0x0040_1030 Z, 0x0090_5330 Z, 0x004b_5a20 N, 0x0081_0660 N, 0x0096_2950 B, 0x0045_0f90 Z,
        0x00c6_a0b0 Z, 0x00c6_a350 Z, 0x00c6_a270 Z, 0x004f_7030 Z, 0x004f_8360 R, 0x0057_5d70 N,
        0x0058_6260 B, 0x005a_4320 B, 0x0098_69a0 Z, 0x0099_31c0 C, 0x0050_4e60 I,
        0x0048_cee0 B, 0x0045_6610 B, 0x0095_26b0 R, 0x008a_0c20 F, 0x0094_c3d0 F, 0x009c_8cc0 F,
        0x009c_8d60 F, 0x0049_1180 Z, 0x005f_2630 B, 0x0089_7910 C, 0x0049_39d0 Z, 0x0057_9670 R,
        0x008b_cdf0 B, 0x0088_8970 Z, 0x0056_7400 F, 0x0049_4390 Z, 0x0057_5b70 Z, 0x0062_c430 Z,
        0x0049_3bd0 Z, 0x0047_d3b0 C,
    );
    // The process's animation (slot 0x1b8, behind the actor's `008b70d0`).
    pw_slots!(e, 0 I, 0x178 Z, 0x494 Z, 0x4cc Z, 0x740 Z, 0x1b8 P);
    // The list's remove (`00905330`): the node holding the item drops out (the head takes its
    // successor's words, or empties), so the action list's walks end as the exe's do.
    e.register(0x0090_5330, |e, a| {
        let item = e.mem.u32(a[1]);
        let (mut previous, mut node) = (0u32, a[0]);
        for _ in 0..64 {
            if node == 0 {
                break;
            }
            let next = e.mem.u32(node + 4);
            if e.mem.u32(node) == item {
                if previous != 0 {
                    e.mem.set_u32(previous + 4, next);
                } else if next != 0 {
                    let (moved, after) = (e.mem.u32(next), e.mem.u32(next + 4));
                    e.mem.set_u32(node, moved);
                    e.mem.set_u32(node + 4, after);
                } else {
                    e.mem.set_u32(node, 0);
                }
                break;
            }
            previous = node;
            node = next;
        }
        pw_answer(e, a, 0x0090_5330, K::Z)
    });
    // The player: every word the universal object, then its fields from the seed.
    let p = PW_PLAYER;
    for k in 0..0x400u32 {
        e.mem.set_u32(p + 4 * k, UNI);
    }
    e.mem.set_u32(p, PW_VT);
    e.mem.set_u32(p + 0xa4, PW_VT);
    for (n, field) in [
        0x154u32, 0x22c, 0x234, 0x640, 0x660, 0x664, 0x668, 0x684, 0x6e0, 0xd50, 0xd6c, 0xd70,
        0xe18, 0xe1c, 0xe24, 0xe30,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_f32(p + field, pick(0x100 + n as u32));
    }
    for (n, field) in [
        0x205u32, 0x648, 0x649, 0x64a, 0x64b, 0x64c, 0x64d, 0x64e, 0x64f, 0x651, 0x652, 0x66c,
        0x681, 0x79a, 0x79d, 0x7c4, 0xd40, 0xe08, 0xe20, 0xe21, 0xe2d, 0xe2e, 0x658, 0x14d,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u8(p + field, (r(0x200 + n as u32) & 1) as u8);
    }
    e.mem.set_u8(p + 0x680, (r(0x300) & r(0x301) & 0x7f) as u8);
    e.mem.set_u32(p + 0x63c, r(0x302) % 4);
    e.mem.set_u32(p + 0x7c0, r(0x303) % 3);
    e.mem.set_u32(p + 0x7bc, r(0x304) % 2);
    e.mem.set_u32(p + 0x108, r(0x305) % 3);
    for (n, field) in [0x1f0u32, 0xe0c, 0x1a0, 0x7b4].into_iter().enumerate() {
        let v = if r(0x310 + n as u32) & 1 != 0 { UNI } else { 0 };
        e.mem.set_u32(p + field, v);
    }
    // No action list (+0x60c, `00963bf0`) and no dropped references (the list at +0x84c,
    // `00962350`): the steps' world gives them.
    e.mem.set_u32(p + 0x60c, 0);
    e.mem.set_u32(p + 0x84c, 0);
    e.mem.set_u32(p + 0x850, 0);
    // A forced activation (the word +0x688 `00944320` reads) in one world in eight.
    let forced = if r(0x330) & 7 == 0 { UNI } else { 0 };
    e.mem.set_u32(p + 0x688, forced);
    // A beam only with a weapon (slot 0x148 answers one): the exe reads the weapon's ammunition
    // per shot for it.
    if mix(seed ^ 0x5000_0148) & 1 == 0 {
        e.mem.set_u32(p + 0x1a0, 0);
    }
    e.mem.set_f32(p + 0x30, 9000.0);
    e.mem.set_f32(p + 0x34, -10000.0);
    e.mem.set_f32(p + 0x38, 55.0);
    // Its cell: interior or not, two references on its list (a door of type 0x3a and another).
    e.mem.set_u32(p + 0x40, PW_CELL);
    e.mem.set_u8(PW_CELL + 0x24, (r(0x320) & 1) as u8);
    // An exterior cell's world space (`0054ddd0`): the universal object or none.
    e.mem
        .set_u32(PW_CELL + 0xc0, if r(0x321) & 1 != 0 { UNI } else { 0 });
    let (first, second) = (PW_REFS, PW_REFS + 0x100);
    e.mem.set_u32(PW_CELL + 0xac, first);
    e.mem.set_u32(PW_CELL + 0xb0, PW_REFS + 0x200);
    e.mem.set_u32(PW_REFS + 0x200, second);
    for (reference, kind) in [(first, 0x3au8), (second, (r(0x321) % 3) as u8 + 0x39)] {
        e.mem.set_u32(reference, PW_VT);
        e.mem.set_u8(reference + 4, kind);
        e.mem.set_u32(reference + 0x20, UNI);
    }
    // The controls: keys and buttons down now and before, the bindings, a joystick.
    let c = PW_CONTROLS;
    for k in 0..0x200u32 {
        e.mem.set_u8(c + 0x18f8 + k, (r(0x1000 + k) & 0x80) as u8);
    }
    for k in 0..0x28u32 {
        e.mem.set_u8(c + 0x1b30 + k, (r(0x1400 + k) & 0x80) as u8);
    }
    for k in 0..0x54u32 {
        let v = r(0x1500 + k);
        let key = if v & 3 == 0 {
            0xff
        } else {
            ((v >> 2) % 0x28) as u8
        };
        e.mem.set_u8(c + 0x1b94 + k, key);
    }
    for k in 0..0x1cu32 {
        e.mem.set_u8(c + 0x1be8 + k, (r(0x1600 + k) % 0x1d) as u8);
    }
    e.mem.set_u32(c + 0x18f4, 1);
    e.mem.set_u16(c + 0x1b92, (r(0x1700) & 8) as u16);
    // The globals.
    e.mem.set_u32(0x011d_ea3c, p);
    e.mem.set_u32(0x011d_ea0c, PW_MAIN);
    e.mem.set_u32(PW_TES + 0x68, UNI);
    e.mem.set_u32(0x011d_ea10, PW_TES);
    e.mem.set_u32(0x011c_3f2c, UNI);
    e.mem.set_u32(0x011f_35cc, c);
    e.mem.set_u32(PW_HOLDER + 0xac, UNI);
    e.mem.set_u32(0x011d_eb7c, PW_HOLDER);
    e.mem.set_u32(0x011d_8a80, PW_SCREEN);
    e.mem.set_u32(PW_SCREEN + 0x18, 300);
    e.mem.set_u8(0x011d_8a84, (r(0x400) & 1) as u8);
    e.mem.set_u8(0x011d_8c4c + 4, (r(0x401) & 1) as u8);
    e.mem.set_u8(0x011f_35c8, (r(0x402) & 1) as u8);
    for k in 0..0x14u32 {
        e.mem.set_u8(0x011f_35ac + k, r(0x410 + k) as u8);
    }
    e.mem
        .set_u32(0x011f_2250 + 8, [0, 2, 4, 0][(r(0x403) % 4) as usize]);
    e.mem
        .set_u32(0x011f_21cc, if r(0x404) & 1 != 0 { UNI } else { 0 });
    for (n, flag) in [
        0x011e_07b8u32,
        0x011e_07b9,
        0x011e_07c1,
        0x011e_0780,
        0x011e_0bc1,
        0x011e_07c0,
        0x011a_3b31,
        0x011e_07aa,
        0x011e_0bc0,
        0x011f_21d0,
        0x011f_21d1,
        0x011c_3c0d,
        0x011e_0b64 + 4,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u8(flag, (r(0x500 + n as u32) & 1) as u8);
    }
    for (n, word) in [0x011e_0788u32, 0x011e_07ec].into_iter().enumerate() {
        let v = if r(0x520 + n as u32) & 1 != 0 { UNI } else { 0 };
        e.mem.set_u32(word, v);
    }
    e.mem.set_u32(0x011e_0bb4, r(0x530) % 0x18);
    e.mem
        .set_u32(0x011e_0bb0, if r(0x531) & 1 != 0 { PW_CELL } else { 0 });
    e.mem.set_u32(0x011e_0bc8, r(0x532) & 1);
    e.mem.set_u32(0x011e_0ba8, r(0x533) % 3);
    e.mem.set_u8(0x011e_09e0 + 4, (r(0x534) & 1) as u8);
    for (n, float) in [
        0x011e_07e8u32,
        0x011e_0798,
        0x011a_3b34,
        0x011a_3b3c,
        0x011a_3b40,
        0x011e_07c8,
        0x011e_07c4,
        0x011e_0b58,
        0x011e_0b5c,
        0x011e_0b60,
        0x011e_0bbc,
        0x011e_0bb8,
        0x011e_08f4,
        0x011e_08fc,
        0x011e_07e0,
        0x011e_0bac,
        0x011e_0bc4,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_f32(float, pick(0x600 + n as u32));
    }
    // The settings: positive (the activation timer adds its interval until it is not negative).
    for (n, setting) in [
        0x011c_d5c8u32,
        0x011c_d158,
        0x011c_d62c,
        0x011c_de8c,
        0x011d_0b08,
        0x011c_e3a8,
        0x011c_dfcc,
        0x011d_03a0,
        0x011c_cf50,
        0x011d_0658,
        0x011c_d198,
        0x011c_d4cc,
        0x011c_d984,
        0x011d_097c,
        0x011c_d8f0,
        0x011e_0b94,
        0x011d_0fa8,
        0x011c_a7c0,
        0x011e_0b78,
        0x011c_edb8,
        0x011c_ed64,
        0x011c_efa4,
    ]
    .into_iter()
    .enumerate()
    {
        let value = if r(0x700 + n as u32) & 1 != 0 {
            0.5
        } else {
            2.0
        };
        e.mem.set_f32(setting + 4, value);
    }
    e.mem.set_u32(0x011c_dde0 + 4, 3);
    // The constants.
    for (at, value) in [
        (0x0101_2060u32, 0.0f64),
        (0x0101_2070, 1.0),
        // 2 pi: `TAU` is the very double the literal 6.283_185_307_179_586 was (0x401921fb54442d18).
        (0x0101_ff48, std::f64::consts::TAU),
        (0x0106_d508, 0.5),
        (0x0106_6808, 0.1),
        (0x0101_5a38, 1.0),
        (0x0101_7a40, 100.0),
        (0x0101_6ff0, 1.5),
        (0x0101_7b70, 1000.0),
        (0x0102_3128, 1.0),
        (0x0102_40c0, 10.0),
        (0x0102_e430, 20.0),
        (0x0107_d1b8, 0.9),
        (0x0102_17d8, 0.25),
        (0x0102_3b88, 0.5),
        (0x0101_a6b0, -1.0),
    ] {
        e.mem.set_f64(at, value);
    }
    for (at, value) in [
        (0x0101_2054u32, -1.0f32),
        (0x0101_62c0, 2.0),
        (0x0101_7868, 0.75),
        (0x0101_7870, 0.25),
        (0x0108_b084, 0.5),
        (0x0108_b044, 1.25),
        (0x0101_8238, 0.3),
        (0x0103_0ff0, 0.6),
        (0x0101_e2bc, 0.1),
        (0x0105_3154, 0.2),
        (0x0108_4d20, 150.0),
        (0x0107_18c0, 0.001),
    ] {
        e.mem.set_f32(at, value);
    }
    // The animation speed's constant a signalling NaN in some worlds: the update copies it
    // through the x87 (`0088b030`), which quiets it.
    if r(0x800) % 4 == 0 {
        e.mem.set_u32(0x0108_b084, 0x7f80_0001);
    }
    p
}

/// The batch's Diffs: this family, the other families by address, the readers done in place.
trait PlayerPass {
    fn players(self) -> Diff;
    /// [`PlayerPass::players`] for one of the readers done in place itself: its own call compared.
    fn players_of(self, own: u32) -> Diff;
}

impl PlayerPass for Diff {
    fn players(self) -> Diff {
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(PW_OTHER)
            .ignore_calls(PW_IN_PLACE)
    }

    fn players_of(self, own: u32) -> Diff {
        let in_place: Vec<u32> = PW_IN_PLACE.iter().copied().filter(|a| *a != own).collect();
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(PW_OTHER)
            .ignore_calls(&in_place)
    }
}

/// The seeds of the player's worlds.
const PW_SEEDS: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
    // The first seeds that reach the controlled player's end and the crouch's sound.
    129, 512,
];

/// The frame deltas of the update's Diff and its reach test: a frame, a negative step, none.
const PW_DELTAS: &[u32] = &[0x3d88_8889, 0xbf80_0000, 0];

#[test]
fn game_update_player_update() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .inputs(&[Input::Of(PW_SEEDS), Input::Of(PW_DELTAS)])
        .setup(|e, case| {
            let p = player_world(e, case.word(0));
            vec![p, case.word(1)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn game_update_auto_aim() {
    Diff::new(entry!(0x0096_4260, aim::update_auto_aim_actor(u32)))
        .players()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| {
            let p = player_world(e, case.word(0));
            vec![p]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

// ---- The auto aim's candidates: actors that pass its filters.

/// The aim world's page: the case's knobs, the candidates' vtable, three candidates, their entries
/// in the player's perceived list (the hostile byte +4) and the current weapon.
const AIM: u32 = 0x0303_0000;
/// The distances `00457990` answers in turn (three floats, the last repeated) and its calls.
const AIM_DISTANCES: u32 = AIM;
const AIM_DISTANCE_CALLS: u32 = AIM + 0xc;
const AIM_BOX: u32 = AIM + 0x10;
const AIM_SIGHT: u32 = AIM + 0x14;
const AIM_PICK: u32 = AIM + 0x18;
const AIM_COUNT: u32 = AIM + 0x1c;
/// The word JIP's SetPCTarget seam (`0x964675`) got.
const AIM_SEAM_WORD: u32 = AIM + 0x20;
const AIM_VT: u32 = AIM + 0x1000;
const AIM_SLOT_FN: u32 = 0x00ff_9000;
const AIM_ACTORS: u32 = AIM + 0x2000;
const AIM_ACTOR_SIZE: u32 = 0x400;
const AIM_ENTRIES: u32 = AIM + 0x3000;
const AIM_WEAPON: u32 = AIM + 0x3800;
const AIM_SIZE: u32 = 0x4000;

const F_HALF: u32 = 0x3f00_0000;
const F_ONE: u32 = 0x3f80_0000;
const F_ONE_AND_HALF: u32 = 0x3fc0_0000;
const F_TWO: u32 = 0x4000_0000;
const F_MINUS_ONE: u32 = 0xbf80_0000;
const F_NAN: u32 = 0x7fc0_0000;

/// The aim world's candidate sets: how many, which are hostile (bit k: candidate k), the distances
/// `00457990` answers in turn (the last repeated) and the range setting.
const AIM_SETS: &[(u32, u32, [u32; 3], u32)] = &[
    // A hostile candidate in range: the best.
    (1, 0b1, [F_ONE; 3], F_TWO),
    // Not hostile: the target, no best.
    (1, 0b0, [F_ONE; 3], F_TWO),
    // The range follows the best: the second, farther, is not taken.
    (2, 0b11, [F_ONE, F_ONE_AND_HALF, F_ONE_AND_HALF], F_TWO),
    // A closer second replaces it.
    (2, 0b11, [F_ONE, F_HALF, F_HALF], F_TWO),
    // At the range exactly, a NaN, past it: none.
    (1, 0b1, [F_TWO; 3], F_TWO),
    (1, 0b1, [F_NAN; 3], F_TWO),
    (1, 0b1, [0x7f80_0000; 3], F_TWO),
    // A friendly first leaves the range: the second, farther, is the best.
    (2, 0b10, [F_ONE, F_ONE_AND_HALF, F_ONE_AND_HALF], F_TWO),
    // A NaN range: none.
    (1, 0b1, [F_ONE; 3], F_NAN),
    // Three: the best, a closer friend (the target), a closer hostile (the best again).
    (3, 0b101, [F_ONE_AND_HALF, F_ONE, 0x3f99_999a], F_TWO),
    // Minus infinity and a denormal: in range.
    (1, 0b1, [0xff80_0000; 3], F_TWO),
    (2, 0b11, [1, F_HALF, F_HALF], F_TWO),
    // None at all.
    (0, 0, [F_ONE; 3], F_TWO),
];

/// The aim world's tails: the line of sight, the candidate the crosshair picks (3: none of them),
/// the current weapon's type (0: no weapon; 1 melee, 5 a gun), V.A.T.S.'s mode, and the users of
/// JIP's SetPCTarget hook.
const AIM_TAILS: &[(u32, u32, u32, u32, u32)] = &[
    (1, 0, 0, 0, 0),
    (1, 0, 5, 0, 0),
    (1, 0, 1, 4, 0),
    (0, 0, 0, 0, 0),
    (1, 1, 5, 2, 1),
    (1, 3, 5, 0, 1),
    (1, 1, 1, 0, 0),
];

/// The screen boxes `00a705f0` writes (both corners' x, then their y): inside, the exe's exact
/// (-1, 1) in x and in y, both below the aim box or above it in x and in y, across it, NaNs, and
/// a near miss of the exact test.
const AIM_BOXES: &[[u32; 4]] = &[
    [0, 0, 0, 0],
    [F_MINUS_ONE, F_ONE, 0, 0],
    [0, 0, F_MINUS_ONE, F_ONE],
    [0xc0a0_0000, 0xc0c0_0000, 0, 0],
    [0x40a0_0000, 0x40c0_0000, 0, 0],
    [0, 0, 0xc0a0_0000, 0xc0c0_0000],
    [0, 0, 0x40a0_0000, 0x40c0_0000],
    [0xc0a0_0000, 0x40a0_0000, 0xc0a0_0000, 0x40a0_0000],
    [F_NAN; 4],
    [F_MINUS_ONE, F_HALF, F_ONE, F_MINUS_ONE],
];

/// An aim case: `set << 8 | tail << 4 | box`.
const fn aim_case(set: u32, tail: u32, boxed: u32) -> u32 {
    set << 8 | tail << 4 | boxed
}

/// The aim world's cases: every candidate set with every tail (the boxes inside), then every box
/// with the first set and tail.
const AIM_CASE_COUNT: usize = 13 * 7 + 9;
static AIM_CASES: [u32; AIM_CASE_COUNT] = {
    let mut out = [0u32; AIM_CASE_COUNT];
    let mut n = 0;
    let mut set = 0;
    while set < 13 {
        let mut tail = 0;
        while tail < 7 {
            out[n] = aim_case(set, tail, 0);
            n += 1;
            tail += 1;
        }
        set += 1;
    }
    let mut boxed = 1;
    while boxed < 10 {
        out[n] = aim_case(0, 0, boxed);
        n += 1;
        boxed += 1;
    }
    out
};

/// A stand-in of the aim world: its words folded and its tag marked seen, as [`pw_answer`] does.
fn aim_answer(e: &mut Engine, a: &[u32], tag: u32, eax: u32) -> Ret {
    let words: Vec<u32> = a.iter().take(6).copied().collect();
    fold(e, HASH, tag, &words);
    e.mem.set_u8(PW_SEEN + (mix(tag) & 0xfff), 1);
    ret(eax)
}

/// Candidate `k`.
fn aim_actor(k: u32) -> u32 {
    AIM_ACTORS + AIM_ACTOR_SIZE * k
}

/// The aim world: [`player_world`] for `seed` with candidates that pass the auto aim's filters
/// (alive, not sneaking, a high process, a 3D, perceived), a player with a 3D, and the case's
/// candidate set, tail and screen box ([`AIM_SETS`], [`AIM_TAILS`], [`AIM_BOXES`]). The pick and
/// the ray cast hit something. Answers the player.
fn aim_world(e: &mut Engine, seed: u32, case: u32) -> u32 {
    let p = player_world(e, seed);
    e.map(AIM, AIM_SIZE);
    let (count, hostile, distances, range) = AIM_SETS[(case >> 8) as usize];
    let (sight, pick, weapon, mode, users) = AIM_TAILS[(case >> 4 & 0xf) as usize];
    pw_slots!(e, 0x1d0 P);
    pw_standins!(e, 0x0093_1850 Z, 0x0045_8420 P, 0x008c_fbc0 P);
    // The candidates' vtable: the player's, alive (0x100), not sneaking (0x22c), with a 3D (0x1d0).
    for s in (0..0x800u32).step_by(4) {
        let slot = e.mem.u32(PW_VT + s);
        e.mem.set_u32(AIM_VT + s, slot);
    }
    e.register(AIM_SLOT_FN + 0x100, |e, a| aim_answer(e, a, 0x5100_0100, 1));
    e.register(AIM_SLOT_FN + 0x22c, |e, a| aim_answer(e, a, 0x5100_022c, 0));
    e.register(AIM_SLOT_FN + 0x1d0, |e, a| {
        aim_answer(e, a, 0x5100_01d0, UNI)
    });
    for s in [0x100u32, 0x22c, 0x1d0] {
        e.mem.set_u32(AIM_VT + s, AIM_SLOT_FN + s);
    }
    for k in 0..3u32 {
        let actor = aim_actor(k);
        for w in 1..AIM_ACTOR_SIZE / 4 {
            e.mem.set_u32(actor + 4 * w, UNI2);
        }
        e.mem.set_u32(actor, AIM_VT);
        e.mem
            .set_u8(AIM_ENTRIES + 0x10 * k + 4, (hostile >> k & 1) as u8);
    }
    e.mem.set_u32(AIM_COUNT, count);
    for (k, d) in distances.iter().enumerate() {
        e.mem.set_u32(AIM_DISTANCES + 4 * k as u32, *d);
    }
    e.mem.set_u32(AIM_BOX, case & 0xf);
    e.mem.set_u32(AIM_SIGHT, sight);
    e.mem
        .set_u32(AIM_PICK, if pick < 3 { aim_actor(pick) } else { UNI });
    e.mem.set_u32(0x011c_ed64 + 4, range);
    e.mem.set_u32(0x011f_2250 + 8, mode);
    if weapon != 0 {
        e.mem.set_u8(AIM_WEAPON + 0xf4, weapon as u8);
    }
    e.mem.set_u32(AIM_WEAPON + 0x100, weapon);
    // The process lists' count and items: the candidates.
    e.register(0x005b_e5c0, |e, a| {
        let count = e.mem.u32(AIM_COUNT);
        aim_answer(e, a, 0x005b_e5c0, count)
    });
    e.register(0x0096_8670, |e, a| {
        let actor = if a[1] < e.mem.u32(AIM_COUNT) {
            aim_actor(a[1])
        } else {
            0
        };
        aim_answer(e, a, 0x0096_8670, actor)
    });
    // The player's perceived list: a candidate's entry.
    e.register(0x0096_7090, |e, a| {
        let k = a[1].wrapping_sub(AIM_ACTORS) / AIM_ACTOR_SIZE;
        let entry = if a[1] >= AIM_ACTORS && k < 3 {
            AIM_ENTRIES + 0x10 * k
        } else {
            0
        };
        aim_answer(e, a, 0x0096_7090, entry)
    });
    // The lengths: the case's distances in turn.
    e.register(0x0045_7990, |e, a| {
        let n = e.mem.u32(AIM_DISTANCE_CALLS);
        e.mem.set_u32(AIM_DISTANCE_CALLS, n + 1);
        let bits = e.mem.u32(AIM_DISTANCES + 4 * n.min(2));
        let r = aim_answer(e, a, 0x0045_7990, bits);
        Ret {
            st0: f64::from(f32::from_bits(bits)),
            ..r
        }
    });
    // The screen box: both corners' x and y.
    e.register(0x00a7_05f0, |e, a| {
        let [x1, x2, y1, y2] = AIM_BOXES[e.mem.u32(AIM_BOX) as usize];
        e.mem.set_u32(a[2], x1);
        e.mem.set_u32(a[2] + 4, y1);
        e.mem.set_u32(a[3], x2);
        e.mem.set_u32(a[3] + 4, y2);
        aim_answer(e, a, 0x00a7_05f0, 0)
    });
    e.register(0x0088_b880, |e, a| {
        let sight = e.mem.u32(AIM_SIGHT);
        aim_answer(e, a, 0x0088_b880, sight)
    });
    e.register(0x0056_f930, |e, a| {
        let pick = e.mem.u32(AIM_PICK);
        aim_answer(e, a, 0x0056_f930, pick)
    });
    e.register(0x008a_1710, |e, a| {
        let weapon = if e.mem.u32(AIM_WEAPON + 0x100) != 0 {
            AIM_WEAPON
        } else {
            0
        };
        aim_answer(e, a, 0x008a_1710, weapon)
    });
    if users != 0 {
        e.set_hook_users(engine_core::extend::Hook::SetPCTarget, users);
        e.on_site_for_test(0x0096_4675, |e, a| {
            e.mem.set_u32(AIM_SEAM_WORD, a[0]);
            None
        });
    }
    p
}

/// The aim world's seeds.
const AIM_SEEDS: &[u32] = &[1, 2];

/// The auto aim over the aim world: the best actor chosen, the range it leaves, the box clauses,
/// the cast at the best, the best dropped for a gun, SetPCTarget's seam.
#[test]
fn game_update_auto_aim_candidates() {
    Diff::new(entry!(0x0096_4260, aim::update_auto_aim_actor(u32)))
        .players()
        .inputs(&[Input::Of(AIM_SEEDS), Input::Of(&AIM_CASES)])
        .setup(|e, case| {
            let p = aim_world(e, case.word(0), case.word(1));
            vec![p]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The aim cases the player's update runs over.
const AIM_UPDATE_CASES: &[u32] = &[
    aim_case(0, 0, 0),
    aim_case(2, 0, 0),
    aim_case(0, 1, 0),
    aim_case(9, 4, 0),
];

/// The player's update over some aim worlds (its auto aim at the end).
#[test]
fn game_update_player_update_aims() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .inputs(&[Input::Of(AIM_SEEDS), Input::Of(AIM_UPDATE_CASES)])
        .setup(|e, case| {
            let p = aim_world(e, case.word(0), case.word(1));
            vec![p, 0x3d88_8889]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The aim world chooses a best actor, on the translation: the auto aim actor (+0xd2c), the
/// target actor (+0xd44) and whether the ray was cast at the best (`008cfbc0`, V.A.T.S.'s mode 0)
/// are the ones each case should give.
#[test]
fn game_update_auto_aim_chooses_a_best_actor() {
    // A case (the aim case's set, tail and boxes) and what it gives (the auto aim actor, the
    // target actor and whether the ray was cast).
    type Case = (u32, u32, u32);
    type Aim = (u32, u32, bool);
    let run = |set: u32, tail: u32, boxed: u32| -> Aim {
        let mut e = Engine::new_untyped_for_test();
        let p = aim_world(&mut e, 1, aim_case(set, tail, boxed));
        e.call(0x0096_4260, &[p]);
        (
            e.mem.u32(p + 0xd2c),
            e.mem.u32(p + 0xd44),
            pw_seen(&e, 0x008c_fbc0),
        )
    };
    let (a0, a1, a2) = (aim_actor(0), aim_actor(1), aim_actor(2));
    let none = (0, 0, false);
    let expected: &[(Case, Aim)] = &[
        ((0, 0, 0), (a0, a0, true)),
        ((1, 0, 0), (0, a0, false)),
        ((2, 0, 0), (a0, a0, true)),
        ((3, 0, 0), (a1, a1, false)),
        ((4, 0, 0), none),
        ((5, 0, 0), none),
        ((6, 0, 0), none),
        ((7, 0, 0), (a1, a1, false)),
        ((8, 0, 0), none),
        ((9, 0, 0), (a2, a2, false)),
        ((10, 0, 0), (a0, a0, true)),
        ((11, 0, 0), (a0, a0, true)),
        ((12, 0, 0), none),
        // A gun drops the best the crosshair picked; melee keeps it; no line of sight: none.
        ((0, 1, 0), (0, a0, true)),
        ((0, 2, 0), (a0, a0, true)),
        ((0, 3, 0), none),
        ((0, 6, 0), (a0, a0, false)),
        // The boxes: hidden by each clause, or not.
        ((0, 0, 1), none),
        ((0, 0, 2), none),
        ((0, 0, 3), none),
        ((0, 0, 4), none),
        ((0, 0, 5), none),
        ((0, 0, 6), none),
        ((0, 0, 7), (a0, a0, true)),
        ((0, 0, 8), (a0, a0, true)),
        ((0, 0, 9), (a0, a0, true)),
    ];
    let wrong: Vec<_> = expected
        .iter()
        .map(|&((set, tail, boxed), want)| ((set, tail, boxed), want, run(set, tail, boxed)))
        .filter(|(_, want, got)| want != got)
        .collect();
    assert!(
        wrong.is_empty(),
        "(case, expected, got) of (auto aim actor, target actor, cast): {wrong:x?}"
    );
}

/// Which of `rows` (a stand-in's tag each; `0x0045_7fe0 ^ 0x00fd_f060` stands for `00fdf060`,
/// [`REACH_VATS_ENDED`] for the V.A.T.S. ending's flag cleared)
/// the translation of the player's update reaches in the world `world` makes for each seed and
/// delta: how many runs reach each.
/// The reach row of the V.A.T.S. ending (its view set by the typed `00950110`): the ended flag
/// (`011f21d0`) set before the update and clear after.
const REACH_VATS_ENDED: u32 = 0xffff_0001;

fn update_reaches(
    rows: &[(&str, u32)],
    seeds: &[u32],
    deltas: &[u32],
    world: fn(&mut Engine, u32) -> u32,
) -> Vec<u32> {
    let mut taken = vec![0u32; rows.len()];
    for &seed in seeds {
        for &delta in deltas {
            let mut e = Engine::new_untyped_for_test();
            let p = world(&mut e, seed);
            let ended = e.mem.u8(0x011f_21d0) != 0;
            e.call(0x0093_e860, &[p, delta]);
            for (row, t) in rows.iter().zip(taken.iter_mut()) {
                if row.1 == REACH_VATS_ENDED {
                    *t += u32::from(ended && e.mem.u8(0x011f_21d0) == 0);
                    continue;
                }
                let tag = if row.1 == 0x0045_7fe0 ^ 0x00fd_f060 {
                    0x00fd_f060
                } else {
                    row.1
                };
                *t += u32::from(pw_seen(&e, tag));
            }
        }
    }
    taken
}

/// The player's update reaches its parts on the Diff's own seeds and deltas, on the translation:
/// some case of [`game_update_player_update`] reaches each. Every miss is collected (with a seed
/// past the Diff's that would reach it) before the test fails.
#[test]
fn game_update_player_update_reaches_its_parts() {
    let rows: [(&str, u32); 15] = [
        ("the attack control's test", 0x0088_43a0),
        ("the V.A.T.S. ending's view", REACH_VATS_ENDED),
        ("the forced activation", 0x0051_9020),
        ("the view switch", 0x0094_81d0),
        ("the controlled player's end", 0x0088_d640),
        ("the ammunition swap", 0x0094_62c0),
        ("the auto move's control press", 0x0045_7990),
        ("the crouch's sound", 0x0068_a7d0),
        ("the free flight", 0x0069_3ef0),
        ("the quick menu or V.A.T.S.", 0x007f_52c0),
        ("the activation", 0x0057_3170),
        ("the camera orbit's wave", 0x004e_44b0),
        ("the level-up test", 0x008d_51f0),
        ("the alert sound", 0x005e_2a70),
        ("the hello timer's end", 0x0045_7fe0 ^ 0x00fd_f060),
    ];
    let taken = update_reaches(&rows, PW_SEEDS, PW_DELTAS, player_world);
    let missed: Vec<(&str, u32)> = rows
        .iter()
        .zip(&taken)
        .filter(|(_, n)| **n == 0)
        .map(|(row, _)| *row)
        .collect();
    if !missed.is_empty() {
        let more: Vec<u32> = (65..=1024).collect();
        let hints: Vec<(&str, Option<u32>)> = missed
            .iter()
            .map(|row| {
                let seed = more
                    .iter()
                    .copied()
                    .find(|&s| update_reaches(&[*row], &[s], PW_DELTAS, player_world)[0] > 0);
                (row.0, seed)
            })
            .collect();
        panic!("no case of the Diff reaches these (a seed that would): {hints:?}");
    }
}

/// The activation world: [`player_world`] for `seed` with the way to both activations' state test
/// (the exe's `index != 3 && index != 8`) cleared: no forced activation (`00944320`), no view
/// switch by the process (`008fec10`), not in a menu (`00967ae0`, `00702360`, slot 0x234) nor a
/// temporary view, nothing under the crosshair (`00703350`), the controls not disabled, the view
/// as wanted, class -1 (`008a7570`), not quitting the activation (`00944340`), and the activate
/// control (5) just pressed on the keyboard. The case picks the state slot 0x214 answers and
/// whether the player is under control (the first activation) or not (the second). Answers the
/// player.
fn activation_world(e: &mut Engine, seed: u32, state: u32, controlled: u32) -> u32 {
    let p = player_world(e, seed);
    e.mem.set_u32(PW_STATE, state);
    e.mem.set_u32(PW_CONTROLLED, controlled);
    e.mem.set_u32(PW_CLASS, u32::MAX);
    e.mem.set_u32(PW_INFO_CALLS, 0);
    pw_standins!(
        e, 0x008f_ec10 Z, 0x0096_7ae0 Z, 0x0070_2360 Z, 0x0070_3350 Z, 0x0094_4340 Z,
    );
    // No forced activation: the player's word +0x688 (`00944320`, this family's typed reader).
    e.mem.set_u32(p + 0x688, 0);
    pw_slots!(e, 0x22c Z, 0x234 Z, 0x2e8 Z);
    e.register(0x0093_a740, |e, a| {
        pw_answer(e, a, 0x0093_a740, K::At(PW_CONTROLLED))
    });
    e.register(0x008a_7570, |e, a| {
        pw_answer(e, a, 0x008a_7570, K::At(PW_CLASS))
    });
    e.register(PW_SLOT_FN + 0x214, |e, a| {
        pw_answer(e, a, 0x5000_0214, K::At(PW_STATE))
    });
    e.register(0x0070_62e0, |e, a| {
        let calls = e.mem.u32(PW_INFO_CALLS);
        e.mem.set_u32(PW_INFO_CALLS, calls + 1);
        pw_answer(e, a, 0x0070_62e0, K::B)
    });
    // Not in a temporary view, the view as wanted, the control flags clear.
    e.mem.set_u8(p + 0x64d, 0);
    e.mem.set_u8(p + 0x64f, 0);
    let third_person = e.mem.u8(p + 0x64a);
    e.mem.set_u8(p + 0x64c, third_person);
    e.mem.set_u8(p + 0x680, 0);
    // No quick menu held, no gamepad; activate is key 0x12, down now and not before, and has no
    // mouse button.
    e.mem.set_u8(0x011e_0780, 0);
    e.mem.set_u8(0x011f_35c8, 0);
    let c = PW_CONTROLS;
    e.mem.set_u8(c + 0x1b94 + 5, 0x12);
    e.mem.set_u8(c + 0x1b94 + 0x1c + 5, 0xff);
    e.mem.set_u8(c + 0x18f8 + 0x12, 0x80);
    e.mem.set_u8(c + 0x19f8 + 0x12, 0);
    p
}

/// The activation world's seeds and states: 0 and 4 (the exe's index -1 and 3, let through), 8
/// (index 7, blocked), 9 (index 8, let through) and 10 (index 9, blocked).
const PW_ACTIVATION_SEEDS: &[u32] = &[1, 2, 3, 4];
const PW_ACTIVATION_STATES: &[u32] = &[0, 4, 8, 9, 10];

/// Both activations' state test, under control or not.
#[test]
fn game_update_player_update_activation() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .inputs(&[
            Input::Of(PW_ACTIVATION_SEEDS),
            Input::Of(PW_ACTIVATION_STATES),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let p = activation_world(e, case.word(0), case.word(1), case.word(2));
            vec![p, 0x3d88_8889]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The activation world reaches both activations' state test, on the translation: with state 9
/// some seed sets the info for no reference (`007062e0`), with state 8 none does, under control
/// or not.
#[test]
fn game_update_player_update_activation_reaches_its_state_test() {
    for controlled in [0u32, 1] {
        let calls = |state: u32| -> Vec<u32> {
            PW_ACTIVATION_SEEDS
                .iter()
                .map(|&seed| {
                    let mut e = Engine::new_untyped_for_test();
                    let p = activation_world(&mut e, seed, state, controlled);
                    e.call(0x0093_e860, &[p, 0x3d88_8889]);
                    e.mem.u32(PW_INFO_CALLS)
                })
                .collect()
        };
        let let_through = calls(9);
        let blocked = calls(8);
        assert!(
            let_through.iter().any(|n| *n > 0),
            "under control {controlled}: state 9 never reaches the activation ({let_through:?})"
        );
        assert!(
            blocked.iter().all(|n| *n == 0),
            "under control {controlled}: state 8 reaches the activation ({blocked:?})"
        );
    }
}

/// The wait world's words: the player's one active effect (its item and setting), and the vtable of its
/// magic target.
const PW_EFFECT_LIST: u32 = PW + 0x28;
const PW_EFFECT: u32 = PW + 0x1400;
const PW_EFFECT_ITEM: u32 = PW_EFFECT + 0x80;
const PW_EFFECT_SETTING: u32 = PW_EFFECT + 0x100;
const PW_TARGET_VT: u32 = PW_EFFECT + 0x200;
const PW_TARGET_LIST_FN: u32 = PW_SLOT_FN + 0xf04;
/// The text of the message that magic keeps the player from waiting, and whether it was shown.
const PW_MAGIC_TEXT: u32 = 0x7e47_0001;
const PW_MAGIC_SHOWN: u32 = PW + 0x30;
/// An effect archetype's row, whose flag 2 says that it has an actor value.
const PW_ARCHETYPE_ROW: u32 = 0x0118_3328;

/// The wait world: [`activation_world`] for `seed` with the wait control (0xf) just pressed in place of
/// activate, nothing that keeps the player from waiting, and one effect on the player's health, whose
/// setting has `flags`. The magic family's functions are the game's. Answers the player.
fn wait_world(e: &mut Engine, seed: u32, flags: u32) -> u32 {
    let magic: Vec<_> = (magic::MAGIC.funcs)()
        .iter()
        .filter_map(|&(at, _)| Some((at, registered_behind_lock(e, at)?)))
        .collect();
    let p = activation_world(e, seed, 0, 0);
    for (at, function) in magic {
        e.register(at, function);
    }
    pw_standins!(
        e, 0x0095_3c80 Z, 0x0088_5520 Z, 0x0097_64a0 Z, 0x005c_0880 Z, 0x0054_44c0 Z,
        // The controller setter shares the magic family but the fixture supplies no proxy.
        0x0094_4360 One, 0x0050_98e0 Z, 0x0080_fb00 Z,
    );
    pw_slots!(e, 0x448 Z);
    // The process's slot 0x764 answers 0.0.
    e.register(PW_SLOT_FN + 0x764, |_, _| Ret::default());
    let c = PW_CONTROLS;
    e.mem.set_u8(c + 0x1b94 + 5, 0xff);
    e.mem.set_u8(c + 0x1b94 + 0xf, 0x12);
    e.mem.set_u8(c + 0x1b94 + 0x1c + 0xf, 0xff);
    e.map(0x0118_3000, 0x1000);
    e.mem.set_u32(PW_ARCHETYPE_ROW, 2);
    e.mem.set_u32(p + 0x94, PW_TARGET_VT);
    e.mem.set_u32(PW_TARGET_VT + 8, PW_TARGET_LIST_FN);
    e.register(PW_TARGET_LIST_FN, |_, _| Ret {
        eax: PW_EFFECT_LIST,
        ..Ret::default()
    });
    e.mem.set_u32(PW_EFFECT_LIST, PW_EFFECT);
    e.mem.set_u32(PW_EFFECT + 0xc, PW_EFFECT_ITEM);
    e.mem.set_u32(PW_EFFECT_ITEM + 0x10, 0x10);
    e.mem.set_u32(PW_EFFECT_ITEM + 0x14, PW_EFFECT_SETTING);
    e.mem.set_u32(PW_EFFECT_SETTING + 0x58, flags);
    e.mem.set_u32(0x011d_47d4 + 4, PW_MAGIC_TEXT);
    e.register(0x0070_52f0, |e, a| {
        if a[0] == PW_MAGIC_TEXT {
            e.mem.set_u32(PW_MAGIC_SHOWN, 1);
        }
        pw_answer(e, a, 0x0070_52f0, K::Z)
    });
    p
}

/// An effect setting's flag that the effect harms.
const PW_DETRIMENTAL: u32 = 4;

/// The wait control with an effect on the player's health that harms it or not, with the magic family on.
#[test]
fn game_update_player_update_waits() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .family_with_doubles(&magic::MAGIC)
        // The getters of the list and the effect: their families' own tests run them.
        .goes_by_address(&[
            0x0082_56d0,
            0x0068_15c0,
            0x007d_f1d0,
            0x0084_e3a0,
            0x0072_6070,
        ])
        .inputs(&[
            Input::Of(PW_ACTIVATION_SEEDS),
            Input::Of(&[PW_DETRIMENTAL, 0]),
        ])
        .setup(|e, case| {
            let p = wait_world(e, case.word(0), case.word(1));
            vec![p, 0x3d88_8889]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The wait world reaches the search for such an effect, on the translation: with one the player is told
/// that magic keeps it from waiting, without one the sleep menu (`007054f0`) opens.
#[test]
fn game_update_player_update_waits_reaches_both_answers() {
    for &seed in PW_ACTIVATION_SEEDS {
        for (flags, answers) in [(PW_DETRIMENTAL, (true, false)), (0, (false, true))] {
            let mut e = Engine::new_untyped_for_test();
            let p = wait_world(&mut e, seed, flags);
            e.call(0x0093_e860, &[p, 0x3d88_8889]);
            let got = (e.mem.u32(PW_MAGIC_SHOWN) != 0, pw_seen(&e, 0x0070_54f0));
            assert_eq!(got, answers, "seed {seed}, the setting's flags {flags}");
        }
    }
}

// ---- The extenders in the player's update, and the controls it tests.

/// The pressed world's words: what the update's three JIP seams answer (2: no answer), and how
/// often each was asked (`0x940998`, `0x943279`, `0x9438f6`).
const PW_SEAM_ANSWER: u32 = PW + 0x14;
const PW_SEAM_CALLS: u32 = PW + 0x18;

/// The extender cases of [`pressed_world`]: JIP installed, what its seams answer (2: no answer),
/// the users of JIP's InteractionDisabled hook, xNVSE's disabled controls, JIP's dead zones (left,
/// right).
const PW_EXTENDERS: &[(bool, u32, u32, u32, i32, i32)] = &[
    (false, 2, 0, 0, 0x1ea9, 0x21f1),
    (true, 0, 1, 0, 0x1ea9, 0x21f1),
    (true, 1, 1, 0, 0x1ea9, 0x21f1),
    (true, 2, 1, 0, 0x1ea9, 0x21f1),
    (false, 2, 0, controls_alt::RUNNING, 0x1ea9, 0x21f1),
    (
        false,
        2,
        0,
        controls_alt::AIMING_OR_BLOCKING,
        0x1ea9,
        0x21f1,
    ),
    (false, 2, 0, controls_alt::JUMPING, 0x1ea9, 0x21f1),
    (false, 2, 0, controls_alt::WAIT, 0x1ea9, 0x21f1),
    (false, 2, 0, controls_alt::ENTER_VATS, 0x1ea9, 0x21f1),
    (false, 2, 0, controls_alt::VANILLA, 0x1ea9, 0x21f1),
    (false, 2, 0, 0, 3, 3),
];
static PW_EXTENDER_CASES: [u32; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const PW_PRESSED_SEEDS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8];

/// One of the update's JIP seams (`k`): counted, its words folded, answered as the case says.
fn pressed_seam(e: &mut Engine, a: &[u32], k: u32) -> Option<u32> {
    let calls = PW_SEAM_CALLS + 4 * k;
    let n = e.mem.u32(calls);
    e.mem.set_u32(calls, n + 1);
    fold(e, HASH, 0x5ea0_0000 | k, a);
    match e.mem.u32(PW_SEAM_ANSWER) {
        2 => None,
        answer => Some(answer),
    }
}

/// The pressed world: [`activation_world`] for `seed`, not under control and let through, with a
/// reference under the crosshair (`00703350`) whose activate entry points list something in half
/// the worlds (`005e58f0`), a gamepad in another quarter, and the aim (6), attack (7), jump (0xc), wait (0xf), V.A.T.S. (0x10) and ammo
/// swap (0x12) controls bound to keys 0x20 to 0x25, each down or not, and pressed or held, by the
/// seed. `ext` turns the extenders on as [`PW_EXTENDERS`] says. Answers the player.
fn pressed_world(e: &mut Engine, seed: u32, ext: u32) -> u32 {
    let p = activation_world(e, seed, 0, 0);
    let (jip, answer, users, alt, left, right) = PW_EXTENDERS[ext as usize];
    // Not busy (slots 0x230, 0x4bc, the word +0x108), not grabbing (+0x63c); nothing in the second
    // activation's way (`00568680`, the reference's slot 0x224, the distance tests `00885520`, a
    // weapon out: slot 0x4c8, the reference's process's state: slot 0x610), and its entry points'
    // path with the seam (`007aa720`); the run bit not refused (slot 0x358, `008bbc10`).
    pw_slots!(e, 0x230 Z, 0x4bc Z, 0x224 Z, 0x4c8 Z, 0x358 Z, 0x610 Z);
    pw_standins!(
        e, 0x0070_3350 P, 0x0056_8680 Z, 0x0088_5520 Z, 0x008b_bc10 Z, 0x007a_a720 One,
    );
    e.mem.set_u32(p + 0x108, 0);
    e.mem.set_u32(p + 0x63c, 0);
    // No V.A.T.S. ending this frame: its view switch (`00950110`) would leave the wanted view
    // apart from the view and block the activation.
    e.mem.set_u8(0x011f_21d0, 0);
    // The attack hold not done yet; always run, the run control (9) up, light enough to run.
    e.mem.set_u8(0x011e_0bc1, 0);
    e.mem.set_u8(p + 0x651, 1);
    e.mem.set_f32(p + 0x640, 0.0);
    // A gamepad (the platform swap on) in a quarter of the worlds, for the sticks' dead zones
    // (the others press activate on the keyboard).
    let pad = u8::from(seed % 4 == 1);
    e.mem.set_u8(0x011f_35c8, pad);
    e.mem.set_u8(0x011d_8a84, pad);
    e.mem.set_u8(0x011d_8c4c + 4, 0);
    e.register(0x005e_58f0, |e, a| {
        // Something listed in a quarter of the worlds (the others take the seam's path).
        if a[0] == 0x1b && e.mem.u32(PW_SEED) % 4 == 2 {
            e.mem.set_u32(a[3], UNI);
        }
        pw_answer(e, a, 0x005e_58f0, K::Z)
    });
    let c = PW_CONTROLS;
    for (n, control) in [6u32, 7, 0xc, 0xf, 0x10, 0x12].into_iter().enumerate() {
        let key = 0x20 + n as u32;
        let r = mix(seed ^ 0x7000 ^ control);
        e.mem.set_u8(c + 0x1b94 + control, key as u8);
        e.mem.set_u8(c + 0x1b94 + 0x1c + control, 0xff);
        e.mem
            .set_u8(c + 0x18f8 + key, if r & 3 != 0 { 0x80 } else { 0 });
        e.mem
            .set_u8(c + 0x19f8 + key, if r & 4 != 0 { 0x80 } else { 0 });
    }
    e.mem.set_u8(c + 0x1b94 + 9, 0x26);
    e.mem.set_u8(c + 0x1b94 + 0x1c + 9, 0xff);
    e.mem.set_u8(c + 0x18f8 + 0x26, 0);
    e.mem.set_u8(c + 0x19f8 + 0x26, 0);
    if jip {
        e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
    }
    e.mem.set_u32(PW_SEAM_ANSWER, answer);
    e.set_hook_users(engine_core::extend::Hook::InteractionDisabled, users);
    e.on_site_for_test(0x0094_0998, |e, a| pressed_seam(e, a, 0));
    e.on_site_for_test(0x0094_3279, |e, a| pressed_seam(e, a, 1));
    e.on_site_for_test(0x0094_38f6, |e, a| pressed_seam(e, a, 2));
    e.set_controls_alt(alt);
    e.set_pad_dead_zone_left(left);
    e.set_pad_dead_zone_right(right);
    p
}

/// The player's update with the extenders on: JIP's three seams answering 0, 1 or nothing, xNVSE's
/// disabled controls one by one (running, aiming, jumping, waiting, V.A.T.S., the vanilla bits),
/// JIP's changed dead zones; the attack hold.
#[test]
fn game_update_player_update_extenders() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .inputs(&[Input::Of(PW_PRESSED_SEEDS), Input::Of(&PW_EXTENDER_CASES)])
        .setup(|e, case| {
            let p = pressed_world(e, case.word(0), case.word(1));
            vec![p, 0x3d88_8889]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// How often JohnnyGuitar's pre-update seam (`0x943748`) was asked in the pressed world.
const PW_JG_SEAM_CALLS: u32 = PW + 0x24;

/// JohnnyGuitar's pre-update seam: counted, folded into the hash, not answered.
fn jg_pre_update_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let n = e.mem.u32(PW_JG_SEAM_CALLS);
    e.mem.set_u32(PW_JG_SEAM_CALLS, n + 1);
    fold(e, HASH, 0x5ea0_0943, a);
    None
}

/// The player's update with JohnnyGuitar's events in (`Engine::jg_events`): its pre-update seam
/// (`0x943748`, right before the dialogue test) is asked where the translation asks it, once a
/// frame; with them out it is not asked.
#[test]
fn game_update_player_update_asks_the_jg_pre_update_seam() {
    Diff::new(entry!(0x0093_e860, player::update(u32, f32)))
        .players()
        .inputs(&[Input::Of(PW_PRESSED_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let p = pressed_world(e, case.word(0), 0);
            e.set_jg_events(case.word(1) != 0);
            e.on_site_for_test(0x0094_3748, jg_pre_update_seam);
            vec![p, 0x3d88_8889]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
    for on in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        let p = pressed_world(&mut e, 1, 0);
        e.set_jg_events(on);
        e.on_site_for_test(0x0094_3748, jg_pre_update_seam);
        e.call(0x0093_e860, &[p, 0x3d88_8889]);
        assert_eq!(e.mem.u32(PW_JG_SEAM_CALLS), u32::from(on));
    }
}

/// The pressed world reaches the extenders' arms, on the translation: each JIP seam is asked, each
/// extender case changes what some seed's update calls (so its arm is reached and read), and the
/// attack hold (`008a6840` or `00474a80`) is reached.
#[test]
fn game_update_player_update_extenders_reach_their_arms() {
    let run = |seed: u32, ext: u32| -> (u32, [u32; 3], bool) {
        let mut e = Engine::new_untyped_for_test();
        let p = pressed_world(&mut e, seed, ext);
        e.call(0x0093_e860, &[p, 0x3d88_8889]);
        (
            e.mem.u32(HASH),
            [0u32, 1, 2].map(|k| e.mem.u32(PW_SEAM_CALLS + 4 * k)),
            pw_seen(&e, 0x008a_6840) || pw_seen(&e, 0x0047_4a80),
        )
    };
    let runs: Vec<Vec<(u32, [u32; 3], bool)>> = (0..PW_EXTENDERS.len() as u32)
        .map(|ext| PW_PRESSED_SEEDS.iter().map(|&s| run(s, ext)).collect())
        .collect();
    let mut missed = vec![];
    if !runs[0].iter().any(|r| r.2) {
        missed.push("the attack hold".to_string());
    }
    for (ext, cases) in runs.iter().enumerate().skip(1) {
        if !cases.iter().zip(&runs[0]).any(|(r, off)| r.0 != off.0) {
            missed.push(format!("extender case {ext} changes nothing"));
        }
    }
    for k in 0..3 {
        if !runs[3].iter().any(|r| r.1[k] > 0) {
            missed.push(format!("JIP's seam {k} is never asked"));
        }
    }
    for answered in [1, 2] {
        if !runs[answered]
            .iter()
            .zip(&runs[3])
            .any(|(r, none)| r.0 != none.0)
        {
            missed.push(format!(
                "the seams' answer of case {answered} changes nothing"
            ));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// The player's step answered in place: with the player's slot 0x2f8 holding
/// `PlayerCharacter::Update` itself, `0086f940` calls the typed update directly with the seconds
/// times V.A.T.S.'s multiplier (the translation through the slot).
#[test]
fn game_update_player_update_through_its_slot() {
    Diff::new(entry!(0x0086_f940, frame::update_player(u32)))
        .players()
        .goes_by_address(STEP_OTHER)
        .ignore_calls(STEP_IN_PLACE)
        .ignore_calls(&[0x0055_0200])
        .inputs(&[
            Input::Of(&[1, 2, 3, 4]),
            Input::Of(&[0x3f80_0000, 0x3eaa_aaab]),
        ])
        .setup(|e, case| {
            player_world(e, case.word(0));
            pw_slots!(e, 0x1d0 P);
            e.mem.set_u32(PW_VT + 0x2f8, 0x0093_e860);
            e.mem.set_u32(KNOB_VATS, case.word(1));
            e.mem.set_u32(0x011f_6394 + 0xc, 0x3d08_8889);
            // An interior: the cell test ends the step after the update.
            e.mem.set_u8(PW_CELL + 0x24, 1);
            vec![e.mem.alloc(0x40)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

// ---- The controls.

/// The controls' world: [`player_world`]'s controls block, a gamepad active or not, the joysticks'
/// button test and bound key standing in.
fn controls_world(e: &mut Engine, seed: u32) -> u32 {
    player_world(e, seed);
    PW_CONTROLS
}

#[test]
fn game_update_controls() {
    Diff::new(entry!(0x00a2_4660, controls::control_state(u32, i32, u32) -> i32))
        .players()
        .inputs(&[
            Input::Of(&[0, 1, 5, 0xc, 0xe, 0x12, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[1, 2, 3, 4, 5, 6, 7, 8]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(2));
            vec![c, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_4560, controls::device_state(u32, i32, u8, u32) -> i32))
        .players()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 0xff]),
            Input::Of(&[0, 1, 8, 9, 0x10, 0x13, 0x1f, 0x20, 0x29]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[1, 2, 3]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(3));
            vec![c, case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_4180, controls::keyboard_state(u32, i32, u32) -> bool))
        .players()
        .inputs(&[
            Input::Of(&[0, 1, 0x29, 0xb7, 0xff]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(2));
            vec![c, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3a50, controls::mouse_state(u32, i32, u32) -> bool))
        .players()
        .inputs(&[
            Input::Of(&[0, 1, 2, 7, 8, 9]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0, 1, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(2));
            e.mem.set_u32(c + 0x1b4c, case.word(3) & 1);
            e.mem.set_u32(c + 0x1b2c, case.word(3));
            vec![c, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3e10, controls::gamepad_state(u32, i32, u32) -> bool))
        .players()
        .inputs(&[
            Input::Of(&[1, 4, 6, 0xe, 0x10, 0x11, 0x13, 0x14, 0x16, 0x17, 0x1c]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[1, 2, 3, 4, 5, 6]),
            // JIP's left dead zone: the exe's, or changed by `SetDeadZoneLS`.
            Input::Of(&[0x1ea9, 0x40]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(2));
            e.mem.set_u8(0x011f_35c8, u8::from(case.word(2) != 1));
            e.set_pad_dead_zone_left(case.word(3) as i32);
            vec![c, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_4080, controls::button_mask(u32, u32) -> u32))
        .players()
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])])
        .setup(|e, case| {
            let c = controls_world(e, 1);
            vec![c, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_4280, controls::set_control_held(u32, i32)))
        .players()
        .inputs(&[
            Input::Of(&[0, 1, 2, 5, 9, 0xc, 0xd]),
            Input::Of(&[1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0xffff_ffff, 0, 9000, 0x6978]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(1));
            // A joystick binding from 0x20 (a hat direction) for some controls, the first hat.
            let at = c + 0x1b94 + 2 * 0x1c + case.word(0);
            e.mem.set_u8(at, 0x20 + (case.word(1) % 8) as u8);
            e.mem.set_u32(c + 0x54, case.word(2));
            vec![c, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3d40, controls::gamepad_press(u32, i32)))
        .players()
        .inputs(&[
            Input::Of(&[1, 6, 0x10, 0x11, 0x13, 0x14, 0x16, 0x17, 0x1c, 0x1d]),
            Input::Of(&[1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(1));
            vec![c, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3390, controls::axis_value(u32, i32, u32) -> i32))
        .players()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3, 6, 7, 8, 10, 11]),
            Input::Of(&[1, 2, 3]),
        ])
        .setup(|e, case| {
            let c = controls_world(e, case.word(2));
            vec![c, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- The readers.

/// A setting or none.
fn setting_pass(diff: Diff) -> Diff {
    diff.inputs(&[Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, case| {
            player_world(e, case.word(1));
            e.mem.set_u32(0x0120_2800, 0x3f80_0000);
            let setting = if case.word(0) != 0 { PW_REFS } else { 0 };
            vec![setting]
        })
}

/// The player's world, no words.
fn singleton_pass(diff: Diff) -> Diff {
    diff.inputs(&[Input::Of(&[1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            player_world(e, case.word(0));
            vec![]
        })
}

/// The player with its bytes and words from the seed (a form's type, flags, a weapon's type and
/// ammunition per shot, a biped model's flags, the weight mode).
fn object_pass(diff: Diff) -> Diff {
    diff.inputs(&[Input::Of(PW_SEEDS)]).setup(|e, case| {
        let p = player_world(e, case.word(0));
        let r = mix(case.word(0));
        e.mem.set_u8(p + 0x4, r as u8);
        e.mem.set_u32(p + 0x8, r & 0x13);
        e.mem.set_u8(p + 0xf4, (r >> 8) as u8 % 5);
        e.mem.set_u8(p + 0x102, (r >> 16) as u8);
        e.mem.set_u32(p + 0x12c, r & 0x3000);
        e.mem.set_u32(p + 0x7bc, (r >> 4) % 3);
        vec![p]
    })
}

#[test]
fn game_update_readers() {
    Diff::new(entry!(0x0040_3e20, readers::setting_float(u32) -> u32))
        .players_of(0x0040_3e20)
        .pass(setting_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_8d60, readers::setting_byte(u32) -> u32))
        .players_of(0x0040_8d60)
        .pass(setting_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3df0, readers::setting_string(u32) -> u32))
        .players_of(0x0040_3df0)
        .pass(setting_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_3a70, readers::audio() -> u32))
        .players_of(0x0045_3a70)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_7fe0, readers::ticks() -> u32))
        .players_of(0x0045_7fe0)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_c670, readers::world_root() -> u32))
        .players_of(0x0045_c670)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_71d0, readers::platform_swap() -> bool))
        .players_of(0x004b_71d0)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_7210, readers::platform_swap_word() -> u32))
        .players_of(0x004b_7210)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_6c70, readers::world_flag() -> u8))
        .players_of(0x0045_6c70)
        .pass(singleton_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8310, readers::first_child(u32) -> u32))
        .players_of(0x0055_8310)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_af60, readers::third_person(u32) -> u8))
        .players_of(0x004e_af60)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_03d0, readers::control_flags(u32) -> u8))
        .players_of(0x005a_03d0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_1e50, readers::byte_658(u32) -> u8))
        .players_of(0x005a_1e50)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_21e0, readers::temporary_view(u32) -> bool))
        .players_of(0x0057_21e0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_1360, readers::weight_mode_one(u32) -> bool))
        .players_of(0x004d_1360)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_38e0, readers::is_moving(u32) -> bool))
        .players_of(0x0049_38e0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_97b0, readers::is_walking(u32) -> bool))
        .players_of(0x0049_97b0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9930, readers::setting_off(u32) -> bool))
        .players_of(0x004b_9930)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_5430, readers::word_8_set(u32) -> bool))
        .players_of(0x0052_5430)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4b60, readers::ammo_per_shot(u32) -> u8))
        .players_of(0x0052_4b60)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_50c0, readers::is_melee(u32) -> bool))
        .players_of(0x0064_50c0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d4a0, readers::flag_10(u32) -> bool))
        .players_of(0x0050_d4a0)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_d030, readers::biped_flag_2000(u32) -> bool))
        .players_of(0x004a_d030)
        .pass(object_pass)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7720, readers::controls(u32) -> u32))
        .players_of(0x0087_7720)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            player_world(e, case.word(0));
            vec![PW_MAIN]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_03f0, readers::controls_disabled(u32, u32) -> bool))
        .players_of(0x005a_03f0)
        .inputs(&[
            Input::Of(&[0, 1, 0x10, 0x40, 0x7f, 0x80]),
            Input::Of(&[1, 2, 3, 4]),
            // xNVSE's disabled controls: none, running only (not a vanilla bit), the vanilla bits,
            // one of them, the others.
            Input::Of(&[0, 0x800, 0x7f, 0x10, 0x2700]),
        ])
        .setup(|e, case| {
            let p = player_world(e, case.word(1));
            e.set_controls_alt(case.word(2));
            vec![p, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_b030, readers::set_animation_speed(u32, f32)))
        .players_of(0x0088_b030)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            player_world(e, 1);
            vec![UNI, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

/// The bodies this family's typed code answers in place or calls directly (its typed calls into
/// this family and the others, the readers it does in place, `PlayerCharacter::Update` through the
/// player's slot 0x2f8, `Controls::GetInstance`): none is wrapped by an extender (`extend.rs`'s
/// wraps and the game patches' areas: a wrap has to run, so its body goes by address) or in
/// `overridable.tsv` (a fix or a plugin may replace it).
#[test]
fn game_update_direct_bodies_are_not_wrapped() {
    let mut direct: Vec<u32> = (game_update::GAME_UPDATE.funcs)()
        .iter()
        .map(|(a, _)| *a)
        .collect();
    for list in [
        IN_PLACE,
        OTHER_FAMILIES,
        STEP_IN_PLACE,
        STEP_OTHER,
        PW_IN_PLACE,
        PW_OTHER,
        SB_IN_PLACE,
        SB_OTHER,
        CF_IN_PLACE,
        CF_OTHER,
        &[0x007f_df30, 0x0093_e860, 0x0043_fcd0][..],
    ] {
        direct.extend_from_slice(list);
    }
    let wrapped: Vec<u32> = engine_core::extend::all_wraps().map(|w| w.addr).collect();
    let held: Vec<u32> = direct
        .iter()
        .copied()
        .filter(|a| wrapped.contains(a))
        .collect();
    assert!(
        held.is_empty(),
        "bodies answered in place or called directly that an extender wraps: {held:08x?}"
    );
    let overridable: Vec<u32> = include_str!("../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    let replaced: Vec<u32> = direct
        .iter()
        .copied()
        .filter(|a| overridable.contains(a))
        .collect();
    assert!(
        replaced.is_empty(),
        "bodies answered in place or called directly that a fix or plugin may replace: \
         {replaced:08x?}"
    );
    // No seam (`extend.rs`'s SITES and the game patches' rows) inside any of these bodies, except
    // the family's kept ones, whose typed code calls `e.site` at the same point (typed_interface's
    // KEPT list). The body holding a seam is the translated function that starts nearest below it.
    const KEPT: &[u32] = &[
        0x0055_18a5,
        0x0086_fe75,
        0x0094_0998,
        0x0094_3279,
        0x0094_3748,
        0x0094_38f6,
        0x0096_4675,
    ];
    let e = Engine::new_untyped_for_test();
    let inside: Vec<(u32, u32)> = engine_core::extend::all_sites()
        .filter_map(|site| {
            let holder = (0..0x8000u32)
                .map(|back| site.addr.wrapping_sub(back))
                .find(|&start| e.is_translated(start))?;
            direct.contains(&holder).then_some((site.addr, holder))
        })
        .filter(|(seam, _)| !KEPT.contains(seam))
        .collect();
    assert!(
        inside.is_empty(),
        "seams inside bodies answered in place or called directly (seam, body): {inside:08x?}"
    );
    // The extenders' patches no table holds, inside a body of this family, and the typed body's
    // stand-in for each: xNVSE's `ModifyPlayerControlFlags` (a jump at `005a03f7`, in the
    // control flags' test `005a03f0`) is modelled by the mods' disabled controls
    // (`Engine::controls_alt`), which the typed body reads.
    const UNLISTED_PATCHES: &[(u32, u32, &str)] = &[(0x005a_03f7, 0x005a_03f0, "controls_alt()")];
    let readers = include_str!("../../engine-typed/src/game_update/readers.rs");
    for &(patch, body, model) in UNLISTED_PATCHES {
        assert!(
            direct.contains(&body),
            "{body:08x} (xNVSE's patch {patch:08x}) is no longer this family's body: drop the row"
        );
        let start = readers
            .find(&format!("// Typed from {body:08x}"))
            .unwrap_or_else(|| panic!("{body:08x}'s typed body is not in readers.rs"));
        let rest = &readers[start..];
        let end = rest[1..]
            .find("// Typed from ")
            .map_or(rest.len(), |n| n + 1);
        assert!(
            rest[..end].contains(model),
            "{body:08x}'s typed body no longer reads {model}, the stand-in for {patch:08x}"
        );
    }
}

/// The quick keys' toggle (control 0xe) with a state and the flags' bit 3 set: the bit cleared and
/// the answer 0, then set again for modes 0 and 1 (held, went down), not for 2 and 3.
#[test]
fn game_update_controls_quick_key_toggle() {
    Diff::new(entry!(0x00a2_4660, controls::control_state(u32, i32, u32) -> i32))
        .players()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            let c = controls_world(e, 1);
            // The keyboard binding of control 0xe: key 0x10, down now and up before (or the
            // reverse), the mouse's unbound; no gamepad.
            e.mem.set_u8(0x011f_35c8, 0);
            e.mem.set_u8(c + 0x1b94 + 0xe, 0x10);
            e.mem.set_u8(c + 0x1b94 + 0x1c + 0xe, 0xff);
            let (now, before) = if case.word(1) != 0 {
                (0x80, 0)
            } else {
                (0, 0x80)
            };
            e.mem.set_u8(c + 0x18f8 + 0x10, now);
            e.mem.set_u8(c + 0x19f8 + 0x10, before);
            e.mem
                .set_u16(c + 0x1b92, if case.word(2) != 0 { 0x0f } else { 0x07 });
            vec![c, 0xe, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------------------------
// Batch 4: the player's per-frame steps (`player_steps`), in the player's world with their own
// objects in its free words (+0x1200 on): a character controller and its bodies' holders, the
// action list, the picked and dropped references, the border regions and the player mover.

const ST_CONTROLLER_WORD: u32 = PW + 0x1200;
const ST_CONTROLLER: u32 = PW + 0x1210;
const ST_SUPPORT: u32 = PW + 0x1880;
const ST_STANDING: u32 = PW + 0x18c0;
const ST_BUMPED: u32 = PW + 0x1900;
const ST_NODES: u32 = PW + 0x1a00;
const ST_ACTIONS: u32 = PW + 0x1a80;
const ST_DROPPED: u32 = PW + 0x1b00;
const ST_PICKED: u32 = PW + 0x1b40;
const ST_REGIONS: u32 = PW + 0x1c00;
const ST_REGION_ITEMS: u32 = PW + 0x1c40;
const ST_REGION: u32 = PW + 0x1c80;
const ST_BORDERS: u32 = PW + 0x1d00;
const ST_MOVER: u32 = PW + 0x1e00;
const ST_SIDE: u32 = PW + 0x1f00;
/// The picked references' list (`011e0ae8`).
const ST_PICKER_LIST: u32 = 0x011e_0ae8;
/// The timers' floats: the turns and the action ages reach each side of 0, NaN and -0.
const ST_FLOATS: &[u32] = &[
    0x0000_0000,
    0x8000_0000,
    0x3f00_0000,
    0xbf80_0000,
    0x4000_0000,
    0x7fc0_0000,
    0x40c0_0000,
    0x4080_0000,
    0x7f80_0001,
];

/// The knobs of #1305's review (REVIEW-1305): the vector's z `00494390` writes and the scale
/// `00567400` answers (the height correction; the products the 24-bit and 53-bit roundings tell
/// apart), the slots 0x3e4 and 0x40c's answers (the temporary third person's end), the call at which
/// `004f8360` answers true (the border hit) and whether it did, slot 0x22c's answer (the restored
/// distance's copy), `009931c0`'s searching count, and the second picked and dropped reference's
/// vtable (slot 0x1d0 the opposite of the first's, so kept and removed references mix in one walk).
const ST_KNOB_Z: u32 = PW + 0x1f40;
const ST_KNOB_SCALE: u32 = PW + 0x1f44;
const ST_KNOB_3E4: u32 = PW + 0x1f48;
const ST_KNOB_40C: u32 = PW + 0x1f4c;
const ST_KNOB_BORDER: u32 = PW + 0x1f50;
const ST_BORDER_CALLS: u32 = PW + 0x1f54;
const ST_BORDER_HIT: u32 = PW + 0x1f58;
const ST_KNOB_22C: u32 = PW + 0x1f5c;
const ST_KNOB_SEARCH: u32 = PW + 0x1f60;
const ST_REF_VT: u32 = PW + 0xa000;
/// The z values: products the 24-bit and 53-bit roundings tell apart (1 + 2^-23 against a scale of
/// 1 - 2^-24 under 007f: the exe's offset 2^-23, the old f64 step 2^-24 + 2^-47), a negative one, a
/// denormal, a signalling NaN, and 0 (the gate's exit).
const ST_Z: &[u32] = &[
    0x3f80_0001,
    0x3fff_ffff,
    0xbf80_0003,
    0x0000_0003,
    0x7f80_0001,
    0,
];
/// The reference's scale (`00567400`): just below and above 1.0, 1.0 (the exit), a NaN.
const ST_SCALES: &[u32] = &[0x3f7f_ffff, 0x3f80_0001, 0x3f80_0000, 0x7fc0_0000];
/// The frame's seconds: 1/30, 1/60 and a denormal (a product with them is not exact).
const ST_SECONDS: &[u32] = &[0x3d08_8889, 0x3c88_8889, 0x0000_0005];

/// The opposite of the first reference's slot 0x1d0 (an `N` stand-in: the object or 0).
fn st_other_root(e: &mut Engine, a: &[u32]) -> Ret {
    fold(e, HASH, 0x5000_0f00, &[a[0]]);
    let r = mix(e.mem.u32(PW_SEED) ^ (0x5000_0000 | 0x1d0));
    ret(if r & 1 != 0 { 0 } else { UNI })
}

/// The player's world for `seed` with batch 4's objects; answers the player.
fn steps_world(e: &mut Engine, seed: u32) -> u32 {
    let p = player_world(e, seed);
    let r = |n: u32| mix(seed.wrapping_mul(0x0100_0193) ^ (0x0007_0000 + n));
    let float = |n: u32| ST_FLOATS[r(n) as usize % ST_FLOATS.len()];
    // The character controller (`009306d0` answers the word at ST_CONTROLLER_WORD) and its bodies:
    // the support (+0x60c), the standing (+0x630, sometimes the support's) and the bumped (+0x638).
    e.register(0x0093_06d0, |e, a| {
        pw_answer(e, a, 0x0093_06d0, K::At(ST_CONTROLLER_WORD))
    });
    let controller = if r(1) % 4 == 0 { 0 } else { ST_CONTROLLER };
    e.mem.set_u32(ST_CONTROLLER_WORD, controller);
    let body = |n: u32| if r(n) % 3 == 0 { 0 } else { UNI };
    e.mem.set_u32(ST_SUPPORT + 0xc, body(2));
    e.mem.set_u32(
        ST_STANDING + 0xc,
        if r(3) & 1 != 0 { body(2) } else { UNI2 },
    );
    e.mem.set_u32(ST_BUMPED + 0xc0, body(4));
    for (slot, holder, n) in [
        (0x60cu32, ST_SUPPORT, 5u32),
        (0x630, ST_STANDING, 6),
        (0x638, ST_BUMPED, 7),
    ] {
        let value = if r(n) % 5 == 0 { 0 } else { holder };
        e.mem.set_u32(ST_CONTROLLER + slot, value);
    }
    // The action list (+0x60c): up to four nodes, an empty item sometimes last, kinds 5, 8, 9 and
    // 3, timers on each side of 0, objects or none.
    let count = r(8) % 5;
    e.mem
        .set_u32(p + 0x60c, if count == 0 { 0 } else { ST_NODES });
    for i in 0..count {
        let node = ST_NODES + 8 * i;
        let action = ST_ACTIONS + 0x10 * i;
        let item = if i + 1 == count && r(9) % 4 == 0 {
            0
        } else {
            action
        };
        e.mem.set_u32(node, item);
        e.mem
            .set_u32(node + 4, if i + 1 < count { node + 8 } else { 0 });
        e.mem
            .set_u32(action, [5u32, 8, 9, 3][(r(10 + i) % 4) as usize]);
        e.mem.set_u32(action + 4, float(20 + i));
        e.mem
            .set_u32(action + 8, if r(30 + i) & 1 != 0 { UNI } else { 0 });
    }
    // The picked references (`011e0ae8`, its first node in place) and the dropped ones (+0x84c).
    for (head, more, n) in [
        (ST_PICKER_LIST, ST_PICKED, 40u32),
        (p + 0x84c, ST_DROPPED, 50),
    ] {
        let count = r(n) % 4;
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
        for i in 0..count {
            let node = if i == 0 { head } else { more + 8 * (i - 1) };
            // An empty item only on the dropped list (its walk tests it; the picked walk does not).
            let item = if n == 50 && r(n + 1 + i) % 5 == 0 {
                0
            } else {
                PW_REFS + 0x100 * (i % 2)
            };
            e.mem.set_u32(node, item);
            e.mem
                .set_u32(node + 4, if i + 1 < count { more + 8 * i } else { 0 });
        }
    }
    // The border regions (+0x7b0): an array (`00658930` +0xa count, `00877a30` +4 items) of
    // regions (+8 flags for `00440d80`) with their border lists (`00441110`).
    e.mem.set_u8(p + 0x79c, u8::from(r(60) % 4 == 0));
    let regions = if r(61) % 3 == 0 { 0 } else { ST_REGIONS };
    e.mem.set_u32(p + 0x7b0, regions);
    let region_count = r(62) % 3;
    e.mem.set_u32(ST_REGIONS + 4, ST_REGION_ITEMS);
    e.mem.set_u16(ST_REGIONS + 0xa, region_count as u16);
    for i in 0..region_count {
        let region = ST_REGION + 0x20 * i;
        e.mem.set_u32(ST_REGION_ITEMS + 4 * i, region);
        e.mem
            .set_u32(region + 8, if r(63 + i) & 1 != 0 { 0x20 } else { 0 });
        let borders = ST_BORDERS + 0x20 * i;
        for at in [0x10u32, 0x14, 0x18, 0x1c] {
            e.mem
                .set_u32(region + at, if r(66 + i) % 3 == 0 { 0 } else { borders });
        }
        e.mem.set_u32(borders, UNI);
        e.mem.set_u32(
            borders + 4,
            if r(69 + i) & 1 != 0 { borders + 8 } else { 0 },
        );
        e.mem.set_u32(borders + 8, UNI2);
        e.mem.set_u32(borders + 12, 0);
    }
    // The combat group and timer, the greeting and its timer, the counter-attack timer.
    e.mem
        .set_u32(p + 0xd64, if r(70) & 1 != 0 { UNI } else { 0 });
    e.mem.set_u32(p + 0xd6c, float(71));
    e.mem.set_u8(p + 0x6cc, (r(72) & 1) as u8);
    e.mem.set_u32(p + 0x6d0, float(73));
    e.mem.set_u32(p + 0xe28, float(74));
    e.mem.set_u32(p + 0x10c, float(75));
    e.mem.set_f64(0x0102_0998, 5.0);
    // The views: the temporary ones and their switch-backs, the first-person model and animation,
    // the vanity and camera-switch flags, the restored distance (sometimes a signalling NaN).
    for (n, field) in [0x64au32, 0x64c, 0x64d, 0x64e, 0x64f, 0x650]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u8(p + field, (r(80 + n as u32) & 1) as u8);
    }
    e.mem
        .set_u32(p + 0x694, if r(90) & 1 != 0 { UNI } else { 0 });
    e.mem
        .set_u32(p + 0x690, if r(91) & 1 != 0 { UNI2 } else { 0 });
    for (n, flag) in [
        0x011e_07b8u32,
        0x011e_07b9,
        0x011f_21d0,
        0x011f_21d1,
        0x011e_0780,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u8(flag, u8::from(r(92 + n as u32) % 3 == 0));
    }
    e.mem.set_u32(0x011c_d618, float(97));
    e.mem.set_u32(0x011c_df2c, float(98));
    e.mem.set_u8(0x011e_08e4, u8::from(r(99) % 4 != 0));
    e.mem.set_u32(0x011c_3ea8, r(100) % 3);
    e.mem
        .set_u32(0x011f_2250 + 8, [4u32, 0, 1][(r(101) % 3) as usize]);
    e.mem
        .set_u32(0x011f_21cc, if r(102) & 1 != 0 { p } else { 0 });
    e.mem.set_u32(p + 0x414, r(103));
    e.mem.set_u32(p + 0x688, r(104));
    // The player mover: its actor (the player), side vector, move mode, last turn, turn time.
    e.mem.set_u32(ST_MOVER + 0x28, p);
    e.mem.set_u32(ST_MOVER + 0x94, r(110) & 0x7ff);
    e.mem.set_u32(ST_MOVER + 0x98, r(111) & 0x30);
    e.mem.set_u32(ST_MOVER + 0x9c, float(112));
    for k in 0..3u32 {
        e.mem.set_u32(ST_SIDE + 4 * k, float(113 + k));
    }
    // REVIEW-1305 M1: the height correction of `008885e0` reached. `00494390` writes the vector's z
    // (the knob), `00567400` answers the scale (the knob: z by the seed modulo 6, the scale by the
    // seed over 6, so seeds 1 to 24 hold every pair), the copied vector `011f426c` is not zero, and
    // the frame's seconds vary.
    e.mem.set_u32(ST_KNOB_Z, ST_Z[(seed % 6) as usize]);
    e.mem
        .set_u32(ST_KNOB_SCALE, ST_SCALES[((seed / 6) % 4) as usize]);
    e.register(0x0049_4390, |e, a| {
        let answer = pw_answer(e, a, 0x0049_4390, K::Z);
        let z = e.mem.u32(ST_KNOB_Z);
        e.mem.set_u32(a[1].wrapping_add(8), z);
        answer
    });
    e.register(0x0056_7400, |e, a| {
        let answer = pw_answer(e, a, 0x0056_7400, K::Z);
        let scale = e.mem.u32(ST_KNOB_SCALE);
        Ret {
            eax: scale,
            st0: f64::from(f32::from_bits(scale)),
            ..answer
        }
    });
    for k in 0..3u32 {
        e.mem.set_u32(0x011f_426c + 4 * k, float(120 + k));
    }
    e.mem
        .set_u32(0x011f_6394 + 0xc, ST_SECONDS[(r(123) % 3) as usize]);
    // M2: the temporary third person's end (slot 0x3e4 -1 and slot 0x40c 0 with +0x64d set and both
    // vanity bytes clear) in a third of the seeds, each slot's answer on its own in the others; the
    // border region's hit at the first or the second test, or none.
    let third_end = r(130) % 3 == 0;
    e.mem.set_u32(
        ST_KNOB_3E4,
        if third_end || r(131) & 1 != 0 {
            0xffff_ffff
        } else {
            7
        },
    );
    e.mem.set_u32(
        ST_KNOB_40C,
        if third_end || r(132) & 1 != 0 { 0 } else { UNI },
    );
    if third_end {
        e.mem.set_u8(p + 0x64d, 1);
        e.mem.set_u8(0x011e_07b8, 0);
        e.mem.set_u8(0x011e_07b9, 0);
    }
    e.register(PW_SLOT_FN + 0x3e4, |e, a| {
        pw_answer(e, a, 0x5000_0000 | 0x3e4, K::At(ST_KNOB_3E4))
    });
    e.register(PW_SLOT_FN + 0x40c, |e, a| {
        pw_answer(e, a, 0x5000_0000 | 0x40c, K::At(ST_KNOB_40C))
    });
    e.mem.set_u32(ST_KNOB_BORDER, r(133) % 3);
    e.register(0x004f_8360, |e, a| {
        let calls = e.mem.u32(ST_BORDER_CALLS);
        e.mem.set_u32(ST_BORDER_CALLS, calls + 1);
        let hit = calls == e.mem.u32(ST_KNOB_BORDER);
        if hit {
            e.mem.set_u32(ST_BORDER_HIT, 1);
        }
        let answer = pw_answer(e, a, 0x004f_8360, K::Z);
        Ret {
            eax: u32::from(hit),
            ..answer
        }
    });
    // M3: the second picked and dropped reference answers slot 0x1d0 the other way, so one walk
    // keeps one and removes the other; the picked list's keep test (`00962950`) answers as before.
    for slot in (0..0x800u32).step_by(4) {
        let word = e.mem.u32(PW_VT + slot);
        e.mem.set_u32(ST_REF_VT + slot, word);
    }
    e.register(PW_SLOT_FN + 0xf00, st_other_root);
    e.mem.set_u32(ST_REF_VT + 0x1d0, PW_SLOT_FN + 0xf00);
    e.mem.set_u32(PW_REFS + 0x100, ST_REF_VT);
    // L3: slot 0x22c answers true (the camera's distance restored) in a quarter of the seeds, and
    // then the distance is a signalling NaN.
    let restore_nan = r(134) % 4 == 0;
    e.mem
        .set_u32(ST_KNOB_22C, u32::from(restore_nan || r(135) % 8 == 0));
    if restore_nan {
        e.mem.set_u32(0x011c_d618, 0x7f80_0001);
    }
    e.register(PW_SLOT_FN + 0x22c, |e, a| {
        pw_answer(e, a, 0x5000_0000 | 0x22c, K::At(ST_KNOB_22C))
    });
    // N4: the weapon data getter answers an object or 0, the controller's reference reader 0
    // sometimes, and the searching count `009931c0` writes is the count it answers in half the
    // seeds (+0xdf1 set) and one more in the others.
    pw_standins!(e, 0x0050_4e60 N, 0x0056_f930 N);
    e.mem.set_u32(ST_KNOB_SEARCH, r(136) & 1);
    e.register(0x0099_31c0, |e, a| {
        let answer = pw_answer(e, a, 0x0099_31c0, K::C);
        let count = answer.eax.wrapping_add(e.mem.u32(ST_KNOB_SEARCH));
        e.mem.set_u32(a[2], count);
        answer
    });
    p
}

/// The steps' Diffs: [`PlayerPass::players`] with the readers they call at their own level by
/// typed call (the reference's position, the family's readers) compared, and the controller's
/// bodies' readers done in place.
trait StepsPass {
    fn player_steps(self) -> Diff;
}

impl StepsPass for Diff {
    fn player_steps(self) -> Diff {
        let in_place: Vec<u32> = PW_IN_PLACE
            .iter()
            .copied()
            .filter(|a| ![0x0043_6aa0, 0x004e_af60, 0x0050_d4a0].contains(a))
            .collect();
        // The leaf word reader (`0044ddc0`) the other families' typed code reaches: the leaf
        // family's own tests run it.
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(PW_OTHER)
            .goes_by_address(&[0x0044_ddc0])
            .goes_by_address(CELL_WORLD_SPACE)
            .ignore_calls(&in_place)
    }
}

#[test]
fn game_update_steps_readers() {
    Diff::new(entry!(0x0095_0a60, player_steps::animation(u32, u8) -> u32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| vec![steps_world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_0b60, player_steps::player_3d(u32) -> u32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_42a0, player_steps::float_10c(u32) -> f32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_4320, player_steps::word_688(u32) -> u32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_43a0, player_steps::counter_attack_timer(u32) -> f32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_4430, player_steps::flag_20000(u32) -> bool))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_4910, player_steps::set_flag_400000(u32, u8)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let p = steps_world(e, case.word(0));
            e.mem.set_u32(p + 8, mix(case.word(0)));
            vec![p, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn game_update_steps_actions() {
    Diff::new(entry!(
        0x0096_3e00,
        player_steps::remove_player_action(u32, u32, u32)
    ))
    .player_steps()
    .inputs(&[
        Input::Of(PW_SEEDS),
        Input::Of(&[5, 8, 9, 3]),
        Input::Of(&[0, UNI]),
    ])
    .setup(|e, case| vec![steps_world(e, case.word(0)), case.word(1), case.word(2)])
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_3bf0, player_steps::age_actions(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_2d00, player_steps::update_picked(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_2350, player_steps::activate_dropped(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn game_update_steps_controller_bodies() {
    Diff::new(entry!(0x0096_7950, player_steps::standing_reference(u32) -> u32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_7a00, player_steps::bumped_reference(u32) -> u32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_78a0, player_steps::standing_on_furniture(u32) -> bool))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn game_update_steps_border_and_combat() {
    Diff::new(entry!(0x0094_7b10, player_steps::check_border_region(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0094_7c90,
        player_steps::set_last_good_position(u32)
    ))
    .player_steps()
    .inputs(&[Input::Of(PW_SEEDS)])
    .setup(|e, case| vec![steps_world(e, case.word(0))])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_44d0,
        player_steps::update_player_combat(u32, f32)
    ))
    .player_steps()
    .inputs(&[
        Input::Of(PW_SEEDS),
        Input::Of(&[0x3d88_8889, 0xbf80_0000, 0x7fc0_0000]),
    ])
    .setup(|e, case| vec![steps_world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_3ce0, player_steps::reset_greet(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_3d00, player_steps::greet_timeout(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_3d40, player_steps::greet_timer(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_4cc0, player_steps::below_value_2e(u32) -> bool))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_ac20, player_steps::actor_value_sum(u32, u32) -> i32))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS), Input::Of(&[0x2e, 0x10])])
        .setup(|e, case| vec![steps_world(e, case.word(0)) + 0xa4, case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn game_update_steps_views() {
    Diff::new(entry!(
        0x0095_0530,
        player_steps::update_temp_first_person(u32)
    ))
    .player_steps()
    .inputs(&[Input::Of(PW_SEEDS)])
    .setup(|e, case| vec![steps_world(e, case.word(0))])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_03d0,
        player_steps::update_temp_third_person(u32)
    ))
    .player_steps()
    .inputs(&[Input::Of(PW_SEEDS)])
    .setup(|e, case| vec![steps_world(e, case.word(0))])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_0110, player_steps::set_first_person(u32, u8) -> bool))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| vec![steps_world(e, case.word(0)), case.word(1)])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_0930, player_steps::update_animations(u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| vec![steps_world(e, case.word(0))])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn game_update_steps_mover_and_movement() {
    Diff::new(entry!(0x009e_a570, player_steps::set_side(u32, u32)))
        .player_steps()
        .inputs(&[Input::Of(PW_SEEDS)])
        .setup(|e, case| {
            steps_world(e, case.word(0));
            vec![ST_MOVER, ST_SIDE]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_a2f0,
        player_steps::update_turn_timer(u32, f32)
    ))
    .player_steps()
    .inputs(&[
        Input::Of(PW_SEEDS),
        Input::Of(&[0x3d88_8889, 0x4000_0000, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        steps_world(e, case.word(0));
        vec![ST_MOVER, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_a3e0, player_steps::force_move_mode(u32, u32)))
        .player_steps()
        .inputs(&[
            Input::Of(PW_SEEDS),
            Input::Of(&[0, 0x10, 0x400, 0x430, 0x21]),
        ])
        .setup(|e, case| {
            steps_world(e, case.word(0));
            vec![ST_MOVER, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_85e0,
        player_steps::update_animation_movement(u32, u32, f32)
    ))
    .player_steps()
    .inputs(&[
        Input::Of(PW_SEEDS),
        Input::Of(&[0, UNI, UNI2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let p = steps_world(e, case.word(0));
        // The player, or another actor (the universal object).
        let this = if case.word(2) == 0 { p } else { UNI };
        vec![this, case.word(1), 0x3d88_8889]
    })
    .run()
    .assert_same();
}

/// REVIEW-1305 M1: `008885e0`'s height correction over every z and scale pair and the three frame
/// seconds, the rescale gate open (slot 0x214 answers kind 3, the animation not the first-person
/// one): the product rounded to 24 bits first, the difference, the height and `00575b70`'s float.
#[test]
fn game_update_steps_movement_offset() {
    Diff::new(entry!(
        0x0088_85e0,
        player_steps::update_animation_movement(u32, u32, f32)
    ))
    .player_steps()
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Of(ST_Z),
        Input::Of(ST_SCALES),
        Input::Of(ST_SECONDS),
    ])
    .setup(|e, case| {
        let p = steps_world(e, case.word(0));
        e.mem.set_u32(ST_KNOB_Z, case.word(1));
        e.mem.set_u32(ST_KNOB_SCALE, case.word(2));
        e.mem.set_u32(0x011f_6394 + 0xc, case.word(3));
        e.mem.set_u32(p + 0x690, UNI2);
        e.register(PW_SLOT_FN + 0x214, |e, a| {
            fold(e, HASH, 0x5000_0214, &[a[0]]);
            ret(3)
        });
        vec![p, UNI, 0x3d88_8889]
    })
    .run()
    .assert_same();
}

/// The steps' worlds reach the arms REVIEW-1305 found unreached, each in some seed: the temporary
/// third person's end, the border region's hit, a picked walk that keeps a reference before one it
/// removes (the restart re-tests it) and a dropped walk that keeps a reference before one it
/// removes, `00575b70` in the animation movement, and the restored camera distance copied from a
/// signalling NaN (quieted).
#[test]
fn game_update_steps_reach_their_arms() {
    let mut rows = [0u32; 6];
    for &seed in PW_SEEDS {
        let world = |e: &mut Engine| steps_world(e, seed);
        let mut e = Engine::new_untyped_for_test();
        let p = world(&mut e);
        let before = e.mem.u8(p + 0x64d);
        e.call(0x0095_03d0, &[p]);
        rows[0] += u32::from(before != 0 && e.mem.u8(p + 0x64d) == 0);
        let mut e = Engine::new_untyped_for_test();
        let p = world(&mut e);
        e.call(0x0094_7b10, &[p]);
        rows[1] += e.mem.u32(ST_BORDER_HIT);
        // The walks' lists as built: which entries a walk keeps and which it removes.
        let mut e = Engine::new_untyped_for_test();
        let p = world(&mut e);
        let first_root = mix(seed ^ (0x5000_0000 | 0x1d0)) & 1 != 0;
        let keeps = mix(seed ^ 0x0096_2950) & 1 != 0;
        let entries = |e: &Engine, head: u32| {
            let mut out = Vec::new();
            let mut node = head;
            while node != 0 && (e.mem.u32(node) != 0 || e.mem.u32(node + 4) != 0) {
                out.push(e.mem.u32(node));
                node = e.mem.u32(node + 4);
            }
            out
        };
        let rooted = |item: u32| item != 0 && ((item == PW_REFS) == first_root);
        let kept_then_removed = |kept: &dyn Fn(u32) -> bool, list: &[u32]| {
            list.iter()
                .enumerate()
                .any(|(i, a)| kept(*a) && list[i + 1..].iter().any(|b| *b != 0 && !kept(*b)))
        };
        let picked = entries(&e, ST_PICKER_LIST);
        rows[2] += u32::from(kept_then_removed(&|a| rooted(a) && keeps, &picked));
        let dropped = entries(&e, p + 0x84c);
        rows[3] += u32::from(kept_then_removed(&|a| a != 0 && !rooted(a), &dropped));
        let mut e = Engine::new_untyped_for_test();
        let p = world(&mut e);
        e.call(0x0088_85e0, &[p, UNI, 0x3d88_8889]);
        rows[4] += u32::from(pw_seen(&e, 0x0057_5b70));
        let mut e = Engine::new_untyped_for_test();
        let p = world(&mut e);
        e.call(0x0095_0110, &[p, 0]);
        rows[5] += u32::from(e.mem.u32(0x011e_0b5c) == 0x7fc0_0001);
    }
    assert!(
        rows.iter().all(|n| *n > 0),
        "rows reached in no seed (third person's end, border hit, picked kept then removed, \
         dropped kept then removed, 00575b70, NaN distance): {rows:?}"
    );
}

// ---- The scripts' block tests (script_blocks.rs).

/// The block tests' world (see [`sb_world`]): the hash and the stand-ins' marks, slot 0x168's and
/// `operator new`'s counts, the knobs, the result's `double`, the command words passed through,
/// the reference (its vtable, its action flags as the extra data stand-ins keep them), the event
/// list (its action list, its effect block), the action `005a90b0` finds, a plain form, a list
/// form with its nodes and entries (their vtable), the running script, slot 0x168's pointers and
/// `operator new`'s blocks.
const SB: u32 = 0x0304_0000;
const SB_HASH: u32 = SB;
const SB_SEEN: u32 = SB + 4;
const SB_COUNT: u32 = SB + 8;
const SB_ALLOCS: u32 = SB + 0xc;
const SB_KNOBS: u32 = SB + 0x10;
const SB_RESULT: u32 = SB + 0x20;
const SB_WORDS: u32 = SB + 0x40;
const SB_REF: u32 = SB + 0x100;
const SB_FLAGS: u32 = SB + 0x1f0;
const SB_REF_VT: u32 = SB + 0x200;
const SB_EVENTS: u32 = SB + 0x300;
const SB_ACTIONS: u32 = SB + 0x320;
const SB_EFFECT: u32 = SB + 0x340;
const SB_ACTION: u32 = SB + 0x380;
const SB_FORM: u32 = SB + 0x3c0;
const SB_LIST_FORM: u32 = SB + 0x400;
const SB_NODES: u32 = SB + 0x480;
const SB_ITEMS: u32 = SB + 0x500;
const SB_ITEM_VT: u32 = SB + 0x600;
const SB_SCRIPT: u32 = SB + 0x700;
const SB_PTRS: u32 = SB + 0x780;
const SB_HEAP: u32 = SB + 0x800;
/// The vtable slots' stand-ins.
const SB_FN: u32 = 0x00ff_a000;
/// An extender's block routine in the extenders' code range, where JIP LN's `MenuMode` routine
/// sits (`jip::overrides` writes it into the `MenuMode` record): not one of the exe's handlers.
const SB_ROUTINE: u32 = engine_core::extend::ROUTINE_BASE + 0x1100;
/// The exe's block table (`g_eventBlockCommandInfos`, `0118e2f0`): the handler word (+0x18) of
/// each of its 38 records, read from the exe. Types 13 and 14 have none; 28 and 29
/// (`OnActorEquip`, `OnActorUnequip`) share 4's and 5's. 34 handlers in all.
const SB_TABLE: [u32; 38] = [
    0x005c_42a0,
    0x005c_4240,
    0x005c_a3f0,
    0x005c_a200,
    0x005c_a2d0,
    0x005c_a330,
    0x005c_a390,
    0x005c_a950,
    0x005c_a670,
    0x005c_a6e0,
    0x005c_a800,
    0x005c_a8d0,
    0x005c_a930,
    0,
    0,
    0x005c_a9b0,
    0x005c_aa20,
    0x005c_42e0,
    0x005c_4320,
    0x005c_4360,
    0x005c_aa90,
    0x005c_ab00,
    0x005c_ab60,
    0x005c_a260,
    0x005c_abd0,
    0x005c_a860,
    0x005c_ac40,
    0x005c_acb0,
    0x005c_a2d0,
    0x005c_a330,
    0x005c_ab30,
    0x005c_a540,
    0x005c_a570,
    0x005c_a5a0,
    0x005c_a5d0,
    0x005c_a600,
    0x005c_a510,
    0x005c_a470,
];
/// The bytes the block tests read: `GameMode`'s (`005c42d0`) and the menu mode's "top menu only".
const SB_GAME_MODE_OFF: u32 = 0x011d_ea2d;
const SB_TOP_ONLY: u32 = 0x011c_ab24;

/// The one-instruction readers the typed block tests do in place.
const SB_IN_PLACE: &[u32] = &[
    0x005d_43c0,
    0x0040_1170,
    0x005c_42d0,
    0x005c_a4f0,
    0x0055_9450,
    0x0068_15c0,
    0x0072_6070,
    0x0082_56d0,
    0x0050_0940,
];

/// The other families' functions the block tests reach (the event list's walk, the action flags,
/// the menu mode tests): by address here, standing in.
const SB_OTHER: &[u32] = &[
    0x005a_90b0,
    0x0041_b3a0,
    0x0041_b470,
    0x0070_2360,
    0x0070_2450,
    0x0070_2680,
];

/// The block tests' seeds: 68 worlds, each knob a bit field of `mix(seed)` (see [`sb_world`]):
/// 1 to 64, and four picked for `OnHitWith`'s walk over a list form (REVIEW-1320 L1): 102 and 248
/// (two entries that both ask for form 0 with no action for it yet: the first adds one, the
/// second finds it; 27 does too), 265 and 421 (the second entry's action matches).
const SB_SEEDS: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 102, 248, 265, 421,
];

/// The marks the stand-ins leave in [`SB_SEEN`] (the reach test reads them).
const SEEN_PARSE: u32 = 1;
const SEEN_FIND: u32 = 1 << 1;
const SEEN_NEW: u32 = 1 << 2;
const SEEN_LIST_MADE: u32 = 1 << 3;
const SEEN_ADD_HEAD: u32 = 1 << 4;
const SEEN_HAS_ACTION: u32 = 1 << 5;
const SEEN_CLEAR: u32 = 1 << 6;
const SEEN_OPEN_STATE: u32 = 1 << 7;
const SEEN_ADD_CHANGE: u32 = 1 << 8;
const SEEN_REMOVE_CHANGE: u32 = 1 << 9;
const SEEN_IN_MENU: u32 = 1 << 10;
const SEEN_TOP: u32 = 1 << 11;
const SEEN_VISIBLE: u32 = 1 << 12;
const SEEN_TRACE: u32 = 1 << 13;
const SEEN_SLOT_168: u32 = 1 << 14;
const SEEN_SLOT_168_THIRD: u32 = 1 << 15;
const SEEN_ENTRY: u32 = 1 << 16;
const SEEN_SCOPE: u32 = 1 << 17;
const SEEN_SECOND_ENTRY: u32 = 1 << 18;
/// The list's add linked a node after a taken head; the event list's walk found an action this
/// run added (one in `operator new`'s blocks).
const SEEN_ADD_LINKED: u32 = 1 << 19;
const SEEN_FOUND_ADDED: u32 = 1 << 20;
/// The extender's block routine ran (the runner's test; not a reach mark).
const SEEN_ROUTINE: u32 = 1 << 21;

/// Leaves a stand-in's mark in [`SB_SEEN`].
fn sb_mark(e: &mut Engine, seen: u32) {
    let marks = e.mem.u32(SB_SEEN) | seen;
    e.mem.set_u32(SB_SEEN, marks);
}

/// Folds a stand-in's words into [`SB_HASH`] and leaves its mark.
fn sb_fold(e: &mut Engine, tag: u32, seen: u32, words: &[u32]) {
    fold(e, SB_HASH, tag, words);
    sb_mark(e, seen);
}

/// The knob `bits` wide at bit `at` of the case's knob word.
fn sb_knob(e: &Engine, at: u32, bits: u32) -> u32 {
    (e.mem.u32(SB_KNOBS) >> at) & ((1 << bits) - 1)
}

/// The block tests' world for `seed`, and the eight command words: the parameter list, the
/// script's data, the reference, its container, the running script, the event list, the result
/// and the data's offset (the four the handlers only hand on are words in [`SB_WORDS`]). The
/// knobs, bit fields of `r = mix(seed)`: whether the parser answers true (bits 0-1, three in
/// four) and what it leaves in the local (bits 2-3: 0, the plain form, the list form, nothing
/// written); no reference (bits 4-5 zero, unless `with_reference`), no event list (bits 6-7
/// zero), actions in the action list for the plain form, form 0 and the list form (bit 8, their
/// flags all of `q`), the action list made already (bit 9; the stand-ins of its walk and its add
/// at the head do what the exe's bodies do, so an action added is found on the next ask),
/// `operator new` answering 0 for the action list (bit 10), an effect block (bit 11) and its two
/// bytes (12, 13), no script (bits 14-15 zero) and its byte +0x29 (16), slot 0x168's three
/// answers (bits 17-22, two each: none, a pointer to 0, a pointer to a word, another pointer to
/// 0), the menu mode
/// tests' answers (23 in menu mode, 24 top, 25 visible), the bytes "top menu only" (26) and
/// `GameMode`'s (27), the trace byte (bits 28-29 both set), the original open state (30). From
/// `q = mix(r)`: the actions' flags (all of `q`) and the reference's action flags (bits 0-3);
/// from `q2`: the list form's entries (`q2 % 5`), their slot 0xe4's answers, the result's
/// `double` before (2.0, a signalling NaN, -0.0 or 1.0) and an action in the action list for the
/// list form's second entry (bit 12, its flags `q` turned left by 16).
fn sb_world(e: &mut Engine, seed: u32, with_reference: bool) -> Vec<u32> {
    e.map(SB, 0x1000);
    e.map(0x011c_a000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    let r = mix(seed);
    let q = mix(r);
    let q2 = mix(q ^ 0x5bd1_e995);
    e.mem.set_u32(SB_KNOBS, r);
    let reference = if (r >> 4) & 3 == 0 && !with_reference {
        0
    } else {
        SB_REF
    };
    let event_list = if (r >> 6) & 3 == 0 { 0 } else { SB_EVENTS };
    let script = if (r >> 14) & 3 == 0 { 0 } else { SB_SCRIPT };
    // The reference and its slots.
    e.mem.set_u32(SB_REF, SB_REF_VT);
    e.mem.set_u32(SB_FLAGS, q & 0xf);
    for slot in [0x48u32, 0x4c, 0x168] {
        e.mem.set_u32(SB_REF_VT + slot, SB_FN + slot);
    }
    e.register(SB_FN + 0x48, |e, a| {
        sb_fold(e, 0x48, SEEN_ADD_CHANGE, &[a[0], a[1]]);
        ret(0)
    });
    e.register(SB_FN + 0x4c, |e, a| {
        sb_fold(e, 0x4c, SEEN_REMOVE_CHANGE, &[a[0], a[1]]);
        ret(0)
    });
    e.mem.set_u32(SB_PTRS + 4, SB_PTRS);
    e.register(SB_FN + 0x168, |e, a| {
        let k = e.mem.u32(SB_COUNT);
        e.mem.set_u32(SB_COUNT, k + 1);
        let seen = if k == 2 {
            SEEN_SLOT_168_THIRD
        } else {
            SEEN_SLOT_168
        };
        sb_fold(e, 0x168, seen, &[a[0], k]);
        // Only the first call answers none: the exe reads through the later answers unchecked.
        ret(match sb_knob(e, 17 + 2 * (k % 3), 2) {
            0 if k == 0 => 0,
            1 => SB_PTRS,
            2 => SB_PTRS + 4,
            _ => SB_PTRS + 8,
        })
    });
    // The event list: its action list word and its effect block. The actions (a form and its
    // flags): for the plain form, form 0, the list form and the list form's second entry. The
    // action list, a simple list (item, next) whose head is the list itself, holds those the
    // knobs choose, in that order.
    let actions = if (r >> 9) & 1 != 0 { SB_ACTIONS } else { 0 };
    e.mem.set_u32(SB_EVENTS + 8, actions);
    if (r >> 11) & 1 != 0 {
        e.mem.set_u32(SB_EVENTS + 0x10, SB_EFFECT);
    }
    e.mem.set_u8(SB_EFFECT, ((r >> 12) & 1) as u8);
    e.mem.set_u8(SB_EFFECT + 1, ((r >> 13) & 1) as u8);
    let mut held = Vec::new();
    for (i, (form, flags)) in [
        (SB_FORM, q),
        (0, q),
        (SB_LIST_FORM, q),
        (SB_ITEMS + 0x10, q.rotate_left(16)),
    ]
    .into_iter()
    .enumerate()
    {
        let action = SB_ACTION + 8 * i as u32;
        e.mem.set_u32(action, form);
        e.mem.set_u32(action + 4, flags);
        let chosen = if i < 3 {
            (r >> 8) & 1 != 0
        } else {
            (q2 >> 12) & 1 != 0
        };
        if chosen {
            held.push(action);
        }
    }
    if actions != 0 {
        for (i, &action) in held.iter().enumerate() {
            let node = SB_ACTIONS + 8 * i as u32;
            let next = if i + 1 < held.len() { node + 8 } else { 0 };
            e.mem.set_u32(node, action);
            e.mem.set_u32(node + 4, next);
        }
    }
    // The forms: a plain one and a list of `q2 % 5` entries, each answering slot 0xe4 with its
    // byte +8.
    e.mem.set_u8(SB_FORM + 4, 0x2a);
    e.mem.set_u8(SB_LIST_FORM + 4, 0x55);
    let count = q2 % 5;
    let mut node = SB_LIST_FORM + 0x18;
    for i in 0..count {
        let item = SB_ITEMS + 0x10 * i;
        e.mem.set_u32(item, SB_ITEM_VT);
        e.mem.set_u8(item + 8, ((q2 >> (3 + i)) & 1) as u8);
        let next = if i + 1 < count { SB_NODES + 8 * i } else { 0 };
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    e.mem.set_u32(SB_ITEM_VT + 0xe4, SB_FN + 0xe4);
    e.register(SB_FN + 0xe4, |e, a| {
        let seen = if a[0] == SB_ITEMS {
            SEEN_ENTRY
        } else {
            SEEN_SECOND_ENTRY
        };
        sb_fold(e, 0xe4, seen, &[a[0]]);
        ret(u32::from(e.mem.u8(a[0] + 8)))
    });
    e.mem.set_u8(SB_SCRIPT + 0x29, ((r >> 16) & 1) as u8);
    e.mem.set_u8(SB_TOP_ONLY, ((r >> 26) & 1) as u8);
    e.mem.set_u8(SB_GAME_MODE_OFF, ((r >> 27) & 1) as u8);
    let tls = e.tls();
    e.mem.set_u8(tls + 0x268, u8::from((r >> 28) & 3 == 3));
    let before: u64 = match (q2 >> 8) & 3 {
        0 => 0x4000_0000_0000_0000,
        1 => 0x7ff4_0000_0000_0001,
        2 => 0x8000_0000_0000_0000,
        _ => 0x3ff0_0000_0000_0000,
    };
    e.mem.set_u32(SB_RESULT, before as u32);
    e.mem.set_u32(SB_RESULT + 4, (before >> 32) as u32);
    // `Script::ParseParameters`: the parser's answer, the argument left in the local (the eighth
    // word, a stack address: not folded).
    e.register(0x005a_ccb0, |e, a| {
        sb_fold(e, 0xccb0, SEEN_PARSE, &a[..7]);
        let value = match sb_knob(e, 2, 2) {
            0 => Some(0),
            1 => Some(SB_FORM),
            2 => Some(SB_LIST_FORM),
            _ => None,
        };
        if let Some(value) = value {
            e.mem.set_u32(a[7], value);
        }
        ret(u32::from(sb_knob(e, 0, 2) != 0))
    });
    // The event list's walk (the scripts family's, `005a90b0`), as its body walks: the action list
    // (+8) node by node to the first with no item, the first action whose form (its first word)
    // is the form asked; none found, with the create flag the last action with no form, else
    // none. An action this run added (in `operator new`'s blocks) leaves its own mark.
    e.register(0x005a_90b0, |e, a| {
        sb_fold(e, 0x90b0, SEEN_FIND, &a[..3]);
        let mut node = e.mem.u32(a[0] + 8);
        let (mut found, mut empty) = (0, 0);
        for _ in 0..64 {
            if node == 0 {
                break;
            }
            let item = e.mem.u32(node);
            if item == 0 {
                break;
            }
            let form = e.mem.u32(item);
            if form == a[1] {
                found = item;
                break;
            }
            if form == 0 {
                empty = item;
            }
            node = e.mem.u32(node + 4);
        }
        if found == 0 && a[2] & 0xff != 0 {
            found = empty;
        }
        if (SB_HEAP..SB + 0x1000).contains(&found) {
            sb_mark(e, SEEN_FOUND_ADDED);
        }
        ret(found)
    });
    // What the event list's new entry asks: the scope guard (its own address is a local: not
    // folded), `operator new` (0 for the action list when the knob says so; the exe tests that
    // one only), the list's constructor and its add at the head (the entry through a local).
    e.register(0x0040_4eb0, |e, a| {
        sb_fold(e, 0x4eb0, SEEN_SCOPE, &a[1..5]);
        ret(a[0])
    });
    e.register(0x0040_4ee0, |e, _| {
        sb_fold(e, 0x4ee0, SEEN_SCOPE, &[]);
        ret(0)
    });
    e.register(0x0040_1000, |e, a| {
        let n = e.mem.u32(SB_ALLOCS);
        e.mem.set_u32(SB_ALLOCS, n + 1);
        sb_fold(e, 0x1000, SEEN_NEW, &[a[0], n]);
        ret(
            if n == 0 && sb_knob(e, 10, 1) != 0 && e.mem.u32(SB_EVENTS + 8) == 0 {
                0
            } else {
                SB_HEAP + 0x10 * n
            },
        )
    });
    e.register(0x0096_a2d0, |e, a| {
        sb_fold(e, 0xa2d0, SEEN_LIST_MADE, &[a[0]]);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    // The add at the head (`005ae3d0`, the list in ECX), as its body adds: a null entry adds
    // nothing; an empty head takes the entry; else a new node (`operator new` of 8 bytes, then
    // `00470440`: the head's item, next 0) takes the head's item and next, the head's next is the
    // node and the head takes the entry. A list `operator new` could not make (0) is not read:
    // the exe would fault there.
    e.register(0x005a_e3d0, |e, a| {
        let (list, entry) = (a[0], e.mem.u32(a[1]));
        sb_fold(e, 0xe3d0, SEEN_ADD_HEAD, &[list, entry]);
        if entry == 0 || list == 0 {
            return ret(0);
        }
        let head = e.mem.u32(list);
        if head == 0 {
            e.mem.set_u32(list, entry);
            return ret(0);
        }
        sb_mark(e, SEEN_ADD_LINKED);
        let node = e.call(0x0040_1000, &[8]).u32();
        let next = e.mem.u32(list + 4);
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + 4, next);
        e.mem.set_u32(list + 4, node);
        e.mem.set_u32(list, entry);
        ret(0)
    });
    // The action flags (the extra data family's), kept in one word, and the original open state.
    e.register(0x0041_b3a0, |e, a| {
        sb_fold(e, 0xb3a0, SEEN_HAS_ACTION, &a[..2]);
        ret(u32::from(e.mem.u32(SB_FLAGS) & a[1] != 0))
    });
    e.register(0x0041_b470, |e, a| {
        sb_fold(e, 0xb470, SEEN_CLEAR, &a[..2]);
        let flags = e.mem.u32(SB_FLAGS) & !a[1];
        e.mem.set_u32(SB_FLAGS, flags);
        ret(0)
    });
    e.register(0x0056_1d90, |e, a| {
        sb_fold(e, 0x1d90, SEEN_OPEN_STATE, &[a[0]]);
        ret(sb_knob(e, 30, 1))
    });
    // The menu mode tests (the interface family's) and the console.
    e.register(0x0070_2360, |e, _| {
        sb_fold(e, 0x2360, SEEN_IN_MENU, &[]);
        ret(sb_knob(e, 23, 1))
    });
    e.register(0x0070_2450, |e, a| {
        sb_fold(e, 0x2450, SEEN_TOP, &[a[0]]);
        ret(sb_knob(e, 24, 1))
    });
    e.register(0x0070_2680, |e, a| {
        sb_fold(e, 0x2680, SEEN_VISIBLE, &a[..2]);
        ret(sb_knob(e, 25, 1))
    });
    e.register(0x0070_3c00, |e, a| {
        sb_fold(e, 0x3c00, SEEN_TRACE, &a[..4]);
        ret(0)
    });
    // The extender's block routine: its eight words folded, the result the "in menu mode" knob,
    // the parser's answer.
    e.register(SB_ROUTINE, |e, a| {
        sb_fold(e, 0x1100, SEEN_ROUTINE, &a[..8]);
        e.mem.set_f64(a[6], f64::from(sb_knob(e, 23, 1)));
        ret(u32::from(sb_knob(e, 0, 2) != 0))
    });
    vec![
        SB_WORDS,
        SB_WORDS + 4,
        reference,
        SB_WORDS + 8,
        script,
        event_list,
        SB_RESULT,
        SB_WORDS + 0xc,
    ]
}

trait BlockPass {
    fn blocks(self) -> Diff;
}

impl BlockPass for Diff {
    fn blocks(self) -> Diff {
        self.family(&game_update::GAME_UPDATE)
            .goes_by_address(SB_OTHER)
            .ignore_calls(SB_IN_PLACE)
    }
}

/// A block type's handler over the seeds, with or without a reference.
fn any_reference(diff: Diff) -> Diff {
    diff.blocks()
        .inputs(&[Input::Of(SB_SEEDS)])
        .setup(|e, case| sb_world(e, case.word(0), false))
}

/// A block type's handler over the seeds, always with a reference (`OnNPCActivate` reads its
/// vtable without a null test, as the exe does).
fn with_reference(diff: Diff) -> Diff {
    diff.blocks()
        .inputs(&[Input::Of(SB_SEEDS)])
        .setup(|e, case| sb_world(e, case.word(0), true))
}

#[test]
fn game_update_script_block_tests() {
    Diff::new(entry!(0x005c_42a0, script_blocks::game_mode(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_4240, script_blocks::menu_mode(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a3f0, script_blocks::on_activate(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a200, script_blocks::on_add(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a2d0, script_blocks::on_equip(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a330, script_blocks::on_unequip(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a390, script_blocks::on_drop(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a950, script_blocks::say_to_done(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a670, script_blocks::on_hit(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a6e0, script_blocks::on_hit_with(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a800, script_blocks::on_death(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a8d0, script_blocks::on_murder(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a930, script_blocks::on_combat_end(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a9b0, script_blocks::on_package_start(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_aa20, script_blocks::on_package_done(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_42e0, script_blocks::script_effect_start(script_blocks::Command) -> bool),
    )
    .pass(any_reference)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_4320, script_blocks::script_effect_finish(script_blocks::Command) -> bool),
    )
    .pass(any_reference)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_4360, script_blocks::script_effect_update(script_blocks::Command) -> bool),
    )
    .pass(any_reference)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_aa90, script_blocks::on_package_change(script_blocks::Command) -> bool),
    )
    .pass(any_reference)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_ab00, script_blocks::on_load(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_ab60, script_blocks::on_magic_effect_hit(script_blocks::Command) -> bool),
    )
    .pass(any_reference)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_a260, script_blocks::on_sell(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_abd0, script_blocks::on_trigger(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a860, script_blocks::on_start_combat(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ac40, script_blocks::on_trigger_enter(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_acb0, script_blocks::on_trigger_leave(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ab30, script_blocks::on_reset(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a540, script_blocks::on_open(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a570, script_blocks::on_close(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a5a0, script_blocks::on_grab(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a5d0, script_blocks::on_release(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a510, script_blocks::on_fire(script_blocks::Command) -> bool))
        .pass(any_reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_a470, script_blocks::on_npc_activate(script_blocks::Command) -> bool))
        .pass(with_reference)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_a600,
        script_blocks::on_destruction_stage_change(script_blocks::Command) -> bool
    ))
    .pass(any_reference)
    .run()
    .assert_same();
}

#[test]
fn game_update_script_block_bodies() {
    // The event flags' body: masks of each kind of handler, the event none or a form.
    Diff::new(entry!(
        0x005c_a1c0,
        script_blocks::event_flag(u32, u32, u32, u32, u32)
    ))
    .blocks()
    .inputs(&[
        Input::Of(SB_SEEDS),
        Input::Of(&[0x1, 0x100, 0x4000, 0x8000_0000]),
        Input::Of(&[0, SB_FORM]),
    ])
    .setup(|e, case| {
        let w = sb_world(e, case.word(0), false);
        vec![case.word(1), w[2], case.word(2), w[5], SB_RESULT]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_8ef0,
        script_blocks::has_event(u32, u32, u32) -> bool
    ))
    .blocks()
    .inputs(&[
        Input::Of(SB_SEEDS),
        Input::Of(&[0, SB_FORM]),
        Input::Of(&[0, 0x1000, 0x8000_0001, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        sb_world(e, case.word(0), false);
        vec![SB_EVENTS, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_2d30,
        script_blocks::has_action(u32, u32) -> bool
    ))
    .blocks()
    .inputs(&[Input::Of(SB_SEEDS), Input::Of(&[1, 2, 4, 8, 0])])
    .setup(|e, case| {
        sb_world(e, case.word(0), true);
        vec![SB_REF, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_2db0, script_blocks::clear_action(u32, u32)))
        .blocks()
        .inputs(&[Input::Of(SB_SEEDS), Input::Of(&[1, 2, 4, 8, 0xc])])
        .setup(|e, case| {
            sb_world(e, case.word(0), true);
            vec![SB_REF, case.word(1)]
        })
        .run()
        .assert_same();
    // The menu mode's condition: menu id 0 (in menu mode), a menu, the trace byte on or off.
    Diff::new(entry!(
        0x0059_c380,
        script_blocks::menu_mode_condition(u32, u32, u32, u32) -> bool
    ))
    .blocks()
    .inputs(&[
        Input::Of(SB_SEEDS),
        Input::Of(&[0, 1, 0x3ea, 0xffff_ffff]),
        Input::Of(&[0, SB_REF]),
    ])
    .setup(|e, case| {
        sb_world(e, case.word(0), false);
        vec![case.word(2), case.word(1), 7, SB_RESULT]
    })
    .run()
    .assert_same();
}

/// The event list's new entry: its list made or there, `operator new` answering 0 for the list,
/// the entry found or added at the head.
#[test]
fn game_update_script_block_add_event() {
    Diff::new(entry!(0x005a_8d20, script_blocks::add_event(u32, u32)))
        .blocks()
        .inputs(&[Input::Of(SB_SEEDS), Input::Of(&[0, SB_FORM])])
        .setup(|e, case| {
            sb_world(e, case.word(0), false);
            vec![SB_EVENTS, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The command record lookup over each range's edges, with the exe's script table and with a
/// table an extender moved and made longer (xNVSE's).
#[test]
fn game_update_function_definition() {
    Diff::new(entry!(
        0x005b_1120,
        script_blocks::function_definition(i32) -> u32
    ))
    .blocks()
    .inputs(&[
        Input::Of(&[
            0,
            0xff,
            0x100,
            0x150,
            0x1cc,
            0x1cd,
            0xfff,
            0x1000,
            0x1159,
            0x127f,
            0x1280,
            0x1281,
            0x23ff,
            0x2400,
            0x8000_0000,
            0xffff_ffff,
        ]),
        Input::Flag,
    ])
    .setup(|e, case| {
        if case.word(1) != 0 {
            e.set_script_tables(engine_core::extend::ScriptTables {
                start: 0x0400_0000,
                end: 0x0400_0000 + 0x1400 * 0x28,
                max_opcode: 0x2400,
            });
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

/// What a block type's handler did in one world: its answer, the result's `double` bits after,
/// the stand-ins' marks and their hash.
type BlockOutcome = (bool, u64, u32, u32);

/// [`BlockOutcome`] of a run that answered `answer`.
fn sb_outcome(e: &Engine, answer: bool) -> BlockOutcome {
    let result = u64::from(e.mem.u32(SB_RESULT)) | u64::from(e.mem.u32(SB_RESULT + 4)) << 32;
    (answer, result, e.mem.u32(SB_SEEN), e.mem.u32(SB_HASH))
}

/// The translation's run of a block type's handler in the world of `seed`: an engine with only
/// the translations, the handler called by address (as the runner's translation calls the
/// record's word). The engine comes back for a comparison of its memory.
fn block_run(handler: u32, seed: u32) -> (Engine, BlockOutcome) {
    let mut e = Engine::new_untyped_for_test();
    let words = sb_world(&mut e, seed, handler == 0x005c_a470);
    let answer = e.call(handler, &words).bool();
    let outcome = sb_outcome(&e, answer);
    (e, outcome)
}

/// [`block_run`]'s outcome.
fn block_outcome(handler: u32, seed: u32) -> BlockOutcome {
    block_run(handler, seed).1
}

/// REVIEW-1320 M1: the runner's in-place answer of the block record's word
/// (`script_blocks::block_test`, on by default) with only the game update family on. For each of
/// the 34 handlers of the exe's block table and an extender's routine (JIP LN's `MenuMode`
/// routine's place), over the seeds: the handler's answer, the result's `double`, the stand-ins'
/// marks and hash and the memory after are the translation's, which calls the word by address.
/// Each table word's typed body runs as a direct call (the family is direct at its address); the
/// routine goes by its address (its own mark).
#[test]
fn game_update_block_test_answers_the_table_in_place() {
    let mut words: Vec<u32> = Vec::new();
    for word in SB_TABLE {
        if word != 0 && !words.contains(&word) {
            words.push(word);
        }
    }
    assert_eq!(words.len(), 34, "the exe's table holds 34 handlers");
    words.push(SB_ROUTINE);
    let mut differ = Vec::new();
    let mut runs = 0;
    for &word in &words {
        for &seed in SB_SEEDS {
            let (translated, expected) = block_run(word, seed);
            let mut e = Engine::new_untyped_for_test();
            e.typed_apply_for_test(&[&game_update::GAME_UPDATE], "");
            let w = sb_world(&mut e, seed, word == 0x005c_a470);
            if word != SB_ROUTINE {
                assert!(
                    e.typed_direct(game_update::FAMILY, word),
                    "{word:08x}: the family is not direct there, so its body would go by address"
                );
            }
            let command = script_blocks::Command {
                params: w[0],
                data: w[1],
                this_obj: w[2],
                container: w[3],
                script: w[4],
                event_list: w[5],
                result: w[6],
                offset: w[7],
            };
            let answer = script_blocks::block_test(&mut e, word, command);
            let outcome = sb_outcome(&e, answer);
            if word == SB_ROUTINE {
                assert!(
                    outcome.2 & SEEN_ROUTINE != 0,
                    "seed {seed}: the extender's routine was not called by its address"
                );
            }
            let memory =
                engine_core::typed::diff::memory_differences_beside_stack(&e, &translated, 4);
            if outcome != expected || !memory.is_empty() {
                differ.push((word, seed, outcome, expected, memory));
            }
            runs += 1;
        }
    }
    assert!(
        differ.is_empty(),
        "{} of {runs} runs differ from the translation's (word, seed, typed (answer, result, marks, \
         hash), translation, memory addresses that differ): {:08x?}",
        differ.len(),
        &differ[..differ.len().min(6)]
    );
}

/// The block tests' worlds reach every arm: each handler answers 1.0 in some world and 0.0 in
/// another, each that parses fails in one (the result as it was), and over all the handlers every
/// stand-in is reached (a new event entry with its list made, the open state's both changes, the
/// menu tests and the trace, slot 0x168's third call, a list form's second entry, a new node
/// linked after a taken head, an action added and then found on the next ask). `OnHitWith`
/// matches on a list form's later entry in some world.
#[test]
fn game_update_script_block_tests_reach_their_arms() {
    const PARSING: &[u32] = &[
        0x005c_4240,
        0x005c_a3f0,
        0x005c_a200,
        0x005c_a2d0,
        0x005c_a330,
        0x005c_a390,
        0x005c_a670,
        0x005c_a6e0,
        0x005c_a800,
        0x005c_a8d0,
        0x005c_a9b0,
        0x005c_aa20,
        0x005c_aa90,
        0x005c_ab60,
        0x005c_a260,
        0x005c_abd0,
        0x005c_a860,
        0x005c_ac40,
        0x005c_acb0,
        0x005c_a600,
    ];
    const OTHERS: &[u32] = &[
        0x005c_42a0,
        0x005c_a950,
        0x005c_a930,
        0x005c_42e0,
        0x005c_4320,
        0x005c_4360,
        0x005c_ab00,
        0x005c_ab30,
        0x005c_a540,
        0x005c_a570,
        0x005c_a5a0,
        0x005c_a5d0,
        0x005c_a510,
        0x005c_a470,
    ];
    let mut seen = 0;
    let mut later_match = false;
    let mut misses = Vec::new();
    for &handler in PARSING.iter().chain(OTHERS) {
        let outcomes: Vec<BlockOutcome> = SB_SEEDS
            .iter()
            .map(|&seed| block_outcome(handler, seed))
            .collect();
        seen |= outcomes.iter().fold(0, |m, o| m | o.2);
        // `OnHitWith`: a list form whose second or a later entry matches (the walk asked a
        // later entry, so the first did not match, and the result is 1.0).
        if handler == 0x005c_a6e0 {
            later_match = outcomes
                .iter()
                .any(|o| o.0 && o.1 == 0x3ff0_0000_0000_0000 && o.2 & SEEN_SECOND_ENTRY != 0);
        }
        let one = outcomes.iter().any(|o| o.0 && o.1 == 0x3ff0_0000_0000_0000);
        let zero = outcomes.iter().any(|o| o.0 && o.1 == 0);
        let failed = outcomes.iter().any(|o| !o.0);
        if !one || !zero || (PARSING.contains(&handler) != failed) {
            misses.push((handler, one, zero, failed));
        }
    }
    // Clearing action 4 (the open state's change) is `clear_action`'s own arm.
    for seed in SB_SEEDS {
        let mut e = Engine::new_untyped_for_test();
        sb_world(&mut e, *seed, true);
        e.call(0x0057_2db0, &[SB_REF, 4]);
        seen |= e.mem.u32(SB_SEEN);
    }
    assert!(misses.is_empty(), "handlers missing an arm: {misses:08x?}");
    assert!(
        later_match,
        "no list form matched on a later entry in OnHitWith"
    );
    let all = (SEEN_FOUND_ADDED << 1) - 1;
    assert_eq!(seen, all, "stand-ins never reached: {:#x}", all & !seen);
}

// ---- The cells' per-frame update of their 3D, the references' animation step and the change
// flags (cell_frame.rs, changes.rs).

/// The cell update's and the animation step's world (see [`cf_world`]): the hash, the stand-ins'
/// marks, the knobs, the nodes' update count, the cell, its loaded data and the data a node's
/// update swaps in, the world space and its parent with their terrain managers, the Havok world,
/// the nodes, the references, the forms, the light objects, the sky and `operator new`'s block for
/// one, the sequences and their array, the controller manager and the controller, the save and
/// load game, the change record and `operator new`'s block for one, the player, the large list's
/// nodes, the vtable every object here shares and the names.
const CF: u32 = 0x0305_0000;
const CF_HASH: u32 = CF;
const CF_SEEN: u32 = CF + 4;
const CF_KNOBS: u32 = CF + 8;
const CF_KNOBS_Q: u32 = CF + 0xc;
const CF_CALLS: u32 = CF + 0x10;
const CF_KNOBS_K: u32 = CF + 0x20;
const CF_CELL: u32 = CF + 0x100;
const CF_DATA: u32 = CF + 0x200;
const CF_DATA2: u32 = CF + 0x240;
const CF_WORLD: u32 = CF + 0x280;
const CF_PARENT: u32 = CF + 0x300;
const CF_MANAGER: u32 = CF + 0x380;
const CF_MANAGER2: u32 = CF + 0x3c0;
const CF_WATER: u32 = CF + 0x400;
const CF_NODES: u32 = CF + 0x500;
const CF_REFS: u32 = CF + 0x800;
const CF_FORMS: u32 = CF + 0x1000;
const CF_LIGHTS: u32 = CF + 0x1800;
const CF_SKY: u32 = CF + 0x1c00;
const CF_SKY_NEW: u32 = CF + 0x1e00;
const CF_SEQS: u32 = CF + 0x2000;
const CF_SEQ_ARRAY: u32 = CF + 0x2200;
const CF_CONTROL: u32 = CF + 0x2240;
const CF_CONTROLLER: u32 = CF + 0x22c0;
const CF_SAVE: u32 = CF + 0x2300;
const CF_RECORD: u32 = CF + 0x2600;
const CF_NEW: u32 = CF + 0x2640;
const CF_PLAYER: u32 = CF + 0x2700;
const CF_LIST: u32 = CF + 0x3000;
const CF_VT: u32 = CF + 0x3400;
const CF_NAMES: u32 = CF + 0x3800;
const CF_SHADOW: u32 = CF + 0x3f00;
const CF_QUEUE: u32 = CF + 0x3f40;
const CF_COLOR: u32 = CF + 0x3f80;
const CF_FN: u32 = 0x00ff_b000;
/// The reference the animation step runs on, and the form the change flags take.
const CF_ANIM_REF: u32 = CF_REFS + 0x700;
const CF_CHANGE_FORM: u32 = CF_FORMS + 0x700;
/// A reference's words here: its emittance source (+0x60, `00421d20`'s answer), its light holder
/// (+0x64: `00418250` answers its address, the word the light object), its 3D (+0x74, slot 0x1d0
/// and `0043fcd0`), its animation (+0x78, slot 0x1e4), its last finished sequence (+0x7c).
const CF_R_SOURCE: u32 = 0x60;
const CF_R_LIGHT: u32 = 0x64;
const CF_R_3D: u32 = 0x74;
const CF_R_ANIMATION: u32 = 0x78;
const CF_R_LAST: u32 = 0x7c;

/// The one-instruction readers and the getters the typed code does in place that the translations
/// call: the cell's state (`00450fd0`), the frame timer's seconds (`0084d030`), a light's packed
/// colour (`005e3fc0`), a form's texture (`0059bb30`), the sky's float (`00644950`), the player's
/// emittance source (`005454d0`), the frustum test's word (`00552380`), with the family's list.
const CF_IN_PLACE: &[u32] = &[
    0x0055_2380,
    0x0045_0fd0,
    0x0084_d030,
    0x005e_3fc0,
    0x0059_bb30,
    0x0064_4950,
    0x0054_54d0,
    0x0040_1170,
    0x0043_d4d0,
    0x0055_9450,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_ddc0,
    0x007a_f430,
    0x005d_43c0,
    0x0084_e3a0,
];

/// The other families' functions the cell update, the animation step and the change flags reach:
/// by address here, standing in.
const CF_OTHER: &[u32] = &[
    0x0056_59f0,
    0x0045_37b0,
    0x0080_41a0,
    0x008c_7aa0,
    0x0096_11e0,
    0x0049_5d00,
    0x004f_05a0,
    0x0063_3c90,
    0x006c_61b0,
    0x00b5_d9f0,
    0x0040_f6e0,
    0x0040_fba0,
    0x0040_fbf0,
    0x0043_b230,
    0x0043_fcd0,
    0x0045_cec0,
    0x004b_5fc0,
    0x0047_c850,
    0x0041_3f40,
    0x0041_8250,
    0x0041_b9a0,
    0x0042_1d20,
    0x0042_2850,
    0x0042_28f0,
    0x0048_39c0,
    0x0087_7a30,
    0x0045_0b80,
    0x004b_9ba0,
];

/// The worlds' seeds: 40 worlds, each knob a bit field of `mix(seed)` (see [`cf_world`]).
const CF_SEEDS: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];

/// The marks the stand-ins leave in [`CF_SEEN`] (the reach test reads them).
const CS_WATER: u32 = 1;
const CS_UPDATE: u32 = 1 << 1;
const CS_LIGHTING: u32 = 1 << 2;
const CS_PUSH: u32 = 1 << 3;
const CS_PENDING: u32 = 1 << 4;
const CS_SECOND: u32 = 1 << 5;
const CS_FRUSTUM_NO: u32 = 1 << 6;
const CS_SWAP: u32 = 1 << 7;
const CS_SKY_COLOR: u32 = 1 << 8;
const CS_SKY_NEW: u32 = 1 << 9;
const CS_CAST: u32 = 1 << 10;
const CS_LIGHT_STEP: u32 = 1 << 11;
const CS_SOUNDS: u32 = 1 << 12;
const CS_DOOR: u32 = 1 << 13;
const CS_HAVOK: u32 = 1 << 14;
const CS_MOTION_QUEUED: u32 = 1 << 15;
const CS_MARKED: u32 = 1 << 16;
const CS_ANIM_INIT: u32 = 1 << 17;
const CS_ANIM_UPDATE: u32 = 1 << 18;
const CS_VATS: u32 = 1 << 19;
const CS_SET_LAST: u32 = 1 << 20;
const CS_LOOKUP_NEW: u32 = 1 << 21;
const CS_DYNAMIC: u32 = 1 << 22;

/// Folds a stand-in's words into [`CF_HASH`] and leaves its mark.
fn cf_fold(e: &mut Engine, tag: u32, seen: u32, words: &[u32]) {
    fold(e, CF_HASH, tag, words);
    let marks = e.mem.u32(CF_SEEN) | seen;
    e.mem.set_u32(CF_SEEN, marks);
}

/// The knob `bits` wide at bit `at` of the world's first knob word (`r`).
fn cf_knob(e: &Engine, at: u32, bits: u32) -> u32 {
    (e.mem.u32(CF_KNOBS) >> at) & ((1 << bits) - 1)
}

/// A plain object here: the shared vtable first.
fn cf_object(e: &mut Engine, at: u32) -> u32 {
    e.mem.set_u32(at, CF_VT);
    at
}

/// A reference here at `at` with a base form of `kind` (the form at the same row of the forms'
/// second half), its 3D `node` (0 for none) and the cell as its parent.
fn cf_reference(e: &mut Engine, at: u32, kind: u8, node: u32) -> u32 {
    cf_object(e, at);
    let base = at - CF_REFS + CF_FORMS + 0x80;
    e.mem.set_u8(base + 4, kind);
    e.mem.set_u32(at + 0x20, base);
    e.mem.set_u32(at + 0x40, CF_CELL);
    e.mem.set_u32(at + CF_R_3D, node);
    at
}

/// The cell update's and the animation step's world for `seed`. The knobs, bit fields of
/// `r = mix(seed)`: the cell interior (bit 0), its state (bits 1-2: 6, 6, 5, 0), the exterior
/// world and the interior's Havok world (3), the update from a special thread (4, `008c7aa0`),
/// the cell's node (5), its distant references' counts (6-7), the terrain update byte (8), a
/// world space (9), fading to high detail (10), high detail shown (11), the fade percent (12-13:
/// 0.25, 2.0, a signalling NaN, the limit itself), loaded data (14), a parent world space (15) and
/// its use (16, `00586340`), the pass count setting (17-18), the task queue on (19), the nodes'
/// updates asking for the follow-ups (20-21), a node's update swapping the cell's loaded data
/// (22), the frustum test (23), the sky made already (24), the sky's `operator new` answering 0
/// (25), a sky-lit form's own texture (26), the cast answering 0 (27), the player's emittance source
/// (28), the references' own (29), a light object in the holders (30), the fade's factor (31: 0.5
/// or 1.0). From `q = mix(r)`: the animated reference's knobs ([`cf_anim_reference`]); from a third
/// word, the change flags' ([`cf_change_world`]).
fn cf_world(e: &mut Engine, seed: u32) {
    world(e);
    e.map(CF, 0x4000);
    for page in [
        0x0101_2000u32,
        0x0102_f000,
        0x0118_b000,
        0x0119_7000,
        0x011a_9000,
        0x011c_c000,
        0x011d_5000,
        0x011f_2000,
    ] {
        e.map(page, 0x1000);
    }
    let r = mix(seed);
    let q = mix(r);
    e.mem.set_u32(CF_KNOBS, r);
    e.mem.set_u32(CF_KNOBS_Q, q);
    let bit = |n: u32| r >> n & 1 != 0;
    for s in (0..0x200).step_by(4) {
        e.mem.set_u32(CF_VT + s, CF_FN + s);
    }
    cf_standins(e);
    // The cell.
    let c = CF_CELL;
    e.mem.set_u8(c + 0x24, u8::from(bit(0)));
    e.mem.set_u8(c + 0x26, [6, 6, 5, 0][(r >> 1 & 3) as usize]);
    let counts: [(i16, i16); 4] = [(2, 3), (3, 3), (4, 1), (0, 0)];
    let (refs, loaded) = counts[(r >> 6 & 3) as usize];
    e.mem.set_i16(c + 0xa8, refs);
    e.mem.set_i16(c + 0xaa, loaded);
    e.mem.set_u8(c + 0xd2, u8::from(bit(8)));
    e.mem.set_u32(c + 0xc0, if bit(9) { CF_WORLD } else { 0 });
    e.mem.set_u8(c + 0xce, u8::from(bit(10)));
    e.mem.set_u8(c + 0xd0, u8::from(bit(11)));
    let factor = if bit(31) { 0.5f32 } else { 1.0 };
    e.mem.set_f32(0x0118_b698, factor);
    e.mem.set_f32(0x0118_b694, 0.75);
    let percent = [
        0x3e80_0000,
        0x4000_0000,
        0x7f80_0001,
        (factor * 0.75).to_bits(),
    ];
    e.mem.set_u32(c + 0xc8, percent[(r >> 12 & 3) as usize]);
    e.mem.set_u32(c + 0xc4, if bit(14) { CF_DATA } else { 0 });
    if bit(3) {
        cf_object(e, CF_WATER);
        e.mem.set_u32(EXTERIOR_WORLD, CF_WATER);
    }
    // The nodes; the cell's node, child 4 of its 3D (`005497a0`'s stand-in answers +0x90).
    let nodes: Vec<u32> = (0..8).map(|i| cf_object(e, CF_NODES + 0x40 * i)).collect();
    if bit(5) {
        e.mem.set_u32(c + 0x90, nodes[0]);
    }
    // The world spaces and their terrain managers.
    e.mem.set_u32(CF_WORLD + 0x3c, CF_MANAGER);
    e.mem.set_u32(CF_PARENT + 0x3c, CF_MANAGER2);
    e.mem
        .set_u32(CF_WORLD + 0x70, if bit(15) { CF_PARENT } else { 0 });
    // The settings.
    e.mem.set_u32(0x011c_3ea4 + 4, r >> 17 & 3);
    e.mem.set_u8(0x011d_f1b8 + 4, u8::from(bit(19)));
    e.mem.set_f32(0x011c_cccc + 4, 1.5);
    e.mem.set_u32(0x011d_5c44, 0x7d7d);
    e.mem.set_f32(0x0102_f0e4, 1.0 / 255.0);
    for (i, v) in [0.25f32, 0.5, 2.0].iter().enumerate() {
        e.mem.set_f32(0x011a_9b7c + 4 * i as u32, *v);
    }
    // The sky.
    if bit(24) {
        e.mem.set_u32(0x011c_cb78, CF_SKY);
    }
    e.mem.set_f32(CF_SKY + 0x100, 0.375);
    e.mem.set_f32(CF_SKY_NEW + 0x100, 3.0);
    // The forms: a light (its packed colour), a sky-lit one (its texture or none), a plain one,
    // another light; the player's emittance source.
    let forms: Vec<u32> = (0..8).map(|i| cf_object(e, CF_FORMS + 0x100 * i)).collect();
    e.mem.set_u8(forms[0] + 4, 0x1e);
    e.mem.set_u32(forms[0] + 0xa4, 0x00c0_8040 | (q & 0xff));
    e.mem.set_u8(forms[1] + 4, 0x37);
    e.mem
        .set_u32(forms[1] + 0x24, if bit(26) { forms[4] } else { 0 });
    e.mem.set_u8(forms[2] + 4, 0x30);
    e.mem.set_u8(forms[3] + 4, 0x1e);
    e.mem.set_u32(forms[3] + 0xa4, 0x0011_ff22);
    e.mem.set_u32(0x011d_ea3c, CF_PLAYER);
    let player_source = if bit(28) {
        [forms[0], forms[1]][(q >> 9 & 1) as usize]
    } else {
        0
    };
    e.mem.set_u32(CF_PLAYER + 0x760, player_source);
    // The references (their base forms' types; the second has no 3D), their emittance sources
    // and light holders.
    let kinds = [0x30u8, 0x30, 0x25, 0x30, 0x1e, 0x30, 0x1e];
    let refs: Vec<u32> = (0..7u32)
        .map(|i| {
            let node = if i == 1 { 0 } else { nodes[1 + i as usize] };
            cf_reference(e, CF_REFS + 0x100 * i, kinds[i as usize], node)
        })
        .collect();
    // The nodes' owners (`009611e0`'s stand-in answers +0x20): the second's is the cell's node
    // (or none, as the cell's node is then), so the walk leaves it out.
    for i in [1usize, 3, 4] {
        e.mem.set_u32(nodes[i] + 0x20, CF_CELL);
    }
    e.mem
        .set_u32(nodes[2] + 0x20, if bit(5) { nodes[0] } else { 0 });
    for &at in &[refs[4], refs[6]] {
        let base = e.mem.u32(at + 0x20);
        e.mem.set_u32(base + 0xa4, 0x0080_40ff ^ (q & 0xff00));
    }
    for (i, &at) in refs.iter().enumerate() {
        let source = if bit(29) { forms[i % 3] } else { 0 };
        e.mem.set_u32(at + CF_R_SOURCE, source);
        let light = cf_object(e, CF_LIGHTS + 0x80 * i as u32);
        e.mem
            .set_u32(at + CF_R_LIGHT, if bit(30) { light } else { 0 });
    }
    // The loaded data: the large animated references' list (+4), the animated references' map
    // (+0xc), the emittance sources (+0x1c) and lights (+0x2c); the data a node's update may swap
    // in has one source of its own.
    e.mem.set_u32(CF_DATA + 4, refs[0]);
    e.mem.set_u32(CF_DATA + 8, CF_LIST);
    e.mem.set_u32(CF_LIST, refs[1]);
    e.mem.set_u32(CF_LIST + 4, CF_LIST + 8);
    e.mem.set_u32(CF_LIST + 8, refs[2]);
    map_at(
        e,
        CF_DATA + 0xc,
        &[
            (refs[0], nodes[1]),
            (refs[1], nodes[2]),
            (refs[2], nodes[3]),
            (refs[3], 0),
            (refs[3], nodes[4]),
        ],
    );
    map_at(
        e,
        CF_DATA + 0x1c,
        &[
            (forms[0], 1),
            (forms[1], 2),
            (forms[2], 3),
            (0, 4),
            (forms[3], 5),
        ],
    );
    map_at(
        e,
        CF_DATA + 0x2c,
        &[
            (refs[4], nodes[5]),
            (refs[5], nodes[6]),
            (refs[6], 0),
            (refs[6], nodes[7]),
        ],
    );
    map_at(e, CF_DATA2 + 0x1c, &[(forms[3], 6)]);
    cf_anim_reference(e);
    cf_change_world(e);
}

/// The animated reference ([`CF_ANIM_REF`]), its 3D, controller, manager and sequences, from the
/// knobs of `q`: deleted (bits 0-2 all set) or disabled (3-5 all set), its base form's type (6-8:
/// 0x1e, 0x2a, 0x2b, 0x15, 0x1c, 0x30, 0x1e, 0x2a), a 3D (9), a controller (10), a manager (11),
/// the manager active (12), the sequences (13-14: 0 to 3; bit i of 15-17 generic, of 18-20
/// finished, of 21-23 named "Unequip"), a parent cell (24), an animation (25), the 3D's owner
/// (26), VATS playing it back (27-28 both set; 28 alone: it is the target, VATS not playing), the
/// frame's seconds (29-30: 1/60, a signalling NaN, 1/3, -0.0), the -1.0 (31: or a signalling NaN)
/// and VATS's multiplier (4-5: 2.0, a NaN, 0.5, 3.0); from `r`: its slot 0x1d0 holding
/// `TESObjectREFR::Get3D` (bit 13), the save and load test (21) and a last finished sequence (22).
fn cf_anim_reference(e: &mut Engine) {
    let q = e.mem.u32(CF_KNOBS_Q);
    let bit = |n: u32| q >> n & 1 != 0;
    let kinds = [0x1e, 0x2a, 0x2b, 0x15, 0x1c, 0x30, 0x1e, 0x2a];
    let node = if bit(9) { CF_NODES + 0x1c0 } else { 0 };
    let a = cf_reference(e, CF_ANIM_REF, kinds[(q >> 6 & 7) as usize], node);
    let deleted = if q & 7 == 7 { 0x20 } else { 0 };
    let disabled = if q >> 3 & 7 == 7 { 0x800 } else { 0 };
    e.mem.set_u32(a + 8, deleted | disabled | 0x4);
    e.mem.set_u32(a + 0x40, if bit(24) { CF_CELL } else { 0 });
    let animation = if bit(25) { CF_LIGHTS + 0x400 } else { 0 };
    e.mem.set_u32(a + CF_R_ANIMATION, animation);
    let last = if cf_knob(e, 22, 1) != 0 {
        CF_NAMES + 0x20
    } else {
        0
    };
    e.mem.set_u32(a + CF_R_LAST, last);
    if cf_knob(e, 13, 1) != 0 {
        // A vtable of its own whose slot 0x1d0 holds `TESObjectREFR::Get3D`.
        let vt = CF_VT + 0x200;
        for s in (0..0x200).step_by(4) {
            e.mem.set_u32(vt + s, CF_FN + s);
        }
        e.mem.set_u32(vt + 0x1d0, 0x0043_fcd0);
        e.mem.set_u32(a, vt);
    }
    if node != 0 {
        e.mem
            .set_u32(node + 0x20, if bit(26) { CF_CELL } else { 0 });
        e.mem
            .set_u32(node + 0x10, if bit(10) { CF_CONTROLLER } else { 0 });
    }
    cf_object(e, CF_CONTROLLER);
    e.mem
        .set_u32(CF_CONTROLLER + 0x10, if bit(11) { CF_CONTROL } else { 0 });
    let m = cf_object(e, CF_CONTROL);
    e.mem.set_u16(m + 8, if bit(12) { 0x18 } else { 0x10 });
    e.mem.set_u32(m + 0x30, q >> 13 & 3);
    e.mem.set_u32(m + 0x38, CF_SEQ_ARRAY);
    e.mem.set_u32(0x0119_7b5c, CF_NAMES);
    for i in 0..3u32 {
        let s = cf_object(e, CF_SEQS + 0x80 * i);
        e.mem.set_u32(CF_SEQ_ARRAY + 4 * i, s);
        e.mem.set_u32(s + 0x44, q >> (15 + i) & 1);
        e.mem.set_u32(s + 0x48, q >> (18 + i) & 1);
        let name = if bit(21 + i) {
            CF_NAMES
        } else {
            CF_NAMES + 0x10
        };
        e.mem.set_u32(s + 8, name);
    }
    // VATS, the frame timer and the -1.0.
    e.mem
        .set_u32(0x011f_2250 + 8, if bit(27) && bit(28) { 4 } else { 2 });
    e.mem
        .set_u32(0x011f_21cc, if bit(28) { a } else { CF_REFS });
    let seconds = [0x3c88_8889, 0x7f80_0001, 0x3eaa_aaab, 0x8000_0000];
    e.mem
        .set_u32(0x011f_6394 + 0xc, seconds[(q >> 29 & 3) as usize]);
    e.mem
        .set_u32(0x0101_2054, if bit(31) { 0x7f80_0002 } else { 0xbf80_0000 });
}

/// The change flags' save and load game and form, from the knobs of `k = mix(q ^ 0x12345678)`:
/// the save and load game's bit 0 of +0x244 (bit 2), the thread loading (3), the form temporary
/// (4) or deleted (5), the dynamic id test (6), the map's entry (7: one, or none), the entry
/// closed (8).
fn cf_change_world(e: &mut Engine) {
    let k = mix(e.mem.u32(CF_KNOBS_Q) ^ 0x1234_5678);
    let bit = |n: u32| k >> n & 1 != 0;
    e.mem.set_u32(CF_KNOBS_K, k);
    e.mem.set_u32(CF_SAVE, 0x0350_0040);
    e.mem.set_u32(CF_SAVE + 0x244, u32::from(bit(2)) | 0x10);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x294, u32::from(bit(3)) | 0x40);
    let temporary = if bit(4) { 0x4000 } else { 0 };
    let deleted = if bit(5) { 0x20 } else { 0 };
    e.mem.set_u32(CF_CHANGE_FORM + 8, temporary | deleted | 0x8);
    e.mem.set_u32(CF_CHANGE_FORM + 0xc, 0xff00_0000 | k >> 8);
    e.mem.set_u32(CF_RECORD, 0x11);
    e.mem.set_u32(CF_RECORD + 4, u32::from(bit(8)));
}

/// [`cf_world`] for the cell's update (`00551890`): the sky is made when asked (knob 25 off), since
/// the update reads the sky's float without a test, as the exe does.
fn cf_update_world(e: &mut Engine, seed: u32) {
    cf_world(e, seed);
    let knobs = e.mem.u32(CF_KNOBS) & !(1 << 25);
    e.mem.set_u32(CF_KNOBS, knobs);
}

/// The stand-ins of [`cf_world`] (the shared vtable's slots at `CF_FN + slot`).
fn cf_standins(e: &mut Engine) {
    // The slots: a node's update (0xa8) folds and may ask for the follow-ups and swap the cell's
    // loaded data; the water's (0xc4), the light's step (0x178) and the change mark (0x48) fold; a
    // form's emittance colour (0xc0) is its +0x60; a controller's manager (0x88) its +0x10; the
    // sequence's finish (0x8c) folds; a reference's 3D (0x1d0) and animation (0x1e4).
    e.register(CF_FN + 0xa8, |e, a| {
        let n = e.mem.u32(CF_CALLS);
        e.mem.set_u32(CF_CALLS, n + 1);
        let time = e.mem.u32(a[1]);
        cf_fold(e, 0xa8, CS_UPDATE, &[a[0], a[1], a[2], time]);
        let ask = cf_knob(e, 20, 2);
        let m = mix(n ^ e.mem.u32(CF_KNOBS_Q));
        e.mem.set_u8(a[1] + 6, u8::from(ask & 1 != 0 && m & 1 != 0));
        e.mem.set_u8(a[1] + 7, u8::from(ask & 2 != 0 && m & 2 != 0));
        e.mem.set_u8(a[1] + 8, u8::from(ask != 0 && m & 4 != 0));
        if cf_knob(e, 22, 1) != 0 && e.mem.u32(CF_CELL + 0xc4) == CF_DATA && n == 1 {
            e.mem.set_u32(CF_CELL + 0xc4, CF_DATA2);
            cf_fold(e, 0x5a, CS_SWAP, &[]);
        }
        ret(0)
    });
    e.register(CF_FN + 0xc4, |e, a| {
        cf_fold(e, 0xc4, CS_WATER, &[a[0]]);
        ret(0)
    });
    e.register(CF_FN + 0x178, |e, a| {
        cf_fold(e, 0x178, CS_LIGHT_STEP, &[a[0]]);
        ret(0)
    });
    e.register(CF_FN + 0x48, |e, a| {
        cf_fold(e, 0x48, CS_MARKED, &[a[0], a[1]]);
        ret(0)
    });
    e.register(CF_FN + 0xc0, |_, a| ret(a[0] + 0x60));
    e.register(CF_FN + 0x88, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(CF_FN + 0x8c, |e, a| {
        cf_fold(e, 0x8c, 0, &[a[0], a[1], a[2]]);
        ret(0)
    });
    e.register(CF_FN + 0x1d0, |e, a| ret(e.mem.u32(a[0] + CF_R_3D)));
    e.register(CF_FN + 0x1e4, |e, a| ret(e.mem.u32(a[0] + CF_R_ANIMATION)));
    // The cell's interior Havok world and the special thread's test.
    e.register(0x0041_b9a0, |e, a| {
        cf_fold(e, 0xb9a0, 0, &[a[0]]);
        let interior = cf_object(e, CF_WATER);
        ret(if cf_knob(e, 3, 1) != 0 { interior } else { 0 })
    });
    e.register(0x008c_7aa0, |e, _| ret(cf_knob(e, 4, 1)));
    // The shadow scene node and its lighting update, the task queue's object and push, the smart
    // pointer's set, release and reference, the pending list's add and the second task's queueing.
    e.register(0x0045_0b80, |e, a| {
        cf_fold(e, 0x0b80, 0, &[a[0]]);
        ret(CF_SHADOW)
    });
    e.register(0x00b5_d9f0, |e, a| {
        cf_fold(e, 0xd9f0, CS_LIGHTING, &[a[0], a[1], a[2]]);
        ret(0)
    });
    e.register(0x0045_37b0, |_, _| ret(CF_QUEUE));
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        cf_fold(e, 0x3c90, 0, &[a[1]]);
        ret(a[0])
    });
    e.register(0x006c_61b0, |e, a| {
        let held = e.mem.u32(a[1]);
        cf_fold(e, 0x61b0, CS_PUSH, &[a[0], held]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        let held = e.mem.u32(a[0]);
        cf_fold(e, 0xcec0, 0, &[held]);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0040_f6e0, |e, a| {
        cf_fold(e, 0xf6e0, 0, &[a[0]]);
        ret(0)
    });
    e.register(0x0063_1540, |e, a| {
        let held = e.mem.u32(a[1]);
        cf_fold(e, 0x1540, CS_PENDING, &[a[0], held]);
        ret(0)
    });
    e.register(0x0087_d160, |e, a| {
        let (tag, node) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        cf_fold(e, 0xd160, CS_SECOND, &[a[0], tag, node]);
        ret(0)
    });
    // The frustum test, the form lookup and the cast.
    e.register(0x004b_5fc0, |e, a| {
        let yes = cf_knob(e, 23, 1) != 0;
        let seen = if yes { 0 } else { CS_FRUSTUM_NO };
        cf_fold(e, 0x5fc0, seen, &[a[0], a[1]]);
        ret(u32::from(yes))
    });
    e.register(0x0048_39c0, |e, a| {
        cf_fold(e, 0x39c0, 0, &[a[0]]);
        ret(CF_FORMS + 0x500)
    });
    e.register(0x00ec_43fb, |e, a| {
        cf_fold(e, 0x43fb, CS_CAST, &[a[0], a[1], a[2], a[3], a[4]]);
        ret(if cf_knob(e, 27, 1) != 0 {
            0
        } else {
            a[0] + 0x10
        })
    });
    // The sky: its two light steps fold and fill the block's words; its colour writes three words
    // from the value; its make.
    e.register(0x0063_b630, |e, a| {
        cf_fold(e, 0xb630, 0, &[a[0], a[1], a[2], a[3], a[4], a[5]]);
        e.mem.set_u32(a[1], a[2] ^ 0x3f00_0000);
        e.mem.set_f32(a[4], 0.125);
        ret(0)
    });
    e.register(0x0063_bab0, |e, a| {
        cf_fold(e, 0xbab0, 0, &[a[0], a[1], a[2], a[3], a[4], a[5], a[6]]);
        e.mem.set_f32(a[6], 0.625);
        ret(0)
    });
    e.register(0x0063_c690, |e, a| {
        let block = e.mem.u32(a[2]);
        cf_fold(e, 0xc690, CS_SKY_COLOR, &[a[0], a[1], a[3], block]);
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, a[3] ^ i);
        }
        ret(0)
    });
    e.register(0x0040_1000, |e, a| {
        cf_fold(e, 0x1000, 0, &[a[0]]);
        // Only the sky's allocation may fail: the change flags' new entry (8 bytes) is used without a
        // test, as the exe does.
        ret(if a[0] != 0x138 {
            CF_NEW
        } else if cf_knob(e, 25, 1) != 0 {
            0
        } else {
            CF_SKY_NEW
        })
    });
    e.register(0x0063_9d40, |e, a| {
        cf_fold(e, 0x9d40, CS_SKY_NEW, &[a[0]]);
        ret(a[0])
    });
    // A reference's emittance source and light holder.
    e.register(0x0042_1d20, |e, a| {
        ret(e.mem.u32(a[0] - 0x44 + CF_R_SOURCE))
    });
    e.register(0x0041_8250, |_, a| ret(a[0] - 0x44 + CF_R_LIGHT));
    // The animation step's: the 3D, the controller, the manager's test and count, the array's
    // element, the sequence's test, sounds, name and the name compare.
    e.register(0x0043_fcd0, |e, a| ret(e.mem.u32(a[0] + CF_R_3D)));
    e.register(0x0043_b230, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(0x004f_05a0, |e, a| {
        ret(u32::from(e.mem.u16(a[0] + 8) & 8 != 0))
    });
    e.register(0x0049_5d00, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    e.register(0x0087_7a30, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
    e.register(0x0080_41a0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    e.register(0x004e_ef00, |e, a| {
        cf_fold(e, 0xef00, CS_SOUNDS, &[a[0], a[1]]);
        ret(e.mem.u32(a[0] + 0x48))
    });
    e.register(0x0041_3f40, |_, a| ret(a[0] + 8));
    e.register(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
    // The end of a sequence: the Havok steps, the queued motion change; the door.
    e.register(0x00c6_a270, |e, a| {
        cf_fold(e, 0xa270, CS_HAVOK, &[a[0], a[1], a[2], a[3]]);
        ret(0)
    });
    e.register(0x00c6_a350, |e, a| {
        cf_fold(e, 0xa350, CS_HAVOK, &[a[0], a[1], a[2], a[3], a[4]]);
        ret(0)
    });
    e.register(0x0087_b1e0, |e, a| {
        cf_fold(e, 0xb1e0, CS_MOTION_QUEUED, &[a[0], a[1], a[2]]);
        ret(0)
    });
    e.register(0x0047_ac70, |e, a| {
        cf_fold(e, 0xac70, CS_DOOR, &[a[0], a[1]]);
        ret(0)
    });
    // The last finished sequence: the save and load test, its getter and setter.
    e.register(0x0047_c850, |e, _| ret(cf_knob(e, 21, 1)));
    e.register(0x0042_28f0, |e, a| ret(e.mem.u32(a[0] - 0x44 + CF_R_LAST)));
    e.register(0x0042_2850, |e, a| {
        cf_fold(e, 0x2850, CS_SET_LAST, &[a[0], a[1]]);
        e.mem.set_u32(a[0] - 0x44 + CF_R_LAST, a[1]);
        ret(0)
    });
    // The animation's start and update, VATS's multiplier.
    e.register(0x0056_59f0, |e, a| {
        cf_fold(e, 0x59f0, CS_ANIM_INIT, &[a[0]]);
        ret(0)
    });
    e.register(0x0049_1180, |e, a| {
        cf_fold(e, 0x1180, CS_ANIM_UPDATE, &[a[0], a[1], a[2], a[3]]);
        ret(0)
    });
    e.register(0x009c_8d60, |e, a| {
        cf_fold(e, 0x8d60, CS_VATS, &[a[0]]);
        let k = e.mem.u32(CF_KNOBS_Q) >> 4 & 3;
        ret_f([2.0, f64::NAN, 0.5, 3.0][k as usize])
    });
    // The world space's parent use.
    e.register(0x0058_6340, |e, a| {
        cf_fold(e, 0x6340, 0, &[a[0], a[1]]);
        ret(cf_knob(e, 16, 1))
    });
    // The change flags: the dynamic id test, the map's lookup, a new entry and its insertion.
    e.register(0x0046_9860, |e, a| {
        let yes = e.mem.u32(CF_KNOBS_K) >> 6 & 1 != 0;
        let seen = if yes { CS_DYNAMIC } else { 0 };
        cf_fold(e, 0x9860, seen, &[a[0], a[1]]);
        ret(u32::from(yes))
    });
    e.register(0x009a_4250, |e, a| {
        cf_fold(e, 0x4250, 0, &[a[0], a[1]]);
        let found = e.mem.u32(CF_KNOBS_K) >> 7 & 1 != 0;
        ret(if found { CF_RECORD } else { 0 })
    });
    e.register(0x0084_5880, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        cf_fold(e, 0x5880, CS_LOOKUP_NEW, &[a[0]]);
        ret(a[0])
    });
    e.register(0x0084_4700, |e, a| {
        cf_fold(e, 0x4700, 0, &[a[0], a[1], a[2]]);
        ret(0)
    });
}

/// The family's set-up for these Diffs.
fn cf_common(diff: Diff) -> Diff {
    diff.common()
        .goes_by_address(CF_OTHER)
        .goes_by_address(CELL_WORLD_SPACE)
        .ignore_calls(CF_IN_PLACE)
}

/// The cell's per-frame update of its 3D over every world, the times 0.25, a signalling NaN and
/// minus infinity, and both `large_only`.
#[test]
fn game_update_cell_update_3d() {
    Diff::new(entry!(
        0x0055_1890,
        cell_frame::cell_update_3d(u32, f32, u8)
    ))
    .pass(cf_common)
    .inputs(&[
        Input::Of(CF_SEEDS),
        Input::Of(&[0x3e80_0000, 0x7f80_0001, 0xff80_0000]),
        Input::Flag,
    ])
    .max_cases(240)
    .setup(|e, case| {
        cf_update_world(e, case.word(0));
        vec![CF_CELL, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// A Diff over every world with the words `args` gives.
fn cf_each(diff: Diff, args: fn(&mut Engine) -> Vec<u32>) -> Diff {
    diff.pass(cf_common)
        .inputs(&[Input::Of(CF_SEEDS)])
        .setup(move |e, case| {
            cf_world(e, case.word(0));
            args(e)
        })
}

/// The queueing of a node (`0087aad0`, `0087abb0`) over every world, with a node and with none.
fn cf_queue(diff: Diff) -> Diff {
    diff.pass(cf_common)
        .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            cf_world(e, case.word(0));
            let node = if case.word(1) != 0 {
                CF_NODES + 0x40
            } else {
                0
            };
            vec![CF_QUEUE, node]
        })
}

/// A reference's light or emittance source (`005725f0`, `00569580`) over every world, for the
/// references 0, 4 and 5.
fn cf_reference_getter(diff: Diff) -> Diff {
    diff.pass(cf_common)
        .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, 4, 5])])
        .setup(|e, case| {
            cf_world(e, case.word(0));
            vec![CF_REFS + 0x100 * case.word(1)]
        })
}

/// The cell update's helpers: the distant references' test, the fade's start, the state test,
/// the Havok world, the terrain manager and the parent, the terrain flag, the queueing, the
/// emittance getters, the light's colour and revision, the sky.
#[test]
fn game_update_cell_frame_helpers() {
    Diff::new(entry!(0x0054_95a0, cell_frame::cell_distant_loaded(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_CELL]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_7aa0, cell_frame::cell_start_fade_in(u32)))
        .pass(|d| cf_each(d, |_| vec![CF_CELL]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_7d10, cell_frame::cell_state_set(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_CELL]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_43c0, cell_frame::cell_havok_world(u32) -> u32))
        .pass(|d| cf_each(d, |_| vec![CF_CELL]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_6170, cell_frame::world_terrain_manager(u32) -> u32))
        .pass(|d| cf_each(d, |_| vec![CF_WORLD]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_dd00, cell_frame::sky_instance() -> u32))
        .pass(|d| cf_each(d, |_| vec![]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_6390, cell_frame::world_parent_for(u32, i32) -> u32))
        .pass(cf_common)
        .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[1, 2, 0xffff_ffff])])
        .setup(|e, case| {
            cf_world(e, case.word(0));
            vec![CF_WORLD, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_9260, cell_frame::terrain_set_flag(u32, u8)))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            cf_world(e, 1);
            vec![CF_MANAGER, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_aad0, cell_frame::queue_update(u32, u32)))
        .pass(cf_queue)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_abb0, cell_frame::queue_second(u32, u32)))
        .pass(cf_queue)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_24f0, cell_frame::queue_pending(u32)))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, CF_NODES + 0x40])])
        .setup(|e, case| {
            cf_world(e, 1);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_25f0, cell_frame::reference_light(u32) -> u32))
        .pass(cf_reference_getter)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_9580, cell_frame::reference_emittance_source(u32) -> u32))
        .pass(cf_reference_getter)
        .run()
        .assert_same();
    // The light's colour (a signalling NaN among the words) and revision (wrapping).
    Diff::new(entry!(0x004b_c2e0, cell_frame::light_set_color(u32, u32)))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, 0xffff_ffff, 7])])
        .setup(|e, case| {
            cf_world(e, 1);
            e.mem.set_u32(CF_LIGHTS + 0xa8, case.word(0));
            for (i, w) in [0x3f80_0000u32, 0x7f80_0001, 0x8000_0000]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(CF_COLOR + 4 * i as u32, *w);
            }
            vec![CF_LIGHTS, CF_COLOR]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c2c0, cell_frame::light_bump_revision(u32)))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, 0xffff_ffff, 7])])
        .setup(|e, case| {
            cf_world(e, 1);
            e.mem.set_u32(CF_LIGHTS + 0xa8, case.word(0));
            vec![CF_LIGHTS]
        })
        .run()
        .assert_same();
}

/// Turns the animated reference's knobs by `turn` (0: as the seed has them; 1: as the seed has
/// them but VATS plays the reference back: live, an animated form (0x2a), an animation, a 3D and
/// its owner, bits 27-28 set).
fn cf_turn(e: &mut Engine, seed: u32, turn: u32) {
    if turn == 1 {
        let q = e.mem.u32(CF_KNOBS_Q) & !(1 | 8 | 0x1c0);
        let vats = 0x40 | (1 << 9) | (1 << 25) | (1 << 26) | (1 << 27) | (1 << 28);
        e.mem.set_u32(CF_KNOBS_Q, q | vats);
        cf_anim_reference(e);
    } else if turn != 0 {
        let q = e.mem.u32(CF_KNOBS_Q) ^ mix(seed ^ turn);
        e.mem.set_u32(CF_KNOBS_Q, q);
        cf_anim_reference(e);
    }
}

/// The references' animation step over every world (three times: as the seed has it, with the
/// animated reference's knobs turned, and with VATS playing it back), and its sequence helpers.
#[test]
fn game_update_animation_step() {
    Diff::new(entry!(
        0x0056_7050,
        cell_frame::reference_animation_step(u32)
    ))
    .pass(cf_common)
    .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, 0x5a5a, 1])])
    .setup(|e, case| {
        cf_world(e, case.word(0));
        cf_turn(e, case.word(0), case.word(1));
        vec![CF_ANIM_REF]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0056_72c0,
        cell_frame::reference_end_sequence(u32, u32)
    ))
    .pass(cf_common)
    .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        cf_world(e, case.word(0));
        vec![CF_ANIM_REF, CF_SEQS + 0x80 * case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_b220,
        cell_frame::manager_finish_sequence(u32, u32, f32)
    ))
    .pass(cf_common)
    .inputs(&[Input::Of(&[0, 0x7f80_0001, 0xbf80_0000, 0xffc0_0000])])
    .setup(|e, case| {
        cf_world(e, 1);
        vec![CF_CONTROL, CF_SEQS, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_aa40, cell_frame::manager_set_active(u32, u8)))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 8, 0xffff])])
        .setup(|e, case| {
            cf_world(e, 1);
            e.mem.set_u16(CF_CONTROL + 8, case.word(1) as u16);
            vec![CF_CONTROL, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_aa60, cell_frame::flags_set(u32, u8, u16)))
        .pass(cf_common)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x8001, 0xffff]),
            Input::Of(&[0, 0x1234, 0xffff]),
        ])
        .setup(|e, case| {
            cf_world(e, 1);
            e.mem.set_u16(CF_CONTROL + 8, case.word(2) as u16);
            vec![CF_CONTROL, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_5d20, cell_frame::manager_sequence_at(u32, u32) -> u32))
        .pass(cf_common)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            cf_world(e, 1);
            vec![CF_CONTROL, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_8a30,
        cell_frame::reference_set_last_finished_sequence(u32, u32)
    ))
    .pass(cf_common)
    .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, CF_NAMES])])
    .setup(|e, case| {
        cf_world(e, case.word(0));
        vec![CF_ANIM_REF, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The change flags over every world, both `force`.
#[test]
fn game_update_change_flags() {
    Diff::new(entry!(
        0x0084_a690,
        changes::add_change(u32, u32, u32, bool)
    ))
    .pass(cf_common)
    .inputs(&[
        Input::Of(CF_SEEDS),
        Input::Of(&[0, 4, 0x8000_0001]),
        Input::Flag,
    ])
    .setup(|e, case| {
        cf_world(e, case.word(0));
        vec![CF_SAVE, CF_CHANGE_FORM, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_a620, changes::change_recorded(u32, u32, bool) -> bool))
        .pass(cf_common)
        .inputs(&[Input::Of(CF_SEEDS), Input::Flag])
        .setup(|e, case| {
            cf_world(e, case.word(0));
            vec![CF_SAVE, CF_CHANGE_FORM, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_57b0,
        changes::add_change_flags(u32, u32, u32)
    ))
    .pass(cf_common)
    .inputs(&[Input::Of(CF_SEEDS), Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        cf_world(e, case.word(0));
        vec![0x0350_0040, 0xff00_1234, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_1100, changes::or_bits(u32, u32)))
        .pass(cf_common)
        .inputs(&[
            Input::Of(&[0, 0x11, 0xffff_ffff]),
            Input::Of(&[0, 6, 0x8000_0000]),
        ])
        .setup(|e, case| {
            cf_world(e, 1);
            e.mem.set_u32(CF_RECORD, case.word(0));
            vec![CF_RECORD, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_0f00, changes::game_recording(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_SAVE]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_0f40, changes::flag_244_clear(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_SAVE]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_2480, changes::thread_not_loading(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_SAVE]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_77c0, changes::form_temporary(u32) -> bool))
        .pass(|d| cf_each(d, |_| vec![CF_CHANGE_FORM]))
        .run()
        .assert_same();
}

/// The worlds reach every stand-in's mark (run on the translations), and a node's update swaps the
/// cell's loaded data mid-walk in some world, so the walks after it read the swapped data (its one
/// emittance source, the light form 3, gets its colour).
#[test]
fn game_update_cell_frame_reach() {
    let mut seen = 0u32;
    let mut swapped_source = false;
    for &seed in CF_SEEDS {
        for large in [0u32, 1] {
            let mut e = Engine::new_untyped_for_test();
            cf_update_world(&mut e, seed);
            e.call(0x0055_1890, &[CF_CELL, 0x3e80_0000, large]);
            seen |= e.mem.u32(CF_SEEN);
            if e.mem.u32(CF_SEEN) & CS_SWAP != 0 {
                swapped_source |= e.mem.u32(CF_FORMS + 0x300 + 0x60) != 0;
            }
        }
        for turn in [0u32, 0x5a5a, 1] {
            let mut e = Engine::new_untyped_for_test();
            cf_world(&mut e, seed);
            cf_turn(&mut e, seed, turn);
            e.call(0x0056_7050, &[CF_ANIM_REF]);
            seen |= e.mem.u32(CF_SEEN);
            // The end of a sequence alone (its Havok, motion and change mark arms).
            for i in 0..3 {
                let mut e = Engine::new_untyped_for_test();
                cf_world(&mut e, seed);
                cf_turn(&mut e, seed, turn);
                e.call(0x0056_72c0, &[CF_ANIM_REF, CF_SEQS + 0x80 * i]);
                seen |= e.mem.u32(CF_SEEN);
            }
        }
        let mut e = Engine::new_untyped_for_test();
        cf_world(&mut e, seed);
        e.call(0x0084_a690, &[CF_SAVE, CF_CHANGE_FORM, 4, 0]);
        e.call(0x0046_dd00, &[]);
        seen |= e.mem.u32(CF_SEEN);
    }
    let all = (CS_DYNAMIC << 1) - 1;
    assert_eq!(seen, all, "stand-ins never reached: {:#x}", all & !seen);
    assert!(
        swapped_source,
        "no world swapped the loaded data before the sources' walk"
    );
}

// ---- The grid array (`GridArray`) -------------------------------------------------------------

/// The `GridArray` vtable (0x24 bytes: the slots below 0x20 are the ones the exe calls), the
/// stand-in of each slot, and the stand-ins of `operator delete` and `abs`.
const GRID_VTABLE: u32 = 0x00ff_5000;
const GRID_SLOT_FN: u32 = 0x00ff_6000;

/// The grid's vtable and the stand-ins its members call: each slot folds its slot number, its
/// object and its words into the hash; `operator delete` and `abs` fold theirs (`abs` answers the
/// absolute value as the CRT's does).
fn grid_world(e: &mut Engine) {
    fn slot_body<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
        fold(e, HASH, SLOT ^ a[0], a);
        ret(0)
    }
    let mut slots = vec![0u32; 0x24 / 4];
    macro_rules! grid_slots {
        ($($slot:expr),* $(,)?) => {$(
            slots[$slot / 4] = GRID_SLOT_FN + $slot;
            e.register(GRID_SLOT_FN + $slot, slot_body::<$slot>);
        )*};
    }
    grid_slots!(0x08, 0x14, 0x18, 0x1c, 0x20);
    e.put_vtable(GRID_VTABLE, &slots);
    // The destructor stores the exe's vtable before it calls through it: its slots 8 and 0x1c
    // hold the same stand-ins there.
    let mut real = vec![0u32; 0x28 / 4];
    real[0x08 / 4] = GRID_SLOT_FN + 0x08;
    real[0x1c / 4] = GRID_SLOT_FN + 0x1c;
    e.put_vtable(0x0102_0698, &real);
    e.register(0x0040_1030, |e, a| {
        fold(e, HASH, 0x1030, a);
        ret(0)
    });
    e.register(0x00ec_7d40, |e, a| {
        fold(e, HASH, 0x7d40, a);
        ret((a[0] as i32).wrapping_abs() as u32)
    });
}

/// A `GridArray`-shaped object: its vtable, the centre (10, -3) and `dimension`.
fn grid_array_object(e: &mut Engine, dimension: u32) -> u32 {
    let g = e.mem.alloc(0x10);
    e.mem.set_u32(g, GRID_VTABLE);
    e.mem.set_i32(g + 4, 10);
    e.mem.set_i32(g + 8, -3);
    e.mem.set_u32(g + 0xc, dimension);
    g
}

/// The moves of the shift's loops: none, one to three either way (as words).
const GRID_MOVES: &[u32] = &[0, 1, 2, 3, u32::MAX, u32::MAX - 1, u32::MAX - 2];
/// The sides the shift and detach run with: empty, one, and small enough for the loops.
const GRID_SIDES: &[u32] = &[0, 1, 2, 3, 4];

#[test]
fn grid_array_init_and_destructor() {
    Diff::new(entry!(0x004b_9e70, grid_array::grid_array_init(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            grid_world(e);
            vec![grid_array_object(e, case.word(0) % 4)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_9e50,
        grid_array::grid_array_destructor_body(u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        grid_world(e);
        vec![grid_array_object(e, case.word(0) % 4)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_array_scalar_deleting_destructor_frees_on_bit_zero() {
    Diff::new(entry!(
        0x004b_9e20,
        grid_array::grid_array_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        grid_world(e);
        vec![grid_array_object(e, case.word(0) % 4), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_array_detach_all_visits_every_cell() {
    Diff::new(entry!(
        0x004b_9e90,
        grid_array::grid_array_detach_all_call(u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        grid_world(e);
        vec![grid_array_object(e, case.word(0) % 4)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_9eb0, grid_array::grid_array_detach_all(u32)))
        .common()
        .inputs(&[Input::Of(GRID_SIDES)])
        .setup(|e, case| {
            world(e);
            grid_world(e);
            vec![grid_array_object(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn grid_array_set_center_shifts_by_the_difference() {
    Diff::new(entry!(
        0x004b_9f10,
        grid_array::grid_array_set_center(u32, i32, i32) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x0072_6070, 0x0044_ddc0])
    .goes_by_address(&[0x0072_6070, 0x0044_ddc0])
    .max_cases(3 * 5 * 5)
    .inputs(&[
        Input::Of(&[1, 2, 3]),
        Input::Of(&[10, 11, 9, 0, u32::MAX]),
        Input::Of(&[u32::MAX - 2, u32::MAX, 0, 1, -3i32 as u32]),
    ])
    .setup(|e, case| {
        world(e);
        grid_world(e);
        vec![
            grid_array_object(e, case.word(0)),
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_array_shift_moves_one_step_at_a_time() {
    Diff::new(entry!(
        0x004b_9f70,
        grid_array::grid_array_shift(u32, i32, i32)
    ))
    .common()
    .max_cases(GRID_SIDES.len() * GRID_MOVES.len() * GRID_MOVES.len())
    .inputs(&[
        Input::Of(GRID_SIDES),
        Input::Of(GRID_MOVES),
        Input::Of(GRID_MOVES),
    ])
    .setup(|e, case| {
        world(e);
        grid_world(e);
        vec![
            grid_array_object(e, case.word(0)),
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

// ---- The grid cell array (`GridCellArray`) ----------------------------------------------------

/// What the grid members' translations call as plain Rust functions: the slot getter, the side
/// getter, and (per test) the family members they call directly.
const GRID_PLAIN: &[u32] = &[0x004b_a490, 0x0084_e3a0, 0x0072_6070, 0x0044_ddc0];

/// The grid members' Diff: the common world, with the plain calls of the translations declared.
trait GridDiff {
    fn grid_common(self) -> Diff;
}

impl GridDiff for Diff {
    fn grid_common(self) -> Diff {
        self.common()
            .translation_calls_plainly(GRID_PLAIN)
            .goes_by_address(GRID_PLAIN)
    }
}

/// A stand-in for a call of the grid tests: folds the address it is registered at and its words
/// into the hash, and answers 0.
fn grid_call<const ADDR: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    fold(e, HASH, ADDR, a);
    ret(0)
}

/// The singleton the two singleton passes ask for, and its flag byte.
const GRID_SINGLETON: u32 = CONFIG + 0x40;

/// The world of the grid cell array's members: the common world and grid vtable, the stand-ins of
/// the functions they call, and the pages of the globals they touch.
fn grid_cell_world(e: &mut Engine) {
    world(e);
    grid_world(e);
    e.map(0x0118_9000, 0x1000);
    macro_rules! calls {
        ($($addr:literal),* $(,)?) => {$(
            e.register($addr, grid_call::<$addr>);
        )*};
    }
    calls!(
        0x0054_1c00,
        0x0054_1b80,
        0x0055_46a0,
        0x0055_2bd0,
        0x0055_2970,
        0x0053_74f0,
        0x0055_35f0,
        0x0054_00e0,
        0x0053_fa40,
        0x0055_4960,
        0x0055_49d0,
        0x0045_1570,
        0x004a_0ea0,
        0x00b6_da10,
        0x0045_cec0,
        0x0066_b0d0,
        0x0040_4eb0,
        0x0040_4ee0,
    );
    // A cell's land (from its own word), the singleton (from its word), and the flag at +0x61d.
    e.register(0x0054_6fb0, |e, a| {
        fold(e, HASH, 0x54_6fb0, a);
        ret(e.mem.u32(a[0] + 0x30))
    });
    e.register(0x0045_1010, |e, _| ret(e.mem.u32(GRID_SINGLETON)));
    e.register(0x0042_26e0, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u8(a[0] + 0x61d) as u32
        })
    });
}

/// A `GridCellArray` of `side` x `side` slots holding `cells` (0 is an empty slot), with the array
/// vtable of [`grid_world`] (its `ClearItem` stand-in) and a rendered texture pointer.
fn grid_cell_array(e: &mut Engine, side: u32, cells: &[u32]) -> u32 {
    let g = grid(e, side, cells);
    e.mem.set_u32(g, GRID_VTABLE);
    let texture = e.mem.alloc(0x10);
    e.mem.set_u32(g + 0x24, texture);
    g
}

/// A cell for the grid walks: a loaded cell (state 6) with a land pointer at +0x30.
fn grid_cell(e: &mut Engine, land: u32) -> u32 {
    let c = cell(e, true, true, &[], &[]);
    e.mem.set_u32(c + 0x30, land);
    c
}

/// A grid of `side` x `side` slots, every other one filled with a cell whose land is set.
fn filled_grid(e: &mut Engine, side: u32) -> u32 {
    let cells: Vec<u32> = (0..side * side)
        .map(|i| {
            if i % 2 == 0 {
                grid_cell(e, if i % 4 == 0 { 0x20_0000 + i } else { 0 })
            } else {
                0
            }
        })
        .collect();
    grid_cell_array(e, side, &cells)
}

/// The sides and coordinates the grid members are run with.
const GRID_SIDES_AND_COORDS: &[u32] = &[0, 1, 2, 3, u32::MAX];

#[test]
fn grid_cell_array_destructor_chain() {
    Diff::new(entry!(
        0x004b_a3d0,
        grid_cell_array::grid_cell_array_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .grid_common()
    .translation_calls_plainly(&[0x004b_a400, 0x004b_a600, 0x004b_aec0, 0x0055_9450])
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Of(GRID_SIDES_AND_COORDS), Input::Flag])
    .setup(|e, case| {
        grid_cell_world(e);
        vec![filled_grid(e, case.word(0) % 4), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_a400,
        grid_cell_array::grid_cell_array_destructor_body(u32)
    ))
    .grid_common()
    .translation_calls_plainly(&[0x004b_a600, 0x004b_aec0, 0x0055_9450])
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Of(GRID_SIDES_AND_COORDS)])
    .setup(|e, case| {
        grid_cell_world(e);
        let grid = filled_grid(e, case.word(0) % 4);
        let texture = if case.word(0) & 4 != 0 {
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(texture, 0xabc);
            texture
        } else {
            0
        };
        e.mem.set_u32(grid + 0x24, texture);
        vec![grid]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_slot_stores() {
    Diff::new(entry!(
        0x004b_a4e0,
        grid_cell_array::fn_004ba4e0(u32, u32, u32, u32)
    ))
    .grid_common()
    .max_cases(4 * 4 * 3)
    .inputs(&[
        Input::Of(&[2, 3]),
        Input::Of(GRID_SIDES_AND_COORDS),
        Input::Of(GRID_SIDES_AND_COORDS),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        grid_cell_world(e);
        let cells: Vec<u32> = (0..9).map(|_| e.mem.alloc(0x10)).collect();
        let grid = grid_cell_array(e, case.word(0), &cells);
        let holder = match case.word(3) {
            0 => 0,
            n => {
                let h = e.mem.alloc(4);
                e.mem.set_u32(h, 0x100 * n);
                h
            }
        };
        vec![grid, case.word(1), case.word(2), holder]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_a550,
        grid_cell_array::grid_cell_array_set(u32, u32, u32, u32)
    ))
    .grid_common()
    .max_cases(4 * 4 * 2)
    .inputs(&[
        Input::Of(&[2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .setup(|e, case| {
        grid_cell_world(e);
        let cells: Vec<u32> = (0..9).map(|_| e.mem.alloc(0x10)).collect();
        let grid = grid_cell_array(e, case.word(0), &cells);
        let cell = if case.word(3) != 0 { 0x1234 } else { 0 };
        vec![grid, case.word(1), case.word(2), cell]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_get_attached_tests_filled_slots() {
    Diff::new(entry!(
        0x004b_a5a0,
        grid_cell_array::grid_cell_array_get_attached(u32, u32, u32) -> bool
    ))
    .grid_common()
    .max_cases(4 * 4)
    .inputs(&[Input::Of(&[2]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        grid_cell_world(e);
        let cells: Vec<u32> = (0..4)
            .map(|i| {
                let c = cell(e, i % 2 == 0, true, &[], &[]);
                e.mem.set_u8(c + 0x26, if i % 3 == 0 { 6 } else { 5 });
                c
            })
            .collect();
        vec![
            grid_cell_array(e, case.word(0), &cells),
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_init_and_kill_all() {
    Diff::new(entry!(
        0x004b_a5e0,
        grid_cell_array::grid_cell_array_init(u32)
    ))
    .grid_common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        grid_cell_world(e);
        let _ = case;
        vec![grid_cell_array(e, 2, &[0, 0, 0, 0])]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_a600,
        grid_cell_array::grid_cell_array_kill_all(u32)
    ))
    .grid_common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        grid_cell_world(e);
        let owner = e.mem.alloc(0x700);
        e.mem.set_u8(owner + 0x61d, case.word(0) as u8);
        e.mem.set_u32(0x011c_3f2c, owner);
        vec![grid_cell_array(e, 2, &[0, 0, 0, 0])]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_set_center_stores_the_world_centre() {
    Diff::new(entry!(
        0x004b_a630,
        grid_cell_array::grid_cell_array_set_center(u32, i32, i32) -> bool
    ))
    .grid_common()
    .inputs(&[
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, u32::MAX]),
        Input::Of(&[0, 2, u32::MAX]),
    ])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = grid_cell_array(e, 2, &[0, 0, 0, 0]);
        e.mem.set_i32(g + 4, 1);
        e.mem.set_i32(g + 8, 2);
        vec![g, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_clear_move_and_swap() {
    Diff::new(entry!(
        0x004b_a700,
        grid_cell_array::grid_cell_array_clear_item(u32, u32, u32)
    ))
    .grid_common()
    .max_cases(3 * 4 * 4)
    .inputs(&[Input::Of(&[2]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = filled_grid(e, case.word(0));
        e.mem.set_u8(g + 0x20, 1);
        vec![g, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_a740,
        grid_cell_array::grid_cell_array_move_item(u32, u32, u32, u32, u32)
    ))
    .grid_common()
    .translation_calls_plainly(&[0x004b_a4e0])
    .goes_by_address(&[0x004b_a4e0])
    .max_cases(3 * 4 * 4 * 2)
    .inputs(&[
        Input::Of(&[2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = filled_grid(e, case.word(0));
        vec![g, case.word(1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_a770,
        grid_cell_array::grid_cell_array_swap_item(u32, u32, u32, u32, u32)
    ))
    .grid_common()
    .translation_calls_plainly(&[0x004b_a4e0])
    .goes_by_address(&[0x004b_a4e0])
    .max_cases(3 * 4 * 4)
    .inputs(&[
        Input::Of(&[2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[1]),
    ])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = filled_grid(e, case.word(0));
        vec![g, case.word(1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn grid_cell_array_walks() {
    Diff::new(entry!(0x004b_a7d0, grid_cell_array::fn_004ba7d0(u32)))
        .grid_common()
        .inputs(&[Input::Of(&[2, 3]), Input::Flag])
        .setup(|e, case| {
            grid_cell_world(e);
            let g = filled_grid(e, case.word(0));
            e.mem.set_u8(g + 0x20, case.word(1) as u8);
            vec![g]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_a8d0, grid_cell_array::fn_004ba8d0(u32)))
        .grid_common()
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, case| {
            grid_cell_world(e);
            vec![filled_grid(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_a960,
        grid_cell_array::grid_cell_array_attach_to_world(u32, u32, u32, u32)
    ))
    .grid_common()
    .max_cases(3 * 4 * 4)
    .inputs(&[Input::Of(&[2]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = filled_grid(e, case.word(0));
        vec![g, 0x0800_0000, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_aca0, grid_cell_array::fn_004baca0(u32, u8)))
        .grid_common()
        .inputs(&[Input::Of(&[2, 3]), Input::Flag])
        .setup(|e, case| {
            grid_cell_world(e);
            vec![filled_grid(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_ad40, grid_cell_array::fn_004bad40(u32)))
        .grid_common()
        .translation_calls_plainly(&[0x004b_ae00])
        .goes_by_address(&[0x004b_ae00])
        .inputs(&[Input::Of(&[2, 3]), Input::Flag])
        .setup(|e, case| {
            grid_cell_world(e);
            let singleton = e.mem.alloc(0x20);
            e.mem.set_u32(
                GRID_SINGLETON,
                if case.word(1) != 0 { singleton } else { 0 },
            );
            e.mem.set_u8(singleton + 0x16, case.word(1) as u8);
            vec![filled_grid(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_ae00, grid_cell_array::fn_004bae00(u32) -> u8))
        .grid_common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            grid_cell_world(e);
            let object = e.mem.alloc(0x20);
            e.mem.set_u16(object + 0x16, case.word(0) as u16);
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_ae20, grid_cell_array::fn_004bae20(u32, u8)))
        .grid_common()
        .inputs(&[Input::Of(&[2, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            grid_cell_world(e);
            e.mem.set_u32(
                GRID_SINGLETON,
                if case.word(2) != 0 { 0x0900_0000 } else { 0 },
            );
            vec![filled_grid(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn grid_cell_array_clear_canopy_shadow_mask_texture() {
    Diff::new(entry!(
        0x004b_aec0,
        grid_cell_array::grid_cell_array_clear_canopy_shadow_mask_texture(u32)
    ))
    .grid_common()
    .translation_calls_plainly(&[0x0055_9450])
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        grid_cell_world(e);
        let g = grid_cell_array(e, 2, &[0, 0, 0, 0]);
        let texture = if case.word(0) != 0 {
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(texture, 0xabc);
            texture
        } else {
            0
        };
        e.mem.set_u32(g + 0x24, texture);
        vec![g]
    })
    .run()
    .assert_same();
}
