//! Havok SDK operations grouped by their original source units.
pub mod bhknicollisionobject;
pub mod bhkragdollcontroller;
pub mod hkaabbtree;
pub mod hkgeometryutility;
pub mod hkgpmesh;
pub mod hknormaltriangleshape;
pub mod hkobjectcopier;
pub mod hkpbroadphaseviewer;
pub mod hkpbvtreestreamagent;
pub mod hkpclosestcdpointcollector;
pub mod hkpcollectioncollectionagent3;
pub mod hkpcollidablemediator;
pub mod hkpcompressedsampledheightfieldshape;
pub mod hkpcompressedsampledheightfieldshapeclass;
pub mod hkpconstrainedsystemfilter;
pub mod hkpconstraintdata;
pub mod hkpcontinuoussimulation;
pub mod hkpcpuagentsectorjob;
pub mod hkpcpukdtreeraycastjob;
pub mod hkpcpupostcollidejob;
pub mod hkpcpuworldraycastjob;
pub mod hkpdashpotaction;
pub mod hkpdefaulttoiresourcemgr;
pub mod hkpdefaultworldmaintenancemgr;
pub mod hkpdefaultworldmemorywatchdog;
pub mod hkpdynamicsjobqueueutils;
pub mod hkpentitycallbackutil;
pub mod hkpfirstpersongun;
pub mod hkpgskfagent;
pub mod hkphavoksnapshot;
pub mod hkphingeconstraintdata;
pub mod hkpinertiatensorcomputer;
pub mod hkpkdtreecollidableraycaster;
pub mod hkpkdtreeworldlinearcaster;
pub mod hkpkeyframedrigidmotion;
pub mod hkplatformobjectwriter;
pub mod hkplimitedhingeconstraintdata;
pub mod hkplistagent;
pub mod hkpmoppcachedshapemediator;
pub mod hkpmoppearlyexitobbvirtualmachine;
pub mod hkpmoppmodifyvirtualmachine;
pub mod hkpmoppspherevirtualmachine;
pub mod hkpmultirayconvexagent;
pub mod hkpmultirayshape;
pub mod hkpmultisphereagent;
pub mod hkpmultispheretriangleagent;
pub mod hkpmultithreadedsimulation;
pub mod hkpphantomdisplayviewer;
pub mod hkpphysicscontext;
pub mod hkpphysicsdata;
pub mod hkprigidmotionutil;
pub mod hkprocessfactory;
pub mod hkprocessregisterutil;
pub mod hkprotationalconstraintdata;
pub mod hkpsavecontactpointsendianutil;
pub mod hkpsavecontactpointsutil;
pub mod hkpshape;
pub mod hkpshapecollection;
pub mod hkpshapecollectionagent;
pub mod hkpshapedisplayviewer;
pub mod hkpsimulation;
pub mod hkpspringaction;
pub mod hkpswepttransformdisplayviewer;
pub mod hkptoicontactpointviewer;
pub mod hkptoicountviewer;
pub mod hkptransformagent;
pub mod hkptransformcollapseutil;
pub mod hkptriangleutil;
pub mod hkptrisampledheightfieldbvtreeshape;
pub mod hkptrisampledheightfieldcollection;
pub mod hkptyremarksinfo;
pub mod hkpunaryaction;
pub mod hkpvehiclecastbatchingmanager;
pub mod hkpvehicledataclass;
pub mod hkpvehicledefaultaerodynamics;
pub mod hkpvehicledefaultanalogdriverinput;
pub mod hkpvehicledefaultbrakeclass;
pub mod hkpvehicledefaultsteering;
pub mod hkpvehicledefaultsteeringclass;
pub mod hkpvehicledefaultsuspension;
pub mod hkpvehicledefaultsuspensionclass;
pub mod hkpvehicledefaulttransmission;
pub mod hkpvehicledefaulttransmissionclass;
pub mod hkpvehicledefaultvelocitydamper;
pub mod hkpvehiclefrictionsolver;
pub mod hkpvehiclelinearcastbatchingmanager;
pub mod hkpvehiclelinearcastwheelcollide;
pub mod hkpvehiclemanager;
pub mod hkpworldagentutil;
pub mod hkpworldoperationutil;
pub mod hkresourcehandle;
pub mod hkstreamstatisticscollector;
pub mod hkversionreporter;
pub mod support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats;
pub mod support_101_a_vetted_slot_runs_the_handler_the_table_selects;
pub mod support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed;
pub mod support_102_null_record_returns_the_float_only;
pub mod support_102_the_handler_gets_the_records_and_both_result_sets_are_copied;
pub mod support_102_the_handler_gets_the_two_records_and_the_results_are_copied;
pub mod support_90_an_existing_modifier_is_updated_in_place;
pub mod support_92_without_a_filter_every_child_is_cast_with_a_body_on_the_parent;
pub mod support_94_a_full_array_is_grown_through_the_array_routine_first;
pub mod support_95_keeps_a_record_and_replays_every_entity;
pub mod support_95_takes_every_record_down_clears_the_maps_and_the_array;

use engine_core::Engine;
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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

pub mod layouts;
