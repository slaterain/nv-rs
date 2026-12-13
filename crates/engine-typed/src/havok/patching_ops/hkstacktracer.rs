use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STACK_TRACER_LOADER_STATE: u32 = 0x0126_9a9c;
const STACK_TRACER_VTABLE: u32 = 0x010d_4de4;
// Typed from 00da2b90
pub fn hk_stack_tracer_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, STACK_TRACER_VTABLE);
    e.mem.set_u32(base + 8, STACK_TRACER_LOADER_STATE);
    typed_call!(FAMILY,0x00da_2840, crate::havok::sdk::support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped::the_library_is_loaded_and_its_entry_points_stored_in_order(e, STACK_TRACER_LOADER_STATE));
    this
}
