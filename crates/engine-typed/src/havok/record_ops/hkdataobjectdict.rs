use super::layouts::{ArrayOfTuplesImplementation, HkDataClassDict, HkDataWorldDict};
use engine_core::prelude::*;
pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
fn world_tracker(e: &Engine, this: Ptr<HkDataWorldDict>) -> u32 {
    e.get(this, HkDataWorldDict::tracker).addr()
}
// Typed from 00dc8a80
pub fn array_of_tuples_implementation_set_array(
    e: &mut Engine,
    this: Ptr<ArrayOfTuplesImplementation>,
    index: i32,
    source: u32,
) {
    let tuple_size = e.get(this, ArrayOfTuplesImplementation::tuple_size);
    e.mem
        .set_i32(this.addr() + 0x1c, tuple_size.wrapping_mul(index));
    let kind = e.vcall(source, 4, &args![]).u32().wrapping_sub(1);
    if kind > 9 {
        return;
    }
    let view = this.addr() + 0xc;
    let mut element = 0i32;
    while element < e.get(this, ArrayOfTuplesImplementation::tuple_size) {
        match kind {
            0 => {
                let value = e.vcall(source, 0x40, &args![element]).u32();
                e.vcall(view, 0x44, &args![element, value]);
            }
            1 => {
                let value = e.vcall(source, 0x48, &args![element]).u64();
                e.vcall(view, 0x4c, &args![element, value]);
            }
            2 => {
                let value = e.vcall(source, 0x30, &args![element]).f64();
                e.vcall(
                    view,
                    0x34,
                    &args![element, crate::native::to_float(value).to_bits()],
                );
            }
            3..=6 => {
                let value = e.vcall(source, 0x20, &args![element]).u32();
                e.vcall(view, 0x24, &args![element, value]);
            }
            7 | 8 => {
                let value = e.vcall(source, 0x50, &args![element]).u32();
                e.vcall(view, 0x54, &args![element, value]);
            }
            _ => {
                let value = e.vcall(source, 0x28, &args![element]).u32();
                e.vcall(view, 0x2c, &args![element, value]);
            }
        }
        element += 1;
    }
}

// Typed from 00dcac20
pub fn hk_data_class_dict_get_declared_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    index: i32,
    out: u32,
) {
    let members = e.get(this, HkDataClassDict::members).addr();
    let record = members.wrapping_add((index as u32).wrapping_mul(0x18));
    let name = e.mem.u32(record);
    e.mem.set_u32(out, name);
    e.mem.set_u32(out + 4, this.addr());
    let handle = e.mem.u32(record + 4);
    let class_name = e.mem.u32(handle + 8);
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    if class_name != 0 {
        let class = e
            .call(
                STRING_MAP_GET_WITH_DEFAULT,
                &args![tracker_address, class_name, 0u32],
            )
            .u32();
        e.mem.set_u32(out + 0xc, class);
    } else {
        e.mem.set_u32(out + 0xc, 0);
    }
    let member_type = e.mem.u32(record + 0x10);
    e.mem.set_u32(out + 8, member_type);
    let extra = e.mem.u32(record + 0x14);
    e.mem.set_u32(out + 0x10, extra);
}

// Typed from 00dcae30
pub fn hk_data_class_dict_get_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassDict>,
    index: i32,
    out: u32,
) {
    let total = e.vcall(this.addr(), 0x24, &args![]).i32();
    let mut owner = this;
    let mut remaining = index
        .wrapping_sub(total)
        .wrapping_add(e.get(owner, HkDataClassDict::member_count));
    while remaining < 0 {
        owner = e.get(owner, HkDataClassDict::parent);
        if owner.is_null() {
            return;
        }
        remaining = remaining.wrapping_add(e.get(owner, HkDataClassDict::member_count));
    }
    let members = e.get(owner, HkDataClassDict::members).addr();
    let record = members.wrapping_add((remaining as u32).wrapping_mul(0x18));
    let name = e.mem.u32(record);
    e.mem.set_u32(out, name);
    e.mem.set_u32(out + 4, this.addr());
    let member_type = e.mem.u32(record + 0x10);
    e.mem.set_u32(out + 8, member_type);
    let handle = e.mem.u32(record + 4);
    let class_name = e.mem.u32(handle + 8);
    let world = e.get(this, HkDataClassDict::world);
    let tracker_address = world_tracker(e, world);
    if class_name != 0 {
        let class = e
            .call(
                STRING_MAP_GET_WITH_DEFAULT,
                &args![tracker_address, class_name, 0u32],
            )
            .u32();
        e.mem.set_u32(out + 0xc, class);
    } else {
        e.mem.set_u32(out + 0xc, 0);
    }
    let extra = e.mem.u32(record + 0x14);
    e.mem.set_u32(out + 0x10, extra);
}
