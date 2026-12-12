use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cbfc00
pub fn forward_adjusted_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00df_f470,
        crate::havok::type_info_107::destroy_and_free_if_owned_ov2(
            e,
            Ptr::new(this.addr().wrapping_sub(0x10)),
            flags.to_le_bytes()[0]
        ); words this.addr().wrapping_sub(0x10), flags
    )
    .addr()
}
