use super::layouts::{HkDataArrayNative, HkDataClassNative, HkDataObjectNative, HkDataWorldNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_CONSTRUCT: u32 = 0x00d8_7790;
const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
const WORLD_VTABLE: u32 = 0x010d_6518;
fn add_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
}
fn remove_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const CLASS_VTABLE: u32 = 0x010d_62fc;
const MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const MAP_INSERT: u32 = 0x00d8_74d0;
fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}
fn init_ref_counted(e: &mut Engine, object: u32, size: u16, vtable: u32) {
    e.mem.set_u16(object + 6, 0);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u16(object + 4, size);
    e.mem.set_u32(object, vtable);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const OBJECT_VTABLE: u32 = 0x010d_6334;
const TEXT_CANNOT_SET_CONTENTS: u32 = 0x010d_6544;
const TEXT_CLASS_OPEN: u32 = 0x010d_64d0;
const TEXT_NOT_REGISTERED_IGNORE: u32 = 0x010d_656c;
fn class_has_vtable(e: &mut Engine, class: u32) -> bool {
    e.with_stack(4, |e, flag| {
        let flag = typed_call!(
            FAMILY,
            0x00d4_70f0,
            crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), flag)
        );
        e.mem.u8(flag) != 0
    })
}
fn open_message_stream(e: &mut Engine) -> MessageStream {
    let stream = e.mem.alloc(0x10);
    let buffer = e.mem.alloc(0x200);
    e.call(STREAM_CONSTRUCT, &args![stream, buffer, 0x200u32]);
    MessageStream { stream, buffer }
}
fn report_and_close(e: &mut Engine, message: MessageStream, id: u32, line: u32) {
    let error_object = e.mem.u32(ERROR_OBJECT);
    e.vcall(
        error_object,
        0xc,
        &args![1u32, id, message.buffer, SOURCE_FILE_NAME, line],
    );
    e.call(STREAM_DESTRUCT, &args![message.stream]);
    e.mem.free(message.stream);
    e.mem.free(message.buffer);
}
fn say(e: &mut Engine, stream: u32, text: u32) -> u32 {
    e.call(STREAM_WRITE_TEXT, &args![stream, text]).u32()
}
fn say_pointer(e: &mut Engine, stream: u32, value: u32) -> u32 {
    e.call(STREAM_WRITE_POINTER, &args![stream, value]).u32()
}
const ERROR_OBJECT: u32 = 0x0126_8360;
struct MessageStream {
    stream: u32,
    buffer: u32,
}
const SOURCE_FILE_NAME: u32 = 0x010d_6394;
const STREAM_CONSTRUCT: u32 = 0x00cb_1600;
const STREAM_DESTRUCT: u32 = 0x00cc_00e0;
const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;
const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const STRING_COMPARE: u32 = 0x00cb_0fa0;
const REF_COUNTED_VTABLE: u32 = 0x010d_62f4;
// Typed from 00dbb360
pub fn hk_data_world_native_constructor(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
) -> Ptr<HkDataWorldNative> {
    let me = this.addr();
    e.set(this, HkDataWorldNative::reference_count, 1);
    e.mem.set_u32(me, WORLD_VTABLE);
    e.set(this, HkDataWorldNative::class_registry, Ptr::NULL);
    e.set(this, HkDataWorldNative::instance_registry, Ptr::NULL);
    e.call(MAP_CONSTRUCT, &args![me + 0x10, me & 0xffff_ff00]);
    e.set(this, HkDataWorldNative::contents_class, Ptr::NULL);
    e.set(this, HkDataWorldNative::contents, Ptr::NULL);
    let singleton = e.mem.u32(REGISTRY_SINGLETON);
    let registry = e.vcall(singleton, 0x14, &args![]).u32();
    add_reference_if_set(e, registry);
    let held = e.get(this, HkDataWorldNative::instance_registry).addr();
    remove_reference_if_set(e, held);
    e.set(
        this,
        HkDataWorldNative::instance_registry,
        Ptr::new(registry),
    );
    let singleton = e.mem.u32(REGISTRY_SINGLETON);
    let registry = e.vcall(singleton, 0x10, &args![]).u32();
    add_reference_if_set(e, registry);
    let held = e.get(this, HkDataWorldNative::class_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::class_registry, Ptr::new(registry));
    this
}

// Typed from 00dbb490
pub fn hk_data_world_native_set_class_registry(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    registry: u32,
) {
    add_reference_if_set(e, registry);
    let held = e.get(this, HkDataWorldNative::class_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::class_registry, Ptr::new(registry));
}

// Typed from 00dbb520
pub fn hk_data_world_native_find_class(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    name: u32,
) -> Ptr<HkDataClassNative> {
    let me = this.addr();
    let mut class = 0;
    if name != 0 {
        let found = e
            .call(MAP_GET_WITH_DEFAULT, &args![me + 0x10, name, 0u32])
            .u32();
        if found != 0 {
            return Ptr::new(found);
        }
        let registry = e.get(this, HkDataWorldNative::class_registry).addr();
        class = e.vcall(registry, 0x10, &args![name]).u32();
    }
    let object = allocate(e, 0x14);
    init_ref_counted(e, object, 0x14, CLASS_VTABLE);
    let created: Ptr<HkDataClassNative> = Ptr::new(object);
    e.set(created, HkDataClassNative::class, Ptr::new(class));
    e.set(created, HkDataClassNative::world, this);
    e.call(MAP_INSERT, &args![me + 0x10, name, object]);
    created
}

// Typed from 00dbb5a0
pub fn hk_data_world_native_find_object(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    out: Ptr,
    handle: u32,
) -> Ptr {
    let object = allocate(e, 0x18);
    init_ref_counted(e, object, 0x18, OBJECT_VTABLE);
    let mut class = e.mem.u32(handle + 4);
    if class == 0 {
        let registry = e.get(this, HkDataWorldNative::instance_registry).addr();
        let instance = e.mem.u32(handle);
        class = e.vcall(registry, 0x10, &args![instance]).u32();
    }
    let instance = e.mem.u32(handle);
    typed_call!(
        FAMILY,
        0x00d8_73b0,
        crate::havok::member_access::bind_class(e, Ptr::new(object + 0xc), instance, class)
    );
    e.mem.set_u32(object + 0x14, this.addr());
    typed_call!(
        FAMILY,
        0x00db_a760,
        crate::havok::hkdataobject_a::hk_data_object_constructor(e, out, object)
    );
    out
}

// Typed from 00dbb620
pub fn hk_data_world_native_get_contents(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    out: Ptr,
) -> Ptr {
    let me = this.addr();
    let object = allocate(e, 0x18);
    init_ref_counted(e, object, 0x18, OBJECT_VTABLE);
    typed_call!(
        FAMILY,
        0x00d8_73d0,
        crate::havok::member_access::copy_class(e, Ptr::new(object + 0xc), Ptr::new(me + 0x20))
    );
    e.mem.set_u32(object + 0x14, me);
    typed_call!(
        FAMILY,
        0x00db_a760,
        crate::havok::hkdataobject_a::hk_data_object_constructor(e, out, object)
    );
    out
}

// Typed from 00dbb730
pub fn hk_data_world_native_set_contents(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    object: u32,
    class: u32,
) {
    let me = this.addr();
    e.set(this, HkDataWorldNative::contents, Ptr::new(object));
    let found = if class_has_vtable(e, class) {
        let instance_registry = e.get(this, HkDataWorldNative::instance_registry).addr();
        let instance_vtable = e.mem.u32(instance_registry);
        let name_registry = e.get(this, HkDataWorldNative::class_registry).addr();
        let class_of_object = e.mem.u32(instance_vtable + 0x10);
        let hk_class = e
            .call(class_of_object, &args![instance_registry, object])
            .u32();
        if hk_class != 0 {
            let name_vtable = e.mem.u32(name_registry);
            let name = typed_call!(
                FAMILY,
                0x00d4_6d40,
                crate::havok::reflection::hk_class_get_name(e, Ptr::new(hk_class))
            );
            let lookup = e.mem.u32(name_vtable + 0x10);
            e.call(lookup, &args![name_registry, name]).u32()
        } else {
            0
        }
    } else {
        let name_registry = e.get(this, HkDataWorldNative::class_registry).addr();
        let name_vtable = e.mem.u32(name_registry);
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let lookup = e.mem.u32(name_vtable + 0x10);
        e.call(lookup, &args![name_registry, name]).u32()
    };
    e.set(this, HkDataWorldNative::contents_class, Ptr::new(found));
    if found == 0 {
        let message = open_message_stream(e);
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let stream = say(e, message.stream, TEXT_CANNOT_SET_CONTENTS);
        let stream = say_pointer(e, stream, object);
        let stream = say(e, stream, TEXT_CLASS_OPEN);
        let stream = say(e, stream, name);
        say(e, stream, TEXT_NOT_REGISTERED_IGNORE);
        report_and_close(e, message, 0x1800_473b, 0x2fc);
        e.mem.set_u32(me + 0x20, 0);
    }
}

// Typed from 00dbb840
pub fn hk_data_world_native_find_all_classes(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    out: u32,
) {
    let me = this.addr();
    let registry = e.get(this, HkDataWorldNative::class_registry).addr();
    if registry == 0 {
        return;
    }
    e.with_stack(12, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        e.vcall(registry, 0x14, &args![local]);
        let count = e.mem.i32(local + 4);
        let mut index = 0;
        while index < count {
            let data = e.mem.u32(local);
            let hk_class = e.mem.u32(data + index as u32 * 4);
            let flags = typed_call!(
                FAMILY,
                0x00d4_7280,
                crate::havok::reflection::hk_class_get_flags(e, Ptr::new(hk_class))
            );
            if e.mem.u8(flags) & 1 == 0 {
                let world_vtable = e.mem.u32(me);
                let data = e.mem.u32(local);
                let hk_class = e.mem.u32(data + index as u32 * 4);
                let name = typed_call!(
                    FAMILY,
                    0x00d4_6d40,
                    crate::havok::reflection::hk_class_get_name(e, Ptr::new(hk_class))
                );
                let find_class = e.mem.u32(world_vtable + 0x24);
                let class = e.call(find_class, &args![this, name]).u32();
                let allocator = router_allocator(e);
                if e.mem.u32(out + 4) == e.mem.u32(out + 8) & 0x3fff_ffff {
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(out),
                            4u32 as i32
                        )
                    );
                }
                let size = e.mem.u32(out + 4);
                let slot = e.mem.u32(out).wrapping_add(size.wrapping_mul(4));
                e.mem.set_u32(slot, class);
                e.mem.set_u32(out + 4, size.wrapping_add(1));
            }
            index += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00dbb920
pub fn hk_data_class_native_get_name(e: &mut Engine, this: Ptr<HkDataClassNative>) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    )
}

// Typed from 00dbb930
pub fn hk_data_class_native_get_version(e: &mut Engine, this: Ptr<HkDataClassNative>) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, Ptr::new(class))
    )
}

// Typed from 00dbb940
pub fn hk_data_class_native_get_parent(e: &mut Engine, this: Ptr<HkDataClassNative>) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    let parent = typed_call!(
        FAMILY,
        0x00d4_6d50,
        crate::havok::fields::hk_class_get_parent(e, Ptr::new(class))
    );
    if parent == 0 {
        return 0;
    }
    let world = e.get(this, HkDataClassNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(parent))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}

// Typed from 00dbb970
pub fn hk_data_class_native_is_super_class(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    out: Ptr,
    other: u32,
) -> Ptr {
    let mut candidate = other;
    while candidate != 0 {
        let own_name = e.vcall(this.addr(), 8, &args![]).u32();
        let candidate_name = e.vcall(candidate, 8, &args![]).u32();
        let difference = e
            .call(STRING_COMPARE, &args![candidate_name, own_name])
            .u32();
        if difference == 0 {
            e.mem.set_u8(out.addr(), 1);
            return out;
        }
        candidate = e.vcall(candidate, 0x10, &args![]).u32();
    }
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00dbb9d0
pub fn hk_data_class_native_get_num_declared_members(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
) -> i32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
    )
}

// Typed from 00dbb9e0
pub fn hk_data_class_native_get_declared_member_index_by_name(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    name: u32,
) -> i32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_7080,
        crate::havok::reflection::hk_class_get_declared_member_index_by_name(
            e,
            Ptr::new(class),
            name
        )
    )
}

// Typed from 00dbb9f0
pub fn hk_data_class_native_get_num_members(e: &mut Engine, this: Ptr<HkDataClassNative>) -> i32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_6f00,
        crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
    )
}

// Typed from 00dbba00
pub fn hk_data_class_native_get_member_index_by_name(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    name: u32,
) -> i32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    typed_call!(
        FAMILY,
        0x00d4_7030,
        crate::havok::reflection::hk_class_get_member_index_by_name(e, Ptr::new(class), name)
    )
}

// Typed from 00dbba50
pub fn hk_data_object_native_get_handle(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    out: Ptr,
) -> Ptr {
    let object = e.get(this, HkDataObjectNative::object).addr();
    let class = e.get(this, HkDataObjectNative::class).addr();
    e.mem.set_u32(out.addr(), object);
    let has_vtable = class_has_vtable(e, class);
    e.mem
        .set_u32(out.addr() + 4, if has_vtable { 0 } else { class });
    out
}

// Typed from 00dbba80
pub fn hk_data_object_native_get_class(e: &mut Engine, this: Ptr<HkDataObjectNative>) -> u32 {
    let class = e.get(this, HkDataObjectNative::class).addr();
    if class == 0 {
        return 0;
    }
    let world = e.get(this, HkDataObjectNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}

// Typed from 00dbbb20
pub fn hk_data_object_native_is_valid(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    index: i32,
) -> bool {
    let class = e.get(this, HkDataObjectNative::class).addr();
    let count = typed_call!(
        FAMILY,
        0x00d4_6f00,
        crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
    );
    index < count
}

// Typed from 00dbbb40
pub fn hk_data_object_native_get_member_value(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    out: Ptr,
    index: u32,
) -> Ptr {
    let value = e.vcall(this.addr(), 0x20, &args![index]).u32();
    e.mem.set_u32(out.addr(), this.addr());
    e.mem.set_u32(out.addr() + 4, value);
    out
}

// Typed from 00dbbc10
pub fn two_shared_getters_read_the_fields(e: &mut Engine, this: Ptr<HkDataArrayNative>) -> u32 {
    e.get(this, HkDataArrayNative::count)
}

// Typed from 00dbbc20
pub fn hk_data_array_native_get_class(e: &mut Engine, this: Ptr<HkDataArrayNative>) -> u32 {
    let class = e.get(this, HkDataArrayNative::class).addr();
    if class == 0 {
        return 0;
    }
    let world = e.get(this, HkDataArrayNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}

// Typed from 00dbbe30
pub fn hk_data_object_native_get_member_name(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    index: u32,
) -> u32 {
    let class = e.get(this, HkDataObjectNative::class).addr();
    let member = typed_call!(
        FAMILY,
        0x00d4_6f20,
        crate::havok::reflection::hk_class_get_member(e, Ptr::new(class), index as i32)
    );
    e.mem.u32(member)
}

// Typed from 00dbbe50
pub fn hk_data_ref_counted_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), REF_COUNTED_VTABLE);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
