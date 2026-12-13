use super::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn grow_by_scaled_corner(e: &mut Engine, first: u32, second: u32, transform: u32, aabb: u32) {
    let products: [f32; 3] = std::array::from_fn(|lane| {
        let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
        x87_product(e.mem.f32(first + offset), e.mem.f32(second + offset))
    });
    let fourth = e.mem.u32(FOURTH_LANE);
    let moved = e.with_stack(0x20, |e, scratch| {
        let vector = scratch.addr();
        let out = vector + 0x10;
        store_vec(e, vector, [products[0], products[1], products[2], 0.0]);
        e.mem.set_u32(vector + 0xc, fourth);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(out),
                Ptr::new(transform),
                Ptr::new(vector)
            )
        );
        load_vec(e, out)
    });
    grow_aabb(e, aabb, moved, moved);
}
const FOURTH_LANE: u32 = 0x0101_1d78;
fn grow_aabb(e: &mut Engine, aabb: u32, low: Vec4, high: Vec4) {
    let new_low = zip_with(load_vec(e, aabb), low, minps);
    store_vec(e, aabb, new_low);
    let new_high = zip_with(load_vec(e, aabb + 0x10), high, maxps);
    store_vec(e, aabb + 0x10, new_high);
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn x87_product(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(x87_quiet(a)) * x87_m32(b.to_bits())))
}
type Vec4 = [f32; 4];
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

const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
fn append_child_shapes(e: &mut Engine, this: u32, shapes: u32, count: i32) {
    let array = this + 0x14;
    let allocator = router_allocator(e);
    let old_size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, old_size.wrapping_add(count), 4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    for _ in 0..count.max(0) {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
        }
        slot = slot.wrapping_add(4);
    }
    let size = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size.wrapping_add(count));
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((old_size as u32).wrapping_mul(4));
    for index in 0..count.max(0) as u32 {
        let shape = e.mem.u32(shapes + 4 * index);
        if shape != 0 {
            e.call(REFERENCED_OBJECT_ADD, &args![shape]);
        }
        let old = e.mem.u32(slot);
        if old != 0 {
            e.call(REFERENCED_OBJECT_RELEASE, &args![old]);
        }
        e.mem.set_u32(slot, shape);
        slot = slot.wrapping_add(4);
    }
}
fn init_shapes_subpart(e: &mut Engine, this: u32) {
    e.mem.set_u8(this, 1);
    e.mem.set_u8(this + 1, 1);
    e.mem.set_u16(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u16(this + 2, 0);
    e.mem.set_u16(this + 0xa, 1);
    e.mem.set_u32(this + 0x14, 0);
    e.mem.set_u32(this + 0x18, 0);
    e.mem.set_u32(this + 0x1c, 0x8000_0000);
}
fn translation_differs(e: &Engine, vector: u32) -> bool {
    let tolerance = e.mem.f32(TOLERANCE);
    (0..3).any(|lane| {
        let difference = e.mem.f32(vector + 4 * lane) - e.mem.f32(ZERO_TRANSLATION + 4 * lane);
        let magnitude = f32::from_bits(difference.to_bits() & e.mem.u32(ABS_MASK + 4 * lane));
        !matches!(
            magnitude.partial_cmp(&tolerance),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    })
}
const ABS_MASK: u32 = 0x0101_7d10;
const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
const TOLERANCE: u32 = 0x0101_7d00;
const ZERO_TRANSLATION: u32 = 0x0126_7e30;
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
// Typed from 00d55600
pub fn grows_the_box_by_the_moved_product(
    e: &mut Engine,
    first: u32,
    second: u32,
    aabb: u32,
    transform: u32,
) {
    grow_by_scaled_corner(e, first, second, transform, aabb);
}

// Typed from 00d56500
pub fn builds_a_translated_convex_subpart(
    e: &mut Engine,
    this: Ptr,
    shapes: u32,
    count: i32,
    translation: u32,
) -> Ptr {
    let me = this.addr();
    init_shapes_subpart(e, me);
    for lane in 0..4 {
        let word = e.mem.u32(translation + 4 * lane);
        e.mem.set_u32(me + 0x30 + 4 * lane, word);
    }
    append_child_shapes(e, me, shapes, count);
    for lane in 0..4 {
        let word = e.mem.u32(IDENTITY_QUATERNION + 4 * lane);
        e.mem.set_u32(me + 0x20 + 4 * lane, word);
    }
    let differs = u32::from(translation_differs(e, translation));
    e.mem.set_u32(me + 0x3c, differs | 0x3f00_0000);
    this
}

// Typed from 00d570d0
pub fn copy_functions_copy_the_subpart_words(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..16 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
