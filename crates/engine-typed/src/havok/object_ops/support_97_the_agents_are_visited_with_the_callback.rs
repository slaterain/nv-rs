use engine_core::prelude::*;
const VISIT_ALL_AGENTS: u32 = 0x00da_44d0;
const VISIT_CALLBACK: u32 = 0x00da_40e0;
// Typed from 00da4900
pub fn the_agents_are_visited_with_the_callback(e: &mut Engine, track: u32, input: u32) {
    e.call(VISIT_ALL_AGENTS, &args![track, input, VISIT_CALLBACK]);
}
