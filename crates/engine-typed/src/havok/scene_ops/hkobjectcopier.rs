use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_COPIER_VTABLE: u32 = 0x010e_a3b0;
const BASE_VTABLE: u32 = 0x0102_e388;
fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e03100
pub fn calc_c_array_size(e: &mut Engine, member: Ptr) -> i32 {
    if typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(e, member)
    ) != 0
    {
        return typed_call!(
            FAMILY,
            0x00d8_6940,
            crate::havok::dispatch_ops::hkclassmember::hk_class_member_get_cstyle_array_size(
                e, member
            )
        );
    }
    1
}

// Typed from 00e03120
pub fn constructor_and_destructor(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OBJECT_COPIER_VTABLE);
    let layout_in = e.mem.u32(first.addr());
    e.mem.set_u32(this.addr() + 8, layout_in);
    let layout_out = e.mem.u32(second.addr());
    e.mem.set_u32(this.addr() + 0xc, layout_out);
    let differ = e.mem.u8(this.addr() + 9) != e.mem.u8(this.addr() + 0xd);
    e.mem.set_u32(this.addr() + 0x10, flags);
    e.mem.set_u8(this.addr() + 0x14, u8::from(differ));
    this
}

// Typed from 00e03160
pub fn hk_object_copier_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e03240
pub fn apply_defaults_for(e: &mut Engine, class: Ptr, member: Ptr, index: u32, stream: u32) -> u32 {
    visit_apply_defaults_for(e, class, member, index, stream)
}

fn visit_apply_defaults_for(
    e: &mut Engine,
    class: Ptr,
    member: Ptr,
    index: u32,
    stream: u32,
) -> u32 {
    let mut result = typed_call!(
        FAMILY,
        0x00d4_71c0,
        crate::havok::reflection::hk_class_get_default(e, class, index as i32, Ptr::new(stream))
    );
    if e.mem.u8(member.addr() + 0xc) == 0x19 {
        let member_class = typed_call!(
            FAMILY,
            0x00d8_6920,
            crate::havok::fields::hk_class_member_get_class(e, member)
        );
        if member_class != 0 {
            let mut repeat = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::scene_ops::hkobjectcopier::calc_c_array_size(e, member)
            );
            if repeat > 0 {
                loop {
                    let mut i: i32 = 0;
                    if typed_call!(
                        FAMILY,
                        0x00d4_6f00,
                        crate::havok::reflection::hk_class_get_num_members(
                            e,
                            Ptr::new(member_class)
                        )
                    ) > 0
                    {
                        loop {
                            let inner = typed_call!(
                                FAMILY,
                                0x00d4_6f20,
                                crate::havok::reflection::hk_class_get_member(
                                    e,
                                    Ptr::new(member_class),
                                    i
                                )
                            );
                            if visit_apply_defaults_for(
                                e,
                                Ptr::new(member_class),
                                Ptr::new(inner),
                                i as u32,
                                stream,
                            ) == 0
                            {
                                result = 0;
                            }
                            i += 1;
                            if i >= typed_call!(
                                FAMILY,
                                0x00d4_6f00,
                                crate::havok::reflection::hk_class_get_num_members(
                                    e,
                                    Ptr::new(member_class)
                                )
                            ) {
                                break;
                            }
                        }
                    }
                    repeat -= 1;
                    if repeat == 0 {
                        break;
                    }
                }
            }
        }
    }
    result
}

// Typed from 00e03300
pub fn write_ulong_array(e: &mut Engine, source: Ptr, count: i32, archive: Ptr, size: i32) {
    if size == 4 {
        typed_call!(
            FAMILY,
            0x00d6_0600,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
                e, archive, source, size, count
            )
        );
        return;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let rounded = (count as u32).wrapping_mul(8).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(top));
    for i in 0..count.max(0) as u32 {
        let value = e.mem.u32(source.addr().wrapping_add(i.wrapping_mul(4)));
        e.mem.set_u32(top.wrapping_add(i.wrapping_mul(8)), value);
        e.mem.set_u32(top.wrapping_add(i.wrapping_mul(8)) + 4, 0);
    }
    typed_call!(
        FAMILY,
        0x00d6_0600,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
            e,
            archive,
            Ptr::new(top),
            size,
            count
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}

// Typed from 00e03e20
pub fn save_cstring(e: &mut Engine, archive: Ptr, array: Ptr, text: Ptr, offset: u32) -> u32 {
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
    );
    e.call(0x00e0_3360, &args![2, writer]);
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
    );
    let position = e.vcall(writer, 0x20, &args![]).u32();
    grow_if_full(e, array.addr(), 8);
    let size = e.mem.u32(array.addr() + 4);
    let slot = e.mem.u32(array.addr()).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(slot, offset);
    e.mem.set_u32(slot + 4, position);
    let size = e.mem.u32(array.addr() + 4);
    e.mem.set_u32(array.addr() + 4, size.wrapping_add(1));
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
    ) as u32;
    typed_call!(
        FAMILY,
        0x00d6_07b0,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_raw(
            e,
            archive,
            text,
            length.wrapping_add(1)
        )
    );
    0
}

// Typed from 00e04920
pub fn copy_object(
    e: &mut Engine,
    this: Ptr,
    data_in: Ptr,
    class_in: Ptr,
    writer: Ptr,
    class_out: Ptr,
    reloc: Ptr,
) -> u32 {
    e.with_stack(0x10, |e, archive| {
        let swap = u32::from(e.mem.u8(this.addr() + 0x14));
        typed_call!(
            FAMILY,
            0x00d6_0830,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(
                e,
                archive,
                writer,
                swap.to_le_bytes()[0]
            )
        );
        let start = e
            .call(
                0x00e0_36b0,
                &args![this, data_in, class_in, archive, class_out],
            )
            .u32();
        e.call(0x00e0_3360, &args![0x10, writer]);
        e.call(
            0x00e0_3ea0,
            &args![this, data_in, class_in, archive, class_out, start, reloc, 0,],
        );
        e.call(0x00e0_3360, &args![0x10, writer]);
        let status = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), data_in.addr());
            let result = typed_call!(
                FAMILY,
                0x00d6_07e0,
                crate::havok::object_ops::hkoarchive::hk_oarchive_is_ok(e, archive, slot.addr())
            );
            e.mem.u8(result)
        });
        typed_call!(
            FAMILY,
            0x00d6_0590,
            crate::havok::dispatch_ops::hkoarchive::hk_oarchive_destructor(e, archive)
        );
        u32::from(status == 0)
    })
}

// Typed from 00e049c0
pub fn min_and_add_global(_e: &mut Engine, a: i32, b: i32) -> i32 {
    if a < b {
        a
    } else {
        b
    }
}

// Typed from 00e04a00
pub fn hk_relocation_info_add_global(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let array = this.addr() + 0xc;
    grow_if_full(e, array, 0x10);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size << 4);
    e.mem.set_u32(slot, a);
    e.mem.set_u32(slot + 4, b);
    e.mem.set_u32(slot + 8, c);
    e.mem.set_u32(slot + 0xc, d);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
