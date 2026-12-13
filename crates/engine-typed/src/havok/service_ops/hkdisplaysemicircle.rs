use super::layouts::HkDisplaySemiCircle;
use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn allocate_geometry_block(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![GEOMETRY_BLOCK_SIZE]).u32();
    if block != 0 {
        for array in [0, 0xc] {
            e.mem.set_u32(block + array, 0);
            e.mem.set_u32(block + array + 4, 0);
            e.mem.set_u32(block + array + 8, 0x8000_0000);
        }
    }
    block
}
const GEOMETRY_BLOCK_SIZE: u32 = 0x18;

// Typed from 00de4c40
pub fn hk_display_semi_circle_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr<HkDisplaySemiCircle>,
    out: Ptr,
    allocator: u32,
) {
    e.with_stack(0xc, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00de_4af0,
            crate::havok::dispatch_ops::hkdisplaysemicircle::hk_display_semi_circle_generate_points(
                e,
                this.cast(),
                Ptr::new(local)
            )
        );
        let array = out.addr();
        let segments = e.get(this, HkDisplaySemiCircle::segments);
        let doubled = segments.wrapping_add(e.get(this, HkDisplaySemiCircle::segments));
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < doubled {
            let new_capacity = doubled.max(capacity.wrapping_add(capacity));
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    new_capacity,
                    0x10u32 as i32
                )
            );
        }
        e.mem.set_u32(array + 4, doubled as u32);
        if e.get(this, HkDisplaySemiCircle::segments) > 0 {
            let mut index = 0i32;
            let mut source = 0u32;
            let mut target = 0u32;
            loop {
                let points = e.mem.u32(local);
                let point = load_vec(e, source.wrapping_add(points));
                let data = e.mem.u32(array);
                store_vec(e, data.wrapping_add(target), point);
                let points = e.mem.u32(local);
                let data = e.mem.u32(array);
                let next = load_vec(e, source.wrapping_add(points).wrapping_add(0x10));
                target = target.wrapping_add(0x10);
                store_vec(e, data.wrapping_add(target), next);
                index = index.wrapping_add(1);
                target = target.wrapping_add(0x10);
                source = source.wrapping_add(0x10);
                if index >= e.get(this, HkDisplaySemiCircle::segments) {
                    break;
                }
            }
        }
        let release = router_allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(16);
            e.vcall(release, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00de4d20
pub fn hk_display_semi_circle_build_geometry(e: &mut Engine, this: Ptr<HkDisplaySemiCircle>) {
    let block = allocate_geometry_block(e);
    e.set(this, HkDisplaySemiCircle::geometry, Ptr::new(block));
    typed_call!(
        FAMILY,
        0x00de_4af0,
        crate::havok::dispatch_ops::hkdisplaysemicircle::hk_display_semi_circle_generate_points(
            e,
            this.cast(),
            Ptr::new(block)
        )
    );
    let geometry = e.get(this, HkDisplaySemiCircle::geometry).addr();
    let allocator = router_allocator(e);
    if e.mem.u32(geometry + 4) == e.mem.u32(geometry + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(geometry),
                0x10u32 as i32
            )
        );
    }
    let size = e.mem.u32(geometry + 4);
    let center = load_vec(e, this.addr() + 0x80);
    let slot = size.wrapping_mul(16).wrapping_add(e.mem.u32(geometry));
    store_vec(e, slot, center);
    e.mem.set_u32(geometry + 4, size.wrapping_add(1));
    let block = e.get(this, HkDisplaySemiCircle::geometry).addr();
    let center_index = e.mem.u32(block + 4).wrapping_sub(1);
    if e.get(this, HkDisplaySemiCircle::segments) > 0 {
        let mut segment = 0u32;
        let mut offset = 0u32;
        loop {
            let block = e.get(this, HkDisplaySemiCircle::geometry).addr();
            let record = e.mem.u32(block + 0xc).wrapping_add(offset);
            e.mem.set_u32(record + 8, segment);
            e.mem.set_u32(record, center_index);
            e.mem.set_u32(record + 4, segment.wrapping_add(1));
            e.mem.set_u32(record + 0xc, 0xffff_ffff);
            segment = segment.wrapping_add(1);
            offset = offset.wrapping_add(0x10);
            if (segment as i32) >= e.get(this, HkDisplaySemiCircle::segments) {
                break;
            }
        }
    }
}
