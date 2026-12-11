//! The `fallout_misc` functions of native batch misc-015: the save header's writer and readers,
//! the save history and initial data, the unloaded form buffers, the calendar's getters, the
//! memory manager's file and level managers, and the small `run_*` units of `engine-fallout-misc`.
//!
//! The main thread runs all of it: the save and the load, the calendar's updates, the start-up
//! code and the memory released at a frame's end. The family's floats are plain Rust, `f32` for
//! the game's float stores and `f64` where a translation computes in doubles.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod calendar;
pub mod header;
pub mod history;
pub mod initial_data;
pub mod memory;
pub mod runs;
pub mod unloaded;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(56);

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
    let mut all = runs::funcs();
    all.extend(history::funcs());
    all.extend(calendar::funcs());
    all.extend(memory::funcs());
    all.extend(unloaded::funcs());
    all.extend(initial_data::funcs());
    all.extend(header::funcs());
    all.sort_by_key(|(address, _)| *address);
    all
}
