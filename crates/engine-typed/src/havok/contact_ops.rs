//! Havok SDK operations grouped by their original source units.
pub mod hkdisplayplane;
pub mod hklinesegmentutil;
pub mod hkpagent1nmachine;
pub mod hkpagentnnmachine;
pub mod hkpboxmotion;
pub mod hkpcharactermotion;
pub mod hkpconstraintatom;
pub mod hkpkeyframedrigidmotion;
pub mod hkpprismaticconstraintdata;
pub mod hkptriangleshape;
pub mod hkswepttransformutil;
pub mod support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products;
pub mod support_21_adds_the_cross_product_to_the_base;
pub mod support_90_line_triangle_intersection;
pub mod support_90_right_angle_triangle_factors;
pub mod support_93_builds_the_packed_product;

use engine_core::Engine;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

pub mod layouts;
