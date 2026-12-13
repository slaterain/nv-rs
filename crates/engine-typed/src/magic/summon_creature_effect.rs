//! `SummonCreatureEffect` (the Xbox PDB unit `summoncreatureeffect`, translated in
//! `summoncreatureeffect.rs`): the constructor, destructor and deleting destructor, `Copy`,
//! the factory, `CheckTarget`, `Start`, `Finish`, `Update`, `DoSummon`, the spot search and
//! its scoring, the fit test, the limit on the player's summons, and the save size, save,
//! load and init load.
//!
//! **Native.** The base `AssociatedItemEffect` methods and the Havok, particle and process
//! helpers are calls by address; the leaf family's word and point helpers are typed calls. The
//! x87 steps are the engine's helpers, each float stored where the exe stores one.

use super::FAMILY;
use engine_core::prelude::*;

/// `SummonCreatureEffect`'s vtable (`0107c2ac`, RTTI `.?AVSummonCreatureEffect@@`).
const SUMMON_CREATURE_EFFECT_VTABLE: u32 = 0x0107_c2ac;
/// `ActiveEffect` fields (Xbox PDB).
const ELAPSED_SECONDS: u32 = 0x4;
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
/// `SummonCreatureEffect` fields (Xbox PDB).
const SUMMONED_CREATURE: u32 = 0x4c;
const TARGET_SET: u32 = 0x50;
const APPEAR_TIME: u32 = 0x54;
const APPEAR_LOCATION: u32 = 0x58;
const APPEAR_ROTATION: u32 = 0x64;
const PLACEMENT: u32 = 0x70;
const CACHED: u32 = 0x71;

/// The allocators `00401000` and `00aa13e0` (cdecl, one word: the size) and the free
/// `00401030` (cdecl).
const ALLOCATE: u32 = 0x0040_1000;
const ALLOCATE_AA13E0: u32 = 0x00aa_13e0;
const FREE: u32 = 0x0040_1030;
/// The `AssociatedItemEffect` constructor `00806c20` (thiscall, three words) and
/// `AssociatedItemEffect::CopyData` (engine map, `00806d50`; one word).
const ASSOCIATED_ITEM_EFFECT_CONSTRUCTOR: u32 = 0x0080_6c20;
const ASSOCIATED_ITEM_EFFECT_COPY_DATA: u32 = 0x0080_6d50;
/// The `ActiveEffect` destructor body `0080d930`.
const ACTIVE_EFFECT_DESTRUCTOR: u32 = 0x0080_d930;
/// Three words at `011f426c` (a point).
const DEFAULT_POINT: u32 = 0x011f_426c;
/// `MagicItem::Preload` and `MagicItem::Unload` (engine map, `0040a420`, `0040b800`;
/// thiscall, one word).
const MAGIC_ITEM_PRELOAD: u32 = 0x0040_a420;
const MAGIC_ITEM_UNLOAD: u32 = 0x0040_b800;
/// `0059bb30` (thiscall): the effect's `pTarget` (+0x24).
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`; thiscall).
const TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `00430830` (thiscall): the address of the reference's word at +0x24 (its rotation).
const REFERENCE_ROTATION: u32 = 0x0043_0830;
/// The reference's vtable slot +0x1F4 (no stack words): the address of its position.
const SLOT_POSITION: u32 = 0x1f4;
/// `"SpecialIdle_SummonEffect"` (`0107c308`) and `"Hit"` (`0103275c`).
const SPECIAL_IDLE_SUMMON_EFFECT: u32 = 0x0107_c308;
const HIT: u32 = 0x0103_275c;
/// `005b9e80` and `005c53d0` (cdecl, one float each; answers in `ST0`).
const DIRECTION_ANGLE_A: u32 = 0x005b_9e80;
const DIRECTION_ANGLE_B: u32 = 0x005c_53d0;
/// `004a3760` (cdecl, three words: out point, float, point): the point scaled.
const POINT_SCALED: u32 = 0x004a_3760;
/// The float the direction is scaled by (`0101e6ec`; also the smallest bound size).
const SMALLEST_BOUND_SCALE: u32 = 0x0101_e6ec;
/// `00825c00` (thiscall): the word at +0x14, native in the scene family.
const WORD_14: u32 = 0x0082_5c00;
/// `008d6f30` (thiscall): the reference's word at +0x40 (its cell).
const REFERENCE_CELL: u32 = 0x008d_6f30;
/// `006890b0` (cdecl, twelve words): makes a temporary particle
/// effect; `00689920` (thiscall, one word: a name) and `00490e40` (thiscall) on it.
const MAKE_PARTICLE_EFFECT: u32 = 0x0068_90b0;
const PARTICLE_SET_NAME: u32 = 0x0068_9920;
const PARTICLE_ANIMATION_TIME: u32 = 0x0049_0e40;
/// `004b6220` (cdecl, three words): a float in `ST0` (the time the creature appears).
const ANIMATION_TIME: u32 = 0x004b_6220;
/// The creature's vtable slots: +0x22C (one word, here 0: a byte), +0xC4 (one word, here 1),
/// +0x100 (no stack words: whether it is an actor), +0x1FC (one word, here 0), +0x260 (no
/// stack words).
const SLOT_22C: u32 = 0x22c;
const SLOT_C4: u32 = 0xc4;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_1FC: u32 = 0x1fc;
const SLOT_260: u32 = 0x260;
/// The process's vtable slot +0x694 (one word, here 1).
const PROCESS_SLOT_694: u32 = 0x694;
/// `Actor::Kill` (engine map, `0089d900`; thiscall, two words).
const ACTOR_KILL: u32 = 0x0089_d900;
/// `HighProcess::FadeAndDelete` (engine map, `008feab0`; thiscall, one word).
const FADE_AND_DELETE: u32 = 0x008f_eab0;
/// `CommandEffect::CleanupCommandedActor` (engine map, `0080b9e0`; cdecl, three words),
/// `0080b8f0` (cdecl, two words) and
/// `CommandEffect::InitCommandedActor` (engine map, `0080b850`; cdecl, two words).
const CLEANUP_COMMANDED_ACTOR: u32 = 0x0080_b9e0;
const COMMAND_EFFECT_STEP: u32 = 0x0080_b8f0;
const INIT_COMMANDED_ACTOR: u32 = 0x0080_b850;
/// `ActiveEffect::Dispel` (engine map, `00804210`; thiscall, one word).
const ACTIVE_EFFECT_DISPEL: u32 = 0x0080_4210;
/// The player (`PlayerCharacter*` global at `011dea3c`); its `MagicTarget` base is at +0x94.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MAGIC_TARGET: u32 = 0x94;
/// The reference `00828b20` measures from (`011dcc58`, set by `00828cb0` before sorting).
const SORT_REFERENCE: u32 = 0x011d_cc58;
/// `qsort` (engine map, `00ec6f20`; cdecl, four words).
const QSORT: u32 = 0x00ec_6f20;
/// The floats `00828dc0` starts from (`0101b2d0`, `01013d84`).
const NEAR_DISTANCE: u32 = 0x0101_b2d0;
const FAR_DISTANCE: u32 = 0x0101_3d84;
/// `00439ef0` (thiscall on a point, two words: out point, other point): the difference;
/// `00439e90` (thiscall on a point, two words: out point, other point): another combination.
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_COMBINE: u32 = 0x0043_9e90;
/// `00457990` (thiscall on a point): its length in `ST0`.
const POINT_LENGTH: u32 = 0x0045_7990;
/// Nine words at `011a9448` (a 3x3 matrix) that `00828dc0` copies.
const REFERENCE_MATRIX: u32 = 0x011a_9448;
/// `004a0c90` (thiscall on a matrix, one float), `NiMatrix3::Inverse` (engine map,
/// `004b45b0`; one word: the out matrix), `004b3ae0` (cdecl, three words: out point, point,
/// matrix), `004a0c10` (thiscall on a point).
const MATRIX_FROM_ANGLE: u32 = 0x004a_0c90;
const MATRIX_INVERSE: u32 = 0x004b_45b0;
const MATRIX_TIMES_POINT: u32 = 0x004b_3ae0;
const NORMALIZE_POINT: u32 = 0x004a_0c10;
/// `00408820` (cdecl, one float): a float in `ST0`.
const ABSOLUTE: u32 = 0x0040_8820;
/// The `double` constant `00828dc0` and `00828f00` scale by (`01011588`).
const SCALE_FACTOR: u32 = 0x0101_1588;
/// `__RTDynamicCast` (engine map, `00ec43fb`; cdecl, five words) and the type descriptors used
/// with it (`01183028` the source type, `01183108` and `011846d4` the targets).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_ACTOR: u32 = 0x0118_46d4;
/// `006733e0` (thiscall): the effect's word at +0x48 (`pAssociatedItem`).
const ASSOCIATED_ITEM: u32 = 0x0067_33e0;
/// `TESBoundObject::GetBoundSize` (engine map, `0050ebf0`; thiscall): a float in `ST0`.
const BOUND_SIZE: u32 = 0x0050_ebf0;
/// The `double`s `00828f00` uses (`010240c0`, `01020758`).
const MINIMUM_BOUND: u32 = 0x0102_40c0;
const QUERY_LIFT: u32 = 0x0102_0758;
/// The Havok helpers of `00828f00` (thiscall unless noted): `bhkSphereShape` constructor
/// (`0056e950`, two words), filter info (`00622290`, three words), `0056e090`, `004ae750`,
/// `0056e120`, `bhkSimpleShapePhantom` constructor (`0056e2d0`, one word), the cell's world
/// (`004543c0`), `bhkWorldObject::Add` (`00c85810`, one word), collector constructors
/// (`00620ff0`, `00621290`), `004a3e00` (cdecl, two words), `hkpAllCdPointCollector` query
/// (`00c9eba0`, four words), `00621210` (one word), `005609f0`, `bhkPhantom::Remove`
/// (`00c9f420`), the destructors (`006211b0`, `00c9eec0`, `0056ea90`).
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0056_e950;
const FILTER_INFO: u32 = 0x0062_2290;
const PHANTOM_INFO_CONSTRUCT: u32 = 0x0056_e090;
const SHAPE_HAVOK_OBJECT: u32 = 0x004a_e750;
const PHANTOM_INFO_SET: u32 = 0x0056_e120;
const PHANTOM_CONSTRUCT: u32 = 0x0056_e2d0;
const CELL_WORLD: u32 = 0x0045_43c0;
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
const COLLECTOR_CONSTRUCT: u32 = 0x0062_0ff0;
const VECTOR_CONSTRUCT: u32 = 0x0062_1290;
const VECTOR_FROM_POINT: u32 = 0x004a_3e00;
const PHANTOM_QUERY: u32 = 0x00c9_eba0;
const COLLECTOR_RESULT: u32 = 0x0062_1210;
const RESULT_HAS_HIT: u32 = 0x0056_09f0;
const PHANTOM_REMOVE: u32 = 0x00c9_f420;
const COLLECTOR_DESTROY: u32 = 0x0062_11b0;
const PHANTOM_DESTROY: u32 = 0x00c9_eec0;
const PHANTOM_INFO_DESTROY: u32 = 0x0056_ea90;
/// `TESObjectREFR::GetRelevantWaterHeight` (engine map, `0057b0a0`): a float in `ST0`.
const REFERENCE_WATER_HEIGHT: u32 = 0x0057_b0a0;
/// The pick helpers (thiscall): constructor (`004a3c20`), `008c71b0` (one word),
/// `004a39f0` (one word), `004a3f70` (one word), the two ends (`004a3da0`, `004a3eb0`, one
/// word each), `TES::Pick` (engine map, `00458420`, one word, on the object at `011dea10`),
/// `005c53f0` (one word).
const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_STORE_WORD: u32 = 0x008c_71b0;
const PICK_SET_FILTER: u32 = 0x004a_39f0;
const PICK_SET_LAYER: u32 = 0x004a_3f70;
const PICK_FROM: u32 = 0x004a_3da0;
const PICK_TO: u32 = 0x004a_3eb0;
const TES_PICK: u32 = 0x0045_8420;
const TES: u32 = 0x011d_ea10;
const PICK_RESULT: u32 = 0x005c_53f0;
/// The data handler (`011c3f2c`) and `004698a0` (thiscall, eight words):
/// places a new reference.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const CREATE_REFERENCE: u32 = 0x0046_98a0;
/// `TESObjectREFR::GetWorldSpace` (engine map, `00575d70`), `::SetLocationOnReference`
/// (`00575830`, one word), `::SetDelete` (`00564930`, one word), `0055d520` (its name).
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const SET_DELETE: u32 = 0x0056_4930;
const REFERENCE_NAME: u32 = 0x0055_d520;
/// The effect's `EffectSetting` (`007df1d0`), the effect setting's name into a stack string
/// (`004046b0`, one word), the string's destructor (`004037d0`) and the print `005b5e40`
/// (cdecl, format and one word).
const EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_NAME: u32 = 0x0040_46b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const PRINT: u32 = 0x005b_5e40;
/// `ValueAndConditionsEffect::GetSaveSize` (engine map, `00806da0`), `AssociatedItemEffect::
/// SaveGame`, `::LoadGame`, `::InitLoadGame` (`00806de0`, `00806e30`, `00806e70`).
const BASE_GET_SAVE_SIZE: u32 = 0x0080_6da0;
const BASE_SAVE_GAME: u32 = 0x0080_6de0;
const BASE_LOAD_GAME: u32 = 0x0080_6e30;
const BASE_INIT_LOAD_GAME: u32 = 0x0080_6e70;
/// The save game object (`011de45c`), `TESSaveLoadGame::SaveNumericID` and `::LoadNumericID`
/// (engine map, `00857a10`, `00857aa0`), its raw write (`008579b0`) and read (`008579e0`).
const SAVE_GAME: u32 = 0x011d_e45c;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
/// `004839c0` (cdecl, one word): resolves a loaded form id.
const RESOLVE_FORM: u32 = 0x0048_39c0;
/// The magic target's vtable slot +8 (no stack words): its effect list.
const SLOT_ACTIVE_EFFECT_LIST: u32 = 0x8;
/// `004064b0` (thiscall on an `EffectSetting`): a byte; `00403e60`
/// (thiscall, one word: a flag): whether the flag is set.
const SETTING_ARCHETYPE_FLAGGED: u32 = 0x0040_64b0;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
/// `006b9130` (thiscall): the effect's float at +4 (`fElapsedSeconds`) in `ST0`.
const EFFECT_ELAPSED: u32 = 0x006b_9130;
/// The float the oldest search starts from (`01015f5c`).
const START_ELAPSED: u32 = 0x0101_5f5c;
/// `0043d4d0` (thiscall): the address of a setting's value (+4); the setting at `011d171c`
/// is the limit on summoned creatures.
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const SUMMON_LIMIT_SETTING: u32 = 0x011d_171c;

/// The effect's target as an actor (`0059bb30`, then `00822b40` when there is a target), or 0.
fn target_actor(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() == 0 {
        return 0;
    }
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32();
    e.call(TARGET_AS_ACTOR, &args![target]).u32()
}

/// Copies three words.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The save game object.
fn save_game(e: &Engine) -> u32 {
    e.global(SAVE_GAME)
}

// Typed from 0080d4b0
/// `SummonCreatureEffect::CheckTarget` (Xbox PDB; thiscall, `RET 4`): true (`EAX` = 1) when the
/// target is not null and is an actor (`00822b40`).
pub fn summon_check_target(e: &mut Engine, _this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        e.call(TARGET_AS_ACTOR, &args![target]).u32()
    };
    actor != 0
}

// Typed from 00828470
/// The `SummonCreatureEffect` constructor (by the vtable it stores; unnamed in the engine map;
/// `thiscall`, `RET 0xc`): the `AssociatedItemEffect` constructor `00806c20` with the three
/// words, the vtable, the two points (`006815c0`), `pSummonedCreature`, `bTargetSet` and
/// `fAppearTime` cleared, both points set to the three words at `011f426c`, `bPlacement` and
/// `bcached` cleared. Returns `this`.
pub fn summon_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
    e.call(
        ASSOCIATED_ITEM_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, effect],
    );
    e.mem.set_u32(base, SUMMON_CREATURE_EFFECT_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + APPEAR_LOCATION)
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + APPEAR_ROTATION)
    );
    e.mem.set_u32(base + SUMMONED_CREATURE, 0);
    e.mem.set_u8(base + TARGET_SET, 0);
    e.mem.set_f32(base + APPEAR_TIME, 0.0);
    copy_point(e, base + APPEAR_LOCATION, DEFAULT_POINT);
    copy_point(e, base + APPEAR_ROTATION, DEFAULT_POINT);
    e.mem.set_u8(base + PLACEMENT, 0);
    e.mem.set_u8(base + CACHED, 0);
    this
}

// Typed from 00828590
/// The `SummonCreatureEffect` destructor (unnamed in the engine map): the vtable; when
/// `bcached` is set and there is a spell, unloads it (`0040b800` with 1); then the
/// `ActiveEffect` destructor body `0080d930`.
pub fn summon_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SUMMON_CREATURE_EFFECT_VTABLE);
    if e.mem.u8(base + CACHED) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        e.call(MAGIC_ITEM_UNLOAD, &args![spell, 1u32]);
    }
    e.call(ACTIVE_EFFECT_DESTRUCTOR, &args![this]);
}

// Typed from 00828560
/// `SummonCreatureEffect::_scalar_deleting_destructor_` (Xbox PDB; thiscall, `RET 4`): the
/// destructor `00828590`, then the free `00401030` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn summon_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_8590, summon_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00828610
/// `SummonCreatureEffect::Copy` (Xbox PDB): allocates a `SummonCreatureEffect` (0x74 bytes),
/// constructs it with this effect's `pCaster`, `pSpell` and `pEffect` (0 when the allocation
/// failed), copies the `AssociatedItemEffect` data (`00806d50`), then `pSummonedCreature`,
/// `bTargetSet`, `fAppearTime` (`FLD`/`FSTP`), both points and `bPlacement`; when this effect
/// is cached and the summon_copy is not, and there is a spell, the spell is preloaded (`0040a420`
/// with 0); last `bcached`. Returns the summon_copy (the stores go to address 0 when the allocation
/// failed, as in the exe).
pub fn summon_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x74u32]).u32();
    let summon_copy = if block == 0 {
        0
    } else {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_8470,
            summon_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    };
    e.call(ASSOCIATED_ITEM_EFFECT_COPY_DATA, &args![this, summon_copy]);
    let creature = e.mem.u32(base + SUMMONED_CREATURE);
    e.mem.set_u32(summon_copy + SUMMONED_CREATURE, creature);
    let target_set = e.mem.u8(base + TARGET_SET);
    e.mem.set_u8(summon_copy + TARGET_SET, target_set);
    let appear_time = x87_quiet_bits(e.mem.u32(base + APPEAR_TIME));
    e.mem.set_u32(summon_copy + APPEAR_TIME, appear_time);
    copy_point(e, summon_copy + APPEAR_LOCATION, base + APPEAR_LOCATION);
    copy_point(e, summon_copy + APPEAR_ROTATION, base + APPEAR_ROTATION);
    let placement = e.mem.u8(base + PLACEMENT);
    e.mem.set_u8(summon_copy + PLACEMENT, placement);
    if e.mem.u8(base + CACHED) != 0
        && e.mem.u8(summon_copy + CACHED) == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        e.call(MAGIC_ITEM_PRELOAD, &args![spell, 0u32]);
    }
    let cached = e.mem.u8(base + CACHED);
    e.mem.set_u8(summon_copy + CACHED, cached);
    summon_copy
}

// Typed from 00828760
/// Unnamed in the engine map (cdecl, three words): allocates a 0x74-byte
/// `SummonCreatureEffect` (`00401000`) and constructs it with the three words (`00828470`);
/// returns it, or null when the allocation fails.
pub fn summon_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x74u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_8470,
        summon_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 008287e0
/// `SummonCreatureEffect::Start` (Xbox PDB): with a target actor, takes its rotation
/// (`00430830`) and position (slot +0x1F4) as the appear rotation and location, moves the
/// location to the spot `00828cb0` finds (with `pSummonedCreature`) when it finds one, builds
/// the summon particle effect (`006890b0`: the actor's cell, 1.0, the slot +0x14 answer of the
/// effect setting's object at +0x18, the direction `(-r2, r1, 0)` scaled by the float at
/// `0101e6ec` (`004a3760`) where `r1 = 005b9e80(-zrot)` and `r2 = 005c53d0(-zrot)`, the
/// location, 1.0, 7, 0), names it `"SpecialIdle_SummonEffect"` (`00689920`), sets
/// `fAppearTime` from its `"Hit"` time (`00490e40`, `004b6220`), and preloads the spell
/// (`0040a420` with 0) and sets `bcached` unless cached already.
pub fn summon_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    let rotation = e.call(REFERENCE_ROTATION, &args![actor]).u32();
    copy_point(e, base + APPEAR_ROTATION, rotation);
    let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
    copy_point(e, base + APPEAR_LOCATION, position);
    e.with_stack(0x30, |e, frame| {
        let spot = frame.addr();
        let direction = frame.addr() + 0x10;
        let scaled = frame.addr() + 0x20;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spot));
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        if typed_call!(
            FAMILY,
            0x0082_8cb0,
            summon_find_spot(e, this, actor, creature, spot)
        ) {
            copy_point(e, base + APPEAR_LOCATION, spot);
        }
        let angle = -x87_load32(e.mem.u32(base + APPEAR_ROTATION + 8));
        let first = e.call(DIRECTION_ANGLE_A, &args![x87_store32(angle)]).f64();
        let first = x87_store32(first);
        let angle = -x87_load32(e.mem.u32(base + APPEAR_ROTATION + 8));
        let second = e.call(DIRECTION_ANGLE_B, &args![x87_store32(angle)]).f64();
        let second = x87_store32(-second);
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, second, first, 0.0f32)
        );
        let scale = x87_quiet_bits(e.global::<u32>(SMALLEST_BOUND_SCALE));
        e.call(POINT_SCALED, &args![scaled, scale, point]);
        let effect_item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let setting = e.call(WORD_14, &args![effect_item]).u32();
        let object = setting.wrapping_add(0x18);
        // The exe pushes the two points (copied onto its stack) before the two calls that give
        // the first words.
        let mut points = vec![];
        for i in 0..3 {
            points.push(e.mem.u32(scaled + 4 * i));
        }
        for i in 0..3 {
            points.push(e.mem.u32(base + APPEAR_LOCATION + 4 * i));
        }
        let model = e.vcall(object, 0x14, &args![]).u32();
        let cell = e.call(REFERENCE_CELL, &args![actor]).u32();
        let mut words = vec![cell, 1.0f32.to_bits(), model];
        words.extend(points);
        words.extend([1.0f32.to_bits(), 7, 0]);
        let particle = e.call(MAKE_PARTICLE_EFFECT, &words).u32();
        e.call(
            PARTICLE_SET_NAME,
            &args![particle, SPECIAL_IDLE_SUMMON_EFFECT],
        );
        let animation = e.call(PARTICLE_ANIMATION_TIME, &args![particle]).u32();
        let time = e
            .call(
                ANIMATION_TIME,
                &args![animation, SPECIAL_IDLE_SUMMON_EFFECT, HIT],
            )
            .f64();
        e.mem.set_u32(base + APPEAR_TIME, x87_store32(time));
    });
    if e.mem.u8(base + CACHED) == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        e.call(MAGIC_ITEM_PRELOAD, &args![spell, 0u32]);
        e.mem.set_u8(base + CACHED, 1);
    }
}

// Typed from 008289e0
/// `SummonCreatureEffect::Finish` (Xbox PDB): with a summoned creature and a target actor:
/// when the creature has a process (`008d8520`) whose word at +0x28 is null, kills it unless
/// its slot +0x22C (with 0) says otherwise (`0089d900` with 0, 0.0), fades and deletes it
/// (`008feab0`) and cleans up the commanded actor (`0080b9e0` with the target and 1);
/// otherwise cleans up the commanded actor first and then calls the creature's slot +0xC4
/// with 1. `pSummonedCreature` is cleared. Then, when cached and there is a spell, unloads it
/// (`0040b800` with 0) and clears `bcached`.
pub fn summon_finish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if e.mem.u32(base + SUMMONED_CREATURE) != 0 && actor != 0 {
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        let has_free_process =
            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature)) != 0 && {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
                typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
            };
        if has_free_process {
            if !e.vcall(creature, SLOT_22C, &args![0u32]).bool() {
                e.call(ACTOR_KILL, &args![creature, 0u32, 0.0f32]);
            }
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
            e.call(FADE_AND_DELETE, &args![process, creature]);
            e.call(CLEANUP_COMMANDED_ACTOR, &args![creature, actor, 1u32]);
        } else {
            e.call(CLEANUP_COMMANDED_ACTOR, &args![creature, actor, 1u32]);
            e.vcall(creature, SLOT_C4, &args![1u32]);
        }
        e.mem.set_u32(base + SUMMONED_CREATURE, 0);
    }
    if e.mem.u8(base + CACHED) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        e.call(MAGIC_ITEM_UNLOAD, &args![spell, 0u32]);
        e.mem.set_u8(base + CACHED, 0);
    }
}

// Typed from 00828b20
/// Unnamed in the engine map (cdecl, two words: two candidate spots): the `qsort` comparison of
/// `00828cb0`. Scores both against the reference at `011dcc58` (`00828dc0`, rounded to
/// `float`): 0 when equal (`FUCOMPP`), 1 when the second scores higher, -1 otherwise (also
/// when unordered): the best spots come first.
pub fn summon_compare_spots(e: &mut Engine, first: u32, second: u32) -> i32 {
    let reference: u32 = e.global(SORT_REFERENCE);
    let first_score =
        typed_call!(FAMILY, 0x0082_8dc0, summon_score_spot(e, reference, first)).to_bits();
    let reference: u32 = e.global(SORT_REFERENCE);
    let second_score =
        typed_call!(FAMILY, 0x0082_8dc0, summon_score_spot(e, reference, second)).to_bits();
    let first_score = x87_load32(first_score);
    let second_score = x87_load32(second_score);
    if second_score == first_score {
        return 0;
    }
    // FLD first; FLD second; FCOMPP; TEST AH,0x41; JNZ: -1 unless the second is greater.
    if second_score > first_score {
        1
    } else {
        -1
    }
}

// Typed from 00828ba0
/// `SummonCreatureEffect::Update` (Xbox PDB; thiscall, `RET 4`, the seconds unread here):
/// dispels the effect (`00804210` with 0) without a target actor, or once placed when the
/// creature is gone or its slot +0x22C (with 0) answers true. Otherwise, once `fAppearTime` is
/// not above `fElapsedSeconds` (ordered) and not yet placed, summons (`008294e0`), limits the
/// player's summons (`00829970`) when the target is the player, and sets `bPlacement`; then,
/// while the creature's slot +0x22C answers false, runs `0080b8f0` with the creature and the
/// target.
pub fn summon_update(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    let actor = target_actor(e, this);
    let dispel = actor == 0
        || (e.mem.u8(base + PLACEMENT) != 0
            && (e.mem.u32(base + SUMMONED_CREATURE) == 0 || {
                let creature = e.mem.u32(base + SUMMONED_CREATURE);
                e.vcall(creature, SLOT_22C, &args![0u32]).bool()
            }));
    if dispel {
        e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
        return;
    }
    let elapsed = x87_load32(e.mem.u32(base + ELAPSED_SECONDS));
    let appear = x87_load32(e.mem.u32(base + APPEAR_TIME));
    // FLD elapsed; FLD appear; FCOMPP; TEST AH,0x41; JP: on when below or equal.
    if appear <= elapsed && e.mem.u8(base + PLACEMENT) == 0 {
        typed_call!(FAMILY, 0x0082_94e0, summon_do_summon(e, this, actor));
        let player: u32 = e.global(PLAYER);
        if actor == player {
            typed_call!(FAMILY, 0x0082_9970, summon_limit_player_creatures(e, this));
        }
        e.mem.set_u8(base + PLACEMENT, 1);
    }
    if e.mem.u32(base + SUMMONED_CREATURE) != 0 {
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        if !e.vcall(creature, SLOT_22C, &args![0u32]).bool() {
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.call(COMMAND_EFFECT_STEP, &args![creature, actor]);
        }
    }
}

// Typed from 00828cb0
/// Unnamed in the engine map (thiscall, `RET 0xc`: the actor, the creature, an out point): asks
/// `00828da0` for candidate spots (a count and a block of 0xC-byte points); with none, false.
/// Otherwise sorts them (`qsort` with `00828b20`, the actor at `011dcc58`), takes the first one
/// `00828f00` accepts for the creature into `out`, frees the block (`00401030`) and answers
/// whether one was found.
pub fn summon_find_spot(e: &mut Engine, this: Ptr, actor: u32, creature: u32, out: u32) -> bool {
    e.with_stack(4, |e, spots| {
        e.mem.set_u32(spots.addr(), 0);
        let count = typed_call!(
            FAMILY,
            0x0082_8da0,
            summon_candidate_spots(e, this, spots.addr(), actor, creature)
        );
        let block = e.mem.u32(spots.addr());
        if count <= 0 || block == 0 {
            return false;
        }
        e.set_global::<u32>(SORT_REFERENCE, actor);
        e.call(QSORT, &args![block, count, 0xcu32, 0x0082_8b20u32]);
        let mut index = 0;
        while index < count {
            let spot = block.wrapping_add((index as u32).wrapping_mul(0xc));
            if typed_call!(FAMILY, 0x0082_8f00, summon_fits(e, this, creature, spot)) {
                break;
            }
            index += 1;
        }
        if index < count {
            let spot = block.wrapping_add((index as u32).wrapping_mul(0xc));
            copy_point(e, out, spot);
            e.call(FREE, &args![block]);
            return true;
        }
        e.call(FREE, &args![block]);
        false
    })
}

// Typed from 00828da0
/// Unnamed in the engine map (thiscall, `RET 0xc`): the candidate spots; this build answers 0
/// and writes nothing (its two locals are set to 0 and the first returned).
pub fn summon_candidate_spots(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> i32 {
    0
}

// Typed from 00828dc0
/// Unnamed in the engine map (cdecl, two words: a reference and a spot): the spot's score in
/// `ST0`. With `near` the float at `0101b2d0` and `far` the one at `01013d84` and `d` the
/// distance from the reference's position (slot +0x1F4, `00439ef0`, `00457990`): a distance
/// factor `d / near` below `near`, `(far - d) / (far - near)` below `far`, 0.0 beyond; times the
/// square of `1 - 00408820(x)` and times `(y + 1) * double at 01011588`, where `(x, y)` is the
/// offset rotated into the reference's frame (the matrix at `011a9448` turned by the
/// reference's z rotation, `004a0c90`, inverted, `004b45b0`, applied, `004b3ae0`, `004a0c10`).
/// x87, rounded to `float` at each store.
pub fn summon_score_spot(e: &mut Engine, reference: u32, spot: u32) -> f32 {
    let near = x87_quiet_bits(e.global::<u32>(NEAR_DISTANCE));
    let far = x87_quiet_bits(e.global::<u32>(FAR_DISTANCE));
    e.with_stack(0x90, |e, frame| {
        // Locals at their offsets below the exe's EBP.
        let top = frame.addr() + 0x90;
        let local = |offset: u32| top - offset;
        let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        e.call(POINT_DIFFERENCE, &args![spot, local(0x38), position]);
        let distance = e.call(POINT_LENGTH, &args![local(0x38)]).f64();
        let distance = x87_store32(distance);
        // The exe stores 1.0 first; every path below overwrites it.
        let factor = if x87_load32(near) > x87_load32(distance) {
            x87_store32(x87_div(x87_load32(distance), x87_m32(near)))
        } else if x87_load32(far) > x87_load32(distance) {
            let above = x87_sub(x87_load32(far), x87_m32(distance));
            let span = x87_sub(x87_load32(far), x87_m32(near));
            x87_store32(x87_div(above, span))
        } else {
            x87_store32(0.0)
        };
        let rotation = e.call(REFERENCE_ROTATION, &args![reference]).u32();
        copy_point(e, local(0x24), rotation);
        for i in 0..9 {
            let word = e.global::<u32>(REFERENCE_MATRIX + 4 * i);
            e.mem.set_u32(local(0x60) + 4 * i, word);
        }
        let z_rotation = x87_quiet_bits(e.mem.u32(local(0x1c)));
        e.call(MATRIX_FROM_ANGLE, &args![local(0x60), z_rotation]);
        e.call(MATRIX_INVERSE, &args![local(0x60), local(0x84)]);
        e.call(
            MATRIX_TIMES_POINT,
            &args![local(0x18), local(0x38), local(0x60)],
        );
        e.call(NORMALIZE_POINT, &args![local(0x18)]);
        let x = x87_quiet_bits(e.mem.u32(local(0x18)));
        let r = e.call(ABSOLUTE, &args![x]).f64();
        let side = x87_store32(x87_sub(1.0, r));
        let side = x87_store32(x87_mul(x87_load32(side), x87_m32(side)));
        let y = x87_load32(e.mem.u32(local(0x14)));
        let ahead = x87_mul(x87_add(y, 1.0), e.global::<f64>(SCALE_FACTOR));
        let ahead = x87_store32(ahead);
        let score = x87_mul(x87_load32(factor), x87_m32(side));
        let score = x87_store32(x87_mul(score, x87_m32(ahead)));
        f32::from_bits(x87_quiet_bits(score))
    })
}

// Typed from 00828f00
/// Unnamed in the engine map (thiscall, `RET 8`: the creature and a spot; the frame is
/// 16-byte aligned): whether the creature summon_fits at the spot. Its bound size (`0050ebf0` of
/// `pAssociatedItem` cast through `__RTDynamicCast`; below the `double` at `010240c0` it is the
/// float at `0101e6ec`) makes a sphere shape (`0056e950` with `size * double at 01011588`
/// and 1) in a phantom (`0056e2d0`) added to the target actor's cell's world when there is a
/// cell;
/// a Havok query between two points `size * double at 01011588 + double at 01020758` above the
/// spot (`00439e90`, `004a3e00`, `00c9eba0`) decides: a hit (`00621210`, `005609f0`) means
/// false. Otherwise false also when the spot is below the target actor's water height
/// (`0057b0a0` against its position's z) or when a pick (`00458420` on `011dea10`) from the
/// actor's position to the spot, both raised by the `double` at `010240c0`, hits something
/// (`005c53f0`, `005609f0`); else true. The phantom is removed and the shape deleted (slot 0
/// with 1) on every path past the query, and the collectors, the phantom and its info are
/// destroyed before returning.
pub fn summon_fits(e: &mut Engine, this: Ptr, _unused: u32, spot: u32) -> bool {
    let actor = target_actor(e, this);
    let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
    let bound = e
        .call(
            DYNAMIC_CAST,
            &args![item, 0u32, TYPE_TES_FORM, TYPE_BOUND_OBJECT, 0u32],
        )
        .u32();
    let mut size = x87_store32(e.call(BOUND_SIZE, &args![bound]).f64());
    // TEST AH,0x05; JP: replaced only when below (ordered).
    if x87_load32(size) < e.global::<f64>(MINIMUM_BOUND) {
        size = x87_quiet_bits(e.global::<u32>(SMALLEST_BOUND_SCALE));
    }
    let block = e.call(ALLOCATE_AA13E0, &args![0x14u32]).u32();
    let shape = if block == 0 {
        0
    } else {
        let radius = x87_mul(x87_load32(size), e.global::<f64>(SCALE_FACTOR));
        let radius = x87_quiet_bits(x87_store32(radius));
        e.call(SPHERE_SHAPE_CONSTRUCT, &args![block, radius, 1u32])
            .u32()
    };
    e.with_stack(0x9a0, |e, frame| {
        // The exe's EBP is 16-byte aligned; locals sit below it.
        let top = (frame.addr() + 0x990) & !0xf;
        let local = |offset: u32| top - offset;
        let phantom = local(0xb8);
        let info = local(0xa0);
        let first_collector = local(0x470);
        let second_collector = local(0x810);
        e.call(FILTER_INFO, &args![local(0x40), 0x26u32, 0u32, 0u32]);
        e.call(PHANTOM_INFO_CONSTRUCT, &args![info]);
        let filter = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local(0x40)));
        e.mem.set_u32(info, filter);
        let havok_shape = e.call(SHAPE_HAVOK_OBJECT, &args![shape]).u32();
        e.mem.set_u32(local(0x9c), havok_shape);
        e.call(PHANTOM_INFO_SET, &args![local(0x80)]);
        e.call(PHANTOM_CONSTRUCT, &args![phantom, info]);
        if e.call(REFERENCE_CELL, &args![actor]).u32() != 0 {
            let cell = e.call(REFERENCE_CELL, &args![actor]).u32();
            let world = e.call(CELL_WORLD, &args![cell]).u32();
            e.call(WORLD_OBJECT_ADD, &args![phantom, world]);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0xd0)));
        e.call(COLLECTOR_CONSTRUCT, &args![first_collector]);
        e.call(COLLECTOR_CONSTRUCT, &args![second_collector]);
        e.call(VECTOR_CONSTRUCT, &args![local(0x830)]);
        for (vector, point, combined, height) in [
            (local(0xd0), local(0x840), local(0x84c), local(0x834)),
            (local(0x830), local(0x85c), local(0x868), local(0x850)),
        ] {
            let lift = x87_add(
                x87_mul(x87_load32(size), e.global::<f64>(SCALE_FACTOR)),
                e.global::<f64>(QUERY_LIFT),
            );
            e.mem.set_u32(height, x87_store32(lift));
            let lift = x87_quiet_bits(e.mem.u32(height));
            let offset = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, 0.0f32, 0.0f32, lift)
            );
            let raised = e.call(POINT_COMBINE, &args![spot, combined, offset]).u32();
            e.call(VECTOR_FROM_POINT, &args![vector, raised]);
        }
        e.call(
            PHANTOM_QUERY,
            &args![
                phantom,
                local(0xd0),
                local(0x830),
                second_collector,
                first_collector
            ],
        );
        let result = e
            .call(COLLECTOR_RESULT, &args![first_collector, local(0x869)])
            .u32();
        let summon_fits = if e.call(RESULT_HAS_HIT, &args![result]).bool() {
            e.call(PHANTOM_REMOVE, &args![phantom]);
            if shape != 0 {
                e.vcall(shape, 0, &args![1u32]);
            }
            false
        } else {
            e.call(PHANTOM_REMOVE, &args![phantom]);
            if shape != 0 {
                e.vcall(shape, 0, &args![1u32]);
            }
            let water = e.call(REFERENCE_WATER_HEIGHT, &args![actor]).f64();
            let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
            let z = x87_load32(e.mem.u32(position + 8));
            // FCOMP; TEST AH,0x05; JP: fails only when below (ordered).
            if z < water {
                false
            } else {
                let pick = local(0x950);
                let pick_word = local(0x954);
                let from = local(0x960);
                let to = local(0x96c);
                e.call(PICK_CONSTRUCT, &args![pick]);
                e.call(PICK_STORE_WORD, &args![pick_word, 0u32]);
                e.call(PICK_SET_FILTER, &args![pick_word, 0x26u32]);
                let word = e.mem.u32(pick_word);
                e.call(PICK_SET_LAYER, &args![pick, word]);
                let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
                copy_point(e, from, position);
                let raised = x87_add(
                    x87_load32(e.mem.u32(from + 8)),
                    e.global::<f64>(MINIMUM_BOUND),
                );
                e.mem.set_u32(from + 8, x87_store32(raised));
                copy_point(e, to, spot);
                let raised = x87_add(
                    x87_load32(e.mem.u32(to + 8)),
                    e.global::<f64>(MINIMUM_BOUND),
                );
                e.mem.set_u32(to + 8, x87_store32(raised));
                e.call(PICK_FROM, &args![pick, from]);
                e.call(PICK_TO, &args![pick, to]);
                let tes: u32 = e.global(TES);
                e.call(TES_PICK, &args![tes, pick]);
                let result = e
                    .call(PICK_RESULT, &args![local(0x920), local(0x96d)])
                    .u32();
                !e.call(RESULT_HAS_HIT, &args![result]).bool()
            }
        };
        e.call(COLLECTOR_DESTROY, &args![second_collector]);
        e.call(COLLECTOR_DESTROY, &args![first_collector]);
        e.call(PHANTOM_DESTROY, &args![phantom]);
        e.call(PHANTOM_INFO_DESTROY, &args![info]);
        summon_fits
    })
}

// Typed from 008294e0
/// `SummonCreatureEffect::DoSummon` (Xbox PDB; thiscall, `RET 4`; the word is not read: the
/// target actor is asked again). With a target actor: without a creature form
/// (`pAssociatedItem` cast through `__RTDynamicCast`) it prints the effect setting's name with
/// `"GAME EFFECTS: %s effect has no associated creature"`. Otherwise it places a reference of
/// the form at the appear location and rotation in the actor's cell and world space
/// (`004698a0` on `011c3f2c`). An actor reference becomes `pSummonedCreature`: placed
/// (`00575830`), its slots +0x1FC (with 0) and +0x260 run, it becomes the target's commanded
/// actor (`0080b850`) and its process's slot +0x694 gets 1. Any other reference is reported
/// (`"GAME EFFECTS: %s summoned a non-actor."` with the target's name) and deleted (`00564930`
/// with 1). The exe's last branch (no reference and no form: `"DEFAULT: %s effect unable to
/// create reference."`) cannot run, since a null form returned earlier; it is translated all
/// the same.
pub fn summon_do_summon(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    let item = e.call(ASSOCIATED_ITEM, &args![this]).u32();
    let form = e
        .call(
            DYNAMIC_CAST,
            &args![item, 0u32, TYPE_TES_FORM, TYPE_BOUND_OBJECT, 0u32],
        )
        .u32();
    if form == 0 {
        print_setting_name(e, this, NO_ASSOCIATED_CREATURE);
        return;
    }
    let world_space = e.call(REFERENCE_WORLD_SPACE, &args![actor]).u32();
    let cell = e.call(REFERENCE_CELL, &args![actor]).u32();
    let handler: u32 = e.global(DATA_HANDLER);
    let reference = e
        .call(
            CREATE_REFERENCE,
            &args![
                handler,
                form,
                base + APPEAR_LOCATION,
                base + APPEAR_ROTATION,
                cell,
                world_space,
                0u32,
                0u32,
                0u32
            ],
        )
        .u32();
    if reference != 0 {
        if e.vcall(reference, SLOT_IS_ACTOR, &args![]).bool() {
            e.mem.set_u32(base + SUMMONED_CREATURE, reference);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.call(
                SET_LOCATION_ON_REFERENCE,
                &args![creature, base + APPEAR_LOCATION],
            );
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.vcall(creature, SLOT_1FC, &args![0u32]);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.vcall(creature, SLOT_260, &args![]);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.call(INIT_COMMANDED_ACTOR, &args![creature, actor]);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
            e.vcall(process, PROCESS_SLOT_694, &args![1u32]);
        } else {
            let name = e.call(REFERENCE_NAME, &args![actor]).u32();
            e.call(PRINT, &args![SUMMONED_A_NON_ACTOR, name]);
            e.call(SET_DELETE, &args![reference, 1u32]);
        }
    } else if form == 0 {
        // Unreachable: a null form returned above.
        print_setting_name(e, this, UNABLE_TO_CREATE_REFERENCE);
    }
}

/// `"GAME EFFECTS: %s effect has no associated creature"` (`0107c37c`),
/// `"GAME EFFECTS: %s summoned a non-actor."` (`0107c354`) and
/// `"DEFAULT: %s effect unable to create reference."` (`0107c324`).
const NO_ASSOCIATED_CREATURE: u32 = 0x0107_c37c;
const SUMMONED_A_NON_ACTOR: u32 = 0x0107_c354;
const UNABLE_TO_CREATE_REFERENCE: u32 = 0x0107_c324;

/// Prints the effect setting's name (`007df1d0`, `004046b0` into a stack string, `00559450`)
/// with `format` (`005b5e40`) and destroys the string (`004037d0`).
fn print_setting_name(e: &mut Engine, this: Ptr, format: u32) {
    e.with_stack(8, |e, text| {
        let setting = e.call(EFFECT_SETTING, &args![this]).u32();
        let string = e.call(SETTING_NAME, &args![setting, text]).u32();
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        e.call(PRINT, &args![format, name]);
        e.call(STRING_DESTROY, &args![text]);
    });
}

// Typed from 00829720
/// `SummonCreatureEffect::GetSaveSize` (Xbox PDB; thiscall, `RET 4`; 16-bit sums): the base size
/// (`00806da0` with the same word) plus 4 + 1, plus 4 + 0xC + 0xC without a summoned creature.
pub fn summon_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = e.call(BASE_GET_SAVE_SIZE, &args![this, argument]).u16();
    size = size.wrapping_add(4);
    size = size.wrapping_add(1);
    if e.mem.u32(this.addr() + SUMMONED_CREATURE) == 0 {
        size = size.wrapping_add(4);
        size = size.wrapping_add(0xc);
        size = size.wrapping_add(0xc);
    }
    size
}

// Typed from 008297a0
/// `SummonCreatureEffect::SaveGame` (Xbox PDB; thiscall, `RET 4`): the base data (`00806de0`),
/// the creature's form id (its word at +0xC, `0084e3a0`; 0 without one) as a numeric id
/// (`00857a10`), `bTargetSet` (1 byte), and without a creature `fAppearTime` and both points
/// (`008579b0`).
pub fn summon_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(BASE_SAVE_GAME, &args![this, argument]);
    e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), 0);
        if e.mem.u32(base + SUMMONED_CREATURE) != 0 {
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, creature));
            e.mem.set_u32(id.addr(), form_id);
        }
        let save = save_game(e);
        e.call(SAVE_NUMERIC_ID, &args![save, id, 4u32]);
    });
    let save = save_game(e);
    e.call(SAVE_WRITE, &args![save, base + TARGET_SET, 1u32]);
    if e.mem.u32(base + SUMMONED_CREATURE) == 0 {
        let save = save_game(e);
        e.call(SAVE_WRITE, &args![save, base + APPEAR_TIME, 4u32]);
        let save = save_game(e);
        e.call(SAVE_WRITE, &args![save, base + APPEAR_LOCATION, 0xcu32]);
        let save = save_game(e);
        e.call(SAVE_WRITE, &args![save, base + APPEAR_ROTATION, 0xcu32]);
    }
}

// Typed from 00829850
/// `SummonCreatureEffect::LoadGame` (Xbox PDB; thiscall, `RET 4`): the base data (`00806e30`),
/// the creature's numeric id into `pSummonedCreature` (`00857aa0`, whose byte answer is kept)
/// and `bTargetSet`; with a zero id and a zero answer it also reads `fAppearTime` and both
/// points and clears `bPlacement`, otherwise sets `bPlacement`.
pub fn summon_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(BASE_LOAD_GAME, &args![this, argument]);
    e.with_stack(4, |e, id| {
        let save = save_game(e);
        let answer = e.call(LOAD_NUMERIC_ID, &args![save, id, 4u32]).u8();
        let creature = e.mem.u32(id.addr());
        e.mem.set_u32(base + SUMMONED_CREATURE, creature);
        let save = save_game(e);
        e.call(SAVE_READ, &args![save, base + TARGET_SET, 1u32]);
        if creature == 0 && answer == 0 {
            let save = save_game(e);
            e.call(SAVE_READ, &args![save, base + APPEAR_TIME, 4u32]);
            let save = save_game(e);
            e.call(SAVE_READ, &args![save, base + APPEAR_LOCATION, 0xcu32]);
            let save = save_game(e);
            e.call(SAVE_READ, &args![save, base + APPEAR_ROTATION, 0xcu32]);
            e.mem.set_u8(base + PLACEMENT, 0);
        } else {
            e.mem.set_u8(base + PLACEMENT, 1);
        }
    });
}

// Typed from 00829900
/// `SummonCreatureEffect::InitLoadGame` (Xbox PDB; thiscall, `RET 4`): the base step
/// (`00806e70`); with a loaded creature id, resolves it (`004839c0`) and casts it through
/// `__RTDynamicCast` (`01183028` to `011846d4`) into `pSummonedCreature`, dispelling the effect
/// (`00804210` with 1) when that gives null.
pub fn summon_init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(BASE_INIT_LOAD_GAME, &args![this, argument]);
    let id = e.mem.u32(base + SUMMONED_CREATURE);
    if id == 0 {
        return;
    }
    let form = e.call(RESOLVE_FORM, &args![id]).u32();
    let creature = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_ACTOR, 0u32],
        )
        .u32();
    e.mem.set_u32(base + SUMMONED_CREATURE, creature);
    if e.mem.u32(base + SUMMONED_CREATURE) == 0 {
        e.call(ACTIVE_EFFECT_DISPEL, &args![this, 1u32]);
    }
}

// Typed from 00829970
/// `SummonCreatureEffect::LimitPlayerSummonedCreatures` (Xbox PDB): counts the player's effects
/// (its magic target's list, slot +8, until an empty node) whose effect setting has the byte
/// `004064b0` and flag 0x40000, keeping the one with the largest `fElapsedSeconds`
/// (`006b9130`, starting from the float at `01015f5c`, ordered `<`); when the count is above
/// the integer setting at `011d171c` (`0043d4d0`), dispels that oldest one (`00804210` with 0).
pub fn summon_limit_player_creatures(e: &mut Engine, _this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let target = player.wrapping_add(PLAYER_MAGIC_TARGET);
    let mut node = e.vcall(target, SLOT_ACTIVE_EFFECT_LIST, &args![]).u32();
    let mut oldest = 0u32;
    let mut best = x87_quiet_bits(e.global::<u32>(START_ELAPSED));
    let mut count = 0i32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let setting = e.call(EFFECT_SETTING, &args![effect]).u32();
        if e.call(SETTING_ARCHETYPE_FLAGGED, &args![setting]).bool()
            && e.call(SETTING_HAS_FLAG, &args![setting, 0x40000u32]).bool()
        {
            count = count.wrapping_add(1);
            let elapsed = e.call(EFFECT_ELAPSED, &args![effect]).f64();
            // FLD best; FCOMPP; TEST AH,0x05; JP: on only when best is below (ordered).
            if x87_load32(best) < elapsed {
                oldest = effect;
                best = x87_store32(e.call(EFFECT_ELAPSED, &args![effect]).f64());
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if oldest != 0 {
        let limit = e
            .call(SETTING_INT_VALUE, &args![SUMMON_LIMIT_SETTING])
            .u32();
        if count > e.mem.u32(limit) as i32 {
            e.call(ACTIVE_EFFECT_DISPEL, &args![oldest, 0u32]);
        }
    }
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d4b0, summon_check_target(Ptr, u32) -> bool),
        entry!(0x0082_8470, summon_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_8560, summon_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_8590, summon_destroy(Ptr)),
        entry!(0x0082_8610, summon_copy(Ptr) -> u32),
        entry!(0x0082_8760, summon_make(u32, u32, u32) -> u32),
        entry!(0x0082_87e0, summon_start(Ptr)),
        entry!(0x0082_89e0, summon_finish(Ptr)),
        entry!(0x0082_8b20, summon_compare_spots(u32, u32) -> i32),
        entry!(0x0082_8ba0, summon_update(Ptr, u32)),
        entry!(0x0082_8cb0, summon_find_spot(Ptr, u32, u32, u32) -> bool),
        entry!(0x0082_8da0, summon_candidate_spots(Ptr, u32, u32, u32) -> i32),
        entry!(0x0082_8dc0, summon_score_spot(u32, u32) -> f32),
        entry!(0x0082_8f00, summon_fits(Ptr, u32, u32) -> bool),
        entry!(0x0082_94e0, summon_do_summon(Ptr, u32)),
        entry!(0x0082_9720, summon_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_97a0, summon_save_game(Ptr, u32)),
        entry!(0x0082_9850, summon_load_game(Ptr, u32)),
        entry!(0x0082_9900, summon_init_load_game(Ptr, u32)),
        entry!(0x0082_9970, summon_limit_player_creatures(Ptr)),
    ]
}
