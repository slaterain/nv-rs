use engine_core::prelude::*;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const RELEASE_BUFFER: u32 = 0x00aa_10f0;
const RELEASE_VTABLE: u32 = 0x010c_759c;
const MEMORY_MANAGER: u32 = 0x011f_6238;
// Typed from 00ca4440
pub fn destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    let buffer = e.mem.u32(this + 4);
    e.mem.set_u32(this, RELEASE_VTABLE);
    e.call(RELEASE_BUFFER, &args![buffer]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}
