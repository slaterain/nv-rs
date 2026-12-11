//! Core heaps and input devices from FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
use engine_core::typed::{Family, FamilyId, Threads};
pub const FAMILY: FamilyId = FamilyId::new(61);
pub static BS_CORE: Family = Family {
    name: "bs_core",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};
pub mod xcontrols;
pub mod xgamerprofile;
pub mod zerooverheadheap;
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![];
    functions.extend(zerooverheadheap::registrations());
    functions.extend(xcontrols::registrations());
    functions.extend(xgamerprofile::registrations());
    functions
}
