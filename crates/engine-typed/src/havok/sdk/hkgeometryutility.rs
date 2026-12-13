use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d5a6a0
pub fn hk_geometry_utility_create_vertices_from_plane_equations(
    e: &mut Engine,
    planes: u32,
    out: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00dd_6270,
        crate::havok::sdk::hkplaneequationutil::get_convex_vertices_from_plane_equations(
            e,
            Ptr::new(planes),
            Ptr::new(out)
        )
    )
}
