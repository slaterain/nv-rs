use super::layouts::HkpExtendedMeshShape;
use super::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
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
const EMPTY_BOX_FILL: u32 = 0x0104_da48;
const SIGN_MASK: u32 = 0x010c_44d0;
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
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn convex_child(e: &mut Engine, local: u32, child: u32, out: Ptr) -> Ptr {
    let list = e.mem.u32(local + 0x14);
    let shape = e.mem.u32(list.wrapping_add(child.wrapping_mul(4)));
    let kind = e.mem.u32(local + 0x3c) & 0xc0ff_ffff;
    if kind == 0 {
        return Ptr::new(shape);
    }
    if kind == 1 {
        if out.is_null() {
            return Ptr::NULL;
        }
        let radius = x87_quiet(e.mem.f32(shape + 0x10)).to_bits();
        typed_call!(
            FAMILY,
            0x00c9_e340,
            crate::havok::sdk::hkpconvexshape::hkp_convex_transform_shape_base_ctor(
                e,
                out,
                0xbu32,
                f32::from_bits(radius),
                Ptr::new(shape),
                0u32
            )
        );
        for lane in 0..4 {
            let word = e.mem.u32(local + 0x30 + 4 * lane) & e.mem.u32(LANE_MASK + 4 * lane);
            e.mem.set_u32(out.addr() + 0x20 + 4 * lane, word);
        }
        e.mem.set_u32(out.addr(), CONVEX_TRANSFORM_VTABLE);
        e.mem.set_u32(out.addr() + 0x1c, 0);
        return out;
    }
    e.with_stack(0x40, |e, transform| {
        for lane in 0..4 {
            let word = e.mem.u32(local + 0x30 + 4 * lane);
            e.mem.set_u32(transform.addr() + 0x30 + 4 * lane, word);
        }
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, transform, Ptr::new(local + 0x20))
        );
        if out.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(
                e.call(CONVEX_TRANSFORM, &args![out, shape, transform, 0u32])
                    .u32(),
            )
        }
    })
}
fn fill_triangle(
    e: &mut Engine,
    shape: Ptr<HkpExtendedMeshShape>,
    subpart: u32,
    child: u32,
    out: u32,
) {
    let vertices = e.mem.u32(subpart + 0x18);
    let vertex_stride = e.mem.u32(subpart + 0x1c);
    let record = e
        .mem
        .u32(subpart + 0x44)
        .wrapping_mul(child)
        .wrapping_add(e.mem.u32(subpart + 0x40));
    let selector = i32::from(e.mem.u8(subpart + 0x49) as i8) & (child as i32);
    let index_type = i32::from(e.mem.u8(subpart + 0x48) as i8);
    let indices = read_triangle_indices(e, index_type, record, selector);

    e.mem.set_u16(out + 6, 1);
    let radius = x87_quiet_bits(e.mem.u32(TRIANGLE_RADIUS));
    e.mem.set_u32(out + 0x10, radius);
    e.mem.set_u32(out + 8, 0);
    e.mem.set_u32(out + 0xc, TRIANGLE_TYPE);
    e.mem.set_u32(out, TRIANGLE_VTABLE);
    e.mem.set_u16(out + 0x14, 0);
    e.mem.set_u8(out + 0x16, 6);
    for lane in 0..4 {
        e.mem.set_u32(out + 0x50 + 4 * lane, 0);
    }
    e.mem.set_u8(out + 0x17, 0);
    let welding_type = e.get(shape, HkpExtendedMeshShape::m_weldingType);
    e.mem.set_u8(out + 0x16, welding_type);
    let shape_radius = x87_quiet_bits(e.get(shape, HkpExtendedMeshShape::m_radius));
    e.mem.set_u32(out + 0x10, shape_radius);

    let extrusion: [f32; 4] = std::array::from_fn(|lane| {
        e.mem
            .f32(subpart + 0x30 + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let squares = extrusion.map(|lane| lane * lane);
    let length = squares[2] + (squares[1] + squares[0]);
    e.mem.set_u32(out + 0xc, TRIANGLE_TYPE);
    e.mem.set_u8(out + 0x17, u8::from(0.0 < length));
    for lane in 0..4 {
        let word = e.mem.u32(subpart + 0x30 + 4 * lane);
        e.mem.set_u32(out + 0x50 + 4 * lane, word);
    }

    let welding = if e.get(shape, HkpExtendedMeshShape::m_weldingInfoSize) == 0 {
        0
    } else {
        let first = e.mem.u32(subpart + 0x4c).wrapping_add(child);
        let data = e.get(shape, HkpExtendedMeshShape::m_weldingInfoData);
        e.mem.u16(data.wrapping_add(first.wrapping_mul(2)))
    };
    e.mem.set_u16(out + 0x14, welding);

    let scale: [f32; 4] = std::array::from_fn(|lane| {
        e.mem
            .f32(shape.addr() + 0x80 + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    e.with_stack(0x20, |e, scratch| {
        let stale = e.mem.f32(scratch.addr() + 0xc);
        for (slot, index) in indices.into_iter().enumerate() {
            let address = index.wrapping_mul(vertex_stride).wrapping_add(vertices);
            let mut vertex = [0.0f32; 4];
            for (lane, value) in vertex.iter_mut().take(3).enumerate() {
                let bits = x87_quiet_bits(
                    e.mem
                        .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
                );
                *value = f32::from_bits(bits);
            }
            vertex[3] = stale;
            for (lane, value) in vertex.iter().enumerate() {
                e.mem.set_f32(
                    out + 0x20
                        + 0x10 * u32::try_from(slot).expect("index fits in a game word")
                        + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    value * scale[lane],
                );
            }
        }
    });
}
fn shape_of(container: Ptr) -> Ptr<HkpExtendedMeshShape> {
    Ptr::new(container.addr().wrapping_sub(0x10))
}
fn split_key(bits: u32, key: u32) -> (u32, u32) {
    (
        (key & 0x7fff_ffff) >> (32u32.wrapping_sub(bits) & 31),
        (0xffff_ffffu32 >> (bits & 31)) & key,
    )
}
const CONVEX_TRANSFORM: u32 = 0x00d5_d7a0;
const CONVEX_TRANSFORM_VTABLE: u32 = 0x010d_0e5c;
const LANE_MASK: u32 = 0x010c_4c10;
const TRIANGLE_RADIUS: u32 = 0x011b_153c;
const TRIANGLE_TYPE: u32 = 3;
const TRIANGLE_VTABLE: u32 = 0x010c_749c;
fn read_triangle_indices(e: &Engine, index_type: i32, record: u32, selector: i32) -> [u32; 3] {
    let second = i32::from(i16::from_le_bytes(
        selector.wrapping_add(1).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    )) as u32;
    let third = i32::from(i16::from_le_bytes(
        (selector ^ 1).wrapping_add(1).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    )) as u32;
    match index_type {
        1 => [
            u32::from(e.mem.u8(record)),
            u32::from(e.mem.u8(record.wrapping_add(second))),
            u32::from(e.mem.u8(record.wrapping_add(third))),
        ],
        2 => [
            u32::from(e.mem.u16(record)),
            u32::from(e.mem.u16(record.wrapping_add(second.wrapping_mul(2)))),
            u32::from(e.mem.u16(record.wrapping_add(third.wrapping_mul(2)))),
        ],
        3 => [
            e.mem.u32(record),
            e.mem.u32(record.wrapping_add(second.wrapping_mul(4))),
            e.mem.u32(record.wrapping_add(third.wrapping_mul(4))),
        ],
        _ => [0, 0, 0],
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
const TOLERANCE: u32 = 0x0101_7d00;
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
const ZERO_TRANSLATION: u32 = 0x0126_7e30;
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
const EXTENDED_MESH_SHAPE_TYPE: u32 = 0xe;
const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;
const INITIAL_SCALING: u32 = 0x0101_2068;
const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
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
const EXTENDED_MESH_CONTAINER_VTABLE: u32 = 0x010d_0ea8;
const EXTENDED_MESH_SHAPE_VTABLE: u32 = 0x010d_0ecc;
// Typed from 00d55520
pub fn get_num_child_shapes_in_shapes_subpart(e: &mut Engine, part: u32) -> u32 {
    e.mem.u32(part + 0x18)
}

// Typed from 00d558b0
pub fn boxes_the_children_with_the_subpart_transform(e: &mut Engine, aabb: u32, subpart: u32) {
    empty_aabb(e, aabb);
    e.with_stack(0x60, |e, scratch| {
        let transform = scratch.addr();
        let child_box = transform + 0x40;
        for lane in 0..4 {
            let word = e.mem.u32(subpart + 0x30 + 4 * lane);
            e.mem.set_u32(transform + 0x30 + 4 * lane, word);
        }
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                Ptr::new(transform),
                Ptr::new(subpart + 0x20)
            )
        );
        let mut child = 0i32;
        if 0 < e.mem.i32(subpart + 0x18) {
            loop {
                let list = e.mem.u32(subpart + 0x14);
                let shape = e.mem.u32(list.wrapping_add((child as u32).wrapping_mul(4)));
                e.vcall(shape, 0x1c, &args![transform, 0u32, child_box]);
                let low = load_vec(e, child_box);
                let high = load_vec(e, child_box + 0x10);
                grow_aabb(e, aabb, low, high);
                child += 1;
                if child >= e.mem.i32(subpart + 0x18) {
                    break;
                }
            }
        }
    });
}

// Typed from 00d55ce0
pub fn get_child_shape(e: &mut Engine, this: Ptr, key: u32, out: Ptr) -> Ptr {
    let shape = shape_of(this);
    let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (index, child) = split_key(bits, key);
    if (key as i32) >= 0 {
        return e.with_stack(0x60, |e, local| {
            let subpart = if e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize) == 1 {
                this.addr() + 0x10
            } else {
                let array = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsData);
                typed_call!(
                    FAMILY,
                    0x00d5_7090,
                    crate::havok::sdk::hkpextendedmeshshape::copy_functions_copy_the_subpart_words(
                        e,
                        local.addr(),
                        index.wrapping_mul(0x60).wrapping_add(array)
                    )
                );
                local.addr()
            };
            fill_triangle(e, shape, subpart, child, out.addr());
            out
        });
    }
    e.with_stack(0x40, |e, local| {
        let array = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsData);
        typed_call!(
            FAMILY,
            0x00d5_70d0,
            crate::havok::state_ops::hkpextendedmeshshape::copy_functions_copy_the_subpart_words(
                e,
                local.addr(),
                (index << 6).wrapping_add(array)
            )
        );
        convex_child(e, local.addr(), child, out)
    })
}

// Typed from 00d562f0
pub fn expand_one_triangle_subparts(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0xb8) == 0 {
        e.mem.set_u32(me + 0xb4, me + 0x20);
        e.mem.set_u32(me + 0xb8, 1);
        e.mem.set_u32(me + 0xbc, 0x8000_0001);
        return me + 0x20;
    }
    let array = me + 0xb4;
    let allocator = router_allocator(e);
    let size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, size.wrapping_add(1), 0x60);
    let at = e
        .mem
        .u32(array + 4)
        .wrapping_mul(0x60)
        .wrapping_add(e.mem.u32(array));
    if at != 0 {
        init_triangles_subpart(e, at);
    }
    let count = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
    (size as u32)
        .wrapping_mul(0x60)
        .wrapping_add(e.mem.u32(array))
}

// Typed from 00d56470
pub fn sets_the_transform_kind_from_translation_and_angle(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let me = this.addr();
    if flag == 0 {
        return this;
    }
    let differs = u32::from(translation_differs(e, me + 0x30));
    let angle = typed_call!(
        FAMILY,
        0x00c7_4c20,
        crate::havok::maths::quaternion_angle(e, Ptr::new(me + 0x20))
    );
    let rotated = if angle < e.mem.f32(TOLERANCE) { 0 } else { 2 };
    e.mem.set_u32(me + 0x3c, rotated | differs | 0x3f00_0000);
    this
}

// Typed from 00d56880
pub fn appends_a_default_convex_subpart(e: &mut Engine, this: Ptr) -> u32 {
    let array = this.addr() + 0xc0;
    let allocator = router_allocator(e);
    let size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, size.wrapping_add(1), 0x40);
    let at = (e.mem.u32(array + 4) << 6).wrapping_add(e.mem.u32(array));
    if at != 0 {
        init_shapes_subpart(e, at);
    }
    let count = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
    ((size as u32) << 6).wrapping_add(e.mem.u32(array))
}

// Typed from 00d569c0
pub fn hkp_extended_mesh_shape_construct(
    e: &mut Engine,
    this: Ptr,
    radius: f32,
    key_bits: u32,
) -> Ptr {
    let me = this.addr();
    e.call(
        SHAPE_COLLECTION_CONSTRUCT,
        &args![me, EXTENDED_MESH_SHAPE_TYPE, 1u32],
    );
    init_extended_mesh_shape(e, me);
    e.mem.set_f32(me + 0xe4, x87_quiet(radius));
    let scaling = e.mem.u32(INITIAL_SCALING);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x80 + 4 * lane, scaling);
    }
    let half_extents = e.mem.u32(INITIAL_HALF_EXTENTS);
    e.mem.set_u32(me + 0xdc, 0);
    e.mem.set_u32(me + 0xe0, 0);
    e.mem.set_u32(me + 0xb0, key_bits);
    e.mem.set_u8(me + 0xd8, 6);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x90 + 4 * lane, half_extents);
    }
    for lane in 0..4 {
        e.mem.set_u32(me + 0xa0 + 4 * lane, 0);
    }
    this
}
