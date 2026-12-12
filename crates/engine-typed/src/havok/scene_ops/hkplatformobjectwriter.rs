use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HOST_RULES: u32 = 0x011b_7b88;
const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;
const WRITER_VTABLE: u32 = 0x010e_a370;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const DEEP_COPY: u32 = 0x00e4_afe0;
const DEEP_COPY_TABLE: u32 = 0x0126_cae8;
const MAP_GET: u32 = 0x00cb_1980;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const NO_OP_DESTRUCTOR: u32 = 0x00a2_9680;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
// Typed from 00e02a40
pub fn hk_platform_object_writer_write_raw(
    e: &mut Engine,
    _this: Ptr,
    stream: Ptr,
    buffer: u32,
    size: u32,
) -> u32 {
    let written = e.vcall(stream.addr(), 0x10, &args![buffer, size]).u32();
    u32::from(written != size)
}

// Typed from 00e02a70
pub fn hk_platform_object_writer_get_layout(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8).wrapping_add(0xc)
}

// Typed from 00e02bb0
pub fn hk_platform_object_writer_construct(e: &mut Engine, this: Ptr, rules: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, WRITER_VTABLE);
    let pool = allocator(e);
    let converter = e.vcall(pool, 4, &args![0x18u32]).u32();
    e.mem.set_u16(converter + 4, 0x18);
    let made = e.with_stack(4, |e, copy| {
        e.call(LAYOUT_RULES_COPY, &args![copy, HOST_RULES]);
        typed_call!(
            FAMILY,
            0x00e0_3120,
            crate::havok::scene_ops::hkobjectcopier::constructor_and_destructor(
                e,
                Ptr::new(converter),
                copy,
                rules,
                2u32
            )
        )
        .addr()
    });
    e.mem.set_u32(me + 8, made);
    let layout = typed_call!(
        FAMILY,
        0x00e0_2a70,
        crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_get_layout(
            e, this
        )
    );
    let same = (0..4).all(|byte| e.mem.u8(layout + byte) == e.mem.u8(HOST_RULES + byte));
    if same {
        e.mem.set_u32(me + 0xc, 0);
        return this;
    }
    let pool = allocator(e);
    let block = e.vcall(pool, 4, &args![0x24u32]).u32();
    if block == 0 {
        e.mem.set_u32(me + 0xc, 0);
        return this;
    }
    let cache = typed_call!(
        FAMILY,
        0x00e0_2de0,
        crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_cache_construct(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>();
    e.mem.set_u32(me + 0xc, cache.addr());
    this
}

// Typed from 00e02c70
pub fn hk_platform_object_writer_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let converter = e.mem.u32(me + 8);
    e.mem.set_u32(me, WRITER_VTABLE);
    e.call(REMOVE_REFERENCE, &args![converter]);
    let cache = e.mem.u32(me + 0xc);
    if cache != 0 {
        typed_call!(FAMILY,0x00e0_2d40, crate::havok::scene_ops::hkplatformobjectwriter::hk_platform_object_writer_cache_destruct(e, Ptr::new(cache)));
        let pool = allocator(e);
        e.vcall(pool, 8, &args![cache, 0x24u32]);
    }
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00e02cb0
pub fn hk_platform_object_writer_cache_get(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    layout: u32,
) -> u32 {
    let me = this.addr();
    let found = e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), key);
        let missing = e.call(MAP_GET, &args![this, key, value]).u32();
        (missing == 0).then(|| e.mem.u32(value.addr()))
    });
    if let Some(copy) = found {
        return copy;
    }
    let copy = e
        .call(
            DEEP_COPY,
            &args![key, DEEP_COPY_TABLE, this, 0u32, 0u32, 0u32],
        )
        .u32();
    let array = me + 0x18;
    let pool = allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(pool), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(slot, copy);
    e.mem
        .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
    typed_call!(
        FAMILY,
        0x00dc_1bb0,
        crate::havok::callback_ops::support_98_run::run(e, layout, copy, me + 0xc, 1u32)
    );
    copy
}

// Typed from 00e02d40
pub fn hk_platform_object_writer_cache_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut index = 0u32;
    if (e.mem.i32(me + 0x1c)) > 0 {
        loop {
            let copy = e
                .mem
                .u32(e.mem.u32(me + 0x18).wrapping_add(index.wrapping_mul(4)));
            let pool = allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, pool, copy)
            );
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(me + 0x1c) {
                break;
            }
        }
    }
    let pool = allocator(e);
    let capacity = e.mem.u32(me + 0x20);
    e.mem.set_u32(me + 0x1c, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let data = e.mem.u32(me + 0x18);
        e.vcall(pool, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x20, 0x8000_0000);
    let second = me + 0xc;
    let pool = allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![second, pool]);
    e.call(NO_OP_DESTRUCTOR, &args![second]);
    let pool = allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![this, pool]);
    e.call(NO_OP_DESTRUCTOR, &args![this]);
}

// Typed from 00e02de0
pub fn hk_platform_object_writer_cache_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for map in [me, me + 0xc] {
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let pool = allocator(e);
        e.call(MAP_RESERVE, &args![map, pool, 0u32]);
    }
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, 0);
    e.mem.set_u32(me + 0x20, 0x8000_0000);
    this
}
