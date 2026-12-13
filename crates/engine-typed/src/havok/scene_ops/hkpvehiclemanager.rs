use super::layouts::HkpVehicleManager;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const MANAGER_VTABLE: u32 = 0x010e_5b4c;
fn step_vehicles_with(e: &mut Engine, this: Ptr<HkpVehicleManager>, step_info: Ptr, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(SCRATCH_BYTES));
    let count = e.get(this, HkpVehicleManager::m_registered_vehicles_size);
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, SCRATCH_FLAGS);
    if count > 0 {
        let mut i = 0i32;
        loop {
            let list = e.get(this, HkpVehicleManager::m_registered_vehicles).addr();
            let vehicle = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            let vehicle_data = e.mem.u32(vehicle + 0x1c);
            let wheels = i32::from(e.mem.u8(vehicle_data + 0x20));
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
            e.call(VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION, &args![vehicle]);
            let records = e.mem.u32(array);
            let collide = e.mem.u32(vehicle + 0x3c);
            let time = x87_quiet(e.mem.f32(step_info.addr() + 8));
            e.vcall(collide, 0x10, &args![time, vehicle, records]);
            let records = e.mem.u32(array);
            e.call(
                VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT,
                &args![vehicle, step_info, records],
            );
            i += 1;
            if i >= count {
                break;
            }
        }

        if e.mem.u32(array) == top {
            e.mem.set_u32(array + 4, 0);
        }
    } else {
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
const VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT: u32 = 0x00e3_9030;
const VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION: u32 = 0x00e3_7940;
const WHEEL_RECORD_SIZE: u32 = 0x60;
// Typed from 00e426b0
pub fn remove_vehicle(e: &mut Engine, this: Ptr<HkpVehicleManager>, vehicle: Ptr) {
    let size = e.get(this, HkpVehicleManager::m_registered_vehicles_size);
    let data = e.get(this, HkpVehicleManager::m_registered_vehicles).addr();
    let mut index = 0i32;
    let mut found = false;
    if size > 0 {
        while index < size {
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == vehicle.addr() {
                found = true;
                break;
            }
            index += 1;
        }
    }
    if !found {
        index = -1;
    }
    let new_size = size.wrapping_sub(1);
    e.set(
        this,
        HkpVehicleManager::m_registered_vehicles_size,
        new_size,
    );
    if new_size != index {
        let data = e.get(this, HkpVehicleManager::m_registered_vehicles).addr();
        let last = e
            .mem
            .u32(data.wrapping_add((new_size as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), last);
    }
    e.call(REMOVE_REFERENCE, &args![vehicle]);
}

// Typed from 00e426f0
pub fn add_vehicle(e: &mut Engine, this: Ptr<HkpVehicleManager>, vehicle: Ptr) {
    e.call(ADD_REFERENCE, &args![vehicle]);
    let array = this.addr() + 8;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), vehicle.addr());
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00e42740
pub fn destruction_releases_every_vehicle_and_frees_owned_memory(
    e: &mut Engine,
    this: Ptr<HkpVehicleManager>,
) {
    let count = e.get(this, HkpVehicleManager::m_registered_vehicles_size);
    e.mem.set_u32(this.addr(), MANAGER_VTABLE);
    let mut i = 0i32;
    while i < count {
        let data = e.get(this, HkpVehicleManager::m_registered_vehicles).addr();
        let vehicle = e.mem.u32(data.wrapping_add((i as u32).wrapping_mul(4)));
        e.call(REMOVE_REFERENCE, &args![vehicle]);
        i += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.get(this, HkpVehicleManager::m_registered_vehicles_capacity);
    e.set(this, HkpVehicleManager::m_registered_vehicles_size, 0);
    if (capacity as i32) >= 0 {
        let data = e.get(this, HkpVehicleManager::m_registered_vehicles);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.set(this, HkpVehicleManager::m_registered_vehicles, Ptr::new(0));
    e.set(
        this,
        HkpVehicleManager::m_registered_vehicles_capacity,
        0x8000_0000,
    );
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00e427b0
pub fn step_vehicles(e: &mut Engine, this: Ptr<HkpVehicleManager>, step_info: Ptr) {
    e.with_stack(0xc, |e, local| {
        step_vehicles_with(e, this, step_info, local.addr());
    });
}
