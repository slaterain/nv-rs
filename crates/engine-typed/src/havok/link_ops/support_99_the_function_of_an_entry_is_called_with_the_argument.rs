use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00dd9330
pub fn the_function_of_an_entry_is_called_with_the_argument(
    e: &mut Engine,
    this: u32,
    name: u32,
    argument: u32,
) -> u32 {
    let section = e.mem.u32(this + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let index = e.call(0x00dd_9270, &args![this, name]).i32();
    if index < 0 {
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return 0;
    }
    let result = typed_call!(FAMILY,0x00dd_92f0, crate::havok::dispatch_ops::support_99_the_archive_destructor_releases_its_reader::the_function_of_an_entry_is_called_with_the_argument(e, this, index as u32, argument));
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    result
}
