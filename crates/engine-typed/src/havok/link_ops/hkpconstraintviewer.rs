use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_POST_SIMULATION: u32 = 0x010d_2168;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d69730
pub fn post_simulation_callback(e: &mut Engine, this: Ptr, world: Ptr) {
    profile_record(e, LABEL_POST_SIMULATION);
    let listener = this.addr();
    let viewer = listener.wrapping_sub(0x28);
    let world = world.addr();
    for (list_field, count_field) in [(0x28, 0x2c), (0x34, 0x38)] {
        if (e.mem.u32(world + count_field) as i32) > 0 {
            let mut island_index = 0u32;
            loop {
                let islands = e.mem.u32(world + list_field);
                let mut island = e
                    .mem
                    .u32(islands.wrapping_add(island_index.wrapping_mul(4)));
                let mut entity_index = 0u32;
                if (e.mem.u32(island + 0x4c) as i32) > 0 {
                    loop {
                        let entities = e.mem.u32(island + 0x48);
                        let entity = e
                            .mem
                            .u32(entities.wrapping_add(entity_index.wrapping_mul(4)));
                        if e.mem.u16(entity + 0xb0) != 0 {
                            let mut record = 0u32;
                            loop {
                                let display = e.mem.u32(listener.wrapping_sub(0x10));
                                let records = e.mem.u32(entity + 0xac);
                                let constraint =
                                    e.mem.u32(records.wrapping_add(record.wrapping_mul(0x30)));
                                typed_call!(
                                    FAMILY,
                                    0x00d6_9260,
                                    crate::havok::service_ops::hkpconstraintviewer::draw(
                                        e,
                                        Ptr::new(viewer),
                                        Ptr::new(constraint),
                                        Ptr::new(entity),
                                        display
                                    )
                                );
                                record += 1;
                                if (record as i32) >= i32::from(e.mem.u16(entity + 0xb0)) {
                                    break;
                                }
                            }
                        }
                        let islands = e.mem.u32(world + list_field);
                        island = e
                            .mem
                            .u32(islands.wrapping_add(island_index.wrapping_mul(4)));
                        entity_index += 1;
                        if (entity_index as i32) >= (e.mem.u32(island + 0x4c) as i32) {
                            break;
                        }
                    }
                }
                island_index += 1;
                if (island_index as i32) >= (e.mem.u32(world + count_field) as i32) {
                    break;
                }
            }
        }
    }
    profile_record(e, LABEL_END);
}
