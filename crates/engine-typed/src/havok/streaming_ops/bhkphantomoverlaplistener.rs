use engine_core::prelude::*;
const POOL: u32 = 0x011f_6238;
const POOL_RELEASE: u32 = 0x00aa_4060;
const VTABLE_PURECALL: u32 = 0x010c_925c;
// Typed from 00cbf6e0
pub fn hkp_phantom_overlap_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_PURECALL);
    if flags.to_le_bytes()[0] & 1 != 0 {
        e.call(POOL_RELEASE, &args![POOL, this]);
    }
    this
}
