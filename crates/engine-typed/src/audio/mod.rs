//! The audio family: `FalloutAudioMedia`'s per-channel statics, the critical section that guards
//! them, and the queries and setters the game makes under it (`fallout_audio/falloutaudiomedia.rs`,
//! [`media`]), the radio (`fallout_audio/falloutradio.rs`, [`radio`]): its station and receiver
//! lists, the periodic update, the Pip-Boy radio, the station update that plays responses, the
//! save and load, and the `RadioConvTask`; and `BSAudio` (`bsaudio/bsaudio.rs`, [`bsaudio`]): the
//! singleton's fields, its listener forwarding, the channel volumes and the manager forwarders.
//!
//! The functions here run on the main thread and on the two media threads, so the row says
//! [`Threads::Both`]. The media part is integer and flag work, exact; the radio's x87 maths is
//! written over [`Real`](crate::native::Real), so it runs at the thread's precision (see
//! [`radio`]).

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod bsaudio;
pub mod bsaudiomanager;
pub mod media;
pub mod radio;

/// This family's bit.
pub const FAMILY: FamilyId = FamilyId::new(55);

/// `NV_TYPED=audio`.
pub static AUDIO: Family = Family {
    name: "audio",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    media::funcs()
        .into_iter()
        .chain(radio::funcs())
        .chain(bsaudio::funcs())
        .chain(bsaudiomanager::funcs())
        .collect()
}
