use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
fn empty_aabb(e: &mut Engine, aabb: u32) {
    let fill = e.mem.u32(EMPTY_BOX_FILL);
    for lane in 0..4 {
        e.mem.set_u32(aabb + 4 * lane, fill);
    }
    for lane in 0..4 {
        let mask = e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(aabb + 0x10 + 4 * lane, mask ^ fill);
    }
}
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
const EMPTY_BOX_FILL: u32 = 0x0104_da48;
const FOURTH_LANE: u32 = 0x0101_1d78;
const SIGN_MASK: u32 = 0x010c_44d0;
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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const TOLERANCE: u32 = 0x0101_7d00;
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
// Typed from 00d55680
pub fn boxes_the_triangles_of_every_index_width(
    e: &mut Engine,
    subpart: u32,
    scale: u32,
    aabb: u32,
) {
    empty_aabb(e, aabb);
    let mut triangle = 0i32;
    if 0 < e.mem.i32(subpart + 0x14) {
        loop {
            let stride = e.mem.u32(subpart + 0x1c);
            let vertices = e.mem.u32(subpart + 0x18);
            let record = e
                .mem
                .u32(subpart + 0x44)
                .wrapping_mul(triangle as u32)
                .wrapping_add(e.mem.u32(subpart + 0x40));
            let [first, second, third] = match e.mem.i8(subpart + 0x48) {
                1 => [
                    u32::from(e.mem.u8(record)),
                    u32::from(e.mem.u8(record + 1)),
                    u32::from(e.mem.u8(record + 2)),
                ],
                2 => [
                    u32::from(e.mem.u16(record)),
                    u32::from(e.mem.u16(record + 2)),
                    u32::from(e.mem.u16(record + 4)),
                ],
                _ => [
                    e.mem.u32(record),
                    e.mem.u32(record + 4),
                    e.mem.u32(record + 8),
                ],
            };
            let corner = |index: u32| index.wrapping_mul(stride).wrapping_add(vertices);
            grow_by_scaled_corner(e, corner(first), scale, IDENTITY_TRANSFORM, aabb);
            grow_by_scaled_corner(e, corner(second), scale, IDENTITY_TRANSFORM, aabb);
            grow_by_scaled_corner(e, scale, corner(third), IDENTITY_TRANSFORM, aabb);
            triangle += 1;
            if triangle >= e.mem.i32(subpart + 0x14) {
                break;
            }
        }
    }
}

// Typed from 00d56660
pub fn shapes_subpart_construct(
    e: &mut Engine,
    this: Ptr,
    shapes: u32,
    count: i32,
    transform: u32,
) -> Ptr {
    let me = this.addr();
    init_shapes_subpart(e, me);
    typed_call!(
        FAMILY,
        0x00cb_26e0,
        crate::havok::link_ops::hkquaternion::hk_quaternion_set(
            e,
            Ptr::new(me + 0x20),
            Ptr::new(transform)
        )
    );
    for lane in 0..4 {
        let word = e.mem.u32(transform + 0x30 + 4 * lane);
        e.mem.set_u32(me + 0x30 + 4 * lane, word);
    }
    append_child_shapes(e, me, shapes, count);
    let differs = u32::from(translation_differs(e, me + 0x30));
    let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE));
    let rotation_is_identity = e.with_stack(4, |e, result| {
        let answered = typed_call!(
            FAMILY,
            0x00cd_4e00,
            crate::havok::maths::matrix_approximately_equal(
                e,
                Ptr::new(transform),
                result,
                Ptr::new(IDENTITY_TRANSFORM),
                f32::from_bits(tolerance)
            )
        )
        .addr();
        e.mem.u8(answered) != 0
    });
    let rotated = if rotation_is_identity { 0 } else { 2 };
    e.mem.set_u32(me + 0x3c, differs | rotated | 0x3f00_0000);
    this
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
