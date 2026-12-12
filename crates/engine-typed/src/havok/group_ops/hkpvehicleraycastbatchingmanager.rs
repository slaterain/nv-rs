use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn align_16(value: u32) -> u32 {
    value.wrapping_add(0xf) & 0xffff_fff0
}
const BUILD_AND_ADD_LABEL: u32 = 0x010e_bec8;
const BUILD_COMMANDS_LABEL: u32 = 0x010e_beb8;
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
const PROFILE_END: u32 = 0x010c_41f8;
const STEP_VEHICLES_LABEL: u32 = 0x010e_bee4;
fn reserve_array(e: &mut Engine, array: u32, count: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        capacity = capacity.wrapping_add(capacity);
        if count >= capacity {
            capacity = count;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                capacity,
                element_size as i32
            )
        );
    }
}
// Typed from 00e42ac0
pub fn hkp_vehicle_ray_cast_batching_manager_get_buffer_size(
    e: &mut Engine,
    this: Ptr,
    count: u32,
) -> u32 {
    let entries = u32::from(e.mem.u16(this.addr() + 0x14));
    let vehicles = e.mem.u32(this.addr() + 0xc);
    let outputs = align_16(entries.wrapping_mul(3) << 5);
    let commands = align_16(entries.wrapping_mul(5) << 4);
    let jobs = align_16(count << 4);
    outputs
        .wrapping_add(commands)
        .wrapping_add(jobs)
        .wrapping_add(align_16(vehicles))
}

// Typed from 00e42b00
pub fn lays_out_the_buffer(e: &mut Engine, this: Ptr, base: u32, _unused_2: u32, layout: u32) {
    let entries = u32::from(e.mem.u16(this.addr() + 0x14));
    let vehicles = e.mem.u32(this.addr() + 0xc);
    let outputs = base.wrapping_add(align_16(entries.wrapping_mul(5) << 4));
    e.mem.set_u32(layout + 4, outputs);
    let counts = outputs.wrapping_add(align_16(entries.wrapping_mul(3) << 5));
    e.mem.set_u32(layout, base);
    e.mem
        .set_u32(layout + 0xc, align_16(vehicles).wrapping_add(counts));
    e.mem.set_u32(layout + 8, counts);
}

// Typed from 00e42b50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs(
    e: &mut Engine,
    this: Ptr,
    info: u32,
    argument: u32,
    max_jobs: i32,
    job_queue: u32,
    job_data: u32,
    buffer: u32,
) -> i32 {
    let t = this.addr();
    profile_record(e, BUILD_AND_ADD_LABEL);
    let info_word = e.mem.u32(info + 0x7c);
    let vehicle_count = e.mem.i32(t + 0xc);
    e.with_stack(0x54, |e, frame| {
        let f = frame.addr();
        let layout = f + 0x14;
        let job = f + 0x24;
        typed_call!(FAMILY,0x00e4_2b00, crate::havok::group_ops::hkpvehicleraycastbatchingmanager::lays_out_the_buffer(e, Ptr::new(t), buffer, max_jobs as u32, layout));
        profile_record(e, BUILD_COMMANDS_LABEL);
        let mut total = 0i32;
        let mut commands = e.mem.u32(layout);
        let mut outputs = e.mem.u32(layout + 4);
        let counts = e.mem.u32(layout + 8);
        let records = e.mem.u32(layout + 0xc);
        if vehicle_count > 0 {
            let mut index = 0u32;
            loop {
                let vehicles = e.mem.u32(t + 8);
                let vehicle = e.mem.u32(vehicles.wrapping_add(index.wrapping_mul(4)));
                let wheel_collide = e.mem.u32(vehicle + 0x3c);
                let made = e
                    .vcall(
                        wheel_collide,
                        0x30,
                        &args![vehicle, info_word, argument, commands, outputs],
                    )
                    .i32();
                if made > 0 {
                    total = total.wrapping_add(made);
                    e.mem.set_u8(counts.wrapping_add(index), made.to_le_bytes()[0]);
                    commands = commands.wrapping_add((made as u32).wrapping_mul(0x50));
                    outputs = outputs.wrapping_add((made as u32).wrapping_mul(0x60));
                } else {
                    e.mem.set_u8(counts.wrapping_add(index), 0);
                }
                index += 1;
                if index as i32 >= vehicle_count {
                    break;
                }
            }
        }
        profile_record(e, PROFILE_END);
        let mut jobs = max_jobs;
        if jobs >= total {
            jobs = total;
        }
        let quotient = total / jobs;
        let remainder = total % jobs;
        let mut cursor = e.mem.u32(layout);
        let mut record = records;
        if jobs > 0 {
            let mut index = 0i32;
            loop {
                let share = i32::from(index < remainder) + quotient;
                e.mem.set_u8(job, 0);
                e.mem.set_u8(job + 1, 3);
                e.mem.set_u8(job + 2, 1);
                e.mem.set_u16(job + 4, 0x30);
                e.mem.set_u16(job + 6, 0xffff);
                e.mem.set_u32(job + 0x10, job_data);
                e.mem.set_u32(job + 0x14, record);
                e.mem.set_u32(job + 0x18, 0);
                let word = e.mem.u32(info + 0x78);
                e.mem.set_u32(job + 0x1c, word);
                e.mem.set_u32(job + 0x20, 0x5a);
                e.mem.set_u32(job + 0x24, cursor);
                e.mem.set_u32(job + 0x28, share as u32);
                e.mem
                    .set_u32(record, ((share.wrapping_sub(1)) / 0x5a + 1) as u32);
                typed_call!(FAMILY,0x00e5_cee0, crate::havok::registry::object_empty_callback_ov35(e); words job);
                typed_call!(FAMILY,0x00d0_4b90, crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(e, Ptr::new(job_queue), Ptr::new(job), 1u32));
                cursor = cursor.wrapping_add((share as u32).wrapping_mul(0x50));
                index += 1;
                record = record.wrapping_add(0x10);
                if index >= jobs {
                    break;
                }
            }
        }
        profile_record(e, PROFILE_END);
        jobs
    })
}

// Typed from 00e42da0
pub fn hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results(
    e: &mut Engine,
    this: Ptr,
    step_info: u32,
    packed: u32,
    buffer: u32,
) {
    let t = this.addr();
    profile_record(e, STEP_VEHICLES_LABEL);
    let vehicle_count = e.mem.i32(t + 0xc);
    e.with_stack(0x20, |e, frame| {
        let layout = frame.addr();
        let array = frame.addr() + 0x10;
        typed_call!(FAMILY,0x00e4_2b00, crate::havok::group_ops::hkpvehicleraycastbatchingmanager::lays_out_the_buffer(e, Ptr::new(t), buffer, packed, layout));
        let mut cursor = e.mem.u32(layout);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        e.mem.set_u32(router, top.wrapping_add(0x600));
        e.mem.set_u32(array, top);
        e.mem.set_u32(array + 8, 0x8000_0010);
        if vehicle_count > 0 {
            let mut index = 0u32;
            loop {
                let vehicles = e.mem.u32(t + 8);
                let vehicle = e.mem.u32(vehicles.wrapping_add(index.wrapping_mul(4)));
                let wheels = u32::from(e.mem.u8(e.mem.u32(vehicle + 0x1c) + 0x20));
                reserve_array(e, array, wheels as i32, 0x60);
                e.mem.set_u32(array + 4, wheels);
                let wheels = u32::from(e.mem.u8(e.mem.u32(vehicle + 0x1c) + 0x20));
                let wheel_collide = e.mem.u32(vehicle + 0x3c);
                let mut wheel = 0i8;
                if wheels > 0 {
                    loop {
                        let word = (packed & 0xffff_ff00) | u32::from(wheel.to_le_bytes()[0]);
                        let counts = e.mem.u32(layout + 8);
                        let made = e.mem.u8(counts.wrapping_add(index));
                        let offset = (i32::from(wheel) as u32).wrapping_mul(0x60);
                        if made != 0 && e.mem.u32(cursor + 0x48) != 0 {
                            let hit = e.mem.u32(cursor + 0x40);
                            let output = e.mem.u32(array).wrapping_add(offset);
                            e.vcall(wheel_collide, 0x3c, &args![vehicle, word, hit, output]);
                        } else {
                            let output = e.mem.u32(array).wrapping_add(offset);
                            e.vcall(wheel_collide, 0x40, &args![vehicle, word, output]);
                        }
                        let output = e.mem.u32(array).wrapping_add(offset);
                        e.vcall(wheel_collide, 0x2c, &args![vehicle, word, output]);
                        if made != 0 {
                            cursor = cursor.wrapping_add(0x50);
                        }
                        wheel = wheel.wrapping_add(1);
                        if i32::from(wheel) >= wheels as i32 {
                            break;
                        }
                    }
                }
                let vehicles = e.mem.u32(t + 8);
                let vehicle = e.mem.u32(vehicles.wrapping_add(index.wrapping_mul(4)));
                let outputs = e.mem.u32(array);
                typed_call!(FAMILY,0x00e3_9030, crate::havok::group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(e, Ptr::new(vehicle), step_info, outputs));
                index += 1;
                if index as i32 >= vehicle_count {
                    break;
                }
            }
        }
        profile_record(e, PROFILE_END);
        if top == e.mem.u32(array) {
            e.mem.set_u32(array + 4, 0);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, top);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let outputs = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(0x60);
            e.vcall(allocator, 0x10, &args![outputs, bytes]);
        }
    });
}
