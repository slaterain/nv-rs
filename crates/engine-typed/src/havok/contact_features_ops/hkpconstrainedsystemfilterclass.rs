use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn entity_owner(e: &Engine, collidable: u32) -> u32 {
    if e.mem.u8(collidable + 0x18) == 1 {
        collidable.wrapping_add_signed(i32::from(i8::from_ne_bytes([e.mem.u8(collidable + 0x10)])))
    } else {
        0
    }
}
// Typed from 00e46bf0
pub fn non_entity_collidable(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    collidable_a: Ptr,
    collidable_b: Ptr,
) -> Ptr {
    let owner_a = entity_owner(e, collidable_a.addr());
    let owner_b = entity_owner(e, collidable_b.addr());
    let filter = e.mem.u32(this.addr() + 0x2c);
    if filter != 0 {
        let enabled = e.with_stack(4, |e, result| {
            let answer = e
                .vcall(filter + 8, 4, &args![result, collidable_a, collidable_b])
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    if owner_a == 0 || owner_b == 0 {
        e.mem.set_u8(out.addr(), 1);
        return out;
    }
    let count_b = typed_call!(
        FAMILY,
        0x00c9_c380,
        crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(
            e,
            Ptr::new(owner_b)
        )
    );
    let count_a = typed_call!(
        FAMILY,
        0x00c9_c380,
        crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(
            e,
            Ptr::new(owner_a)
        )
    );
    let (scanned, other) = if count_a > count_b {
        (owner_b, owner_a)
    } else {
        (owner_a, owner_b)
    };
    let count = typed_call!(
        FAMILY,
        0x00c9_c380,
        crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(
            e,
            Ptr::new(scanned)
        )
    );
    let mut index = 0;
    while index < count {
        let constraint = typed_call!(FAMILY,0x00c9_c3c0, crate::havok::forward_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves_3(e, Ptr::new(scanned), index));
        if constraint != 0 {
            let object = e.mem.u32(constraint + 0xc);
            let kind = e.vcall(object, 0x20, &args![]).u32();
            if kind != 0xb
                && (e.mem.u32(constraint + 0x14) == other || e.mem.u32(constraint + 0x18) == other)
            {
                e.mem.set_u8(out.addr(), 0);
                return out;
            }
        }
        index += 1;
    }
    e.mem.set_u8(out.addr(), 1);
    out
}
