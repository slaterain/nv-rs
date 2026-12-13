//! The task queue family: `TaskQueueInterface` and the deferred tasks it queues
//! (`fallout_misc/taskqueueinterface.rs`), plus the scrap and actor-sync arrays it owns.
//!
//! - [`interface`]: the queue itself: the two queues and the active one (`0087a670`),
//!   `QueueIfActive` (`0087d160`) and the task producers that pack a record and dispatch it.
//! - [`arrays`]: the `BSScrapArray<NiPointer<NiAVObject>,1024>`, the
//!   `BSSimpleArray<ActorHavokSyncData,1024>` and the `NiNode` pointer array constructors and
//!   destructors around them.
//!
//! What stays by address: the queue's node type (`0044ddc0` and the queue's own container code),
//! the task unpacker (`0087b990`, one dispatcher over every tag), the parallel-array callback
//! entries and the objects the tasks name.
//!
//! **Threads and floats.** The queue is reached from the main thread and from the AI threads (a
//! queued record is unpacked where it runs), so the family says [`Threads::Both`]. The producers
//! only move floats (an argument's bits into a record, quieted as the x87 moves them), never
//! compute with them; the one float compare is the unpacker's, which stays by address.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod arrays;
pub mod interface;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(52);

/// `NV_TYPED=task_queue:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static TASK_QUEUE: Family = Family {
    name: "task_queue",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = interface::funcs();
    all.extend(arrays::funcs());
    all
}
