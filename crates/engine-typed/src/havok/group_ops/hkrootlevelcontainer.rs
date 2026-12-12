use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
// Typed from 00d481d0
pub fn hk_root_level_container_named_variant_named_variant(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    object: u32,
    class: u32,
) -> Ptr {
    let base = this.addr();
    let variant = base + 8;
    e.call(STRING_PTR_CONSTRUCTOR, &args![base]);
    e.call(STRING_PTR_CONSTRUCTOR, &args![base + 4]);
    e.mem.set_u32(variant, 0);
    e.call(STRING_PTR_ASSIGN, &args![base, name]);
    typed_call!(
        FAMILY,
        0x00d4_7770,
        crate::havok::sdk::hkrefvariant::hk_ref_variant_set(
            e,
            Ptr::new(variant),
            Ptr::new(object),
            class
        )
    );
    if typed_call!(
        FAMILY,
        0x00d4_77a0,
        crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
    ) != 0
    {
        let variant_class = typed_call!(
            FAMILY,
            0x00d4_77a0,
            crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
        );
        let class_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(variant_class))
        );
        e.call(STRING_PTR_ASSIGN, &args![base + 4, class_name]);
    } else {
        e.call(STRING_PTR_ASSIGN, &args![base + 4, 0u32]);
    }
    this
}
