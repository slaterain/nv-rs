use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00ddb5d0
pub fn with_the_flag_runs_with_three_words(
    e: &mut Engine,
    first: u32,
    second: u32,
    flag: u8,
    fourth: u32,
    target: Ptr,
) -> u32 {
    if flag != 0 {
        typed_call!(
            FAMILY,
            0x00dd_b310,
            crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_add_top_level_object(
                e, target, first, second, fourth
            )
        )
    } else {
        typed_call!(FAMILY,0x00dd_b550, crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_remove_top_level_object(e, target, first))
    }
}
