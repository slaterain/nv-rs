use engine_core::prelude::*;
const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const ONE: u32 = 0x0101_2068;
// Typed from 00e2f8e0
pub fn hka_wavelet_compressed_animation_sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) -> u32 {
    let transform_count = e.mem.u32(this.addr() + 0x10);
    let float_count = e.mem.u32(this.addr() + 0x14);
    e.vcall(
        this.addr(),
        0x10,
        &args![
            x87_quiet(time),
            transform_count,
            transforms,
            float_count,
            floats,
            cache
        ],
    )
    .u32()
}

// Typed from 00e2f950
pub fn hka_wavelet_compressed_animation_sample_individual_float_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    out: u32,
) {
    for index in 0..count {
        e.mem.set_u32(out.wrapping_add(index.wrapping_mul(4)), 0);
    }
}

// Typed from 00e2fa00
pub fn hka_wavelet_compressed_animation_clear_all_cache_keys(
    e: &mut Engine,
    this: Ptr,
    cache: u32,
) {
    let t = this.addr();
    let block_size = e.mem.u32(t + 0x2c);
    let frames = e.vcall(t, 0x20, &args![]).u32();
    let last = frames.wrapping_sub(1) as i32;
    let divisor = block_size as i32;
    if divisor == 0 || (last == i32::MIN && divisor == -1) {
        panic!("integer divide fault at 0x00e2fa13");
    }
    let bytes = e.mem.u32(t + 0x34).wrapping_mul(block_size).wrapping_mul(4);
    let blocks = (last / divisor).wrapping_add(1);
    if blocks > 0 {
        // The scratch byte is the high byte of a saved word in the exe's frame.
        e.with_stack(4, |e, slot| {
            let mut index: i32 = 0;
            loop {
                let key = e.mem.u32(t + 0x64).wrapping_add(index as u32);
                e.vcall(cache, 0x14, &args![slot.addr() + 3, key, bytes]);
                index = index.wrapping_add(1);
                if index >= blocks {
                    break;
                }
            }
        });
    }
}

// Typed from 00e2fbc0
pub fn hka_wavelet_compressed_animation_sample_individual_transform_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    out: u32,
) {
    let mut at = out;
    for _ in 0..count {
        for lane in 0..4 {
            e.mem.set_u32(at + 4 * lane, 0);
        }
        for lane in 0..4 {
            let word = e.mem.u32(IDENTITY_ROTATION + 4 * lane);
            e.mem.set_u32(at + 0x10 + 4 * lane, word);
        }
        let one = e.mem.u32(ONE);
        for lane in 0..4 {
            e.mem.set_u32(at + 0x20 + 4 * lane, one);
        }
        at = at.wrapping_add(0x30);
    }
}
