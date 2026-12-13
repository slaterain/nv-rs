use engine_core::prelude::*;
const FREE_LIBRARY: u32 = 0x00fd_f0a8;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
// Typed from 00da2930
pub fn the_tracer_cleans_up_the_library_and_restores_the_base_vtable(e: &mut Engine, this: u32) {
    let state = e.mem.u32(this + 8);
    e.mem.set_u32(this, 0x010d_4de4);
    if e.mem.u32(state) != 0 {
        let process = e.call(GET_CURRENT_PROCESS, &args![]).u32();
        let cleanup = e.mem.u32(state + 0x2c);
        e.call(cleanup, &args![process]);
        let module = e.mem.u32(state);
        for slot in 2..=11u32 {
            e.mem.set_u32(state + 4 * slot, 0);
        }
        e.call(FREE_LIBRARY, &args![module]);
        e.mem.set_u32(state, 0);
    }
    e.mem.set_u32(this, 0x0102_e388);
}
