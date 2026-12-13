use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CONVEX_PIECE: u32 = 0x50;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const PLANE_EQUATIONS: u32 = 0x54;
const RADIUS: u32 = 0x10;
const ROTATED_VERTICES: u32 = 0x40;
const ROTATED_VERTICES_SIZE: u32 = 0x44;
const SHAPE_VTABLE: u32 = 0x010d_0fc4;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const SIGN_MASK: u32 = 0x010c_44d0;
type Vec4 = [f32; 4];

// Typed from 00d59bd0
pub fn hkp_convex_vertices_shape_ctor(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
    planes: Ptr,
    radius: f32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_f32(me + RADIUS, x87_quiet(radius));
    e.mem.set_u32(me + 0xc, 6);
    e.mem.set_u32(me, SHAPE_VTABLE);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + ROTATED_VERTICES, 0);
    e.mem.set_u32(me + ROTATED_VERTICES_SIZE, 0);
    e.mem.set_u32(me + 0x48, EMPTY_CAPACITY);
    e.mem.set_u32(me + CONVEX_PIECE, 0);
    e.mem.set_u32(me + PLANE_EQUATIONS, 0);
    e.mem.set_u32(me + 0x58, 0);
    e.mem.set_u32(me + 0x5c, EMPTY_CAPACITY);
    e.mem.set_u32(me + 0x60, 0);
    let allocator = allocator_of_router(e);
    let capacity_word = e.mem.u32(me + 0x5c);
    let capacity = (capacity_word & CAPACITY_MASK) as i32;
    let wanted = e.mem.i32(planes.addr() + 4);
    if capacity < wanted {
        if capacity_word as i32 >= 0 {
            let data = e.mem.u32(me + PLANE_EQUATIONS);
            e.vcall(allocator, 0x10, &args![data, (capacity as u32) << 4]);
        }
        let (data, granted) = e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), (wanted as u32) << 4);
            let data = e.vcall(allocator, 0xc, &args![cell]).u32();
            (data, e.mem.i32(cell.addr()))
        });
        e.mem.set_u32(me + PLANE_EQUATIONS, data);
        e.mem.set_u32(
            me + 0x5c,
            (granted.wrapping_add((granted >> 31) & 0xf) >> 4) as u32,
        );
    }
    let wanted = e.mem.i32(planes.addr() + 4);
    e.mem.set_u32(me + 0x58, wanted as u32);
    let mut to = e.mem.u32(me + PLANE_EQUATIONS);
    let mut from = e.mem.u32(planes.addr());
    for _ in 0..wanted.max(0) {
        copy_vec(e, from, to);
        from = from.wrapping_add(0x10);
        to = to.wrapping_add(0x10);
    }
    let first = e.mem.u32(vertices.addr());
    let stride = e.mem.u32(vertices.addr() + 8);
    let count = e.mem.i32(vertices.addr() + 4);
    typed_call!(FAMILY,0x00d5_9900, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_copy_vertex_data(e, this, Ptr::new(first), stride, count));
    this
}

// Typed from 00d59cc0
pub fn hkp_convex_vertices_shape_transform_vertices_and_plane_equations(
    e: &mut Engine,
    this: Ptr,
    matrix: Ptr,
) {
    let me = this.addr();
    let count = e.vcall(me, 0x2c, &args![]).u32();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let base = e.mem.u32(router);
    e.mem.set_u32(
        router,
        base.wrapping_add((count << 4).wrapping_add(0x7f) & 0xffff_ff80),
    );
    e.with_stack(12, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, base);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, count | EMPTY_CAPACITY);
        typed_call!(FAMILY,0x00d5_9200, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_get_original_vertices(e, this, Ptr::new(array)));
        let rows: [Vec4; 4] =
            std::array::from_fn(|row| load_vec(e, matrix.addr() + 0x10 * u32::try_from(row).expect("index fits in a game word")));
        let data = e.mem.u32(array);
        let size = e.mem.i32(array + 4);
        // 9db4..9de7: tested only at the bottom, so an empty array still moves the 16 bytes
        // before its data (9da2..9da7 EAX = data + (size - 1) * 16).
        let mut index = size - 1;
        loop {
            let at = data.wrapping_add((index as u32).wrapping_mul(0x10));
            let vertex = load_vec(e, at);
            let moved = std::array::from_fn(|lane| {
                (vertex[1] * rows[1][lane] + vertex[0] * rows[0][lane])
                    + (vertex[2] * rows[2][lane] + rows[3][lane])
            });
            store_vec(e, at, moved);
            index -= 1;
            if index < 0 {
                break;
            }
        }
        typed_call!(FAMILY,0x00d5_9900, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_copy_vertex_data(e, this, Ptr::new(data), 0x10, size));

        let rows: [Vec4; 4] =
            std::array::from_fn(|row| load_vec(e, matrix.addr() + 0x10 * u32::try_from(row).expect("index fits in a game word")));
        let planes = e.mem.u32(me + PLANE_EQUATIONS);
        let plane_count = e.mem.i32(me + 0x58);
        let negated: Vec4 = std::array::from_fn(|lane| {
            f32::from_bits(rows[3][lane].to_bits() ^ e.mem.u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word")))
        });
        let columns: [Vec4; 3] = [
            [rows[0][0], rows[1][0], rows[2][0], rows[2][1]],
            [rows[0][1], rows[1][1], rows[2][1], rows[2][3]],
            [rows[0][2], rows[1][2], rows[2][2], rows[2][3]],
        ];
        let offset: Vec4 = std::array::from_fn(|lane| {
            (negated[1] * columns[1][lane] + negated[0] * columns[0][lane])
                + columns[2][lane] * negated[2]
        });
        e.with_stack(0x30, |e, rotation| {
            for row in 0..3 {
                copy_vec(e, matrix.addr() + 0x10 * row, rotation.addr() + 0x10 * row);
            }
            let mut plane = planes;
            for _ in 0..plane_count.max(1) {
                let normal = load_vec(e, plane);
                let product: Vec4 = std::array::from_fn(|lane| normal[lane] * offset[lane]);
                let distance = (product[2] + normal[3]) + (product[1] + product[0]);
                typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(plane), rotation, Ptr::new(plane)));
                let rotated = load_vec(e, plane);
                store_vec(e, plane, [rotated[0], rotated[1], rotated[2], distance]);
                plane = plane.wrapping_add(0x10);
            }
        });

        // The block goes back to the router's stack allocator; the size is cleared even
        // when the block was replaced.
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, base);
        let allocator = allocator_of_router(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK) << 4],
            );
        }
    });
}
