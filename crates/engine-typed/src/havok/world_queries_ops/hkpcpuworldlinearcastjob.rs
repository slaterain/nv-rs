use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX: u32 = 0x40;
const CAST_WITH_LISTENER_C: u32 = 0x00df_2750;
const COLLECTOR: u32 = 0x20;
const COLLECTOR_VTABLE: u32 = 0x0108_f288;
const FLOAT_EPSILON: u32 = 0x0104_da4c;
const FLOAT_MAX: u32 = 0x0104_da48;
const LABEL_TT_LINEAR_CAST: u32 = 0x010d_b9ec;
const LISTENERS: u32 = 0xa0;
const LISTENER_VTABLES: [u32; 4] = [0x010d_b9e4, 0x010d_b9d0, 0x010d_b9c4, 0x010d_b9b8];
const OFFSET: u32 = 0x130;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const SWEEP: u32 = 0x60;
const SWEEP_COPY: u32 = 0x140;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const HALF_F32: u32 = 0x0101_6248;
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00df7340
pub fn hk_cpu_world_linear_cast_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_TT_LINEAR_CAST);
    let job = job.addr();
    let group = e.mem.u32(job + 0x18);
    let float_max = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    let epsilon = x87_quiet_bits(e.mem.u32(FLOAT_EPSILON));
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        e.mem.set_u32(f + COLLECTOR, COLLECTOR_VTABLE);
        e.mem.set_u32(f + COLLECTOR + 4, float_max);
        e.mem.set_u32(f + COLLECTOR + 0x10, 1);
        e.mem.set_u32(f + 0x120, epsilon);
        for (index, vtable) in LISTENER_VTABLES.iter().enumerate() {
            e.mem.set_u32(
                f + LISTENERS + 4 * u32::try_from(index).expect("index fits in a game word"),
                *vtable,
            );
        }
        let shared = e.mem.u32(group + 0xc);
        e.mem.set_u32(f + 0xb0, shared);
        e.mem.set_u32(f + 0xb4, f + COLLECTOR);
        for word in 0..6 {
            let value = e.mem.u32(group + 4 * word);
            e.mem.set_u32(f + 0xc0 + 4 * word, value);
        }
        for word in 0..12 {
            let value = e.mem.u32(group + 0x20 + 4 * word);
            e.mem.set_u32(f + 0xe0 + 4 * word, value);
        }
        let last = e.mem.u32(group + 0x70);
        e.mem.set_u32(f + 0x128, last);
        let mut index = 0;
        while index < e.mem.i32(job + 0x28) {
            let entry = e.mem.u32(job + 0x24).wrapping_add(0x30 * index as u32);
            let seed = e.mem.u32(entry + 0x24);
            let third = e.mem.u32(entry + 0x28);
            e.mem.set_u32(f + COLLECTOR + 4, float_max);
            e.mem.set_u32(f + COLLECTOR, COLLECTOR_VTABLE);
            e.mem.set_u32(f + COLLECTOR + 8, seed);
            e.mem.set_u32(f + COLLECTOR + 0xc, seed);
            e.mem.set_u32(f + COLLECTOR + 0x10, third);
            e.mem.set_u32(f + COLLECTOR + 0x14, 0);
            let body = e.mem.u32(entry + 0x20);
            let transform = e.mem.u32(body + 8);
            let position = load_vec(e, transform + 0x30);
            let origin = load_vec(e, entry);
            e.mem.set_u32(f + 0xb8, body);
            let body = e.mem.u32(entry + 0x20);
            let shape = e.mem.u32(body);
            let shape_word = e.mem.u32(shape + 0xc);
            e.mem.set_u32(f + 0xbc, shape_word);
            let fourth = x87_quiet_bits(e.mem.u32(entry + 0x10));
            e.mem.set_u32(f + 0x120, fourth);
            let offset = zip_with(origin, position, |a, b| a - b);
            let fifth = x87_quiet_bits(e.mem.u32(entry + 0x14));
            store_vec(e, f + 0x110, offset);
            store_vec(e, f + OFFSET, offset);
            e.mem.set_u32(f + 0x38, fifth);
            let squares = zip_with(offset, offset, |a, b| a * b);
            let length = (squares[2] + (squares[1] + squares[0])).sqrt();
            e.mem.set_f32(f + 0x3c, length);
            let length_bits = x87_quiet_bits(e.mem.u32(f + 0x3c));
            e.mem.set_u32(f + 0x124, length_bits);
            let copied = x87_quiet_bits(e.mem.u32(f + 0x38));
            e.mem.set_u32(f + 0xc8, copied);
            let body = e.mem.u32(entry + 0x20);
            let argument = x87_quiet_bits(e.mem.u32(entry + 0x14));
            let listener = e.mem.u32(job + 0x2c);
            let shape = e.mem.u32(body);
            let shape_argument = e.mem.u32(body + 8);
            e.vcall(shape, 0x1c, &args![shape_argument, argument, f + BOX]);
            let half = e.mem.f32(HALF_F32);
            let minimum = load_vec(e, f + BOX);
            let maximum = load_vec(e, f + BOX + 0x10);
            if listener == 0 {
                let halves = [half; 4];
                let sum = zip_with(maximum, minimum, |a, b| a + b);
                let centre = zip_with(halves, sum, |a, b| a * b);
                let moved = zip_with(centre, load_vec(e, f + OFFSET), |a, b| a + b);
                let difference = zip_with(maximum, minimum, |a, b| a - b);
                let extent = zip_with(halves, difference, |a, b| a * b);
                store_vec(e, f + SWEEP_COPY + 0x20, centre);
                store_vec(e, f + SWEEP_COPY + 0x10, moved);
                store_vec(e, f + SWEEP_COPY, extent);
                let first_target = e.mem.u32(job + 0x30);
                let second_target = e.mem.u32(job + 0x34);
                if first_target != 0 || second_target != 0 {
                    store_vec(e, f + SWEEP, centre);
                    store_vec(e, f + SWEEP + 0x10, moved);
                    store_vec(e, f + SWEEP + 0x20, extent);
                    typed_call!(
                        FAMILY,
                        0x00d1_cc50,
                        crate::havok::movement_ops::hkaabbtreequeryutils::cast_padded_ray_float16(
                            e,
                            Ptr::new(first_target),
                            f + BOX,
                            Ptr::new(f + SWEEP),
                            Ptr::new(f + LISTENERS + 8),
                            0.0,
                            Ptr::new(0u32),
                            0i32
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00d1_c2b0,
                        crate::havok::movement_ops::hkaabbtreequeryutils::cast_padded_ray_narrow(
                            e,
                            Ptr::new(second_target),
                            f + BOX,
                            Ptr::new(f + SWEEP),
                            Ptr::new(f + LISTENERS + 0xc),
                            0.0,
                            Ptr::new(0u32),
                            0i32
                        )
                    );
                }
                let third_target = e.mem.u32(job + 0x38);
                if third_target != 0 {
                    for (from, to) in [(0x20, 0), (0x10, 0x10), (0, 0x20)] {
                        let value = load_vec(e, f + SWEEP_COPY + from);
                        store_vec(e, f + SWEEP + to, value);
                    }
                    e.call(
                        CAST_WITH_LISTENER_C,
                        &args![f + 0x1f, third_target, f + SWEEP, f + LISTENERS + 4, 0u32],
                    );
                }
            } else {
                e.mem.set_u32(f + 0x90, 0);
                let ones = load_vec(e, ONES_VECTOR);
                let halves = [half; 4];
                let weights = zip_with(ones, halves, |a, b| a - b);
                let near = zip_with(weights, minimum, |a, b| a * b);
                let far = zip_with(maximum, halves, |a, b| a * b);
                let blend = zip_with(near, far, |a, b| a + b);
                store_vec(e, f + SWEEP, blend);
                let moved = zip_with(blend, load_vec(e, f + OFFSET), |a, b| a + b);
                store_vec(e, f + SWEEP + 0x10, moved);
                let difference = zip_with(maximum, minimum, |a, b| a - b);
                let extent = zip_with(halves, difference, |a, b| a * b);
                store_vec(e, f + SWEEP + 0x20, extent);
                e.mem.set_u32(f + 0x90, 0);
                e.vcall(listener, 0x6c, &args![f + SWEEP, f + LISTENERS]);
            }
            let hit = e.mem.u32(f + COLLECTOR + 0x14);
            e.mem.set_u32(entry + 0x2c, hit);
            index += 1;
        }
    });
    profile_record(e, PROFILE_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
