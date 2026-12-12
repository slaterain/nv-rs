use super::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_BOX_FILL: u32 = 0x0104_da48;
const SIGN_MASK: u32 = 0x010c_44d0;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn store_center_and_extents(e: &mut Engine, shape: u32, low: Vec4, high: Vec4) {
    let factors = load_vec(e, HALF_FACTORS);
    let center = zip_with(zip_with(high, low, |h, l| h + l), factors, |s, f| s * f);
    store_vec(e, shape + 0xa0, center);
    let extents = zip_with(zip_with(high, low, |h, l| h - l), factors, |s, f| s * f);
    store_vec(e, shape + 0x90, extents);
}

const HALF_FACTORS: u32 = 0x010c_71d0;
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const EXTENDED_MESH_SHAPE_TYPE: u32 = 0xe;
const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
fn copy_source_subpart(e: &mut Engine, origin: u32, target: u32) {
    for (from, to) in [
        (0x1c, 0x14),
        (0x20, 0x04),
        (0x28, 0x0c),
        (0x00, 0x18),
        (0x04, 0x1c),
        (0x08, 0x20),
        (0x0c, 0x40),
        (0x14, 0x44),
        (0x34, 0x4c),
    ] {
        let word = e.mem.u32(origin + from);
        e.mem.set_u32(target + to, word);
    }
    let half = e.mem.u16(origin + 0x24);
    e.mem.set_u16(target + 8, half);
    let byte = e.mem.u8(origin + 0x11);
    e.mem.set_u8(target + 1, byte);
    let half = e.mem.u16(origin + 0x2c);
    e.mem.set_u16(target + 2, half);
    let half = e.mem.u16(origin + 0x30);
    e.mem.set_u16(target + 0xa, half);
    let byte = e.mem.u8(origin + 0x10);
    e.mem.set_u8(target + 0x48, byte);
    for lane in 0..4 {
        e.mem.set_u32(target + 0x30 + 4 * lane, 0);
    }
    let byte = e.mem.u8(origin + 0x18);
    e.mem.set_u8(target + 0x49, byte);
}
fn init_extended_mesh_shape(e: &mut Engine, me: u32) {
    e.mem.set_u32(me, EXTENDED_MESH_SHAPE_VTABLE);
    e.mem.set_u32(me + 0x10, EXTENDED_MESH_CONTAINER_VTABLE);
    e.mem.set_u8(me + 0x20, 0);
    e.mem.set_u8(me + 0x21, 1);
    e.mem.set_u16(me + 0x28, 0);
    e.mem.set_u32(me + 0x2c, 0);
    e.mem.set_u32(me + 0x24, 0);
    e.mem.set_u32(me + 0x30, 0);
    e.mem.set_u8(me + 0x69, 0);
    e.mem.set_u32(me + 0x70, 0);
    e.mem.set_u16(me + 0x22, 0);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x50 + 4 * lane, 0);
    }
    e.mem.set_u16(me + 0x2a, 1);
    for array in [0xb4, 0xc0, 0xcc] {
        e.mem.set_u32(me + array, 0);
        e.mem.set_u32(me + array + 4, 0);
        e.mem.set_u32(me + array + 8, 0x8000_0000);
    }
}
fn init_triangles_subpart(e: &mut Engine, at: u32) {
    e.mem.set_u16(at + 8, 0);
    e.mem.set_u16(at + 2, 0);
    e.mem.set_u8(at, 0);
    e.mem.set_u8(at + 1, 1);
    e.mem.set_u16(at + 0xa, 1);
    e.mem.set_u32(at + 0xc, 0);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u8(at + 0x49, 0);
    for lane in 0..4 {
        e.mem.set_u32(at + 0x30 + 4 * lane, 0);
    }
    e.mem.set_u32(at + 0x50, 0);
}
fn reserve_for(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let grown = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                grown,
                element_size as i32
            )
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const EXTENDED_MESH_CONTAINER_VTABLE: u32 = 0x010d_0ea8;
const EXTENDED_MESH_SHAPE_VTABLE: u32 = 0x010d_0ecc;
// Typed from 00d55950
pub fn recalc_aabb_extents(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let radius = [e.mem.f32(me + 0xe4); 4];
    let fill = e.mem.u32(EMPTY_BOX_FILL);
    let mut low = [f32::from_bits(fill); 4];
    let mut high: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
                ^ fill,
        )
    });
    if 0 < e.mem.i32(me + 0xb8) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xb4).wrapping_add(offset);
            let (corner_low, corner_high) = e.with_stack(0x20, |e, out| {
                e.call(0x00d5_5680, &args![subpart, me + 0x80, out.addr()]);
                (load_vec(e, out.addr()), load_vec(e, out.addr() + 0x10))
            });
            let new_low = zip_with(corner_low, radius, |c, r| c - r);
            let new_high = zip_with(corner_high, radius, |c, r| c + r);
            low = zip_with(low, new_low, minps);
            high = zip_with(high, new_high, maxps);
            done += 1;
            offset = offset.wrapping_add(0x60);
            if done >= e.mem.i32(me + 0xb8) {
                break;
            }
        }
    }
    if 0 < e.mem.i32(me + 0xc4) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xc0).wrapping_add(offset);
            let (box_low, box_high) = e.with_stack(0x20, |e, out| {
                typed_call!(FAMILY,0x00d5_58b0, crate::havok::dispatch_ops::hkpextendedmeshshape::boxes_the_children_with_the_subpart_transform(e, out.addr(), subpart));
                (load_vec(e, out.addr()), load_vec(e, out.addr() + 0x10))
            });
            low = zip_with(low, box_low, minps);
            high = zip_with(high, box_high, maxps);
            offset = offset.wrapping_add(0x40);
            done += 1;
            if done >= e.mem.i32(me + 0xc4) {
                break;
            }
        }
    }
    store_center_and_extents(e, me, low, high);
}

// Typed from 00d563a0
pub fn add_triangles_subpart(e: &mut Engine, this: Ptr, subpart: u32) {
    let me = this.addr();
    let added = typed_call!(
        FAMILY,
        0x00d5_62f0,
        crate::havok::dispatch_ops::hkpextendedmeshshape::expand_one_triangle_subparts(e, this)
    );
    typed_call!(FAMILY,0x00d4_abf0, crate::havok::vector_ops::hkpstorageextendedmeshshape::the_subpart_header_copy_skips_the_middle_words(e, Ptr::new(added), Ptr::new(subpart)));
    let center = load_vec(e, me + 0xa0);
    let extents = load_vec(e, me + 0x90);
    let old_low = zip_with(center, extents, |c, h| c - h);
    let old_high = zip_with(extents, center, |h, c| h + c);
    let (corner_low, corner_high) = e.with_stack(0x20, |e, out| {
        e.call(0x00d5_5680, &args![added, me + 0x80, out.addr()]);
        (load_vec(e, out.addr()), load_vec(e, out.addr() + 0x10))
    });
    let radius = [e.mem.f32(me + 0xe4); 4];
    let new_high = zip_with(corner_high, radius, |c, r| c + r);
    let new_low = zip_with(corner_low, radius, |c, r| c - r);
    let low = zip_with(old_low, new_low, minps);
    let high = zip_with(old_high, new_high, maxps);
    store_center_and_extents(e, me, low, high);
    let last = e.mem.u32(me + 0xb8).wrapping_sub(1);
    let children = typed_call!(
        FAMILY,
        0x00d5_6160,
        crate::havok::service_ops::hkpextendedmeshshape::get_num_child_shapes_in_triangles_subpart(
            e, this, subpart, last
        )
    );
    let total = e.mem.u32(me + 0xe0);
    e.mem
        .set_u32(me + 0xe0, total.wrapping_add(children as u32));
}

// Typed from 00d56ab0
pub fn hkp_extended_mesh_shape_construct_ov2(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let me = this.addr();
    e.call(
        SHAPE_COLLECTION_CONSTRUCT,
        &args![me, EXTENDED_MESH_SHAPE_TYPE, 1u32],
    );
    init_extended_mesh_shape(e, me);
    let triangles = me + 0xb4;
    for lane in 0..4 {
        let word = e.mem.u32(source + 0x20 + 4 * lane);
        e.mem.set_u32(me + 0x80 + 4 * lane, word);
    }
    let radius = x87_quiet(e.mem.f32(source + 0x50));
    e.mem.set_f32(me + 0xe4, radius);
    let key_bits = e.mem.u32(source + 0x30);
    e.mem.set_u32(me + 0xb0, key_bits);
    let welding_type = e.mem.u8(source + 0x4c);
    e.mem.set_u8(me + 0xd8, welding_type);
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(me + 0xd4);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    let welding_count = e.mem.i32(source + 0x44);
    if capacity < welding_count {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(me + 0xcc);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(2)],
            );
        }
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem
                .set_u32(size.addr(), (welding_count as u32).wrapping_mul(2));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(me + 0xcc, block);
        e.mem.set_i32(me + 0xd4, granted / 2);
    }
    e.mem.set_i32(me + 0xd0, welding_count);
    let destination = e.mem.u32(me + 0xcc);
    let origin = e.mem.u32(source + 0x40);
    for index in 0..welding_count.max(0) as u32 {
        let word = e.mem.u16(origin.wrapping_add(2 * index));
        e.mem.set_u16(destination.wrapping_add(2 * index), word);
    }
    let subparts = e.mem.i32(source + 0x38);
    if subparts == 1 {
        e.mem.set_u32(triangles, me + 0x20);
        e.mem.set_u32(triangles + 4, 1);
        e.mem.set_u32(triangles + 8, 0x8000_0001);
    } else {
        let allocator = router_allocator(e);
        reserve_for(e, allocator, triangles, subparts, 0x60);
        let size = e.mem.u32(triangles + 4);
        let mut at = size.wrapping_mul(0x60).wrapping_add(e.mem.u32(triangles));
        for _ in 0..subparts.wrapping_sub(size as i32).max(0) {
            if at != 0 {
                init_triangles_subpart(e, at);
            }
            at = at.wrapping_add(0x60);
        }
        e.mem.set_i32(triangles + 4, subparts);
    }
    e.mem.set_u32(me + 0xdc, 0);
    for index in 0..e.mem.i32(source + 0x38).max(0) as u32 {
        let origin = e.mem.u32(source + 0x34).wrapping_add(index * 0x38);
        let target = e.mem.u32(triangles).wrapping_add(index * 0x60);
        copy_source_subpart(e, origin, target);
    }
    typed_call!(
        FAMILY,
        0x00d5_5950,
        crate::havok::link_ops::hkpextendedmeshshape::recalc_aabb_extents(e, this)
    );
    let children = typed_call!(
        FAMILY,
        0x00d1_f1e0,
        crate::havok::object_ops::hkpshapecontainer::hkp_shape_container_get_num_child_shapes(
            e,
            Ptr::new(me + 0x10)
        )
    ) as u32;
    e.mem.set_u32(me + 0xe0, children);
    this
}
