use super::layouts::HkpVehicleLinearCastBatchingManager;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn round_up_16(value: u32) -> u32 {
    value.wrapping_add(0xf) & 0xffff_fff0
}
// Typed from 00e42fe0
pub fn the_cast_total_adds_every_colliders_answer(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
) -> i32 {
    let mut total = 0i32;
    let mut i = 0i32;
    if e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
    ) > 0
    {
        loop {
            let list = e
                .get(
                    this,
                    HkpVehicleLinearCastBatchingManager::m_registered_vehicles,
                )
                .addr();
            let vehicle = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            let collide = e.mem.u32(vehicle + 0x3c);
            let casts = e.vcall(collide, 0x30, &args![]).i32();
            i += 1;
            total = total.wrapping_add(casts);
            if i >= e.get(
                this,
                HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
            ) {
                break;
            }
        }
    }
    total
}

// Typed from 00e43010
pub fn get_buffer_size(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
    jobs: u32,
) -> u32 {
    let casts = typed_call!(FAMILY,0x00e4_2fe0, crate::havok::scene_ops::hkpvehiclelinearcastbatchingmanager::the_cast_total_adds_every_colliders_answer(e, this.cast())) as u32;
    let wheels = u32::from(e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_total_num_wheels,
    ));
    let wheel_records = round_up_16(wheels.wrapping_mul(0x50));
    let cast_records = round_up_16(casts.wrapping_mul(0x70));
    let cast_inputs = round_up_16(casts.wrapping_mul(0x40));
    let job_headers = round_up_16(jobs << 4);
    wheel_records
        .wrapping_add(cast_records)
        .wrapping_add(cast_inputs)
        .wrapping_add(job_headers)
}

// Typed from 00e43060
pub fn the_buffer_layout_gives_four_regions(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
    base: u32,
    _unused_2: u32,
    regions: Ptr,
) {
    let casts = typed_call!(FAMILY,0x00e4_2fe0, crate::havok::scene_ops::hkpvehiclelinearcastbatchingmanager::the_cast_total_adds_every_colliders_answer(e, this.cast())) as u32;
    let wheels = u32::from(e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_total_num_wheels,
    ));
    let cast_inputs_at = base.wrapping_add(round_up_16(wheels.wrapping_mul(0x50)));
    let cast_records_at = cast_inputs_at.wrapping_add(round_up_16(casts.wrapping_shl(6)));
    let job_headers_at = cast_records_at.wrapping_add(round_up_16(casts.wrapping_mul(0x70)));
    e.mem.set_u32(regions.addr(), base);
    e.mem.set_u32(regions.addr() + 4, cast_inputs_at);
    e.mem.set_u32(regions.addr() + 8, cast_records_at);
    e.mem.set_u32(regions.addr() + 0xc, job_headers_at);
}
