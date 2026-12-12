use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e5c540
pub fn hkx_attribute_holder_find_attribute_object_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    class_record: u32,
) -> u32 {
    // The exe's frame (one push) taken with the arguments: the variant is the `name` argument's
    // own slot, +0x8 past the return address at +0x4 (00e5c546).
    e.with_stack(0x10, |e, frame| {
        let variant = frame.addr() + 8;
        e.mem.set_u32(variant, name);
        e.mem.set_u32(variant + 4, class_record);
        typed_call!(FAMILY,0x00e5_c4d0, crate::havok::service_ops::hkxattributeholder::hkx_attribute_holder_find_attribute_variant_by_name(e, this, Ptr::new(variant), name)).cast::<()>();
        let object = e.mem.u32(variant);
        if object == 0 {
            0
        } else {
            let mut matches = true;
            if class_record != 0 {
                let class = typed_call!(FAMILY,0x00d4_77a0, crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant)));
                let variant_name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(class)));
                let record_name = typed_call!(FAMILY,0x00d4_6d40, crate::havok::reflection::hk_class_get_name(e, Ptr::new(class_record)));
                matches = typed_call!(FAMILY,0x00cb_0fe0, crate::havok::sdk::hkstring::hk_string_str_casecmp(e, record_name, variant_name)) as u32
                    == 0;
            }
            let held = e.mem.u32(variant);
            if held != 0 {
                e.call(REMOVE_REFERENCE, &args![held]);
            }
            if matches {
                held
            } else {
                0
            }
        }
    })
}
