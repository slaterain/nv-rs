use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT: u32 = 0x21;
// Typed from 00db0960
pub fn hkp_box_box_manifold_add_point(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    key: Ptr,
) -> u32 {
    let manifold = this.addr();
    let count = e.mem.u8(manifold + COUNT);
    if count > 8 {
        return u32::MAX;
    }
    let found = e.with_stack(4, |e, slot| {
        let result = typed_call!(
            FAMILY,
            0x00db_09b0,
            crate::havok::dispatch_ops::hkpboxboxmanifold::hkp_box_box_manifold_find_in_manifold(
                e, this, slot, key
            )
        )
        .cast::<()>();
        e.mem.u8(result.addr()) != 0
    });
    if !found && u32::from(count) < 8 {
        let word = e.mem.u32(key.addr());
        e.mem.set_u32(manifold + u32::from(count) * 4, word);
        let next = e.mem.u8(manifold + COUNT).wrapping_add(1);
        e.mem.set_u8(manifold + COUNT, next);
        return u32::from(count);
    }
    u32::MAX
}
