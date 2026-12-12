use engine_core::prelude::*;
const SNAPSHOT_PROCESS_ID_CLEAR: u32 = 0x0126_8fc4;
const SNAPSHOT_PROCESS_ID_SET: u32 = 0x0126_8fc0;
// Typed from 00d63210
pub fn answers_the_id_chosen_by_the_flag_byte(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(0x20)) != 0 {
        e.global(SNAPSHOT_PROCESS_ID_SET)
    } else {
        e.global(SNAPSHOT_PROCESS_ID_CLEAR)
    }
}
