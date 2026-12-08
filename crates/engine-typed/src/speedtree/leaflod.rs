//! The Xbox PDB unit `SpeedTree/leaflod`: the `std::vector<bool>` length error.

use crate::forms;
use engine_core::prelude::*;
use engine_core::{args, typed_call};

/// `_CxxThrowException(object, throw_info)`.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `"vector<bool> too long"`.
const MESSAGE_TOO_LONG: u32 = 0x010a_5950;
/// The `std::length_error` vtable, which the code stores over the `runtime_error` it just built.
const LENGTH_ERROR_VTABLE: u32 = 0x0101_73dc;
/// The throw information of the `length_error`.
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;

// Typed from 00b429d0
/// `std::vector<bool>::_Xlen` (the engine map calls the body
/// `std::vector<bool,std::allocator<bool> >::_Trim`, but nothing is trimmed: the body only
/// throws): builds a `runtime_error` from `"vector<bool> too long"`, gives it
/// `std::length_error`'s vtable and throws it. Does not return. `this` is not read.
pub fn fn_00b429d0(e: &mut Engine, _this: Ptr) {
    e.with_stack(0x1c, |e, text| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, text.addr(), MESSAGE_TOO_LONG)
        );
        e.with_stack(0x28, |e, exception| {
            typed_call!(
                forms::FAMILY,
                0x0044_a310,
                forms::std_exceptions::logic_error_construct(e, exception.addr(), text.addr())
            );
            e.mem.set_u32(exception.addr(), LENGTH_ERROR_VTABLE);
            e.call(
                CXX_THROW_EXCEPTION,
                &args![exception, LENGTH_ERROR_THROW_INFO],
            );
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}
