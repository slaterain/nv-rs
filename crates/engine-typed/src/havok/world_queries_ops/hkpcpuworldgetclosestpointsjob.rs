use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR: u32 = 0x18;
const COLLECTOR_VTABLE: u32 = 0x0108_f288;
const FLOAT_EPSILON: u32 = 0x0104_da4c;
const FLOAT_MAX: u32 = 0x0104_da48;
const HALF: u32 = 0x0101_1588;
const INPUT: u32 = 0x4c;
const LABEL_TT_GET_CLOSEST_POINTS: u32 = 0x010d_b954;
const LISTENERS: u32 = 0x40;
const LISTENER_VTABLES: [u32; 3] = [0x010d_b94c, 0x010d_b940, 0x010d_b92c];
const POINTS: u32 = 0xd0;
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00df6b50
pub fn hk_cpu_world_get_closest_points_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_TT_GET_CLOSEST_POINTS);
    let job = job.addr();
    let group = e.mem.u32(job + 0x18);
    let float_max = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    let epsilon = x87_quiet_bits(e.mem.u32(FLOAT_EPSILON));
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        e.mem.set_u32(f + COLLECTOR, COLLECTOR_VTABLE);
        e.mem.set_u32(f + COLLECTOR + 4, float_max);
        e.mem.set_u32(f + 0xc0, epsilon);
        e.mem.set_u32(f + COLLECTOR + 0x10, 1);
        for (index, vtable) in LISTENER_VTABLES.iter().enumerate() {
            e.mem.set_u32(f + LISTENERS + 4 * u32::try_from(index).expect("index fits in a game word"), *vtable);
        }
        let shared = e.mem.u32(group + 0xc);
        e.mem.set_u32(f + INPUT, shared);
        e.mem.set_u32(f + INPUT + 4, f + COLLECTOR);
        for word in 0..6 {
            let value = e.mem.u32(group + 4 * word);
            e.mem.set_u32(f + 0x60 + 4 * word, value);
        }
        for word in 0..12 {
            let value = e.mem.u32(group + 0x20 + 4 * word);
            e.mem.set_u32(f + 0x80 + 4 * word, value);
        }
        let last = e.mem.u32(group + 0x70);
        e.mem.set_u32(f + 0xc8, last);
        let listener = e.mem.u32(job + 0x20);
        let first_callback = e.mem.u32(job + 0x24);
        let second_callback = e.mem.u32(job + 0x28);
        e.mem.set_u32(f + 0x34, listener);
        e.mem.set_u32(f + 0x30, first_callback);
        e.mem.set_u32(f + 0x3c, second_callback);
        let mut index = 0;
        while index < e.mem.i32(job + 0x38) {
            let entry = e.mem.u32(job + 0x34).wrapping_add(16 * index as u32);
            let (second_word, third_word) = (e.mem.u32(entry + 4), e.mem.u32(entry + 8));
            e.mem.set_u32(f + COLLECTOR + 4, float_max);
            e.mem.set_u32(f + COLLECTOR + 0x10, third_word);
            e.mem.set_u32(f + COLLECTOR, COLLECTOR_VTABLE);
            e.mem.set_u32(f + COLLECTOR + 8, second_word);
            e.mem.set_u32(f + COLLECTOR + 0xc, second_word);
            e.mem.set_u32(f + COLLECTOR + 0x14, 0);
            let target = e.mem.u32(entry);
            let object = e.mem.u32(target);
            let width = e.mem.f32(group + 8);
            let distance = crate::native::to_float(f64::from(e.mem.f32(job + 0x2c))
                - f64::from(width) * e.global::<f64>(HALF));
            let argument = e.mem.u32(target + 8);
            e.vcall(object, 0x1c, &args![argument, distance, f + POINTS]);
            let copied = x87_quiet_bits(e.mem.u32(job + 0x2c));
            e.mem.set_u32(f + 0x68, copied);
            let target = e.mem.u32(entry);
            e.mem.set_u32(f + 0x54, target);
            let object_word = e.mem.u32(object + 0xc);
            e.mem.set_u32(f + 0x58, object_word);
            let listener = e.mem.u32(f + 0x34);
            if listener != 0 {
                e.vcall(listener, 0x74, &args![f + POINTS, f + LISTENERS]);
            }
            let object = e.mem.u32(f + 0x30);
            if object != 0 {
                typed_call!(FAMILY,0x00d1_d500, crate::havok::movement_ops::hkaabbtreequeryutils::query_aabb_with_collector_wrapper(e, Ptr::new(object), Ptr::new(f + POINTS), Ptr::new(f + LISTENERS + 4)));
            }
            let object = e.mem.u32(f + 0x3c);
            if object != 0 {
                typed_call!(FAMILY,0x00d1_b9b0, crate::havok::link_ops::support_92_sorts_the_pairs_by_unsigned_first_word::queries_through_the_callback_between_two_records(e, object, f + POINTS, f + LISTENERS + 8));
            }
            let hit = e.mem.u32(f + COLLECTOR + 0x14);
            e.mem.set_u32(entry + 0xc, hit);
            index += 1;
        }
    });
    profile_record(e, PROFILE_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
