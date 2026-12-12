use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_A: u32 = 0x0126_8f2c;
const CLASS_B: u32 = 0x0126_8e24;
const CLASS_C: u32 = 0x0126_8c5c;
const CLASS_D: u32 = 0x0126_8bcc;
const REPLACED_A: u32 = 0x0126_8eb4;
const REPLACED_B: u32 = 0x0126_8d4c;
const REPLACED_C: u32 = 0x0126_8c14;
fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn derives_from(e: &mut Engine, of: u32, out: u32, class: u32) -> bool {
    let answer = typed_call!(
        FAMILY,
        0x00d4_6d80,
        crate::havok::reflection::is_superclass_of(e, Ptr::new(of), Ptr::new(out), Ptr::new(class))
    );
    e.mem.u8(answer) != 0
}
fn push_back_pointer(e: &mut Engine, array: u32, object: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), object);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
// Typed from 00cc08f0
pub fn hkp_havok_snapshot_convert_listener_add_object_callback(
    e: &mut Engine,
    this: Ptr,
    object_slot: Ptr,
    class_slot: Ptr,
) {
    let list = this.addr() + 8;
    let (object_slot, class_slot) = (object_slot.addr(), class_slot.addr());
    // The out bytes of the derivation tests live in the exe's stack frame (a local and the
    // two argument slots).
    e.with_stack(0x10, |e, scratch| {
        let scratch = scratch.addr();
        let class = e.mem.u32(class_slot);
        if derives_from(e, CLASS_A, scratch + 3, class) && e.mem.u32(class_slot) != REPLACED_A {
            let object = e.mem.u32(object_slot);
            let block = allocate_object(e, 0x70);
            let copy = typed_call!(FAMILY,0x00d4_bab0, crate::havok::sdk::support_93_copies_the_object_and_its_records::copies_the_object_and_its_records(e, Ptr::new(block), Ptr::new(object))).addr();
            push_back_pointer(e, list, copy);
            e.mem.set_u32(object_slot, copy);
            e.mem.set_u32(class_slot, REPLACED_A);
        }
        let class = e.mem.u32(class_slot);
        if derives_from(e, CLASS_B, scratch + 8, class) && e.mem.u32(class_slot) != REPLACED_B {
            let object = e.mem.u32(object_slot);
            let block = allocate_object(e, 0x110);
            let copy = typed_call!(FAMILY,0x00d4_aa70, crate::havok::object_ops::hkpstorageextendedmeshshape::hkp_storage_extended_mesh_shape_construct_copy(e, Ptr::new(block), Ptr::new(object))).addr();
            push_back_pointer(e, list, copy);
            e.mem.set_u32(object_slot, copy);
            e.mem.set_u32(class_slot, REPLACED_B);
            return;
        }
        let class = e.mem.u32(class_slot);
        if derives_from(e, CLASS_C, scratch + 8, class) {
            let object = e.mem.u32(object_slot);
            if e.mem.u8(object + 0x1d) == 2 {
                let block = allocate_object(e, 0x80);
                let copy = typed_call!(FAMILY,0x00d4_9750, crate::havok::vector_ops::hkpstoragesampledheightfieldshape::constructor_copies_the_source_and_samples_its_heights(e, Ptr::new(block), Ptr::new(object))).addr();
                push_back_pointer(e, list, copy);
                e.mem.set_u32(object_slot, copy);
                e.mem.set_u32(class_slot, REPLACED_C);
            }
            return;
        }
        let class = e.mem.u32(class_slot);
        if derives_from(e, CLASS_D, scratch + 0xc, class) {
            let object = e.mem.u32(object_slot);
            let owner = e.mem.u32(object + 8);
            if owner != 0 && e.mem.u32(owner + 0x24) == object {
                e.mem.set_u32(object_slot, 0);
                e.mem.set_u32(class_slot, 0);
            }
        }
    });
}
