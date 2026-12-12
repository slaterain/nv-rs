//! Havok SDK operations grouped by their original source units.
pub mod bhkentity;
pub mod bhknitristripsshape;
pub mod bhkorienthingedbodyaction;
pub mod bhkplaneshape;
pub mod bhkprismaticconstraint;
pub mod bhkragdolllimitsconstraint;
pub mod hkainterleaveduncompressedanimation;
pub mod hkaposematchingutility;
pub mod hkaragdollutils;
pub mod hkarrayutil;
pub mod hkbasesystem;
pub mod hkbinarypackfilewriter;
pub mod hkclassenum;
pub mod hkdisplayconvex;
pub mod hkdisplayserializeistream;
pub mod hkgpconvexhull;
pub mod hkkdtreebuilder;
pub mod hkmap;
pub mod hkp1dbilateralconstraintbuildjacobian;
pub mod hkpagentnnmachine;
pub mod hkpbreakableconstraintdata;
pub mod hkpbroadphaseborder;
pub mod hkpconstraintinstance;
pub mod hkpconvexradiusviewer;
pub mod hkpcpubuildaccumulatorsjob;
pub mod hkpcpubuildjacobiansjob;
pub mod hkpcpufirejacobiansetupcallbackjob;
pub mod hkpcpuintegratemotionjob;
pub mod hkpcpukdtreebuildjob;
pub mod hkpcpumoppaabbjob;
pub mod hkpcpushaperaycastjob;
pub mod hkpcpusolveconstraintsjobs;
pub mod hkpcpusplitsimulationislandjob;
pub mod hkpendofstepcallbackutil;
pub mod hkpentityaabbutil;
pub mod hkpfixedrigidmotion;
pub mod hkpmoppcodegenerator;
pub mod hkpmousespringaction;
pub mod hkpplaneshape;
pub mod hkppredgskagent3;
pub mod hkpsampledheightfieldshape;
pub mod hkpsavecontactpointsutil;
pub mod hkpshapecollection;
pub mod hkpsimpleconstraintcontactmgr;
pub mod hkpsimulationisland;
pub mod hkpsolver;
pub mod hkpvehicleinstance;
pub mod hkpvehiclelinearcastwheelcollide;
pub mod hkpvehicleraycastbatchingmanager;
pub mod hkpvehicleraycastwheelcollide;
pub mod hkpvehicleviewer;
pub mod hkpwheelconstraintdata;
pub mod hkpworldsnapshotviewer;
pub mod hkrootlevelcontainer;
pub mod hktreebundleraycastutil;
pub mod signedquaternion;
pub mod support_102_hk_memory_resource_handle_external_link_finish_loaded_object;
pub mod support_102_releases_the_held_pointer_and_clears_the_slot;
pub mod support_116_empty_virtual_and_clear_function;
pub mod support_90_sorts_the_whole_range_only_from_two_elements;
pub mod support_91_adjusts_the_pointers_and_removes_the_reference;
pub mod support_91_compares_the_second_words_when_the_first_words_match;
pub mod support_91_destroys_the_tree_and_frees_it;
pub mod support_92_asks_the_inner_object_for_a_length;
pub mod support_92_clears_the_record_and_runs_the_fill;
pub mod support_92_entries_are_sorted_by_key_then_by_length;
pub mod support_92_fills_the_array_with_ones_and_clears_the_flag;
pub mod support_92_fills_the_table_and_registers_the_handlers;
pub mod support_94_rebuilds_the_table_and_inserts_the_old_entries;
pub mod support_96_allocates_and_initialises_the_block;
pub mod support_98_runs_the_callee_unless_the_object_is_null;
pub mod support_98_six_words_are_copied_to_the_two_offsets;
pub mod support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it;
pub mod support_99_the_normal_of_a_triangle_has_unit_length;
pub mod support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side;
pub mod support_99_the_two_lists_are_written_as_vectors_then_as_three_words;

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
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

pub mod layouts;
