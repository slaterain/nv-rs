//! Havok SDK operations grouped by their original source units.
pub mod bhkliquidaction;
pub mod bhknicollisionobject;
pub mod bhknitristripsshape;
pub mod bhkorienthingedbodyaction;
pub mod bhkpackednitristripsshape;
pub mod bhkpcollisionobject;
pub mod bhkprismaticconstraint;
pub mod bhkragdollpenetrationutil;
pub mod bhkrigidbody;
pub mod bhkworld;
pub mod hkdataobjectdict;
pub mod hkdataobjectnative;
pub mod hkdebugdisplay;
pub mod hkgpconvexhull;
pub mod hkiarchive;
pub mod hkmap;
pub mod hkmemorysystem;
pub mod hkpackednitristripsshape;
pub mod hkpboxshape;
pub mod hkpcharactermotion;
pub mod hkpcollisiondispatcher;
pub mod hkpcontinuoussimulation;
pub mod hkpconvextransformshape;
pub mod hkpconvextranslateshape;
pub mod hkpextendedmeshshape;
pub mod hkplinearparametriccurve;
pub mod hkplinkedcollidable;
pub mod hkplistshape;
pub mod hkpmultisphereshape;
pub mod hkpsimulationisland;
pub mod hkpsphereshape;
pub mod hkptransformshape;
pub mod hkptriangleshape;
pub mod hkstdiostreamwriter;
pub mod hkstringbuf;
pub mod hkstringmap;
pub mod hkstringptr;
pub mod hkstructurelayout;
pub mod hksystemmemoryblockserver;
pub mod support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape;
pub mod support_94_slot_10_gives_the_field_address_or_null;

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
