//! The game sound family: `BSWin32GameSound`, the DirectSound side of each game sound (the Xbox
//! PDB source unit `(unplaced)/run_00aeabf0`, translated in
//! `engine-fallout-unplaced-b/src/units/unplaced/run_00aeabf0.rs`): its destructors, the play,
//! pause, stop and seek, the volume, attenuation and distance setters, the 3D position, the
//! buffer fill and the wave and Ogg Vorbis readers ([`sound`]). `SetFrequency` (`00af01e0`) and
//! `GetFrequency` (`00af0290`) stay translations: JIP LN NVSE replaces them
//! (`overridable.tsv`).
//!
//! The translation also feeds `NV_AUDIO_CHECK`, a diagnostic of nv-rs's that follows each sound
//! and its Ogg reader (not exe behaviour). The native functions take no notes for it: to use the
//! check, turn this family off (`NV_TYPED=game_sound:off`).
//!
//! The functions run on the main thread and on the audio thread, so the row says
//! [`Threads::Both`]. Most of them are integer, flag and COM work; where the exe computes with the
//! x87 (the volume and distance setters), the maths is written over
//! [`Real`](crate::native::Real) and runs at the thread's precision.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod sound;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(58);

/// `NV_TYPED=game_sound:off` turns it off. On by default, proved by its differential tests
/// (`crates/engine/tests/typed_game_sound.rs`).
pub static GAME_SOUND: Family = Family {
    name: "game_sound",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    sound::funcs()
}
