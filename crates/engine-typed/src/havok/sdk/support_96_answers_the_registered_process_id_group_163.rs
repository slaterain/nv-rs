use engine_core::prelude::*;
const ACTIVE_PROCESS_ID: u32 = 0x0126_900c;
const CONTACT_POINT_TAG: u32 = 0x0126_9010;
// Typed from 00d688f0
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(ACTIVE_PROCESS_ID)
}

// Typed from 00d68940
pub fn hands_the_transform_the_id_and_the_tag_to_the_handler(
    e: &mut Engine,
    this: Ptr,
    contact: u32,
) {
    let tag: u32 = e.global(CONTACT_POINT_TAG);
    let handler = e.mem.u32(this.addr().wrapping_sub(0x14));
    e.vcall(
        handler,
        0x10,
        &args![contact.wrapping_add(0xf0), contact.wrapping_add(0x13), tag],
    );
}
