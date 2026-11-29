//! Path manager free-list base destructors, and the destructor of the lock-free iterator
//! (vtable `0106d644`) whose constructor is the lockfree family's `006ec970` (`iterator_new`).

use super::FAMILY;
use engine_core::{args, ptr::Ptr, typed_call, Engine};

// Typed from 006ebda0
pub fn free_list_base_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0106_d63c);
}

// Typed from 006ebe30
pub fn free_list_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_bda0, free_list_base_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 006ebdc0
/// The destructor body of the lock-free iterator `006ec970` constructs (vtable `0106d644`): the exe
/// pairs the two, as in `ClearInventoryPointersFromCurrentRequests` (`006eb6ee`, `006eb773`).
pub fn task_stack_base_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0106_d644);
}

// Typed from 006ebe60
/// The iterator's scalar deleting destructor: [`task_stack_base_destruct`], then `operator delete`
/// when bit 0 of `flags` is set.
pub fn task_stack_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_bdc0, task_stack_base_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}
