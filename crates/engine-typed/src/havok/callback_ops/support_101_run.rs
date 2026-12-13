use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;
const DISPLAY_OBJECT: u32 = 0x0126_81e0;
const PROCESS_GEOMETRIES: u32 = 0x00c9_83e0;
// Typed from 00de0fe0
pub fn run(e: &mut Engine, shape: u32, second: u32, third: u32) {
    // The exe's frame (`SUB ESP,0x20`, one push): 0x24 bytes, the environment and later the
    // geometry array at +0x4 (00de0fe4, 00de0ffd) and the builder at +0x10 (00de0ff0).
    e.with_stack(0x24, |e, frame| {
        let frame = frame.addr();
        let environment = frame + 4;
        let builder = frame + 0x10;
        let array = frame + 4;
        typed_call!(
            FAMILY,
            0x00dd_fb70,
            crate::havok::scalar::hkp_shape_display_builder_environment_constructor(
                e,
                Ptr::new(environment)
            )
        );
        typed_call!(
            FAMILY,
            0x00dd_fb80,
            crate::havok::scalar::hkp_shape_display_builder_constructor(
                e,
                Ptr::new(builder),
                Ptr::new(environment)
            )
        );
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        e.call(BUILD_DISPLAY_GEOMETRIES, &args![builder, shape, array]);
        let target = e.mem.u32(DISPLAY_OBJECT);
        e.call(
            PROCESS_GEOMETRIES,
            &args![target, array, second, third, 0u32, shape],
        );
        if e.mem.u32(array + 4) != 0 {
            loop {
                let data = e.mem.u32(array);
                let first = e.mem.u32(data);
                if first != 0 {
                    e.vcall(first, 0, &args![1u32]);
                }
                let data = e.mem.u32(array);
                let size = e.mem.u32(array + 4).wrapping_sub(1);
                e.mem.set_u32(array + 4, size);
                if size == 0 {
                    break;
                }
                let last = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
                e.mem.set_u32(data, last);
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
        }
    });
}
