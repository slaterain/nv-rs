//! The magic hit effects and the shader hit helper (the Xbox PDB unit `fallout/magic`,
//! translated in `crates/engine-fallout-magic/src/units/fallout_magic/run_0080cec0.rs`,
//! `run_0081b650.rs`, `run_0081c530.rs` and `run_0081f000.rs`), native: the global flag clears and
//! reads, the shader-hit distance test, and the `MagicHitEffect`, `MagicModelHitEffect` and
//! `MagicShaderHitEffect` constructors.
//!
//! **Threads.** The hit effects are made on the main thread (a contact, an enchantment) and
//! updated with it: [`super::MAGIC`] is `Threads::Both`. **Floats.** The constructors store float
//! constants and the quieted bits of a float global; the distance test computes its square and
//! distance with engine-core's x87 helpers, storing a float where the exe stores one.

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// A byte flag at `011dc034` that `0080cec0` clears.
const HIT_FLAG: u32 = 0x011d_c034;
/// The word at `011c3588` that `0080d0d0` answers.
const HIT_SHADER: u32 = 0x011c_3588;
/// The player (`PlayerCharacter*` global at `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `00403e20` (`thiscall`): the address of a setting's value (+4), or of a zeroed float at
/// `01202800` for a null setting.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The setting at `011d15e0` whose float value scales the range.
const RANGE_SETTING: u32 = 0x011d_15e0;
/// The reference vtable slot +0x1F4: the address of its position (three floats), and +0x22C:
/// a byte answer that makes the effect fail when set.
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_22C: u32 = 0x22c;
/// `00439ef0` (`thiscall` on a point, two words: out point, other point): the difference,
/// written to the out point, whose address it returns; `004a7290` (`thiscall` on a point): its
/// length in `ST0`.
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x004a_7290;
/// `00477ba0` (`thiscall`): bit 0x800000 of the form flags (+8) of the reference.
const FORM_FLAG_800000: u32 = 0x0047_7ba0;
/// The allocator `00aa13e0` (`cdecl`, one word: the size).
const ALLOCATE: u32 = 0x00aa_13e0;
/// The `MagicShaderHitEffect` constructor `0081f580` (`thiscall`, three words: target,
/// shader word, float).
const SHADER_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_f580;
/// The float pushed to that constructor (`01012054`).
const HIT_EFFECT_FLOAT: u32 = 0x0101_2054;
/// The new effect's vtable slot +0xC4: a byte saying it can be added.
const SLOT_C4: u32 = 0xc4;
/// The process lists (`011e0e80`), `AddTempEffect` (`00973fd0`, one word) and
/// `FinishMagicShaderHitEffect` (`00974a50`, two words: reference, shader word).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const FINISH_MAGIC_SHADER_HIT_EFFECT: u32 = 0x0097_4a50;

// Typed from 0080cec0
/// Unnamed in the engine map (no arguments): clears the byte at `011dc034`.
pub fn clear_hit_flag(e: &mut Engine) {
    e.set_global::<u8>(HIT_FLAG, 0);
}

/// The shader word (the word at `011c3588`).
fn hit_shader(e: &mut Engine) -> u32 {
    e.global(HIT_SHADER)
}

// Typed from 0080d0d0
/// Unnamed in the engine map (no arguments): the word at `011c3588`.
pub fn shader_word(e: &mut Engine) -> u32 {
    hit_shader(e)
}

// Typed from 0080ced0
/// Unnamed (`cdecl`, two words: a reference and a byte). Fails (false) when the shader word is
/// null, the reference is null or the player, or it has no process (`008d8520`). Otherwise it
/// compares the distance between the player's and the reference's positions (vtable +0x1F4,
/// `00439ef0`, `004a7290`) with the square of `0.0 * value of the setting at 011d15e0` (x87,
/// rounded to `float` at each store). When that square is greater than the distance and the
/// reference's slot +0x22C (with 0), its process's word at +0x28 and its form flag 0x800000 are
/// all clear, it succeeds: first building a 0x6c-byte hit effect (`00aa13e0`, `0081f580` with
/// the reference, the word and the float at `01012054`) when `flag` is clear, added to the
/// process lists when its slot +0xC4 answers true, deleted (slot 0 with 1) otherwise. In every
/// other case it fails, first finishing the reference's shader hit effect (`00974a50`) when
/// `flag` is set.
pub fn shader_hit_distance_test(e: &mut Engine, reference: u32, flag: u8) -> bool {
    let shader = typed_call!(super::FAMILY, 0x0080_d0d0, shader_word(e));
    let player: u32 = e.global(PLAYER);
    if shader == 0
        || reference == 0
        || reference == player
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference)) == 0
    {
        return false;
    }
    let zero = x87_store32(0.0);
    let value = e.call(SETTING_VALUE, &args![RANGE_SETTING]).u32();
    let range = x87_store32(x87_mul(x87_load32(zero), x87_m32(e.mem.u32(value))));
    let square = x87_store32(x87_mul(x87_load32(range), x87_m32(range)));
    let distance = e.with_stack(0x20, |e, frame| {
        let player_position = frame.addr();
        let difference = frame.addr() + 0x10;
        let player: u32 = e.global(PLAYER);
        let position = e.vcall(player, SLOT_POSITION, &args![]).u32();
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(player_position + 4 * i, word);
        }
        let other = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        let point = e
            .call(POINT_DIFFERENCE, &args![player_position, difference, other])
            .u32();
        e.call(POINT_LENGTH, &args![point]).f64()
    });
    let close_enough = x87_load32(square) > distance;
    if close_enough
        && !e.vcall(reference, SLOT_22C, &args![0u32]).bool()
        && {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
            typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
        }
        && !e.call(FORM_FLAG_800000, &args![reference]).bool()
    {
        if flag == 0 {
            let block = e.call(ALLOCATE, &args![0x6cu32]).u32();
            let effect = if block == 0 {
                0
            } else {
                let float = x87_quiet_bits(e.global::<u32>(HIT_EFFECT_FLOAT));
                e.call(
                    SHADER_HIT_EFFECT_CONSTRUCTOR,
                    &args![block, reference, shader, float],
                )
                .u32()
            };
            if e.vcall(effect, SLOT_C4, &args![]).bool() {
                e.call(ADD_TEMP_EFFECT, &args![PROCESS_LISTS, effect]);
            } else if effect != 0 {
                e.vcall(effect, 0, &args![1u32]);
            }
        }
        return true;
    }
    if flag != 0 {
        e.call(
            FINISH_MAGIC_SHADER_HIT_EFFECT,
            &args![PROCESS_LISTS, reference, shader],
        );
    }
    false
}

/// The `BSTempEffect` base constructor `006827b0` (`thiscall`, two words).
const TEMP_EFFECT_CONSTRUCTOR: u32 = 0x0068_27b0;
/// The float `fLifetime` starts at (`01016970`).
const INITIAL_LIFETIME: u32 = 0x0101_6970;

// Typed from 0081b650
/// The `MagicHitEffect` constructor (`thiscall`, plain `RET`): the base constructor `006827b0`
/// with 0 and 0.0, the vtable `0107b0ec`, `pTarget` (+0x1C) and `pEffect` (+0x18) cleared,
/// `fAge` (+0x20) 0.0, `fLifetime` (+8) from the float at `01016970` (`FLD`/`FSTP`: a
/// signalling NaN is stored quiet) and `bFinished` (+0x24) cleared. Returns `this`.
pub fn magic_hit_effect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(TEMP_EFFECT_CONSTRUCTOR, &args![this, 0u32, 0.0f32]);
    e.mem.set_u32(base, 0x0107_b0ec);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_f32(base + 0x20, 0.0);
    let lifetime = x87_quiet_bits(e.global::<u32>(INITIAL_LIFETIME));
    e.mem.set_u32(base + 0x8, lifetime);
    e.mem.set_u8(base + 0x24, 0);
    this
}

/// `00633c90` (`thiscall`, one word): constructs a reference-counted pointer from the word.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// `0066b0d0` (`thiscall`, one word): assigns the word to a reference-counted pointer.
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `0044dee0` (`thiscall`, no stack words): constructs the member at +0x38
/// (`LoadedDataSubBuffer`, Xbox PDB).
const SUB_BUFFER_CONSTRUCT: u32 = 0x0044_dee0;

// Typed from 0081c530
/// The `MagicModelHitEffect` constructor (`thiscall`, plain `RET`): the `MagicHitEffect`
/// constructor `0081b650`, the vtable `0107b24c`, null `spObject` (+0x30) and `spTarget`
/// (+0x34) (`00633c90`), `LoadedDataSubBuffer` (+0x38, `0044dee0`), both pointers assigned
/// null again (`0066b0d0`), then `b3rdPerson` (+0x29), `pFilename` (+0x2C) and `bOwnPath`
/// (+0x28) cleared. Returns `this`.
pub fn magic_model_hit_effect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_b650,
        magic_hit_effect_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_b24c);
    e.call(POINTER_CONSTRUCT, &args![base + 0x30, 0u32]);
    e.call(POINTER_CONSTRUCT, &args![base + 0x34, 0u32]);
    e.call(SUB_BUFFER_CONSTRUCT, &args![base + 0x38]);
    e.call(POINTER_ASSIGN, &args![base + 0x30, 0u32]);
    e.call(POINTER_ASSIGN, &args![base + 0x34, 0u32]);
    e.mem.set_u8(base + 0x29, 0);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u8(base + 0x28, 0);
    this
}

/// `00822530` and `00822580` (`thiscall`): construct the arrays at +0x38 and +0x50.
const ARRAY_38_CONSTRUCT: u32 = 0x0082_2530;
const ARRAY_50_CONSTRUCT: u32 = 0x0082_2580;

// Typed from 0081f220
/// The `MagicShaderHitEffect` constructor (`thiscall`, plain `RET`): the `MagicHitEffect`
/// constructor `0081b650`, the vtable `0107b70c`, `ParticlePropertyArray` (+0x38,
/// `00822530`), null `spParticleNode` (+0x48, `00633c90`), `AddOnObjects` (+0x50,
/// `00822580`), null `spTexEffectData` (+0x68), then `pEffectData` (+0x30) cleared, +0x68
/// assigned null (`0066b0d0`), `fAlphaTimer` (+0x34) 0.0, +0x48 assigned null,
/// `bWeaponEnchantment` (+0x28), `pWornObject` (+0x2C) and `b3rdPerson` (+0x4C) cleared,
/// `fAddonAlpha` (+0x60) and `fAddonScale` (+0x64) 1.0. Returns `this`.
pub fn magic_shader_hit_effect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_b650,
        magic_hit_effect_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_b70c);
    e.call(ARRAY_38_CONSTRUCT, &args![base + 0x38]);
    e.call(POINTER_CONSTRUCT, &args![base + 0x48, 0u32]);
    e.call(ARRAY_50_CONSTRUCT, &args![base + 0x50]);
    e.call(POINTER_CONSTRUCT, &args![base + 0x68, 0u32]);
    e.mem.set_u32(base + 0x30, 0);
    e.call(POINTER_ASSIGN, &args![base + 0x68, 0u32]);
    e.mem.set_f32(base + 0x34, 0.0);
    e.call(POINTER_ASSIGN, &args![base + 0x48, 0u32]);
    e.mem.set_u8(base + 0x28, 0);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_u8(base + 0x4c, 0);
    e.mem.set_f32(base + 0x60, 1.0);
    e.mem.set_f32(base + 0x64, 1.0);
    this
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_cec0, clear_hit_flag()),
        entry!(0x0080_ced0, shader_hit_distance_test(u32, u8) -> bool),
        entry!(0x0080_d0d0, shader_word() -> u32),
        entry!(0x0081_b650, magic_hit_effect_construct(Ptr) -> Ptr),
        entry!(0x0081_c530, magic_model_hit_effect_construct(Ptr) -> Ptr),
        entry!(0x0081_f220, magic_shader_hit_effect_construct(Ptr) -> Ptr),
    ]
}
