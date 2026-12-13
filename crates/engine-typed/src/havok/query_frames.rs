//! Frame-local MOPP query machines.
use crate::havok::{self, FAMILY};
use engine_core::{prelude::*, typed_call};
// Typed from 00e5cf00
pub fn intersects_obb(
    e: &mut Engine,
    tree: Ptr,
    shape: Ptr,
    transform: Ptr,
    tolerance: Ptr,
) -> bool {
    e.with_stack(768, |e,frame| {
let machine=Ptr::new(((frame.addr()+508) & !15)-80);
let answer=typed_call!(FAMILY,0x00e6_47e0,havok::scene_ops::hkpmoppearlyexitobbvirtualmachine::the_obb_query_answers_its_result_pointer(e,machine,Ptr::new(machine.addr()-1),tree,shape,transform,tolerance));
e.mem.u8(answer.addr())!=0
})
}
// Typed from 00e5cf40
pub fn collect_bounds(e: &mut Engine, tree: u32, bounds: u32, hits: u32) {
    e.with_stack(768, |e,frame| {
let machine=Ptr::new(((frame.addr()+508) & !15)-32);
typed_call!(FAMILY,0x00e6_4f00,havok::numeric_ops::support_115_axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled::axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(e,machine,tree,bounds,hits));
})
}
// Typed from 00e5cf70
pub fn collect_mesh(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: u32) {
    e.with_stack(1024, |e,frame| {
let machine=Ptr::new(((frame.addr()+764) & !15)-208);
typed_call!(FAMILY,0x00e6_5e70,havok::scalar::clear_mesh_storage(e,machine));
typed_call!(FAMILY,0x00e6_5d90,havok::sdk::support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query::the_setup_makes_the_scale_and_the_bounds_and_runs_the_query(e,machine,tree,bounds,hits));
typed_call!(FAMILY,0x00e6_5ea0,havok::sdk::support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query::release_frees_an_owned_array_only(e,machine));
})
}
// Typed from 00e5cfb0
pub fn collect_property(e: &mut Engine, object: Ptr, word: u32) {
    e.with_stack(768, |e,frame| {
let record=frame.addr()+0x1e8; let tree=Ptr::new(e.mem.u32(object.addr()+32));e.mem.set_u32(record+8,word);e.mem.set_u32(record,0);e.mem.set_u32(record+4,0);let machine=Ptr::new(record+8);
typed_call!(FAMILY,0x00e6_5ee0,havok::listener_ops::support_115_a_property_makes_the_local_record_current::a_property_makes_the_local_record_current(e,machine,Ptr::new(record),tree));
})
}
// Typed from 00e5cfe0
pub fn query_obb(e: &mut Engine, tree: Ptr, shape: Ptr, transform: Ptr, distance: f32, hits: Ptr) {
    e.with_stack(768, |e, frame| {
        let machine = Ptr::new(((frame.addr() + 508) & !15) - 64);
        typed_call!(
            FAMILY,
            0x00dd_1bf0,
            havok::link_ops::hkpmoppobbvirtualmachine::hkp_mopp_obb_virtual_machine_query_obb(
                e,
                machine,
                tree,
                shape,
                transform,
                havok::quiet(distance),
                hits
            )
        );
    })
}
// Typed from 00e5d010
pub fn query_aabb(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: Ptr) {
    e.with_stack(768, |e, frame| {
        let machine = Ptr::new(((frame.addr() + 508) & !15) - 64);
        typed_call!(
            FAMILY,
            0x00dd_1da0,
            havok::mopp::obb_query_aabb(e, machine, tree, bounds, hits)
        );
    })
}
// Typed from 00e5d040
pub fn modify_aabb(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: Ptr) {
    e.with_stack(768, |e,frame| {
let machine=Ptr::new(((frame.addr()+508) & !15)-80);
typed_call!(FAMILY,0x00e6_7230,havok::scene_ops::hkpmoppmodifyvirtualmachine::hkp_mopp_modify_virtual_machine_query_aabb(e,machine,tree,bounds,hits));
})
}
