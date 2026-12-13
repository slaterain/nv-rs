use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VIEWER_PROCESS_ID: u32 = 0x0126_8fb8;
const FACTORY_FIND_PROCESS: u32 = 0x00dd_9270;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
// Typed from 00d61210
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(VIEWER_PROCESS_ID)
}

// Typed from 00d61240
pub fn passes_the_name_to_the_factory(e: &mut Engine, _this: Ptr, name: u32) -> u32 {
    let factory: u32 = e.global(PROCESS_FACTORY);
    e.call(FACTORY_FIND_PROCESS, &args![factory, name]).u32()
}

// Typed from 00d61250
pub fn passes_the_index_to_the_factory(e: &mut Engine, _this: Ptr, index: u32) -> u32 {
    let factory: u32 = e.global(PROCESS_FACTORY);
    typed_call!(FAMILY,0x00dd_9240, crate::havok::sdk::support_99_the_archive_over_a_reader_references_it::the_text_of_an_entry_is_read_inside_the_critical_section_without_its_flag(e, factory, index))
}
