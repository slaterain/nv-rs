use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_object_with_flag(
    e: &mut Engine,
    name: u32,
    object: u32,
    class: u32,
    collector: u32,
    flag: u32,
) {
    if object == 0 {
        return;
    }

    let has_vtable = e.with_stack(0x1c, |e, frame| {
        let frame = frame.addr();
        for (slot, word) in [name, object, class, collector].into_iter().enumerate() {
            e.mem.set_u32(
                frame + 0xc + u32::try_from(slot).expect("index fits in a game word") * 4,
                word,
            );
        }
        let at = typed_call!(
            FAMILY,
            0x00d4_70f0,
            crate::havok::reflection::hk_class_has_vtable(
                e,
                Ptr::new(class),
                Ptr::new(frame + 0x10)
            )
        );
        e.mem.u8(at) != 0
    });
    if has_vtable {
        e.vcall(
            collector,
            SLOT_OBJECT_WITH_VTABLE,
            &args![name, object, flag],
        );
    } else {
        e.vcall(
            collector,
            SLOT_OBJECT_WITH_CLASS,
            &args![class, name, object, flag],
        );
    }
}
const SLOT_OBJECT_WITH_CLASS: u32 = 0x10;
const SLOT_OBJECT_WITH_VTABLE: u32 = 0xc;
const MEMBER_CSTRING: u8 = 0x1d;
const MEMBER_STRING_PTR: u8 = 0x21;
const NAME_MEMBER: u32 = 0x0109_4398;
const UNNAMED: u32 = 0x010c_c458;
const MEMBER_STRUCT: u8 = 0x19;
const MEMBER_POINTER: u8 = 0x14;
fn add_member_contents(
    e: &mut Engine,
    frame: u32,
    object: u32,
    class: u32,
    collector: u32,
    index: i32,
) {
    let member = typed_call!(
        FAMILY,
        0x00d4_6f80,
        crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), index)
    );
    if (e.mem.u16(member + 0x10) >> 9) & 1 != 0 {
        return;
    }
    let member_type = e.mem.u8(member + 0xc);
    match member_type {
        MEMBER_STRUCT => {
            let name = e.mem.u32(member);
            let offset = u32::from(e.mem.u16(member + 0x12));
            let address = offset.wrapping_add(object);
            let struct_class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
            );
            typed_call!(FAMILY,0x00cf_60d0, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_object_contents(e, name, address, struct_class, collector));
        }
        MEMBER_POINTER => {
            if e.mem.u8(member + 0xd) != MEMBER_STRUCT {
                return;
            }
            let name = e.mem.u32(member);
            let offset = u32::from(e.mem.u16(member + 0x12));
            let pointer = e.mem.u32(offset.wrapping_add(object));
            let struct_class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
            );
            typed_call!(FAMILY,0x00cf_6030, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_object(e, name, pointer, struct_class, collector));
        }
        MEMBER_VARIANT => {
            let offset = u32::from(e.mem.u16(member + 0x12));
            let address = offset.wrapping_add(object);
            let pointer = e.mem.u32(address);
            if pointer == 0 {
                return;
            }
            let class_word = e.mem.u32(address + 4);
            if class_word == 0 {
                return;
            }
            let name = e.mem.u32(member);
            typed_call!(FAMILY,0x00cf_6030, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_object(e, name, pointer, class_word, collector));
        }
        MEMBER_CSTRING => {
            let accessor = frame + 0x24;
            typed_call!(
                FAMILY,
                0x00d8_7180,
                crate::havok::member_access::construct(
                    e,
                    Ptr::new(accessor),
                    object,
                    Ptr::new(member)
                )
            );
            let size = typed_call!(
                FAMILY,
                0x00d8_6940,
                crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                    e,
                    Ptr::new(member)
                )
            );
            if size <= 1 {
                let slot = typed_call!(
                    FAMILY,
                    0x00d8_7220,
                    crate::havok::member_access::as_cstring(e, Ptr::new(accessor), 0u32 as i32)
                );
                let string = e.mem.u32(slot);
                typed_call!(FAMILY,0x00cf_5fe0, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_cstring(e, member, string, collector));
            } else {
                for index in 0..size {
                    let slot = typed_call!(
                        FAMILY,
                        0x00d8_7220,
                        crate::havok::member_access::as_cstring(e, Ptr::new(accessor), index)
                    );
                    let string = e.mem.u32(slot);
                    typed_call!(FAMILY,0x00cf_5fe0, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_cstring(e, member, string, collector));
                }
            }
        }
        MEMBER_STRING_PTR => {
            let accessor = frame + 0x2c;
            typed_call!(
                FAMILY,
                0x00d8_7180,
                crate::havok::member_access::construct(
                    e,
                    Ptr::new(accessor),
                    object,
                    Ptr::new(member)
                )
            );
            let size = typed_call!(
                FAMILY,
                0x00d8_6940,
                crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                    e,
                    Ptr::new(member)
                )
            );
            if size <= 1 {
                let name = e.mem.u32(member);
                let slot = typed_call!(
                    FAMILY,
                    0x00d8_7230,
                    crate::havok::member_access::as_string_ptr(e, Ptr::new(accessor), 0u32 as i32)
                );
                typed_call!(FAMILY,0x00d0_7030, crate::havok::service_ops::hkstatisticscollector::hk_statistics_collector_add_string_ptr(e, Ptr::new(collector), name, slot));
            } else {
                for index in 0..size {
                    let name = e.mem.u32(member);
                    let slot = typed_call!(
                        FAMILY,
                        0x00d8_7230,
                        crate::havok::member_access::as_string_ptr(e, Ptr::new(accessor), index)
                    );
                    typed_call!(FAMILY,0x00d0_7030, crate::havok::service_ops::hkstatisticscollector::hk_statistics_collector_add_string_ptr(e, Ptr::new(collector), name, slot));
                }
            }
        }
        MEMBER_ARRAY => {
            let array = object.wrapping_add(u32::from(e.mem.u16(member + 0x12)));
            let flags = e.mem.u32(array + 8);
            if (flags as i32) < 0 && e.mem.u8(collector + 0x10) == 0 {
                return;
            }
            let size = e.mem.u32(array + 4);
            let capacity = flags & 0x3fff_ffff;
            let element_size = typed_call!(FAMILY,0x00cf_61c0, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_get_array_element_size(e, member));
            if element_size < 0 {
                return;
            }
            let pointer_array = e.mem.u8(member + 0xd) == MEMBER_POINTER;
            let mut name = e.mem.u32(member);
            if pointer_array {
                e.vcall(collector, SLOT_BEGIN_GROUP, &args![name]);
                name = ARRAY_GROUP_NAME;
            }
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_6080, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_array_data(e, name, data, size as i32, capacity as i32, element_size, collector));
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_6460, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_array_contents(e, member, data, size as i32, collector));
            if pointer_array {
                e.vcall(collector, SLOT_END_GROUP, &args![]);
            }
        }
        MEMBER_SIMPLE_ARRAY => {
            let accessor = frame + 0x3c;
            typed_call!(
                FAMILY,
                0x00d8_7180,
                crate::havok::member_access::construct(
                    e,
                    Ptr::new(accessor),
                    object,
                    Ptr::new(member)
                )
            );
            let slot = typed_call!(
                FAMILY,
                0x00d8_7340,
                crate::havok::member_access::as_simple_array(e, Ptr::new(accessor), 0u32 as i32)
            );
            let data = e.mem.u32(slot);
            let size = e.mem.i32(slot + 4);
            let element_size = typed_call!(FAMILY,0x00cf_61c0, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_get_array_element_size(e, member));
            if element_size < 0 {
                return;
            }
            let name = e.mem.u32(member);
            e.vcall(collector, SLOT_BEGIN_GROUP, &args![name]);
            let name = e.mem.u32(member);
            typed_call!(FAMILY,0x00cf_6080, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_array_data(e, name, data, size, size, element_size, collector));
            typed_call!(FAMILY,0x00cf_6460, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_array_contents(e, member, data, size, collector));
            e.vcall(collector, SLOT_END_GROUP, &args![]);
        }
        MEMBER_HOMOGENEOUS_ARRAY => {
            let accessor = frame + 0x44;
            typed_call!(
                FAMILY,
                0x00d8_7180,
                crate::havok::member_access::construct(
                    e,
                    Ptr::new(accessor),
                    object,
                    Ptr::new(member)
                )
            );
            let slot = typed_call!(
                FAMILY,
                0x00d8_7350,
                crate::havok::member_access::as_homogeneous_array(
                    e,
                    Ptr::new(accessor),
                    0u32 as i32
                )
            );
            let size = e.mem.i32(slot + 8);
            let class = e.mem.u32(slot);
            let data = e.mem.u32(slot + 4);
            if size <= 0 || class == 0 || data == 0 {
                return;
            }
            let name = e.mem.u32(member);
            e.vcall(collector, SLOT_BEGIN_GROUP, &args![name]);
            let name = e.mem.u32(member);
            let element_size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
            );
            typed_call!(FAMILY,0x00cf_6080, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_array_data(e, name, data, size, size, element_size, collector));
            let name = e.mem.u32(member);
            typed_call!(FAMILY,0x00cf_63c0, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_homogeneous_array_contents(e, name, class, data, size, collector));
            e.vcall(collector, SLOT_END_GROUP, &args![]);
        }
        _ => {}
    }
}
const ARRAY_GROUP_NAME: u32 = 0x010c_c460;
const MEMBER_ARRAY: u8 = 0x16;
const MEMBER_HOMOGENEOUS_ARRAY: u8 = 0x1b;
const MEMBER_SIMPLE_ARRAY: u8 = 0x1a;
const MEMBER_VARIANT: u8 = 0x1c;
const SLOT_BEGIN_GROUP: u32 = 0x18;
const SLOT_END_GROUP: u32 = 0x1c;
// Typed from 00cf6030
pub fn hk_statistics_collector_util_add_object(
    e: &mut Engine,
    name: u32,
    object: u32,
    class: u32,
    collector: u32,
) {
    add_object_with_flag(e, name, object, class, collector, 0);
}

// Typed from 00cf60d0
pub fn hk_statistics_collector_util_add_object_contents(
    e: &mut Engine,
    name: u32,
    object: u32,
    class: u32,
    collector: u32,
) {
    add_object_with_flag(e, name, object, class, collector, 1);
}

// Typed from 00cf6210
pub fn find_object_name(e: &mut Engine, class: u32, object: u32) -> u32 {
    let count = typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
    );
    let mut index: i32 = 0;
    if count > 0 {
        loop {
            let member = typed_call!(
                FAMILY,
                0x00d4_6f80,
                crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), index)
            );
            let member_name = e.mem.u32(member);
            if typed_call!(
                FAMILY,
                0x00cb_0fa0,
                crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                    e,
                    Ptr::new(member_name),
                    Ptr::new(NAME_MEMBER)
                )
            ) as u32
                == 0
            {
                // The exe's frame (`SUB ESP,0x8`, three pushes): 0x14 bytes, the accessor at
                // +0xc (00cf6249).
                let found = e.with_stack(0x14, |e, frame| {
                    let accessor = frame.addr() + 0xc;
                    typed_call!(
                        FAMILY,
                        0x00d8_7180,
                        crate::havok::member_access::construct(
                            e,
                            Ptr::new(accessor),
                            object,
                            Ptr::new(member)
                        )
                    );
                    let member_type = e.mem.u8(member + 0xc);
                    if member_type == MEMBER_CSTRING {
                        let slot = typed_call!(
                            FAMILY,
                            0x00d8_7220,
                            crate::havok::member_access::as_cstring(
                                e,
                                Ptr::new(accessor),
                                0u32 as i32
                            )
                        );
                        return Some(e.mem.u32(slot));
                    }
                    if member_type == MEMBER_STRING_PTR {
                        let slot = typed_call!(
                            FAMILY,
                            0x00d8_7230,
                            crate::havok::member_access::as_string_ptr(
                                e,
                                Ptr::new(accessor),
                                0u32 as i32
                            )
                        );
                        return Some(e.mem.u32(slot) & 0xffff_fffe);
                    }
                    None
                });
                if let Some(name) = found {
                    return if name != 0 { name } else { UNNAMED };
                }
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    0
}

// Typed from 00cf62b0
pub fn simplicity_of_members_classes_and_their_ancestors(
    e: &mut Engine,
    out: u32,
    member: u32,
) -> u32 {
    if (e.mem.u16(member + 0x10) >> 9) & 1 != 0 {
        e.mem.set_u8(out, 1);
        return out;
    }
    let member_type = e.mem.u8(member + 0xc);
    match member_type {
        1..=0x12 | 0x15 | 0x18 | 0x1e | 0x1f | 0x20 => e.mem.set_u8(out, 1),
        MEMBER_STRUCT => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
            );
            typed_call!(FAMILY,0x00cf_6380, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_is_class_simple(e, out, class));
        }
        _ => e.mem.set_u8(out, 0),
    }
    out
}

// Typed from 00cf6330
pub fn simplicity_of_members_classes_and_their_ancestors_ov2(
    e: &mut Engine,
    out: u32,
    class: u32,
) -> u32 {
    let count = typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
    );
    let mut index: i32 = 0;
    // The exe's frame (`PUSH ECX`, three pushes): 0x10 bytes, the member result byte at +0xf
    // (`LEA EAX,[ESP+0x13]` after a push, 00cf6350).
    let simple = e.with_stack(0x10, |e, frame| {
        let scratch = frame.addr() + 0xf;
        if count > 0 {
            loop {
                let member = typed_call!(FAMILY,0x00d4_6f80, crate::havok::reflection::hk_class_get_declared_member(e, Ptr::new(class), index));
                let at = typed_call!(FAMILY,0x00cf_62b0, crate::havok::link_ops::hkstatisticscollectorutil::simplicity_of_members_classes_and_their_ancestors(e, scratch, member));
                if e.mem.u8(at) == 0 {
                    return false;
                }
                index += 1;
                if index >= count {
                    break;
                }
            }
        }
        true
    });
    e.mem.set_u8(out, u8::from(simple));
    out
}

// Typed from 00cf6380
pub fn hk_statistics_collector_util_is_class_simple(e: &mut Engine, out: u32, class: u32) -> u32 {
    let mut class = class;
    // The exe's frame (one push) taken with the arguments: the result goes to the `class`
    // argument's own slot (`LEA EAX,[ESP+0xc]`, 00cf6385), +0xc past the push and the return
    // address.
    let simple = e.with_stack(0x10, |e, frame| {
        let frame = frame.addr();
        let scratch = frame + 0xc;
        e.mem.set_u32(frame + 8, out);
        e.mem.set_u32(scratch, class);
        loop {
            let at = typed_call!(FAMILY,0x00cf_6330, crate::havok::link_ops::hkstatisticscollectorutil::simplicity_of_members_classes_and_their_ancestors_ov2(e, scratch, class));
            if e.mem.u8(at) == 0 {
                return false;
            }
            class = typed_call!(FAMILY,0x00d4_6d50, crate::havok::fields::hk_class_get_parent(e, Ptr::new(class)));
            if class == 0 {
                return true;
            }
        }
    });
    e.mem.set_u8(out, u8::from(simple));
    out
}

// Typed from 00cf63c0
pub fn hk_statistics_collector_util_add_homogeneous_array_contents(
    e: &mut Engine,
    name: u32,
    class: u32,
    data: u32,
    count: i32,
    collector: u32,
) {
    if count == 0 {
        return;
    }
    // The exe's frame (four pushes at most) taken with the arguments: both results go to the
    // `count` argument's own slot (`LEA EAX,[ESP+0x18]` after two pushes, 00cf63d2; `LEA ECX,
    // [ESP+0x20]` after four, 00cf63f2), +0x20 past the pushes and the return address.
    let frame_result = e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let result = frame + 0x20;
        for (slot, word) in [name, class, data, count as u32, collector]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(frame + 0x14 + u32::try_from(slot).expect("index fits in a game word") * 4, word);
        }
        let at = typed_call!(FAMILY,0x00cf_6380, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_is_class_simple(e, result, class));
        if e.mem.u8(at) != 0 {
            return None;
        }
        let element_size = typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))) as u32;
        let at = typed_call!(FAMILY,0x00d4_70f0, crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), Ptr::new(result)));
        Some((element_size, e.mem.u8(at) != 0))
    });
    let Some((element_size, has_vtable)) = frame_result else {
        return;
    };
    let mut element = data;
    let slot = if has_vtable {
        SLOT_OBJECT_WITH_VTABLE
    } else {
        SLOT_OBJECT_WITH_CLASS
    };
    let mut remaining = count;
    while remaining > 0 {
        if has_vtable {
            e.vcall(collector, slot, &args![name, element, 1u32]);
        } else {
            e.vcall(collector, slot, &args![class, name, element, 1u32]);
        }
        element = element.wrapping_add(element_size);
        remaining -= 1;
    }
}

// Typed from 00cf6460
pub fn hk_statistics_collector_util_add_array_contents(
    e: &mut Engine,
    member: u32,
    data: u32,
    count: i32,
    collector: u32,
) {
    if count <= 0 {
        return;
    }
    let item_type = e.mem.u8(member + 0xd);
    match item_type {
        MEMBER_POINTER => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
            );
            if class == 0 {
                return;
            }
            for index in 0..count as u32 {
                let object = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
                let mut name = typed_call!(
                    FAMILY,
                    0x00cf_6210,
                    crate::havok::link_ops::hkstatisticscollectorutil::find_object_name(
                        e, class, object
                    )
                );
                if name == 0 {
                    name = e.mem.u32(member);
                }
                let object = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
                typed_call!(FAMILY,0x00cf_6030, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_object(e, name, object, class, collector));
            }
        }
        MEMBER_STRUCT => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
            );
            if class != 0 {
                let name = e.mem.u32(member);
                typed_call!(FAMILY,0x00cf_63c0, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_homogeneous_array_contents(e, name, class, data, count, collector));
            }
        }
        MEMBER_CSTRING => {
            for index in 0..count as u32 {
                let string = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
                typed_call!(FAMILY,0x00cf_5fe0, crate::havok::dispatch_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_cstring(e, member, string, collector));
            }
        }
        MEMBER_STRING_PTR => {
            let mut string_ptr = data;
            for _ in 0..count {
                let name = e.mem.u32(member);
                typed_call!(FAMILY,0x00d0_7030, crate::havok::service_ops::hkstatisticscollector::hk_statistics_collector_add_string_ptr(e, Ptr::new(collector), name, string_ptr));
                string_ptr = string_ptr.wrapping_add(4);
            }
        }
        _ => {}
    }
}

// Typed from 00cf6580
pub fn hk_statistics_collector_util_add_class_contents(
    e: &mut Engine,
    object: u32,
    class: u32,
    collector: u32,
) {
    if object == 0 {
        return;
    }
    let count = typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
    );
    if count <= 0 {
        return;
    }
    // The exe's frame (`AND ESP,0xfffffff8`, `SUB ESP,0x4c`, three pushes): 0x58 bytes from an
    // 8-byte boundary; each member type's accessor has its own place: a C string's at +0x24
    // (00cf65ed), an `hkStringPtr`'s at +0x2c (00cf6655), a simple array's at +0x3c (00cf675f)
    // and a homogeneous array's at +0x44 (00cf67d2).
    e.with_stack(0x58 + 8, |e, raw| {
        let frame = (raw.addr() + 7) & !7;
        let mut index: i32 = 0;
        loop {
            add_member_contents(e, frame, object, class, collector, index);
            index += 1;
            if index >= count {
                break;
            }
        }
    });
}

// Typed from 00cf6920
pub fn hk_statistics_collector_util_add_class_contents_all(
    e: &mut Engine,
    object: u32,
    class: u32,
    collector: u32,
) {
    if object == 0 {
        return;
    }
    let mut class = class;
    loop {
        typed_call!(FAMILY,0x00cf_6580, crate::havok::link_ops::hkstatisticscollectorutil::hk_statistics_collector_util_add_class_contents(e, object, class, collector));
        class = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(class))
        );
        if class == 0 {
            break;
        }
    }
}
