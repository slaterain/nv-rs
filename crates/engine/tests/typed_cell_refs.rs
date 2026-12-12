//! The differential test of every typed function of the cell references family
//! (`engine_typed::cell_refs`) against its translation.
//!
//! The world of `0054bcf0`: a cell whose list of references is built from a seed: none to seven
//! references (now and then a null item), each with a base form (none, one of the two marker forms,
//! or an ordinary one of type 0x23, 0x2a, 0x1e or 0x15 with or without its flag `0x40000000`), form
//! flags `0x800` / `0x20` or none, an extra list whose `ScriptLocals` are absent, fresh or already
//! built, a 3D or none, and one of two vtables: `TESObjectREFR`'s own slots (the exe functions at
//! 0x100, 0x224 and 0x1d0, so the typed side's direct branches run) or stand-ins that answer words
//! kept in the reference. The seed also sets the game loader's word (0 to 4, and 6: its bit 1 is
//! the flag), whether `TES` accepts the cell and whether the cell has a 3D.
//!
//! What stands in: the work the pass hands on (`Load3D`, the cell's scripts and the steps after
//! them, the lock, `TES`'s test and priority, `SetActionFlag`, the cast, the process lists, the
//! attach, the cell's state) and `Script::InitActionList`'s callees; the reattach check
//! (`0054df30`, this family's) runs as itself and stops at the game loader's flag, which the stand-in
//! answers set at its first ask. The model loader's queue
//! (`00444850`, this family's) runs as itself on a loader with two stand-in maps, its own callees
//! standing in as in its test below.
//!
//! The finish of a task on main (`0043fdf0` and the attaches it reaches, `00440ba0`) runs on a task,
//! a reference and its cells from a seed, the cell's lock standing in; `TES`'s load runs as itself
//! and hands the reference to a stand-in slot.
//!
//! `TES`'s load of a reference into the scene (`00451ef0`) runs on a reference, its base form, its
//! cell and the source task from a seed, the work it hands on standing in.
//!
//! The reference ID's walk of the scene graph (`004b6dc0`) runs on a tree from a seed (the exe's
//! node and geometry slots and stand-ins), and `NiAVObject::GetProperty` (`00a59d30`) on a
//! geometry's list of properties from a seed.
//!
//! The shadow scene node's add of an object and its lighting update (`00b5eeb0`, `00b5d9f0`) and
//! the add at the tail of a list of counted pointers (`00a5a310`) run on a shadow scene node, its
//! queues, their lock and an object from a seed, the list node pool standing in.
//!
//! `TESObjectREFR::InitScript` (`00565730`), the script of a form (`004826d0`), the reference's
//! container (`0055d310`) and the actor classes' slot 0x1a4 (`008ae600`) run on a reference, its
//! forms and its extra data list from a seed, the work `InitScript` hands on standing in.
//!
//! The extra data list's functions (`0040ec80` to `00411ea0`) run on a list from a seed: its chain,
//! its type bitmap, the thread's cache, the extra data lock and JIP's head site, the extra data's
//! delete and the reference lists' destructors standing in; its constructors run on junk.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{self, CELL_REFS};

#[path = "rtti/records.rs"]
mod rtti_records;
use rtti_records::Rtti;

// The reference's small members: enable parents, package start location, leveled base, talking
// activator and the loaded data's flags.
#[path = "typed_cell_refs/refr_members.rs"]
mod refr_members;
// `TESObjectREFR::Load3D`.
#[path = "typed_cell_refs/load_3d.rs"]
mod load_3d;
// `TESObjectREFR::InitHavokForPlaceableWater`.
#[path = "typed_cell_refs/placeable_water.rs"]
mod placeable_water;
// The batch unplaced-a-002's light setters, the saved list's fix-up and the small wrappers.
#[path = "typed_cell_refs/unplaced_a.rs"]
mod unplaced_a;
// The Havok glue's small members: `bhkWorldObject`, `bhkEntity`, `bhkRigidBody` and
// `bhkCollisionObject`.
#[path = "typed_cell_refs/havok_members.rs"]
mod havok_members;
// The model loader's small members: the add-on flag, the drain, the timer, the texture map's
// forwarders and the IO task base.
#[path = "typed_cell_refs/loader_members.rs"]
mod loader_members;
// The cell's walks over its references and doors, and the centre-on-cell placement.
#[path = "typed_cell_refs/cell_walks.rs"]
mod cell_walks;
// The cell's local map pictures.
#[path = "typed_cell_refs/local_map.rs"]
mod local_map;
// The cell's records in the master files and its temp data's load and unload.
#[path = "typed_cell_refs/cell_file.rs"]
mod cell_file;
// The cell's small members: world space, flags, scale by location and detailed string.
#[path = "typed_cell_refs/cell_members.rs"]
mod cell_members;
// The reference's lifecycle members: sequence save and load, `CreateReference`, the form flags.
#[path = "typed_cell_refs/refr_lifecycle.rs"]
mod refr_lifecycle;
// The reference's persistence and animation members: `MustRefPersist`, `SetRefPersists`,
// `InitAnimation`, `BuildKFFileList`.
#[path = "typed_cell_refs/refr_animation.rs"]
mod refr_animation;
// The reference's script, scale, ownership, encounter zone and calc level members.
#[path = "typed_cell_refs/refr_ownership.rs"]
mod refr_ownership;

/// What `TESObjectREFR::GetRefPersists` (`005653d0`, the family's) reads of a reference, so it runs
/// as itself: its form flag `0x400` (`iFormFlags`, +8) from bit 0 of `bits`; its files
/// (`TESForm::GetFile`'s list at +0x10): one when bit 1 is set, none else; and the answer of
/// `TESFile::GetMaster` (`00471c20`) from bit 2, kept in the file and in the reference (a world whose
/// `GetFile` stands in answers the reference itself). With a file whose `GetMaster` answers 0 it
/// persists whatever its flag says.
fn give_persistence(e: &mut Engine, reference: u32, bits: u32) {
    let master = bits >> 2 & 1;
    let file = if bits & 2 == 0 {
        0
    } else {
        let file = e.mem.alloc(PERSIST_MASTER + 4);
        e.mem.set_u32(file + PERSIST_MASTER, master);
        file
    };
    e.mem.set_u32(reference + 0x10, file);
    e.mem.set_u32(reference + 0x14, 0);
    e.mem.set_u32(reference + PERSIST_MASTER, master);
    let flags = e.mem.u32(reference + 8);
    let flags = if bits & 1 != 0 {
        flags | 0x400
    } else {
        flags & !0x400
    };
    e.mem.set_u32(reference + 8, flags);
}

/// Where [`give_persistence`] keeps `GetMaster`'s answer.
const PERSIST_MASTER: u32 = 0x7c;
/// The data handler (a global) `GetRefPersists` asks two tests of: `004516b0` (stands in, false)
/// and `bClearingData` (+0x61d, `004226e0`, the extra data family's).
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;

/// The callees of `GetRefPersists` that have no native body, and a data handler that is not
/// clearing its data.
fn persistence_stand_ins(e: &mut Engine) {
    e.register(0x0045_16b0, |_, _| ret(0));
    e.register(0x0047_1c20, |e, a| ret(e.mem.u32(a[0] + PERSIST_MASTER)));
    let handler = e.mem.alloc(0x620);
    e.mem.set_u8(handler + 0x61d, 0);
    e.set_global(DATA_HANDLER_POINTER, handler);
}

/// Where the stand-in slots are registered: `VT_FN + slot`.
const VT_FN: u32 = 0x00ff_4000;
/// The answers the doubles give, at fixed words of a page of their own.
const CONTROL: u32 = 0x0300_0000;
const NODE_3D: u32 = CONTROL;
/// Whether the game loader's flag (`0042ce10`) was asked yet: the first ask is the reattach
/// check's (`0054df30`), which it stops at once.
const LOADER_ASKED: u32 = CONTROL + 4;
const TES_ACCEPTS: u32 = CONTROL + 8;
const PRIORITY: u32 = CONTROL + 0xc;
/// The cell's list head while it is out of sight ([`stand_ins`]).
const LIST_ASIDE: u32 = CONTROL + 0x10;
/// The cell's detach time (`00546af0`) where the reattach check and the restore see the list
/// ([`walked_world`]).
const DETACH_TIME: u32 = CONTROL + 0x18;
/// What the script run manager's instance answers (never read).
const MANAGER: u32 = 0x0123_4560;

/// The globals the pass reads.
const TES_POINTER: u32 = 0x011d_ea10;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
const ROOM_MARKER_FORM: u32 = 0x011c_a238;
const MARKER_FORM: u32 = 0x011c_a230;

/// A reference's words the stand-in slots and the cast answer from.
const ANSWER_IS_ACTOR: u32 = 0x100;
const ANSWER_KIND: u32 = 0x104;
const ANSWER_3D: u32 = 0x108;
const ANSWER_CAST: u32 = 0x10c;

/// The callees that stand in.
const DOUBLES: [u32; 18] = [
    0x0054_5cf0, // TESObjectCELL::Load3D
    0x0054_c740, // the cell's scripts
    0x0086_7e30, // the game's time, which 00550c60 reads
    0x0045_3490, // TES's test of the cell
    0x0043_d410, // the vector constructor
    0x00a5_9c60, // the 3D's translation
    0x0054_bc10, // the accepted cell's pass
    0x0054_1ac0, // the cell's lock
    0x0054_1ae0,
    0x0045_8be0, // TES's priority for the cell
    0x005a_c750, // Script::SetActionFlag
    0x00ec_43fb, // __RTDynamicCast
    0x0096_f400, // ProcessLists::RemoveActorFromTempChangeList
    0x0054_8880, // TESObjectCELL::AttachReference3D
    0x0055_35f0, // the flagged cell's step
    0x0045_12a0, // the cell's state
    0x0041_8830, // the extra list's ScriptLocals
    0x005e_24d0, // the script run manager's instance
];

/// The Gamebryo heap behind `00aa13e0` and `00aa1460` (native in the CRT family): the allocator
/// reference at `011f6080`, through a word to an allocator whose vtable's +4 and +8 are `allocate`
/// and `free` (thiscall: after the allocator, allocate's first word points at the size; free's are block, 3, size).
fn gamebryo_heap(e: &mut Engine, allocate: AbiFn, free: AbiFn) {
    if !e.mem.is_mapped(0x011f_6080) {
        e.map(0x011f_6000, 0x1000);
    }
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, 0x00ff_e100);
    e.mem.set_u32(vtable + 8, 0x00ff_e104);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(0x011f_6080, holder);
    e.register(0x00ff_e100, allocate);
    e.register(0x00ff_e104, free);
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A stand-in slot: the answer its object keeps at `AT`.
fn answer_of<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

/// The doubles that count their calls: double `K` counts at `COUNTS + 4 * K` and keeps the last
/// word it was handed (its first past `this` when it has one) at `COUNTS + 0x40 + 4 * K`, so what
/// it was handed shows in memory as well as in the call log.
const COUNTS: u32 = CONTROL + 0x100;
const QUEUED: u32 = 0;
const ATTACHED: u32 = 1;
const ACTION_FLAGS: u32 = 2;
const ACTOR_STEPS: u32 = 3;
const KIND_STEPS: u32 = 4;
const ACTION_LISTS: u32 = 5;
/// The reattach check's and the restore's steps where they see the list ([`walked_world`]): the
/// actors' time checks, the detach time cleared, the base forms' actor base tests and the
/// references' slot 0x22c. (Its persistence and encounter zone asks are the family's: the call log
/// counts them.)
const TIME_CHECKS: u32 = 8;
const DETACH_CLEARED: u32 = 9;
const BASE_TESTS: u32 = 10;
const SLOT_22C: u32 = 11;

fn counted<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let count = e.mem.u32(COUNTS + 4 * K);
    e.mem.set_u32(COUNTS + 4 * K, count + 1);
    e.mem
        .set_u32(COUNTS + 0x40 + 4 * K, a.get(1).copied().unwrap_or(a[0]));
    Ret::default()
}

/// The model loader's queue: counted, and each reference it was handed kept in order at
/// `QUEUE_LOG`.
const QUEUE_LOG: u32 = CONTROL + 0x400;

fn queue_reference(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(COUNTS + 4 * QUEUED);
    e.mem.set_u32(QUEUE_LOG + 4 * (n % 0x40), a[1]);
    counted::<QUEUED>(e, a)
}

fn stand_ins(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    for page in [0x011c_3000, 0x011c_a000, 0x011d_d000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    for addr in DOUBLES {
        e.register(addr, nothing);
    }
    e.register(0x0054_5cf0, |e, _| ret(e.mem.u32(NODE_3D)));
    // The cell's scripts put the cell's list head aside and `TES`'s test puts it back, so the steps
    // between, `0054df30` and `00550c60` (which walks the list and has its own test), see an empty
    // cell.
    e.register(0x0054_c740, |e, a| {
        for i in 0..2 {
            let word = e.mem.u32(a[0] + 0xac + 4 * i);
            e.mem.set_u32(LIST_ASIDE + 4 * i, word);
            e.mem.set_u32(a[0] + 0xac + 4 * i, 0);
        }
        Ret::default()
    });
    e.register(0x0045_3490, |e, a| {
        for i in 0..2 {
            let word = e.mem.u32(LIST_ASIDE + 4 * i);
            e.mem.set_u32(a[1] + 0xac + 4 * i, word);
        }
        ret(e.mem.u32(TES_ACCEPTS))
    });
    e.register(0x0045_8be0, |e, _| ret(e.mem.u32(PRIORITY)));
    // The cast: the word its object keeps (null for none, as the exe's).
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + ANSWER_CAST)
        })
    });
    e.register(0x0043_d410, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret(a[0])
    });
    e.register(0x0045_12a0, |e, a| {
        e.mem.set_u8(a[0] + 0x26, a[1] as u8);
        Ret::default()
    });
    e.register(0x0054_8880, counted::<ATTACHED>);
    e.register(0x005a_c750, counted::<ACTION_FLAGS>);
    // `ScriptLocals` of a list: the word after the list's own.
    e.register(0x0041_8830, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x005e_24d0, |_, _| ret(MANAGER));
    // The manager's `InitActionList`: the locals get an action list.
    e.register(0x005e_2730, |e, a| {
        e.mem.set_u32(a[3] + 8, a[2]);
        counted::<ACTION_LISTS>(e, a)
    });
    e.register(VT_FN + 0x100, answer_of::<ANSWER_IS_ACTOR>);
    e.register(VT_FN + 0x224, answer_of::<ANSWER_KIND>);
    e.register(VT_FN + 0x1d0, answer_of::<ANSWER_3D>);
    e.register(VT_FN + 0x240, counted::<ACTOR_STEPS>);
    e.register(VT_FN + 0x260, counted::<KIND_STEPS>);
}

/// A small fixed sequence from the seed (a linear congruential generator).
struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

/// A vtable: `TESObjectREFR`'s slots as the exe holds them, or every slot a stand-in.
fn vtable(e: &mut Engine, own: bool) -> u32 {
    let vt = e.mem.alloc(0x310);
    for slot in [0x100, 0x224, 0x1d0, 0x240, 0x260, 0x308] {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    if own {
        e.mem.set_u32(vt + 0x100, 0x0047_c850);
        e.mem.set_u32(vt + 0x224, 0x0057_25b0);
        e.mem.set_u32(vt + 0x1d0, 0x0043_fcd0);
    }
    vt
}

fn base_form(e: &mut Engine, kind: u8, flags: u32) -> u32 {
    let form = e.mem.alloc(0x50);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 0x48, flags);
    form
}

/// One reference from the draw.
fn reference(e: &mut Engine, d: &mut Draw, vtables: [u32; 2], markers: [u32; 2]) -> u32 {
    let r = e.mem.alloc(0x120);
    let own = d.next(3) != 0;
    e.mem.set_u32(r, vtables[usize::from(own)]);
    e.mem
        .set_u8(r + 4, [0x3a, 0x3d, 0x40, 0x69, 0x3b][d.next(5) as usize]);
    e.mem
        .set_u32(r + 8, [0, 0, 0, 0x800, 0x20][d.next(5) as usize]);
    let has_3d = d.next(3) != 0;
    let base = match d.next(6) {
        0 if !has_3d => 0,
        1 => markers[0],
        2 => markers[1],
        _ => {
            let kind = [0x23, 0x23, 0x2a, 0x1e, 0x15][d.next(5) as usize];
            base_form(e, kind, [0, 0x4000_0000][d.next(2) as usize])
        }
    };
    e.mem.set_u32(r + 0x20, base);
    if base == 0 {
        // No base form: its form flag stops it before the queue, which reads the base form's type
        // (as the exe does: the game's references always have one).
        e.mem.set_u32(r + 8, 0x20);
    }
    // The extra list's `ScriptLocals`: none, fresh, or with an action list.
    let locals = match d.next(3) {
        0 => 0,
        n => {
            let l = e.mem.alloc(0x10);
            e.mem.set_u32(l, 0x0500_0000 + d.next(0x100));
            e.mem.set_u32(l + 8, n - 1);
            l
        }
    };
    e.mem.set_u32(r + 0x48, locals);
    let node = if has_3d { e.mem.alloc(0x10) } else { 0 };
    if own && node != 0 {
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data + 0x14, node);
        e.mem.set_u32(r + 0x64, data);
    }
    e.mem.set_u32(r + ANSWER_IS_ACTOR, d.next(3) / 2);
    e.mem.set_u32(r + ANSWER_KIND, d.next(2));
    e.mem.set_u32(r + ANSWER_3D, node);
    e.mem
        .set_u32(r + ANSWER_CAST, if d.next(4) == 0 { 0 } else { r });
    r
}

/// The world of a seed: its cell.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    e.register(0x0042_ce10, |e, a| {
        let first = e.mem.u32(LOADER_ASKED) == 0;
        e.mem.set_u32(LOADER_ASKED, 1);
        ret(u32::from(first || e.mem.u32(a[0] + 0x244) & 2 != 0))
    });
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1);
    e.mem
        .set_u32(NODE_3D, if d.next(2) == 0 { 0 } else { 0x0700_0000 });
    // The draw that once chose the reattach check's answer, kept so the seeds' worlds stay as they were.
    d.next(2);
    e.mem.set_u32(TES_ACCEPTS, u32::from(seed % 8 == 5));
    e.mem.set_u32(PRIORITY, 0x30 + d.next(4));
    let loader = e.mem.alloc(0x250);
    e.mem
        .set_u32(loader + 0x244, [0, 0, 1, 2, 3, 4, 6][d.next(7) as usize]);
    e.set_global(GAME_LOADER_POINTER, loader);
    e.set_global(TES_POINTER, 0x7000u32);
    e.set_global(SAVE_GAME_POINTER, 0x7100u32);
    // The model loader with two stand-in maps, so its queue (`00444850`) runs as itself.
    queue_doubles(e);
    let model_loader = e.mem.alloc(0x20);
    let queued = test_map(e, false, true);
    let later_map = test_map(e, false, true);
    e.mem.set_u32(model_loader + 8, queued);
    e.mem.set_u32(model_loader + 0xc, later_map);
    e.set_global(MODEL_LOADER_POINTER, model_loader);
    let markers = [base_form(e, 0x20, 0), base_form(e, 0x20, 0)];
    e.set_global(ROOM_MARKER_FORM, markers[0]);
    e.set_global(MARKER_FORM, markers[1]);
    let vtables = [vtable(e, false), vtable(e, true)];
    let cell = e.mem.alloc(0x100);
    let count = d.next(8);
    let mut node = cell + 0xac;
    for i in 0..count {
        let item = if d.next(9) == 0 {
            0
        } else {
            reference(e, &mut d, vtables, markers)
        };
        e.mem.set_u32(node, item);
        if i + 1 < count {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    cell
}

/// The game's time and the encounter zones' delay where the reattach check sees the list: a detach
/// time of 950 is not long enough, one of 0 is none.
const NOW: u32 = 1000;
const ZONE_DELAY: u32 = 100;
const DETACHES: &[u32] = &[0, 950];
/// A base form's word its actor base test (slot 0xf8) answers.
const BASE_TEST_ANSWER: u32 = 0x4c;

/// The seed's world with its list in sight of the reattach check (`0054df30`) and the leveled
/// bases' restore (`00550c60`): the cell's scripts and `TES`'s test leave the list alone, `TES`
/// does not accept the cell, the game loader's flag is clear for every ask, the null references and
/// those without a base form are taken out of the list (the walks read every base form), the base
/// forms get a vtable whose actor base test answers 0 or 1 in turn and the references' slot 0x22c
/// answers 1. The detach time `detach` makes the check answer 1 (none: the persistence walk) or 0
/// (not long enough: every reference skipped by its zone or its time check), which the pass hands
/// to the restore.
///
/// `GetRefPersists` (`005653d0`) and `GetEncounterZone` (`00567d20`) run as themselves: each
/// reference's persistence is one of [`give_persistence`]'s eight in turn from the seed (a
/// persistent actor then fails its time check, so no slot 0x208 is asked); the zone's extra data
/// and world space stand in with none and the cell's zone is none, so every reference's zone is
/// the cell's.
fn walked_world(e: &mut Engine, seed: u32, detach: u32) -> u32 {
    let cell = world(e, seed);
    e.register(0x0054_c740, nothing);
    e.register(0x0045_3490, |_, _| ret(0));
    e.mem.set_u32(TES_ACCEPTS, 0);
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    let word = e.mem.u32(loader + 0x244);
    e.mem.set_u32(loader + 0x244, word & !2);
    e.register(0x0042_ce10, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x244) & 2 != 0))
    });
    e.mem.set_u32(DETACH_TIME, detach);
    e.register(0x0086_7e30, |_, _| ret(NOW));
    e.register(0x0054_6af0, |e, _| ret(e.mem.u32(DETACH_TIME)));
    e.register(0x0054_6c20, |_, _| ret(0));
    e.register(0x0052_6100, |_, _| ret(ZONE_DELAY));
    e.register(0x0054_6b10, counted::<DETACH_CLEARED>);
    persistence_stand_ins(e);
    e.register(0x0042_1c30, |_, _| ret(0));
    e.register(0x0057_5d70, |_, _| ret(0));
    e.register(0x0088_1c90, |e, a| {
        counted::<TIME_CHECKS>(e, a);
        ret(0)
    });
    e.register(VT_FN + 0xf8, |e, a| {
        counted::<BASE_TESTS>(e, a);
        ret(e.mem.u32(a[0] + BASE_TEST_ANSWER))
    });
    e.register(VT_FN + 0x22c, |e, a| {
        counted::<SLOT_22C>(e, a);
        ret(1)
    });
    let base_vt = e.mem.alloc(0x100);
    e.mem.set_u32(base_vt + 0xf8, VT_FN + 0xf8);
    let mut items = vec![];
    let mut node = cell + 0xac;
    while node != 0 {
        let item = e.mem.u32(node);
        if item != 0 && e.mem.u32(item + 0x20) != 0 {
            items.push(item);
        }
        node = e.mem.u32(node + 4);
    }
    let mut node = cell + 0xac;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        give_persistence(e, *item, (seed + i as u32) % 8);
        let base = e.mem.u32(item + 0x20);
        e.mem.set_u32(base, base_vt);
        e.mem.set_u32(base + BASE_TEST_ANSWER, (i % 2) as u32);
        let vt = e.mem.u32(*item);
        e.mem.set_u32(vt + 0x22c, VT_FN + 0x22c);
        if i + 1 == items.len() {
            e.mem.set_u32(node + 4, 0);
        } else {
            node = e.mem.u32(node + 4);
        }
    }
    if items.is_empty() {
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0);
    }
    cell
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73,
    74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
];

/// The pass against its translation, over the seeds' worlds and both values of `flag`.
#[test]
fn references_after_load() {
    Diff::new(entry!(
        0x0054_bcf0,
        cell_refs::references_after_load(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0047_c850, 0x0043_fcd0])
    // `00550c60`'s cell lock (the game update family's), a stand-in here.
    .goes_by_address(&[0x0054_1ac0, 0x0054_1ae0])
    // The model loader's queue runs as itself: its other families' calls by address, its in-place
    // calls ignored.
    .goes_by_address(&[0x0040_b460, 0x008d_6f30])
    // The reattach check's ask of the game loader's flag (the extra data family's).
    .goes_by_address(&[0x0042_ce10])
    .ignore_calls(QUEUE_INLINED)
    // Read in place: the game loader's flag, the extra list, the form type, the base form's flag
    // test and its two steps, the cell's list.
    .ignore_calls(&[
        0x0042_ce10,
        0x005d_43c0,
        0x0040_1170,
        0x0045_2440,
        0x0045_2460,
        0x0062_4700,
        0x0096_04f0,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

/// The pass against its translation where the reattach check and the restore see the list: the
/// check answers 1 and 0, and the pass hands each on to the restore.
#[test]
fn references_after_load_with_the_list_in_sight() {
    Diff::new(entry!(
        0x0054_bcf0,
        cell_refs::references_after_load(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0047_c850, 0x0043_fcd0])
    .goes_by_address(&[0x0054_1ac0, 0x0054_1ae0])
    .goes_by_address(&[0x0040_b460, 0x008d_6f30])
    .goes_by_address(&[0x0042_ce10])
    // `GetRefPersists`' file and data handler test, `GetEncounterZone`'s extra data zone.
    .goes_by_address(&[0x0048_4e60, 0x0042_26e0, 0x0042_1c30])
    .ignore_calls(QUEUE_INLINED)
    .ignore_calls(&[
        0x0042_ce10,
        0x005d_43c0,
        0x0040_1170,
        0x0045_2440,
        0x0045_2460,
        0x0062_4700,
        0x0096_04f0,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Of(DETACHES), Input::Flag])
    .max_cases(SEEDS.len() * 4)
    .setup(|e, case| vec![walked_world(e, case.word(0), case.word(1)), case.word(2)])
    .run()
    .assert_same();
}

/// Where the list is in sight, the seeds' cells hold references, the reattach check walks them
/// (asking persistence with no detach time, where actors that persist and ones that do not go on to
/// their time check or not; zones and time checks with one), answers 1 and 0, and the pass hands
/// that answer to the restore (`00550c60`'s word), whose walk tests base forms that are actor
/// bases and ones that are not.
#[test]
fn the_list_in_sight_reaches_both_answers_and_the_walks() {
    let mut handed = [0u32; 2];
    let (mut persist, mut zones, mut times, mut cleared, mut tests, mut slot_22c) =
        (0, 0, 0, 0, 0, 0);
    // With no detach time: the actors' persistence asks, and the time checks of those that persist.
    let (mut actors_asked, mut actors_persisting) = (0, 0);
    for &seed in SEEDS {
        for (i, &detach) in DETACHES.iter().enumerate() {
            let mut e = Engine::new_untyped_for_test();
            let cell = walked_world(&mut e, seed, detach);
            e.register(0x0044_4850, queue_reference);
            e.call_log = Some(vec![]);
            e.call(0x0054_bcf0, &args![cell, 0u32]);
            let log = e.call_log.take().unwrap_or_default();
            let expected = u32::from(i == 0);
            let words: Vec<u32> = log
                .iter()
                .filter(|(a, _)| *a == 0x0055_0c60)
                .map(|(_, w)| w[1])
                .collect();
            assert_eq!(words, [expected], "seed {seed}, detach {detach}");
            if e.mem.u32(cell + 0xac) != 0 {
                handed[i] += 1;
            }
            let n = |k: u32| e.mem.u32(COUNTS + 4 * k);
            let calls = |at: u32| log.iter().filter(|(a, _)| *a == at).count() as u32;
            persist += calls(0x0056_53d0);
            zones += calls(0x0056_7d20);
            if i == 0 {
                actors_asked += calls(0x0056_53d0);
                actors_persisting += n(TIME_CHECKS);
            }
            times += n(TIME_CHECKS);
            cleared += n(DETACH_CLEARED);
            tests += n(BASE_TESTS);
            slot_22c += n(SLOT_22C);
        }
    }
    assert!(
        handed.iter().all(|n| *n > 0),
        "non-empty cells handed 1 and 0: {handed:?}"
    );
    assert!(
        persist > 0 && zones > 0 && times > 0 && cleared > 0,
        "persist {persist}, zones {zones}, time checks {times}, cleared {cleared}"
    );
    assert!(
        actors_persisting > 0 && actors_persisting < actors_asked,
        "actors asked {actors_asked}, persisting {actors_persisting}"
    );
    assert!(
        tests > slot_22c && slot_22c > 0,
        "base tests {tests}, slot 0x22c {slot_22c}"
    );
}

/// The worlds the seeds make reach every branch the pass has, checked on the translation (so a
/// change to the generator that loses one shows here, not as a weaker comparison): a cell `TES`
/// accepts, references queued, attached, given their action list and flag, actors' and the other
/// kind's steps, a list whose last reference is brought up in both walks, a queued reference with a
/// 3D whose base form type is above 0x23 with the flag `0x40000000` (attached: only type 0x23 keeps
/// it out), and a game loader word of 4 or more with its bit 1 clear (the action lists set up).
#[test]
fn the_seeds_reach_every_branch() {
    let mut reached = [0u32; 6];
    let (mut accepted, mut twice, mut above_23, mut high_word) = (0, 0, 0, 0);
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let cell = world(&mut e, seed);
        // The pass's queue calls counted by a double here (the queue has its own test below).
        e.register(0x0044_4850, queue_reference);
        e.call(0x0054_bcf0, &args![cell, 0u32]);
        if e.mem.u32(TES_ACCEPTS) != 0 {
            accepted += 1;
            continue;
        }
        for (k, n) in reached.iter_mut().enumerate() {
            *n += e.mem.u32(COUNTS + 4 * k as u32);
        }
        // The last item of the list, ordinary, queued in both walks: the exe counts the pass before
        // it judges the item.
        let mut node = cell + 0xac;
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let last = e.mem.u32(node);
        let queued = e.mem.u32(COUNTS + 4 * QUEUED);
        let times = (0..queued)
            .filter(|i| e.mem.u32(QUEUE_LOG + 4 * i) == last)
            .count();
        twice += u32::from(last != 0 && times == 2);
        for i in 0..queued {
            let item = e.mem.u32(QUEUE_LOG + 4 * i);
            let base = e.mem.u32(item + 0x20);
            above_23 += u32::from(
                base != 0
                    && e.mem.u8(base + 4) > 0x23
                    && e.mem.u32(base + 0x48) & 0x4000_0000 != 0
                    && e.mem.u32(item + ANSWER_3D) != 0,
            );
        }
        let word = e.mem.u32(e.global::<u32>(GAME_LOADER_POINTER) + 0x244);
        high_word +=
            u32::from(word >= 4 && word & 2 == 0 && e.mem.u32(COUNTS + 4 * ACTION_FLAGS) > 0);
    }
    assert!(accepted > 0, "no seed has TES accept the cell");
    assert!(
        above_23 > 0,
        "no seed queues a type above 0x23 with the flag and a 3D"
    );
    assert!(
        high_word > 0,
        "no seed has a game loader word of 4 or more with bit 1 clear"
    );
    assert!(
        twice > 0,
        "no seed ends its list with a reference queued in both walks"
    );
    for (k, n) in reached.iter().enumerate() {
        assert!(*n > 0, "no seed reaches double {k}: {reached:?}");
    }
}

/// `Script::InitActionList` against its translation: no list, no locals, locals with an action
/// list, fresh locals.
#[test]
fn init_action_list() {
    Diff::new(entry!(0x005a_c190, cell_refs::init_action_list(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0x0600_0000, 0]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            stand_ins(e);
            let list = e.mem.alloc(0x10);
            let locals = match case.word(1) {
                0 => 0,
                n => {
                    let l = e.mem.alloc(0x10);
                    e.mem.set_u32(l, 0x0500_0000 + n);
                    e.mem.set_u32(l + 8, u32::from(n == 1));
                    l
                }
            };
            e.mem.set_u32(list + 4, locals);
            let list = if case.word(1) == 3 { 0 } else { list };
            vec![case.word(0), list]
        })
        .run()
        .assert_same();
}

/// `TESObjectREFR`'s slot 0x224 against its translation, every type byte.
#[test]
fn kind_3d_to_40_or_69() {
    const KINDS: &[u32] = &[
        0, 1, 0x1e, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x68, 0x69, 0x6a, 0x7f, 0x80,
        0xff,
    ];
    Diff::new(entry!(
        0x0057_25b0,
        cell_refs::kind_3d_to_40_or_69(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .ignore_calls(&[0x0040_1170])
    .inputs(&[Input::Of(KINDS)])
    .setup(|e, case| {
        let r = e.mem.alloc(0x10);
        e.mem.set_u32(r + 4, 0xaabb_cc00 | case.word(0));
        vec![r]
    })
    .run()
    .assert_same();
}

// The model loader's queue of a reference (`00444850`).
//
// Its world, from a seed: the game loader's word (its flags 2 and 8), the reference's base form
// type (0xd, one below it, the tree, NPC and creature types, two others) or the player, the
// reference's class (`TESObjectREFR`'s own slots 0x100 and 0x224, or stand-ins answering words
// kept in the reference), its word at +0xc8 (with bit 0 alone and a bit past the low word too), a
// cell or none; the loader's two maps with their slots the lock-free family's addresses or
// stand-ins (the same doubles behind both: a small table of keys and tasks), the reference already
// queued (its task's priority byte the same or not), the allocation refused, the add refused, the
// owner thread and menu mode. The priority is one of four (one above a byte), `later` both ways.

/// The queue's answers, on a page of their own.
const Q_CONTROL: u32 = 0x0310_0000;
const Q_ALLOC_FAILS: u32 = Q_CONTROL;
const Q_MENU_MODE: u32 = Q_CONTROL + 4;
const Q_SCOPE_DEPTH: u32 = Q_CONTROL + 8;
const Q_ALLOCATED: u32 = Q_CONTROL + 0xc;
/// What the current thread is, in the queue's world.
const Q_THREAD: u32 = 0x77;
/// Where the stand-in slots of the maps and the tasks are registered.
const MAP_VT_FN: u32 = 0x00ff_6000;
const TASK_VT_FN: u32 = 0x00ff_7000;
/// The player and the loader's owner thread object (globals).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const OWNER_THREAD_OBJECT: u32 = 0x011d_ea0c;

/// The test's map: its vtable, the number of keys, the add's answer, the last replace flag, then
/// up to eight (key, task) pairs.
const MAP_COUNT: u32 = 4;
const MAP_ADD_ANSWER: u32 = 8;
const MAP_LAST_FLAG: u32 = 0xc;
const MAP_PAIRS: u32 = 0x10;

/// The test's task: its vtable, count (+8), key (+0x10), then what its doubles keep.
const TASK_KIND: u32 = 0x2c;
const TASK_NEW_PRIORITY: u32 = 0x30;
const TASK_QUEUED: u32 = 0x34;
const TASK_DELETED: u32 = 0x38;

/// The map's find: the task of the key into the holder, counted, as the lock-free map's find does.
fn map_find(e: &mut Engine, a: &[u32]) -> Ret {
    let (map, key, holder) = (a[0], a[1], a[2]);
    for i in 0..e.mem.u32(map + MAP_COUNT) {
        if e.mem.u32(map + MAP_PAIRS + 8 * i) == key {
            let task = e.mem.u32(map + MAP_PAIRS + 8 * i + 4);
            e.mem.set_u32(holder, task);
            e.mem.set_u32(task + 8, e.mem.u32(task + 8) + 1);
            return ret(1);
        }
    }
    ret(0)
}

/// The map's add: refused when the map says so or the holder is empty; else the pair kept and the
/// task counted.
fn map_add(e: &mut Engine, a: &[u32]) -> Ret {
    let (map, key, holder, flag) = (a[0], a[1], a[2], a[3]);
    e.mem.set_u32(map + MAP_LAST_FLAG, 0x100 | flag);
    let task = e.mem.u32(holder);
    let n = e.mem.u32(map + MAP_COUNT);
    if e.mem.u32(map + MAP_ADD_ANSWER) == 0 || task == 0 || n == 8 {
        return ret(0);
    }
    e.mem.set_u32(map + MAP_PAIRS + 8 * n, key);
    e.mem.set_u32(map + MAP_PAIRS + 8 * n + 4, task);
    e.mem.set_u32(map + MAP_COUNT, n + 1);
    e.mem.set_u32(task + 8, e.mem.u32(task + 8) + 1);
    ret(1)
}

/// A task as a constructor leaves it: the task vtable, no count, the priority in its key's byte 2
/// (bytes 0, 1 and 3 other words, as a real key keeps: the priority's setter `004405d0` replaces
/// byte 2 alone).
fn new_task(e: &mut Engine, block: u32, kind: u32, reference: u32, priority: u32) {
    let vt = e.mem.alloc(0x40);
    for slot in [0, 0x1c, 0x20] {
        e.mem.set_u32(vt + slot, TASK_VT_FN + slot);
    }
    e.mem.set_u32(block, vt);
    e.mem.set_u32(block + 8, 0);
    e.mem
        .set_u32(block + 0x10, (priority & 0xff) << 16 | 0x5a00_1234);
    e.mem.set_u32(block + 0x14, 0x8000_0001);
    e.mem.set_u32(block + 0x28, reference);
    e.mem.set_u32(block + TASK_KIND, kind);
}

fn constructor<const KIND: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    // The player's takes the priority only.
    let (reference, priority) = if KIND == 0 { (0, a[1]) } else { (a[1], a[2]) };
    new_task(e, a[0], KIND, reference, priority);
    ret(a[0])
}

fn queue_stand_ins(e: &mut Engine) {
    for page in [0x011c_3000, 0x011d_d000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    queue_doubles(e);
}

/// The queue's doubles, and the page of their answers.
fn queue_doubles(e: &mut Engine) {
    e.map(Q_CONTROL, 0x1000);
    // The interlocked increment and decrement, plainly.
    e.register(0x0040_b460, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x0040_19a0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    for addr in [0x0044_bd60, MAP_VT_FN + 8] {
        e.register(addr, map_find);
    }
    for addr in [0x0052_8b60, MAP_VT_FN + 0x10] {
        e.register(addr, map_add);
    }
    e.register(0x0044_1b20, constructor::<0>);
    e.register(0x0044_0e50, constructor::<1>);
    e.register(0x0044_1440, constructor::<2>);
    e.register(0x0044_1920, constructor::<3>);
    e.register(0x0043_fd40, constructor::<4>);
    // The memory manager's allocation: a block, or none when the world says so. `operator new`
    // (`00401000`) is native in the CRT family, so its allocation stands in (its getter runs as
    // itself on both sides).
    e.register(0x00aa_3e40, |e, a| {
        let size = a[1];
        if e.mem.u32(Q_ALLOC_FAILS) != 0 {
            return ret(0);
        }
        e.mem.set_u32(Q_ALLOCATED, e.mem.u32(Q_ALLOCATED) + size);
        ret(e.mem.alloc(size))
    });
    // The memory contexts: their depth kept, each scope given the context it entered.
    e.register(0x0040_4eb0, |e, a| {
        e.mem.set_u32(Q_SCOPE_DEPTH, e.mem.u32(Q_SCOPE_DEPTH) + 1);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0040_4ee0, |e, a| {
        e.mem.set_u32(Q_SCOPE_DEPTH, e.mem.u32(Q_SCOPE_DEPTH) - 1);
        e.mem.set_u32(a[0], 0xdead);
        Ret::default()
    });
    e.register(0x0040_fc90, |_, _| ret(Q_THREAD));
    e.register(0x0070_2360, |e, _| ret(e.mem.u32(Q_MENU_MODE)));
    e.register(TASK_VT_FN, |e, a| {
        e.mem.set_u32(a[0] + TASK_DELETED, 0x100 | a[1]);
        ret(a[0])
    });
    e.register(TASK_VT_FN + 0x1c, |e, a| {
        e.mem.set_u32(a[0] + TASK_NEW_PRIORITY, 0x100 | a[1]);
        Ret::default()
    });
    e.register(TASK_VT_FN + 0x20, |e, a| {
        let n = e.mem.u32(a[0] + TASK_QUEUED);
        e.mem.set_u32(a[0] + TASK_QUEUED, n + 1);
        Ret::default()
    });
    e.register(VT_FN + 0x100, answer_of::<ANSWER_IS_ACTOR>);
    e.register(VT_FN + 0x224, answer_of::<ANSWER_KIND>);
}

/// A map with the lock-free family's slots or stand-ins, and its add's answer.
fn test_map(e: &mut Engine, own: bool, accepts: bool) -> u32 {
    let vt = e.mem.alloc(0x40);
    let (find, add) = if own {
        (0x0044_bd60, 0x0052_8b60)
    } else {
        (MAP_VT_FN + 8, MAP_VT_FN + 0x10)
    };
    e.mem.set_u32(vt + 8, find);
    e.mem.set_u32(vt + 0x10, add);
    let map = e.mem.alloc(MAP_PAIRS + 8 * 8);
    e.mem.set_u32(map, vt);
    e.mem.set_u32(map + MAP_ADD_ANSWER, u32::from(accepts));
    map
}

/// The queue's world of a seed and `later`: the call's words (loader, reference, priority, later).
fn queue_world(e: &mut Engine, seed: u32, later: u32) -> Vec<u32> {
    queue_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x85eb_ca6b) ^ 0x2c1b);
    let game_loader = e.mem.alloc(0x250);
    e.mem
        .set_u32(game_loader + 0x244, [0, 1, 8, 10, 2, 6][d.next(6) as usize]);
    e.set_global(GAME_LOADER_POINTER, game_loader);
    let priority = [0, 0x32, 0xff, 0x132][d.next(4) as usize];
    // The reference.
    let r = e.mem.alloc(0x120);
    let vt = vtable(e, d.next(2) == 0);
    e.mem.set_u32(r, vt);
    e.mem
        .set_u8(r + 4, [0x3a, 0x3d, 0x40, 0x69][d.next(4) as usize]);
    let kind = [0xd, 0xc, 0x25, 0x2a, 0x2b, 0x1e, 0x15, 0x25, 0x2a][d.next(9) as usize];
    let base = base_form(e, kind, 0);
    e.mem.set_u32(r + 0x20, base);
    e.mem
        .set_u32(r + 0xc8, [0, 1, 2, 3, 4, 0x1_0002][d.next(6) as usize]);
    e.mem.set_u32(r + ANSWER_IS_ACTOR, d.next(2));
    e.mem.set_u32(r + ANSWER_KIND, d.next(2));
    let cell = if d.next(4) == 0 {
        0
    } else {
        e.mem.alloc(0x100)
    };
    e.mem.set_u32(r + 0x40, cell);
    let player = if d.next(6) == 0 { r } else { 0x7300 };
    e.set_global(PLAYER_POINTER, player);
    // The loader and its maps.
    let maps_own = d.next(2) == 0;
    let queued = test_map(e, maps_own, d.next(5) != 0);
    let later_map = test_map(e, maps_own, d.next(2) == 0);
    if d.next(4) == 0 {
        // Already queued: a task whose priority byte is the call's or not, counted by the map.
        let task = e.mem.alloc(0x48);
        let byte = if d.next(2) == 0 {
            priority
        } else {
            priority + 7
        };
        new_task(e, task, 9, r, byte);
        e.mem.set_u32(task + 8, 1);
        e.mem.set_u32(queued + MAP_PAIRS, r);
        e.mem.set_u32(queued + MAP_PAIRS + 4, task);
        e.mem.set_u32(queued + MAP_COUNT, 1);
    }
    let loader = e.mem.alloc(0x20);
    e.mem.set_u32(loader + 8, queued);
    e.mem.set_u32(loader + 0xc, later_map);
    e.mem.set_u32(Q_ALLOC_FAILS, u32::from(d.next(8) == 0));
    e.mem.set_u32(Q_MENU_MODE, u32::from(d.next(3) == 0));
    let owner = e.mem.alloc(0x20);
    let owner_thread = if d.next(2) == 0 { Q_THREAD } else { 0x78 };
    e.mem.set_u32(owner + 0x10, owner_thread);
    e.set_global(OWNER_THREAD_OBJECT, owner);
    vec![loader, r, priority, later]
}

/// The calls `00444850`'s typed version does in place.
const QUEUE_INLINED: &[u32] = &[
    0x0042_ce10, // the game loader's flag 2
    0x0040_1170, // the form type
    0x0052_8cb0, // the task pointer's set-up
    0x0055_9450, // the task the pointer holds
    0x0043_cc60, // the task's priority
];

/// The queue against its translation, over the seeds' worlds and both values of `later`.
#[test]
fn model_loader_queue_reference() {
    Diff::new(entry!(
        0x0044_4850,
        cell_refs::queue::queue_reference(u32, u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    // The other families' typed calls: the maps' find and add, the current thread, the interlocked
    // increment, the owner's thread word, the reference's cell, the class's false body.
    .goes_by_address(&[
        0x0044_bd60,
        0x0052_8b60,
        0x0040_fc90,
        0x0040_b460,
        0x0044_edb0,
        0x008d_6f30,
        0x0047_c850,
    ])
    .ignore_calls(QUEUE_INLINED)
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| queue_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
}

/// The queue's worlds reach every branch it has, checked on the translation: each of the three
/// early ends, a task found with the same and with another priority, each kind's task, an
/// allocation refused, an add refused (the task deleted), the later map, a started task, a cell
/// counting a reference and a critical one.
#[test]
fn the_queue_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        for later in [0, 1] {
            let mut e = Engine::new_untyped_for_test();
            let words = queue_world(&mut e, seed, later);
            let (loader, r, priority) = (words[0], words[1], words[2]);
            let queued = e.mem.u32(loader + 8);
            let later_map = e.mem.u32(loader + 0xc);
            let before = e.mem.u32(queued + MAP_COUNT);
            let old = e.mem.u32(queued + MAP_PAIRS + 4);
            e.call(0x0044_4850, &args![loader, r, priority, later]);
            assert_eq!(e.mem.u32(Q_SCOPE_DEPTH), 0, "seed {seed}");
            let mut hit = |name| *reached.entry(name).or_default() += 1;
            let base = e.mem.u32(r + 0x20);
            let kind = if e.mem.u32(e.mem.u32(r) + 0x224) == 0x0057_25b0 {
                let k = e.mem.u8(r + 4);
                (0x3d..=0x40).contains(&k) || k == 0x69
            } else {
                e.mem.u32(r + ANSWER_KIND) != 0
            };
            if e.mem.u32(queued + MAP_LAST_FLAG) == 0 {
                // No add: an early end, or the reference found (its task's count back to the
                // map's alone).
                let flags = e.mem.u32(e.global::<u32>(GAME_LOADER_POINTER) + 0x244);
                hit(if flags & 2 != 0 && flags & 8 == 0 {
                    "loader flag"
                } else if e.mem.u8(base + 4) == 0xd {
                    "type 0xd"
                } else if kind && e.mem.u32(r + 0xc8) & 2 != 0 {
                    "slot 0x224 and +0xc8"
                } else {
                    assert_eq!((before, e.mem.u32(old + 8)), (1, 1), "seed {seed}");
                    if e.mem.u32(old + TASK_NEW_PRIORITY) != 0 {
                        "found, another priority"
                    } else {
                        "found, same priority"
                    }
                });
                continue;
            }
            // Past the early ends on their other side: a type below 0xd, and the bit at +0xc8
            // next to the one tested.
            if e.mem.u8(base + 4) == 0xc {
                hit("type 0xc queued");
            }
            if kind && e.mem.u32(r + 0xc8) == 1 {
                hit("slot 0x224, +0xc8 bit 0 alone, queued");
            }
            if e.mem.u32(Q_ALLOC_FAILS) != 0 {
                hit("allocation refused");
                continue;
            }
            let count = e.mem.u32(queued + MAP_COUNT);
            if count == before {
                hit("add refused");
                continue;
            }
            let task = e.mem.u32(queued + MAP_PAIRS + 8 * (count - 1) + 4);
            hit(["player", "tree", "npc", "creature", "other"]
                [e.mem.u32(task + TASK_KIND) as usize]);
            if e.mem.u32(later_map + MAP_LAST_FLAG) != 0 {
                hit("later map");
            } else if e.mem.u32(task + TASK_QUEUED) != 0 {
                hit("started");
            }
            let cell = e.mem.u32(r + 0x40);
            if cell != 0 && e.mem.u32(cell + 0xa4) == 1 {
                hit("cell counts");
                if e.mem.u32(cell + 0xa0) == 1 {
                    hit("critical");
                }
            }
        }
    }
    for name in [
        "loader flag",
        "type 0xd",
        "slot 0x224 and +0xc8",
        "found, same priority",
        "found, another priority",
        "allocation refused",
        "add refused",
        "player",
        "tree",
        "npc",
        "creature",
        "type 0xc queued",
        "slot 0x224, +0xc8 bit 0 alone, queued",
        "other",
        "later map",
        "started",
        "cell counts",
        "critical",
    ] {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

/// A task of the queue's doubles, its count `count`.
fn counted_task(e: &mut Engine, count: u32) -> u32 {
    let t = e.mem.alloc(0x48);
    new_task(e, t, 4, 0, 0x32);
    e.mem.set_u32(t + 8, count);
    t
}

/// The task pointer's assignment against its translation: the held task none, one or another, the
/// new one none, the same or another, the first task's count 1 (released to its deletion) or 2.
#[test]
fn task_pointer_assign() {
    Diff::new(entry!(
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .goes_by_address(&[0x0040_b460])
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, case| {
        queue_stand_ins(e);
        let first = counted_task(e, case.word(2));
        let second = counted_task(e, 1);
        let pick = |k: u32| [0, first, second][k as usize];
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, pick(case.word(0)));
        vec![holder, pick(case.word(1))]
    })
    .run()
    .assert_same();
}

/// The task pointer's release against its translation: empty, or a task of count 1 (deleted) or 2.
#[test]
fn task_pointer_release() {
    Diff::new(entry!(
        0x0044_cbf0,
        cell_refs::queue::task_pointer_release(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        queue_stand_ins(e);
        let task = match case.word(0) {
            0 => 0,
            n => counted_task(e, n),
        };
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, task);
        vec![holder]
    })
    .run()
    .assert_same();
}

/// The count taken against its translation.
#[test]
fn add_ref() {
    Diff::new(entry!(0x0092_c870, cell_refs::queue::add_ref(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .goes_by_address(&[0x0040_b460])
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            queue_stand_ins(e);
            vec![counted_task(e, case.word(0))]
        })
        .run()
        .assert_same();
}

/// The cell's two counters against their translations.
#[test]
fn count_queued() {
    Diff::new(entry!(0x0044_4cc0, cell_refs::queue::count_queued(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .goes_by_address(&[0x0040_b460])
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            queue_stand_ins(e);
            let cell = e.mem.alloc(0x100);
            e.mem.set_u32(cell + 0xa0, case.word(0));
            e.mem.set_u32(cell + 0xa4, case.word(0) + 1);
            vec![cell]
        })
        .run()
        .assert_same();
}

#[test]
fn count_critical() {
    Diff::new(entry!(0x0044_4ce0, cell_refs::queue::count_critical(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .goes_by_address(&[0x0040_b460])
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            queue_stand_ins(e);
            let cell = e.mem.alloc(0x100);
            e.mem.set_u32(cell + 0xa0, case.word(0));
            e.mem.set_u32(cell + 0xa4, case.word(0) + 1);
            vec![cell]
        })
        .run()
        .assert_same();
}

/// `TESObjectREFR::Is3DCritical` against its translation: the class's own slot 0x100 (the false
/// body), or a stand-in answering no or yes.
#[test]
fn is_3d_critical() {
    Diff::new(entry!(
        0x0057_2350,
        cell_refs::queue::is_3d_critical(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .goes_by_address(&[0x0047_c850])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        queue_stand_ins(e);
        let r = e.mem.alloc(0x120);
        let vt = vtable(e, case.word(0) == 0);
        e.mem.set_u32(r, vt);
        e.mem
            .set_u32(r + ANSWER_IS_ACTOR, u32::from(case.word(0) == 2));
        vec![r]
    })
    .run()
    .assert_same();
}

// The finish of a reference's task on main (`0043fdf0` and the attaches it reaches, `00440ba0`).
//
// Its world, from a seed: the task's state (6 ends it at once), its memory context and its model
// (none, one with a root node, one without); the reference's class (`TESObjectREFR`'s own slot
// 0x100, the false body, or a stand-in answering a word kept in the reference: its 3D critical or
// not), its form flags (none, 0x800, 0x20, both, others), its parent cell (none or one, the cell's
// load state 0 to 7, its two counts 0, 1 or 5, so the floor at 0 is reached); the loader's map of
// queued references (its slot 0x14 the lock-free family's removal or a stand-in); and whether
// `TES`'s load moves the reference into another cell (the cell read again after it is that one).

/// The attach's answers and what its doubles keep, on a page of their own.
const A_CONTROL: u32 = 0x0320_0000;
const A_LOCK_DEPTH: u32 = A_CONTROL;
const A_LOCKED: u32 = A_CONTROL + 4;
const A_UNLOCKED: u32 = A_CONTROL + 8;
const A_ADDON_NODES: u32 = A_CONTROL + 0xc;
const A_LOADED: u32 = A_CONTROL + 0x18;
const A_REMOVED: u32 = A_CONTROL + 0x2c;
const A_MOVE_TO: u32 = A_CONTROL + 0x34;
const A_ATTACHED_BY_SLOT: u32 = A_CONTROL + 0x38;

fn attach_stand_ins(e: &mut Engine) {
    queue_stand_ins(e);
    e.map(A_CONTROL, 0x1000);
    // The cell's lock: its depth kept, and the cells it was taken and let go for.
    e.register(0x0054_1ac0, |e, a| {
        e.mem.set_u32(A_LOCK_DEPTH, e.mem.u32(A_LOCK_DEPTH) + 1);
        e.mem.set_u32(A_LOCKED, a[0]);
        Ret::default()
    });
    e.register(0x0054_1ae0, |e, a| {
        e.mem
            .set_u32(A_LOCK_DEPTH, e.mem.u32(A_LOCK_DEPTH).wrapping_sub(1));
        e.mem.set_u32(A_UNLOCKED, a[0]);
        Ret::default()
    });
    // ModelLoader::LoadAddonNodes (loader, reference, node), counted.
    e.register(0x0044_89b0, |e, a| {
        e.mem.set_u32(A_ADDON_NODES, e.mem.u32(A_ADDON_NODES) + 1);
        e.mem.set_u32(A_ADDON_NODES + 4, a[1]);
        e.mem.set_u32(A_ADDON_NODES + 8, a[2]);
        Ret::default()
    });
    // TES's load of the reference (`00451ef0`, this family's) runs as itself: the reference's slot
    // 0x224 says so (its type 0x3d, or the stand-in's word), so the load hands it to its slot 0x308,
    // which counts and moves the reference into the world's other cell when the world says so.
    e.register(VT_FN + 0x308, |e, a| {
        e.mem.set_u32(A_LOADED, e.mem.u32(A_LOADED) + 1);
        e.mem.set_u32(A_LOADED + 4, a[0]);
        let to = e.mem.u32(A_MOVE_TO);
        if to != 0 {
            e.mem.set_u32(a[0] + 0x40, to);
        }
        Ret::default()
    });
    // The queued map's removal (by its address or a stand-in slot), counted with the key.
    for addr in [0x0090_62e0, MAP_VT_FN + 0x14] {
        e.register(addr, |e, a| {
            e.mem.set_u32(A_REMOVED, e.mem.u32(A_REMOVED) + 1);
            e.mem.set_u32(A_REMOVED + 4, a[1]);
            ret(1)
        });
    }
    // A task's attach slot that holds none of the exe's attaches.
    e.register(TASK_VT_FN + 0x3c, |e, a| {
        e.mem.set_u32(A_ATTACHED_BY_SLOT, a[0]);
        Ret::default()
    });
}

/// A cell of the draw: its load state and its two counts.
fn attach_cell(e: &mut Engine, d: &mut Draw) -> u32 {
    let cell = e.mem.alloc(0x100);
    e.mem.set_u8(cell + 0x26, d.next(8) as u8);
    e.mem.set_u32(cell + 0xa4, [0, 1, 5][d.next(3) as usize]);
    e.mem.set_u32(cell + 0xa0, [0, 1, 5][d.next(3) as usize]);
    cell
}

/// The attach's world of a seed, with the task's slot 0x3c given `attach`: the task.
fn attach_world(e: &mut Engine, seed: u32, attach: u32) -> u32 {
    attach_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x51ed);
    // The reference and its cells.
    let r = e.mem.alloc(0x120);
    let vt = vtable(e, d.next(2) == 0);
    e.mem.set_u32(r, vt);
    // `TES`'s load hands the reference to its slot 0x308: the type for the exe's slot 0x224, the
    // word for a stand-in's.
    e.mem.set_u8(r + 4, 0x3d);
    e.mem.set_u32(r + ANSWER_KIND, 1);
    e.mem.set_u32(
        r + 8,
        [0, 0x800, 0x20, 0x820, 0x10, 0x1000][d.next(6) as usize],
    );
    e.mem.set_u32(r + ANSWER_IS_ACTOR, d.next(2));
    let cell = if d.next(5) == 0 {
        0
    } else {
        attach_cell(e, &mut d)
    };
    e.mem.set_u32(r + 0x40, cell);
    if d.next(5) == 0 {
        let other = attach_cell(e, &mut d);
        e.mem.set_u32(A_MOVE_TO, other);
    }
    // The task.
    let task_vt = e.mem.alloc(0x48);
    e.mem.set_u32(task_vt + 0x3c, attach);
    let task = e.mem.alloc(0x48);
    e.mem.set_u32(task, task_vt);
    e.mem.set_u32(task + 8, 1);
    e.mem.set_u32(task + 0xc, [0, 5, 6, 3][d.next(4) as usize]);
    e.mem
        .set_u32(task + 0x18, [0x31, 0x32, 7][d.next(3) as usize]);
    e.mem.set_u32(task + 0x28, r);
    let model = match d.next(3) {
        0 => 0,
        n => {
            let model = e.mem.alloc(0x20);
            let node = if n == 1 { e.mem.alloc(0x40) } else { 0 };
            e.mem.set_u32(model + 0xc, node);
            model
        }
    };
    e.mem.set_u32(task + 0x30, model);
    // The globals: TES and the model loader with its map of queued references.
    let tes = e.mem.alloc(0x40);
    e.set_global(TES_POINTER, tes);
    let map_vt = e.mem.alloc(0x40);
    let remove = if d.next(2) == 0 {
        0x0090_62e0
    } else {
        MAP_VT_FN + 0x14
    };
    e.mem.set_u32(map_vt + 0x14, remove);
    let map = e.mem.alloc(0x40);
    e.mem.set_u32(map, map_vt);
    let loader = e.mem.alloc(0x20);
    e.mem.set_u32(loader + 8, map);
    e.set_global(MODEL_LOADER_POINTER, loader);
    task
}

/// The calls the attach's typed version does in place: the task's state test, and the form type the
/// reference class's slot 0x224 (`005725b0`, reached in `TES`'s load) reads in place.
const ATTACH_INLINED: &[u32] = &[0x0044_9130, 0x0040_1170];

/// The other families' typed calls the attach makes: the reference's cell, the class's false body,
/// the interlocked decrement, the map's removal.
const ATTACH_BY_ADDRESS: &[u32] = &[0x008d_6f30, 0x0047_c850, 0x0040_19a0, 0x0090_62e0];

/// `QueuedReference::Attach` against its translation, over the seeds' worlds.
#[test]
fn queued_reference_attach() {
    Diff::new(entry!(0x0044_0ba0, cell_refs::attach::attach(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .goes_by_address(ATTACH_BY_ADDRESS)
        .ignore_calls(ATTACH_INLINED)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![attach_world(e, case.word(0), 0x0044_0ba0)])
        .run()
        .assert_same();
}

/// The character's and the player's attaches against their translations (each comes down to
/// `00440ba0`).
#[test]
fn character_and_player_attach() {
    Diff::new(entry!(
        0x0044_1800,
        cell_refs::attach::character_attach(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .goes_by_address(ATTACH_BY_ADDRESS)
    .ignore_calls(ATTACH_INLINED)
    .inputs(&[Input::Of(&SEEDS[..24])])
    .setup(|e, case| vec![attach_world(e, case.word(0), 0x0044_1800)])
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_1c30, cell_refs::attach::player_attach(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .goes_by_address(ATTACH_BY_ADDRESS)
        .ignore_calls(ATTACH_INLINED)
        .inputs(&[Input::Of(&SEEDS[..24])])
        .setup(|e, case| vec![attach_world(e, case.word(0), 0x0044_1c30)])
        .run()
        .assert_same();
}

/// `QueuedReference::PostProcess` against its translation: the task's slot 0x3c holding each of the
/// exe's three attaches, or something else (JIP's attach is one), which is called through the slot.
#[test]
fn queued_reference_post_process() {
    Diff::new(entry!(0x0043_fdf0, cell_refs::attach::post_process(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .goes_by_address(ATTACH_BY_ADDRESS)
        .ignore_calls(ATTACH_INLINED)
        .inputs(&[
            Input::Of(&SEEDS[..32]),
            Input::Of(&[0x0044_0ba0, 0x0044_1800, 0x0044_1c30, TASK_VT_FN + 0x3c]),
        ])
        .setup(|e, case| vec![attach_world(e, case.word(0), case.word(1))])
        .run()
        .assert_same();
}

/// The attach's worlds reach every branch it has, checked on the translation: a task in state 6, a
/// flagged reference with a cell (locked, not loaded), a reference with no cell, a cell not loaded,
/// a cell loaded with a model and its root node, with a model without one, with no model, a
/// reference moved to another cell by the load (the other cell's lock let go), a critical and a
/// non-critical 3D, each count floored at 0, and the map's removal by either slot.
#[test]
fn the_attach_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let task = attach_world(&mut e, seed, 0x0044_0ba0);
        let r = e.mem.u32(task + 0x28);
        let cell = e.mem.u32(r + 0x40);
        let counts = if cell == 0 {
            (0, 0)
        } else {
            (e.mem.u32(cell + 0xa4), e.mem.u32(cell + 0xa0))
        };
        let map = e.mem.u32(e.global::<u32>(MODEL_LOADER_POINTER) + 8);
        let by_own_slot = e.mem.u32(e.mem.u32(map) + 0x14) == 0x0090_62e0;
        e.call(0x0044_0ba0, &args![task]);
        assert_eq!(e.mem.u32(Q_SCOPE_DEPTH), 0, "seed {seed}");
        let mut hit = |name| *reached.entry(name).or_default() += 1;
        if e.mem.u32(task + 0xc) == 6 {
            assert_eq!(e.mem.u32(A_REMOVED), 0, "seed {seed}");
            hit("state 6");
            continue;
        }
        assert_eq!(e.mem.u32(A_REMOVED), 1, "seed {seed}");
        hit(if by_own_slot {
            "removed by the map's own slot"
        } else {
            "removed by a stand-in slot"
        });
        let flagged = e.mem.u32(r + 8) & 0x820 != 0;
        if cell == 0 {
            hit("no cell");
            continue;
        }
        assert_eq!(e.mem.u32(A_LOCKED), cell, "seed {seed}");
        let loaded = e.mem.u32(A_LOADED) != 0;
        if flagged {
            assert!(!loaded, "seed {seed}");
            hit("flagged");
        } else if !loaded {
            hit("cell not loaded");
        } else {
            let model = e.mem.u32(task + 0x30);
            hit(if model == 0 {
                "loaded, no model"
            } else if e.mem.u32(model + 0xc) != 0 {
                "loaded, a model with a root node"
            } else {
                "loaded, a model without one"
            });
        }
        let now = e.mem.u32(r + 0x40);
        if now != cell {
            assert_eq!(e.mem.u32(A_UNLOCKED), now, "seed {seed}");
            hit("moved by the load");
            continue;
        }
        assert_eq!(e.mem.u32(A_LOCK_DEPTH), 0, "seed {seed}");
        let critical = e.mem.u32(cell + 0xa0) != counts.1 || (counts.1 == 0 && critical_3d(&e, r));
        hit(if critical { "critical" } else { "not critical" });
        if counts.0 == 0 {
            hit("queued count floored");
        }
        if critical && counts.1 == 0 {
            hit("critical count floored");
        }
    }
    for name in [
        "state 6",
        "removed by the map's own slot",
        "removed by a stand-in slot",
        "no cell",
        "flagged",
        "cell not loaded",
        "loaded, no model",
        "loaded, a model with a root node",
        "loaded, a model without one",
        "moved by the load",
        "critical",
        "not critical",
        "queued count floored",
        "critical count floored",
    ] {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

/// Whether the reference's 3D is critical in the attach's world: its slot 0x100 (the class's false
/// body, or the stand-in's word) says it is no actor.
fn critical_3d(e: &Engine, r: u32) -> bool {
    let vt = e.mem.u32(r);
    e.mem.u32(vt + 0x100) == 0x0047_c850 || e.mem.u32(r + ANSWER_IS_ACTOR) == 0
}

/// `TES::IsCellLoaded` against its translation: no cell, each load state, and the flag as the game
/// passes it: 0 or 1, and a process level up to 3 (`MobileObject::ChangeProcessLevel`, `00931920`,
/// pushes its level byte as the flag), with a word whose low byte is 0 (the flag is a byte).
#[test]
fn tes_is_cell_loaded() {
    Diff::new(entry!(
        0x0045_11e0,
        cell_refs::attach::is_cell_loaded(u32, u32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0xff, 0x100]),
        Input::Of(&[0, 1, 2, 3, 0x100]),
    ])
    .setup(|e, case| {
        let tes = e.mem.alloc(0x40);
        let cell = match case.word(0) {
            0x100 => 0,
            state => {
                let cell = e.mem.alloc(0x100);
                e.mem.set_u8(cell + 0x26, state as u8);
                cell
            }
        };
        vec![tes, cell, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The loader's word that a reference is done against its translation: the map's slot 0x14 the
/// lock-free family's removal (by its address here) or a stand-in.
#[test]
fn loader_reference_done() {
    Diff::new(entry!(
        0x0044_09e0,
        cell_refs::attach::reference_done(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .goes_by_address(&[0x0090_62e0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let task = attach_world(e, 7, 0x0044_0ba0);
        let map = e.mem.u32(e.global::<u32>(MODEL_LOADER_POINTER) + 8);
        let remove = if case.word(0) != 0 {
            0x0090_62e0
        } else {
            MAP_VT_FN + 0x14
        };
        e.mem.set_u32(e.mem.u32(map) + 0x14, remove);
        vec![
            e.global::<u32>(MODEL_LOADER_POINTER),
            e.mem.u32(task + 0x28),
        ]
    })
    .run()
    .assert_same();
}

/// The world of the cell's two counters going down: the counter from 0 (floored), 1, 5 or with
/// its top bit set, the other counter beside it.
trait CountDownCase {
    fn count_down_case(self) -> Diff;
}

impl CountDownCase for Diff {
    fn count_down_case(self) -> Diff {
        self.family(&CELL_REFS)
            .goes_by_address(&[0x0040_19a0])
            .inputs(&[Input::Of(&[0, 1, 5, 0x8000_0000, 0x8000_0001])])
            .setup(|e, case| {
                queue_stand_ins(e);
                let cell = e.mem.alloc(0x100);
                e.mem.set_u32(cell + 0xa0, case.word(0));
                e.mem.set_u32(cell + 0xa4, case.word(0) ^ 1);
                vec![cell]
            })
    }
}

/// The cell's count of queued references going down against its translation.
#[test]
fn cell_queued_count_goes_down() {
    Diff::new(entry!(
        0x0044_0a10,
        cell_refs::attach::queued_count_down(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .count_down_case()
    .run()
    .assert_same();
}

/// The cell's count of critical queued references going down against its translation.
#[test]
fn cell_critical_count_goes_down() {
    Diff::new(entry!(
        0x0044_0a50,
        cell_refs::attach::critical_count_down(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .count_down_case()
    .run()
    .assert_same();
}

// `TES`'s load of a reference into the scene (`00451ef0`).
//
// Its world, from a seed: the reference's class (`TESObjectREFR`'s own slots, an actor's with the
// true body at 0x100, an `Explosion`'s with it at 0x220, or stand-ins answering words kept in the
// reference) and its type byte (what the exe's slot 0x224 tests), its form flags (seen from a
// distance, `0x80000`, the particles' `0x1000000`, `0x20`, `0x800`), its base form (type 0x2c,
// 0x2d, 0x23 with or without its flag `0x40000000`, 0x1e, 0x25 and others; seen from a distance or
// not; cast or not), its loaded data (none, or one with a 3D or none, a count from -1 to 2, flags),
// the 3D's parent; the cell's state and its count of references seen from a distance (0xffff too:
// it wraps); the source task (none, with a node or not, its slot 0x40 the empty body or a
// stand-in); the game loader's word (its flag, and bit 3 beside it), the player, the large cell's
// byte, the cast's sizes, its radius and the reference's scale (the product just below 5 that 24
// bits round to 5, one past 2^63, which two seeds always take, a NaN); JIP's patches and its
// handler's answer; now and then a null reference. The reference ID's walk runs on a small scene
// graph ([`scene_graph`]).

/// A reference's `fRefScale` (+0x3c), which `TESObjectREFR::GetScale` (`00567400`, the family's)
/// reads as itself, and the words the load's stand-ins answer from (past the pass's): its slot
/// 0x220, its own `Load3D`, JIP's handler.
const ANSWER_SCALE: u32 = 0x3c;
const ANSWER_OTHER: u32 = 0x114;
const ANSWER_LOAD_3D: u32 = 0x118;
const ANSWER_JIP: u32 = 0x11c;
/// What a stand-in slot 0x1a4 answers (`InitScript`'s form).
const ANSWER_SCRIPT_FORM: u32 = 0x120;
/// A cast's radius, its slot 0x1bc's answer (a float's bits).
const CAST_RADIUS: u32 = 0x100;
/// The node JIP's handler answers.
const JIP_NODE: u32 = 0x0712_0000;

/// The globals the load reads: the shadow scene nodes, the large cell's byte and its limit.
const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;
const LARGE_STEP_ON: u32 = 0x0119_b8c8;
const LARGE_LIMIT: u32 = 0x0101_79e0;

/// The work the load hands on, standing in (the call log holds each call with its words). The
/// reference ID's walk of the scene graph (`004b6dc0`) is this family's and runs as itself on
/// [`scene_graph`]'s objects; so do the shadow scene node's add and lighting update (`00b5eeb0`,
/// `00b5d9f0`) on its queues, their lock and the list node pool of [`lighting_stand_ins`], and
/// `TESObjectREFR::InitScript` (`00565730`) on the reference, its callees standing in
/// ([`script_stand_ins`]).
const SCENE_DOUBLES: [u32; 7] = [
    0x0056_5210, // TESActorBase::SetStartsDead
    0x00b5_cbd0, // the shadow scene node's actors' add
    0x0056_f700, // the step after the attach
    0x0057_8170, // the master particle addon nodes' removal
    0x0057_8060, // and addition
    0x008c_4640, // Actor::UpdateAlpha
    0x0054_7ad0, // the large cell's step
];

/// The scene graph the load's walk (`004b6dc0`) meets, on JIP's node's page: JIP's node is a node
/// (the exe's `NiNode` slots 0xc and 0x18) with one child, a geometry (the exe's geometry slots)
/// whose list holds one shade property (its slot 0x8c the exe's `3`) with a word at +0x1c the walk
/// accepts, so the ID is stored at its +0x70. The world's other nodes are geometries holding the
/// same list.
const NODE_VTABLE: u32 = JIP_NODE + 0x800;
const GEOMETRY_VTABLE: u32 = JIP_NODE + 0x900;
const PROPERTY_VTABLE: u32 = JIP_NODE + 0xa00;
const JIP_GEOMETRY: u32 = JIP_NODE + 0x200;
const PROPERTY_LIST: u32 = JIP_NODE + 0x300;
const JIP_CHILDREN: u32 = JIP_NODE + 0x400;
const SHADE_PROPERTY: u32 = JIP_NODE + 0x500;

fn scene_graph(e: &mut Engine) {
    e.map(JIP_NODE, 0x1000);
    e.mem.set_u32(NODE_VTABLE + 0xc, 0x0068_15c0);
    e.mem.set_u32(NODE_VTABLE + 0x18, 0x00ac_bb70);
    e.mem.set_u32(GEOMETRY_VTABLE + 0xc, 0x00ac_bb70);
    e.mem.set_u32(GEOMETRY_VTABLE + 0x18, 0x00e6_8810);
    e.mem.set_u32(PROPERTY_VTABLE + 0x8c, 0x00a6_a000);
    e.mem.set_u32(SHADE_PROPERTY, PROPERTY_VTABLE);
    e.mem.set_u32(SHADE_PROPERTY + 0x1c, 1);
    e.mem.set_u32(PROPERTY_LIST + 8, SHADE_PROPERTY);
    e.mem.set_u32(JIP_GEOMETRY, GEOMETRY_VTABLE);
    e.mem.set_u32(JIP_GEOMETRY + 0x24, PROPERTY_LIST);
    e.mem.set_u32(JIP_NODE, NODE_VTABLE);
    e.mem.set_u32(JIP_NODE + 0xa0, JIP_CHILDREN);
    e.mem.set_u16(JIP_NODE + 0xa6, 1);
    e.mem.set_u32(JIP_CHILDREN, JIP_GEOMETRY);
}

/// A float's bits in ST0.
fn float_ret(bits: u32) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(bits)),
        ..Ret::default()
    }
}

/// The reference's 3D set (`00570f70(reference, node)`): kept where both the exe's slot 0x1d0 (the
/// loaded data's +0x14) and the stand-in's word read it.
fn set_3d(e: &mut Engine, a: &[u32]) -> Ret {
    let data = e.mem.u32(a[0] + 0x64);
    if data != 0 {
        e.mem.set_u32(data + 0x14, a[1]);
    }
    e.mem.set_u32(a[0] + ANSWER_3D, a[1]);
    Ret::default()
}

/// JIP's handler at `0x45234E`: the reference's word, when it has one.
fn jip_on_load_actor(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let node = e.mem.u32(a[0] + ANSWER_JIP);
    (node != 0).then_some(node)
}

fn scene_stand_ins(e: &mut Engine) {
    use engine_core::extend::{Owner, SiteSlot};
    stand_ins(e);
    for page in [0x011f_9000, 0x0119_b000, 0x0101_7000] {
        e.map(page, 0x1000);
    }
    for addr in SCENE_DOUBLES {
        e.register(addr, nothing);
    }
    scene_graph(e);
    // The shadow scene node (its queues empty) and what its queue meets.
    e.map(0x0333_0000, 0x1000);
    lighting_stand_ins(e);
    script_stand_ins(e);
    e.register(VT_FN + 0x1a4, answer_of::<ANSWER_SCRIPT_FORM>);
    e.register(0x0057_0f70, set_3d);
    // `TESNPC`'s scale, which `GetScale` multiplies an NPC's by: 1.0, so the product is the
    // reference's.
    e.register(0x0094_4300, |_, _| float_ret(1.0f32.to_bits()));
    e.register(VT_FN + 0x1bc, |e, a| {
        float_ret(e.mem.u32(a[0] + CAST_RADIUS))
    });
    e.register(VT_FN + 0x220, answer_of::<ANSWER_OTHER>);
    e.register(VT_FN + 0x1c8, answer_of::<ANSWER_LOAD_3D>);
    e.register(VT_FN + 0x1f4, |_, a| ret(a[0] + 0x30));
    for slot in [0x304, 0x308, 0x40, 0xe8] {
        e.register(VT_FN + slot, nothing);
    }
    e.on_site(SiteSlot::new(Owner::Jip, 0x0045_234e), jip_on_load_actor);
    e.set_global(SHADOW_SCENE_NODES, 0x0333_0000u32);
    e.set_global(LARGE_LIMIT, 200.0f64);
}

/// A reference class's vtable for the load: 0 `TESObjectREFR`'s own slots, 1 an actor's (the true
/// body at 0x100), 2 an `Explosion`'s (the true body at 0x220), 3 every slot a stand-in.
fn scene_vtable(e: &mut Engine, class: u32) -> u32 {
    let vt = e.mem.alloc(0x310);
    for slot in [
        0x100, 0x1a4, 0x1c8, 0x1d0, 0x1f4, 0x220, 0x224, 0x260, 0x304, 0x308,
    ] {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    if class != 3 {
        // The slot 0x1a4 of `TESObjectREFR` and `Explosion` (0) and of the actor classes (+0x148).
        let script_form = if class == 1 { 0x008a_e600 } else { 0x00ac_bb70 };
        e.mem.set_u32(vt + 0x1a4, script_form);
        let (is_actor, other) = match class {
            1 => (0x008d_0360, 0x0047_c850),
            2 => (0x0047_c850, 0x008d_0360),
            _ => (0x0047_c850, 0x0047_c850),
        };
        e.mem.set_u32(vt + 0x100, is_actor);
        e.mem.set_u32(vt + 0x220, other);
        e.mem.set_u32(vt + 0x224, 0x0057_25b0);
        e.mem.set_u32(vt + 0x1d0, 0x0043_fcd0);
        if class == 0 {
            e.mem.set_u32(vt + 0x1f4, 0x0043_6aa0);
        }
    }
    vt
}

/// A node (a geometry of [`scene_graph`]'s), culled (its flag 1, which `AddObject` leaves out) or
/// not, with a parent (whose slot 0xe8 takes it) or none.
fn scene_node(e: &mut Engine, d: &mut Draw, culled: bool) -> u32 {
    let node = e.mem.alloc(0x40);
    e.mem.set_u32(node, GEOMETRY_VTABLE);
    e.mem.set_u32(node + 0x24, PROPERTY_LIST);
    e.mem.set_u8(node + 0x30, u8::from(culled));
    if d.next(3) != 0 {
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0xe8, VT_FN + 0xe8);
        let parent = e.mem.alloc(0x20);
        e.mem.set_u32(parent, vt);
        e.mem.set_u32(node + 0x18, parent);
    }
    node
}

/// The load's world of a seed: its words (`TES`, the reference, the cell, the source, `flag`).
fn scene_world(e: &mut Engine, seed: u32, flag: u32) -> Vec<u32> {
    use engine_core::extend::jip_patches::{NPC_PERKS, NPC_WEAPON_MODS};
    scene_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x5ce4);
    // A quarter of the seeds' nodes culled.
    let culled = seed % 4 == 3;
    e.set_jip_patches([0, 0, NPC_PERKS, NPC_WEAPON_MODS][d.next(4) as usize]);
    e.mem.set_u8(LARGE_STEP_ON, u8::from(d.next(4) != 0));
    let loader = e.mem.alloc(0x250);
    // The game loader's word: its flag (bit 1) or not, with bit 0 or bit 2 alone too, and a third
    // of the seeds with bit 3 as well (8 alone, 9, 0xa, 0xc, 0xe), which the flag's test must not
    // take for its own.
    let high = if seed % 3 == 1 { 8 } else { 0 };
    e.mem.set_u32(
        loader + 0x244,
        [0, 0, 1, 2, 4, 6][d.next(6) as usize] | high,
    );
    e.set_global(GAME_LOADER_POINTER, loader);
    // The reference: its class, type byte, flags, form id and position.
    let class = d.next(4);
    let vt = scene_vtable(e, class);
    let r = e.mem.alloc(0x150);
    e.mem.set_u32(r, vt);
    e.mem
        .set_u8(r + 4, if d.next(10) == 0 { 0x3d } else { 0x3b });
    e.mem.set_u32(
        r + 8,
        [
            0,
            0,
            0x8000,
            0x0008_8000,
            0x0100_0000,
            0x0108_8000,
            0x20,
            0x800,
        ][d.next(8) as usize],
    );
    e.mem.set_u32(r + 0xc, 0x0001_2300 + seed);
    for (i, value) in [1.5f32, -2.0, 3.25].into_iter().enumerate() {
        e.mem.set_f32(r + 0x30 + 4 * i as u32, value);
    }
    // The base form, and its cast for type 0x25: the sizes, the radius, the reference's scale.
    let base = e.mem.alloc(0x120);
    // The seed takes part, so every type meets every other draw (the sequence alone pairs them).
    let kind = [0x2c, 0x2d, 0x23, 0x23, 0x1e, 0x25, 0x25, 0x25, 0x15, 0x2a]
        [((d.next(10) + seed) % 10) as usize];
    e.mem.set_u8(base + 4, kind);
    e.mem.set_u32(base + 8, [0, 0, 0x8000][d.next(3) as usize]);
    e.mem
        .set_u32(base + 0x48, [0, 0x4000_0000][d.next(2) as usize]);
    e.mem.set_u32(r + 0x20, base);
    let cast = if d.next(5) == 0 {
        0
    } else {
        let vt = e.mem.alloc(0x200);
        e.mem.set_u32(vt + 0x1bc, VT_FN + 0x1bc);
        let cast = e.mem.alloc(0x120);
        e.mem.set_u32(cast, vt);
        let (first, second) = [
            (300.0f32, 250.0f32),
            (300.0, 250.0),
            (200.0, 300.0),
            (300.0, f32::NAN),
        ][d.next(4) as usize];
        e.mem.set_f32(cast + 0x8c, first);
        e.mem.set_f32(cast + 0x90, second);
        cast
    };
    e.mem.set_u32(base + ANSWER_CAST, cast);
    let (radius, scale) = [
        (2.5f32, 2.0f32),
        (5.0 / 3.0, 3.0),
        (1_099_511_627_776.0, 1_073_741_824.0),
        (-2.5, 3.0),
        (f32::NAN, 1.0),
    ][d.next(5) as usize];
    if cast != 0 {
        e.mem.set_u32(cast + CAST_RADIUS, radius.to_bits());
    }
    e.mem.set_u32(r + ANSWER_SCALE, scale.to_bits());
    // The extra list's `ScriptLocals` (the word after the list's own): none, fresh or built.
    let locals = match d.next(3) {
        0 => 0,
        n => {
            let l = e.mem.alloc(0x10);
            e.mem.set_u32(l, 0x0500_0000 + d.next(0x100));
            e.mem.set_u32(l + 8, n - 1);
            l
        }
    };
    e.mem.set_u32(r + 0x48, locals);
    // The 3D, the loaded data with its count and flags.
    let node = if d.next(4) == 0 {
        0
    } else {
        scene_node(e, &mut d, culled)
    };
    let data = if d.next(5) == 0 {
        0
    } else {
        let data = e.mem.alloc(0x20);
        e.mem
            .set_u32(data + 4, [-1i32, 0, 1, 2][d.next(4) as usize] as u32);
        e.mem
            .set_u32(data + 0x10, [0, 2, 6, 4, 2][d.next(5) as usize]);
        e.mem.set_u32(data + 0x14, node);
        data
    };
    e.mem.set_u32(r + 0x64, data);
    // The stand-ins' answers.
    e.mem.set_u32(r + ANSWER_IS_ACTOR, d.next(2));
    e.mem.set_u32(r + ANSWER_KIND, u32::from(d.next(10) == 0));
    e.mem.set_u32(r + ANSWER_OTHER, u32::from(d.next(10) == 0));
    e.mem.set_u32(r + ANSWER_3D, node);
    let own_3d = if d.next(4) == 0 {
        0
    } else {
        scene_node(e, &mut d, culled)
    };
    e.mem.set_u32(r + ANSWER_LOAD_3D, own_3d);
    e.mem
        .set_u32(r + ANSWER_JIP, if d.next(2) == 0 { 0 } else { JIP_NODE });
    // The cell.
    let cell = e.mem.alloc(0x100);
    e.mem
        .set_u8(cell + 0x26, [0, 2, 4, 5, 6, 6, 5, 7][d.next(8) as usize]);
    e.mem
        .set_u16(cell + 0xaa, [0, 5, 0xffff][d.next(3) as usize]);
    // The source task.
    let source = if d.next(3) == 0 {
        0
    } else {
        let vt = e.mem.alloc(0x48);
        e.mem
            .set_u32(vt + 0x40, [0x0048_3710, VT_FN + 0x40][d.next(2) as usize]);
        let task = e.mem.alloc(0x48);
        e.mem.set_u32(task, vt);
        let model_node = if d.next(3) == 0 {
            0
        } else {
            scene_node(e, &mut d, culled)
        };
        e.mem.set_u32(task + 0x34, model_node);
        task
    };
    // The player: the reference now and then.
    let player = if d.next(6) == 0 { r } else { 0x0700_1000 };
    e.set_global(PLAYER_POINTER, player);
    // Four seeds take the large cell's step whatever their draws: a plain reference (the exe's
    // slots) with no form flags, a type 0x25 base form, a cast whose sizes pass; two of them the
    // radius 2^40 and the scale 2^30 (the product past 2^63), two a NaN radius. The exe's store
    // gives the integer indefinite for both, whose low word is 0, where a saturating cast would
    // give 0xffffffff past 2^63 (and 0 for the NaN).
    if seed % 24 == 21 {
        let past = seed % 48 == 21;
        let vt = scene_vtable(e, 0);
        e.mem.set_u32(r, vt);
        e.mem.set_u8(r + 4, 0x3b);
        e.mem.set_u32(r + 8, 0);
        e.mem.set_u8(base + 4, 0x25);
        e.mem.set_u8(LARGE_STEP_ON, 1);
        let vt = e.mem.alloc(0x200);
        e.mem.set_u32(vt + 0x1bc, VT_FN + 0x1bc);
        let cast = e.mem.alloc(0x120);
        e.mem.set_u32(cast, vt);
        e.mem.set_f32(cast + 0x8c, 300.0);
        e.mem.set_f32(cast + 0x90, 250.0);
        let (radius, scale) = if past {
            (1_099_511_627_776.0f32, 1_073_741_824.0f32)
        } else {
            (f32::NAN, 1.0)
        };
        e.mem.set_u32(cast + CAST_RADIUS, radius.to_bits());
        e.mem.set_u32(base + ANSWER_CAST, cast);
        e.mem.set_u32(r + ANSWER_SCALE, scale.to_bits());
    }
    // `InitScript`'s words: the form an actor's slot 0x1a4 (+0x148) and the stand-in's answer (none,
    // the base form, or a form of its own with a script), and now and then a script in the base
    // form's scriptable form (the cast's +4).
    let form = match d.next(4) {
        2 => base,
        3 => script_form(e, 2),
        _ => 0,
    };
    e.mem.set_u32(r + 0x148, form);
    e.mem.set_u32(r + ANSWER_SCRIPT_FORM, form);
    let scriptable = e.mem.u32(base + ANSWER_CAST);
    if scriptable != 0 && d.next(2) == 0 {
        let script = e.mem.alloc(0x10);
        e.mem.set_u32(scriptable + 4, script);
    }
    let tes = e.mem.alloc(0x40);
    let r = if seed % 32 == 31 { 0 } else { r };
    vec![tes, r, cell, source, flag]
}

/// The calls the load's typed version does in place: the form type, the game loader's flag, the
/// extra data and the extra data list, the base form's flag test, the large cell's byte and the
/// cast's sizes, the two empty bodies, the reference's flag tests, the loaded data's count, the
/// source's node, the node's parent.
const SCENE_INLINED: &[u32] = &[
    0x0040_1170,
    // The cell's loaded test (`00450ff0`), which the translation now calls by address.
    0x0045_0ff0,
    0x0042_ce10,
    0x0043_0830,
    0x0045_2440,
    0x0045_2480,
    0x0045_bb80,
    0x0048_3710,
    0x0045_34f0,
    0x0056_4e60,
    0x0056_51e0,
    0x0057_b200,
    0x005d_43c0,
    0x005d_8710,
    0x0096_11e0,
];

/// `TES`'s load of a reference into the scene against its translation, over the seeds' worlds and
/// `flag` 0, 1 and a word whose low byte is 0.
#[test]
fn tes_load_reference() {
    Diff::new(entry!(
        0x0045_1ef0,
        cell_refs::scene::load_reference(u32, u32, u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0047_c850, 0x0043_fcd0])
    // The walk's node child count and child (the dispatch family's), on JIP's node.
    .goes_by_address(&[0x0043_b480, 0x0043_b4a0])
    // The shadow scene node's queue lock (the dispatch family's) and list node pool (the draw F
    // family's), and `InitScript`'s extra data lookup (the dispatch family's).
    .goes_by_address(&[0x0040_fbf0, 0x0043_a010, 0x0041_0220])
    .ignore_calls(SCENE_INLINED)
    // What the walk does in place.
    .ignore_calls(WALK_INLINED)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| scene_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
}

/// The actor classes' true body against its translation.
#[test]
fn answers_true() {
    Diff::new(entry!(0x008d_0360, cell_refs::answers_true(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .inputs(&[Input::Of(&[0, 0x0700_0000])])
        .run()
        .assert_same();
}

/// The branches [`the_scene_seeds_reach_every_branch`] asks the seeds to reach.
const SCENE_BRANCHES: &[&str] = &[
    "a null reference",
    "handed to slot 0x308",
    "handed to slot 0x304",
    "its distant 3D given up",
    "not loaded: form flag 0x20 or 0x800",
    "off the temp-change list",
    "the source's node set as its 3D",
    "its own Load3D",
    "the source's slot 0x40",
    "the source's empty body",
    "a type 0x2c or 0x2d node to its parent",
    "put in the scene",
    "kept from the attach",
    "an actor's node",
    "attached",
    "particles removed",
    "particles added",
    "queued by AddObject",
    "a culled node left out by AddObject",
    "lighting updated",
    "type 0x1e's step",
    "the action list set up",
    "the action list set up under a word of 8 alone",
    "the action list set up under bit 0",
    "the action list set up under bit 2 without bit 1",
    "the game loader's flag",
    "counted as seen from a distance",
    "the distant count wraps",
    "the large cell's step",
    "a product just below 5",
    "a product past 2^63",
    "a NaN product",
    "an actor's alpha",
    "a script set",
    "the inventory changes' scripts set up",
    "an ID set on the scene graph",
    "the player's ID not set",
    "JIP's node",
    "an ID stored in the shade property",
];

/// The load's worlds reach every branch it has, checked on the translation (under the other
/// threads' word; the Diff runs both).
#[test]
fn the_scene_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        for flag in [0u8, 1] {
            let mut e = Engine::new_untyped_for_test();
            let w = scene_world(&mut e, seed, u32::from(flag));
            let (r, cell) = (w[1], w[2]);
            let distant_before = e.mem.u16(cell + 0xaa);
            e.call_log = Some(Vec::new());
            e.call(0x0045_1ef0, &args![w[0], r, cell, w[3], flag]);
            let log = e.call_log.take().unwrap_or_default();
            let words = |addr: u32| -> Vec<Vec<u32>> {
                log.iter()
                    .filter(|(a, _)| *a == addr)
                    .map(|(_, w)| w.clone())
                    .collect()
            };
            let called = |addr: u32| !words(addr).is_empty();
            let mut hit = |name| *reached.entry(name).or_default() += 1;
            if r == 0 {
                hit("a null reference");
                continue;
            }
            if called(VT_FN + 0x308) {
                hit("handed to slot 0x308");
                continue;
            }
            if called(VT_FN + 0x304) {
                hit("handed to slot 0x304");
                continue;
            }
            if called(0x0056_5210) {
                hit("its distant 3D given up");
            }
            if !called(0x0056_5730) {
                hit("not loaded: form flag 0x20 or 0x800");
                continue;
            }
            let base = e.mem.u32(r + 0x20);
            let kind = e.mem.u8(base + 4);
            for (addr, name) in [
                (0x0096_f400, "off the temp-change list"),
                (VT_FN + 0x1c8, "its own Load3D"),
                (VT_FN + 0x40, "the source's slot 0x40"),
                (0x0048_3710, "the source's empty body"),
                (0x00b5_eeb0, "put in the scene"),
                (0x00b5_cbd0, "an actor's node"),
                (0x0054_8880, "attached"),
                (0x0057_8170, "particles removed"),
                (0x0057_8060, "particles added"),
                (0x0045_34f0, "type 0x1e's step"),
                (0x005a_c750, "the action list set up"),
                (0x008c_4640, "an actor's alpha"),
                (0x0041_9ed0, "a script set"),
                (0x004d_1960, "the inventory changes' scripts set up"),
                (0x004b_6dc0, "an ID set on the scene graph"),
            ] {
                if called(addr) {
                    hit(name);
                }
            }
            if words(0x0057_0f70).iter().any(|w| w[1] != 0) {
                hit("the source's node set as its 3D");
            }
            // `AddObject` queues a node that is not culled; the load's own update queues it again.
            let added = words(0x00b5_eeb0);
            let queued_by_add = added
                .iter()
                .filter(|w| e.mem.u8(w[1] + 0x30) & 1 == 0)
                .count();
            if queued_by_add > 0 {
                hit("queued by AddObject");
            }
            if queued_by_add < added.len() {
                hit("a culled node left out by AddObject");
            }
            if words(0x00b5_d9f0).len() > queued_by_add {
                hit("lighting updated");
            }
            if (kind == 0x2c || kind == 0x2d) && called(VT_FN + 0xe8) {
                hit("a type 0x2c or 0x2d node to its parent");
            }
            if called(0x00b5_eeb0) && !called(0x0054_8880) {
                hit("kept from the attach");
            }
            if !called(0x005a_c750) {
                hit("the game loader's flag");
            }
            let word = e.mem.u32(e.global::<u32>(GAME_LOADER_POINTER) + 0x244);
            if word == 8 && called(0x005a_c750) {
                hit("the action list set up under a word of 8 alone");
            }
            if word & 3 == 1 && called(0x005a_c750) {
                hit("the action list set up under bit 0");
            }
            if word & 6 == 4 && called(0x005a_c750) {
                hit("the action list set up under bit 2 without bit 1");
            }
            let distant_after = e.mem.u16(cell + 0xaa);
            if distant_after != distant_before {
                hit(if distant_after == 0 {
                    "the distant count wraps"
                } else {
                    "counted as seen from a distance"
                });
            }
            for step in words(0x0054_7ad0) {
                hit("the large cell's step");
                let scale = f32::from_bits(e.mem.u32(r + ANSWER_SCALE));
                if scale == 3.0 && step[4] == 4 {
                    hit("a product just below 5");
                }
                let cast = e.mem.u32(base + ANSWER_CAST);
                let radius = f32::from_bits(e.mem.u32(cast + CAST_RADIUS));
                if scale == 1_073_741_824.0 && radius == 1_099_511_627_776.0 && step[4] == 0 {
                    hit("a product past 2^63");
                }
                if radius.is_nan() && step[4] == 0 {
                    hit("a NaN product");
                }
            }
            if called(0x008c_4640) && !called(0x004b_6dc0) {
                hit("the player's ID not set");
            }
            if words(0x004b_6dc0).iter().any(|w| w[0] == JIP_NODE) {
                hit("JIP's node");
            }
            if e.mem.u32(SHADE_PROPERTY + 0x70) == e.mem.u32(r + 0xc) {
                hit("an ID stored in the shade property");
            }
        }
    }
    for name in SCENE_BRANCHES {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

// The reference ID's walk of the scene graph (`004b6dc0`) and `NiAVObject::GetProperty`
// (`00a59d30`).
//
// Their world, from a seed: a tree below a root (now and then none), at most five levels deep, of
// objects of five sorts: a node of the exe's `NiNode` slots (0xc the object itself, 0x18 none) with
// none to four children (a null child now and then); a geometry of the exe's geometry slots (0x18
// the object itself, 0xc none) with a list of none to four properties (null items too); an object
// of stand-in slots answering words kept in it (its 0x18 a word that is not the object, or 0 with
// its 0xc the object itself or 0); a stand-in node whose slot 0xc answers another node, which holds
// the children walked, while its own children (never walked) hold a geometry the walk would store
// in; and a light or a camera (the exe's slots: 0 at both), whose words where a node keeps its
// children (never walked) hold such a geometry too. Each property is of a class whose slot 0x8c
// holds one of the exe's eleven constant bodies (the shade property's most often) or a stand-in
// answering a word kept in it (3, 2, 7, -1), with its word at +0x1c from 0, 1, 5, 0xc, 0xd, -1 and
// 0x8000_0000.

/// Where the walk's stand-in slots are registered: `WALK_VT_FN + slot`.
const WALK_VT_FN: u32 = 0x00ff_8000;
/// An object's words its stand-in slots answer: 0x18 and 0xc.
const ANSWER_GEOMETRY: u32 = 0xb0;
const ANSWER_NODE: u32 = 0xb4;
/// A property's word its stand-in slot 0x8c answers.
const ANSWER_PROPERTY_KIND: u32 = 0x78;
/// The exe's bodies in a property's slot 0x8c, the shade property's three times.
const KIND_BODIES: [u32; 13] = [
    0x00ac_bb70,
    0x00b6_f470,
    0x00c1_ba40,
    0x00a6_a000,
    0x00a6_a000,
    0x00a6_a000,
    0x0081_b6c0,
    0x00e9_e670,
    0x00dc_9bc0,
    0x00a9_50e0,
    0x00dc_9e60,
    0x00a5_f500,
    0x00e0_9620,
];

/// The vtables of a walk world: the exe's node and geometry slots, stand-ins, and one per property
/// class (the exe's bodies, then the stand-in's).
struct WalkVtables {
    node: u32,
    geometry: u32,
    light: u32,
    stand_in: u32,
    properties: Vec<u32>,
}

fn walk_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x90);
    for &(slot, target) in slots {
        e.mem.set_u32(vt + slot, target);
    }
    vt
}

fn walk_vtables(e: &mut Engine) -> WalkVtables {
    e.register(WALK_VT_FN + 0xc, answer_of::<ANSWER_NODE>);
    e.register(WALK_VT_FN + 0x18, answer_of::<ANSWER_GEOMETRY>);
    e.register(WALK_VT_FN + 0x8c, answer_of::<ANSWER_PROPERTY_KIND>);
    let node = walk_vtable(e, &[(0xc, 0x0068_15c0), (0x18, 0x00ac_bb70)]);
    let geometry = walk_vtable(e, &[(0xc, 0x00ac_bb70), (0x18, 0x00e6_8810)]);
    // The exe's lights and camera (`NiPointLight`, `NiSpotLight`, `NiDirectionalLight`,
    // `NiCamera`): 0 at both slots.
    let light = walk_vtable(e, &[(0xc, 0x00ac_bb70), (0x18, 0x00ac_bb70)]);
    let stand_in = walk_vtable(e, &[(0xc, WALK_VT_FN + 0xc), (0x18, WALK_VT_FN + 0x18)]);
    let mut properties: Vec<u32> = KIND_BODIES
        .iter()
        .map(|&body| walk_vtable(e, &[(0x8c, body)]))
        .collect();
    properties.push(walk_vtable(e, &[(0x8c, WALK_VT_FN + 0x8c)]));
    WalkVtables {
        node,
        geometry,
        light,
        stand_in,
        properties,
    }
}

/// An object of the walk's world: its vtable; its children array at +0x9c (the items at +0xa0, the
/// count a 16-bit word at +0xa6) and its property list's head (+0x24) filled in by the caller.
fn walk_object(e: &mut Engine, vt: u32) -> u32 {
    let o = e.mem.alloc(0xc0);
    e.mem.set_u32(o, vt);
    o
}

fn set_children(e: &mut Engine, node: u32, children: &[u32]) {
    let n = children.len() as u32;
    let items = e.mem.alloc(4 * n.max(1));
    for (i, &child) in (0u32..).zip(children) {
        e.mem.set_u32(items + 4 * i, child);
    }
    e.mem.set_u32(node + 0xa0, items);
    e.mem.set_u16(node + 0xa6, n as u16);
}

/// A list of none to four properties (a null item now and then) for `object`.
fn walk_properties(e: &mut Engine, d: &mut Draw, vts: &WalkVtables, object: u32) {
    let classes = vts.properties.len() as u32;
    let mut link = object + 0x24;
    for _ in 0..d.next(5) {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(link, node);
        link = node;
        if d.next(6) == 0 {
            continue;
        }
        let p = e.mem.alloc(0x80);
        e.mem.set_u32(p, vts.properties[d.next(classes) as usize]);
        e.mem.set_u32(
            p + 0x1c,
            [0, 1, 5, 0xc, 0xd, 0xffff_ffff, 0x8000_0000][d.next(7) as usize],
        );
        e.mem.set_u32(p + 0x70, 0x5a5a_0000 + d.next(0x100));
        e.mem.set_u32(
            p + ANSWER_PROPERTY_KIND,
            [3, 2, 7, 0xffff_ffff][d.next(4) as usize],
        );
        e.mem.set_u32(node + 8, p);
    }
}

/// A list holding one shade property the walk accepts (its word at +0x1c 1) for `object`.
fn shade_list(e: &mut Engine, vts: &WalkVtables, object: u32) {
    let node = e.mem.alloc(0xc);
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p, vts.properties[3]);
    e.mem.set_u32(p + 0x1c, 1);
    e.mem.set_u32(node + 8, p);
    e.mem.set_u32(object + 0x24, node);
}

/// None to four children below a node at `depth` (a null one now and then).
fn walk_children(e: &mut Engine, d: &mut Draw, vts: &WalkVtables, depth: u32) -> Vec<u32> {
    let n = d.next(5);
    let mut out = Vec::new();
    for _ in 0..n {
        let child = if d.next(7) == 0 {
            0
        } else {
            walk_tree(e, d, vts, depth + 1)
        };
        out.push(child);
    }
    out
}

/// An object at `depth` and what is below it.
fn walk_tree(e: &mut Engine, d: &mut Draw, vts: &WalkVtables, depth: u32) -> u32 {
    let sort = if depth >= 4 { d.next(2) } else { d.next(8) };
    match sort {
        // A geometry of the exe's slots.
        0 => {
            let o = walk_object(e, vts.geometry);
            walk_properties(e, d, vts, o);
            o
        }
        // Stand-in slots: a geometry by a word that is not the object, or 0 with the object (or 0)
        // as a node.
        1 => {
            let o = walk_object(e, vts.stand_in);
            let geometry = [0, 0, 1, 0x0700_0000][d.next(4) as usize];
            e.mem.set_u32(o + ANSWER_GEOMETRY, geometry);
            walk_properties(e, d, vts, o);
            if geometry == 0 && d.next(2) == 0 && depth < 4 {
                e.mem.set_u32(o + ANSWER_NODE, o);
                let below = walk_children(e, d, vts, depth);
                set_children(e, o, &below);
            }
            o
        }
        // A stand-in node answering another node: that one's children are walked, its own never.
        2 => {
            let o = walk_object(e, vts.stand_in);
            let other = walk_object(e, vts.node);
            let below = walk_children(e, d, vts, depth);
            set_children(e, other, &below);
            e.mem.set_u32(o + ANSWER_NODE, other);
            let decoy = walk_object(e, vts.geometry);
            walk_properties(e, d, vts, decoy);
            set_children(e, o, &[decoy]);
            o
        }
        // A light or a camera (the exe's slots: 0 at both): never walked, though its words at +0xa0
        // and +0xa6 hold a decoy geometry whose shade property the walk would store in.
        7 => {
            let o = walk_object(e, vts.light);
            let decoy = walk_object(e, vts.geometry);
            shade_list(e, vts, decoy);
            set_children(e, o, &[decoy]);
            o
        }
        // A node of the exe's slots.
        _ => {
            let o = walk_object(e, vts.node);
            let below = walk_children(e, d, vts, depth);
            set_children(e, o, &below);
            o
        }
    }
}

/// The walk's world of a seed: its root (null for one seed in twelve).
fn walk_world(e: &mut Engine, seed: u32) -> u32 {
    let vts = walk_vtables(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x6dc0);
    let root = walk_tree(e, &mut d, &vts, 0);
    if seed % 12 == 7 {
        0
    } else {
        root
    }
}

/// The bodies the typed walk and `GetProperty` do in place: `004a2c20` and its `00441110`,
/// `0057bd60`, the slot bodies (0, and the object itself) and the property kinds' constants.
const WALK_INLINED: &[u32] = &[
    0x004a_2c20,
    0x0044_1110,
    0x0057_bd60,
    0x00ac_bb70,
    0x0068_15c0,
    0x00e6_8810,
    0x00b6_f470,
    0x00c1_ba40,
    0x00a6_a000,
    0x0081_b6c0,
    0x00e9_e670,
    0x00dc_9bc0,
    0x00a9_50e0,
    0x00dc_9e60,
    0x00a5_f500,
    0x00e0_9620,
];

/// The reference ID's walk against its translation, over the seeds' trees and two IDs.
#[test]
fn set_reference_id_on_scenegraph() {
    Diff::new(entry!(
        0x004b_6dc0,
        cell_refs::scenegraph::set_reference_id_on_scenegraph(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .ignore_calls(WALK_INLINED)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0x0001_2345, 0])])
    .setup(|e, case| vec![walk_world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

const PROPERTY_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
];

/// `GetProperty` against its translation: a geometry's list from a seed, and every kind below 7
/// (the exe asks 4 too, in `00b587c0`), at it, past it and negative.
#[test]
fn get_property() {
    Diff::new(entry!(
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(u32, i32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .ignore_calls(WALK_INLINED)
    .inputs(&[
        Input::Of(PROPERTY_SEEDS),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 0xd, 0xffff_ffff, 0x8000_0000]),
    ])
    .setup(|e, case| {
        let vts = walk_vtables(e);
        let mut d = Draw(case.word(0).wrapping_mul(0x9e37_79b9) ^ 0x9d30);
        let o = walk_object(e, vts.geometry);
        walk_properties(e, &mut d, &vts, o);
        vec![o, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The walk's worlds reach what it does, checked on the translation: a null root, an ID stored, a
/// shade property's word at +0x1c of 0xc (accepted), 0xd and negative (refused), a geometry with no
/// shade property, a material property ahead of the shade property, the stand-in slots, a stand-in
/// node answering another node, a null child and a null property item, three of the exe's property
/// kinds asked, a tree three levels deep, a light or camera met under a node.
#[test]
fn the_walk_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let root = walk_world(&mut e, seed);
        let mut hit = |name| *reached.entry(name).or_default() += 1;
        if root == 0 {
            hit("a null root");
            continue;
        }
        e.call_log = Some(Vec::new());
        e.call(0x004b_6dc0, &args![root, 0x0001_2345u32]);
        let log = e.call_log.take().unwrap_or_default();
        let called = |addr: u32| log.iter().any(|(a, _)| *a == addr);
        for (addr, name) in [
            (0x0057_bd60, "an ID stored"),
            (WALK_VT_FN + 0x18, "a stand-in slot 0x18"),
            (WALK_VT_FN + 0xc, "a stand-in slot 0xc"),
            (WALK_VT_FN + 0x8c, "a stand-in property kind"),
            (0x00c1_ba40, "a material property asked"),
            (0x0081_b6c0, "a stencil property asked"),
            (0x00e0_9620, "a fog property asked"),
        ] {
            if called(addr) {
                hit(name);
            }
        }
        // What each GetProperty of the walk met in its object's list.
        for (addr, words) in &log {
            if *addr == WALK_VT_FN + 0xc {
                let answer = e.mem.u32(words[0] + ANSWER_NODE);
                if answer != 0 && answer != words[0] {
                    hit("a stand-in node answering another node");
                }
            }
            if *addr != 0x00a5_9d30 {
                continue;
            }
            let mut node = e.mem.u32(words[0] + 0x24);
            let (mut material_first, mut shade) = (false, None);
            while node != 0 {
                let p = e.mem.u32(node + 8);
                node = e.mem.u32(node);
                if p == 0 {
                    hit("a null property item");
                    continue;
                }
                let body = e.mem.u32(e.mem.u32(p) + 0x8c);
                if shade.is_none() && body == 0x00c1_ba40 {
                    material_first = true;
                }
                if shade.is_none() && body == 0x00a6_a000 {
                    shade = Some(p);
                }
            }
            let Some(p) = shade else {
                hit("a geometry with no shade property");
                continue;
            };
            if material_first {
                hit("a material property ahead of the shade property");
            }
            match e.mem.u32(p + 0x1c) {
                0xc => hit("a shade property's word 0xc"),
                0xd => hit("a shade property's word 0xd"),
                0xffff_ffff | 0x8000_0000 => hit("a shade property's negative word"),
                _ => {}
            }
        }
        // The tree's shape, through the exe's nodes: a null child, the depth, a light or a camera.
        let mut stack = vec![(root, 0u32)];
        while let Some((o, depth)) = stack.pop() {
            if depth >= 3 {
                hit("three levels deep");
            }
            let vt = e.mem.u32(o);
            if e.mem.u32(vt + 0xc) == 0x00ac_bb70 && e.mem.u32(vt + 0x18) == 0x00ac_bb70 {
                hit("a light or camera (both slots 0)");
            }
            if e.mem.u32(vt + 0xc) != 0x0068_15c0 {
                continue;
            }
            for i in 0..u32::from(e.mem.u16(o + 0xa6)) {
                let child = e.mem.u32(e.mem.u32(o + 0xa0) + 4 * i);
                if child == 0 {
                    hit("a null child");
                } else {
                    stack.push((child, depth + 1));
                }
            }
        }
    }
    for name in [
        "a null root",
        "an ID stored",
        "a stand-in slot 0x18",
        "a stand-in slot 0xc",
        "a stand-in property kind",
        "a material property asked",
        "a stencil property asked",
        "a fog property asked",
        "a null property item",
        "a geometry with no shade property",
        "a material property ahead of the shade property",
        "a shade property's word 0xc",
        "a shade property's word 0xd",
        "a shade property's negative word",
        "a stand-in node answering another node",
        "a null child",
        "three levels deep",
        "a light or camera (both slots 0)",
    ] {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

// The shadow scene node's queue of the objects whose lighting is to be redone:
// `ShadowSceneNode::AddObject` (`00b5eeb0`), `UpdateObjectLighting` (`00b5d9f0`) and the add at the
// tail of a list of counted pointers (`00a5a310`) that puts an object in it.
//
// Their world, from a seed: a shadow scene node whose two queues are each empty or hold one to
// three items (their count the items', or a word about to wrap); the queues' lock free or already
// held by this thread (once or twice); an object (now and then none) whose vtable's slot 4 (its
// delete) marks it, its count at +4 0, 1, 5 or about to wrap (then the temporary's release deletes
// it), its flags at +0x30 with bit 0 (culled) or not; the list node pool's next node, its links
// junk or clear and its old element none, the object itself, or another object counted once
// (deleted when let go) or three times. JIP's patches are all on for half the seeds, off for the
// others: nothing of JIP's is reached, and the same code runs either way.

/// Where the objects' delete slot is registered, and where it marks an object.
const LIGHT_VT_FN: u32 = 0x00ff_c000;
const DELETED: u32 = 0x3c;
/// The thread the current thread's import answers, and the queues' lock (its owner, then its
/// count).
const LOCK_THREAD: u32 = 0x1234;
const OBJECT_QUEUE_LOCK: u32 = 0x011f_9ec0;
/// The list node pool's words for its next node: its links and its old element.
const POOL_LINKS: u32 = CONTROL + 0x800;
const POOL_ELEMENT: u32 = CONTROL + 0x804;

/// What the queue meets: the interlocked imports and the current thread (plainly), the list node
/// pool (`0043a010`: a fresh node with the world's words, as a pool node left with words in it
/// would be) and the objects' delete.
fn lighting_stand_ins(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(LOCK_THREAD));
    e.register(0x0043_a010, |e, _| {
        let node = e.mem.alloc(0xc);
        let links = e.mem.u32(POOL_LINKS);
        e.mem.set_u32(node, links);
        e.mem.set_u32(node + 4, links);
        let element = e.mem.u32(POOL_ELEMENT);
        e.mem.set_u32(node + 8, element);
        ret(node)
    });
    e.register(LIGHT_VT_FN + 4, |e, a| {
        let n = e.mem.u32(a[0] + DELETED);
        e.mem.set_u32(a[0] + DELETED, n + 1);
        Ret::default()
    });
}

/// A counted object of the queue's world: its delete slot, its count and its flags.
fn lighting_object(e: &mut Engine, count: u32, flags: u8) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, LIGHT_VT_FN + 4);
    let o = e.mem.alloc(0x40);
    e.mem.set_u32(o, vt);
    e.mem.set_u32(o + 4, count);
    e.mem.set_u8(o + 0x30, flags);
    o
}

/// A queue of none to three items (their elements words never read), its count the items' or a
/// word about to wrap.
fn lighting_queue(e: &mut Engine, d: &mut Draw, list: u32) {
    let n = d.next(4);
    let (mut head, mut tail) = (0, 0);
    for i in 0..n {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, tail);
        e.mem.set_u32(item + 8, 0x0600_0000 + i);
        if tail == 0 {
            head = item;
        } else {
            e.mem.set_u32(tail, item);
        }
        tail = item;
    }
    e.mem.set_u32(list, head);
    e.mem.set_u32(list + 4, tail);
    e.mem
        .set_u32(list + 8, if d.next(4) == 0 { 0xffff_ffff } else { n });
}

/// The queue's world of a seed: the shadow scene node, the object (0 now and then) and the pointer
/// holding it (a word of its own, for the list's add).
fn lighting_world(e: &mut Engine, seed: u32) -> [u32; 3] {
    e.map(CONTROL, 0x1000);
    e.map(0x011f_9000, 0x1000);
    lighting_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0xd9f0);
    e.set_jip_patches(if seed % 2 == 0 { 0 } else { u32::MAX });
    let node = e.mem.alloc(0x200);
    lighting_queue(e, &mut d, node + 0x108);
    lighting_queue(e, &mut d, node + 0x114);
    let (owner, count) = [(0, 0), (0, 0), (LOCK_THREAD, 1), (LOCK_THREAD, 2)][d.next(4) as usize];
    e.mem.set_u32(OBJECT_QUEUE_LOCK, owner);
    e.mem.set_u32(OBJECT_QUEUE_LOCK + 4, count);
    let object = if seed % 16 == 5 {
        0
    } else {
        let count = [0, 1, 5, 0xffff_ffff][d.next(4) as usize];
        let flags = [0, 1, 2, 3, 0xfe, 0xff][d.next(6) as usize];
        lighting_object(e, count, flags)
    };
    let links = [0, 0x5a5a_5a5a][d.next(2) as usize];
    e.mem.set_u32(POOL_LINKS, links);
    let element = match d.next(6) {
        3 => object,
        4 => lighting_object(e, 1, 0),
        5 => lighting_object(e, 3, 0),
        _ => 0,
    };
    e.mem.set_u32(POOL_ELEMENT, element);
    let pointer = e.mem.alloc(4);
    e.mem.set_u32(pointer, object);
    [node, object, pointer]
}

/// `ShadowSceneNode::AddObject` against its translation, over the seeds' worlds.
#[test]
fn shadow_scene_add_object() {
    Diff::new(entry!(
        0x00b5_eeb0,
        cell_refs::lighting::add_object(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    // The list node pool (the draw F family's), standing in.
    .goes_by_address(&[0x0043_a010])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let [node, object, _] = lighting_world(e, case.word(0));
        vec![node, object]
    })
    .run()
    .assert_same();
}

/// `ShadowSceneNode::UpdateObjectLighting` against its translation, over the seeds' worlds and the
/// flag 0, 1, 2, 0xff and a word whose low byte is 0.
#[test]
fn shadow_scene_update_object_lighting() {
    Diff::new(entry!(
        0x00b5_d9f0,
        cell_refs::lighting::update_object_lighting(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_a010])
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 0xff, 0x100])])
    .setup(|e, case| {
        let [node, object, _] = lighting_world(e, case.word(0));
        vec![node, object, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The add at the tail of a list of counted pointers against its translation: either queue of the
/// seeds' worlds and the pointer holding the object (or none).
#[test]
fn counted_list_add_tail() {
    Diff::new(entry!(
        0x00a5_a310,
        cell_refs::lighting::list_add_tail(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .goes_by_address(&[0x0043_a010])
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0x108, 0x114])])
    .setup(|e, case| {
        let [node, _, pointer] = lighting_world(e, case.word(0));
        vec![node + case.word(1), pointer]
    })
    .run()
    .assert_same();
}

/// The queue's worlds reach what it does, checked on the translation: a null object, a culled one
/// left out by `AddObject`, each queue, the flag's byte read alone, an empty queue and one with a
/// tail, a count that wraps, the lock taken anew and taken again by its owner, the node's old
/// element let go (and deleted), the same element kept, the temporary's release deleting the
/// object, junk links in the pool's node, JIP's patches on and off.
#[test]
fn the_lighting_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        for flag in [0u32, 1, 0x100] {
            let mut e = Engine::new_untyped_for_test();
            let [node, object, _] = lighting_world(&mut e, seed);
            let mut hit = |name| *reached.entry(name).or_default() += 1;
            hit(if e.jip_patches() == 0 {
                "JIP's patches off"
            } else {
                "JIP's patches on"
            });
            if object == 0 {
                hit("a null object");
                continue;
            }
            let culled = e.mem.u8(object + 0x30) & 1 != 0;
            let queue = if flag & 0xff == 0 { 0x108 } else { 0x114 };
            let (head, count) = (e.mem.u32(node + queue), e.mem.u32(node + queue + 8));
            let element = e.mem.u32(POOL_ELEMENT);
            let element_count = if element == 0 {
                0
            } else {
                e.mem.u32(element + 4)
            };
            let owner = e.mem.u32(OBJECT_QUEUE_LOCK);
            let links = e.mem.u32(POOL_LINKS);
            e.call_log = Some(Vec::new());
            if flag == 0 {
                e.call(0x00b5_eeb0, &args![node, object]);
            } else {
                e.call(0x00b5_d9f0, &args![node, object, flag]);
            }
            let log = e.call_log.take().unwrap_or_default();
            if flag == 0 && culled {
                assert!(!log.iter().any(|(a, _)| *a == 0x00b5_d9f0));
                hit("a culled object left out by AddObject");
                continue;
            }
            hit(if queue == 0x108 {
                "queued for an update"
            } else {
                "queued for an update of the active lights only"
            });
            if flag == 0x100 {
                hit("the flag's byte read alone");
            }
            hit(if head == 0 {
                "an empty queue's head set"
            } else {
                "linked after the tail"
            });
            if count == 0xffff_ffff {
                hit("the queue's count wraps");
            }
            hit(if owner == 0 {
                "the lock taken anew and left"
            } else {
                "the lock taken again by its owner"
            });
            if links != 0 {
                hit("junk links in the pool's node");
            }
            if element == object {
                hit("the same element kept");
            } else if element != 0 {
                hit(if element_count == 1 {
                    "the old element let go and deleted"
                } else {
                    "the old element let go"
                });
            }
            if e.mem.u32(object + DELETED) != 0 {
                hit("the temporary's release deletes the object");
            }
        }
    }
    for name in [
        "JIP's patches off",
        "JIP's patches on",
        "a null object",
        "a culled object left out by AddObject",
        "queued for an update",
        "queued for an update of the active lights only",
        "the flag's byte read alone",
        "an empty queue's head set",
        "linked after the tail",
        "the queue's count wraps",
        "the lock taken anew and left",
        "the lock taken again by its owner",
        "junk links in the pool's node",
        "the same element kept",
        "the old element let go and deleted",
        "the old element let go",
        "the temporary's release deletes the object",
    ] {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

// `TESObjectREFR::InitScript` (`00565730`) and what it asks of the reference: the actor classes'
// slot 0x1a4 (`008ae600`), the form's script (`004826d0`) and the base form's container
// (`0055d310`).
//
// Their world, from a seed: a reference, deleted now and then (form flag 0x20, alone or with
// 0x800), whose class's slot 0x1a4 holds `TESObjectREFR`'s body (0), the actor classes' (the word
// at +0x148) or a stand-in answering a word kept in the reference, that word none, the base form
// or a form of its own; its base form (none now and then) of type 0x1b, 0x2a or 0x2b (a container)
// or 0x29, 0x2c, 0x15, 0x1a, 0x1c (none); each form's `TESScriptableForm` (the cast's answer) none,
// one without a script or one with a script; its extra data list's chain of none to three extra
// data of types 0x1d, 0x15 and 0xd (the script extra, its script none or one), the type bitmap
// as the chain says and, now and then, type 0xd's bit the other way. The lookup's thread cache
// starts empty and the extra data lock free. JIP's patches are all on for half the seeds, off for
// the others: nothing of JIP's is reached, and the same code runs either way.

/// The memory contexts' depth, which their doubles keep.
const SCRIPT_SCOPE_DEPTH: u32 = CONTROL + 0x900;

/// What `InitScript` hands on, standing in: the memory contexts (their depth kept, each scope given
/// the context it entered), the script's and the event list's set into the list and the inventory
/// changes' scripts (their words in the call log), the event list made (an answer from the script)
/// and the inventory changes (an answer from the reference).
fn script_stand_ins(e: &mut Engine) {
    e.register(0x0040_4eb0, |e, a| {
        e.mem
            .set_u32(SCRIPT_SCOPE_DEPTH, e.mem.u32(SCRIPT_SCOPE_DEPTH) + 1);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0040_4ee0, |e, a| {
        e.mem
            .set_u32(SCRIPT_SCOPE_DEPTH, e.mem.u32(SCRIPT_SCOPE_DEPTH) - 1);
        e.mem.set_u32(a[0], 0xdead);
        Ret::default()
    });
    for addr in [0x0041_9ed0, 0x0041_9f80, 0x004d_1960] {
        e.register(addr, nothing);
    }
    e.register(0x005a_bf60, |_, a| ret(a[0] ^ 0x0a00_0000));
    e.register(0x004b_f220, |_, a| ret(a[0] + 0x30));
}

/// A form whose scriptable form (the cast's answer) is none (`scripted` 0), has no script (1) or
/// has one (2).
fn script_form(e: &mut Engine, scripted: u32) -> u32 {
    let form = e.mem.alloc(0x120);
    if scripted != 0 {
        let scriptable = e.mem.alloc(8);
        if scripted == 2 {
            let script = e.mem.alloc(0x10);
            e.mem.set_u32(scriptable + 4, script);
        }
        e.mem.set_u32(form + ANSWER_CAST, scriptable);
    }
    form
}

/// The bitmap's byte and bit of an extra data type.
fn extra_bit(list: u32, kind: u8) -> (u32, u8) {
    (list + 8 + u32::from(kind >> 3), 1 << (kind & 7))
}

/// The script's world of a seed: the reference.
fn script_world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    lighting_stand_ins(e);
    script_stand_ins(e);
    e.register(VT_FN + 0x1a4, answer_of::<ANSWER_SCRIPT_FORM>);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x5730);
    e.set_jip_patches(if seed % 2 == 0 { 0 } else { u32::MAX });
    let vt = e.mem.alloc(0x200);
    let slot = [0x00ac_bb70, 0x008a_e600, VT_FN + 0x1a4][d.next(3) as usize];
    e.mem.set_u32(vt + 0x1a4, slot);
    let r = e.mem.alloc(0x150);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(
        r + 8,
        [0, 0, 0, 0x20, 0x820, 0x800, 0x400][d.next(7) as usize],
    );
    let base = if d.next(8) == 0 {
        0
    } else {
        let base = script_form(e, d.next(3));
        let kind = [0x1b, 0x2a, 0x2b, 0x29, 0x2c, 0x15, 0x1a, 0x1c][d.next(8) as usize];
        e.mem.set_u8(base + 4, kind);
        base
    };
    e.mem.set_u32(r + 0x20, base);
    let form = match d.next(4) {
        0 => 0,
        1 => base,
        _ => script_form(e, d.next(3)),
    };
    e.mem.set_u32(r + 0x148, form);
    e.mem.set_u32(r + ANSWER_SCRIPT_FORM, form);
    // The extra data list (+0x44): its chain (+0x48), built from its end, and the type bitmap.
    let list = r + 0x44;
    let mut next = 0;
    for _ in 0..d.next(4) {
        let kind = [0x1d, 0x15, 0xd][d.next(3) as usize];
        let extra = e.mem.alloc(0x18);
        e.mem.set_u32(extra, 0x0101_0000);
        e.mem.set_u8(extra + 4, kind);
        e.mem.set_u32(extra + 8, next);
        if kind == 0xd && d.next(2) == 0 {
            let script = e.mem.alloc(0x10);
            e.mem.set_u32(extra + 0xc, script);
        }
        let (byte, bit) = extra_bit(list, kind);
        e.mem.set_u8(byte, e.mem.u8(byte) | bit);
        next = extra;
    }
    e.mem.set_u32(list + 4, next);
    if d.next(5) == 0 {
        let (byte, bit) = extra_bit(list, 0xd);
        e.mem.set_u8(byte, e.mem.u8(byte) ^ bit);
    }
    r
}

/// The calls `InitScript` does in place: the form type (in the container's test) and the extra
/// data list.
const SCRIPT_INLINED: &[u32] = &[0x0040_1170, 0x005d_43c0];

/// `TESObjectREFR::InitScript` against its translation, over the seeds' worlds.
#[test]
fn reference_init_script() {
    Diff::new(entry!(0x0056_5730, cell_refs::script::init_script(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        // The extra data lookup (the dispatch family's) on its translation.
        .goes_by_address(&[0x0041_0220])
        .ignore_calls(SCRIPT_INLINED)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![script_world(e, case.word(0))])
        .run()
        .assert_same();
}

/// The script of a form against its translation: a null form, one without a scriptable form, one
/// whose scriptable form has no script, one with a script.
#[test]
fn the_script_of_a_form() {
    Diff::new(entry!(
        0x0048_26d0,
        cell_refs::script::form_script(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let form = match case.word(0) {
            3 => 0,
            scripted => script_form(e, scripted),
        };
        vec![form]
    })
    .run()
    .assert_same();
}

/// `TESObjectREFR::HasContainer` against its translation: no base form (0x100), and a base form of
/// each type around the three with a container.
#[test]
fn reference_has_container() {
    Diff::new(entry!(
        0x0055_d310,
        cell_refs::script::has_container(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .ignore_calls(&[0x0040_1170])
    .inputs(&[Input::Of(&[
        0, 0x1a, 0x1b, 0x1c, 0x29, 0x2a, 0x2b, 0x2c, 0xff, 0x100,
    ])])
    .setup(|e, case| {
        let r = e.mem.alloc(0x40);
        if case.word(0) < 0x100 {
            let base = e.mem.alloc(0x80);
            e.mem.set_u8(base + 4, case.word(0) as u8);
            e.mem.set_u32(r + 0x20, base);
        }
        vec![r]
    })
    .run()
    .assert_same();
}

/// The actor classes' slot 0x1a4 against its translation.
#[test]
fn actor_script_form() {
    Diff::new(entry!(
        0x008a_e600,
        cell_refs::script::actor_form_148(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x0700_0000, u32::MAX])])
    .setup(|e, case| {
        let actor = e.mem.alloc(0x150);
        e.mem.set_u32(actor + 0x148, case.word(0));
        vec![actor]
    })
    .run()
    .assert_same();
}

/// The branches [`the_script_seeds_reach_every_branch`] asks the seeds to reach.
const SCRIPT_BRANCHES: &[&str] = &[
    "JIP's patches off",
    "JIP's patches on",
    "a deleted reference left",
    "a reference already scripted left",
    "no script extra",
    "a script extra without a script",
    "a script extra its bit does not show",
    "the bit with no script extra",
    "the form of slot 0x1a4",
    "the base form for TESObjectREFR's slot",
    "the base form for an actor's empty word",
    "the base form for a stand-in's empty answer",
    "no form at all",
    "a form without a scriptable form",
    "a scriptable form without a script",
    "a script set",
    "a container's inventory",
    "an NPC's inventory",
    "a creature's inventory",
    "no container",
];

/// The script's worlds reach every branch it has, checked on the translation.
#[test]
fn the_script_seeds_reach_every_branch() {
    let mut reached = std::collections::BTreeMap::<&str, u32>::new();
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let r = script_world(&mut e, seed);
        let deleted = e.mem.u32(r + 8) & 0x20 != 0;
        let slot = e.mem.u32(e.mem.u32(r) + 0x1a4);
        let (form, base) = (e.mem.u32(r + 0x148), e.mem.u32(r + 0x20));
        // The chain's first script extra, and whether the bitmap shows type 0xd.
        let list = r + 0x44;
        let (byte, bit) = extra_bit(list, 0xd);
        let shown = e.mem.u8(byte) & bit != 0;
        let mut extra = e.mem.u32(list + 4);
        while extra != 0 && e.mem.u8(extra + 4) != 0xd {
            extra = e.mem.u32(extra + 8);
        }
        e.call_log = Some(Vec::new());
        e.call(0x0056_5730, &args![r]);
        let log = e.call_log.take().unwrap_or_default();
        let words = |addr: u32| -> Vec<Vec<u32>> {
            log.iter()
                .filter(|(a, _)| *a == addr)
                .map(|(_, w)| w.clone())
                .collect()
        };
        let called = |addr: u32| !words(addr).is_empty();
        let mut hit = |name| *reached.entry(name).or_default() += 1;
        hit(if e.jip_patches() == 0 {
            "JIP's patches off"
        } else {
            "JIP's patches on"
        });
        assert_eq!(e.mem.u32(SCRIPT_SCOPE_DEPTH), 0, "the memory context left");
        if deleted {
            assert!(!called(0x0040_4eb0));
            hit("a deleted reference left");
            continue;
        }
        let script_of_extra = if shown && extra != 0 {
            e.mem.u32(extra + 0xc)
        } else {
            0
        };
        if script_of_extra != 0 {
            assert!(!called(0x0048_26d0));
            hit("a reference already scripted left");
            continue;
        }
        hit(match (shown, extra != 0) {
            (true, true) => "a script extra without a script",
            (false, true) => "a script extra its bit does not show",
            (true, false) => "the bit with no script extra",
            (false, false) => "no script extra",
        });
        let asked = words(0x0048_26d0)[0][0];
        if form != 0 && slot != 0x00ac_bb70 {
            assert_eq!(asked, form);
            hit("the form of slot 0x1a4");
        } else if base == 0 {
            hit("no form at all");
        } else {
            assert_eq!(asked, base);
            hit(match slot {
                0x00ac_bb70 => "the base form for TESObjectREFR's slot",
                0x008a_e600 => "the base form for an actor's empty word",
                _ => "the base form for a stand-in's empty answer",
            });
        }
        let scriptable = if asked == 0 {
            0
        } else {
            e.mem.u32(asked + ANSWER_CAST)
        };
        if called(0x0041_9ed0) {
            hit("a script set");
        } else if scriptable == 0 {
            hit("a form without a scriptable form");
        } else {
            hit("a scriptable form without a script");
        }
        if called(0x004d_1960) {
            hit(match e.mem.u8(base + 4) {
                0x1b => "a container's inventory",
                0x2a => "an NPC's inventory",
                _ => "a creature's inventory",
            });
        } else if base != 0 {
            hit("no container");
        }
    }
    for name in SCRIPT_BRANCHES {
        assert!(
            reached.contains_key(name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

// ---- The extra data list (`cell_refs::extra_list`) ----------------------------------------------
//
// Its world, from a seed: an `ExtraDataList` whose chain holds none to five extra data, each of a
// type drawn from `EXTRA_KINDS`, all sharing a vtable whose slot 0 (the delete) counts at +0x14;
// the type bitmap as the chain says, cleared, full, or with one type's bit flipped; the thread's
// cache holding another list, this list with its types' first extra data, this list from before
// the dirty count moved, or this list with no entries (a decoy extra data in every other entry);
// the extra data lock free or held once by this thread; JIP's patches off, on, or on with a
// handler at its head site (`0040f9d7`) answering "to the head"; and a loose extra data of a drawn
// type in no chain, its next null or the chain's head. The functions' other arguments are each
// Diff's inputs.

/// The types the chains are drawn from: those `AddExtra` puts at the head (0xc, 0xd, 0xe, 0x15,
/// 0x2b), JIP's keyed data (0x27), every type `RemoveAllDefault` keeps (0x2e, 0x38, 0x4f, 0x52,
/// 0x54, 0x58, 0x65, 0x7b, 0x84), another (0x43), the cache's last entry (0x92), types past its
/// entries (0x93, 0xa0) and past the bitmap (0xa8, 0xff). The first 16 are in the bitmap.
const EXTRA_KINDS: &[u32] = &[
    0x0c, 0x0d, 0x0e, 0x15, 0x27, 0x2b, 0x2e, 0x38, 0x43, 0x4f, 0x52, 0x54, 0x58, 0x65, 0x7b, 0x84,
    0x92, 0x93, 0xa0, 0xa8, 0xff,
];
const EXTRA_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31,
];
/// Where the extra data's delete (slot 0) is registered; it counts at +0x14 of the extra data.
const EXTRA_VT_FN: u32 = 0x00ff_c100;
const EXTRA_DELETES: u32 = 0x14;
/// The extra data lock (its owner, then its count) and `BaseExtraList::iDirty`.
const EXTRA_LOCK: u32 = 0x011c_3920;
const EXTRA_DIRTY: u32 = 0x011c_38e4;
/// The four reference lists' destructors (standing in: each marks +0x14).
const REF_LIST_DROPS: [u32; 4] = [0x0043_4560, 0x0043_4af0, 0x0043_4950, 0x0043_4dc0];

struct ExtraWorld {
    list: u32,
    chain: Vec<u32>,
    loose: u32,
    bitmap: u32,
    cache_state: u32,
    lock_held: bool,
    jip: u32,
}

impl ExtraWorld {
    /// An extra data by index: the chain's (past its end the loose one), 6 null, 7 the loose one.
    fn pick(&self, i: u32) -> u32 {
        match i {
            6 => 0,
            7 => self.loose,
            _ => self.chain.get(i as usize).copied().unwrap_or(self.loose),
        }
    }
}

/// What the list meets: the lock's imports (as the lighting world has them), the extra data's
/// delete, `operator delete` and the reference lists' destructors.
fn extra_stand_ins(e: &mut Engine) {
    extra_stand_ins_but_drops(e);
    for addr in REF_LIST_DROPS {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0] + 0x14, 0xd00d);
            Ret::default()
        });
    }
}

/// [`extra_stand_ins`] but the reference lists' destructors (the extra data family's, which its
/// worlds run as themselves).
fn extra_stand_ins_but_drops(e: &mut Engine) {
    lighting_stand_ins(e);
    e.register(EXTRA_VT_FN, |e, a| {
        let n = e.mem.u32(a[0] + EXTRA_DELETES);
        e.mem.set_u32(a[0] + EXTRA_DELETES, n.wrapping_add(1));
        Ret::default()
    });
    e.register(0x0040_1030, nothing);
}

/// An extra data of `kind` with the world's vtable, a null next and a payload word of its own.
fn extra_data(e: &mut Engine, vt: u32, kind: u32, i: u32) -> u32 {
    let x = e.mem.alloc(0x18);
    for (k, w) in [vt, kind, 0, 0x1000 + i, 0, 0].into_iter().enumerate() {
        e.mem.set_u32(x + 4 * k as u32, w);
    }
    x
}

/// `n` bytes of 0xa5 (what a constructor writes over).
fn junk(e: &mut Engine, n: u32) -> u32 {
    let x = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(x + i, 0xa5);
    }
    x
}

/// JIP's handler at its head site: to the head.
fn jip_head(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(1)
}

fn extra_world(e: &mut Engine, seed: u32) -> ExtraWorld {
    extra_world_with(e, seed, true)
}

/// [`extra_world`], with the reference lists' destructors standing in or (`drops` false) not.
fn extra_world_with(e: &mut Engine, seed: u32, drops: bool) -> ExtraWorld {
    use engine_core::extend::{Owner, SiteSlot};
    e.map(0x011c_3000, 0x1000);
    e.map(CONTROL, 0x1000);
    if drops {
        extra_stand_ins(e);
    } else {
        extra_stand_ins_but_drops(e);
    }
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0xf680);
    // JIP: off, installed, installed with its head site, or off with the site's handler still there.
    let jip = seed % 4;
    e.set_jip_patches(if jip % 3 == 0 { 0 } else { u32::MAX });
    if jip >= 2 {
        e.on_site(SiteSlot::new(Owner::Jip, 0x0040_f9d7), jip_head);
    }
    e.mem.set_u32(EXTRA_DIRTY, 5);
    let lock_held = d.next(3) == 0;
    e.mem
        .set_u32(EXTRA_LOCK, if lock_held { LOCK_THREAD } else { 0 });
    e.mem.set_u32(EXTRA_LOCK + 4, u32::from(lock_held));
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, EXTRA_VT_FN);
    let n = [0, 1, 2, 3, 4, 5, 5, 4][d.next(8) as usize];
    // Every third seed ends its chain with one of the kept types, so each is in some chain.
    const KEPT: [u32; 9] = [0x2e, 0x38, 0x4f, 0x52, 0x54, 0x58, 0x65, 0x7b, 0x84];
    let kinds = EXTRA_KINDS.len() as u32;
    let chain: Vec<u32> = (0..n)
        .map(|i| {
            let kind = if i + 1 == n && seed % 3 == 1 {
                KEPT[(seed / 3 % 9) as usize]
            } else {
                EXTRA_KINDS[d.next(kinds) as usize]
            };
            extra_data(e, vt, kind, i)
        })
        .collect();
    for w in chain.windows(2) {
        e.mem.set_u32(w[0] + 8, w[1]);
    }
    let list = e.mem.alloc(0x20);
    e.mem.set_u32(list, 0x0101_43e8);
    e.mem.set_u32(list + 4, chain.first().copied().unwrap_or(0));
    for &x in &chain {
        let kind = e.mem.u32(x + 4);
        if kind >> 3 < 0x15 {
            let flags = e.mem.u8(list + 8 + (kind >> 3)) | 1 << (kind & 7);
            e.mem.set_u8(list + 8 + (kind >> 3), flags);
        }
    }
    let bitmap = d.next(6);
    match bitmap {
        3 => (0..0x15).for_each(|i| e.mem.set_u8(list + 8 + i, 0)),
        4 => (0..0x15).for_each(|i| e.mem.set_u8(list + 8 + i, 0xff)),
        5 => {
            let kind = EXTRA_KINDS[d.next(16) as usize];
            let flags = e.mem.u8(list + 8 + (kind >> 3)) ^ 1 << (kind & 7);
            e.mem.set_u8(list + 8 + (kind >> 3), flags);
        }
        _ => {}
    }
    let cache = e.tls();
    let decoy = extra_data(e, vt, 0xee, 0xdec0);
    for i in 0..0x94 {
        e.mem.set_u32(cache + 0x10 + 4 * i, decoy);
    }
    // The cache: another list, this list with its entries, this list stale, this list empty, another
    // list stale.
    let cache_state = d.next(5);
    let (cached, dirty) = match cache_state {
        0 => (e.mem.alloc(0x20), 5),
        2 => (list, 4),
        4 => (e.mem.alloc(0x20), 4),
        _ => (list, 5),
    };
    e.mem.set_u32(cache + 8, cached);
    e.mem.set_u32(cache + 0xc, dirty);
    if cache_state == 1 {
        for &x in chain.iter().rev() {
            let kind = e.mem.u32(x + 4);
            if kind < 0x93 {
                e.mem.set_u32(cache + 0x10 + 4 * kind, x);
            }
        }
    } else if cache_state == 3 {
        for i in 0..0x93 {
            e.mem.set_u32(cache + 0x10 + 4 * i, 0);
        }
    }
    let loose = extra_data(e, vt, EXTRA_KINDS[d.next(kinds) as usize], 9);
    if d.next(3) == 0 {
        let head = e.mem.u32(list + 4);
        e.mem.set_u32(loose + 8, head);
    }
    ExtraWorld {
        list,
        chain,
        loose,
        bitmap,
        cache_state,
        lock_held,
        jip,
    }
}

/// The families an extra list function reaches: its own, the dispatch family's lock and type
/// getter, the leaves' next and the C runtime's `memset`.
trait ExtraListCase {
    fn extra_list_case(self) -> Diff;
}

impl ExtraListCase for Diff {
    fn extra_list_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&engine_typed::dispatch::DISPATCH)
            .family(&leaf::LEAVES)
            .family(&engine_typed::crt::CRT)
    }
}

const FLAGS_WORDS: &[u32] = &[0, 1, 2, 3];
/// A type argument read as a byte or a word (0x127: high bits).
const KIND_WORDS: &[u32] = &[0, 0x0c, 0x27, 0x2b, 0x43, 0x92, 0x93, 0xa0, 0xff, 0x127];
/// A type argument of the cache's `int`: in range, its ends, past them, negative.
const CACHE_KINDS: &[u32] = &[0, 0x0c, 0x92, 0x93, 0xff, 0xffff_ffff, 0x8000_0000];

#[test]
fn extra_data_new() {
    Diff::new(entry!(
        0x0040_ec80,
        cell_refs::extra_list::extra_data_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x43, 0xff, 0x143])])
    .setup(|e, case| vec![junk(e, 0x18), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn extra_data_drop() {
    Diff::new(entry!(
        0x0040_ecb0,
        cell_refs::extra_list::extra_data_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .setup(|e, _| vec![junk(e, 0x18)])
    .run()
    .assert_same();
}

#[test]
fn extra_data_set_next() {
    Diff::new(entry!(
        0x0040_3550,
        cell_refs::extra_list::set_next(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .setup(|e, case| vec![junk(e, 0x18), case.word(0)])
    .run()
    .assert_same();
}

/// The constructors of one argument over a block of junk.
trait ExtraConstructor {
    fn on_junk(self) -> Diff;
}

impl ExtraConstructor for Diff {
    fn on_junk(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&engine_typed::crt::CRT)
            .setup(|e, _| vec![junk(e, 0x20)])
    }
}

#[test]
fn extra_north_rotation_new() {
    Diff::new(entry!(
        0x0040_f680,
        cell_refs::extra_list::north_rotation_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_detach_time_new() {
    Diff::new(entry!(
        0x0040_f6b0,
        cell_refs::extra_list::detach_time_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_base_list_new() {
    Diff::new(entry!(
        0x0040_f740,
        cell_refs::extra_list::base_list_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_data_list_new() {
    Diff::new(entry!(
        0x0041_0360,
        cell_refs::extra_list::data_list_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_lock_data_new() {
    Diff::new(entry!(
        0x0041_1b00,
        cell_refs::extra_list::lock_data_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_reflected_refs_new() {
    Diff::new(entry!(
        0x0041_1b40,
        cell_refs::extra_list::reflected_refs_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_reflector_refs_new() {
    Diff::new(entry!(
        0x0041_1be0,
        cell_refs::extra_list::reflector_refs_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_water_light_refs_new() {
    Diff::new(entry!(
        0x0041_1c80,
        cell_refs::extra_list::water_light_refs_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_lit_water_refs_new() {
    Diff::new(entry!(
        0x0041_1d20,
        cell_refs::extra_list::lit_water_refs_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_four_words_new() {
    Diff::new(entry!(
        0x0041_1dc0,
        cell_refs::extra_list::four_words_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_word_16_new() {
    Diff::new(entry!(
        0x0041_1e00,
        cell_refs::extra_list::word_16_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_type_92_new() {
    Diff::new(entry!(
        0x0041_1e40,
        cell_refs::extra_list::type_92_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

#[test]
fn extra_type_92_drop() {
    Diff::new(entry!(
        0x0041_1ea0,
        cell_refs::extra_list::type_92_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_junk()
    .run()
    .assert_same();
}

/// The scalar deleting destructors of an extra data over a block of junk, with the flags 0 to 3.
trait ExtraDeleter {
    fn junk_deleted(self) -> Diff;
}

impl ExtraDeleter for Diff {
    fn junk_deleted(self) -> Diff {
        self.family(&CELL_REFS)
            .goes_by_address(&REF_LIST_DROPS)
            .inputs(&[Input::Of(FLAGS_WORDS)])
            .setup(|e, case| {
                extra_stand_ins(e);
                vec![junk(e, 0x20), case.word(0)]
            })
    }
}

#[test]
fn extra_reflected_refs_delete() {
    Diff::new(entry!(
        0x0041_1bb0,
        cell_refs::extra_list::reflected_refs_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .junk_deleted()
    .run()
    .assert_same();
}

#[test]
fn extra_reflector_refs_delete() {
    Diff::new(entry!(
        0x0041_1c50,
        cell_refs::extra_list::reflector_refs_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .junk_deleted()
    .run()
    .assert_same();
}

#[test]
fn extra_water_light_refs_delete() {
    Diff::new(entry!(
        0x0041_1cf0,
        cell_refs::extra_list::water_light_refs_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .junk_deleted()
    .run()
    .assert_same();
}

#[test]
fn extra_lit_water_refs_delete() {
    Diff::new(entry!(
        0x0041_1d90,
        cell_refs::extra_list::lit_water_refs_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .junk_deleted()
    .run()
    .assert_same();
}

#[test]
fn extra_type_92_delete() {
    Diff::new(entry!(
        0x0041_1e70,
        cell_refs::extra_list::type_92_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .junk_deleted()
    .run()
    .assert_same();
}

/// `ExtraWeaponModFlags`' test: its byte and the mask, each 0, 1, 0x80 or 0xff (the mask's word
/// also 0x100: its byte alone is read).
#[test]
fn extra_weapon_mod_flags_any() {
    Diff::new(entry!(
        0x0041_1e20,
        cell_refs::extra_list::weapon_mod_flags_any(u32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&CELL_REFS)
    .inputs(&[
        Input::Of(&[0, 1, 0x80, 0xff]),
        Input::Of(&[0, 1, 0x80, 0xff, 0x100]),
    ])
    .setup(|e, case| {
        let x = junk(e, 0x18);
        e.mem.set_u8(x + 0xc, case.word(0) as u8);
        vec![x, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `BSExtraData::Compare`: the chain's head (or the loose one) against every extra data of the
/// world and null.
#[test]
fn extra_compare() {
    Diff::new(entry!(
        0x0040_f700,
        cell_refs::extra_list::extra_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2, 3, 4, 6, 7])])
    .setup(|e, case| {
        let w = extra_world(e, case.word(0));
        vec![w.pick(0), w.pick(case.word(1))]
    })
    .run()
    .assert_same();
}

/// A destructor of the world's list with the flags 0 to 3.
trait ListDeleted {
    fn list_deleted(self) -> Diff;
}

impl ListDeleted for Diff {
    fn list_deleted(self) -> Diff {
        self.extra_list_case()
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(FLAGS_WORDS)])
            .setup(|e, case| vec![extra_world(e, case.word(0)).list, case.word(1)])
    }
}

#[test]
fn extra_base_list_delete() {
    Diff::new(entry!(
        0x0040_f780,
        cell_refs::extra_list::base_list_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_deleted()
    .run()
    .assert_same();
}

#[test]
fn extra_data_list_delete() {
    Diff::new(entry!(
        0x0041_0380,
        cell_refs::extra_list::data_list_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_deleted()
    .run()
    .assert_same();
}

/// A function of the world's list alone.
trait OnList {
    fn on_list(self) -> Diff;
}

impl OnList for Diff {
    fn on_list(self) -> Diff {
        self.extra_list_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| vec![extra_world(e, case.word(0)).list])
    }
}

#[test]
fn extra_base_list_drop() {
    Diff::new(entry!(
        0x0040_f7b0,
        cell_refs::extra_list::base_list_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_list()
    .run()
    .assert_same();
}

#[test]
fn extra_data_list_drop() {
    Diff::new(entry!(
        0x0041_03b0,
        cell_refs::extra_list::data_list_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_list()
    .run()
    .assert_same();
}

#[test]
fn extra_clear_last_extra_all() {
    Diff::new(entry!(
        0x0040_f860,
        cell_refs::extra_list::clear_last_extra_all(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_list()
    .run()
    .assert_same();
}

#[test]
fn extra_items_in_list() {
    Diff::new(entry!(
        0x0040_fe20,
        cell_refs::extra_list::items_in_list(u32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .on_list()
    .run()
    .assert_same();
}

#[test]
fn extra_drop_stale_cache() {
    Diff::new(entry!(
        0x0040_f900,
        cell_refs::extra_list::drop_stale_cache()
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[Input::Of(EXTRA_SEEDS)])
    .setup(|e, case| {
        extra_world(e, case.word(0));
        Vec::new()
    })
    .run()
    .assert_same();
}

/// The world's list and a type for the cache's `int` (`CACHE_KINDS`).
trait ListAndCacheKind {
    fn list_and_cache_kind(self) -> Diff;
}

impl ListAndCacheKind for Diff {
    fn list_and_cache_kind(self) -> Diff {
        self.extra_list_case()
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(CACHE_KINDS)])
            .setup(|e, case| vec![extra_world(e, case.word(0)).list, case.word(1)])
    }
}

#[test]
fn extra_clear_last_extra() {
    Diff::new(entry!(
        0x0040_f7d0,
        cell_refs::extra_list::clear_last_extra(u32, i32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_cache_kind()
    .run()
    .assert_same();
}

#[test]
fn extra_cached_extra() {
    Diff::new(entry!(
        0x0040_f9e0,
        cell_refs::extra_list::cached_extra(u32, i32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_cache_kind()
    .run()
    .assert_same();
}

/// The cache's store: the world's list (or none) and each extra data of the world (or none).
#[test]
fn extra_cache_extra() {
    Diff::new(entry!(
        0x0040_fa40,
        cell_refs::extra_list::cache_extra(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[
        Input::Of(EXTRA_SEEDS),
        Input::Of(&[0, 1, 2, 6, 7]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = extra_world(e, case.word(0));
        let list = if case.word(2) == 0 { w.list } else { 0 };
        vec![list, w.pick(case.word(1))]
    })
    .run()
    .assert_same();
}

/// Whether a type goes to the head, under JIP's three states, for each type and a word with high
/// bits.
#[test]
fn extra_added_at_head() {
    Diff::new(entry!(
        0x0040_f980,
        cell_refs::extra_list::added_at_head(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(KIND_WORDS)])
    .setup(|e, case| {
        extra_world(e, case.word(0));
        vec![case.word(1)]
    })
    .run()
    .assert_same();
}

/// The world's list with a flag (`destroy`).
trait ListAndFlag {
    fn list_and_flag(self) -> Diff;
}

impl ListAndFlag for Diff {
    fn list_and_flag(self) -> Diff {
        self.extra_list_case()
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag])
            .setup(|e, case| vec![extra_world(e, case.word(0)).list, case.word(1)])
    }
}

#[test]
fn extra_remove_all() {
    Diff::new(entry!(
        0x0040_fae0,
        cell_refs::extra_list::remove_all(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_flag()
    .run()
    .assert_same();
}

#[test]
fn extra_remove_all_default() {
    Diff::new(entry!(
        0x0040_fcb0,
        cell_refs::extra_list::remove_all_default(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_flag()
    .run()
    .assert_same();
}

/// The world's list and every type of `EXTRA_KINDS`.
trait ListAndKind {
    fn list_and_kind(self) -> Diff;
}

impl ListAndKind for Diff {
    fn list_and_kind(self) -> Diff {
        self.extra_list_case()
            .max_cases(EXTRA_SEEDS.len() * EXTRA_KINDS.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(EXTRA_KINDS)])
            .setup(|e, case| vec![extra_world(e, case.word(0)).list, case.word(1)])
    }
}

#[test]
fn extra_has_extra_type() {
    Diff::new(entry!(
        0x0040_fe80,
        cell_refs::extra_list::has_extra_type(u32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_kind()
    .run()
    .assert_same();
}

#[test]
fn extra_remove_extra_of_type() {
    Diff::new(entry!(
        0x0041_0140,
        cell_refs::extra_list::remove_extra_of_type(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_kind()
    .run()
    .assert_same();
}

#[test]
fn extra_get_prev_extra_data() {
    Diff::new(entry!(
        0x0041_02d0,
        cell_refs::extra_list::get_prev_extra_data(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .list_and_kind()
    .run()
    .assert_same();
}

/// The bit of a type set or cleared: types in the bitmap, its last byte's (0xa7), past it, and a
/// word with high bits.
#[test]
fn extra_set_extra_flag() {
    Diff::new(entry!(
        0x0040_fee0,
        cell_refs::extra_list::set_extra_flag(u32, u8, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[
        Input::Of(EXTRA_SEEDS),
        Input::Of(&[0x0c, 0x27, 0x92, 0xa0, 0xa7, 0xa8, 0xff, 0x127]),
        Input::Flag,
    ])
    .setup(|e, case| {
        vec![
            extra_world(e, case.word(0)).list,
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

/// `AddExtra` of a new extra data of each type into the world's list.
#[test]
fn extra_add_extra() {
    Diff::new(entry!(
        0x0040_ff60,
        cell_refs::extra_list::add_extra(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .max_cases(EXTRA_SEEDS.len() * EXTRA_KINDS.len())
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(EXTRA_KINDS)])
    .setup(|e, case| {
        let w = extra_world(e, case.word(0));
        let vt = e.mem.u32(w.loose);
        let extra = extra_data(e, vt, case.word(1), 0x20);
        vec![w.list, extra]
    })
    .run()
    .assert_same();
}

/// `RemoveExtra` of each extra data of the world (the chain's first five, none, the loose one),
/// deleted or detached.
#[test]
fn extra_remove_extra() {
    Diff::new(entry!(
        0x0041_0020,
        cell_refs::extra_list::remove_extra(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_list_case()
    .inputs(&[
        Input::Of(EXTRA_SEEDS),
        Input::Of(&[0, 1, 2, 3, 4, 6, 7]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = extra_world(e, case.word(0));
        vec![w.list, w.pick(case.word(1)), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The list's worlds reach what its functions branch on, checked on the world itself: an empty
/// chain and one of five, a head type behind another extra data, a type twice in a chain, a kept
/// type before one `RemoveAllDefault` removes and after one, a type past the bitmap in a chain,
/// every bitmap and cache state, the lock free and held, JIP's three states, and a loose extra data
/// whose next is the head.
#[test]
fn the_extra_list_seeds_reach_every_branch() {
    let keeps = |k: u32| {
        matches!(
            k,
            0x2e | 0x38 | 0x4f | 0x52 | 0x54 | 0x58 | 0x65 | 0x7b | 0x84
        )
    };
    let mut reached = std::collections::BTreeSet::<String>::new();
    for &seed in EXTRA_SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let w = extra_world(&mut e, seed);
        let kinds: Vec<u32> = w.chain.iter().map(|&x| e.mem.u32(x + 4)).collect();
        reached.insert(format!("a chain of {}", kinds.len()));
        reached.insert(format!("bitmap {}", w.bitmap.max(2) - 2));
        reached.insert(format!("cache state {}", w.cache_state));
        reached.insert(format!("lock held {}", w.lock_held));
        reached.insert(format!("JIP {}", w.jip));
        if kinds
            .iter()
            .skip(1)
            .any(|k| matches!(k, 0x0c | 0x0d | 0x0e | 0x15 | 0x2b))
        {
            reached.insert("a head type behind another".into());
        }
        if kinds
            .iter()
            .enumerate()
            .any(|(i, k)| kinds[..i].contains(k))
        {
            reached.insert("a type twice".into());
        }
        if kinds.windows(2).any(|p| keeps(p[0]) && !keeps(p[1])) {
            reached.insert("a removal after a kept one".into());
        }
        if kinds.windows(2).any(|p| !keeps(p[0]) && keeps(p[1])) {
            reached.insert("a kept one after a removal".into());
        }
        for &k in kinds.iter().filter(|&&k| keeps(k)) {
            reached.insert(format!("kept type {k:#x} in a chain"));
        }
        if kinds.iter().any(|k| k >> 3 >= 0x15) {
            reached.insert("a type past the bitmap".into());
        }
        if !w.chain.is_empty() && e.mem.u32(w.loose + 8) == w.chain[0] {
            reached.insert("a loose one whose next is the head".into());
        }
    }
    let mut wanted: Vec<String> = (0..=5).map(|n| format!("a chain of {n}")).collect();
    wanted.extend((0..=3).map(|n| format!("bitmap {n}")));
    wanted.extend((0..=4).map(|n| format!("cache state {n}")));
    wanted.extend(["lock held true", "lock held false"].map(String::from));
    wanted.extend((0..=3).map(|n| format!("JIP {n}")));
    wanted.extend(
        [0x2e, 0x38, 0x4f, 0x52, 0x54, 0x58, 0x65, 0x7b, 0x84]
            .map(|k| format!("kept type {k:#x} in a chain")),
    );
    wanted.extend(
        [
            "a head type behind another",
            "a type twice",
            "a removal after a kept one",
            "a kept one after a removal",
            "a type past the bitmap",
            "a loose one whose next is the head",
        ]
        .map(String::from),
    );
    for name in wanted {
        assert!(
            reached.contains(&name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

// ---- The extra data family (`extra_data`) -------------------------------------------------------

use engine_typed::extra_data::{self, EXTRA_DATA};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[0x0040_1170, 0x0040_6d30, 0x0040_6d50];

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0046_ffb0, 0x0047_02f0, 0x0047_0470];

/// What the extra data family does in place where its translation calls: the one-instruction
/// leaves (an extra data's type and next, the next's store, a node's item and next, a handle's word,
/// a buffer's form), the type bitmap's test, `BSExtraData`'s constructor, a sound handle's empty
/// destructor, the navmesh portal record's copy, the audio buoy marker's empty copy, the
/// family's own sound handle, mask, flag, colour and `sincos` bodies, the part 2 range's: a
/// form's id, a package's type and time stamp, a stamp's byte, the save/load singleton's test, an
/// `NiPointer`'s compare and a temporary one made from null with its release; and the part 3
/// range's: a simple list's emptiness and its test for an item, a form's type, a reference's extra
/// list, the store of a payload word, a portal's two rooms, the enable state parent's flag leaves
/// and the constructors of the range's own classes; and the part 5 range's: the byte store and OR
/// at +0xc, the constructors of its own classes, the counted pointer's null constructor, a form's
/// flags word and its bit test, the weapon mod flags' byte, a list at +0x28 of its holder, the
/// compare of two counted pointers, placement `new`, the memory manager's address and a 4-byte
/// `memmove`.
const XD_IN_PLACE: &[u32] = &[
    0x0045_34f0,
    0x004f_1540,
    0x0044_ddc0,
    0x0040_3550,
    0x0068_15c0,
    0x0072_6070,
    0x0055_9450,
    0x007a_f430,
    0x0040_fe80,
    0x0040_ec80,
    0x0048_3710,
    0x0069_a690,
    0x0041_88d0,
    0x0041_8900,
    0x0041_a250,
    0x0041_a1f0,
    0x0041_a220,
    0x0041_8be0,
    0x0041_1e20,
    0x0041_21b0,
    0x0041_69a0,
    0x0041_4430,
    0x0084_e3a0,
    0x0041_ca90,
    0x0047_c850,
    0x0082_2510,
    0x0086_a460,
    0x0063_3c90,
    0x0045_cec0,
    0x0041_d8a0,
    0x0082_56d0,
    0x005f_65d0,
    0x0040_1170,
    0x005d_43c0,
    0x0041_fd00,
    0x0097_07f0,
    0x0041_db30,
    0x0041_db80,
    0x0041_dc00,
    0x0041_dc50,
    0x0041_e750,
    0x0041_faf0,
    0x0041_fcd0,
    0x0041_ff80,
    0x0042_02d0,
    0x0042_0500,
    0x0042_1090,
    0x0042_1280,
    0x0042_0ba0,
    0x0042_22f0,
    0x0042_2420,
    0x0042_26e0,
    0x008c_71b0,
    0x0042_e480,
    0x0042_e680,
    0x0042_e210,
    0x0042_e450,
    0x0042_e650,
    0x0042_eb10,
    0x0042_ec30,
    0x0042_fb00,
    0x0042_fd70,
    0x0042_ce30,
    0x0042_80f0,
    0x0042_4940,
    0x0046_10d0,
    0x004b_0460,
    0x006e_6da0,
    0x0040_1020,
    0x00ec_7230,
    // The objects unit's (an array's element, a form's process, the guards' word compare, a
    // reference's angles) and the empty list's and world location's constructors, which the whole
    // family does in place.
    0x006a_7ad0,
    0x008d_8520,
    0x009a_3830,
    0x0043_0830,
    0x0096_a2d0,
    0x006d_5320,
    // The objects unit's last 86's: `NiPoint3`'s constructor (the distant data's normal) and
    // `REF_DECAL_DATA`'s, which stores nothing (the whole family does it in place).
    0x0041_6870,
    0x0055_a400,
];

/// The families an extra data function reaches (the extra list's with its lock, type getter,
/// leaves and `memset`, and its own), with what it does in place.
trait ExtraDataCase {
    fn extra_data_case(self) -> Diff;
    fn extra_data_case_but(self, own: u32) -> Diff;
}

impl ExtraDataCase for Diff {
    fn extra_data_case(self) -> Diff {
        self.extra_list_case()
            .family(&EXTRA_DATA)
            .ignore_calls(XD_IN_PLACE)
            .goes_by_address(XT_BY_ADDRESS)
    }

    /// For a function the family does in place where others call it: its own address is not ignored.
    fn extra_data_case_but(self, own: u32) -> Diff {
        let others: Vec<u32> = XD_IN_PLACE.iter().copied().filter(|&a| a != own).collect();
        self.extra_list_case()
            .family(&EXTRA_DATA)
            .ignore_calls(&others)
            .goes_by_address(XT_BY_ADDRESS)
    }
}

/// The world's extra data vtable, whether `operator new` fails, and the stand-ins' call count.
const XD_VT: u32 = CONTROL + 0x300;
const XD_NEW_FAILS: u32 = CONTROL + 0x304;
const XD_NOTES: u32 = CONTROL + 0x308;
/// The world vtable's `Compare` (slot 1) and slot 3 (the type 0x92 copy's).
const XD_COMPARE_FN: u32 = 0x00ff_c108;
const XD_SLOT_3_FN: u32 = 0x00ff_c10c;
/// Payload words: small, a signalling NaN, 1.0, all ones, zero, a word with only bit 15 and bit 0.
const XD_WORDS: [u32; 6] = [0x1000, 0x7fa0_0001, 0x3f80_0000, u32::MAX, 0, 0x8001];

/// A stand-in that counts and answers its first word (a constructor's block, a setter's list).
fn noted(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(XD_NOTES);
    e.mem.set_u32(XD_NOTES, n.wrapping_add(1));
    ret(a.first().copied().unwrap_or(0))
}

/// `operator new`'s allocation: a block of junk, or none when the world says so. The size is the
/// last word, whether the caller passes the memory manager (the allocator's own form) or only the
/// size (the one-argument allocation some units call).
fn xd_new(e: &mut Engine, a: &[u32]) -> Ret {
    let size = a.last().copied().unwrap_or(0);
    if e.mem.u32(XD_NEW_FAILS) != 0 {
        return ret(0);
    }
    let block = e.mem.alloc(size.max(0x20));
    for i in 0..size.max(0x20) {
        e.mem.set_u8(block + i, 0xa5);
    }
    ret(block)
}

/// A constructor of an extra data of type `K`: the world's vtable, the type, no next, the words it
/// was handed from +0xc.
fn built<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(XD_VT);
    e.mem.set_u32(a[0], vt);
    e.mem.set_u32(a[0] + 4, K);
    e.mem.set_u32(a[0] + 8, 0);
    for (i, &w) in a.iter().skip(1).take(3).enumerate() {
        e.mem.set_u32(a[0] + 0xc + 4 * i as u32, w);
    }
    ret(a[0])
}

/// `Compare`: whether the two payloads differ in their low bit.
fn xd_compare(e: &mut Engine, a: &[u32]) -> Ret {
    ret((e.mem.u32(a[0] + 0xc) ^ e.mem.u32(a[1] + 0xc)) & 1)
}

/// What the family calls by address in other units: each a stand-in that counts. The `memcpy`
/// wrapper and the byte swap in place (`00401080`), both the C runtime's, run as themselves.
const XD_NOTED: &[u32] = &[
    0x0040_7a90,
    0x0043_7240,
    0x0048_fb50,
    0x0043_8bf0,
    0x0058_9500,
    0x007b_3fa0,
    0x005a_bf60,
    0x005b_5e40,
    0x0043_a160,
    0x0043_a810,
    0x0043_8bb0,
    0x0043_8df0,
    0x0067_c650,
    0x0067_c6f0,
    0x0058_efd0,
    0x0058_f4c0,
    0x0058_9450,
    0x0058_9770,
    0x0068_0890,
    0x0043_6f80,
    0x0043_8f50,
    0x0043_9120,
    0x004a_4d40,
    0x0053_7e90,
    0x0047_0470,
    0x0090_5820,
    XD_SLOT_3_FN,
];

/// The family's stand-ins: `operator new`'s callees, the constructors (each giving its type), the
/// callees of other units, the world vtable's slots.
fn xd_stand_ins(e: &mut Engine) {
    xd_stand_ins_with(e, true);
}

/// [`xd_stand_ins`], with the hash map's iterator step (`006b7f20`) standing in or (`map_step`
/// false) not. A test that names the pathing family leaves the step to it: the family holds it.
fn xd_stand_ins_with(e: &mut Engine, map_step: bool) {
    e.map(CONTROL, 0x1000);
    e.register(0x00aa_3e40, xd_new);
    for &addr in XD_NOTED {
        e.register(addr, noted);
    }
    e.register(XD_COMPARE_FN, xd_compare);
    macro_rules! constructors {
        ($($addr:expr => $kind:expr),* $(,)?) => { $( e.register($addr, built::<$kind>); )* };
    }
    constructors! {
        0x0043_5ec0 => 0x46, 0x0043_61e0 => 0x7d, 0x0043_6300 => 0x8a,
        0x0043_6420 => 0x83, 0x0043_6540 => 0x86, 0x0043_5fa0 => 0x4c,
        0x0043_60c0 => 0x4f,
        0x0043_6660 => 0x87, 0x0040_eda0 => 0x01, 0x0040_ec00 => 0x02, 0x0040_ef00 => 0x04,
        0x0040_ef30 => 0x07, 0x0040_efd0 => 0x81, 0x0040_f070 => 0x08, 0x0040_f110 => 0x59,
        0x0040_f1b0 => 0x8c, 0x0040_f440 => 0x0a,
        0x0043_5920 => 0x39, 0x0040_f370 => 0x03,
    }
    xe_stand_ins(e);
    xp_stand_ins(e);
    xq_stand_ins(e);
    xt_stand_ins(e, map_step);
    xo_shared_stand_ins(e);
}

/// The type descriptors the family casts from (`__RTDynamicCast`, the C runtime's): `BSExtraData`,
/// `TESForm`, `TESObjectREFR` and `01183140`'s class.
const XD_CAST_SOURCES: [u32; 4] = [0x0118_3b2c, 0x0118_3028, 0x0118_41cc, 0x0118_3140];
/// Every type descriptor the family casts from or to.
const XD_CAST_TYPES: [u32; 76] = [
    0x0118_3028,
    0x0118_30cc,
    0x0118_3108,
    0x0118_3140,
    0x0118_3254,
    0x0118_3ad4,
    0x0118_3b2c,
    0x0118_3fb4,
    0x0118_3fd0,
    0x0118_3fec,
    0x0118_4010,
    0x0118_4034,
    0x0118_4058,
    0x0118_4078,
    0x0118_40c4,
    0x0118_40dc,
    0x0118_40fc,
    0x0118_4118,
    0x0118_4134,
    0x0118_4154,
    0x0118_4170,
    0x0118_418c,
    0x0118_41b4,
    0x0118_41cc,
    0x0118_4208,
    0x0118_43e4,
    0x0118_4408,
    0x0118_4430,
    0x0118_4470,
    0x0118_448c,
    0x0118_44b4,
    0x0118_44f8,
    0x0118_4514,
    0x0118_4530,
    0x0118_4550,
    0x0118_4574,
    0x0118_4594,
    0x0118_45b8,
    0x0118_45dc,
    0x0118_45fc,
    0x0118_461c,
    0x0118_4680,
    0x0118_46a0,
    0x0118_46bc,
    0x0118_46d4,
    0x0118_46e8,
    0x0118_4704,
    0x0118_4720,
    0x0118_4738,
    0x0118_4754,
    0x0118_476c,
    0x0118_478c,
    0x0118_47a8,
    0x0118_47c0,
    0x0118_47dc,
    0x0118_47f8,
    0x0118_4810,
    0x0118_482c,
    0x0118_4848,
    0x0118_4864,
    0x0118_48d8,
    0x0118_4920,
    0x0118_493c,
    0x0118_4b10,
    0x0118_4bc0,
    0x0118_4c00,
    0x0118_4c98,
    0x0118_4cd4,
    0x0118_4cf4,
    0x0118_4d7c,
    0x0118_4dcc,
    0x0118_4e1c,
    0x0118_4e84,
    0x0118_4ea4,
    0x0118_4ec4,
    0x0118_4eec,
];
/// The worlds' RTTI records, then the two classes' complete object locators ([`xd_rtti`]) and the
/// vtables that carry them: the world's extra data vtable, the objects' vtable refused, the save and
/// load world's objects' vtable found and refused, the list world's pool's found and refused and
/// its reference's.
const XD_RTTI: u32 = 0x0340_0000;
const XD_CLASSES: u32 = XD_RTTI + 0x2000;
const XD_WORLD_VT: u32 = XD_RTTI + 0x2010;
const XO_VT_REFUSED: u32 = XD_RTTI + 0x2100;
const XS_VTS: [u32; 2] = [XD_RTTI + 0x2600, XD_RTTI + 0x2b00];
const XF_POOL_VTS: [u32; 2] = [XD_RTTI + 0x3010, XD_RTTI + 0x3110];
const XF_REFERENCE_VT: u32 = XD_RTTI + 0x3210;

/// The records of the two classes the worlds' objects are of: one every cast of the family finds
/// at the object itself (as the stand-in cast once answered), one no cast finds. The objects'
/// vtable ([`XO_VT`]) is of the first, its copy [`XO_VT_REFUSED`] of the second.
fn xd_rtti(e: &mut Engine) {
    let mut rtti = Rtti::new(e, XD_RTTI, 0x2000);
    Rtti::name_types(e, &XD_CAST_TYPES);
    // `01184118`'s name would end at the save kind table's word of type 0xff (`01183d30` + 0x3fc,
    // which the loaders read for the worlds' type 0xff): a short one keeps that word 0.
    e.mem.write(
        0x0118_4118 + 8,
        &[b'T', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    );
    let finds: Vec<(u32, u32)> = XD_CAST_TYPES.iter().map(|&ty| (ty, 0)).collect();
    let found = rtti.class(e, &finds, &XD_CAST_SOURCES);
    let refused = rtti.class(e, &[], &[]);
    e.map(XD_CLASSES, 0x2000);
    e.mem.set_u32(XD_CLASSES, found);
    e.mem.set_u32(XD_CLASSES + 4, refused);
    Rtti::give(e, XO_VT, found);
    for slot in (0..0x400).step_by(4) {
        e.mem.set_u32(XO_VT_REFUSED + slot, XO_FN_POINT);
    }
    Rtti::give(e, XO_VT_REFUSED, refused);
}

/// The complete object locator of the class every cast finds (`refused` false) or none does.
fn xd_class(e: &Engine, refused: bool) -> u32 {
    e.mem.u32(XD_CLASSES + 4 * u32::from(refused))
}

/// The world's extra data vtable moved to [`XD_WORLD_VT`], of the class every cast finds (the word
/// before the heap's vtable is another block's): the chain, the loose extra data and the thread
/// cache's decoy take it. Answers it.
fn xd_world_vtable(e: &mut Engine, w: &ExtraWorld) -> u32 {
    xd_rtti(e);
    let heap_vt = e.mem.u32(w.loose);
    for slot in (0..0x10).step_by(4) {
        let word = e.mem.u32(heap_vt + slot);
        e.mem.set_u32(XD_WORLD_VT + slot, word);
    }
    let found = xd_class(e, false);
    Rtti::give(e, XD_WORLD_VT, found);
    let tls = e.tls();
    let decoy = e.mem.u32(tls + 0x10 + 4 * 0x93);
    for &x in w.chain.iter().chain([&w.loose, &decoy]) {
        e.mem.set_u32(x, XD_WORLD_VT);
    }
    XD_WORLD_VT
}

/// The extra list's world (`extra_world`) for the family: page 0 mapped (a failed allocation's
/// null extra data is read and added as the exe does), the read-only floats the getters and the
/// scale setter read, the world vtable (of the class every cast finds: [`xd_world_vtable`]) with
/// its `Compare` and slot 3, the type 0x92 copy's slot 3,
/// `operator new` failing for some seeds, the thread's word at +0x294 in four forms, JIP's patch
/// word in three forms where it is on, and JIP's sites of the family with its head site.
fn xd_world(e: &mut Engine, seed: u32) -> ExtraWorld {
    xd_world_with(e, seed, true)
}

/// [`xd_world`], with the hash map's iterator step standing in or not ([`xd_stand_ins_with`]).
fn xd_world_with(e: &mut Engine, seed: u32, map_step: bool) -> ExtraWorld {
    use engine_core::extend::jip_patches::{FIXES, INSTALLED};
    use engine_core::extend::{Owner, SiteSlot};
    let w = extra_world_with(e, seed, false);
    // JIP on: installed with its fixes, installed alone, or its fixes alone, so a seam gated by
    // the other bit shows.
    if w.jip % 3 != 0 {
        e.set_jip_patches([u32::MAX, INSTALLED, FIXES][(seed / 4 % 3) as usize]);
    }
    e.map(0, 0x1000);
    e.map(0x0101_2000, 0x3000);
    e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_u32(0x0101_4458 + 0xc, XD_SLOT_3_FN);
    let vt = xd_world_vtable(e, &w);
    e.mem.set_u32(vt + 4, XD_COMPARE_FN);
    e.mem.set_u32(vt + 0xc, XD_SLOT_3_FN);
    e.mem.set_u32(XD_VT, vt);
    // A null extra data (a failed allocation's, which the exe adds and calls through as it is)
    // reads the world's vtable from page 0, so its calls reach the stand-ins on both sides.
    e.mem.set_u32(0, vt);
    // The pages the world's own payload words (0x1000 and up) and the cache's decoy's (0xeec0) point
    // into: zeros, so the part 3 functions that follow a payload (a room's data, a portal's words)
    // read and write there as the exe would.
    e.map(0x1000, 0x1000);
    e.map(0xe000, 0x1000);
    // The game loader's global `RemoveNonPersistentCellData` reads (its flag test ignores it).
    e.map(0x011d_d000, 0x1000);
    // The save/load singleton's global, which the reference pointer setter's translation reads.
    e.map(0x011d_e000, 0x1000);
    // The leveled creature modifiers' table of float settings (`01184ab0`, read for a modifier of
    // -1 to 3): each a setting of its own (their value stands in).
    e.map(0x0118_4000, 0x1000);
    for i in 0..8 {
        e.mem.set_u32(0x0118_4aa0 + 4 * i, 0x0118_4f00 + 0x10 * i);
    }
    let mut d = Draw(seed.wrapping_mul(0x2545_f491) ^ 0x0041_8200);
    e.mem.set_u32(XD_NEW_FAILS, u32::from(d.next(6) == 0));
    let tls = e.tls();
    e.mem.set_u32(
        tls + 0x294,
        [0, 4, 0xffff_fffb, u32::MAX][d.next(4) as usize],
    );
    xd_stand_ins_with(e, map_step);
    if w.jip >= 2 {
        e.on_site(SiteSlot::new(Owner::Jip, 0x0041_1978), jip_copy_site);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0041_2675), jip_hotkey_site);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0041_271e), jip_owner_site);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0041_c833), jip_persists_site);
    }
    w
}

/// Where JIP's handlers at the family's three sites note each asking: a count, then rows of the
/// site and the four words it was handed (zeros past them), so the Diff compares the words JIP's
/// real handler reads (the copy's list, extra data, caller and the caller's flag).
const XD_SITE_LOG: u32 = CONTROL + 0x320;
const XD_SITE_ROWS: u32 = 6;

fn xd_site_note(e: &mut Engine, site: u32, a: &[u32]) {
    let n = e.mem.u32(XD_SITE_LOG);
    e.mem.set_u32(XD_SITE_LOG, n.wrapping_add(1));
    if n < XD_SITE_ROWS {
        let row = XD_SITE_LOG + 4 + n * 20;
        e.mem.set_u32(row, site);
        for i in 0..4u32 {
            let word = a.get(i as usize).copied().unwrap_or(0);
            e.mem.set_u32(row + 4 + 4 * i, word);
        }
    }
}

/// The rows [`xd_site_note`] wrote: the site and its four words.
fn xd_site_rows(e: &Engine) -> Vec<[u32; 5]> {
    (0..e.mem.u32(XD_SITE_LOG).min(XD_SITE_ROWS))
        .map(|n| {
            let row = XD_SITE_LOG + 4 + n * 20;
            std::array::from_fn(|i| e.mem.u32(row + 4 * i as u32))
        })
        .collect()
}

/// JIP's copy of its keyed data (`0x411978`): noted, done.
fn jip_copy_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_1978, a);
    Some(1)
}

/// JIP's hotkey copy (`0x412675`): noted, done.
fn jip_hotkey_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_2675, a);
    Some(1)
}

/// JIP's owner test (`0x41271E`): noted, an owner is no difference.
fn jip_owner_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_271e, a);
    Some(1)
}

/// JIP's persistence test of the reference pointer setter (`0x41C833`): noted, the reference's
/// bit 2.
fn jip_persists_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_c833, a);
    Some(a[0] >> 2 & 1)
}

/// Where `place_kind` put the extra data: nowhere, at the head, at the tail, or only its bit set.
fn xd_place(seed: u32, kind: u32) -> u32 {
    Draw(seed.wrapping_mul(0x9e37_79b9) ^ kind.wrapping_mul(0x85eb_ca6b)).next(4)
}

/// An extra data of `kind` in the world's list for some seeds ([`xd_place`]), its payload words
/// from [`XD_WORDS`]. Answers it (0 when it is not in the chain).
fn place_kind(e: &mut Engine, w: &ExtraWorld, seed: u32, kind: u32) -> u32 {
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ kind.wrapping_mul(0x85eb_ca6b));
    let place = d.next(4);
    if place == 0 {
        return 0;
    }
    if kind >> 3 < 0x15 {
        let flags = e.mem.u8(w.list + 8 + (kind >> 3)) | (1 << (kind & 7));
        e.mem.set_u8(w.list + 8 + (kind >> 3), flags);
    }
    if place == 3 {
        return 0;
    }
    let x = e.mem.alloc(0x40);
    let vt = e.mem.u32(XD_VT);
    for (k, word) in [vt, kind, 0].into_iter().enumerate() {
        e.mem.set_u32(x + 4 * k as u32, word);
    }
    for offset in [0xc, 0x10, 0x14] {
        let word = XD_WORDS[d.next(6) as usize];
        e.mem.set_u32(x + offset, word);
    }
    let head = e.mem.u32(w.list + 4);
    if place == 1 || head == 0 {
        e.mem.set_u32(x + 8, head);
        e.mem.set_u32(w.list + 4, x);
    } else {
        let mut last = head;
        while e.mem.u32(last + 8) != 0 {
            last = e.mem.u32(last + 8);
        }
        e.mem.set_u32(last + 8, x);
    }
    x
}

/// A block of `n` bytes, each different (`salt` and its index), so a copy shows.
fn xd_block(e: &mut Engine, n: u32, salt: u32) -> u32 {
    let x = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(x + i, (i.wrapping_mul(7) ^ salt) as u8);
    }
    x
}

/// A sound handle: 0 one with a sound, 1 an empty one with its other fields set, 2 one whose id is
/// 0, 3 none (a null pointer).
fn xd_handle(e: &mut Engine, which: u32) -> u32 {
    if which == 3 {
        return 0;
    }
    let h = xd_block(e, 0x10, which);
    e.mem.set_u32(h, [7, u32::MAX, 0][which as usize]);
    e.mem.set_u32(h + 8, which + 1);
    h
}

/// An extra data a copy reads (0x40 bytes): its payload a node (item, next) of a list whose items
/// are records (a word and a byte; the node's +8 a second node and +0x10 a byte, as a room's data
/// has them), a handle at +0x10, words at +0x14 to +0x1c, a node of its own at +0x20.
fn xd_source(e: &mut Engine, d: &mut Draw, kind: u32) -> u32 {
    let vt = e.mem.u32(XD_VT);
    let record = xd_block(e, 0x10, kind);
    e.mem.set_u32(record, XD_WORDS[d.next(6) as usize]);
    let tail = xd_block(e, 0x40, kind ^ 1);
    e.mem.set_u32(tail, [record, 0][d.next(2) as usize]);
    e.mem.set_u32(tail + 4, 0);
    let node = xd_block(e, 0x40, kind ^ 2);
    e.mem.set_u32(node, [record, 0, record][d.next(3) as usize]);
    e.mem.set_u32(node + 4, [tail, 0][d.next(2) as usize]);
    e.mem.set_u32(node + 8, [record, 0][d.next(2) as usize]);
    e.mem.set_u32(node + 0xc, 0);
    let x = xd_block(e, 0x40, kind ^ 3);
    let payload = if d.next(6) == 0 { 0 } else { node };
    for (k, word) in [vt, kind, 0, payload, record].into_iter().enumerate() {
        e.mem.set_u32(x + 4 * k as u32, word);
    }
    for offset in [0x14, 0x18, 0x1c] {
        let word = XD_WORDS[d.next(6) as usize];
        e.mem.set_u32(x + offset, word);
    }
    e.mem.set_u32(x + 0x20, [record, 0][d.next(2) as usize]);
    e.mem.set_u32(x + 0x24, 0);
    // The objects unit's list classes hold a list of their own at +0xc, which their copies and
    // destructors walk: the activate reference's and the reflect lists' 8-byte entries, the decals'
    // 0x1c-byte ones, the water lists' references (drawn apart, so the other types' draws stay).
    let size = match kind {
        0x53 | 0x65 | 0x66 => 8,
        0x57 => 0x1c,
        0x84 | 0x85 => 0,
        _ => return x,
    };
    let mut own = Draw(x ^ kind);
    let n = own.next(4);
    let items = xr_items(e, &mut own, n, size);
    let [item, next] = xp_nodes(e, &items);
    e.mem.set_u32(x + 0xc, item);
    e.mem.set_u32(x + 0x10, next);
    if kind == 0x53 {
        xr_text(e, x, own.next(3));
    }
    x
}

/// The types a copy's source list is drawn from: every list copy's copied types, a script, a
/// count, types a copy leaves out (0x01, 0x02, 0x04, 0x15, 0x58), JIP's keyed data, a hotkey and a
/// few with arms of their own.
const XD_SOURCE_KINDS: &[u32] = &[
    0x01, 0x02, 0x04, 0x0d, 0x15, 0x16, 0x17, 0x1c, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
    0x2b, 0x2f, 0x30, 0x3f, 0x47, 0x4a, 0x58, 0x65, 0x8d, 0x92,
];

/// A list of 0 to 6 extra data drawn from `kinds` ([`xd_source`] each), its bitmap as its chain.
fn xd_list(e: &mut Engine, seed: u32, kinds: &[u32]) -> u32 {
    let mut d = Draw(seed.wrapping_mul(0x5851_f42d) ^ 0x0041_1ec0);
    let n = [0, 1, 2, 3, 4, 6][d.next(6) as usize];
    let list = e.mem.alloc(0x20);
    e.mem.set_u32(list, 0x0101_43e8);
    let mut last = 0;
    for _ in 0..n {
        let kind = kinds[d.next(kinds.len() as u32) as usize];
        let x = xd_source(e, &mut d, kind);
        if last == 0 {
            e.mem.set_u32(list + 4, x);
        } else {
            e.mem.set_u32(last + 8, x);
        }
        last = x;
        if kind >> 3 < 0x15 {
            let flags = e.mem.u8(list + 8 + (kind >> 3)) | (1 << (kind & 7));
            e.mem.set_u8(list + 8 + (kind >> 3), flags);
        }
    }
    list
}

/// A list copy's source as the copy Diffs make it: [`xd_list`]'s, with a time-left extra data
/// (type 0x27, JIP's keyed copy) at its head in the seeds with JIP's handler at its sites, so its
/// copy site is asked from both list copies, with both flags.
fn xd_copy_source(e: &mut Engine, seed: u32) -> u32 {
    let list = xd_list(e, seed, XD_SOURCE_KINDS);
    if seed % 4 == 2 {
        let mut d = Draw(seed ^ 0x0041_1978);
        let x = xd_source(e, &mut d, 0x27);
        e.mem.set_u32(x + 8, e.mem.u32(list + 4));
        e.mem.set_u32(list + 4, x);
        let flags = e.mem.u8(list + 8 + 4) | 0x80;
        e.mem.set_u8(list + 8 + 4, flags);
    }
    list
}

/// Another list to compare the world's with: empty, the same types with the same payloads (each
/// `Compare`s equal), the same less its last, or one of the copies' types; but for the same list,
/// an owner (type 0x21) at its head in the seeds [`xd_owner_first`] picks, so the container compare
/// walks one (and JIP's owner site) under each JIP state.
fn xd_other(e: &mut Engine, w: &ExtraWorld, seed: u32) -> u32 {
    let list = xd_other_list(e, w, seed);
    if xd_owner_first(seed) {
        let vt = e.mem.u32(XD_VT);
        let owner = extra_data(e, vt, 0x21, 0x21);
        e.mem.set_u32(owner + 8, e.mem.u32(list + 4));
        e.mem.set_u32(list + 4, owner);
        let flags = e.mem.u8(list + 8 + 4) | 2;
        e.mem.set_u8(list + 8 + 4, flags);
    }
    list
}

/// Whether [`xd_other`] puts an owner first: half the seeds (each JIP state among them), not with
/// the same list.
fn xd_owner_first(seed: u32) -> bool {
    (seed / 4) % 2 == 0 && Draw(seed ^ 0x0041_27e0).next(4) != 1
}

/// [`xd_other`]'s list before the owner.
fn xd_other_list(e: &mut Engine, w: &ExtraWorld, seed: u32) -> u32 {
    let form = Draw(seed ^ 0x0041_27e0).next(4);
    if form == 3 {
        return xd_list(e, seed, XD_SOURCE_KINDS);
    }
    let list = e.mem.alloc(0x20);
    e.mem.set_u32(list, 0x0101_43e8);
    let keep = match form {
        0 => 0,
        1 => w.chain.len(),
        _ => w.chain.len().saturating_sub(1),
    };
    let vt = e.mem.u32(XD_VT);
    let mut last = 0;
    for &x in &w.chain[..keep] {
        let kind = e.mem.u32(x + 4);
        let copy = extra_data(e, vt, kind, 0);
        e.mem.set_u32(copy + 0xc, e.mem.u32(x + 0xc));
        if last == 0 {
            e.mem.set_u32(list + 4, copy);
        } else {
            e.mem.set_u32(last + 8, copy);
        }
        last = copy;
        if kind >> 3 < 0x15 {
            let flags = e.mem.u8(list + 8 + (kind >> 3)) | (1 << (kind & 7));
            e.mem.set_u8(list + 8 + (kind >> 3), flags);
        }
    }
    list
}

/// The getters of one type: the world's list, with an extra data of `kind` placed or not.
trait XdGetter {
    fn xd_getter(self, kind: u32) -> Diff;
    fn xd_sound_getter(self, kind: u32) -> Diff;
    fn xd_setter(self, kind: u32, values: &'static [u32]) -> Diff;
    fn xd_reference_setter(self, kind: u32) -> Diff;
    fn xd_sound_setter(self, kind: u32) -> Diff;
}

impl XdGetter for Diff {
    fn xd_getter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list]
            })
    }

    fn xd_sound_getter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list, junk(e, 0x10)]
            })
    }

    fn xd_setter(self, kind: u32, values: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * values.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(values)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list, case.word(1)]
            })
    }

    /// A setter of a reference: none, or a reference of `0xa5` bytes whose persistence
    /// ([`give_persistence`]) is each of the eight the pick draws.
    fn xd_reference_setter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XD_REFERENCE_PICKS.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XD_REFERENCE_PICKS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                persistence_stand_ins(e);
                let reference = match case.word(1) {
                    0 => 0,
                    pick => {
                        let r = junk(e, 0x80);
                        give_persistence(e, r, pick - 1);
                        r
                    }
                };
                vec![w.list, reference]
            })
    }

    fn xd_sound_setter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 4)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list, xd_handle(e, case.word(1))]
            })
    }
}

/// The family's other test shapes: a block of different bytes, two of them, a scalar deleting
/// destructor with each flag, and a pair of sound handles in the world.
trait XdShapes {
    fn xd_on_pattern(self, n: u32, own: u32) -> Diff;
    fn xd_copies(self, own: u32) -> Diff;
    fn xd_data_delete(self) -> Diff;
    fn xd_sound_compare(self, own: u32) -> Diff;
}

impl XdShapes for Diff {
    fn xd_on_pattern(self, n: u32, own: u32) -> Diff {
        self.extra_data_case_but(own).setup(move |e, _| {
            xd_stand_ins(e);
            vec![xd_block(e, n, 0x5a)]
        })
    }

    fn xd_copies(self, own: u32) -> Diff {
        self.extra_data_case_but(own)
            .setup(|e, _| vec![xd_block(e, 0x110, 0x11), xd_block(e, 0x110, 0x22)])
    }

    fn xd_data_delete(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                xd_stand_ins(e);
                e.register(0x0040_1030, nothing);
                vec![junk(e, 0x10), case.word(1)]
            })
    }

    fn xd_sound_compare(self, own: u32) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(4 * 16)
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2, 3]),
            ])
            .setup(|e, case| {
                xd_world(e, case.word(0));
                vec![xd_handle(e, case.word(1)), xd_handle(e, case.word(2))]
            })
    }
}

/// Words a setter is given: none, one, all ones, a pointer-like word, the sign bit.
const XD_VALUES: &[u32] = &[0, 1, u32::MAX, 0x1234_5678, 0x8000_0000];
/// A reference a setter is given: none, then one for each of [`give_persistence`]'s eight states.
const XD_REFERENCE_PICKS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];
/// Floats a setter is given: 1.0, 0.0, a signalling NaN, -1.0, the quiet NaN, the float after 1.0,
/// -0.0 (equal to 0.0 for the exe's compare, not by its bits).
const XD_FLOATS: &[u32] = &[
    0x3f80_0000,
    0,
    0x7fa0_0001,
    0xbf80_0000,
    0x7fc0_0000,
    0x3f80_0001,
    0x8000_0000,
];

#[test]
fn xd_anim_save() {
    Diff::new(entry!(0x0041_8200, extra_data::access::anim_save(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2d)
        .run()
        .assert_same();
}

#[test]
fn xd_animation() {
    Diff::new(entry!(0x0041_8220, extra_data::access::animation(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x10)
        .run()
        .assert_same();
}

#[test]
fn xd_light() {
    Diff::new(entry!(0x0041_8250, extra_data::access::light(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x29)
        .run()
        .assert_same();
}

#[test]
fn xd_spell_effect_light() {
    Diff::new(entry!(0x0041_8280, extra_data::access::spell_effect_light(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x40)
        .run()
        .assert_same();
}

#[test]
fn xd_lock_data() {
    Diff::new(entry!(0x0041_82b0, extra_data::access::lock_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2a)
        .run()
        .assert_same();
}

#[test]
fn xd_radio_data() {
    Diff::new(entry!(0x0041_82e0, extra_data::access::radio_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x68)
        .run()
        .assert_same();
}

#[test]
fn xd_teleport() {
    Diff::new(entry!(0x0041_8460, extra_data::access::teleport(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2b)
        .run()
        .assert_same();
}

#[test]
fn xd_map_marker() {
    Diff::new(entry!(0x0041_8490, extra_data::access::map_marker(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2c)
        .run()
        .assert_same();
}

#[test]
fn xd_audio_marker() {
    Diff::new(entry!(0x0041_84c0, extra_data::access::audio_marker(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x90)
        .run()
        .assert_same();
}

#[test]
fn xd_audio_buoy_marker() {
    Diff::new(entry!(0x0041_84f0, extra_data::access::audio_buoy_marker(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x91)
        .run()
        .assert_same();
}

#[test]
fn xd_container_changes() {
    Diff::new(entry!(0x0041_8520, extra_data::access::container_changes(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x15)
        .run()
        .assert_same();
}

#[test]
fn xd_original_reference() {
    Diff::new(entry!(0x0041_8630, extra_data::access::original_reference(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x20)
        .run()
        .assert_same();
}

#[test]
fn xd_ownership() {
    Diff::new(entry!(0x0041_8660, extra_data::access::ownership(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x21)
        .run()
        .assert_same();
}

#[test]
fn xd_global() {
    Diff::new(entry!(0x0041_8690, extra_data::access::global(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x22)
        .run()
        .assert_same();
}

#[test]
fn xd_rank() {
    Diff::new(entry!(0x0041_86c0, extra_data::access::rank(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x23)
        .run()
        .assert_same();
}

#[test]
fn xd_health() {
    Diff::new(entry!(0x0041_86f0, extra_data::access::health(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x25)
        .run()
        .assert_same();
}

#[test]
fn xd_leveled_item() {
    Diff::new(entry!(0x0041_8720, extra_data::access::leveled_item(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2f)
        .run()
        .assert_same();
}

#[test]
fn xd_has_leveled_item() {
    Diff::new(entry!(0x0041_8750, extra_data::access::has_leveled_item(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2f)
        .run()
        .assert_same();
}

#[test]
fn xd_count() {
    Diff::new(entry!(0x0041_8770, extra_data::access::count(u32) -> u16))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x24)
        .run()
        .assert_same();
}

#[test]
fn xd_charge() {
    Diff::new(entry!(0x0041_87a0, extra_data::access::charge(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x28)
        .run()
        .assert_same();
}

#[test]
fn xd_poison() {
    Diff::new(entry!(0x0041_87d0, extra_data::access::poison(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3f)
        .run()
        .assert_same();
}

#[test]
fn xd_script() {
    Diff::new(entry!(0x0041_8800, extra_data::access::script(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0d)
        .run()
        .assert_same();
}

#[test]
fn xd_script_locals() {
    Diff::new(entry!(0x0041_8830, extra_data::access::script_locals(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0d)
        .run()
        .assert_same();
}

#[test]
fn xd_scale() {
    Diff::new(entry!(0x0041_8860, extra_data::access::scale(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x30)
        .run()
        .assert_same();
}

#[test]
fn xd_is_ghost() {
    Diff::new(entry!(0x0041_8a80, extra_data::access::is_ghost(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x1f)
        .run()
        .assert_same();
}

#[test]
fn xd_seed() {
    Diff::new(entry!(0x0041_8b40, extra_data::access::seed(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x31)
        .run()
        .assert_same();
}

#[test]
fn xd_package_start_location() {
    Diff::new(entry!(0x0041_8b70, extra_data::access::package_start_location(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x18)
        .run()
        .assert_same();
}

#[test]
fn xd_has_weapon_mods() {
    Diff::new(entry!(0x0041_8ba0, extra_data::access::has_weapon_mods(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x8d)
        .run()
        .assert_same();
}

#[test]
fn xd_action() {
    Diff::new(entry!(0x0041_95b0, extra_data::access::action(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0e)
        .run()
        .assert_same();
}

#[test]
fn xd_remove_original_reference() {
    Diff::new(entry!(
        0x0041_8600,
        extra_data::access::remove_original_reference(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x20)
    .run()
    .assert_same();
}

#[test]
fn xd_sound() {
    Diff::new(entry!(0x0041_8890, extra_data::access::sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x4f)
        .run()
        .assert_same();
}

#[test]
fn xd_creature_awake_sound() {
    Diff::new(entry!(0x0041_8940, extra_data::access::creature_awake_sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x7d)
        .run()
        .assert_same();
}

#[test]
fn xd_creature_movement_sound() {
    Diff::new(entry!(0x0041_8980, extra_data::access::creature_movement_sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x8a)
        .run()
        .assert_same();
}

#[test]
fn xd_weapon_idle_sound() {
    Diff::new(entry!(0x0041_89c0, extra_data::access::weapon_idle_sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x83)
        .run()
        .assert_same();
}

#[test]
fn xd_weapon_attack_sound() {
    Diff::new(entry!(0x0041_8a00, extra_data::access::weapon_attack_sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x86)
        .run()
        .assert_same();
}

#[test]
fn xd_activate_loop_sound() {
    Diff::new(entry!(0x0041_8a40, extra_data::access::activate_loop_sound(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x87)
        .run()
        .assert_same();
}

#[test]
fn xd_set_original_reference() {
    Diff::new(entry!(
        0x0041_8550,
        extra_data::access::set_original_reference(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x20, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_anim_ptr() {
    Diff::new(entry!(0x0041_8c40, extra_data::access::set_anim_ptr(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x10, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_starting_position() {
    Diff::new(entry!(0x0041_8d50, extra_data::access::starting_position(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case()
        .max_cases(EXTRA_SEEDS.len() * 2)
        .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            // The reference a new starting position is built from: an object whose slot 0x1f4
            // answers its position (the constructor, `00430780`, runs as itself).
            let w = xd_world(e, case.word(0));
            place_kind(e, &w, case.word(0), 0x0f);
            vec![w.list, xo_object(e, 0x40, 0x0f + case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn xd_set_lock_ptr() {
    Diff::new(entry!(0x0041_9050, extra_data::access::set_lock_ptr(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x2a, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_set_teleport() {
    Diff::new(entry!(0x0041_9120, extra_data::access::set_teleport(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x2b, XD_VALUES)
        .setup(|e, case| {
            let w = xd_world(e, case.word(0));
            let extra = place_kind(e, &w, case.word(0), 0x2b);
            // The old data's destructor writes to it.
            if extra != 0 && e.mem.u32(extra + 0xc) != 0 {
                let data = junk(e, 0x10);
                e.mem.set_u32(extra + 0xc, data);
            }
            vec![w.list, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn xd_set_map_marker() {
    Diff::new(entry!(0x0041_9250, extra_data::access::set_map_marker(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x2c, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_set_audio_marker() {
    Diff::new(entry!(0x0041_9380, extra_data::access::set_audio_marker(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x90, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_set_audio_buoy_marker() {
    Diff::new(entry!(0x0041_94b0, extra_data::access::set_audio_buoy_marker(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x91, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_set_container_changes() {
    Diff::new(entry!(
        0x0041_9650,
        extra_data::access::set_container_changes(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x15, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_ownership() {
    Diff::new(entry!(
        0x0041_9700,
        extra_data::access::set_ownership(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x21, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_global() {
    Diff::new(entry!(
        0x0041_97d0,
        extra_data::access::set_global(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x22, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_rank() {
    Diff::new(entry!(0x0041_98a0, extra_data::access::set_rank(u32, i32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x23, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xd_set_health() {
    Diff::new(entry!(
        0x0041_9970,
        extra_data::access::set_health(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x25, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xd_set_uses() {
    Diff::new(entry!(0x0041_9a20, extra_data::access::set_uses(u32, u8)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x26, &[0, 1, 0xff, 0x100, 0x1ff])
        .run()
        .assert_same();
}

#[test]
fn xd_set_count() {
    Diff::new(entry!(0x0041_9ad0, extra_data::access::set_count(u32, u16)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x24, &[0, 1, 2, 0x7fff, 0x8000, 0xffff, 0x1_0001])
        .run()
        .assert_same();
}

#[test]
fn xd_set_time_left() {
    Diff::new(entry!(
        0x0041_9bb0,
        extra_data::access::set_time_left(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x27, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xd_set_charge() {
    Diff::new(entry!(
        0x0041_9c60,
        extra_data::access::set_charge(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x28, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xd_set_poison() {
    Diff::new(entry!(
        0x0041_9d10,
        extra_data::access::set_poison(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3f, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_item_dropper() {
    Diff::new(entry!(
        0x0041_9dc0,
        extra_data::access::set_item_dropper(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_reference_setter(0x46)
    .run()
    .assert_same();
}

#[test]
fn xd_set_script() {
    Diff::new(entry!(
        0x0041_9ed0,
        extra_data::access::set_script(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0d, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_script_locals() {
    Diff::new(entry!(
        0x0041_9f80,
        extra_data::access::set_script_locals(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0d, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xd_set_scale() {
    Diff::new(entry!(0x0041_9fb0, extra_data::access::set_scale(u32, f32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x30, XD_FLOATS)
        .run()
        .assert_same();
}

#[test]
fn xd_worn() {
    Diff::new(entry!(0x0041_8ab0, extra_data::access::worn(u32, bool) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x16, &[0, 1, 0x100])
        .run()
        .assert_same();
}

#[test]
fn xd_weapon_mod_slot_active() {
    Diff::new(entry!(0x0041_8c00, extra_data::access::weapon_mod_slot_active(u32, u8) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x8d, &[0, 1, 2, 4, 7, 0x100])
        .run()
        .assert_same();
}

/// `GetWorn` with the left-hand type placed instead.
#[test]
fn xd_worn_left() {
    Diff::new(entry!(0x0041_8ab0, extra_data::access::worn(u32, bool) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x17, &[0, 1])
        .run()
        .assert_same();
}

#[test]
fn xd_set_creature_awake_sound() {
    Diff::new(entry!(
        0x0041_a090,
        extra_data::access::set_creature_awake_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x7d)
    .run()
    .assert_same();
}

#[test]
fn xd_set_creature_movement_sound() {
    Diff::new(entry!(
        0x0041_a280,
        extra_data::access::set_creature_movement_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x8a)
    .run()
    .assert_same();
}

#[test]
fn xd_set_weapon_idle_sound() {
    Diff::new(entry!(
        0x0041_a3e0,
        extra_data::access::set_weapon_idle_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x83)
    .run()
    .assert_same();
}

#[test]
fn xd_set_weapon_attack_sound() {
    Diff::new(entry!(
        0x0041_a540,
        extra_data::access::set_weapon_attack_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x86)
    .run()
    .assert_same();
}

/// `set_radio_data`: no record (the type removed), or a record copied into the one there or a new
/// one.
#[test]
fn xd_set_radio_data() {
    Diff::new(entry!(
        0x0041_8310,
        extra_data::access::set_radio_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .max_cases(EXTRA_SEEDS.len() * 2)
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = xd_world(e, case.word(0));
        place_kind(e, &w, case.word(0), 0x68);
        let data = if case.word(1) == 0 {
            0
        } else {
            xd_block(e, 0x10, 0x68)
        };
        vec![w.list, data]
    })
    .run()
    .assert_same();
}

/// The constructors and the small bodies of one block of junk.
trait XdOnBlock {
    fn xd_on_block(self, n: u32, own: u32) -> Diff;
}

impl XdOnBlock for Diff {
    fn xd_on_block(self, n: u32, own: u32) -> Diff {
        self.extra_data_case_but(own).setup(move |e, _| {
            xd_stand_ins(e);
            vec![junk(e, n)]
        })
    }
}

#[test]
fn xd_radio_extra_new() {
    Diff::new(entry!(0x0041_83e0, extra_data::access::radio_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x20, 0x0041_83e0)
        .run()
        .assert_same();
}

#[test]
fn xd_sound_handle_new() {
    Diff::new(entry!(0x0041_88d0, extra_data::access::sound_handle_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_88d0)
        .run()
        .assert_same();
}

#[test]
fn xd_sound_handle_init() {
    Diff::new(entry!(0x0041_a250, extra_data::access::sound_handle_init(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_a250)
        .run()
        .assert_same();
}

#[test]
fn xd_empty_node_new() {
    Diff::new(entry!(0x0041_4010, extra_data::records::empty_node_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_4010)
        .run()
        .assert_same();
}

#[test]
fn xd_portal_ref_new() {
    Diff::new(entry!(0x0041_43c0, extra_data::records::portal_ref_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_43c0)
        .run()
        .assert_same();
}

#[test]
fn xd_primitive_new() {
    Diff::new(entry!(0x0041_43f0, extra_data::records::primitive_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x20, 0x0041_43f0)
        .run()
        .assert_same();
}

#[test]
fn xd_plane_new() {
    Diff::new(entry!(0x0041_4470, extra_data::records::plane_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x30, 0x0041_4470)
        .run()
        .assert_same();
}

#[test]
fn xd_portal_record_new() {
    Diff::new(entry!(0x0041_6ab0, extra_data::records::portal_record_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_6ab0)
        .run()
        .assert_same();
}

#[test]
fn xd_radio_data_new() {
    Diff::new(entry!(0x0041_6b40, extra_data::records::radio_data_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x10, 0x0041_6b40)
        .run()
        .assert_same();
}

#[test]
fn xd_room_links_new() {
    Diff::new(entry!(0x0041_6b80, extra_data::records::room_links_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x14, 0x0041_6b80)
        .run()
        .assert_same();
}

#[test]
fn xd_swap_decal() {
    Diff::new(entry!(0x0041_4030, extra_data::records::swap_decal(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x1c, 0x0041_4030)
        .run()
        .assert_same();
}

#[test]
fn xd_swap_plane() {
    Diff::new(entry!(0x0041_40f0, extra_data::records::swap_plane(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x24, 0x0041_40f0)
        .run()
        .assert_same();
}

#[test]
fn xd_swap_word_short() {
    Diff::new(entry!(
        0x0041_41e0,
        extra_data::records::swap_word_short(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x8, 0x0041_41e0)
    .run()
    .assert_same();
}

#[test]
fn xd_swap_four_words() {
    Diff::new(entry!(
        0x0041_4220,
        extra_data::records::swap_four_words(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x10, 0x0041_4220)
    .run()
    .assert_same();
}

#[test]
fn xd_swap_primitive() {
    Diff::new(entry!(
        0x0041_4290,
        extra_data::records::swap_primitive(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x20, 0x0041_4290)
    .run()
    .assert_same();
}

#[test]
fn xd_swap_plane_refs() {
    Diff::new(entry!(
        0x0041_4370,
        extra_data::records::swap_plane_refs(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x10, 0x0041_4370)
    .run()
    .assert_same();
}

#[test]
fn xd_word_1d8() {
    Diff::new(entry!(0x0041_69d0, extra_data::records::word_1d8(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x1dc, 0x0041_69d0)
        .run()
        .assert_same();
}

#[test]
fn xd_save_form() {
    Diff::new(entry!(0x0041_81e0, extra_data::access::save_form(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x24, 0x0041_81e0)
        .run()
        .assert_same();
}

#[test]
fn xd_weapon_mods_any() {
    Diff::new(entry!(0x0041_8be0, extra_data::access::weapon_mods_any(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x10, 0x0041_8be0)
        .run()
        .assert_same();
}

/// The address of the plane's centre: no memory.
#[test]
fn xd_plane_center() {
    Diff::new(entry!(0x0041_3f40, extra_data::records::plane_center(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn xd_plane_rotation() {
    Diff::new(entry!(0x0041_3f60, extra_data::records::plane_rotation(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0041_3f60)
        .run()
        .assert_same();
}

#[test]
fn xd_primitive_color() {
    Diff::new(entry!(0x0041_3f90, extra_data::records::primitive_color(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0041_3f90)
        .run()
        .assert_same();
}

#[test]
fn xd_primitive_radii() {
    Diff::new(entry!(0x0041_3fc0, extra_data::records::primitive_radii(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0041_3fc0)
        .run()
        .assert_same();
}

#[test]
fn xd_plane_set_center() {
    Diff::new(entry!(
        0x0041_69f0,
        extra_data::records::plane_set_center(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copies(0x0041_69f0)
    .run()
    .assert_same();
}

#[test]
fn xd_plane_set_size() {
    Diff::new(entry!(
        0x0041_6a30,
        extra_data::records::plane_set_size(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copies(0x0041_6a30)
    .run()
    .assert_same();
}

#[test]
fn xd_plane_set_rotation() {
    Diff::new(entry!(
        0x0041_6a70,
        extra_data::records::plane_set_rotation(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copies(0x0041_6a70)
    .run()
    .assert_same();
}

#[test]
fn xd_sound_handle_copy() {
    Diff::new(entry!(0x0041_8900, extra_data::access::sound_handle_copy(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0041_8900)
        .run()
        .assert_same();
}

/// A `float` copied through the x87: ordinary, signalling and quiet NaNs, a denormal.
#[test]
fn xd_float_copy() {
    Diff::new(entry!(0x0041_3ff0, extra_data::records::float_copy(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&EXTRA_DATA)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x7fa0_0001,
            0xffa0_0000,
            0x7fc0_0000,
            1,
        ])])
        .setup(|e, case| {
            let source = e.mem.alloc(4);
            e.mem.set_u32(source, case.word(0));
            vec![junk(e, 4), source]
        })
        .run()
        .assert_same();
}

/// `NiColorA`'s constructor over the float table.
#[test]
fn xd_color_new() {
    Diff::new(entry!(
        0x0041_4430,
        extra_data::records::color_new(u32, f32, f32, f32, f32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&EXTRA_DATA)
    .inputs(&[
        Input::Of(&[0]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        let mut words = case.words();
        words[0] = junk(e, 0x10);
        words
    })
    .run()
    .assert_same();
}

/// The rotation matrix over the float table, and swept: every float at once with all its bits.
#[test]
fn xd_rotation_matrix() {
    Diff::new(entry!(
        0x0041_68a0,
        extra_data::records::rotation_matrix(u32, f32, f32, f32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[
        Input::Of(&[0]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .float_sweep(256)
    .setup(|e, case| {
        let mut words = case.words();
        words[0] = junk(e, 0x24);
        words
    })
    .run()
    .assert_same();
}

/// `sincos` over the float table (past 2^63 too), the two outputs apart or the same word.
#[test]
fn xd_sincos() {
    Diff::new(entry!(
        0x0041_69a0,
        extra_data::records::sincos(f32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&EXTRA_DATA)
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1]),
        Input::Of(&[0x5f00_0000, 0xdf80_0000, 0x4049_0fdb]),
    ])
    .setup(|e, case| {
        let angle = if case.word(1) == 0 {
            case.f32(0).to_bits()
        } else {
            case.word(2)
        };
        let sine = junk(e, 4);
        let cosine = if case.word(1) == 0 { junk(e, 4) } else { sine };
        vec![angle, sine, cosine]
    })
    .run()
    .assert_same();
}

/// The navmesh portal extra data's constructor: the record's two words.
#[test]
fn xd_portal_extra_new() {
    Diff::new(entry!(
        0x0041_6ad0,
        extra_data::records::portal_extra_new(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(&[0]), Input::Word, Input::Word])
    .setup(|e, case| vec![junk(e, 0x18), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

/// A plane's linked plane `index` set.
#[test]
fn xd_plane_set_linked() {
    Diff::new(entry!(
        0x0041_81c0,
        extra_data::records::plane_set_linked(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 3, 7]), Input::Word])
    .setup(|e, case| vec![xd_block(e, 0x110, 0x33), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

#[test]
fn xd_teleport_data_delete() {
    Diff::new(entry!(0x0041_9220, extra_data::access::teleport_data_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .family(&engine_typed::lockfree::LOCKFREE)
        .run()
        .assert_same();
}

#[test]
fn xd_map_marker_data_delete() {
    Diff::new(entry!(0x0041_9350, extra_data::access::map_marker_data_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xd_audio_marker_data_delete() {
    Diff::new(entry!(0x0041_9480, extra_data::access::audio_marker_data_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xd_same_sound_id() {
    Diff::new(entry!(0x0041_a1f0, extra_data::access::same_sound_id(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_compare(0x0041_a1f0)
        .run()
        .assert_same();
}

#[test]
fn xd_other_sound_id() {
    Diff::new(entry!(0x0041_a220, extra_data::access::other_sound_id(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_compare(0x0041_a220)
        .run()
        .assert_same();
}

/// Every type `AddExtraCopy` has a case for, and some it has none for (0x05, 0x93, 0xa0, 0xff).
const XD_COPY_KINDS: &[u32] = &[
    0x01, 0x02, 0x03, 0x04, 0x05, 0x07, 0x08, 0x0a, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x13, 0x14,
    0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25,
    0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2f, 0x30, 0x31, 0x34, 0x37, 0x3b, 0x3c, 0x3e, 0x3f,
    0x40, 0x44, 0x46, 0x48, 0x4a, 0x4b, 0x4c, 0x51, 0x52, 0x53, 0x54, 0x55, 0x57, 0x58, 0x59, 0x5a,
    0x5c, 0x5d, 0x5e, 0x61, 0x62, 0x63, 0x65, 0x66, 0x67, 0x68, 0x6b, 0x6e, 0x6f, 0x71, 0x72, 0x73,
    0x74, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x80, 0x81, 0x84, 0x85, 0x8b, 0x8c, 0x8d, 0x90, 0x91,
    0x92, 0x93, 0xa0, 0xff,
];

/// `AddExtraCopy` of every type (and of none), into the world's list.
#[test]
fn xd_add_extra_copy() {
    Diff::new(entry!(
        0x0041_03d0,
        extra_data::copy::add_extra_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .max_cases(1600)
    .inputs(&[Input::Of(XD_COPY_KINDS), Input::Of(EXTRA_SEEDS)])
    .setup(|e, case| {
        let seed = case.word(1);
        let w = xd_world(e, seed);
        let mut d = Draw(seed ^ case.word(0).wrapping_mul(0x27d4_eb2d));
        let extra = if d.next(16) == 0 {
            0
        } else {
            xd_source(e, &mut d, case.word(0))
        };
        if case.word(0) == 0x77 && extra != 0 && e.mem.u32(extra + 0xc) != 0 {
            // The portal data's two words are references, each with an extra list the portal setter
            // searches for a room: the room searches' references, or none.
            let data = e.mem.u32(extra + 0xc);
            let refs = xp_references(e, &mut d);
            for i in 0..2 {
                let reference = [0, refs[0], refs[1], refs[2]][d.next(4) as usize];
                e.mem.set_u32(data + 4 * i, reference);
            }
        }
        if case.word(0) == 0x18 && extra != 0 {
            // The package start location's object none, so both casts of it answer none.
            e.mem.set_u32(extra + 0xc, 0);
        }
        vec![w.list, extra]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

/// `IsCopyableExtra` of every type and of none.
#[test]
fn xd_is_copyable_extra() {
    Diff::new(entry!(0x0041_1f20, extra_data::copy::is_copyable_extra(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case()
        .inputs(&[Input::Of(XD_COPY_KINDS), Input::Flag])
        .setup(|e, case| {
            let w = xd_world(e, 0);
            let vt = e.mem.u32(XD_VT);
            let extra = if case.word(1) == 0 {
                0
            } else {
                extra_data(e, vt, case.word(0), 1)
            };
            vec![w.list, extra]
        })
        .run()
        .assert_same();
}

/// The world's list and a flag (`RemoveAllCopyableExtra`'s destroy).
#[test]
fn xd_remove_all_copyable_extra() {
    Diff::new(entry!(
        0x0041_1fd0,
        extra_data::copy::remove_all_copyable_extra(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag])
    .setup(|e, case| vec![xd_world(e, case.word(0)).list, case.word(1)])
    .run()
    .assert_same();
}

/// The types `RemoveNonPersistentCellData` keeps (1, 2 by the thread's flag, 4) among others.
const XD_PERSIST_KINDS: &[u32] = &[0x00, 0x01, 0x02, 0x04, 0x0d, 0x21, 0x2b];

#[test]
fn xd_remove_non_persistent_cell_data() {
    Diff::new(entry!(
        0x0041_20b0,
        extra_data::copy::remove_non_persistent_cell_data(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(EXTRA_SEEDS)])
    .setup(|e, case| {
        xd_world(e, case.word(0));
        vec![xd_list(e, case.word(0), XD_PERSIST_KINDS)]
    })
    .run()
    .assert_same();
}

#[test]
fn xd_thread_flag_4() {
    Diff::new(entry!(0x0041_21b0, extra_data::copy::thread_flag_4(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case_but(0x0041_21b0)
        .inputs(&[Input::Of(EXTRA_SEEDS)])
        .setup(|e, case| {
            xd_world(e, case.word(0));
            vec![0x011d_df38]
        })
        .run()
        .assert_same();
}

/// The list copies: the world's list and a source list of the copies' types (none for some).
trait XdCopyLists {
    fn xd_copy_lists(self, flags: bool) -> Diff;
}

impl XdCopyLists for Diff {
    fn xd_copy_lists(self, flags: bool) -> Diff {
        let inputs: &[Input] = if flags {
            &[Input::Of(EXTRA_SEEDS), Input::Flag]
        } else {
            &[Input::Of(EXTRA_SEEDS)]
        };
        self.extra_data_case().inputs(inputs).setup(move |e, case| {
            let w = xd_world(e, case.word(0));
            let source = xd_copy_source(e, case.word(0));
            let mut words = vec![w.list, source];
            if flags {
                words.push(case.word(1));
            }
            words
        })
    }
}

#[test]
fn xd_copy_list() {
    Diff::new(entry!(0x0041_1ec0, extra_data::copy::copy_list(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case()
        .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag])
        .setup(|e, case| {
            let w = xd_world(e, case.word(0));
            let source = if case.word(1) == 0 {
                0
            } else {
                xd_list(e, case.word(0), XD_SOURCE_KINDS)
            };
            vec![w.list, source]
        })
        .run()
        .assert_same();
}

#[test]
fn xd_copy_list_for_container() {
    Diff::new(entry!(
        0x0041_21e0,
        extra_data::copy::copy_list_for_container(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copy_lists(true)
    .run()
    .assert_same();
}

#[test]
fn xd_duplicate_for_container() {
    Diff::new(entry!(
        0x0041_2380,
        extra_data::copy::duplicate_for_container(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copy_lists(false)
    .run()
    .assert_same();
}

#[test]
fn xd_copy_list_for_reference() {
    Diff::new(entry!(
        0x0041_2490,
        extra_data::copy::copy_list_for_reference(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_copy_lists(true)
    .run()
    .assert_same();
}

#[test]
fn xd_compare_list_for_container() {
    Diff::new(entry!(
        0x0041_26c0,
        extra_data::copy::compare_list_for_container(u32, u32, bool, bool) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = xd_world(e, case.word(0));
        let other = xd_other(e, &w, case.word(0));
        vec![w.list, other, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn xd_compare_list() {
    Diff::new(entry!(0x0041_27e0, extra_data::copy::compare_list(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case()
        .inputs(&[Input::Of(EXTRA_SEEDS)])
        .setup(|e, case| {
            let w = xd_world(e, case.word(0));
            let other = xd_other(e, &w, case.word(0));
            vec![w.list, other]
        })
        .run()
        .assert_same();
}

/// The family's worlds reach what the functions branch on: each placement of a getter's type, a
/// failing `operator new`, the thread flag both ways, JIP's sites with JIP on, every form of the
/// compares' other list and both answers of each compare and lookup (run as the translations).
#[test]
fn the_extra_data_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    for &seed in EXTRA_SEEDS {
        for kind in [0x10, 0x2b, 0x4f, 0x8d] {
            reached.insert(format!("placed {}", xd_place(seed, kind)));
        }
        reached.insert(format!("other form {}", Draw(seed ^ 0x0041_27e0).next(4)));
        let mut e = Engine::new_untyped_for_test();
        let w = xd_world(&mut e, seed);
        reached.insert(format!("new fails {}", e.mem.u32(XD_NEW_FAILS)));
        let tls = e.tls();
        reached.insert(format!("thread flag {}", e.mem.u32(tls + 0x294) & 4 != 0));
        reached.insert(format!("JIP {}", w.jip));
        place_kind(&mut e, &w, seed, 0x4f);
        let found = e.call(0x0041_0220, &args![w.list, 0x4fu32]).u32() != 0;
        reached.insert(format!("found {found}"));
        let other = xd_other(&mut e, &w, seed);
        let differs = e.call(0x0041_27e0, &args![w.list, other]).bool();
        reached.insert(format!("lists differ {differs}"));
        let differs = e
            .call(0x0041_26c0, &args![w.list, other, 1u32, 0u32])
            .bool();
        reached.insert(format!("container lists differ {differs}"));
        // Without `allow` the container compare walks the owner first, where there is one, under
        // each JIP state; with JIP's fixes and its handler its owner site is asked.
        let head = e.mem.u32(other + 4);
        if head != 0 && e.mem.u32(head + 4) == 0x21 {
            e.call(0x0041_26c0, &args![w.list, other, 0u32, 0u32]);
            let asked = xd_site_rows(&e).iter().any(|r| r[0] == 0x0041_271e);
            reached.insert(format!(
                "an owner walked under JIP {}, site asked {asked}",
                w.jip
            ));
        }
        // The list copies, as their Diffs run them: the words JIP's copy and hotkey sites are
        // handed.
        for function in [0x0041_21e0u32, 0x0041_2490] {
            for flag in [0u32, 1] {
                let mut e = Engine::new_untyped_for_test();
                let w = xd_world(&mut e, seed);
                let source = xd_copy_source(&mut e, seed);
                e.call(function, &args![w.list, source, flag]);
                for row in xd_site_rows(&e) {
                    reached.insert(match row[0] {
                        0x0041_1978 => format!("copy site from {:08x} flag {}", row[3], row[4]),
                        site => format!("site {site:08x} asked"),
                    });
                }
            }
        }
        let source = xd_list(&mut e, seed, XD_SOURCE_KINDS);
        let n = e.call(0x0040_fe20, &args![source]).i32();
        reached.insert(format!("a source of {}", n.min(3)));
    }
    let mut wanted: Vec<String> = (0..=3).map(|n| format!("placed {n}")).collect();
    wanted.extend((0..=3).map(|n| format!("other form {n}")));
    wanted.extend((0..=3).map(|n| format!("a source of {n}")));
    wanted.extend((0..=3).map(|n| format!("JIP {n}")));
    for flag in ["false", "true"] {
        for what in [
            "thread flag",
            "found",
            "lists differ",
            "container lists differ",
        ] {
            wanted.push(format!("{what} {flag}"));
        }
    }
    wanted.extend(["new fails 0", "new fails 1"].map(String::from));
    for jip in 0..=3 {
        wanted.push(format!(
            "an owner walked under JIP {jip}, site asked {}",
            jip == 2
        ));
    }
    for caller in [0x0041_2250, 0x0041_2523] {
        for flag in 0..=1 {
            wanted.push(format!("copy site from {caller:08x} flag {flag}"));
        }
    }
    wanted.push("site 00412675 asked".to_string());
    for name in wanted {
        assert!(
            reached.contains(&name),
            "no seed reaches {name}: {reached:?}"
        );
    }
}

/// The part 2 range's setups reach their thin branches (run as the translations, every miss listed
/// at once): the terminal state's delete on 0 and the action's delete on 1 as `xd_setter` builds
/// their worlds, and a run-once search whose answer the stop at an empty item decides, as
/// `xe_run_once` builds it.
#[test]
fn the_part_2_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    for &seed in EXTRA_SEEDS {
        for (setter, kind, value) in [(0x0041_be10u32, 0x50u32, 0u32), (0x0041_b3d0, 0x0e, 1)] {
            let mut e = Engine::new_untyped_for_test();
            let w = xd_world(&mut e, seed);
            place_kind(&mut e, &w, seed, kind);
            let extra = e.call(0x0041_0220, &args![w.list, kind]).u32();
            if extra == 0 {
                continue;
            }
            let deletes = e.mem.u32(extra + EXTRA_DELETES);
            e.call(setter, &args![w.list, value]);
            let deleted = e.mem.u32(extra + EXTRA_DELETES) != deletes;
            reached.insert(format!("type {kind:#x} deleted {deleted}"));
        }
        for second in 0..5 {
            let mut e = Engine::new_untyped_for_test();
            let words = xe_run_once_world(&mut e, seed, second, false);
            let found = e.call(0x0041_d8c0, &args![words[0], words[1]]).bool();
            // The answer of a walk that passes over empty items.
            let extra = e.call(0x0041_0220, &args![words[0], 0x1bu32]).u32();
            let mut node = if extra == 0 {
                0
            } else {
                e.mem.u32(extra + 0xc)
            };
            let mut anywhere = false;
            while node != 0 {
                let entry = e.mem.u32(node);
                anywhere |= entry != 0 && e.mem.u32(entry) == words[1];
                node = e.mem.u32(node + 4);
            }
            reached.insert(format!(
                "run-once found {found}, past an empty item {anywhere}"
            ));
        }
    }
    let wanted = [
        "type 0x50 deleted true",
        "type 0x50 deleted false",
        "type 0xe deleted true",
        "type 0xe deleted false",
        "run-once found true, past an empty item true",
        "run-once found false, past an empty item false",
        "run-once found false, past an empty item true",
    ];
    let missed: Vec<&str> = wanted
        .into_iter()
        .filter(|name| !reached.contains(*name))
        .collect();
    assert!(missed.is_empty(), "no seed reaches {missed:?}: {reached:?}");
}

// ---- The extra data family's loader, InitItem and save writer ----------------------------------

/// What the loader, `InitItem` and the save writer do in place beside the family's own: the file's
/// chunk size and byte-swap flag, a form's type and id, a reference's extra list, a simple list's
/// emptiness and item store, the map marker's flags and reputation, the audio marker's controller
/// and its store, the big-endian flag, the distant data's point constructor.
const XF_IN_PLACE: &[u32] = &[
    0x0040_1660,
    0x0040_1680,
    0x0040_1170,
    0x0084_e3a0,
    0x005d_43c0,
    0x0082_56d0,
    0x0072_6c60,
    0x0043_8ed0,
    0x0043_8ef0,
    0x0044_de80,
    0x0044_edb0,
    0x0059_bb30,
    0x0070_37c0,
    0x0040_1500,
    0x0041_6870,
];

trait XfCase {
    fn xf_case(self) -> Diff;
}

/// The forms family's functions the three call as typed calls (the lookup by id, `AddCompileIndex`,
/// `TESForm::GetFile` and the six chunk adders): their stand-ins here, so by address, their direct
/// calls in the forms tests.
const XF_FORMS: &[u32] = &[
    0x0048_39c0,
    0x0048_5d50,
    0x0048_4e60,
    0x0048_56d0,
    0x0048_56f0,
    0x0048_5710,
    0x0048_58f0,
    0x0048_5910,
    0x0048_5990,
];

impl XfCase for Diff {
    fn xf_case(self) -> Diff {
        self.extra_data_case()
            .family(&engine_typed::pathing::PATHING)
            .ignore_calls(XF_IN_PLACE)
            .goes_by_address(XF_FORMS)
    }
}

/// The stand-ins' seed, the chunk the file stands at, their draw count, the file's next word, the
/// pool of blocks, and a log of what the messages, the chunk adds and the coins said.
const XF_SEED: u32 = CONTROL + 0x400;
const XF_CHUNK: u32 = CONTROL + 0x404;
const XF_DRAWS: u32 = CONTROL + 0x408;
const XF_POOL_AT: u32 = CONTROL + 0x410;
const XF_LOG_N: u32 = CONTROL + 0x440;
const XF_LOG: u32 = CONTROL + 0x444;
const XF_LOG_MAX: u32 = 0x60;
/// A reference's vtable slot 0x100 (whether it is an actor that lives) answers a coin.
const XF_COIN_FN: u32 = 0x00ff_c200;
/// The pool's blocks: each word 0, a small id (page 0), or a later block, so walks end.
const XF_POOL: u32 = 6;
const XF_SMALL: [u32; 3] = [0x40, 0x1e, 0x37];

/// A draw of the stand-ins: the case's seed and their count.
fn xf_draw(e: &mut Engine, n: u32) -> u32 {
    let k = e.mem.u32(XF_DRAWS).wrapping_add(1);
    e.mem.set_u32(XF_DRAWS, k);
    Draw(k.wrapping_mul(0x9e37_79b9) ^ e.mem.u32(XF_SEED)).next(n)
}

/// A line of the log.
fn xf_note(e: &mut Engine, word: u32) {
    let n = e.mem.u32(XF_LOG_N);
    if n < XF_LOG_MAX {
        e.mem.set_u32(XF_LOG + 4 * n, word);
        e.mem.set_u32(XF_LOG_N, n + 1);
    }
}

/// The log's lines.
fn xf_lines(e: &Engine) -> Vec<u32> {
    (0..e.mem.u32(XF_LOG_N))
        .map(|i| e.mem.u32(XF_LOG + 4 * i))
        .collect()
}

/// A stand-in answering 0 or 1 (a load's success, a loop check, a health, a string length).
fn xf_coin(e: &mut Engine, _: &[u32]) -> Ret {
    let coin = xf_draw(e, 2);
    xf_note(e, 0xc0_0000 | coin);
    ret(coin)
}

/// A stand-in answering its second word or 0 (a region found or not, an occlusion plane).
fn xf_maybe(e: &mut Engine, a: &[u32]) -> Ret {
    let pick = xf_draw(e, 3);
    ret(if pick == 0 {
        0
    } else {
        a.get(1).copied().unwrap_or(a[0])
    })
}

/// The log (`005b5e40`) and the chunk adds: their first word logged.
fn xf_logged(e: &mut Engine, a: &[u32]) -> Ret {
    xf_note(e, a[0]);
    Ret::default()
}

/// `TESFile::GetTESChunk`: the case's chunk.
fn xf_chunk(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(XF_CHUNK))
}

/// Words the file holds: none, one, a count of three with the master flag, a small id, a
/// signalling NaN, 1.0, a negative count of two.
const XF_FILE_WORDS: [u32; 7] = [
    0,
    1,
    0x0001_0003,
    0x40,
    0x7fa0_0001,
    0x3f80_0000,
    0x8000_0002,
];

/// `TESFile::GetChunkData(&word)`: the next word of the file into the local.
fn xf_chunk_word(e: &mut Engine, a: &[u32]) -> Ret {
    let word = XF_FILE_WORDS[xf_draw(e, 7) as usize];
    e.mem.set_u32(a[1], word);
    ret(1)
}

/// `TESFile::GetChunkData(buffer, size)`: the file's words into the buffer (its last bytes too).
fn xf_chunk_data(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        if i % 4 == 0 {
            let word = XF_FILE_WORDS[xf_draw(e, 7) as usize];
            for (k, byte) in word.to_le_bytes().into_iter().enumerate() {
                if i + (k as u32) < a[2] {
                    e.mem.set_u8(a[1] + i + k as u32, byte);
                }
            }
        }
    }
    ret(1)
}

/// `TESForm::AddCompileIndex(&id, file)`: the id's bit 0 flipped.
fn xf_compile_index(e: &mut Engine, a: &[u32]) -> Ret {
    let id = e.mem.u32(a[0]);
    e.mem.set_u32(a[0], id ^ 1);
    Ret::default()
}

/// The lookup by id: no form for some ids, else a block of the pool.
fn xf_lookup(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] % 3 == 0 {
        return ret(0);
    }
    let pool = e.mem.u32(XF_POOL_AT + 4 * (a[0] % XF_POOL));
    ret(pool)
}

/// `BSSimpleList::Count`: the nodes of the list.
fn xf_list_count(e: &mut Engine, a: &[u32]) -> Ret {
    let (mut node, mut n) = (a[0], 0u32);
    while node != 0 && n < 16 {
        n += 1;
        node = e.mem.u32(node + 4);
    }
    ret(n)
}

/// What the loader, `InitItem` and the save writer call by address in other units and the list's
/// other part files: each a stand-in that counts and answers its first word. The navmesh portal's
/// constructor (`00692870`, a pathing member) runs for real: it fills the loader's stack portal.
const XF_NOTED: &[u32] = &[
    0x0047_26f0,
    0x0089_1170,
    0x0050_3210,
    0x0060_ce80,
    0x0046_2230,
    0x004f_6320,
    0x004f_6600,
    0x005a_e3d0,
    0x004d_9330,
    0x0043_a160,
    0x0043_8bb0,
    0x0058_9450,
    0x0068_0890,
    0x0043_8f50,
    0x00c3_35d0,
    0x0067_c690,
    0x0043_a4e0,
    0x0043_8ca0,
    0x0058_9600,
    0x0058_9890,
    0x0043_8fc0,
    0x0069_dfd0,
    0x0067_dd20,
    0x004a_4e90,
    0x0048_4e60,
    0x0046_1630,
    0x0043_7730,
    0x0067_c6c0,
    0x0058_f210,
    0x004d_93c0,
    0x0043_a420,
    0x0043_8c10,
    0x0043_8f90,
    0x0058_9560,
    0x0067_dc80,
    0x007d_6bb0,
    0x00a5_8550,
    0x0040_37d0,
];

/// The stand-ins of the extra data world and these three's: the file, the forms, the log and chunk
/// adds, the coins.
fn xf_stand_ins(e: &mut Engine) {
    for &addr in XF_NOTED {
        e.register(addr, noted);
    }
    e.register(0x0047_26b0, xf_chunk);
    e.register(0x0047_27f0, xf_chunk_word);
    e.register(0x0047_2890, xf_chunk_data);
    e.register(0x0048_5d50, xf_compile_index);
    e.register(0x0048_39c0, xf_lookup);
    e.register(0x005a_e380, xf_list_count);
    gamebryo_heap(
        e,
        |e, a| {
            let size = e.mem.u32(a[1]);
            xd_new(e, &[size])
        },
        |_, _| ret(0),
    );
    for addr in [
        0x005b_5e40,
        0x0048_5910,
        0x0048_58f0,
        0x0048_56d0,
        0x0048_5990,
        0x0048_5710,
        0x0048_56f0,
    ] {
        e.register(addr, xf_logged);
    }
    // `CheckEnableParentLoop` (`0056aac0`, this family's) runs as itself: its visited set stands
    // in, its answer the byte it writes, a coin.
    for addr in [0x0057_c470, 0x0084_d310, 0x0057_c8d0] {
        e.register(addr, nothing);
    }
    e.register(0x0057_c850, |e, a| {
        let seen = xf_draw(e, 2);
        e.mem.set_u8(a[2], seen as u8);
        ret(1)
    });
    for addr in [
        0x004d_94a0,
        0x0043_a590,
        0x0057_5d10,
        0x005f_0b00,
        XF_COIN_FN,
    ] {
        e.register(addr, xf_coin);
    }
    // `BSString::Length` (`004048e0`): the string's 16-bit length at +4 (no 0xffff strings here).
    e.register(0x0040_48e0, |e, a| ret(u32::from(e.mem.u16(a[0] + 4))));
    e.register(0x004f_66c0, xf_maybe);
}

/// The pool: `XF_POOL` blocks of 0x100 bytes, each word 0, a small id or a later block (so every
/// walk through them ends), their addresses at `XF_POOL_AT`.
fn xf_pool(e: &mut Engine, d: &mut Draw) -> Vec<u32> {
    let pool: Vec<u32> = (0..XF_POOL).map(|_| e.mem.alloc(0x100)).collect();
    for (i, &block) in pool.iter().enumerate() {
        e.mem.set_u32(XF_POOL_AT + 4 * i as u32, block);
        for offset in (0..0x100).step_by(4) {
            let later = &pool[i + 1..];
            let pick = d.next(4 + later.len() as u32) as usize;
            let word = match pick {
                0 => 0,
                1..=3 => XF_SMALL[pick - 1],
                _ => later[pick - 4],
            };
            e.mem.set_u32(block + offset, word);
        }
    }
    // Each block is a reference too, whose extra list (+0x44, its head and type bitmap to +0x60)
    // starts empty: InitItem's fix-ups add children, portals and parents to the lists of the
    // references they resolve.
    for &block in &pool {
        for offset in (0x44..0x64).step_by(4) {
            e.mem.set_u32(block + offset, 0);
        }
    }
    // Its persistence, which `GetRefPersists` reads when a resolved reference is asked: its form flag
    // `0x400`. `GetFile` stands in (it answers the block, whose word at +0x7c `GetMaster` answers).
    for &block in &pool {
        let flags = e.mem.u32(block + 8) & !0x400;
        e.mem.set_u32(block + 8, flags | d.next(2) << 10);
    }
    pool
}

/// Whether the pool's block `i` is of the class no cast finds in the seed's world (one block in four
/// across the seeds; the others of the class every cast finds), as the stand-in cast once answered
/// none for some forms.
fn xf_refused(seed: u32, i: usize) -> bool {
    (seed + i as u32) % 4 == 0
}

/// `InitItem`'s casts' classes: the pool's blocks (the forms the lookup answers) given vtables with
/// no slots, and the list's `reference` a copy of its vtable, each of its class ([`xf_refused`];
/// the reference as a block past the pool).
fn xf_init_classes(e: &mut Engine, seed: u32, reference: u32) {
    for (i, at) in XF_POOL_VTS.into_iter().enumerate() {
        let class = xd_class(e, i == 1);
        Rtti::give(e, at, class);
    }
    for i in 0..XF_POOL {
        let block = e.mem.u32(XF_POOL_AT + 4 * i);
        e.mem.set_u32(
            block,
            XF_POOL_VTS[usize::from(xf_refused(seed, i as usize))],
        );
    }
    let heap_vt = e.mem.u32(reference);
    for offset in (0..0x200).step_by(4) {
        let slot = e.mem.u32(heap_vt + offset);
        e.mem.set_u32(XF_REFERENCE_VT + offset, slot);
    }
    let class = xd_class(e, xf_refused(seed, XF_POOL as usize));
    Rtti::give(e, XF_REFERENCE_VT, class);
    e.mem.set_u32(reference, XF_REFERENCE_VT);
}

/// A word of an extra data's fields: 0, a small id or a block of the pool.
fn xf_field(d: &mut Draw, pool: &[u32]) -> u32 {
    let pick = d.next(4 + pool.len() as u32) as usize;
    match pick {
        0 => 0,
        1..=3 => XF_SMALL[pick - 1],
        _ => pool[pick - 4],
    }
}

/// The extra data world (`xd_world`) with the page past page 0 mapped (the world chain's payloads
/// point there), the big-endian flag for some seeds, the stand-ins and the pool. Its tests name the
/// pathing family, so the hash map's iterator step is the family's, not a stand-in.
fn xf_world(e: &mut Engine, seed: u32) -> (ExtraWorld, Vec<u32>) {
    let w = xd_world_with(e, seed, false);
    e.map(0x1000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0041_2970);
    e.mem.set_u8(0x011c_54ba, u8::from(d.next(4) == 0));
    e.mem.set_u32(XF_SEED, seed);
    xf_stand_ins(e);
    persistence_stand_ins(e);
    let pool = xf_pool(e, &mut d);
    (w, pool)
}

/// `n` extra data of `kinds` added at the head of the world's list, their fields from the pool.
fn xf_chain(e: &mut Engine, w: &ExtraWorld, pool: &[u32], d: &mut Draw, kinds: &[u32], n: u32) {
    let vt = e.mem.u32(XD_VT);
    for _ in 0..n {
        let kind = kinds[d.next(kinds.len() as u32) as usize];
        let x = e.mem.alloc(0x40);
        let head = e.mem.u32(w.list + 4);
        for (k, word) in [vt, kind, head].into_iter().enumerate() {
            e.mem.set_u32(x + 4 * k as u32, word);
        }
        for offset in (0xc..0x40).step_by(4) {
            let word = xf_field(d, pool);
            e.mem.set_u32(x + offset, word);
        }
        e.mem.set_u32(w.list + 4, x);
        if kind >> 3 < 0x15 {
            let flags = e.mem.u8(w.list + 8 + (kind >> 3)) | (1 << (kind & 7));
            e.mem.set_u8(w.list + 8 + (kind >> 3), flags);
        }
    }
}

/// The chunks the loader knows, and one it does not.
const fn xf_tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
const XF_CHUNKS: &[u32] = &[
    xf_tag(b"XACT"),
    xf_tag(b"XOWN"),
    xf_tag(b"XGLB"),
    xf_tag(b"XRNK"),
    xf_tag(b"XPSN"),
    xf_tag(b"XCMO"),
    xf_tag(b"XCAS"),
    xf_tag(b"XCCM"),
    xf_tag(b"XCIM"),
    xf_tag(b"XCWT"),
    xf_tag(b"XRTM"),
    xf_tag(b"XLKR"),
    xf_tag(b"XMRC"),
    xf_tag(b"XTRG"),
    xf_tag(b"XEZN"),
    xf_tag(b"XEMI"),
    xf_tag(b"XMBR"),
    xf_tag(b"XLCM"),
    xf_tag(b"XHLP"),
    xf_tag(b"XTIM"),
    xf_tag(b"XCHG"),
    xf_tag(b"XRDS"),
    xf_tag(b"XRAD"),
    xf_tag(b"XHLT"),
    xf_tag(b"XUSE"),
    xf_tag(b"XCNT"),
    xf_tag(b"XAMC"),
    xf_tag(b"XAMT"),
    xf_tag(b"XLOC"),
    xf_tag(b"XRDO"),
    xf_tag(b"XTEL"),
    xf_tag(b"XMRK"),
    xf_tag(b"MMRK"),
    xf_tag(b"AMRK"),
    xf_tag(b"XSED"),
    xf_tag(b"XCLR"),
    xf_tag(b"XPSL"),
    xf_tag(b"XRGD"),
    xf_tag(b"XRGB"),
    xf_tag(b"XLOD"),
    xf_tag(b"XESP"),
    xf_tag(b"XAPD"),
    xf_tag(b"XATO"),
    xf_tag(b"XAPR"),
    xf_tag(b"XACR"),
    xf_tag(b"XDCR"),
    xf_tag(b"XMBO"),
    xf_tag(b"XPCI"),
    xf_tag(b"XNVP"),
    xf_tag(b"XNDP"),
    xf_tag(b"XPWR"),
    xf_tag(b"XLTW"),
    xf_tag(b"XPRM"),
    xf_tag(b"XOCP"),
    xf_tag(b"XPTL"),
    xf_tag(b"XPRD"),
    xf_tag(b"XORD"),
    xf_tag(b"XPOD"),
    xf_tag(b"XRMR"),
    xf_tag(b"XTRI"),
    xf_tag(b"XPPA"),
    xf_tag(b"XIBS"),
    xf_tag(b"XSRF"),
    xf_tag(b"XSRD"),
    xf_tag(b"XCMT"),
    xf_tag(b"XCET"),
    xf_tag(b"ZZZZ"),
];
const XF_LOAD_SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

/// The types whose extra data the loader looks for, placed in the list for some seeds with a
/// payload block of zeros or none.
const XF_LOAD_KINDS: [u32; 9] = [0x2a, 0x14, 0x53, 0x92, 0x2b, 0x2c, 0x90, 0x91, 0x68];

/// The loader's world: the list with some of [`XF_LOAD_KINDS`], the file (its chunk size 4, 1, 8,
/// 0x13 or 0x10 in turn over the seeds, the swap flag set for some seeds), the save buffer (its form none, of type 0x23 or
/// another). Answers the list, the file and the buffer.
fn xf_load_world(e: &mut Engine, seed: u32, chunk: u32) -> Vec<u32> {
    let (w, pool) = xf_world(e, seed);
    e.mem.set_u32(XF_CHUNK, chunk);
    let mut d = Draw(seed.wrapping_mul(0x7f4a_7c15) ^ chunk);
    let vt = e.mem.u32(XD_VT);
    for kind in XF_LOAD_KINDS {
        if d.next(2) == 0 {
            continue;
        }
        let x = e.mem.alloc(0x40);
        let payload = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x40) };
        let head = e.mem.u32(w.list + 4);
        for (k, word) in [vt, kind, head, payload].into_iter().enumerate() {
            e.mem.set_u32(x + 4 * k as u32, word);
        }
        e.mem.set_u32(w.list + 4, x);
        let flags = e.mem.u8(w.list + 8 + (kind >> 3)) | (1 << (kind & 7));
        e.mem.set_u8(w.list + 8 + (kind >> 3), flags);
    }
    let file = e.mem.alloc(0x300);
    // Each chunk meets each size across the seeds (the draw is kept, so the rest is as it was).
    d.next(5);
    let size = [4, 1, 8, 0x13, 0x10][(seed.wrapping_add(chunk) % 5) as usize];
    e.mem.set_u32(file + 0x25c, size);
    e.mem.set_u8(file + 0x299, u8::from(d.next(3) == 0));
    let buffer = e.mem.alloc(0x40);
    let form = [0, pool[0], pool[1]][d.next(3) as usize];
    e.mem.set_u32(buffer + 0x20, form);
    if form == pool[0] {
        e.mem.set_u8(pool[0] + 4, 0x23);
    }
    vec![w.list, file, buffer]
}

#[test]
fn xf_load_chunk() {
    Diff::new(entry!(
        0x0041_44a0,
        extra_data::load::load_chunk(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xf_case()
    .max_cases(XF_LOAD_SEEDS.len() * XF_CHUNKS.len())
    .inputs(&[Input::Of(XF_LOAD_SEEDS), Input::Of(XF_CHUNKS)])
    .setup(|e, case| xf_load_world(e, case.word(0), case.word(1)))
    .run()
    .assert_same();
}

/// The types `InitItem` and the save writer have arms for, and two they leave alone.
const XF_LIST_KINDS: &[u32] = &[
    0x03, 0x04, 0x07, 0x08, 0x0e, 0x13, 0x14, 0x18, 0x1e, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
    0x28, 0x2a, 0x2b, 0x2c, 0x31, 0x37, 0x3b, 0x3c, 0x3f, 0x44, 0x51, 0x53, 0x57, 0x59, 0x5a, 0x5c,
    0x5d, 0x61, 0x62, 0x63, 0x66, 0x67, 0x68, 0x6b, 0x6e, 0x6f, 0x71, 0x72, 0x74, 0x76, 0x77, 0x78,
    0x7a, 0x7b, 0x80, 0x81, 0x85, 0x8c, 0x8d, 0x90, 0x91, 0x92, 0x0d, 0xa0,
];
const XF_LIST_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
];

/// A list for `InitItem` and the save writer: the world's with 2 to 7 extra data of
/// [`XF_LIST_KINDS`] at its head, and the reference (its vtable's slot 0x100 a coin, its words from
/// the pool). Answers the list and the reference.
fn xf_list_world(e: &mut Engine, seed: u32) -> Vec<u32> {
    xf_list_world_and_plane(e, seed).0
}

/// What the occlusion plane [`xf_list_world_and_plane`] adds is filled with.
const XF_PLANE_FILL: u32 = 0x7171_7171;

/// [`xf_list_world`], and the occlusion plane (type 0x71, a block of [`XF_PLANE_FILL`]) it put at the
/// head of a list that holds the plane references (type 0x76) in three of four seeds, and of seeds 7
/// and 39, each after plane references of its own (0 if none): `InitItem` links that plane's planes,
/// and the other seeds keep "no occlusion plane".
fn xf_list_world_and_plane(e: &mut Engine, seed: u32) -> (Vec<u32>, u32) {
    let (w, pool) = xf_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x6c07_8965) ^ 0x0041_6be0);
    let n = d.next(5);
    xf_chain(e, &w, &pool, &mut d, XF_LIST_KINDS, n);
    // Four types in turn at the head, so each type is in the lists of three seeds: with its fields
    // as drawn (seeds 0 to 14), all 0 (15 to 29: empty lists, no forms), or with its payload a block
    // of an id the lookup does not find (30 to 44).
    let count = XF_LIST_KINDS.len() as u32;
    for j in 0..4 {
        let kind = XF_LIST_KINDS[((seed * 4 + j) % count) as usize];
        xf_chain(e, &w, &pool, &mut d, &[kind], 1);
        let head = e.mem.u32(w.list + 4);
        match seed / 15 {
            1 => {
                for offset in (0xc..0x40).step_by(4) {
                    e.mem.set_u32(head + offset, 0);
                }
            }
            2 => {
                // The block's own address is an id the lookup does not find too (`xf_lookup`).
                let mut block = e.mem.alloc(0x40);
                while (block ^ 1) % 3 != 0 {
                    block = e.mem.alloc(0x40);
                }
                for offset in (0..0x40).step_by(4) {
                    e.mem.set_u32(block + offset, 0x37);
                }
                e.mem.set_u32(head + 0xc, block);
                for offset in (0x10..0x40).step_by(4) {
                    e.mem.set_u32(head + offset, 0x37);
                }
            }
            _ => {}
        }
    }
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0x100, XF_COIN_FN);
    let reference = e.mem.alloc(0x60);
    for offset in (4..0x60).step_by(4) {
        let word = xf_field(&mut d, &pool);
        e.mem.set_u32(reference + offset, word);
    }
    e.mem.set_u32(reference, vtable);
    // After every draw, so the draw stream (and each seed's list) is as it was.
    let mut node = e.mem.u32(w.list + 4);
    let mut holds_refs = false;
    for _ in 0..32 {
        if node == 0 {
            break;
        }
        holds_refs |= e.mem.u32(node + 4) == 0x76;
        node = e.mem.u32(node + 8);
    }
    let mut plane = 0;
    if (holds_refs && seed % 4 != 1) || seed % 32 == 7 {
        plane = e.mem.alloc(0x110);
        for offset in (0..0x110).step_by(4) {
            e.mem.set_u32(plane + offset, XF_PLANE_FILL);
        }
        // Plane references of their own (a cleared table) first in the walk, then the plane.
        let vt = e.mem.u32(XD_VT);
        let table = e.mem.alloc(0x10);
        for (kind, payload) in [(0x76u32, table), (0x71, plane)] {
            let x = e.mem.alloc(0x40);
            let head = e.mem.u32(w.list + 4);
            for (k, word) in [vt, kind, head, payload].into_iter().enumerate() {
                e.mem.set_u32(x + 4 * k as u32, word);
            }
            e.mem.set_u32(w.list + 4, x);
            let flags = e.mem.u8(w.list + 8 + (kind >> 3)) | (1 << (kind & 7));
            e.mem.set_u8(w.list + 8 + (kind >> 3), flags);
        }
    }
    (vec![w.list, reference], plane)
}

#[test]
fn xf_init_item() {
    Diff::new(entry!(
        0x0041_6be0,
        extra_data::init_item::init_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xf_case()
    .inputs(&[Input::Of(XF_LIST_SEEDS)])
    .setup(|e, case| {
        let words = xf_list_world(e, case.word(0));
        xf_init_classes(e, case.word(0), words[1]);
        words
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xf_save_list() {
    Diff::new(entry!(0x0041_2970, extra_data::save::save_list(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xf_case()
        .inputs(&[Input::Of(XF_LIST_SEEDS)])
        .setup(|e, case| vec![xf_list_world(e, case.word(0))[0]])
        .run()
        .assert_same();
}

/// The loader, `InitItem` and the save writer, run as their translations over the tests' worlds,
/// reach every arm's branches: each message `InitItem` logs, each chunk the save writer adds, both
/// sides of the coins, the big-endian flag and the file's swap flag.
#[test]
fn the_list_load_worlds_reach_every_branch() {
    let mut lines = std::collections::BTreeSet::<u32>::new();
    let mut facts = std::collections::BTreeSet::<String>::new();
    for &seed in XF_LIST_SEEDS {
        for function in [0x0041_6be0u32, 0x0041_2970] {
            let mut e = Engine::new_untyped_for_test();
            let (words, plane) = xf_list_world_and_plane(&mut e, seed);
            facts.insert(format!("big-endian {}", e.mem.u8(0x011c_54ba)));
            if function == 0x0041_6be0 {
                xf_init_classes(&mut e, seed, words[1]);
                e.call(function, &args![words[0], words[1]]);
                // The found-plane branch: 004181c0 set one of the plane's linked planes (+0xec).
                if plane != 0 && (0..4).any(|i| e.mem.u32(plane + 0xec + 4 * i) != XF_PLANE_FILL) {
                    facts.insert("occlusion plane linked".into());
                }
            } else {
                e.call(function, &args![words[0]]);
            }
            lines.extend(xf_lines(&e));
        }
    }
    for &seed in XF_LOAD_SEEDS {
        for &chunk in &XF_CHUNKS[..XF_CHUNKS.len() - 1] {
            let mut e = Engine::new_untyped_for_test();
            let words = xf_load_world(&mut e, seed, chunk);
            facts.insert(format!("swaps {}", e.mem.u8(words[1] + 0x299)));
            let size = e.mem.u32(words[1] + 0x25c);
            facts.insert(format!("size {size}"));
            if chunk == xf_tag(b"XAPD") || chunk == xf_tag(b"XSED") {
                facts.insert(format!(
                    "{} size {size}",
                    String::from_utf8_lossy(&chunk.to_le_bytes())
                ));
            }
            e.call(0x0041_44a0, &args![words[0], words[1], words[2]]);
            lines.extend(xf_lines(&e));
        }
    }
    let messages: [u32; 37] = [
        0x0101_4d60,
        0x0101_4eb8,
        0x0101_4cf0,
        0x0101_4f50,
        0x0101_4830,
        0x0101_4f08,
        0x0101_47d8,
        0x0101_4e60,
        0x0101_4620,
        0x0101_4788,
        0x0101_4e00,
        0x0101_4984,
        0x0101_4db0,
        0x0101_4fa8,
        0x0101_4be0,
        0x0101_4b88,
        0x0101_5060,
        0x0101_4c90,
        0x0101_4c50,
        0x0101_4b28,
        0x0101_4890,
        0x0101_46b8,
        0x0101_4684,
        0x0101_4728,
        0x0101_50f8,
        0x0101_50b0,
        0x0101_4ab8,
        0x0101_4a80,
        0x0101_4a18,
        0x0101_49c0,
        0x0101_4920,
        0x0101_4658,
        0x0101_5000,
        0x0101_48ec,
        0x0101_48b8,
        0x0101_45ac,
        0x0101_45d8,
    ];
    let mut missing: Vec<String> = messages
        .iter()
        .filter(|message| !lines.contains(message))
        .map(|message| format!("message {message:08x}"))
        .collect();
    for name in [
        b"XCWT", b"XCLR", b"XACT", b"XLOD", b"XPSL", b"XCNT", b"XHLT", b"XLOC", b"XMRK", b"XSED",
        b"XESP", b"XRTM", b"XAPD", b"XAPR", b"XATO", b"XDCR", b"XNDP", b"XMBP", b"XPWR", b"XRDO",
        b"XPRM", b"XAMT", b"XPRD", b"XOCP", b"XPTL", b"XTRI", b"XORD", b"XPOD", b"XRMR", b"XLRM",
        b"XIBS", b"XLTW", b"MMRK", b"AMRK", b"XSRF", b"XSRD",
    ] {
        if !lines.contains(&xf_tag(name)) {
            missing.push(format!("chunk {}", String::from_utf8_lossy(name)));
        }
    }
    for coin in [0xc0_0000, 0xc0_0001] {
        if !lines.contains(&coin) {
            missing.push(format!("coin {coin:x}"));
        }
    }
    for fact in [
        "big-endian 0",
        "big-endian 1",
        "swaps 0",
        "swaps 1",
        "size 4",
        "size 1",
        "size 19",
        "XAPD size 4",
        "XAPD size 1",
        "XSED size 4",
        "XSED size 1",
        "occlusion plane linked",
    ] {
        if !facts.contains(fact) {
            missing.push(fact.to_string());
        }
    }
    assert!(missing.is_empty(), "no world reaches {missing:?}");
}

/// The loader's room count is the chunk word's low 16 bits (`& 0xffff`), a count with bit 15 set
/// too, in the translation and the native code alike: a plain run of each, since a Diff's call log
/// over 0x8001 rooms would take too long.
#[test]
fn xf_room_count_takes_the_low_sixteen_bits() {
    const ADDS: u32 = CONTROL + 0x480;
    for native in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        let words = xf_load_world(&mut e, 0, xf_tag(b"XRMR"));
        // The first word read: 0x8001 rooms and the byte 1; every room's word 0.
        e.mem.set_u32(XF_DRAWS, 0);
        e.register(0x0047_27f0, |e, a| {
            let first = e.mem.u32(XF_DRAWS) == 0;
            e.mem.set_u32(XF_DRAWS, 1);
            e.mem.set_u32(a[1], if first { 0x0001_8001 } else { 0 });
            ret(1)
        });
        e.register(0x005a_e3d0, |e, _| {
            let n = e.mem.u32(ADDS);
            e.mem.set_u32(ADDS, n + 1);
            Ret::default()
        });
        if native {
            extra_data::load::load_chunk(&mut e, words[0], words[1], words[2]);
        } else {
            e.call(0x0041_44a0, &args![words[0], words[1], words[2]]);
        }
        assert_eq!(e.mem.u32(ADDS), 0x8001, "native {native}");
    }
}

// ---- The extra data family's part 2 range (`0041a6a0` to `0041da40`) ----------------------------

/// Where the part 2 range's stand-ins read what the setup chose: the package tests' flags (bit 0
/// created, bit 1 never runs) and the cell a reference's `TESChildCell` answers.
const XE_PACKAGE_FLAGS: u32 = CONTROL + 0x340;
const XE_CELL: u32 = CONTROL + 0x344;
/// An object's slots (a region list's delete, a package's slot 0x10, a reference's name) and a
/// reference's `TESChildCell` slot 0.
const XE_SLOT_FN: u32 = 0x00ff_c300;
const XE_CELL_FN: u32 = 0x00ff_c304;

/// What the part 2 range calls by address in other units: each a stand-in that counts (the
/// `NiPointer` assignment, the editor id's string, the packages' and ragdolls' callees, the list
/// adds and frees).
const XE_NOTED: &[u32] = &[
    0x0066_b0d0,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_37f0,
    0x0067_4d70,
    0x004d_9800,
    0x004d_9670,
    0x004d_9330,
    0x005a_e3d0,
    0x009e_ba00,
    0x0047_02f0,
    XE_SLOT_FN,
];

/// The cell `SetStartingWorldOrCellForRef`'s reference answers: none (0), an exterior cell with a
/// world space (0x2000), or an interior one, whose word at +0xc0 `GetWorldSpace` does not read
/// (0x2010).
fn xe_cell(e: &mut Engine, kind: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let cell = xd_block(e, 0x100, 0x5c);
    let interior = kind & 0x10 != 0;
    e.mem
        .set_u8(cell + 0x24, if interior { 0x6b } else { 0x6a });
    let space = xe_object(e);
    e.mem.set_u32(cell + 0xc0, space);
    cell
}

/// The part 2 range's stand-ins (`xd_stand_ins` holds them): the counted callees, the list remove,
/// the package's two flags and the reference's cell from the setup's words.
fn xe_stand_ins(e: &mut Engine) {
    for &addr in XE_NOTED {
        e.register(addr, noted);
    }
    e.register(0x0067_4d40, |e, _| ret(e.mem.u32(XE_PACKAGE_FLAGS) & 1));
    e.register(
        0x0067_4e40,
        |e, _| ret(e.mem.u32(XE_PACKAGE_FLAGS) >> 1 & 1),
    );
    e.register(XE_CELL_FN, |e, _| ret(e.mem.u32(XE_CELL)));
}

/// The extra data of `kind` the lookup can answer in the world besides the placed one: the entry the
/// thread's cache holds for the type (the world's decoy in some seeds), or 0.
fn xe_cached(e: &mut Engine, kind: u32) -> u32 {
    let tls = e.tls();
    e.mem.u32(tls + 0x10 + 4 * kind)
}

/// The payload word `held` stored in the placed extra data and in the one the cache holds for `kind`.
fn xe_hold(e: &mut Engine, placed: u32, kind: u32, held: u32) {
    let cached = xe_cached(e, kind);
    for x in [placed, cached] {
        if x != 0 {
            e.mem.set_u32(x + 0xc, held);
        }
    }
}

/// An object whose every vtable slot is [`XE_SLOT_FN`].
fn xe_object(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for slot in (0..0x200).step_by(4) {
        e.mem.set_u32(vtable + slot, XE_SLOT_FN);
    }
    let object = xd_block(e, 0x40, 0x3c);
    e.mem.set_u32(object, vtable);
    object
}

/// Bytes a byte setter is given: none, one, the top bit, all ones.
const XE_BYTES: &[u32] = &[0, 1, 0x80, 0xff];
/// The flag setters' flag.
const XE_FLAGS: &[u32] = &[0, 1];
/// The action flags' masks: none, the low bit, a byte's bits, a bit past the byte.
const XE_MASKS: &[u32] = &[0, 1, 0xfe, 0x100];
/// An action's flags: 1 (the default), 0, others, a word whose low byte is 1.
const XE_ACTIONS: &[u32] = &[1, 0, 2, 0xff, 0x101];

/// [`XeShapes::xe_run_once`]'s world: the run-once packages (type 0x1b) of up to five entries,
/// the third empty in some seeds (five with the third empty in a third of them); the second word a
/// flag, or the `second`th package of the list (the first one none of it, the fourth and fifth past
/// the empty item when there is one).
fn xe_run_once_world(e: &mut Engine, seed: u32, second: u32, flags: bool) -> Vec<u32> {
    let w = xd_world(e, seed);
    let x = place_kind(e, &w, seed, 0x1b);
    let mut d = Draw(seed.wrapping_mul(0x0041_d7b0) ^ 0x7e57);
    let mut packages = vec![0x4321];
    {
        let head = e.mem.alloc(8);
        let mut node = head;
        // A third of the seeds hold five entries, the third empty, so a search for a later package
        // meets the stop.
        let full = seed % 3 == 2;
        let n = d.next(5);
        for i in 0..if full { 5 } else { n } {
            let entry = if i == 2 && (full || d.next(3) == 0) {
                0
            } else {
                let entry = e.mem.alloc(8);
                let package = if d.next(4) == 0 {
                    0
                } else {
                    let package = xd_block(e, 0x40, i);
                    let day = [0u8, 0x10, 0x14, 0x15, 0xf0][d.next(5) as usize];
                    e.mem.set_u8(package + 0x38 + 3, day);
                    e.mem
                        .set_u32(package + 0x38 + 4, [0, 1, 5, u32::MAX][d.next(4) as usize]);
                    packages.push(package);
                    package
                };
                e.mem.set_u32(entry, package);
                e.mem.set_u8(entry + 4, [0u8, 1, 0xff][d.next(3) as usize]);
                entry
            };
            if i > 0 {
                let next = e.mem.alloc(8);
                e.mem.set_u32(node + 4, next);
                node = next;
            }
            e.mem.set_u32(node, entry);
        }
        xe_hold(e, x, 0x1b, head);
    }
    let second = if flags {
        [0, 1, 0xff][second as usize % 3]
    } else {
        packages[second as usize % packages.len()]
    };
    vec![w.list, second]
}

/// The part 2 range's test shapes.
trait XeShapes {
    fn xe_pair(self, kinds: &'static [u32], first: &'static [u32], second: &'static [u32]) -> Diff;
    fn xe_owned(self, kind: u32, equal_too: bool) -> Diff;
    fn xe_start(self, setter: bool) -> Diff;
    fn xe_start_location(self) -> Diff;
    fn xe_for_ref(self) -> Diff;
    fn xe_canopy_set(self) -> Diff;
    fn xe_canopy_get(self) -> Diff;
    fn xe_package(self) -> Diff;
    fn xe_crimes(self) -> Diff;
    fn xe_scan(self, worn: &'static [u32]) -> Diff;
    fn xe_run_once(self, flags: bool) -> Diff;
    fn xe_with_block(self, kind: u32) -> Diff;
    fn xe_block_and(self, own: u32, values: &'static [u32]) -> Diff;
    fn xe_terminal_bytes(self) -> Diff;
}

impl XeShapes for Diff {
    /// (list, a, b) with an extra data of each of `kinds` placed or not.
    fn xe_pair(self, kinds: &'static [u32], first: &'static [u32], second: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * first.len() * second.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(first), Input::Of(second)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                for &kind in kinds {
                    place_kind(e, &w, case.word(0), kind);
                }
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list, value) for a setter that deletes the object the extra data holds: a placed one holds
    /// none, an object with a vtable, or (with `equal_too`) the value itself.
    fn xe_owned(self, kind: u32, equal_too: bool) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XD_VALUES.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XD_VALUES)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let x = place_kind(e, &w, case.word(0), kind);
                let held = match case.word(0) % 3 {
                    0 => 0,
                    2 if equal_too => case.word(1),
                    _ => xe_object(e),
                };
                xe_hold(e, x, kind, held);
                vec![w.list, case.word(1)]
            })
    }

    /// The starting position's rotation or location: (list, out, position) to read, with the three
    /// words to store for a setter.
    fn xe_start(self, setter: bool) -> Diff {
        let picks: &'static [u32] = if setter { &[0, 1, 2] } else { &[0] };
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * picks.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(picks)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x0f);
                let out = junk(e, 0x10);
                // The reference a new starting position is built from (its slot 0x1f4 answers).
                let position = xo_object(e, 0x40, 0x0f);
                let mut words = vec![w.list, out, position];
                if setter {
                    let k = case.word(1) as usize;
                    words.extend([XD_WORDS[k], XD_WORDS[k + 1], XD_WORDS[k + 3]]);
                }
                words
            })
    }

    /// `SetPackageStartLocation`: (list, location form or none, cell or none, a position, a float).
    fn xe_start_location(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 4 * XD_FLOATS.len())
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(XD_FLOATS),
            ])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x18);
                let pick = case.word(1);
                let form = if pick & 1 != 0 { 0x1234 } else { 0 };
                let cell = if pick & 2 != 0 { 0x5678 } else { 0 };
                let position = xd_block(e, 0x10, 0x18);
                vec![w.list, form, cell, position, case.word(2)]
            })
    }

    /// `SetStartingWorldOrCellForRef`: a reference whose `TESChildCell` answers no cell, a cell with
    /// a world space or one without ([`xe_cell`]), with an extra data of type 0x49 placed or not.
    fn xe_for_ref(self) -> Diff {
        self.extra_data_case()
            // The cell's interior bit (the game update family's), under `GetWorldSpace`.
            .goes_by_address(&[0x0042_5fd0])
            .max_cases(EXTRA_SEEDS.len() * 3)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 0x2000, 0x2010])])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x49);
                let cell = xe_cell(e, case.word(1));
                e.mem.set_u32(XE_CELL, cell);
                let reference = xe_object(e);
                let child_vtable = e.mem.alloc(0x10);
                e.mem.set_u32(child_vtable, XE_CELL_FN);
                e.mem.set_u32(reference + 0x18, child_vtable);
                vec![w.list, reference]
            })
    }

    /// `SetCanopyShadowMask`: (list, a state, a mask, where the rectangle goes).
    fn xe_canopy_set(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 6)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(&[0, 1, 0x8000_0000]),
                Input::Of(&[0, 0x1234]),
            ])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x0a);
                let rect_out = junk(e, 4);
                vec![w.list, case.word(1), case.word(2), rect_out]
            })
    }

    /// The canopy shadow mask's reader: (list, where the mask goes, where the rectangle goes).
    fn xe_canopy_get(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x0a);
                vec![w.list, junk(e, 4), junk(e, 4)]
            })
    }

    /// `SetPackageExtra`: no package, or one created or not, never to run or not, of type 1, 0x17,
    /// 0x18 or another; the index, target and flags drawn.
    fn xe_package(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 6)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, case| {
                let seed = case.word(0);
                let w = xd_world(e, seed);
                place_kind(e, &w, seed, 0x19);
                let mut d = Draw(seed.wrapping_mul(0x0041_c930) ^ case.word(1));
                let package = if case.word(1) == 0 {
                    0
                } else {
                    let package = xd_block(e, 0x40, 0x19);
                    let kind = [1u8, 0x17, 0x18, 0x42, 0x81][d.next(5) as usize];
                    e.mem.set_u8(package + 0x20, kind);
                    package
                };
                e.mem.set_u32(XE_PACKAGE_FLAGS, d.next(4));
                let index = [0, u32::MAX, 7][d.next(3) as usize];
                let target = XD_VALUES[d.next(5) as usize];
                let flags = [0, 1, 0xff].map(|_| [0, 1, 0x80][d.next(3) as usize]);
                vec![w.list, package, index, target, flags[0], flags[1], flags[2]]
            })
    }

    /// `RemovePlayerCrimeListExtra`: (list, word) with a crime list of none, or 1 to 3 nodes whose
    /// items are crimes or an empty one.
    fn xe_crimes(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 2)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 0x77])])
            .setup(|e, case| {
                let seed = case.word(0);
                let w = xd_world(e, seed);
                let x = place_kind(e, &w, seed, 0x35);
                {
                    let mut d = Draw(seed ^ 0x0041_cf30);
                    let n = d.next(4);
                    let mut next = 0;
                    for i in 0..n {
                        let node = e.mem.alloc(8);
                        let crime = if i == 1 && d.next(2) == 0 {
                            0
                        } else {
                            xd_block(e, 0x20, i)
                        };
                        e.mem.set_u32(node, crime);
                        e.mem.set_u32(node + 4, next);
                        next = node;
                    }
                    xe_hold(e, x, 0x35, next);
                }
                vec![w.list, case.word(1)]
            })
    }

    /// The two default scans: a list of 0 to 5 extra data of the types they allow, an owner, worn,
    /// JIP's keyed data and one they do not; JIP's three sites with their handlers in the seeds
    /// with the head site's.
    fn xe_scan(self, worn: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * worn.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(worn)])
            .setup(|e, case| {
                use engine_core::extend::{Owner, SiteSlot};
                let seed = case.word(0);
                let w = xd_world(e, seed);
                if w.jip >= 2 {
                    e.on_site(SiteSlot::new(Owner::Jip, 0x0041_d0f6), jip_owned_site);
                    e.on_site(SiteSlot::new(Owner::Jip, 0x0041_d212), jip_worn_site);
                    e.on_site(SiteSlot::new(Owner::Jip, 0x0041_d25a), jip_not_worn_site);
                }
                const KINDS: [u32; 13] = [
                    0x0d, 0x1c, 0x20, 0x24, 0x27, 0x2f, 0x30, 0x4a, 0x21, 0x16, 0x21, 0x27, 0x05,
                ];
                let mut d = Draw(seed.wrapping_mul(0x0041_d030) ^ 0x5ca7);
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(list, 0x0101_43e8);
                let vt = e.mem.u32(XD_VT);
                let mut next = 0;
                for _ in 0..d.next(6) {
                    // The last one first: a type the scans end at in only a few seeds.
                    let kind = KINDS[d.next(if seed % 4 == 3 { 13 } else { 12 }) as usize];
                    let x = extra_data(e, vt, kind, 0);
                    e.mem.set_u32(x + 8, next);
                    next = x;
                }
                e.mem.set_u32(list + 4, next);
                vec![list, case.word(1)]
            })
    }

    /// The run-once packages: (list, flag or package) with the type 0x1b extra data holding a list
    /// of 0 to 4 entries (a package or none, a flag byte; the package's time stamp's day and hours
    /// drawn about the bound) or an empty item; the second word a flag, or a package of the list or
    /// another.
    fn xe_run_once(self, flags: bool) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 5)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case| xe_run_once_world(e, case.word(0), case.word(1), flags))
    }

    /// (list, the address of three words) with an extra data of `kind` placed or not.
    fn xe_with_block(self, kind: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list, xd_block(e, 0x10, kind)]
            })
    }

    /// A constructor's block of junk and a word.
    fn xe_block_and(self, own: u32, values: &'static [u32]) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(values)])
            .setup(|e, case| {
                xd_stand_ins(e);
                vec![junk(e, 0x20), case.word(0)]
            })
    }

    /// A terminal state with each pair of its two bytes.
    fn xe_terminal_bytes(self) -> Diff {
        self.extra_data_case()
            .max_cases(16)
            .inputs(&[Input::Of(XE_BYTES), Input::Of(XE_BYTES)])
            .setup(|e, case| {
                xd_stand_ins(e);
                let x = junk(e, 0x10);
                e.mem.set_u8(x + 0xc, case.word(0) as u8);
                e.mem.set_u8(x + 0xd, case.word(1) as u8);
                vec![x]
            })
    }
}

/// JIP's handlers at the scans' three sites: noted, the type ends the scan.
fn jip_owned_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_d0f6, a);
    Some(1)
}

fn jip_worn_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_d212, a);
    Some(1)
}

fn jip_not_worn_site(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0041_d25a, a);
    Some(1)
}

#[test]
fn xe_set_activate_loop_sound() {
    Diff::new(entry!(
        0x0041_a6a0,
        extra_data::setters::set_activate_loop_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x87)
    .run()
    .assert_same();
}

#[test]
fn xe_set_sound() {
    Diff::new(entry!(
        0x0041_a800,
        extra_data::setters::set_sound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_sound_setter(0x4f)
    .run()
    .assert_same();
}

#[test]
fn xe_set_ghost() {
    Diff::new(entry!(
        0x0041_a960,
        extra_data::setters::set_ghost(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x1f, XE_FLAGS)
    .run()
    .assert_same();
}

#[test]
fn xe_set_worn() {
    Diff::new(entry!(
        0x0041_aa20,
        extra_data::setters::set_worn(u32, bool, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x16, 0x17], XE_FLAGS, XE_FLAGS)
    .run()
    .assert_same();
}

#[test]
fn xe_set_can_not_wear() {
    Diff::new(entry!(
        0x0041_ab70,
        extra_data::setters::set_can_not_wear(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3e, XE_FLAGS)
    .run()
    .assert_same();
}

#[test]
fn xe_set_seed() {
    Diff::new(entry!(0x0041_ac30, extra_data::setters::set_seed(u32, u8)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x31, XE_BYTES)
        .run()
        .assert_same();
}

#[test]
fn xe_set_package_start_location() {
    Diff::new(entry!(
        0x0041_ad00,
        extra_data::setters::set_package_start_location(u32, u32, u32, u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_start_location()
    .run()
    .assert_same();
}

#[test]
fn xe_remove_anim_ptr() {
    Diff::new(entry!(
        0x0041_adf0,
        extra_data::setters::remove_anim_ptr(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x10)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_anim_save() {
    Diff::new(entry!(
        0x0041_ae10,
        extra_data::setters::remove_anim_save(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x2d)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_light() {
    Diff::new(entry!(0x0041_ae30, extra_data::setters::remove_light(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x29)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_spell_effect_light() {
    Diff::new(entry!(
        0x0041_ae50,
        extra_data::setters::remove_spell_effect_light(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x40)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_lock_ptr() {
    Diff::new(entry!(
        0x0041_ae70,
        extra_data::setters::remove_lock_ptr(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x2a)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_teleport_ptr() {
    Diff::new(entry!(
        0x0041_ae90,
        extra_data::setters::remove_teleport_ptr(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x2b)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_container_changes() {
    Diff::new(entry!(
        0x0041_aeb0,
        extra_data::setters::remove_container_changes(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x15)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_ownership() {
    Diff::new(entry!(
        0x0041_aed0,
        extra_data::setters::remove_ownership(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x21)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_health() {
    Diff::new(entry!(0x0041_aef0, extra_data::setters::remove_health(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x25)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_count() {
    Diff::new(entry!(0x0041_af10, extra_data::setters::remove_count(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x24)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_poison() {
    Diff::new(entry!(0x0041_af30, extra_data::setters::remove_poison(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3f)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_script() {
    Diff::new(entry!(0x0041_af50, extra_data::setters::remove_script(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0d)
        .run()
        .assert_same();
}

#[test]
fn xe_clear_script_locals() {
    Diff::new(entry!(
        0x0041_afa0,
        extra_data::setters::clear_script_locals(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x0d)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_scale() {
    Diff::new(entry!(0x0041_afd0, extra_data::setters::remove_scale(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x30)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_ghost() {
    Diff::new(entry!(0x0041_aff0, extra_data::setters::remove_ghost(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x1f)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_worn() {
    Diff::new(entry!(
        0x0041_b010,
        extra_data::setters::remove_worn(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x16, 0x17], XE_FLAGS, &[0])
    .run()
    .assert_same();
}

#[test]
fn xe_remove_can_not_wear() {
    Diff::new(entry!(
        0x0041_b040,
        extra_data::setters::remove_can_not_wear(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x3e)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_package_start_location() {
    Diff::new(entry!(
        0x0041_b060,
        extra_data::setters::remove_package_start_location(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x18)
    .run()
    .assert_same();
}

#[test]
fn xe_starting_rotation() {
    Diff::new(entry!(0x0041_b080, extra_data::setters::starting_rotation(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xe_start(false)
        .run()
        .assert_same();
}

#[test]
fn xe_starting_location() {
    Diff::new(entry!(0x0041_b0d0, extra_data::setters::starting_location(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xe_start(false)
        .run()
        .assert_same();
}

#[test]
fn xe_set_starting_rotation() {
    Diff::new(entry!(
        0x0041_b120,
        extra_data::setters::set_starting_rotation(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_start(true)
    .run()
    .assert_same();
}

#[test]
fn xe_set_starting_location() {
    Diff::new(entry!(
        0x0041_b180,
        extra_data::setters::set_starting_location(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_start(true)
    .run()
    .assert_same();
}

#[test]
fn xe_set_starting_world_or_cell() {
    Diff::new(entry!(
        0x0041_b1e0,
        extra_data::setters::set_starting_world_or_cell(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x49, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_set_starting_world_or_cell_for_ref() {
    Diff::new(entry!(
        0x0041_b2a0,
        extra_data::setters::set_starting_world_or_cell_for_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_for_ref()
    .run()
    .assert_same();
}

#[test]
fn xe_starting_world_or_cell() {
    Diff::new(entry!(0x0041_b320, extra_data::setters::starting_world_or_cell(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x49)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_starting_world_or_cell() {
    Diff::new(entry!(
        0x0041_b350,
        extra_data::setters::remove_starting_world_or_cell(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x49)
    .run()
    .assert_same();
}

#[test]
fn xe_action_flags() {
    Diff::new(entry!(0x0041_b370, extra_data::setters::action_flags(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0e)
        .run()
        .assert_same();
}

#[test]
fn xe_has_action_flag() {
    Diff::new(entry!(0x0041_b3a0, extra_data::setters::has_action_flag(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x0e, XE_MASKS)
        .run()
        .assert_same();
}

#[test]
fn xe_set_action_flags() {
    Diff::new(entry!(
        0x0041_b3d0,
        extra_data::setters::set_action_flags(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0e, XE_ACTIONS)
    .run()
    .assert_same();
}

#[test]
fn xe_add_action_flags() {
    Diff::new(entry!(
        0x0041_b440,
        extra_data::setters::add_action_flags(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0e, XE_MASKS)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_action_flags() {
    Diff::new(entry!(
        0x0041_b470,
        extra_data::setters::remove_action_flags(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0e, XE_MASKS)
    .run()
    .assert_same();
}

#[test]
fn xe_set_action_ref() {
    Diff::new(entry!(
        0x0041_b4b0,
        extra_data::setters::set_action_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0e, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_action_ref() {
    Diff::new(entry!(0x0041_b520, extra_data::setters::action_ref(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0e)
        .run()
        .assert_same();
}

#[test]
fn xe_health_perc() {
    Diff::new(entry!(0x0041_b550, extra_data::setters::health_perc(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x7a)
        .run()
        .assert_same();
}

#[test]
fn xe_set_health_perc() {
    Diff::new(entry!(
        0x0041_b580,
        extra_data::setters::set_health_perc(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x7a, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xe_health_perc_new() {
    Diff::new(entry!(0x0041_b650, extra_data::setters::health_perc_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x20, 0x0041_b650)
        .run()
        .assert_same();
}

#[test]
fn xe_health_perc_delete() {
    Diff::new(entry!(0x0041_b680, extra_data::setters::health_perc_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xe_object_health() {
    Diff::new(entry!(0x0041_b6b0, extra_data::setters::object_health(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x56)
        .run()
        .assert_same();
}

#[test]
fn xe_set_object_health() {
    Diff::new(entry!(
        0x0041_b6e0,
        extra_data::setters::set_object_health(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x56, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xe_object_health_new() {
    Diff::new(entry!(0x0041_b790, extra_data::setters::object_health_new(u32, f32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xe_block_and(0x0041_b790, XD_FLOATS)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_object_health() {
    Diff::new(entry!(
        0x0041_b7c0,
        extra_data::setters::remove_object_health(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x56)
    .run()
    .assert_same();
}

#[test]
fn xe_set_cell_3d() {
    Diff::new(entry!(
        0x0041_b7e0,
        extra_data::cell_data::set_cell_3d(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x02, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_set_havok_world() {
    Diff::new(entry!(
        0x0041_b8d0,
        extra_data::cell_data::set_havok_world(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x01, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_havok_world() {
    Diff::new(entry!(0x0041_b9a0, extra_data::cell_data::havok_world(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x01)
        .run()
        .assert_same();
}

#[test]
fn xe_set_cell_mopp() {
    Diff::new(entry!(
        0x0041_ba60,
        extra_data::cell_data::set_cell_mopp(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x01, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_cell_mopp() {
    Diff::new(entry!(0x0041_bb10, extra_data::cell_data::cell_mopp(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x01)
        .run()
        .assert_same();
}

#[test]
fn xe_set_region_list() {
    Diff::new(entry!(
        0x0041_bbd0,
        extra_data::cell_data::set_region_list(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_owned(0x04, true)
    .run()
    .assert_same();
}

#[test]
fn xe_region_list() {
    Diff::new(entry!(0x0041_bce0, extra_data::cell_data::region_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x04)
        .run()
        .assert_same();
}

#[test]
fn xe_set_music_type() {
    Diff::new(entry!(
        0x0041_bd10,
        extra_data::cell_data::set_music_type(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x07, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_music_type() {
    Diff::new(entry!(0x0041_bde0, extra_data::cell_data::music_type(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x07)
        .run()
        .assert_same();
}

#[test]
fn xe_set_terminal_state() {
    Diff::new(entry!(
        0x0041_be10,
        extra_data::cell_data::set_terminal_state(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x50, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xe_terminal_state_new() {
    Diff::new(entry!(0x0041_bef0, extra_data::cell_data::terminal_state_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_block(0x20, 0x0041_bef0)
        .run()
        .assert_same();
}

#[test]
fn xe_terminal_state_empty() {
    Diff::new(entry!(0x0041_bf20, extra_data::cell_data::terminal_state_empty(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xe_terminal_bytes()
        .run()
        .assert_same();
}

#[test]
fn xe_terminal_state() {
    Diff::new(entry!(0x0041_bf50, extra_data::cell_data::terminal_state(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x50)
        .run()
        .assert_same();
}

#[test]
fn xe_set_lock_override() {
    Diff::new(entry!(
        0x0041_bf80,
        extra_data::cell_data::set_lock_override(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x50, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xe_lock_override() {
    Diff::new(entry!(0x0041_c060, extra_data::cell_data::lock_override(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x50)
        .run()
        .assert_same();
}

#[test]
fn xe_set_acoustic_space() {
    Diff::new(entry!(
        0x0041_c090,
        extra_data::cell_data::set_acoustic_space(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x81, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_acoustic_space() {
    Diff::new(entry!(0x0041_c160, extra_data::cell_data::acoustic_space(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x81)
        .run()
        .assert_same();
}

#[test]
fn xe_set_climate() {
    Diff::new(entry!(
        0x0041_c190,
        extra_data::cell_data::set_climate(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x08, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_climate() {
    Diff::new(entry!(0x0041_c260, extra_data::cell_data::climate(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x08)
        .run()
        .assert_same();
}

#[test]
fn xe_set_image_space() {
    Diff::new(entry!(
        0x0041_c290,
        extra_data::cell_data::set_image_space(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x59, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_image_space() {
    Diff::new(entry!(0x0041_c360, extra_data::cell_data::image_space(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x59)
        .run()
        .assert_same();
}

#[test]
fn xe_set_impact_swap() {
    Diff::new(entry!(
        0x0041_c390,
        extra_data::cell_data::set_impact_swap(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x8c, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_impact_swap() {
    Diff::new(entry!(0x0041_c460, extra_data::cell_data::impact_swap(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x8c)
        .run()
        .assert_same();
}

#[test]
fn xe_set_canopy_shadow_mask() {
    Diff::new(entry!(
        0x0041_c490,
        extra_data::cell_data::set_canopy_shadow_mask(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_canopy_set()
    .run()
    .assert_same();
}

#[test]
fn xe_canopy_shadow_mask() {
    Diff::new(entry!(0x0041_c580, extra_data::cell_data::canopy_shadow_mask(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xe_canopy_get()
        .run()
        .assert_same();
}

#[test]
fn xe_editor_id_new() {
    Diff::new(entry!(0x0041_c5e0, extra_data::cell_data::editor_id_new(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xe_block_and(0x0041_c5e0, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xe_editor_id_delete() {
    Diff::new(entry!(0x0041_c660, extra_data::cell_data::editor_id_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xe_editor_id_drop() {
    Diff::new(entry!(
        0x0041_c690,
        extra_data::cell_data::editor_id_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_block(0x20, 0x0041_c690)
    .run()
    .assert_same();
}

#[test]
fn xe_set_editor_id() {
    Diff::new(entry!(
        0x0041_c6f0,
        extra_data::cell_data::set_editor_id(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x06, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_editor_id_text() {
    Diff::new(entry!(0x0041_c7c0, extra_data::cell_data::editor_id_text(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x06)
        .run()
        .assert_same();
}

#[test]
fn xe_set_reference_pointer() {
    Diff::new(entry!(
        0x0041_c7f0,
        extra_data::cell_data::set_reference_pointer(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_reference_setter(0x1c)
    .run()
    .assert_same();
}

#[test]
fn xe_reference_pointer() {
    Diff::new(entry!(0x0041_c8d0, extra_data::cell_data::reference_pointer(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x1c)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_reference_pointer() {
    Diff::new(entry!(
        0x0041_c900,
        extra_data::cell_data::remove_reference_pointer(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x1c)
    .run()
    .assert_same();
}

#[test]
fn xe_set_package() {
    Diff::new(entry!(
        0x0041_c930,
        extra_data::packages::set_package(u32, u32, i32, u32, u8, u8, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_package()
    .run()
    .assert_same();
}

#[test]
fn xe_set_package_target() {
    Diff::new(entry!(
        0x0041_cab0,
        extra_data::packages::set_package_target(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x19, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_set_package_index() {
    Diff::new(entry!(
        0x0041_cae0,
        extra_data::packages::set_package_index(u32, i32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x19, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_package() {
    Diff::new(entry!(0x0041_cb10, extra_data::packages::package(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x19)
        .run()
        .assert_same();
}

#[test]
fn xe_package_index() {
    Diff::new(entry!(0x0041_cb40, extra_data::packages::package_index(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x19)
        .run()
        .assert_same();
}

#[test]
fn xe_package_action_complete() {
    Diff::new(entry!(0x0041_cba0, extra_data::packages::package_action_complete(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x19)
        .run()
        .assert_same();
}

#[test]
fn xe_set_package_action_complete() {
    Diff::new(entry!(
        0x0041_cbd0,
        extra_data::packages::set_package_action_complete(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x19, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xe_package_activated() {
    Diff::new(entry!(0x0041_cc00, extra_data::packages::package_activated(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x19)
        .run()
        .assert_same();
}

#[test]
fn xe_package_done_once() {
    Diff::new(entry!(0x0041_cc30, extra_data::packages::package_done_once(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x19)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_package() {
    Diff::new(entry!(
        0x0041_cc60,
        extra_data::packages::remove_package(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x19)
    .run()
    .assert_same();
}

#[test]
fn xe_set_trespass_package() {
    Diff::new(entry!(
        0x0041_cc90,
        extra_data::packages::set_trespass_package(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_owned(0x1a, false)
    .run()
    .assert_same();
}

#[test]
fn xe_trespass_package() {
    Diff::new(entry!(0x0041_cd70, extra_data::packages::trespass_package(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x1a)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_trespass_package() {
    Diff::new(entry!(
        0x0041_cda0,
        extra_data::packages::remove_trespass_package(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x1a)
    .run()
    .assert_same();
}

#[test]
fn xe_forget_trespass_package() {
    Diff::new(entry!(
        0x0041_ce10,
        extra_data::packages::forget_trespass_package(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x1a, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_add_to_player_crime_list() {
    Diff::new(entry!(
        0x0041_ce50,
        extra_data::packages::add_to_player_crime_list(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x35, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_player_crime_list() {
    Diff::new(entry!(0x0041_cf00, extra_data::packages::player_crime_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x35)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_player_crime_list() {
    Diff::new(entry!(
        0x0041_cf30,
        extra_data::packages::remove_player_crime_list(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_crimes()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xe_remove_leveled_item() {
    Diff::new(entry!(
        0x0041_d000,
        extra_data::packages::remove_leveled_item(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x2f)
    .run()
    .assert_same();
}

#[test]
fn xe_only_owner_defaults() {
    Diff::new(entry!(0x0041_d030, extra_data::packages::only_owner_defaults(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xe_scan(&[0])
        .run()
        .assert_same();
}

#[test]
fn xe_is_default_for_container() {
    Diff::new(entry!(0x0041_d120, extra_data::packages::is_default_for_container(u32, u8) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xe_scan(&[0, 1, 2])
        .run()
        .assert_same();
}

#[test]
fn xe_set_leveled_item_index() {
    Diff::new(entry!(
        0x0041_d280,
        extra_data::packages::set_leveled_item_index(u32, i32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x2f, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_set_leveled_item_default() {
    Diff::new(entry!(
        0x0041_d330,
        extra_data::packages::set_leveled_item_default(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x2f, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xe_leveled_item_index() {
    Diff::new(entry!(0x0041_d360, extra_data::packages::leveled_item_index(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2f)
        .run()
        .assert_same();
}

#[test]
fn xe_set_persistent_cell() {
    Diff::new(entry!(
        0x0041_d390,
        extra_data::packages::set_persistent_cell(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0c, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_persistent_cell() {
    Diff::new(entry!(0x0041_d460, extra_data::packages::persistent_cell(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0c)
        .run()
        .assert_same();
}

#[test]
fn xe_set_rag_doll_data() {
    Diff::new(entry!(
        0x0041_d490,
        extra_data::packages::set_rag_doll_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x14, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_set_rag_doll_data_from_copy() {
    Diff::new(entry!(
        0x0041_d5b0,
        extra_data::packages::set_rag_doll_data_from_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x14, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xe_rag_doll_data() {
    Diff::new(entry!(0x0041_d6d0, extra_data::packages::rag_doll_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x14)
        .run()
        .assert_same();
}

#[test]
fn xe_add_run_once_package() {
    Diff::new(entry!(
        0x0041_d700,
        extra_data::packages::add_run_once_package(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .max_cases(EXTRA_SEEDS.len() * 5 * XE_BYTES.len())
    .inputs(&[
        Input::Of(EXTRA_SEEDS),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(XE_BYTES),
    ])
    .setup(|e, case| {
        // The run-once world's list and a package of it (or one it lacks), with a flag byte.
        let mut words = xe_run_once_world(e, case.word(0), case.word(1), false);
        words.push(case.word(2));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn xe_prune_run_once_packages() {
    Diff::new(entry!(
        0x0041_d7b0,
        extra_data::packages::prune_run_once_packages(u32, i8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_run_once(true)
    .run()
    .assert_same();
}

#[test]
fn xe_package_time_stamp() {
    Diff::new(entry!(0x0041_d8a0, extra_data::packages::package_time_stamp(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x40, 0x0041_d8a0)
        .run()
        .assert_same();
}

#[test]
fn xe_is_in_run_once_packages() {
    Diff::new(entry!(0x0041_d8c0, extra_data::packages::is_in_run_once_packages(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xe_run_once(false)
        .run()
        .assert_same();
}

#[test]
fn xe_remove_run_once_packages() {
    Diff::new(entry!(
        0x0041_d930,
        extra_data::packages::remove_run_once_packages(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x1b)
    .run()
    .assert_same();
}

#[test]
fn xe_set_land_normal() {
    Diff::new(entry!(
        0x0041_d950,
        extra_data::packages::set_land_normal(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_with_block(0x13)
    .run()
    .assert_same();
}

#[test]
fn xe_enable_state_parent() {
    Diff::new(entry!(0x0041_da10, extra_data::packages::enable_state_parent(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x37)
        .run()
        .assert_same();
}

#[test]
fn xe_set_enable_state_parent() {
    Diff::new(entry!(
        0x0041_da40,
        extra_data::packages::set_enable_state_parent(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x37, XD_VALUES)
    .run()
    .assert_same();
}

// ---- The extra data family's part 3 range (`0041db00` to `004213c0`) ----------------------------

/// The master room search's visited set (the stand-ins keep it here): its count, then its keys.
const XP_VISITED: u32 = CONTROL + 0x700;
const XP_VISITED_MAX: u32 = 16;
/// How often the visited set was searched in this run, and the most a search may take: the
/// translation's searches over three references stay far below it, so a search that loops (a
/// visited mark missed) stops the run cleanly instead of overflowing the stack.
const XP_SEARCHES: u32 = CONTROL + 0x780;
const XP_SEARCHES_MAX: u32 = 64;

/// What the part 3 range calls by address in other units and only counts: the guards' add and
/// two-word method, the patrol data's destructor body, a simple list's destructor body, the strings'
/// copy and C string constructors and the visited set's destructor.
const XP_NOTED: &[u32] = &[0x0067_c670, 0x0046_ffb0, 0x0040_47f0, 0x0040_c0e0];

/// A constructor of a list extra data of type `K`: [`built`]'s, with the payload's three words
/// cleared (an empty inline list, no flags, no timer), as the classes' own constructors leave them.
fn built_list<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(XD_VT);
    e.mem.set_u32(a[0], vt);
    e.mem.set_u32(a[0] + 4, K);
    for offset in [8, 0xc, 0x10, 0x14] {
        e.mem.set_u32(a[0] + offset, 0);
    }
    ret(a[0])
}

/// `NiTMap::GetAt(key, &value)` (`0057c850`): true, with the value byte 1, for a key recorded; the
/// run stopped past [`XP_SEARCHES_MAX`] searches.
fn xp_visited_find(e: &mut Engine, a: &[u32]) -> Ret {
    let searches = e.mem.u32(XP_SEARCHES).wrapping_add(1);
    e.mem.set_u32(XP_SEARCHES, searches);
    assert!(
        searches <= XP_SEARCHES_MAX,
        "the master room search asked the visited set more than {XP_SEARCHES_MAX} times"
    );
    let n = e.mem.u32(XP_VISITED).min(XP_VISITED_MAX);
    if (0..n).any(|i| e.mem.u32(XP_VISITED + 4 + 4 * i) == a[1]) {
        e.mem.set_u8(a[2], 1);
        return ret(1);
    }
    ret(0)
}

/// `NiTMap::SetAt(key, value)` (`0084d310`): the key recorded.
fn xp_visited_insert(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(XP_VISITED);
    if n < XP_VISITED_MAX {
        e.mem.set_u32(XP_VISITED + 4 + 4 * n, a[1]);
        e.mem.set_u32(XP_VISITED, n + 1);
    }
    ret(0)
}

/// The part 3 range's stand-ins (`xd_stand_ins` holds them): the counted callees, the list extra
/// data's constructors of other units, the visited set and `PatrolRefData::Compare`
/// (whether the two data's first words differ in their low bit).
fn xp_stand_ins(e: &mut Engine) {
    for &addr in XP_NOTED {
        e.register(addr, noted);
    }
    e.register(0x0043_5950, built_list::<0x3a>);
    e.register(0x0043_5820, built_list::<0x78>);
    e.register(0x0043_58a0, built_list::<0x79>);
    e.register(0x0057_c850, xp_visited_find);
    e.register(0x0084_d310, xp_visited_insert);
    e.register(0x0067_c720, |e, a| {
        ret((e.mem.u32(a[0]) ^ e.mem.u32(a[1])) & 1)
    });
}

/// The words `words` (from +0xc) stored in the placed extra data of `kind` and in the one the
/// thread's cache holds for it (the world's decoy in some seeds), as [`xe_hold`] stores one.
fn xp_hold(e: &mut Engine, placed: u32, kind: u32, words: &[u32]) {
    let cached = xe_cached(e, kind);
    for x in [placed, cached] {
        if x != 0 {
            for (i, &word) in words.iter().enumerate() {
                e.mem.set_u32(x + 0xc + 4 * i as u32, word);
            }
        }
    }
}

/// A block of `n` zero bytes.
fn xp_zeros(e: &mut Engine, n: u32) -> u32 {
    let x = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(x + i, 0);
    }
    x
}

/// A chain of list nodes holding `items`: the first node's two words (its item and next), what an
/// inline head holds; two zeros for none.
fn xp_nodes(e: &mut Engine, items: &[u32]) -> [u32; 2] {
    let mut next = 0;
    for &item in items.iter().skip(1).rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    [items.first().copied().unwrap_or(0), next]
}

/// The references a list holds and the setters are given: none, then three.
const XP_REFS: &[u32] = &[0, 0x11, 0x22, 0x33];

/// A reference list of up to four of [`XP_REFS`]' non-null ones (repeats too).
fn xp_ref_words(e: &mut Engine, d: &mut Draw) -> [u32; 2] {
    let items: Vec<u32> = (0..d.next(5))
        .map(|_| XP_REFS[1 + d.next(3) as usize])
        .collect();
    xp_nodes(e, &items)
}

/// A list of up to four entries (8 bytes each: one of [`XP_REFS`]' non-null references, then a delay
/// for type 0x53, flags for the others), one of them null in some seeds (the walks' stop).
fn xp_entry_words(e: &mut Engine, d: &mut Draw, kind: u32) -> [u32; 2] {
    let n = d.next(5) as usize;
    let mut items: Vec<u32> = (0..n)
        .map(|_| {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, XP_REFS[1 + d.next(3) as usize]);
            let word = if kind == 0x53 {
                XD_FLOATS[d.next(6) as usize]
            } else {
                [1, 2, 3, 0x10][d.next(4) as usize]
            };
            e.mem.set_u32(entry + 4, word);
            entry
        })
        .collect();
    if n > 1 && d.next(3) == 0 {
        items[d.next(n as u32) as usize] = 0;
    }
    xp_nodes(e, &items)
}

/// A room data (0x20 bytes): its master flag (1, 2 or 0x80) in some seeds, a room list of up to
/// three of `rooms`.
fn xp_room_block(e: &mut Engine, d: &mut Draw, rooms: &[u32]) -> u32 {
    let data = xp_zeros(e, 0x20);
    // A master in a quarter of the blocks (the draw as before, so the searches still meet a master
    // deeper down), its byte 1, 2 or 0x80 by the block's address.
    let master = [1, 2, 0x80][(data >> 5) as usize % 3];
    e.mem
        .set_u8(data + 0x10, if d.next(4) == 0 { master } else { 0 });
    let items: Vec<u32> = (0..d.next(4))
        .map(|_| rooms[d.next(rooms.len() as u32) as usize])
        .collect();
    let [item, next] = xp_nodes(e, &items);
    e.mem.set_u32(data + 8, item);
    e.mem.set_u32(data + 0xc, next);
    // The portal list (+0) of the same references.
    let [item, next] = xp_nodes(e, &items[..items.len().min(2)]);
    e.mem.set_u32(data, item);
    e.mem.set_u32(data + 4, next);
    data
}

/// An extra data of `kind` holding `payload` put at the head of the list at `list`, its bit set.
fn xp_add_to(e: &mut Engine, list: u32, kind: u32, payload: u32) {
    let vt = e.mem.u32(XD_VT);
    let x = xp_zeros(e, 0x20);
    for (k, word) in [vt, kind, e.mem.u32(list + 4), payload]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(x + 4 * k as u32, word);
    }
    e.mem.set_u32(list + 4, x);
    let flags = e.mem.u8(list + 8 + (kind >> 3)) | (1 << (kind & 7));
    e.mem.set_u8(list + 8 + (kind >> 3), flags);
}

/// Three references for the room searches: each a zeroed block whose extra list (+0x44) holds, in
/// some seeds, a room (type 0x79) and room data (0x7b) whose room list names the three (itself
/// too), so the search meets a master, a cycle, or neither.
fn xp_references(e: &mut Engine, d: &mut Draw) -> Vec<u32> {
    let refs: Vec<u32> = (0..3).map(|_| xp_zeros(e, 0x80)).collect();
    for &r in &refs {
        let list = r + 0x44;
        e.mem.set_u32(list, 0x0101_43e8);
        if d.next(4) != 0 {
            let room = xp_zeros(e, 0x10);
            xp_add_to(e, list, 0x79, room);
        }
        if d.next(4) != 0 {
            let data = xp_room_block(e, d, &refs);
            xp_add_to(e, list, 0x7b, data);
        }
    }
    refs
}

/// The world for the room searches: the references, and the world's list with room data naming
/// them (placed or not).
fn xp_rooms_world(e: &mut Engine, seed: u32) -> (ExtraWorld, Vec<u32>) {
    let w = xd_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x6c07_8965) ^ 0x0042_08b0);
    let refs = xp_references(e, &mut d);
    let placed = place_kind(e, &w, seed, 0x7b);
    let data = xp_room_block(e, &mut d, &refs);
    xp_hold(e, placed, 0x7b, &[data]);
    (w, refs)
}

/// Data blocks for the compares, by `variant`: 0 none, 1 one, 2 a copy of it, 3 one differing in
/// its last compared word (for a room: its master flag), 4 one differing in its first (a room: its
/// second room), 5 a room with one room fewer.
fn xp_compare_data(e: &mut Engine, words: u32, variant: u32) -> u32 {
    if variant == 0 {
        return 0;
    }
    let data = xp_zeros(e, 0x20);
    if words == 0 {
        // A room data: master flag 1 (2 in the one differing there, so a compare of the flags as
        // booleans shows), rooms 0x11 then 0x22.
        let rooms: &[u32] = match variant {
            4 => &[0x11, 0x33],
            5 => &[0x11],
            _ => &[0x11, 0x22],
        };
        let [item, next] = xp_nodes(e, rooms);
        e.mem.set_u32(data + 8, item);
        e.mem.set_u32(data + 0xc, next);
        e.mem.set_u8(data + 0x10, if variant == 3 { 2 } else { 1 });
        return data;
    }
    for i in 0..words {
        e.mem.set_u32(data + 4 * i, 0x100 + 2 * i);
    }
    match variant {
        3 => e.mem.set_u32(data + 4 * (words - 1), 0x7777),
        4 => e.mem.set_u32(data, 0x101),
        _ => {}
    }
    data
}

/// The flags a scalar deleting destructor is given.
const XP_DELETE_FLAGS: &[u32] = &[0, 1, 2, 3];

/// The bytes an enable state parent's flags (+0x10) hold in the flag tests: none, each of the low
/// three bits alone, all but bit 0, all.
const XP_FLAG_BYTES: &[u32] = &[0, 1, 2, 4, 0xfe, 0xff];

/// The enable state parent's flag tests over each of [`XP_FLAG_BYTES`].
trait XpFlags {
    fn xp_flag_getter(self, kind: u32) -> Diff;
    fn xp_flag_leaf(self, own: u32) -> Diff;
    fn xp_flag_leaf_set(self, own: u32) -> Diff;
}

impl XpFlags for Diff {
    /// (list) with the extra data of `kind` placed or not, its byte at +0x10 (and the cached
    /// entry's) one of [`XP_FLAG_BYTES`] by seed.
    fn xp_flag_getter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let byte = XP_FLAG_BYTES[(case.word(0) % 6) as usize] as u8;
                for x in [placed, xe_cached(e, kind)] {
                    if x != 0 {
                        e.mem.set_u8(x + 0x10, byte);
                    }
                }
                vec![w.list]
            })
    }

    /// (extra data) whose byte at +0x10 is each of [`XP_FLAG_BYTES`].
    fn xp_flag_leaf(self, own: u32) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(XP_FLAG_BYTES)])
            .setup(|e, case| {
                xd_stand_ins(e);
                let x = xd_block(e, 0x20, 0x5a);
                e.mem.set_u8(x + 0x10, case.word(0) as u8);
                vec![x]
            })
    }

    /// (extra data, value) whose byte at +0x10 is each of [`XP_FLAG_BYTES`], the value each flag.
    fn xp_flag_leaf_set(self, own: u32) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(XP_FLAG_BYTES.len() * XE_FLAGS.len())
            .inputs(&[Input::Of(XP_FLAG_BYTES), Input::Of(XE_FLAGS)])
            .setup(|e, case| {
                xd_stand_ins(e);
                let x = xd_block(e, 0x20, 0x5a);
                e.mem.set_u8(x + 0x10, case.word(0) as u8);
                vec![x, case.word(1)]
            })
    }
}

/// The part 3 range's test shapes.
trait XpShapes {
    fn xp_on(self, n: u32, own: u32, values: &'static [u32]) -> Diff;
    fn xp_list(self, kind: u32, second: &'static [u32]) -> Diff;
    fn xp_list_flag(self, kind: u32) -> Diff;
    fn xp_entries(self, kind: u32, second: &'static [u32]) -> Diff;
    fn xp_entries_flag(self, kind: u32) -> Diff;
    fn xp_delay(self) -> Diff;
    fn xp_dropped(self) -> Diff;
    fn xp_decal(self) -> Diff;
    fn xp_data_word(self, kind: u32, words: u32) -> Diff;
    fn xp_set_data_word(self) -> Diff;
    fn xp_room_data(self, second: &'static [u32]) -> Diff;
    fn xp_room_data_only(self) -> Diff;
    fn xp_master(self) -> Diff;
    fn xp_find_master(self) -> Diff;
    fn xp_portal_word(self) -> Diff;
    fn xp_compare(self, words: u32) -> Diff;
    fn xp_drop(self, payload: u32, flags: bool) -> Diff;
}

impl XpShapes for Diff {
    /// (block, value) for a function the family does in place where its callers call it.
    fn xp_on(self, n: u32, own: u32, values: &'static [u32]) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(values)])
            .setup(move |e, case| {
                xd_stand_ins(e);
                vec![xd_block(e, n, 0x5a), case.word(0)]
            })
    }

    /// (list, item) with a reference list held by the extra data of `kind`, placed or not.
    fn xp_list(self, kind: u32, second: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * second.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(second)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let mut d = Draw(case.word(0).wrapping_mul(0x2f6b_6f5d) ^ kind);
                let words = xp_ref_words(e, &mut d);
                xp_hold(e, placed, kind, &words);
                vec![w.list, case.word(1)]
            })
    }

    /// (list, reference, add) with a reference list held by the extra data of `kind`.
    fn xp_list_flag(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XP_REFS.len() * 2)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(XP_REFS),
                Input::Of(XE_FLAGS),
            ])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let mut d = Draw(case.word(0).wrapping_mul(0x2f6b_6f5d) ^ kind);
                let words = xp_ref_words(e, &mut d);
                xp_hold(e, placed, kind, &words);
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list, reference) with a list of entries held by the extra data of `kind`.
    fn xp_entries(self, kind: u32, second: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * second.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(second)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let mut d = Draw(case.word(0).wrapping_mul(0x3c6e_f372) ^ kind);
                let words = xp_entry_words(e, &mut d, kind);
                xp_hold(e, placed, kind, &words);
                vec![w.list, case.word(1)]
            })
    }

    /// (list, reference, set) with a list of reflect entries held by the extra data of `kind`.
    fn xp_entries_flag(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XP_REFS.len() * 2)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(XP_REFS),
                Input::Of(XE_FLAGS),
            ])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let mut d = Draw(case.word(0).wrapping_mul(0x3c6e_f372) ^ kind);
                let words = xp_entry_words(e, &mut d, kind);
                xp_hold(e, placed, kind, &words);
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list, reference, delay) with the activate parents' entries.
    fn xp_delay(self) -> Diff {
        self.extra_data_case()
            .max_cases(256)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(XP_REFS),
                Input::Of(XD_FLOATS),
            ])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x53);
                let mut d = Draw(case.word(0).wrapping_mul(0x3c6e_f372) ^ 0x53);
                let words = xp_entry_words(e, &mut d, 0x53);
                xp_hold(e, placed, 0x53, &words);
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list) with a dropped item list of references whose base forms have type 0x28 or another,
    /// a null item among them in some seeds.
    fn xp_dropped(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x3a);
                let mut d = Draw(case.word(0).wrapping_mul(0x5bd1_e995) ^ 0x0041_df00);
                let items: Vec<u32> = (0..d.next(5))
                    .map(|_| {
                        if d.next(5) == 0 {
                            return 0;
                        }
                        let form = xp_zeros(e, 0x10);
                        e.mem
                            .set_u8(form + 4, [0x28, 0x29, 0x1f, 0xa8][d.next(4) as usize]);
                        let reference = xp_zeros(e, 0x40);
                        e.mem.set_u32(reference + 0x20, form);
                        reference
                    })
                    .collect();
                let words = xp_nodes(e, &items);
                xp_hold(e, placed, 0x3a, &words);
                vec![w.list]
            })
    }

    /// (list, reference, intersection, normal) for the decal list's adder.
    fn xp_decal(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XD_VALUES.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XD_VALUES)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x57);
                // The decal list (+0xc): up to three entries of [`XR_REFS`].
                let mut d = Draw(case.word(0) ^ 0x57);
                let n = d.next(4);
                let items = xr_items(e, &mut d, n, 0x1c);
                let words = xp_nodes(e, &items);
                xp_hold(e, placed, 0x57, &words);
                vec![w.list, case.word(1), junk(e, 0xc), junk(e, 0xc)]
            })
    }

    /// (list, index) with the data (`words` words) of the extra data of `kind`, or none.
    fn xp_data_word(self, kind: u32, words: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 3)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2])])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), kind);
                let data = if case.word(0) % 5 == 0 {
                    0
                } else {
                    xd_block(e, 4 * words, kind)
                };
                xp_hold(e, placed, kind, &[data]);
                let index = [0, 1, words - 1][case.word(1) as usize];
                vec![w.list, index]
            })
    }

    /// (list, reference, index) with the occlusion plane data, or none.
    fn xp_set_data_word(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XD_VALUES.len() * 2)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(XD_VALUES),
                Input::Of(&[0, 3]),
            ])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x76);
                let data = if case.word(0) % 3 == 0 {
                    0
                } else {
                    xd_block(e, 0x10, 0x76)
                };
                xp_hold(e, placed, 0x76, &[data]);
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list, value) with room data naming references, placed or not.
    fn xp_room_data(self, second: &'static [u32]) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * second.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(second)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x7b);
                let mut d = Draw(case.word(0).wrapping_mul(0x6c07_8965) ^ 0x7b);
                let data = xp_room_block(e, &mut d, &XP_REFS[1..]);
                xp_hold(e, placed, 0x7b, &[data]);
                vec![w.list, case.word(1)]
            })
    }

    /// (list) with room data, placed or not.
    fn xp_room_data_only(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x7b);
                let mut d = Draw(case.word(0).wrapping_mul(0x6c07_8965) ^ 0x7b);
                let data = xp_room_block(e, &mut d, &XP_REFS[1..]);
                xp_hold(e, placed, 0x7b, &[data]);
                vec![w.list]
            })
    }

    /// (list) in the room searches' world.
    fn xp_master(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| {
                let (w, _) = xp_rooms_world(e, case.word(0));
                vec![w.list]
            })
    }

    /// (list, visited set) in the room searches' world, the set empty or holding the first
    /// reference.
    fn xp_find_master(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 2)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Flag])
            .setup(|e, case| {
                let (w, refs) = xp_rooms_world(e, case.word(0));
                let visited = junk(e, 0x10);
                let n = case.word(1) & 1;
                e.mem.set_u32(XP_VISITED, n);
                e.mem.set_u32(XP_VISITED + 4, refs[0]);
                vec![w.list, visited]
            })
    }

    /// (list, index, reference) in the room searches' world, with the portal data and the portal
    /// (a 0x110-byte block) placed or not.
    fn xp_portal_word(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 3 * 4)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 2, 3]),
            ])
            .setup(|e, case| {
                let seed = case.word(0);
                let (w, refs) = xp_rooms_world(e, seed);
                let placed = place_kind(e, &w, seed, 0x77);
                let data = if seed % 3 == 0 {
                    0
                } else {
                    xd_block(e, 8, 0x77)
                };
                xp_hold(e, placed, 0x77, &[data]);
                let placed = place_kind(e, &w, seed, 0x78);
                let portal = if seed % 4 == 1 { 0 } else { xp_zeros(e, 0x110) };
                xp_hold(e, placed, 0x78, &[portal]);
                let reference = match case.word(2) {
                    0 => 0,
                    i => refs[i as usize - 1],
                };
                vec![w.list, case.word(1), reference]
            })
    }

    /// (this, other): two extra data whose data are none, alike or different
    /// ([`xp_compare_data`]; `words` 0 for room data).
    fn xp_compare(self, words: u32) -> Diff {
        self.extra_data_case()
            .max_cases(36)
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5]),
                Input::Of(&[0, 1, 2, 3, 4, 5]),
            ])
            .setup(move |e, case| {
                xd_world(e, 3);
                let this = junk(e, 0x20);
                let data = xp_compare_data(e, words, case.word(0));
                e.mem.set_u32(this + 0xc, data);
                let that = junk(e, 0x20);
                let data = xp_compare_data(e, words, case.word(1));
                e.mem.set_u32(that + 0xc, data);
                vec![this, that]
            })
    }

    /// (object, flags) or (object) for a destructor: an extra data holding none or data (`payload`
    /// 0 a block, 1 an object with a vtable, 2 room data).
    fn xp_drop(self, payload: u32, flags: bool) -> Diff {
        let inputs = if flags {
            vec![Input::Of(&[0, 1, 2, 3]), Input::Of(XP_DELETE_FLAGS)]
        } else {
            vec![Input::Of(&[0, 1, 2, 3])]
        };
        self.extra_data_case()
            .inputs(&inputs)
            .setup(move |e, case| {
                xd_world(e, 3);
                let object = junk(e, 0x20);
                let held = if case.word(0) == 0 {
                    0
                } else {
                    match payload {
                        0 => xd_block(e, 0x20, 0x6f),
                        1 => xe_object(e),
                        _ => {
                            let mut d = Draw(case.word(0));
                            xp_room_block(e, &mut d, &XP_REFS[1..])
                        }
                    }
                };
                e.mem.set_u32(object + 0xc, held);
                let mut words = vec![object];
                if flags {
                    words.push(case.word(1));
                }
                words
            })
    }
}

/// The master room search (`00420950`) walked as the exe walks it, noting in `reached` a visited
/// reference passed over and a reference whose search found nothing with another reference after
/// it. The lookup and the master flag are the translations' (`00410220`, `00420810`).
fn xp_master_walk(
    e: &mut Engine,
    list: u32,
    visited: &mut Vec<u32>,
    reached: &mut std::collections::BTreeSet<String>,
    depth: u32,
) -> u32 {
    let extra = e.call(0x0041_0220, &args![list, 0x7bu32]).u32();
    if extra == 0 || depth > 8 {
        return 0;
    }
    let rooms = e.mem.u32(extra + 0xc).wrapping_add(8);
    let mut node = rooms;
    while node != 0 && e.mem.u32(node) != 0 {
        let room = e.mem.u32(node);
        if e.call(0x0042_0810, &args![room + 0x44]).bool() {
            return room;
        }
        node = e.mem.u32(node + 4);
    }
    let mut node = rooms;
    while node != 0 && e.mem.u32(node) != 0 {
        let room = e.mem.u32(node);
        if visited.contains(&room) {
            reached.insert("a visited reference passed over".to_string());
        } else {
            visited.push(room);
            let found = xp_master_walk(e, room + 0x44, visited, reached, depth + 1);
            if found != 0 {
                return found;
            }
            let next = e.mem.u32(node + 4);
            if next != 0 && e.mem.u32(next) != 0 {
                reached.insert("a search that found nothing, a reference after it".to_string());
            }
        }
        node = e.mem.u32(node + 4);
    }
    0
}

/// The part 3 range's worlds reach what its functions branch on (run as the translations, every
/// miss listed at once): a reference list that holds the item or not and that a removal empties, an
/// activate parent found or not and emptied, a reflect entry whose last flag is cleared, a null entry
/// that ends a walk, the master room search's three outcomes (none, a room of the list, a room
/// found deeper) and a portal given its first and second room.
#[test]
fn the_part_3_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    // Whether the list at the extra data of `kind` (the lookup's) holds `item`, and its extra data.
    fn held(e: &mut Engine, list: u32, kind: u32, item: u32) -> (u32, bool) {
        let extra = e.call(0x0041_0220, &args![list, kind]).u32();
        let mut node = if extra == 0 { 0 } else { extra + 0xc };
        let mut found = false;
        for _ in 0..64 {
            if node == 0 {
                break;
            }
            found |= e.mem.u32(node) == item;
            node = e.mem.u32(node + 4);
        }
        (extra, found)
    }
    for &seed in EXTRA_SEEDS {
        for &item in &XP_REFS[1..] {
            for (adder, remover, kind) in [
                (0x0041_dcd0u32, 0x0041_dda0u32, 0x38u32),
                (0x0041_e000, 0x0041_e0d0, 0x3a),
                (0x0041_e530, 0x0041_e600, 0x52),
            ] {
                let mut e = Engine::new_untyped_for_test();
                let w = xd_world(&mut e, seed);
                let placed = place_kind(&mut e, &w, seed, kind);
                let mut d = Draw(seed.wrapping_mul(0x2f6b_6f5d) ^ kind);
                let words = xp_ref_words(&mut e, &mut d);
                xp_hold(&mut e, placed, kind, &words);
                let (extra, holds) = held(&mut e, w.list, kind, item);
                reached.insert(format!("list there {}, holds {holds}", extra != 0));
                e.call(adder, &args![w.list, item]);
                if extra != 0 {
                    let deletes = e.mem.u32(extra + EXTRA_DELETES);
                    e.call(remover, &args![w.list, item]);
                    let emptied = e.mem.u32(extra + EXTRA_DELETES) != deletes;
                    reached.insert(format!("removal emptied {emptied}"));
                }
            }
            // The activate parents: found or not, and the last one removed.
            let mut e = Engine::new_untyped_for_test();
            let w = xd_world(&mut e, seed);
            let placed = place_kind(&mut e, &w, seed, 0x53);
            let mut d = Draw(seed.wrapping_mul(0x3c6e_f372) ^ 0x53);
            let words = xp_entry_words(&mut e, &mut d, 0x53);
            xp_hold(&mut e, placed, 0x53, &words);
            let entry = e.call(0x0041_e7b0, &args![w.list, item]).u32();
            reached.insert(format!("activate parent found {}", entry != 0));
            let extra = e.call(0x0041_0220, &args![w.list, 0x53u32]).u32();
            if entry != 0 && extra != 0 {
                let deletes = e.mem.u32(extra + EXTRA_DELETES);
                e.call(0x0041_e960, &args![w.list, item]);
                let emptied = e.mem.u32(extra + EXTRA_DELETES) != deletes;
                reached.insert(format!("activate parents emptied {emptied}"));
            }
            // A reflect entry (the reflected and the reflector lists): the first for the reference (up
            // to a null entry), its flags.
            for kind in [0x65u32, 0x66] {
                let mut e = Engine::new_untyped_for_test();
                let w = xd_world(&mut e, seed);
                let placed = place_kind(&mut e, &w, seed, kind);
                let mut d = Draw(seed.wrapping_mul(0x3c6e_f372) ^ kind);
                let words = xp_entry_words(&mut e, &mut d, kind);
                xp_hold(&mut e, placed, kind, &words);
                let extra = e.call(0x0041_0220, &args![w.list, kind]).u32();
                let mut node = if extra == 0 { 0 } else { extra + 0xc };
                while node != 0 {
                    let entry = e.mem.u32(node);
                    if entry == 0 {
                        let more = e.mem.u32(node + 4) != 0;
                        reached.insert(format!("a null entry with more after {more}"));
                        break;
                    }
                    if e.mem.u32(entry) == item {
                        let flags = e.mem.u32(entry + 4);
                        reached.insert(format!("reflect flags {}", flags.min(4)));
                        break;
                    }
                    node = e.mem.u32(node + 4);
                }
            }
        }
        // The reflect flags' clears: the last entry removed, the list emptied and its extra data
        // deleted, or not.
        for (setter, kind) in [
            (0x0041_f1a0u32, 0x66u32),
            (0x0041_f330, 0x66),
            (0x0041_f4c0, 0x65),
            (0x0041_f650, 0x65),
        ] {
            for &item in &XP_REFS[1..] {
                let mut e = Engine::new_untyped_for_test();
                let w = xd_world(&mut e, seed);
                let placed = place_kind(&mut e, &w, seed, kind);
                let mut d = Draw(seed.wrapping_mul(0x3c6e_f372) ^ kind);
                let words = xp_entry_words(&mut e, &mut d, kind);
                xp_hold(&mut e, placed, kind, &words);
                let extra = e.call(0x0041_0220, &args![w.list, kind]).u32();
                if extra == 0 {
                    continue;
                }
                let deletes = e.mem.u32(extra + EXTRA_DELETES);
                e.call(setter, &args![w.list, item, 0u32]);
                let emptied = e.mem.u32(extra + EXTRA_DELETES) != deletes;
                reached.insert(format!("reflect list emptied {emptied}"));
            }
        }
        // The master room search, walked here as the exe walks it (the lookup and the master flag
        // as the translations answer them): a visited reference passed over, and a reference whose
        // search found nothing with another after it.
        for preload in [false, true] {
            let mut e = Engine::new_untyped_for_test();
            let (w, refs) = xp_rooms_world(&mut e, seed);
            let mut visited: Vec<u32> = if preload { vec![refs[0]] } else { Vec::new() };
            xp_master_walk(&mut e, w.list, &mut visited, &mut reached, 0);
        }
        // The master room search.
        let mut e = Engine::new_untyped_for_test();
        let (w, _) = xp_rooms_world(&mut e, seed);
        let master = e.call(0x0042_08b0, &args![w.list]).u32();
        let (_, direct) = {
            let extra = e.call(0x0041_0220, &args![w.list, 0x7bu32]).u32();
            let data = if extra == 0 {
                0
            } else {
                e.mem.u32(extra + 0xc)
            };
            if data == 0 {
                (0, false)
            } else {
                let mut node = data + 8;
                let mut found = false;
                while node != 0 {
                    found |= e.mem.u32(node) == master;
                    node = e.mem.u32(node + 4);
                }
                (data, found)
            }
        };
        reached.insert(match (master, direct) {
            (0, _) => "no master room".to_string(),
            (_, true) => "a master room of the list".to_string(),
            (_, false) => "a master room found deeper".to_string(),
        });
        // The portal's two rooms.
        for index in 0..2u32 {
            for reference in 1..4usize {
                let mut e = Engine::new_untyped_for_test();
                let (w, refs) = xp_rooms_world(&mut e, seed);
                let placed = place_kind(&mut e, &w, seed, 0x78);
                let portal = xp_zeros(&mut e, 0x110);
                xp_hold(&mut e, placed, 0x78, &[portal]);
                e.call(0x0042_0a60, &args![w.list, index, refs[reference - 1]]);
                let room = e.mem.u32(portal + 0xfc + 4 * index);
                if room != 0 {
                    reached.insert(format!("portal room {index} given"));
                }
            }
        }
    }
    let mut wanted: Vec<String> = Vec::new();
    for (there, holds) in [(true, true), (true, false), (false, false)] {
        wanted.push(format!("list there {there}, holds {holds}"));
    }
    for flag in [true, false] {
        wanted.push(format!("removal emptied {flag}"));
        wanted.push(format!("activate parent found {flag}"));
        wanted.push(format!("activate parents emptied {flag}"));
        wanted.push(format!("a null entry with more after {flag}"));
    }
    for flags in [1, 2, 3] {
        wanted.push(format!("reflect flags {flags}"));
    }
    for flag in [true, false] {
        wanted.push(format!("reflect list emptied {flag}"));
    }
    wanted.push("a visited reference passed over".to_string());
    wanted.push("a search that found nothing, a reference after it".to_string());
    for name in [
        "no master room",
        "a master room of the list",
        "a master room found deeper",
        "portal room 0 given",
        "portal room 1 given",
    ] {
        wanted.push(name.to_string());
    }
    let missed: Vec<&String> = wanted.iter().filter(|n| !reached.contains(*n)).collect();
    assert!(missed.is_empty(), "no seed reaches {missed:?}: {reached:?}");
}

#[test]
fn xp_parent_flag_0() {
    Diff::new(entry!(0x0041_db00, extra_data::links::parent_flag_0(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_flag_getter(0x37)
        .run()
        .assert_same();
}

#[test]
fn xp_parent_flags_bit_0() {
    Diff::new(entry!(0x0041_db30, extra_data::links::parent_flags_bit_0(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_flag_leaf(0x0041_db30)
        .run()
        .assert_same();
}

#[test]
fn xp_set_parent_flag_0() {
    Diff::new(entry!(
        0x0041_db50,
        extra_data::links::set_parent_flag_0(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x37, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xp_set_parent_flags_bit_0() {
    Diff::new(entry!(
        0x0041_db80,
        extra_data::links::set_parent_flags_bit_0(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_flag_leaf_set(0x0041_db80)
    .run()
    .assert_same();
}

#[test]
fn xp_should_pop_in_when_enabled_by_parent() {
    Diff::new(
        entry!(0x0041_dbd0, extra_data::links::should_pop_in_when_enabled_by_parent(u32) -> bool),
    )
    .goes_by_address(BATCH_NATIVES)
    .xp_flag_getter(0x37)
    .run()
    .assert_same();
}

#[test]
fn xp_parent_flags_bit_1() {
    Diff::new(entry!(0x0041_dc00, extra_data::links::parent_flags_bit_1(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_flag_leaf(0x0041_dc00)
        .run()
        .assert_same();
}

#[test]
fn xp_parent_flag_2() {
    Diff::new(entry!(0x0041_dc20, extra_data::links::parent_flag_2(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_flag_getter(0x37)
        .run()
        .assert_same();
}

#[test]
fn xp_parent_flags_bit_2() {
    Diff::new(entry!(0x0041_dc50, extra_data::links::parent_flags_bit_2(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_flag_leaf(0x0041_dc50)
        .run()
        .assert_same();
}

#[test]
fn xp_set_parent_flags() {
    Diff::new(entry!(
        0x0041_dc70,
        extra_data::links::set_parent_flags(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x37, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xp_enable_children() {
    Diff::new(entry!(0x0041_dca0, extra_data::links::enable_children(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x38)
        .run()
        .assert_same();
}

#[test]
fn xp_add_enable_child() {
    Diff::new(entry!(
        0x0041_dcd0,
        extra_data::links::add_enable_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x38, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_remove_enable_child() {
    Diff::new(entry!(
        0x0041_dda0,
        extra_data::links::remove_enable_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x38, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_item_dropper() {
    Diff::new(entry!(0x0041_de00, extra_data::links::item_dropper(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x39)
        .run()
        .assert_same();
}

#[test]
fn xp_add_dropped_item() {
    Diff::new(entry!(
        0x0041_de40,
        extra_data::links::add_dropped_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x39, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_first_dropped_of_type_28() {
    Diff::new(entry!(0x0041_df00, extra_data::links::first_dropped_of_type_28(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_dropped()
        .run()
        .assert_same();
}

#[test]
fn xp_dropped_item_list() {
    Diff::new(entry!(0x0041_df90, extra_data::links::dropped_item_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3a)
        .run()
        .assert_same();
}

#[test]
fn xp_remove_dropped_item_list() {
    Diff::new(entry!(
        0x0041_dfd0,
        extra_data::links::remove_dropped_item_list(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x3a)
    .run()
    .assert_same();
}

#[test]
fn xp_add_to_dropped_items() {
    Diff::new(entry!(
        0x0041_e000,
        extra_data::links::add_to_dropped_items(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x3a, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_remove_dropped_item() {
    Diff::new(entry!(
        0x0041_e0d0,
        extra_data::links::remove_dropped_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x3a, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_water_type() {
    Diff::new(entry!(0x0041_e130, extra_data::links::water_type(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x03)
        .run()
        .assert_same();
}

#[test]
fn xp_set_water_type() {
    Diff::new(entry!(
        0x0041_e160,
        extra_data::links::set_water_type(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x03, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_teleport_marker() {
    Diff::new(entry!(0x0041_e220, extra_data::links::teleport_marker(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3b)
        .run()
        .assert_same();
}

#[test]
fn xp_set_teleport_marker() {
    Diff::new(entry!(
        0x0041_e250,
        extra_data::links::set_teleport_marker(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3b, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_ash_pile_ref() {
    Diff::new(entry!(0x0041_e310, extra_data::links::ash_pile_ref(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x89)
        .run()
        .assert_same();
}

#[test]
fn xp_set_ash_pile_ref() {
    Diff::new(entry!(
        0x0041_e340,
        extra_data::links::set_ash_pile_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x89, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_linked_ref() {
    Diff::new(entry!(0x0041_e410, extra_data::links::linked_ref(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x51)
        .run()
        .assert_same();
}

#[test]
fn xp_set_linked_ref() {
    Diff::new(entry!(
        0x0041_e440,
        extra_data::links::set_linked_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x51, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_linked_ref_children() {
    Diff::new(entry!(0x0041_e500, extra_data::links::linked_ref_children(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x52)
        .run()
        .assert_same();
}

#[test]
fn xp_add_linked_ref_child() {
    Diff::new(entry!(
        0x0041_e530,
        extra_data::links::add_linked_ref_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x52, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_remove_linked_ref_child() {
    Diff::new(entry!(
        0x0041_e600,
        extra_data::links::remove_linked_ref_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list(0x52, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_open_close_activate_ref() {
    Diff::new(entry!(0x0041_e660, extra_data::links::open_close_activate_ref(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x6c)
        .run()
        .assert_same();
}

#[test]
fn xp_set_open_close_activate_ref() {
    Diff::new(entry!(
        0x0041_e690,
        extra_data::links::set_open_close_activate_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x6c, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_open_close_activate_ref_new() {
    Diff::new(entry!(0x0041_e750, extra_data::links::open_close_activate_ref_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0041_e750)
        .run()
        .assert_same();
}

#[test]
fn xp_activate_parents() {
    Diff::new(entry!(0x0041_e780, extra_data::links::activate_parents(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x53)
        .run()
        .assert_same();
}

#[test]
fn xp_activate_parent_entry() {
    Diff::new(entry!(0x0041_e7b0, extra_data::links::activate_parent_entry(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_entries(0x53, XP_REFS)
        .run()
        .assert_same();
}

#[test]
fn xp_add_activate_parent() {
    Diff::new(entry!(
        0x0041_e7f0,
        extra_data::links::add_activate_parent(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries(0x53, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_remove_activate_parent() {
    Diff::new(entry!(
        0x0041_e960,
        extra_data::links::remove_activate_parent(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries(0x53, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_activate_delay() {
    Diff::new(entry!(0x0041_e9e0, extra_data::links::activate_delay(u32, u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xp_entries(0x53, XP_REFS)
        .run()
        .assert_same();
}

#[test]
fn xp_set_activate_delay() {
    Diff::new(entry!(
        0x0041_ea30,
        extra_data::links::set_activate_delay(u32, u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_delay()
    .run()
    .assert_same();
}

#[test]
fn xp_activate_flag() {
    Diff::new(entry!(0x0041_eb60, extra_data::links::activate_flag(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x53)
        .run()
        .assert_same();
}

#[test]
fn xp_set_activate_flag() {
    Diff::new(entry!(
        0x0041_eba0,
        extra_data::links::set_activate_flag(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x53, XE_FLAGS)
    .run()
    .assert_same();
}

#[test]
fn xp_activate_text() {
    Diff::new(entry!(0x0041_ec80, extra_data::links::activate_text(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_sound_getter(0x53)
        .run()
        .assert_same();
}

#[test]
fn xp_set_activate_text() {
    Diff::new(entry!(
        0x0041_ece0,
        extra_data::links::set_activate_text(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x53, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_activate_children() {
    Diff::new(entry!(0x0041_eda0, extra_data::links::activate_children(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x54)
        .run()
        .assert_same();
}

#[test]
fn xp_add_activate_child() {
    Diff::new(entry!(
        0x0041_edd0,
        extra_data::links::add_activate_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries(0x54, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_remove_activate_child() {
    Diff::new(entry!(
        0x0041_ef20,
        extra_data::links::remove_activate_child(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries(0x54, XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_set_activate_children_timer() {
    Diff::new(entry!(
        0x0041_eff0,
        extra_data::links::set_activate_children_timer(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x54, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xp_activate_children_timer() {
    Diff::new(entry!(0x0041_f020, extra_data::links::activate_children_timer(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x54)
        .run()
        .assert_same();
}

#[test]
fn xp_decal_refs() {
    Diff::new(entry!(0x0041_f050, extra_data::links::decal_refs(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x57)
        .run()
        .assert_same();
}

#[test]
fn xp_add_decal() {
    Diff::new(entry!(
        0x0041_f080,
        extra_data::rooms::add_decal(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_decal()
    .run()
    .assert_same();
}

#[test]
fn xp_reflected_refs() {
    Diff::new(entry!(0x0041_f140, extra_data::rooms::reflected_refs(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x65)
        .run()
        .assert_same();
}

#[test]
fn xp_reflector_refs() {
    Diff::new(entry!(0x0041_f170, extra_data::rooms::reflector_refs(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x66)
        .run()
        .assert_same();
}

#[test]
fn xp_set_reflector_flag_1() {
    Diff::new(entry!(
        0x0041_f1a0,
        extra_data::rooms::set_reflector_flag_1(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries_flag(0x66)
    .run()
    .assert_same();
}

#[test]
fn xp_set_reflector_flag_2() {
    Diff::new(entry!(
        0x0041_f330,
        extra_data::rooms::set_reflector_flag_2(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries_flag(0x66)
    .run()
    .assert_same();
}

#[test]
fn xp_set_reflected_flag_1() {
    Diff::new(entry!(
        0x0041_f4c0,
        extra_data::rooms::set_reflected_flag_1(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries_flag(0x65)
    .run()
    .assert_same();
}

#[test]
fn xp_set_reflected_flag_2() {
    Diff::new(entry!(
        0x0041_f650,
        extra_data::rooms::set_reflected_flag_2(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_entries_flag(0x65)
    .run()
    .assert_same();
}

#[test]
fn xp_water_light_refs() {
    Diff::new(entry!(0x0041_f7e0, extra_data::rooms::water_light_refs(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x84)
        .run()
        .assert_same();
}

#[test]
fn xp_lit_water_refs() {
    Diff::new(entry!(0x0041_f810, extra_data::rooms::lit_water_refs(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x85)
        .run()
        .assert_same();
}

#[test]
fn xp_set_water_light_ref() {
    Diff::new(entry!(
        0x0041_f840,
        extra_data::rooms::set_water_light_ref(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list_flag(0x84)
    .run()
    .assert_same();
}

#[test]
fn xp_set_lit_water_ref() {
    Diff::new(entry!(
        0x0041_f940,
        extra_data::rooms::set_lit_water_ref(u32, u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_list_flag(0x85)
    .run()
    .assert_same();
}

#[test]
fn xp_add_primitive() {
    Diff::new(entry!(
        0x0041_fa60,
        extra_data::rooms::add_primitive(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x6b, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_primitive_extra_new() {
    Diff::new(entry!(0x0041_faf0, extra_data::rooms::primitive_extra_new(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_on(0x20, 0x0041_faf0, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xp_primitive_extra_delete() {
    Diff::new(entry!(0x0041_fb20, extra_data::rooms::primitive_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(1, true)
        .run()
        .assert_same();
}

#[test]
fn xp_primitive_extra_drop() {
    Diff::new(entry!(
        0x0041_fb50,
        extra_data::rooms::primitive_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(1, false)
    .run()
    .assert_same();
}

#[test]
fn xp_primitive() {
    Diff::new(entry!(0x0041_fbe0, extra_data::rooms::primitive(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x6b)
        .run()
        .assert_same();
}

#[test]
fn xp_set_patrol_ref_data() {
    Diff::new(entry!(
        0x0041_fc10,
        extra_data::rooms::set_patrol_ref_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x6f, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_patrol_extra_new() {
    Diff::new(entry!(0x0041_fcd0, extra_data::rooms::patrol_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0041_fcd0)
        .run()
        .assert_same();
}

#[test]
fn xp_patrol_compare() {
    Diff::new(entry!(0x0041_fd20, extra_data::rooms::patrol_compare(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_compare(1)
        .run()
        .assert_same();
}

#[test]
fn xp_patrol_extra_delete() {
    Diff::new(entry!(0x0041_fd80, extra_data::rooms::patrol_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(0, true)
        .run()
        .assert_same();
}

#[test]
fn xp_patrol_extra_drop() {
    Diff::new(entry!(
        0x0041_fdb0,
        extra_data::rooms::patrol_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(0, false)
    .run()
    .assert_same();
}

#[test]
fn xp_patrol_drop_data() {
    Diff::new(entry!(
        0x0041_fe10,
        extra_data::rooms::patrol_drop_data(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(0, false)
    .run()
    .assert_same();
}

#[test]
fn xp_patrol_data_delete() {
    Diff::new(entry!(0x0041_fe60, extra_data::rooms::patrol_data_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xp_patrol_ref_data() {
    Diff::new(entry!(0x0041_fe90, extra_data::rooms::patrol_ref_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x6f)
        .run()
        .assert_same();
}

#[test]
fn xp_set_occlusion_plane_ref_data() {
    Diff::new(entry!(
        0x0041_fec0,
        extra_data::rooms::set_occlusion_plane_ref_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x76, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_occlusion_extra_new() {
    Diff::new(entry!(0x0041_ff80, extra_data::rooms::occlusion_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0041_ff80)
        .run()
        .assert_same();
}

#[test]
fn xp_occlusion_compare() {
    Diff::new(entry!(0x0041_ffb0, extra_data::rooms::occlusion_compare(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_compare(4)
        .run()
        .assert_same();
}

#[test]
fn xp_occlusion_extra_delete() {
    Diff::new(entry!(0x0042_0030, extra_data::rooms::occlusion_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(0, true)
        .run()
        .assert_same();
}

#[test]
fn xp_occlusion_extra_drop() {
    Diff::new(entry!(
        0x0042_0060,
        extra_data::rooms::occlusion_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(0, false)
    .run()
    .assert_same();
}

#[test]
fn xp_free_data() {
    Diff::new(entry!(0x0042_00c0, extra_data::rooms::free_data(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(0, false)
        .run()
        .assert_same();
}

#[test]
fn xp_occlusion_plane_data() {
    Diff::new(entry!(0x0042_0100, extra_data::rooms::occlusion_plane_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x76)
        .run()
        .assert_same();
}

#[test]
fn xp_occlusion_plane_word() {
    Diff::new(entry!(0x0042_0130, extra_data::rooms::occlusion_plane_word(u32, i32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_data_word(0x76, 4)
        .run()
        .assert_same();
}

#[test]
fn xp_set_occlusion_plane_word() {
    Diff::new(entry!(
        0x0042_0160,
        extra_data::rooms::set_occlusion_plane_word(u32, u32, i32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_set_data_word()
    .run()
    .assert_same();
}

#[test]
fn xp_set_portal_ref_data() {
    Diff::new(entry!(
        0x0042_0210,
        extra_data::rooms::set_portal_ref_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x77, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_portal_extra_new() {
    Diff::new(entry!(0x0042_02d0, extra_data::rooms::portal_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_02d0)
        .run()
        .assert_same();
}

#[test]
fn xp_portal_compare() {
    Diff::new(entry!(0x0042_0300, extra_data::rooms::portal_compare(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_compare(2)
        .run()
        .assert_same();
}

#[test]
fn xp_portal_extra_delete() {
    Diff::new(entry!(0x0042_0380, extra_data::rooms::portal_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(0, true)
        .run()
        .assert_same();
}

#[test]
fn xp_portal_extra_drop() {
    Diff::new(entry!(
        0x0042_03b0,
        extra_data::rooms::portal_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(0, false)
    .run()
    .assert_same();
}

#[test]
fn xp_portal_ref_data() {
    Diff::new(entry!(0x0042_0410, extra_data::rooms::portal_ref_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x77)
        .run()
        .assert_same();
}

#[test]
fn xp_set_room_ref_data() {
    Diff::new(entry!(
        0x0042_0440,
        extra_data::rooms::set_room_ref_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x7b, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_room_extra_new() {
    Diff::new(entry!(0x0042_0500, extra_data::rooms::room_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_0500)
        .run()
        .assert_same();
}

#[test]
fn xp_room_compare() {
    Diff::new(entry!(0x0042_0530, extra_data::rooms::room_compare(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_compare(0)
        .run()
        .assert_same();
}

#[test]
fn xp_room_extra_delete() {
    Diff::new(entry!(0x0042_0600, extra_data::rooms::room_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(2, true)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xp_room_extra_drop() {
    Diff::new(entry!(0x0042_0630, extra_data::rooms::room_extra_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(2, false)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xp_room_drop_data() {
    Diff::new(entry!(0x0042_0690, extra_data::rooms::room_drop_data(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(2, false)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xp_room_data_delete() {
    Diff::new(entry!(0x0042_06e0, extra_data::rooms::room_data_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xp_room_data_drop() {
    Diff::new(entry!(0x0042_0710, extra_data::rooms::room_data_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_0710)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xp_room_list() {
    Diff::new(entry!(0x0042_0770, extra_data::rooms::room_list(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x7b)
        .run()
        .assert_same();
}

#[test]
fn xp_room_data_masked() {
    Diff::new(entry!(0x0042_07b0, extra_data::rooms::room_data_masked(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x7b)
        .run()
        .assert_same();
}

#[test]
fn xp_room_ref_data() {
    Diff::new(entry!(0x0042_07e0, extra_data::rooms::room_ref_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x7b)
        .run()
        .assert_same();
}

#[test]
fn xp_room_is_master() {
    Diff::new(entry!(0x0042_0810, extra_data::rooms::room_is_master(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_room_data_only()
        .run()
        .assert_same();
}

#[test]
fn xp_set_room_is_master() {
    Diff::new(entry!(
        0x0042_0870,
        extra_data::rooms::set_room_is_master(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_room_data(XE_FLAGS)
    .run()
    .assert_same();
}

#[test]
fn xp_master_room() {
    Diff::new(entry!(0x0042_08b0, extra_data::rooms::master_room(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_master()
        .run()
        .assert_same();
}

#[test]
fn xp_find_master_room() {
    Diff::new(entry!(0x0042_0950, extra_data::rooms::find_master_room(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_find_master()
        .run()
        .assert_same();
}

#[test]
fn xp_set_portal_word() {
    Diff::new(entry!(
        0x0042_0a60,
        extra_data::rooms::set_portal_word(u32, i32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_portal_word()
    .run()
    .assert_same();
}

#[test]
fn xp_portal_set_second_room() {
    Diff::new(entry!(
        0x0042_0ba0,
        extra_data::rooms::portal_set_second_room(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_on(0x110, 0x0042_0ba0, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_portal_word() {
    Diff::new(entry!(0x0042_0bc0, extra_data::rooms::portal_word(u32, i32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_data_word(0x77, 2)
        .run()
        .assert_same();
}

#[test]
fn xp_add_room() {
    Diff::new(entry!(0x0042_0c10, extra_data::rooms::add_room(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .xp_room_data(XP_REFS)
        .run()
        .assert_same();
}

#[test]
fn xp_add_portal() {
    Diff::new(entry!(0x0042_0ce0, extra_data::rooms::add_portal(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .xp_room_data(XP_REFS)
        .run()
        .assert_same();
}

#[test]
fn xp_remove_portal() {
    Diff::new(entry!(
        0x0042_0da0,
        extra_data::rooms::remove_portal(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_room_data(XP_REFS)
    .run()
    .assert_same();
}

#[test]
fn xp_portal() {
    Diff::new(entry!(0x0042_0dd0, extra_data::rooms::portal(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x78)
        .run()
        .assert_same();
}

#[test]
fn xp_set_portal() {
    Diff::new(entry!(0x0042_0e00, extra_data::rooms::set_portal(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x78, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xp_room() {
    Diff::new(entry!(0x0042_0ed0, extra_data::rooms::room(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x79)
        .run()
        .assert_same();
}

#[test]
fn xp_set_room() {
    Diff::new(entry!(0x0042_0f00, extra_data::rooms::set_room(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .xd_setter(0x79, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xp_set_collision_data() {
    Diff::new(entry!(
        0x0042_0fd0,
        extra_data::rooms::set_collision_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x72, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_collision_extra_new() {
    Diff::new(entry!(0x0042_1090, extra_data::rooms::collision_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_1090)
        .run()
        .assert_same();
}

#[test]
fn xp_collision_compare() {
    Diff::new(entry!(0x0042_10c0, extra_data::rooms::collision_compare(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_compare(1)
        .run()
        .assert_same();
}

#[test]
fn xp_collision_extra_delete() {
    Diff::new(entry!(0x0042_1130, extra_data::rooms::collision_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_drop(0, true)
        .run()
        .assert_same();
}

#[test]
fn xp_collision_extra_drop() {
    Diff::new(entry!(
        0x0042_1160,
        extra_data::rooms::collision_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_drop(0, false)
    .run()
    .assert_same();
}

#[test]
fn xp_collision_data() {
    Diff::new(entry!(0x0042_11a0, extra_data::rooms::collision_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x72)
        .run()
        .assert_same();
}

#[test]
fn xp_set_actor_package_data() {
    Diff::new(entry!(
        0x0042_11d0,
        extra_data::rooms::set_actor_package_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x70, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xp_package_extra_new() {
    Diff::new(entry!(0x0042_1280, extra_data::rooms::package_extra_new(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_on(0x20, 0x0042_1280, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xp_remove_actor_package_data() {
    Diff::new(entry!(
        0x0042_12e0,
        extra_data::rooms::remove_actor_package_data(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x70)
    .run()
    .assert_same();
}

#[test]
fn xp_add_guard() {
    Diff::new(entry!(0x0042_1310, extra_data::rooms::add_guard(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case()
        .max_cases(EXTRA_SEEDS.len() * 3)
        .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w = xd_world(e, case.word(0));
            xp_guards(e, &w, case.word(0));
            // No guard, or a reference whose id the guards hold or not.
            let guard = match case.word(1) {
                0 => 0,
                n => {
                    let reference = xo_object(e, 0x40, 0x13);
                    e.mem.set_u32(reference + 0xc, [0, 0x22, 0x55][n as usize]);
                    reference
                }
            };
            vec![w.list, guard]
        })
        .run()
        .assert_same();
}

/// The guards' extra data placed for some seeds (and the one the cache holds): its array of three ids
/// (`xo_form` makes actors with and without a process of the odd ones) with room for one more.
fn xp_guards(e: &mut Engine, w: &ExtraWorld, seed: u32) {
    let placed = place_kind(e, w, seed, 0x7c);
    let cached = xe_cached(e, 0x7c);
    for extra in [placed, cached] {
        if extra != 0 {
            xo_array_at(e, extra + 0xc, &[0x0f, 0x22, 0x07], 1);
        }
    }
}

#[test]
fn xp_guard_two_words() {
    Diff::new(entry!(
        0x0042_13c0,
        extra_data::rooms::guard_two_words(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .max_cases(EXTRA_SEEDS.len() * 2)
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 0x8000_0001])])
    .setup(|e, case| {
        let w = xd_world(e, case.word(0));
        xp_guards(e, &w, case.word(0));
        vec![w.list, case.word(1), 0x1234_5678]
    })
    .run()
    .assert_same();
}

// ---- The extra data family's part 4 range (`00421400` to `0042dd70`) ----------------------------

/// What the part 4 range calls by address in other units: each a stand-in that counts (the friend
/// hits' `AddHit` and `GetHitCount`, the saved buffers' warning, `DeleteBuffer` and loaders, the
/// flags record's member, the actor cause's handle, the destructors of `ExtraLock`,
/// `ExtraTeleport`, `ExtraScript`, `ExtraTresPassPackage` and `ExtraHeadingTarget`).
const XQ_NOTED: &[u32] = &[
    0x0043_5d40,
    0x0043_5e20,
    0x0084_5cc0,
    0x0043_5c10,
    0x0086_4b00,
    0x0086_4d80,
    0x0043_5ef0,
];

/// The part 4 range's stand-ins (`xd_stand_ins` holds them): the counted callees and the
/// constructors of the saved animation and havok data and the friend hits, each giving its type.
fn xq_stand_ins(e: &mut Engine) {
    for &addr in XQ_NOTED {
        e.register(addr, noted);
    }
    e.register(0x0043_5a60, built::<0x42>);
    e.register(0x0043_5b50, built::<0x3d>);
    e.register(0x0043_5c40, built::<0x45>);
}

/// The leveled creature modifier's setter's values: 4 (its neutral value), 0, 1, all ones.
const XQ_LEV_VALUES: &[u32] = &[4, 0, 1, u32::MAX];
/// The leveled creature's two words: none, one, a pointer-like word.
const XQ_PAIR: &[u32] = &[0, 1, 0x1234_5678];
/// The player character's pointer.
const XQ_PLAYER: u32 = 0x011d_ea3c;
/// Words a one-bit leaf reads or writes: none, bits 1, 2, 1 and 2, 3 and 7 alone, all but bit 3, all.
const XQ_FLAG_WORDS: &[u32] = &[0, 2, 4, 6, 8, 0x80, 0xffff_fff7, u32::MAX];
/// The types whose getters and setters the reach test looks at.
const XQ_KINDS: [u32; 21] = [
    0x05, 0x1e, 0x2e, 0x3d, 0x41, 0x42, 0x48, 0x5c, 0x61, 0x62, 0x3c, 0x0b, 0x43, 0x44, 0x74, 0x67,
    0x63, 0x71, 0x5d, 0x45, 0x4e,
];

/// [`XqShapes::xq_followers`]' world: the follower list (type 0x1d) placed or not, its payload a
/// list of up to four of [`XP_REFS`] (repeats too) or, in some seeds, none; the player none or the
/// second reference.
fn xq_follower_world(e: &mut Engine, seed: u32) -> ExtraWorld {
    let w = xd_world(e, seed);
    let placed = place_kind(e, &w, seed, 0x1d);
    let mut d = Draw(seed.wrapping_mul(0x2f6b_6f5d) ^ 0x1d);
    let [item, next] = xp_ref_words(e, &mut d);
    let head = if seed % 5 == 4 {
        0
    } else {
        let head = e.mem.alloc(8);
        e.mem.set_u32(head, item);
        e.mem.set_u32(head + 4, next);
        head
    };
    xe_hold(e, placed, 0x1d, head);
    e.mem.set_u32(XQ_PLAYER, [0, 0x22][(seed / 2 % 2) as usize]);
    w
}

/// The part 4 range's test shapes.
trait XqShapes {
    fn xq_followers(self) -> Diff;
    fn xq_seeded(self, n: u32) -> Diff;
    fn xq_list_word(self) -> Diff;
    fn xq_given_word(self) -> Diff;
    fn xq_flag_word(self, n: u32, own: u32, at: u32) -> Diff;
    fn xq_set_flag_word(self, n: u32, own: u32, at: u32) -> Diff;
}

impl XqShapes for Diff {
    /// (list, follower) over [`xq_follower_world`].
    fn xq_followers(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XP_REFS.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XP_REFS)])
            .setup(|e, case| {
                let w = xq_follower_world(e, case.word(0));
                vec![w.list, case.word(1)]
            })
    }

    /// A constructor's block of `n` bytes in the world, whose `operator new` fails in some seeds and
    /// whose -1.0 at `01012054` a record copies.
    fn xq_seeded(self, n: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(&EXTRA_SEEDS[..12])])
            .setup(move |e, case| {
                xd_world(e, case.word(0));
                vec![xd_block(e, n, 0x5a)]
            })
    }

    /// A word pointing at a list's head node: no item and no next, an item, a next, both, or a null
    /// head (page 0 mapped in the world).
    fn xq_list_word(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, case| {
                xd_world(e, 3);
                let which = case.word(0);
                let node = if which == 4 {
                    0
                } else {
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node, [0, 0x11, 0, 0x11][which as usize]);
                    e.mem.set_u32(node + 4, [0, 0, 0x22, 0x22][which as usize]);
                    node
                };
                let at = e.mem.alloc(4);
                e.mem.set_u32(at, node);
                vec![at]
            })
    }

    /// No words; the word at `011c6444` drawn from [`XD_VALUES`].
    fn xq_given_word(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(XD_VALUES)])
            .setup(|e, case| {
                e.map(0x011c_6000, 0x1000);
                e.mem.set_u32(0x011c_6444, case.word(0));
                vec![]
            })
    }

    /// (block) with the word at `at` drawn from [`XQ_FLAG_WORDS`], for a leaf that tests one bit.
    fn xq_flag_word(self, n: u32, own: u32, at: u32) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(XQ_FLAG_WORDS)])
            .setup(move |e, case| {
                xd_stand_ins(e);
                let block = xd_block(e, n, 0x5a);
                e.mem.set_u32(block + at, case.word(0));
                vec![block]
            })
    }

    /// (block, flag) with the word at `at` drawn from [`XQ_FLAG_WORDS`], for a leaf that sets or
    /// clears one bit.
    fn xq_set_flag_word(self, n: u32, own: u32, at: u32) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(XQ_FLAG_WORDS.len() * XE_BYTES.len())
            .inputs(&[Input::Of(XQ_FLAG_WORDS), Input::Of(XE_BYTES)])
            .setup(move |e, case| {
                xd_stand_ins(e);
                let block = xd_block(e, n, 0x5a);
                e.mem.set_u32(block + at, case.word(0));
                vec![block, case.word(1)]
            })
    }
}

/// The part 4 range's worlds reach what its functions branch on (every miss listed at once): the
/// extra data of each type found or not, and with none a failed allocation or not; a follower that
/// is the player, held or not, a follower list with no list and a list without the extra data; the
/// neutral values and others; a lock record whose allocation fails.
#[test]
fn the_part_4_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    for &seed in EXTRA_SEEDS {
        for kind in XQ_KINDS {
            let mut e = Engine::new_untyped_for_test();
            let w = xd_world(&mut e, seed);
            place_kind(&mut e, &w, seed, kind);
            let found = e.call(0x0041_0220, &args![w.list, kind]).u32() != 0;
            reached.insert(format!("type {kind:#x} found {found}"));
            if !found {
                let fails = e.mem.u32(XD_NEW_FAILS) != 0;
                reached.insert(format!("type {kind:#x} missing, new fails {fails}"));
            }
        }
        for &follower in XP_REFS {
            let mut e = Engine::new_untyped_for_test();
            let w = xq_follower_world(&mut e, seed);
            if follower == e.mem.u32(XQ_PLAYER) {
                reached.insert("follower is the player".into());
                continue;
            }
            let extra = e.call(0x0041_0220, &args![w.list, 0x1du32]).u32();
            if extra == 0 {
                reached.insert("no follower list".into());
                continue;
            }
            let mut node = e.mem.u32(extra + 0xc);
            if node == 0 {
                reached.insert("follower list empty".into());
            }
            let mut held = false;
            for _ in 0..8 {
                if node == 0 {
                    break;
                }
                held |= e.mem.u32(node) == follower;
                node = e.mem.u32(node + 4);
            }
            reached.insert(format!("follower held {held}"));
        }
    }
    for &value in XD_FLOATS {
        reached.insert(format!("float zero {}", f32::from_bits(value) == 0.0));
        if value == 0x8000_0000 {
            reached.insert("float zero by compare, not by bits".into());
        }
    }
    for &first in XQ_PAIR {
        for &second in XQ_PAIR {
            reached.insert(format!("pair removes {}", first == 0 || second == 0));
        }
    }
    for &value in XQ_LEV_VALUES {
        reached.insert(format!("modifier neutral {}", value == 4));
    }
    for &seed in &EXTRA_SEEDS[..12] {
        let mut e = Engine::new_untyped_for_test();
        xd_world(&mut e, seed);
        let fails = e.mem.u32(XD_NEW_FAILS) != 0;
        reached.insert(format!("lock record new fails {fails}"));
    }
    let mut wanted: Vec<String> = Vec::new();
    for kind in XQ_KINDS {
        for found in [true, false] {
            wanted.push(format!("type {kind:#x} found {found}"));
            wanted.push(format!("type {kind:#x} missing, new fails {found}"));
        }
    }
    for fact in [
        "follower is the player",
        "no follower list",
        "follower list empty",
        "follower held true",
        "follower held false",
        "float zero true",
        "float zero false",
        "float zero by compare, not by bits",
        "pair removes true",
        "pair removes false",
        "modifier neutral true",
        "modifier neutral false",
        "lock record new fails true",
        "lock record new fails false",
    ] {
        wanted.push(fact.into());
    }
    let missed: Vec<&String> = wanted.iter().filter(|w| !reached.contains(*w)).collect();
    assert!(missed.is_empty(), "never reached: {missed:?}");
}

#[test]
fn xq_merchant_container() {
    Diff::new(entry!(0x0042_1400, extra_data::followers::merchant_container(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3c)
        .run()
        .assert_same();
}

#[test]
fn xq_set_merchant_container() {
    Diff::new(entry!(
        0x0042_1430,
        extra_data::followers::set_merchant_container(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3c, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_lev_crea_modifier() {
    Diff::new(entry!(
        0x0042_14f0,
        extra_data::followers::lev_crea_modifier(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(EXTRA_SEEDS)])
    .setup(|e, case| {
        // A modifier the table has (or "none"), the setting's float one of [`XO_FLOATS`].
        let seed = case.word(0);
        let w = xd_world(e, seed);
        let placed = place_kind(e, &w, seed, 0x1e);
        let modifier = XR_MODIFIERS[seed as usize % XR_MODIFIERS.len()];
        xp_hold(e, placed, 0x1e, &[modifier]);
        e.mem.set_u32(
            XO_LOCK_SCALE,
            XO_FLOATS[seed as usize / 2 % XO_FLOATS.len()],
        );
        vec![w.list, junk(e, 0x10), junk(e, 0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn xq_set_lev_crea_modifier() {
    Diff::new(entry!(
        0x0042_1540,
        extra_data::followers::set_lev_crea_modifier(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x1e, XQ_LEV_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_set_no_rumors() {
    Diff::new(entry!(
        0x0042_1600,
        extra_data::followers::set_no_rumors(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x4e, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xq_remove_no_rumors() {
    Diff::new(entry!(
        0x0042_16b0,
        extra_data::followers::remove_no_rumors(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x4e)
    .run()
    .assert_same();
}

#[test]
fn xq_has_leveled_creature() {
    Diff::new(entry!(0x0042_16d0, extra_data::followers::has_leveled_creature(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2e)
        .run()
        .assert_same();
}

#[test]
fn xq_lev_crea_original_base() {
    Diff::new(entry!(0x0042_16f0, extra_data::followers::lev_crea_original_base(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2e)
        .run()
        .assert_same();
}

#[test]
fn xq_leveled_creature_word() {
    Diff::new(entry!(0x0042_1720, extra_data::followers::leveled_creature_word(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x2e)
        .run()
        .assert_same();
}

#[test]
fn xq_set_leveled_creature() {
    Diff::new(entry!(
        0x0042_1750,
        extra_data::followers::set_leveled_creature(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x2e], XQ_PAIR, XQ_PAIR)
    .run()
    .assert_same();
}

#[test]
fn xq_detach_time() {
    Diff::new(entry!(0x0042_1820, extra_data::followers::detach_time(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x0b)
        .run()
        .assert_same();
}

#[test]
fn xq_set_detach_time() {
    Diff::new(entry!(
        0x0042_1850,
        extra_data::followers::set_detach_time(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x0b, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_seen_data() {
    Diff::new(entry!(0x0042_1910, extra_data::followers::seen_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x05)
        .run()
        .assert_same();
}

#[test]
fn xq_set_seen_data() {
    Diff::new(entry!(
        0x0042_1940,
        extra_data::followers::set_seen_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_owned(0x05, false)
    .run()
    .assert_same();
}

#[test]
fn xq_north_rotation() {
    Diff::new(entry!(0x0042_1a40, extra_data::followers::north_rotation(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x43)
        .run()
        .assert_same();
}

#[test]
fn xq_set_north_rotation() {
    Diff::new(entry!(
        0x0042_1a70,
        extra_data::followers::set_north_rotation(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x43, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xq_x_target() {
    Diff::new(entry!(0x0042_1b40, extra_data::followers::x_target(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x44)
        .run()
        .assert_same();
}

#[test]
fn xq_set_x_target() {
    Diff::new(entry!(
        0x0042_1b70,
        extra_data::followers::set_x_target(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x44, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_encounter_zone() {
    Diff::new(entry!(0x0042_1c30, extra_data::followers::encounter_zone(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x74)
        .run()
        .assert_same();
}

#[test]
fn xq_set_encounter_zone() {
    Diff::new(entry!(
        0x0042_1c60,
        extra_data::followers::set_encounter_zone(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x74, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_emittance_source() {
    Diff::new(entry!(0x0042_1d20, extra_data::followers::emittance_source(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x67)
        .run()
        .assert_same();
}

#[test]
fn xq_set_emittance_source() {
    Diff::new(entry!(
        0x0042_1d50,
        extra_data::followers::set_emittance_source(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x67, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_multibound_ref() {
    Diff::new(entry!(0x0042_1e10, extra_data::followers::multibound_ref(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x63)
        .run()
        .assert_same();
}

#[test]
fn xq_set_multibound_ref() {
    Diff::new(entry!(
        0x0042_1e40,
        extra_data::followers::set_multibound_ref(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x63, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_multibound_data() {
    Diff::new(entry!(0x0042_1f00, extra_data::followers::multibound_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x62)
        .run()
        .assert_same();
}

#[test]
fn xq_set_multibound_data() {
    Diff::new(entry!(
        0x0042_1f30,
        extra_data::followers::set_multibound_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x62, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_multi_bound() {
    Diff::new(entry!(0x0042_2020, extra_data::followers::multi_bound(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x61)
        .run()
        .assert_same();
}

#[test]
fn xq_set_multi_bound() {
    Diff::new(entry!(
        0x0042_2050,
        extra_data::followers::set_multi_bound(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x61, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_occlusion_plane() {
    Diff::new(entry!(0x0042_2120, extra_data::followers::occlusion_plane(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x71)
        .run()
        .assert_same();
}

#[test]
fn xq_set_occlusion_plane() {
    Diff::new(entry!(
        0x0042_2150,
        extra_data::followers::set_occlusion_plane(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x71, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_set_radius() {
    Diff::new(entry!(
        0x0042_2220,
        extra_data::followers::set_radius(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x5c, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xq_radius_extra_new() {
    Diff::new(entry!(0x0042_22f0, extra_data::followers::radius_extra_new(u32, f32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_on(0x20, 0x0042_22f0, XD_FLOATS)
        .run()
        .assert_same();
}

#[test]
fn xq_radius() {
    Diff::new(entry!(0x0042_2320, extra_data::followers::radius(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x5c)
        .run()
        .assert_same();
}

#[test]
fn xq_set_radiation() {
    Diff::new(entry!(
        0x0042_2350,
        extra_data::followers::set_radiation(u32, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x5d, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xq_radiation_extra_new() {
    Diff::new(entry!(0x0042_2420, extra_data::followers::radiation_extra_new(u32, f32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xp_on(0x20, 0x0042_2420, XD_FLOATS)
        .run()
        .assert_same();
}

#[test]
fn xq_radiation() {
    Diff::new(entry!(0x0042_2450, extra_data::followers::radiation(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x5d)
        .run()
        .assert_same();
}

#[test]
fn xq_add_follower() {
    Diff::new(entry!(
        0x0042_2480,
        extra_data::followers::add_follower(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xq_followers()
    .run()
    .assert_same();
}

#[test]
fn xq_has_follower() {
    Diff::new(entry!(0x0042_2550, extra_data::followers::has_follower(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xq_followers()
        .run()
        .assert_same();
}

#[test]
fn xq_add_friend_hit() {
    Diff::new(entry!(0x0042_2590, extra_data::followers::add_friend_hit(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x45)
        .run()
        .assert_same();
}

#[test]
fn xq_friend_hit_count() {
    Diff::new(entry!(0x0042_2640, extra_data::followers::friend_hit_count(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x45)
        .run()
        .assert_same();
}

#[test]
fn xq_remove_friend_hits() {
    Diff::new(entry!(
        0x0042_2670,
        extra_data::followers::remove_friend_hits(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x45)
    .run()
    .assert_same();
}

#[test]
fn xq_remove_follower() {
    Diff::new(entry!(
        0x0042_2690,
        extra_data::followers::remove_follower(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xq_followers()
    .run()
    .assert_same();
}

#[test]
fn xq_clearing_data() {
    Diff::new(entry!(0x0042_26e0, extra_data::followers::clearing_data(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x620, 0x0042_26e0)
        .run()
        .assert_same();
}

#[test]
fn xq_remove_follower_extra() {
    Diff::new(entry!(
        0x0042_2720,
        extra_data::followers::remove_follower_extra(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x1d)
    .run()
    .assert_same();
}

#[test]
fn xq_set_refraction_property() {
    Diff::new(entry!(
        0x0042_2750,
        extra_data::followers::set_refraction_property(u32, u8, f32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x48], XE_BYTES, XD_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xq_refraction_property_extra() {
    Diff::new(entry!(0x0042_2820, extra_data::followers::refraction_property_extra(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x48)
        .run()
        .assert_same();
}

#[test]
fn xq_set_last_finished_sequence() {
    Diff::new(entry!(
        0x0042_2850,
        extra_data::followers::set_last_finished_sequence(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .max_cases(EXTRA_SEEDS.len() * 3)
    .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 1, 15])])
    .setup(|e, case| {
        let w = xd_world(e, case.word(0));
        place_kind(e, &w, case.word(0), 0x41);
        // No name, or one of 1 or 15 characters (the constructor copies it).
        let name = match case.word(1) {
            0 => 0,
            n => xr_name(e, n),
        };
        vec![w.list, name]
    })
    .run()
    .assert_same();
}

#[test]
fn xq_last_finished_sequence() {
    Diff::new(entry!(0x0042_28f0, extra_data::followers::last_finished_sequence(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x41)
        .run()
        .assert_same();
}

#[test]
fn xq_remove_last_finished_sequence() {
    Diff::new(entry!(
        0x0042_2920,
        extra_data::followers::remove_last_finished_sequence(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x41)
    .run()
    .assert_same();
}

#[test]
fn xq_set_saved_animation() {
    Diff::new(entry!(
        0x0042_2940,
        extra_data::followers::set_saved_animation(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x42, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_saved_animation() {
    Diff::new(entry!(0x0042_2a10, extra_data::followers::saved_animation(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x42)
        .run()
        .assert_same();
}

#[test]
fn xq_restore_saved_animation() {
    Diff::new(
        entry!(0x0042_2a40, extra_data::followers::restore_saved_animation(u32, u32) -> bool),
    )
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x42, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_remove_saved_animation() {
    Diff::new(entry!(
        0x0042_2aa0,
        extra_data::followers::remove_saved_animation(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x42)
    .run()
    .assert_same();
}

#[test]
fn xq_set_saved_havok_data() {
    Diff::new(entry!(
        0x0042_2ac0,
        extra_data::followers::set_saved_havok_data(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3d, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_saved_havok_data() {
    Diff::new(entry!(0x0042_2b90, extra_data::followers::saved_havok_data(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_getter(0x3d)
        .run()
        .assert_same();
}

#[test]
fn xq_restore_saved_havok_data() {
    Diff::new(
        entry!(0x0042_2bc0, extra_data::followers::restore_saved_havok_data(u32, u32) -> bool),
    )
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x3d, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_remove_saved_havok_data() {
    Diff::new(entry!(
        0x0042_2c20,
        extra_data::followers::remove_saved_havok_data(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x3d)
    .run()
    .assert_same();
}

#[test]
fn xq_byte_at_c() {
    Diff::new(entry!(0x0042_4940, extra_data::classes::byte_at_c(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_4940)
        .run()
        .assert_same();
}

#[test]
fn xq_first_string_to() {
    Diff::new(entry!(0x0042_8070, extra_data::classes::first_string_to(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case_but(0x0042_8070)
        .setup(|e, _| {
            xd_stand_ins(e);
            vec![xd_block(e, 0x20, 0x11), xd_block(e, 0x10, 0x22)]
        })
        .run()
        .assert_same();
}

#[test]
fn xq_second_string_to() {
    Diff::new(entry!(0x0042_80b0, extra_data::classes::second_string_to(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .extra_data_case_but(0x0042_80b0)
        .setup(|e, _| {
            xd_stand_ins(e);
            vec![xd_block(e, 0x20, 0x11), xd_block(e, 0x10, 0x22)]
        })
        .run()
        .assert_same();
}

#[test]
fn xq_has_any() {
    Diff::new(entry!(0x0042_80f0, extra_data::classes::has_any(u32, u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xp_on(0x10, 0x0042_80f0, XD_VALUES)
        .run()
        .assert_same();
}

#[test]
fn xq_save_kind_to() {
    Diff::new(entry!(0x0042_8110, extra_data::classes::save_kind_to(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0042_8110)
        .run()
        .assert_same();
}

#[test]
fn xq_set_save_kind() {
    Diff::new(entry!(
        0x0042_8130,
        extra_data::classes::set_save_kind(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xp_on(0x20, 0x0042_8130, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xq_flags_record_new() {
    Diff::new(entry!(0x0042_c470, extra_data::classes::flags_record_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c470)
        .run()
        .assert_same();
}

#[test]
fn xq_lock_extra_new() {
    Diff::new(entry!(0x0042_c4b0, extra_data::classes::lock_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xq_seeded(0x20)
        .run()
        .assert_same();
}

#[test]
fn xq_lock_extra_delete() {
    Diff::new(entry!(0x0042_c550, extra_data::classes::lock_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xq_teleport_extra_new() {
    Diff::new(entry!(0x0042_c580, extra_data::classes::teleport_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c580)
        .run()
        .assert_same();
}

#[test]
fn xq_teleport_extra_delete() {
    Diff::new(entry!(0x0042_c5b0, extra_data::classes::teleport_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            xd_stand_ins(e);
            e.register(0x0040_1030, nothing);
            let extra = junk(e, 0x10);
            let data = if case.word(0) == 0 { 0 } else { junk(e, 0x10) };
            e.mem.set_u32(extra + 0xc, data);
            vec![extra, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn xq_ownership_extra_new() {
    Diff::new(entry!(0x0042_c5e0, extra_data::classes::ownership_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c5e0)
        .run()
        .assert_same();
}

#[test]
fn xq_global_extra_new() {
    Diff::new(entry!(0x0042_c610, extra_data::classes::global_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c610)
        .run()
        .assert_same();
}

#[test]
fn xq_rank_extra_new() {
    Diff::new(entry!(0x0042_c640, extra_data::classes::rank_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c640)
        .run()
        .assert_same();
}

#[test]
fn xq_count_extra_new() {
    Diff::new(entry!(0x0042_c670, extra_data::classes::count_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c670)
        .run()
        .assert_same();
}

#[test]
fn xq_health_extra_new() {
    Diff::new(entry!(0x0042_c6a0, extra_data::classes::health_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c6a0)
        .run()
        .assert_same();
}

#[test]
fn xq_uses_extra_new() {
    Diff::new(entry!(0x0042_c6d0, extra_data::classes::uses_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c6d0)
        .run()
        .assert_same();
}

#[test]
fn xq_time_left_extra_new() {
    Diff::new(entry!(0x0042_c700, extra_data::classes::time_left_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c700)
        .run()
        .assert_same();
}

#[test]
fn xq_charge_extra_new() {
    Diff::new(entry!(0x0042_c730, extra_data::classes::charge_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c730)
        .run()
        .assert_same();
}

#[test]
fn xq_script_extra_new() {
    Diff::new(entry!(0x0042_c760, extra_data::classes::script_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c760)
        .run()
        .assert_same();
}

#[test]
fn xq_script_extra_delete() {
    Diff::new(entry!(0x0042_c7a0, extra_data::classes::script_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xq_scale_extra_new() {
    Diff::new(entry!(0x0042_c7d0, extra_data::classes::scale_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c7d0)
        .run()
        .assert_same();
}

#[test]
fn xq_hot_key_extra_new() {
    Diff::new(entry!(0x0042_c800, extra_data::classes::hot_key_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c800)
        .run()
        .assert_same();
}

#[test]
fn xq_reference_pointer_extra_new() {
    Diff::new(entry!(0x0042_c830, extra_data::classes::reference_pointer_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c830)
        .run()
        .assert_same();
}

#[test]
fn xq_trespass_package_extra_new() {
    Diff::new(entry!(0x0042_c860, extra_data::classes::trespass_package_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c860)
        .run()
        .assert_same();
}

#[test]
fn xq_trespass_package_extra_delete() {
    Diff::new(
        entry!(0x0042_c890, extra_data::classes::trespass_package_extra_delete(u32, u32) -> u32),
    )
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        // No package, or one (its slot 0x10 deletes); the save-load object's global mapped (the
        // translation reads it for its test that always answers false).
        xd_stand_ins(e);
        e.map(0x011d_e000, 0x1000);
        e.register(0x0040_1030, nothing);
        e.register(0x0067_4d70, noted);
        let this = junk(e, 0x10);
        let package = if case.word(0) == 0 {
            0
        } else {
            xo_object(e, 0x40, 0x1a)
        };
        e.mem.set_u32(this + 0xc, package);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn xq_leveled_item_extra_new() {
    Diff::new(entry!(0x0042_c8c0, extra_data::classes::leveled_item_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c8c0)
        .run()
        .assert_same();
}

#[test]
fn xq_poison_extra_new() {
    Diff::new(entry!(0x0042_c900, extra_data::classes::poison_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c900)
        .run()
        .assert_same();
}

#[test]
fn xq_head_track_target_extra_new() {
    Diff::new(entry!(0x0042_c930, extra_data::classes::head_track_target_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c930)
        .run()
        .assert_same();
}

#[test]
fn xq_head_track_target_extra_delete() {
    Diff::new(
        entry!(0x0042_c960, extra_data::classes::head_track_target_extra_delete(u32, u32) -> u32),
    )
    .goes_by_address(BATCH_NATIVES)
    .xd_data_delete()
    .run()
    .assert_same();
}

#[test]
fn xq_no_rumors_extra_new() {
    Diff::new(entry!(0x0042_c990, extra_data::classes::no_rumors_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c990)
        .run()
        .assert_same();
}

#[test]
fn xq_object_health_extra_new() {
    Diff::new(entry!(0x0042_c9c0, extra_data::classes::object_health_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c9c0)
        .run()
        .assert_same();
}

#[test]
fn xq_model_swap_extra_new() {
    Diff::new(entry!(0x0042_c9f0, extra_data::classes::model_swap_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_c9f0)
        .run()
        .assert_same();
}

#[test]
fn xq_radius_extra_default() {
    Diff::new(entry!(0x0042_ca30, extra_data::classes::radius_extra_default(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_ca30)
        .run()
        .assert_same();
}

#[test]
fn xq_radiation_extra_default() {
    Diff::new(entry!(0x0042_ca60, extra_data::classes::radiation_extra_default(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_ca60)
        .run()
        .assert_same();
}

#[test]
fn xq_actor_cause_extra_new() {
    Diff::new(entry!(0x0042_ca90, extra_data::classes::actor_cause_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_ca90)
        .run()
        .assert_same();
}

#[test]
fn xq_actor_cause_extra_delete() {
    Diff::new(entry!(0x0042_cb00, extra_data::classes::actor_cause_extra_delete(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_data_delete()
        .run()
        .assert_same();
}

#[test]
fn xq_actor_cause_extra_drop() {
    Diff::new(entry!(
        0x0042_cb30,
        extra_data::classes::actor_cause_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x20, 0x0042_cb30)
    .run()
    .assert_same();
}

#[test]
fn xq_ammo_extra_new() {
    Diff::new(entry!(0x0042_cba0, extra_data::classes::ammo_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_cba0)
        .run()
        .assert_same();
}

#[test]
fn xq_package_data_extra_new() {
    Diff::new(entry!(0x0042_cbe0, extra_data::classes::package_data_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_cbe0)
        .run()
        .assert_same();
}

#[test]
fn xq_record_new() {
    Diff::new(entry!(0x0042_cc10, extra_data::classes::record_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xq_seeded(0x20)
        .run()
        .assert_same();
}

#[test]
fn xq_weapon_mod_slots_extra_new() {
    Diff::new(entry!(0x0042_cc40, extra_data::classes::weapon_mod_slots_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_cc40)
        .run()
        .assert_same();
}

#[test]
fn xq_weapon_mod_slots_extra_delete() {
    Diff::new(
        entry!(0x0042_cc70, extra_data::classes::weapon_mod_slots_extra_delete(u32, u32) -> u32),
    )
    .goes_by_address(BATCH_NATIVES)
    .xd_data_delete()
    .run()
    .assert_same();
}

#[test]
fn xq_weapon_mod_slots_extra_drop() {
    Diff::new(entry!(
        0x0042_cca0,
        extra_data::classes::weapon_mod_slots_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x20, 0x0042_cca0)
    .run()
    .assert_same();
}

#[test]
fn xq_securitron_face_extra_new() {
    Diff::new(entry!(0x0042_ccc0, extra_data::classes::securitron_face_extra_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_on_pattern(0x20, 0x0042_ccc0)
        .run()
        .assert_same();
}

#[test]
fn xq_securitron_face_extra_delete() {
    Diff::new(
        entry!(0x0042_cd40, extra_data::classes::securitron_face_extra_delete(u32, u32) -> u32),
    )
    .goes_by_address(BATCH_NATIVES)
    .xd_data_delete()
    .run()
    .assert_same();
}

#[test]
fn xq_securitron_face_extra_drop() {
    Diff::new(entry!(
        0x0042_cd70,
        extra_data::classes::securitron_face_extra_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x20, 0x0042_cd70)
    .run()
    .assert_same();
}

#[test]
fn xq_list_at_is_empty() {
    Diff::new(entry!(0x0042_cde0, extra_data::classes::list_at_is_empty(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xq_list_word()
        .run()
        .assert_same();
}

#[test]
fn xq_given_word() {
    Diff::new(entry!(0x0042_ce00, extra_data::classes::given_word() -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xq_given_word()
        .run()
        .assert_same();
}

#[test]
fn xq_flag_2_of_244() {
    Diff::new(entry!(0x0042_ce10, extra_data::classes::flag_2_of_244(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xq_flag_word(0x250, 0x0042_ce10, 0x244)
        .run()
        .assert_same();
}

#[test]
fn xq_buffer_flags_to() {
    Diff::new(entry!(0x0042_ce30, extra_data::classes::buffer_flags_to(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .xd_copies(0x0042_ce30)
        .run()
        .assert_same();
}

#[test]
fn xq_set_flag_8_of_28() {
    Diff::new(entry!(
        0x0042_ce50,
        extra_data::classes::set_flag_8_of_28(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xq_set_flag_word(0x30, 0x0042_ce50, 0x28)
    .run()
    .assert_same();
}

#[test]
fn xq_flag_8_of_28() {
    Diff::new(entry!(0x0042_ce90, extra_data::classes::flag_8_of_28(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .xq_flag_word(0x30, 0x0042_ce90, 0x28)
        .run()
        .assert_same();
}

#[test]
fn xq_copy_byte_d_to_c() {
    Diff::new(entry!(
        0x0042_dd70,
        extra_data::classes::copy_byte_d_to_c(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x20, 0x0042_dd70)
    .run()
    .assert_same();
}

// ---- The extra data family's save and load functions (`00422c40` to `0042dae0`) --------------

/// Where the save and load world keeps its state: the objects' vtable, which format's types a
/// 1-byte read gives, the count of those reads, and the reach test's list of the stand-ins that ran
/// (a count, then their addresses).
const XS_VT: u32 = CONTROL + 0x5e0;
const XS_FORMAT: u32 = CONTROL + 0x5e4;
const XS_BYTE_READS: u32 = CONTROL + 0x5e8;
/// A type the first byte read gives instead (0 for none): a Diff that runs one arm in every seed.
const XS_FIRST_KIND: u32 = CONTROL + 0x5ec;
/// The world's array vtable (allocate, free, reallocate: the friend hits' time stamps), and whether
/// JIP's handlers at the save's and load's seams take type 0x27 over (1) or leave it to the vanilla
/// arm (0).
const XS_ARRAY_VT: u32 = CONTROL + 0x5f0;
const XS_JIP_TAKES: u32 = CONTROL + 0x5f4;
/// Whether [`xs_world`] put JIP's handlers at the seams (1).
const XS_JIP_HANDLERS: u32 = CONTROL + 0x5f8;
const XS_HITS_N: u32 = CONTROL + 0x600;
const XS_HITS: u32 = CONTROL + 0x604;
const XS_HITS_MAX: u32 = 0x3f;
/// Every slot of the world's objects but the first four (the references, forms, packages and
/// creatures the arms call through), and the buffer's slots 0 to 0xc (its words at +0x40 to +0x4c).
const XS_SLOT_FN: u32 = 0x00ff_c400;
const XS_BUFFER_FNS: [u32; 4] = [0x00ff_c410, 0x00ff_c414, 0x00ff_c418, 0x00ff_c41c];
/// The save-load object's global, the save kind table, the sequence names, the object manager,
/// the player, the debug switch, the word `0042ce00` answers.
const XS_SAVE_LOAD: u32 = 0x011d_e45c;
const XS_KIND_TABLE: u32 = 0x0118_3d30;
const XS_SEQUENCES: u32 = 0x0119_77d8;
const XS_MANAGER: u32 = 0x011d_df38;
const XS_PLAYER: u32 = 0x011d_ea3c;
const XS_DEBUG: u32 = 0x011d_e4ec;
const XS_GIVEN: u32 = 0x011c_6444;
/// Save versions: before the lock's fields, the sequence index's two, before the lock's extra id
/// ends, the first with blocks, before and from the scale's end, the first without blocks.
const XS_VERSIONS: [u32; 7] = [0x14, 0x16, 0x19, 0x1f, 0x42, 0x43, 0x5a];
/// Buffer versions: before the player's removal ends, before the lock's words, before the forms of
/// type 0x8b, after.
const XS_BUFFER_VERSIONS: [u32; 4] = [0x0d, 0x0e, 0x10, 0x12];
/// Save kind masks and words: none, single bits, the created-only bit, the leveled creature's mask,
/// the timer's bit, all but the created-only bit (twice).
const XS_MASKS: [u32; 8] = [
    0,
    1,
    2,
    0x4000_0001,
    0x0800_0020,
    0x0402_0000,
    0xbfff_ffff,
    0xbfff_ffff,
];
/// A buffer's save kind: all (three times), single bits, the leveled creature's mask, the timer's.
const XS_KINDS_SAVED: [u32; 7] = [u32::MAX, u32::MAX, u32::MAX, 1, 2, 0x0800_0020, 0x0402_0000];
/// A buffer's counted value: two to eight.
const XS_LOAD_COUNTS: [u32; 4] = [2, 3, 5, 8];
/// What a 4-byte read gives: the block tag, 0, a small index, the sequence names' last and one past,
/// a signalling NaN, 1.0.
const XS_READ_WORDS: [u32; 7] = [0x424c_4f4b, 0, 3, 0xf4, 0xf5, 0x7fa0_0001, 0x3f80_0000];
/// What a 2-byte read or a counted value gives: one to three, none, many.
const XS_COUNTS: [u32; 5] = [1, 2, 3, 0, 0x30];
/// An id a load reads: none, a created one (its page mapped), or a block of the pool (the lookup,
/// `xf_lookup`, finds a form for some): the old format's arms hand ids on as references.
fn xs_id(e: &mut Engine) -> u32 {
    match xf_draw(e, XF_POOL + 2) {
        0 => 0,
        1 => 0xff00_0001,
        pick => e.mem.u32(XF_POOL_AT + 4 * (pick - 2)),
    }
}
/// The types the old format's functions know, and two they do not (0x05, 0x93).
const XS_OLD_KINDS: &[u32] = &[
    0x0c, 0x18, 0x19, 0x1b, 0x1d, 0x1f, 0x2a, 0x2b, 0x30, 0x39, 0x3a, 0x41, 0x46, 0x4d, 0x4e, 0x2e,
    0x21, 0x05, 0x93,
];
/// The types the buffered format's arms know, and one they do not (0x05).
const XS_BUFFER_KINDS: &[u32] = &[
    0x16, 0x3e, 0x90, 0x91, 0x1f, 0x24, 0x45, 0x5f, 0x25, 0x30, 0x23, 0x56, 0x5c, 0x5d, 0x1e, 0x27,
    0x28, 0x4a, 0x26, 0x8d, 0x4e, 0x21, 0x22, 0x1c, 0x49, 0x6c, 0x74, 0x55, 0x3c, 0x39, 0x46, 0x89,
    0x0d, 0x5b, 0x19, 0x18, 0x1b, 0x5e, 0x1d, 0x73, 0x75, 0x35, 0x70, 0x2c, 0x7c, 0x6e, 0x1a, 0x2a,
    0x2f, 0x32, 0x33, 0x3f, 0x4d, 0x2b, 0x60, 0x2e, 0x54, 0x50, 0x8b, 0x8f, 0x92, 0x05, 0x2e, 0x5f,
    0x5e, 0x35, 0x2c, 0x0d,
];
/// The types the buffered fix-up and the marked-only arms look at, put in the list in turn.
const XS_TURN_KINDS: &[u32] = &[
    0x1c, 0x0d, 0x6c, 0x32, 0x33, 0x39, 0x55, 0x2b, 0x19, 0x1d, 0x70, 0x3c, 0x1a, 0x46, 0x5f, 0x89,
    0x35, 0x2c, 0x54, 0x2e, 0x5e, 0x75,
];
const XS_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71,
];

/// The stand-in at `A` ran (the reach test reads the list).
fn xs_mark(e: &mut Engine, at: u32) {
    let n = e.mem.u32(XS_HITS_N);
    if (0..n).any(|i| e.mem.u32(XS_HITS + 4 * i) == at) || n >= XS_HITS_MAX {
        return;
    }
    e.mem.set_u32(XS_HITS + 4 * n, at);
    e.mem.set_u32(XS_HITS_N, n + 1);
}

/// The stand-ins that ran.
fn xs_hits(e: &Engine) -> Vec<u32> {
    (0..e.mem.u32(XS_HITS_N))
        .map(|i| e.mem.u32(XS_HITS + 4 * i))
        .collect()
}

/// The arrays' allocate (slot 4): room past what was asked (the shrinking removal moves the size less
/// one past its index, as the exe does).
fn xt_allocate_fn(e: &mut Engine, a: &[u32]) -> Ret {
    let block = e.mem.alloc(4 * (a[1].clamp(1, 0x40) + 8));
    for i in 0..a[1].clamp(1, 0x40) {
        e.mem.set_u32(block + 4 * i, 0x5a5a_5a5a);
    }
    ret(block)
}

/// The arrays' reallocate (slot 0xc): a new block with what fits of the old one.
fn xt_reallocate_fn(e: &mut Engine, a: &[u32]) -> Ret {
    let n = a[2].clamp(1, 0x40);
    let block = e.mem.alloc(4 * n);
    let keep = e.mem.block_size(a[1]).unwrap_or(0).min(4 * n);
    for i in (0..keep).step_by(4) {
        let w = e.mem.u32(a[1] + i);
        e.mem.set_u32(block + i, w);
    }
    ret(block)
}

/// [`xt_allocate_fn`] and [`xt_reallocate_fn`] marked, for the reach test.
fn xt_allocate_marked(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, XT_ALLOCATE_FN);
    xt_allocate_fn(e, a)
}

fn xt_reallocate_marked(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, XT_REALLOCATE_FN);
    xt_reallocate_fn(e, a)
}

/// A callee of another unit: marked, counted, its first word answered.
fn xs_hit<const A: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, A);
    noted(e, a)
}

/// A callee answering 0 or 1.
fn xs_coin<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, A);
    ret(xf_draw(e, 2))
}

/// A callee answering none or a block of the pool.
fn xs_pick<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, A);
    let pick = xf_draw(e, XF_POOL + 1);
    ret(if pick == 0 {
        0
    } else {
        e.mem.u32(XF_POOL_AT + 4 * (pick - 1))
    })
}

/// A callee answering 0 or all ones (a package's procedure type).
fn xs_none_or_all<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, A);
    ret([0, u32::MAX][xf_draw(e, 2) as usize])
}

/// A constructor: the world's object vtable at +0 (when the block is there), the block answered.
fn xs_built<const A: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, A);
    if a[0] != 0 {
        for offset in (0..0x20).step_by(4) {
            e.mem.set_u32(a[0] + offset, 0);
        }
        let vt = e.mem.u32(XS_VT);
        e.mem.set_u32(a[0], vt);
    }
    ret(a[0])
}

/// A constructor of an extra data of type `K` ([`built`]), marked.
fn xs_extra<const A: u32, const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, A);
    for offset in (0xc..0x20).step_by(4) {
        e.mem.set_u32(a[0] + offset, 0);
    }
    built::<K>(e, a)
}

/// The friend hits' constructor (`00435c40`, type 0x45): [`xs_extra`]'s, its time stamps an empty
/// array of the world's array vtable (the part 5 file's set size runs on it).
fn xs_friend_hits_new(e: &mut Engine, a: &[u32]) -> Ret {
    let made = xs_extra::<0x0043_5c40, 0x45>(e, a);
    let vt = e.mem.u32(XS_ARRAY_VT);
    e.mem.set_u32(a[0] + 0xc, vt);
    made
}

/// JIP's type 0x27 arm of the buffered save (`0x427F30`, handed the buffer and the extra data):
/// noted with the extra data's type and payload word, as JIP's hook reads them; it takes the type
/// over in the seeds [`XS_JIP_TAKES`] says.
fn jip_save_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let kind = u32::from(e.mem.u8(a[1] + 4));
    let payload = e.mem.u32(a[1] + 0xc);
    xd_site_note(e, 0x0042_7f30, &[a[0], a[1], kind, payload]);
    (e.mem.u32(XS_JIP_TAKES) != 0).then_some(0)
}

/// JIP's type 0x27 arm of the buffered load (`0x42C328`, handed the list and the buffer): noted; it
/// takes the type over in the seeds [`XS_JIP_TAKES`] says.
fn jip_load_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    xd_site_note(e, 0x0042_c328, a);
    (e.mem.u32(XS_JIP_TAKES) != 0).then_some(0)
}

/// The reach test's stand-ins over the part 5 file's functions the arms call (the Diffs run them as
/// they are): marked, each as it stood in before them.
fn xs_reach_stand_ins(e: &mut Engine) {
    // The objects unit's constructors and the limbs' compare (native in the extra data family, so the
    // Diffs run them): this test, on the translation alone, keeps the world's stand-ins for them.
    e.register(0x0043_0660, xs_coin::<0x0043_0660>);
    macro_rules! extras {
        ($($a:expr => $k:expr),* $(,)?) => { $( e.register($a, xs_extra::<$a, $k>); )* };
    }
    extras! {
        0x0043_2650 => 0x18, 0x0043_2810 => 0x19, 0x0043_0dd0 => 0x1d, 0x0043_11f0 => 0x2e,
        0x0043_29d0 => 0x35, 0x0043_08c0 => 0x49, 0x0043_24a0 => 0x4d, 0x0043_0f30 => 0x7c,
        0x0043_0200 => 0x5f,
    }
    e.register(0x0042_f5f0, xs_resize::<0x0042_f5f0>);
    e.register(0x0042_f780, xs_store::<0x0042_f780>);
    e.register(0x0042_dee0, xs_hit::<0x0042_dee0>);
    e.register(0x0042_e680, xs_hit::<0x0042_e680>);
    e.register(0x0042_e250, xs_pick::<0x0042_e250>);
}

/// A maker of an object: a new block of 0x80 bytes with the world's object vtable.
fn xs_object<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, A);
    let block = e.mem.alloc(0x80);
    let vt = e.mem.u32(XS_VT);
    e.mem.set_u32(block, vt);
    ret(block)
}

/// A store of the second word at the first (`NiPointer`'s assignment of a handle).
fn xs_store<const A: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, A);
    e.mem.set_u32(a[0], a[1]);
    Ret::default()
}

/// The world's objects' slots: 0, 1 or the object.
fn xs_slot(e: &mut Engine, a: &[u32]) -> Ret {
    ret([0, 1, a[0]][xf_draw(e, 3) as usize])
}

/// `size` bytes at `at` copied to a stream whose position is the word at `position` (when they fit
/// before the word after it), the position moved on.
fn xs_stream_write(e: &mut Engine, position: u32, at: u32, size: u32) {
    let p = e.mem.u32(position);
    if p.wrapping_add(size) <= e.mem.u32(position + 4) {
        for i in 0..size {
            let byte = e.mem.u8(at + i);
            e.mem.set_u8(p + i, byte);
        }
    }
    e.mem.set_u32(position, p.wrapping_add(size));
}

/// `size` bytes read to `at`: a type of the world's format for a byte (in turn from the seed's, so
/// each type is the first read of some seed), a count for two
/// bytes, a drawn word for four, drawn words for more.
fn xs_stream_read(e: &mut Engine, at: u32, size: u32) {
    match size {
        1 => {
            let k = e.mem.u32(XS_BYTE_READS);
            e.mem.set_u32(XS_BYTE_READS, k + 1);
            let kinds = if e.mem.u32(XS_FORMAT) == 0 {
                XS_OLD_KINDS
            } else {
                XS_BUFFER_KINDS
            };
            let seed = e.mem.u32(XF_SEED);
            let kind = kinds[((seed + k * 5) % kinds.len() as u32) as usize];
            let first = e.mem.u32(XS_FIRST_KIND);
            let kind = if k == 0 && first != 0 { first } else { kind };
            e.mem.set_u8(at, kind as u8);
        }
        2 => {
            let count = XS_COUNTS[xf_draw(e, 5) as usize];
            e.mem.set_u16(at, count as u16);
        }
        _ => {
            for i in (0..size).step_by(4) {
                let word = XS_READ_WORDS[xf_draw(e, 7) as usize];
                for (k, byte) in word.to_le_bytes().into_iter().enumerate() {
                    if i + (k as u32) < size {
                        e.mem.set_u8(at + i + k as u32, byte);
                    }
                }
            }
        }
    }
}

/// `TESSaveLoadGame`'s write (`thiscall(save, at, size)`): into the save's stream.
fn xs_write(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0085_79b0);
    xs_stream_write(e, a[0] + 0x14, a[1], a[2]);
    Ret::default()
}

/// Its read: [`xs_stream_read`], the position moved on.
fn xs_read(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0085_79e0);
    xs_stream_read(e, a[1], a[2]);
    let p = e.mem.u32(a[0] + 0x14);
    e.mem.set_u32(a[0] + 0x14, p.wrapping_add(a[2]));
    Ret::default()
}

/// Its numeric id's save: the id written to the stream.
fn xs_write_id(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0085_7a10);
    xs_stream_write(e, a[0] + 0x14, a[1], 4);
    Ret::default()
}

/// Its numeric id's load: a drawn id into the local.
fn xs_read_id(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0085_7aa0);
    let id = xs_id(e);
    e.mem.set_u32(a[1], id);
    let p = e.mem.u32(a[0] + 0x14);
    e.mem.set_u32(a[0] + 0x14, p.wrapping_add(4));
    Ret::default()
}

/// The save buffer's bytes: into the buffer's stream (+0x50).
fn xs_buffer_save(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0086_5e50);
    xs_stream_write(e, a[0] + 0x50, a[1], a[2]);
    Ret::default()
}

/// The load buffer's bytes: [`xs_stream_read`].
fn xs_buffer_load(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0086_4980);
    xs_stream_read(e, a[1], a[2]);
    Ret::default()
}

/// `LoadFormID`: a drawn id.
fn xs_load_id(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, 0x0086_48a0);
    ret(xs_id(e))
}

/// `LoadFormID_ov2`: a drawn id stored at the second word.
fn xs_load_id_at(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0086_48e0);
    let id = xs_id(e);
    e.mem.set_u32(a[1], id);
    Ret::default()
}

/// A counted value's count.
fn xs_load_count(e: &mut Engine, _: &[u32]) -> Ret {
    xs_mark(e, 0x0086_4a60);
    ret(XS_LOAD_COUNTS[xf_draw(e, 4) as usize])
}

/// A string loaded into the local: two letters.
fn xs_load_string(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0086_49a0);
    e.mem.set_u32(a[1], 0x0000_6261);
    Ret::default()
}

/// An array resized (`thiscall(array, n, 1)`): a new element block of `n` words, the count `n`.
fn xs_resize<const A: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, A);
    let n = a[1];
    let block = e.mem.alloc(4 * n.max(1));
    e.mem.set_u32(a[0] + 4, block);
    e.mem.set_u32(a[0] + 8, n);
    Ret::default()
}

/// An array's element removed: the later ones moved down, the count lowered.
fn xs_remove_at(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x009a_4320);
    let (base, n) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
    for i in a[1]..n.saturating_sub(1) {
        let word = e.mem.u32(base + 4 * (i + 1));
        e.mem.set_u32(base + 4 * i, word);
    }
    e.mem.set_u32(a[0] + 8, n.saturating_sub(1));
    Ret::default()
}

/// `BSSimpleList::Remove(&item)` (`00905330`, `thiscall(node, &item)`): handed a node after `node`
/// (as the buffered loader hands it), that node unlinked; else, as its translation does it, the
/// first node from `node` on holding the item at the address given unlinked (at `node` itself, the
/// next node's words moved into it, or its item cleared), nothing for a null item or an empty node
/// (at most 64 nodes either way).
fn xs_remove_after(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0090_5330);
    let (head, given) = (a[0], a[1]);
    let (mut node, mut previous) = (e.mem.u32(head + 4), head);
    for _ in 0..64 {
        if node == 0 {
            break;
        }
        if node == given {
            let after = e.mem.u32(node + 4);
            e.mem.set_u32(previous + 4, after);
            return Ret::default();
        }
        previous = node;
        node = e.mem.u32(node + 4);
    }
    let item = e.mem.u32(given);
    if item == 0 || e.mem.u32(head) == 0 && e.mem.u32(head + 4) == 0 {
        return Ret::default();
    }
    let (mut node, mut previous) = (head, head);
    for _ in 0..64 {
        if node == 0 || e.mem.u32(node) == item {
            break;
        }
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 || e.mem.u32(node) != item {
        return Ret::default();
    }
    if node == head {
        let second = e.mem.u32(head + 4);
        if second == 0 {
            e.mem.set_u32(head, 0);
        } else {
            let (moved, after) = (e.mem.u32(second), e.mem.u32(second + 4));
            e.mem.set_u32(head + 4, after);
            e.mem.set_u32(head, moved);
        }
    } else {
        let after = e.mem.u32(node + 4);
        e.mem.set_u32(previous + 4, after);
    }
    Ret::default()
}

/// A simple list's head node removed: the next node's words moved into it, or both cleared.
fn xs_remove_head(e: &mut Engine, a: &[u32]) -> Ret {
    xs_mark(e, 0x0063_f7b0);
    let next = e.mem.u32(a[0] + 4);
    let (item, after) = if next == 0 {
        (0, 0)
    } else {
        (e.mem.u32(next), e.mem.u32(next + 4))
    };
    e.mem.set_u32(a[0], item);
    e.mem.set_u32(a[0] + 4, after);
    Ret::default()
}

/// The forms, save and magic families' functions the save and load functions call as typed calls, which
/// stand in here (so by address).
const XS_TYPED_STAND_INS: &[u32] = &[
    0x0048_39c0,
    0x0044_a670,
    0x004f_d3e0,
    0x0086_5db0,
    0x0086_5df0,
    0x0047_cdb0,
    0x0047_d130,
    0x0047_e340,
    0x0082_54c0,
    0x0082_5550,
];

/// What the save and load functions do in place where their translations call (on top of the
/// family's): the save-load object's position, version, blocks and record, the debug switch's
/// byte, a created form's id, an array's element, a reference's parent cell, a world location's
/// constructor, a node's item store, and the buffer accessors of the family.
const XS_IN_PLACE: &[u32] = &[
    0x0045_cd60,
    0x0082_5c00,
    0x008d_f040,
    0x0086_2110,
    0x004f_d3c0,
    0x0040_8d60,
    0x0046_9860,
    0x006a_7ad0,
    0x008d_6f30,
    0x006d_5320,
    0x0072_6c60,
    0x0042_8110,
    0x0042_80f0,
    0x0042_8130,
    0x0042_ce30,
    0x0042_ce50,
    0x0042_ce90,
    0x0042_4940,
];

/// The save and load world's stand-ins.
fn xs_stand_ins(e: &mut Engine) {
    e.register(XS_SLOT_FN, xs_slot);
    e.register(XS_BUFFER_FNS[0], answer_of::<0x40>);
    e.register(XS_BUFFER_FNS[1], answer_of::<0x44>);
    e.register(XS_BUFFER_FNS[2], answer_of::<0x48>);
    e.register(XS_BUFFER_FNS[3], answer_of::<0x4c>);
    e.register(0x0085_79b0, xs_write);
    e.register(0x0085_79e0, xs_read);
    e.register(0x0085_7a10, xs_write_id);
    e.register(0x0085_7aa0, xs_read_id);
    e.register(0x0086_5e50, xs_buffer_save);
    e.register(0x0086_4980, xs_buffer_load);
    e.register(0x0086_48a0, xs_load_id);
    e.register(0x0086_48e0, xs_load_id_at);
    e.register(0x0086_4a60, xs_load_count);
    e.register(0x0086_49a0, xs_load_string);
    e.register(0x006f_2290, xs_resize::<0x006f_2290>);
    e.register(0x009a_4320, xs_remove_at);
    e.register(0x0090_5330, xs_remove_after);
    e.register(0x0063_f7b0, xs_remove_head);
    macro_rules! with {
        ($f:ident: $($a:expr),* $(,)?) => { $( e.register($a, $f::<$a>); )* };
    }
    with!(xs_hit:
        0x0043_a8f0, 0x0043_a930, 0x0043_a9a0, 0x0083_f280, 0x0083_f3e0, 0x0083_f680, 0x0042_5ff0,
        0x0054_ca90, 0x0054_8230, 0x005f_36f0, 0x0056_7490, 0x0086_5e70,
        0x0086_5f20, 0x0086_5ff0, 0x0086_5f60, 0x0086_5db0, 0x0086_5df0, 0x0086_cf00, 0x0084_5cc0,
        0x005a_e3d0, 0x009a_5f90, 0x009a_5ff0, 0x0043_5e40, 0x005a_9db0, 0x005a_9f20, 0x005a_8b80,
        0x005a_8bc0, 0x005a_bf60, 0x005a_a090, 0x0047_5920, 0x0047_59a0, 0x0040_a1e0, 0x0082_54c0,
        0x0040_a250, 0x0082_5550, 0x0080_6a10, 0x0080_6a90, 0x0080_6b00, 0x0080_6b50, 0x0083_fb10,
        0x0083_fbe0, 0x0043_aa40, 0x0043_aaa0, 0x0083_5fe0, 0x0040_37d0, 0x0043_8260, 0x0043_8280,
        0x0047_7ce0, 0x0084_aa30, 0x008b_6820, 0x008b_6ae0, 0x008a_dc50, 0x0057_5690,
        0x004d_1440, 0x004d_1610, 0x004d_1960, 0x0067_77b0, 0x009e_b9c0, 0x0093_6a20, 0x0047_e340,
        0x0047_cdb0,
    );
    with!(xs_coin: 0x0042_5fd0);
    with!(xs_pick: 0x0085_a240, 0x0047_7bc0, 0x0097_24e0, 0x0066_e330, 0x004b_f220);
    with!(xs_object: 0x008c_6ca0, 0x0067_0b90, 0x0047_d130);
    with!(xs_built: 0x0043_a160, 0x0083_da50, 0x0043_7c10, 0x0060_1170, 0x005f_7230);
    macro_rules! extras {
        ($($a:expr => $k:expr),* $(,)?) => { $( e.register($a, xs_extra::<$a, $k>); )* };
    }
    extras! {
        0x0082_5a10 => 0x32, 0x0082_5ea0 => 0x33,
        0x0043_5920 => 0x39,
        0x0043_6ac0 => 0x55, 0x0043_6cb0 => 0x5e,
        0x0043_7440 => 0x73, 0x0043_7690 => 0x75,
        0x0043_7c40 => 0x8b,
    }
    e.register(0x0043_5c40, xs_friend_hits_new);
    // A package's procedure type: none or all ones (the same address as the topic's check).
    e.register(0x0096_11e0, xs_none_or_all::<0x0096_11e0>);
}

/// The save and load world: [`xf_world`]'s pool (each block an object with the world's vtable at +0,
/// of its class: [`xf_refused`]), the save-load object (its stream, version, record being loaded
/// and record being saved drawn), the save kind table's masks, the sequence names, the debug
/// switch, the object manager and the player, a buffer (its version, reference, flag or reference, owner, save kind, flag word and
/// flags drawn; its own stream), and a list of 3 to 5 extra data of the format's types (their fields from the
/// pool; the arrays of types 0x45, 0x7c and 0x5f with small counts), each type at the head in turn. Answers (list, the buffer's first object word, the buffer).
fn xs_world(e: &mut Engine, seed: u32, buffered: bool) -> [u32; 3] {
    let (w, pool) = xf_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x5851_f42d) ^ 0x0042_8150);
    e.mem.set_u32(XS_FORMAT, u32::from(buffered));
    let kinds = if buffered {
        XS_BUFFER_KINDS
    } else {
        XS_OLD_KINDS
    };
    // The objects' vtable: the world's first four slots where they are set, else the stand-in; in
    // two copies, of the class every cast finds and of the one none does (the block stays, so the
    // blocks after it are where they were).
    let block = e.mem.alloc(0x400);
    let world_vt = e.mem.u32(XD_VT);
    for offset in (0..0x400).step_by(4) {
        let world = if offset < 0x10 {
            e.mem.u32(world_vt + offset)
        } else {
            0
        };
        let slot = if world != 0 { world } else { XS_SLOT_FN };
        e.mem.set_u32(block + offset, slot);
    }
    for (i, at) in XS_VTS.into_iter().enumerate() {
        for offset in (0..0x400).step_by(4) {
            let slot = e.mem.u32(block + offset);
            e.mem.set_u32(at + offset, slot);
        }
        let class = xd_class(e, i == 1);
        Rtti::give(e, at, class);
    }
    let vt = XS_VTS[0];
    e.mem.set_u32(XS_VT, vt);
    e.mem.set_u32(0, vt);
    // The extra data built from here on (the chain, the constructors' stand-ins) take it too, the
    // world chain's payload page holds it, and `operator new` never fails here (a failed lock's
    // allocation would read the stream into address 0, as the exe would).
    e.mem.set_u32(XD_VT, vt);
    for offset in (0..0x1000).step_by(4) {
        e.mem.set_u32(0x1000 + offset, vt);
    }
    e.mem.set_u32(XD_NEW_FAILS, 0);
    // Each pool block an object, some of the class no cast finds ([`xf_refused`]); no small ids
    // (page 0 holds no objects).
    for (i, &block) in pool.iter().enumerate() {
        for offset in (4..0x100).step_by(4) {
            if XF_SMALL.contains(&e.mem.u32(block + offset)) {
                e.mem.set_u32(block + offset, 0);
            }
        }
        e.mem
            .set_u32(block, XS_VTS[usize::from(xf_refused(seed, i))]);
    }
    xs_stand_ins(e);
    let array_vt = e.mem.alloc(0x10);
    xt_array_vtable(e, array_vt);
    e.mem.set_u32(XS_ARRAY_VT, array_vt);
    // JIP's type 0x27 arms of the buffered save and load where its handler is in: taken over in
    // half those seeds, left to the vanilla arm in the rest.
    if w.jip >= 2 {
        use engine_core::extend::{Owner, SiteSlot};
        e.on_site(SiteSlot::new(Owner::Jip, 0x0042_7f30), jip_save_seam);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0042_c328), jip_load_seam);
        e.mem.set_u32(XS_JIP_TAKES, seed / 2 % 2);
        e.mem.set_u32(XS_JIP_HANDLERS, 1);
    }
    let pick = |d: &mut Draw| -> u32 {
        let i = d.next(pool.len() as u32 + 1) as usize;
        if i == 0 {
            0
        } else {
            pool[i - 1]
        }
    };
    // The save-load object and its stream.
    let save = e.mem.alloc(0x100);
    let stream = e.mem.alloc(0x1000);
    e.mem.set_u32(save + 0x14, stream);
    e.mem.set_u32(save + 0x18, stream + 0x1000);
    e.mem
        .set_u8(save + 0x80, XS_VERSIONS[d.next(7) as usize] as u8);
    let record = pick(&mut d);
    e.mem.set_u32(save + 0x84, record);
    let record = pick(&mut d);
    e.mem.set_u32(save + 0x88, record);
    e.mem.set_u32(XS_SAVE_LOAD, save);
    e.mem.set_u8(XS_DEBUG, u8::from(d.next(3) == 0));
    // The tables.
    e.map(0x0118_3000, 0x2000);
    // Words read as pointers: the stand-ins' page (the objects' slots), and the vtables of the
    // classes the family's constructors build (each slot the extra data's delete).
    e.map(0x00ff_c000, 0x1000);
    e.map(0xff00_0000, 0x1000);
    // The words a read gives, where a walk follows one as a pointer: zeros.
    for page in [0x3f80_0000, 0x424c_4000, 0x7fa0_0000] {
        e.map(page, 0x1000);
    }
    // The thread cache's decoy's payload (`xd_world`) is an object too, and so is the created id
    // read as a form (the poison's magic item).
    e.mem.set_u32(0xeec0, vt);
    e.mem.set_u32(0xff00_0001, vt);
    // ... and its payload none, so a list and an object reached through it are not the same block.
    let tls = e.tls();
    let decoy = e.mem.u32(tls + 0x10);
    for offset in [0xc, 0x10, 0x14] {
        e.mem.set_u32(decoy + offset, 0);
    }
    // Where the cache answers the decoy for the run-once packages (type 0x1b), a decoy of their own
    // with no list: the shared one's payload holds another type's word by the time the loader asks
    // for 0x1b, and the run-once set walks it as a list.
    if e.mem.u32(tls + 0x10 + 4 * 0x1b) == decoy {
        let own = e.mem.alloc(0x20);
        for (k, word) in [vt, 0xee, 0, 0, 0, 0].into_iter().enumerate() {
            e.mem.set_u32(own + 4 * k as u32, word);
        }
        e.mem.set_u32(tls + 0x10 + 4 * 0x1b, own);
    }
    e.map(0x0101_5000, 0x1000);
    for offset in (0..0x1000).step_by(4) {
        e.mem.set_u32(0x0101_5000 + offset, EXTRA_VT_FN);
    }
    for kind in 0..0x93 {
        let mask = XS_MASKS[d.next(8) as usize];
        e.mem.set_u32(XS_KIND_TABLE + 4 * kind, mask);
    }
    e.map(0x0119_7000, 0x3000);
    for index in 0..0xf5 {
        let name = pick(&mut d);
        e.mem.set_u32(XS_SEQUENCES + 0x24 * index, name);
    }
    e.map(0x011c_6000, 0x1000);
    e.mem.set_u32(XS_GIVEN, [0, 1, 0x40][d.next(3) as usize]);
    let manager = e.mem.alloc(0x300);
    e.mem.set_u32(manager + 0x244, d.next(4));
    e.mem.set_u32(XS_MANAGER, manager);
    let player = pick(&mut d);
    e.mem.set_u32(XS_PLAYER, player);
    // The buffer.
    let buffer = e.mem.alloc(0x80);
    let buffer_vt = e.mem.alloc(0x10);
    for (i, &slot) in XS_BUFFER_FNS.iter().enumerate() {
        e.mem.set_u32(buffer_vt + 4 * i as u32, slot);
    }
    e.mem.set_u32(buffer, buffer_vt);
    e.mem
        .set_u32(buffer + 0x17, XS_KINDS_SAVED[d.next(7) as usize]);
    e.mem.set_u32(
        buffer + 0x28,
        [0, 8, 0xffff_fff7, u32::MAX][d.next(4) as usize],
    );
    e.mem.set_u32(buffer + 0x2c, XS_MASKS[d.next(8) as usize]);
    e.mem
        .set_u32(buffer + 0x40, XS_BUFFER_VERSIONS[d.next(4) as usize]);
    for offset in [0x44, 0x48, 0x4c] {
        let object = pick(&mut d);
        e.mem.set_u32(buffer + offset, object);
    }
    // No owner in a third of the seeds.
    if seed % 3 == 0 {
        e.mem.set_u32(buffer + 0x4c, 0);
    }
    let buffer_stream = e.mem.alloc(0x1000);
    e.mem.set_u32(buffer + 0x50, buffer_stream);
    e.mem.set_u32(buffer + 0x54, buffer_stream + 0x1000);
    // The list.
    let n = 1 + d.next(3);
    xf_chain(e, &w, &pool, &mut d, kinds, n);
    let count = kinds.len() as u32;
    for j in 0..4 {
        let kind = kinds[((seed * 4 + j) % count) as usize];
        xf_chain(e, &w, &pool, &mut d, &[kind], 1);
    }
    if !buffered {
        // A persistent cell in every old-format list, which its loader takes the reference out of.
        xf_chain(e, &w, &pool, &mut d, &[0x0c], 1);
    }
    if buffered {
        // The marked-only arms' types and the package in every buffered list.
        for kind in [0x2c, 0x54, 0x19] {
            xf_chain(e, &w, &pool, &mut d, &[kind], 1);
        }
        let turns = XS_TURN_KINDS.len() as u32;
        for j in 0..4 {
            let kind = XS_TURN_KINDS[((seed * 4 + j) % turns) as usize];
            xf_chain(e, &w, &pool, &mut d, &[kind], 1);
        }
    }
    let mut x = e.mem.u32(w.list + 4);
    while x != 0 {
        for offset in (0xc..0x40).step_by(4) {
            if XF_SMALL.contains(&e.mem.u32(x + offset)) {
                e.mem.set_u32(x + offset, 0);
            }
        }
        // A persistent cell's cell is a block of the pool, not a word of the payload page: the
        // save reads its flags and world space (`GetWorldSpace`), then the world space's id.
        if e.mem.u32(x + 4) == 0x0c && (0x1000..0x2000).contains(&e.mem.u32(x + 0xc)) {
            e.mem.set_u32(x + 0xc, pool[0]);
        }
        match e.mem.u32(x + 4) {
            // A list of three nodes, each holding none, a record whose first word is 0, or a record
            // whose first word is a block of the pool (as an id, the lookup finds some).
            0x1b | 0x1d | 0x35 | 0x5e | 0x73 => {
                let mut next = 0;
                for _ in 0..3 {
                    let item = match d.next(3) {
                        0 => 0,
                        which => {
                            let record = e.mem.alloc(0x30);
                            let first = if which == 1 { 0 } else { pick(&mut d) };
                            e.mem.set_u32(record, first);
                            record
                        }
                    };
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node, item);
                    e.mem.set_u32(node + 4, next);
                    next = node;
                }
                e.mem.set_u32(x + 0xc, next);
            }
            0x45 | 0x7c => {
                let elements = e.mem.alloc(0x10);
                e.mem.set_u32(x + 0x10, elements);
                let count = d.next(3);
                e.mem.set_u32(x + 0x14, count);
                // The friend hits' array of the world's vtable, as full as it is long (the part 5
                // file's set size runs on it).
                if e.mem.u32(x + 4) == 0x45 {
                    e.mem.set_u32(x + 0xc, array_vt);
                    e.mem.set_u32(x + 0x18, count);
                }
            }
            0x5f => {
                let records = e.mem.alloc(0x10);
                let n = d.next(3);
                for i in 0..n {
                    let entry = e.mem.alloc(0x20);
                    for offset in (0..0x20).step_by(4) {
                        let word = xf_field(&mut d, &pool);
                        e.mem.set_u32(entry + offset, word);
                    }
                    let forms = e.mem.alloc(0x10);
                    e.mem.set_u32(entry + 8, forms);
                    e.mem.set_u32(entry + 0xc, d.next(3));
                    e.mem.set_u32(records + 4 * i, entry);
                }
                e.mem.set_u32(x + 0x24, records);
                e.mem.set_u32(x + 0x28, n);
            }
            _ => {}
        }
        x = e.mem.u32(x + 8);
    }
    // A created reference (its id from 0xff000000) in a quarter of the seeds.
    if seed % 4 == 3 {
        for offset in [0x44, 0x48] {
            let object = e.mem.u32(buffer + offset);
            if object != 0 {
                e.mem.set_u32(object + 0xc, 0xff00_0001);
            }
        }
    }
    // A lock's data a copy of its pool block: its load writes the level byte at +0, over the
    // block's vtable, which a cast of the block as a form reads.
    let mut x = e.mem.u32(w.list + 4);
    while x != 0 {
        let lock = e.mem.u32(x + 0xc);
        if e.mem.u32(x + 4) == 0x2a && pool.contains(&lock) {
            let copy = e.mem.alloc(0x20);
            for offset in (0..0x20).step_by(4) {
                let word = e.mem.u32(lock + offset);
                e.mem.set_u32(copy + offset, word);
            }
            e.mem.set_u32(x + 0xc, copy);
        }
        x = e.mem.u32(x + 8);
    }
    let first = e.mem.u32(buffer + 0x44);
    [w.list, first, buffer]
}

/// The save and load functions' families and stand-ins.
trait XsCase {
    fn xs_case(self) -> Diff;
    fn xs_old(self) -> Diff;
    fn xs_buffered(self) -> Diff;
}

impl XsCase for Diff {
    fn xs_case(self) -> Diff {
        self.xf_case()
            .ignore_calls(XS_IN_PLACE)
            .goes_by_address(XS_TYPED_STAND_INS)
    }

    /// (list, change flags, reference) over the old format's world.
    fn xs_old(self) -> Diff {
        self.xs_case()
            .max_cases(XS_SEEDS.len() * 3)
            .inputs(&[Input::Of(XS_SEEDS), Input::Of(&[0, 0x1002_1000, u32::MAX])])
            .setup(|e, case| {
                let [list, reference, _] = xs_world(e, case.word(0), false);
                vec![list, case.word(1), reference]
            })
    }

    /// (list, buffer) over the buffered format's world.
    fn xs_buffered(self) -> Diff {
        self.xs_case()
            .max_cases(XS_SEEDS.len())
            .inputs(&[Input::Of(XS_SEEDS)])
            .setup(|e, case| {
                let [list, _, buffer] = xs_world(e, case.word(0), true);
                vec![list, buffer]
            })
    }
}

#[test]
fn xs_save_size() {
    Diff::new(entry!(
        0x0042_2c40,
        extra_data::save_game::save_size(u32, u32, u32) -> u16
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_old()
    .run()
    .assert_same();
}

#[test]
fn xs_save_game() {
    Diff::new(entry!(
        0x0042_35e0,
        extra_data::save_game::save_game(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_old()
    // The persistent cell's interior bit (the game update family's), under `GetWorldSpace`.
    .goes_by_address(&[0x0042_5fd0])
    .run()
    .assert_same();
}

#[test]
fn xs_load_game() {
    Diff::new(entry!(
        0x0042_4960,
        extra_data::save_game::load_game(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len() * 3)
    .inputs(&[Input::Of(XS_SEEDS), Input::Of(&[0, 0x1002_1010, u32::MAX])])
    .setup(|e, case| {
        let [list, reference, _] = xs_world(e, case.word(0), false);
        vec![list, case.word(1), 0x5a5a_5a5a, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn xs_save_game_buffered() {
    Diff::new(entry!(
        0x0042_6a30,
        extra_data::buffered::save_game_buffered(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_buffered()
    .run()
    .assert_same();
}

#[test]
fn xs_load_game_buffered() {
    Diff::new(entry!(
        0x0042_8150,
        extra_data::buffered::load_game_buffered(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_buffered()
    .run()
    .assert_same();
}

#[test]
fn xs_fix_up_loaded() {
    Diff::new(entry!(
        0x0042_ceb0,
        extra_data::buffered::fix_up_loaded(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len() * 2)
    .inputs(&[Input::Of(XS_SEEDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [list, first, buffer] = xs_world(e, case.word(0), true);
        let form = if case.word(1) == 0 {
            0
        } else {
            first.max(0x40)
        };
        vec![list, buffer, form]
    })
    .run()
    .assert_same();
}

#[test]
fn xs_finish_load_game() {
    Diff::new(entry!(
        0x0042_d9e0,
        extra_data::buffered::finish_load_game(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_buffered()
    .run()
    .assert_same();
}

#[test]
fn xs_clean_up_loaded() {
    Diff::new(entry!(
        0x0042_dae0,
        extra_data::buffered::clean_up_loaded(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_buffered()
    .run()
    .assert_same();
}

/// [`xs_world`]'s buffered world with JIP installed (with its fixes in half the seeds), its handlers
/// at both seams taking type 0x27 over in half the seeds; with `head`, a type 0x27 extra data at the
/// list's head that the buffer's save kind lets through.
fn xs_jip_world(e: &mut Engine, seed: u32, head: bool) -> [u32; 3] {
    use engine_core::extend::jip_patches::INSTALLED;
    use engine_core::extend::{Owner, SiteSlot};
    let [list, first, buffer] = xs_world(e, seed, true);
    e.set_jip_patches([u32::MAX, INSTALLED][(seed % 2) as usize]);
    if e.mem.u32(XS_JIP_HANDLERS) == 0 {
        e.on_site(SiteSlot::new(Owner::Jip, 0x0042_7f30), jip_save_seam);
        e.on_site(SiteSlot::new(Owner::Jip, 0x0042_c328), jip_load_seam);
    }
    e.mem.set_u32(XS_JIP_TAKES, seed / 2 % 2);
    if head {
        let mut d = Draw(seed ^ 0x0042_7f30);
        let x = xd_source(e, &mut d, 0x27);
        e.mem.set_u32(x + 8, e.mem.u32(list + 4));
        e.mem.set_u32(list + 4, x);
        let flags = e.mem.u8(list + 8 + 4) | 0x80;
        e.mem.set_u8(list + 8 + 4, flags);
        e.mem.set_u32(XS_KIND_TABLE + 4 * 0x27, 1);
        e.mem.set_u32(buffer + 0x17, u32::MAX);
    }
    [list, first, buffer]
}

/// The gates a run of `function` over the world meets, as the reach test's facts: for the buffered
/// save each saved type whose mask has the created-only bit (with the buffer's reference created or
/// not) and type 0x89 (with the buffer's slot 8 word or none); for the buffered load the version
/// tests of the first type read (the lock's words from 0x10, type 0x8b's forms from 0x12, the
/// limbs' fourth byte from 0x10).
fn xs_gates(e: &Engine, function: u32, list: u32, buffer: u32, first_kind: u32) -> Vec<String> {
    let mut gates = Vec::new();
    if function == 0x0042_6a30 {
        let reference = e.mem.u32(buffer + 0x44);
        let created = reference != 0 && e.mem.u32(reference + 0xc) >= 0xff00_0000;
        let flag = e.mem.u32(buffer + 0x48) != 0;
        let saved_kinds = e.mem.u32(buffer + 0x17);
        let mut x = e.mem.u32(list + 4);
        for _ in 0..0x40 {
            if x == 0 {
                break;
            }
            let kind = u32::from(e.mem.u8(x + 4));
            let mask = e.mem.u32(XS_KIND_TABLE + 4 * kind);
            if mask != 0 && saved_kinds & mask != 0 {
                if mask & 0x4000_0000 != 0 {
                    gates.push(format!("00426a30 created-only type, created {created}"));
                }
                if kind == 0x89 {
                    gates.push(format!("00426a30 type 0x89, flag {flag}"));
                }
            }
            x = e.mem.u32(x + 8);
        }
    }
    if function == 0x0042_8150 {
        let version = e.mem.u32(buffer + 0x40);
        match first_kind {
            0x2a => gates.push(format!(
                "00428150 type 0x2a, version from 0x10 {}",
                version >= 0x10
            )),
            0x8b => gates.push(format!(
                "00428150 type 0x8b, version from 0x12 {}",
                version >= 0x12
            )),
            0x5f => gates.push(format!(
                "00428150 type 0x5f, version from 0x10 {}",
                version >= 0x10
            )),
            _ => {}
        }
    }
    gates
}

/// The buffered save with JIP installed and a type 0x27 extra data at the head of the list in every
/// seed: JIP's arm noting the buffer, the extra data's type and payload, then taking the type over
/// or leaving it to the vanilla arm.
#[test]
fn xs_save_game_buffered_jip_arm() {
    Diff::new(entry!(
        0x0042_6a30,
        extra_data::buffered::save_game_buffered(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len())
    .inputs(&[Input::Of(XS_SEEDS)])
    .setup(|e, case| {
        let [list, _, buffer] = xs_jip_world(e, case.word(0), true);
        vec![list, buffer]
    })
    .run()
    .assert_same();
}

/// The buffered loader with JIP installed and type 0x27 the first type read in every seed: JIP's
/// arm noting the list and the buffer, then taking the type over or leaving it to the vanilla arm.
#[test]
fn xs_load_game_buffered_jip_arm() {
    Diff::new(entry!(
        0x0042_8150,
        extra_data::buffered::load_game_buffered(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len())
    .inputs(&[Input::Of(XS_SEEDS)])
    .setup(|e, case| {
        let [list, _, buffer] = xs_jip_world(e, case.word(0), false);
        e.mem.set_u32(XS_FIRST_KIND, 0x27);
        vec![list, buffer]
    })
    .run()
    .assert_same();
}

/// The save and load functions, run as their translations over the worlds, reach what they branch
/// on: the callees of every arm with one (each stand-in that ran), the JIP-less type 0x27 arms, the
/// warnings for an unknown type, the old format's tag, over- and under-read messages.
#[test]
fn the_save_and_load_worlds_reach_every_branch() {
    let mut hits = std::collections::BTreeSet::<u32>::new();
    let mut lines = std::collections::BTreeSet::<u32>::new();
    let mut facts = std::collections::BTreeSet::<String>::new();
    let mut missing: Vec<String> = Vec::new();
    // Each run as its translation: a stop is a world the Diffs could not use, listed too. The gates
    // of one function (its created-only and type 0x89 tests, the buffered loader's version tests,
    // JIP's seams) are facts of that function's own runs.
    let mut run = |seed: u32, function: u32, flags: u32, first_kind: u32, jip: bool| {
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut e = Engine::new_untyped_for_test();
            let buffered = function >= 0x0042_6a30;
            let [list, first, buffer] = if jip {
                xs_jip_world(&mut e, seed, function == 0x0042_6a30)
            } else {
                xs_world(&mut e, seed, buffered)
            };
            xs_reach_stand_ins(&mut e);
            e.mem.set_u32(XS_FIRST_KIND, first_kind);
            let mut gates = xs_gates(&e, function, list, buffer, first_kind);
            match function {
                0x0042_4960 => e.call(function, &args![list, flags, 0u32, first]),
                0x0042_2c40 | 0x0042_35e0 => e.call(function, &args![list, flags, first]),
                0x0042_ceb0 => e.call(function, &args![list, buffer, first.max(0x40)]),
                _ => e.call(function, &args![list, buffer]),
            };
            let taken = e.mem.u32(XS_JIP_TAKES) != 0;
            for row in xd_site_rows(&e) {
                if matches!(row[0], 0x0042_7f30 | 0x0042_c328) {
                    gates.push(format!(
                        "{function:08x} JIP seam {:08x}, taken {taken}",
                        row[0]
                    ));
                }
            }
            (xs_hits(&e), xf_lines(&e), gates)
        }));
        match ran {
            Ok((h, l, g)) => {
                hits.extend(h);
                lines.extend(l);
                facts.extend(g);
            }
            Err(_) => missing.push(format!("stop: {function:08x} seed {seed} flags {flags:x}")),
        }
    };
    for &seed in XS_SEEDS {
        for function in [0x0042_2c40u32, 0x0042_35e0, 0x0042_4960] {
            for flags in [0u32, 0x1002_1010] {
                run(seed, function, flags, 0, false);
            }
        }
        for function in [
            0x0042_6a30u32,
            0x0042_8150,
            0x0042_ceb0,
            0x0042_d9e0,
            0x0042_dae0,
        ] {
            run(seed, function, 0, 0, false);
        }
        run(seed, 0x0042_4960, 0, 0x0c, false);
        for first_kind in [0x2e, 0x2a, 0x8b, 0x5f] {
            run(seed, 0x0042_8150, 0, first_kind, false);
        }
        run(seed, 0x0042_6a30, 0, 0, true);
        run(seed, 0x0042_8150, 0, 0x27, true);
    }
    for fact in [
        "00426a30 created-only type, created true",
        "00426a30 created-only type, created false",
        "00426a30 type 0x89, flag true",
        "00426a30 type 0x89, flag false",
        "00428150 type 0x2a, version from 0x10 true",
        "00428150 type 0x2a, version from 0x10 false",
        "00428150 type 0x8b, version from 0x12 true",
        "00428150 type 0x8b, version from 0x12 false",
        "00428150 type 0x5f, version from 0x10 true",
        "00428150 type 0x5f, version from 0x10 false",
        "00426a30 JIP seam 00427f30, taken true",
        "00426a30 JIP seam 00427f30, taken false",
        "00428150 JIP seam 0042c328, taken true",
        "00428150 JIP seam 0042c328, taken false",
    ] {
        if !facts.contains(fact) {
            missing.push(fact.into());
        }
    }
    missing.extend(
        [
            0x0043_a8f0u32,
            0x0043_a930,
            0x0043_a9a0,
            0x0083_f280,
            0x0083_f3e0,
            0x0083_f680,
            0x0042_5ff0,
            0x0042_dee0,
            0x0054_ca90,
            0x0054_8230,
            0x005f_36f0,
            0x0056_7490,
            0x0085_a240,
            0x0042_5fd0,
            0x0085_79e0,
            0x0085_79b0,
            0x0085_7a10,
            0x0085_7aa0,
            0x0086_5e70,
            0x0086_5f20,
            0x0086_5ff0,
            0x0086_5f60,
            0x0086_5db0,
            0x0086_5df0,
            0x0086_cf00,
            0x0084_5cc0,
            0x005a_e3d0,
            0x009a_5f90,
            0x009a_5ff0,
            0x0043_5e40,
            0x005a_9db0,
            0x005a_9f20,
            0x005a_8b80,
            0x005a_8bc0,
            0x005a_bf60,
            0x005a_a090,
            0x0047_5920,
            0x0047_59a0,
            0x0040_a1e0,
            0x0082_54c0,
            0x0040_a250,
            0x0082_5550,
            0x0080_6a10,
            0x0080_6a90,
            0x0080_6b00,
            0x0080_6b50,
            0x0083_fb10,
            0x0083_fbe0,
            0x0043_aa40,
            0x0043_aaa0,
            0x0083_5fe0,
            0x0043_8260,
            0x0043_8280,
            0x0047_7bc0,
            0x0047_7ce0,
            0x0097_24e0,
            0x008c_6ca0,
            0x0042_e680,
            0x0067_0b90,
            0x0084_aa30,
            0x0066_e330,
            0x0042_f780,
            0x0043_7c10,
            0x0043_0200,
            0x0043_0660,
            0x008b_6820,
            0x008b_6ae0,
            0x008a_dc50,
            0x0057_5690,
            0x0060_1170,
            0x005f_7230,
            0x004b_f220,
            0x004d_1440,
            0x0067_77b0,
            0x009e_b9c0,
            0x0093_6a20,
            0x0042_e250,
            0x0047_cdb0,
            0x0047_d130,
            0x0047_e340,
            0x0042_f5f0,
            0x006f_2290,
            0x009a_4320,
            0x0090_5330,
            0x0063_f7b0,
            0x0096_11e0,
            0x0086_4980,
            0x0086_48a0,
            0x0086_48e0,
            0x0086_4a60,
            0x0086_49a0,
            0x0086_5e50,
        ]
        .iter()
        .filter(|at| !hits.contains(at))
        .map(|at| format!("callee {at:08x}")),
    );
    // Each message with its short form (no record): the bad tag, an unknown type, an over-read and an
    // under-read of the block, a package start location with no location.
    for (message, short) in [
        (0x0101_5718u32, 0x0101_56a8u32),
        (0x0101_5610, 0x0101_5610),
        (0x0101_5588, 0x0101_54a0),
        (0x0101_5500, 0x0101_5440),
        (0x0101_53f0, 0x0101_53f0),
    ] {
        if !lines.contains(&message) && !lines.contains(&short) {
            missing.push(format!("message {message:08x}"));
        }
    }
    assert!(missing.is_empty(), "no world reaches {missing:?}");
}

/// The old format's loader with the persistent cell as the first type read in every seed.
#[test]
fn xs_load_game_persistent_cell() {
    Diff::new(entry!(
        0x0042_4960,
        extra_data::save_game::load_game(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len())
    .inputs(&[Input::Of(XS_SEEDS)])
    .setup(|e, case| {
        let [list, reference, _] = xs_world(e, case.word(0), false);
        e.mem.set_u32(XS_FIRST_KIND, 0x0c);
        vec![list, 0, 0x5a5a_5a5a, reference]
    })
    .run()
    .assert_same();
}

/// The buffered loader with the leveled creature as the first type read in every seed.
#[test]
fn xs_load_game_buffered_leveled_creature() {
    Diff::new(entry!(
        0x0042_8150,
        extra_data::buffered::load_game_buffered(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xs_case()
    .max_cases(XS_SEEDS.len())
    .inputs(&[Input::Of(XS_SEEDS)])
    .setup(|e, case| {
        let [list, _, buffer] = xs_world(e, case.word(0), true);
        e.mem.set_u32(XS_FIRST_KIND, 0x2e);
        vec![list, buffer]
    })
    .run()
    .assert_same();
}

// ---- The extra data family's part 5 range (`0042dd90` to `00569140`) ----------------------------

/// What the part 5 range calls by address in other units, each a stand-in that counts: the menu
/// topic's forward, the said-once list's add, the actor cause's reference taken and released, the
/// map's empty-all, its table's free, the shared array's element constructions and destructions,
/// and the world's array and reference vtables' free and delete slots.
const XT_NOTED: &[u32] = &[
    0x0083_df80,
    0x005a_e3d0,
    0x0044_bbc0,
    0x0066_e2b0,
    0x0043_8af0,
    0x00aa_10f0,
    0x0043_0000,
    0x0072_ba80,
    XT_FREE_FN,
    XT_REF_DELETE_FN,
];

/// The range's typed calls into the pathing family (an array's buffer freed, the bound object
/// array's body, the shrink test), the lock-free family's (the teleport data's destructor) and the
/// forms family's lookup by id, and the save object's false body `TESObjectREFR::GetRefPersists`
/// asks (the draw family's), which the extra data Diffs do not name: they go by address, to the
/// translations or the stand-ins.
const XT_BY_ADDRESS: &[u32] = &[
    0x0066_65a0,
    0x006a_8500,
    0x006b_3eb0,
    0x006f_3170,
    XO_FORM_BY_ID,
    XR_FORM_FILE,
    XR_COMPILE_INDEX,
    XR_TEXT_LENGTH,
    0x0047_c850,
];

/// The world's array vtable's slots (allocate, free, reallocate) and its counted objects' reference
/// vtable's delete; the world's map vtable's hash and key compare.
const XT_ALLOCATE_FN: u32 = 0x00ff_c504;
const XT_FREE_FN: u32 = 0x00ff_c508;
const XT_REALLOCATE_FN: u32 = 0x00ff_c50c;
const XT_REF_DELETE_FN: u32 = 0x00ff_c514;
const XT_HASH_FN: u32 = 0x00ff_c524;
const XT_EQUAL_FN: u32 = 0x00ff_c528;
/// The vtables the range's array constructors and destructors set (`010159d4`, `01015a08`), whose
/// slots the world fills.
const XT_EXE_VTABLES: [u32; 2] = [0x0101_59d4, 0x0101_5a08];

/// The part 5 range's stand-ins (`xd_stand_ins` holds them): the counted callees, the other units'
/// constructors (each giving its type), the simple list's count, the water zone map's update, key,
/// lookup (with `map_step`), the patrol reference's test, the map table's allocation, the array's
/// add-a-slot and shrink tests, the memory manager's reallocation, and the world vtables' slots.
fn xt_stand_ins(e: &mut Engine, map_step: bool) {
    for &addr in XT_NOTED {
        e.register(addr, noted);
    }
    macro_rules! constructors {
        ($($addr:expr => $kind:expr),* $(,)?) => { $( e.register($addr, built::<$kind>); )* };
    }
    constructors! {
        0x0043_6b20 => 0x55, 0x0043_6cb0 => 0x5e,
        0x0043_76e0 => 0x75, 0x0043_7690 => 0x75, 0x0043_7510 => 0x73,
        0x0043_7750 => 0x7e, 0x0043_7970 => 0x80, 0x0043_79a0 => 0x88, 0x0043_7c40 => 0x8b,
    }
    e.register(0x005a_e380, |e, a| ret(e.mem.u32(a[0]) & 1));
    e.register(0x0043_7850, xt_water_update);
    e.register(0x004b_9ba0, |e, a| ret(e.mem.u32(a[0])));
    if map_step {
        e.register(0x006b_7f20, xt_water_lookup);
    }
    e.register(0x0043_7ab0, |e, a| ret((a[1] ^ e.mem.u32(a[0] + 0xc)) & 1));
    e.register(0x00aa_1070, |e, a| ret(junk(e, a[0].max(4))));
    e.register(0x0076_1540, xt_add_slot);
    // The reference counts' interlocked increment and decrement (the imports the dispatch family's
    // translations call).
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x0086_9600, |e, a| ret(e.mem.u32(a[0] + 8).max(1)));
    e.register(0x00aa_4150, |e, a| {
        noted(e, a);
        ret(junk(e, a[2].max(4)))
    });
    e.register(XT_ALLOCATE_FN, xt_allocate_fn);
    e.register(XT_REALLOCATE_FN, xt_reallocate_fn);
    e.register(XT_HASH_FN, |_, a| ret(a[1] % 4));
    e.register(XT_EQUAL_FN, |_, a| ret(u32::from(a[1] == a[2])));
}

/// The water zone map's update (`00437850`, `thiscall(extra, zone, flag)`): the map's count
/// (+0x18) bit 0 of `zone` and `flag` apart; the highest zone (+0x1c) none or, for bit 1 of `zone`,
/// a block whose count (+0x10) is `zone`.
fn xt_water_update(e: &mut Engine, a: &[u32]) -> Ret {
    noted(e, a);
    e.mem.set_u32(a[0] + 0x18, (a[1] ^ a[2]) & 1);
    let highest = if a[1] & 2 != 0 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 0x10, a[1]);
        block
    } else {
        0
    };
    e.mem.set_u32(a[0] + 0x1c, highest);
    Ret::default()
}

/// The water zone map's lookup (`006b7f20`, `thiscall(map, &key, &out, &other)`): the key's word
/// turned into the output, 7 into the other word.
fn xt_water_lookup(e: &mut Engine, a: &[u32]) -> Ret {
    let key = e.mem.u32(a[1]);
    e.mem.set_u32(a[2], key ^ 0x5a);
    e.mem.set_u32(a[3], 7);
    ret(1)
}

/// The shared array's add-a-slot (`00761540`): room for one more (a larger buffer from the world's
/// allocate when full), the size one more; answers the old size.
fn xt_add_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let (array, size, capacity) = (a[0], e.mem.u32(a[0] + 8), e.mem.u32(a[0] + 0xc));
    if size >= capacity {
        let old = e.mem.u32(array + 4);
        let fresh = e.mem.alloc(4 * (size + 2));
        for i in 0..size {
            let w = if old == 0 { 0 } else { e.mem.u32(old + 4 * i) };
            e.mem.set_u32(fresh + 4 * i, w);
        }
        e.mem.set_u32(array + 4, fresh);
        e.mem.set_u32(array + 0xc, size + 2);
    }
    e.mem.set_u32(array + 8, size + 1);
    ret(size)
}

/// The world's array vtable (allocate, free, reallocate at slots 1 to 3) at `at`.
fn xt_array_vtable(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, XT_FREE_FN);
    e.mem.set_u32(at + 4, XT_ALLOCATE_FN);
    e.mem.set_u32(at + 8, XT_FREE_FN);
    e.mem.set_u32(at + 0xc, XT_REALLOCATE_FN);
}

/// The objects a counted pointer holds: none, or one of two whose `NiRefObject` (+0x1c: its
/// vtable, whose slot 1 deletes; its count at +4) counts 1 or 2.
struct XtObjects([u32; 3]);

fn xt_objects(e: &mut Engine) -> XtObjects {
    let vt = e.mem.alloc(0x10);
    for slot in (0..0x10).step_by(4) {
        e.mem.set_u32(vt + slot, XT_REF_DELETE_FN);
    }
    let mut objects = [0u32; 3];
    for (i, object) in objects.iter_mut().enumerate().skip(1) {
        let block = xd_block(e, 0x30, 0x60 + i as u32);
        e.mem.set_u32(block + 0x1c, vt);
        e.mem.set_u32(block + 0x20, i as u32);
        *object = block;
    }
    XtObjects(objects)
}

/// The part 5 range's array world (both exe vtables' pages mapped and filled too): an array with
/// the world's vtable, `size` elements (0 to 4) of a buffer of `capacity` (at least `size`; no
/// buffer for 0), each none or one of the objects ([`xt_objects`]) as the seed draws.
fn xt_array(e: &mut Engine, seed: u32, size: u32, extra_room: u32) -> (u32, XtObjects) {
    xd_stand_ins(e);
    e.map(0x0101_5000, 0x1000);
    for at in XT_EXE_VTABLES {
        xt_array_vtable(e, at);
    }
    let objects = xt_objects(e);
    let vt = e.mem.alloc(0x10);
    xt_array_vtable(e, vt);
    let array = e.mem.alloc(0x10);
    let capacity = size + extra_room;
    let buffer = if capacity == 0 {
        0
    } else {
        e.mem.alloc(4 * (capacity + 8))
    };
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0042_f5f0);
    for i in 0..capacity {
        let object = objects.0[d.next(3) as usize];
        e.mem.set_u32(buffer + 4 * i, object);
    }
    for (k, word) in [vt, buffer, size, capacity].into_iter().enumerate() {
        e.mem.set_u32(array + 4 * k as u32, word);
    }
    (array, objects)
}

/// A counted pointer holding none or one of the objects.
fn xt_pointer(e: &mut Engine, objects: &XtObjects, which: u32) -> u32 {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, objects.0[which as usize % 3]);
    slot
}

/// The sizes, rooms (capacity past the size) and counts the array Diffs draw.
const XT_SIZES: &[u32] = &[0, 1, 2, 4];
const XT_ROOMS: &[u32] = &[0, 1, 3];
/// The rooms the removal draws: as [`XT_ROOMS`], and enough for the shrink test (the size no more than a
/// quarter of the capacity) with two and four elements, so a shrinking removal past index 0 runs.
const XT_REMOVE_ROOMS: &[u32] = &[0, 1, 3, 6, 12];
const XT_NEW_SIZES: &[u32] = &[0, 1, 2, 3, 5, 9];
const XT_COUNTS: &[u32] = &[0, 1, 2, 3];
/// Which object a counted pointer holds.
const XT_WHICH: &[u32] = &[0, 1, 2];
/// The objects a pointer setter is given: none, or one of the objects (read as such by the shapes).
const XT_OBJECT_WORDS: &[u32] = &[0, 0xffff_0001, 0xffff_0002];
/// The words a form's flags word (+0x2c) holds: none, bit 31, all, all but bit 31, the low bits.
const XT_FORM_FLAGS: &[u32] = &[0, 0x8000_0000, u32::MAX, 0x7fff_ffff, 0x12];
/// The types whose getters and setters the reach test looks at.
/// The types the left-out shapes run.
const XT_LEFT_OUT: [u32; 2] = [0x55, 0x69];
const XT_KINDS: [u32; 19] = [
    0x4a, 0x4d, 0x55, 0x5a, 0x5b, 0x5e, 0x5f, 0x60, 0x69, 0x6e, 0x73, 0x75, 0x7e, 0x80, 0x88, 0x8b,
    0x8d, 0x8e, 0x12,
];

/// A menu topic: its words at +0x14, +0x18 and +0x28 different, its list's first word (+0xc)
/// `count` (the simple list's count stand-in answers its bit 0).
fn xt_topic(e: &mut Engine, count: u32) -> u32 {
    let topic = xd_block(e, 0x30, 0x4d);
    e.mem.set_u32(topic + 0xc, count);
    topic
}

/// The water zone map's words (+0xc: the world's map vtable, +0x10 its four buckets, +0x14 the
/// table) in the placed extra data of type 0x7e and in the one the cache holds: two nodes in bucket
/// 1 (keys 1 and 5, values 3 and 0) and one in bucket 0 (key 0x1000, value -1).
fn xt_water_map(e: &mut Engine, placed: u32) {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, XT_HASH_FN);
    e.mem.set_u32(vt + 8, XT_EQUAL_FN);
    let table = e.mem.alloc(0x10);
    let mut node = |next: u32, key: u32, value: u32| {
        let n = e.mem.alloc(0xc);
        for (k, word) in [next, key, value].into_iter().enumerate() {
            e.mem.set_u32(n + 4 * k as u32, word);
        }
        n
    };
    let second = node(0, 5, 0);
    let first = node(second, 1, 3);
    let other = node(0, 0x1000, u32::MAX);
    e.mem.set_u32(table + 4, first);
    e.mem.set_u32(table, other);
    let cached = xe_cached(e, 0x7e);
    for x in [placed, cached] {
        if x != 0 {
            e.mem.set_u32(x + 0xc, vt);
            e.mem.set_u32(x + 0x10, 4);
            e.mem.set_u32(x + 0x14, table);
        }
    }
}

/// Whether the left-out shapes leave their type out of the list: in the seeds whose `operator new`
/// fails (the talking actor and the combat style are otherwise never missing when it fails).
fn xt_left_out(e: &Engine, _seed: u32) -> bool {
    e.mem.u32(XD_NEW_FAILS) != 0
}

/// `kind` left out: not placed, and the thread cache's entry for it none, so the lookup does not
/// answer the cache's decoy for it either.
fn xt_leave_out(e: &mut Engine, kind: u32) {
    let tls = e.tls();
    e.mem.set_u32(tls + 0x10 + 4 * kind, 0);
}

/// The part 5 range's test shapes.
trait XtShapes {
    fn xt_with_form(self) -> Diff;
    fn xt_left_out_setter(self, kind: u32) -> Diff;
    fn xt_left_out_pair(self, kind: u32) -> Diff;
    fn xt_topic_list(self) -> Diff;
    fn xt_topic(self, own: u32, with_argument: bool) -> Diff;
    fn xt_portal(self) -> Diff;
    fn xt_block_two(self, own: u32, n: u32) -> Diff;
    fn xt_delete(self, own: u32, n: u32) -> Diff;
    fn xt_water(self, map: bool) -> Diff;
    fn xt_water_update(self) -> Diff;
    fn xt_holder(self, at: u32, kind: u32) -> Diff;
    fn xt_array_and(self, own: u32, values: &'static [u32], words: usize) -> Diff;
    fn xt_resize(self) -> Diff;
    fn xt_remove_at(self) -> Diff;
    fn xt_elements(self, own: u32, with_count: bool) -> Diff;
    fn xt_move(self) -> Diff;
    fn xt_add(self) -> Diff;
    fn xt_words(self, own: u32, values: &'static [u32]) -> Diff;
    fn xt_pointers(self, own: u32, second: bool) -> Diff;
    fn xt_pointer_and(self, own: u32, values: &'static [u32]) -> Diff;
    fn xt_map(self, own: u32, flags: bool) -> Diff;
}

impl XtShapes for Diff {
    /// (list, value) as [`XdGetter::xd_setter`]'s over [`XD_VALUES`], but the type left out in the seeds
    /// [`xt_left_out`] picks, so a failed allocation meets a list without it.
    fn xt_left_out_setter(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XD_VALUES.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XD_VALUES)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                if xt_left_out(e, case.word(0)) {
                    xt_leave_out(e, kind);
                } else {
                    place_kind(e, &w, case.word(0), kind);
                }
                vec![w.list, case.word(1)]
            })
    }

    /// (list, a, b) over [`XQ_PAIR`] twice, the type left out as in [`XtShapes::xt_left_out_setter`].
    fn xt_left_out_pair(self, kind: u32) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XQ_PAIR.len() * XQ_PAIR.len())
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(XQ_PAIR),
                Input::Of(XQ_PAIR),
            ])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                if xt_left_out(e, case.word(0)) {
                    xt_leave_out(e, kind);
                } else {
                    place_kind(e, &w, case.word(0), kind);
                }
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (list, form) with the saved state's types placed or not and the form's flags word drawn.
    fn xt_with_form(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * XT_FORM_FLAGS.len())
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(XT_FORM_FLAGS)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                for kind in [0x42, 0x3d, 0x41, 0x12] {
                    place_kind(e, &w, case.word(0), kind);
                }
                let form = xd_block(e, 0x40, 0x2c);
                e.mem.set_u32(form + 0x2c, case.word(1));
                vec![w.list, form]
            })
    }

    /// (list, argument) with the info general topic placed or not, its topic none or a menu topic
    /// whose list is empty or not.
    fn xt_topic_list(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 2)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[0, 0x1234_5678])])
            .setup(|e, case| {
                let seed = case.word(0);
                let w = xd_world(e, seed);
                let placed = place_kind(e, &w, seed, 0x4d);
                let topic = match seed % 3 {
                    0 => 0,
                    n => xt_topic(e, n - 1),
                };
                xe_hold(e, placed, 0x4d, topic);
                vec![w.list, case.word(1)]
            })
    }

    /// (topic) or (topic, argument): a menu topic whose list's count is each of 0 to 3.
    fn xt_topic(self, own: u32, with_argument: bool) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                xd_stand_ins(e);
                let topic = xt_topic(e, case.word(0));
                if with_argument {
                    vec![topic, case.word(0) ^ 0x77]
                } else {
                    vec![topic]
                }
            })
    }

    /// (list, portal) with the navmesh portal placed or not and a portal record of different bytes.
    fn xt_portal(self) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x5a);
                vec![w.list, xd_block(e, 0x20, case.word(0))]
            })
    }

    /// A constructor's block of junk (`n` bytes) and two words.
    fn xt_block_two(self, own: u32, n: u32) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(XQ_PAIR.len() * XQ_PAIR.len())
            .inputs(&[Input::Of(XQ_PAIR), Input::Of(XQ_PAIR)])
            .setup(move |e, case| {
                xd_stand_ins(e);
                vec![junk(e, n), case.word(0), case.word(1)]
            })
    }

    /// A scalar deleting destructor's block (`n` bytes of different bytes) and each flag.
    fn xt_delete(self, own: u32, n: u32) -> Diff {
        self.extra_data_case_but(own)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                xd_stand_ins(e);
                e.register(0x0040_1030, nothing);
                vec![xd_block(e, n, 0x6a), case.word(0)]
            })
    }

    /// (list, value) with the water zone map placed or not: its words the world's (`map` false) or
    /// a map of the world's vtable with three nodes ([`xt_water_map`]); the value one of their keys
    /// or none of them.
    fn xt_water(self, map: bool) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 4)
            .inputs(&[Input::Of(EXTRA_SEEDS), Input::Of(&[1, 5, 0x1000, 2])])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                let placed = place_kind(e, &w, case.word(0), 0x7e);
                if map {
                    xt_water_map(e, placed);
                }
                vec![w.list, case.word(1)]
            })
    }

    /// (list, zone, flag) with the water zone map placed or not.
    fn xt_water_update(self) -> Diff {
        self.extra_data_case()
            .max_cases(EXTRA_SEEDS.len() * 8)
            .inputs(&[
                Input::Of(EXTRA_SEEDS),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1]),
            ])
            .setup(|e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), 0x7e);
                vec![w.list, case.word(1), case.word(2)]
            })
    }

    /// (holder) whose list at `at` is the world's, an extra data of `kind` placed or not.
    fn xt_holder(self, at: u32, kind: u32) -> Diff {
        self.extra_data_case()
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| {
                let w = xd_world(e, case.word(0));
                place_kind(e, &w, case.word(0), kind);
                vec![w.list.wrapping_sub(at)]
            })
    }

    /// (array) or (array, value) or (array, value, value) over the array world, the values drawn.
    fn xt_array_and(self, own: u32, values: &'static [u32], words: usize) -> Diff {
        let n = values.len();
        let cases = XT_SIZES.len() * XT_ROOMS.len() * n.pow(words as u32);
        let mut inputs = vec![Input::Of(XT_SIZES), Input::Of(XT_ROOMS)];
        inputs.extend(std::iter::repeat(Input::Of(values)).take(words));
        self.extra_data_case_but(own)
            .max_cases(cases)
            .inputs(&inputs)
            .setup(move |e, case| {
                let (size, room) = (case.word(0), case.word(1));
                let (array, _) = xt_array(e, size * 7 + room, size, room);
                let mut out = vec![array];
                out.extend((0..words).map(|k| case.word(2 + k)));
                out
            })
    }

    /// (array, new size, shrink) over the array world.
    fn xt_resize(self) -> Diff {
        self.extra_data_case()
            .max_cases(XT_SIZES.len() * XT_ROOMS.len() * XT_NEW_SIZES.len() * 2)
            .inputs(&[
                Input::Of(XT_SIZES),
                Input::Of(XT_ROOMS),
                Input::Of(XT_NEW_SIZES),
                Input::Of(&[0, 1]),
            ])
            .setup(|e, case| {
                let (size, room) = (case.word(0), case.word(1));
                let (array, _) = xt_array(e, size * 5 + room, size, room);
                vec![array, case.word(2), case.word(3)]
            })
    }

    /// (array, index, shrink) over the array world: an index within the size (non-empty arrays).
    fn xt_remove_at(self) -> Diff {
        self.extra_data_case()
            .max_cases(3 * XT_REMOVE_ROOMS.len() * 4 * 2)
            .inputs(&[
                Input::Of(&[1, 2, 4]),
                Input::Of(XT_REMOVE_ROOMS),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1]),
            ])
            .setup(|e, case| {
                let (size, room) = (case.word(0), case.word(1));
                let (array, _) = xt_array(e, size * 3 + room, size, room);
                vec![array, case.word(2) % size, case.word(3)]
            })
    }

    /// (array, address, count): the array's own buffer (its elements) or none (with no elements),
    /// each count.
    fn xt_elements(self, own: u32, with_count: bool) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(2 * XT_COUNTS.len())
            .inputs(&[Input::Of(&[0, 1]), Input::Of(XT_COUNTS)])
            .setup(move |e, case| {
                let (array, _) = xt_array(e, case.word(1), 4, 0);
                let address = if case.word(0) == 0 {
                    0
                } else {
                    e.mem.u32(array + 4)
                };
                // With no address the exe writes from address 4 on (a count of 1 writes nothing) and
                // reads from 0: none read, none written past the first.
                let count = match (case.word(0), with_count) {
                    (0, true) => 0,
                    (0, false) => case.word(1).min(1),
                    _ => case.word(1),
                };
                vec![array, address, count]
            })
    }

    /// (array, destination, source, count) within one buffer of eight words: overlapping both ways,
    /// apart, the same, and each count up to 3.
    fn xt_move(self) -> Diff {
        self.extra_data_case_but(0x0042_fb60)
            .max_cases(5 * 5 * XT_COUNTS.len())
            .inputs(&[
                Input::Of(&[0, 1, 2, 4, 5]),
                Input::Of(&[0, 1, 2, 4, 5]),
                Input::Of(XT_COUNTS),
            ])
            .setup(|e, case| {
                let (array, _) = xt_array(e, 1, 0, 0);
                let buffer = xd_block(e, 0x20, 0x33);
                vec![
                    array,
                    buffer + 4 * case.word(0),
                    buffer + 4 * case.word(1),
                    case.word(2),
                ]
            })
    }

    /// (array, pointer): the array world and a counted pointer holding none or one of its objects.
    fn xt_add(self) -> Diff {
        self.extra_data_case()
            .max_cases(XT_SIZES.len() * XT_ROOMS.len() * 3)
            .inputs(&[
                Input::Of(XT_SIZES),
                Input::Of(XT_ROOMS),
                Input::Of(XT_WHICH),
            ])
            .setup(|e, case| {
                let (size, room) = (case.word(0), case.word(1));
                let (array, objects) = xt_array(e, size * 11 + room, size, room);
                vec![array, xt_pointer(e, &objects, case.word(2))]
            })
    }

    /// Two words drawn from `values` (a function of no memory but what its stand-ins give).
    fn xt_words(self, own: u32, values: &'static [u32]) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(values.len() * values.len())
            .inputs(&[Input::Of(values), Input::Of(values)])
            .setup(|e, case| {
                xd_stand_ins(e);
                vec![case.word(0), case.word(1)]
            })
    }

    /// (pointer) or (pointer, pointer): counted pointers each holding none or one of the objects.
    fn xt_pointers(self, own: u32, second: bool) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(9)
            .inputs(&[Input::Of(XT_WHICH), Input::Of(XT_WHICH)])
            .setup(move |e, case| {
                let (_, objects) = xt_array(e, 2, 0, 0);
                let first = xt_pointer(e, &objects, case.word(0));
                if second {
                    let other = if case.word(0) == case.word(1) && case.word(0) == 2 {
                        first
                    } else {
                        xt_pointer(e, &objects, case.word(1))
                    };
                    vec![first, other]
                } else {
                    vec![first]
                }
            })
    }

    /// (pointer, value): a counted pointer holding none or one of the objects, a value of `values`
    /// (`0xffff_0001` and `0xffff_0002` read as the objects).
    fn xt_pointer_and(self, own: u32, values: &'static [u32]) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(3 * values.len())
            .inputs(&[Input::Of(XT_WHICH), Input::Of(values)])
            .setup(move |e, case| {
                let (_, objects) = xt_array(e, 3, 0, 0);
                let pointer = xt_pointer(e, &objects, case.word(0));
                let value = match case.word(1) {
                    0xffff_0001 => objects.0[1],
                    0xffff_0002 => objects.0[2],
                    v => v,
                };
                vec![pointer, value]
            })
    }

    /// (map) or (map, flags): a map body of four buckets whose table is a block or none.
    fn xt_map(self, own: u32, flags: bool) -> Diff {
        self.extra_data_case_but(own)
            .max_cases(8)
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                xd_stand_ins(e);
                e.register(0x0040_1030, nothing);
                let map = xd_block(e, 0x10, 0x71);
                e.mem.set_u32(map + 4, 4);
                let table = if case.word(0) == 0 { 0 } else { junk(e, 0x10) };
                e.mem.set_u32(map + 8, table);
                if flags {
                    vec![map, case.word(1)]
                } else {
                    vec![map]
                }
            })
    }
}

/// The part 5 range's worlds reach what its functions branch on (every miss listed at once): the
/// extra data of each type found or not, and with none a failed allocation or not; a topic none,
/// empty or not; a form with bit 31 and without; the water zone map empty or not after its update,
/// with a highest zone or none; its lookup's key found or not; an array grown from no buffer, from a
/// buffer, shrunk with and without moving its buffer, set to its size; an element removed with and
/// without a shrink; pointers holding the same object, others, none.
/// The array calls the reach test marks: the vtable's allocate, reallocate and free, the elements'
/// destroy and construct.
const XT_ARRAY_CALLS: [(u32, &str); 5] = [
    (XT_ALLOCATE_FN, "allocates"),
    (XT_REALLOCATE_FN, "reallocates"),
    (XT_FREE_FN, "frees"),
    (0x0072_ba80, "destroys elements"),
    (0x0043_0000, "constructs elements"),
];

fn xt_mark_array_calls(e: &mut Engine) {
    e.register(XT_ALLOCATE_FN, xt_allocate_marked);
    e.register(XT_REALLOCATE_FN, xt_reallocate_marked);
    e.register(XT_FREE_FN, xs_hit::<XT_FREE_FN>);
    e.register(0x0072_ba80, xs_hit::<0x0072_ba80>);
    e.register(0x0043_0000, xs_hit::<0x0043_0000>);
}

#[test]
fn the_part_5_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    for &seed in EXTRA_SEEDS {
        for kind in XT_KINDS {
            let mut e = Engine::new_untyped_for_test();
            let w = xd_world(&mut e, seed);
            if XT_LEFT_OUT.contains(&kind) && xt_left_out(&e, seed) {
                xt_leave_out(&mut e, kind);
            } else {
                place_kind(&mut e, &w, seed, kind);
            }
            let found = e.call(0x0041_0220, &args![w.list, kind]).u32() != 0;
            reached.insert(format!("type {kind:#x} found {found}"));
            if !found {
                let fails = e.mem.u32(XD_NEW_FAILS) != 0;
                reached.insert(format!("type {kind:#x} missing, new fails {fails}"));
            }
        }
        // Observed: the topic getter run on its Diff's world, and whether it forwards (`0083df80`).
        let mut e = Engine::new_untyped_for_test();
        let w = xd_world(&mut e, seed);
        e.register(0x0083_df80, xs_hit::<0x0083_df80>);
        let placed = place_kind(&mut e, &w, seed, 0x4d);
        let topic = match seed % 3 {
            0 => 0,
            n => xt_topic(&mut e, n - 1),
        };
        xe_hold(&mut e, placed, 0x4d, topic);
        e.call(0x0042_df90, &args![w.list, 0x1234_5678u32]);
        let forwarded = xs_hits(&e).contains(&0x0083_df80);
        reached.insert(format!("topic forwarded {forwarded}"));
        for zone in 0..4u32 {
            for flag in 0..2u32 {
                // Observed: the update run on its Diff's world, and whether the water extra data is
                // gone after it.
                let mut e = Engine::new_untyped_for_test();
                let w = xd_world(&mut e, seed);
                place_kind(&mut e, &w, seed, 0x7e);
                let before = e.call(0x0041_0220, &args![w.list, 0x7eu32]).u32() != 0;
                e.call(0x0042_f030, &args![w.list, zone, flag]);
                let after = e.call(0x0041_0220, &args![w.list, 0x7eu32]).u32() != 0;
                if before {
                    reached.insert(format!("water extra removed by the update {}", !after));
                }
                if (zone ^ flag) & 1 != 0 {
                    reached.insert(format!("highest zone {}", zone & 2 != 0));
                }
            }
        }
    }
    for flags in XT_FORM_FLAGS {
        reached.insert(format!("form bit 31 {}", flags >> 31 != 0));
    }
    for key in [1u32, 5, 0x1000, 2] {
        reached.insert(format!("water key held {}", [1, 5, 0x1000].contains(&key)));
    }
    // Observed: the set size's and the removal's calls, each run on its Diff's world.
    for &size in XT_SIZES {
        for &room in XT_ROOMS {
            for &new_size in XT_NEW_SIZES {
                for shrink in [0u32, 1] {
                    let mut e = Engine::new_untyped_for_test();
                    let (array, _) = xt_array(&mut e, size * 5 + room, size, room);
                    xt_mark_array_calls(&mut e);
                    e.call(0x0042_f5f0, &args![array, new_size, shrink]);
                    let hits = xs_hits(&e);
                    for (at, name) in XT_ARRAY_CALLS {
                        reached.insert(format!("set size {name} {}", hits.contains(&at)));
                    }
                }
            }
        }
    }
    for size in [1u32, 2, 4] {
        for &room in XT_REMOVE_ROOMS {
            for index in 1..size {
                for flag in [0u32, 1] {
                    let mut e = Engine::new_untyped_for_test();
                    let (array, _) = xt_array(&mut e, size * 3 + room, size, room);
                    xt_mark_array_calls(&mut e);
                    e.call(0x0042_f8a0, &args![array, index, flag]);
                    let frees = xs_hits(&e).contains(&XT_FREE_FN);
                    reached.insert(format!("a removal past index 0 frees {frees}"));
                }
            }
        }
    }
    for first in XT_WHICH {
        for second in XT_WHICH {
            let fact = match (first, second) {
                (a, b) if a == b => "pointers hold the same",
                (0, _) | (_, 0) => "a pointer holds none",
                _ => "pointers hold others",
            };
            reached.insert(fact.into());
        }
    }
    let mut wanted: Vec<String> = Vec::new();
    for kind in XT_KINDS {
        for found in [true, false] {
            wanted.push(format!("type {kind:#x} found {found}"));
            wanted.push(format!("type {kind:#x} missing, new fails {found}"));
        }
    }
    for fact in [
        "topic forwarded true",
        "topic forwarded false",
        "water extra removed by the update true",
        "water extra removed by the update false",
        "highest zone true",
        "highest zone false",
        "form bit 31 true",
        "form bit 31 false",
        "water key held true",
        "water key held false",
        "set size allocates true",
        "set size allocates false",
        "set size reallocates true",
        "set size frees true",
        "set size destroys elements true",
        "set size constructs elements true",
        "a removal past index 0 frees true",
        "a removal past index 0 frees false",
        "pointers hold the same",
        "a pointer holds none",
        "pointers hold others",
    ] {
        wanted.push(fact.into());
    }
    let missed: Vec<&String> = wanted.iter().filter(|w| !reached.contains(*w)).collect();
    assert!(missed.is_empty(), "never reached: {missed:?}");
}
#[test]
fn xt_drop_saved_state() {
    Diff::new(entry!(
        0x0042_dd90,
        extra_data::more_setters::drop_saved_state(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_with_form()
    .run()
    .assert_same();
}

#[test]
fn xt_set_hot_key() {
    Diff::new(entry!(
        0x0042_dde0,
        extra_data::more_setters::set_hot_key(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x4a, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_hot_key() {
    Diff::new(entry!(
        0x0042_de90,
        extra_data::more_setters::hot_key(u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x4a)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_hot_key() {
    Diff::new(entry!(
        0x0042_dec0,
        extra_data::more_setters::remove_hot_key(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x4a)
    .run()
    .assert_same();
}

#[test]
fn xt_set_info_general_topic() {
    Diff::new(entry!(
        0x0042_dee0,
        extra_data::more_setters::set_info_general_topic(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x4d, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_info_general_topic() {
    Diff::new(entry!(
        0x0042_df90,
        extra_data::more_setters::info_general_topic(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_topic_list()
    .run()
    .assert_same();
}

#[test]
fn xt_topic_is_empty() {
    Diff::new(entry!(
        0x0042_dff0,
        extra_data::more_setters::topic_is_empty(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_topic(0x0042_dff0, false)
    .run()
    .assert_same();
}

#[test]
fn xt_topic_forward() {
    Diff::new(entry!(
        0x0042_e010,
        extra_data::more_setters::topic_forward(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_topic(0x0042_e010, true)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_info_general_topic() {
    Diff::new(entry!(
        0x0042_e040,
        extra_data::more_setters::remove_info_general_topic(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x4d)
    .run()
    .assert_same();
}

#[test]
fn xt_set_talking_actor() {
    Diff::new(entry!(
        0x0042_e060,
        extra_data::more_setters::set_talking_actor(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_left_out_pair(0x55)
    .run()
    .assert_same();
}

#[test]
fn xt_talking_actor() {
    Diff::new(entry!(
        0x0042_e110,
        extra_data::more_setters::talking_actor(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x55)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_talking_actor() {
    Diff::new(entry!(
        0x0042_e130,
        extra_data::more_setters::remove_talking_actor(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x55)
    .run()
    .assert_same();
}

#[test]
fn xt_set_model_swap() {
    Diff::new(entry!(
        0x0042_e150,
        extra_data::more_setters::set_model_swap(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x5b], XQ_PAIR, XQ_PAIR)
    .run()
    .assert_same();
}

#[test]
fn xt_model_swap_new() {
    Diff::new(entry!(
        0x0042_e210,
        extra_data::more_setters::model_swap_new(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_block_two(0x0042_e210, 0x14)
    .run()
    .assert_same();
}

#[test]
fn xt_model_swap() {
    Diff::new(entry!(
        0x0042_e250,
        extra_data::more_setters::model_swap(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5b)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_model_swap() {
    Diff::new(entry!(
        0x0042_e280,
        extra_data::more_setters::remove_model_swap(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5b)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_portal() {
    Diff::new(entry!(
        0x0042_e2a0,
        extra_data::more_setters::navmesh_portal(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5a)
    .run()
    .assert_same();
}

#[test]
fn xt_set_navmesh_portal() {
    Diff::new(entry!(
        0x0042_e2c0,
        extra_data::more_setters::set_navmesh_portal(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_portal()
    .run()
    .assert_same();
}

#[test]
fn xt_set_weapon_mod_slot() {
    Diff::new(entry!(
        0x0042_e380,
        extra_data::more_setters::set_weapon_mod_slot(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x8d, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_weapon_mod_flags_new() {
    Diff::new(entry!(
        0x0042_e450,
        extra_data::more_setters::weapon_mod_flags_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_e450, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_or_byte_c() {
    Diff::new(entry!(
        0x0042_e480,
        extra_data::more_setters::or_byte_c(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xq_set_flag_word(0x10, 0x0042_e480, 0xc)
    .run()
    .assert_same();
}

#[test]
fn xt_set_weapon_mod_flags() {
    Diff::new(entry!(
        0x0042_e4a0,
        extra_data::more_setters::set_weapon_mod_flags(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x8d, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_weapon_mod_flags() {
    Diff::new(entry!(
        0x0042_e560,
        extra_data::more_setters::weapon_mod_flags(u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x8d)
    .run()
    .assert_same();
}

#[test]
fn xt_set_is_modding() {
    Diff::new(entry!(
        0x0042_e5a0,
        extra_data::more_setters::set_is_modding(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x8e, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_is_modding_new() {
    Diff::new(entry!(
        0x0042_e650,
        extra_data::more_setters::is_modding_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_e650, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_set_byte_c() {
    Diff::new(entry!(
        0x0042_e680,
        extra_data::more_setters::set_byte_c(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xq_set_flag_word(0x10, 0x0042_e680, 0xc)
    .run()
    .assert_same();
}

#[test]
fn xt_is_modding_delete() {
    Diff::new(entry!(
        0x0042_e6a0,
        extra_data::more_setters::is_modding_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_delete(0x0042_e6a0, 0x10)
    .run()
    .assert_same();
}

#[test]
fn xt_is_modding_drop() {
    Diff::new(entry!(
        0x0042_e6d0,
        extra_data::more_setters::is_modding_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x10, 0x0042_e6d0)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_is_modding() {
    Diff::new(entry!(
        0x0042_e6f0,
        extra_data::more_setters::remove_is_modding(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x8e)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_navmesh_portal() {
    Diff::new(entry!(
        0x0042_e730,
        extra_data::more_setters::remove_navmesh_portal(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5a)
    .run()
    .assert_same();
}

#[test]
fn xt_add_faction_changes() {
    Diff::new(entry!(
        0x0042_e760,
        extra_data::more_setters::add_faction_changes(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5e)
    .run()
    .assert_same();
}

#[test]
fn xt_faction_changes() {
    Diff::new(entry!(
        0x0042_e800,
        extra_data::more_setters::faction_changes(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5e)
    .run()
    .assert_same();
}

#[test]
fn xt_add_dismemberment() {
    Diff::new(entry!(
        0x0042_e820,
        extra_data::more_setters::add_dismemberment(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5f)
    .run()
    .assert_same();
}

#[test]
fn xt_dismemberment() {
    Diff::new(entry!(
        0x0042_e8c0,
        extra_data::more_setters::dismemberment(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5f)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_dismemberment() {
    Diff::new(entry!(
        0x0042_e8e0,
        extra_data::more_setters::remove_dismemberment(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x5f)
    .run()
    .assert_same();
}

#[test]
fn xt_actor_cause() {
    Diff::new(entry!(
        0x0042_e910,
        extra_data::more_setters::actor_cause(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x60)
    .run()
    .assert_same();
}

#[test]
fn xt_set_actor_cause() {
    Diff::new(entry!(
        0x0042_e930,
        extra_data::more_setters::set_actor_cause(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x60, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_actor_cause_assign_at() {
    Diff::new(entry!(
        0x0042_ea00,
        extra_data::more_setters::actor_cause_assign_at(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_ea00, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_combat_style() {
    Diff::new(entry!(
        0x0042_ea20,
        extra_data::more_setters::combat_style(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x69)
    .run()
    .assert_same();
}

#[test]
fn xt_set_combat_style() {
    Diff::new(entry!(
        0x0042_ea50,
        extra_data::more_setters::set_combat_style(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_left_out_setter(0x69)
    .run()
    .assert_same();
}

#[test]
fn xt_combat_style_new() {
    Diff::new(entry!(
        0x0042_eb10,
        extra_data::more_setters::combat_style_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_eb10, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_ammo() {
    Diff::new(entry!(
        0x0042_eb40,
        extra_data::more_setters::ammo(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x6e)
    .run()
    .assert_same();
}

#[test]
fn xt_set_ammo() {
    Diff::new(entry!(
        0x0042_eb60,
        extra_data::more_setters::set_ammo(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_pair(&[0x6e], XQ_PAIR, XQ_PAIR)
    .run()
    .assert_same();
}

#[test]
fn xt_ammo_new() {
    Diff::new(entry!(
        0x0042_ec30,
        extra_data::more_setters::ammo_new(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_block_two(0x0042_ec30, 0x14)
    .run()
    .assert_same();
}

#[test]
fn xt_set_say_to_info() {
    Diff::new(entry!(
        0x0042_ec70,
        extra_data::more_setters::set_say_to_info(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x75, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_say_to_topic() {
    Diff::new(entry!(
        0x0042_ed30,
        extra_data::more_setters::say_to_topic(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x75)
    .run()
    .assert_same();
}

#[test]
fn xt_say_to_info() {
    Diff::new(entry!(
        0x0042_ed70,
        extra_data::more_setters::say_to_info(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x75)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_say_to() {
    Diff::new(entry!(
        0x0042_edb0,
        extra_data::more_setters::remove_say_to(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x75)
    .run()
    .assert_same();
}

#[test]
fn xt_say_to_extra() {
    Diff::new(entry!(
        0x0042_ede0,
        extra_data::more_setters::say_to_extra(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x75)
    .run()
    .assert_same();
}

#[test]
fn xt_set_say_to_topic() {
    Diff::new(entry!(
        0x0042_ee00,
        extra_data::more_setters::set_say_to_topic(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x75, XD_VALUES)
    // The topic's store (`00437730`) in place here; the map marker's reputation, the same body,
    // stays a call by address in `InitItem`.
    .ignore_calls(&[0x0043_7730])
    .run()
    .assert_same();
}

#[test]
fn xt_set_say_to_response() {
    Diff::new(entry!(
        0x0042_eec0,
        extra_data::more_setters::set_say_to_response(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x75, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_say_to_response() {
    Diff::new(entry!(
        0x0042_eef0,
        extra_data::more_setters::say_to_response(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x75)
    .run()
    .assert_same();
}

#[test]
fn xt_add_said_once() {
    Diff::new(entry!(
        0x0042_ef20,
        extra_data::more_setters::add_said_once(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x73, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_said_once() {
    Diff::new(entry!(
        0x0042_efe0,
        extra_data::more_setters::said_once(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x73)
    .run()
    .assert_same();
}

#[test]
fn xt_remove_said_once() {
    Diff::new(entry!(
        0x0042_f000,
        extra_data::more_setters::remove_said_once(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x73)
    .run()
    .assert_same();
}

#[test]
fn xt_update_water_zone() {
    Diff::new(entry!(
        0x0042_f030,
        extra_data::more_setters::update_water_zone(u32, u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_water_update()
    .run()
    .assert_same();
}

#[test]
fn xt_water_zone_has() {
    Diff::new(entry!(
        0x0042_f130,
        extra_data::more_setters::water_zone_has(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_water(true)
    .run()
    .assert_same();
}

#[test]
fn xt_water_zone_lookup() {
    Diff::new(entry!(
        0x0042_f180,
        extra_data::more_setters::water_zone_lookup(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x7e)
    .run()
    .assert_same();
}

#[test]
fn xt_water_zone_map() {
    Diff::new(entry!(
        0x0042_f1d0,
        extra_data::more_setters::water_zone_map(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x7e)
    .run()
    .assert_same();
}

#[test]
fn xt_set_ignored_by_sandbox() {
    Diff::new(entry!(
        0x0042_f200,
        extra_data::more_setters::set_ignored_by_sandbox(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x80, XE_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xt_ignored_by_sandbox() {
    Diff::new(entry!(
        0x0042_f2d0,
        extra_data::more_setters::ignored_by_sandbox(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x80)
    .run()
    .assert_same();
}

#[test]
fn xt_set_patrol_ref_in_use() {
    Diff::new(entry!(
        0x0042_f300,
        extra_data::more_setters::set_patrol_ref_in_use(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x88, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_patrol_ref_can_be_used_by() {
    Diff::new(entry!(
        0x0042_f3d0,
        extra_data::more_setters::patrol_ref_can_be_used_by(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_setter(0x88, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_follower_swim_breadcrumbs() {
    Diff::new(entry!(
        0x0042_f420,
        extra_data::more_setters::follower_swim_breadcrumbs(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_getter(0x8b)
    .run()
    .assert_same();
}

#[test]
fn xt_element_assign() {
    Diff::new(entry!(
        0x0042_f4c0,
        extra_data::arrays::element_assign(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_f4c0, true)
    .run()
    .assert_same();
}

#[test]
fn xt_refr_map_new() {
    Diff::new(entry!(
        0x0042_f4e0,
        extra_data::arrays::refr_map_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_f4e0, XT_COUNTS)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_delete() {
    Diff::new(entry!(
        0x0042_f510,
        extra_data::arrays::navmesh_array_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_f510, XT_COUNTS, 1)
    .run()
    .assert_same();
}

#[test]
fn xt_refr_map_delete() {
    Diff::new(entry!(
        0x0042_f540,
        extra_data::arrays::refr_map_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_map(0x0042_f540, true)
    .run()
    .assert_same();
}

#[test]
fn xt_bound_object_array_new() {
    Diff::new(entry!(
        0x0042_f570,
        extra_data::arrays::bound_object_array_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xd_on_pattern(0x10, 0x0042_f570)
    .run()
    .assert_same();
}

#[test]
fn xt_min_word() {
    Diff::new(entry!(
        0x0042_f5a0,
        extra_data::arrays::min_word(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_words(0x0042_f5a0, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_reallocate() {
    Diff::new(entry!(
        0x0042_f5d0,
        extra_data::arrays::reallocate(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_words(0x0042_f5d0, XT_COUNTS)
    .run()
    .assert_same();
}

#[test]
fn xt_set_size() {
    Diff::new(entry!(
        0x0042_f5f0,
        extra_data::arrays::set_size(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_resize()
    .run()
    .assert_same();
}

#[test]
fn xt_actor_cause_handle_new() {
    Diff::new(entry!(
        0x0042_f730,
        extra_data::arrays::actor_cause_handle_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_f730, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_actor_cause_handle_drop() {
    Diff::new(entry!(
        0x0042_f760,
        extra_data::arrays::actor_cause_handle_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_f760, false)
    .run()
    .assert_same();
}

#[test]
fn xt_actor_cause_assign() {
    Diff::new(entry!(
        0x0042_f780,
        extra_data::arrays::actor_cause_assign(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointer_and(0x0042_f780, XT_OBJECT_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_with() {
    Diff::new(entry!(
        0x0042_f7d0,
        extra_data::arrays::navmesh_array_with(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_f7d0, XT_COUNTS, 1)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_new() {
    Diff::new(entry!(
        0x0042_f800,
        extra_data::arrays::navmesh_array_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_f800, XT_COUNTS, 0)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_drop() {
    Diff::new(entry!(
        0x0042_f830,
        extra_data::arrays::navmesh_array_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_f830, XT_COUNTS, 0)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_add() {
    Diff::new(entry!(
        0x0042_f850,
        extra_data::arrays::navmesh_array_add(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_add()
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_remove_at() {
    Diff::new(entry!(
        0x0042_f8a0,
        extra_data::arrays::navmesh_array_remove_at(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_remove_at()
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_clear() {
    Diff::new(entry!(
        0x0042_f9c0,
        extra_data::arrays::navmesh_array_clear(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_f9c0, &[0, 1, 0x100], 1)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_copy_new() {
    Diff::new(entry!(
        0x0042_fa20,
        extra_data::arrays::navmesh_ptr_copy_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fa20, true)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_drop() {
    Diff::new(entry!(
        0x0042_fa40,
        extra_data::arrays::navmesh_ptr_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fa40, false)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptrs_new() {
    Diff::new(entry!(
        0x0042_fa60,
        extra_data::arrays::navmesh_ptrs_new(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_elements(0x0042_fa60, false)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_null() {
    Diff::new(entry!(
        0x0042_fb00,
        extra_data::arrays::navmesh_ptr_null(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fb00, false)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptrs_drop() {
    Diff::new(entry!(
        0x0042_fb20,
        extra_data::arrays::navmesh_ptrs_drop(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_elements(0x0042_fb20, true)
    .run()
    .assert_same();
}

#[test]
fn xt_move_words() {
    Diff::new(entry!(
        0x0042_fb60,
        extra_data::arrays::move_words(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_move()
    .run()
    .assert_same();
}

#[test]
fn xt_reallocate_buffer() {
    Diff::new(entry!(
        0x0042_fc00,
        extra_data::arrays::reallocate_buffer(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_fc00, XT_COUNTS, 2)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_array_init() {
    Diff::new(entry!(
        0x0042_fcb0,
        extra_data::arrays::navmesh_array_init(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_fcb0, XT_COUNTS, 2)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_copy() {
    Diff::new(entry!(
        0x0042_fd40,
        extra_data::arrays::navmesh_ptr_copy(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fd40, true)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_set() {
    Diff::new(entry!(
        0x0042_fd70,
        extra_data::arrays::navmesh_ptr_set(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointer_and(0x0042_fd70, XT_OBJECT_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_release() {
    Diff::new(entry!(
        0x0042_fda0,
        extra_data::arrays::navmesh_ptr_release(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fda0, false)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_assign() {
    Diff::new(entry!(
        0x0042_fdc0,
        extra_data::arrays::navmesh_ptr_assign(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_fdc0, true)
    .run()
    .assert_same();
}

/// The delete of an object the assignment releases (its count 1) when the source lives inside it:
/// the source (the object's +0x10) cleared, as a deleted object's memory may be.
fn xt_inside_delete(e: &mut Engine, a: &[u32]) -> Ret {
    // `a[0]` is the object's `NiRefObject` (+0x1c).
    e.mem.set_u32(a[0] - 0x0c, 0);
    noted(e, a)
}

/// The assignment from a source inside the object it holds: with the object's last reference the
/// release deletes it and the source changes, so the source read again after the release (the exe's
/// `0042fdeb`) stores none where a read before it would store the other object and take a reference.
#[test]
fn xt_navmesh_ptr_assign_from_inside() {
    Diff::new(entry!(
        0x0042_fdc0,
        extra_data::arrays::navmesh_ptr_assign(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .extra_data_case_but(0x0042_fdc0)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, case| {
        let (_, objects) = xt_array(e, 2, 0, 0);
        e.register(XT_REF_DELETE_FN, xt_inside_delete);
        let which = case.word(0) as usize;
        let held = objects.0[which];
        e.mem.set_u32(held + 0x10, objects.0[3 - which]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, held);
        vec![this, held + 0x10]
    })
    .run()
    .assert_same();
}

#[test]
fn xt_refr_map_base_init() {
    Diff::new(entry!(
        0x0042_fe10,
        extra_data::arrays::refr_map_base_init(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0042_fe10, XT_COUNTS)
    .run()
    .assert_same();
}

#[test]
fn xt_refr_map_drop() {
    Diff::new(entry!(0x0042_fe80, extra_data::arrays::refr_map_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xt_map(0x0042_fe80, false)
        .run()
        .assert_same();
}

#[test]
fn xt_refr_map_base_drop() {
    Diff::new(entry!(
        0x0042_fee0,
        extra_data::arrays::refr_map_base_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_map(0x0042_fee0, false)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_equal_of() {
    Diff::new(entry!(
        0x0042_ff10,
        extra_data::arrays::navmesh_ptr_equal_of(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_ff10, true)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_equal() {
    Diff::new(entry!(
        0x0042_ff30,
        extra_data::arrays::navmesh_ptr_equal(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointers(0x0042_ff30, true)
    .run()
    .assert_same();
}

#[test]
fn xt_bound_object_array_delete() {
    Diff::new(entry!(
        0x0042_ff50,
        extra_data::arrays::bound_object_array_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_ff50, XT_COUNTS, 1)
    .run()
    .assert_same();
}

#[test]
fn xt_bound_object_array_drop() {
    Diff::new(entry!(
        0x0042_ff80,
        extra_data::arrays::bound_object_array_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_array_and(0x0042_ff80, XT_COUNTS, 0)
    .run()
    .assert_same();
}

#[test]
fn xt_navmesh_ptr_delete() {
    Diff::new(entry!(
        0x0042_ffa0,
        extra_data::arrays::navmesh_ptr_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_pointer_and(0x0042_ffa0, XT_COUNTS)
    .run()
    .assert_same();
}

#[test]
fn xt_refr_map_base_delete() {
    Diff::new(entry!(
        0x0042_ffd0,
        extra_data::arrays::refr_map_base_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_map(0x0042_ffd0, true)
    .run()
    .assert_same();
}

#[test]
fn xt_anim_new() {
    Diff::new(entry!(
        0x0043_00c0,
        extra_data::more_setters::anim_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xe_block_and(0x0043_00c0, XD_VALUES)
    .run()
    .assert_same();
}

#[test]
fn xt_seen_data_at_28() {
    Diff::new(entry!(
        0x0055_5bc0,
        extra_data::more_setters::seen_data_at_28(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_holder(0x28, 0x05)
    .run()
    .assert_same();
}

#[test]
fn xt_lock_data_at_44() {
    Diff::new(entry!(
        0x0056_9140,
        extra_data::more_setters::lock_data_at_44(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xt_holder(0x44, 0x2a)
    .run()
    .assert_same();
}

// ---- The extra data family's objects unit, part 1 (`004300f0` to `00432c90`) --------------------

/// The forms family's lookup by id, which the guards' notice calls: stood in (the worlds have no
/// form map), by address in the extra data Diffs.
const XO_FORM_BY_ID: u32 = 0x0048_39c0;
/// The world's control words: the levels the two level getters answer, the leveled lock setting's
/// float, the perk entry's answer.
const XO_PLAYER_LEVEL: u32 = CONTROL + 0xa04;
/// The default encounter zone `00546a90` answers.
const XO_DEFAULT_ZONE: u32 = CONTROL + 0xa08;
const XO_LOCK_SCALE: u32 = CONTROL + 0xa0c;
const XO_PERK: u32 = CONTROL + 0xa10;
/// The objects' vtable (its slots answer by the stand-ins below, its class one every cast finds:
/// [`xd_rtti`]) and the stand-ins' addresses.
const XO_VT: u32 = CONTROL + 0xb00;
const XO_FN_POINT: u32 = 0x00ff_ca00;
const XO_FN_TRUE: u32 = 0x00ff_ca04;
const XO_FN_FALSE: u32 = 0x00ff_ca08;
/// The other units' functions the objects call by address, each a counting stand-in answering its
/// first word (none of them was reached by the family's worlds before: their callers were stood in).
const XO_NOTED: &[u32] = &[
    0x004b_f150,
    0x0043_85a0,
    0x0043_8690,
    0x0060_5fc0,
    0x0041_af70,
];
/// Words, floats, bytes and halves a constructor or `Compare` is given.
const XO_WORDS: &[u32] = &[0, 1, 0x8000_0000];
const XO_FLOATS: &[u32] = &[0x3f80_0000, 0x7fa0_0001, 0x8000_0000, 0, 0x7fc0_0000];
const XO_BYTES: &[u32] = &[0, 1, 0x80, 0x1ff];
const XO_HALVES: &[u32] = &[0, 1, 0x8000, 0x1_ffff];
/// Which other a `Compare` gets: none, one the cast refuses ([`xo_refuse`]), one of another type, one
/// of the type.
const XO_WHICH: &[u32] = &[0, 1, 2, 3];
/// The five lock level settings' tops (very easy to very hard) and the levels drawn against them.
const XO_TOPS: [u32; 5] = [0, 25, 50, 75, 100];
const XO_LOCK_SETTINGS: [u32; 6] = [
    0x011c_3a4c,
    0x011c_3a30,
    0x011c_3a00,
    0x011c_3ab0,
    0x011c_399c,
    0x011c_3a24,
];

/// `object` one the cast refuses: the objects' slots, of the class no cast finds.
fn xo_refuse(e: &mut Engine, object: u32) {
    e.mem.set_u32(object, XO_VT_REFUSED);
}

/// An array's constructor: an empty array (no buffer, no items, no room). Answers it.
fn xo_array_new(e: &mut Engine, a: &[u32]) -> Ret {
    for at in [4, 8, 0xc] {
        e.mem.set_u32(a[0] + at, 0);
    }
    noted(e, a)
}

/// A data compare: whether the two objects' first words differ in their low bit.
fn xo_data_compare(e: &mut Engine, a: &[u32]) -> Ret {
    ret((e.mem.u32(a[0]) ^ e.mem.u32(a[1])) & 1)
}

/// The pointer array's add: the word at the address given appended when there is room; the index.
fn xo_array_add(e: &mut Engine, a: &[u32]) -> Ret {
    let (array, at) = (a[0], a[1]);
    let count = e.mem.u32(array + 8);
    if count < e.mem.u32(array + 0xc) {
        let buffer = e.mem.u32(array + 4);
        let word = e.mem.u32(at);
        e.mem.set_u32(buffer + 4 * count, word);
        e.mem.set_u32(array + 8, count + 1);
    }
    ret(count)
}

/// The arrays' buffer compare: the same when their counts are.
fn xo_same_buffer(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.u32(a[0] + 8) == e.mem.u32(a[1] + 8)))
}

/// The form lookup: an actor-like object for an odd id (its slots 0xf0 and 0x100 by its id's bits 1
/// and 2, its process at +0x68 by bit 3), none for an even one.
fn xo_form(e: &mut Engine, a: &[u32]) -> Ret {
    let id = a[0];
    if id & 1 == 0 {
        return ret(0);
    }
    let form = xo_object(e, 0x80, id);
    let vt = e.mem.alloc(0x800);
    for slot in (0..0x800).step_by(4) {
        e.mem.set_u32(vt + slot, XO_FN_TRUE);
    }
    e.mem.set_u32(
        vt + 0xf0,
        if id & 2 != 0 { XO_FN_TRUE } else { XO_FN_FALSE },
    );
    e.mem.set_u32(
        vt + 0x100,
        if id & 4 != 0 { XO_FN_TRUE } else { XO_FN_FALSE },
    );
    e.mem.set_u32(form, vt);
    let process = if id & 8 != 0 {
        let process = xo_object(e, 0x20, 0x77);
        e.mem.set_u32(process, vt);
        process
    } else {
        0
    };
    e.mem.set_u32(form + 0x68, process);
    ret(form)
}

/// The perk entry: the world's answer stored at the result.
fn xo_perk(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(XO_PERK);
    e.mem.set_u32(a[2], value);
    ret(0)
}

/// The stand-ins every family world has for what the objects call (no world reached them before):
/// the noted ones, the data compares, the array add and buffer compare, the level getters, the float
/// setting, the perk entry and the objects' vtable.
fn xo_shared_stand_ins(e: &mut Engine) {
    for &addr in XO_NOTED {
        e.register(addr, noted);
    }
    // The limbs' and the guards' array constructors: an empty array.
    for addr in [0x0043_8570, 0x0043_8660] {
        e.register(addr, xo_array_new);
    }
    e.register(XO_FORM_BY_ID, xo_form);
    // A form's file (its owner) and the compile index (the id's low bit turned). The game's
    // `strcpy_s` (`00406d30`) is the crt family's and runs as itself.
    e.register(XR_FORM_FILE, noted);
    e.register(XR_COMPILE_INDEX, xf_compile_index);
    // `BSStringT::Set(other)` (the activate reference's copy): counted.
    e.register(0x0043_8470, noted);
    // The vtables of the objects unit's classes (`01015xxx`): each slot the extra data's delete.
    e.map(0x0101_5000, 0x1000);
    for offset in (0..0x1000).step_by(4) {
        e.mem.set_u32(0x0101_5000 + offset, EXTRA_VT_FN);
    }
    for addr in [0x0043_a860, 0x0043_8e40, 0x0058_97c0] {
        e.register(addr, xo_data_compare);
    }
    // The buoy data's compare: 1, as its body answers.
    e.register(0x0040_1290, |_, _| ret(1));
    e.register(0x007c_b2e0, xo_array_add);
    e.register(0x0043_87b0, xo_same_buffer);
    e.register(0x0087_f9f0, |e, _| ret(e.mem.u32(XO_PLAYER_LEVEL)));
    e.register(0x0040_3e20, |_, _| ret(XO_LOCK_SCALE));
    e.register(0x005e_58f0, xo_perk);
    e.register(XO_FN_POINT, |_, a| ret(a[0] + 0x30));
    e.register(XO_FN_TRUE, |_, _| ret(1));
    e.register(XO_FN_FALSE, |_, _| ret(0));
    for slot in (0..0x400).step_by(4) {
        e.mem.set_u32(XO_VT + slot, XO_FN_POINT);
    }
}

/// The objects' own world's stand-ins besides: the form lookup, and counting stand-ins where other
/// worlds have their own.
fn xo_stand_ins(e: &mut Engine) {
    for addr in [
        0x0047_02f0,
        0x0042_5ff0,
        0x0083_da50,
        0x0067_4d70,
        0x005a_e3d0,
        0x0040_1030,
    ] {
        e.register(addr, noted);
    }
}

/// [`xd_world`] with the objects' stand-ins, the lock level settings' tops, the levels, the lock
/// scale (2.5) and the perk's answer (0.0).
fn xo_world(e: &mut Engine, seed: u32) -> ExtraWorld {
    let w = xd_world(e, seed);
    xo_stand_ins(e);
    for (i, &setting) in XO_LOCK_SETTINGS.iter().enumerate() {
        e.mem
            .set_u32(setting + 4, XO_TOPS.get(i).copied().unwrap_or(0x7fff_ffff));
    }
    e.mem.set_u32(XO_PLAYER_LEVEL, 0x0001_000c);
    e.mem.set_u32(XO_LOCK_SCALE, 2.5f32.to_bits());
    w
}

/// An object of `n` bytes of a pattern with the objects' vtable at +0.
fn xo_object(e: &mut Engine, n: u32, salt: u32) -> u32 {
    let x = xd_block(e, n.max(0x40), salt);
    e.mem.set_u32(x, XO_VT);
    x
}

/// An array (+4 its buffer of `room` slots, +8 the count, +0xc the room) holding `items`.
fn xo_array_at(e: &mut Engine, array: u32, items: &[u32], room: u32) {
    let room = room.max(items.len() as u32);
    let buffer = if room == 0 { 0 } else { e.mem.alloc(4 * room) };
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, item);
    }
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, items.len() as u32);
    e.mem.set_u32(array + 0xc, room);
}

/// A limb record (0x14 bytes): its limb, exploded, identical and removed bytes, its object array
/// (+4) with no buffer and a count of `objects`.
fn xo_record(e: &mut Engine, flags: [u8; 4], objects: u32) -> u32 {
    let r = e.mem.alloc(0x14);
    for (i, &b) in flags.iter().enumerate() {
        e.mem.set_u8(r + i as u32, b);
    }
    e.mem.set_u32(r + 0xc, objects);
    r
}

/// The limbs extra data: the limbs word and an array of records (a null one where `flags` is
/// none) with `room` free slots.
fn xo_limbs(e: &mut Engine, limbs: u16, records: &[Option<[u8; 4]>], room: u32) -> u32 {
    let this = xo_object(e, 0x40, 0x5f);
    e.mem.set_u8(this + 4, 0x5f);
    e.mem.set_u16(this + 0xc, limbs);
    let items: Vec<u32> = records
        .iter()
        .enumerate()
        .map(|(i, r)| r.map_or(0, |flags| xo_record(e, flags, i as u32 % 2)))
        .collect();
    xo_array_at(e, this + 0x20, &items, items.len() as u32 + room);
    this
}

/// The records a limbs world draws from: by `which`, none, one, several with a null one, several
/// with identical and removed ones.
fn xo_records(which: u32) -> Vec<Option<[u8; 4]>> {
    match which % 4 {
        0 => vec![],
        1 => vec![Some([2, 0, 0, 0])],
        2 => vec![Some([1, 0, 0, 0]), None, Some([2, 1, 0, 1])],
        _ => vec![
            Some([3, 0, 0, 0]),
            Some([2, 0, 1, 0]),
            Some([2, 0, 1, 1]),
            Some([5, 1, 1, 0]),
        ],
    }
}

/// The objects' test shapes.
trait XoShapes {
    fn xo_case(self, own: u32) -> Diff;
    fn xo_new(self, own: u32, n: u32, args: &'static [&'static [u32]]) -> Diff;
    fn xo_drop(self, own: u32, n: u32, owned: &'static [u32], flags: bool) -> Diff;
    fn xo_compare(self, own: u32, kind: u32, width: u32, values: &'static [u32]) -> Diff;
}

impl XoShapes for Diff {
    /// The families an objects function reaches, with what it does in place (but its own address).
    fn xo_case(self, own: u32) -> Diff {
        self.extra_data_case_but(own)
            .family(&engine_typed::multibound::MULTIBOUND)
    }

    /// A constructor: a block of `n` bytes of a pattern, the words of `args` after it, in worlds whose
    /// `operator new` fails in some seeds.
    fn xo_new(self, own: u32, n: u32, args: &'static [&'static [u32]]) -> Diff {
        let seeds: &'static [u32] = if args.is_empty() {
            &EXTRA_SEEDS[..12]
        } else {
            &EXTRA_SEEDS[..2]
        };
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend(args.iter().map(|&a| Input::Of(a)));
        self.xo_case(own)
            .max_cases(64)
            .inputs(&inputs)
            .setup(move |e, case| {
                xo_world(e, case.word(0));
                let mut words = vec![xd_block(e, n, 0x5a)];
                words.extend((1..=args.len()).map(|i| case.word(i)));
                words
            })
    }

    /// A destructor (`flags`: its scalar deleting one, with each flag): the class's object, the words
    /// at `owned` null or an object of their own.
    fn xo_drop(self, own: u32, n: u32, owned: &'static [u32], flags: bool) -> Diff {
        let mut inputs = vec![Input::Of(&[0, 1])];
        if flags {
            inputs.push(Input::Of(&[0, 1, 2, 3]));
        }
        self.xo_case(own).inputs(&inputs).setup(move |e, case| {
            xo_world(e, 3);
            let this = xo_object(e, n, 0x11);
            for &at in owned {
                let object = if case.word(0) == 0 {
                    0
                } else {
                    xo_object(e, 0x40, at)
                };
                e.mem.set_u32(this + at, object);
            }
            let mut words = vec![this];
            if flags {
                words.push(case.word(1));
            }
            words
        })
    }

    /// A `Compare` of the field at +0xc, `width` bytes (1, 2 or 4) from `values` on each side; a
    /// `width` of 0 compares objects (`values` 0 none, 1 and 2 two objects), one of 0x10 or more
    /// compares that many bytes (`values` 0 the same, else one byte different at a drawn offset).
    fn xo_compare(self, own: u32, kind: u32, width: u32, values: &'static [u32]) -> Diff {
        self.xo_case(own)
            .max_cases(XO_WHICH.len() * values.len() * values.len())
            .inputs(&[Input::Of(XO_WHICH), Input::Of(values), Input::Of(values)])
            .setup(move |e, case| {
                xo_world(e, 5);
                let (which, a, b) = (case.word(0), case.word(1), case.word(2));
                let this = xo_object(e, 0x40, 0x21);
                let other = xo_object(e, 0x40, 0x21);
                e.mem.set_u8(this + 4, kind as u8);
                e.mem.set_u8(
                    other + 4,
                    if which == 2 {
                        kind as u8 ^ 1
                    } else {
                        kind as u8
                    },
                );
                if which == 1 {
                    xo_refuse(e, other);
                }
                match width {
                    1 => {
                        e.mem.set_u8(this + 0xc, a as u8);
                        e.mem.set_u8(other + 0xc, b as u8);
                    }
                    2 => {
                        e.mem.set_u16(this + 0xc, a as u16);
                        e.mem.set_u16(other + 0xc, b as u16);
                    }
                    4 => {
                        e.mem.set_u32(this + 0xc, a);
                        e.mem.set_u32(other + 0xc, b);
                    }
                    0 => {
                        let objects = [0, xo_object(e, 0x40, 0), xo_object(e, 0x40, 0)];
                        e.mem.set_u32(objects[1], 0);
                        e.mem.set_u32(objects[2], 1);
                        e.mem.set_u32(this + 0xc, objects[a as usize % 3]);
                        e.mem.set_u32(other + 0xc, objects[b as usize % 3]);
                    }
                    n => {
                        if b != 0 {
                            let at = other + 0xc + a % n;
                            let byte = e.mem.u8(at);
                            e.mem.set_u8(at, byte ^ 0x10);
                        }
                    }
                }
                vec![this, if which == 0 { 0 } else { other }]
            })
    }
}

#[test]
fn xo_sequence_word() {
    Diff::new(entry!(
        0x0043_01b0,
        extra_data::objects::sequence_word(u32, i32) -> u16
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_01b0)
    .inputs(&[Input::Of(&[0, 1, 4, 0x13, 0x14, 0x15, 0x16, u32::MAX])])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![xd_block(e, 0x80, 0x33), case.word(0)]
    })
    .run()
    .assert_same();
}

/// The limbs' destructor and lock level shapes, as methods of the Diff.
trait XoMore {
    fn xo_limbs_drop(self, own: u32, flags: bool) -> Diff;
    fn xo_lock_levels(self, own: u32) -> Diff;
}

impl XoMore for Diff {
    fn xo_limbs_drop(self, own: u32, flags: bool) -> Diff {
        xo_limbs_drop_shape(self, own, flags)
    }

    fn xo_lock_levels(self, own: u32) -> Diff {
        xo_lock_levels_shape(self, own)
    }
}

/// The limbs' destructors: records drawn by [`xo_records`] (`flags`: the scalar deleting one, with
/// each flag).
fn xo_limbs_drop_shape(diff: Diff, own: u32, flags: bool) -> Diff {
    let mut inputs = vec![Input::Of(&[0, 1, 2, 3])];
    if flags {
        inputs.push(Input::Of(&[0, 1, 2, 3]));
    }
    diff.xo_case(own).inputs(&inputs).setup(move |e, case| {
        xo_world(e, 3);
        let this = xo_limbs(e, 0x24, &xo_records(case.word(0)), 1);
        let mut words = vec![this];
        if flags {
            words.push(case.word(1));
        }
        words
    })
}

#[test]
fn xo_limbs_delete() {
    Diff::new(entry!(
        0x0043_02a0,
        extra_data::objects::limbs_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_limbs_drop(0x0043_02a0, true)
    .run()
    .assert_same();
}

#[test]
fn xo_limbs_drop_body() {
    Diff::new(entry!(0x0043_02d0, extra_data::objects::limbs_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_limbs_drop(0x0043_02d0, false)
        .run()
        .assert_same();
}

#[test]
fn xo_limb_delete() {
    Diff::new(entry!(
        0x0043_0390,
        extra_data::objects::limb_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0390)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![xo_record(e, [2, 1, 0, 1], case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_limb_drop() {
    Diff::new(entry!(0x0043_03c0, extra_data::objects::limb_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_case(0x0043_03c0)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            xo_world(e, 3);
            vec![xo_record(e, [2, 1, 0, 1], case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn xo_limbs_dismembered() {
    Diff::new(entry!(
        0x0043_03e0,
        extra_data::objects::limbs_dismembered(u32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_03e0)
    .inputs(&[
        Input::Of(&[0, 1, 0x8000, 0xffff, 0x5a5a]),
        Input::Of(&[0, 1, 15, 16, 31, 32, 0x1ff]),
    ])
    .setup(|e, case| {
        xo_world(e, 3);
        let this = xo_object(e, 0x30, 0x5f);
        e.mem.set_u16(this + 0xc, case.word(0) as u16);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The actor `Dismember` is given: by `which`, one whose slots 0x100 and 0x218 say yes, one each
/// says no to, the player.
fn xo_actor(e: &mut Engine, which: u32) -> u32 {
    let actor = xo_object(e, 0x80, 0x42);
    let vt = e.mem.alloc(0x400);
    for slot in (0..0x400).step_by(4) {
        e.mem.set_u32(vt + slot, XO_FN_POINT);
    }
    e.mem.set_u32(
        vt + 0x100,
        if which == 1 { XO_FN_FALSE } else { XO_FN_TRUE },
    );
    e.mem.set_u32(
        vt + 0x218,
        if which == 2 { XO_FN_FALSE } else { XO_FN_TRUE },
    );
    e.mem.set_u32(actor, vt);
    if which == 3 {
        e.mem.set_u32(0x011d_ea3c, actor);
    }
    actor
}

#[test]
fn xo_limbs_dismember() {
    Diff::new(entry!(
        0x0043_0410,
        extra_data::objects::limbs_dismember(u32, u32, u8, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0410)
    .max_cases(4 * 4 * 3 * 2 * 2)
    .inputs(&[
        Input::Of(&EXTRA_SEEDS[..4]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 2, 0x22]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let seed = case.word(0);
        xo_world(e, seed);
        // The limbs word has limb 2 off already in half the seeds; the array has room for one
        // more, and its records are drawn so the newest unmarked one has as many objects or not.
        let limbs = if seed % 2 == 0 { 0x0004 } else { 0x0101 };
        let this = xo_limbs(e, limbs, &xo_records(case.word(4) * 2 + 1 + seed / 2), 1);
        let actor = xo_actor(e, case.word(1));
        vec![this, actor, case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_limbs_set_removed() {
    Diff::new(entry!(
        0x0043_05f0,
        extra_data::objects::limbs_set_removed(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_05f0)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 2, 0x102]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        xo_world(e, 3);
        let this = xo_limbs(e, 0x24, &xo_records(case.word(0)), 0);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_limbs_identical() {
    Diff::new(entry!(
        0x0043_0660,
        extra_data::objects::limbs_identical(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0660)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        xo_world(e, 3);
        // The same limbs and records, or the limbs word, the count, one flag, one object count
        // different, or both with no records.
        let which = case.word(0);
        let mine = xo_records(3);
        let mut theirs = mine.clone();
        let mut limbs = 0x24;
        match which {
            1 => limbs = 0x25,
            2 => theirs.truncate(3),
            3 => theirs[2] = Some([2, 0, 1, 0]),
            4 => theirs[1] = Some([2, 1, 1, 0]),
            _ => {}
        }
        let (mine, theirs) = if which == 6 {
            (vec![], vec![])
        } else {
            (mine, theirs)
        };
        let this = xo_limbs(e, 0x24, &mine, 0);
        let other = xo_limbs(e, limbs, &theirs, 0);
        if which == 5 {
            // One record's object array with another count (the buffer compare says different).
            let record = e.mem.u32(e.mem.u32(other + 0x24) + 4);
            e.mem.set_u32(record + 0xc, 7);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_starting_position_new() {
    Diff::new(entry!(
        0x0043_0780,
        extra_data::objects::starting_position_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0780)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        xo_world(e, 3);
        let reference = xo_object(e, 0x80, 0x19 + case.word(0));
        vec![xd_block(e, 0x24, 0x5a), reference]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_angles_of() {
    Diff::new(entry!(
        0x0043_0830,
        extra_data::objects::angles_of(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0830)
    .inputs(&[Input::Of(XD_VALUES)])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

/// A lock record: its base level, key, flags, tries and times unlocked.
fn xo_lock_record(e: &mut Engine, level: u32, key: u32, flags: u32, tries: u32, times: u32) -> u32 {
    let lock = e.mem.alloc(0x14);
    e.mem.set_u32(lock, 0xa5a5_a500 | (level & 0xff));
    e.mem.set_u32(lock + 4, key);
    e.mem.set_u32(lock + 8, 0xa5a5_a500 | (flags & 0xff));
    e.mem.set_u32(lock + 0xc, tries);
    e.mem.set_u32(lock + 0x10, times);
    lock
}

/// The lock level getters: (lock record, reference): the base level, leveled or not (flag 4 among
/// others), a reference or none, the scale's float drawn.
/// The reference `GetCalcLevel` (`00567e10`, run as itself) is asked about: none (0); one whose
/// extra data list holds an encounter zone with a level of 7 (1) or the default zone (2); one with
/// no zone of its own in a cell whose zone has no level, so the zone's fallback (`00526190`, 0x0b)
/// answers (3); one with neither cell nor world space, so the player's level answers (4).
fn xo_calc_level_reference(e: &mut Engine, which: u32) -> u32 {
    if which == 0 {
        return 0;
    }
    e.register(0x0054_6a90, |e, _| ret(e.mem.u32(XO_DEFAULT_ZONE)));
    e.register(0x0054_6c20, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(0x0057_5d70, |_, _| ret(0));
    e.register(0x0052_6190, |_, _| ret(0x0b));
    let zone = |e: &mut Engine, level: u16| {
        let z = xo_object(e, 0x40, 0x32 + u32::from(level));
        e.mem.set_u16(z + 0x2c, level);
        z
    };
    let r = xo_object(e, 0x80, 0x31);
    let list = r + 0x44;
    e.mem.set_u32(list, 0x0101_43e8);
    e.mem.set_u32(list + 4, 0);
    for i in 0..0x15 {
        e.mem.set_u8(list + 8 + i, 0);
    }
    e.mem.set_u32(r + 0x40, 0);
    let default = zone(e, 9);
    e.mem.set_u32(XO_DEFAULT_ZONE, default);
    match which {
        1 | 2 => {
            let own = if which == 1 { zone(e, 7) } else { default };
            let x = xo_object(e, 0x10, 0x33);
            e.mem.set_u8(x + 4, 0x74);
            e.mem.set_u32(x + 8, 0);
            e.mem.set_u32(x + 0xc, own);
            e.mem.set_u32(list + 4, x);
            e.mem.set_u8(list + 8 + (0x74 >> 3), 1 << (0x74 & 7));
        }
        3 => {
            let cell = xo_object(e, 0x40, 0x34);
            let empty = zone(e, 0);
            e.mem.set_u32(cell + 0x10, empty);
            e.mem.set_u32(r + 0x40, cell);
        }
        _ => {}
    }
    r
}

fn xo_lock_levels_shape(diff: Diff, own: u32) -> Diff {
    diff.xo_case(own)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .max_cases(5 * 4 * 5 * 3)
        .inputs(&[
            Input::Of(&[0, 24, 26, 99, 0xff]),
            Input::Of(&[0, 1, 4, 0xfd]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x4020_0000, 0x7fa0_0001, 0xc0a0_0000]),
        ])
        .setup(|e, case| {
            xo_world(e, 3);
            e.mem.set_u32(XO_LOCK_SCALE, case.word(3));
            let lock = xo_lock_record(e, case.word(0), 0, case.word(1), 0, 0);
            let reference = xo_calc_level_reference(e, case.word(2));
            vec![lock, reference]
        })
}

#[test]
fn xo_lock_level() {
    Diff::new(entry!(
        0x0043_09e0,
        extra_data::objects::lock_level(u32, u32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_lock_levels(0x0043_09e0)
    .run()
    .assert_same();
}

#[test]
fn xo_lock_base_level() {
    Diff::new(entry!(
        0x0043_0a10,
        extra_data::objects::lock_base_level(u32, u32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_lock_levels(0x0043_0a10)
    .run()
    .assert_same();
}

#[test]
fn xo_lock_set_locked() {
    Diff::new(entry!(
        0x0043_0a90,
        extra_data::objects::lock_set_locked(u32, bool)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0a90)
    .inputs(&[Input::Of(&[0, 1, 4, 0xff]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![xo_lock_record(e, 5, 0, case.word(0), 3, 1), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_lock_is_broken() {
    Diff::new(entry!(
        0x0043_0ae0,
        extra_data::objects::lock_is_broken(u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0ae0)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0x3f80_0000, 0x8000_0000, 0x7fc0_0000]),
    ])
    .setup(|e, case| {
        xo_world(e, 3);
        e.mem.set_u32(XO_PERK, case.word(1));
        vec![xo_lock_record(e, 5, 0, 1, case.word(0), 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_lock_bracket() {
    Diff::new(entry!(
        0x0043_0b40,
        extra_data::objects::lock_bracket(i32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0b40)
    .inputs(&[Input::Of(&[
        u32::MAX,
        0,
        1,
        25,
        26,
        50,
        75,
        100,
        101,
        0x8000_0000,
    ])])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_lock_bracket_value() {
    Diff::new(entry!(
        0x0043_0bc0,
        extra_data::objects::lock_bracket_value(u32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0bc0)
    .inputs(&[Input::Of(&[0, 1, 4, 5, 6, u32::MAX])])
    .setup(|e, case| {
        xo_world(e, 3);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_lock_compare() {
    Diff::new(entry!(
        0x0043_0ce0,
        extra_data::objects::lock_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_0ce0)
    .inputs(&[Input::Of(XO_WHICH), Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        xo_world(e, 3);
        let (which, field) = (case.word(0), case.word(1));
        // The two records the same, or one field different: the flags, the key, the level within
        // its bracket, the level in another bracket, the tries, the times unlocked, all.
        let mine = xo_lock_record(e, 30, 0x1234, 1, 2, 3);
        let theirs = match field {
            1 => xo_lock_record(e, 30, 0x1234, 5, 2, 3),
            2 => xo_lock_record(e, 30, 0x1235, 1, 2, 3),
            3 => xo_lock_record(e, 40, 0x1234, 1, 2, 3),
            4 => xo_lock_record(e, 60, 0x1234, 1, 2, 3),
            5 => xo_lock_record(e, 30, 0x1234, 1, 9, 3),
            6 => xo_lock_record(e, 30, 0x1234, 1, 2, 9),
            7 => xo_lock_record(e, 99, 0, 0, 0, 0),
            _ => xo_lock_record(e, 30, 0x1234, 1, 2, 3),
        };
        let this = xo_object(e, 0x10, 0x2a);
        let other = xo_object(e, 0x10, 0x2a);
        if which == 1 {
            xo_refuse(e, other);
        }
        e.mem.set_u8(this + 4, 0x2a);
        e.mem
            .set_u8(other + 4, if which == 2 { 0x2b } else { 0x2a });
        e.mem.set_u32(this + 0xc, mine);
        e.mem.set_u32(other + 0xc, theirs);
        vec![this, if which == 0 { 0 } else { other }]
    })
    .run()
    .assert_same();
}

/// A guarded reference data extra data whose guards are `ids`.
fn xo_guarded(e: &mut Engine, ids: &[u32], room: u32) -> u32 {
    let this = xo_object(e, 0x1c, 0x7c);
    e.mem.set_u8(this + 4, 0x7c);
    xo_array_at(e, this + 0xc, ids, ids.len() as u32 + room);
    this
}

#[test]
fn xo_guarded_compare() {
    Diff::new(entry!(
        0x0043_1030,
        extra_data::objects::guarded_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_1030)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        xo_world(e, 3);
        // The base compare says the same type (the exe's early true), another type, or no other;
        // the guards the same, reordered, one missing, another count, none on both.
        let mine: &[u32] = if case.word(1) == 4 {
            &[]
        } else {
            &[0x11, 0x22, 0x33]
        };
        let theirs: &[u32] = match case.word(1) {
            1 => &[0x33, 0x11, 0x22],
            2 => &[0x11, 0x22, 0x44],
            3 => &[0x11, 0x22],
            4 => &[],
            _ => &[0x11, 0x22, 0x33],
        };
        let this = xo_guarded(e, mine, 0);
        let other = xo_guarded(e, theirs, 0);
        if case.word(0) == 1 {
            e.mem.set_u8(other + 4, 0x7d);
        }
        vec![this, if case.word(0) == 2 { 0 } else { other }]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_guarded_add_guard() {
    Diff::new(entry!(
        0x0043_10d0,
        extra_data::objects::guarded_add_guard(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_10d0)
    .inputs(&[Input::Of(&[0x11, 0x33, 0x55]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        xo_world(e, 3);
        let this = xo_guarded(e, &[0x11, 0x22, 0x33], case.word(1));
        let reference = xo_object(e, 0x40, 0x13);
        e.mem.set_u32(reference + 0xc, case.word(0));
        vec![this, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_guarded_notify() {
    Diff::new(entry!(
        0x0043_1120,
        extra_data::objects::guarded_notify(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_1120)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(XO_WORDS)])
    .setup(|e, case| {
        xo_world(e, 3);
        // Ids for no form, a form that is no actor, an actor without a process, and actors with one.
        let ids: &[u32] = match case.word(0) {
            0 => &[],
            1 => &[0x10, 0x01, 0x03, 0x05],
            _ => &[0x0f, 0x07, 0x0b, 0x0f, 0x02],
        };
        let this = xo_guarded(e, ids, 0);
        vec![this, case.word(1), 0x5678]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_start_location_at() {
    Diff::new(entry!(
        0x0043_26c0,
        extra_data::objects::start_location_at(u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_26c0)
    .inputs(&[
        Input::Of(&[0, 0x1234]),
        Input::Of(&[0, 0x5678]),
        Input::Of(XO_FLOATS),
    ])
    .setup(|e, case| {
        xo_world(e, 3);
        let position = e.mem.alloc(0xc);
        for (i, w) in [0x3f80_0000, 0x7fa0_0001, 0x8000_0000].iter().enumerate() {
            e.mem.set_u32(position + 4 * i as u32, *w);
        }
        vec![
            xd_block(e, 0x20, 0x5a),
            case.word(0),
            case.word(1),
            position,
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn xo_anim_delete() {
    Diff::new(entry!(
        0x0043_00f0,
        extra_data::objects::anim_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_00f0, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_anim_drop() {
    Diff::new(entry!(0x0043_0120, extra_data::objects::anim_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_0120, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_limbs_new() {
    Diff::new(entry!(
        0x0043_0200,
        extra_data::objects::limbs_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_0200, 0x30, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_starting_position_compare() {
    Diff::new(entry!(
        0x0043_0850,
        extra_data::objects::starting_position_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_0850, 0x0f, 0x18, &[0, 5, 0x17])
    .run()
    .assert_same();
}

#[test]
fn xo_type_49_new() {
    Diff::new(entry!(
        0x0043_08c0,
        extra_data::objects::type_49_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_08c0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_light_new() {
    Diff::new(entry!(
        0x0043_08f0,
        extra_data::objects::light_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_08f0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_light_delete() {
    Diff::new(entry!(
        0x0043_0920,
        extra_data::objects::light_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_0920, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_light_drop() {
    Diff::new(entry!(0x0043_0950, extra_data::objects::light_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_0950, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_lock_new() {
    Diff::new(entry!(
        0x0043_0c70,
        extra_data::objects::lock_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_0c70, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_lock_drop() {
    Diff::new(entry!(0x0043_0ca0, extra_data::objects::lock_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_0ca0, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_follower_new() {
    Diff::new(entry!(
        0x0043_0dd0,
        extra_data::objects::follower_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_0dd0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_follower_delete() {
    Diff::new(entry!(
        0x0043_0e70,
        extra_data::objects::follower_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_0e70, 0x10, &[0xc], true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xo_follower_drop() {
    Diff::new(entry!(0x0043_0ea0, extra_data::objects::follower_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_0ea0, 0x10, &[0xc], false)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn xo_guarded_new() {
    Diff::new(entry!(
        0x0043_0f30,
        extra_data::objects::guarded_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_0f30, 0x1c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_guarded_delete() {
    Diff::new(entry!(
        0x0043_0fa0,
        extra_data::objects::guarded_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_0fa0, 0x1c, &[], true)
    .run()
    .assert_same();
}

#[test]
fn xo_guarded_drop() {
    Diff::new(entry!(0x0043_0fd0, extra_data::objects::guarded_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_0fd0, 0x1c, &[], false)
        .run()
        .assert_same();
}

#[test]
fn xo_type_2e_new() {
    Diff::new(entry!(
        0x0043_11f0,
        extra_data::objects::type_2e_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_11f0, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_teleport_new() {
    Diff::new(entry!(
        0x0043_1230,
        extra_data::objects::teleport_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1230, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_teleport_drop() {
    Diff::new(entry!(0x0043_1260, extra_data::objects::teleport_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_1260, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_teleport_compare() {
    Diff::new(entry!(
        0x0043_12f0,
        extra_data::objects::teleport_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_12f0, 0x2b, 0, &[0, 1, 2])
    .run()
    .assert_same();
}

#[test]
fn xo_map_marker_new() {
    Diff::new(entry!(
        0x0043_1360,
        extra_data::objects::map_marker_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1360, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_map_marker_delete() {
    Diff::new(entry!(
        0x0043_1390,
        extra_data::objects::map_marker_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1390, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_map_marker_drop() {
    Diff::new(entry!(
        0x0043_13c0,
        extra_data::objects::map_marker_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_13c0, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xo_map_marker_compare() {
    Diff::new(entry!(
        0x0043_1450,
        extra_data::objects::map_marker_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1450, 0x2c, 0, &[0, 1, 2])
    .run()
    .assert_same();
}

#[test]
fn xo_audio_marker_new() {
    Diff::new(entry!(
        0x0043_14c0,
        extra_data::objects::audio_marker_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_14c0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_audio_marker_delete() {
    Diff::new(entry!(
        0x0043_14f0,
        extra_data::objects::audio_marker_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_14f0, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_audio_marker_drop() {
    Diff::new(entry!(
        0x0043_1520,
        extra_data::objects::audio_marker_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1520, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xo_audio_marker_compare() {
    Diff::new(entry!(
        0x0043_15b0,
        extra_data::objects::audio_marker_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_15b0, 0x90, 0, &[0, 1, 2])
    .run()
    .assert_same();
}

#[test]
fn xo_audio_buoy_new() {
    Diff::new(entry!(
        0x0043_1620,
        extra_data::objects::audio_buoy_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1620, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_audio_buoy_delete() {
    Diff::new(entry!(
        0x0043_1650,
        extra_data::objects::audio_buoy_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1650, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_audio_buoy_drop() {
    Diff::new(entry!(
        0x0043_1680,
        extra_data::objects::audio_buoy_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1680, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xo_audio_buoy_compare() {
    Diff::new(entry!(
        0x0043_1710,
        extra_data::objects::audio_buoy_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1710, 0x91, 0, &[0, 1, 2])
    .ignore_calls(&[0x0040_1290])
    .run()
    .assert_same();
}

#[test]
fn xo_action_new() {
    Diff::new(entry!(
        0x0043_1780,
        extra_data::objects::action_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1780, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_action_compare() {
    Diff::new(entry!(
        0x0043_17c0,
        extra_data::objects::action_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_17c0, 0x0e, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_container_changes_new() {
    Diff::new(entry!(
        0x0043_1830,
        extra_data::objects::container_changes_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1830, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_container_changes_delete() {
    Diff::new(entry!(
        0x0043_1860,
        extra_data::objects::container_changes_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1860, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_container_changes_drop() {
    Diff::new(entry!(
        0x0043_1890,
        extra_data::objects::container_changes_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1890, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xo_inventory_changes_delete() {
    Diff::new(entry!(
        0x0043_1920,
        extra_data::objects::inventory_changes_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1920, 0x20, &[], true)
    .run()
    .assert_same();
}

#[test]
fn xo_original_reference_new() {
    Diff::new(entry!(
        0x0043_1950,
        extra_data::objects::original_reference_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1950, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_original_reference_delete() {
    Diff::new(entry!(
        0x0043_1980,
        extra_data::objects::original_reference_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_1980, 0x10, &[], true)
    .run()
    .assert_same();
}

#[test]
fn xo_original_reference_drop() {
    Diff::new(entry!(
        0x0043_19b0,
        extra_data::objects::original_reference_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_19b0, 0x10, &[], false)
    .run()
    .assert_same();
}

#[test]
fn xo_original_reference_compare() {
    Diff::new(entry!(
        0x0043_19d0,
        extra_data::objects::original_reference_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_19d0, 0x20, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_ownership_new() {
    Diff::new(entry!(
        0x0043_1a40,
        extra_data::objects::ownership_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1a40, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_ownership_compare() {
    Diff::new(entry!(
        0x0043_1a70,
        extra_data::objects::ownership_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1a70, 0x21, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_global_new() {
    Diff::new(entry!(
        0x0043_1ae0,
        extra_data::objects::global_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1ae0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_global_compare() {
    Diff::new(entry!(
        0x0043_1b10,
        extra_data::objects::global_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1b10, 0x22, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_rank_new() {
    Diff::new(entry!(
        0x0043_1b80,
        extra_data::objects::rank_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1b80, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_rank_compare() {
    Diff::new(entry!(
        0x0043_1bb0,
        extra_data::objects::rank_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1bb0, 0x23, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_count_new() {
    Diff::new(entry!(
        0x0043_1c20,
        extra_data::objects::count_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1c20, 0x10, &[XO_HALVES])
    .run()
    .assert_same();
}

#[test]
fn xo_count_compare() {
    Diff::new(entry!(
        0x0043_1c50,
        extra_data::objects::count_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1c50, 0x24, 2, XO_HALVES)
    .run()
    .assert_same();
}

#[test]
fn xo_leveled_item_compare() {
    Diff::new(entry!(
        0x0043_1cc0,
        extra_data::objects::leveled_item_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1cc0, 0x2f, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_health_new() {
    Diff::new(entry!(
        0x0043_1d10,
        extra_data::objects::health_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1d10, 0x10, &[XD_FLOATS])
    .run()
    .assert_same();
}

#[test]
fn xo_health_compare() {
    Diff::new(entry!(
        0x0043_1d40,
        extra_data::objects::health_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1d40, 0x25, 4, XO_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xo_health_perc_compare() {
    Diff::new(entry!(
        0x0043_1db0,
        extra_data::objects::health_perc_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1db0, 0x56, 4, XO_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xo_uses_new() {
    Diff::new(entry!(
        0x0043_1e20,
        extra_data::objects::uses_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1e20, 0x10, &[XO_BYTES])
    .run()
    .assert_same();
}

#[test]
fn xo_uses_compare() {
    Diff::new(entry!(
        0x0043_1e50,
        extra_data::objects::uses_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1e50, 0x26, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_time_left_new() {
    Diff::new(entry!(
        0x0043_1ec0,
        extra_data::objects::time_left_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1ec0, 0x10, &[XD_FLOATS])
    .run()
    .assert_same();
}

#[test]
fn xo_time_left_compare() {
    Diff::new(entry!(
        0x0043_1ef0,
        extra_data::objects::time_left_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1ef0, 0x27, 4, XO_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xo_charge_new() {
    Diff::new(entry!(
        0x0043_1f60,
        extra_data::objects::charge_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_1f60, 0x10, &[XD_FLOATS])
    .run()
    .assert_same();
}

#[test]
fn xo_charge_compare() {
    Diff::new(entry!(
        0x0043_1f90,
        extra_data::objects::charge_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_1f90, 0x28, 4, XO_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xo_script_new() {
    Diff::new(entry!(
        0x0043_2000,
        extra_data::objects::script_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2000, 0x14, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_script_drop() {
    Diff::new(entry!(0x0043_2040, extra_data::objects::script_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_2040, 0x14, &[0x10], false)
        .run()
        .assert_same();
}

#[test]
fn xo_script_compare() {
    Diff::new(entry!(
        0x0043_20d0,
        extra_data::objects::script_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_20d0, 0x0d, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xo_weapon_mod_flags_compare() {
    Diff::new(entry!(
        0x0043_2140,
        extra_data::objects::weapon_mod_flags_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_2140, 0x8d, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_modding_item_compare() {
    Diff::new(entry!(
        0x0043_21b0,
        extra_data::objects::modding_item_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_21b0, 0x8e, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_scale_new() {
    Diff::new(entry!(
        0x0043_2220,
        extra_data::objects::scale_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2220, 0x10, &[XD_FLOATS])
    .run()
    .assert_same();
}

#[test]
fn xo_scale_compare() {
    Diff::new(entry!(
        0x0043_2250,
        extra_data::objects::scale_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_2250, 0x30, 4, XO_FLOATS)
    .run()
    .assert_same();
}

#[test]
fn xo_ghost_new() {
    Diff::new(entry!(
        0x0043_22c0,
        extra_data::objects::ghost_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_22c0, 0x0c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_worn_new() {
    Diff::new(entry!(
        0x0043_22f0,
        extra_data::objects::worn_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_22f0, 0x0c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_worn_left_new() {
    Diff::new(entry!(
        0x0043_2320,
        extra_data::objects::worn_left_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2320, 0x0c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_cannot_wear_new() {
    Diff::new(entry!(
        0x0043_2350,
        extra_data::objects::cannot_wear_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2350, 0x0c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_hot_key_new() {
    Diff::new(entry!(
        0x0043_2380,
        extra_data::objects::hot_key_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2380, 0x10, &[XO_BYTES])
    .run()
    .assert_same();
}

#[test]
fn xo_topic_drop() {
    Diff::new(entry!(0x0043_23b0, extra_data::objects::topic_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_23b0, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_topic_delete() {
    Diff::new(entry!(
        0x0043_2440,
        extra_data::objects::topic_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_2440, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_topic_new() {
    Diff::new(entry!(
        0x0043_2470,
        extra_data::objects::topic_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2470, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_topic_new_empty() {
    Diff::new(entry!(
        0x0043_24a0,
        extra_data::objects::topic_new_empty(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_24a0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_hot_key_compare() {
    Diff::new(entry!(
        0x0043_2540,
        extra_data::objects::hot_key_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_2540, 0x4a, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_seed_new() {
    Diff::new(entry!(
        0x0043_25b0,
        extra_data::objects::seed_new(u32, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_25b0, 0x10, &[XO_BYTES])
    .run()
    .assert_same();
}

#[test]
fn xo_seed_compare() {
    Diff::new(entry!(
        0x0043_25e0,
        extra_data::objects::seed_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_25e0, 0x31, 1, XO_BYTES)
    .run()
    .assert_same();
}

#[test]
fn xo_start_location_new() {
    Diff::new(entry!(
        0x0043_2650,
        extra_data::objects::start_location_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2650, 0x20, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_start_location_compare() {
    Diff::new(entry!(
        0x0043_2770,
        extra_data::objects::start_location_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_2770, 0x18, 0x14, &[0, 5, 0x13])
    .run()
    .assert_same();
}

#[test]
fn xo_reference_pointer_new() {
    Diff::new(entry!(
        0x0043_27e0,
        extra_data::objects::reference_pointer_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_27e0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_package_new() {
    Diff::new(entry!(
        0x0043_2810,
        extra_data::objects::package_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2810, 0x1c, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_package_new_with() {
    Diff::new(entry!(
        0x0043_2870,
        extra_data::objects::package_new_with(u32, u32, u32, u32, u8, u8, u8) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(
        0x0043_2870,
        0x1c,
        &[XO_WORDS, XO_WORDS, XO_WORDS, XO_BYTES, XO_BYTES, XO_BYTES],
    )
    .run()
    .assert_same();
}

#[test]
fn xo_trespass_new() {
    Diff::new(entry!(
        0x0043_28d0,
        extra_data::objects::trespass_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_28d0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_trespass_drop() {
    Diff::new(entry!(0x0043_2900, extra_data::objects::trespass_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .xo_drop(0x0043_2900, 0x10, &[0xc], false)
        .run()
        .assert_same();
}

#[test]
fn xo_crime_list_new() {
    Diff::new(entry!(
        0x0043_29d0,
        extra_data::objects::crime_list_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_29d0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xo_crime_list_delete() {
    Diff::new(entry!(
        0x0043_2a70,
        extra_data::objects::crime_list_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_2a70, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xo_crime_list_new_with() {
    Diff::new(entry!(
        0x0043_2aa0,
        extra_data::objects::crime_list_new_with(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2aa0, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_crime_list_drop() {
    Diff::new(entry!(
        0x0043_2b50,
        extra_data::objects::crime_list_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_2b50, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xo_leveled_item_new() {
    Diff::new(entry!(
        0x0043_2be0,
        extra_data::objects::leveled_item_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2be0, 0x14, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_persistent_cell_new() {
    Diff::new(entry!(
        0x0043_2c20,
        extra_data::objects::persistent_cell_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_new(0x0043_2c20, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xo_persistent_cell_delete() {
    Diff::new(entry!(
        0x0043_2c60,
        extra_data::objects::persistent_cell_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_2c60, 0x10, &[], true)
    .run()
    .assert_same();
}

#[test]
fn xo_persistent_cell_drop() {
    Diff::new(entry!(
        0x0043_2c90,
        extra_data::objects::persistent_cell_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_drop(0x0043_2c90, 0x10, &[], false)
    .run()
    .assert_same();
}

// ---- The extra data family's objects unit, part 2 (`00432cb0` to `00435bb0`) --------------------

/// The forms family's functions the `InitItem`s and the sequence's constructor call as typed calls,
/// by address in the extra data Diffs: a form's file, the compile index and the `strlen` wrapper.
const XR_FORM_FILE: u32 = 0x0048_4e60;
const XR_COMPILE_INDEX: u32 = 0x0048_5d50;
const XR_TEXT_LENGTH: u32 = 0x0044_a670;
/// The world's bits for the persistence of the references the lookup makes ([`give_persistence`]'s,
/// three a reference), the low bits first.
const XR_PERSISTS: u32 = CONTROL + 0xa20;
/// The float the distant data's normal takes as its z (`010145a8`).
const XR_NORMAL_Z: u32 = 0x0101_45a8;
/// The references the lists hold, and one no list holds.
const XR_REFS: &[u32] = &[0x11, 0x22, 0x33, 0x44];
const XR_STRANGER: u32 = 0x55;
/// A list's seeds: its entries by seed (none, one, two, four with a null one second) and how many.
const XR_SEEDS: &[u32] = &[0, 1, 2, 3];
const XR_COUNTS: [u32; 4] = [0, 1, 2, 4];
/// How the other list of a `Compare` is made from this one's: the same entries copied, copied in
/// reverse, a byte of an entry turned, one entry fewer, one reference that is not here, an entry
/// that repeats another.
const XR_HOWS: &[u32] = &[0, 1, 2, 3, 4, 5];
/// The references a find, add or removal is given: each held one, and one no list holds.
const XR_ASKED: &[u32] = &[0x11, 0x22, 0x44, 0x55];
/// The form ids an `InitItem` resolves (after the compile index turns the low bit: an even id finds
/// a reference, an odd one none).
const XR_IDS: [u32; 5] = [2, 3, 4, 7, 0x10];

/// `BSSimpleList::AddHead(&item)` (`005ae3d0`): counted, the item put in the head (the head's words
/// moved to a new node after it when it holds any).
fn xr_adds(e: &mut Engine, a: &[u32]) -> Ret {
    noted(e, a);
    let list = a[0];
    if list == 0 {
        return ret(0);
    }
    let item = e.mem.u32(a[1]);
    let (head, next) = (e.mem.u32(list), e.mem.u32(list + 4));
    if head != 0 || next != 0 {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + 4, next);
        e.mem.set_u32(list + 4, node);
    }
    e.mem.set_u32(list, item);
    ret(0)
}

/// `BSSimpleList::RemoveAll` (`00470470`): counted, the head emptied (the nodes after it left).
fn xr_empties(e: &mut Engine, a: &[u32]) -> Ret {
    noted(e, a);
    if a[0] != 0 {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
    }
    ret(0)
}

/// `BSSimpleList::Count` (`005ae380`): the nodes with an item (at most 16 looked at).
fn xr_count(e: &mut Engine, a: &[u32]) -> Ret {
    let (mut node, mut n) = (a[0], 0u32);
    for _ in 0..16 {
        if node == 0 {
            break;
        }
        n += u32::from(e.mem.u32(node) != 0);
        node = e.mem.u32(node + 4);
    }
    ret(n)
}

/// The lookup by id for the `InitItem`s: a reference (an object with an empty extra list at +0x44)
/// for an odd id, none for an even one.
fn xr_lookup(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] & 1 == 0 {
        return ret(0);
    }
    let form = xo_object(e, 0x80, a[0]);
    for at in (0x44..0x64).step_by(4) {
        e.mem.set_u32(form + at, 0);
    }
    // Its persistence: the world's next three bits.
    let bits = e.mem.u32(XR_PERSISTS);
    e.mem.set_u32(XR_PERSISTS, bits.rotate_right(3));
    give_persistence(e, form, bits);
    e.mem.set_u32(form + 0x44, 0x0101_43e8);
    ret(form)
}

/// A C string of `n` letters (at most 15) in a block of 0x10.
fn xr_name(e: &mut Engine, n: u32) -> u32 {
    let name = e.mem.alloc(0x10);
    for i in 0..0x10 {
        e.mem
            .set_u8(name + i, if i < n.min(15) { b'a' + i as u8 } else { 0 });
    }
    name
}

/// The runtime's thread data as `__getptd_noexit` finds it: the FLS getter `TlsGetValue`
/// (`00fdf044`) answers hands back a zeroed block; `GetLastError` and `SetLastError` keep no error.
fn xr_thread_data(e: &mut Engine) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    for page in [0x011c_1000, 0x011c_2000] {
        e.map(page, 0x1000);
    }
    let block = e.mem.alloc(0x400);
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, move |_, _| ret(block));
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    // A copy to a null buffer reports the invalid parameter through `__invoke_watson`, which ends
    // the process: its imports (`IsDebuggerPresent`, `SetUnhandledExceptionFilter`,
    // `UnhandledExceptionFilter`, `GetCurrentProcess`, `TerminateProcess`) answer 0, and
    // `__invoke_watson` stops the run as the process's end.
    for import in [
        0x00fd_f0f0,
        0x00fd_f180,
        0x00fd_f17c,
        0x00fd_f110,
        0x00fd_f178,
    ] {
        e.register(import, |_, _| ret(0));
    }
}

/// [`xo_world`] with the lists' add, clear and count, the rag doll data's destructor body (counted)
/// and compare, the string length, the lookup, the persistence
/// bits and the distant data's z (one of [`XO_FLOATS`] by the seed).
fn xr_world(e: &mut Engine, seed: u32) -> ExtraWorld {
    let w = xo_world(e, seed);
    e.register(0x005a_e3d0, xr_adds);
    e.register(0x0047_0470, xr_empties);
    e.register(0x005a_e380, xr_count);
    e.register(0x004d_9380, noted);
    e.register(0x004d_9780, xo_data_compare);
    e.register(0x0040_48e0, |e, a| ret(u32::from(e.mem.u16(a[0] + 4))));
    e.register(XO_FORM_BY_ID, xr_lookup);
    persistence_stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x6c07_8965) ^ 0x0043_2cb0);
    let bits = d.next(0x1_0000) | d.next(0x1_0000) << 16;
    e.mem.set_u32(XR_PERSISTS, bits);
    e.mem
        .set_u32(XR_NORMAL_Z, XO_FLOATS[seed as usize % XO_FLOATS.len()]);
    w
}

/// `n` entries of `size` bytes (a pattern), each led by a reference of [`XR_REFS`] (repeats too);
/// for a size of 0 the references themselves.
fn xr_items(e: &mut Engine, d: &mut Draw, n: u32, size: u32) -> Vec<u32> {
    (0..n)
        .map(|_| {
            let reference = XR_REFS[d.next(XR_REFS.len() as u32) as usize];
            if size == 0 {
                return reference;
            }
            let entry = xd_block(e, size, d.next(4));
            e.mem.set_u32(entry, reference);
            entry
        })
        .collect()
}

/// A list of the seed's count of entries (a null one second for seed 3).
fn xr_seeded_items(e: &mut Engine, d: &mut Draw, seed: u32, size: u32) -> Vec<u32> {
    let mut items = xr_items(e, d, XR_COUNTS[seed as usize % 4], size);
    if seed % 4 == 3 {
        items[1] = 0;
    }
    items
}

/// An extra data of `kind` (0x40 bytes of a pattern, the objects' vtable) whose list at +0xc holds
/// `items`.
fn xr_holder(e: &mut Engine, kind: u32, items: &[u32]) -> u32 {
    let this = xo_object(e, 0x40, kind);
    e.mem.set_u8(this + 4, kind as u8);
    let [item, next] = xp_nodes(e, items);
    e.mem.set_u32(this + 0xc, item);
    e.mem.set_u32(this + 0x10, next);
    this
}

/// A copy of each of `items` (`size` bytes each; the references themselves for 0), reversed or not.
fn xr_copies(e: &mut Engine, items: &[u32], size: u32, reverse: bool) -> Vec<u32> {
    let mut out: Vec<u32> = items
        .iter()
        .map(|&item| {
            if size == 0 || item == 0 {
                return item;
            }
            let copy = e.mem.alloc(size);
            for i in 0..size {
                let byte = e.mem.u8(item + i);
                e.mem.set_u8(copy + i, byte);
            }
            copy
        })
        .collect();
    if reverse {
        out.reverse();
    }
    out
}

/// `ExtraActivateRef`'s text (+0x18: the characters and a 16-bit length): none, "ab" or "ac".
fn xr_text(e: &mut Engine, this: u32, which: u32) {
    let chars = match which % 3 {
        0 => 0,
        n => {
            let s = e.mem.alloc(4);
            e.mem.set_u32(s, if n == 1 { 0x6261 } else { 0x6361 });
            s
        }
    };
    e.mem.set_u32(this + 0x18, chars);
    e.mem
        .set_u32(this + 0x1c, if chars == 0 { 0 } else { 0x0002_0002 });
}

/// A `Compare`'s two list classes of `kind` (entries of `size` bytes; references for 0): this one's
/// list by the seed, the other's from it by `how` ([`XR_HOWS`]); for the activate class also the
/// flags (+0x14, different for a seed's bit 2) and texts (by the seed). `[this, other]`.
fn xr_lists_world(e: &mut Engine, seed: u32, how: u32, kind: u32, size: u32) -> [u32; 2] {
    xr_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x2f) ^ how << 8 ^ kind);
    let mine = xr_seeded_items(e, &mut d, seed, size);
    let mut theirs = xr_copies(e, &mine, size, how == 1);
    let last = theirs.len().saturating_sub(1);
    match how {
        2 if size > 4 && !theirs.is_empty() && theirs[last] != 0 => {
            let at = theirs[last] + 4 + d.next(size - 4);
            let byte = e.mem.u8(at);
            e.mem.set_u8(at, byte ^ 0x40);
        }
        3 => {
            theirs.pop();
        }
        4 if !theirs.is_empty() => {
            if size == 0 {
                theirs[0] = XR_STRANGER;
            } else if theirs[0] != 0 {
                e.mem.set_u32(theirs[0], XR_STRANGER);
            }
        }
        5 if theirs.len() > 1 => theirs[0] = theirs[last],
        _ => {}
    }
    let this = xr_holder(e, kind, &mine);
    let other = xr_holder(e, kind, &theirs);
    if kind == 0x53 {
        e.mem.set_u8(this + 0x14, 1);
        e.mem
            .set_u8(other + 0x14, if seed & 4 != 0 { 2 } else { 1 });
        let texts = d.next(9);
        xr_text(e, this, texts % 3);
        xr_text(e, other, texts / 3);
    }
    [this, other]
}

/// A list holder of `kind` for a method: its list by the seed (entries of `size` bytes, references
/// for 0) in [`xr_world`].
fn xr_list_world(e: &mut Engine, seed: u32, kind: u32, size: u32) -> u32 {
    xr_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x3b) ^ kind);
    let items = xr_seeded_items(e, &mut d, seed, size);
    xr_holder(e, kind, &items)
}

/// An `InitItem`'s holder of `kind`: its list of the seed's count of entries (`size` bytes led by a
/// form id of [`XR_IDS`], the reflector's flags 0 to 3 after it; for 0 the ids themselves), and its
/// owner. `[this, owner]`.
fn xr_init_world(e: &mut Engine, seed: u32, kind: u32, size: u32) -> [u32; 2] {
    xr_world(e, seed);
    let mut d = Draw(seed.wrapping_mul(0x4d) ^ kind);
    let n = [1, 2, 3, 4, 5, 3][seed as usize % 6];
    let items: Vec<u32> = (0..n)
        .map(|_| {
            let id = XR_IDS[d.next(XR_IDS.len() as u32) as usize];
            if size == 0 {
                return id;
            }
            let entry = xd_block(e, size, id);
            e.mem.set_u32(entry, id);
            e.mem.set_u32(entry + 4, d.next(4));
            entry
        })
        .collect();
    let this = xr_holder(e, kind, &items);
    let owner = xo_object(e, 0x80, 0x0e);
    [this, owner]
}

/// The objects' part 2 test shapes.
trait XrShapes {
    fn xr_new(self, own: u32, n: u32, args: &'static [&'static [u32]]) -> Diff;
    fn xr_drop(self, own: u32, n: u32, owned: &'static [u32], flags: bool) -> Diff;
    fn xr_list_drop(self, own: u32, kind: u32, size: u32, flags: bool) -> Diff;
    fn xr_lists_compare(self, own: u32, kind: u32, size: u32) -> Diff;
    fn xr_lists_copy(self, own: u32, kind: u32, size: u32) -> Diff;
    fn xr_list_method(self, own: u32, kind: u32, size: u32, asked: bool) -> Diff;
    fn xr_init_item(self, own: u32, kind: u32, size: u32) -> Diff;
}

impl XrShapes for Diff {
    /// A constructor: [`XoShapes::xo_new`]'s in [`xr_world`].
    fn xr_new(self, own: u32, n: u32, args: &'static [&'static [u32]]) -> Diff {
        let seeds: &'static [u32] = if args.is_empty() {
            &EXTRA_SEEDS[..12]
        } else {
            &EXTRA_SEEDS[..2]
        };
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend(args.iter().map(|&a| Input::Of(a)));
        self.xo_case(own)
            .max_cases(64)
            .inputs(&inputs)
            .setup(move |e, case| {
                xr_world(e, case.word(0));
                let mut words = vec![xd_block(e, n, 0x5a)];
                words.extend((1..=args.len()).map(|i| case.word(i)));
                words
            })
    }

    /// A destructor of a class without a list: [`XoShapes::xo_drop`]'s in [`xr_world`].
    fn xr_drop(self, own: u32, n: u32, owned: &'static [u32], flags: bool) -> Diff {
        let mut inputs = vec![Input::Of(&[0, 1])];
        if flags {
            inputs.push(Input::Of(&[0, 1, 2, 3]));
        }
        self.xo_case(own).inputs(&inputs).setup(move |e, case| {
            xr_world(e, 3);
            let this = xo_object(e, n, 0x11);
            for &at in owned {
                let object = if case.word(0) == 0 {
                    0
                } else {
                    xo_object(e, 0x40, at)
                };
                e.mem.set_u32(this + at, object);
            }
            let mut words = vec![this];
            if flags {
                words.push(case.word(1));
            }
            words
        })
    }

    /// A destructor of a list class (`flags`: its scalar deleting one, with each flag): the list by
    /// the seed.
    fn xr_list_drop(self, own: u32, kind: u32, size: u32, flags: bool) -> Diff {
        let mut inputs = vec![Input::Of(XR_SEEDS)];
        if flags {
            inputs.push(Input::Of(&[0, 1, 2, 3]));
        }
        self.xo_case(own).inputs(&inputs).setup(move |e, case| {
            let this = xr_list_world(e, case.word(0), kind, size);
            let mut words = vec![this];
            if flags {
                words.push(case.word(1));
            }
            words
        })
    }

    /// A list class's `Compare` ([`xr_lists_world`]), the other none, refused by the cast, of
    /// another type or of the type ([`XO_WHICH`]).
    fn xr_lists_compare(self, own: u32, kind: u32, size: u32) -> Diff {
        self.xo_case(own)
            .max_cases(XO_WHICH.len() * XR_HOWS.len() * 8)
            .inputs(&[
                Input::Of(XO_WHICH),
                Input::Of(XR_HOWS),
                Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            ])
            .setup(move |e, case| {
                let (which, how, seed) = (case.word(0), case.word(1), case.word(2));
                let [this, other] = xr_lists_world(e, seed, how, kind, size);
                if which == 2 {
                    e.mem.set_u8(other + 4, kind as u8 ^ 1);
                }
                if which == 1 {
                    xo_refuse(e, other);
                }
                vec![this, if which == 0 { 0 } else { other }]
            })
    }

    /// A list class's `Copy`: this one's list and the other's each by a seed, the other as in
    /// [`XoShapes::xo_compare`].
    fn xr_lists_copy(self, own: u32, kind: u32, size: u32) -> Diff {
        self.xo_case(own)
            .max_cases(XO_WHICH.len() * 4 * 4)
            .inputs(&[
                Input::Of(XO_WHICH),
                Input::Of(XR_SEEDS),
                Input::Of(XR_SEEDS),
            ])
            .setup(move |e, case| {
                let (which, mine, theirs) = (case.word(0), case.word(1), case.word(2));
                let [this, _] = xr_lists_world(e, mine, 0, kind, size);
                let mut d = Draw(theirs.wrapping_mul(0x61) ^ kind);
                let items = xr_seeded_items(e, &mut d, theirs, size);
                let other = xr_holder(e, kind, &items);
                if kind == 0x53 {
                    e.mem.set_u8(other + 0x14, theirs as u8);
                    xr_text(e, other, theirs);
                }
                if which == 1 {
                    xo_refuse(e, other);
                }
                vec![this, if which == 0 { 0 } else { other }]
            })
    }

    /// A list method of `kind`'s holder (entries of `size` bytes, references for 0): the list by the
    /// seed, and (`asked`) a reference of [`XR_ASKED`].
    fn xr_list_method(self, own: u32, kind: u32, size: u32, asked: bool) -> Diff {
        let mut inputs = vec![Input::Of(&EXTRA_SEEDS[..8])];
        if asked {
            inputs.push(Input::Of(XR_ASKED));
        }
        self.xo_case(own).inputs(&inputs).setup(move |e, case| {
            let this = xr_list_world(e, case.word(0), kind, size);
            let mut words = vec![this];
            if asked {
                words.push(case.word(1));
            }
            words
        })
    }

    /// An `InitItem` ([`xr_init_world`]).
    fn xr_init_item(self, own: u32, kind: u32, size: u32) -> Diff {
        self.xo_case(own)
            .max_cases(EXTRA_SEEDS.len())
            .inputs(&[Input::Of(EXTRA_SEEDS)])
            .setup(move |e, case| xr_init_world(e, case.word(0), kind, size).to_vec())
    }
}

#[test]
fn xr_rag_doll_new() {
    Diff::new(entry!(
        0x0043_2cb0,
        extra_data::object_refs::rag_doll_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_2cb0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_rag_doll_delete() {
    Diff::new(entry!(
        0x0043_2ce0,
        extra_data::object_refs::rag_doll_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_2ce0, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xr_rag_doll_drop() {
    Diff::new(entry!(
        0x0043_2d10,
        extra_data::object_refs::rag_doll_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_2d10, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xr_encounter_zone_new() {
    Diff::new(entry!(
        0x0043_2e60,
        extra_data::object_refs::encounter_zone_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_2e60, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_encounter_zone_compare() {
    Diff::new(entry!(
        0x0043_2e90,
        extra_data::object_refs::encounter_zone_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_2e90, 0x74, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_used_markers_new() {
    Diff::new(entry!(
        0x0043_2f00,
        extra_data::object_refs::used_markers_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_2f00, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_base_only_drop() {
    Diff::new(entry!(
        0x0043_2f30,
        extra_data::object_refs::base_only_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_2f30, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xr_reserved_markers_new() {
    Diff::new(entry!(
        0x0043_2f50,
        extra_data::object_refs::reserved_markers_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_2f50, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_run_once_new() {
    Diff::new(entry!(
        0x0043_3010,
        extra_data::object_refs::run_once_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3010, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_distant_data_new() {
    Diff::new(entry!(
        0x0043_3260,
        extra_data::object_refs::distant_data_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3260, 0x18, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_enable_parent_new() {
    Diff::new(entry!(
        0x0043_3300,
        extra_data::object_refs::enable_parent_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3300, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_enable_parent_compare() {
    Diff::new(entry!(
        0x0043_3340,
        extra_data::object_refs::enable_parent_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_3340, 0x37, 5, &[0, 1, 2, 4])
    .run()
    .assert_same();
}

#[test]
fn xr_enable_children_new() {
    Diff::new(entry!(
        0x0043_33a0,
        extra_data::object_refs::enable_children_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_33a0, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_enable_children_delete() {
    Diff::new(entry!(
        0x0043_3410,
        extra_data::object_refs::enable_children_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3410, 0x38, 0, true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_enable_children_drop() {
    Diff::new(entry!(
        0x0043_3440,
        extra_data::object_refs::enable_children_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3440, 0x38, 0, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_random_teleport_new() {
    Diff::new(entry!(
        0x0043_34b0,
        extra_data::object_refs::random_teleport_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_34b0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_random_teleport_compare() {
    Diff::new(entry!(
        0x0043_34e0,
        extra_data::object_refs::random_teleport_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_34e0, 0x3b, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_linked_children_new() {
    Diff::new(entry!(
        0x0043_3530,
        extra_data::object_refs::linked_children_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3530, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_linked_children_delete() {
    Diff::new(entry!(
        0x0043_35a0,
        extra_data::object_refs::linked_children_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_35a0, 0x52, 0, true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_linked_children_drop() {
    Diff::new(entry!(
        0x0043_35d0,
        extra_data::object_refs::linked_children_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_35d0, 0x52, 0, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_linked_ref_new() {
    Diff::new(entry!(
        0x0043_3640,
        extra_data::object_refs::linked_ref_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3640, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_linked_ref_compare() {
    Diff::new(entry!(
        0x0043_3670,
        extra_data::object_refs::linked_ref_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_3670, 0x51, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_ash_pile_new() {
    Diff::new(entry!(
        0x0043_36c0,
        extra_data::object_refs::ash_pile_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_36c0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_activate_children_new() {
    Diff::new(entry!(
        0x0043_3790,
        extra_data::object_refs::activate_children_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3790, 0x18, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_activate_children_delete() {
    Diff::new(entry!(
        0x0043_3800,
        extra_data::object_refs::activate_children_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3800, 0x54, 8, true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_children_drop() {
    Diff::new(entry!(
        0x0043_3830,
        extra_data::object_refs::activate_children_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3830, 0x54, 8, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_new() {
    Diff::new(entry!(
        0x0043_38b0,
        extra_data::object_refs::activate_ref_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_38b0, 0x20, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_delete() {
    Diff::new(entry!(
        0x0043_3940,
        extra_data::object_refs::activate_ref_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3940, 0x53, 8, true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_drop() {
    Diff::new(entry!(
        0x0043_3970,
        extra_data::object_refs::activate_ref_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3970, 0x53, 8, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_find() {
    Diff::new(entry!(
        0x0043_3a00,
        extra_data::object_refs::activate_ref_find(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_3a00, 0x53, 8, true)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_compare() {
    Diff::new(entry!(
        0x0043_3a20,
        extra_data::object_refs::activate_ref_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_3a20, 0x53, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_activate_ref_copy() {
    Diff::new(entry!(
        0x0043_3b70,
        extra_data::object_refs::activate_ref_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_3b70, 0x53, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_new() {
    Diff::new(entry!(
        0x0043_3ca0,
        extra_data::object_refs::decal_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_3ca0, 0x14, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_decal_delete() {
    Diff::new(entry!(
        0x0043_3d10,
        extra_data::object_refs::decal_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3d10, 0x57, 0x1c, true)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_drop() {
    Diff::new(entry!(
        0x0043_3d40,
        extra_data::object_refs::decal_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_3d40, 0x57, 0x1c, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_init_item() {
    Diff::new(entry!(
        0x0043_3db0,
        extra_data::object_refs::decal_init_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_init_item(0x0043_3db0, 0x57, 0x1c)
    .run()
    .assert_same();
}

#[test]
fn xr_reflector_init_item() {
    Diff::new(entry!(
        0x0043_3ed0,
        extra_data::object_refs::reflector_init_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_init_item(0x0043_3ed0, 0x5b, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_lit_water_init_item() {
    Diff::new(entry!(
        0x0043_4050,
        extra_data::object_refs::lit_water_init_item(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_init_item(0x0043_4050, 0x5d, 0)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_compare() {
    Diff::new(entry!(
        0x0043_41e0,
        extra_data::object_refs::decal_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_41e0, 0x57, 0x1c)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_copy() {
    Diff::new(entry!(
        0x0043_42b0,
        extra_data::object_refs::decal_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_42b0, 0x57, 0x1c)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_clear() {
    Diff::new(entry!(
        0x0043_43c0,
        extra_data::object_refs::decal_clear(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_43c0, 0x57, 0x1c, false)
    .run()
    .assert_same();
}

#[test]
fn xr_decal_find() {
    Diff::new(entry!(
        0x0043_4410,
        extra_data::object_refs::decal_find(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_4410, 0x57, 0x1c, true)
    .run()
    .assert_same();
}

#[test]
fn xr_reflected_drop() {
    Diff::new(entry!(
        0x0043_4560,
        extra_data::object_refs::reflected_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_4560, 0x5a, 8, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_reflected_compare() {
    Diff::new(entry!(
        0x0043_4620,
        extra_data::object_refs::reflected_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_4620, 0x5a, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_reflected_copy() {
    Diff::new(entry!(
        0x0043_46f0,
        extra_data::object_refs::reflected_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_46f0, 0x5a, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_reflected_remove() {
    Diff::new(entry!(
        0x0043_4800,
        extra_data::object_refs::reflected_remove(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_4800, 0x5a, 8, true)
    .run()
    .assert_same();
}

#[test]
fn xr_water_light_drop() {
    Diff::new(entry!(
        0x0043_4950,
        extra_data::object_refs::water_light_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_4950, 0x5c, 0, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_water_light_compare() {
    Diff::new(entry!(
        0x0043_49c0,
        extra_data::object_refs::water_light_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_49c0, 0x5c, 0)
    .run()
    .assert_same();
}

#[test]
fn xr_water_light_copy() {
    Diff::new(entry!(
        0x0043_4a70,
        extra_data::object_refs::water_light_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_4a70, 0x5c, 0)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_reflector_drop() {
    Diff::new(entry!(
        0x0043_4af0,
        extra_data::object_refs::reflector_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_4af0, 0x5b, 8, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_reflector_compare() {
    Diff::new(entry!(
        0x0043_4bb0,
        extra_data::object_refs::reflector_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_4bb0, 0x5b, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_reflector_copy() {
    Diff::new(entry!(
        0x0043_4c80,
        extra_data::object_refs::reflector_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_4c80, 0x5b, 8)
    .run()
    .assert_same();
}

#[test]
fn xr_clear_reference_data() {
    Diff::new(entry!(
        0x0043_4d90,
        extra_data::object_refs::clear_reference_data(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_4d90, 0x5a, 8, false)
    .run()
    .assert_same();
}

#[test]
fn xr_lit_water_drop() {
    Diff::new(entry!(
        0x0043_4dc0,
        extra_data::object_refs::lit_water_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_drop(0x0043_4dc0, 0x5d, 0, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_lit_water_compare() {
    Diff::new(entry!(
        0x0043_4e30,
        extra_data::object_refs::lit_water_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_compare(0x0043_4e30, 0x5d, 0)
    .run()
    .assert_same();
}

#[test]
fn xr_lit_water_copy() {
    Diff::new(entry!(
        0x0043_4ee0,
        extra_data::object_refs::lit_water_copy(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_lists_copy(0x0043_4ee0, 0x5d, 0)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_water_add() {
    Diff::new(entry!(
        0x0043_4f60,
        extra_data::object_refs::water_add(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_4f60, 0x5c, 0, true)
    .run()
    .assert_same();
}

#[test]
fn xr_water_clear() {
    Diff::new(entry!(
        0x0043_4fa0,
        extra_data::object_refs::water_clear(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_list_method(0x0043_4fa0, 0x5c, 0, false)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_merchant_new() {
    Diff::new(entry!(
        0x0043_4fc0,
        extra_data::object_refs::merchant_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_4fc0, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_merchant_compare() {
    Diff::new(entry!(
        0x0043_4ff0,
        extra_data::object_refs::merchant_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_4ff0, 0x3c, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_lev_crea_new() {
    Diff::new(entry!(
        0x0043_5040,
        extra_data::object_refs::lev_crea_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_5040, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_lev_crea_compare() {
    Diff::new(entry!(
        0x0043_5070,
        extra_data::object_refs::lev_crea_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_5070, 0x1e, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_poison_new() {
    Diff::new(entry!(
        0x0043_5150,
        extra_data::object_refs::poison_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_5150, 0x10, &[XD_VALUES])
    .run()
    .assert_same();
}

#[test]
fn xr_poison_compare() {
    Diff::new(entry!(
        0x0043_5180,
        extra_data::object_refs::poison_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_5180, 0x3f, 4, XO_WORDS)
    .run()
    .assert_same();
}

#[test]
fn xr_last_sequence_delete() {
    Diff::new(entry!(
        0x0043_5270,
        extra_data::object_refs::last_sequence_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_5270, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xr_last_sequence_drop() {
    Diff::new(entry!(
        0x0043_52a0,
        extra_data::object_refs::last_sequence_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_52a0, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xr_last_sequence_compare() {
    Diff::new(entry!(
        0x0043_5310,
        extra_data::object_refs::last_sequence_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_compare(0x0043_5310, 0x41, 0, &[0, 1, 2])
    .run()
    .assert_same();
}

#[test]
fn xr_x_target_new() {
    Diff::new(entry!(
        0x0043_5370,
        extra_data::object_refs::x_target_new(u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_new(0x0043_5370, 0x10, &[])
    .run()
    .assert_same();
}

#[test]
fn xr_x_target_delete() {
    Diff::new(entry!(
        0x0043_53a0,
        extra_data::object_refs::x_target_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_53a0, 0x10, &[0xc], true)
    .run()
    .assert_same();
}

#[test]
fn xr_x_target_drop() {
    Diff::new(entry!(
        0x0043_53d0,
        extra_data::object_refs::x_target_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_53d0, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xr_saved_animation_drop() {
    Diff::new(entry!(
        0x0043_5ac0,
        extra_data::object_refs::saved_animation_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_5ac0, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

#[test]
fn xr_saved_havok_drop() {
    Diff::new(entry!(
        0x0043_5bb0,
        extra_data::object_refs::saved_havok_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xr_drop(0x0043_5bb0, 0x10, &[0xc], false)
    .run()
    .assert_same();
}

/// `ExtraRunOncePacks` in [`xr_world`]: its list (+0xc) none for seed 0, else a list of the seed's
/// count of 8-byte entries (a package of [`XR_REFS`], a flag byte; a null one second for seed 3).
fn xr_run_once(e: &mut Engine, seed: u32) -> u32 {
    xr_world(e, seed);
    let this = xo_object(e, 0x40, 0x1b);
    e.mem.set_u8(this + 4, 0x1b);
    let list = if seed % 4 == 0 {
        0
    } else {
        let mut d = Draw(seed.wrapping_mul(0x71) ^ 0x1b);
        let items = xr_seeded_items(e, &mut d, seed, 8);
        let [item, next] = xp_nodes(e, &items);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, item);
        e.mem.set_u32(list + 4, next);
        list
    };
    e.mem.set_u32(this + 0xc, list);
    this
}

#[test]
fn xr_rag_doll_data_delete() {
    Diff::new(entry!(
        0x0043_2da0,
        extra_data::object_refs::rag_doll_data_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_2da0)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        xr_world(e, 3);
        vec![xo_object(e, 0x40, 0x14), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_rag_doll_compare() {
    Diff::new(entry!(
        0x0043_2dd0,
        extra_data::object_refs::rag_doll_compare(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_2dd0)
    .max_cases(XO_WHICH.len() * 9)
    .inputs(&[
        Input::Of(XO_WHICH),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        xr_world(e, 5);
        let (which, a, b) = (case.word(0), case.word(1), case.word(2));
        let this = xo_object(e, 0x40, 0x21);
        let other = xo_object(e, 0x40, 0x21);
        e.mem.set_u8(this + 4, 0x14);
        e.mem
            .set_u8(other + 4, if which == 2 { 0x15 } else { 0x14 });
        if which == 1 {
            xo_refuse(e, other);
        }
        // The data: none, or one whose first word's low bit is 0 or 1 (the data compare's answer).
        let data = [0, xo_object(e, 0x40, 0), xo_object(e, 0x40, 0)];
        e.mem.set_u32(data[1], 0);
        e.mem.set_u32(data[2], 1);
        e.mem.set_u32(this + 0xc, data[a as usize]);
        e.mem.set_u32(other + 0xc, data[b as usize]);
        vec![this, if which == 0 { 0 } else { other }]
    })
    .run()
    .assert_same();
}

/// The used markers' words and the indexes asked: the ends of the 30 markers and past them.
const XR_MARKERS: &[u32] = &[0, 1, 0x2000_0001, u32::MAX];
const XR_MARKER_INDEXES: &[u32] = &[0, 1, 29, 30, 31, 32, 0x8000_0000];

#[test]
fn xr_marker_used() {
    Diff::new(entry!(
        0x0043_2f80,
        extra_data::object_refs::marker_used(u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_2f80)
    .inputs(&[Input::Of(XR_MARKERS), Input::Of(XR_MARKER_INDEXES)])
    .setup(|e, case| {
        xr_world(e, 3);
        let this = xo_object(e, 0x40, 0x12);
        e.mem.set_u32(this + 0xc, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_set_marker_used() {
    Diff::new(entry!(
        0x0043_2fc0,
        extra_data::object_refs::set_marker_used(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_2fc0)
    .max_cases(XR_MARKERS.len() * XR_MARKER_INDEXES.len() * XO_BYTES.len())
    .inputs(&[
        Input::Of(XR_MARKERS),
        Input::Of(XR_MARKER_INDEXES),
        Input::Of(XO_BYTES),
    ])
    .setup(|e, case| {
        xr_world(e, 3);
        let this = xo_object(e, 0x40, 0x12);
        e.mem.set_u32(this + 0xc, case.word(0));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_run_once_delete() {
    Diff::new(entry!(
        0x0043_30b0,
        extra_data::object_refs::run_once_delete(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_30b0)
    .inputs(&[Input::Of(XR_SEEDS), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| vec![xr_run_once(e, case.word(0)), case.word(1)])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_run_once_drop() {
    Diff::new(entry!(
        0x0043_30e0,
        extra_data::object_refs::run_once_drop(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_30e0)
    .inputs(&[Input::Of(&EXTRA_SEEDS[..8])])
    .setup(|e, case| vec![xr_run_once(e, case.word(0))])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn xr_run_once_set() {
    Diff::new(entry!(
        0x0043_31c0,
        extra_data::object_refs::run_once_set(u32, u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_31c0)
    .max_cases(8 * XR_ASKED.len() * 2)
    .inputs(&[
        Input::Of(&EXTRA_SEEDS[..8]),
        Input::Of(XR_ASKED),
        Input::Of(&[0, 0x1ff]),
    ])
    .setup(|e, case| {
        let this = xr_run_once(e, case.word(0));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_activate_data_find() {
    Diff::new(entry!(
        0x0043_36f0,
        extra_data::object_refs::activate_data_find(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_36f0)
    .inputs(&[Input::Of(&EXTRA_SEEDS[..8]), Input::Of(XR_ASKED)])
    .setup(|e, case| {
        let this = xr_list_world(e, case.word(0), 0x53, 8);
        vec![case.word(1), this + 0xc]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_delete_entries() {
    Diff::new(entry!(
        0x0043_3750,
        extra_data::object_refs::delete_entries(u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_3750)
    .inputs(&[Input::Of(&EXTRA_SEEDS[..8])])
    .setup(|e, case| vec![xr_list_world(e, case.word(0), 0x54, 8) + 0xc])
    .run()
    .assert_same();
}

#[test]
fn xr_decal_set() {
    Diff::new(entry!(
        0x0043_4480,
        extra_data::object_refs::decal_set(u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_4480)
    .inputs(&[Input::Of(&EXTRA_SEEDS[..8]), Input::Of(XR_ASKED)])
    .setup(|e, case| {
        let this = xr_list_world(e, case.word(0), 0x57, 0x1c);
        // The intersection and the normal: floats, a signalling NaN among them (moved as words).
        let points = [e.mem.alloc(0xc), e.mem.alloc(0xc)];
        for (i, &point) in points.iter().enumerate() {
            for k in 0..3 {
                let word = XO_FLOATS[(i * 3 + k) % XO_FLOATS.len()];
                e.mem.set_u32(point + 4 * k as u32, word);
            }
        }
        vec![this, case.word(1), points[0], points[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_reflected_set() {
    Diff::new(entry!(
        0x0043_48a0,
        extra_data::object_refs::reflected_set(u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_48a0)
    .max_cases(8 * XR_ASKED.len() * 2)
    .inputs(&[
        Input::Of(&EXTRA_SEEDS[..8]),
        Input::Of(XR_ASKED),
        Input::Of(&[1, 0x8000_0002]),
    ])
    .setup(|e, case| {
        let this = xr_list_world(e, case.word(0), 0x5a, 8);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The leveled creature modifiers (easy to very hard, "none", past them both ways) and the float a
/// setting answers.
const XR_MODIFIERS: &[u32] = &[0, 1, 3, 4, 5, u32::MAX];

#[test]
fn xr_lev_crea_multiplier() {
    Diff::new(entry!(
        0x0043_50c0,
        extra_data::object_refs::lev_crea_multiplier(u32) -> f32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_50c0)
    .inputs(&[Input::Of(XR_MODIFIERS), Input::Of(XO_FLOATS)])
    .setup(|e, case| {
        xr_world(e, 3);
        e.mem.set_u32(XO_LOCK_SCALE, case.word(1));
        let this = xo_object(e, 0x40, 0x1e);
        e.mem.set_u32(this + 0xc, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_lev_crea_sign() {
    Diff::new(entry!(
        0x0043_5100,
        extra_data::object_refs::lev_crea_sign(u32) -> i32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_5100)
    .inputs(&[Input::Of(XR_MODIFIERS)])
    .setup(|e, case| {
        xr_world(e, 3);
        let this = xo_object(e, 0x40, 0x1e);
        e.mem.set_u32(this + 0xc, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn xr_last_sequence_new() {
    Diff::new(entry!(
        0x0043_51d0,
        extra_data::object_refs::last_sequence_new(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .xo_case(0x0043_51d0)
    // Seed 0's `operator new` fails: the exe hands the null buffer to `strcpy_s` unchecked
    // (`00435228`..`00435245`), whose invalid-parameter report ends the process.
    .expect_stops(|case| case.word(0) == 0)
    .inputs(&[Input::Of(&EXTRA_SEEDS[..6]), Input::Of(&[0, 1, 15])])
    .setup(|e, case| {
        xr_world(e, case.word(0));
        // The game's `strcpy_s` (`00406d30`) and the runtime's run as themselves (the crt family's):
        // their error path finds the thread's data through the FLS getter.
        xr_thread_data(e);
        // A name of 0, 1 or 15 characters.
        let name = xr_name(e, case.word(1));
        vec![xd_block(e, 0x10, 0x5a), name]
    })
    .run()
    .assert_same();
}

/// The items of the list at `list` (at most 16 nodes).
fn xr_list_items(e: &Engine, list: u32) -> Vec<u32> {
    let (mut node, mut items) = (list, Vec::new());
    while node != 0 && items.len() < 16 {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    items
}

#[test]
fn the_part_2_object_worlds_reach_every_branch() {
    let mut reached = std::collections::BTreeSet::<String>::new();
    // The list classes' `Compare`s: the same and different.
    let compares = [
        ("activate", 0x0043_3a20u32, 0x53u32, 8u32),
        ("decal", 0x0043_41e0, 0x57, 0x1c),
        ("reflected", 0x0043_4620, 0x5a, 8),
        ("water light", 0x0043_49c0, 0x5c, 0),
        ("reflector", 0x0043_4bb0, 0x5b, 8),
        ("lit water", 0x0043_4e30, 0x5d, 0),
    ];
    for (name, at, kind, size) in compares {
        for seed in 0..8 {
            for &how in XR_HOWS {
                let mut e = Engine::new_untyped_for_test();
                let [this, other] = xr_lists_world(&mut e, seed, how, kind, size);
                let differ = e.call(at, &args![this, other]).bool();
                reached.insert(format!("{name} differ {differ}"));
            }
        }
    }
    // The `InitItem`s: an entry dropped at the head and after a kept one, and the two messages.
    let inits = [
        ("decal", 0x0043_3db0u32, 0x57u32, 0x1cu32),
        ("reflector", 0x0043_3ed0, 0x5b, 8),
        ("lit water", 0x0043_4050, 0x5d, 0),
    ];
    for (name, at, kind, size) in inits {
        for &seed in EXTRA_SEEDS {
            let mut e = Engine::new_untyped_for_test();
            let [this, owner] = xr_init_world(&mut e, seed, kind, size);
            let ids: Vec<u32> = xr_list_items(&e, this + 0xc)
                .into_iter()
                .map(|item| if size == 0 { item } else { e.mem.u32(item) })
                .collect();
            if size != 0 {
                if ids.first().is_some_and(|id| id & 1 != 0) {
                    reached.insert(format!("{name} drops at the head"));
                }
                if ids.windows(2).any(|w| w[0] & 1 == 0 && w[1] & 1 != 0) {
                    reached.insert(format!("{name} drops after a kept one"));
                }
            }
            // The log: which messages it was handed.
            const LOGGED: u32 = CONTROL + 0xa40;
            e.register(0x005b_5e40, |e, a| {
                let bit = match a[0] {
                    0x0101_5d30 => 1,
                    _ => 2,
                };
                let seen = e.mem.u32(LOGGED);
                e.mem.set_u32(LOGGED, seen | bit);
                ret(0)
            });
            e.call(at, &args![this, owner]);
            let logged = e.mem.u32(LOGGED);
            if logged & 1 != 0 {
                reached.insert(format!("{name} logs not persistent"));
            }
            if logged & 2 != 0 {
                reached.insert(format!("{name} logs not found"));
            }
        }
    }
    // The finds and the removal: found or not, at the head or after.
    for seed in 0..8 {
        for &asked in XR_ASKED {
            let mut e = Engine::new_untyped_for_test();
            let this = xr_list_world(&mut e, seed, 0x57, 0x1c);
            let found = e.call(0x0043_4410, &args![this, asked]).u32() != 0;
            reached.insert(format!("decal find {found}"));
            let mut e = Engine::new_untyped_for_test();
            let this = xr_list_world(&mut e, seed, 0x5a, 8);
            let items = xr_list_items(&e, this + 0xc);
            let at = items
                .iter()
                .position(|&item| item != 0 && e.mem.u32(item) == asked);
            reached.insert(format!("reflected remove at {:?}", at.map(|i| i.min(1))));
            let mut e = Engine::new_untyped_for_test();
            let this = xr_run_once(&mut e, seed);
            let list = e.mem.u32(this + 0xc);
            let mut held = false;
            for item in xr_list_items(&e, list) {
                if item == 0 {
                    break;
                }
                held |= e.mem.u32(item) == asked;
            }
            reached.insert(format!("run-once set finds {held}"));
        }
    }
    let mut wanted: Vec<String> = Vec::new();
    for (name, ..) in compares {
        wanted.push(format!("{name} differ true"));
        wanted.push(format!("{name} differ false"));
    }
    for name in ["decal", "reflector"] {
        wanted.push(format!("{name} drops at the head"));
        wanted.push(format!("{name} drops after a kept one"));
        wanted.push(format!("{name} logs not found"));
    }
    for name in ["reflector", "lit water"] {
        wanted.push(format!("{name} logs not persistent"));
    }
    wanted.push("lit water logs not found".to_string());
    for fact in [
        "decal find true",
        "decal find false",
        "reflected remove at Some(0)",
        "reflected remove at Some(1)",
        "reflected remove at None",
        "run-once set finds true",
        "run-once set finds false",
    ] {
        wanted.push(fact.to_string());
    }
    let missed: Vec<&String> = wanted.iter().filter(|w| !reached.contains(*w)).collect();
    assert!(missed.is_empty(), "no seed reaches {missed:?}: {reached:?}");
}
