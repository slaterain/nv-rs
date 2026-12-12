use super::{add_lanes, load_bits, load_vec, mul, shufps, store_bits, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x010d_4050;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const HIT_COLLIDABLE: u32 = 0x50;
const HIT_FRACTION: u32 = 0x10;
fn load_frame(e: &Engine, transform: u32) -> Frame {
    Frame {
        rows: [
            load_vec(e, transform),
            load_vec(e, transform + 0x10),
            load_vec(e, transform + 0x20),
        ],
        translation: load_vec(e, transform + 0x30),
    }
}
struct Frame {
    rows: [Vec4; 3],
    translation: Vec4,
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

type Vec4 = [f32; 4];

const MINUS_ONE_F32: u32 = 0x0101_2054;
const ONE_F32: u32 = 0x0101_2068;
fn bundle_ray(index: u32) -> u32 {
    0x30 * index
}
fn transpose(vectors: [Vec4; 4]) -> [Vec4; 3] {
    let low01 = shufps(vectors[0], vectors[1], 0x44);
    let high01 = shufps(vectors[0], vectors[1], 0xee);
    let low23 = shufps(vectors[2], vectors[3], 0x44);
    let high23 = shufps(vectors[2], vectors[3], 0xee);
    [
        shufps(low01, low23, 0x88),
        shufps(low01, low23, 0xdd),
        shufps(high01, high23, 0x88),
    ]
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

const LANE_BITS: u32 = 0x010c_92e0;
const CASTER_SIZE: u32 = 0x14;
// Typed from 00d979a0
pub fn hk_kd_tree_bundle_cast_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00d979c0
pub fn hkp_kd_tree_collidable_raycaster_has_hit(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let hit = e.mem.u32(this.addr() + 0x10);
    let found = e.mem.u32(hit + HIT_COLLIDABLE) != 0;
    e.mem.set_u8(out.addr(), u8::from(found));
    out
}

// Typed from 00d979e0
pub fn hkp_kd_tree_collidable_raycaster_get_hit_fraction(e: &mut Engine, this: Ptr) -> f32 {
    let hit = e.mem.u32(this.addr() + 0x10);
    x87_quiet(e.mem.f32(hit + HIT_FRACTION))
}

// Typed from 00d97a10
pub fn hk_kd_tree_collidable_ray_bundle_caster_get_hit_fractions(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let hits = e.mem.u32(this.addr() + 0x10);
    for lane in 0..4u32 {
        let fraction = x87_quiet(e.mem.f32(hits + HIT_FRACTION + 0x60 * lane));
        e.mem.set_f32(out.addr() + 4 * lane, fraction);
    }
}

// Typed from 00d97a40
pub fn hkp_kd_tree_collidable_raycaster_add_mid_phase_hit(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    candidate: Ptr,
) -> Ptr {
    let this = this.addr();
    let candidate = candidate.addr();
    let object = e.mem.u32(candidate);
    let reject = e.with_stack(0x50, |e, frame| {
        let flag = frame.addr() + 0x1b;
        let ray_local = frame.addr() + 0x20;
        if object == 0 {
            return true;
        }
        let filter = e.mem.u32(this + 8);
        let ray = e.mem.u32(this + 4);
        if filter != 0 {
            let verdict = e.vcall(filter, 4, &args![flag, ray, candidate]).u32();
            if e.mem.u8(verdict) == 0 {
                return true;
            }
        }
        let transform = e.mem.u32(candidate + 8);
        let local = load_frame(e, transform);
        let from = local.to_local(load_vec(e, ray));
        store_vec(e, ray_local, from);
        let to = local.to_local(load_vec(e, ray + 0x10));
        store_vec(e, ray_local + 0x10, to);
        let filter_word = e.mem.u32(ray + 0x24);
        let user_word = e.mem.u32(this + 0xc);
        e.mem.set_u32(ray_local + 0x20, filter_word);
        e.mem.set_u32(ray_local + 0x24, user_word);
        let other = e.mem.u32(this + 0x14);
        if other != 0 {
            e.vcall(object, 0x24, &args![ray_local, candidate, other]);
            return true;
        }
        let hit = e.mem.u32(this + 0x10);
        e.vcall(object, 0x20, &args![flag, ray_local, hit]);
        if e.mem.u8(flag) == 0 {
            return true;
        }
        e.mem.set_u32(hit + HIT_COLLIDABLE, candidate);
        let normal = load_vec(e, hit);
        let [r0, r1, r2] = local.rows;
        let rotated = add_lanes(
            add_lanes(mul(splat(normal, 0), r0), mul(splat(normal, 1), r1)),
            mul(splat(normal, 2), r2),
        );
        store_vec(e, hit, rotated);
        false
    });
    e.mem.set_u8(result.addr(), u8::from(!reject));
    result
}

// Typed from 00d97c90
pub fn hk_kd_tree_collidable_ray_bundle_caster_add_mid_phase_hit(
    e: &mut Engine,
    this: Ptr,
    candidate: Ptr,
    mask: Ptr,
) {
    let this = this.addr();
    let candidate = candidate.addr();
    let mask = mask.addr();
    let object = e.mem.u32(candidate);
    if object == 0 {
        return;
    }
    let transform = e.mem.u32(candidate + 8);
    let filter = e.mem.u32(this + 8);
    let rays = e.mem.u32(this + 4);
    e.with_stack(0x240, |e, frame| {
        let base = frame.addr();
        let flag = base + 0x1f;
        let mut lanes: Vec4 = [e.mem.f32(ONE_F32); 4];
        if filter != 0 {
            for lane in 0..4u32 {
                let bits = load_bits(e, mask);
                let signs = bits
                    .iter()
                    .enumerate()
                    .fold(0u32, |sum, (n, word)| sum | ((word >> 31) << n));
                let live = e.mem.u32(LANE_BITS + 4 * lane) & signs != 0;
                lanes[lane as usize] = if live {
                    let ray = rays + bundle_ray(lane);
                    let verdict = e.vcall(filter, 4, &args![flag, ray, candidate]).u32();
                    if e.mem.u8(verdict) == 0 {
                        e.mem.f32(MINUS_ONE_F32)
                    } else {
                        e.mem.f32(ONE_F32)
                    }
                } else {
                    e.mem.f32(MINUS_ONE_F32)
                };
            }
        }
        let lane_mask: [u32; 4] = lanes.map(|v| if 0.0 <= v { u32::MAX } else { 0 });
        store_bits(e, base + 0xf0, lane_mask);
        let local = load_frame(e, transform);
        let ray_vectors = |e: &Engine, offset: u32| -> [Vec4; 4] {
            std::array::from_fn(|lane| {
                local.to_local(load_vec(
                    e,
                    rays + bundle_ray(u32::try_from(lane).expect("index fits in a game word"))
                        + offset,
                ))
            })
        };
        let starts = transpose(ray_vectors(e, 0));
        let ends = transpose(ray_vectors(e, 0x10));
        for (n, vector) in starts.into_iter().chain(ends).enumerate() {
            store_vec(
                e,
                base + 0x80 + 0x10 * u32::try_from(n).expect("index fits in a game word"),
                vector,
            );
        }
        let filter_word = e.mem.u32(rays + 0x24);
        let user_word = e.mem.u32(this + 0xc);
        e.mem.set_u32(base + 0xe0, filter_word);
        e.mem.set_u32(base + 0xe4, user_word);
        let one = e.mem.f32(ONE_F32);
        for hit in 0..4u32 {
            let record = base + 0x100 + 0x50 * hit;
            e.mem.set_f32(record + HIT_FRACTION, one);
            e.mem.set_u32(record + 0x14, u32::MAX);
            e.mem.set_u32(record + 0x20, u32::MAX);
            e.mem.set_u32(record + 0x40, 0);
        }
        e.vcall(
            object,
            0x28,
            &args![base + 0x60, base + 0x80, base + 0x100, base + 0xf0],
        );
        let best = e.mem.u32(this + 0x10);
        let [r0, r1, r2] = local.rows;
        for hit in 0..4u32 {
            let record = base + 0x100 + 0x50 * hit;
            let target = best + 0x60 * hit;
            let fraction = e.mem.f32(record + HIT_FRACTION);
            let held = e.mem.f32(target + HIT_FRACTION);
            if one > fraction && held > fraction {
                copy_vec(e, record, target);
                e.mem.set_f32(target + HIT_FRACTION, x87_quiet(fraction));
                for word in 0..12u32 {
                    let value = e.mem.u32(record + 0x14 + 4 * word);
                    e.mem.set_u32(target + 0x14 + 4 * word, value);
                }
                e.mem.set_u32(target + HIT_COLLIDABLE, candidate);
                let normal = load_vec(e, record);
                let rotated = add_lanes(
                    add_lanes(mul(splat(normal, 1), r1), mul(splat(normal, 0), r0)),
                    mul(splat(normal, 2), r2),
                );
                store_vec(e, target, rotated);
            }
        }
    });
}

// Typed from 00d98300
pub fn initialises_four_hit_records(e: &mut Engine, this: Ptr) {
    let one = e.mem.f32(ONE_F32);
    for hit in 0..4u32 {
        let record = this.addr() + 0x50 * hit;
        e.mem.set_f32(record + HIT_FRACTION, one);
        e.mem.set_u32(record + 0x14, u32::MAX);
        e.mem.set_u32(record + 0x20, u32::MAX);
        e.mem.set_u32(record + 0x40, 0);
    }
}

// Typed from 00d98360
pub fn hk_kd_tree_collidable_ray_bundle_caster_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, CASTER_SIZE]);
    }
    this
}

impl Frame {
    fn to_local(&self, point: Vec4) -> Vec4 {
        let [a, b, c] = self.rows;
        let v = super::zip_with(point, self.translation, |x, y| x - y);
        let x = [a[0], b[0], c[0], c[1]];
        let y = [a[1], b[1], c[1], c[3]];
        let z = [a[2], b[2], c[2], c[3]];
        add_lanes(
            add_lanes(mul(splat(v, 1), y), mul(splat(v, 0), x)),
            mul(z, splat(v, 2)),
        )
    }
}
