use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LICENSE_FLAG: u32 = 0x0126_efba;
// Typed from 00e647e0
pub fn the_obb_query_answers_its_result_pointer(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    mopp: Ptr,
    transform: Ptr,
    half_extents: Ptr,
    radius: Ptr,
) -> Ptr {
    let me = this.addr();
    if e.mem.u8(LICENSE_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(LICENSE_FLAG)
            )
        );
        if e.mem.u8(LICENSE_FLAG) == 0 {
            e.mem.set_u8(result.addr(), 0);
            return result;
        }
    }
    e.mem.set_u32(me + 0x44, mopp.addr());
    let code = e.mem.u32(mopp.addr() + 0x20);
    e.with_stack(0x48, |e, query| {
        typed_call!(
            FAMILY,
            0x00e6_45b0,
            crate::havok::callback_ops::hkpmoppearlyexitobbvirtualmachine::generate(
                e,
                this,
                half_extents,
                transform,
                radius,
                query
            )
        );
        e.mem.set_u32(query.addr() + 0x44, 0);
        e.mem.set_u8(me + 0x40, 0);
        e.call(0x00e6_3f10, &args![this, query, code]);
    });
    let hit = e.mem.u8(me + 0x40);
    e.mem.set_u8(result.addr(), hit);
    result
}
