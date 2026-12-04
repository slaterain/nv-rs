//! Pause, resume and state queries on the path manager owner.

use super::FAMILY;
use engine_core::{ptr::Ptr, typed_call, Engine};

// Typed from 006ebc70
pub fn pause(e: &mut Engine, owner: Ptr) {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(FAMILY, 0x006e_b310, super::manager_state::pause(e, manager));
}

// Typed from 006ebc90
pub fn is_paused(e: &mut Engine, owner: Ptr) -> bool {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(
        FAMILY,
        0x006e_b390,
        super::manager_state::is_paused(e, manager)
    )
}

// Typed from 006ebcb0
pub fn is_running(e: &mut Engine, owner: Ptr) -> bool {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(
        FAMILY,
        0x006e_b420,
        super::manager_state::is_running(e, manager)
    )
}

// Typed from 006ebcd0
pub fn resume(e: &mut Engine, owner: Ptr) {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(
        FAMILY,
        0x006e_b3b0,
        super::manager_state::resume(e, manager)
    );
}
