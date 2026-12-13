//! The save manager changes-map constructor. Other save routines live in save.
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod runs;
/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(37);

/// `NV_TYPED=misc`. Native code, so on by its differential tests and planted mutants unless
/// `NV_TYPED` says otherwise.
pub static MISC: Family = Family {
    name: "misc",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Main,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    runs::funcs()
}
