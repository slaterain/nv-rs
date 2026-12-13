//! Prepare a fitted spline from parameter arrays or chord lengths.
use crate::havok::{
    self,
    spatial_ops::support_114_vector_copy as vector,
    spline_arrays::{self, allocate, release},
    FAMILY,
};
use engine_core::{prelude::*, typed_call};
// Typed from 00e58210
#[allow(clippy::too_many_arguments)]
pub fn by_chords(
    e: &mut Engine,
    last: i32,
    points: Ptr,
    max_degree: i32,
    tolerance: f32,
    last_out: Ptr,
    knots_out: Ptr,
    controls_out: Ptr,
) {
    e.with_stack(0x200, |e, frame| {
        let params = Ptr::new(frame.addr() + 0xf4);
        allocate(e, params, last + 1, 4, frame.addr() + 0x104);
        typed_call!(
            FAMILY,
            0x00e5_68f0,
            spline_arrays::chord_parameters(e, last, points, params)
        );
        typed_call!(
            FAMILY,
            0x00e5_7d60,
            havok::spline_fit::fit(
                e,
                last,
                points,
                params,
                1,
                max_degree,
                tolerance,
                last_out,
                knots_out,
                controls_out
            )
        );
        release(e, params, 4);
    })
}
// Typed from 00e58310
#[allow(clippy::too_many_arguments)]
pub fn by_parameters(
    e: &mut Engine,
    last: i32,
    points: Ptr,
    parameters: Ptr,
    max_degree: i32,
    tolerance: f32,
    last_out: Ptr,
    knots_out: Ptr,
    controls_out: Ptr,
) {
    e.with_stack(0x200, |e, frame| {
        let params = Ptr::new(frame.addr() + 0xf4);
        let count = e.mem.i32(parameters.addr() + 4);
        allocate(e, params, count, 4, frame.addr() + 0x10c);
        let src = e.mem.u32(parameters.addr());
        let dst = e.mem.u32(params.addr());
        for i in 0..count {
            let j = 4 * (i as u32);
            e.mem
                .set_u32(dst + j, havok::quiet_bits(e.mem.u32(src + j)));
        }
        typed_call!(
            FAMILY,
            0x00e5_7d60,
            havok::spline_fit::fit(
                e,
                last,
                points,
                params,
                0,
                max_degree,
                tolerance,
                last_out,
                knots_out,
                controls_out
            )
        );
        release(e, params, 4);
    })
}
fn component(e: &mut Engine, v: Ptr, lane: i32) -> Ptr {
    typed_call!(FAMILY, 0x00e5_3590, vector::component_address(e, v, lane))
}
fn copy_float(e: &mut Engine, dst: u32, src: u32) {
    e.mem.set_u32(dst, havok::quiet_bits(e.mem.u32(src)));
}
// Typed from 00e58440
#[allow(clippy::too_many_arguments)]
pub fn fit_arrays(
    e: &mut Engine,
    count: i32,
    parameters: Ptr,
    points: Ptr,
    max_degree: i32,
    tolerance: f32,
    knot_count_out: Ptr,
    knots_out: Ptr,
    control_count_out: Ptr,
    controls_out: Ptr,
) {
    e.with_stack(0x400, |e, frame| {
        let base = frame.addr() + 0x2b4;
        let samples = Ptr::new(base + 64);
        let params = Ptr::new(base + 52);
        let controls = Ptr::new(base + 40);
        let knots = Ptr::new(base + 28);
        let last = Ptr::new(frame.addr() + 0x310);
        let size = base + 80;
        allocate(e, samples, count, 16, size);
        let vertices = e.mem.u32(samples.addr());
        for i in 0..count {
            let dst = Ptr::new(vertices + 16 * (i as u32));
            typed_call!(
                FAMILY,
                0x00e5_3160,
                havok::utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(e, dst, 0.0, 0.0, 0.0, 0.0)
            );
        }
        allocate(e, params, count, 4, size);
        for i in 0..count {
            let offset = 4 * (i as u32);
            copy_float(e, e.mem.u32(params.addr()) + offset, parameters.addr() + offset);
            let dst = Ptr::new(vertices + 4 * offset);
            for lane in 0..4i32 {
                let ptr = component(e, dst, lane);
                copy_float(e, ptr.addr(), points.addr() + 4 * offset + 4 * (lane as u32));
            }
        }
        for a in [knots, controls] {
            e.mem.set_u32(a.addr(), 0);
            e.mem.set_u32(a.addr() + 4, 0);
            e.mem.set_u32(a.addr() + 8, 0x8000_0000);
        }
        e.mem.set_u32(last.addr(), max_degree as u32);
        typed_call!(FAMILY, 0x00e5_8310, by_parameters(e, count - 1, samples, params, max_degree, tolerance, last, knots, controls));
        let n = e.mem.i32(last.addr());
        e.mem.set_u32(control_count_out.addr(), (n + 1) as u32);
        e.mem.set_u32(knot_count_out.addr(), (n + max_degree + 2) as u32);
        for i in 0..=n {
            let offset = (i as u32) * 16;
            let src = Ptr::new(e.mem.u32(controls.addr()) + offset);
            for lane in 0..4i32 {
                let ptr = component(e, src, lane);
                copy_float(e, controls_out.addr() + offset + 4 * (lane as u32), ptr.addr());
            }
        }
        for i in 0..n + max_degree + 2 {
            let offset = (i as u32) * 4;
            copy_float(e, knots_out.addr() + offset, e.mem.u32(knots.addr()) + offset);
        }
        for (a, width) in [(knots, 4), (controls, 16), (params, 4), (samples, 16)] {
            release(e, a, width);
        }
    })
}
// Typed from 00e58740
#[allow(clippy::too_many_arguments)]
pub fn fit_points(
    e: &mut Engine,
    count: i32,
    parameters: Ptr,
    points: Ptr,
    max_degree: i32,
    tolerance: f32,
    knot_count_out: Ptr,
    knots_out: Ptr,
    control_count_out: Ptr,
    controls_out: Ptr,
) {
    e.with_stack(0x200, |e, _| {
        typed_call!(
            FAMILY,
            0x00e5_8440,
            fit_arrays(
                e,
                count,
                parameters,
                points,
                max_degree,
                tolerance,
                knot_count_out,
                knots_out,
                control_count_out,
                controls_out
            )
        );
    })
}
