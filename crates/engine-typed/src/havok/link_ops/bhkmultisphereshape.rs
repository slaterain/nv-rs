use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn save_binary_in_frame(e: &mut Engine, this: Ptr, stream: u32, frame: u32) {
    let me = this.addr();
    let info = e.vcall(me, 0xb4, &args![frame + 0x14]).u32();
    let created = e.mem.u8(frame + 0x14);
    let array = info + 4;
    let local = frame + 0x18;
    let data = e.mem.u32(info + 4);
    e.mem.set_u32(local, data);
    let size = e.mem.u32(info + 8);
    e.mem.set_u32(local + 4, size);
    let capacity = e.mem.u32(info + 0xc);
    e.mem.set_u32(local + 8, capacity);
    e.mem.set_u32(info + 4, 0);
    e.mem.set_u32(info + 8, 0);
    e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(array)
            )
        );
    }
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    typed_call!(
        FAMILY,
        0x00cf_0cf0,
        crate::havok::shape_actions::bhkstream::bhk_stream_save_binary(e, stream, Ptr::new(local))
    );
    e.vcall(me, 0xa4, &args![u32::from(created)]);
    if created == 0 && e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(array)
            )
        );
    }
    let heap = allocator(e);
    e.mem.set_u32(local + 4, 0);
    let capacity = e.mem.u32(local + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(local);
        e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) << 4]);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cb7a90
pub fn bhk_multi_sphere_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    process_info: u32,
) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(process_info + 0x10)));
    if scale != 1.0 {
        let spheres = e.mem.u32(info + 4);
        for index in (0..e.mem.u32(info + 8)).rev() {
            for lane in 0..4 {
                let address = spheres.wrapping_add(index * 16 + lane * 4);
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c8_4df0,
        crate::havok::dispatch_ops::bhkshape::bhk_shape_copy_members(
            e,
            this,
            Ptr::new(clone),
            Ptr::new(process_info)
        )
    );
}

// Typed from 00cb8010
pub fn bhk_multi_sphere_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    // The exe's frame (exception record, `SUB ESP,0x10`, four pushes and the cookie): 0x30
    // bytes, the created byte at +0x14 (00cb8041) and the local array at +0x18 (00cb80b6).
    e.with_stack(0x30, |e, frame| {
        save_binary_in_frame(e, this, stream, frame.addr())
    });
}
