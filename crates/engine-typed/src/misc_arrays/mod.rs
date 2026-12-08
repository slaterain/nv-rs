//! The arrays family (`misc_arrays`, id 53): the `NiTArray` and window array functions of
//! `run_00869600.rs`, ported from their translations.
//!
//! **Threads and floats.** The arrays are reached from the main thread; the window procedure runs
//! there too. The one float is the object's slot answer (moved, never computed). The family says
//! [`Threads::Both`](engine_core::typed::Threads).

pub mod arrays;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: engine_core::typed::FamilyId = engine_core::typed::FamilyId::new(53);

/// The family, as `lib.rs` provides it.
pub static MISC_ARRAYS: engine_core::typed::Family = engine_core::typed::Family {
    name: "misc_arrays",
    id: FAMILY,
    past_gate: true,
    threads: engine_core::typed::Threads::Both,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    arrays::funcs()
}
