use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_F64: u32 = 0x0101_1588;
const PUSH_BYTE: u32 = 0x00e3_17c0;
const PUSH_WORD: u32 = 0x00e3_1ad0;
fn push_back_byte(e: &mut Engine, array: u32, value: u8) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 1u32 as i32)
        );
    }
    let at = e.mem.u32(array + 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u8(at, value);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn truncate_to_int(value: f64) -> u32 {
    if value.is_nan() || value >= 2147483648.0 || value <= -2147483649.0 {
        0x8000_0000
    } else {
        u32::from_ne_bytes(engine_core::x87::fistp_chop(value).to_ne_bytes())
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const ANIMATION_CONSTRUCTOR: u32 = 0x00e2_f500;
const INITIALIZE: u32 = 0x00e3_1d50;
const VTABLE: u32 = 0x010d_e0ec;
fn clear_entries(e: &mut Engine, array: u32, count_at: u32) {
    if (e.mem.u32(count_at) as i32) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(array);
        e.mem.set_u32(data.wrapping_add(index.wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
        if (index as i32) >= (e.mem.u32(count_at) as i32) {
            break;
        }
    }
}
fn init_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn reserve_for(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
}
const NOT_OWNED: u32 = 0x8000_0000;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e31650
pub fn fills_the_ramp_between_start_and_end(
    e: &mut Engine,
    count: i32,
    array: u32,
    start: f32,
    end: f32,
) {
    let data = e.mem.u32(array);
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    e.mem.set_f32(data, start);
    e.mem
        .set_f32(data.wrapping_add((count as u32).wrapping_mul(4)), end);
    let divisor = f64::from(count as f32);
    let difference = f64::from(end) - f64::from(start);
    for k in 1..count {
        let value =
            crate::native::to_float((f64::from(k) / divisor) * difference + f64::from(start));
        e.mem
            .set_f32(data.wrapping_add((k as u32).wrapping_mul(4)), value);
    }
}

// Typed from 00e31ca0
pub fn writes_the_header_and_the_quantised_knots(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    values: u32,
) {
    let this = this.addr();
    let array = this + 0x74;
    let last = first.wrapping_add(second).wrapping_add(1) as i32;
    e.call(PUSH_WORD, &args![first, array]);
    e.call(PUSH_BYTE, &args![second, array]);
    if last < 0 {
        return;
    }
    for i in 0..=last as u32 {
        let data = e.mem.u32(values);
        let value = f64::from(e.mem.f32(data.wrapping_add(i.wrapping_mul(4))));
        let scale = f64::from(e.mem.f32(this + 0xc));
        let frames = e.mem.u32(this + 0x28).wrapping_sub(1) as i32;
        let half = e.mem.f64(HALF_F64);
        let key = truncate_to_int((value / scale) * f64::from(frames) + half);
        push_back_byte(e, array, key.to_le_bytes()[0]);
    }
}

// Typed from 00e32af0
pub fn hka_spline_compressed_animation_constructor(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    record: u32,
    settings: u32,
) -> u32 {
    let this = this.addr();
    e.call(ANIMATION_CONSTRUCTOR, &args![this, source]);
    e.mem.set_u32(this, VTABLE);
    for at in [0x44, 0x50, 0x5c, 0x68, 0x74] {
        init_array(e, this + at);
    }
    e.with_stack(0x24, |e, local| {
        let params = local.addr();
        for at in [0, 0xc, 0x18] {
            init_array(e, params + at);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(params + 8) & CAPACITY_MASK;
        if e.mem.u32(params + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(params), 0x1cu32 as i32));
        }
        let size = e.mem.u32(params + 4);
        let slot = e.mem.u32(params).wrapping_add(size.wrapping_mul(0x1c));
        if slot != 0 {
            for word in 0..7u32 {
                let value = e.mem.u32(record + 4 * word);
                e.mem.set_u32(slot + 4 * word, value);
            }
        }
        let size = e.mem.u32(params + 4);
        e.mem.set_u32(params + 4, size.wrapping_add(1));

        let transform_tracks = e.mem.u32(source + 0x10) as i32;
        reserve_for(e, params + 0xc, transform_tracks, 4);
        e.mem.set_u32(params + 0x10, transform_tracks as u32);
        let float_tracks = e.mem.u32(source + 0x14) as i32;
        reserve_for(e, params + 0x18, float_tracks, 4);
        e.mem.set_u32(params + 0x1c, float_tracks as u32);
        clear_entries(e, params + 0xc, source + 0x10);
        clear_entries(e, params + 0x18, source + 0x14);
        e.call(INITIALIZE, &args![this, source, params, settings]);
        typed_call!(FAMILY,0x00e3_2cf0, crate::havok::sdk::hkasplinecompressedanimationctor::per_track_compression_params_destructor(e, Ptr::new(params)));
    });
    this
}

// Typed from 00e32cf0
pub fn per_track_compression_params_destructor(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    release_array(e, this + 0x18, 4);
    release_array(e, this + 0xc, 4);
    release_array(e, this, 0x1c);
}
