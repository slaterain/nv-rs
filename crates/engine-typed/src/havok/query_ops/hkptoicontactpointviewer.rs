use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARROW_COLOR: u32 = 0xffff_0000;
const PROCESS_TAG: u32 = 0x0126_9004;
// Typed from 00d68670
pub fn the_event_arrow_is_drawn_only_when_the_level_is_not_above_zero(
    e: &mut Engine,
    this: Ptr,
    event: Ptr,
) {
    let event = event.addr();
    if (e.mem.u32(event + 0x10) as i32) > 0 {
        return;
    }
    let contact = e.mem.u32(event + 0x14);
    let id = e.mem.u32(event + 4).wrapping_add(0x10);
    let handler = e.mem.u32(this.addr().wrapping_sub(0x10));
    let tag = e.mem.u32(PROCESS_TAG);
    typed_call!(FAMILY,0x00d6_83b0, crate::havok::scene_ops::hkptoicontactpointviewer::hk_toi_contact_point_viewer_display_arrow(e, Ptr::new(handler), Ptr::new(contact.wrapping_add(0x10)), Ptr::new(contact), ARROW_COLOR, id, tag));
}
