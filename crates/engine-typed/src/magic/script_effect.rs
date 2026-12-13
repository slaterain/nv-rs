//! `ScriptEffect` (the Xbox PDB unit `scripteffect`, translated in `scripteffect.rs`): the
//! constructor, its destructor and deleting destructor, `Copy`, `CopyData`, the factory,
//! `Start`, `Update` and `Finish`, the save size, the old save and load, `Revert`, and the
//! buffered save and load of the effect's `ScriptLocals`.
//!
//! **Native.** The base `ActiveEffect` methods, the script's helpers and the save buffer's
//! accessors are calls by address; the leaf family's list and word helpers are typed calls. The
//! x87 loads of a variable's `double` and of the seconds use the engine's helpers.

use super::FAMILY;
use engine_core::prelude::*;

/// `ScriptEffect`'s vtable (RTTI `.?AVScriptEffect@@`).
const SCRIPT_EFFECT_VTABLE: u32 = 0x0107_c164;
/// `pScript` and `pEffectLocals` (Xbox PDB).
const SCRIPT: u32 = 0x48;
const EFFECT_LOCALS: u32 = 0x4c;
/// `ActiveEffect` fields (Xbox PDB).
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;

/// The allocator and its free (cdecl: size / block).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// Thiscall on the `EffectItem`: the script the effect runs.
const EFFECT_ITEM_SCRIPT: u32 = 0x0040_45e0;
/// The `ActiveEffect` constructor (`00803d30`) and destructor (`00803ed0`), thiscall.
const ACTIVE_EFFECT_CONSTRUCT: u32 = 0x0080_3d30;
const ACTIVE_EFFECT_DESTROY: u32 = 0x0080_3ed0;
/// `ActiveEffect::CopyData` (engine map, `00804090`), thiscall (this, other).
const ACTIVE_EFFECT_COPY_DATA: u32 = 0x0080_4090;
/// `ActiveEffect::SaveGame_ov2` (engine map, `00806230`), thiscall (this, buffer).
const ACTIVE_EFFECT_SAVE_GAME: u32 = 0x0080_6230;
/// The `ScriptLocals` deleting destructor (`0041af70`, thiscall (locals, flags)).
const LOCALS_DELETING_DESTRUCTOR: u32 = 0x0041_af70;
/// `__RTDynamicCast` (engine map), cdecl (object, offset, source type, target type, is reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `ActiveEffect` and `ScriptEffect`.
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
const SCRIPT_EFFECT_TYPE: u32 = 0x011a_1490;
/// Thiscall on a `Script`: makes a new `ScriptLocals` for it.
const SCRIPT_CREATE_LOCALS: u32 = 0x005a_bf60;
/// Thiscall (locals, other locals): copies the other locals in.
const LOCALS_COPY: u32 = 0x005a_8f40;
/// `ScriptLocals::SetVariable` (engine map), thiscall (locals, id, double).
const LOCALS_SET_VARIABLE: u32 = 0x005a_9290;
/// `ScriptLocals::SaveGame` (engine map), thiscall (locals, buffer).
const LOCALS_SAVE_GAME: u32 = 0x005a_9db0;
/// Thiscall on an `ActiveEffect`: `pTarget` (+0x24) (folded code).
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;
/// `Script::RunScriptEffectStart` (engine map), thiscall (script, reference, locals).
const SCRIPT_RUN_EFFECT_START: u32 = 0x005a_c340;
/// `Script::RunScriptEffectUpdate` (engine map), thiscall (script, reference, locals, seconds).
const SCRIPT_RUN_EFFECT_UPDATE: u32 = 0x005a_c3c0;
/// Thiscall (buffer, data, size, 0): writes bytes to the save buffer.
const SAVE_BUFFER_WRITE: u32 = 0x0086_5e50;

/// The `MagicTarget` vtable slot called for the reference the script runs on (+4; no stack
/// words).
const TARGET_SLOT_REFERENCE: u32 = 0x4;
/// The `ActiveEffect` vtable slot `Copy` calls on the script_copy's source (`CopyData`).
const SLOT_COPY_DATA: u32 = 0x44;

/// The save game object (`011de45c`).
const SAVE_GAME: u32 = 0x011d_e45c;
/// `0047c850` (thiscall, here on the save game object): a byte (its body answers 0).
const SAVE_GAME_FLAG: u32 = 0x0047_c850;
/// `008df040` (thiscall): the save game object's version byte (+0x80).
const SAVE_VERSION: u32 = 0x008d_f040;
/// The version from which the locals' size is saved as a 16-bit word.
const VERSION_SIZED_LOCALS: i32 = 0x2a;
/// `Script::RunScriptEffectFinish` (engine map, `005ac380`; thiscall, two words: reference,
/// locals).
const SCRIPT_RUN_EFFECT_FINISH: u32 = 0x005a_c380;
/// `ActiveEffect::GetSaveSize` (`00804f80`), `::SaveGame` (`008050d0`), `::LoadGame`
/// (`00805330`), `::LoadGame_ov2` (`00806420`) (thiscall, one word each).
const ACTIVE_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_4f80;
const ACTIVE_EFFECT_SAVE: u32 = 0x0080_50d0;
const ACTIVE_EFFECT_LOAD: u32 = 0x0080_5330;
const ACTIVE_EFFECT_LOAD_OV2: u32 = 0x0080_6420;
/// `004534f0` (thiscall, one word): an empty body.
const EMPTY_BODY: u32 = 0x0045_34f0;
/// `ScriptLocals` helpers (thiscall): the save size (`005a94f0`, a 16-bit answer), save
/// (`005a9670`), load (`005a9950`), script_revert (`005a9d00`), `LoadGame` (`005a9f20`, one word: the
/// buffer), and a stack script_copy's constructor (`005a8b80`) and destructor (`005a8bc0`).
const LOCALS_SAVE_SIZE: u32 = 0x005a_94f0;
const LOCALS_SAVE: u32 = 0x005a_9670;
const LOCALS_LOAD: u32 = 0x005a_9950;
const LOCALS_REVERT: u32 = 0x005a_9d00;
const LOCALS_LOAD_GAME: u32 = 0x005a_9f20;
const LOCALS_CONSTRUCT: u32 = 0x005a_8b80;
const LOCALS_DESTROY: u32 = 0x005a_8bc0;
/// The save game object's write (`008579b0`) and read (`008579e0`) of raw bytes (thiscall, two
/// words: address, size), and its skip (`00857bd0`, one word: a byte count added to its
/// position at +0x14).
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
const SAVE_SKIP: u32 = 0x0085_7bd0;
/// `00864980` (thiscall on a load buffer, two words: address, size): reads raw bytes.
const LOAD_BUFFER_READ: u32 = 0x0086_4980;

/// The save game object's version byte, as the exe compares it (`MOVZX`, signed `CMP`).
fn save_version(e: &mut Engine) -> i32 {
    let script_save_game: u32 = e.global(SAVE_GAME);
    i32::from(e.call(SAVE_VERSION, &args![script_save_game]).u8())
}

// Typed from 00827740
/// `ScriptEffect::ScriptEffect` (unnamed in the engine map; the body is the constructor),
/// thiscall `(caster, spell, effect)`: constructs the `ActiveEffect` base with the three words,
/// sets the vtable, takes the effect item's script as `pScript` and clears `pEffectLocals`.
/// Answers `this`.
pub fn script_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_CONSTRUCT, &args![base, caster, spell, effect]);
    e.mem.set_u32(base, SCRIPT_EFFECT_VTABLE);
    let script = e.call(EFFECT_ITEM_SCRIPT, &args![effect]).u32();
    e.mem.set_u32(base + SCRIPT, script);
    e.mem.set_u32(base + EFFECT_LOCALS, 0);
    this
}

// Typed from 00827a40
/// A `cdecl (caster, spell, effect)` factory (unnamed in the engine map): allocates a
/// `ScriptEffect` (0x50 bytes) and constructs it with the three words; answers it, or 0 when
/// the allocation failed.
pub fn script_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_7740,
        script_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 008277f0
/// `ScriptEffect::~ScriptEffect` (unnamed in the engine map; the body is the destructor): sets
/// the vtable, deletes `pEffectLocals` when there is one (its deleting destructor with 1) and
/// destroys the `ActiveEffect` base.
pub fn script_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SCRIPT_EFFECT_VTABLE);
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    if locals != 0 {
        e.call(LOCALS_DELETING_DESTRUCTOR, &args![locals, 1u32]);
    }
    e.call(ACTIVE_EFFECT_DESTROY, &args![base]);
}

// Typed from 008277c0
/// `ScriptEffect::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor (`008277f0`)
/// and, when bit 0 of the flags is set, frees the object. Answers `this`.
pub fn script_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_77f0, script_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00827880
/// `ScriptEffect::Copy` (Xbox PDB): allocates a `ScriptEffect` (0x50 bytes), constructs it with
/// this effect's `pCaster` (+0x28), `pSpell` (+8) and `pEffect` (+0xC) (0 when the allocation
/// failed), lets this effect script_copy its data into it (vtable +0x44 on `this` with the script_copy) and
/// answers the script_copy.
pub fn script_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    let script_copy = if block != 0 {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_7740,
            script_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, SLOT_COPY_DATA, &args![script_copy]);
    script_copy
}

// Typed from 00827930
/// `ScriptEffect::CopyData` (Xbox PDB), thiscall `(target)`: copies the `ActiveEffect` data,
/// then, when the target is a `ScriptEffect` (a dynamic cast from `ActiveEffect`), gives it
/// this effect's script and, when this effect has a script and locals, new locals for the
/// script (`005abf60`) filled from this effect's (`005a8f40`), then each variable of this
/// effect's list (until a node that is empty) set again by id with its `double` value (+8 of
/// the variable; `FLD`/`FSTP` of a `double`: a signalling NaN comes out quiet), and, when this
/// effect's locals have a block at +0x10, a new 8-byte block at +0x10 of the target's locals.
pub fn script_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_COPY_DATA, &args![base, target]);
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![target, 0u32, ACTIVE_EFFECT_TYPE, SCRIPT_EFFECT_TYPE, 0u32],
        )
        .u32();
    if cast == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    e.mem.set_u32(cast + SCRIPT, script);
    if e.mem.u32(base + SCRIPT) == 0 || e.mem.u32(base + EFFECT_LOCALS) == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    let locals = e.call(SCRIPT_CREATE_LOCALS, &args![script]).u32();
    e.mem.set_u32(cast + EFFECT_LOCALS, locals);
    let source = e.mem.u32(base + EFFECT_LOCALS);
    let locals = e.mem.u32(cast + EFFECT_LOCALS);
    e.call(LOCALS_COPY, &args![locals, source]);
    let source = e.mem.u32(base + EFFECT_LOCALS);
    let mut node = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, source));
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let variable = e.mem.u32(item);
        let value = x87_load64(e.mem.u64(variable + 8));
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let variable = e.mem.u32(item);
        let id = e.mem.u32(variable);
        let locals = e.mem.u32(cast + EFFECT_LOCALS);
        e.call(LOCALS_SET_VARIABLE, &args![locals, id, value]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let source = e.mem.u32(base + EFFECT_LOCALS);
    if e.mem.u32(source + 0x10) != 0 {
        let block = e.call(ALLOCATE, &args![8u32]).u32();
        let locals = e.mem.u32(cast + EFFECT_LOCALS);
        e.mem.set_u32(locals + 0x10, block);
    }
}

// Typed from 00827ac0
/// `ScriptEffect::Start` (Xbox PDB): when there is a script, makes its locals
/// (`pEffectLocals`) and runs its effect-script_start block on the target's reference (`pTarget`'s
/// vtable +4) with them.
pub fn script_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    let locals = e.call(SCRIPT_CREATE_LOCALS, &args![script]).u32();
    e.mem.set_u32(base + EFFECT_LOCALS, locals);
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
    let script = e.mem.u32(base + SCRIPT);
    e.call(SCRIPT_RUN_EFFECT_START, &args![script, reference, locals]);
}

// Typed from 00827bd0
/// `ScriptEffect::Update` (Xbox PDB), thiscall `(seconds)`: when there is a script, runs its
/// effect-script_update block on the target's reference (`pTarget`'s vtable +4) with
/// `pEffectLocals` and the seconds (passed on through `FLD`/`FSTP`: a signalling NaN comes out
/// quiet).
pub fn script_update(e: &mut Engine, this: Ptr, seconds: u32) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) == 0 {
        return;
    }
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
    let seconds = x87_quiet_bits(seconds);
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
    let script = e.mem.u32(base + SCRIPT);
    e.call(
        SCRIPT_RUN_EFFECT_UPDATE,
        &args![script, reference, locals, seconds],
    );
}

// Typed from 00827b20
/// `ScriptEffect::Finish` (Xbox PDB): when there is a script and the save game object's byte
/// `0047c850` is clear (asked twice: run when the first answer is clear or the second set), runs
/// the script's effect-script_finish block (`005ac380`) on the target's reference (`pTarget`'s vtable
/// +4) with `pEffectLocals`; then, when there are locals, deletes them (their deleting
/// destructor with 1) and clears `pEffectLocals`.
pub fn script_finish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) != 0 {
        let script_save_game: u32 = e.global(SAVE_GAME);
        let run = !e.call(SAVE_GAME_FLAG, &args![script_save_game]).bool() || {
            let script_save_game: u32 = e.global(SAVE_GAME);
            e.call(SAVE_GAME_FLAG, &args![script_save_game]).bool()
        };
        if run {
            let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
            let script = e.mem.u32(base + SCRIPT);
            e.call(SCRIPT_RUN_EFFECT_FINISH, &args![script, reference, locals]);
        }
    }
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        if locals != 0 {
            e.call(LOCALS_DELETING_DESTRUCTOR, &args![locals, 1u32]);
        }
        e.mem.set_u32(base + EFFECT_LOCALS, 0);
    }
}

// Typed from 00827c20
/// `ScriptEffect::GetSaveSize` (Xbox PDB; `thiscall`, `RET 4`; 16-bit sums): the `ActiveEffect`
/// size (`00804f80` with the same word), plus 2 from save version 0x2A on, plus the locals' size
/// (`005a94f0`) when there are locals.
pub fn script_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let base = this.addr();
    let mut size = e
        .call(ACTIVE_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    if save_version(e) >= VERSION_SIZED_LOCALS {
        size = size.wrapping_add(2);
    }
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        let locals_size = e.call(LOCALS_SAVE_SIZE, &args![locals]).u16();
        size = size.wrapping_add(locals_size);
    }
    size
}

// Typed from 00827ca0
/// `ScriptEffect::SaveGame` (Xbox PDB; `thiscall`, `RET 4`): saves the `ActiveEffect` data
/// (`008050d0`); from save version 0x2A on, writes the locals' size as a 16-bit word (0 without
/// locals; `008579b0`); before that version the size counts as 1. When the size is not 0, saves
/// the locals (`005a9670`).
pub fn script_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_SAVE, &args![this, argument]);
    e.with_stack(4, |e, size| {
        e.mem.set_u16(size.addr(), 0);
        if save_version(e) >= VERSION_SIZED_LOCALS {
            if e.mem.u32(base + EFFECT_LOCALS) != 0 {
                let locals = e.mem.u32(base + EFFECT_LOCALS);
                let locals_size = e.call(LOCALS_SAVE_SIZE, &args![locals]).u16();
                e.mem.set_u16(size.addr(), locals_size);
            }
            let script_save_game: u32 = e.global(SAVE_GAME);
            e.call(SAVE_WRITE, &args![script_save_game, size, 2u32]);
        }
        if save_version(e) < VERSION_SIZED_LOCALS {
            e.mem.set_u16(size.addr(), 1);
        }
        if e.mem.u16(size.addr()) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            e.call(LOCALS_SAVE, &args![locals]);
        }
    });
}

// Typed from 00827d30
/// `ScriptEffect::LoadGame` (Xbox PDB; `thiscall`, `RET 4`): loads the `ActiveEffect` data
/// (`00805330`); from save version 0x2A on reads the locals' 16-bit size (`008579e0`), before
/// it the size counts as 1. With a size, makes the script's locals when there are none
/// (`005abf60`) and loads them (`005a9950`); when there still are none it skips the size's
/// bytes instead (`00857bd0`).
pub fn script_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_LOAD, &args![this, argument]);
    e.with_stack(4, |e, size| {
        e.mem.set_u16(size.addr(), 0);
        if save_version(e) >= VERSION_SIZED_LOCALS {
            let script_save_game: u32 = e.global(SAVE_GAME);
            e.call(SAVE_READ, &args![script_save_game, size, 2u32]);
        }
        if save_version(e) < VERSION_SIZED_LOCALS {
            e.mem.set_u16(size.addr(), 1);
        }
        let bytes = e.mem.u16(size.addr());
        if bytes == 0 {
            return;
        }
        if e.mem.u32(base + EFFECT_LOCALS) == 0 {
            let script = e.mem.u32(base + SCRIPT);
            let locals = e.call(SCRIPT_CREATE_LOCALS, &args![script]).u32();
            e.mem.set_u32(base + EFFECT_LOCALS, locals);
        }
        if e.mem.u32(base + EFFECT_LOCALS) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            e.call(LOCALS_LOAD, &args![locals]);
        } else {
            let script_save_game: u32 = e.global(SAVE_GAME);
            e.call(SAVE_SKIP, &args![script_save_game, u32::from(bytes)]);
        }
    });
}

// Typed from 00827de0
/// `ScriptEffect::Revert` (Xbox PDB; `thiscall`, `RET 4`): the base's `004534f0` (an empty body)
/// with the same word, then, when there are locals, their script_revert (`005a9d00`).
pub fn script_revert(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    e.call(EMPTY_BODY, &args![this, argument]);
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        e.call(LOCALS_REVERT, &args![locals]);
    }
}

// Typed from 00827e10
/// `ScriptEffect::SaveGame_ov2` (Xbox PDB), thiscall `(buffer)`: saves the `ActiveEffect` data,
/// writes one byte saying whether there are locals and, when the byte (read back after the
/// write) is set, saves the locals.
pub fn script_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_SAVE_GAME, &args![base, buffer]);
    let has_locals = e.mem.u32(base + EFFECT_LOCALS) != 0;
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), u8::from(has_locals));
        e.call(SAVE_BUFFER_WRITE, &args![buffer, flag, 1u32, 0u32]);
        if e.mem.u8(flag.addr()) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            e.call(LOCALS_SAVE_GAME, &args![locals, buffer]);
        }
    });
}

// Typed from 00827e60
/// `ScriptEffect::LoadGame_ov2` (Xbox PDB; `thiscall`, `RET 4`): loads the `ActiveEffect` data
/// (`00806420`) and reads one byte from the buffer (`00864980`). When the byte is set, makes
/// the script's locals when there are none (`005abf60`) and loads them from the buffer
/// (`005a9f20`); when there still are none, loads into a 0x14-byte `ScriptLocals` on the stack
/// (`005a8b80`, `005a9f20`, `005a8bc0`) to skip the data.
pub fn script_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(ACTIVE_EFFECT_LOAD_OV2, &args![this, buffer]);
    e.with_stack(0x20, |e, frame| {
        let flag = frame.addr() + 0x18;
        let scratch_locals = frame.addr();
        e.mem.set_u8(flag, 0);
        e.call(LOAD_BUFFER_READ, &args![buffer, flag, 1u32]);
        if e.mem.u8(flag) == 0 {
            return;
        }
        if e.mem.u32(base + EFFECT_LOCALS) == 0 {
            let script = e.mem.u32(base + SCRIPT);
            let locals = e.call(SCRIPT_CREATE_LOCALS, &args![script]).u32();
            e.mem.set_u32(base + EFFECT_LOCALS, locals);
        }
        if e.mem.u32(base + EFFECT_LOCALS) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            e.call(LOCALS_LOAD_GAME, &args![locals, buffer]);
        } else {
            e.call(LOCALS_CONSTRUCT, &args![scratch_locals]);
            e.call(LOCALS_LOAD_GAME, &args![scratch_locals, buffer]);
            e.call(LOCALS_DESTROY, &args![scratch_locals]);
        }
    });
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_7740, script_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_77c0, script_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_77f0, script_destroy(Ptr)),
        entry!(0x0082_7880, script_copy(Ptr) -> u32),
        entry!(0x0082_7930, script_copy_data(Ptr, u32)),
        entry!(0x0082_7a40, script_make(u32, u32, u32) -> u32),
        entry!(0x0082_7ac0, script_start(Ptr)),
        entry!(0x0082_7bd0, script_update(Ptr, u32)),
        entry!(0x0082_7b20, script_finish(Ptr)),
        entry!(0x0082_7c20, script_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_7ca0, script_save_game(Ptr, u32)),
        entry!(0x0082_7d30, script_load_game(Ptr, u32)),
        entry!(0x0082_7de0, script_revert(Ptr, u32)),
        entry!(0x0082_7e10, script_save_game_ov2(Ptr, u32)),
        entry!(0x0082_7e60, script_load_game_ov2(Ptr, u32)),
    ]
}
