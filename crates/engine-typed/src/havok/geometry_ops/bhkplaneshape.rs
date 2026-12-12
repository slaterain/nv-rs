use super::layouts::BhkPlaneShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00ccb2b0
pub fn bhk_plane_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkPlaneShape>,
    destination: Ptr,
    process: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    if scale != 1.0 {
        for index in 0..8 {
            let address = cinfo + 0x20 + 4 * index;
            let value = e.mem.f32(address);
            e.mem.set_f32(address, scale * value);
        }
    }
    typed_call!(
        FAMILY,
        0x00c8_4df0,
        crate::havok::dispatch_ops::bhkshape::bhk_shape_copy_members(
            e,
            this.cast(),
            destination,
            process
        )
    );
}
