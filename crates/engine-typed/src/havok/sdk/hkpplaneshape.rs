use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REFERENCED_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
const STATISTICS_CLASS: u32 = 0x0126_9b84;
const CENTRE: u32 = 0x20;
const HALF_EXTENTS: u32 = 0x30;
// Typed from 00d54f80
pub fn plane_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_2: u32,
) -> u32 {
    e.call(
        REFERENCED_CALC_CONTENT_STATISTICS,
        &args![this, collector, STATISTICS_CLASS],
    )
    .u32()
}

// Typed from 00d552c0
pub fn plane_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    tolerance: f32,
    output: u32,
) {
    let shape = this.addr();
    typed_call!(
        FAMILY,
        0x00d2_6230,
        crate::havok::bounds::calc_aabb(
            e,
            Ptr::new(transform),
            Ptr::new(shape + HALF_EXTENTS),
            Ptr::new(shape + CENTRE),
            x87_quiet(tolerance),
            Ptr::new(output)
        )
    );
}
