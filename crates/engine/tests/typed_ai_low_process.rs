//! The differential test of the typed functions of the AI family's `LowProcess` module
//! (`engine_typed::ai::low_process`) against their translations, in one world built from a seed.
//!
//! The world: ten objects of 0x400 bytes (the process under test, the actor, a target, two packages,
//! another process, a form that is also a script and a door's base form, a record that is also a
//! script and patrol data, a package target that is also a cell, and a buffer), each word a seeded
//! small integer, float bit pattern or pointer to one of them. The fields the code follows are
//! seeded from the values that choose its branches: the process's embedded package and its start
//! hour, date, level, flags byte, target and timers; each actor's flags, base form, parent cell and
//! the byte at +0x18d; each package's type, flags, procedure, target, scripts and topics; the
//! package target's kind, reference and integer; the base form's type. Each object but the buffer
//! has a vtable of its own: every slot the code calls is a stand-in answering a seeded word (in EAX,
//! and as a float in ST0) and counting its calls, or, by the seed, the exe's own body (the process
//! classes' slots 0x8c, 0x90, 0x12c, 0x22c, 0x238, 0x23c, 0x244, 0x278, 0x27c, 0x280, 0x284 and
//! 0x33c), so the typed side's direct branches run. The globals the code reads (the actor value infos, the
//! procedure lists, the calendar, the frame timer, the zero point, the float -1.0 and the blocked
//! time's limit) are seeded too; the page at 0 is mapped, so a read through a null pointer reads
//! zeros on both sides.
//!
//! What stands in: every callee outside the family the code calls by address but `__RTDynamicCast`
//! (the family's own functions only in the reach tests, where no family is on). Each counts its
//! calls, keeps its last two words and answers the next of eight seeded words. What runs as itself:
//! the family's own functions, those of the families its typed calls reach (the leaves, the AI
//! queries, the CRT's `memset`, `operator new` and `__RTDynamicCast`) and the translations of the
//! callees the typed code does in place. The cast reads RTTI records: each object with a vtable is
//! of a class of its own, each type found at the offset that gives the actor or the target, or not
//! found, turning with the seed ([`World::give_records`]); the functions whose branches turn on a
//! cast run each world in all three turns ([`MOST_TURNS`]).
//! [`the_seeds_reach_every_branch`] checks, on the translations, that the seeds take each deep
//! branch.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{low_process, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::{rtti, CRT};

#[path = "rtti/records.rs"]
mod rtti_records;
use rtti_records::Rtti;

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0047_02f0, 0x0047_0470];

/// Where the stand-in slots are registered: `VT_FN + slot`.
const VT_FN: u32 = 0x00ff_4000;
/// A vtable's stand-in answers sit this far past it, at the same slot offset.
const ANSWERS: u32 = 0x1000;
/// The doubles' counts, last words and answers: double `k` at `CONTROL + 0x40 * k`.
const CONTROL: u32 = 0x0300_0000;
/// The slots' call counts: slot `s` at `SLOT_COUNTS + s`.
const SLOT_COUNTS: u32 = CONTROL + 0x2000;
/// The third word of each slot's last call (after `this` and one more): slot `s` at `SLOT_LAST + s`.
const SLOT_LAST: u32 = CONTROL + 0x4000;
/// The procedure lists' rows.
const LISTS: u32 = CONTROL + 0x3000;
/// The bucket tables the allocator gives.
const BUFFER: u32 = 0x0400_0000;
/// The objects' RTTI records.
const RECORDS: u32 = 0x0380_0000;

/// `__RTDynamicCast`, the CRT's: it runs as itself, reading the records.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The types the code casts from (`MobileObject`, `BaseProcess`, `TESForm`, then those it also
/// casts to: `TESObjectREFR`, `TESPackage`, `TESBoundObject`), each class's last bases, so a type
/// cast to that a class does not find is not found after `TESForm` either.
const CAST_SOURCES: &[u32] = &[
    0x0118_4920,
    0x0118_a6b8,
    0x0118_3028,
    0x0118_41cc,
    0x0118_46a0,
    0x0118_3108,
];
/// The types the code casts to: `Actor`, `TESNPC`, `TESCreature`, `TESObjectLIGH`, `BGSListForm`,
/// `AlarmPackage`, the four process levels, `TESObjectREFR`, `TESPackage` and `TESBoundObject`.
const CAST_TARGETS: &[u32] = &[
    0x0118_46d4,
    0x0118_3a1c,
    0x0118_3a00,
    0x0118_3938,
    0x0118_63d4,
    0x011a_39c8,
    0x0118_a6d4,
    0x0118_c64c,
    0x011a_3668,
    0x011a_364c,
    0x0118_41cc,
    0x0118_46a0,
    0x0118_3108,
];

/// The slots the code calls, each a stand-in unless the seed gives the exe's body.
const SLOTS: &[u32] = &[
    0x8c, 0x90, 0x12c, 0x13c, 0x22c, 0x238, 0x23c, 0x244, 0x278, 0x27c, 0x280, 0x284, 0x288, 0x298,
    0x2a4, 0x33c, 0x360, 0x424, 0x810, 0x814,
];
/// The exe's bodies a slot may hold instead.
const REAL_SLOTS: &[(u32, u32)] = &[
    (0x8c, 0x0090_8bf0),
    (0x90, 0x0090_8c50),
    (0x12c, 0x0091_1e80),
    (0x22c, 0x007f_a950),
    (0x238, 0x008d_03c0),
    (0x23c, 0x008d_03e0),
    (0x244, 0x0048_3710),
    (0x278, 0x0071_7e50),
    (0x27c, 0x0085_9670),
    (0x280, 0x008d_0450),
    (0x284, 0x008d_0470),
    (0x33c, 0x0090_dc10),
];

/// A word that stands for object `n` of the world (`OBJECT + n`), resolved when the world is made.
const OBJECT: u32 = 0xb0b0_0000;
const PROCESS: u32 = OBJECT;
const ACTOR: u32 = OBJECT + 1;
const TARGET: u32 = OBJECT + 2;
const PACKAGE: u32 = OBJECT + 3;
const PACKAGE_B: u32 = OBJECT + 4;
const OTHER: u32 = OBJECT + 5;
const FORM: u32 = OBJECT + 6;
const RECORD: u32 = OBJECT + 7;
const LOCATION: u32 = OBJECT + 8;
const COUNT: usize = 10;
/// The objects with a vtable (the package target starts with its kind, the buffer with data).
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

/// The callees that stand in (see [`stands_in`]), with the words each may answer.
const DOUBLES: &[(u32, &[u32])] = &[
    (0x0043_8af0, UNREAD),                    // NiTMapBase::RemoveAll
    (0x00aa_1070, &[BUFFER, BUFFER + 0x100]), // NiAlloc
    (0x00aa_10f0, UNREAD),                    // NiFree
    (0x006b_8310, UNREAD),                    // the map allocator's free
    (0x0040_1030, UNREAD),                    // the free
    (0x0093_7730, FLOATS),                    // ModifierList::GetModifier
    (0x0093_7480, UNREAD),                    // ModifierList::AdjustModifier
    (0x0066_eea0, FLOATS),                    // ActorValue::CheckClampDamageModifier
    (0x0067_5de0, &[0, FORM]),                // TESPackage::GetLocationCoord
    (0x009f_2ba0, BOOLS),                     // PatrolActorPackageData::Init
    (0x009f_2ea0, BOOLS),                     // its next reference
    (0x009f_3390, &[0, TARGET]),              // its current reference
    (0x0041_cab0, UNREAD),                    // ExtraDataList::SetPackageExtraTarget
    (0x0041_8830, &[0, FORM]),                // the script locals
    (0x005a_c1e0, UNREAD),                    // Script::Run
    (0x0088_4f80, UNREAD),                    // the actor's new package step
    (0x0091_2340, UNREAD),                    // LowProcess::ProcessPatrolStartTravelToNextRef
    (0x0057_23b0, FLOATS),                    // TESObjectREFR::GetDistanceFromReference
    (0x009d_d0a0, UNREAD),                    // ActorMover::StopMoving (`Actor::StopMoving`'s)
    (0x0067_4d70, UNREAD),                    // TESPackage::SetIsCreated
    (0x0056_8e50, &[0, FORM]),                // the teleport data
    (0x0057_85e0, BOOLS),                     // IsAnOwner
    (0x0056_9160, &[0, 1, FORM]),             // GetLock
    (0x0056_9250, UNREAD),                    // Lock
    (0x0056_92a0, UNREAD),                    // Unlock
    (0x0043_a210, UNREAD),                    // SetConnectedCellsPublic
    (0x0043_a320, &[0, FORM]),                // GetTeleportWorldSpace
    (0x0042_12b0, &[0, RECORD, RECORD]),      // ExtraDataList::GetActorPackageData
    (0x0040_8840, FLOATS),                    // std::abs
];

/// The family's functions whose doubles the first part's world had: their answers are still drawn
/// (so the rest of that world stays as it was) but they run as themselves.
const TYPED_NOW: &[u32] = &[0x0091_2340, 0x0088_4f80];

thread_local! {
    /// Set by the reach tests around their worlds' making: those worlds make every double, the
    /// family's functions' too (see [`stands_in`]); a test that also runs Diffs makes theirs with it
    /// clear.
    static REACHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the world makes its double at `addr`. A double over one of the family's functions is
/// made in the reach tests only (`REACHING`), where no family is on and it shows the branch; a Diff
/// may not double a member, so there the function runs as itself on the world the double's answers
/// were drawn for (the movers, [`MOVERS`]; the requests, [`REQUEST_CONSTRUCT`] and
/// [`UNDER_MEMBERS`]; the alarm's world, [`World::seed_alarm_list`]), its answers still drawn so the
/// streams stay.
fn stands_in(addr: u32) -> bool {
    static MEMBERS: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    let members = MEMBERS.get_or_init(|| {
        let mut members: Vec<u32> = (AI.funcs)().iter().map(|&(addr, _)| addr).collect();
        members.sort_unstable();
        members
    });
    REACHING.with(std::cell::Cell::get) || members.binary_search(&addr).is_err()
}

/// The callees the second part's functions call by address, with the words each may answer (drawn
/// from the second stream).
const DOUBLES_2: &[(u32, &[u32])] = &[
    (0x0061_b320, &[0, ITEM, ITEM]), // TESTopic::CreateDialogueItem
    (0x0083_c850, UNREAD),           // DialogueItem::RunResult
    (0x0057_ad20, UNREAD),           // TESObjectREFR::SetSayToTopic
    (0x0057_ace0, UNREAD),           // its SetSayToTopicInfo
    (0x0093_6a20, UNREAD),           // MobileObject::SayToCallBack
    (0x005a_c750, UNREAD),           // Script::SetActionFlag
    (0x0047_f520, &[0, PACKAGE, PACKAGE_B]), // the AI form's package (`Actor::GetPackage`'s)
    (0x009d_e230, UNREAD),           // the mover's (`Actor::ClearLookAtTarget`'s)
    (0x0057_5d70, &[0, FORM]),       // TESObjectREFR::GetWorldSpace
    (0x0041_ad00, UNREAD),           // the extra data list's SetPackageStartLocation
    (0x0098_0ae0, UNREAD),           // CombatController::UpdatePackageData
    (0x007b_3fa0, UNREAD),           // the acquire object's deleting destructor
    (0x0090_5330, UNREAD),           // the object list's remove (empties it)
    (0x0047_0470, UNREAD),           // the locations list's clear
    (0x0090_7260, FLOATS),           // LowProcess::GetTimeDelta
    (0x0091_25b0, FLOATS),           // the patrol's travel step
    (0x0041_fe90, &[0, FORM, RECORD]), // the reference's patrol extra
    (0x006a_7f50, FLOATS),           // its float
    (0x0040_4010, FLOATS),           // the larger float
    (0x0045_78c0, UNREAD),           // NiPoint3's difference
    (0x004a_7290, FLOATS),           // its squared length
    (0x0094_df60, BOOLS),            // the player sleeps or rests
    (DRAWN_CELL_LOADED, BOOLS),      // TES::IsCellLoaded (the cell's load state's)
    (0x006e_25d0, FLOATS),           // the patrol's travel time
    (0x0067_6280, &[0, 1, 6, 0x8000_0001]), // the package's count for the actor (bit 31: unsigned)
    (0x006e_2420, UNREAD),           // PathingRequest's constructor
    (0x006e_2620, UNREAD),           // its destructor
    (0x009d_bc90, UNREAD),           // the request's build (`Actor::BuildRequest`'s)
    (0x008e_7c50, UNREAD),           // the request's flag (in place: not doubled)
    (0x008e_7c20, UNREAD),           // its angle (in place: not doubled)
    (0x009d_ba30, UNREAD),           // the mover's goal (`Actor::SetPathfindingGoal`'s)
    (0x00ec_43fb, &[0, ACTOR, TARGET]), // __RTDynamicCast (drawn; counted in the reach tests)
    (0x0093_7160, UNREAD),           // ModifierList's copy
];
/// The object list's remove.
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
/// `PathingRequest`'s constructor, and its destination's flags byte (the location at +0x34, its
/// flags at +0x26).
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_DESTINATION_FLAGS: u32 = 0x34 + 0x26;

/// The slots the second part's functions call, stand-ins unless the seed gives the exe's body.
const SLOTS_2: &[u32] = &[
    0x14, 0xb0, 0x118, 0x140, 0x1d0, 0x1f4, 0x214, 0x230, 0x240, 0x25c, 0x418, 0x428, 0x4ec, 0x5a0,
    0x5a4, 0x5a8,
];
/// The exe's bodies a slot may hold instead (also over the first part's stand-ins 0x288 and 0x2a4).
const REAL_SLOTS_2: &[(u32, u32)] = &[
    (0x288, 0x0091_19b0),
    (0x2a4, 0x0091_36b0),
    (0x5a0, 0x0091_3630),
    (0x5a4, 0x008d_8000),
    (0x5a8, 0x008d_8020),
    (0x118, 0x008d_7de0),
    (0x4ec, 0x008d_7fe0),
    (0x240, 0x008d_0400),
    (0xb0, 0x0090_7840),
];
/// The slots of [`REAL_SLOTS_2`] whose body is the process's only: an actor's slot 0x288 is
/// `Actor`'s own (`Actor::EndInterruptPackage` calls it with no words), so there it stays a
/// stand-in (the draw still made, so the stream stays).
const PROCESS_ONLY_SLOTS: &[u32] = &[0x288];
/// The callees the exe's `BaseProcess::SetCurrentPackage` (slot 0x230's body, `008d08b0`) reaches
/// through the typed `ActorPackage::InitFromPackage` and `Clear`, with the words each may answer
/// (drawn from the third stream).
const DOUBLES_3: &[(u32, &[u32])] = &[
    (0x0067_59e0, &[0, TARGET, LOCATION]), // TESPackage::ComputeInitialTarget
    (0x008c_6ca0, &[0, RECORD]),           // the new package data for a type
    (0x0040_b460, &[1, 2]),                // the package's count up
    (0x0040_19a0, &[0, 1]),                // the count down
];
/// The slots the third part's code calls, stand-ins on every object: the data's and the package's
/// deleting destructors.
const SLOTS_3: &[u32] = &[0, 0x10];
/// The exe's bodies a slot may hold instead, from the third stream.
const REAL_SLOTS_3: &[(u32, u32)] = &[(0x230, 0x008d_08b0)];
/// The callees the fourth part's functions call by address, with the words each may answer (drawn
/// from the fourth stream).
const DOUBLES_4: &[(u32, &[u32])] = &[
    (0x0048_39c0, &[FORM]), // the form for an id (quiet: see `QUIET`; `TimeScale`)
    (0x0063_f7b0, UNREAD),  // the locations list's head remove (empties the node)
    (0x0088_1680, UNREAD),  // Actor::EndInterruptPackage
    (0x008a_6730, UNREAD),  // Actor::RemoveFleeTarget
    (0x008a_61b0, BOOLS),   // Actor::IsAlarmed
    (0x0060_6540, UNREAD),  // TESNPC::InitDefaultWorn
    (0x005f_9e00, UNREAD),  // TESCreature::InitDefaultWorn
    (0x008b_3bb0, BOOLS),   // Actor::IsPathingComplete
    (0x009f_3af0, UNREAD),  // the sandbox's start
    (0x009f_3c10, &[0, TARGET, ACTOR]), // its move to the next location (stores it at +0x10)
    (0x0057_3800, UNREAD),  // MoveRefToNewSpace
    (0x009d_bb10, UNREAD),  // the mover's (`Actor::SetPathfindingGoalToReference`'s)
    (0x0067_5a50, &[0, FORM]), // TESPackage::GetLocationWorld
    (0x0067_5c20, &[0, LOCATION]), // TESPackage::GetLocationCell
    (0x0042_11d0, UNREAD),  // ExtraDataList::SetActorPackageData
    (0x0042_12e0, UNREAD),  // its remove
    (0x006e_cd40, UNREAD),  // ActorPackage's instance data set
    (0x0041_c930, UNREAD),  // ExtraDataList::SetPackageExtra
    (0x0041_cb10, &[0, PACKAGE, PACKAGE_B]), // its package
    (0x0041_cb40, &[0, 1, 7, 0xffff_ffff]), // its procedure index
    (0x0041_cba0, BOOLS),   // its action complete flag
    (0x0041_cc00, BOOLS),   // its target activated flag
    (0x0041_cc30, BOOLS),   // its done once flag
    (0x0041_cc60, UNREAD),  // its remove
    (0x0041_cb70, &[0, TARGET]), // its target
    (0x0084_aa90, &[0, 0x1001]), // the changed forms' id lookup
    (0x0067_77b0, UNREAD),  // TESPackage::CalculateProcedureType
];
/// The fourth part's double that answers, for an id that is the address of an object with a
/// vtable, that object, and its first word for any other id, and writes nothing: the translation of
/// `ProcessFlee` still asks it (inside `GetTimeDelta`, whose answer it drops), the typed version
/// does not. The ids the world seeds name objects, so the casts of the forms a run loads answer by
/// each one's class.
const QUIET: u32 = 0x0048_39c0;
/// The fourth part's functions whose doubles the second part's world had (drawn, not registered).
const TYPED_NOW_2: &[u32] = &[0x0090_7260, 0x0091_25b0];
/// The places of the doubles the worlds had for two cell references natives, which run as
/// themselves: their answers are still drawn, so the streams stay, but nothing is registered (they
/// are not addresses). `TES::IsCellLoaded` reads the cell's load state, `HasContainer` the base
/// form's type.
const DRAWN_CELL_LOADED: u32 = 1;
const DRAWN_HAS_CONTAINER: u32 = 2;
const CELL_REFS_NOW: &[u32] = &[DRAWN_CELL_LOADED, DRAWN_HAS_CONTAINER];
/// A reference's parent cell (+0x40) and a cell's load state (+0x26): 5 is loaded, 0 is not.
const REFERENCE_CELL: u32 = 0x40;
const CELL_STATE: u32 = 0x26;
const CELL_LOADED: u8 = 5;
/// `TESObjectCONT`'s form type, and an acquire record's state (+0x18; 1 for an inventory object).
const CONTAINER_TYPE: u8 = 0x1b;
const ACQUIRE_STATE: u32 = 0x18;
const CELL_NOT_LOADED: u8 = 0;
/// The patrol travel step's (`009125b0`, typed since) callees that no earlier part's world doubled,
/// now that the step runs as itself under `ProcessPatrol`: fixed answers (none drawn, so every
/// stream stays), each counting its calls at `STEP_COUNTS + 4 * k` (the family's, the speed and the
/// move, in the reach tests only: see [`stands_in`]).
const STEP_COUNTS: u32 = CONTROL + 0x4f00;
const STEP_DOUBLES: &[(u32, u32)] = &[
    (0x0097_f2f0, 0),           // the actor's mover test: no
    (0x0067_a480, 0),           // the package's flag 0x2000: off
    (0x0067_8670, 0),           // its radius to its location
    (0x008a_0b10, 0x3f80_0000), // the actor's speed: 1.0
    (0x0045_7990, 0),           // NiPoint3::Length
    (0x006d_cd70, 0),           // a pathing location from a reference
    (0x006d_4eb0, 0x4120_0000), // the door path's length: 10.0
    (0x004f_f7e0, 0),           // the pathing location's destructor
    (0x008a_d910, 0),           // the actor's move to a reference
    (0x006d_61e0, 0),           // the pathing goal's avoid nodes (`Actor::SetPathfindingGoal`'s)
];
/// The slots the fourth part's functions call, stand-ins unless the seed gives the exe's body.
const SLOTS_4: &[u32] = &[
    0x48, 0x64, 0x100, 0x11c, 0x128, 0x1e8, 0x234, 0x2a8, 0x304, 0x4e8, 0x524,
];
/// The exe's bodies a slot may hold instead, from the fourth stream.
const REAL_SLOTS_4: &[(u32, u32)] = &[
    (0x11c, 0x008d_7e40),
    (0x4e8, 0x008d_7fc0),
    (0x128, 0x008d_6f30),
    (0x234, 0x008d_03a0),
    (0x524, 0x0091_0b30),
];

/// The actor's and the target's movers (an actor's word +0x190), and a mover's state.
const MOVERS: [u32; 2] = [BUFFER + 0xc000, BUFFER + 0xc080];
/// The null object's mover, for the functions run without an actor.
const NULL_MOVER: u32 = BUFFER + 0xc100;
const ACTOR_MOVER: u32 = 0x190;
const MOVER_STATE: u32 = 0x6c;
/// A reference's actor value owner (its vtable word).
const ACTOR_VALUE_OWNER: u32 = 0xa8;

/// The slots no part's world had a stand-in for, each answering a fixed word on every vtable (none
/// drawn, so every stream stays; a later part's world may make its own): the step's process
/// animation (0x350), the pathing goals' default last word (0x254), and those the family's
/// functions running as themselves call (see [`stands_in`]): `EndInterruptPackage`'s running
/// package (0x20c, none) and `EndMovement`'s process slot (0x294), `SayToCallBack`'s actor test
/// (0xfc, yes), a request's first slot (0xc), the mover's move flags (0x20, none), the request's
/// can't-open-doors test (0x21c, no), the actor value owner's aggression (0x30, 1) and walk and run
/// speeds (0x38 and 0x3c, 1.0), the actor's (0x458 and 0x45c, 1.0), the escorted item's target
/// object test (0xe4, no), `EndInterruptPackage`'s actor slot 0x4c and process slot 0x714, and
/// the door procedure's process test (0x1bc, no).
const QUIET_SLOTS: &[(u32, u32)] = &[
    (0x350, 0),
    (0x254, 0),
    (0x20c, 0),
    (0x294, 0),
    (0xfc, 1),
    (0xc, 0),
    (0x20, 0),
    (0x21c, 0),
    (0x30, 1),
    (0x38, 0x3f80_0000),
    (0x3c, 0x3f80_0000),
    (0x458, 0x3f80_0000),
    (0x45c, 0x3f80_0000),
    (0xe4, 0),
    (0x4c, 0),
    (0x714, 0),
    (0x1bc, 0),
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

/// The callees outside the family of its functions that run as themselves in the Diffs (see
/// [`stands_in`]) that no part's world doubled, with the word each answers (none drawn, so every
/// stream stays). Under the actor's pathing calls the requests ask nothing of the path finding: a
/// request built from the actor (`ActorMover::FillRequest`) keeps its words, and one started
/// (`ActorMover::StartPathing`) gets no copy, no message queue and a path queued. The group's move
/// (`Actor::MoveGroup`, under the actor's move to a reference) turns along 0.0 and finds no
/// followers.
const UNDER_MEMBERS: &[(u32, u32)] = &[
    (0x004b_c4a0, 0), // the conversation's stop (`MobileObject::SayToCallBack`'s)
    (0x008d_8270, 0), // the heavy armour test (`Actor::GetCurrentSpeed`'s)
    (0x006d_cee0, 0), // PathingLocation at a point
    (0x006e_29f0, 0), // PathingRequest from the actor
    (0x006d_1bc0, 0), // its destination's set
    (0x006d_dbe0, 0), // PathingLocation's triangle clear
    (0x006e_2b20, 0), // the request's lock data from the actor
    (0x0090_57d0, 0), // the message queue's pointer set
    (0x0047_d0b0, 0), // the path manager
    (0x006e_b9d0, 1), // BuildPath: queued
    (0x004e_4470, 0), // the group's angle's sine and cosine
    (0x004e_44b0, 0),
    (0x0042_2700, 0), // the followers extra
];

/// The fifth part's doubles' blocks: double `k` at `CONTROL_5 + 0x40 * k` (a page the fifth part's
/// worlds map).
const CONTROL_5: u32 = CONTROL + 0x5000;
/// The callees the fifth part's functions call by address and the world has no double for, with the
/// words each may answer (drawn from the fifth stream; registered only in the fifth part's worlds).
const DOUBLES_5: &[(u32, &[u32])] = &[
    (0x0067_6140, &[0, TARGET, ACTOR]), // TESPackage::GetLocationReference
    (0x0041_8b70, &[ACTOR, FORM]),      // the extra data list's package start location record
    (0x0067_8670, FLOATS),              // the package's radius to its location
    (0x0067_87e0, FLOATS),              // its radius to its target
    (0x0088_59e0, BOOLS),               // the actor's test of a reference
    (0x0067_9e00, BOOLS),               // MatchesPackageObjectType
    (0x0057_5590, &[0, 1, 2, 0xffff_ffff]), // the inventory's count
    (0x0057_54a0, &[0, ITEM_5, ITEM_5]), // its item at an index
    (0x004b_ddd0, BOOLS),               // the item's worn test
    (0x0044_59e0, UNREAD),              // its deleting destructor
    (0x0090_5820, UNREAD),              // the lists' add
    (0x004c_ffe0, BOOLS),               // the changes' HasObjects (`Actor::HasObjects`'s)
    (0x0088_1620, UNREAD),              // Actor::SetCurrentTarget
    (0x0088_4350, &[0, FORM]),          // Actor::GetClass
    (0x005f_6e60, BOOLS),               // TESClass::IsGuard (in place since)
    (0x0061_30e0, &[0, NODE_5, NODE_5]), // the alarm package's list (in place since)
    (0x008b_06d0, BOOLS),               // Actor::GetShouldAttackActor
    (0x0096_2720, BOOLS),               // the player's follower test
    (0x0096_2620, &[0, 1, 5, 0xffff_ffff]), // the player's follower count
    (0x0067_4f30, UNREAD),              // the package's follow flag
    (0x009d_ba50, UNREAD),              // ActorMover::SetGoal (`SetPathfindingGoal_ov2`'s)
    (0x0067_0b90, &[PACKAGE_B]),        // TESPackage::CreatePackage
    (0x0067_0fc0, UNREAD),              // SetPackType
    (0x0067_1d30, UNREAD),              // SetLocation
    (0x0067_84c0, &[0, 0x40, 0xffff_ffff]), // the escort's follow distance
    (0x0067_f1f0, UNREAD),              // the location's distance
    (0x0067_2fc0, UNREAD),              // SetTarget
    (0x0068_00b0, UNREAD),              // the package target's SetTargType
    (0x0067_a1b0, UNREAD),
    (0x0042_2480, UNREAD), // ExtraDataList::AddFollower (Actor::AddFollower's)
    (0x0067_2930, &[0, 1, 3]), // GetInitialTargetCount
    (0x0067_4e70, UNREAD), // SetNeverRun
    (0x0097_f2f0, BOOLS),  // the actor's mover's test
    (0x0041_8660, &[0, 0, FORM, RECORD]), // the extra data list's owner (GetOwner runs as itself)
    (0x0048_e8a0, &[0, 5, 0x8000_0000]), // a form's value
    (0x004c_b320, &[0, 10, 0xffff_ffff]), // the changes' gold (`Actor::GetGoldAmount`'s)
    (0x0097_0a20, &[0, OTHER]), // ProcessLists::GetActorRefInHigh
    (0x0041_81e0, &[FORM, RECORD]), // the base object (in place since)
    (0x0047_f600, BOOLS),  // the AI form's sells-buys test
    (0x0041_c8d0, &[0, 0, TARGET]), // ExtraDataList::GetReferencePointer
    (0x0042_1310, UNREAD), // ExtraDataList::AddGuard
    (0x0090_7650, UNREAD), // ComputeLastTimeProcessed (the dispatch family's)
];
/// What `TESObjectREFR::GetOwner` (run as itself) calls past the extra data list's owner, with the
/// words each may answer: drawn last from the fifth stream, their blocks after [`DOUBLES_5`]'.
const OWNER_DOUBLES_5: &[(u32, &[u32])] = &[
    (0x0042_1c30, &[0, 0, FORM]), // the extra data list's encounter zone
    (0x0054_6c20, &[0, FORM]),    // the cell's encounter zone
    (0x0045_8400, &[0, FORM]),    // the world space's encounter zone
    (0x0054_6a90, &[0, FORM]),    // the default zone
    (0x0054_6a40, &[0, FORM, RECORD]), // the cell's owner
];
/// The fifth part's typed callees of families its tests do not run (`00418b70`, the extra data
/// list's package start location, under the start location's point; `0042e800`, the faction
/// changes, under `GetFactionFightReaction`; `00418520`, the extra data list's changes, under the
/// changes' tests; and [`SHOULD_ATTACK_DOUBLES`]' outside callees).
const BY_ADDRESS_5: &[u32] = &[
    0x0041_8660,
    0x0042_1c30,
    0x0041_c8d0,
    0x0042_2480,
    0x0042_1310,
    0x0090_7650,
    0x0067_2930,
    0x0041_8b70,
    0x0042_e800,
    0x0041_8520,
    0x0041_cf00,
    0x0071_9b20,
    0x0041_8830,
];
/// The callees outside the family under `Actor::GetShouldAttackActor` (its own callees run as
/// themselves), doubled in the alarm's world with an answer drawn from the sixth stream: the player
/// crime list (`IsAngryWithPlayer`'s), the combat targets' search (`IsInCombatWithActor`'s: found
/// or not), the extra data list's script locals under the script's variables (`005673e0`, the
/// cell references family's, runs as itself; none: the follower setting is -1.0),
/// `IsTargetPerceivedAndHostile`, `HandleEntryPoint` and the faction changes (none).
const SHOULD_ATTACK_DOUBLES: &[(u32, &[u32])] = &[
    (0x0041_cf00, &[0, NODE_5]),
    (0x0071_9b20, &[0xffff_ffff, 0]),
    (0x0041_8830, &[0]),
    (0x0093_dee0, BOOLS),
    (0x005e_58f0, UNREAD),
    (0x0042_e800, &[0]),
];
/// The slots the fifth part's functions call that the world had none of, stand-ins unless the seed
/// gives the exe's body.
const SLOTS_5: &[u32] = &[
    0x24, 0x28, 0x74, 0x144, 0x148, 0x1a0, 0x20c, 0x218, 0x21c, 0x270, 0x29c, 0x2f4, 0x35c, 0x438,
    0x4b4, 0x514, 0x710, 0x7b4, 0x7c8, 0x7f8, 0x80c,
];
/// The exe's bodies the processes' slots may hold instead, from the fifth stream.
const REAL_SLOTS_5: &[(u32, u32)] = &[
    (0x298, 0x0090_9de0),
    (0x514, 0x0080_41a0),
    (0x20c, 0x00ac_bb70),
    (0x270, 0x00ac_bb70),
    (0x35c, 0x0047_c850),
    (0x80c, 0x0090_ac40),
    (0x28, 0x0090_7650),
    (0x29c, 0x0090_dc60),
    (0x710, 0x0091_30f0),
];
/// The callees the fifth part's translations call and its typed code does in place.
const IN_PLACE_5: &[u32] = &[
    0x0040_77c0, // a reference's form flag 0x4000
    0x005c_1a00, // the player's wake fields
    0x0082_6b40, // the package's flags 2 and 4 and its word at +0x18
    0x0082_6b90,
    0x0098_4f60,
    0x0046_f070, // the light's flag 2
    0x0067_8610, // the interrupt package test
    0x0067_f390, // the location's reference
    0x0068_0050, // the package target's object and object type
    0x0068_0080,
    0x0068_0110, // its reference's store
    0x008a_6290, // the package's follow flag
    0x0040_3e20, // the settings' values
    0x0043_d4d0,
    0x0041_d8a0, // the package's list node
    0x008e_30e0, // the package's acquire flags
    0x008e_3100,
    0x008e_3120,
    0x0049_3bb0, // the actor's byte at +0x104
    0x0080_41a0, // the slot 0x514's body
    0x00ac_bb70, // the null answer's body
    0x0044_0da0, // a form's flag 0x800
    0x008d_0430, // the running instance data
    0x005f_6e60, // TESClass::IsGuard: the class's byte at +0x54
    0x0061_30e0, // the alarm package's list: its node at +0x80
    0x0041_81e0, // the base object: the base form
    0x005d_8a70, // the base form's faction list (`GetFactionFightReaction`'s)
    NI_POINTER_GET,
];
/// An inventory item (its object at +8), the alarm list's nodes and items, and an acquire entry.
const ITEM_5: u32 = BUFFER + 0xa100;
const NODE_5: u32 = BUFFER + 0xa200;
const NODE_5_B: u32 = BUFFER + 0xa210;
const ALARM_ITEM: u32 = BUFFER + 0xa220;
const ENTRY_5: u32 = BUFFER + 0xa300;
const ENTRY_5_B: u32 = BUFFER + 0xa340;
const TEMP_NODE: u32 = BUFFER + 0xa380;
/// The reference's container changes in the fifth part's worlds.
const CHANGES_5: u32 = BUFFER + 0xa400;
/// The fifth part's globals: `FLT_MAX` and 3500.0 (`double`s), the combat rounds' factor 4.0
/// (`double`) and setting, the followers' setting, 128.0, 30.0 and 3600.0 (`float`s) and the key
/// form.
const FLOAT_MAX: u32 = 0x0102_31b0;
const ALARM_DISTANCE: u32 = 0x0108_8f48;
const ROUNDS_FACTOR: u32 = 0x0101_db80;
const ROUNDS_SETTING: u32 = 0x011c_d6cc;
const FOLLOW_SETTING: u32 = 0x011c_dad0;
const DESTINATION_RADIUS: u32 = 0x0101_e704;
const TARGET_RADIUS: u32 = 0x0101_8f5c;
const ONE_HOUR: u32 = 0x0108_4838;
const KEY_FORM: u32 = 0x011c_a268;
/// The exe's -1.0 (a `double`): a script variable's without the variable.
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;

/// The sixth part's doubles' blocks: double `k` at `CONTROL_6 + 0x40 * k` (a page the sixth part's
/// worlds map).
const CONTROL_6: u32 = CONTROL + 0x6000;
/// The callees the sixth part's functions call by address and the worlds had no double for, with
/// the words each may answer (drawn from the sixth stream; registered only in the sixth part's
/// worlds, which are the fifth part's with the sixth made over them).
const DOUBLES_6: &[(u32, &[u32])] = &[
    (0x00aa_3e40, &[0, BLOCK_6, BLOCK_6_B, BLOCK_6_B]), // the allocation
    (0x0096_a2d0, &[LIST_6, LIST_6, LIST_6_EMPTY]),     // the list's constructor
    (0x0047_02f0, UNREAD),                              // the list's deleting destructor
    (0x0088_1510, &[0, PACKAGE, PACKAGE_B]),            // Actor::GetPackageSetAsPcurrent
    (0x0056_5870, UNREAD),                              // TESObjectREFR::RunScript
    (0x0042_2700, &[0, FOLLOWERS_6, FOLLOWERS_6]),      // the followers extra
    (0x0042_2690, UNREAD),                              // ExtraDataList::RemoveFollower
    (0x0042_2720, UNREAD),                              // its RemoveFollowerExtra
    (0x0056_9b80, &[0, TARGET, ACTOR]),                 // the actor's linked reference
    (0x0067_28a0, &[1, 1, 0, 0xff]),                    // TESPackage::GetAcquireRadius
    (0x0046_f280, UNREAD),                              // EnumReferencesCloseToPoint
    (0x0067_a480, &[1, 1, 0xff, 0]),                    // the package's flag 0x2000
    (0x008a_0b10, FLOATS),                              // the actor's speed
    (0x0045_7990, FLOATS),                              // NiPoint3::Length
    (0x006d_cd70, UNREAD),                              // PathingLocation from a reference
    (0x006d_4eb0, FLOATS),                              // the door path's length
    (0x004f_f7e0, UNREAD),                              // the pathing location's destructor
    (0x008a_d910, UNREAD),                              // the actor's move to a reference
    (0x008a_2d40, &[0, 0, ITEM_6]),                     // the escorted item
    (0x0057_5450, BOOLS),                               // the actor's test of a numeric id
    (0x0057_6260, &[0, ITEM_6]),                        // TESObjectREFR::GetInventoryItem
    (0x006d_cee0, UNREAD),                              // PathingLocation at a point
    (0x006d_6200, UNREAD),                              // Pathing::ComputeLowPathDistance
    (DRAWN_HAS_CONTAINER, &[0, 0, 1]),                  // HasContainer (drawn, runs as itself)
    (0x0089_2e90, UNREAD),                              // the hand-over to a container
    (0x0057_3170, UNREAD),                              // TESObjectREFR::Activate
    (0x008b_8e90, BOOLS),                               // Actor::IsInFaction
    (0x0042_16f0, &[0, FORM, RECORD]),                  // the levelled original base
    (0x0073_b460, BOOLS),                               // the book's test
    (0x0056_8ad0, FLOATS),                              // the reference's value
    (0x0041_8770, &[0, 2, 0xffff]),                     // ExtraDataList::GetCount
    (0x0041_8520, &[0, CHANGES_6]),                     // ExtraDataList::GetContainerChanges
    (0x004b_ffb0, &[0, CHANGES_LIST_6]),                // the changes' list
    (0x004d_0650, &[0, 0, ITEM_6]),                     // InventoryChanges::GetInventoryItem
    (0x0057_5ca0, &[0, FORM, FORM]),                    // TESObjectREFR::GetSpace
    (0x004b_f220, &[0, CHANGES_6]),                     // GetInventoryChanges
    (0x004c_8f30, &[0, 4]),                             // GetObjectCount
    (0x0067_4dd0, BOOLS),                               // TESPackage::IsScriptPackage
    (0x0047_f590, UNREAD), // the AI form's missed packages (`Actor::GetMissedPacks`'s)
    (0x0087_eaa0, &[0, FORM]), // TESPackage::GetConditions
    (0x0068_0c30, BOOLS),  // TESCondition::IsTrue
    (0x008a_6a40, UNREAD), // the actor's doors step
    (0x0057_5830, UNREAD), // SetLocationOnReference
    (0x0067_0f90, BOOLS),  // the package's once a day
    (0x0067_0ef0, BOOLS),  // its lock flag
    (0x0067_0f10, BOOLS),  // its unlock flag
    (0x0057_5770, UNREAD), // SetAngleOnReference
    (0x005a_e3d0, UNREAD), // the list's add
    (0x0067_2dd0, &[0, LOCATION_2, LOCATION_2]), // TESPackage::GetSecondLocation
];
/// The sixth part's typed callees of families its tests do not run.
const BY_ADDRESS_6: &[u32] = &[
    0x0042_e800,
    0x0042_2700,
    0x0042_2690,
    0x0042_2720,
    0x0067_28a0,
    0x0067_a480,
    0x0045_7990,
    0x0067_2930,
    0x0042_16f0,
    0x0041_8770,
    0x004b_ffb0,
    0x0067_4dd0,
    0x0067_0f90,
    0x0067_0ef0,
    0x0067_0f10,
    0x004c_8f30,
    0x0047_f590,
    0x0051_9b00, // the escorted item's package target (forms, `008a2d40`'s)
    0x0068_0050,
    0x0068_0080,
    0x0042_ce10, // the reference's flag (extra data, `0090c3e0`'s)
    0x0067_0ed0, // the package's flags 0x40, 0x20 and 0x100 (forms, `0090c3e0`'s)
    0x0067_0f40,
    0x0067_0f60,
];
/// The slots the sixth part's functions call that the worlds had none of, stand-ins unless the
/// seed gives the exe's body.
const SLOTS_6: &[u32] = &[0x1c0, 0x28c, 0x294, 0x34c, 0x350, 0x3cc, 0x7f4];
/// The exe's bodies the processes' slots may hold instead, from the sixth stream.
const REAL_SLOTS_6: &[(u32, u32)] = &[
    (0x34c, 0x008d_0540),
    (0x7f4, 0x0091_2b00),
    (0x7b4, 0x0090_9430),
    (0x7c8, 0x0090_d620),
    (0x7f8, 0x0091_2db0),
    (0x350, 0x008d_05e0),
    (0x1c0, 0x008d_8080),
];
/// The callees the sixth part's translations call and its typed code does in place.
const IN_PLACE_6: &[u32] = &[
    0x0067_8ca0, // the package location's kind, its generic test, object and object type
    0x0067_f970,
    0x0067_f430,
    0x0067_f480,
    0x008b_1ff0, // the package's flag 2
    0x0056_8680, // the furniture test
    0x008d_0540, // the slot 0x34c's body (0x101)
    0x0055_9450, // the item's extra list
    0x008d_05e0, // the slot 0x350's empty body
    0x008d_8080, // the slot 0x1c0's body (the process flag 0x80)
    0x008d_7e00,
];
/// The blocks the allocation gives, the list the list constructor gives (and an empty one) with
/// its second node, the followers extra and its list, an inventory item, the inventory changes
/// and their list, and a point (the actor's slot 0x29c).
const BLOCK_6: u32 = BUFFER + 0xb000;
const BLOCK_6_B: u32 = BUFFER + 0xb040;
const LIST_6: u32 = BUFFER + 0xb080;
const LIST_6_EMPTY: u32 = BUFFER + 0xb090;
const NODE_6: u32 = BUFFER + 0xb0a0;
const FOLLOWERS_6: u32 = BUFFER + 0xb100;
const FOLLOWER_NODE_6: u32 = BUFFER + 0xb140;
const FOLLOWER_NODE_6_B: u32 = BUFFER + 0xb150;
const ITEM_6: u32 = BUFFER + 0xb200;
const ITEM_LIST_6: u32 = BUFFER + 0xb240;
const CHANGES_6: u32 = BUFFER + 0xb300;
const CHANGES_LIST_6: u32 = BUFFER + 0xb340;
const CHANGE_6: u32 = BUFFER + 0xb380;
const POINT_6: u32 = BUFFER + 0xb400;
/// The acquire object the activate's byte 8 branch gets ([`World::seed_activate_byte_8`]) and the
/// inventory item's extra list and its first word ([`World::seed_acquire_inventory`]).
const ACQUIRE_6: u32 = BUFFER + 0xb480;
const ITEM_EXTRA_6: u32 = BUFFER + 0xb4c0;
const ITEM_EXTRA_WORD_6: u32 = 0x0e0e_0e0e;
/// The missed package's target ([`World::seed_missed_placement`]): kind 0, a reference at +4.
const MISSED_TARGET_6: u32 = BUFFER + 0xb500;
/// The sixth part's globals: the guard's radius factor (`double` 0.5) and least radius (15.0),
/// the patrol's walk limit (64.0), the door path's limit (4096.0), the activate wait (300.0), the
/// door search radius, `FLT_MAX` as a float, the data handler and the acquire radius setting.
const GUARD_RADIUS_FACTOR: u32 = 0x0101_1588;
const GUARD_RADIUS_MINIMUM: u32 = 0x0101_e580;
const PATROL_WALK_DISTANCE: u32 = 0x0101_e6ec;
const DOOR_PATH_LIMIT: u32 = 0x0101_7a3c;
const ACTIVATE_WAIT: u32 = 0x0101_3dc0;
const DOOR_SEARCH_RADIUS: u32 = 0x0103_0020;
const FLOAT_MAX_32: u32 = 0x0101_6970;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ACQUIRE_RADIUS_SETTING: u32 = 0x011c_debc;
const ACTIVATE_DONE_FORM: u32 = 0x011c_a244;

/// The acquire records, the list nodes and the cached values the fourth part seeds.
const ACQUIRE_A: u32 = BUFFER + 0x9000;
const ACQUIRE_B: u32 = BUFFER + 0x9010;
const ACQUIRE_C: u32 = BUFFER + 0x9020;
const OBJECT_NODE: u32 = BUFFER + 0x9030;
const ACQUIRE_D: u32 = BUFFER + 0x9040;
const LOCATION_NODE: u32 = BUFFER + 0x9050;
const EMPTY_NODE: u32 = BUFFER + 0x9060;
const CACHED_VALUES: u32 = BUFFER + 0x9100;
/// The globals the fourth part reads: the pursue distance (a double), the sandbox's least time (a
/// float) and the hours of a day (24.0).
const PURSUE_DISTANCE: u32 = 0x0101_79e0;
const SANDBOX_LEAST_TIME: u32 = 0x0101_7b78;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// The dialogue item `CreateDialogueItem` answers and a package location of the schedule's.
const ITEM: u32 = BUFFER + 0x8000;
const LOCATION_2: u32 = BUFFER + 0x8100;
/// The globals the second part reads.
const PROCEDURE_COUNTS: u32 = 0x011a_3fbc;
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
const PATROL_NEAR: u32 = 0x0101_6978;
const ANGLED_FORM: u32 = 0x011c_a248;
const TES: u32 = 0x011d_ea10;
const PLAYER: u32 = 0x011d_ea3c;
/// An actor's player-teammate byte (`00566950`'s).
const TEAMMATE: u32 = 0x18d;

/// The typed callees of families this test does not run, so they stand in on both sides.
const BY_ADDRESS: &[u32] = &[
    0x0067_4d70, // the forms family's package functions: the created flag, the creation, the second
    // location
    0x0067_0b90,
    0x0067_2dd0,
    0x0042_12b0,
    0x0040_8840,
    0x0040_4010,
    0x006a_7f50,
    0x004a_7290,
    0x0040_b460,
    0x0040_19a0,
    0x0048_39c0,
    0x0041_c930,
    0x0041_cb10,
    0x0041_cb40,
    0x0041_cb70,
    0x0041_cba0,
    0x0041_cc00,
    0x0041_cc30,
    0x0041_cc60,
    0x0042_11d0,
    0x0042_12e0,
    0x0067_a480, // the travel step's flag test and length (forms, pathing)
    0x0045_7990,
    0x0042_2700, // the group's move's followers (dispatch) and spacing (settings)
    0x0040_3e20,
    0x0041_ad00, // ExtraDataList::SetPackageStartLocation (extra data)
    0x0047_f520, // the AI form's package and the pathing under the family's functions (forms,
    // pathing, movers, nodes)
    0x0067_8610,
    0x006d_cee0,
    0x006e_29f0,
    0x006d_1bc0,
    0x006e_25d0,
    0x006d_61e0,
    0x005f_0b50,
    0x005f_0c40,
    0x006e_2420,
    0x006e_2620,
    0x006e_2b20,
    0x0066_b0d0,
    0x006e_bf30,
    0x0055_9a40,
    0x0047_d0b0,
    0x0043_0830,
];

/// The callees the translations call and the typed code does in place (one load, store or test
/// each), or leaves out (a getter whose answer the exe never reads).
const IN_PLACE: &[u32] = &[
    0x0067_4d40, // the package's created flag (`ActorPackage::Clear` under slot 0x230's body)
    0x008d_7e00, // the process flags' setter
    0x0084_d030, // the frame timer's step
    0x0056_6950, // the actor's byte
    0x0056_4db0, // TESObjectREFR::SetTargeted
    0x0040_3550, // the package's target setter
    0x0071_7e50, // the embedded package
    0x0048_3710, // the empty body
    0x0067_1d10, // the leaves
    0x0044_ddc0,
    0x0072_6070,
    0x0045_cd60,
    0x007a_f430,
    0x0090_3cf0, // the package's scripts and topics
    0x0090_3cd0,
    0x0090_3bd0,
    0x0090_3bb0,
    0x0055_b980, // the script's words, the package's location
    0x0096_11e0, // the package's type
    0x0041_ca90, // its procedure
    0x0044_1110, // its flags
    0x0067_efd0, // its flag 4
    0x0040_6d70, // the actor value's flag
    0x005d_43c0, // the extra data list
    0x0040_1170, // the form's type
    0x0042_5fd0, // the interior test
    0x008d_6f30, // the parent cell
    0x0086_7da0, // Calendar::GetHour
    0x0052_6ac0, // a global's value
    0x0062_1b00, // the package's start hour
    0x0041_fd00, // the package's procedure index's store (slot 0x238's body does it in place)
    0x0068_0020, // the package target's reference and its kind
    0x0051_9b00,
    0x0044_0d80, // a reference's flag 0x20
    0x0090_3e20, // the package's done script and topic
    0x0090_3e00,
    0x004f_d380, // the actor's speaker, read and cleared
    0x0057_bd60,
    0x0050_8d70, // the topic's dialogue flag
    0x0083_c7b0, // the dialogue item's first and current response
    0x0083_c820,
    0x0068_15c0,
    0x0084_e3a0, // the word at +0xc
    0x008d_0430, // the running instance data
    0x007d_f1f0, // the hour last processed, read and stored
    0x0069_3d50,
    0x0059_bb30, // the date last processed
    0x0043_0830, // the start location
    0x0067_8ca0, // the package location's kind
    0x008d_7de0, // the process flag setters and the done-once test
    0x008d_7fe0,
    0x008d_8000,
    0x008d_8020,
    0x008d_7e60,
    0x0082_56d0, // the list's empty test
    0x008d_03c0, // the current procedure index's slots
    0x008d_03e0,
    0x008d_0400,
    0x0049_bb50,
    0x0096_a820, // the procedure count
    0x008e_7c50, // the pathing request's byte at +0x9c, its angle and flag
    0x008e_7c20,
    0x0047_c850, // the package manager's test (`ActorPackage::Clear`: false, in place)
    0x0046_9860, // the created id test (`InitLoadGame_ov2` of the embedded package)
    0x0045_34f0, // the empty body the package load leaves out
    0x0063_9b40, // the instance data's reference
    0x0044_1b00, // the package's flag 0x200000
    0x0090_1c50, // its location flag
    0x0093_1850, // the reference's process level
    0x0044_edb0, // the sandbox data's location
    0x0072_6c60, // the locations list's item store
    0x008d_8520, // the actor's process
    0x008d_7e40, // the process flag tests
    0x008d_7fc0,
    0x006d_2c00, // under the family's `ActorMover` functions: the failed destination's reset
    0x006a_9520, // the location's flag 2, the request's origin, destination and fields
    0x0048_d150,
    0x006a_9540,
    0x006a_9560,
    0x0050_5c00,
    0x0050_7e10,
    0x0051_b860,
    0x009b_0bd0,
    0x006d_3b00, // its target radius, the can't-open-doors, swim and fly bytes and floats
    0x006d_3ae0,
    0x006e_2b50,
    0x006e_2b70,
    0x006e_2b90,
    0x008d_f1c0,
    0x006c_a830,
    0x005a_4320, // the path's counts, flag and nodes
    0x008b_6800,
    0x0076_b610,
    0x006b_05d0,
    0x006e_2330,
    0x005c_3420, // the location's position
    0x0098_4230,
    0x0082_5c00,
    0x0042_ce10, // the global flags' test
    0x0045_0ff0, // the cell's state 6 test
    0x0050_d4a0, // the actor's form flag 0x10
    0x0041_81e0, // the base form
];
/// `NiPointer::get` (the leaf `00559450`): the family's `ActorMover` functions under the actor's
/// pathing calls read the request in place, their translations through it. The first part's
/// functions call it themselves, so it is ignored only in the Diffs that reach the pathing.
const NI_POINTER_GET: u32 = 0x0055_9450;

/// The globals the code reads.
const AV_INFOS: u32 = 0x011d_61c8;
const PROCEDURE_LISTS: u32 = 0x011a_3ff0;
const CALENDAR: u32 = 0x011d_e7b8;
const DEFAULT_HOUR: u32 = 0x0101_8f7c;
const FRAME_TIMER: u32 = 0x011f_6394;
const ZERO_POINT: u32 = 0x011f_426c;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const BLOCKED_TIME_LIMIT: u32 = 0x0101_ffa0;

/// The seeds: a few for the functions with no branch, many for the rest.
static FEW: [u32; 8] = seeds();
static MANY: [u32; 64] = seeds();
static MOST: [u32; 192] = seeds();
/// More seeds for the fifth part's destinations, whose rarest branches need two rare picks at once.
static WIDE: [u32; 512] = seeds();
/// The seeds of the functions whose branches turn on a cast: each of `MANY`'s, `MOST`'s or `WIDE`'s
/// in each of the three turns of the classes ([`World::give_records`]), so a world that reaches a
/// cast reaches it with each answer whatever else it draws.
static MANY_TURNS: [u32; 3 * 64] = turns();
static MOST_TURNS: [u32; 3 * 192] = turns();
static WIDE_TURNS: [u32; 3 * 512] = turns();

/// `MOST`'s seeds but those whose world the escorted item's lookup (`008a2d40`, this family's, run
/// as itself) reads through random bytes: the process's item entry (its slot 0x278's answer, the
/// form at +8) or the actor's container changes are none of the world's objects there.
static ESCORT: [u32; 189] = seeds_but(&[0x7a, 0x82, 0x9f]);

const fn seeds_but<const N: usize>(but: &[u32]) -> [u32; N] {
    let mut out = [0; N];
    let (mut seed, mut i) = (1, 0);
    while i < N {
        let mut k = 0;
        while k < but.len() && but[k] != seed {
            k += 1;
        }
        if k == but.len() {
            out[i] = seed;
            i += 1;
        }
        seed += 1;
    }
    out
}

const fn seeds<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = i as u32 + 1;
        i += 1;
    }
    out
}

/// Seeds `1..=N / 3`, each with the turns 0, 1 and 2 in its high half.
const fn turns<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = ((i / 3) as u32 + 1) | (((i % 3) as u32) << 16);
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

/// How many times the double at `addr` was called.
fn calls(e: &Engine, addr: u32) -> u32 {
    e.mem.u32(block(double_index(addr)))
}

/// The block of the double at `addr`: the first part's, then the second's.
fn double_index(addr: u32) -> usize {
    match DOUBLES.iter().position(|(a, _)| *a == addr) {
        Some(k) => k,
        None => match DOUBLES_2.iter().position(|(a, _)| *a == addr) {
            Some(k) => DOUBLES.len() + k,
            None => {
                let first = DOUBLES.len() + DOUBLES_2.len();
                match DOUBLES_3.iter().position(|(a, _)| *a == addr) {
                    Some(k) => first + k,
                    None => {
                        let k = DOUBLES_4
                            .iter()
                            .position(|(a, _)| *a == addr)
                            .expect("a double");
                        first + DOUBLES_3.len() + k
                    }
                }
            }
        },
    }
}

/// How many times the travel step's fixed double at `addr` was called.
fn step_calls(e: &Engine, addr: u32) -> u32 {
    let k = STEP_DOUBLES
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a travel step double");
    e.mem.u32(STEP_COUNTS + 4 * k as u32)
}

/// The answer the double at `addr` gave last.
fn last_answer(e: &Engine, addr: u32) -> u32 {
    let k = double_index(addr);
    let n = e.mem.u32(block(k));
    e.mem.u32(block(k) + 4 + 4 * ((n + 7) % 8))
}

/// The first word of the last call of the double at `addr`.
fn last_first(e: &Engine, addr: u32) -> u32 {
    e.mem.u32(block(double_index(addr)) + 0x24)
}

/// The third word of the last call of `slot`.
fn slot_last(e: &Engine, slot: u32) -> u32 {
    e.mem.u32(SLOT_LAST + slot)
}

fn slot_calls(e: &Engine, slot: u32) -> u32 {
    e.mem.u32(SLOT_COUNTS + slot)
}

/// The world of one seed, made the same on both engines.
struct World {
    objects: [u32; COUNT],
    rng: u64,
    /// The second part's stream.
    rng2: u64,
    /// The third part's stream.
    rng3: u64,
    /// The fourth part's stream.
    rng4: u64,
    /// The fifth part's stream (its own tests' worlds only).
    rng5: u64,
    /// The sixth part's stream (its own tests' worlds only).
    rng6: u64,
    /// The seed the classes' answers start from ([`World::give_records`]).
    class_seed: u32,
    /// The classes' turn: the seed's high half ([`World::give_records`]).
    turn: usize,
}

impl World {
    /// The world of `seed`'s low half, its classes turned by its high half ([`turns`]).
    fn new(e: &mut Engine, seed: u32) -> World {
        let turn = (seed >> 16) as usize;
        let seed = seed & 0xffff;
        let mut w = World {
            objects: [0; COUNT],
            rng: (u64::from(seed) ^ 0x9e37_79b9_7f4a_7c15).wrapping_mul(0xbf58_476d_1ce4_e5b9) | 1,
            rng2: (u64::from(seed) ^ 0x94d0_49bb_1331_11eb).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            rng3: (u64::from(seed) ^ 0x2545_f491_4f6c_dd1d).wrapping_mul(0xd6e8_feb8_6659_fd93) | 1,
            rng4: (u64::from(seed) ^ 0x6a09_e667_f3bc_c909).wrapping_mul(0xbb67_ae85_84ca_a73b) | 1,
            rng5: (u64::from(seed) ^ 0x3c6e_f372_fe94_f82b).wrapping_mul(0xa54f_f53a_5f1d_36f1) | 1,
            rng6: (u64::from(seed) ^ 0x510e_527f_ade6_82d1).wrapping_mul(0x9b05_688c_2b3e_6c1f) | 1,
            class_seed: seed,
            turn,
        };
        e.map(0, 0x1000);
        e.map(CONTROL, 0x5000);
        e.map(BUFFER, 0x1_0000);
        for &slot in SLOTS {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                let third = a.get(2).copied().unwrap_or(0);
                e.mem.set_u32(SLOT_LAST + slot, third);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                let vt = e.mem.u32(a[0]);
                ret(e.mem.u32(vt + ANSWERS + slot))
            });
        }
        for (k, (addr, answers)) in DOUBLES.iter().enumerate() {
            let block = block(k);
            for i in 0..8 {
                let answer = w.pick(answers);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            if TYPED_NOW.contains(addr) || !stands_in(*addr) {
                continue;
            }
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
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
        // Every object but the package target and the buffer has a vtable, and so has the null
        // object (the word at 0), so a call through a null pointer the exe would make answers on both
        // sides. A vtable starts a word into its block: the word before it holds its class's
        // records.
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
            let vt = e.mem.alloc(2 * ANSWERS) + 4;
            e.mem.set_u32(o, vt);
            for &slot in SLOTS {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answers: &[u32] = match slot {
                    0x13c | 0x360 => BOOLS,
                    0x22c => &[0, PACKAGE, PACKAGE, PACKAGE_B],
                    0x23c | 0x280 => &[0xffff_ffff, 0, 1, 2, 3],
                    0x278 => &[OTHER, OTHER, FORM],
                    0x27c => &[0, PACKAGE, PACKAGE_B],
                    0x810 => &[0, TARGET, ACTOR],
                    0x814 => &[0, LOCATION],
                    _ => WORDS,
                };
                let answer = w.pick(answers);
                e.mem.set_u32(vt + ANSWERS + slot, w.resolve(answer));
            }
            for &(slot, body) in REAL_SLOTS {
                if w.flag() {
                    e.mem.set_u32(vt + slot, body);
                }
            }
        }
        w.give_records(e);
        w.seed_fields(e);
        w.seed_globals(e);
        w.seed_part_2(e);
        w.seed_part_3(e);
        w.seed_part_4(e);
        for (k, &(addr, answer)) in STEP_DOUBLES.iter().enumerate() {
            if !stands_in(addr) {
                continue;
            }
            let count = STEP_COUNTS + 4 * k as u32;
            e.register_double(addr, move |e, _| {
                let n = e.mem.u32(count);
                e.mem.set_u32(count, n + 1);
                ret(answer)
            });
        }
        for &(slot, answer) in QUIET_SLOTS {
            e.register_double(VT_FN + slot, move |e, _| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                ret(answer)
            });
        }
        for i in (0..WITH_VTABLE).chain([COUNT]) {
            let o = if i < COUNT { w.objects[i] } else { 0 };
            let vt = e.mem.u32(o);
            for &(slot, _) in QUIET_SLOTS {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
        }
        // `Actor::IsPathingComplete` runs as itself outside the reach tests: the actor's and the
        // target's movers (+0x190), not waiting for a path and without one, done (state 6) or
        // pathing (state 4) by the low byte of its double's first two drawn answers. The movers
        // have the null object's vtable (their slots 0x10 and 0x20 stand-ins) and no actor, as
        // the family's `ActorMover` functions under the actor's pathing calls read them.
        let done = block(double_index(0x008b_3bb0)) + 4;
        let null_vtable = e.mem.u32(0);
        for (n, mover) in MOVERS.into_iter().enumerate() {
            let state = if e.mem.u8(done + 4 * n as u32) != 0 {
                6
            } else {
                4
            };
            e.mem.set_u32(mover, null_vtable);
            e.mem.set_u32(mover + MOVER_STATE, state);
            e.mem.set_u32(w.objects[1 + n] + ACTOR_MOVER, mover);
        }
        // The references' actor value owners (+0xa8), which the family's aggression and speed
        // getters ask when the process has no cached values: the null object's vtable (slots 0x30,
        // 0x38 and 0x3c, see `QUIET_SLOTS`).
        for o in [w.objects[1], w.objects[2], w.objects[6]] {
            e.mem.set_u32(o + ACTOR_VALUE_OWNER, null_vtable);
        }
        for &(addr, answer) in UNDER_MEMBERS {
            e.register_double(addr, move |_, _| ret(answer));
        }
        null_allocator(e);
        w
    }

    /// The RTTI records `__RTDynamicCast` reads: each object with a vtable is of a class of its own
    /// that, cast from any type the code casts from, finds each type the code casts to at the
    /// offset that gives [`ACTOR`] or [`TARGET`], or not at all (null), the answers the stand-in
    /// drew from. Object `i` answers type `j` of [`CAST_TARGETS`] with one of null, the actor and
    /// the target: a hash of the seed, `i` and `j` picks where it starts, and the turn moves it on.
    /// Nothing is drawn, so the three turns of a seed ([`turns`]) give every cast each answer in
    /// the same world, and the seeds vary each object's answers independently of each other.
    fn give_records(&self, e: &mut Engine) {
        Rtti::name_types(e, CAST_SOURCES);
        Rtti::name_types(e, CAST_TARGETS);
        let mut records = Rtti::new(e, RECORDS, 0x2000);
        for i in 0..WITH_VTABLE {
            let o = self.objects[i];
            let mut finds = Vec::new();
            for (j, &ty) in CAST_TARGETS.iter().enumerate() {
                let mut x = (u64::from(self.class_seed) << 16) | ((i as u64) << 8) | j as u64;
                x = (x ^ 0x243f_6a88_85a3_08d3).wrapping_mul(0x5be0_cd19_137e_2179);
                x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                x ^= x >> 31;
                let answer = [0, ACTOR, TARGET][((x % 3) as usize + self.turn) % 3];
                if answer != 0 {
                    finds.push((ty, self.resolve(answer).wrapping_sub(o)));
                }
            }
            let locator = records.class(e, &finds, CAST_SOURCES);
            let vt = e.mem.u32(o);
            Rtti::give(e, vt, locator);
        }
    }

    /// The fields that choose the branches.
    fn seed_fields(&mut self, e: &mut Engine) {
        // The processes: the embedded package and its start hour, the level, the flags byte, the
        // target and the timers. The slot 0x22c's answer, for the slots that hold the exe's body.
        for o in [self.objects[0], self.objects[5]] {
            let package = self.one_of(&[0, PACKAGE, PACKAGE, PACKAGE_B]);
            e.mem.set_u32(o + 4, package);
            // The embedded package's procedure index (slot 0x23c's body reads it).
            let index = self.pick(&[0xffff_ffff, 0, 1, 2, 3]);
            e.mem.set_u32(o + 0x10, index);
            let start = self.pick(FLOATS);
            e.mem.set_u32(o + 0x14, start);
            let level = self.pick(&[0, 1, 1, 2, 3, 0xffff_ffff]);
            e.mem.set_u32(o + 0x28, level);
            let flags = self.pick(&[0, 0x40, 0x20, 0xc4, 0xff]);
            e.mem.set_u8(o + 0x30, flags as u8);
            let target = self.one_of(&[0, 0, TARGET, ACTOR]);
            e.mem.set_u32(o + 0x40, target);
            for at in [0xa4, 0xac] {
                let timer = self.pick(FLOATS);
                e.mem.set_u32(o + at, timer);
            }
        }
        // The actors: flags, base form, parent cell, the byte at +0x18d.
        for o in [self.objects[1], self.objects[2]] {
            let flags = self.pick(&[0, 0x20, 0x0004_0000, 0x0004_0020]);
            e.mem.set_u32(o + 8, flags);
            let form = self.one_of(&[0, FORM, FORM, RECORD]);
            e.mem.set_u32(o + 0x20, form);
            let cell = self.one_of(&[0, LOCATION, LOCATION]);
            e.mem.set_u32(o + 0x40, cell);
            let byte = self.pick(&[0, 1]);
            e.mem.set_u8(o + 0x18d, byte as u8);
        }
        // The packages: type, flags, procedure, target, scripts and topics.
        for o in [self.objects[3], self.objects[4]] {
            let kind = self.pick(&[0xffff_ffff, 0, 0, 1, 2, 3]);
            e.mem.set_u32(o + 0x18, kind);
            let mut flags = 0;
            for bit in [4, 0x0200_0000, 0x0400_0000] {
                if self.flag() {
                    flags |= bit;
                }
            }
            e.mem.set_u32(o + 0x1c, flags);
            let procedure = self.pick(&[0, 1, 6, 7, 0xd, 0xd, 0xe, 0x11, 5, 0xff, 0x1c]);
            e.mem.set_u8(o + 0x20, procedure as u8);
            let target = self.one_of(&[0, LOCATION, LOCATION]);
            e.mem.set_u32(o + 0x30, target);
            for at in [0x50, 0x54, 0x70, 0x74] {
                let word = self.one_of(&[0, FORM, RECORD]);
                e.mem.set_u32(o + at, word);
            }
        }
        // The form (a door's base form when its type is 0x1c) and the record are scripts too (their
        // words at +0x2c and +0x30); the record is patrol data as well (its state at +4).
        for o in [self.objects[6], self.objects[7]] {
            let kind = self.pick(&[0x1c, 0x1c, 0x2a]);
            e.mem.set_u8(o + 4, kind as u8);
            for at in [0x2c, 0x30] {
                let word = self.pick(&[0, 0, 1]);
                e.mem.set_u32(o + at, word);
            }
        }
        let state = self.pick(&[0, 0, 1, 2]);
        e.mem.set_u32(self.objects[7] + 4, state);
        // The package target: its kind byte, reference and integer; as a cell, its interior byte.
        let l = self.objects[8];
        let kind = self.pick(&[0, 0, 3]);
        e.mem.set_u32(l, kind);
        let reference = self.one_of(&[0, TARGET, TARGET, ACTOR]);
        e.mem.set_u32(l + 4, reference);
        let value = self.pick(&[0, 100, 0xffff_fffb, 0x0100_0001]);
        e.mem.set_u32(l + 8, value);
        let interior = self.pick(&[0, 1]);
        e.mem.set_u8(l + 0x24, interior as u8);
    }

    fn seed_globals(&mut self, e: &mut Engine) {
        for page in [
            0x011d_6000,
            0x011d_7000,
            0x011d_e000,
            0x011a_3000,
            0x0101_8000,
            0x011f_6000,
            0x011f_4000,
            0x0101_2000,
            0x0101_f000,
        ] {
            e.map(page, 0x1000);
        }
        // The actor value infos: four infos with seeded flags, every entry one of them.
        let mut infos = [0u32; 4];
        for info in &mut infos {
            *info = e.mem.alloc(0x50);
            let flags = self.pick(&[0, 0x100]);
            e.mem.set_u32(*info + 0x44, flags);
        }
        for i in 0..0x3ff {
            let info = infos[(self.next() % 4) as usize];
            e.mem.set_u32(AV_INFOS - 4 + 4 * i, info);
        }
        // The procedure lists: a row per package type (-1 to 3), each a seeded procedure per running
        // index (-1 to 3).
        for kind in 0..5 {
            let row = LISTS + 0x10 + 0x20 * kind;
            e.mem.set_u32(PROCEDURE_LISTS - 4 + 4 * kind, row);
            for index in 0..5 {
                let procedure = self.pick(&[0, 1, 1, 0x36, 0x36, 5]);
                e.mem.set_u32(row - 4 + 4 * index, procedure);
            }
        }
        // The calendar's hour global, the default hour, the frame step, the zero point, -1.0 and
        // the blocked time's limit.
        let global = self.one_of(&[0, FORM]);
        e.mem.set_u32(CALENDAR + 0xc, global);
        let hour = self.pick(FLOATS);
        e.mem.set_u32(self.objects[6] + 0x24, hour);
        let hour = self.pick(&[0x4140_0000, 0x41a0_0000, 0x7f80_0001]);
        e.mem.set_u32(DEFAULT_HOUR, hour);
        let step = self.pick(FLOATS);
        e.mem.set_u32(FRAME_TIMER + 0xc, step);
        for i in 0..3 {
            let word = self.pick(FLOATS);
            e.mem.set_u32(ZERO_POINT + 4 * i, word);
        }
        let bits = self.pick(FLOATS);
        e.mem.set_u32(MINUS_ONE_FLOAT, bits);
        let limit = [0.0, 1.0, 12.5, f64::NAN][(self.next() % 4) as usize];
        e.mem.set_f64(BLOCKED_TIME_LIMIT, limit);
    }

    /// The second part's doubles, slots, globals and fields, from the second stream, so the first
    /// part's world stays as it was.
    fn seed_part_2(&mut self, e: &mut Engine) {
        for (k, (addr, answers)) in DOUBLES_2.iter().enumerate() {
            let block = block(DOUBLES.len() + k);
            for i in 0..8 {
                let answer = self.pick2(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            // The cast runs as itself; in the reach tests' worlds a double counts its calls and answers
            // what it answers.
            if *addr == RT_DYNAMIC_CAST {
                if REACHING.with(std::cell::Cell::get) {
                    e.register_double(*addr, move |e, a| {
                        let n = e.mem.u32(block);
                        e.mem.set_u32(block, n + 1);
                        let word = |i: usize| a.get(i).copied().unwrap_or(0);
                        ret(rtti::rt_dyn_cast(
                            e,
                            word(0),
                            word(1),
                            word(2),
                            word(3),
                            word(4),
                        ))
                    });
                }
                continue;
            }
            // A callee done in place runs as itself on the translation's side.
            if IN_PLACE.contains(addr)
                || TYPED_NOW_2.contains(addr)
                || CELL_REFS_NOW.contains(addr)
                || !stands_in(*addr)
            {
                continue;
            }
            let empties = *addr == LIST_REMOVE_ITEM;
            let constructs = *addr == REQUEST_CONSTRUCT;
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                // The object list is empty after the remove's second call.
                if empties && n > 0 {
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                }
                // A request has the null object's vtable (its slots 0xc and 0x10 stand-ins) and
                // its destination's flag 2, so `ActorMover::StartPathing` (the family's) goes to
                // the path finding without its shortcut.
                if constructs {
                    let vtable = e.mem.u32(0);
                    e.mem.set_u32(a[0], vtable);
                    e.mem.set_u8(a[0] + REQUEST_DESTINATION_FLAGS, 2);
                }
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
        // Each round of the patrol's answers ends with a failure (or no time left), so its loop ends.
        for addr in [0x009f_2ba0, 0x009f_2ea0, 0x0091_25b0, 0x009f_3390] {
            e.mem.set_u32(block(double_index(addr)) + 4 + 4 * 7, 0);
        }
        // `TES::IsCellLoaded` runs as itself: the cell the actors and the form are in has the load
        // state the double's first answer gave (no picks, so the streams stay); the record is in
        // none.
        let loaded = e.mem.u32(block(double_index(DRAWN_CELL_LOADED)) + 4) as u8 != 0;
        let location = self.resolve(LOCATION);
        e.mem.set_u8(
            location + CELL_STATE,
            if loaded { CELL_LOADED } else { CELL_NOT_LOADED },
        );
        let (form, record) = (self.resolve(FORM), self.resolve(RECORD));
        e.mem.set_u32(form + REFERENCE_CELL, location);
        e.mem.set_u32(record + REFERENCE_CELL, 0);
        for &slot in SLOTS_2 {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                let third = a.get(2).copied().unwrap_or(0);
                e.mem.set_u32(SLOT_LAST + slot, third);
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
                let answers: &[u32] = match slot {
                    0x1f4 => &[ACTOR, TARGET, FORM],
                    0x214 => &[0, 0, 1],
                    0x428 => &[0, FORM],
                    0x5a4 => BOOLS,
                    _ => UNREAD,
                };
                let answer = self.pick2(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(vt + ANSWERS + slot, answer);
            }
            for &(slot, body) in REAL_SLOTS_2 {
                if self.flag2() && (i == 0 || !PROCESS_ONLY_SLOTS.contains(&slot)) {
                    e.mem.set_u32(vt + slot, body);
                }
            }
        }
        // The globals: the procedure counts (up to the lists' row of type -1), an hour's seconds,
        // the patrol's near limit, the angled form, `TES` and the player; the followers' spacing
        // (0.0) the group's move reads.
        e.map(0x0101_6000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        e.map(0x011c_d000, 0x1000);
        for code in 0..0x30 {
            let count = self.pick2(&[0, 1, 2, 3, 5, 0xff]);
            e.mem.set_u8(PROCEDURE_COUNTS + code, count as u8);
        }
        e.mem.set_f64(SECONDS_PER_HOUR, 3600.0);
        let near = [0.0, 1.0, 1.0e6, f64::NAN][(self.next2() % 4) as usize];
        e.mem.set_f64(PATROL_NEAR, near);
        let form = self.one_of2(&[0, FORM, FORM]);
        e.mem.set_u32(ANGLED_FORM, form);
        let tes = self.one_of2(&[0, FORM]);
        e.mem.set_u32(TES, tes);
        let player = self.one_of2(&[0, ACTOR, OTHER]);
        e.mem.set_u32(PLAYER, player);
        // The process: its running instance data (the patrol data), the object list's two words,
        // the acquire objects.
        let p = self.objects[0];
        let data = self.one_of2(&[0, RECORD, RECORD]);
        e.mem.set_u32(p + 8, data);
        let head = self.one_of2(&[0, 0, RECORD, FORM]);
        e.mem.set_u32(p + 0x5c, head);
        let tail = self.pick2(&[0, 1]);
        e.mem.set_u32(p + 0x60, tail);
        for at in [0x64, 0x68] {
            let object = self.one_of2(&[0, FORM, RECORD]);
            e.mem.set_u32(p + at, object);
        }
        // The patrol data's time waited, the topic's flags, the dialogue item's response and info,
        // the packages' locations, done scripts and topics, and the location's kind.
        let waited = self.pick2(FLOATS);
        e.mem.set_u32(self.objects[7] + 8, waited);
        let flags = self.pick2(&[0, 0x2000, 0x2000, 0x2001]);
        e.mem.set_u32(self.objects[9] + 8, flags);
        let response = self.one_of2(&[0, FORM]);
        e.mem.set_u32(ITEM, response);
        let info = self.one_of2(&[0, RECORD]);
        e.mem.set_u32(ITEM + 0xc, info);
        for o in [self.objects[3], self.objects[4]] {
            let location = self.pick2(&[0, LOCATION_2, LOCATION_2]);
            e.mem.set_u32(o + 0x2c, location);
            // The done script and topic.
            for at in [0x60, 0x64] {
                let word = self.one_of2(&[0, FORM, RECORD]);
                e.mem.set_u32(o + at, word);
            }
        }
        let kind = self.pick2(&[0, 1, 2, 2]);
        e.mem.set_u8(LOCATION_2, kind as u8);
    }

    /// The third part's doubles and slots, from the third stream, so the first two parts' worlds
    /// stay as they were.
    fn seed_part_3(&mut self, e: &mut Engine) {
        let first = DOUBLES.len() + DOUBLES_2.len();
        for (k, (addr, answers)) in DOUBLES_3.iter().enumerate() {
            let block = block(first + k);
            for i in 0..8 {
                let answer = self.pick3(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
        for &slot in SLOTS_3 {
            e.register_double(VT_FN + slot, move |e, _| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                e.mem.set_u32(SLOT_COUNTS + slot, n + 1);
                ret(0)
            });
        }
        for i in 0..=COUNT {
            if (WITH_VTABLE..COUNT).contains(&i) {
                continue;
            }
            let o = if i < COUNT { self.objects[i] } else { 0 };
            let vt = e.mem.u32(o);
            for &slot in SLOTS_3 {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
            for &(slot, body) in REAL_SLOTS_3 {
                if self.flag3() {
                    e.mem.set_u32(vt + slot, body);
                }
            }
        }
    }

    /// The fourth part's doubles, slots, globals and fields, from the fourth stream. The fields it
    /// seeds over the first parts' words (the acquire records, the object list's head and next, the
    /// processes' and the patrol data's words below) are drawn so the earlier parts' branches stay
    /// reached; the lists the new functions walk end (each next word 0 or a node whose next is 0).
    fn seed_part_4(&mut self, e: &mut Engine) {
        let first = DOUBLES.len() + DOUBLES_2.len() + DOUBLES_3.len();
        for (k, (addr, answers)) in DOUBLES_4.iter().enumerate() {
            let block = block(first + k);
            for i in 0..8 {
                let answer = self.pick4(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            if *addr == QUIET {
                let named: Vec<u32> = self.objects[..WITH_VTABLE].to_vec();
                e.register_double(*addr, move |e, a| {
                    let id = a.first().copied().unwrap_or(0);
                    if named.contains(&id) {
                        ret(id)
                    } else {
                        ret(e.mem.u32(block + 4))
                    }
                });
                continue;
            }
            if !stands_in(*addr) {
                continue;
            }
            let addr = *addr;
            e.register_double(addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                let answer = e.mem.u32(block + 4 + 4 * (n % 8));
                match addr {
                    // The head remove leaves the node empty.
                    0x0063_f7b0 => {
                        e.mem.set_u32(a[0], 0);
                        e.mem.set_u32(a[0] + 4, 0);
                    }
                    // The move to the next location stores it, and answers whether there is one.
                    0x009f_3c10 => {
                        e.mem.set_u32(a[0] + 0x10, answer);
                        return ret(u32::from(answer != 0));
                    }
                    _ => {}
                }
                ret(answer)
            });
        }
        for &slot in SLOTS_4 {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                let third = a.get(2).copied().unwrap_or(0);
                e.mem.set_u32(SLOT_LAST + slot, third);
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
            for &slot in SLOTS_4 {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answers: &[u32] = match slot {
                    0x100 | 0x11c | 0x304 | 0x4e8 => BOOLS,
                    0x128 => &[0, TARGET, ACTOR],
                    0x1e8 => &[0, FORM],
                    _ => UNREAD,
                };
                let answer = self.pick4(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(vt + ANSWERS + slot, answer);
            }
            for &(slot, body) in REAL_SLOTS_4 {
                if self.flag4() {
                    e.mem.set_u32(vt + slot, body);
                }
            }
        }
        // The globals: the pursue distance, the sandbox's least time, the hours of a day, the
        // changed forms (none) and the data handler (none).
        e.map(0x0101_7000, 0x1000);
        e.map(0x0103_5000, 0x1000);
        e.map(0x011d_d000, 0x1000);
        // The data handler (none: the created id test does not read it).
        e.map(0x011c_3000, 0x1000);
        let distance = [0.0, 100.0, 1.0e9, f64::NAN][(self.next4() % 4) as usize];
        e.mem.set_f64(PURSUE_DISTANCE, distance);
        let least = self.pick4(FLOATS);
        e.mem.set_u32(SANDBOX_LEAST_TIME, least);
        e.mem.set_f64(HOURS_PER_DAY, 24.0);
        // The procedure lists' rows 3 and 4 (package types 2 and 3) sometimes hold the destinations'
        // other cases: the instance data's (42), the location or target's (47) and none (9).
        for kind in [3, 4] {
            let row = LISTS + 0x10 + 0x20 * kind;
            for index in 0..5 {
                if self.next4() % 3 == 0 {
                    let procedure = self.pick4(&[42, 47, 9]);
                    e.mem.set_u32(row - 4 + 4 * index, procedure);
                }
            }
        }
        // The process: the acquire records (a reference at +0), the object list's head and next,
        // the generic locations list, the record at +0x84 and the cached values.
        let p = self.objects[0];
        for record in [ACQUIRE_A, ACQUIRE_B, ACQUIRE_C, ACQUIRE_D] {
            let reference = self.one_of4(&[0, TARGET, ACTOR, ACTOR]);
            e.mem.set_u32(record, reference);
        }
        if self.flag4() {
            e.mem.set_u32(p + 0x64, ACQUIRE_A);
        }
        let saved = self.pick4(&[0, 1, ACQUIRE_A, ACQUIRE_B]);
        if saved != 1 {
            e.mem.set_u32(p + 0x68, saved);
        }
        // A next word of 1 would read the null object's vtable unaligned: an empty node instead.
        if e.mem.u32(p + 0x60) == 1 {
            e.mem.set_u32(p + 0x60, EMPTY_NODE);
        }
        if self.flag4() {
            e.mem.set_u32(p + 0x5c, ACQUIRE_C);
            let next = self.pick4(&[0, OBJECT_NODE]);
            e.mem.set_u32(p + 0x60, next);
        }
        e.mem.set_u32(OBJECT_NODE, ACQUIRE_D);
        let location = self.one_of4(&[0, TARGET, ACTOR, FORM]);
        e.mem.set_u32(p + 0x6c, location);
        let next = self.pick4(&[0, LOCATION_NODE]);
        e.mem.set_u32(p + 0x70, next);
        let location = self.one_of4(&[0, TARGET, ACTOR]);
        e.mem.set_u32(LOCATION_NODE, location);
        // `pGenericLocation`: a word that is no object and not on the null page becomes one (the clear
        // of a form reads its form id).
        let location = e.mem.u32(p + 0x44);
        if location >= 0xff0 && !self.objects.contains(&location) {
            let location = self.one_of4(&[0, TARGET, ACTOR, FORM]);
            e.mem.set_u32(p + 0x44, location);
        }
        let record = self.one_of4(&[0, OTHER]);
        e.mem.set_u32(p + 0x84, record);
        let cached = self.pick4(&[0, CACHED_VALUES]);
        e.mem.set_u32(p + 0x2c, cached);
        // The other process's cached values, which an actor's speed reads: its drawn word's low bit
        // tells whether it has them.
        let other = self.objects[5];
        let cached = if e.mem.u32(other + 0x2c) & 1 != 0 {
            CACHED_VALUES
        } else {
            0
        };
        e.mem.set_u32(other + 0x2c, cached);
        // The references: their processes, and sometimes the form ids the acquire lists' clear of
        // a form looks for.
        for (n, id) in [(1, 0x1002), (2, 0x1001), (6, 0x1003)] {
            let o = self.objects[n];
            if n != 6 {
                let process = self.one_of4(&[0, OTHER, PROCESS]);
                e.mem.set_u32(o + 0x68, process);
            }
            if self.flag4() {
                e.mem.set_u32(o + 0xc, id);
            }
        }
        // The running instance data (the record): the sandbox's location and the reference.
        let r = self.objects[7];
        let location = self.one_of4(&[0, TARGET, ACTOR]);
        e.mem.set_u32(r + 0x10, location);
        let reference = self.one_of4(&[0, TARGET]);
        e.mem.set_u32(r + 0x3c, reference);
        // The packages: the location's flag bit 4, the created flag, the flag 0x200000 and the
        // procedure of an unequip-all or a pursue.
        for o in [self.objects[3], self.objects[4]] {
            let word = e.mem.u16(o + 0x24);
            let word = if self.flag4() { word | 4 } else { word & !4 };
            e.mem.set_u16(o + 0x24, word);
            let mut flags = e.mem.u32(o + 0x1c);
            if self.next4() % 4 == 0 {
                flags |= 0x800;
            }
            if self.flag4() {
                flags |= 0x0020_0000;
            }
            e.mem.set_u32(o + 0x1c, flags);
            if e.mem.u8(o + 0x20) != 0xd && self.next4() % 3 == 0 {
                let procedure = self.pick4(&[4, 0x13]);
                e.mem.set_u8(o + 0x20, procedure as u8);
            }
        }
        // Last (nothing after reads the stream): more of the destinations' instance data case (42)
        // and location or target case (47) in rows 3 and 4 (package types 2 and 3), and the instance
        // data's reference more often a location, which no process targets, so its row tells that
        // case from the target's.
        for kind in [3, 4] {
            let row = LISTS + 0x10 + 0x20 * kind;
            for index in 0..5 {
                if self.next4() % 4 == 0 {
                    let procedure = self.pick4(&[42, 42, 47]);
                    e.mem.set_u32(row - 4 + 4 * index, procedure);
                }
            }
        }
        let reference = self.one_of4(&[0, TARGET, LOCATION, LOCATION]);
        e.mem.set_u32(r + 0x3c, reference);
    }

    /// The fifth part's doubles, slots and fields, from the fifth stream, made only in its own
    /// tests' worlds (after the other four parts', over some of their fields), so their worlds stay
    /// as they were.
    fn seed_part_5(&mut self, e: &mut Engine) {
        for page in [
            CONTROL_5,
            0x0102_3000,
            0x0108_8000,
            0x0101_d000,
            0x011c_d000,
            0x0101_e000,
            0x0108_4000,
            0x011a_4000,
        ] {
            if !e.mem.is_mapped(page) {
                e.map(page, 0x1000);
            }
        }
        for (k, (addr, answers)) in DOUBLES_5.iter().enumerate() {
            let block = block_5(k);
            for i in 0..8 {
                let answer = self.pick5(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            // A callee done in place since runs as itself (its answers still drawn, so the stream
            // stays).
            if IN_PLACE_5.contains(addr) || !stands_in(*addr) {
                continue;
            }
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
        // The reference's container changes, which the changes' tests (`Actor::HasObjects`,
        // `Actor::GetGoldAmount`, this family's) pass to their doubles; drawn from no stream.
        e.register_double(0x0041_8520, |_, _| ret(CHANGES_5));
        // The distance may be exactly `FLT_MAX` (the ambush's test) or past 3500 (the alarm's).
        let distance = block(double_index(0x0057_23b0));
        for i in 0..8 {
            let answer = self.pick5(&[0x7f7f_ffff, 0x4600_0000, 0x4140_0000, 0x7f80_0000]);
            if self.flag5() {
                e.mem.set_u32(distance + 4 + 4 * i, answer);
            }
        }
        // The package's initial target is a reference with a vtable (the guard calls its slots).
        let initial = block(double_index(0x0067_59e0));
        for i in 0..8 {
            let answer = self.one_of5(&[0, TARGET, ACTOR]);
            e.mem.set_u32(initial + 4 + 4 * i, answer);
        }
        for &slot in SLOTS_5 {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                let third = a.get(2).copied().unwrap_or(0);
                e.mem.set_u32(SLOT_LAST + slot, third);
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
            for &slot in SLOTS_5 {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answers: &[u32] = match slot {
                    0x144 | 0x148 | 0x1a0 | 0x218 | 0x21c | 0x35c | 0x4b4 | 0x80c => BOOLS,
                    0x20c => &[0, 0, PACKAGE, PACKAGE_B],
                    0x270 => &[0, RECORD],
                    0x514 => &[0, TARGET],
                    _ => UNREAD,
                };
                let answer = self.pick5(answers);
                e.mem.set_u32(vt + ANSWERS + slot, self.resolve(answer));
            }
            // The references' tests: an actor (0x100), dead (0x22c), the guard's state (0x214).
            if i == 1 || i == 2 || i == 6 {
                for (slot, answers) in [
                    (0x100, BOOLS),
                    (0x22c, &[0, 0, 1][..]),
                    (0x214, &[0, 4, 9, 1][..]),
                ] {
                    let answer = self.pick5(answers);
                    e.mem.set_u32(vt + ANSWERS + slot, answer);
                }
            }
            if i == 0 || i == 5 {
                for &(slot, body) in REAL_SLOTS_5 {
                    if self.flag5() {
                        e.mem.set_u32(vt + slot, body);
                    }
                }
            }
        }
        // The actors and the movers' actor (none: the null object) may open doors, so a request
        // filled for them asks their base nothing: the world's base forms hold no AI form at +0x30.
        for o in [0, self.objects[1], self.objects[2]] {
            let vt = e.mem.u32(o);
            e.mem.set_u32(vt + ANSWERS + 0x21c, 0);
        }
        // `Actor::AddFollower` (`008bc790`, this family's) tells the leader's slot 0x48; it answers
        // nothing and draws no answer, so the stream stays.
        e.register_double(VT_FN + 0x48, |_, _| ret(0));
        for i in 0..=COUNT {
            if (WITH_VTABLE..COUNT).contains(&i) {
                continue;
            }
            let o = if i < COUNT { self.objects[i] } else { 0 };
            let vt = e.mem.u32(o);
            e.mem.set_u32(vt + 0x48, VT_FN + 0x48);
        }
        // The globals.
        e.mem.set_f64(FLOAT_MAX, f64::from(f32::MAX));
        e.mem.set_f64(ALARM_DISTANCE, 3500.0);
        e.mem.set_f64(ROUNDS_FACTOR, 4.0);
        let rounds = self.pick5(&[0, 0x3e80_0000, 0x3f80_0000, 0x7f80_0001]);
        e.mem.set_u32(ROUNDS_SETTING + 4, rounds);
        let limit = self.pick5(&[0, 1, 5]);
        e.mem.set_u32(FOLLOW_SETTING + 4, limit);
        e.mem.set_u32(DESTINATION_RADIUS, 128.0f32.to_bits());
        e.mem.set_u32(TARGET_RADIUS, 30.0f32.to_bits());
        e.mem.set_u32(ONE_HOUR, 3600.0f32.to_bits());
        let key = self.one_of5(&[0, FORM]);
        e.mem.set_u32(KEY_FORM, key);
        let player = self.one_of5(&[0, ACTOR, TARGET, OTHER]);
        e.mem.set_u32(PLAYER, player);
        // The player's wake byte, so a wake shows.
        e.mem.set_u8(player + 0x658, 0);
        // The procedure lists: the destinations' cases, the radius's and the acquire's; the type
        // 0x1a's row.
        e.mem
            .set_u32(PROCEDURE_LISTS + 4 * 0x1a, LISTS + 0x10 + 0x20 * 5);
        for kind in 0..6 {
            let row = LISTS + 0x10 + 0x20 * kind;
            for index in 0..5 {
                let procedure = self.pick5(&[
                    0, 1, 2, 6, 9, 13, 27, 30, 31, 47, 47, 50, 54, 54, 0x33, 0x37,
                ]);
                e.mem.set_u32(row - 4 + 4 * index, procedure);
            }
        }
        // The packages: type, flags, procedure, location flags and acquire flags (+0x24), target.
        for o in [self.objects[3], self.objects[4]] {
            let kind = self.pick5(&[0xffff_ffff, 0, 1, 2, 3, 0x1a]);
            e.mem.set_u32(o + 0x18, kind);
            let mut flags = e.mem.u32(o + 0x1c) & !(0x804 | 0x1_0000);
            for bit in [4, 0x800, 0x1_0000] {
                if self.flag5() {
                    flags |= bit;
                }
            }
            e.mem.set_u32(o + 0x1c, flags);
            let procedure =
                self.pick5(&[0, 1, 2, 3, 6, 6, 6, 8, 0xe, 0x10, 0x13, 0x1a, 0x1c, 0xff]);
            e.mem.set_u8(o + 0x20, procedure as u8);
            let mut word = 0;
            for bit in [4, 0x100, 0x200, 0x400] {
                if self.flag5() {
                    word |= bit;
                }
            }
            e.mem.set_u16(o + 0x24, word);
            let target = self.one_of5(&[0, LOCATION, LOCATION]);
            e.mem.set_u32(o + 0x30, target);
            let location = self.pick5(&[0, 0, LOCATION_2]);
            e.mem.set_u32(o + 0x2c, location);
        }
        // The package location (its kind and reference) and the package target (kind, word, value).
        let kind = self.pick5(&[0, 0, 1]);
        e.mem.set_u8(LOCATION_2, kind as u8);
        let reference = self.one_of5(&[0, TARGET, ACTOR]);
        e.mem.set_u32(LOCATION_2 + 8, reference);
        let l = self.objects[8];
        let kind = self.pick5(&[0, 0, 1, 2, 3, 4]);
        e.mem.set_u32(l, kind);
        let word = self.one_of5(&[0, FORM, TARGET]);
        e.mem.set_u32(l + 4, word);
        // The processes: generic location, the embedded package's target, the location search's
        // object and type, the acquire object, the temporary objects list.
        for o in [self.objects[0], self.objects[5]] {
            let location = self.one_of5(&[0, TARGET]);
            e.mem.set_u32(o + 0x44, location);
            let reference = self.one_of5(&[0, TARGET, ACTOR]);
            e.mem.set_u32(o + 0xc, reference);
            for at in [0x84, 0x88, 0x8c] {
                let word = self.one_of5(&[0, 0, FORM, 0x1e]);
                e.mem.set_u32(o + at, word);
            }
            let acquire = self.one_of5(&[0, FORM]);
            e.mem.set_u32(o + 0x64, acquire);
            let head = self.pick5(&[0, ENTRY_5, ENTRY_5]);
            e.mem.set_u32(o + 0x74, head);
            let next = self.pick5(&[0, TEMP_NODE]);
            e.mem.set_u32(o + 0x78, next);
        }
        e.mem.set_u32(TEMP_NODE, ENTRY_5_B);
        e.mem.set_u32(TEMP_NODE + 4, 0);
        // The actors (and the form as a reference): flags, base form, process, the bytes at +0x104
        // and +0x18d and +0x20c (the player's); the location search's fields.
        for o in [self.objects[1], self.objects[2], self.objects[6]] {
            let flags = self.pick5(&[0, 0, 0x20, 0x800, 0x0004_0000]);
            e.mem.set_u32(o + 8, flags);
            let form = self.one_of5(&[FORM, FORM, RECORD, 0]);
            e.mem.set_u32(o + 0x20, form);
            let process = self.one_of5(&[0, OTHER, OTHER, PROCESS]);
            e.mem.set_u32(o + 0x68, process);
            for at in [0x104, 0x18d, 0x20c] {
                let byte = self.pick5(&[0, 0, 1]);
                e.mem.set_u8(o + at, byte as u8);
            }
            for at in [0x84, 0x88, 0x8c] {
                let word = self.one_of5(&[0, 0, FORM, 0x1e]);
                e.mem.set_u32(o + at, word);
            }
        }
        // The forms' types (a container, a light, a book, an acquirable type, other).
        for o in [self.objects[6], self.objects[7]] {
            let kind = self.pick5(&[0x15, 0x1b, 0x1e, 0x28, 0x2a, 0x30, 0x3c]);
            e.mem.set_u8(o + 4, kind as u8);
        }
        // The inventory item, the alarm list, the acquire entries.
        let object = self.one_of5(&[0, FORM, RECORD]);
        e.mem.set_u32(ITEM_5 + 8, object);
        let item = self.pick5(&[0, ALARM_ITEM, ALARM_ITEM]);
        e.mem.set_u32(NODE_5, item);
        let next = self.pick5(&[0, NODE_5_B]);
        e.mem.set_u32(NODE_5 + 4, next);
        e.mem.set_u32(NODE_5_B, ALARM_ITEM);
        e.mem.set_u32(NODE_5_B + 4, 0);
        let word = self.pick5(&[0, 2, 3, 0xffff_ffff]);
        e.mem.set_u32(ALARM_ITEM + 4, word);
        let reference = self.one_of5(&[TARGET, ACTOR]);
        e.mem.set_u32(ALARM_ITEM + 0xc, reference);
        for entry in [ENTRY_5, ENTRY_5_B] {
            let reference = self.one_of5(&[TARGET, ACTOR, FORM]);
            e.mem.set_u32(entry, reference);
            let form = self.one_of5(&[FORM, RECORD]);
            e.mem.set_u32(entry + 4, form);
            let state = self.pick5(&[0, 1, 1, 2]);
            e.mem.set_u32(entry + 0x18, state);
        }
        for (k, (addr, answers)) in OWNER_DOUBLES_5.iter().enumerate() {
            let block = block_5(DOUBLES_5.len() + k);
            for i in 0..8 {
                let answer = self.one_of5(answers);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            e.register_double(*addr, move |e, _| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
    }

    /// The alarm package's list in place (`006130e0`: its first node at +0x80 of the package): the
    /// cast's answers (the actor and the target) get the alarm list's first node, for the alarm's tests
    /// only (elsewhere their +0x84 is a location search's field). `Actor::GetClass` and
    /// `Actor::GetShouldAttackActor` run as themselves outside the reach tests: the base forms'
    /// classes (+0x130) are the class double's first two answers, the outside callees under the
    /// attack test are doubled ([`SHOULD_ATTACK_DOUBLES`], from the sixth stream, which the alarm's
    /// worlds do not use otherwise), the base forms' faction lists (+0x5c, the next node at +0x60)
    /// are empty, the other process as the player has no process of its own and the null object's
    /// vtable for an actor value owner, and as the actor's process no package data (+8: the
    /// package's clear under `Actor::EndInterruptPackage` deletes it), the player is no teammate of
    /// its own (+0x18d clear: the attack test of a teammate target asks again with the player as
    /// the target), and the exe's -1.0 is in place.
    fn seed_alarm_list(&mut self, e: &mut Engine) {
        let (item, next) = (e.mem.u32(NODE_5), e.mem.u32(NODE_5 + 4));
        for o in [self.objects[1], self.objects[2]] {
            e.mem.set_u32(o + 0x80, item);
            e.mem.set_u32(o + 0x84, next);
        }
        let class = block_of_5(0x0088_4350) + 4;
        for (k, o) in [self.objects[6], self.objects[7]].into_iter().enumerate() {
            let answer = e.mem.u32(class + 4 * k as u32);
            e.mem.set_u32(o + 0x130, answer);
        }
        for &(addr, answers) in SHOULD_ATTACK_DOUBLES {
            let answer = self.pick6(answers);
            e.register_double(addr, move |_, _| ret(answer));
        }
        for o in [self.objects[6], self.objects[7]] {
            e.mem.set_u32(o + 0x5c, 0);
            e.mem.set_u32(o + 0x60, 0);
        }
        let other = self.objects[5];
        e.mem.set_u32(other + 0x68, 0);
        e.mem.set_u32(other + 8, 0);
        let null_vtable = e.mem.u32(0);
        e.mem.set_u32(other + ACTOR_VALUE_OWNER, null_vtable);
        let player = e.mem.u32(PLAYER);
        if player != 0 {
            e.mem.set_u8(player + TEAMMATE, 0);
        }
        if !e.mem.is_mapped(DOUBLE_MINUS_ONE) {
            e.map(DOUBLE_MINUS_ONE & !0xfff, 0x1000);
        }
        e.mem.set_f64(DOUBLE_MINUS_ONE, -1.0);
    }

    /// The guard's run-once branch, made for about a third of the seeds (from the sixth stream, so
    /// the fifth stays as it was): the process's slot 0x20c answers a package of procedure 0xe and
    /// its slot 0x270 holds the null answer's body.
    fn seed_guard_run_once(&mut self, e: &mut Engine) {
        if self.pick6(&[0, 0, 1]) == 0 {
            return;
        }
        let vt = e.mem.u32(self.objects[0]);
        let package = self.one_of6(&[PACKAGE, PACKAGE_B]);
        e.mem.set_u32(vt + 0x20c, VT_FN + 0x20c);
        e.mem.set_u32(vt + ANSWERS + 0x20c, package);
        e.mem.set_u8(package + 0x20, 0xe);
        e.mem.set_u32(vt + 0x270, 0x00ac_bb70);
    }

    /// The acquire callback's inventory records, made for about half of the seeds (from the sixth
    /// stream): no acquire settings on either process (anything is wanted, type 0 is searched),
    /// every reference in the same space, a container for the first and third records with its
    /// changes and a count, and the inventory item with an extra list.
    fn seed_acquire_inventory(&mut self, e: &mut Engine) {
        if !self.flag6() {
            return;
        }
        for o in [self.objects[0], self.objects[5]] {
            e.mem.set_u32(o + 0x84, 0);
            e.mem.set_u32(o + 0x8c, 0);
        }
        let form = self.resolve(FORM);
        self.set_answers_6(e, 0x0057_5ca0, &[form]);
        // `HasContainer` runs as itself: the record is a container's base form.
        let record = self.resolve(RECORD);
        e.mem.set_u8(record + 4, CONTAINER_TYPE);
        self.set_answers_6(e, 0x004b_f220, &[CHANGES_6]);
        self.set_answers_6(e, 0x004c_8f30, &[4, 0, 7]);
        e.mem.set_u32(ITEM_5, ITEM_EXTRA_6);
        e.mem.set_u32(ITEM_EXTRA_6, ITEM_EXTRA_WORD_6);
    }

    /// The acquire callback's levelled base: both processes in acquire state 0 wanting an object
    /// ([`RECORD`]) and no type, so an actor reference whose base is another form asks for its
    /// levelled base. No picks: the sixth stream stays as it was.
    fn seed_acquire_levelled(&mut self, e: &mut Engine) {
        let record = self.resolve(RECORD);
        for o in [self.objects[0], self.objects[5]] {
            e.mem.set_u32(o + 0x28, 0);
            e.mem.set_u32(o + 0x84, record);
            e.mem.set_u32(o + 0x8c, 0);
        }
    }

    /// The missed packages' placements: the list the list constructor gives holds [`PACKAGE`]
    /// alone, of procedure 0 or 1 (from the sixth stream), its conditions true and its target the
    /// reference [`FORM`] (no flag 0x20 or 0x800, no actor, never the player, in a cell); neither
    /// package skips as the current one (no flags, no script package).
    fn seed_missed_placement(&mut self, e: &mut Engine) {
        self.set_answers_6(e, 0x00aa_3e40, &[BLOCK_6]);
        self.set_answers_6(e, 0x0096_a2d0, &[LIST_6]);
        self.set_answers_6(e, 0x0067_4dd0, &[0]);
        self.set_answers_6(e, 0x0068_0c30, &[1]);
        let package = self.resolve(PACKAGE);
        e.mem.set_u32(LIST_6, package);
        e.mem.set_u32(LIST_6 + 4, 0);
        for o in [package, self.resolve(PACKAGE_B)] {
            e.mem.set_u32(o + 0x1c, 0);
        }
        let procedure = u8::from(self.flag6());
        e.mem.set_u8(package + 0x20, procedure);
        e.mem.set_u32(package + 0x30, MISSED_TARGET_6);
        let reference = self.resolve(FORM);
        e.mem.set_u8(MISSED_TARGET_6, 0);
        e.mem.set_u32(MISSED_TARGET_6 + 4, reference);
        e.mem.set_u32(reference + 8, 0);
        let cell = self.resolve(LOCATION);
        e.mem.set_u32(reference + 0x40, cell);
        let vt = e.mem.u32(reference);
        e.mem.set_u32(vt + ANSWERS + 0x100, 0);
    }

    /// The activate's byte 8 branch, made for about half of the seeds (from the sixth stream): the
    /// process's acquire object is [`ACQUIRE_6`], whose reference (the actor) is kept (alive, slot
    /// 0x218 true), with its byte 8 set and byte 9 clear; its word at +0x3c marks the seed.
    fn seed_activate_byte_8(&mut self, e: &mut Engine) {
        if !self.flag6() {
            return;
        }
        let actor = self.objects[1];
        let vt = e.mem.u32(actor);
        e.mem.set_u32(vt + ANSWERS + 0x22c, 0);
        e.mem.set_u32(vt + ANSWERS + 0x218, 1);
        e.mem.set_u32(ACQUIRE_6, actor);
        e.mem.set_u32(ACQUIRE_6 + 4, 2);
        e.mem.set_u8(ACQUIRE_6 + 8, 1);
        e.mem.set_u8(ACQUIRE_6 + 9, 0);
        e.mem.set_u32(ACQUIRE_6 + 0xc, 1);
        e.mem.set_u32(ACQUIRE_6 + 0x3c, 1);
        e.mem.set_u32(self.objects[0] + 0x64, ACQUIRE_6);
    }

    /// Sets the answers of the sixth part's double at `addr` (cycled over its eight).
    fn set_answers_6(&mut self, e: &mut Engine, addr: u32, answers: &[u32]) {
        let k = DOUBLES_6
            .iter()
            .position(|(a, _)| *a == addr)
            .expect("a sixth part's double");
        for i in 0..8 {
            e.mem
                .set_u32(block_6(k) + 4 + 4 * i as u32, answers[i % answers.len()]);
        }
    }

    /// The escort follow's package save through the exe's body, made for about half of the seeds
    /// (from the sixth stream): both processes' slot 0x710 holds `009130f0`.
    fn seed_escort_save(&mut self, e: &mut Engine) {
        if self.flag6() {
            for o in [self.objects[0], self.objects[5]] {
                let vt = e.mem.u32(o);
                e.mem.set_u32(vt + 0x710, 0x0091_30f0);
            }
        }
    }

    fn next5(&mut self) -> u64 {
        self.rng5 ^= self.rng5 << 13;
        self.rng5 ^= self.rng5 >> 7;
        self.rng5 ^= self.rng5 << 17;
        self.rng5
    }

    fn pick5(&mut self, from: &[u32]) -> u32 {
        from[(self.next5() % from.len() as u64) as usize]
    }

    fn flag5(&mut self) -> bool {
        self.next5() & 1 != 0
    }

    fn one_of5(&mut self, from: &[u32]) -> u32 {
        let word = self.pick5(from);
        self.resolve(word)
    }

    /// The sixth part's doubles, slots and fields, from the sixth stream, made only in its own
    /// tests' worlds (over the fifth part's), so the other parts' worlds stay as they were.
    fn seed_part_6(&mut self, e: &mut Engine) {
        for page in [
            CONTROL_6,
            0x0101_1000,
            0x0101_3000,
            0x0103_0000,
            0x0101_7000,
            0x011c_3000,
        ] {
            if !e.mem.is_mapped(page) {
                e.map(page, 0x1000);
            }
        }
        // The null object as an actor (the activate's, with none) has a mover of its own, so the
        // pathing calls made on it (`Actor::SetPathfindingGoal`'s) write there and not into the
        // null object's fields (the process at +0x68 the activate's level test reads after them).
        e.mem.set_u32(NULL_MOVER, e.mem.u32(0));
        e.mem.set_u32(ACTOR_MOVER, NULL_MOVER);
        // `Actor::IsInFaction` (`008b8e90`, this family's) runs as itself: its base form's list test
        // (`0047ebf0`) takes its double, the answer the whole test had (no faction changes here).
        // `operator new` (`00401000`, the CRT's) runs as itself too: `MemoryManager::Allocate`
        // (`00aa3e40`) under it takes its double.
        for (k, (addr, answers)) in DOUBLES_6.iter().enumerate() {
            let addr = &match *addr {
                0x008b_8e90 => 0x0047_ebf0,
                0x0040_1000 => 0x00aa_3e40,
                addr => addr,
            };
            let block = block_6(k);
            for i in 0..8 {
                let answer = self.pick6(answers);
                let answer = self.resolve(answer);
                e.mem.set_u32(block + 4 + 4 * i, answer);
            }
            if CELL_REFS_NOW.contains(addr) || !stands_in(*addr) {
                continue;
            }
            e.register_double(*addr, move |e, a| {
                let n = e.mem.u32(block);
                e.mem.set_u32(block, n + 1);
                e.mem.set_u32(block + 0x24, a.first().copied().unwrap_or(0));
                e.mem.set_u32(block + 0x28, a.get(1).copied().unwrap_or(0));
                ret(e.mem.u32(block + 4 + 4 * (n % 8)))
            });
        }
        for &slot in SLOTS_6 {
            e.register_double(VT_FN + slot, move |e, a| {
                let n = e.mem.u32(SLOT_COUNTS + slot);
                let third = a.get(2).copied().unwrap_or(0);
                e.mem.set_u32(SLOT_LAST + slot, third);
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
            for &slot in SLOTS_6 {
                e.mem.set_u32(vt + slot, VT_FN + slot);
                let answers: &[u32] = match slot {
                    0x34c => &[0x101, 0x100, 0x102],
                    0x294 => &[0, FORM, TARGET],
                    _ => UNREAD,
                };
                let answer = self.pick6(answers);
                e.mem.set_u32(vt + ANSWERS + slot, self.resolve(answer));
            }
            // The references: the point (slot 0x29c) and the goal's words (slot 0x298), their
            // tests (0x100 an actor, 0x218, 0x22c dead).
            if i == 1 || i == 2 || i == 6 {
                e.mem.set_u32(vt + ANSWERS + 0x29c, POINT_6);
                let first = self.one_of6(&[0, LOCATION, TARGET]);
                e.mem.set_u32(vt + ANSWERS + 0x298, first);
                for (slot, answers) in [(0x100, BOOLS), (0x218, BOOLS), (0x22c, &[0, 0, 1][..])] {
                    let answer = self.pick6(answers);
                    e.mem.set_u32(vt + ANSWERS + slot, answer);
                }
            }
            if i == 0 || i == 5 {
                for &(slot, body) in REAL_SLOTS_6 {
                    if self.flag6() {
                        e.mem.set_u32(vt + slot, body);
                    }
                }
            }
        }
        // The globals.
        e.mem.set_f64(GUARD_RADIUS_FACTOR, 0.5);
        e.mem.set_u32(GUARD_RADIUS_MINIMUM, 15.0f32.to_bits());
        let limit = self.pick6(&[0, 0, 0x4280_0000, 0x7f80_0001]);
        e.mem.set_u32(PATROL_WALK_DISTANCE, limit);
        e.mem.set_u32(DOOR_PATH_LIMIT, 4096.0f32.to_bits());
        e.mem.set_u32(ACTIVATE_WAIT, 300.0f32.to_bits());
        e.mem.set_u32(DOOR_SEARCH_RADIUS, 1000.0f32.to_bits());
        e.mem.set_u32(FLOAT_MAX_32, f32::MAX.to_bits());
        let handler = self.one_of6(&[OTHER, FORM]);
        e.mem.set_u32(DATA_HANDLER, handler);
        let radius = self.pick6(&FLOATS[..4]);
        e.mem.set_u32(ACQUIRE_RADIUS_SETTING + 4, radius);
        let marker = self.one_of6(&[0, FORM, RECORD]);
        e.mem.set_u32(ACTIVATE_DONE_FORM, marker);
        // The lists the list constructor gives: one or two packages, or the empty one.
        let first = self.one_of6(&[PACKAGE, PACKAGE_B, PACKAGE]);
        e.mem.set_u32(LIST_6, first);
        let next = self.pick6(&[0, NODE_6, NODE_6]);
        e.mem.set_u32(LIST_6 + 4, next);
        let second = self.one_of6(&[PACKAGE_B, PACKAGE]);
        e.mem.set_u32(NODE_6, second);
        e.mem.set_u32(NODE_6 + 4, 0);
        e.mem.set_u32(LIST_6_EMPTY, 0);
        e.mem.set_u32(LIST_6_EMPTY + 4, 0);
        // The followers extra's list (its word at +0xc): one or two followers, or none.
        let list = self.pick6(&[0, FOLLOWER_NODE_6, FOLLOWER_NODE_6]);
        e.mem.set_u32(FOLLOWERS_6 + 0xc, list);
        let follower = self.one_of6(&[ACTOR, TARGET, PACKAGE, 0]);
        e.mem.set_u32(FOLLOWER_NODE_6, follower);
        let next = self.pick6(&[0, FOLLOWER_NODE_6_B]);
        e.mem.set_u32(FOLLOWER_NODE_6 + 4, next);
        let follower = self.one_of6(&[TARGET, ACTOR, OTHER]);
        e.mem.set_u32(FOLLOWER_NODE_6_B, follower);
        e.mem.set_u32(FOLLOWER_NODE_6_B + 4, 0);
        // The inventory item (its extra list, object), the changes and their list, the point.
        let extra = self.pick6(&[0, ITEM_LIST_6]);
        e.mem.set_u32(ITEM_6, extra);
        let object = self.one_of6(&[FORM, RECORD]);
        e.mem.set_u32(ITEM_6 + 8, object);
        let first = self.one_of6(&[0, TARGET]);
        e.mem.set_u32(ITEM_LIST_6, first);
        // The changes' list's first node is at +4 of it (`00717e50`).
        e.mem.set_u32(CHANGES_LIST_6 + 4, CHANGE_6);
        e.mem.set_u32(CHANGES_LIST_6 + 8, 0);
        let object = self.one_of6(&[FORM, RECORD, 0]);
        e.mem.set_u32(CHANGE_6 + 4, object);
        for at in 0..3 {
            let word = self.pick6(&FLOATS[..5]);
            e.mem.set_u32(POINT_6 + 4 * at, word);
        }
        // The package location (generic kinds too) and the processes' generic locations.
        let kind = self.pick6(&[0, 2, 3, 4, 4, 5, 5, 6]);
        e.mem.set_u8(LOCATION_2, kind as u8);
        for o in [self.objects[0], self.objects[5]] {
            let head = self.one_of6(&[0, 0, TARGET]);
            e.mem.set_u32(o + 0x6c, head);
            e.mem.set_u32(o + 0x70, 0);
            let temp = self.one_of6(&[0, ACTOR]);
            e.mem.set_u32(o + 0x7c, temp);
            e.mem.set_u32(o + 0x80, 0);
            let date = self.pick6(&[0, 3, 0x8000_0001]);
            e.mem.set_u32(o + 0x24, date);
            let left = self.pick6(&[0, 1, 5]);
            e.mem.set_u32(o + 0x58, left);
        }
        // The acquire object: its reference, amount, count and bytes +8 and +9.
        for o in [self.objects[0], self.objects[5]] {
            let object = self.pick6(&[0, ENTRY_5, ENTRY_5_B]);
            e.mem.set_u32(o + 0x64, object);
        }
        for entry in [ENTRY_5, ENTRY_5_B] {
            let amount = self.pick6(&[0, 1, 2]);
            e.mem.set_u32(entry + 4, amount);
            let bytes = self.pick6(&[0, 1, 0x100, 0x101]);
            e.mem.set_u16(entry + 8, bytes as u16);
            let count = self.pick6(&[1, 2, 5]);
            e.mem.set_u32(entry + 0xc, count);
        }
        // The processes' levels (+0x28: the acquire states 0 to 3 count).
        for o in [self.objects[0], self.objects[5]] {
            let state = self.pick6(&[0, 2, 3, 4, 0xffff_ffff]);
            e.mem.set_u32(o + 0x28, state);
        }
        // The process's acquire settings (+0x84 the object, +0x8c the type, +0x90 the faction).
        for o in [self.objects[0], self.objects[5]] {
            let object = self.one_of6(&[0, 0, FORM, RECORD]);
            e.mem.set_u32(o + 0x84, object);
            let kind = self.pick6(&[0, 0, 2, 0x1b, 0x1e, 5]);
            e.mem.set_u32(o + 0x8c, kind);
            let faction = self.one_of6(&[0, FORM]);
            e.mem.set_u32(o + 0x90, faction);
        }
        // The packages' word at +0x68 (a process, as a reference's, when a list hands a package over
        // as a follower).
        for o in [self.objects[3], self.objects[4]] {
            let process = self.one_of6(&[0, OTHER]);
            e.mem.set_u32(o + 0x68, process);
        }
        // The base forms' types (a book, a light, a valued one, a container, other).
        for o in [self.objects[6], self.objects[7]] {
            let kind = self.pick6(&[0x19, 0x1b, 0x1e, 0x27, 0x28, 0x2a]);
            e.mem.set_u8(o + 4, kind as u8);
        }
    }

    fn next6(&mut self) -> u64 {
        self.rng6 ^= self.rng6 << 13;
        self.rng6 ^= self.rng6 >> 7;
        self.rng6 ^= self.rng6 << 17;
        self.rng6
    }

    fn pick6(&mut self, from: &[u32]) -> u32 {
        from[(self.next6() % from.len() as u64) as usize]
    }

    fn flag6(&mut self) -> bool {
        self.next6() & 1 != 0
    }

    fn one_of6(&mut self, from: &[u32]) -> u32 {
        let word = self.pick6(from);
        self.resolve(word)
    }

    fn next4(&mut self) -> u64 {
        self.rng4 ^= self.rng4 << 13;
        self.rng4 ^= self.rng4 >> 7;
        self.rng4 ^= self.rng4 << 17;
        self.rng4
    }

    fn pick4(&mut self, from: &[u32]) -> u32 {
        from[(self.next4() % from.len() as u64) as usize]
    }

    fn flag4(&mut self) -> bool {
        self.next4() & 1 != 0
    }

    fn one_of4(&mut self, from: &[u32]) -> u32 {
        let word = self.pick4(from);
        self.resolve(word)
    }

    fn next3(&mut self) -> u64 {
        self.rng3 ^= self.rng3 << 13;
        self.rng3 ^= self.rng3 >> 7;
        self.rng3 ^= self.rng3 << 17;
        self.rng3
    }

    fn pick3(&mut self, from: &[u32]) -> u32 {
        from[(self.next3() % from.len() as u64) as usize]
    }

    fn flag3(&mut self) -> bool {
        self.next3() & 1 != 0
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

    fn flag2(&mut self) -> bool {
        self.next2() & 1 != 0
    }

    fn one_of2(&mut self, from: &[u32]) -> u32 {
        let word = self.pick2(from);
        self.resolve(word)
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

    /// The process, then `n` seeded words.
    fn process_and(&mut self, n: usize) -> Vec<u32> {
        let mut words = vec![self.process()];
        for _ in 0..n {
            words.push(self.word());
        }
        words
    }

    /// The process and an actor (or none, or a form that is not one).
    fn process_actor(&mut self) -> Vec<u32> {
        let actor = self.one_of(&[0, ACTOR, ACTOR, TARGET]);
        vec![self.process(), actor]
    }

    /// The process, an actor and a package (or none).
    fn process_actor_package(&mut self) -> Vec<u32> {
        let actor = self.one_of(&[0, ACTOR, ACTOR]);
        let package = self.one_of(&[0, PACKAGE, PACKAGE, PACKAGE_B]);
        vec![self.process(), actor, package]
    }

    /// A door (or another reference, or none) and an actor (or none).
    fn door_actor(&mut self) -> Vec<u32> {
        let door = self.one_of(&[0, TARGET, TARGET, ACTOR]);
        let actor = self.one_of(&[0, ACTOR, ACTOR, TARGET]);
        vec![door, actor]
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
            .family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family(&AI_QUERIES)
            .family(&CRT)
            .ignore_calls(IN_PLACE)
            .goes_by_address(BY_ADDRESS)
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| {
                let mut w = World::new(e, case.word(0));
                words(&mut w)
            })
    }
}

#[test]
fn lock_map() {
    let buckets = |w: &mut World| {
        let buckets = w.pick(&[0, 1, 0x25, 0x400]);
        vec![w.objects[9], buckets]
    };
    Diff::new(entry!(0x0091_37b0, low_process::lock_map_construct(Ptr, u32) -> Ptr))
        .in_world(&FEW, buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x0091_3810, low_process::lock_map_base_construct(Ptr, u32) -> Ptr))
        .in_world(&FEW, buckets)
        .run()
        .assert_same();
    Diff::new(entry!(0x0091_3880, low_process::lock_map_destructor(Ptr)))
        .in_world(&FEW, |w| vec![w.objects[9]])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_38e0,
        low_process::lock_map_base_destructor(Ptr)
    ))
    .in_world(&FEW, |w| vec![w.objects[9]])
    .run()
    .assert_same();
    let flags = |w: &mut World| {
        let flags = w.pick(&[0, 1, 2, 3]);
        vec![w.objects[9], flags]
    };
    Diff::new(entry!(
        0x0091_37e0,
        low_process::lock_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .in_world(&MANY, flags)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_3980,
        low_process::lock_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .in_world(&MANY, flags)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_3910,
        low_process::lock_map_delete_item(Ptr, u32)
    ))
    .in_world(&FEW, |w| vec![w.objects[9], w.objects[7]])
    // The lock data's constructor, which the typed version does in place.
    .ignore_calls(&[0x0091_3950])
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_3950, low_process::lock_data_construct(Ptr, u32) -> Ptr))
        .in_world(&FEW, |w| w.process_and(1))
        .run()
        .assert_same();
}

#[test]
fn dates_flags_and_timers() {
    Diff::new(entry!(0x0090_76a0, low_process::processed_day(Ptr) -> u32))
        .in_world(&FEW, |w| w.process_and(0))
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_76c0, low_process::processed_month(Ptr) -> u32))
        .in_world(&FEW, |w| w.process_and(0))
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_76e0, low_process::processed_year(Ptr) -> u32))
        .in_world(&FEW, |w| w.process_and(0))
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_ac20, low_process::set_flag_40(Ptr, u8)))
        .in_world(&MANY, |w| {
            let set = w.pick(&[0, 1, 2, 0x100, 0xff]);
            vec![w.process(), set]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_7620,
        low_process::mod_essential_down_timer(Ptr)
    ))
    .in_world(&MANY, |w| w.process_and(0))
    // A difference of two NaNs: SSE keeps the first one's payload, x87 the larger one's. Only
    // here, in the tracked damage's sum and in the blocked time's difference: every other Diff
    // compares NaN-looking words exactly.
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_34c0,
        low_process::mod_tracked_damage(Ptr, u32, f32)
    ))
    .in_world(&MOST, |w| {
        let actor = w.one_of(&[0, ACTOR, TARGET]);
        let amount = w.pick(FLOATS);
        vec![w.process(), actor, amount]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_1ae0, low_process::float_zero(Ptr, u32, u32) -> f32))
        .in_world(&FEW, |w| w.process_and(2))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_2150,
        low_process::process_movement_blocked(Ptr, u32)
    ))
    .in_world(&MOST, |w| w.process_actor())
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn procedure_steps() {
    Diff::new(entry!(
        0x0090_8f40,
        low_process::process_avoid_area(Ptr, u32)
    ))
    .in_world(&FEW, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_1ed0,
        low_process::process_summon_creature_defend(Ptr, u32)
    ))
    .in_world(&FEW, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_2960,
        low_process::process_patrol_start_at_ref_behavior(Ptr, u32, Ptr)
    ))
    .in_world(&MANY, |w| {
        let mut words = w.process_and(1);
        words.push(w.objects[7]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_dc10,
        low_process::enter_combat(
            Ptr, u32, u32, u32, u32, u32, u8, u32, u8, u32, u8, u32, u8, u32
        ) -> bool
    ))
    .in_world(&FEW, |w| {
        let mut words = w.process_actor();
        for _ in 0..12 {
            words.push(w.word());
        }
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_8e90, low_process::process_use_item_at(Ptr, Ptr) -> bool))
        .in_world(&MOST, |w| w.process_actor())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_9d00,
        low_process::process_flee_non_combat(Ptr, Ptr)
    ))
    .in_world(&MOST, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_22e0, low_process::process_patrol_init(Ptr, Ptr, Ptr) -> bool))
        .in_world(&MANY, |w| {
            let mut words = w.process_actor();
            words.push(w.objects[7]);
            words
        })
        .ignore_calls(&[NI_POINTER_GET])
        .run()
        .assert_same();
}

#[test]
fn targets_and_locations() {
    Diff::new(entry!(0x0091_1e80, low_process::set_target(Ptr, Ptr)))
        .in_world(&MANY, |w| {
            let target = w.one_of(&[0, TARGET, ACTOR]);
            vec![w.process(), target]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_8bf0, low_process::set_target_for_package(Ptr, Ptr) -> bool))
        .in_world(&MANY, |w| w.process_actor())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_8c50,
        low_process::set_location_for_package(Ptr, Ptr, u8) -> u32
    ))
    .in_world(&MANY, |w| {
        let mut words = w.process_actor();
        let second = w.pick(&[0, 1, 2, 0x100]);
        words.push(second);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_a130,
        low_process::current_package_location(Ptr, u32, u32) -> u32
    ))
    .in_world(&MANY, |w| {
        let out = w.objects[9];
        let actor = w.one_of(&[0, ACTOR]);
        vec![w.process(), out, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn damage_modifiers() {
    Diff::new(entry!(0x0090_74f0, low_process::damage_modifier(Ptr, u8) -> f64))
        .in_world(&FEW, |w| {
            let code = w.pick(&[0, 0x10, 0x110]);
            vec![w.process(), code]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_7460,
        low_process::damage_mod_actor_value(Ptr, u32, u32, f32)
    ))
    .in_world(&MOST, |w| {
        let actor = w.one_of(&[0, ACTOR]);
        let code = w.pick(&[0x10, 0x10, 0x11, 0x110]);
        let amount = w.pick(FLOATS);
        vec![w.process(), actor, code, amount]
    })
    .run()
    .assert_same();
}

#[test]
fn packages() {
    Diff::new(entry!(0x0090_cfa0, low_process::is_wandering(Ptr) -> bool))
        .in_world(&MANY, |w| w.process_and(0))
        .run()
        .assert_same();
    Diff::new(entry!(0x0091_3460, low_process::is_package_done(Ptr, u32) -> bool))
        .in_world(&MANY, |w| w.process_and(1))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_78d0,
        low_process::should_use_combat_controller_for_package(Ptr, Ptr, u8) -> bool
    ))
    .in_world(&MOST, |w| {
        let package = w.one_of(&[PACKAGE, PACKAGE_B]);
        let flag = w.pick(&[0, 1, 2, 0x100]);
        vec![w.process(), package, flag]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_7960,
        low_process::should_stop_combat_controller_to_finish_package(Ptr, u32, u32) -> bool
    ))
    .in_world(&MOST, |w| {
        let package = w.one_of(&[PACKAGE, PACKAGE_B]);
        let index = w.pick(&[0xffff_ffff, 0, 1, 2, 3]);
        vec![w.process(), package, index]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_7840,
        low_process::check_and_start_combat_controller_for_package(Ptr, Ptr, Ptr, u8) -> bool
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor_package();
        let flag = w.pick(&[0, 1, 2]);
        words.push(flag);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_35a0,
        low_process::change_package(Ptr, Ptr, Ptr)
    ))
    .in_world(&MOST, |w| w.process_actor_package())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_3510,
        low_process::start_new_package(Ptr, Ptr, Ptr)
    ))
    .in_world(&MOST, |w| w.process_actor_package())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_79f0,
        low_process::update_package_target_for_combat(Ptr, u32, u32) -> bool
    ))
    .in_world(&MOST, |w| w.process_actor_package())
    .run()
    .assert_same();
}

#[test]
fn doors() {
    Diff::new(entry!(0x0090_d570, low_process::unlock_door(Ptr, Ptr) -> bool))
        .in_world(&MOST, |w| w.door_actor())
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_d480, low_process::lock_door(Ptr, Ptr) -> bool))
        .in_world(&MOST, |w| w.door_actor())
        .run()
        .assert_same();
}

#[test]
fn targets_greetings_and_schedules() {
    Diff::new(entry!(0x0090_a070, low_process::reset_target(Ptr)))
        .in_world(&MOST, |w| w.process_and(0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_3630,
        low_process::package_done(Ptr, Ptr, Ptr)
    ))
    .in_world(&MANY, |w| w.process_actor_package())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_36b0,
        low_process::process_greet(Ptr, Ptr, Ptr, u32, u32, u32, u8)
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor();
        words.push(w.objects[9]);
        for _ in 0..3 {
            words.push(w.word());
        }
        let say_to = w.pick(&[0, 1, 2, 0x100]);
        words.push(say_to);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_19b0,
        low_process::add_to_procedure_index_running(Ptr, Ptr, u32)
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor();
        let delta = w.pick(&[0, 1, 2, 0xffff_ffff, 0x8000_0000]);
        words.push(delta);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_7700,
        low_process::set_current_package_from_schedule(Ptr, Ptr) -> bool
    ))
    .in_world(&MOST, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_c360,
        low_process::update_buffer(Ptr, Ptr, f32)
    ))
    .in_world(&MANY_TURNS, |w| {
        let actor = w.one_of(&[0, ACTOR, TARGET]);
        let time = w.pick(&[
            0x4561_0000,
            0x4561_0001,
            0x4580_0000,
            0,
            0x7fc0_0000,
            0xc561_0000,
        ]);
        vec![w.process(), actor, time]
    })
    .run()
    .assert_same();
}

#[test]
fn patrols_copies_and_clears() {
    Diff::new(entry!(
        0x0091_0b30,
        low_process::clear_current_data_for_process(Ptr, u32)
    ))
    .in_world(&MANY, |w| w.process_and(1))
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    // The waits' differences of two floats: SSE keeps the first NaN's payload, x87 the larger one's.
    Diff::new(entry!(0x0091_21e0, low_process::process_patrol(Ptr, Ptr)))
        .in_world(&MOST, |w| w.process_actor())
        .ignore_calls(&[NI_POINTER_GET])
        .allow_nan_payloads()
        .stack_bytes(REQUEST_BYTES)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_2990,
        low_process::process_patrol_at_ref(Ptr, Ptr, Ptr, f32) -> f32
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor();
        words.push(w.objects[7]);
        let time = w.pick(FLOATS);
        words.push(time);
        words
    })
    .ignore_calls(&[NI_POINTER_GET])
    .allow_nan_payloads()
    .stack_bytes(REQUEST_BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_2340,
        low_process::process_patrol_start_travel_to_next_ref(Ptr, Ptr, Ptr)
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor();
        words.push(w.objects[7]);
        words
    })
    .ignore_calls(&[NI_POINTER_GET])
    .stack_bytes(REQUEST_BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_7510, low_process::copy_level(Ptr, Ptr)))
        .in_world(&MANY, |w| vec![w.process(), w.objects[5]])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_e600,
        low_process::objects_to_acquire_construct(Ptr) -> Ptr
    ))
    .in_world(&FEW, |w| vec![w.objects[9]])
    .run()
    .assert_same();
}

#[test]
fn acquire_lists_procedures_and_loads() {
    Diff::new(entry!(0x0090_70a0, low_process::release_acquire_data(Ptr)))
        .in_world(&MANY, |w| vec![w.process()])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_cc10,
        low_process::clear_object_from_acquire_list(Ptr, u32)
    ))
    .in_world(&MOST, |w| {
        let reference = w.one_of(&[0, TARGET, ACTOR, ACTOR, FORM]);
        vec![w.process(), reference]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_cdc0,
        low_process::clear_form_from_acquire_list(Ptr, u32)
    ))
    .in_world(&MOST, |w| {
        let form = w.pick(&[0x1001, 0x1002, 0x1002, 0x1003, 7]);
        vec![w.process(), form]
    })
    .run()
    .assert_same();
    // The time delta's float steps: SSE keeps the first NaN's payload, x87 the larger one's.
    Diff::new(entry!(0x0090_7260, low_process::get_time_delta(Ptr, u32) -> f32))
        .in_world(&MOST, |w| w.process_and(1))
        .allow_nan_payloads()
        .run()
        .assert_same();
    // The translation asks `GetTimeDelta` (and through it the form for an id) and drops its answer;
    // the typed version does not ask it.
    Diff::new(entry!(0x0090_9c90, low_process::process_flee(Ptr, u32)))
        .in_world(&MANY, |w| w.process_actor())
        .ignore_calls(&[0x0090_7260, QUIET])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_dc60,
        low_process::process_pursue(Ptr, u32, u32, u32, u32)
    ))
    .in_world(&MOST, |w| {
        let mut words = w.process_actor();
        for _ in 0..3 {
            words.push(w.word());
        }
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_9320,
        low_process::process_remove_worn(Ptr, u32, u8)
    ))
    .in_world(&MOST_TURNS, |w| {
        let mut words = w.process_actor();
        let advance = w.pick(&[0, 1, 0x100]);
        words.push(advance);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_1f00, low_process::process_sandbox(Ptr, Ptr)))
        .in_world(&MOST, |w| w.process_actor())
        .ignore_calls(&[NI_POINTER_GET])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_f3f0,
        low_process::current_destination_world_space(Ptr, Ptr) -> u32
    ))
    .in_world(&MOST, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_f0e0,
        low_process::current_destination_cell(Ptr, Ptr) -> u32
    ))
    .in_world(&MOST, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_0250,
        low_process::init_load_game(Ptr, u32, u32, u32)
    ))
    .in_world(&MANY, |w| w.process_and(3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_0820,
        low_process::init_load_game_buffer(Ptr, u32)
    ))
    .in_world(&MOST_TURNS, |w| w.process_and(1))
    // The embedded package's typed `InitLoadGame_ov2` reads flag 0 (`008c6b00`) in place.
    .ignore_calls(&[0x008c_6b00])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_30f0,
        low_process::save_package_to_extra_data(Ptr, Ptr)
    ))
    .in_world(&MOST, |w| w.process_actor())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_3250,
        low_process::load_package_from_extra_data(Ptr, Ptr)
    ))
    .in_world(&MOST, |w| w.process_actor())
    // The translation reads the embedded package through the leaf `00559450`, the typed version in
    // place (the first part's functions call that leaf themselves, so it is not in `IN_PLACE`).
    .ignore_calls(&[0x0055_9450])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

/// The bytes of the travel's `PathingRequest` on the stack (0xb4): the Diffs that reach it compare all
/// of them behind the stack word `SetPathfindingGoal` gets, so its stores at +0x8c, +0x99 and +0x9c
/// show (64 bytes are compared by default).
const REQUEST_BYTES: u32 = 0xb4;

/// Runs the translation at `addr` in each seed's world and counts the seeds whose `check` says each
/// branch was taken; every branch must be taken by one. `seen` is the answer, the call's words, then
/// the process's `pTarget`, `fTrackedDamage`, the patrol data's time waited (the record's +8) and the
/// acquire and saved acquire records as they were before the call.
fn reaches(
    addr: u32,
    seeds: &[u32],
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32]) -> Vec<bool>,
) {
    let mut taken = vec![0u32; branches.len()];
    for &seed in seeds {
        let mut e = Engine::new_untyped_for_test();
        REACHING.with(|r| r.set(true));
        let mut w = World::new(&mut e, seed);
        REACHING.with(|r| r.set(false));
        let args = words(&mut w);
        let before = [
            w.process() + 0x40,
            w.process() + 0xac,
            w.objects[7] + 8,
            w.process() + 0x64,
            w.process() + 0x68,
        ]
        .map(|at| e.mem.u32(at));
        let answer = e.call(addr, &args).eax;
        let mut seen = vec![answer];
        seen.extend_from_slice(&args);
        seen.extend_from_slice(&before);
        for (n, hit) in taken.iter_mut().zip(check(&e, &seen)) {
            *n += u32::from(hit);
        }
    }
    for (name, n) in branches.iter().zip(&taken) {
        assert!(*n > 0, "{addr:08x}: no seed reaches \"{name}\": {taken:?}");
    }
}

/// The worlds the seeds make reach the deep branches, checked on the translations (so a change to
/// the world that loses one shows here, not as a weaker comparison). `seen` is the answer, then the
/// call's words.
#[test]
fn the_seeds_reach_every_branch() {
    reaches(
        0x0091_34c0,
        &MOST,
        |w| {
            let actor = w.one_of(&[0, ACTOR, TARGET]);
            let amount = w.pick(FLOATS);
            vec![w.process(), actor, amount]
        },
        &[
            "no actor",
            "slot no, byte no: unchanged",
            "added: the sum stored",
        ],
        |e, seen| {
            let actor = seen[2];
            let before = seen[5];
            let after = e.mem.u32(seen[1] + 0xac);
            // The actor's slot 0x360 is always a stand-in here: its answer's low byte.
            let adds = actor != 0
                && (e.mem.u8(e.mem.u32(actor) + ANSWERS + 0x360) != 0
                    || e.mem.u8(actor + 0x18d) != 0);
            let sum =
                (f64::from(f32::from_bits(before)) + f64::from(f32::from_bits(seen[3]))) as f32;
            let stored = after == sum.to_bits() || (sum.is_nan() && f32::from_bits(after).is_nan());
            vec![
                actor == 0,
                actor != 0 && !adds && after == before,
                adds && stored,
            ]
        },
    );
    reaches(
        0x0091_2150,
        &MOST,
        |w| w.process_actor(),
        &["moves on", "stops", "moves on: exactly at the limit"],
        |e, _| {
            let elapsed = f64::from(f32::from_bits(last_answer(e, 0x0040_8840)));
            let at_limit = elapsed == e.mem.f64(BLOCKED_TIME_LIMIT);
            vec![
                calls(e, 0x0067_4d70) > 0,
                calls(e, 0x009d_d0a0) > 0,
                at_limit && calls(e, 0x0067_4d70) > 0,
            ]
        },
    );
    reaches(
        0x0090_8e90,
        &MOST,
        |w| w.process_actor(),
        &["back", "on", "neither"],
        |e, seen| {
            // The exe's body in the slot (about half the seeds) moves the index without the stand-in
            // counting: only the stand-in's seeds count here.
            let stand_in = e.mem.u32(e.mem.u32(seen[1]) + 0x288) == VT_FN + 0x288;
            let moved = slot_calls(e, 0x288) > 0;
            vec![
                moved && slot_last(e, 0x288) == 0xffff_ffff,
                moved && slot_last(e, 0x288) == 1,
                stand_in && !moved,
            ]
        },
    );
    reaches(
        0x0090_9d00,
        &MOST,
        |w| w.process_actor(),
        &[
            "measured",
            "no target",
            "measured: the target the package's slots set",
        ],
        |e, seen| {
            vec![
                calls(e, 0x0057_23b0) > 0,
                calls(e, 0x0057_23b0) == 0 && slot_calls(e, 0x13c) > 0,
                seen[3] == 0 && e.mem.u32(seen[1] + 0x40) != 0 && calls(e, 0x0057_23b0) > 0,
            ]
        },
    );
    reaches(
        0x0091_22e0,
        &MANY,
        |w| {
            let mut words = w.process_actor();
            words.push(w.objects[7]);
            words
        },
        &["fails", "travels"],
        |e, _| vec![calls(e, 0x009f_3390) == 0, calls(e, 0x009f_3390) > 0],
    );
    reaches(
        0x0090_78d0,
        &MOST,
        |w| {
            let package = w.one_of(&[PACKAGE, PACKAGE_B]);
            let flag = w.pick(&[0, 1, 2, 0x100]);
            vec![w.process(), package, flag]
        },
        &["used", "not used"],
        |_, seen| vec![seen[0] & 0xff != 0, seen[0] & 0xff == 0],
    );
    reaches(
        0x0090_7960,
        &MOST,
        |w| {
            let package = w.one_of(&[PACKAGE, PACKAGE_B]);
            let index = w.pick(&[0xffff_ffff, 0, 1, 2, 3]);
            vec![w.process(), package, index]
        },
        &["stops", "goes on"],
        |_, seen| vec![seen[0] & 0xff != 0, seen[0] & 0xff == 0],
    );
    reaches(
        0x0090_7840,
        &MOST,
        |w| {
            let mut words = w.process_actor_package();
            let flag = w.pick(&[0, 1, 2]);
            words.push(flag);
            words
        },
        &["combat"],
        |_, seen| vec![seen[0] & 0xff != 0],
    );
    reaches(
        0x0091_35a0,
        &MOST,
        |w| w.process_actor_package(),
        &["script", "topic"],
        |e, _| vec![calls(e, 0x005a_c1e0) > 0, slot_calls(e, 0x2a4) > 0],
    );
    reaches(
        0x0090_79f0,
        &MOST,
        |w| w.process_actor_package(),
        &["started", "next", "failed"],
        |e, seen| {
            vec![
                calls(e, 0x009f_2ba0) > 0 && calls(e, 0x0041_cab0) > 0,
                calls(e, 0x009f_2ea0) > 0 && calls(e, 0x0041_cab0) > 0,
                calls(e, 0x0042_12b0) > 0 && seen[0] & 0xff == 0,
            ]
        },
    );
    reaches(
        0x0090_d570,
        &MOST,
        |w| w.door_actor(),
        &["unlocked", "public"],
        |e, _| vec![calls(e, 0x0056_92a0) > 0, calls(e, 0x0043_a210) > 0],
    );
    reaches(
        0x0090_d480,
        &MOST,
        |w| w.door_actor(),
        &["world space", "cell", "locked", "private"],
        |e, _| {
            vec![
                calls(e, 0x0043_a320) > 0,
                calls(e, 0x0057_85e0) > 0 && calls(e, 0x0043_a320) > 0,
                calls(e, 0x0056_9250) > 0,
                calls(e, 0x0043_a210) > 0,
            ]
        },
    );
    reaches(
        0x0090_a070,
        &MOST,
        |w| w.process_and(0),
        &["kept", "set"],
        |e, seen| {
            let set = slot_calls(e, 0x12c) > 0 || e.mem.u32(seen[1] + 0x40) != seen[2];
            vec![!set, set]
        },
    );
    reaches(
        0x0091_3630,
        &MANY,
        |w| w.process_actor_package(),
        &["no package", "script", "topic"],
        |e, seen| {
            vec![
                seen[3] == 0 && calls(e, 0x005a_c1e0) == 0 && slot_calls(e, 0x2a4) == 0,
                calls(e, 0x005a_c1e0) > 0,
                slot_calls(e, 0x2a4) > 0,
            ]
        },
    );
    reaches(
        0x0091_36b0,
        &MOST,
        |w| {
            let mut words = w.process_actor();
            words.push(w.objects[9]);
            words.extend([0, 0, 0, 1]);
            words
        },
        &["no dialogue", "result run", "said"],
        |e, _| {
            vec![
                calls(e, 0x0061_b320) == 0,
                calls(e, 0x0083_c850) > 0,
                calls(e, 0x0093_6a20) > 0,
            ]
        },
    );
    reaches(
        0x0091_19b0,
        &MOST,
        |w| {
            let mut words = w.process_actor();
            let delta = w.pick(&[0, 1, 2, 0xffff_ffff, 0x8000_0000]);
            words.push(delta);
            words
        },
        &["not done", "done: the action flag"],
        |e, _| vec![calls(e, 0x005a_c750) == 0, calls(e, 0x005a_c750) > 0],
    );
    reaches(
        0x0090_7700,
        &MOST,
        |w| w.process_actor(),
        &[
            "the same package",
            "start location",
            "combat controller",
            "the exe's SetCurrentPackage",
        ],
        |e, seen| {
            vec![
                seen[0] & 0xff == 0,
                calls(e, 0x0041_ad00) > 0,
                calls(e, 0x0098_0ae0) > 0,
                calls(e, 0x0067_59e0) > 0,
            ]
        },
    );
    reaches(
        0x0090_c360,
        &MANY_TURNS,
        |w| {
            let actor = w.one_of(&[0, ACTOR, TARGET]);
            let time = w.pick(&[0x4561_0000, 0x4580_0000, 0]);
            vec![w.process(), actor, time]
        },
        &["missed packages", "not an actor"],
        |e, _| {
            vec![
                slot_calls(e, 0x14) > 0,
                calls(e, 0x00ec_43fb) > 0 && slot_calls(e, 0x25c) == 0,
            ]
        },
    );
    reaches(
        0x0091_0b30,
        &MANY,
        |w| w.process_and(1),
        &["the saved object taken off", "the list's items deleted"],
        |e, _| vec![calls(e, 0x0090_5330) > 0, calls(e, 0x007b_3fa0) > 1],
    );
    reaches(
        0x0091_21e0,
        &MOST,
        |w| w.process_actor(),
        &[
            "no data",
            "the actor's slot",
            "init",
            "travel step",
            "at the reference",
        ],
        |e, seen| {
            vec![
                e.mem.u32(seen[1] + 8) == 0 && slot_calls(e, 0x418) == 0,
                slot_calls(e, 0x418) > 0,
                calls(e, 0x009f_2ba0) > 0,
                step_calls(e, 0x0067_a480) > 0,
                calls(e, 0x0041_fe90) > 0,
            ]
        },
    );
    reaches(
        0x0091_2990,
        &MOST,
        |w| {
            let mut words = w.process_actor();
            words.push(w.objects[7]);
            let time = w.pick(FLOATS);
            words.push(time);
            words
        },
        &["travels on", "the next one failed", "waits"],
        |e, seen| {
            let next = calls(e, 0x009f_2ea0) > 0;
            let failed = next && last_answer(e, 0x009f_2ea0) & 0xff == 0;
            let waited = e.mem.u32(seen[3] + 8) != seen[7];
            vec![
                calls(e, 0x0094_df60) > 0,
                failed && calls(e, 0x0094_df60) == 0,
                calls(e, 0x009f_3390) > 0 && !next && waited,
            ]
        },
    );
    reaches(
        0x0091_2340,
        &MOST,
        |w| {
            let mut words = w.process_actor();
            words.push(w.objects[7]);
            words
        },
        &["skipped", "the request built", "with an angle"],
        |e, _| {
            vec![
                calls(e, 0x0094_df60) > 0 && calls(e, 0x009d_bc90) == 0,
                calls(e, 0x009d_bc90) > 0,
                calls(e, 0x009d_bc90) > 0 && {
                    let reference = last_answer(e, 0x009f_3390);
                    let base = e.mem.u32(reference + 0x20);
                    e.mem.u8(base + 4) == 0x30 || base == e.mem.u32(ANGLED_FORM)
                },
            ]
        },
    );
    reaches(
        0x0090_70a0,
        &MANY,
        |w| vec![w.process()],
        &[
            "a record deleted",
            "the record at +0x84 deleted",
            "the saved record the acquire one (cleared first)",
        ],
        |e, seen| {
            vec![
                calls(e, 0x007b_3fa0) > 0,
                slot_calls(e, 0x10) > 0,
                seen[5] != 0 && seen[5] == seen[6],
            ]
        },
    );
    let by_reference: fn(&mut World) -> Vec<u32> = |w| {
        let reference = w.one_of(&[0, TARGET, ACTOR, ACTOR, FORM]);
        vec![w.process(), reference]
    };
    let by_form: fn(&mut World) -> Vec<u32> = |w| {
        let form = w.pick(&[0x1001, 0x1002, 0x1002, 0x1003, 7]);
        vec![w.process(), form]
    };
    for (addr, words) in [(0x0090_cc10, by_reference), (0x0090_cdc0, by_form)] {
        reaches(
            addr,
            &MOST,
            words,
            &[
                "a hold deleted",
                "an object list item taken off",
                "a location taken off through the node before it",
                "the head location taken off",
            ],
            |e, seen| {
                let through = last_first(e, LIST_REMOVE_ITEM);
                let removed = calls(e, LIST_REMOVE_ITEM) > 0;
                vec![
                    calls(e, 0x007b_3fa0) > 0,
                    removed && through == seen[1] + 0x5c,
                    removed && through == seen[1] + 0x6c,
                    calls(e, 0x0063_f7b0) > 0,
                ]
            },
        );
    }
    reaches(
        0x0090_7260,
        &MOST,
        |w| w.process_and(1),
        &["a day added", "none added"],
        |e, seen| {
            let global = e.mem.u32(CALENDAR + 0xc);
            let hour = if global != 0 {
                e.mem.u32(global + 0x24)
            } else {
                e.mem.u32(DEFAULT_HOUR)
            };
            let hour = f32::from_bits(hour);
            let last = f32::from_bits(e.mem.u32(seen[1] + 0x20));
            vec![hour < last, hour >= last]
        },
    );
    reaches(
        0x0090_9c90,
        &MANY,
        |w| w.process_actor(),
        &["ended", "not ended"],
        |e, _| vec![calls(e, 0x0088_1680) > 0, calls(e, 0x0088_1680) == 0],
    );
    reaches(
        0x0090_dc60,
        &MOST,
        |w| {
            let mut words = w.process_actor();
            for _ in 0..3 {
                words.push(w.word());
            }
            words
        },
        &[
            "no target",
            "a high target or none let go",
            "far: the follow",
            "near: the actor's slot 0x304",
        ],
        |e, seen| {
            vec![
                e.mem.u32(seen[1] + 0x40) == 0,
                calls(e, 0x008a_6730) > 0,
                slot_calls(e, 0x298) > 0,
                slot_calls(e, 0x304) > 0,
            ]
        },
    );
    reaches(
        0x0090_9320,
        &MOST_TURNS,
        |w| {
            let mut words = w.process_actor();
            let advance = w.pick(&[0, 1, 0x100]);
            words.push(advance);
            words
        },
        &["an NPC", "a creature", "neither"],
        |e, _| {
            let npc = calls(e, 0x0060_6540) > 0;
            let creature = calls(e, 0x005f_9e00) > 0;
            vec![npc, creature, !npc && !creature]
        },
    );
    reaches(
        0x0091_1f00,
        &MOST,
        |w| w.process_actor(),
        &[
            "no data",
            "started",
            "placed",
            "placed in the same cell (not moved)",
            "moved to the new space",
            "paths there",
        ],
        |e, seen| {
            vec![
                e.mem.u32(seen[1] + 8) == 0,
                calls(e, 0x009f_3af0) > 0,
                slot_calls(e, 0x2a8) > 0,
                slot_calls(e, 0x2a8) > 0 && calls(e, 0x0057_3800) == 0,
                calls(e, 0x0057_3800) > 0,
                calls(e, 0x009d_bb10) > 0,
            ]
        },
    );
    reaches(
        0x0090_f3f0,
        &MOST,
        |w| w.process_actor(),
        &[
            "the package location",
            "the target slot",
            "the instance data's reference",
            "the target's",
        ],
        |e, seen| {
            let (process, actor) = (seen[1], seen[2]);
            let asked = last_first(e, 0x0057_5d70);
            let data = e.mem.u32(process + 8);
            let reference = if data == 0 { 0 } else { e.mem.u32(data + 0x3c) };
            let target = e.mem.u32(process + 0x40);
            let other = |word: u32| word != 0 && word != actor && calls(e, 0x0057_5d70) > 0;
            vec![
                calls(e, 0x0067_5a50) > 0,
                slot_calls(e, 0x128) > 0,
                other(reference) && asked == reference && reference != target,
                other(target) && asked == target && target != reference,
            ]
        },
    );
    reaches(
        0x0090_f0e0,
        &MOST,
        |w| w.process_actor(),
        &["the package location", "the target slot"],
        |e, _| vec![calls(e, 0x0067_5c20) > 0, slot_calls(e, 0x128) > 0],
    );
    reaches(
        0x0091_0250,
        &MANY,
        |w| w.process_and(3),
        &["a target id", "both ids resolved"],
        |e, seen| vec![seen[5] != 0, calls(e, 0x00ec_43fb) > 1],
    );
    reaches(
        0x0091_0820,
        &MOST_TURNS,
        |w| w.process_and(1),
        &[
            "a location kept",
            "one taken off through the node before it",
            "the head taken off",
        ],
        |e, seen| {
            let removed = calls(e, LIST_REMOVE_ITEM) > 0;
            vec![
                e.mem.u32(seen[1] + 0x6c) != 0,
                removed && last_first(e, LIST_REMOVE_ITEM) == seen[1] + 0x6c,
                calls(e, 0x0063_f7b0) > 0,
            ]
        },
    );
    reaches(
        0x0091_30f0,
        &MOST,
        |w| w.process_actor(),
        &["kept", "the instance data kept too", "not kept"],
        |e, _| {
            vec![
                calls(e, 0x0041_c930) > 0,
                calls(e, 0x0042_11d0) > 0,
                calls(e, 0x0041_c930) == 0,
            ]
        },
    );
    reaches(
        0x0091_3250,
        &MOST,
        |w| w.process_actor(),
        &[
            "started from the kept package",
            "its instance data handed over",
            "none kept",
            "the kept index set",
            "an index past the count reset to 0",
        ],
        |e, seen| {
            // Slot 0x238's body stores the index in the embedded package (the process's +0x10).
            let stores = e.mem.u32(e.mem.u32(seen[1]) + 0x238) == 0x008d_03c0;
            let kept = last_answer(e, 0x0041_cb40);
            let index = e.mem.u32(seen[1] + 0x10);
            let asked = calls(e, 0x0041_cb40) > 0 && stores && (kept == 1 || kept == 7);
            vec![
                calls(e, 0x0041_cc60) > 0,
                calls(e, 0x006e_cd40) > 0,
                calls(e, 0x0041_cc60) == 0,
                asked && index == kept,
                asked && index == 0,
            ]
        },
    );
}

/// A fifth part's double's block.
fn block_5(k: usize) -> u32 {
    CONTROL_5 + 0x40 * k as u32
}

/// How many times the fifth part's double at `addr` was called.
fn calls_5(e: &Engine, addr: u32) -> u32 {
    let k = DOUBLES_5
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a fifth part's double");
    e.mem.u32(block_5(k))
}

/// The block of the fifth part's double at `addr`.
fn block_of_5(addr: u32) -> u32 {
    let k = DOUBLES_5
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a fifth part's double");
    block_5(k)
}

/// What the fifth part's double at `addr` answered last (after at least one call).
fn last_answer_5(e: &Engine, addr: u32) -> u32 {
    let block = block_of_5(addr);
    let n = e.mem.u32(block);
    e.mem.u32(block + 4 + 4 * ((n + 7) % 8))
}

/// The second word of the last call of the fifth part's double at `addr`.
fn last_second_5(e: &Engine, addr: u32) -> u32 {
    e.mem.u32(block_of_5(addr) + 0x28)
}

/// The fifth part's tests: [`InWorld::in_world`] with the fifth part's world made over it and its
/// callees done in place ignored.
trait InWorld5 {
    fn in_world_5(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff;
}

impl InWorld5 for Diff {
    fn in_world_5(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff {
        self.family(&AI)
            .family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family(&AI_QUERIES)
            .family(&CRT)
            .ignore_calls(IN_PLACE)
            .ignore_calls(IN_PLACE_5)
            .goes_by_address(BY_ADDRESS)
            .goes_by_address(BY_ADDRESS_5)
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| {
                let mut w = World::new(e, case.word(0));
                w.seed_part_5(e);
                words(&mut w)
            })
    }
}

/// The process, an actor (or none, or another reference) and a byte flag.
fn process_actor_flag(w: &mut World) -> Vec<u32> {
    let actor = w.one_of5(&[0, ACTOR, ACTOR, TARGET]);
    let flag = w.pick5(&[0, 0, 1, 0x100]);
    vec![w.process(), actor, flag]
}

/// The escort follow's words: the process, an actor (or the target) and an escort package.
fn escort_follow_words(w: &mut World) -> Vec<u32> {
    let actor = w.one_of5(&[ACTOR, TARGET]);
    let escort = w.one_of5(&[PACKAGE, PACKAGE_B]);
    vec![w.process(), actor, escort, 0]
}

/// The process and an actor (or another reference).
fn process_actor_5(w: &mut World) -> Vec<u32> {
    let actor = w.one_of5(&[ACTOR, ACTOR, TARGET]);
    vec![w.process(), actor]
}

#[test]
fn destinations() {
    Diff::new(entry!(
        0x0090_e970,
        low_process::current_destination_reference(Ptr, u32, u8) -> u32
    ))
    .in_world_5(&MOST, process_actor_flag)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_ec70,
        low_process::current_destination_coordinate(Ptr, Ptr, Ptr, u8) -> Ptr
    ))
    .in_world_5(&WIDE, |w| {
        let actor = w.one_of5(&[ACTOR, ACTOR, TARGET]);
        let flag = w.pick5(&[0, 0, 0, 1]);
        vec![w.process(), ITEM_5 + 0x40, actor, flag]
    })
    // The package location's point goes into a local of a different frame.
    .local_at(0x0067_5de0, 1, 12)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_f670,
        low_process::current_destination_radius(Ptr, u32) -> f32
    ))
    .in_world_5(&WIDE, process_actor_5)
    .run()
    .assert_same();
}

#[test]
fn location_callback_and_object_test() {
    Diff::new(entry!(
        0x0090_e660,
        low_process::location_callback(u32, u32) -> bool
    ))
    .in_world_5(&MOST_TURNS, |w| {
        let reference = w.one_of5(&[0, TARGET, ACTOR, FORM]);
        let actor = w.one_of5(&[0, ACTOR, ACTOR, TARGET]);
        vec![reference, actor]
    })
    .local_at(0x0090_5820, 1, 4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_ac40,
        low_process::check_if_has_object(Ptr, u32, u32) -> bool
    ))
    .in_world_5(&MANY, |w| {
        let count = w.pick5(&[1, 3]);
        vec![w.process(), w.objects[1], count]
    })
    .local_at(0x0089_1db0, 5, 4)
    .local_at(0x004c_ffe0, 4, 4)
    .run()
    .assert_same();
}

#[test]
fn combat_alarm_and_follow() {
    Diff::new(entry!(0x0090_d000, low_process::process_combat(Ptr, u32)))
        .in_world_5(&MOST_TURNS, process_actor_5)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_d240, low_process::process_alarm(Ptr, u32)))
        .in_world_5(&MOST_TURNS, process_actor_5)
        .setup(|e, case| {
            let mut w = World::new(e, case.word(0));
            w.seed_part_5(e);
            w.seed_alarm_list(e);
            process_actor_5(&mut w)
        })
        .local_at(0x008b_06d0, 3, 4)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_9de0,
        low_process::process_follow(Ptr, Ptr, u32, u32, u32)
    ))
    .in_world_5(&MOST, |w| {
        let mut words = process_actor_5(w);
        words.extend([0, 0x101, 0]);
        words
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_8cd0,
        low_process::create_follow_for_escort(Ptr, u32, u32, u32)
    ))
    .in_world_5(&MANY_TURNS, escort_follow_words)
    .setup(|e, case| {
        let mut w = World::new(e, case.word(0));
        w.seed_part_5(e);
        w.seed_escort_save(e);
        escort_follow_words(&mut w)
    })
    .run()
    .assert_same();
}

#[test]
fn acquire_ambush_and_guard() {
    Diff::new(entry!(
        0x0090_7d90,
        low_process::evaluate_order_acquire_list(Ptr, u32)
    ))
    .in_world_5(&MOST_TURNS, process_actor_5)
    .local_at(0x0090_5820, 1, 4)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_8f70, low_process::process_acquire(Ptr, Ptr)))
        .in_world_5(&MOST_TURNS, process_actor_5)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_0c80,
        low_process::process_ambush_wait(Ptr, Ptr)
    ))
    .in_world_5(&MOST, process_actor_5)
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_2b00, low_process::process_guard(Ptr, Ptr)))
        .in_world_5(&MOST, process_actor_5)
        .setup(|e, case| {
            let mut w = World::new(e, case.word(0));
            w.seed_part_5(e);
            w.seed_guard_run_once(e);
            process_actor_5(&mut w)
        })
        .run()
        .assert_same();
}

/// [`reaches`] in the fifth part's world. `seen` is the answer, then the call's words.
fn reaches_5(
    addr: u32,
    seeds: &[u32],
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32]) -> Vec<bool>,
) {
    reaches_5_in(addr, seeds, |_, _| {}, words, branches, check);
}

/// [`reaches_5`] with `more` made over the fifth part's world.
fn reaches_5_in(
    addr: u32,
    seeds: &[u32],
    more: fn(&mut World, &mut Engine),
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32]) -> Vec<bool>,
) {
    let mut taken = vec![0u32; branches.len()];
    for &seed in seeds {
        let mut e = Engine::new_untyped_for_test();
        REACHING.with(|r| r.set(true));
        let mut w = World::new(&mut e, seed);
        w.seed_part_5(&mut e);
        more(&mut w, &mut e);
        REACHING.with(|r| r.set(false));
        let args = words(&mut w);
        let answer = e.call(addr, &args).eax;
        let mut seen = vec![answer];
        seen.extend_from_slice(&args);
        for (n, hit) in taken.iter_mut().zip(check(&e, &seen)) {
            *n += u32::from(hit);
        }
    }
    for (name, n) in branches.iter().zip(&taken) {
        assert!(*n > 0, "{addr:08x}: no seed reaches \"{name}\": {taken:?}");
    }
}

/// The fifth part's deep branches, on the translations.
#[test]
fn the_fifth_part_reaches_every_branch() {
    reaches_5(
        0x0090_e970,
        &MOST,
        process_actor_flag,
        &[
            "no package",
            "the location's reference",
            "the actor's process's slot 0x514",
            "the actor",
            "the extra package",
            "the target's package's location",
            "past the done procedure",
        ],
        |e, seen| {
            let answer = seen[0];
            let actor = seen[2];
            vec![
                answer == 0,
                answer != 0 && answer == e.mem.u32(LOCATION_2 + 8),
                slot_calls(e, 0x514) > 0,
                answer != 0 && answer == actor,
                calls(e, 0x0041_cb10) > 0,
                calls_5(e, 0x0067_6140) > 0,
                answer != 0 && answer == e.mem.u32(seen[1] + 0x40),
            ]
        },
    );
    reaches_5(
        0x0090_ec70,
        &WIDE,
        |w| {
            let actor = w.one_of5(&[ACTOR, ACTOR, TARGET]);
            let flag = w.pick5(&[0, 0, 0, 1]);
            vec![w.process(), ITEM_5 + 0x40, actor, flag]
        },
        &[
            "the location's point",
            "a position",
            "the start location",
            "the zero point",
        ],
        |e, _| {
            vec![
                calls(e, 0x0067_5de0) > 0,
                slot_calls(e, 0x1f4) > 0,
                calls_5(e, 0x0041_8b70) > 0,
                calls(e, 0x0067_5de0) == 0 && slot_calls(e, 0x1f4) == 0,
            ]
        },
    );
    reaches_5(
        0x0090_f670,
        &WIDE,
        process_actor_5,
        &[
            "to the location",
            "to the target",
            "the unread radius",
            "the default",
        ],
        |e, _seen| {
            vec![
                calls_5(e, 0x0067_8670) > 0,
                calls_5(e, 0x0067_87e0) > 0,
                calls(e, 0x0067_6280) > 0,
                calls_5(e, 0x0067_8670) == 0
                    && calls_5(e, 0x0067_87e0) == 0
                    && calls(e, 0x0067_6280) == 0,
            ]
        },
    );
    reaches_5(
        0x0090_e660,
        &MOST_TURNS,
        |w| {
            let reference = w.one_of5(&[0, TARGET, ACTOR, FORM]);
            let actor = w.one_of5(&[0, ACTOR, ACTOR, TARGET]);
            vec![reference, actor]
        },
        &["taken", "items walked", "an item taken", "no process"],
        |e, seen| {
            vec![
                calls_5(e, 0x0090_5820) > 0,
                calls_5(e, 0x0044_59e0) > 0,
                calls_5(e, 0x0044_59e0) > 0 && calls_5(e, 0x0090_5820) > 0,
                seen[0] & 0xff != 0,
            ]
        },
    );
    reaches_5(
        0x0090_ac40,
        &MANY,
        |w| {
            let count = w.pick5(&[1, 3]);
            vec![w.process(), w.objects[1], count]
        },
        &["asked", "no target"],
        |e, _| vec![calls_5(e, 0x004c_ffe0) > 0, calls_5(e, 0x004c_ffe0) == 0],
    );
    reaches_5(
        0x0090_d000,
        &MOST_TURNS,
        process_actor_5,
        &[
            "follow",
            "the player woken",
            "a round",
            "a fought round",
            "combat",
        ],
        |e, _| {
            vec![
                slot_calls(e, 0x298) > 0,
                e.mem.u8(e.mem.u32(PLAYER) + 0x658) == 1,
                slot_calls(e, 0x438) > 0,
                calls_5(e, 0x0088_1620) > 0 && slot_calls(e, 0x438) > 1,
                slot_calls(e, 0x33c) > 0 || slot_calls(e, 0x424) > 0,
            ]
        },
    );
    reaches_5_in(
        0x0090_d240,
        &MOST_TURNS,
        World::seed_alarm_list,
        process_actor_5,
        &["found", "not found", "a guard", "a guard far off"],
        |e, _| {
            // The class (`GetClass`'s answer) is a guard when its byte at +0x54 has bit 2.
            let asked = calls_5(e, 0x0088_4350) > 0;
            let guard = asked && e.mem.i8(last_answer_5(e, 0x0088_4350) + 0x54) & 2 != 0;
            vec![
                calls_5(e, 0x008b_06d0) > 0 && slot_calls(e, 0x298) > 0,
                asked && !guard && slot_calls(e, 0x288) > 0 && slot_last(e, 0x288) == 3,
                guard && calls(e, 0x0057_23b0) > 0,
                calls(e, 0x0088_1680) > 0,
            ]
        },
    );
    reaches_5(
        0x0090_9de0,
        &MOST,
        |w| {
            let mut words = process_actor_5(w);
            words.extend([0, 0x101, 0]);
            words
        },
        &[
            "the follow flag stops",
            "finished",
            "dropped",
            "the path goal",
        ],
        |e, _| {
            vec![
                calls_5(e, 0x0096_2720) > 0,
                slot_calls(e, 0x288) > 0,
                slot_calls(e, 0x24) > 0,
                calls_5(e, 0x009d_ba50) > 0,
            ]
        },
    );
    reaches_5_in(
        0x0090_8cd0,
        &MANY_TURNS,
        World::seed_escort_save,
        escort_follow_words,
        &["a follow package"],
        |e, _| vec![calls_5(e, 0x0042_2480) > 0],
    );
    reaches_5(
        0x0090_7d90,
        &MOST_TURNS,
        process_actor_5,
        &["kept", "deleted", "bought", "a key asked", "stolen"],
        |e, _| {
            vec![
                calls_5(e, 0x0090_5820) > 0,
                calls(e, 0x007b_3fa0) > 0,
                calls_5(e, 0x0047_f600) > 0,
                calls_5(e, 0x004c_ffe0) > 0,
                [ENTRY_5, ENTRY_5_B]
                    .iter()
                    .any(|&entry| e.mem.u8(entry + 9) == 1),
            ]
        },
    );
    reaches_5(
        0x0090_8f70,
        &MOST_TURNS,
        process_actor_5,
        &[
            "the form finishes",
            "a light",
            "no reference",
            "has the object",
            "activates",
        ],
        |e, _| {
            vec![
                slot_calls(e, 0x288) > 0 && slot_calls(e, 0x80c) == 0,
                calls(e, 0x00ec_43fb) > 0,
                slot_calls(e, 0x80c) == 0 && calls_5(e, 0x004c_ffe0) == 0,
                slot_calls(e, 0x13c) > 0,
                slot_calls(e, 0x74) > 0 || slot_calls(e, 0x7c8) > 0,
            ]
        },
    );
    reaches_5(
        0x0091_0c80,
        &MOST,
        process_actor_5,
        &["never run", "back", "at FLT_MAX", "on"],
        |e, _| {
            vec![
                calls_5(e, 0x0067_4e70) > 0,
                slot_calls(e, 0x13c) > 0 && slot_calls(e, 0x148) == 0,
                calls(e, 0x0057_23b0) > 0 && slot_calls(e, 0x148) == 0,
                slot_calls(e, 0x148) > 0,
            ]
        },
    );
    reaches_5_in(
        0x0091_2b00,
        &MOST,
        World::seed_guard_run_once,
        process_actor_5,
        &["no data", "a new guard", "the actor's state", "travels"],
        |e, _| {
            vec![
                calls(e, 0x0067_59e0) == 0,
                calls_5(e, 0x0042_1310) > 0,
                calls(e, 0x006e_cd40) > 0,
                slot_calls(e, 0x7f8) > 0,
            ]
        },
    );
}

/// Whether an object's slot holds the exe's body.
fn holds(e: &Engine, object: u32, slot: u32, body: u32) -> bool {
    object != 0 && e.mem.u32(e.mem.u32(object) + slot) == body
}

/// The processes' slots holding the exe's bodies take their direct branches, on the translations.
#[test]
fn the_fifth_part_reaches_the_exe_bodies() {
    reaches_5(
        0x0090_d000,
        &MOST_TURNS,
        process_actor_5,
        &["the follow's body", "slot 0x28's body"],
        |e, seen| {
            let followed = calls_5(e, 0x0067_87e0) > 0
                || calls_5(e, 0x0096_2720) > 0
                || slot_calls(e, 0x13c) > 0
                || slot_calls(e, 0x288) > 0;
            vec![
                holds(e, seen[1], 0x298, 0x0090_9de0) && followed,
                calls_5(e, 0x0090_7650) > 0,
            ]
        },
    );
    reaches_5(
        0x0090_e970,
        &MOST,
        process_actor_flag,
        &["slot 0x514's body"],
        |e, seen| {
            let process = e.mem.u32(seen[2] + 0x68);
            vec![
                holds(e, process, 0x514, 0x0080_41a0)
                    && seen[0] != 0
                    && seen[0] == e.mem.u32(process + 0x44),
            ]
        },
    );
    reaches_5(
        0x0090_8f70,
        &MOST_TURNS,
        process_actor_5,
        &["the object test's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x80c, 0x0090_ac40)
                    && slot_calls(e, 0x80c) == 0
                    && calls_5(e, 0x004c_ffe0) > 0,
            ]
        },
    );
    reaches_5_in(
        0x0091_2b00,
        &MOST,
        World::seed_guard_run_once,
        process_actor_5,
        &["slot 0x20c's body", "slot 0x35c's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x20c, 0x00ac_bb70) && calls(e, 0x0067_59e0) > 0,
                holds(e, seen[1], 0x35c, 0x0047_c850) && calls(e, 0x006e_cd40) > 0,
            ]
        },
    );
    // The guard's run-once data: slot 0x20c answers a package of procedure 0xe while slot 0x270
    // holds the null answer's body.
    reaches_5_in(
        0x0091_2b00,
        &MOST,
        World::seed_guard_run_once,
        process_actor_5,
        &["slot 0x270's body"],
        |e, seen| {
            let process = seen[1];
            let run_once = if holds(e, process, 0x20c, 0x00ac_bb70) {
                0
            } else {
                e.mem.u32(e.mem.u32(process) + ANSWERS + 0x20c)
            };
            vec![
                run_once != 0
                    && e.mem.i8(run_once + 0x20) == 0xe
                    && holds(e, process, 0x270, 0x00ac_bb70)
                    && slot_calls(e, 0x270) == 0,
            ]
        },
    );
    // The alarm's guard pursues through slot 0x29c's body (only `ProcessPursue` lets a flee target
    // go or asks the actor's slot 0x304).
    reaches_5_in(
        0x0090_d240,
        &MOST_TURNS,
        World::seed_alarm_list,
        process_actor_5,
        &["slot 0x29c's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x29c, 0x0090_dc60)
                    && slot_calls(e, 0x29c) == 0
                    && (calls(e, 0x008a_6730) > 0 || slot_calls(e, 0x304) > 0),
            ]
        },
    );
    // The escort's follow saves the target's package through its process's slot 0x710 body.
    reaches_5_in(
        0x0090_8cd0,
        &MANY_TURNS,
        World::seed_escort_save,
        escort_follow_words,
        &["slot 0x710's body"],
        |e, _| {
            let target = last_second_5(e, 0x0042_2480);
            let other = e.mem.u32(target + 0x68);
            vec![
                calls_5(e, 0x0042_2480) > 0
                    && holds(e, other, 0x710, 0x0091_30f0)
                    && slot_calls(e, 0x710) == 0,
            ]
        },
    );
}

/// Procedure 30 takes the package's radius to its target and 31 the default (the exe's byte map
/// `0090f87c`), on the translation: every procedure row holds the one procedure.
#[test]
fn procedure_30_takes_the_target_radius_and_31_the_default() {
    let mut asked = [0u32; 2];
    for &seed in MOST.iter() {
        for (n, procedure) in [30u32, 31].into_iter().enumerate() {
            let mut e = Engine::new_untyped_for_test();
            REACHING.with(|r| r.set(true));
            let mut w = World::new(&mut e, seed);
            w.seed_part_5(&mut e);
            REACHING.with(|r| r.set(false));
            for kind in 0..6 {
                let row = LISTS + 0x10 + 0x20 * kind;
                for index in 0..5 {
                    e.mem.set_u32(row - 4 + 4 * index, procedure);
                }
            }
            let words = process_actor_5(&mut w);
            e.call(0x0090_f670, &words);
            asked[n] += calls_5(&e, 0x0067_87e0);
        }
    }
    assert!(
        asked[0] > 0,
        "procedure 30 never asks for the target radius"
    );
    assert_eq!(asked[1], 0, "procedure 31 asks for the target radius");
}

/// A sixth part's double's block.
fn block_6(k: usize) -> u32 {
    CONTROL_6 + 0x40 * k as u32
}

/// How many times the sixth part's double at `addr` was called.
fn calls_6(e: &Engine, addr: u32) -> u32 {
    let k = DOUBLES_6
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a sixth part's double");
    e.mem.u32(block_6(k))
}

/// What the sixth part's double at `addr` answered last (after at least one call).
fn last_answer_6(e: &Engine, addr: u32) -> u32 {
    let k = DOUBLES_6
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a sixth part's double");
    let n = e.mem.u32(block_6(k));
    e.mem.u32(block_6(k) + 4 + 4 * ((n + 7) % 8))
}

/// The sixth part's tests: [`InWorld5::in_world_5`] with the sixth part's world made over it and
/// its callees done in place ignored.
trait InWorld6 {
    fn in_world_6(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff;
}

impl InWorld6 for Diff {
    fn in_world_6(self, seeds: &'static [u32], words: fn(&mut World) -> Vec<u32>) -> Diff {
        self.family(&AI)
            .family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family(&AI_QUERIES)
            .family(&CRT)
            .ignore_calls(IN_PLACE)
            .ignore_calls(IN_PLACE_5)
            .ignore_calls(IN_PLACE_6)
            .goes_by_address(BY_ADDRESS)
            .goes_by_address(BY_ADDRESS_5)
            .goes_by_address(BY_ADDRESS_6)
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| {
                let mut w = World::new(e, case.word(0));
                w.seed_part_5(e);
                w.seed_part_6(e);
                words(&mut w)
            })
    }
}

/// The process and an actor (or another reference, or none).
fn process_actor_6(w: &mut World) -> Vec<u32> {
    let actor = w.one_of6(&[ACTOR, ACTOR, TARGET, 0]);
    vec![w.process(), actor]
}

/// The process, an actor, a float time.
fn process_actor_time(w: &mut World) -> Vec<u32> {
    let mut words = process_actor_6(w);
    let time = w.pick6(&[0x4140_0000, 0x3f80_0000, 0, 0x7f80_0001]);
    words.push(time);
    words
}

#[test]
fn followers_locations_and_travels() {
    Diff::new(entry!(
        0x0091_1b00,
        low_process::update_followers(Ptr, u32, f32)
    ))
    .in_world_6(&MOST, process_actor_time)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_89c0,
        low_process::get_location_for_package(Ptr, Ptr, Ptr, u8) -> u32
    ))
    .in_world_6(&MOST, |w| {
        let mut words = process_actor_6(w);
        let package = w.one_of6(&[PACKAGE, PACKAGE_B, PACKAGE, 0]);
        let second = w.pick6(&[0, 0, 1, 0x100]);
        words.extend([package, second]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_25b0,
        low_process::patrol_travel_step(Ptr, Ptr, Ptr, f32) -> f32
    ))
    .in_world_6(&MOST, |w| {
        let mut words = process_actor_6(w);
        let time = w.pick6(&[0x4140_0000, 0x3f80_0000, 0x7f80_0001]);
        words.extend([w.objects[7], time]);
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_2db0,
        low_process::process_guard_start_travel_to_location(Ptr, u32, u32)
    ))
    .in_world_6(&MOST, |w| {
        let mut words = process_actor_6(w);
        words.push(w.objects[7]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn escort_activate_acquire_and_missed_packages() {
    Diff::new(entry!(0x0090_9430, low_process::process_escort(Ptr, u32)))
        .in_world_6(&ESCORT, process_actor_6)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_d620,
        low_process::process_activate(Ptr, Ptr, u8) -> bool
    ))
    // `WIDE`: the combat branch needs a reached actor target, a living acquire object and its byte 9
    // at once.
    .in_world_6(&WIDE, activate_words)
    .setup(|e, case| {
        let mut w = World::new(e, case.word(0));
        w.seed_part_5(e);
        w.seed_part_6(e);
        w.seed_activate_byte_8(e);
        activate_words(&mut w)
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_dd80,
        low_process::acquire_callback(u32, u32) -> bool
    ))
    // `WIDE`: an inventory record needs a searched reference, its changes or items and the same space.
    .in_world_6(&WIDE, callback_words)
    .setup(|e, case| {
        let mut w = World::new(e, case.word(0));
        w.seed_part_5(e);
        w.seed_part_6(e);
        w.seed_acquire_inventory(e);
        callback_words(&mut w)
    })
    .run()
    .assert_same();
    // `MOST`, as its reach row: the levelled base asked.
    Diff::new(entry!(
        0x0090_dd80,
        low_process::acquire_callback(u32, u32) -> bool
    ))
    .in_world_6(&MOST, callback_words)
    .setup(|e, case| {
        let mut w = World::new(e, case.word(0));
        w.seed_part_5(e);
        w.seed_part_6(e);
        w.seed_acquire_levelled(e);
        callback_words(&mut w)
    })
    .run()
    .assert_same();
    // `WIDE_TURNS`, as its reach rows: the guard's body in slot 0x7f4 with a true procedure 0xe
    // package.
    Diff::new(entry!(
        0x0090_c3e0,
        low_process::update_missed_packages(Ptr, Ptr, u8)
    ))
    .in_world_6(&WIDE_TURNS, missed_words)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    // `MOST_TURNS`, as its reach rows: one missed package of procedure 0 or 1 placed at its target.
    Diff::new(entry!(
        0x0090_c3e0,
        low_process::update_missed_packages(Ptr, Ptr, u8)
    ))
    .in_world_6(&MOST_TURNS, missed_words)
    .setup(|e, case| {
        let mut w = World::new(e, case.word(0));
        w.seed_part_5(e);
        w.seed_part_6(e);
        w.seed_missed_placement(e);
        missed_words(&mut w)
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

/// The fifth part's acquire and guard in the sixth part's world, whose processes' slots 0x7b4,
/// 0x7c8 and 0x7f8 may hold the escort's, the activate's and the guard travel's bodies.
#[test]
fn acquire_and_guard_reach_the_sixth_part() {
    Diff::new(entry!(0x0090_8f70, low_process::process_acquire(Ptr, Ptr)))
        .in_world_6(&MOST_TURNS, process_actor_6)
        .run()
        .assert_same();
    Diff::new(entry!(0x0091_2b00, low_process::process_guard(Ptr, Ptr)))
        .in_world_6(&MOST, process_actor_6)
        .run()
        .assert_same();
}

/// The activate's words: the process, an actor (or none) and the acquire flag.
fn activate_words(w: &mut World) -> Vec<u32> {
    let mut words = process_actor_6(w);
    let acquire = w.pick6(&[0, 1, 1, 0x100]);
    words.push(acquire);
    words
}

/// The missed packages' words: the process, an actor (or none) and the flag.
fn missed_words(w: &mut World) -> Vec<u32> {
    let mut words = process_actor_6(w);
    let flag = w.pick6(&[0, 1, 0x100]);
    words.push(flag);
    words
}

/// The acquire callback's words: a reference and an actor.
fn callback_words(w: &mut World) -> Vec<u32> {
    let reference = w.one_of6(&[0, TARGET, ACTOR, FORM, FORM]);
    let actor = w.one_of6(&[0, ACTOR, ACTOR, TARGET]);
    vec![reference, actor]
}

/// The first word of the last call of the sixth part's double at `addr`.
fn last_first_6(e: &Engine, addr: u32) -> u32 {
    let k = DOUBLES_6
        .iter()
        .position(|(a, _)| *a == addr)
        .expect("a sixth part's double");
    e.mem.u32(block_6(k) + 0x24)
}

/// Whether the stand-in slot `slot` of `object` answers true (the world's answers).
fn answers_true(e: &Engine, object: u32, slot: u32) -> bool {
    object != 0 && e.mem.u32(e.mem.u32(object) + ANSWERS + slot) & 0xff != 0
}

/// [`reaches`] in the sixth part's world. `seen` is the answer, then the call's words.
fn reaches_6(
    addr: u32,
    seeds: &[u32],
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32]) -> Vec<bool>,
) {
    reaches_6_in(addr, seeds, |_, _| {}, words, branches, check);
}

/// [`reaches_6`] with `seed` made over the sixth part's world, as the function's Diff makes it.
fn reaches_6_in(
    addr: u32,
    seeds: &[u32],
    seed: fn(&mut World, &mut Engine),
    words: fn(&mut World) -> Vec<u32>,
    branches: &[&str],
    check: fn(&Engine, &[u32]) -> Vec<bool>,
) {
    let mut taken = vec![0u32; branches.len()];
    for &one in seeds {
        let mut e = Engine::new_untyped_for_test();
        REACHING.with(|r| r.set(true));
        let mut w = World::new(&mut e, one);
        w.seed_part_5(&mut e);
        w.seed_part_6(&mut e);
        seed(&mut w, &mut e);
        REACHING.with(|r| r.set(false));
        let args = words(&mut w);
        let answer = e.call(addr, &args).eax;
        let mut seen = vec![answer];
        seen.extend_from_slice(&args);
        for (n, hit) in taken.iter_mut().zip(check(&e, &seen)) {
            *n += u32::from(hit);
        }
    }
    for (name, n) in branches.iter().zip(&taken) {
        assert!(*n > 0, "{addr:08x}: no seed reaches \"{name}\": {taken:?}");
    }
}

/// The sixth part's deep branches, on the translations.
#[test]
fn the_sixth_part_reaches_every_branch() {
    reaches_6(
        0x0091_1b00,
        &MOST,
        process_actor_time,
        &[
            "no followers extra",
            "a script run",
            "a follower dropped",
            "the extra removed",
        ],
        |e, _| {
            vec![
                calls_6(e, 0x0042_2700) > 0 && calls_6(e, 0x0096_a2d0) == 0,
                calls_6(e, 0x0056_5870) > 0,
                calls_6(e, 0x0042_2690) > 0,
                calls_6(e, 0x0042_2720) > 0,
            ]
        },
    );
    reaches_6(
        0x0090_89c0,
        &MOST,
        |w| {
            let mut words = process_actor_6(w);
            let package = w.one_of6(&[PACKAGE, PACKAGE_B, PACKAGE, 0]);
            let second = w.pick6(&[0, 0, 1, 0x100]);
            words.extend([package, second]);
            words
        },
        &[
            "the location's reference",
            "the linked reference",
            "collected with the package's radius",
            "collected with the setting's",
            "one taken off the list",
        ],
        |e, seen| {
            let collected = calls_6(e, 0x0046_f280) > 0;
            vec![
                seen[0] != 0 && !collected && calls(e, 0x0063_f7b0) == 0,
                calls_6(e, 0x0056_9b80) > 0,
                // The package's radius when it answers it (its `AL`), else the setting's.
                collected
                    && calls_6(e, 0x0067_28a0) > 0
                    && last_answer_6(e, 0x0067_28a0) & 0xff != 0,
                collected
                    && (calls_6(e, 0x0067_28a0) == 0 || last_answer_6(e, 0x0067_28a0) & 0xff == 0),
                calls(e, 0x0063_f7b0) > 0 && seen[0] != 0,
            ]
        },
    );
    reaches_6(
        0x0091_25b0,
        &MOST,
        |w| {
            let mut words = process_actor_6(w);
            let time = w.pick6(&[0x4140_0000, 0x3f80_0000, 0x7f80_0001]);
            words.extend([w.objects[7], time]);
            words
        },
        &[
            "no reference",
            "farther: the move mode",
            "fast in one cell",
            "fast through the doors",
            "arrived after pathing",
            "pathing not done",
        ],
        |e, seen| {
            let animated = slot_calls(e, 0x350) > 0;
            vec![
                calls(e, 0x009f_3390) > 0 && !animated && calls(e, 0x0094_df60) == 0,
                calls_5(e, 0x0067_8670) > 0,
                calls_6(e, 0x0045_7990) > 0,
                calls_6(e, 0x006d_4eb0) > 0,
                // `ProcessPatrolStartAtRefBehavior` sets the data's state (+4) to 2.
                calls(e, 0x008b_3bb0) > 0 && e.mem.u32(seen[3] + 4) == 2,
                calls(e, 0x008b_3bb0) > 0 && e.mem.u32(seen[3] + 4) != 2,
            ]
        },
    );
    reaches_6(
        0x0091_2db0,
        &MOST,
        |w| {
            let mut words = process_actor_6(w);
            words.push(w.objects[7]);
            words
        },
        &[
            "a point",
            "the linked reference",
            "a reference's travel",
            "the target",
            "no travel",
        ],
        |e, _| {
            let travels = calls(e, 0x006e_2420) > 0;
            vec![
                slot_calls(e, 0x294) > 0 && travels,
                calls_6(e, 0x0056_9b80) > 0,
                calls(e, 0x0057_5d70) > 0,
                slot_calls(e, 0x128) > 0,
                !travels,
            ]
        },
    );
    reaches_6(
        0x0090_9430,
        &MOST,
        process_actor_6,
        &[
            "the item from the acquire object",
            "handed to a container",
            "handed through slot 0x3cc",
            "the path distances",
            "walks to the location",
            "moved on before the package's test",
        ],
        |e, _| {
            vec![
                calls_6(e, 0x0057_6260) > 0,
                calls_6(e, 0x0089_2e90) > 0,
                slot_calls(e, 0x3cc) > 0,
                calls_6(e, 0x006d_6200) > 0,
                calls_5(e, 0x009d_ba50) > 0,
                slot_calls(e, 0x288) > 0 && slot_calls(e, 0x13c) == 0,
            ]
        },
    );
    reaches_6_in(
        0x0090_d620,
        &WIDE,
        World::seed_activate_byte_8,
        activate_words,
        &[
            "paths to the target",
            "activated for the acquire",
            "activated without it",
            "combat for the acquire object",
            "a script run",
            "activated for byte 8",
        ],
        |e, seen| {
            let activated = calls_6(e, 0x0057_3170) > 0;
            // The byte 8 object kept alive, and an actor target: neither the non-actor nor the
            // dead object's activation can have run.
            let byte_8 = e.mem.u32(ACQUIRE_6 + 0x3c) == 1
                && answers_true(e, last_first_6(e, 0x0057_3170), 0x100);
            vec![
                calls(e, 0x009d_bb10) > 0,
                activated && seen[3] & 0xff != 0,
                activated && seen[3] & 0xff == 0,
                // The slot itself, or the exe's body in it (the actor's slot 0x424).
                (slot_calls(e, 0x33c) > 0 || slot_calls(e, 0x424) > 0) && seen[3] & 0xff != 0,
                calls_6(e, 0x0056_5870) > 0,
                activated && seen[3] & 0xff != 0 && byte_8,
            ]
        },
    );
    reaches_6_in(
        0x0090_dd80,
        &WIDE,
        World::seed_acquire_inventory,
        callback_words,
        &[
            "a record",
            "the faction asked",
            "the book test",
            "the value asked",
            "a change walked",
            "an inventory record",
            "a record counted from the changes",
            "an item record with its extra list",
        ],
        |e, _| {
            let entry = last_answer_6(e, 0x00aa_3e40);
            vec![
                calls_6(e, 0x00aa_3e40) > 0,
                calls_6(e, 0x008b_8e90) > 0,
                calls_6(e, 0x0073_b460) > 0,
                calls_6(e, 0x0056_8ad0) > 0,
                calls_6(e, 0x004d_0650) > 0,
                entry != 0 && e.mem.u32(entry + ACQUIRE_STATE) == 1,
                calls_6(e, 0x004c_8f30) > 0,
                calls_5(e, 0x0057_54a0) > 0
                    && entry != 0
                    && e.mem.u32(entry + 0x18) == 1
                    && e.mem.u32(entry + 0x14) == ITEM_EXTRA_WORD_6,
            ]
        },
    );
    reaches_6_in(
        0x0090_dd80,
        &MOST,
        World::seed_acquire_levelled,
        callback_words,
        &["the levelled base asked"],
        |e, _| vec![calls_6(e, 0x0042_16f0) > 0],
    );
    reaches_6(
        0x0090_c3e0,
        &MOST_TURNS,
        missed_words,
        &[
            "skipped",
            "a package played",
            "placed at the target",
            "placed at the location",
            "activated",
            "once a day",
            "doors",
        ],
        |e, _| {
            vec![
                calls_6(e, 0x0047_f590) == 0,
                calls_6(e, 0x008a_6a40) > 0,
                // GetWorldSpace of the reference: only the target placements ask it.
                calls(e, 0x0057_5d70) > 0 && calls_6(e, 0x0057_5830) > 0,
                calls(e, 0x0067_5de0) > 0,
                calls_6(e, 0x0057_3170) > 0,
                slot_calls(e, 0x28c) > 0,
                calls_6(e, 0x0046_f280) > 0,
            ]
        },
    );
    // The placements the missed package's procedure picks, as its `MOST_TURNS` Diff seeds them.
    reaches_6_in(
        0x0090_c3e0,
        &MOST_TURNS,
        World::seed_missed_placement,
        missed_words,
        &["procedure 1 placed at its target", "moved, the angle set"],
        |e, _| {
            vec![
                // The last placement's reference is no actor and not flagged, so procedure 0
                // would have activated it, and no guard ran: procedure 1's placement.
                {
                    let reference = last_first(e, 0x0057_5d70);
                    calls(e, 0x0057_5d70) > 0
                        && calls_6(e, 0x0057_3170) == 0
                        && slot_calls(e, 0x7f4) == 0
                        && calls(e, 0x0067_59e0) == 0
                        && !answers_true(e, reference, 0x100)
                        && e.mem.u32(reference + 8) & 0x820 == 0
                },
                calls_6(e, 0x0057_5770) > 0 && calls(e, 0x0057_3800) > 0,
            ]
        },
    );
}

/// The processes' slots holding the exe's bodies take their direct branches, on the translations.
#[test]
fn the_sixth_part_reaches_the_exe_bodies() {
    // The empty body in slot 0x350: the step got past its reference test (the package's flag
    // 0x2000 asked) and called no stand-in.
    reaches_6(
        0x0091_25b0,
        &MOST,
        |w| {
            let mut words = process_actor_6(w);
            let time = w.pick6(&[0x4140_0000, 0x3f80_0000, 0x7f80_0001]);
            words.extend([w.objects[7], time]);
            words
        },
        &["slot 0x350's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x350, 0x008d_05e0)
                    && calls_6(e, 0x0067_a480) > 0
                    && slot_calls(e, 0x350) == 0,
            ]
        },
    );
    // `SetLockedLocation` in slot 0x1c0: the missed packages were asked for (so the last call on
    // the actor's process is made) and no stand-in was called.
    reaches_6(
        0x0090_c3e0,
        &WIDE_TURNS,
        missed_words,
        &["slot 0x1c0's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x1c0, 0x008d_8080)
                    && calls_6(e, 0x0047_f590) > 0
                    && slot_calls(e, 0x1c0) == 0,
            ]
        },
    );
    reaches_6(
        0x0091_25b0,
        &MOST,
        |w| {
            let mut words = process_actor_6(w);
            let time = w.pick6(&[0x4140_0000, 0x3f80_0000, 0x7f80_0001]);
            words.extend([w.objects[7], time]);
            words
        },
        &["slot 0x34c's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x34c, 0x008d_0540)
                    && calls_5(e, 0x0067_8670) > 0
                    && slot_calls(e, 0x34c) == 0,
            ]
        },
    );
    reaches_6(
        0x0090_c3e0,
        &WIDE_TURNS,
        |w| {
            let mut words = process_actor_6(w);
            words.push(0);
            words
        },
        &["slot 0x7f4's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x7f4, 0x0091_2b00)
                    && slot_calls(e, 0x7f4) == 0
                    && calls(e, 0x0067_59e0) > 0,
            ]
        },
    );
    reaches_6(
        0x0090_8f70,
        &MOST_TURNS,
        process_actor_6,
        &["slot 0x7c8's body", "slot 0x7b4's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x7c8, 0x0090_d620)
                    && slot_calls(e, 0x7c8) == 0
                    && calls_5(e, 0x0067_6140) > 0,
                holds(e, seen[1], 0x7b4, 0x0090_9430)
                    && slot_calls(e, 0x7b4) == 0
                    && calls_6(e, 0x008a_2d40) > 0,
            ]
        },
    );
    reaches_6(
        0x0091_2b00,
        &MOST,
        process_actor_6,
        &["slot 0x7f8's body"],
        |e, seen| {
            vec![
                holds(e, seen[1], 0x7f8, 0x0091_2db0)
                    && slot_calls(e, 0x7f8) == 0
                    && calls(e, 0x0067_6280) > 0,
            ]
        },
    );
}
