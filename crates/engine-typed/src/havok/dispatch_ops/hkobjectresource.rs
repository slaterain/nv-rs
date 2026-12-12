use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const OBJECT_RESOURCE_VTABLE: u32 = 0x010e_a4dc;
const REFERENCED_OBJECT_CLASS: u32 = 0x0126_8748;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e04f80
pub fn hk_object_resource_destructor(e: &mut Engine, this: Ptr) {
    let class = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(this.addr(), OBJECT_RESOURCE_VTABLE);
    if class != 0 {
        let derives = e.with_stack(4, |e, out| {
            let result = typed_call!(
                FAMILY,
                0x00d4_6d80,
                crate::havok::reflection::is_superclass_of(
                    e,
                    Ptr::new(REFERENCED_OBJECT_CLASS),
                    out,
                    Ptr::new(class)
                )
            );
            e.mem.u8(result)
        });
        if derives != 0 {
            let contents = e.mem.u32(this.addr() + 8);
            e.call(REMOVE_REFERENCE, &args![contents]);
        } else {
            let listener = e.mem.u32(this.addr() + 0x14);
            if listener != 0 {
                let class = e.mem.u32(this.addr() + 0xc);
                let name = typed_call!(
                    FAMILY,
                    0x00d4_6d40,
                    crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
                );
                let contents = e.mem.u32(this.addr() + 8);
                e.vcall(listener, 0x14, &args![contents, name]);
            }
            let class = e.mem.u32(this.addr() + 0xc);
            let size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
            ) as u32;
            let contents = e.mem.u32(this.addr() + 8);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![contents, size]);
        }
    }
    let listener = e.mem.u32(this.addr() + 0x14);
    if listener != 0 {
        e.call(REMOVE_REFERENCE, &args![listener]);
    }
    e.mem.set_u32(this.addr() + 0x14, 0);
    let registry_object = e.mem.u32(this.addr() + 0x10);
    if registry_object != 0 {
        e.call(REMOVE_REFERENCE, &args![registry_object]);
    }
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
