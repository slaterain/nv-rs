use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAYS_EQUAL: u32 = 0x00cf_08c0;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cb8150
pub fn bhk_multi_sphere_shape_is_equal(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    let base = e
        .call(SHAPE_IS_EQUAL, &args![this, other])
        .u32()
        .to_le_bytes()[0];
    if base == 0 {
        return 0;
    }
    e.with_stack(0x20, |e, locals| {
        let first = locals.addr();
        let second = first + 0x10;
        for info in [first, second] {
            e.mem.set_u32(info, 0);
            e.mem.set_u32(info + 4, 0);
            e.mem.set_u32(info + 8, 0);
            e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
        }
        typed_call!(
            FAMILY,
            0x00cb_7c60,
            crate::havok::dispatch_ops::bhkmultisphereshape::bhk_multi_sphere_shape_copy_cinfo(
                e, this, first
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_7c60,
            crate::havok::dispatch_ops::bhkmultisphereshape::bhk_multi_sphere_shape_copy_cinfo(
                e,
                Ptr::new(other),
                second
            )
        );
        let equal = e
            .call(ARRAYS_EQUAL, &args![first + 4, second + 4])
            .u32()
            .to_le_bytes()[0];
        for (info, reset) in [(second, true), (first, false)] {
            let heap = allocator(e);
            e.mem.set_u32(info + 8, 0);
            let capacity = e.mem.u32(info + 0xc);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(info + 4);
                e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) << 4]);
            }
            if reset {
                e.mem.set_u32(info + 4, 0);
                e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
            }
        }
        equal
    })
}

// Typed from 00cb8270
pub fn bhk_multi_sphere_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x10u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u32(block + 0xc, EMPTY_CAPACITY);
        }
        let has_shape = e.mem.u32(me + 8) != 0;
        e.mem.set_u32(me + 0xc, block);
        if has_shape {
            typed_call!(
                FAMILY,
                0x00cb_7c60,
                crate::havok::dispatch_ops::bhkmultisphereshape::bhk_multi_sphere_shape_copy_cinfo(
                    e, this, block
                )
            );
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}
