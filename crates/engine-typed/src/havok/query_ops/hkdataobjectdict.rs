use super::layouts::HkDataObjectDict;
use engine_core::prelude::*;
fn object_dict_value_slot(e: &Engine, this: Ptr<HkDataObjectDict>, access: u32) -> u32 {
    let index = e.mem.u32(access + 4);
    let records = e.get(this, HkDataObjectDict::members).addr();
    (index << 4).wrapping_add(records) + 8
}
// Typed from 00dc99c0
pub fn hk_data_object_dict_assign_ov7(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    value: u64,
) {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_9710, &args![this, access.addr(), name, 0])
            .u32();
        let info = e.mem.u32(access.addr());
        let member_type = e.mem.i32(info + 0x10);
        let slot = object_dict_value_slot(e, this, access.addr());
        if member_type > 0 {
            if member_type <= 2 {
                e.mem.set_u32(
                    slot,
                    u32::from_le_bytes((value).to_le_bytes()[..4].try_into().unwrap()),
                );
                e.mem.set_u32(slot + 4, (value >> 32) as u32);
            } else if member_type == 3 {
                e.mem.set_u32(slot, (value as i64 as f32).to_bits());
            }
        }
    });
}
