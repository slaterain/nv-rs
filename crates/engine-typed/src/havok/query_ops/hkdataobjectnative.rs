use super::layouts::{HkDataArrayNative, HkDataClassNative, HkDataWorldNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_VTABLE: u32 = 0x010d_642c;
// Typed from 00dbbb90
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_data_array_native_constructor(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    world: Ptr<HkDataWorldNative>,
    data: Ptr,
    count: u32,
    stride: u32,
    member_type: u32,
    class: Ptr,
    tuple_size: u32,
) -> Ptr<HkDataArrayNative> {
    e.set(this, HkDataArrayNative::world, world);
    e.set(this, HkDataArrayNative::external_count, 0);
    e.set(this, HkDataArrayNative::reference_count, 0);
    e.set(this, HkDataArrayNative::data, data);
    e.set(this, HkDataArrayNative::stride, stride);
    e.set(this, HkDataArrayNative::count, count);
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.set(this, HkDataArrayNative::member_type, member_type);
    e.set(this, HkDataArrayNative::class, class);
    e.set(this, HkDataArrayNative::tuple_size, tuple_size);
    let code = typed_call!(
        FAMILY,
        0x00dc_1c50,
        crate::havok::sdk::hkdataobjectutil::hk_data_object_util_get_type_from_member_type(
            e,
            0x16u32,
            member_type,
            class,
            tuple_size
        )
    ) as i32;
    let element_type = if code > 0x10 { code - 0x10 } else { 0x10 };
    e.set(this, HkDataArrayNative::element_type, element_type as u32);
    this
}

// Typed from 00dbbfd0
pub fn hk_data_class_native_get_member_info(
    e: &mut Engine,
    this: Ptr<HkDataClassNative>,
    index: u32,
    out: u32,
) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    let member = typed_call!(
        FAMILY,
        0x00d4_6f20,
        crate::havok::reflection::hk_class_get_member(e, Ptr::new(class), index as i32)
    );
    typed_call!(
        FAMILY,
        0x00db_be80,
        crate::havok::dispatch_ops::hkdataobjectnative::hk_data_class_native_fill_member_info(
            e,
            this.cast(),
            member,
            out
        )
    )
}
