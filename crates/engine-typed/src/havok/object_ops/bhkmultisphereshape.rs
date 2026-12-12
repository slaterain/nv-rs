use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HK_MULTI_SPHERE_CONSTRUCT: u32 = 0x00d2_a760;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const POOL_FREE: u32 = 0x00aa_4060;
const POOL_OBJECT: u32 = 0x011f_6238;
// Typed from 00cb7b80
pub fn bhk_multi_sphere_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let block = allocate_sized(e, 0xa0);
    let spheres = e.mem.u32(info + 4);
    let count = e.mem.u32(info + 8);
    let shape = e
        .call(HK_MULTI_SPHERE_CONSTRUCT, &args![block, spheres, count])
        .u32();
    e.vcall(me, 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(me, 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cb8330
pub fn bhk_multi_sphere_shape_kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag.to_le_bytes()[0] != 0 {
        let info = e.mem.u32(this.addr() + 0xc);
        if info != 0 {
            let heap = allocator(e);
            let capacity = e.mem.u32(info + 0xc);
            e.mem.set_u32(info + 8, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(info + 4);
                e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) << 4]);
            }
            e.mem.set_u32(info + 4, 0);
            e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
            e.call(POOL_FREE, &args![POOL_OBJECT, info]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}
