//! What `Actor::Update` (`00888b50`, the actor's per-frame update with the frame time: the P1 and
//! P2 stages, the actors' update on main's level passes and on the AI threads) asks each frame, and
//! the small getters the per-frame AI asks most often beside it.
//!
//! - The process's cached values' flag clear (`00884970`, `00884940`), the process lists' and the
//!   character controller's one-store setters (`0088b020`, `0088b050`, `0088b070`, `0088b110`) and
//!   getters (`0088b130`, `0088b0f0`), the actor's resets of its four floats (`008bbdb0`).
//! - The anim action (`008a7570`) and its tests: attacking (`00894900`), blocking (`00894d60`) and
//!   `Actor::SetBlock` (`00894cc0`); the mover's slot 8 (`008b3a80`) and
//!   `HighProcess::SetActorsAnimation` (`008da950`).
//! - The swimming tests: the base form's creature flags (`0087f370`, `0087f350`), swimming only
//!   (`0087f570`) and the two tests built on it (`0087f5c0`, `0087f620`); how far under the water
//!   the actor is at a height (`00885560`) and the test against a share of its height (`00885520`).
//! - The player's radiation from the water and the rest (`00968730`), the player's combat bytes
//!   (`00953c50`), the dialogue test of an actor against the player (`009549a0`), the player's
//!   actor value with the three bonuses (`0093acb0`).
//! - Getters: the process's word +0x15c and byte +0x125, the player's word +0x228, the surfacing
//!   package test (`008a7a40`), a record's count (`008b6800`), the actor value test above 0
//!   (`008be4f0`), the modifier list's value (`00880660`) and the magic target's and caster's
//!   process slots (`008c4090`, `008c4420`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's form, the
//! forms' creature and package flags, the AI queries' package type and parent cell). Every slot is
//! called through the slot, and every other callee by address, as the exe calls it; the mover's
//! slot 4 (`008b39f0`) stays a call by address, as a fix can override it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the water's depth over the height, the radiation's sum, the actor value's
//! sums), stored as the exe stores it; a moved float is loaded as `FLD` loads it (a signalling NaN
//! quieted) and compared as the exe's `FCOMP` and flag tests compare it.

use super::{
    actor_alert, actor_core_packages, actor_core_values, actor_frame, actor_p3, actor_p6b,
    actor_update, movement, word_as, FAMILY,
};
use crate::{ai_queries, extra_data, forms};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's constants: 1.0 as a double (`01012070`), 0.0 as a double (`01012060`) and the float
/// the actor's four floats are reset to (`01012054`).
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const RESET_FLOAT: u32 = 0x0101_2054;
/// The actor's process (+0x68), its actor value owner (+0xa4) and its second one (+0xa8), its
/// blocking byte (+0xf0) and its mover (+0x190).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const SECOND_OWNER: u32 = 0xa8;
const BLOCKING: u32 = 0xf0;
const MOVER: u32 = 0x190;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

// ---- The process's and the controller's one-store setters and getters ----------------------------

// Typed from 00884970
/// The cached values' flag word (+0x44) loses the bits of `mask` (`thiscall`, `RET 4`).
pub fn clear_cached_flags(e: &mut Engine, this: Ptr, mask: u32) {
    let at = this.addr().wrapping_add(0x44);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, !mask & word);
}

// Typed from 00884940
/// The process's cached values (+0x2c), when there are any, lose the flag bits of `mask`
/// ([`clear_cached_flags`]; `thiscall`, `RET 4`).
pub fn clear_process_cached_flags(e: &mut Engine, this: Ptr, mask: u32) {
    let block = e.mem.u32(this.addr().wrapping_add(0x2c));
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0088_4970,
            clear_cached_flags(e, Ptr::new(block), mask)
        );
    }
}

// Typed from 0088b020
/// The global flag byte `011f3e60` set (`cdecl`).
pub fn set_global_flag(e: &mut Engine, value: u8) {
    e.mem.set_u8(0x011f_3e60, value);
}

// Typed from 0088b050
/// The byte +0x15d set (`thiscall`, `RET 4`; the process lists' flag `Actor::Update` sets).
pub fn set_byte_15d(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x15d), value);
}

// Typed from 0088b070
/// The byte +0x69 set from the byte `flag` points at (`thiscall`, `RET 4`); when that byte is 0
/// the word +0x6c is cleared too. The byte is read again for the test, as the exe reads it.
pub fn set_byte_69(e: &mut Engine, this: Ptr, flag: Ptr) {
    let value = e.mem.u8(flag.addr());
    e.mem.set_u8(this.addr().wrapping_add(0x69), value);
    if e.mem.u8(flag.addr()) == 0 {
        e.mem.set_u32(this.addr().wrapping_add(0x6c), 0);
    }
}

// Typed from 0088b110
/// The float +0x560 set (`thiscall`, `RET 4`; `FLD`/`FSTP`, a signalling NaN quieted).
pub fn set_float_560(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x560),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 0088b130
/// The block at +0x570 (its address).
pub fn block_570(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(0x570)
}

// Typed from 0088b0f0
/// The float +0x548 (`FLD`, a signalling NaN quieted).
pub fn float_548(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x548))))
}

// Typed from 008bbdb0
/// The actor's four floats +0x178, +0x17c, +0x180 and +0x184 reset to the exe's float at
/// `01012054` (each `FLD`/`FSTP`, the constant read each time).
pub fn reset_floats_178(e: &mut Engine, this: Ptr) {
    for offset in [0x178u32, 0x17c, 0x180, 0x184] {
        let value = x87_quiet_bits(e.mem.u32(RESET_FLOAT));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
}

// Typed from 008bffa0
/// The word +0x228 (the player's theft counter).
pub fn word_228(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x228))
}

// Typed from 008d85e0
/// `MiddleHighProcess::GetLastBoundWeapon`: the word +0x15c.
pub fn word_15c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x15c))
}

// Typed from 005ce8f0
/// `MiddleHighProcess::IsCurrentWeaponMine`: the byte +0x125 (`AL`).
pub fn byte_125(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x125))
}

// Typed from 00953c50
/// `PlayerCharacter::IsPlayerCharacterInCombat` (`thiscall`, `RET 4`, `AL`): the byte +0xdf0;
/// the byte +0xdf1 is copied to `out` when it is not 0.
pub fn player_in_combat(e: &mut Engine, this: Ptr, out: u32) -> u8 {
    let player = this.addr();
    if out != 0 {
        let flag = e.mem.u8(player.wrapping_add(0xdf1));
        e.mem.set_u8(out, flag);
    }
    e.mem.u8(player.wrapping_add(0xdf0))
}

// ---- The anim action ---------------------------------------------------------------------------

// Typed from 008a7570
/// `Actor::GetAnimAction`: the process's slot 0x3e4, or -1 without a process.
pub fn anim_action(e: &mut Engine, this: Ptr) -> i32 {
    if process_of(e, this.addr()) == 0 {
        return -1;
    }
    let process = process_of(e, this.addr());
    e.vcall(process, 0x3e4, &[]).i32()
}

// Typed from 00894900
/// Whether the anim action ([`anim_action`]) is one of the attack's, 2 to 6 (signed; `AL`).
pub fn is_attacking(e: &mut Engine, this: Ptr) -> bool {
    let action = typed_call!(FAMILY, 0x008a_7570, anim_action(e, this));
    (2..=6).contains(&action)
}

// Typed from 00894d60
/// `Actor::GetBlocked`: whether the anim action ([`anim_action`]) is 7 (`AL`).
pub fn is_blocking(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x008a_7570, anim_action(e, this)) == 7
}

// Typed from 00894cc0
/// `Actor::SetBlock` (`thiscall`, `RET 4`, `AL`): without the actor's animation (slot 0x1e4) the
/// combat controller (slot 0x428), when there is one, is told the blocking state ([`is_blocking`],
/// `008a0330`'s object, `009818e0`) and the answer is false. Otherwise the blocking byte (+0xf0) is
/// set, the player's block runs (`00894940`) or, for another actor, the process's slot 0x614 with
/// 0x8000; true.
pub fn set_block(e: &mut Engine, this: Ptr, blocking: u8) -> bool {
    let actor = this.addr();
    if e.vcall(actor, 0x1e4, &[]).u32() == 0 {
        if e.vcall(actor, 0x428, &[]).u32() != 0 {
            let blocked = typed_call!(FAMILY, 0x0089_4d60, is_blocking(e, this));
            let object = typed_call!(
                FAMILY,
                0x008a_0330,
                actor_p3::fn_008a0330(e, Ptr::new(actor))
            );
            e.call(0x0098_18e0, &args![object, u32::from(blocked)]);
        }
        return false;
    }
    e.mem.set_u8(actor.wrapping_add(BLOCKING), blocking);
    if actor == e.mem.u32(PLAYER) {
        typed_call!(
            FAMILY,
            0x0089_4940,
            actor_p3::fn_00894940(e, Ptr::new(actor))
        );
    } else {
        let process = process(e, actor);
        e.vcall(process, 0x614, &args![0x8000u32]);
    }
    true
}

// Typed from 008b3a80
/// The mover's (+0x190) slot 8 with `argument` (`thiscall`, `RET 4`; its `EAX` passed on).
pub fn mover_slot_8(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    let mover = e.mem.u32(this.addr().wrapping_add(MOVER));
    e.vcall(mover, 0x8, &args![argument]).u32()
}

// Typed from 008da950
/// `HighProcess::SetActorsAnimation` (`thiscall(process, actor, mode, flag)`, `RET 0xC`): nothing
/// while the process's slot 0x49c holds. The running package (slot 0x27c) is asked; a mode of -1
/// becomes 0x100, and with `flag` a package with the flag 0x2000 (`0067a480`) makes it 0x201. The
/// mover's flags' bits 0xc00 (`008846e0`) are added (a 16-bit word, sign-extended) and the result
/// goes to the mover's slot 4 (`008b39f0`, by address).
pub fn set_actors_animation(e: &mut Engine, this: Ptr, actor: Ptr, mode: i32, flag: u8) {
    let process = this.addr();
    if e.vcall(process, 0x49c, &[]).u8() != 0 {
        return;
    }
    let package = e.vcall(process, 0x27c, &[]).u32();
    let mut mode = if mode == -1 { 0x100 } else { mode };
    if flag != 0
        && package != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_a480,
            forms::package_flags::pack_flag_2000(e, package)
        )
    {
        mode = 0x201;
    }
    let flags = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, actor));
    let word = (flags & 0xc00) as u16 as i16 as i32;
    #[allow(clippy::cast_possible_truncation)] // The exe's 16-bit word, sign-extended.
    let value = (word | mode) as u16 as i16 as i32;
    e.call(0x008b_39f0, &args![actor, value as u32]);
}

// ---- Swimming ----------------------------------------------------------------------------------

/// The base form (`004181e0`, the extra data family's).
fn base_form(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
}

// Typed from 0087f370
/// The base form's creature flag 0x40 (or 1) test (`005f0bf0`; `AL`).
pub fn base_flag_40(e: &mut Engine, this: Ptr) -> bool {
    let base = base_form(e, this.addr());
    typed_call!(
        forms::FAMILY,
        0x005f_0bf0,
        forms::actor_base::creature_flag_40_or_1(e, base)
    )
}

// Typed from 0087f350
/// The base form's creature flag 0x10 (or 1) test (`005f0b50`; `AL`).
pub fn base_flag_10(e: &mut Engine, this: Ptr) -> bool {
    let base = base_form(e, this.addr());
    typed_call!(
        forms::FAMILY,
        0x005f_0b50,
        forms::actor_base::creature_flag_10_or_1(e, base)
    )
}

// Typed from 0087f570
/// Whether the actor only swims (`AL`): not the flag 0x40 ([`base_flag_40`]), the flag 0x10
/// ([`base_flag_10`]) and not the base form's flag 0x20 (`0087f390`, by address).
pub fn swims_only(e: &mut Engine, this: Ptr) -> bool {
    !typed_call!(FAMILY, 0x0087_f370, base_flag_40(e, this))
        && typed_call!(FAMILY, 0x0087_f350, base_flag_10(e, this))
        && !typed_call!(
            FAMILY,
            0x0087_f390,
            actor_core_values::base_flag_20(e, this)
        )
}

// Typed from 0087f5c0
/// True when the actor's slot 0x218 says no and it only swims ([`swims_only`]); otherwise whether
/// its actor value owner's slot 8 answers a word for actor value 0x35 (`AL`).
pub fn swims_or_value_35(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.vcall(actor, 0x218, &[]).u8() == 0 && typed_call!(FAMILY, 0x0087_f570, swims_only(e, this))
    {
        return true;
    }
    let owner = actor.wrapping_add(VALUE_OWNER);
    e.vcall(owner, 0x8, &args![0x35u32]).u32() != 0
}

// Typed from 0087f620
/// True when the actor's slot 0x218 holds or it does not only swim ([`swims_only`]; `AL`).
pub fn walks(e: &mut Engine, this: Ptr) -> bool {
    e.vcall(this.addr(), 0x218, &[]).u8() != 0
        || !typed_call!(FAMILY, 0x0087_f570, swims_only(e, this))
}

// Typed from 00885560
/// How far under the water the actor is at the height `z` (`thiscall(actor, z, cell)`, `RET 8`):
/// the water's height (`005471e0` of `cell` when it is given and is not the actor's parent cell
/// (`008d6f30`), else the actor's relevant water height `0057b0a0`) less `z`, over the actor's
/// height ([`actor_update::height`]), at most 1; 0 when `z` is not below the water (or a NaN).
pub fn water_depth(e: &mut Engine, this: Ptr, z: f32, cell: Ptr) -> f32 {
    let actor = this.addr();
    let z = z.to_bits();
    let cell = cell.addr();
    let water = if cell != 0
        && cell
            != typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, actor)
            ) {
        x87_store32(e.call(0x0054_71e0, &args![cell]).f64())
    } else {
        x87_store32(e.call(0x0057_b0a0, &args![actor]).f64())
    };
    let mut depth = 0u32;
    // `FCOMPP` of `z` with the water, `TEST AH, 5`, `JP`: only a lower `z` (no NaN) goes on.
    if x87_load32(z) < x87_load32(water) {
        let height = typed_call!(FAMILY, 0x0088_53a0, actor_update::height(e, this));
        let height = x87_store32(f64::from(height));
        let below = x87_sub(x87_load32(water), x87_m32(z));
        depth = x87_store32(x87_div(below, x87_m32(height)));
        // `FCOMP` with 1.0, `TEST AH, 0x41`, `JNZ`: only a greater share (no NaN) is cut to 1.
        if x87_load32(depth) > double_at(e, ONE_DOUBLE) {
            depth = 1.0f32.to_bits();
        }
    }
    f32::from_bits(depth)
}

// Typed from 00885520
/// Whether the actor is under the water at `point` (its z, pushed `FLD`/`FSTP`) by at least
/// `share` of its height ([`water_depth`]; `thiscall(actor, point, cell, share)`, `RET 0xC`, `AL`):
/// `FCOMPP`, `TEST AH, 0x41`, `JP`: `share` at most the depth, no NaN.
pub fn is_under_water(e: &mut Engine, this: Ptr, point: Ptr, cell: Ptr, share: f32) -> bool {
    let z = f32::from_bits(x87_quiet_bits(e.mem.u32(point.addr().wrapping_add(8))));
    let depth = typed_call!(FAMILY, 0x0088_5560, water_depth(e, this, z, cell));
    x87_load32(share.to_bits()) <= f64::from(depth)
}

// Typed from 008a7a40
/// Whether the running package (the process's slot 0x27c) is of type 0x1d (`AL`); false without a
/// process or a package.
pub fn package_is_1d(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let process = process_of(e, actor);
    let package = e.vcall(process, 0x27c, &[]).u32();
    package != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        ) == 0x1d
}

// ---- The player --------------------------------------------------------------------------------

// Typed from 00968730
/// The player's radiation step (`thiscall`): the process (`008d8520`, asked three times) gives the
/// water's (slot 0x764) and the rest's (slot 0x76c) radiation, summed (`FSTP double` of the first,
/// `FADD double`) and stored as a float, and the magic's (slot 0x75c); both go to `007738c0`
/// (`cdecl(magic, total)`), each pushed as a float.
pub fn radiation_step(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let first = process(e, actor);
    let second = process(e, actor);
    let third = process(e, actor);
    let water = e.vcall(second, 0x764, &[]).f64();
    let rest = e.vcall(first, 0x76c, &[]).f64();
    let total = x87_store32(x87_add(rest, water));
    let total = x87_quiet_bits(total);
    let magic = x87_store32(e.vcall(third, 0x75c, &[]).f64());
    e.call(0x0077_38c0, &args![magic, total]);
}

// Typed from 009549a0
/// Whether `actor` would talk to the player now (`thiscall(player, actor)`, `RET 4`, `AL`): not
/// when its slot 0x22c(0) holds, it has the form flag 0x800 (`00440da0`), its slot 0x234 holds, or
/// `00437bf0` says so; its package set as current (`00881510`) is of type 1 or 7 (the type asked
/// again for 7); the process's (`008d8520`) slot 0x128 is the player; and `008a6210` says no.
pub fn would_talk_to_player(e: &mut Engine, _player: Ptr, actor: Ptr) -> bool {
    let a = actor.addr();
    if e.vcall(a, 0x22c, &args![0u32]).u8() != 0
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, a))
        || e.vcall(a, 0x234, &[]).u8() != 0
        || e.call(0x0043_7bf0, &args![a]).u8() != 0
    {
        return false;
    }
    let package = typed_call!(
        FAMILY,
        0x0088_1510,
        actor_core_packages::package_set_as_current(e, Ptr::new(a))
    );
    if package == 0 {
        return false;
    }
    let package_type = |e: &mut Engine| {
        typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        )
    };
    if package_type(e) != 1 && package_type(e) != 7 {
        return false;
    }
    let process = process(e, a);
    if e.vcall(process, 0x128, &[]).u32() != e.mem.u32(PLAYER) {
        return false;
    }
    !typed_call!(FAMILY, 0x008a_6210, actor_alert::is_waiting(e, Ptr::new(a)))
}

// Typed from 0093acb0
/// The player's actor value with its three bonuses (`thiscall` on the actor value owner (+0xa4),
/// `RET 4`): the owner's slot 4, then `0094c3d0(player, kind, value)` for the kinds 0, 1 and 2,
/// each added to the sum so far (`FSTP double`, `FADD double`); stored as a float.
pub fn value_with_bonuses(e: &mut Engine, this: Ptr, value: u32) -> f32 {
    let owner = this.addr();
    let player = owner.wrapping_sub(VALUE_OWNER);
    let mut sum = e.vcall(owner, 0x4, &args![value]).f64();
    for kind in 0..3u32 {
        let bonus = e.call(0x0094_c3d0, &args![player, kind, value]).f64();
        sum = x87_add(bonus, sum);
    }
    f32::from_bits(x87_store32(sum))
}

// ---- Getters -----------------------------------------------------------------------------------

// Typed from 008b6800
/// A record's count: the word +8 of its member at +0x20 (`0044ddc0`).
pub fn count_at_20(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr().wrapping_add(0x20))
    )
}

// Typed from 008be4f0
/// Whether an actor value is above 0 (`AL`): with a process holding cached values (`00884920`) the
/// process's `008be5a0` of the second owner (+0xa8, or 0 for no actor), else the second owner's
/// slot 0x1c; `FCOMP` with 0.0, `TEST AH, 0x41`, `JNZ`: above 0, no NaN.
pub fn value_above_zero(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let zero = double_at(e, ZERO_DOUBLE);
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        if typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        ) {
            let owner = if actor != 0 {
                actor.wrapping_add(SECOND_OWNER)
            } else {
                0
            };
            let process = process_of(e, actor);
            let value = f64::from(typed_call!(
                FAMILY,
                0x008b_e5a0,
                actor_p6b::process_paralysis(e, Ptr::new(process), word_as(owner))
            ));
            return value > zero;
        }
    }
    let owner = actor.wrapping_add(SECOND_OWNER);
    e.vcall(owner, 0x1c, &[]).f64() > zero
}

// Typed from 00880660
/// The modifier list's (+0xe0) value of `kind` (`009376e0`; `thiscall`, `RET 8`), stored as a
/// float.
pub fn modifier_value(e: &mut Engine, this: Ptr, kind: u8, found: u32) -> f32 {
    let list = Ptr::new(this.addr().wrapping_add(0xe0));
    let value = typed_call!(
        FAMILY,
        0x0093_76e0,
        movement::modifier_value(e, list, kind, Ptr::new(found))
    );
    f32::from_bits(x87_store32(value))
}

// Typed from 008c4090
/// The magic target's (`this` at the actor's +0x94) process's slot 0x3b8, or 0 without a process
/// (`008d8520`, asked twice).
pub fn target_process_slot_3b8(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr().wrapping_sub(0x94);
    if process(e, actor) == 0 {
        return 0;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3b8, &[]).u32()
}

// Typed from 008c4420
/// The magic caster's (`this` at the actor's +0x88) process's slot 0x3c8, or 0 without a process
/// (`008d8520`, asked twice).
pub fn caster_process_slot_3c8(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr().wrapping_sub(0x88);
    if process(e, actor) == 0 {
        return 0;
    }
    let process = process(e, actor);
    e.vcall(process, 0x3c8, &[]).u32()
}
