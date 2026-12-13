//! `BSCore/bsrandom` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `GetTickCount` (the import slot at `00fdf060`, called through it).
const GET_TICK_COUNT: u32 = 0x00fd_f060;
/// The seeding routine (`00aa51a0`, `thiscall`, one `uint`; translated below):
/// fills the state from a seed.
const SEED: u32 = 0x00aa_51a0;
/// The Mersenne twister `mag01` table (two words: 0 and `0x9908b0df`).
const MAG01: u32 = 0x011a_c3b0;

/// The factor `00aa51a0` multiplies each state word by (`IMUL ECX,ECX,0x10dcd`).
const SEED_MULTIPLIER: u32 = 0x0001_0dcd;

/// Number of state words.
const STATE_SIZE: u32 = 0x270;
/// Distance, in words, to the state word mixed into each new word.
const STATE_SHIFT: u32 = 397;
/// The index that means "never seeded".
const NOT_SEEDED: u32 = 0x271;

crate::image! {
    /// `BSRandom` (Xbox PDB), 0x9cc bytes: a Mersenne twister generator.
    pub struct BSRandom / BSRandomImage: 0x9cc {
0x000 rseed: u32,
0x004 rseed_sp: u32,
0x008 mt: u32,
0xc reserved_c: [u8; 2492],
0x9c8 mti: u32,
}
}

/// Address of state word `index`.
fn state_word(this: Ptr<BSRandom>, index: u32) -> u32 {
    this.addr() + 8 + index * 4
}

/// One twist step: the new value of `state[index]`, from the high bit of
/// `state[index]`, the low bits of `state[next]` and the word `state[other]`.
fn twist(e: &Engine, this: Ptr<BSRandom>, index: u32, next: u32, other: u32) -> u32 {
    let high = e.mem.u32(state_word(this, index));
    let low = e.mem.u32(state_word(this, next));
    let mixed = (high & 0x8000_0000) | (low & 0x7fff_ffff);
    let magic: u32 = e.global(MAG01 + (low & 1) * 4);
    (mixed >> 1) ^ e.mem.u32(state_word(this, other)) ^ magic
}

// Typed from 00aa5140
/// `BSRandom::BSRandom` (Xbox PDB): `rseed` 1, `rseed_sp` 0 and the index
/// `0x271` (not seeded: the first draw seeds from `GetTickCount`).
pub fn bs_random_bs_random(e: &mut Engine, this: Ptr<BSRandom>) -> Ptr<BSRandom> {
    e.set(this, BSRandom::rseed, 1);
    e.set(this, BSRandom::rseed_sp, 0);
    e.set(this, BSRandom::mti, NOT_SEEDED);
    this
}

// Typed from 00aa51a0
/// Unnamed in the engine map (`thiscall`, `RET 4`, one `uint`): seeds the state.
/// `mt[0]` is the seed; each following word, up to the index `0x270`, is the
/// previous word times `0x10dcd` (69069, 32-bit wrapping). Leaves `mti` at `0x270`
/// (a full state, regenerated on the next draw). Returns nothing.
pub fn fn_00aa51a0(e: &mut Engine, this: Ptr<BSRandom>, seed: u32) {
    e.mem.set_u32(state_word(this, 0), seed);
    e.set(this, BSRandom::mti, 1);
    while e.get(this, BSRandom::mti) < STATE_SIZE {
        let index = e.get(this, BSRandom::mti);
        let previous = e.mem.u32(state_word(this, index - 1));
        e.mem.set_u32(
            state_word(this, index),
            previous.wrapping_mul(SEED_MULTIPLIER),
        );
        e.set(this, BSRandom::mti, index + 1);
    }
}

// Typed from 00aa5230
/// `BSRandom::UnsignedInt` (Xbox PDB): the next state word (untempered),
/// reduced to `maximum` (0 answers 0). Once all 624 words are used (index
/// `>= 0x270`) the state is regenerated first, seeding from `GetTickCount`
/// through `00aa51a0` when the index is `0x271`. A maximum of `0xffffffff` or
/// `0x7fff` masks the word with it; any other maximum takes the remainder.
pub fn bs_random_unsigned_int(e: &mut Engine, this: Ptr<BSRandom>, maximum: u32) -> u32 {
    if maximum == 0 {
        return 0;
    }
    if e.get(this, BSRandom::mti) >= STATE_SIZE {
        if e.get(this, BSRandom::mti) == NOT_SEEDED {
            let ticks = e.call(GET_TICK_COUNT, &[]).u32();
            e.call(SEED, &args![this, ticks]);
        }
        for k in 0..STATE_SIZE - STATE_SHIFT {
            let value = twist(e, this, k, k + 1, k + STATE_SHIFT);
            e.mem.set_u32(state_word(this, k), value);
        }
        for k in STATE_SIZE - STATE_SHIFT..STATE_SIZE - 1 {
            let value = twist(e, this, k, k + 1, k + STATE_SHIFT - STATE_SIZE);
            e.mem.set_u32(state_word(this, k), value);
        }
        let last = twist(e, this, STATE_SIZE - 1, 0, STATE_SHIFT - 1);
        e.mem.set_u32(state_word(this, STATE_SIZE - 1), last);
        e.set(this, BSRandom::mti, 0);
    }
    let index = e.get(this, BSRandom::mti);
    let word = e.mem.u32(state_word(this, index));
    e.set(this, BSRandom::mti, index.wrapping_add(1));
    if maximum == 0xffff_ffff || maximum == 0x7fff {
        word & maximum
    } else {
        word % maximum
    }
}

// Typed from 00aa5170
/// Unnamed in the engine map (no code references it; `thiscall`, one word, `RET 4`): a
/// `BSRandom` constructor with a seed: `rseed_sp` 0, `mti` 0x271, then the seeding
/// `00aa51a0` with `seed`. Answers `this`: the exe ends on that call and leaves its `EAX`,
/// which `00aa51a0` last loads with `this` before its loop test.
pub fn fn_00aa5170(e: &mut Engine, this: Ptr<BSRandom>, seed: u32) -> Ptr<BSRandom> {
    e.set(this, BSRandom::rseed_sp, 0);
    e.set(this, BSRandom::mti, NOT_SEEDED);
    typed_call!(FAMILY, 0x00aa_51a0, fn_00aa51a0(e, this, seed));
    this
}

// Typed from 00aa5220
/// Unnamed in the engine map (no code references it; `thiscall`, no stack words): does
/// nothing.
pub fn fn_00aa5220(_e: &mut Engine, _this: Ptr<BSRandom>) {}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_5170,
            fn_00aa5170(Ptr<BSRandom>, u32) -> Ptr<BSRandom>
        ),
        entry!(0x00aa_5220, fn_00aa5220(Ptr<BSRandom>)),
        entry!(0x00aa_51a0, fn_00aa51a0(Ptr<BSRandom>, u32)),
        entry!(
            0x00aa_5140,
            bs_random_bs_random(Ptr<BSRandom>) -> Ptr<BSRandom>
        ),
        entry!(
            0x00aa_5230,
            bs_random_unsigned_int(Ptr<BSRandom>, u32) -> u32
        ),
    ]
}
