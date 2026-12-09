//! The game sound family: `BSWin32GameSound`, the DirectSound side of each game sound (the Xbox
//! PDB source unit `(unplaced)/run_00aeabf0`, translated in
//! `engine-fallout-unplaced-b/src/units/unplaced/run_00aeabf0.rs`): its destructor, the play,
//! pause and stop, the volume, frequency, pan and distance setters, the 3D position, the buffer
//! locks and the wave and Ogg Vorbis readers ([`sound`]).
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
