use super::layouts::HkpTriangleShape;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const TRIANGLE_CLASS_RECORD: u32 = 0x0126_8940;
const VERTEX_A: u32 = 0x20;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const ONE_THIRD: u32 = 0x0106_c2e0;
const VERTEX_B: u32 = 0x30;
const VERTEX_C: u32 = 0x40;

const EXTRUSION: u32 = 0x50;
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
// Typed from 00d1fee0
pub fn hkp_triangle_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    collector: u32,
    _unused: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            Ptr::new(collector),
            Ptr::new(TRIANGLE_CLASS_RECORD)
        )
    );
}

// Typed from 00d1ff10
pub fn hkp_triangle_shape_get_num_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
) -> u32 {
    (e.get(this, HkpTriangleShape::m_isExtruded) as u32 + 1) * 3
}

// Typed from 00d1ff20
pub fn hkp_triangle_shape_get_first_vertex(e: &mut Engine, this: Ptr<HkpTriangleShape>, out: Ptr) {
    copy_vec(e, this.addr() + VERTEX_A, out.addr());
}

// Typed from 00d1ff40
pub fn hkp_triangle_shape_get_centre_impl(e: &mut Engine, this: Ptr<HkpTriangleShape>, out: Ptr) {
    let a = load_vec(e, this.addr() + VERTEX_A);
    let b = load_vec(e, this.addr() + VERTEX_B);
    let first = zip_with(b, a, |p, q| p + q);
    store_vec(e, out.addr(), first);
    let c = load_vec(e, this.addr() + VERTEX_C);
    let second = zip_with(c, first, |p, q| p + q);
    store_vec(e, out.addr(), second);
    let third: f32 = e.global(ONE_THIRD);
    store_vec(e, out.addr(), second.map(|lane| third * lane));
}

// Typed from 00d20050
pub fn hkp_triangle_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let me = this.addr();
    let radius = e.get(this, HkpTriangleShape::m_radius);
    let margin = crate::native::to_float(radius as f64 + tolerance as f64);
    let corners = e.with_stack(0x30, |e, scratch| {
        for (index, vertex) in [VERTEX_A, VERTEX_B, VERTEX_C].into_iter().enumerate() {
            let target =
                scratch.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word");
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(target),
                    transform,
                    Ptr::new(me + vertex)
                )
            );
        }
        std::array::from_fn::<Vec4, 3, _>(|index| {
            load_vec(
                e,
                scratch.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word"),
            )
        })
    });
    let extrusion = load_vec(e, me + EXTRUSION);
    let highest = zip_with(zip_with(corners[0], corners[1], maxps), corners[2], maxps);
    let lowest = zip_with(zip_with(corners[0], corners[1], minps), corners[2], minps);
    let lowest = zip_with(lowest, zip_with(extrusion, lowest, |p, q| p + q), minps);
    let highest = zip_with(highest, zip_with(extrusion, highest, |p, q| p + q), maxps);
    store_vec(e, out.addr(), lowest.map(|lane| lane - margin));
    store_vec(e, out.addr() + 0x10, highest.map(|lane| lane + margin));
}
