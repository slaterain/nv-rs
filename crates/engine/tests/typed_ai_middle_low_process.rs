//! The differential test of every typed function of the AI family's `MiddleLowProcess` module
//! (`engine_typed::ai::middle_low_process`) against its translation, in one world built from a
//! seed.
//!
//! The world: eight objects of 0x400 bytes (the process under test, the actor, a target, two
//! packages, the save/load object, another process and a form that serves as a record, a buffer and
//! a global), each word a seeded small integer, float bit pattern or pointer to one of them. The
//! fields the code follows are seeded from the values that choose its branches: the process's
//! embedded package, procedure index, level, flags byte, target, made objects, created object and
//! last package hour; each actor's form flags, form, point, parent cell and process; each package's
//! type, flags, procedure, location and data; the save/load object's position, version and records;
//! the form's id, change flags and value. Each object has a vtable of its own: every slot the code
//! calls is a stand-in answering a seeded word (in EAX, and as a float in ST0) and counting its
//! calls, or, by the seed, the exe's own body (the process classes' slots 0x22c, 0x24, 0x280, 0x284,
//! 0x238, 0x23c, 0x240, 0x3a8 and `LowProcess`'s flag getters and setters at 0x1bc, 0x1c0, 0x1c8,
//! 0x5a4 and 0x5a8; a form's name at 0x130), so the typed side's direct branches run. The globals
//! the code reads (the actor value infos, the calendar, the settings, the procedure action table,
//! the procedure names, the player, the float and double constants, the save/load game and the SSE2
//! flag `_ftol2` reads) are seeded too; the page at 0 is mapped, so a read through a null pointer
//! reads zeros on both sides.
//!
//! What stands in: every callee outside the family the code calls by address but the CRT's (the
//! family's own functions only in the reach tests, where no family is on). Each counts its calls,
//! keeps its last two words and answers the next of eight seeded words; the readers also write a
//! word into the bytes they read, the save/load game's readers and writers move its position on as
//! the exe's do, and the list's remove empties the list. What runs as itself: the family's own
//! functions, those of the families its typed calls reach (the leaves, the AI queries, the CRT's
//! `_ftol2`, `__RTDynamicCast` and `sprintf`, the multibound family's world space getter) and the
//! translations of the callees the typed code does in place. The objects the code casts to `Actor`
//! (the combat target, the step's actor: the actors and the form) have RTTI records, a class each
//! whose cast answers the word the seed draws for it (an object, found at the offset that gives
//! it, or none). `sprintf` writes the procedure texts' formats through `_output_l`, with the
//! imports `_getptd` calls standing in for a thread block whose locale is the global one (see
//! [`World::crt`]). [`the_seeds_reach_every_branch`] checks, on the translations, that the seeds
//! take each deep branch.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{middle_low_process, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::crt::CRT;
use engine_typed::multibound::MULTIBOUND;

#[path = "rtti/records.rs"]
mod rtti_records;
use rtti_records::Rtti;

/// Where the stand-in slots are registered: `VT_FN + slot`.
const VT_FN: u32 = 0x00ff_4000;
/// A vtable's stand-in answers sit this far past it, at the same slot offset.
const ANSWERS: u32 = 0x1000;
/// The doubles' counts, last words and answers: double `k` at `CONTROL + 0x40 * k`.
const CONTROL: u32 = 0x0300_0000;
/// The slots' call counts: slot `s` at `SLOT_COUNTS + s`.
const SLOT_COUNTS: u32 = CONTROL + 0x2000;
/// How far the modifier lists' save and load move the save/load game's position on.
const EXTRA: u32 = CONTROL + 0x1ff0;
/// The procedure action table's rows.
const ACTIONS: u32 = CONTROL + 0x3000;
/// The save buffer the positions point into.
const BUFFER: u32 = 0x0400_0000;
/// The RTTI records of the objects the code casts.
const RECORDS: u32 = 0x0310_0000;
/// The thread block `_getptd` finds, its locale info (`+0x200`, its ctype table at `+0x300`) and
/// the FLS getter that hands it out.
const THREAD: u32 = 0x0310_1000;
const LOCALE_INFO: u32 = THREAD + 0x200;
const FLS_GETTER: u32 = 0x0e7f_0000;

/// The slots the code calls, each a stand-in unless the seed gives the exe's body.
const SLOTS: &[u32] = &[
    0x24, 0x28, 0x8c, 0x90, 0xc8, 0x100, 0x130, 0x13c, 0x140, 0x16c, 0x1bc, 0x1c0, 0x1c8, 0x1f4,
    0x22c, 0x238, 0x23c, 0x240, 0x280, 0x284, 0x288, 0x28c, 0x298, 0x29c, 0x2a0, 0x2c4, 0x3a8,
    0x434, 0x438, 0x514, 0x524, 0x5a0, 0x5a4, 0x5a8, 0x7b4, 0x7c4, 0x7c8, 0x7cc, 0x7d0, 0x7d4,
    0x7d8, 0x7dc, 0x7e0, 0x7e4, 0x7e8, 0x7ec, 0x7f0, 0x7f4, 0x7fc, 0x800, 0x808,
];
/// Slots the family's functions call (`ResetTarget`'s 0x12c, `Update_ov2`'s 0x14 and the actor's
/// 0x25c; `0091ec20`'s run-once slots 0x20c and 0x21c; the process's 0x254 that
/// `Actor::SetPathfindingGoal_ov2` asks; `Actor::EndInterruptPackage`'s actor slot 0x4c and process
/// slots 0x234 and 0x714, `Actor::EndMovement`'s 0x294 and `Actor::ClearInCombat`'s test 0x360,
/// yes, so it stops before the essential's restore; a pathing request's 0xc and 0x10 and the
/// mover's 0x20): stand-ins that count and answer a fixed word, drawing nothing from the seed.
const QUIET_SLOTS: &[(u32, u32)] = &[
    (0x14, 0),
    (0x12c, 0),
    (0x25c, 0),
    (0x20c, 0),
    (0x21c, 0),
    (0x254, 0),
    (0x4c, 0),
    (0x234, 0),
    (0x714, 0),
    (0x294, 0),
    (0x360, 1),
    (0xc, 0),
    (0x10, 0),
    (0x20, 0),
];
/// The exe's bodies a slot may hold instead.
const REAL_SLOTS: &[(u32, u32)] = &[
    (0x24, 0x0092_cfd0),
    (0x130, 0x0040_1280),
    (0x1bc, 0x008d_8060),
    (0x1c0, 0x008d_8080),
    (0x1c8, 0x008d_7ee0),
    (0x22c, 0x007f_a950),
    (0x238, 0x008d_03c0),
    (0x23c, 0x008d_03e0),
    (0x240, 0x008d_0400),
    (0x280, 0x008d_0450),
    (0x284, 0x008d_0470),
    (0x3a8, 0x0092_cf30),
    (0x5a4, 0x008d_8000),
    (0x5a8, 0x008d_8020),
];

/// A word that stands for object `n` of the world (`OBJECT + n`), resolved when the world is made.
const OBJECT: u32 = 0xb0b0_0000;
const PROCESS: u32 = OBJECT;
const ACTOR: u32 = OBJECT + 1;
const TARGET: u32 = OBJECT + 2;
const PACKAGE: u32 = OBJECT + 3;
const PACKAGE_B: u32 = OBJECT + 4;
const SAVE_LOAD: u32 = OBJECT + 5;
const OTHER: u32 = OBJECT + 6;
const FORM: u32 = OBJECT + 7;
const RECORD: u32 = OBJECT + 8;
const LOCATION: u32 = OBJECT + 9;
const COUNT: usize = 10;
/// The objects with a vtable (the record and the location start with their id and kind).
const WITH_VTABLE: usize = 8;

/// Words an argument or a field may hold.
const WORDS: &[u32] = &[
    0,
    1,
    6,
    0x80,
    0xffff,
    0xffff_ffff,
    0x3f80_0000,
    0x7f80_0001,
    PROCESS,
    ACTOR,
    TARGET,
    PACKAGE,
    FORM,
];
/// Float bit patterns a float may hold: values, the signs of zero, a denormal, an infinity and NaNs
/// (a signalling one, which a load quiets).
const FLOATS: &[u32] = &[
    0x4140_0000,
    0x3fc0_0000,
    0xbf80_0000,
    0x4b80_0001,
    0,
    0x8000_0000,
    1,
    0x7f80_0000,
    0x7f80_0001,
    0xffc0_0000,
];
/// Words a void callee answers (unread).
const UNREAD: &[u32] = &[0, 1];
/// Bytes answers (a `bool` in `AL`, with high bits that must not count).
const BOOLS: &[u32] = &[0, 1, 0x100, 0xff];
/// Mostly true byte answers (0x100: a high byte that is false), so the travel seeds more often find
/// the path done and set its goal.
const DONE: &[u32] = &[1, 1, 0xff, 0x100];
/// The block tag, twice as likely as each other word a block read may give.
const TAG: u32 = 0x424c_4f4b;
/// The actions a procedure may give: every arm of `Update`'s switch, the finish and past the end.
const ACTION_WORDS: &[u32] = &[
    0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xa, 0xc, 0xd, 0xd, 0xd, 0xe, 0xf, 0x11, 0x11, 0x1a, 0x1b,
    0xd, 0xd, 0xd, 0x1c, 0x1e, 0x21, 0x22, 0x26, 0x27, 0x29, 0x2a, 0x2c, 0x2f, 0x31, 0x31, 0x32,
    0x33, 0x34, 0x36, 0x36, 0x36, 0x36, 0, 0, 0, 0x36, 0x36, 0x36, 0x36,
];

/// What a double does besides answering.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Answers only.
    Plain,
    /// A function typed now (the family's, or the CRT's): its answers are still drawn (so the rest
    /// of the world stays as it was; the cast's choose the classes, see [`World::classes`]), but it
    /// runs as itself (the reach tests double some of the family's, see [`REACH_DOUBLES`]).
    Typed,
    /// `thiscall(save_load, address, size)`: moves the position (+0x14) on by the size.
    Write,
    /// `thiscall(object, address, size)`: writes its answer into the bytes (up to 4) and, on the
    /// save/load game (`ReadMoves`), moves the position on by the size; answers the next word.
    Read,
    ReadMoves,
    /// `thiscall(list, slot)`: empties the list (both its words), so the loop ends.
    Remove,
    /// Moves the save/load game's position on by the world's extra (what a list writes or reads).
    Moves,
}

/// The callees that stand in, with the words each may answer and what else it does.
const DOUBLES: &[(u32, &[u32], Kind)] = &[
    (0x0090_7380, FLOATS, Kind::Typed), // LowProcess::GetActorFloatValue
    (0x0090_72d0, &[0, 7, 0xffff_fff0, 0x7fff_ffff], Kind::Typed), // LowProcess::GetActorValue
    (0x0093_7730, FLOATS, Kind::Plain), // ModifierList::GetModifier
    (0x0093_7480, UNREAD, Kind::Plain), // ModifierList::AdjustModifier
    (0x0093_7b50, UNREAD, Kind::Plain), // ModifierList::SaveGame_ov2
    (0x0093_7160, UNREAD, Kind::Plain), // the modifier list's copy
    (0x0093_7030, UNREAD, Kind::Plain), // its destructor
    (0x0091_0450, UNREAD, Kind::Typed), // LowProcess::SaveGame_ov2
    (0x0086_5e50, UNREAD, Kind::Plain), // the save buffer's writer
    (0x0090_6fe0, UNREAD, Kind::Typed), // LowProcess's destructor
    (0x0090_a1a0, BOOLS, Kind::Plain),  // LowProcess::CheckforNewPackage
    (0x0090_c360, UNREAD, Kind::Typed), // LowProcess::Update_ov2
    (0x0040_1030, UNREAD, Kind::Plain), // the free
    (0x0066_eea0, FLOATS, Kind::Plain), // ActorValue::CheckClampDamageModifier
    (0x00ec_43fb, &[0, TARGET, ACTOR, TARGET], Kind::Typed), // __RTDynamicCast
    (0x0088_1680, UNREAD, Kind::Typed), // Actor::EndInterruptPackage
    (0x0090_f8b0, &[0, 6, 0xfff0, 0xffff], Kind::Typed), // LowProcess::GetSaveSize
    (0x0090_fa70, UNREAD, Kind::Typed), // LowProcess::SaveGame
    (0x0090_fd80, UNREAD, Kind::Typed), // LowProcess::LoadGame
    (0x0091_0310, UNREAD, Kind::Typed), // LowProcess::Revert
    (0x0091_0630, UNREAD, Kind::Typed), // LowProcess::LoadGame_ov2
    (0x0091_0a60, UNREAD, Kind::Typed), // LowProcess::Revert_ov2
    (0x0093_7ab0, &[0, 3, 0xfffe], Kind::Plain), // ModifierList::GetSaveSize
    (0x0093_78d0, UNREAD, Kind::Moves), // ModifierList::SaveGame
    (0x0093_79c0, UNREAD, Kind::Moves), // ModifierList::LoadGame
    (0x0093_7c60, UNREAD, Kind::Plain), // ModifierList::LoadGame_ov2
    (0x0093_7b30, UNREAD, Kind::Plain), // the revert forwarder
    (0x0093_7d50, UNREAD, Kind::Plain), // the buffer revert
    (0x0086_4980, &[0, 1, 0xe, 0x7f80_0001], Kind::Read), // the load buffer's reader
    (0x0085_79b0, UNREAD, Kind::Write), // the save/load game's writer
    (
        0x0085_79e0,
        &[TAG, TAG, 0, 6, 0x0e, 0x12, 0x10, 0xfff0],
        Kind::ReadMoves,
    ), // its reader
    (0x0048_39c0, &[FORM, PACKAGE], Kind::Plain), // the form for an id
    (0x005b_5e40, UNREAD, Kind::Plain), // the SAVELOAD warnings
    (0x008a_8f60, UNREAD, Kind::Typed), // the actor's package re-evaluation
    (0x0090_a070, UNREAD, Kind::Typed), // LowProcess::ResetTarget
    (0x008b_3bb0, DONE, Kind::Typed),   // Actor::IsPathingComplete
    (0x008b_3bf0, BOOLS, Kind::Typed),  // Actor::IsWaitingOnPath
    (0x0067_8670, FLOATS, Kind::Plain), // TESPackage::GetPackageRadiusActorToLocation
    (0x0067_5a50, &[0, FORM], Kind::Plain), // TESPackage::GetLocationWorld
    (0x0067_5c20, &[0, FORM], Kind::Plain), // TESPackage::GetLocationCell
    (0x0067_5de0, &[0, FORM], Kind::Plain), // TESPackage::GetLocationCoord
    (0x009d_ba50, UNREAD, Kind::Typed), // ActorMover::SetGoal
    (0x0046_f280, UNREAD, Kind::Plain), // TESDataHandler::EnumReferencesCloseToPoint
    (0x0067_2dd0, &[0, FORM], Kind::Plain), // the package's use object
    (0x0096_2720, BOOLS, Kind::Plain),  // the player's follower test
    (0x0096_2620, &[0, 2, 9], Kind::Plain), // the player's follower count
    (0x0067_4f30, UNREAD, Kind::Plain), // the package's done flag
    (0x0057_23b0, FLOATS, Kind::Plain), // TESObjectREFR::GetDistanceFromReference
    (0x005a_c750, UNREAD, Kind::Plain), // Script::SetActionFlag
    (0x007b_3fa0, UNREAD, Kind::Plain), // the object's delete
    (0x0090_5330, UNREAD, Kind::Remove), // the list's remove
    (0x0055_d520, &[0x1234, FORM], Kind::Plain), // the actor's name
    (0x00ec_623a, UNREAD, Kind::Typed), // sprintf
    (0x0070_3180, &[0, ACTOR, ACTOR], Kind::Plain), // Interface::GetTargetREFR
    (0x0070_3c00, UNREAD, Kind::Plain), // the console print
];

/// The family's functions `LowProcess::ProcessPursue` (slot 0x29c's body, `0090dc60`, which the
/// second stream may give a process) calls by address, with the words each may answer (drawn from
/// the second stream): doubles in the reach tests only ([`REACH_DOUBLES`]), they run as themselves
/// in the Diffs.
const DOUBLES_2: &[(u32, &[u32])] = &[
    (0x008a_61b0, BOOLS),  // Actor::IsAlarmed
    (0x008a_6730, UNREAD), // Actor::RemoveFleeTarget
];
/// The actor's slot the pursue asks (a stand-in on every object, from the second stream).
const SLOTS_2: &[u32] = &[0x304];

/// The family's functions outside this module the reach tests double, where no family is on, each
/// counting its calls and answering its drawn words (`Actor::IsWaitingOnPath` is doubled there too,
/// reading the mover); in the Diffs they run as themselves.
const REACH_DOUBLES: &[u32] = &[
    0x0088_1680,
    0x008a_8f60,
    0x009d_ba50,
    0x008b_3bb0,
    0x008a_61b0,
    0x008a_6730,
];

/// `MemoryManager::Allocate` (`00aa13e0`, the CRT family's) runs as itself in the Diffs, so the
/// allocator it asks (named through the global `011f6080`, its slot 4 the allocate) answers null
/// instead, as the stand-in at `00aa13e0` once did.
const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
const NULL_ALLOCATE: u32 = 0x00ff_3000;

fn null_allocator(e: &mut Engine) {
    e.map(ALLOCATOR_REFERENCE & !0xfff, 0x1000);
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(ALLOCATOR_REFERENCE, block);
    e.mem.set_u32(block, block + 4);
    e.mem.set_u32(block + 4, block + 8);
    e.mem.set_u32(block + 0xc, NULL_ALLOCATE);
    e.register_double(NULL_ALLOCATE, |_, _| ret(0));
}

/// The actor's and the target's movers (an actor's word +0x190), and a mover's state and its
/// waiting-for-a-path byte.
const MOVERS: [u32; 2] = [BUFFER + 0x1_f000, BUFFER + 0x1_f080];
const ACTOR_MOVER: u32 = 0x190;
const MOVER_STATE: u32 = 0x6c;
const MOVER_WAITING: u32 = 0x74;
/// `PathingRequest`'s constructor, and its destination's flags byte (the location at +0x34, its
/// flags at +0x26).
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_DESTINATION_FLAGS: u32 = 0x34 + 0x26;
/// The callees outside the family under its functions that run as themselves in the Diffs, with
/// the word each answers (none drawn, so every stream stays). Under `ActorMover::SetGoal` a request
/// built from the actor keeps its words, and one started gets no copy, no message queue and a path
/// queued; the actor has no followers and the flee package's remove keeps its targets.
const UNDER_MEMBERS: &[(u32, u32)] = &[
    (0x006e_2620, 0), // PathingRequest's destructor
    (0x006d_cee0, 0), // PathingLocation at a point
    (0x006e_29f0, 0), // PathingRequest from the actor
    (0x006d_1bc0, 0), // its destination's set
    (0x006e_25d0, 0), // its default target radius
    (0x006d_61e0, 0), // its avoid nodes
    (0x006d_dbe0, 0), // PathingLocation's triangle clear
    (0x006e_2b20, 0), // the request's lock data from the actor
    (0x0090_57d0, 0), // the message queue's pointer set
    (0x0047_d0b0, 0), // the path manager
    (0x006e_b9d0, 1), // BuildPath: queued
    (0x0042_2700, 0), // the followers extra (`Actor`'s package re-evaluation's)
    (0x009f_1350, 0), // the flee package's target remove (`Actor::RemoveFleeTarget`'s)
];

/// The callees the translations call and the typed code does in place (one load, store or test
/// each), or leaves out (a pure call whose answer the exe never reads).
const IN_PLACE: &[u32] = &[
    0x0068_0020, // the package target's reference and its kind (ResetTarget)
    0x0051_9b00,
    0x0040_6d70, // the actor value's flag
    0x0042_8110, // the buffer's change flags
    0x0042_80f0, // their test
    0x0042_ce30, // the buffer's revert flags
    0x0086_7da0, // Calendar::GetHour
    0x0052_6ac0, // a global's value
    0x0040_3e20, // a float setting's value
    0x0040_8d60, // a byte setting's value
    0x0043_d4d0, // an integer setting's value
    0x0086_2110, // the save game blocks test
    0x0082_5c00, // the position
    0x004f_d3c0, // the record being loaded
    0x008d_f040, // the version
    0x0096_11e0, // the package's type
    0x008a_6290, // its waiting flag
    0x0055_b980, // its location
    0x0041_ca90, // its procedure
    0x0067_0f40, // its flags
    0x0067_0f60,
    0x0067_0f90,
    0x0067_4d40,
    0x0067_8ca0, // the location's kind
    0x0043_0830, // the reference's point
    0x0041_d8a0, // the package's data
    0x0072_6070, // the leaves
    0x0082_56d0,
    0x0068_15c0,
    0x008d_8520,
    0x0045_cd60,
    0x007a_f430,
    0x0044_0d80,
    0x0044_0da0,
    0x0067_1d10,
    0x0044_ddc0,
    0x008d_6f30, // the parent cell
    0x0046_4f30, // the procedure's name
    0x005d_43c0, // the extra data list
    0x0093_1850, // the process type
    0x0042_5fd0, // the interior test
    0x0048_3710, // the empty body
    0x008d_8060, // the process flags' getters and setters
    0x008d_8080,
    0x008d_7ee0,
    0x008d_8000,
    0x008d_8020,
    0x006d_2c00, // the mover's, under `ActorMover::SetGoal`
    0x006a_9520,
    0x0048_d150,
    0x006a_9540,
    0x006a_9560,
    0x0050_5c00,
    0x0050_7e10,
    0x0051_b860,
    0x009b_0bd0,
    0x006d_3b00,
    0x006d_3ae0,
    0x006e_2b50,
    0x006e_2b70,
    0x006e_2b90,
    0x008d_f1c0,
    0x006c_a830,
    0x005a_4320,
    0x008b_6800,
    0x0076_b610,
    0x006b_05d0,
    0x006e_2330,
    0x005c_3420,
    0x0098_4230,
    0x0042_ce10,
    0x0045_0ff0,
    0x0050_d4a0,
    0x0041_81e0,
    0x0055_9450, // the request's `NiPointer` (`ActorMover`'s, under the actor's pathing calls)
];

/// The globals the code reads.
const AV_INFOS: u32 = 0x011d_61c8;
const CALENDAR: u32 = 0x011d_e7b8;
const DEFAULT_HOUR: u32 = 0x0101_8f7c;
const DEFAULT_DAY: u32 = 0x0101_8f8c;
const ROUNDS_SETTING: u32 = 0x011c_d6d0;
const INTERIOR_REACH: u32 = 0x011c_dbb0;
const REACH: u32 = 0x011c_d830;
const FOLLOWER_LIMIT: u32 = 0x011c_dad4;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const TARGET_FORM: u32 = 0x011c_a248;
const PLAYER: u32 = 0x011d_ea3c;
const PROCEDURE_NAMES: u32 = 0x0119_bcb0;
const ACTION_TABLE: u32 = 0x011a_3ff0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const TWO_DOUBLE: u32 = 0x0101_1590;
const ONE_HOUR_FACTOR: u32 = 0x0101_db80;
const CLOSE_RADIUS: u32 = 0x0103_0020;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_LOG_BYTE: u32 = 0x011d_e4ec;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;

/// The RTTI types of the casts: the combat target's from `TESObjectREFR`, the step's actor's from
/// `MobileObject`, each to `Actor`.
const TYPE_REFERENCE: u32 = 0x0118_41cc;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
const TYPE_ACTOR: u32 = 0x0118_46d4;
/// The objects a cast may be given: the actor, the target and the form.
const CAST_OBJECTS: &[usize] = &[1, 2, 7];

/// The procedure texts' formats. The exe's print the actor's and the procedure's names (`%s`),
/// which are seeded words here, not texts: these keep the words around them and convert nothing.
const FORMATS: &[(u32, &[u8])] = &[
    (0x0108_8f00, b" is done with \0"),
    (0x0108_8f14, b" is eating with \0"),
    (0x0108_8f2c, b" is sleeping with \0"),
];
/// `__flsindex`'s page, with the TLS index and `__ptlocinfo` on the next: `_getptd`'s and
/// `_LocaleUpdate`'s globals.
const CRT_GLOBALS: u32 = 0x011c_1000;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
/// `__lookuptable`'s page (classes at `010f3080`, states at `010f30a0`), zeros: every character
/// is class 0, which keeps the normal state, as the LIBCMT table does for every character the
/// formats hold.
const LOOKUP_TABLE: u32 = 0x010f_3000;

/// The seeds: a few for the functions with no branch, many for the rest, the most for `Update`.
static FEW: [u32; 8] = seeds();
static MANY: [u32; 64] = seeds();
static MOST: [u32; 192] = seeds();
static ALL: [u32; 768] = seeds();

const fn seeds<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = i as u32 + 1;
        i += 1;
    }
    out
}

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        edx: 0,
        st0: f64::from(f32::from_bits(word)),
    }
}

/// A double's block.
fn block(k: usize) -> u32 {
    CONTROL + 0x40 * k as u32
}

/// The index of the double at `addr`: the first list's, then the second's.
fn double(addr: u32) -> usize {
    match DOUBLES.iter().position(|(a, _, _)| *a == addr) {
        Some(k) => k,
        None => {
            let k = DOUBLES_2
                .iter()
                .position(|(a, _)| *a == addr)
                .expect("a double");
            DOUBLES.len() + k
        }
    }
}

/// How many times the double at `addr` was called.
fn calls(e: &Engine, addr: u32) -> u32 {
    e.mem.u32(block(double(addr)))
}

fn slot_calls(e: &Engine, slot: u32) -> u32 {
    e.mem.u32(SLOT_COUNTS + slot)
}

/// The world of one seed, made the same on both engines.
struct World {
    objects: [u32; COUNT],
    rng: u64,
    /// The second stream.
    rng2: u64,
}

impl World {
    fn new(e: &mut Engine, seed: u32) -> World {
        let mut w = World {
            objects: [0; COUNT],
            rng: (u64::from(seed) ^ 0x9e37_79b9_7f4a_7c15).wrapping_mul(0xbf58_476d_1ce4_e5b9) | 1,
            rng2: (u64::from(seed) ^ 0x2545_f491_4f6c_dd1d).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
        };
        e.map(0, 0x1000);
        // A package target's reference that is a float word or 0xffff (`ResetTarget` reads its flags):
        // zeros.
        e.map(0x3f80_0000, 0x1000);
        e.map(0x0001_0000, 0x1000);
        e.map(0x7f80_0000, 0x1000);
        e.map(CONTROL, 0x4000);
        e.map(BUFFER, 0x2_0000);
        // With the temporary modifiers: a middle-low block of exactly 0xffff bytes (6 more), one past.
        let extra = w.pick(&[0, 0, 4, 0xfff9, 0xfffa, 0x1_0000]);
        e.mem.set_u32(EXTRA, extra);
        for &slot in SLOTS {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                let vt = e.mem.u32(a[0]);
                ret(e.mem.u32(vt + ANSWERS + slot))
            });
        }
        for &(slot, answer) in QUIET_SLOTS {
            e.register_double(VT_FN + slot, move |e, _| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                ret(answer)
            });
        }
        for (k, (addr, answers, kind)) in DOUBLES.iter().enumerate() {
            let block = block(k);
            for i in 0..8 {
                let answer = w.pick(answers);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            let kind = *kind;
            if matches!(kind, Kind::Typed) {
                continue;
            }
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                e.mem.set_u32(block + 0x2c, a.get(3).copied().unwrap_or(0));
                let answer = e.mem.u32(block + 4 + 4 * (n % 8));
                let next = e.mem.u32(block + 4 + 4 * ((n + 1) % 8));
                let (bytes, moves) = match kind {
                    Kind::Plain | Kind::Typed | Kind::Remove | Kind::Moves => (0, 0),
                    Kind::Write => (0, a[2]),
                    Kind::Read => (a[2].min(4), 0),
                    Kind::ReadMoves => (a[2].min(4), a[2]),
                };
                for i in 0..bytes {
                    e.mem.set_u8(a[1] + i, (answer >> (8 * i)) as u8);
                }
                if moves != 0 {
                    let position = a[0] + 0x14;
                    let moved = e.mem.u32(position).wrapping_add(moves);
                    e.mem.set_u32(position, moved);
                }
                if kind == Kind::Moves {
                    let position = e.mem.u32(SAVE_LOAD_GAME) + 0x14;
                    let moved = e.mem.u32(position).wrapping_add(e.mem.u32(EXTRA));
                    e.mem.set_u32(position, moved);
                }
                if kind == Kind::Remove {
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                }
                match kind {
                    Kind::Read | Kind::ReadMoves => ret(next),
                    _ => ret(answer),
                }
            });
        }
        for i in 0..COUNT {
            w.objects[i] = e.mem.alloc(0x400);
        }
        // The doubles' answers name the objects: resolve them now they exist.
        for k in 0..DOUBLES.len() {
            for i in 0..8 {
                let at = block(k) + 4 + 4 * i;
                let word = w.resolve(e.mem.u32(at));
                e.mem.set_u32(at, word);
            }
        }
        // Every object but the record and the location has a vtable, and so has the null object (the
        // word at 0), so a call through a null pointer the exe would make answers on both sides.
        for i in 0..=COUNT {
            let o = if i < COUNT { w.objects[i] } else { 0 };
            if i < COUNT {
                for offset in (0..0x400).step_by(4) {
                    let word = w.word();
                    e.mem.set_u32(o + offset, word);
                }
            }
            if (WITH_VTABLE..COUNT).contains(&i) {
                continue;
            }
            let vt = e.mem.alloc(2 * ANSWERS);
            e.mem.set_u32(o, vt);
            for &(slot, _) in QUIET_SLOTS {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
            for &slot in SLOTS {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answers: &[u32] = match slot {
                    0x24 | 0x13c | 0x140 | 0x1bc | 0x5a4 => BOOLS,
                    // Mostly an actor, so `Update` goes on.
                    0x100 => &[0, 1, 1, 0xff],
                    0x22c => &[0, PACKAGE, PACKAGE, PACKAGE_B],
                    0x23c | 0x280 => &[0xffff_ffff, 0, 1, 2, 3],
                    0x130 => &[0x0101_1584, 0x1234],
                    0x16c | 0x514 => &[0, FORM, TARGET],
                    0x1f4 => &[0, 1, FORM],
                    _ => WORDS,
                };
                let answer = w.pick(answers);
                e.mem.set_u32(vt + ANSWERS + slot, w.resolve(answer));
            }
            for &(slot, body) in REAL_SLOTS {
                if w.flag() {
                    // Slot 0x280: `HighProcess`' body (`0091ec20`, its run-once slots 0x20c and 0x21c
                    // quiet) for every other object, `BaseProcess`' for the rest.
                    let body = if slot == 0x280 && (vt >> 4) & 1 == 1 {
                        0x0091_ec20
                    } else {
                        body
                    };
                    e.mem.set_u32(vt + slot, body);
                }
            }
        }
        w.classes(e);
        w.seed_fields(e);
        w.seed_globals(e);
        w.seed_part_2(e);
        World::crt(e);
        w.movers(e);
        for &(addr, answer) in UNDER_MEMBERS {
            e.register_double(addr, move |_, _| ret(answer));
        }
        null_allocator(e);
        // A request has the null object's vtable (its slots 0xc and 0x10 stand-ins) and its
        // destination's flag 2, so `ActorMover::StartPathing` (the family's) goes to the path
        // finding without its shortcut.
        e.register_double(REQUEST_CONSTRUCT, |e, a| {
            let vtable = e.mem.u32(0);
            e.mem.set_u32(a[0], vtable);
            e.mem.set_u8(a[0] + REQUEST_DESTINATION_FLAGS, 2);
            ret(0)
        });
        w
    }

    /// The actor's and the target's movers (+0x190), which `Actor::IsWaitingOnPath`,
    /// `Actor::IsPathingComplete` and `Actor::SetPathfindingGoal_ov2` (the family's) read: waiting
    /// for a path by the low byte of the waiting test's first two drawn answers, done (state 6) or
    /// pathing (state 4) by the low byte of the complete test's, no path. The movers have the null
    /// object's vtable and no actor. Nothing is drawn, so the streams stay.
    fn movers(&self, e: &mut Engine) {
        let waiting = block(double(0x008b_3bf0)) + 4;
        let done = block(double(0x008b_3bb0)) + 4;
        let null_vtable = e.mem.u32(0);
        for (n, mover) in MOVERS.into_iter().enumerate() {
            let at = 4 * n as u32;
            let state = if e.mem.u8(done + at) != 0 { 6 } else { 4 };
            e.mem.set_u32(mover, null_vtable);
            e.mem.set_u32(mover + MOVER_STATE, state);
            e.mem.set_u8(mover + MOVER_WAITING, e.mem.u8(waiting + at));
            e.mem.set_u32(self.objects[1 + n] + ACTOR_MOVER, mover);
        }
    }

    /// The classes of the objects a cast may be given: object `i`'s answers the cast's drawn word
    /// `i` (an object, or 0), finding `Actor` at the offset that gives it, or nothing.
    fn classes(&self, e: &mut Engine) {
        Rtti::name_types(e, &[TYPE_REFERENCE, TYPE_MOBILE_OBJECT, TYPE_ACTOR]);
        let mut rtti = Rtti::new(e, RECORDS, 0x1000);
        let answers = block(double(0x00ec_43fb)) + 4;
        for &i in CAST_OBJECTS {
            let object = self.objects[i];
            let answer = e.mem.u32(answers + 4 * i as u32);
            let finds = if answer == 0 {
                vec![]
            } else {
                vec![(TYPE_ACTOR, answer.wrapping_sub(object))]
            };
            let locator = rtti.class(e, &finds, &[TYPE_REFERENCE, TYPE_MOBILE_OBJECT]);
            let vt = e.mem.u32(object);
            Rtti::give(e, vt, locator);
        }
    }

    /// What `sprintf` reads: the formats, the format table and the thread's block, which the FLS
    /// getter (`TlsGetValue`'s answer) hands out (`GetLastError` and `SetLastError` keep no error).
    /// The block's locale info is the global one (no lead bytes) and its multibyte info is null
    /// like the global one, so `_LocaleUpdate` brings neither up to date.
    fn crt(e: &mut Engine) {
        for page in [
            0x0108_8000,
            LOOKUP_TABLE,
            CRT_GLOBALS,
            CRT_GLOBALS + 0x1000,
            THREAD,
        ] {
            e.map(page, 0x1000);
        }
        for (at, text) in FORMATS {
            e.mem.write(*at, text);
        }
        e.mem.set_u32(LOCALE_INFO + 0xc8, LOCALE_INFO + 0x100);
        e.mem.set_u32(THREAD + 0x6c, LOCALE_INFO);
        e.mem.set_u32(GLOBAL_LOCALE_INFO, LOCALE_INFO);
        e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
        e.register_double(FLS_GETTER, |_, _| ret(THREAD));
        e.register(0x00fd_f094, |_, _| ret(0));
        e.register(0x00fd_f1dc, |_, _| ret(0));
    }

    /// The second stream (drawn after the first, so the first part's world stays as it was): the
    /// pursue's doubles, the actors' slot 0x304, and the pursue (`0090dc60`) in the process classes'
    /// slot 0x29c of some processes, so `Update`'s pursue takes its typed branch.
    fn seed_part_2(&mut self, e: &mut Engine) {
        for (k, (_, answers)) in DOUBLES_2.iter().enumerate() {
            let block = block(DOUBLES.len() + k);
            for i in 0..8 {
                let answer = self.pick2(answers);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
        }
        for &slot in SLOTS_2 {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                let vt = e.mem.u32(a[0]);
                ret(e.mem.u32(vt + ANSWERS + slot))
            });
        }
        for i in 0..=COUNT {
            if (WITH_VTABLE..COUNT).contains(&i) {
                continue;
            }
            let o = if i < COUNT { self.objects[i] } else { 0 };
            let vt = e.mem.u32(o);
            for &slot in SLOTS_2 {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answer = self.pick2(BOOLS);
                e.mem.set_u32(vt + ANSWERS + slot, answer);
            }
        }
        for o in [self.objects[0], self.objects[6]] {
            if self.next2() % 3 == 0 {
                let vt = e.mem.u32(o);
                e.mem.set_u32(vt + 0x29c, 0x0090_dc60);
            }
        }
    }

    fn next2(&mut self) -> u64 {
        self.rng2 ^= self.rng2 << 13;
        self.rng2 ^= self.rng2 >> 7;
        self.rng2 ^= self.rng2 << 17;
        self.rng2
    }

    fn pick2(&mut self, from: &[u32]) -> u32 {
        from[(self.next2() % from.len() as u64) as usize]
    }

    /// The fields that choose the branches.
    fn seed_fields(&mut self, e: &mut Engine) {
        // The processes: the embedded package and its procedure index, the level, the flags byte,
        // the target, the made objects, the created object and the last package hour.
        for o in [self.objects[0], self.objects[6]] {
            let package = self.one_of(&[0, PACKAGE, PACKAGE, PACKAGE_B]);
            e.mem.set_u32(o + 4, package);
            let index = self.pick(&[0xffff_ffff, 0, 1, 2, 3]);
            e.mem.set_u32(o + 0x10, index);
            let level = self.pick(&[0, 1, 2, 2, 2, 2, 3]);
            e.mem.set_u32(o + 0x28, level);
            let flags = self.pick(&[0, 0x80, 0x20, 0xa4, 0xff]);
            e.mem.set_u8(o + 0x30, flags as u8);
            let target = self.one_of(&[0, TARGET, TARGET, ACTOR, FORM]);
            e.mem.set_u32(o + 0x40, target);
            let head = self.one_of(&[0, 0, FORM, 1]);
            e.mem.set_u32(o + 0x5c, head);
            let next = self.pick(&[0, 0, 1]);
            e.mem.set_u32(o + 0x60, next);
            let created = self.one_of(&[0, FORM]);
            e.mem.set_u32(o + 0x64, created);
            let hour = self.pick(&[0, 12, 20, 0xffff_ffff, 0x8000_0000]);
            e.mem.set_u32(o + 0xb4, hour);
        }
        // The actors: form flags, form, point, parent cell, process.
        for o in [self.objects[1], self.objects[2]] {
            let flags = self.pick(&[0, 0, 0x20, 0x800, 0x400]);
            e.mem.set_u32(o + 8, flags);
            let form = self.pick(&[0, 0x1234, 0x1234]);
            e.mem.set_u32(o + 0x20, form);
            for i in 0..3 {
                let at = self.pick(FLOATS);
                e.mem.set_u32(o + 0x24 + 4 * i, at);
            }
            let cell = self.one_of(&[0, LOCATION, LOCATION]);
            e.mem.set_u32(o + 0x40, cell);
            let process = self.one_of(&[PROCESS, OTHER, OTHER]);
            e.mem.set_u32(o + 0x68, process);
        }
        // The packages: type, flags, procedure, location, data and the data's word.
        for o in [self.objects[3], self.objects[4]] {
            let kind = self.pick(&[0xffff_ffff, 0, 0, 1, 2, 0x1a, 0x1a]);
            e.mem.set_u32(o + 0x18, kind);
            let mut flags = 0;
            for bit in [0x20, 0x100, 0x400, 0x800, 0x1_0000] {
                if self.next() % 3 == 0 {
                    flags |= bit;
                }
            }
            e.mem.set_u32(o + 0x1c, flags);
            let procedure = self.pick(&[0, 1, 1, 5, 0x1c, 0xff, 0x0f]);
            e.mem.set_u8(o + 0x20, procedure as u8);
            let location = self.one_of(&[0, LOCATION, LOCATION]);
            e.mem.set_u32(o + 0x2c, location);
            let data = self.one_of(&[0, RECORD]);
            e.mem.set_u32(o + 0x30, data);
            let word = self.pick(&[0, 1]);
            e.mem.set_u32(o + 0x3c, word);
        }
        // The location: its kind byte and reference; also a cell (its interior byte).
        let l = self.objects[9];
        let kind = self.pick(&[0, 3, 3, 1]);
        e.mem.set_u8(l, kind as u8);
        let reference = self.one_of(&[0, TARGET]);
        e.mem.set_u32(l + 8, reference);
        let interior = self.pick(&[0, 1]);
        e.mem.set_u8(l + 0x24, interior as u8);
        // The save/load object: its position, version and the records being loaded and saved.
        let save_load = self.objects[5];
        let position = BUFFER + self.pick(&[0, 2, 0x10]);
        e.mem.set_u32(save_load + 0x14, position);
        let version = self.pick(&[0, 6, 0x1f, 0x20, 0x59, 0x5a]);
        e.mem.set_u8(save_load + 0x80, version as u8);
        let loading = self.one_of(&[0, RECORD]);
        e.mem.set_u32(save_load + 0x84, loading);
        let saving = self.one_of(&[0, RECORD]);
        e.mem.set_u32(save_load + 0x88, saving);
        // The record (id, word at +5, version byte), also a buffer (change flags at +0x17, revert
        // flags at +0x2c) and a package's data (the reach at +8); the form is a global (its value
        // at +0x24).
        let f = self.objects[8];
        let id = self.pick(&[0, 1, 0x0010_0000, 0xff00_0001]);
        e.mem.set_u32(f, id);
        let changes = self.pick(&[0, 0x0010_0000, 0xffff_ffff]);
        e.mem.set_u32(f + 0x17, changes);
        let reverts = self.pick(&[0, 0x0010_0000, 0xffff_ffff]);
        e.mem.set_u32(f + 0x2c, reverts);
        let value = self.pick(FLOATS);
        e.mem.set_u32(self.objects[7] + 0x24, value);
        let data_word = self.pick(&[0, 100, 0xffff_fffb]);
        e.mem.set_u32(f + 8, data_word);
    }

    fn seed_globals(&mut self, e: &mut Engine) {
        for page in [
            0x011d_6000,
            0x011d_7000,
            0x011d_e000,
            0x0101_8000,
            0x011c_d000,
            0x011c_3000,
            0x011c_a000,
            0x0119_b000,
            0x011a_3000,
            0x011a_4000,
            0x0101_2000,
            0x0101_1000,
            0x0101_d000,
            0x0103_0000,
            0x0103_5000,
            0x0127_0000,
        ] {
            e.map(page, 0x1000);
        }
        // The hours of a day (the exe's 24.0), which the travel's dead hours read past midnight.
        e.mem.set_f64(0x0103_56d8, 24.0);
        // The actor value infos: four infos with seeded flags, every entry one of them.
        let mut infos = [0u32; 4];
        for info in &mut infos {
            *info = e.mem.alloc(0x50);
            let flags = self.pick(&[0, 0x100, 0x200, 0x300]);
            e.mem.set_u32(*info + 0x44, flags);
        }
        for i in 0..0x3ff {
            let info = infos[(self.next() % 4) as usize];
            e.mem.set_u32(AV_INFOS - 4 + 4 * i, info);
        }
        // The calendar's hour and day globals, the default hour and the default day (days 3 and
        // 31, a signalling NaN and 2^32, which truncate to 0x8000_0000).
        let global = self.one_of(&[0, FORM]);
        e.mem.set_u32(CALENDAR + 0xc, global);
        let day = self.one_of(&[0, FORM]);
        e.mem.set_u32(CALENDAR + 8, day);
        let hour = self.pick(&[0x4140_0000, 0x41a0_0000, 0x7f80_0001]);
        e.mem.set_u32(DEFAULT_HOUR, hour);
        let day = self.pick(&[0x4040_0000, 0x41f8_0000, 0x7f80_0001, 0x4f80_0000]);
        e.mem.set_u32(DEFAULT_DAY, day);
        // The settings: the combat rounds (small and not below 0, so the rounds end), the reaches
        // and the follower limit.
        let rounds = self.pick(&[0, 0x3f00_0000, 0x3f80_0000, 0x3fc0_0000, 0x4000_0000]);
        e.mem.set_u32(ROUNDS_SETTING, rounds);
        for at in [INTERIOR_REACH, REACH] {
            let reach = self.pick(FLOATS);
            e.mem.set_u32(at, reach);
        }
        let limit = self.pick(&[0, 1, 5]);
        e.mem.set_u32(FOLLOWER_LIMIT, limit);
        let handler = self.word();
        e.mem.set_u32(DATA_HANDLER, handler);
        let form = self.pick(&[0, 0x1234]);
        e.mem.set_u32(TARGET_FORM, form);
        let player = self.one_of(&[0, ACTOR, TARGET, FORM]);
        e.mem.set_u32(PLAYER, player);
        for i in 0..0x50 {
            let name = self.word();
            e.mem.set_u32(PROCEDURE_NAMES - 4 + 4 * i, name);
        }
        // The procedure action table: a row per package type (0 to 0x1a), each a seeded action per
        // procedure index (-1 to 3).
        for kind in 0..0x1b {
            let row = ACTIONS + 0x10 + 0x20 * kind;
            e.mem.set_u32(ACTION_TABLE + 4 * kind, row);
            for index in 0..5 {
                let action = self.pick(ACTION_WORDS);
                e.mem.set_u32(row - 4 + 4 * index, action);
            }
        }
        let bits = self.pick(FLOATS);
        e.mem.set_u32(MINUS_ONE_FLOAT, bits);
        let radius = self.pick(FLOATS);
        e.mem.set_u32(CLOSE_RADIUS, radius);
        let zero = self.pick(&[0, 0, 0x8000_0000, 0x3ff0_0000]);
        e.mem.set_u32(ZERO_DOUBLE, 0);
        e.mem.set_u32(ZERO_DOUBLE + 4, zero);
        // The exe's 2.0 and 4.0 (doubles the float rule narrows exactly).
        e.mem.set_f64(TWO_DOUBLE, 2.0);
        e.mem.set_f64(ONE_HOUR_FACTOR, 4.0);
        e.mem.set_u32(SAVE_LOAD_GAME, self.resolve(SAVE_LOAD));
        let log = self.pick(&[0, 1, 0x80]);
        e.mem.set_u8(SAVE_LOG_BYTE, log as u8);
        let sse2 = self.pick(&[0, 1, 1]);
        e.mem.set_u32(SSE2_AVAILABLE, sse2);
    }

    fn next(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() % from.len() as u64) as usize]
    }

    fn flag(&mut self) -> bool {
        self.next() & 1 != 0
    }

    /// An object's word for `OBJECT + n`; any other word as it is.
    fn resolve(&self, word: u32) -> u32 {
        match word.wrapping_sub(OBJECT) {
            n if (n as usize) < COUNT => self.objects[n as usize],
            _ => word,
        }
    }

    /// A seeded word, an object's address for the words that name one.
    fn word(&mut self) -> u32 {
        let word = self.pick(WORDS);
        self.resolve(word)
    }

    /// One of these, resolved.
    fn one_of(&mut self, from: &[u32]) -> u32 {
        let word = self.pick(from);
        self.resolve(word)
    }

    fn process(&self) -> u32 {
        self.objects[0]
    }

    /// An actor value code: small, the last ones and some past them.
    fn code(&mut self) -> u32 {
        self.pick(&[0, 1, 5, 0x20, 0x4c, 0xff, 0x100, 0x3fe, 0xffff_ffff])
    }

    /// The process, an actor (or none), a code and a float or integer word.
    fn modifier_call(&mut self, float: bool) -> Vec<u32> {
        let actor = self.one_of(&[0, ACTOR, TARGET]);
        let code = self.code();
        let amount = if float {
            self.pick(FLOATS)
        } else {
            self.pick(&[0, 1, 0xffff_ffff, 0x0100_0001, 0x8000_0000])
        };
        vec![self.process(), actor, code, amount]
    }
}

/// A test in the world: the families the code reaches on, the world made from each seed, the
/// call's words from `words`, and the callees done in place ignored.
trait InWorld {
    fn in_world(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff;
}

impl InWorld for Diff {
    fn in_world(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&AI_QUERIES)
            .family(&CRT)
            .family(&MULTIBOUND)
            .ignore_calls(IN_PLACE)
            // The form for an id (`004839c0`, the forms family's) stands in on both sides, and so
            // do the pathing, extra data and forms functions under the family's (`UNDER_MEMBERS`).
            .goes_by_address(&[
                0x0070_3180,
                0x0048_39c0,
                0x0067_4d70,
                0x0067_0b90,
                0x0067_2dd0,
                0x0067_8610,
                0x0042_26e0,
                0x0042_2700,
                0x006e_2420,
                0x006e_2620,
                0x006d_cee0,
                0x006e_29f0,
                0x006d_1bc0,
                0x006e_25d0,
                0x006d_61e0,
                0x006e_2b20,
                0x0047_d0b0,
                0x0055_9a40,
                0x005f_0b50,
                0x005f_0c40,
                0x0066_b0d0,
                0x006e_bf30,
                0x0043_0830,
            ])
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| {
                let mut w = World::new(e, case.word(0));
                words(&mut w)
            })
    }
}

#[test]
fn actor_values() {
    // `GetActorFloatValue` and `GetActorValue` are in `typed_ai_process.rs`, whose world stands in
    // for what `LowProcess`'s (which they call first) calls.
    Diff::new(entry!(
        0x0092_cf10,
        middle_low_process::get_temporary_modifier(Ptr, u8) -> f64
    ))
    .in_world(&FEW, |w| {
        let code = w.code();
        vec![w.process(), code]
    })
    .run()
    .assert_same();
}

#[test]
fn modifiers() {
    Diff::new(entry!(
        0x0092_cec0,
        middle_low_process::temp_mod_actor_value_float(Ptr, u32, u32, f32)
    ))
    .in_world(&MANY, |w| w.modifier_call(true))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_ce70,
        middle_low_process::temp_mod_actor_value(Ptr, u32, u32, i32)
    ))
    .in_world(&MANY, |w| w.modifier_call(false))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_cf30,
        middle_low_process::damage_mod_actor_value_ov2(Ptr, u32, u32, f32)
    ))
    .in_world(&MOST, |w| w.modifier_call(true))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_7430,
        middle_low_process::damage_mod_actor_value(Ptr, u32, u32, i32)
    ))
    .in_world(&MOST, |w| w.modifier_call(false))
    .run()
    .assert_same();
}

#[test]
fn life_and_steps() {
    Diff::new(entry!(0x0092_ca70, middle_low_process::copy(Ptr, Ptr)))
        .in_world(&FEW, |w| {
            let other = w.objects[6];
            vec![w.process(), other]
        })
        .run()
        .assert_same();
    // The destructors are in `typed_ai_process.rs` (`LowProcess`'s destructor runs under them).
    Diff::new(entry!(
        0x0092_e400,
        middle_low_process::update_step(Ptr, u32, f32)
    ))
    .in_world(&MANY, |w| {
        let actor = w.one_of(&[0, ACTOR]);
        let step = w.pick(FLOATS);
        vec![w.process(), actor, step]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_cfd0,
        middle_low_process::checkfor_new_package(Ptr, u32, u8) -> u8
    ))
    .in_world(&MOST, |w| {
        let actor = w.one_of(&[0, ACTOR]);
        let force = w.pick(&[0, 0, 1, 0x100]);
        vec![w.process(), actor, force]
    })
    .run()
    .assert_same();
}

#[test]
fn combat() {
    Diff::new(entry!(
        0x0092_cab0,
        middle_low_process::process_combat(Ptr, u32)
    ))
    .in_world(&MOST, |w| {
        let actor = w.one_of(&[ACTOR, TARGET]);
        vec![w.process(), actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_cc90,
        middle_low_process::process_combat_one_hour(Ptr, u32, u32) -> bool
    ))
    .in_world(&MOST, |w| {
        let actor = w.one_of(&[ACTOR, TARGET]);
        vec![w.process(), actor, w.word()]
    })
    .run()
    .assert_same();
}

// The save, load and revert of the middle-low part are in `typed_ai_process.rs`, whose world stands in
// for what `LowProcess`'s and `BaseProcess`'s (which they call first) call.

/// `Update`'s words: the process and an actor (or none, or a form that is not one).
fn update_words(w: &mut World) -> Vec<u32> {
    let actor = w.one_of(&[0, ACTOR, ACTOR, ACTOR, TARGET]);
    vec![w.process(), actor]
}

/// The callees `Update` leaves out besides the ones done in place: the travel's form lookup and the
/// process's hour (the seconds they give are never read).
const UPDATE_LEFT_OUT: &[u32] = &[0x0048_39c0, 0x007d_f1f0];

/// `Calendar::GetDay`: the day global's value or the default day (days, a signalling NaN, 2^32),
/// truncated.
#[test]
fn calendar_day() {
    Diff::new(entry!(0x0086_7d60, middle_low_process::calendar_day(Ptr) -> u32))
        .in_world(&MANY, |_| vec![CALENDAR])
        .run()
        .assert_same();
}

#[test]
fn update() {
    Diff::new(entry!(0x0092_d050, middle_low_process::update(Ptr, u32)))
        .in_world(&ALL, update_words)
        // The world again, with a form lookup that keeps no count: the typed side never asks it.
        .setup(|e, case| {
            let mut w = World::new(e, case.word(0));
            let form = w.objects[7];
            e.register_double(0x0048_39c0, move |_, _| ret(form));
            update_words(&mut w)
        })
        .ignore_calls(UPDATE_LEFT_OUT)
        .run()
        .assert_same();
}

/// One function's translation run in the world of each seed, with `check` asked after each run
/// which of its branches the run took; every branch has to be taken by some seed.
fn reaches(
    addr: u32,
    seeds: &[u32],
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32], &[u32]) -> Vec<bool>,
) {
    let mut taken = vec![0u32; branches.len()];
    for &seed in seeds {
        let mut e = Engine::new_untyped_for_test();
        let mut w = World::new(&mut e, seed);
        for &addr in REACH_DOUBLES {
            let block = block(double(addr));
            e.register_double(addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
        // `Actor::IsWaitingOnPath` (the AI family's, running as itself in the Diffs) counted here,
        // where no family is on: its answer the mover's (+0x190) byte +0x74, as the exe reads it.
        let waiting = block(double(0x008b_3bf0));
        e.register_double(0x008b_3bf0, move |e, a| {
            let n = e.mem.u32(waiting);
            e.mem.set_u32(waiting, n + 1);
            let mover = e.mem.u32(a[0].wrapping_add(ACTOR_MOVER));
            ret(u32::from(e.mem.u8(mover.wrapping_add(MOVER_WAITING))))
        });
        let args = words(&mut w);
        // Before the call: the receiver's words up to +0xc0, then the save/load game's position.
        let mut before: Vec<u32> = (0..0x30).map(|i| e.mem.u32(args[0] + 4 * i)).collect();
        before.push(e.mem.u32(e.mem.u32(SAVE_LOAD_GAME) + 0x14));
        e.call(addr, &args);
        for (n, hit) in taken.iter_mut().zip(check(&e, &args, &before)) {
            *n += u32::from(hit);
        }
    }
    for (name, n) in branches.iter().zip(&taken) {
        assert!(*n > 0, "{addr:08x}: no seed reaches \"{name}\": {taken:?}");
    }
}

/// The worlds the seeds make reach the deep branches, checked on the translations (so a change to
/// the world that loses one shows here, not as a weaker comparison).
#[test]
fn the_seeds_reach_every_branch() {
    const ADJUST: u32 = 0x0093_7480;
    reaches(
        0x0092_cf30,
        &MOST,
        |w| w.modifier_call(true),
        &["skipped", "first kind", "second kind"],
        |e, _, _| {
            vec![
                calls(e, ADJUST) == 0,
                calls(e, ADJUST) > 0 && e.mem.u32(block(double(ADJUST)) + 0x2c) == 0,
                calls(e, ADJUST) > 0 && e.mem.u32(block(double(ADJUST)) + 0x2c) == 1,
            ]
        },
    );
    reaches(
        0x0092_cfd0,
        &MOST,
        |w| {
            let actor = w.one_of(&[0, ACTOR]);
            vec![w.process(), actor, 0]
        },
        &["same hour", "checked"],
        |e, _, _| vec![calls(e, 0x0090_a1a0) == 0, calls(e, 0x0090_a1a0) > 0],
    );
    reaches(
        0x0092_cab0,
        &MOST,
        |w| {
            let actor = w.one_of(&[ACTOR, TARGET]);
            vec![w.process(), actor]
        },
        &[
            "stops",
            "elsewhere",
            "rounds",
            "target's round",
            "target's process",
        ],
        |e, _, _| {
            vec![
                slot_calls(e, 0x434) > 0,
                slot_calls(e, 0x298) > 0,
                slot_calls(e, 0x438) > 0,
                slot_calls(e, 0x438) > 1,
                slot_calls(e, 0x28) > 0,
            ]
        },
    );
    reaches(
        0x0092_cc90,
        &MOST,
        |w| {
            let actor = w.one_of(&[ACTOR, TARGET]);
            vec![w.process(), actor, 0]
        },
        &["rounds", "target's process"],
        |e, _, _| vec![slot_calls(e, 0x438) > 1, slot_calls(e, 0x28) > 0],
    );
    reaches(
        0x0092_d050,
        &ALL,
        update_words,
        &[
            "not an actor",
            "new package",
            "reset (an action after it)",
            "travel: path goal",
            "travel: look around",
            "travel: facing",
            "use",
            "follow",
            "reach: done",
            "reach: distance",
            "a single slot",
            "interrupt ended",
            "finish: action flag",
            "finish: made objects",
            "finish: once a day",
            "finish: new package",
            "finish: turned away",
            "procedure text",
            "waits on its path",
        ],
        |e, args, _| {
            let actor = args[1];
            // The actor's slot 0x100 (never the exe's body here) says whether it is one.
            let is_actor = actor != 0 && e.mem.u8(e.mem.u32(actor) + ANSWERS + 0x100) != 0;
            let mut taken = vec![
                actor != 0 && !is_actor,
                slot_calls(e, 0x524) > 0,
                false,
                calls(e, 0x009d_ba50) > 0,
                calls(e, 0x0046_f280) > 0,
                slot_calls(e, 0x2c4) > 0,
                slot_calls(e, 0x7c8) > 0 && calls(e, 0x0067_2dd0) > 0,
                slot_calls(e, 0xc8) > 0,
                slot_calls(e, 0x288) > 0 && calls(e, 0x0057_23b0) > 0,
                calls(e, 0x0057_23b0) > 0,
                [0x7d0, 0x7b4, 0x808, 0x7f0, 0x2a0]
                    .iter()
                    .any(|s| slot_calls(e, *s) > 0),
                calls(e, 0x0088_1680) > 0,
                calls(e, 0x005a_c750) > 0,
                calls(e, 0x0090_5330) > 0,
                slot_calls(e, 0x28c) > 0,
                slot_calls(e, 0x24) >= 2,
                is_actor && calls(e, 0x008b_3bf0) == 0,
                calls(e, 0x0070_3c00) > 0,
                calls(e, 0x008b_3bf0) > 0 && slot_calls(e, 0x28) == 0,
            ];
            // ResetTarget ran when an action after it did.
            taken[2] = taken[3..=10].iter().any(|t| *t);
            taken
        },
    );
}
