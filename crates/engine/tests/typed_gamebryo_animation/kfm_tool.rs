//! The differential test of `NiStandardizeFilePath` (`engine_typed::animation::kfm_tool`)
//! against its translation: the path copied into the stack buffer, standardized, and made the
//! caller's fixed string, the old handle's count given up unless it is the empty one.
//!
//! The world: the empty fixed string's handle, and stand-ins for `_strcpy_s`, `NiPath::Standardize`,
//! the fixed-string lookup and the interlocked decrement. The stack buffer's address is a stack
//! word, so it compares by where it lies in the frame, not by address.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::kfm_tool;

const STRCPY_S: u32 = 0x00ec_65a6;
const PATH_STANDARDIZE: u32 = 0x00aa_2a00;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// What the old handle is: a counted block's handle (its count given up), or the empty handle
/// (not given up).
const COUNTED: u32 = 0;
const EMPTY: u32 = 1;

#[test]
fn kfm_tool_standardize_file_path() {
    // The old handle; the new handle the lookup answers.
    Diff::new(entry!(0x00a57500, kfm_tool::standardize_file_path(Ptr)))
        .inputs(&[
            Input::Of(&[COUNTED, EMPTY]),
            Input::Of(&[0x7708, 0, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            e.map(EMPTY_FIXED_STRING & !0xfff, 0x1000);
            e.mem.set_u32(EMPTY_FIXED_STRING, 0);
            e.register(STRCPY_S, |e, a| {
                // The text into the buffer, three bytes and a terminator.
                e.mem.set_u32(a[0], 0x0063_6261);
                Ret::default()
            });
            e.register(PATH_STANDARDIZE, |e, a| {
                // A standardization that changes the first byte, so the buffer's bytes compare.
                let byte = e.mem.u8(a[0]);
                e.mem.set_u8(a[0], byte.wrapping_add(1));
                Ret::default()
            });
            let answer = case.word(1);
            e.register_double(GET_FIXED_STRING, move |_, _| Ret {
                eax: answer,
                ..Ret::default()
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                Ret {
                    eax: count,
                    ..Ret::default()
                }
            });
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 2);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(
                slot,
                if case.word(0) == COUNTED {
                    block + 8
                } else {
                    0
                },
            );
            vec![slot]
        })
        .goes_by_address(&[0x00aa_2a00])
        .run()
        .assert_same();
}
