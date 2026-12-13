use super::layouts::{HkArrayBase, HkpLinearParametricCurve};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn count(e: &Engine, this: Ptr<HkpLinearParametricCurve>) -> i32 {
    e.mem.i32(this.addr() + 0x24)
}
fn grow_if_full(e: &mut Engine, array: Ptr<HkArrayBase>, element_size: i32) {
    let allocator = allocator(e);
    let capacity = e.get(array, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
    if e.get(array, HkArrayBase::m_size) as u32 == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), array.cast(), element_size)
        );
    }
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_xyz(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
type Lanes = [f32; 4];
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00e47e80
pub fn append_point_and_accumulated_distance(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    point: Ptr,
) -> u32 {
    let points = this.at(HkpLinearParametricCurve::m_points);
    let distances = this.at(HkpLinearParametricCurve::m_distance);
    grow_if_full(e, points, 0x10);
    let size = e.get(points, HkArrayBase::m_size);
    let data = e.get(points, HkArrayBase::m_data).addr();
    let copy = load(e, point.addr());
    store(e, data.wrapping_add((size as u32) << 4), copy);
    e.set(points, HkArrayBase::m_size, size.wrapping_add(1));
    let total = count(e, this);
    let value = if total == 1 {
        grow_if_full(e, distances, 4);
        0.0
    } else {
        let current = load(e, point.addr());
        let data = e.get(points, HkArrayBase::m_data).addr();
        let previous = load(e, data.wrapping_add((total.wrapping_sub(2) as u32) << 4));
        let difference = sub(current, previous);
        let length = sum_xyz(mul(difference, difference)).sqrt();
        let distance_count = e.get(distances, HkArrayBase::m_size);
        let distance_data = e.get(distances, HkArrayBase::m_data).addr();
        let last = e.mem.f32(
            distance_data
                .wrapping_add((distance_count as u32) << 2)
                .wrapping_sub(4),
        );
        let value = length + last;
        grow_if_full(e, distances, 4);
        x87_quiet(value)
    };
    let size = e.get(distances, HkArrayBase::m_size);
    let data = e.get(distances, HkArrayBase::m_data).addr();
    let slot = data.wrapping_add((size as u32) << 2);
    e.mem.set_f32(slot, value);
    e.set(distances, HkArrayBase::m_size, size.wrapping_add(1));
    slot
}
