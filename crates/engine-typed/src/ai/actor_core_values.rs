//! `Actor` (the Xbox PDB's `fallout/ai/actor` unit), part 2: the base form tests, the breath
//! timer, the editor location, the disposition modifiers and the actor value changes (batches
//! ai-001 and ai-002, `0087f200` up to `00881360`).
//!
//! - The base form's tests and getters: the component's slot 0x44 test (`0087f200`), the random
//!   idle test (`0087f260`), the creature flag tests (`0087f390`, `0087f3b0`), `Actor::GetEssential`
//!   (`0087f3d0`, with JIP LN's teammate seam at `0087f427`) and its flag test (`0087f480`), the
//!   respawn flag (`0087f4a0`), the sex (`0087f4c0`), the base form's slot 0x144 (`0087f4e0`), the
//!   extra data's byte or the component's (`0087f510`), the byte at +0x90 (`0087f990`), actor value
//!   0x15 as a number (`0087f9c0`) and the calculated level (`0087f9f0`).
//! - `Actor::CheckBreathTimer` (`0087f660`) and the map marker's location name (`0087f6c0`).
//! - The editor location: its world space and interior cell getters (`0087f750`, `0087f7a0`), its
//!   set from the actor's place (`0087f800`) or from given values (`0087f890`), its test
//!   (`0087f900`) and its read back (`0087f920`).
//! - The process's slots 0x118 and 0x4a0 (`0087fa10`), 0x120 (`0087fa60`) and
//!   `Actor::EndMovement` (`0087faa0`).
//! - The disposition modifiers: the removal of one (`0087fad0`), the add towards the player
//!   (`0087fb40`), the value towards an actor (`0087fcb0`), `Actor::ClearDispositionModifiers`
//!   (`0087fd20`) and the disposition score towards another actor (`0087fd90`).
//! - The actor values: the value's floor (`00880370`), the modifier list's add (`00880690`), the
//!   slots 0x394 and 0x3b4 with an integer (`008806d0`, `00881330`), the change through slot 0x490
//!   (`00880700`), the adjusted integer change (`00880850`) and its float pass (`00880890`),
//!   `Actor::DifficultyLevelAdjustHealthModifier` (`008808a0`), the skill test (`008808f0`), the
//!   container changes' test (`00880910`), the six changes through the process or the modifier
//!   list, by an integer and by a float (`00880950`, `00880ad0`, `00880c70`, `00880e00`,
//!   `00880fb0`, `00881130`) and the add to the current value (`00881360`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's base form,
//! original base and container changes, the forms' base form tests, the settings' values, the
//! interior test, the extra data lookup, the position, the parent cell, the combat byte, the C
//! runtime's `_ftol2`, `operator new`, `operator delete` and `__RTDynamicCast`). Every slot is
//! called through the slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Most floats are moved: a load that quiets a signalling NaN where the exe loads with `FLD`, an
//! integer loaded with `FILD` (exact, left unrounded where the exe returns it in `ST0`) or stored as
//! a float, a callee's `ST0` stored as a float, compared as the exe's `FCOMP` and flag tests
//! compare it, or truncated by `_ftol2`. The computed ones are each the exe's x87 step at the
//! running thread's precision (`engine_core::x87`): the disposition's sum and the amount's
//! differences (`0087fb40`), the maximum less one (`00880700`), the modifier's product
//! (`008808a0`), the base value plus the damage and the setting less the base (`00881130`) and the
//! current value plus the amount (`00881360`), each stored as a float where the exe stores it.

use super::{
    actor_factions, actor_life_state, actor_p3, actor_p6b, actor_p7, movement, word_as, FAMILY,
};
use crate::{ai_queries, cell_refs, crt, dispatch, draw_f, extra_data, forms, game_update};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul_store32, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The process lists (`ProcessLists`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The exe's doubles: 0.0 (`01012060`), 1.0 (`01012070`) and 100.0 (`01017a40`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// The settings read here: the random idle's byte (`011df7f8`) and the health damage's floor
/// (`011d2664`).
const IDLE_SETTING: u32 = 0x011d_f7f8;
const DAMAGE_FLOOR_SETTING: u32 = 0x011d_2664;
/// Actor fields: the process (+0x68), the actor value owner (+0xa4), the modifier lists (+0xd0,
/// +0xe0), the disposition modifier list (+0xfc), the editor location (+0x160, three floats), its z
/// rotation (+0x16c) and its form (+0x170).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const MODIFIERS_D0: u32 = 0xd0;
const MODIFIERS_E0: u32 = 0xe0;
const DISPOSITION_MODIFIERS: u32 = 0xfc;
const EDITOR_LOCATION: u32 = 0x160;
const EDITOR_Z_ROTATION: u32 = 0x16c;
const EDITOR_FORM: u32 = 0x170;
/// The form types of a world space (0x41) and a cell (0x39), and of an NPC (0x2a).
const WORLD_SPACE_TYPE: u32 = 0x41;
const CELL_TYPE: u32 = 0x39;
const NPC_TYPE: u32 = 0x2a;
/// The form's type byte (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;
/// The actor value helpers (`cdecl`): has a base value (`0066ee10`), has a flag (`00406d70`), its
/// record (`0066e920`) and the change report (`0066ee50`).
const VALUE_HAS_BASE: u32 = 0x0066_ee10;
const VALUE_HAS_FLAG: u32 = 0x0040_6d70;
const VALUE_RECORD: u32 = 0x0066_e920;
const VALUE_CHANGED: u32 = 0x0066_ee50;
/// The value's floor (`00404040`, `cdecl(float)`, `ST0`).
const FLOOR: u32 = 0x0040_4040;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The actor's process (`008d8520`).
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The actor's process word (+0x68), read where the exe reads it in place.
fn process_word(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The reference's base form (`004181e0`, the extra data family's).
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

/// The reference's extra data list (`005d43c0`).
fn extra_list(e: &mut Engine, actor: u32) -> u32 {
    e.call(0x005d_43c0, &args![actor]).u32()
}

/// The leveled creature's original base on an extra data list (`004216f0`).
fn original_base(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0042_16f0,
        extra_data::followers::lev_crea_original_base(e, list)
    )
}

/// The form's type (`00401170`, by address).
fn form_type(e: &mut Engine, form: u32) -> u32 {
    e.call(FORM_TYPE, &args![form]).u32()
}

/// Whether the cell is an interior (`00425fd0`, the game update family's).
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

/// The actor's parent cell (`008d6f30`, the AI queries family's).
fn parent_cell(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    )
}

/// A reference's base form record (`007af430`, the word at +0x20).
fn form_of(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
}

/// `_ftol2` (the C runtime family's): the value truncated, its low word.
fn ftol(e: &mut Engine, value: f64) -> u32 {
    crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, value)
    ))
}

/// An integer as the float the exe stores (`FILD`, `FSTP dword`), its bits: rounded once to the
/// nearest.
fn int_float(value: i32) -> u32 {
    x87_store32(f64::from(value))
}

/// A float's bits as an argument the exe pushes with `FLD`/`FSTP dword [ESP]` (a signalling NaN
/// quieted).
fn pushed(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

/// The actor value owner of an actor that may be null (null stays null).
fn owner_of(actor: u32) -> u32 {
    if actor != 0 {
        actor.wrapping_add(VALUE_OWNER)
    } else {
        0
    }
}

/// Copies a point (three words).
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for at in [0u32, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(at));
        e.mem.set_u32(to.wrapping_add(at), word);
    }
}

// ---- The base form's tests and getters -----------------------------------------------------------

// Typed from 0087f200
/// False when the base form's component at +0x30 answers its slot 0x44 or `008ace90` holds for the
/// actor; true otherwise (`AL`).
pub fn component_44_clear(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let base = base_form(e, actor);
    if e.vcall(base.wrapping_add(0x30), 0x44, &[]).bool() {
        return false;
    }
    !(typed_call!(
        FAMILY,
        0x008a_ce90,
        actor_life_state::is_ghost(e, Ptr::new(actor))
    ) != 0)
}

// Typed from 0087f260
/// Whether the actor may play a random idle (`AL`): not when the base form is a creature
/// (`__RTDynamicCast`) for which `005fbf20` holds, or the actor's slot 0x218 holds, and the setting
/// `011df7f8`'s byte is set or the actor's slot 0x1a0(0) holds; not when `005a29b0` answers a word;
/// not when the base form's component at +0x30 answers both its slots 0x50 and 0x48 (the base form
/// asked again for each).
pub fn may_play_random_idle(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let base = base_form(e, actor);
    let creature = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, base, 0, 0x0118_46e8, 0x0118_3a00, 0)
    );
    let humanoid = creature != 0 && e.call(0x005f_bf20, &args![creature]).bool();
    if humanoid || e.vcall(actor, 0x218, &[]).bool() {
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, IDLE_SETTING)
        );
        if e.mem.u8(setting) != 0 || e.vcall(actor, 0x1a0, &args![0u32]).bool() {
            return false;
        }
    }
    if e.call(0x005a_29b0, &args![actor]).u32() != 0 {
        return false;
    }
    let base = base_form(e, actor);
    if e.vcall(base.wrapping_add(0x30), 0x50, &[]).bool() {
        let base = base_form(e, actor);
        if e.vcall(base.wrapping_add(0x30), 0x48, &[]).bool() {
            return false;
        }
    }
    true
}

// Typed from 0087f390
/// The base form's creature flag 0x20 test (`005f0c40`; `AL`).
pub fn base_flag_20(e: &mut Engine, this: Ptr) -> bool {
    let base = base_form(e, this.addr());
    typed_call!(
        forms::FAMILY,
        0x005f_0c40,
        forms::actor_base::creature_flag_20(e, base)
    )
}

// Typed from 0087f3b0
/// The base form's creature flags test (`005f0ba0`; `AL`).
pub fn base_flags_allow(e: &mut Engine, this: Ptr) -> bool {
    let base = base_form(e, this.addr());
    typed_call!(
        forms::FAMILY,
        0x005f_0ba0,
        forms::actor_base::creature_flags_allow(e, base)
    )
}

// Typed from 0087f3d0
/// `Actor::GetEssential` (Xbox PDB; `AL`): the leveled creature's original base (`004216f0` on the
/// extra data list, asked twice) or the base form; false without one. True while there is a player,
/// the actor's byte `00566950` is set and the player's weight mode test (`004d1360`) says no (JIP LN
/// NVSE's teammate seam at `0087f427` answers that test when it is installed and answers);
/// otherwise the base's component (+0x30) flag test ([`flag_2_set`]) or `008c1b30`.
pub fn get_essential(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let mut base = base_form(e, actor);
    let list = extra_list(e, actor);
    if original_base(e, list) != 0 {
        let list = extra_list(e, actor);
        base = original_base(e, list);
    }
    if base == 0 {
        return false;
    }
    if e.mem.u32(PLAYER) != 0
        && typed_call!(FAMILY, 0x0056_6950, movement::force_next_update(e, this)) != 0
    {
        let player = e.mem.u32(PLAYER);
        let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(0x0087_f427, &[actor])
        } else {
            None
        };
        let tested = match jip {
            Some(answer) => answer != 0,
            None => typed_call!(
                game_update::FAMILY,
                0x004d_1360,
                game_update::readers::weight_mode_one(e, player)
            ),
        };
        if !tested {
            return true;
        }
    }
    let component = Ptr::new(base.wrapping_add(0x30));
    typed_call!(FAMILY, 0x0087_f480, flag_2_set(e, component))
        || typed_call!(
            FAMILY,
            0x008c_1b30,
            actor_p7::major_crimes_bit_31(e, Ptr::new(actor))
        )
}

// Typed from 0087f480
/// Whether the object's flag 2 is set (`00461580(this, 2)`; `AL`).
pub fn flag_2_set(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0046_1580, &args![this, 2u32]).bool()
}

// Typed from 0087f4a0
/// The base form's component (+0x30) respawn flag (`0056af00`; `AL`).
pub fn base_respawns(e: &mut Engine, this: Ptr) -> bool {
    let base = base_form(e, this.addr());
    typed_call!(
        cell_refs::FAMILY,
        0x0056_af00,
        cell_refs::refr_members::actor_base_respawns(e, base.wrapping_add(0x30))
    )
}

// Typed from 0087f4c0
/// `TESActorBase::GetSex` of the base form (`005f0cc0`).
pub fn base_sex(e: &mut Engine, this: Ptr) -> i32 {
    let base = base_form(e, this.addr());
    typed_call!(
        forms::FAMILY,
        0x005f_0cc0,
        forms::actor_base::get_sex(e, base)
    )
}

// Typed from 0087f4e0
/// The base form's slot 0x144 (its `EAX` passed on).
pub fn base_slot_144(e: &mut Engine, this: Ptr) -> u32 {
    let base = base_form(e, this.addr());
    e.vcall(base, 0x144, &[]).u32()
}

// Typed from 0087f510
/// 1 when the actor's slot 0x218 says no; otherwise the byte +0xc of the extra data of type 0x4e
/// (`00410220`) when the reference has it, else `005d2780` of the base form's component (+0x30)
/// (`AL`).
pub fn byte_4e_or_base(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr();
    if !e.vcall(actor, 0x218, &[]).bool() {
        return 1;
    }
    let list = extra_list(e, actor);
    let extra = typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), 0x4e)
    )
    .addr();
    if extra != 0 {
        return e.mem.u8(extra.wrapping_add(0xc));
    }
    let base = base_form(e, actor);
    e.call(0x005d_2780, &args![base.wrapping_add(0x30)]).u8()
}

// Typed from 0087f990
/// The byte `005bb4d0` reads from the base form's component at +0x90, widened.
pub fn base_byte_90(e: &mut Engine, this: Ptr) -> u32 {
    let base = base_form(e, this.addr());
    u32::from(e.call(0x005b_b4d0, &args![base.wrapping_add(0x90)]).u8())
}

// Typed from 0087f9c0
/// The actor value owner's slot 0 (an integer) for actor value 0x15, loaded with `FILD` and
/// returned in `ST0` (exact).
pub fn value_15(e: &mut Engine, this: Ptr) -> f64 {
    let owner = this.addr().wrapping_add(VALUE_OWNER);
    f64::from(e.vcall(owner, 0, &args![0x15u32]).i32())
}

// Typed from 0087f9f0
/// The base form's component (+0x30) calculated level (`0047ded0`).
pub fn base_calculated_level(e: &mut Engine, this: Ptr) -> u32 {
    let base = base_form(e, this.addr());
    u32::from(typed_call!(
        forms::FAMILY,
        0x0047_ded0,
        forms::actor_base_data::calculated_level(e, base.wrapping_add(0x30))
    ))
}

// ---- The breath timer and the location name -------------------------------------------------------

// Typed from 0087f660
/// `Actor::CheckBreathTimer` (Xbox PDB; `AL`): the swim breath time (`00648a10` of `008be7a0`'s
/// value truncated, stored as a float); false when the actor has a process whose slot 0x300 (its
/// `ST0`) is below it (`FCOMPP`, `TEST AH, 0x41`: ordered), true otherwise.
pub fn check_breath_timer(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let level = f64::from(typed_call!(
        FAMILY,
        0x008b_e7a0,
        actor_p6b::endurance(e, Ptr::new(actor))
    ));
    let level = ftol(e, level);
    let limit = x87_store32(e.call(0x0064_8a10, &args![level]).f64());
    if process_word(e, actor) != 0 {
        let process = process_word(e, actor);
        let timer = e.vcall(process, 0x300, &[]).f64();
        if x87_load32(limit) > timer {
            return false;
        }
    }
    true
}

// Typed from 0087f6c0
/// The map marker's location name: with the actor's slot 0x218, its base form record (`007af430`);
/// its record `004ac110`, whose data at +0x18 when `0048cee0` says so gives `00408da0`; 0 otherwise.
pub fn location_name(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    let mut form = 0;
    if e.vcall(actor, 0x218, &[]).bool() {
        form = form_of(e, actor);
    }
    if form != 0 {
        let record = e.call(0x004a_c110, &args![form]).u32();
        let data = if record != 0 {
            record.wrapping_add(0x18)
        } else {
            0
        };
        if data != 0 && e.call(0x0048_cee0, &args![data]).u32() != 0 {
            return e.call(0x0040_8da0, &args![data]).u32();
        }
    }
    0
}

// ---- The editor location -----------------------------------------------------------------------

// Typed from 0087f750
/// The editor location's form (+0x170) when it is a world space (form type 0x41), else 0.
pub fn editor_world_space(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr().wrapping_add(EDITOR_FORM);
    if e.mem.u32(at) != 0 {
        let form = e.mem.u32(at);
        if form_type(e, form) == WORLD_SPACE_TYPE {
            return e.mem.u32(at);
        }
    }
    0
}

// Typed from 0087f7a0
/// The editor location's form (+0x170) when it is a cell (form type 0x39) and an interior
/// (`00425fd0`), else 0.
pub fn editor_interior(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr().wrapping_add(EDITOR_FORM);
    let mut form = 0;
    if e.mem.u32(at) != 0 {
        let location = e.mem.u32(at);
        if form_type(e, location) == CELL_TYPE {
            form = e.mem.u32(at);
        }
    }
    if form != 0 && !is_interior(e, form) {
        form = 0;
    }
    form
}

// Typed from 0087f800
/// The editor location set from the actor's place: its position (`00436aa0`) into +0x160, its slot
/// 0x2bc(0) stored as a float into +0x16c, and as the form its parent cell (`008d6f30`, asked again
/// each time) when it is an interior (`00425fd0`), else its world space (`00575d70`).
pub fn set_editor_location_here(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, this)
    )
    .addr();
    copy_point(e, position, actor.wrapping_add(EDITOR_LOCATION));
    let rotation = e.vcall(actor, 0x2bc, &args![0u32]).f64();
    e.mem
        .set_u32(actor.wrapping_add(EDITOR_Z_ROTATION), x87_store32(rotation));
    if parent_cell(e, actor) != 0 {
        let cell = parent_cell(e, actor);
        if is_interior(e, cell) {
            let cell = parent_cell(e, actor);
            e.mem.set_u32(actor.wrapping_add(EDITOR_FORM), cell);
            return;
        }
    }
    let world_space = e.call(0x0057_5d70, &args![actor]).u32();
    e.mem.set_u32(actor.wrapping_add(EDITOR_FORM), world_space);
}

// Typed from 0087f890
/// The editor location set from `position` (three words) and `rotation` (`FLD`/`FSTP`, a signalling
/// NaN quieted; `thiscall`, `RET 0x10`); the form is `cell` when it is given and an interior
/// (`00425fd0`), else `fallback`.
pub fn set_editor_location(
    e: &mut Engine,
    this: Ptr,
    fallback: u32,
    cell: u32,
    position: Ptr,
    rotation: f32,
) {
    let actor = this.addr();
    copy_point(e, position.addr(), actor.wrapping_add(EDITOR_LOCATION));
    e.mem.set_u32(
        actor.wrapping_add(EDITOR_Z_ROTATION),
        x87_quiet_bits(rotation.to_bits()),
    );
    let form = if cell != 0 && is_interior(e, cell) {
        cell
    } else {
        fallback
    };
    e.mem.set_u32(actor.wrapping_add(EDITOR_FORM), form);
}

// Typed from 0087f900
/// Whether the actor has an editor location form (`AL`).
pub fn has_editor_location(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(EDITOR_FORM)) != 0
}

// Typed from 0087f920
/// The editor location read back (`thiscall`, `RET 0x10`, `AL`): false without a form; otherwise
/// the position to `position`, (0, 0, the z rotation, `FLD`/`FSTP`) to `rotation` and the form to
/// the word at `form`, and true. The fourth word is never read.
pub fn get_editor_location(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
    form: Ptr,
    _unused: u32,
) -> bool {
    let actor = this.addr();
    if e.mem.u32(actor.wrapping_add(EDITOR_FORM)) == 0 {
        return false;
    }
    copy_point(e, actor.wrapping_add(EDITOR_LOCATION), position.addr());
    let rotation = rotation.addr();
    e.mem.set_u32(rotation, 0);
    e.mem.set_u32(rotation.wrapping_add(4), 0);
    let z = x87_quiet_bits(e.mem.u32(actor.wrapping_add(EDITOR_Z_ROTATION)));
    e.mem.set_u32(rotation.wrapping_add(8), z);
    let location = e.mem.u32(actor.wrapping_add(EDITOR_FORM));
    e.mem.set_u32(form.addr(), location);
    true
}

// ---- The process's slots -----------------------------------------------------------------------

// Typed from 0087fa10
/// With a process: its slot 0x118 with `flag`, then its slot 0x4a0 (`thiscall`, `RET 4`; the
/// process read again for each).
pub fn process_slots_118_4a0(e: &mut Engine, this: Ptr, flag: u8) {
    let actor = this.addr();
    if process_word(e, actor) != 0 {
        let process = process_word(e, actor);
        e.vcall(process, 0x118, &args![u32::from(flag)]);
        let process = process_word(e, actor);
        e.vcall(process, 0x4a0, &[]);
    }
}

// Typed from 0087fa60
/// With a process: its slot 0x120 with `flag` (`thiscall`, `RET 4`).
pub fn process_slot_120(e: &mut Engine, this: Ptr, flag: u8) {
    let actor = this.addr();
    if process_word(e, actor) != 0 {
        let process = process_word(e, actor);
        e.vcall(process, 0x120, &args![u32::from(flag)]);
    }
}

// Typed from 0087faa0
/// `Actor::EndMovement` (Xbox PDB): with a process, its slot 0x294 with the actor.
pub fn end_movement(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_word(e, actor) != 0 {
        let process = process_word(e, actor);
        e.vcall(process, 0x294, &args![actor]);
    }
}

// ---- The disposition modifiers -------------------------------------------------------------------

/// The first disposition modifier (+0xfc's list: the node's item `006815c0`, its next `00726070`)
/// whose actor (its word +4) is `target`, or 0 (the walk ends at a node without an item).
fn find_modifier(e: &mut Engine, actor: u32, target: u32) -> u32 {
    let mut node = actor.wrapping_add(DISPOSITION_MODIFIERS);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item == 0 {
            break;
        }
        if e.mem.u32(item.wrapping_add(4)) == target {
            return item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0087fad0
/// The disposition modifier towards `target` removed from the list (`00905330(list, &item)`), if
/// there is one (`thiscall`, `RET 4`).
pub fn remove_disposition_modifier(e: &mut Engine, this: Ptr, target: u32) {
    let actor = this.addr();
    let item = find_modifier(e, actor, target);
    if item != 0 {
        let list = actor.wrapping_add(DISPOSITION_MODIFIERS);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            e.call(0x0090_5330, &args![list, slot]);
        });
    }
}

// Typed from 0087fb40
/// `amount` added to the disposition modifier towards `target`, only when it is the player
/// (`thiscall`, `RET 8`). The actor's slot 0x48 sets the flag 0x80000. With a modifier for it, the
/// amount is first held so that the disposition (slot 0x344(target, 0), an integer) plus it stays
/// within 0 to 100: a sum below 0 makes it the amount less the sum; a sum above 100 makes it the
/// amount less the excess (the truncated amount plus the disposition, less 100) when it is above
/// it, else 0; then its truncation is added to the modifier. Without one, a new modifier
/// (`operator new(8)`) holds the truncated amount and `target`, the target is told (`00564db0`
/// with 1) and the modifier appended (`005ae3d0(list, &item)`).
pub fn add_disposition_modifier(e: &mut Engine, this: Ptr, target: u32, amount: f32) {
    let actor = this.addr();
    if target != e.mem.u32(PLAYER) {
        return;
    }
    e.vcall(actor, 0x48, &args![0x0008_0000u32]);
    let mut amount = amount.to_bits();
    let entry = find_modifier(e, actor, target);
    if entry != 0 {
        let disposition = e.vcall(actor, 0x344, &args![target, 0u32]).i32();
        let sum = |amount: u32| x87_add(f64::from(disposition), x87_m32(amount));
        // `FCOMP` with 0.0, `TEST AH, 5`, `JP`: only an ordered sum below 0 goes in.
        if sum(amount) < double_at(e, ZERO_DOUBLE) {
            amount = x87_store32(x87_sub(x87_m32(amount), sum(amount)));
        } else if sum(amount) > double_at(e, HUNDRED_DOUBLE) {
            let total = ftol(e, x87_load32(amount)).wrapping_add(disposition as u32);
            let excess = f64::from(crt::signed(total.wrapping_sub(100)));
            // `FCOMPP` of the amount with the excess, `TEST AH, 0x41`: ordered and above.
            amount = if x87_load32(amount) > excess {
                x87_store32(x87_sub(x87_m32(amount), excess))
            } else {
                0
            };
        }
        let delta = ftol(e, x87_load32(amount));
        let current = e.mem.u32(entry);
        e.mem.set_u32(entry, delta.wrapping_add(current));
    } else {
        let item = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8)).addr();
        let delta = ftol(e, x87_load32(amount));
        e.mem.set_u32(item, delta);
        e.mem.set_u32(item.wrapping_add(4), target);
        e.call(0x0056_4db0, &args![target, 1u32]);
        let list = actor.wrapping_add(DISPOSITION_MODIFIERS);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            e.call(0x005a_e3d0, &args![list, slot]);
        });
    }
}

// Typed from 0087fcb0
/// The disposition modifier towards `target` (`FILD`, exact in `ST0`), 0.0 without one
/// (`thiscall`, `RET 4`).
pub fn disposition_modifier(e: &mut Engine, this: Ptr, target: u32) -> f64 {
    let entry = find_modifier(e, this.addr(), target);
    if entry != 0 {
        f64::from(e.mem.i32(entry))
    } else {
        0.0
    }
}

// Typed from 0087fd20
/// `Actor::ClearDispositionModifiers` (Xbox PDB): every modifier of the list freed
/// (`operator delete`), then the list emptied (`00470470`).
pub fn clear_disposition_modifiers(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(DISPOSITION_MODIFIERS);
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item == 0 {
            break;
        }
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(item))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(0x0047_0470, &args![list]);
}

/// The words `0064_2a60` takes beside the owner's values, gathered by [`disposition_score`].
struct ScoreWords {
    flags: u32,
    skill: u32,
    reaction: u32,
    hostile: u32,
    other_value: u32,
}

/// The `008b7fe0(this, other, &first, &second, &third)` call of [`disposition_score`], its locals
/// set to -1, 0 and 0 first: its answer and the first local after it.
fn relationship(e: &mut Engine, actor: u32, other: u32) -> (u32, u32) {
    e.with_stack(12, |e, outs| {
        let at = outs.addr();
        e.mem.set_u32(at, 0xffff_ffff);
        e.mem.set_u32(at.wrapping_add(4), 0);
        e.mem.set_u32(at.wrapping_add(8), 0);
        let outcome = (typed_call!(
            FAMILY,
            0x008b_7fe0,
            actor_factions::faction_relation(
                e,
                Ptr::new(actor),
                Ptr::new(other),
                word_as(outs),
                word_as(outs.byte_add(4)),
                word_as(outs.byte_add(8))
            )
        ) as u32);
        (outcome, e.mem.u32(at))
    })
}

/// The score `00642a60` makes (`cdecl`, eleven words) of the words gathered, the relationship's
/// answer and first local, a local that stays 0, the actor's slot 0x21c byte and `other`'s actor
/// value owner: its slot 8 for 0x17 and `0066ef20(owner, 8)`.
fn score_with(
    e: &mut Engine,
    actor: u32,
    other: u32,
    (outcome, first): (u32, u32),
    words: &ScoreWords,
) -> i32 {
    let flag_21c = u32::from(e.vcall(actor, 0x21c, &[]).u8());
    let owner = other.wrapping_add(VALUE_OWNER);
    let owner_value = e.vcall(owner, 8, &args![0x17u32]).u32();
    let clamped = e.call(0x0066_ef20, &args![owner, 8u32]).u32();
    e.call(
        0x0064_2a60,
        &args![
            words.flags,
            clamped,
            words.skill,
            owner_value,
            words.reaction,
            outcome,
            first,
            words.hostile,
            0u32,
            words.other_value,
            flag_21c
        ],
    )
    .i32()
}

// Typed from 0087fd90
/// The actor's disposition score towards `other`, within 0 to 100 (`thiscall(actor, other,
/// cached)`, `RET 8`): 0 without `other`; 100 when `other`'s base form record is the actor's
/// target form. `cached` (may be null) holds six words in place of the actor's own: slot 0x37c's
/// answer, the base form, the target form, the owner reference, the flags word and the skill
/// word. The first path (the actor's slot 0x218 says no and it has an owner reference or a saved
/// acquire object (the process's slot 0x52c), or `00608d80` holds) takes an NPC owner or acquire
/// object as the target form, gives 100 when it is `other`'s, and with a target form and `other`'s
/// base form scores with the reaction (`0048bf50`, with `other`'s slot 0x218), the relationship
/// (`008b7fe0`), the hostility (`008a16d0`, the combat byte `00493bb0`, the combat controller's
/// `0097fa10`) and the target actor's slot 0x464 towards `other` (the player, or the high process
/// actor `00970a20`), truncated. The second path takes an NPC owner as the target form, gives 100
/// when it is `other`'s, and with both base forms scores with the reaction (when both slot 0x37c
/// answers are there), the relationship, `008a16d0` and the actor's own slot 0x464 towards `other`.
/// The score goes through the entry point 0xe (`005e58f0`, a float in a local), is truncated and
/// held within 0 to 100.
pub fn disposition_score(e: &mut Engine, this: Ptr, other: Ptr, cached: Ptr) -> i32 {
    let actor = this.addr();
    let other = other.addr();
    let cached = cached.addr();
    if other == 0 {
        return 0;
    }
    let mut saved_acquire = 0;
    let own_37c = e.vcall(actor, 0x37c, &[]).u32();
    let mut target_form = 0;
    let mut other_base = base_form(e, other);
    if other_base != 0 {
        let component = e
            .call(0x005d_8a70, &args![other_base.wrapping_add(0x30)])
            .u32();
        if typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, component)
        ) {
            other_base = base_form(e, other);
        }
    }
    let (cached_37c, base, owner_reference, flags, skill);
    if cached != 0 {
        cached_37c = e.mem.u32(cached);
        owner_reference = e.mem.u32(cached.wrapping_add(0xc));
        flags = e.mem.u32(cached.wrapping_add(0x10));
        skill = e.mem.u32(cached.wrapping_add(0x14));
        target_form = e.mem.u32(cached.wrapping_add(8));
        base = e.mem.u32(cached.wrapping_add(4));
    } else {
        cached_37c = e.vcall(actor, 0x37c, &[]).u32();
        owner_reference = e.call(0x0056_7790, &args![actor]).u32();
        base = base_form(e, actor);
        flags = u32::from(typed_call!(
            forms::FAMILY,
            0x0047_d3d0,
            forms::actor_base_data::base_disposition(e, base.wrapping_add(0x30))
        ));
        skill = e
            .vcall(actor.wrapping_add(VALUE_OWNER), 8, &args![3u32])
            .u32();
        if e.vcall(actor, 0x218, &[]).bool() {
            target_form = form_of(e, actor);
        }
    }
    let process = process(e, actor);
    if process != 0 {
        saved_acquire = e.vcall(process, 0x52c, &[]).u32();
    }
    if form_of(e, other) == target_form {
        return 100;
    }
    let first_path = (!e.vcall(actor, 0x218, &[]).bool()
        && (owner_reference != 0 || saved_acquire != 0))
        || e.call(0x0060_8d80, &args![actor]).bool();
    let result = if first_path {
        if target_form == 0 {
            if owner_reference != 0 && form_type(e, owner_reference) == NPC_TYPE {
                target_form = owner_reference;
            }
            if target_form == 0 && saved_acquire != 0 {
                let form = form_of(e, saved_acquire);
                if form_type(e, form) == NPC_TYPE {
                    target_form = form_of(e, saved_acquire);
                }
            }
        }
        if target_form != 0 && form_of(e, other) == target_form {
            return 100;
        }
        if target_form != 0 && other_base != 0 {
            let mut reaction = 0;
            if e.vcall(other, 0x218, &[]).bool() {
                reaction = e
                    .call(0x0048_bf50, &args![cached_37c.wrapping_add(0x40), own_37c])
                    .u32();
            }
            let (outcome, first) = relationship(e, actor, other);
            let mut hostile = 0;
            if typed_call!(
                FAMILY,
                0x008a_16d0,
                actor_p3::actor_is_weapon_drawn(e, Ptr::new(other))
            ) != 0
            {
                if typed_call!(
                    ai_queries::FAMILY,
                    0x0049_3bb0,
                    ai_queries::queries::byte_at_104(e, other)
                ) == 0
                {
                    hostile = 1;
                } else {
                    let controller = e.vcall(actor, 0x428, &[]).u32();
                    if controller != 0 && e.call(0x0097_fa10, &args![controller, actor]).bool() {
                        hostile = 1;
                    }
                }
            }
            let player = e.mem.u32(PLAYER);
            let target_actor = if target_form == form_of(e, player) {
                e.mem.u32(PLAYER)
            } else {
                e.call(0x0097_0a20, &args![PROCESS_LISTS, target_form, 0u32])
                    .u32()
            };
            let mut other_value = 0;
            if target_actor != 0 {
                let value = e.vcall(target_actor, 0x464, &args![other]).f64();
                other_value = ftol(e, value);
            }
            score_with(
                e,
                actor,
                other,
                (outcome, first),
                &ScoreWords {
                    flags,
                    skill,
                    reaction,
                    hostile,
                    other_value,
                },
            )
        } else {
            0
        }
    } else {
        if target_form == 0 && owner_reference != 0 && form_type(e, owner_reference) == NPC_TYPE {
            target_form = owner_reference;
        }
        if target_form != 0 && form_of(e, other) == target_form {
            return 100;
        }
        if base_form(e, other) != 0 && base != 0 {
            let mut reaction = 0;
            if cached_37c != 0 && own_37c != 0 {
                reaction = e
                    .call(0x0048_bf50, &args![cached_37c.wrapping_add(0x40), own_37c])
                    .u32();
            }
            let (outcome, first) = relationship(e, actor, other);
            let weapon_drawn = u32::from(typed_call!(
                FAMILY,
                0x008a_16d0,
                actor_p3::actor_is_weapon_drawn(e, Ptr::new(other))
            ));
            let value = e.vcall(actor, 0x464, &args![other]).f64();
            let other_value = ftol(e, value);
            score_with(
                e,
                actor,
                other,
                (outcome, first),
                &ScoreWords {
                    flags,
                    skill,
                    reaction,
                    hostile: weapon_drawn,
                    other_value,
                },
            )
        } else {
            0
        }
    };
    let mut cell_bits = int_float(result);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), cell_bits);
        e.call(0x005e_58f0, &args![0xeu32, actor, other, cell]);
        cell_bits = e.mem.u32(cell.addr());
    });
    crt::signed(ftol(e, x87_load32(cell_bits))).clamp(0, 100)
}

// ---- The actor values ----------------------------------------------------------------------------

/// Whether actor value `index` has a flag of `mask` (`00406d70`, `cdecl`; `AL`).
fn has_flag(e: &mut Engine, index: u32, mask: u32) -> bool {
    e.call(VALUE_HAS_FLAG, &args![index, mask]).bool()
}

/// The base value of actor value `index` as the exe keeps it, its bits: the owner's slot 0xc
/// stored as a float when `0066ee10` says it has one, else 0.0 (`FLDZ`); then loaded and stored
/// again (`FLD`/`FSTP`).
fn base_value(e: &mut Engine, actor: u32, index: u32) -> u32 {
    let value = if e.call(VALUE_HAS_BASE, &args![index]).bool() {
        let owner = actor.wrapping_add(VALUE_OWNER);
        x87_store32(e.vcall(owner, 0xc, &args![index]).f64())
    } else {
        0
    };
    x87_quiet_bits(value)
}

/// The change report every change ends with: `0066ee50(owner, index, base, value, source's
/// owner)` (`cdecl`; the floats pushed with `FLD`/`FSTP`, the owners null for a null actor).
fn report(e: &mut Engine, actor: u32, index: u32, base: u32, value: u32, source: u32) {
    e.call(
        VALUE_CHANGED,
        &args![
            owner_of(actor),
            index,
            pushed(base),
            pushed(value),
            owner_of(source)
        ],
    );
}

/// Whether a change is refused: for actor value 0x16 a negative change unless the actor's slot
/// 0x38c holds, and any change of a value with the flag 0x100.
fn refused(e: &mut Engine, actor: u32, index: u32, negative: bool) -> bool {
    (index == 0x16 && negative && !e.vcall(actor, 0x38c, &[]).bool()) || has_flag(e, index, 0x100)
}

/// Whether a float amount is below 0.0 (`FCOMP` with the exe's 0.0, `TEST AH, 5`, `JP`: ordered).
fn below_zero(e: &Engine, amount: u32) -> bool {
    x87_load32(amount) < double_at(e, ZERO_DOUBLE)
}

/// The actor's skill test of `index` ([`is_skill`]), its answer unused.
fn skill_test(e: &mut Engine, this: Ptr, index: u32) {
    typed_call!(FAMILY, 0x0088_08f0, is_skill(e, this, index, 0));
}

/// A float change passed through [`pass_value`] (the amount pushed with `FLD`/`FSTP`), stored as
/// a float: its bits.
fn passed(e: &mut Engine, this: Ptr, index: u32, amount: f32, source: u32) -> u32 {
    let amount = pushed(amount.to_bits());
    let value = typed_call!(
        FAMILY,
        0x0088_0890,
        pass_value(e, this, index, amount, source)
    );
    x87_store32(f64::from(value))
}

// Typed from 00880370
/// On the actor value owner (`thiscall`, `RET 4`): its slot 4 for `index` stored as a float, its
/// floor (`00404040`) truncated.
pub fn value_floor(e: &mut Engine, this: Ptr, index: u32) -> i32 {
    let value = x87_store32(e.vcall(this.addr(), 4, &args![index]).f64());
    let floor = e.call(FLOOR, &args![f32::from_bits(value)]).f64();
    crt::signed(ftol(e, floor))
}

// Typed from 00880690
/// The modifier list's (+0xe0) add of `amount` (`FLD`/`FSTP`) for `kind` (`009375e0`), then the
/// actor's slot 0x48 sets the flag 0x400000 (`thiscall`, `RET 8`).
pub fn add_modifier(e: &mut Engine, this: Ptr, kind: u8, amount: f32) {
    let actor = this.addr();
    e.call(
        0x0093_75e0,
        &args![
            actor.wrapping_add(MODIFIERS_E0),
            u32::from(kind),
            pushed(amount.to_bits())
        ],
    );
    e.vcall(actor, 0x48, &args![0x0040_0000u32]);
}

// Typed from 008806d0
/// The actor's slot 0x394 with `index` and `value` stored as a float (`thiscall`, `RET 8`).
pub fn slot_394_int(e: &mut Engine, this: Ptr, index: u32, value: i32) {
    let value = f32::from_bits(int_float(value));
    e.vcall(this.addr(), 0x394, &args![index, value]);
}

// Typed from 00880700
/// Actor value `index` changed by `amount` through the actor's slot 0x490 (`thiscall`, `RET 8`):
/// the base value read first; with the flag 0x100 an amount below 0 becomes 0, and an amount not
/// below the maximum of the value's record (`0066e920`, +0x98) becomes the maximum less 1.0. Then
/// the slot 0x490, the process's slot 0x3b0 with `index` when the actor's slot 0x360 says no and
/// it has a process (`008d8520`, asked twice), and the report.
pub fn change_value_490(e: &mut Engine, this: Ptr, index: u32, amount: f32) {
    let actor = this.addr();
    let base = base_value(e, actor, index);
    let mut amount = amount.to_bits();
    if has_flag(e, index, 0x100) {
        if below_zero(e, amount) {
            amount = 0;
        } else {
            let record = e.call(VALUE_RECORD, &args![index]).u32();
            if record != 0 {
                let maximum = f64::from(e.mem.i32(record.wrapping_add(0x98)));
                // `FCOMPP` of the amount with the maximum, `TEST AH, 1`: ordered and not below.
                if x87_load32(amount) >= maximum {
                    amount = x87_store32(x87_sub(maximum, double_at(e, ONE_DOUBLE)));
                }
            }
        }
    }
    e.vcall(actor, 0x490, &args![index, pushed(amount)]);
    if !e.vcall(actor, 0x360, &[]).bool() && process(e, actor) != 0 {
        let process = process(e, actor);
        e.vcall(process, 0x3b0, &args![index]);
    }
    report(e, actor, index, base, amount, 0);
}

// Typed from 00880850
/// `value` stored as a float, passed through [`pass_value`], stored as a float again, its floor
/// (`00404040`) truncated (`thiscall`, `RET 0xC`).
pub fn adjusted_change(e: &mut Engine, this: Ptr, index: u32, value: i32, source: u32) -> i32 {
    let value = f32::from_bits(int_float(value));
    let adjusted = typed_call!(
        FAMILY,
        0x0088_0890,
        pass_value(e, this, index, value, source)
    );
    let adjusted = x87_store32(f64::from(adjusted));
    let floor = e.call(FLOOR, &args![f32::from_bits(adjusted)]).f64();
    crt::signed(ftol(e, floor))
}

// Typed from 00880890
/// Its second word, a float, loaded (`FLD`, a signalling NaN quieted) and returned; the first and
/// third words are never read (`thiscall`, `RET 0xC`).
pub fn pass_value(_e: &mut Engine, _this: Ptr, _index: u32, value: f32, _source: u32) -> f32 {
    pushed(value.to_bits())
}

// Typed from 008808a0
/// `Actor::DifficultyLevelAdjustHealthModifier` (Xbox PDB; `thiscall`, `RET 8`): `modifier` times
/// `00648cb0(difficulty, 0x10, the actor's slot 0x360 byte)` (stored as a float), the difficulty
/// the player's `005be4d0`; the product stored as a float. The second word is never read.
pub fn difficulty_adjust_health_modifier(
    e: &mut Engine,
    this: Ptr,
    modifier: f32,
    _unused: u32,
) -> f32 {
    let modifier = x87_quiet_bits(modifier.to_bits());
    let flag = u32::from(e.vcall(this.addr(), 0x360, &[]).u8());
    let player = e.mem.u32(PLAYER);
    let difficulty = e.call(0x005b_e4d0, &args![player]).u32();
    let factor = e.call(0x0064_8cb0, &args![difficulty, 0x10u32, flag]).f64();
    f32::from_bits(x87_mul_store32(modifier, x87_store32(factor)))
}

// Typed from 008808f0
/// Whether `index` is a skill (`0047f060`; `thiscall`, `RET 8`); the second word is never read.
pub fn is_skill(e: &mut Engine, _this: Ptr, index: u32, _unused: u32) -> u32 {
    u32::from(typed_call!(
        forms::FAMILY,
        0x0047_f060,
        forms::ai_form::is_skill(e, index as i32)
    ))
}

// Typed from 00880910
/// `004bfc80` of the container changes (`00418520`) of the reference's extra data list; 0 without
/// them (`AL`).
pub fn container_changes_test(e: &mut Engine, this: Ptr) -> u8 {
    let list = extra_list(e, this.addr());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, list)
    );
    if changes != 0 {
        e.call(0x004b_fc80, &args![changes]).u8()
    } else {
        0
    }
}

/// The two changes by an integer through the process (`00880950`, `00880fb0`: the process's
/// `slot` and the actor's `flag`; `thiscall`, `RET 0xC`): refused as [`refused`] says; the value
/// adjusted ([`adjusted_change`]), the base value read, the process's slot with (actor, `index`,
/// value) when the actor has one, for actor value 0x10 a negative value told to the actor's slot
/// 0x4b8 (`source`, the value as a float), the actor's slot 0x48 with `flag`, the skill test and the
/// report.
fn change_by_int(e: &mut Engine, this: Ptr, change: (u32, i32, u32), slot: u32, flag: u32) {
    let (index, value, source) = change;
    let actor = this.addr();
    if refused(e, actor, index, value < 0) {
        return;
    }
    let value = typed_call!(
        FAMILY,
        0x0088_0850,
        adjusted_change(e, this, index, value, source)
    );
    let base = base_value(e, actor, index);
    if process_word(e, actor) != 0 {
        let process = process(e, actor);
        e.vcall(process, slot, &args![actor, index, value]);
    }
    if index == 0x10 && value < 0 {
        e.vcall(
            actor,
            0x4b8,
            &args![source, f32::from_bits(int_float(value))],
        );
    }
    e.vcall(actor, 0x48, &args![flag]);
    skill_test(e, this, index);
    report(e, actor, index, base, int_float(value), source);
}

// Typed from 00880950
/// Actor value `index` changed by the integer `value` through the process's slot 0x3a4 (the flag
/// 0x100000; [`change_by_int`]).
pub fn change_value_int(e: &mut Engine, this: Ptr, index: u32, value: i32, source: u32) {
    change_by_int(e, this, (index, value, source), 0x3a4, 0x0010_0000);
}

/// The two changes by a float through the process (`00880ad0`, `00881130`), after the amount is
/// passed and the base read: the process's `slot` with (actor, `index`, amount) when the actor has
/// one, for actor value 0x10 a negative amount told to the actor's slot 0x4b8, the actor's slot
/// 0x48 with `flag`, the skill test and the report.
fn finish_float_change(
    e: &mut Engine,
    this: Ptr,
    change: (u32, u32, u32),
    base: u32,
    (slot, flag): (u32, u32),
) {
    let (index, amount, source) = change;
    let actor = this.addr();
    if process_word(e, actor) != 0 {
        let process = process(e, actor);
        e.vcall(process, slot, &args![actor, index, pushed(amount)]);
    }
    if index == 0x10 && below_zero(e, amount) {
        e.vcall(actor, 0x4b8, &args![source, pushed(amount)]);
    }
    e.vcall(actor, 0x48, &args![flag]);
    skill_test(e, this, index);
    report(e, actor, index, base, amount, source);
}

// Typed from 00880ad0
/// Actor value `index` changed by the float `amount` (`thiscall`, `RET 0xC`): refused as
/// [`refused`] says (negative: below 0.0, ordered); the amount passed ([`pass_value`]), the base
/// value read, then the process's slot 0x3a0 and the flag 0x100000 ([`finish_float_change`]).
pub fn change_value(e: &mut Engine, this: Ptr, index: u32, amount: f32, source: u32) {
    let actor = this.addr();
    if refused(e, actor, index, below_zero(e, amount.to_bits())) {
        return;
    }
    let amount = passed(e, this, index, amount, source);
    let base = base_value(e, actor, index);
    finish_float_change(e, this, (index, amount, source), base, (0x3a0, 0x0010_0000));
}

/// The modifier list's (+0xd0) change of `index` (its low byte) by `amount` (`00937480`, with 2).
fn modify(e: &mut Engine, actor: u32, index: u32, amount: f32) {
    e.call(
        0x0093_7480,
        &args![actor.wrapping_add(MODIFIERS_D0), index & 0xff, amount, 2u32],
    );
}

/// The two modifier changes (`00880c70`, `00880e00`) after the modifier list's change: for actor
/// value 0x10 a negative change told to the actor's slot 0x4b8, the flag 0x800000, the skill test,
/// the process's slot 0x3b0 with `index` when the actor has one, and the report.
fn finish_modifier_change(
    e: &mut Engine,
    this: Ptr,
    change: (u32, u32, u32),
    base: u32,
    negative: bool,
) {
    let (index, amount, source) = change;
    let actor = this.addr();
    if index == 0x10 && negative {
        e.vcall(actor, 0x4b8, &args![source, pushed(amount)]);
    }
    e.vcall(actor, 0x48, &args![0x0080_0000u32]);
    skill_test(e, this, index);
    if process_word(e, actor) != 0 {
        let process = process(e, actor);
        e.vcall(process, 0x3b0, &args![index]);
    }
    report(e, actor, index, base, amount, source);
}

// Typed from 00880c70
/// Actor value `index`'s modifier changed by the integer `value` (`thiscall`, `RET 0xC`): refused
/// as [`refused`] says; the value adjusted ([`adjusted_change`]), the base value read, the modifier
/// list's change by the value as a float, then [`finish_modifier_change`].
pub fn change_modifier_int(e: &mut Engine, this: Ptr, index: u32, value: i32, source: u32) {
    let actor = this.addr();
    if refused(e, actor, index, value < 0) {
        return;
    }
    let value = typed_call!(
        FAMILY,
        0x0088_0850,
        adjusted_change(e, this, index, value, source)
    );
    let base = base_value(e, actor, index);
    let amount = int_float(value);
    modify(e, actor, index, f32::from_bits(amount));
    finish_modifier_change(e, this, (index, amount, source), base, value < 0);
}

// Typed from 00880e00
/// Actor value `index`'s modifier changed by the float `amount` (`thiscall`, `RET 0xC`): refused as
/// [`refused`] says (negative: below 0.0, ordered); the amount passed ([`pass_value`]), the base
/// value read, the modifier list's change, then [`finish_modifier_change`].
pub fn change_modifier(e: &mut Engine, this: Ptr, index: u32, amount: f32, source: u32) {
    let actor = this.addr();
    if refused(e, actor, index, below_zero(e, amount.to_bits())) {
        return;
    }
    let amount = passed(e, this, index, amount, source);
    let base = base_value(e, actor, index);
    modify(e, actor, index, pushed(amount));
    let negative = below_zero(e, amount);
    finish_modifier_change(e, this, (index, amount, source), base, negative);
}

// Typed from 00880fb0
/// Actor value `index` damaged by the integer `value` through the process's slot 0x3ac (the flag
/// 0x200000; [`change_by_int`]).
pub fn damage_value_int(e: &mut Engine, this: Ptr, index: u32, value: i32, source: u32) {
    change_by_int(e, this, (index, value, source), 0x3ac, 0x0020_0000);
}

/// The float setting `011d2664`'s bits (`00403e20`, the game update family's).
fn damage_floor(e: &mut Engine) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, DAMAGE_FLOOR_SETTING)
    );
    e.mem.u32(at)
}

// Typed from 00881130
/// Actor value `index` damaged by the float `amount` (`thiscall`, `RET 0xC`): as [`change_value`]
/// with the process's slot 0x3a8 and the flag 0x200000; for actor value 0x16 a negative amount is
/// also held by the float setting `011d2664` (read afresh each time): nothing happens unless the
/// setting is below the base value (or unordered with it), and when the setting is above the base
/// plus the amount (stored as a float) the amount becomes the setting less the base.
pub fn damage_value(e: &mut Engine, this: Ptr, index: u32, amount: f32, source: u32) {
    let actor = this.addr();
    if refused(e, actor, index, below_zero(e, amount.to_bits())) {
        return;
    }
    let mut amount = passed(e, this, index, amount, source);
    let base = base_value(e, actor, index);
    if index == 0x16 && below_zero(e, amount) {
        // `FCOMPP` of the setting with the base, `TEST AH, 1`: on when below or unordered.
        if x87_load32(damage_floor(e)) >= x87_load32(base) {
            return;
        }
        let sum = x87_store32(x87_add(x87_load32(base), x87_m32(amount)));
        // `FCOMPP` of the setting with the sum, `TEST AH, 0x41`: on when above, ordered.
        if x87_load32(damage_floor(e)) > x87_load32(sum) {
            let setting = damage_floor(e);
            amount = x87_store32(x87_sub(x87_load32(setting), x87_m32(base)));
        }
    }
    finish_float_change(e, this, (index, amount, source), base, (0x3a8, 0x0020_0000));
}

// Typed from 00881330
/// The actor's slot 0x3b4 with `index` and `value` stored as a float (`thiscall`, `RET 8`).
pub fn slot_3b4_int(e: &mut Engine, this: Ptr, index: u32, value: i32) {
    let value = f32::from_bits(int_float(value));
    e.vcall(this.addr(), 0x3b4, &args![index, value]);
}

// Typed from 00881360
/// `amount` added to actor value `index` (`thiscall`, `RET 8`): nothing for a value with the flag
/// 0x100; the base value read, the owner's slot 4 (its `ST0`) plus the amount stored as a float
/// given to the actor's slot 0x394, the skill test and the report of the amount.
pub fn add_value(e: &mut Engine, this: Ptr, index: u32, amount: f32) {
    let actor = this.addr();
    if has_flag(e, index, 0x100) {
        return;
    }
    let base = base_value(e, actor, index);
    let owner = actor.wrapping_add(VALUE_OWNER);
    let current = e.vcall(owner, 4, &args![index]).f64();
    let amount = amount.to_bits();
    let sum = x87_store32(x87_add(current, x87_m32(amount)));
    e.vcall(actor, 0x394, &args![index, pushed(sum)]);
    skill_test(e, this, index);
    report(e, actor, index, base, amount, 0);
}
