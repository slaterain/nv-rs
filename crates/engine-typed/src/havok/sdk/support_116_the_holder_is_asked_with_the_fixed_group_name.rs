use engine_core::prelude::*;
const FIND_ATTRIBUTE_OBJECT: u32 = 0x00e5_c540;
const GROUP_NAME: u32 = 0x0126_ea38;
// Typed from 00e5c650
pub fn the_holder_is_asked_with_the_fixed_group_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.call(FIND_ATTRIBUTE_OBJECT, &args![this, name, GROUP_NAME])
        .u32()
}
