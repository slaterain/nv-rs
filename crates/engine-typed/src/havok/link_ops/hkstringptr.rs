use super::layouts::HkStringPtr;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_STRING_WORD: u32 = 0x0126_8358;
// Typed from 00cb0b80
pub fn hk_string_ptr_hk_string_ptr_ov2(
    e: &mut Engine,
    this: Ptr<HkStringPtr>,
    text: Ptr,
) -> Ptr<HkStringPtr> {
    let empty: u32 = e.global(EMPTY_STRING_WORD);
    e.set(this, HkStringPtr::m_stringAndFlag, empty);
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, -1i32, text, this.cast())
    );
    this
}

// Typed from 00cb0bd0
pub fn hk_string_ptr_hk_string_ptr_ov3(
    e: &mut Engine,
    this: Ptr<HkStringPtr>,
    other: Ptr<HkStringPtr>,
) -> Ptr<HkStringPtr> {
    let empty: u32 = e.global(EMPTY_STRING_WORD);
    e.set(this, HkStringPtr::m_stringAndFlag, empty);
    let text = e.get(other, HkStringPtr::m_stringAndFlag) & 0xffff_fffe;
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, -1i32, Ptr::new(text), this.cast())
    );
    this
}

// Typed from 00cb0c00
pub fn hk_string_ptr_dtor(e: &mut Engine, this: Ptr<HkStringPtr>) {
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, -1i32, Ptr::new(0u32), this.cast())
    );
}

// Typed from 00cb0c10
pub fn hk_string_ptr_operator_assign(
    e: &mut Engine,
    this: Ptr<HkStringPtr>,
    text: Ptr,
) -> Ptr<HkStringPtr> {
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, -1i32, text, this.cast())
    );
    this
}

// Typed from 00cb0c30
pub fn hk_string_ptr_operator_assign_ov2(
    e: &mut Engine,
    this: Ptr<HkStringPtr>,
    other: Ptr<HkStringPtr>,
) -> Ptr<HkStringPtr> {
    let text = e.get(other, HkStringPtr::m_stringAndFlag) & 0xffff_fffe;
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, -1i32, Ptr::new(text), this.cast())
    );
    this
}

// Typed from 00cb0c50
pub fn hk_string_ptr_set(e: &mut Engine, this: Ptr<HkStringPtr>, text: Ptr, length: i32) {
    typed_call!(
        FAMILY,
        0x00cb_0b10,
        crate::havok::service_ops::hkstringptr::assign(e, length, text, this.cast())
    );
}
