//! The garbage family (`garbage`, id 54): the `GarbageCollector` of `garbagecollector.rs`, which
//! defers an object's destruction until the frame that may still use it is over.
//!
//! **Threads and floats.** It runs on the main thread when a frame ends and from the threads
//! that queue objects, guarded by its spin lock. The functions move values, they compute no
//! floats. The family says [`Threads::Both`](engine_core::typed::Threads).

pub mod collector;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: engine_core::typed::FamilyId = engine_core::typed::FamilyId::new(54);

/// `NV_TYPED=garbage:off` turns it off.
pub static GARBAGE: engine_core::typed::Family = engine_core::typed::Family {
    name: "garbage",
    id: FAMILY,
    past_gate: true,
    threads: engine_core::typed::Threads::Both,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    collector::funcs()
}
