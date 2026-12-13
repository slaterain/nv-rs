use super::layouts::HkpGskCache;
use engine_core::prelude::*;
const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const SLOT_DIMENSIONS: u32 = 0x2c;
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
fn load(e: &Engine, at: u32) -> Vec4 {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn pack_max_dims(dim_a: i32, dim_b: i32) -> u8 {
    let clamp = |dim: i32| if dim > 3 { 0xf } else { dim };
    ((clamp(dim_a)).to_le_bytes()[0] & 0xf) | ((clamp(dim_b)).to_le_bytes()[0] << 4)
}
fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}
fn transform_point(vertex: Vec4, rows: [Vec4; 3], translation: Vec4) -> Vec4 {
    let mut result = [0.0; 4];
    for (lane, slot) in result.iter_mut().enumerate() {
        let yx = vertex[1] * rows[1][lane] + vertex[0] * rows[0][lane];
        let zt = vertex[2] * rows[2][lane] + translation[lane];
        *slot = yx + zt;
    }
    result
}
fn zip(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2]), f(a[3], b[3])]
}
type Vec4 = [f32; 4];
// Typed from 00dafcd0
pub fn hkp_gsk_cache_init(
    e: &mut Engine,
    this: Ptr<HkpGskCache>,
    shape_a: Ptr,
    shape_b: Ptr,
    transform: Ptr,
) {
    // The stack frame of the exe, at the same offsets.
    e.with_stack(0x70, |e, frame| {
        let base = frame.addr();
        let ids = base + 0xc;
        let direction_a = base + 0x10;
        let support_a = base + 0x20;
        let vertex_b = base + 0x30;
        let vertex_a = base + 0x40;
        let work = base + 0x50;
        let support_b = base + 0x60;

        e.vcall(
            shape_a.addr(),
            SLOT_CONVERT_VERTEX_IDS,
            &args![ids, 1u32, vertex_a],
        );
        e.vcall(
            shape_b.addr(),
            SLOT_CONVERT_VERTEX_IDS,
            &args![ids, 1u32, vertex_b],
        );
        let rows = [
            load(e, transform.addr()),
            load(e, transform.addr() + 0x10),
            load(e, transform.addr() + 0x20),
        ];
        let translation = load(e, transform.addr() + 0x30);
        let b_in_a = transform_point(load(e, vertex_b), rows, translation);
        let a = load(e, vertex_a);
        store(e, work, b_in_a);
        store(e, direction_a, zip(b_in_a, a, |x, y| x - y));
        e.vcall(
            shape_a.addr(),
            SLOT_SUPPORTING_VERTEX,
            &args![direction_a, support_a],
        );

        let support = load(e, support_a);
        let difference = zip(load(e, work), support, |x, y| x - y);
        let rows = [
            load(e, transform.addr()),
            load(e, transform.addr() + 0x10),
            load(e, transform.addr() + 0x20),
        ];
        // The columns of the rotation (the transposed rows), with the fourth lane the code's
        // shuffles leave: (a0, b0, c0, c1), (a1, b1, c1, c3), (a2, b2, c2, c3).
        let [r0, r1, r2] = rows;
        let columns = [
            [r0[0], r1[0], r2[0], r2[1]],
            [r0[1], r1[1], r2[1], r2[3]],
            [r0[2], r1[2], r2[2], r2[3]],
        ];
        let mut back = [0.0f32; 4];
        for (lane, slot) in back.iter_mut().enumerate() {
            let yx = difference[1] * columns[1][lane] + difference[0] * columns[0][lane];
            *slot = yx + difference[2] * columns[2][lane];
        }
        // XORPS with the sign mask: negate every lane.
        let negated = back.map(|lane| f32::from_bits(lane.to_bits() ^ 0x8000_0000));
        store(e, work, negated);
        e.vcall(
            shape_b.addr(),
            SLOT_SUPPORTING_VERTEX,
            &args![work, support_b],
        );

        let id_b = e.mem.u16(support_b + 0xc);
        let id_a = e.mem.u16(support_a + 0xc);
        e.set(this, HkpGskCache::m_vertices_1, id_b);
        e.set(this, HkpGskCache::m_vertices_0, id_a);
        e.set(this, HkpGskCache::m_vertices_3, 0);
        e.set(this, HkpGskCache::m_vertices_2, 0);
        e.set(this, HkpGskCache::m_dimA, 1);
        e.set(this, HkpGskCache::m_dimB, 1);
        let dim_a = e.vcall(shape_a.addr(), SLOT_DIMENSIONS, &args![]).i32();
        let dim_b = e.vcall(shape_b.addr(), SLOT_DIMENSIONS, &args![]).i32();
        e.set(this, HkpGskCache::m_maxDims, pack_max_dims(dim_a, dim_b));
        e.set(this, HkpGskCache::m_gskFlags, 0);
    });
}
