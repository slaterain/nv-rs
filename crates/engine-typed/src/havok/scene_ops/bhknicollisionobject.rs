use engine_core::prelude::*;
const SET_SCENE_GRAPH_OBJECT: u32 = 0x00a8_10b0;
// Typed from 00c6b5e0
pub fn bhk_ni_collision_object_set_scene_graph_object(e: &mut Engine, this: Ptr, arg: Ptr) {
    e.call(SET_SCENE_GRAPH_OBJECT, &args![this, arg]);
}
