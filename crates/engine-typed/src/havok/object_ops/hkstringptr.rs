use super::layouts::HkStringPtr;
use engine_core::prelude::*;
const STR_LEN: u32 = 0x00cb_10d0;
// Typed from 00cb0a80
pub fn hk_string_ptr_get_length(e: &mut Engine, this: Ptr<HkStringPtr>) -> i32 {
    let text = e.get(this, HkStringPtr::m_stringAndFlag) & 0xffff_fffe;
    if text == 0 {
        return 0;
    }
    e.call(STR_LEN, &args![text]).i32()
}
