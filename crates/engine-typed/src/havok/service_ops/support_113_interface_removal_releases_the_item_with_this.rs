use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e46880
pub fn interface_removal_releases_the_item_with_this(e: &mut Engine, this: Ptr, item: u32) {
    if item == 0 {
        return;
    }
    let this = this.addr();
    e.with_stack(4, |e, out| {
        typed_call!(FAMILY,0x00e4_6820, crate::havok::dispatch_ops::support_113_remove_answers_its_out_pointer::remove_answers_its_out_pointer(e, Ptr::<()>::new(this.wrapping_sub(0x30)), out.addr(), item));
    });
    let adjusted = if this == 0x30 { 0 } else { this };
    typed_call!(
        FAMILY,
        0x00c9_c670,
        crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(
            e,
            Ptr::new(item),
            adjusted
        )
    );
}
