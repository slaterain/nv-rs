//! Havok SDK operations grouped by their original source units.
pub mod hkaanimation;
pub mod hkaskeletonmapper;
pub mod hkawaveletcompressedanimation;
pub mod hkbinarytagfilereader;
pub mod hkmatrix3;
pub mod hkpcollectioncollectionagent3;
pub mod hkpgsk;
pub mod hkpinertiatensorcomputer;
pub mod hkpkdtreeworldmanager;
pub mod hkpmousespringaction;

pub mod hkptrisampledheightfieldbvtreeshape;
pub mod hkpvehicledefaultengine;
pub mod hkpvehicleinstance;
pub mod hkpvehicleviewer;
pub mod hkpwheelconstraintdata;
pub mod support_115_axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled;
pub mod support_90_weights;
pub mod support_97_the_loop_walk_finds_what_the_recursive_walk_finds;
pub mod support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit;
pub mod support_99_run;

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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

pub mod layouts;
