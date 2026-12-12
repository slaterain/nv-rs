use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const TYPE_REGISTRY: u32 = 0x0126_8b08;
const VEHICLE_CLASS_NAME: u32 = 0x010d_17d0;
// Typed from 00d635e0
pub fn keeps_an_entity_of_a_derived_class_and_takes_a_reference(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
) {
    let registry: u32 = e.global(TYPE_REGISTRY);
    let by_name = e.vcall(registry, 0x10, &args![]).u32();
    let vehicle_class = e.vcall(by_name, 0x10, &args![VEHICLE_CLASS_NAME]).u32();
    let by_object = e.vcall(registry, 0x14, &args![]).u32();
    let entity_class = e.vcall(by_object, 0x10, &args![entity]).u32();
    if vehicle_class == 0 || entity_class == 0 {
        return;
    }
    let derived = e.with_stack(4, |e, slot| {
        let result = typed_call!(
            FAMILY,
            0x00d4_6d80,
            crate::havok::reflection::is_superclass_of(
                e,
                Ptr::new(vehicle_class),
                slot,
                Ptr::new(entity_class)
            )
        );
        e.mem.u8(result)
    });
    if derived == 0 {
        return;
    }
    e.call(ADD_REFERENCE, &args![entity]);
    let array = this.addr().wrapping_add(8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), entity);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
