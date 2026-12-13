use super::layouts::HkpVehicleLinearCastBatchingManager;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const JOB_FLOAT_A: u32 = 0x0104_da4c;
const JOB_FLOAT_B: u32 = 0x0101_3ea4;
const LABEL_BUILD: u32 = 0x010e_bef4;
const LABEL_BUILD_VEHICLES: u32 = 0x010e_beb8;
const LABEL_END: u32 = 0x010c_41f8;
fn idiv(dividend: i32, divisor: i32) -> (i32, i32) {
    match (dividend.checked_div(divisor), dividend.checked_rem(divisor)) {
        (Some(quotient), Some(remainder)) => (quotient, remainder),
        _ => panic!(
            "integer divide error (#DE) in buildAndAddCastJobs 00e430b0: {dividend} / {divisor}"
        ),
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const LABEL_STEP: u32 = 0x010e_bee4;
fn step_with_array(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
    step_info: Ptr,
    buffer: u32,
    count: i32,
    cast_inputs: &mut u32,
    array: u32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(SCRATCH_BYTES));
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, SCRATCH_FLAGS);
    if count > 0 {
        let mut i = 0i32;
        loop {
            let list = e
                .get(
                    this,
                    HkpVehicleLinearCastBatchingManager::m_registered_vehicles,
                )
                .addr();
            let vehicle = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            let data = e.mem.u32(vehicle + 0x1c);
            let wheels = i32::from(e.mem.u8(data + 0x20));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
            if capacity < wheels {
                let doubled = capacity.wrapping_add(capacity);
                let wanted = if wheels < doubled { doubled } else { wheels };
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        wanted,
                        WHEEL_RECORD_SIZE as i32
                    )
                );
            }
            e.mem.set_i32(array + 4, wheels);
            let collide = e.mem.u32(vehicle + 0x3c);
            if wheels > 0 {
                let mut wheel = 0u8;
                loop {
                    let wheel_word = (buffer & 0xffff_ff00) | u32::from(wheel);
                    let casts = e
                        .vcall(collide, 0x3c, &args![wheel_word, *cast_inputs])
                        .u32();
                    let records = e.mem.u32(array);
                    let record = records.wrapping_add(u32::from(wheel) * WHEEL_RECORD_SIZE);
                    if casts != 0 {
                        e.vcall(collide, 0x44, &args![vehicle, wheel_word, casts, record]);
                    } else {
                        e.vcall(collide, 0x48, &args![vehicle, wheel_word, record]);
                    }
                    let records = e.mem.u32(array);
                    let record = records.wrapping_add(u32::from(wheel) * WHEEL_RECORD_SIZE);
                    e.vcall(collide, 0x2c, &args![vehicle, wheel_word, record]);
                    let used = e.vcall(collide, 0x34, &args![wheel_word]).u32();
                    *cast_inputs = cast_inputs.wrapping_add(used.wrapping_shl(6));
                    wheel = wheel.wrapping_add(1);
                    if i32::from(wheel) >= wheels {
                        break;
                    }
                }
            }
            let records = e.mem.u32(array);
            let list = e
                .get(
                    this,
                    HkpVehicleLinearCastBatchingManager::m_registered_vehicles,
                )
                .addr();
            let stepped = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            typed_call!(FAMILY,0x00e3_9030, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(e, Ptr::new(stepped), step_info.addr(), records));
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    profile_record(e, LABEL_END);

    if top == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![
                data,
                (capacity & 0x3fff_ffff).wrapping_mul(WHEEL_RECORD_SIZE)
            ],
        );
    }
}
const SCRATCH_BYTES: u32 = 0x600;
const SCRATCH_FLAGS: u32 = 0x8000_0010;
const WHEEL_RECORD_SIZE: u32 = 0x60;
// Typed from 00e430b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn build_and_add_cast_jobs(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
    world: Ptr,
    _unused_2: u32,
    max_jobs: i32,
    job_queue: Ptr,
    job_word: u32,
    buffer: u32,
) -> i32 {
    profile_record(e, LABEL_BUILD);
    let simulation = e.mem.u32(world.addr() + 0x7c);
    let count = e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
    );
    let regions = e.with_stack(0x10, |e, regions| {
        typed_call!(FAMILY,0x00e4_3060, crate::havok::scene_ops::hkpvehiclelinearcastbatchingmanager::the_buffer_layout_gives_four_regions(e, this.cast(), buffer, max_jobs as u32, regions));
        std::array::from_fn::<u32, 4, _>(|i| e.mem.u32(regions.addr() + 4 * u32::try_from(i).expect("index fits in a game word")))
    });
    profile_record(e, LABEL_BUILD_VEHICLES);
    let mut total = 0i32;
    let (mut region_a, mut region_b, mut region_c) = (regions[0], regions[1], regions[2]);
    let mut i = 0i32;
    if count > 0 {
        loop {
            let list = e
                .get(
                    this,
                    HkpVehicleLinearCastBatchingManager::m_registered_vehicles,
                )
                .addr();
            let vehicle = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            let collide = e.mem.u32(vehicle + 0x3c);
            let casts = e
                .vcall(
                    collide,
                    0x38,
                    &args![vehicle, simulation, region_a, region_b, region_c],
                )
                .i32();
            let data = e.mem.u32(vehicle + 0x1c);
            let wheels = u32::from(e.mem.u8(data + 0x20));
            total = total.wrapping_add(casts);
            region_c = region_c.wrapping_add(casts.wrapping_mul(0x70) as u32);
            region_b = region_b.wrapping_add((casts as u32).wrapping_shl(6));
            i += 1;
            region_a = region_a.wrapping_add(wheels * 0x50);
            if i >= count {
                break;
            }
        }
    }
    profile_record(e, LABEL_END);
    let jobs = if max_jobs < total { max_jobs } else { total };
    let (per_job, extra) = idiv(total, jobs);
    let mut header = regions[3];
    let mut cast_inputs = regions[1];
    let mut job_index = 0i32;
    if jobs > 0 {
        loop {
            let casts = per_job.wrapping_add(i32::from(job_index < extra));
            let float_a = x87_quiet(e.mem.f32(JOB_FLOAT_A));
            let float_b = x87_quiet(e.mem.f32(JOB_FLOAT_B));
            let island = e.mem.u32(world.addr() + 0x78);
            let batches = casts
                .wrapping_sub(1)
                .wrapping_add((casts.wrapping_sub(1) >> 31) & 0x7f)
                >> 7;
            e.with_stack(0x40, |e, job| {
                let job = job.addr();
                e.mem.set_u8(job, 3);
                e.mem.set_u8(job + 1, 2);
                e.mem.set_u8(job + 2, 2);
                e.mem.set_u16(job + 4, 0x40);
                e.mem.set_u16(job + 6, 0xffff);
                e.mem.set_u32(job + 0x10, job_word);
                e.mem.set_u32(job + 0x14, header);
                e.mem.set_u32(job + 0x18, island);
                e.mem.set_u32(job + 0x1c, 0);
                e.mem.set_f32(job + 0x20, 0.0);
                e.mem.set_f32(job + 0x24, float_a);
                e.mem.set_f32(job + 0x28, float_b);
                e.mem.set_u32(job + 0x2c, 0xa);
                e.mem.set_u32(job + 0x30, 0x80);
                e.mem.set_u32(job + 0x34, cast_inputs);
                e.mem.set_i32(job + 0x38, casts);
                e.mem.set_i32(header, batches.wrapping_add(1));
                typed_call!(
                    FAMILY,
                    0x00d0_5db0,
                    crate::havok::registry::object_empty_callback_ov3(e, Ptr::new(job))
                );
                typed_call!(
                    FAMILY,
                    0x00d0_4b90,
                    crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(
                        e,
                        job_queue,
                        Ptr::new(job),
                        1u32
                    )
                );
            });
            cast_inputs = cast_inputs.wrapping_add((casts as u32).wrapping_shl(6));
            job_index += 1;
            header = header.wrapping_add(0x10);
            if job_index >= jobs {
                break;
            }
        }
    }
    profile_record(e, LABEL_END);
    jobs
}

// Typed from 00e43320
pub fn step_vehicles_using_cast_results(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
    step_info: Ptr,
    unused_2: u32,
    buffer: u32,
) {
    profile_record(e, LABEL_STEP);
    let count = e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
    );
    let regions = e.with_stack(0x10, |e, regions| {
        typed_call!(FAMILY,0x00e4_3060, crate::havok::scene_ops::hkpvehiclelinearcastbatchingmanager::the_buffer_layout_gives_four_regions(e, this.cast(), buffer, unused_2, regions));
        std::array::from_fn::<u32, 4, _>(|i| e.mem.u32(regions.addr() + 4 * u32::try_from(i).expect("index fits in a game word")))
    });
    let mut cast_inputs = regions[1];
    e.with_stack(0xc, |e, array| {
        step_with_array(
            e,
            this,
            step_info,
            buffer,
            count,
            &mut cast_inputs,
            array.addr(),
        );
    });
}
