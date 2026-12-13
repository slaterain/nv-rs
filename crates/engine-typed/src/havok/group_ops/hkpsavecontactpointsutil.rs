use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dcd6a0
pub fn hkp_save_contact_points_util_destroy_old_entry(
    e: &mut Engine,
    wanted_kind: u32,
    context: Ptr,
    first: u32,
    second: u32,
    entry: Ptr,
) -> u32 {
    let entry = entry.addr();
    let payload = match e.mem.u8(entry) {
        2 => entry.wrapping_add(0x20),
        4 => entry.wrapping_add(0x30),
        _ => return 1,
    };
    let base = e.mem.u32(context.addr());
    let agent_record = base.wrapping_add(u32::from(e.mem.u8(entry + 1)) * 0x50);
    let agent_process = e.mem.u32(agent_record.wrapping_add(0x16dc));
    let agent = typed_call!(
        FAMILY,
        0x00dc_d4d0,
        crate::havok::scalar::hkp_save_contact_points_util_get_serialized_agent_type(
            e,
            agent_process
        )
    );
    if agent == wanted_kind && wanted_kind != 0 {
        let callback = e.mem.u32(agent_record.wrapping_add(0x16b4));
        e.call(callback, &args![entry, payload, first, second, base]);
        return 0;
    }
    1
}
