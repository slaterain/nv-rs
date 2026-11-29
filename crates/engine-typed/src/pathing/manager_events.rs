//! The path manager's task-data scalar delete (`006e9c90`), pause-event accessors and message
//! queue (`006eb790`, `006eb7b0`, `006eb7d0`, `006eb7f0`) and the message/task lifecycle
//! (`006eb820`, `006eb850`).

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// Callees.
const TASK_DATA_DTOR: u32 = 0x006e_9e20;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const EVENT_SIGNALLED: u32 = 0x00aa_6120;
const EVENT_SIGNAL: u32 = 0x00aa_62c0;
const MESSAGE_CTOR: u32 = 0x0045_d260;
const STOP_TASK: u32 = 0x006e_b890;

/// The impl's offsets (`PATH_MANAGER_IMPL_*`).
const PAUSE_EVENT: u32 = 0x0c2c;
const CANCEL_PATHS: u32 = 0x0c34;
/// The task queue member's offset and its enqueue vtable slot (byte offset).
const TASK_QUEUE: u32 = 0x0c10;

/// The build-path message's class id and vtable.
const MESSAGE_CLASS: u32 = 0x0103_a1bc;
const MESSAGE_VTABLE: u32 = 0x0106_d624;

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

