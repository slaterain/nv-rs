//! Construction and destruction of the checked STL containers’ `std::out_of_range`.

use super::branch::OPERATOR_DELETE;
use crate::forms::{self, debug_string, std_exceptions};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const EXCEPTION_VTABLE: u32 = 0x010a_57fc;
const BASE_VTABLE: u32 = 0x0101_73e8;
const BASE_DESTRUCTOR: u32 = 0x00ec_79a1;

fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, EXCEPTION_VTABLE);
    e.mem.set_u32(base, BASE_VTABLE);
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        debug_string::tidy(e, base.wrapping_add(0x0c), true, 0)
    );
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 00b3c3b0
/// Destroys the message and its base exception.
pub fn destruct(e: &mut Engine, this: Ptr) {
    destroy(e, this);
}

// Typed from 00b3c3f0
/// Destroys the exception and releases its allocation when flag bit 0 is set.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00b3c440
/// Copy-constructs the base exception and installs the derived vtable.
pub fn copy_construct(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0044_a450,
        std_exceptions::logic_error_copy(e, this.addr(), other.addr())
    );
    e.mem.set_u32(this.addr(), EXCEPTION_VTABLE);
    this
}
