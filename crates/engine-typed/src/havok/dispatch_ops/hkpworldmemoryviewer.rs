use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR_DESTRUCT: u32 = 0x00dd_f240;
const VTABLE_PRIMARY: u32 = 0x010d_1794;
const VTABLE_SECONDARY: u32 = 0x010d_1774;
const VTABLE_STREAM: u32 = 0x010d_1764;
// Typed from 00d63340
pub fn destructor_restores_the_vtables_and_ends_in_the_base_destructor(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_PRIMARY);
    e.mem.set_u32(me + 8, VTABLE_SECONDARY);
    e.mem.set_u32(me + 0x20, VTABLE_STREAM);
    e.call(COLLECTOR_DESTRUCT, &args![me + 0x28]);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e, this
        )
    );
}
