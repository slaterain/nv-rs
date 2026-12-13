use super::layouts::HkStringPtr;
use engine_core::prelude::*;
const EMPTY_STRING_WORD: u32 = 0x0126_8358;
// Typed from 00cb0a60
pub fn hk_string_ptr_hk_string_ptr(e: &mut Engine, this: Ptr<HkStringPtr>) -> Ptr<HkStringPtr> {
    let empty: u32 = e.global(EMPTY_STRING_WORD);
    e.set(this, HkStringPtr::m_stringAndFlag, empty);
    this
}
