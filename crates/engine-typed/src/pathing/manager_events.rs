//! The path manager's task-data scalar delete (`006e9c90`); its task read lock accessors and message
//! helpers are in [`super::manager_state`] and [`super::manager_messages`].

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// Callees.
const TASK_DATA_DTOR: u32 = 0x006e_9e20;
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 006e9c90
/// Destroys the pathing task data (`006e9e20`), then frees it only when the scalar delete flag
/// (bit 0 of `flags`) is set. Returns `this`.
pub fn task_data_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TASK_DATA_DTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
