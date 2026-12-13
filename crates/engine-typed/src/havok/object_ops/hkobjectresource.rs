use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const OBJECT_REGISTRY_GLOBAL: u32 = 0x0126_8b08;
const OBJECT_RESOURCE_VTABLE: u32 = 0x010e_a4dc;
// Typed from 00e04e70
pub fn hk_object_resource_steal_contents_pointer(e: &mut Engine, this: Ptr, a: u32, b: u32) -> u32 {
    let contents = e.vcall(this.addr(), 0x18, &args![a, b]).u32();
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    contents
}

// Typed from 00e04ea0
pub fn hk_object_resource_get_contents_type_name(e: &mut Engine, this: Ptr) -> u32 {
    let class = e.mem.u32(this.addr() + 0xc);
    typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    )
}

// Typed from 00e04f10
pub fn constructor_takes_the_pair_and_references_the_registry_objects(
    e: &mut Engine,
    this: Ptr,
    pair: Ptr,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OBJECT_RESOURCE_VTABLE);
    let contents = e.mem.u32(pair.addr());
    e.mem.set_u32(this.addr() + 8, contents);
    let class = e.mem.u32(pair.addr() + 4);
    e.mem.set_u32(this.addr() + 0xc, class);
    let registry = e.mem.u32(OBJECT_REGISTRY_GLOBAL);
    let first = e.vcall(registry, 0x10, &args![]).u32();
    if first != 0 {
        e.call(ADD_REFERENCE, &args![first]);
    }
    e.mem.set_u32(this.addr() + 0x10, first);
    let registry = e.mem.u32(OBJECT_REGISTRY_GLOBAL);
    let second = e.vcall(registry, 0xc, &args![]).u32();
    if second != 0 {
        e.call(ADD_REFERENCE, &args![second]);
    }
    e.mem.set_u32(this.addr() + 0x14, second);
    this
}

// Typed from 00e05030
pub fn hk_object_resource_get_contents_pointer(
    e: &mut Engine,
    this: Ptr,
    type_name: u32,
    _unused_2: u32,
) -> u32 {
    if type_name != 0 {
        let finder = e.mem.u32(this.addr() + 0x10);
        let class = e.mem.u32(this.addr() + 0xc);
        let own_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let own_class = e.vcall(finder, 0x10, &args![own_name]).u32();
        let requested = e.vcall(finder, 0x10, &args![type_name]).u32();
        let derives = e.with_stack(4, |e, out| {
            let result = typed_call!(
                FAMILY,
                0x00d4_6d80,
                crate::havok::reflection::is_superclass_of(
                    e,
                    Ptr::new(requested),
                    out,
                    Ptr::new(own_class)
                )
            );
            e.mem.u8(result)
        });
        if derives == 0 {
            return 0;
        }
    }
    e.mem.u32(this.addr() + 8)
}
