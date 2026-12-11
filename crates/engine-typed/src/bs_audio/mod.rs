//! Bethesda audio handles and their manager calls on game and audio threads.
//! Floating-point arguments are forwarded as words without arithmetic.
use engine_core::typed::{Family, FamilyId, Threads};

pub mod handle;
pub const FAMILY: FamilyId = FamilyId::new(59);
pub static BS_AUDIO: Family = Family {
    name: "bs_audio",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs: handle::funcs,
};
