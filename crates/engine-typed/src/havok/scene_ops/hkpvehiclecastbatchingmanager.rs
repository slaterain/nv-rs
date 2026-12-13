use super::layouts::HkpVehicleCastBatchingManager;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION: u32 = 0x00e3_7940;
// Typed from 00e428d0
pub fn add_vehicle(e: &mut Engine, this: Ptr<HkpVehicleCastBatchingManager>, vehicle: Ptr) {
    typed_call!(
        FAMILY,
        0x00e4_26f0,
        crate::havok::scene_ops::hkpvehiclemanager::add_vehicle(e, this.cast(), vehicle)
    );
    let data = e.mem.u32(vehicle.addr() + 0x1c);
    let wheels = u16::from(e.mem.u8(data + 0x20));
    let total = e.get(this, HkpVehicleCastBatchingManager::m_total_num_wheels);
    e.set(
        this,
        HkpVehicleCastBatchingManager::m_total_num_wheels,
        total.wrapping_add(wheels),
    );
}

// Typed from 00e428f0
pub fn remove_vehicle(e: &mut Engine, this: Ptr<HkpVehicleCastBatchingManager>, vehicle: Ptr) {
    typed_call!(
        FAMILY,
        0x00e4_26b0,
        crate::havok::scene_ops::hkpvehiclemanager::remove_vehicle(e, this.cast(), vehicle)
    );
    let data = e.mem.u32(vehicle.addr() + 0x1c);
    let wheels = u16::from(e.mem.u8(data + 0x20));
    let total = e.get(this, HkpVehicleCastBatchingManager::m_total_num_wheels);
    e.set(
        this,
        HkpVehicleCastBatchingManager::m_total_num_wheels,
        total.wrapping_sub(wheels),
    );
}

// Typed from 00e42910
pub fn update_before_collision_detection(e: &mut Engine, this: Ptr<HkpVehicleCastBatchingManager>) {
    let count = e.get(
        this,
        HkpVehicleCastBatchingManager::m_registered_vehicles_size,
    );
    let mut i = 0i32;
    while i < count {
        let data = e
            .get(this, HkpVehicleCastBatchingManager::m_registered_vehicles)
            .addr();
        let vehicle = e.mem.u32(data.wrapping_add((i as u32).wrapping_mul(4)));
        e.call(VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION, &args![vehicle]);
        i += 1;
    }
}
