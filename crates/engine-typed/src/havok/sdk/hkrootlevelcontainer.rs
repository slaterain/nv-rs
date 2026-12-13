use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NAMED_VARIANT_SIZE: u32 = 0xc;
const STRING_COMPARE: u32 = 0x00cb_0fa0;
fn element_class_name(e: &mut Engine, element: u32) -> u32 {
    let variant = element + 8;
    if typed_call!(
        FAMILY,
        0x00d4_77a0,
        crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
    ) != 0
    {
        let class = typed_call!(
            FAMILY,
            0x00d4_77a0,
            crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(variant))
        );
        typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        )
    } else {
        e.mem.u32(element + 4) & 0xffff_fffe
    }
}
fn first_index_after(e: &Engine, this: u32, after: u32) -> i32 {
    let mut index: i32 = 0;
    let mut offset: u32 = 0;
    loop {
        if after == 0 || e.mem.i32(this + 4) <= index {
            break;
        }
        let element = e.mem.u32(this).wrapping_add(offset);
        index += 1;
        offset = offset.wrapping_add(NAMED_VARIANT_SIZE);
        if e.mem.u32(element + 8) == after {
            break;
        }
    }
    index
}
// Typed from 00d48080
pub fn hk_root_level_container_find_object_by_type(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    after: u32,
) -> u32 {
    let container = this.addr();
    let mut index = first_index_after(e, container, after);
    if index >= e.mem.i32(container + 4) {
        return 0;
    }
    let mut offset = (index as u32).wrapping_mul(NAMED_VARIANT_SIZE);
    loop {
        let element = e.mem.u32(container).wrapping_add(offset);
        if element_class_name(e, element) != 0 {
            let element = e.mem.u32(container).wrapping_add(offset);
            let class_name = element_class_name(e, element);
            if e.call(STRING_COMPARE, &args![name, class_name]).u32() == 0 {
                let data = e.mem.u32(container);
                return e.mem.u32(data + 8 + (index as u32).wrapping_mul(12));
            }
        }
        index += 1;
        offset = offset.wrapping_add(NAMED_VARIANT_SIZE);
        if index >= e.mem.i32(container + 4) {
            return 0;
        }
    }
}

// Typed from 00d48150
pub fn find_by_name_compares_the_element_names(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    after: u32,
) -> u32 {
    let container = this.addr();
    let mut index = first_index_after(e, container, after);
    if index >= e.mem.i32(container + 4) {
        return 0;
    }
    let mut offset = (index as u32).wrapping_mul(NAMED_VARIANT_SIZE);
    loop {
        let data = e.mem.u32(container);
        let element_name = e.mem.u32(data.wrapping_add(offset)) & 0xffff_fffe;
        if element_name != 0 && e.call(STRING_COMPARE, &args![name, element_name]).u32() == 0 {
            let data = e.mem.u32(container);
            return e.mem.u32(data + 8 + (index as u32).wrapping_mul(12));
        }
        index += 1;
        offset = offset.wrapping_add(NAMED_VARIANT_SIZE);
        if index >= e.mem.i32(container + 4) {
            return 0;
        }
    }
}
