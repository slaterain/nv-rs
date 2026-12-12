use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
const INIT_CLASS_OBJECT: u32 = 0x0126_8b0c;
const TYPE_INFO_LIST: u32 = 0x010d_5430;
const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
const VTABLE_LIST: u32 = 0x010d_59b8;
// Typed from 00d47860
pub fn hk_default_builtin_type_registry_init(e: &mut Engine) {
    let class_names = e.mem.u32(CLASS_NAME_REGISTRY);
    e.vcall(class_names, 0x24, &args![INIT_CLASS_OBJECT]);
    let type_infos = e.mem.u32(TYPE_INFO_REGISTRY);
    let mut cursor = TYPE_INFO_LIST;
    loop {
        let type_info = e.mem.u32(cursor);
        if type_info == 0 {
            break;
        }
        e.vcall(type_infos, 0xc, &args![type_info]);
        cursor += 4;
    }
    let vtable_classes = e.mem.u32(VTABLE_CLASS_REGISTRY);
    typed_call!(FAMILY,0x00db_78a0, crate::havok::object_ops::support_98_every_object_with_a_word_is_told_its_value::every_object_with_a_word_is_told_its_value(e, vtable_classes, TYPE_INFO_LIST, VTABLE_LIST));
}
