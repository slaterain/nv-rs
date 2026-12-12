use super::layouts::{HkDataObjectDict, HkDataWorldDict};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
pub const STRING_DUP: u32 = 0x00cb_1410;
fn object_dict_value_slot(e: &Engine, this: Ptr<HkDataObjectDict>, access: u32) -> u32 {
    let index = e.mem.u32(access + 4);
    let records = e.get(this, HkDataObjectDict::members).addr();
    (index << 4).wrapping_add(records) + 8
}
fn class_member_record(e: &mut Engine, class: u32, index: i32) -> u32 {
    let total = e.vcall(class, 0x24, &args![]).i32();
    let mut remaining = index
        .wrapping_sub(total)
        .wrapping_add(e.mem.i32(class + 0x2c));
    let mut owner = class;
    loop {
        if remaining >= 0 {
            let members = e.mem.u32(owner + 0x28);
            return members.wrapping_add((remaining as u32).wrapping_mul(0x18));
        }
        owner = e.mem.u32(owner + 0x18);
        if owner == 0 {
            return e.mem.u32(class + 0x28).wrapping_sub(0x18);
        }
        remaining = remaining.wrapping_add(e.mem.i32(owner + 0x2c));
    }
}
// Typed from 00dc8210
pub fn hk_data_world_dict_new_array(
    e: &mut Engine,
    _this: Ptr<HkDataWorldDict>,
    object_handle: u32,
    description: u32,
) -> u32 {
    let flags = e.mem.u32(description + 8);
    let (size, tuple_size, flags) = if flags & 0x10 != 0 {
        (0, e.mem.u32(description + 0x10), flags & 0xffff_ffef)
    } else {
        (e.mem.u32(description + 0x10), 0, flags & 0xffff_ffdf)
    };
    let class = e.mem.u32(description + 0xc);
    let array = e.call(0x00dc_7de0, &args![flags, class, tuple_size]).u32();
    e.vcall(array, 0x10, &args![size]);
    let implementation = e.mem.u32(object_handle);
    let member_index = e.mem.u32(description);
    e.vcall(implementation, 0x54, &args![member_index, array]);
    array
}

// Typed from 00dc90f0
pub fn hk_data_object_dict_remove_member(e: &mut Engine, this: Ptr<HkDataObjectDict>, name: u32) {
    let count = e.get(this, HkDataObjectDict::member_count);
    if count <= 0 {
        return;
    }
    let records = e.get(this, HkDataObjectDict::members).addr();
    let mut index = 0i32;
    let mut record = records;
    while e.mem.u32(record) != name {
        index += 1;
        record = record.wrapping_add(0x10);
        if index >= count {
            return;
        }
    }
    let class = e.get(this, HkDataObjectDict::class);
    let offset = (index as u32).wrapping_mul(0x10);
    let record_name = e.mem.u32(offset.wrapping_add(records));
    let info = typed_call!(
        FAMILY,
        0x00dc_8e50,
        crate::havok::hkdataobjectdict_l::hk_data_class_dict_get_member_info_by_name(
            e,
            class.cast(),
            record_name
        )
    );
    if info != 0 {
        let member_type = e.mem.u32(info + 0x10);
        e.call(
            0x00dc_88c0,
            &args![member_type, offset.wrapping_add(records) + 8, 1],
        );
    }
    let remaining = e.get(this, HkDataObjectDict::member_count).wrapping_sub(1);
    e.set(this, HkDataObjectDict::member_count, remaining);
    if remaining != index {
        let data = e.get(this, HkDataObjectDict::members).addr();
        let destination = data.wrapping_add(offset);
        let source = (remaining as u32).wrapping_mul(0x10).wrapping_add(data);
        for half in 0..2 {
            let low = e.mem.u32(source + 8 * half);
            let high = e.mem.u32(source + 8 * half + 4);
            e.mem.set_u32(destination + 8 * half, low);
            e.mem.set_u32(destination + 8 * half + 4, high);
        }
    }
}

// Typed from 00dc9880
pub fn hk_data_object_dict_assign_ov3(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    name: u32,
    text: u32,
) {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_9710, &args![this, access.addr(), name, 10])
            .u32();
        let copy = if text == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00cb_1410,
                crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, text)
            )
        };
        let slot = object_dict_value_slot(e, this, access.addr());
        e.mem.set_u32(slot, copy);
    });
}

// Typed from 00dcabb0
pub fn hk_data_class_dict_construct(
    e: &mut Engine,
    this: u32,
    world: u32,
    name: u32,
    version: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this, 0x010d_73c8);
    e.mem.set_u32(this + 0xc, world);
    let tracker_address = e.mem.u32(world + 8);
    e.call(0x00dc_8d70, &args![tracker_address, this + 0x10, name])
        .u32();
    e.mem.set_u32(this + 0x14, version);
    e.mem.set_u32(this + 0x18, 0);
    for array in [0x1cu32, 0x28, 0x34] {
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 4, 0);
        e.mem.set_u32(this + array + 8, 0x8000_0000);
    }
    this
}

// Typed from 00dcb550
pub fn struct_array_implementation_add_member(e: &mut Engine, this: u32, name: u32) -> i32 {
    let class = e.mem.u32(this + 0x18);
    let member_index = e.vcall(class, 0x2c, &args![name]).i32();
    let class = e.mem.u32(this + 0x18);
    let record = class_member_record(e, class, member_index);
    let added = e.call(0x00dc_9c20, &args![this, record]).i32();
    if added != -1 {
        let records = e.mem.u32(this + 0xc);
        let new_array = e
            .mem
            .u32(records.wrapping_add((added as u32).wrapping_mul(8)) + 4);
        let size = e.vcall(this, 0x14, &args![]).u32();
        e.vcall(new_array, 0x10, &args![size]);
    }
    added
}
