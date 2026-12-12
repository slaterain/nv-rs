use super::layouts::HkDisplaySemiCircle;
use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const CURRENT: u32 = 0x20;
const ROTATION: u32 = 0x40;
const SCRATCH: u32 = 0x30;
const STEP: u32 = 0x10;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00de4af0
pub fn hk_display_semi_circle_generate_points(
    e: &mut Engine,
    this: Ptr<HkDisplaySemiCircle>,
    out: Ptr,
) {
    let me = this.addr();
    e.with_stack(0x90, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        let start = e.get(this, HkDisplaySemiCircle::startAngle);
        let end = e.get(this, HkDisplaySemiCircle::endAngle);
        let segments = e.get(this, HkDisplaySemiCircle::segments);
        let span = f64::from(x87_quiet(end)) - f64::from(x87_quiet(start));
        let step = crate::native::to_float(span / f64::from(segments));
        e.mem.set_f32(b + STEP, step);
        let start = e.get(this, HkDisplaySemiCircle::startAngle);
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::object_ops::hkrotation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(b + ROTATION),
                me + 0x60,
                x87_quiet(start)
            )
        );
        let radius = e.get(this, HkDisplaySemiCircle::radius);
        let direction = load_vec(e, me + 0x70);
        store_vec(e, b + CURRENT, direction.map(|lane| radius * lane));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(b + CURRENT),
                Ptr::new(b + ROTATION),
                Ptr::new(b + CURRENT)
            )
        );
        let rotated = load_vec(e, b + CURRENT);
        let center = load_vec(e, me + 0x80);
        store_vec(e, b + CURRENT, zip_with(center, rotated, |a, b| a + b));
        let step = e.mem.f32(b + STEP);
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::object_ops::hkrotation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(b + ROTATION),
                me + 0x60,
                x87_quiet(step)
            )
        );
        let wanted = e.get(this, HkDisplaySemiCircle::segments).wrapping_add(2);
        let allocator = router_allocator(e);
        let array = out.addr();
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let new_capacity = wanted.max(capacity.wrapping_add(capacity));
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
        let data = e.mem.u32(array);
        let first = load_vec(e, b + CURRENT);
        e.mem.set_u32(array + 4, wanted as u32);
        store_vec(e, data, first);
        if e.get(this, HkDisplaySemiCircle::segments) < 0 {
            return;
        }
        e.mem.set_u32(b + STEP, 0);
        let mut index = 0i32;
        loop {
            let current = load_vec(e, b + CURRENT);
            let center = load_vec(e, me + 0x80);
            store_vec(e, b + SCRATCH, zip_with(current, center, |a, b| a - b));
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(b + SCRATCH),
                    Ptr::new(b + ROTATION),
                    Ptr::new(b + SCRATCH)
                )
            );
            let rotated = load_vec(e, b + SCRATCH);
            let center = load_vec(e, me + 0x80);
            let offset = e.mem.u32(b + STEP);
            let data = e.mem.u32(array);
            let point = zip_with(center, rotated, |a, b| a + b);
            store_vec(e, b + SCRATCH, point);
            store_vec(e, data.wrapping_add(offset).wrapping_add(0x10), point);
            let point = load_vec(e, b + SCRATCH);
            index = index.wrapping_add(1);
            store_vec(e, b + CURRENT, point);
            e.mem.set_u32(b + STEP, offset.wrapping_add(0x10));
            if index > e.get(this, HkDisplaySemiCircle::segments) {
                break;
            }
        }
    });
}
