use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dc0ed0
pub fn hk_native_resource_get_imports_exports(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let buffer = e.mem.u32(this.addr() + 8);
    typed_call!(FAMILY,0x00dc_08f0, crate::havok::dispatch_ops::hknativepackfileutils::hk_native_packfile_utils_get_imports_exports(e, Ptr::new(buffer), second, first));
}

// Typed from 00dc0ef0
pub fn hk_native_resource_call_destructors(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 0x14) != 0 {
        let buffer = e.mem.u32(this.addr() + 8);
        let size = e.mem.u32(this.addr() + 0xc);
        typed_call!(
            FAMILY,
            0x00dc_0de0,
            crate::havok::dispatch_ops::hknativepackfileutils::hk_native_packfile_utils_unload(
                e,
                Ptr::new(buffer),
                size
            )
        );
        e.mem.set_u32(this.addr() + 0x14, 0);
        e.mem.set_u32(this.addr() + 0x18, 0);
    }
}
