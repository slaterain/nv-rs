use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_NAME: u32 = 0x010d_66fc;
// Typed from 00e02a80
pub fn hk_platform_object_writer_write_object(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
    object: Ptr,
    class: Ptr,
    extra: Ptr,
) -> u32 {
    let me = this.addr();
    let cache = e.mem.u32(me + 0xc);
    let converted_class = if cache != 0 {
        let layout = typed_call!(
            FAMILY,
            0x00e0_2a70,
            crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_get_layout(
                e, this
            )
        );
        typed_call!(
            FAMILY,
            0x00e0_2cb0,
            crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_cache_get(
                e,
                Ptr::new(cache),
                class.addr(),
                layout
            )
        )
    } else {
        class.addr()
    };
    e.with_stack(0x48, |e, frame| {
        let writer = frame.addr() + 4;
        let relocation = frame.addr() + 0x14;
        typed_call!(FAMILY,0x00e0_2ef0, crate::havok::sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_constructor(e, Ptr::new(writer)));
        let mut target = stream.addr();
        if cache != 0 {
            let name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(converted_class)));
            let order = typed_call!(FAMILY,0x00cb_0fa0, crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(e, Ptr::new(name), Ptr::new(CLASS_NAME))) as u32;
            if order == 0 {
                let layout = typed_call!(FAMILY,0x00e0_2a70, crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_get_layout(e, this));
                let converted_object = typed_call!(FAMILY,0x00e0_2cb0, crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_cache_get(e, Ptr::new(cache), object.addr(), layout));
                e.mem.set_u32(frame.addr(), converted_object);
                let position = e.vcall(stream.addr(), 0x20, &args![]).u32();
                typed_call!(FAMILY,0x00e0_2e90, crate::havok::sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_seek(e, Ptr::new(writer), position, 0u32));
                for array in [0x08, 0x14, 0x20, 0x2c] {
                    e.mem.set_u32(relocation + array, 0x8000_0000);
                }
                for zero in [0x00, 0x04, 0x0c, 0x10, 0x18, 0x1c, 0x24, 0x28, 0x30] {
                    e.mem.set_u32(relocation + zero, 0);
                }
                let converter = e.mem.u32(me + 8);
                e.vcall(
                    converter,
                    0xc,
                    &args![converted_object, class, stream, converted_class, relocation],
                );
                typed_call!(FAMILY,0x00e0_28e0, crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(e, Ptr::new(relocation)));
                target = writer;
            }
        }
        let converter = e.mem.u32(me + 8);
        e.vcall(
            converter,
            0xc,
            &args![object, class, target, converted_class, extra],
        );
        e.with_stack(4, |e, ok| {
            let status = e.vcall(target, 0xc, &args![ok]).u32();
            u32::from(e.mem.u8(status) == 0)
        })
    })
}
