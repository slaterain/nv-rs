//! Havok SDK operations grouped by their original source units.
pub mod bhkragdollcontroller;
pub mod bhkrigidbody;
pub mod bhkworld;
pub mod hkaabb;
pub mod hkbinarytagfilewriter;
pub mod hkbsdsocket;
pub mod hkbuiltintyperegistry;
pub mod hkdataobjectutil;
pub mod hkdebugdisplay;
pub mod hkdefaulterror;
pub mod hkgpmesh;
pub mod hkmathutil;
pub mod hkoarchive;
pub mod hkpaabbtreeworldmanager;
pub mod hkpcollidecapsuleutil;
pub mod hkpcontinuousgsk;
pub mod hkpgsk;
pub mod hkpmoppdefaultassembler;
pub mod hkpmoppearlyexitobbvirtualmachine;
pub mod hkpmotion;
pub mod hkpmotoraction;
pub mod hkpmultisphereshape;
pub mod hkpphysicssystem;
pub mod hkpplaneshape;
pub mod hkppointtopathconstraintdata;
pub mod hkppredgskagent3;
pub mod hkppredgskcylinderagent3;
pub mod hkpprismaticconstraintdata;
pub mod hkpsimulation;
pub mod hkptransformshape;
pub mod hkptyremarksinfoclass;
pub mod hkserializedeprecated;
pub mod hksolverallocator;
pub mod hkstring;
pub mod support_101_run;
pub mod support_101_the_axis_getter_copies_the_words_at_0x60;
pub mod support_101_the_point_getter_copies_the_words_at_0x60;
pub mod support_101_walk;
pub mod support_102_appending_a_point_fills_the_three_arrays;
pub mod support_113_face_plane_is_the_unit_normal_and_its_distance;
pub mod support_90_run;
pub mod support_92_run;
pub mod support_98_drop_index;
pub mod support_98_read_boolean;
pub mod support_98_run;
pub mod support_98_run_group_36;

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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

pub mod layouts;
