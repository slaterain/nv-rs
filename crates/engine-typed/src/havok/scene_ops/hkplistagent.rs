use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_ENTRIES: u32 = 0x00da_4aa0;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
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
fn splat(value: f32) -> Lanes {
    [value; 4]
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
type Lanes = [f32; 4];
const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;
fn xor_mask(e: &mut Engine, from: u32, mask: u32, to: u32) {
    let bits: [u32; 4] = std::array::from_fn(|lane| {
        let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
        e.mem.u32(from.wrapping_add(offset)) ^ e.mem.u32(mask.wrapping_add(offset))
    });
    for (lane, value) in bits.iter().enumerate() {
        e.mem.set_u32(
            to.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
// Typed from 00d369a0
pub fn hkp_list_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    pair: Ptr,
    input: Ptr,
    output: u32,
) {
    let manager = e.mem.u32(pair.addr());
    let second = e.mem.u32(pair.addr() + 8);
    let this_word = e.mem.u32(this.addr() + 8);
    let factor = x87_quiet(e.mem.f32(input.addr() + 0x58));
    let first = e.mem.u32(a + 8);
    e.with_stack(0x80, |e, record| {
        let at = record.addr();
        e.mem.set_u32(at, a);
        e.mem.set_u32(at + 4, pair.addr());
        e.mem.set_u32(at + 8, 0);
        e.mem.set_u32(at + 0xc, input.addr());
        e.mem.set_u32(at + 0x10, this_word);
        let first_lower = load(e, first + 0x40);
        let first_upper = load(e, first + 0x50);
        let second_lower = load(e, second + 0x40);
        let second_upper = load(e, second + 0x50);
        let first_scale =
            crate::native::to_float((factor as f64) * (e.mem.f32(first + 0x5c) as f64));
        let second_scale =
            crate::native::to_float((factor as f64) * (e.mem.f32(second + 0x5c) as f64));
        let from_first = mul(sub(first_lower, first_upper), splat(first_scale));
        let from_second = mul(splat(second_scale), sub(second_upper, second_lower));
        let mut velocity = add_lanes(from_second, from_first);
        let second_term = ((e.mem.f32(second + 0x9c) as f64) * (second_scale as f64))
            * (e.mem.f32(second + 0xa0) as f64);
        let first_term = ((e.mem.f32(first + 0x9c) as f64) * (first_scale as f64))
            * (e.mem.f32(first + 0xa0) as f64);
        velocity[3] = crate::native::to_float(second_term + first_term);
        store(e, at + 0x70, velocity);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(at + 0x20),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        let count = e.mem.u32(manager + 0x1c);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let list = e.mem.u32(router);
        let room = count.wrapping_mul(4).wrapping_add(0x83) & 0xffff_ff80;
        e.mem.set_u32(router, list.wrapping_add(room));
        let mut written = 0u32;
        let mut mask = 1u32;
        let mut index = 0u32;
        if (count as i32) > 0 {
            loop {
                let wanted =
                    index >= 0x100 || e.mem.u32(manager + 0x50 + (index >> 5) * 4) & mask != 0;
                if wanted {
                    e.mem.set_u32(list + written * 4, index);
                    written += 1;
                }
                mask = mask.rotate_left(1);
                index += 1;
                if (index as i32) >= (count as i32) {
                    break;
                }
            }
        }
        e.mem.set_u32(list + written * 4, 0xffff_ffff);
        e.call(
            PROCESS_ENTRIES,
            &args![this.addr() + 0x10, record, manager + 0x10, list, output],
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, list);
    });
}

// Typed from 00d36d60
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    output: Ptr,
) {
    let out = output.addr();
    let mut entry = e.mem.u32(out);
    let before = x87_quiet(e.mem.f32(out + 0x3030));
    typed_call!(
        FAMILY,
        0x00d3_69a0,
        crate::havok::scene_ops::hkplistagent::hkp_list_agent_process_collision(
            e,
            this,
            second,
            Ptr::new(first),
            Ptr::new(third),
            out
        )
    );
    if entry < e.mem.u32(out) {
        loop {
            let normal = load(e, entry + 0x10);
            let moved = add_lanes(mul(splat(normal[3]), normal), load(e, entry));
            store(e, entry, moved);
            xor_mask(e, entry + 0x10, NORMAL_SIGN_MASK, entry + 0x10);
            entry = entry.wrapping_add(0x30);
            if entry >= e.mem.u32(out) {
                break;
            }
        }
    }
    let after = x87_quiet(e.mem.f32(out + 0x3030));
    if after != before {
        xor_mask(e, out + 0x3020, NORMAL_SIGN_MASK, out + 0x3020);
        let nibbles = e.mem.u8(out + 0x304a);
        e.mem
            .set_u8(out + 0x304a, (nibbles >> 4) | ((nibbles & 0xf) << 4));
        let second_byte = e.mem.u8(out + 0x3049);
        let first_byte = e.mem.u8(out + 0x3048);
        e.mem.set_u8(out + 0x3049, first_byte);
        e.mem.set_u8(out + 0x3048, second_byte);
        let kept = e.mem.u16(out + 0x3040);
        let index = (second_byte as u32)
            .wrapping_add(first_byte as u32)
            .wrapping_sub(1);
        let other = out.wrapping_add(0x3040).wrapping_add(index.wrapping_mul(2));
        let moved = e.mem.u16(other);
        e.mem.set_u16(out + 0x3040, moved);
        e.mem.set_u16(other, kept);
        if e.mem.u8(out + 0x3048) & e.mem.u8(out + 0x3049) == 2 {
            let low = e.mem.u16(out + 0x3042);
            let high = e.mem.u16(out + 0x3044);
            e.mem.set_u16(out + 0x3042, high);
            e.mem.set_u16(out + 0x3044, low);
        }
    }
}
