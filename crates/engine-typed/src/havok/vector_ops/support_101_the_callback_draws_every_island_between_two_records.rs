use engine_core::prelude::*;
const DRAW_ALL_CONTACT_POINTS: u32 = 0x00de_2da0;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_POST_SIMULATION: u32 = 0x010d_164c;
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00de2fa0
pub fn the_callback_draws_every_island_between_two_records(e: &mut Engine, this: Ptr, arg_1: u32) {
    profile_record(e, LABEL_POST_SIMULATION);
    let viewer = this.addr().wrapping_sub(0x28);
    let islands = e.vcall(viewer, 0xc, &args![arg_1]).u32();
    let mut index: i32 = 0;
    while index < e.mem.i32(islands.wrapping_add(4)) {
        let data = e.mem.u32(islands);
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        e.call(DRAW_ALL_CONTACT_POINTS, &args![viewer, island]);
        index = index.wrapping_add(1);
    }
    profile_record(e, LABEL_END);
}
