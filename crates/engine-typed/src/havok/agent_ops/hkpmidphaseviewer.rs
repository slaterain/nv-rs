use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_SIZE: u32 = 0x80;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_START: u32 = 0x010d_233c;
const PROCESS_ID: u32 = 0x0126_9024;
fn append_node_box(e: &mut Engine, me: u32, world: u32, node: u32, low: u32, high: u32) {
    let transform = e.mem.u32(world + 0x78);
    let shift = u32::from(e.mem.u8(node + 0xf)) & 31;
    let byte = |e: &Engine, offset: u32| u32::from(e.mem.u8(node + offset)) << shift;
    let x0 = e.mem.u32(node).wrapping_sub(byte(e, 0xc));
    let y0 = e.mem.u32(node + 4).wrapping_sub(byte(e, 0xd));
    let z0 = e.mem.u32(node + 8).wrapping_sub(byte(e, 0xe));
    let x1 = byte(e, 0x1c).wrapping_add(e.mem.u32(node + 0x10));
    let y1 = byte(e, 0x1d).wrapping_add(e.mem.u32(node + 0x14));
    let z1 = byte(e, 0x1e).wrapping_add(e.mem.u32(node + 0x18));
    let zero = e.global::<f32>(ZERO);
    let corner_low = [
        unsigned_to_float(e, x0),
        unsigned_to_float(e, y0),
        unsigned_to_float(e, z0),
        zero,
    ];
    let corner_high = [
        unsigned_to_float(e, x1),
        unsigned_to_float(e, y1),
        unsigned_to_float(e, z1),
        zero,
    ];

    let scale = load_lanes(e, transform + 0x40);
    let ones = load_lanes(e, ONES);
    let divisor = [scale[0], scale[1], scale[2], ones[3]];
    let offset = load_lanes(e, transform + 0x20);
    let estimate = divisor.map(rcp_estimate);

    let reciprocal: Lanes = std::array::from_fn(|lane| {
        (estimate[lane] + estimate[lane]) - (estimate[lane] * divisor[lane]) * estimate[lane]
    });
    let extent_low: Lanes =
        std::array::from_fn(|lane| corner_low[lane] * reciprocal[lane] - offset[lane]);
    let extent_high: Lanes =
        std::array::from_fn(|lane| corner_high[lane] * reciprocal[lane] - offset[lane]);
    store_lanes(e, low, extent_low);
    store_lanes(e, high, extent_high);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.u32(me + 8) as i32;
    let capacity = (e.mem.u32(me + 0xc) & 0x3fff_ffff) as i32;
    let wanted = size.wrapping_add(1);
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let count = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(me + 4),
                count,
                DISPLAY_SIZE as i32
            )
        );
    }
    let slot = e
        .mem
        .u32(me + 8)
        .wrapping_shl(7)
        .wrapping_add(e.mem.u32(me + 4));
    if slot != 0 {
        typed_call!(
            FAMILY,
            0x00de_1210,
            crate::havok::sdk::hkdisplayaabb::hk_display_aabb_construct(e, Ptr::new(slot))
        );
    }
    let grown = e.mem.u32(me + 8).wrapping_add(1);
    e.mem.set_u32(me + 8, grown);
    let display = (size as u32)
        .wrapping_shl(7)
        .wrapping_add(e.mem.u32(me + 4));
    typed_call!(
        FAMILY,
        0x00de_1170,
        crate::havok::sdk::hkdisplayaabb::hk_display_aabb_set_extents(
            e,
            Ptr::new(display),
            Ptr::new(low),
            Ptr::new(high)
        )
    );
}
type Lanes = [f32; 4];
const ONES: u32 = 0x010c_7170;
const ZERO: u32 = 0x0101_1d78;
fn load_lanes(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn store_lanes(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn unsigned_to_float(e: &Engine, value: u32) -> f32 {
    let mut wide = f64::from(value as i32);
    if (value as i32) < 0 {
        wide += f64::from(e.global::<f32>(UNSIGNED_BIAS));
    }
    crate::native::to_float(wide)
}
const UNSIGNED_BIAS: u32 = 0x0109_9378;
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
// Typed from 00d6a2f0
pub fn hkp_midphase_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, world: Ptr) {
    let me = this.addr();
    let w = world.addr();
    profile_record(e, LABEL_START);
    let old_count = e.mem.u32(me + 8) as i32;
    let mut old = e.mem.u32(me + 4);
    if old_count > 0 {
        for _ in 0..old_count {
            e.vcall(old, 0, &args![0u32]);
            old = old.wrapping_add(DISPLAY_SIZE);
        }
    }
    e.mem.set_u32(me + 8, 0);
    e.with_stack(0x40, |e, frame| {
        let low = frame.addr();
        let high = frame.addr() + 0x10;
        let pointers = frame.addr() + 0x20;
        for list_offset in [0x28u32, 0x34] {
            let list = w + list_offset;
            let mut entity_index = 0i32;
            while entity_index < e.mem.u32(list + 4) as i32 {
                let entity = e.mem.u32(e.mem.u32(list) + 4 * entity_index as u32);
                let children = entity + 0x48;
                let mut child_index = 0i32;
                while child_index < e.mem.u32(children + 4) as i32 {
                    let child = e.mem.u32(e.mem.u32(children) + 4 * child_index as u32);
                    let mut node = e.mem.u32(child + 0x54);
                    if node != 0 {
                        let mut index = 0u32;
                        while index < u32::from(e.mem.u16(child + 0x50)) {
                            append_node_box(e, me, w, node, low, high);
                            node = node.wrapping_add(0x20);
                            index += 1;
                        }
                    }
                    child_index += 1;
                }
                entity_index += 1;
            }
        }
        let count = e.mem.u32(me + 8) as i32;
        e.mem.set_u32(pointers, 0);
        e.mem.set_u32(pointers + 4, 0);
        e.mem.set_u32(pointers + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        if count == 0 {
            e.mem.set_u32(pointers, 0);
            e.mem.set_u32(pointers + 4, count as u32);
            e.mem.set_u32(pointers + 8, 0x8000_0000);
        } else {
            // The allocator rounds the request and reports the bytes it granted.
            let request = frame.addr() + 0x30;
            e.mem.set_u32(request, (count as u32).wrapping_mul(4));
            let data = e.vcall(allocator, 0xc, &args![request]).u32();
            let granted = e.mem.u32(request) as i32;
            let words = granted.wrapping_add((granted >> 31) & 3) >> 2;
            let capacity = if words == 0 {
                0x8000_0000
            } else {
                words as u32
            };
            e.mem.set_u32(pointers, data);
            e.mem.set_u32(pointers + 4, words as u32);
            e.mem.set_u32(pointers + 8, capacity);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(pointers + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(pointers),
                    wanted,
                    4u32 as i32
                )
            );
        }
        e.mem.set_u32(pointers + 4, count as u32);
        if count > 0 {
            let mut offset = 0u32;
            for index in 0..count as u32 {
                let data = e.mem.u32(pointers);
                let display = e.mem.u32(me + 4).wrapping_add(offset);
                e.mem.set_u32(data.wrapping_add(4 * index), display);
                offset = offset.wrapping_add(DISPLAY_SIZE);
            }
        }
        let handler = e.mem.u32(me.wrapping_sub(0x10));
        let process: u32 = e.global(PROCESS_ID);
        e.vcall(
            handler,
            0x38,
            &args![pointers, 0xffff_a500u32, 0u32, process],
        );
        profile_record(e, LABEL_END);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(pointers + 8);
        e.mem.set_u32(pointers + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(pointers);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
    });
}
