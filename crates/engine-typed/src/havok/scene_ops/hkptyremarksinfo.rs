use super::layouts::{HkpTyremarksInfo, HkpTyremarksWheel};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn remainder(dividend: i32, divisor: i32, address: u32) -> i32 {
    dividend.checked_rem(divisor).unwrap_or_else(|| {
        panic!("integer divide error (#DE) in {address:08x}: {dividend} / {divisor}")
    })
}
const POINT_SIZE: u32 = 0x20;
const POINTS_NAME: u32 = 0x010e_b878;
// Typed from 00e39e60
pub fn point_lookup_wraps_round_the_ring(
    e: &mut Engine,
    this: Ptr<HkpTyremarksWheel>,
    index: i32,
) -> Ptr {
    let current = e.get(this, HkpTyremarksWheel::m_current_position);
    let count = e.get(this, HkpTyremarksWheel::m_num_points);
    let slot = remainder(current.wrapping_add(index), count, 0x00e3_9e60);
    let data = e.get(this, HkpTyremarksWheel::m_tyremark_points);
    Ptr::new(((slot as u32) << 5).wrapping_add(data.addr()))
}

// Typed from 00e39e90
pub fn get_wheel_tyremarks_strips(
    e: &mut Engine,
    this: Ptr<HkpTyremarksInfo>,
    _unused_1: u32,
    wheel: i32,
    strips: Ptr,
) {
    let wheels = e.get(this, HkpTyremarksInfo::m_tyremarks_wheel);
    let wheel = Ptr::<HkpTyremarksWheel>::new(
        e.mem
            .u32(wheels.addr().wrapping_add((wheel as u32).wrapping_mul(4))),
    );
    let count = e.get(wheel, HkpTyremarksWheel::m_num_points);
    let mut out = strips.addr();
    let mut i = 0;
    while i < count {
        let point = typed_call!(
            FAMILY,
            0x00e3_9e60,
            crate::havok::scene_ops::hkptyremarksinfo::point_lookup_wraps_round_the_ring(
                e, wheel, i
            )
        )
        .addr();
        let bytes = e.mem.bytes(point, POINT_SIZE);
        e.mem.write(out, &bytes);
        i += 1;
        out = out.wrapping_add(POINT_SIZE);
    }
}

// Typed from 00e39ee0
pub fn calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpTyremarksInfo>,
    collector: Ptr,
    _unused_1: u32,
) {
    let wheels = e.get(this, HkpTyremarksInfo::m_tyremarks_wheel);
    let count = e.get(this, HkpTyremarksInfo::m_tyremarks_wheel_size);
    let mut i = 0;
    while i < count {
        let wheel = Ptr::<HkpTyremarksWheel>::new(
            e.mem
                .u32(wheels.addr().wrapping_add((i as u32).wrapping_mul(4))),
        );
        let capacity = e.get(wheel, HkpTyremarksWheel::m_tyremark_points_capacity);
        if (capacity as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
            let data = e.get(wheel, HkpTyremarksWheel::m_tyremark_points);
            let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, data.addr(), (capacity & 0x3fff_ffff) << 5));
            let size = e.get(wheel, HkpTyremarksWheel::m_tyremark_points_size);
            e.vcall(
                collector.addr(),
                0x14,
                &args![3u32, POINTS_NAME, data, size << 5, allocated],
            );
        }
        i += 1;
    }
}

// Typed from 00e39f50
pub fn adding_a_point_stores_it_and_advances_the_ring(
    e: &mut Engine,
    this: Ptr<HkpTyremarksWheel>,
    point: Ptr,
) {
    let strength = typed_call!(
        FAMILY,
        0x00e3_9e80,
        crate::havok::fields::hkptyremarksinfo_read_scalar_28(e, point)
    );
    let skip = if strength == 0.0 {
        let count = e.get(this, HkpTyremarksWheel::m_num_points);
        let current = e.get(this, HkpTyremarksWheel::m_current_position);
        let previous = remainder(
            current.wrapping_add(count).wrapping_sub(1),
            count,
            0x00e3_9f50,
        );
        let data = e.get(this, HkpTyremarksWheel::m_tyremark_points);
        let before = (previous as u32) << 5;
        let before = before.wrapping_add(data.addr());
        typed_call!(
            FAMILY,
            0x00e3_9e80,
            crate::havok::fields::hkptyremarksinfo_read_scalar_28(e, Ptr::new(before))
        ) == 0.0
    } else {
        false
    };
    if skip {
        return;
    }
    let current = e.get(this, HkpTyremarksWheel::m_current_position);
    let data = e.get(this, HkpTyremarksWheel::m_tyremark_points);
    let bytes = e.mem.bytes(point.addr(), POINT_SIZE);
    e.mem
        .write(((current as u32) << 5).wrapping_add(data.addr()), &bytes);
    let count = e.get(this, HkpTyremarksWheel::m_num_points);
    let next = remainder(
        e.get(this, HkpTyremarksWheel::m_current_position)
            .wrapping_add(1),
        count,
        0x00e3_9f50,
    );
    e.set(this, HkpTyremarksWheel::m_current_position, next);
}
