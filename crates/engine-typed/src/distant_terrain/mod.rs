//! Distant terrain, object and tree LOD, and the tasks that load them.
//!
//! The main thread updates the terrain and IO task threads run the load tasks ([`Threads::Both`]).
//! Floating-point math follows the running thread's x87 precision through [`crate::native::Real`],
//! with rounding to `f32` at the original stores.

use crate::scene;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{typed_call, AbiFn, Engine};

pub mod layout;
pub mod object_block;
pub mod runs;
pub mod terrain_chunk;
pub mod terrain_manager;
pub mod terrain_node;
pub mod tree_block;

pub const FAMILY: FamilyId = FamilyId::new(54);

pub static DISTANT_TERRAIN: Family = Family {
    name: "distant_terrain",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = object_block::funcs();
    all.extend(tree_block::funcs());
    all.extend(terrain_node::funcs());
    all.extend(terrain_chunk::funcs());
    all.extend(terrain_manager::funcs());
    all.extend(runs::funcs());
    all
}

/// Runs `body` in the heap context selected by a terrain load or update routine.
pub fn with_heap_context<R>(
    e: &mut Engine,
    context: u32,
    source_file: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(4, |e, guard| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, context, 1, source_file, line)
        );
        let value = body(e);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
        value
    })
}
