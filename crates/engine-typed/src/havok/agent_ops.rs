//! Havok SDK operations grouped by their original source units.
pub mod bhkforcecontroller;
pub mod bhkragdollcontroller;
pub mod bhkragdollpenetrationutil;
pub mod hkaragdollutils;
pub mod hkbinarytagfilewriter;
pub mod hkdataobjectutil;
pub mod hkgpconvexhull;
pub mod hkgpmesh;
pub mod hkobjectcopier;
pub mod hkpaabbtreeworldmanager;
pub mod hkpackfilewriter;
pub mod hkpboxshape;
pub mod hkpbvagent;
pub mod hkpcollisioncallbackutil;
pub mod hkpconvexlistagent;
pub mod hkpconvexradiusbuilder;
pub mod hkpcpukdtreeraycastjob;
pub mod hkpcpuworldraycastjob;
pub mod hkpentitycallbackutil;
pub mod hkpgravitygun;
pub mod hkpheightfieldagent;
pub mod hkplatformobjectwriter;
pub mod hkpmidphaseviewer;
pub mod hkpsimplecollisionresponse;
pub mod hkpspherecapsuleagent;
pub mod hkpspringaction;
pub mod hkptransformagent;
pub mod hkptransformcollapseutil;
pub mod hkptyremarksinfo;
pub mod hkpvehiclecastbatchingmanager;
pub mod hkpvehiclelinearcastbatchingmanager;
pub mod hkpworldconstraintutil;
pub mod hkresourcehandle;
pub mod hkvisualdebugger;
pub mod hkxmeshsection;
pub mod support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction;
pub mod support_101_the_winding_check_switches_the_assertion_off_and_back_on;
pub mod support_113_without_triangles_gives_minus_one;
pub mod support_114_knot_span_search;
pub mod support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart;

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
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

pub mod layouts;
