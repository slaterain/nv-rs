use engine_core::prelude::*;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00dd91f0
pub fn the_archive_destructor_releases_its_reader(e: &mut Engine, this: u32) {
    let reader = e.mem.u32(this + 8);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    if reader != 0 {
        e.call(REMOVE_REFERENCE, &args![reader]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}

// Typed from 00dd92f0
pub fn the_function_of_an_entry_is_called_with_the_argument(
    e: &mut Engine,
    this: u32,
    index: u32,
    argument: u32,
) -> u32 {
    let section = e.mem.u32(this + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let table = e.mem.u32(this + 0xc);
    let function = e.mem.u32(table.wrapping_add(index.wrapping_mul(0xc)) + 4);
    let result = e.call(function, &args![argument]).u32();
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    result
}
