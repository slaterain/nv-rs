use super::{load_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const MEDIATOR_VTABLE: u32 = 0x010d_40b4;
const CLAMP_MAX: u32 = 0x011b_6d70;
const CLAMP_MIN: u32 = 0x0126_7e30;
const COPY_BOUNDING_VOLUME_DATA: u32 = 0x00cf_8690;
fn corner_words(offset: Vec4, corner: Vec4, scale: Vec4, upper: Vec4, lower: Vec4) -> [u32; 4] {
    let sum = zip_with(offset, corner, |a, b| a + b);
    let scaled = zip_with(sum, scale, |a, b| a * b);
    let capped = zip_with(scaled, upper, minps);
    let clamped = zip_with(capped, lower, maxps);
    clamped.map(float_to_word)
}
fn float_to_word(value: f32) -> u32 {
    u32::from_ne_bytes(engine_core::x87::fistp(f64::from(value)).to_ne_bytes())
}

type Vec4 = [f32; 4];
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00d9df50
pub fn hkp_collidable_mediator_ctor(
    e: &mut Engine,
    this: Ptr,
    collidables: Ptr,
    context: Ptr,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), MEDIATOR_VTABLE);
    e.mem.set_u32(this.addr() + 8, collidables.addr());
    if context.addr() != 0 && (e.mem.u32(collidables.addr() + 4) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let list = e.mem.u32(this.addr() + 8);
            let collidable = e.mem.u32(e.mem.u32(list) + index * 4);
            if e.mem.u32(collidable + 0x20) > e.mem.u32(collidable + 0x30) {
                let owner = collidable.wrapping_add(e.mem.u8(collidable + 0x10) as i8 as u32);
                if e.mem.u8(collidable + 0x18) == 1 {
                    let broad_phase = e.mem.u32(context.addr() + 0x78);
                    e.with_stack(4, |e, entity| {
                        e.mem.set_u32(entity.addr(), owner);
                        e.call(ENTITY_BATCH_RECALC_AABB, &args![broad_phase, entity, 1u32]);
                    });
                } else {
                    e.with_stack(0x2c, |e, aabb| {
                        e.vcall(owner, 0x18, &args![aabb]);
                        typed_call!(FAMILY,0x00d0_7950, crate::havok::dispatch_ops::hkpphantom::hkp_phantom_set_bounding_volume_data(e, Ptr::new(owner), aabb));
                    });
                }
            }
            index += 1;
            let list = e.mem.u32(this.addr() + 8);
            if (index as i32) >= (e.mem.u32(list + 4) as i32) {
                break;
            }
        }
    }
    this
}

// Typed from 00d9e020
pub fn hkp_collidable_mediator_project_primitive(
    e: &mut Engine,
    _unused_this: Ptr,
    primitive: Ptr,
    out: Ptr,
) {
    let base = primitive.addr();
    let words: [u32; 8] = if e.mem.u32(base + 0x20) > e.mem.u32(base + 0x30) {
        let owner = base.wrapping_add(e.mem.u8(base + 0x10) as i8 as u32);
        let world = e.mem.u32(owner + 8);
        let shape = e.mem.u32(base);
        let transform = e.mem.u32(base + 8);
        let broad_phase = e.mem.u32(world + 0x78);
        e.with_stack(0x20, |e, aabb| {
            e.vcall(shape, 0x1c, &args![transform, 0.0f32, aabb]);
            let low = load_vec(e, aabb.addr());
            let high = load_vec(e, aabb.addr() + 0x10);
            let offset_low = load_vec(e, broad_phase + 0x20);
            let offset_high = load_vec(e, broad_phase + 0x30);
            let scale = load_vec(e, broad_phase + 0x40);
            let upper = load_vec(e, CLAMP_MAX);
            let lower = load_vec(e, CLAMP_MIN);
            let mut min = corner_words(offset_low, low, scale, upper, lower);
            let mut max = corner_words(offset_high, high, scale, upper, lower);
            min[3] = 0;
            max[3] &= 0xff00_0000;
            [
                min[0], min[1], min[2], min[3], max[0], max[1], max[2], max[3],
            ]
        })
    } else {
        e.with_stack(0x20, |e, copy| {
            e.call(
                COPY_BOUNDING_VOLUME_DATA,
                &args![copy, primitive.addr() + 0x20],
            );
            std::array::from_fn(|i| {
                e.mem
                    .u32(copy.addr() + 4 * u32::try_from(i).expect("index fits in a game word"))
            })
        })
    };
    for (i, word) in words.into_iter().enumerate() {
        let shifted = word << 1;
        let high_word = (shifted >> 16) as u16;
        let value = if i < 4 {
            high_word
        } else {
            high_word.saturating_add(1)
        };
        e.mem.set_u16(
            out.addr() + 2 * u32::try_from(i).expect("index fits in a game word"),
            value,
        );
    }
}
