//! The `BSTasklet` base of the navmesh obstacle task: its constructor, destructor body, scalar
//! deleting destructor, and the `BSTaskletGroup` add that offers a tasklet to a group.

use crate::archives;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The `BSTasklet` vtable (`0106c5d8`).
const TASKLET_VTABLE: u32 = 0x0106_c5d8;
/// The `BSTasklet::pData` offset.
const P_DATA: u32 = 0x4;

/// Callees.
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// `operator delete(this)` when bit 0 of `flags` is set; the tail of every deleting destructor.
fn delete_if_requested(e: &mut Engine, this: Ptr, flags: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
}

// Typed from 006c5e40
/// The `BSTasklet` constructor: sets the vtable (`0106c5d8`) and clears `pData` (+4). Returns
/// `this`.
pub fn new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), TASKLET_VTABLE);
    e.mem.set_u32(this.addr() + P_DATA, 0);
    this
}

// Typed from 006c5e70
/// The `BSTasklet` destructor body: puts the class's own vtable (`0106c5d8`) back.
pub fn dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TASKLET_VTABLE);
}

// Typed from 006c5e90
/// `BSTasklet::_scalar_deleting_destructor_` (Xbox PDB): the destructor body (`006c5e70`), then
/// `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_5e70, dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c5ec0
/// The `BSTaskletGroup` add: offers a tasklet to the group through the tasklet manager
/// (`00b00a00`, then `00b00b40`); true when it was taken.
pub fn group_add(e: &mut Engine, this: Ptr, tasklet: u32, flag: u8) -> bool {
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    typed_call!(
        archives::FAMILY,
        0x00b0_0b40,
        archives::tasklets::group_slot_18(e, Ptr::new(manager), this.addr(), tasklet, flag)
    ) != 0
}
