use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
const SLOT_SAMPLE_PARTIAL_TRACKS: u32 = 0x10;
const TOTAL_FLOATS: u32 = 0x38;
const TOTAL_TRANSFORMS: u32 = 0x2c;
const TRANSFORMS: u32 = 0x28;
fn blend_transform(e: &mut Engine, from: u32, to: u32, delta: f32, out: u32) {
    let ones = load_vec(e, ONES);
    let mul = |a: Vec4, b: Vec4| zip_with(a, b, |x, y| x * y);
    let add_lanes = |a: Vec4, b: Vec4| zip_with(a, b, |x, y| x + y);
    let translation_from = load_vec(e, from);
    let rotation_from = load_vec(e, from + 0x10);
    let scale_from = load_vec(e, from + 0x20);
    let translation_to = load_vec(e, to);
    let rotation_to = load_vec(e, to + 0x10);
    let scale_to = load_vec(e, to + 0x20);
    let weight = [delta; 4];
    let rest = zip_with(ones, weight, |x, y| x - y);
    store_vec(
        e,
        out + 0x20,
        add_lanes(mul(rest, scale_from), mul(scale_to, weight)),
    );
    store_vec(
        e,
        out,
        add_lanes(mul(rest, translation_from), mul(translation_to, weight)),
    );
    let products = mul(rotation_to, rotation_from);
    let outer = products[0] + products[2];
    let inner = products[1] + products[3];
    let dot = inner + outer;
    let rest_x87 = crate::native::to_float(1.0 - f64::from(x87_quiet(delta)));
    let sign = if 0.0 > dot {
        e.mem.f32(ZEROS) - delta
    } else {
        delta
    };
    let sign = x87_quiet(sign);
    let rotation = add_lanes(
        mul([rest_x87; 4], rotation_from),
        mul([sign; 4], rotation_to),
    );
    let rotation = e.with_stack(16, |e, scratch| {
        store_vec(e, scratch.addr(), rotation);
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, scratch)
        );
        load_vec(e, scratch.addr())
    });
    store_vec(e, out + 0x10, rotation);
}
fn frame_and_delta(e: &mut Engine, this: u32, time: f32) -> (u32, f32) {
    e.with_stack(8, |e, results| {
        let delta_at = results.addr() + 4;
        typed_call!(FAMILY,0x00e2_f7c0, crate::havok::dispatch_ops::hkawaveletcompressedanimation::hka_animation_get_frame_and_delta(e, Ptr::new(this), x87_quiet(time), results.addr(), delta_at));
        (e.mem.u32(results.addr()), e.mem.f32(delta_at))
    })
}
const ONES: u32 = 0x010e_c7f0;
const ZEROS: u32 = 0x010c_7160;

type Vec4 = [f32; 4];

const FLOATS: u32 = 0x34;
const DURATION: u32 = 0xc;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_SAMPLE: u32 = 0x010e_bd50;
const SLOT_GET_DATA_CHUNKS: u32 = 0x28;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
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
// Typed from 00e3f920
pub fn sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) {
    let transform_tracks = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_tracks = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    e.vcall(
        this.addr(),
        SLOT_SAMPLE_PARTIAL_TRACKS,
        &args![
            x87_quiet(time),
            transform_tracks,
            transforms,
            float_tracks,
            floats,
            cache
        ],
    );
}

// Typed from 00e3f970
pub fn get_max_size_of_combined_data_chunks(e: &mut Engine, this: Ptr) -> u32 {
    let floats = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    let transforms = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_bytes = floats.wrapping_mul(8).wrapping_add(0x1f) & 0xffff_fff0;
    let transform_bytes = transforms.wrapping_mul(3) << 5;
    float_bytes.wrapping_add(transform_bytes).wrapping_add(0x40)
}

// Typed from 00e3f990
pub fn get_num_original_frames(e: &mut Engine, this: Ptr) -> i32 {
    let a = this.addr();
    let transforms = e.mem.u32(a + NUM_TRANSFORM_TRACKS) as i32;
    if transforms != 0 {
        (e.mem.u32(a + TOTAL_TRANSFORMS) as i32) / transforms
    } else {
        (e.mem.u32(a + TOTAL_FLOATS) as i32) / (e.mem.u32(a + NUM_FLOAT_TRACKS) as i32)
    }
}

// Typed from 00e3f9b0
pub fn sample_individual_transform_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    tracks: Ptr,
    count: u32,
    out: Ptr,
) {
    let a = this.addr();
    let (frame, delta) = frame_and_delta(e, a, time);
    for index in 0..count {
        let track = e.mem.u16(tracks.addr().wrapping_add(index.wrapping_mul(2))) as i16;
        if track < 0 {
            continue;
        }
        let total = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
        let track = i32::from(track);
        if track >= total as i32 {
            continue;
        }
        let first = total
            .wrapping_mul(frame)
            .wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(e.mem.u32(a + TRANSFORMS));
        let from = first.wrapping_add((track as u32).wrapping_mul(3).wrapping_shl(4));
        let to = first.wrapping_add(
            total
                .wrapping_add(track as u32)
                .wrapping_mul(3)
                .wrapping_shl(4),
        );
        blend_transform(
            e,
            from,
            to,
            delta,
            out.addr().wrapping_add(index.wrapping_mul(0x30)),
        );
    }
}

// Typed from 00e3fb60
pub fn sample_individual_float_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    tracks: Ptr,
    count: u32,
    out: Ptr,
) {
    let a = this.addr();
    let (frame, delta) = frame_and_delta(e, a, time);
    let rest = crate::native::to_float(1.0 - f64::from(delta));
    for index in 0..count {
        let track = e.mem.u16(tracks.addr().wrapping_add(index.wrapping_mul(2))) as i16;
        if track < 0 {
            continue;
        }
        let total = e.mem.u32(a + NUM_FLOAT_TRACKS);
        let track = i32::from(track);
        if track >= total as i32 {
            continue;
        }
        let base = e
            .mem
            .u32(a + FLOATS)
            .wrapping_add(total.wrapping_mul(frame).wrapping_mul(4));
        let current = e.mem.f32(base.wrapping_add((track as u32).wrapping_mul(4)));
        let next = e
            .mem
            .f32(base.wrapping_add(total.wrapping_add(track as u32).wrapping_mul(4)));
        let value = f64::from(next) * f64::from(delta) + f64::from(current) * f64::from(rest);
        e.mem.set_f32(
            out.addr().wrapping_add(index.wrapping_mul(4)),
            crate::native::to_float(value),
        );
    }
}

// Typed from 00e3fd20
pub fn get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
    out: Ptr,
    _unused_4: u32,
) {
    let a = this.addr();
    let o = out.addr();
    e.mem.set_u32(o, a);
    e.mem.set_u32(o + 4, 0x40);
    let mut index = 1u32;
    let transforms = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
    if (transforms as i32) > 0 {
        let start = transforms
            .wrapping_mul(frame)
            .wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(e.mem.u32(a + TRANSFORMS));
        e.mem.set_u32(o + 0xc, start);
        e.mem
            .set_u32(o + 0x10, transforms.wrapping_mul(3).wrapping_shl(5));
        index = 2;
    }
    let floats = e.mem.u32(a + NUM_FLOAT_TRACKS);
    if (floats as i32) > 0 {
        let record = o.wrapping_add(index * 12);
        let start = e
            .mem
            .u32(a + FLOATS)
            .wrapping_add(floats.wrapping_mul(frame).wrapping_mul(4));
        let low = start & 0xf;
        e.mem.set_u32(record, start & 0xffff_fff0);
        e.mem.set_u8(record + 8, low.to_le_bytes()[0]);
        e.mem.set_u32(
            record + 4,
            low.wrapping_add(floats.wrapping_mul(8)).wrapping_add(0xf) & 0xffff_fff0,
        );
    }
}

// Typed from 00e3fda0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sample_partial_with_data_chunks(
    e: &mut Engine,
    _unused_1: u32,
    delta: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    chunks: Ptr,
    _unused_8: u32,
) {
    let c = chunks.addr();
    let animation = e.mem.u32(c);
    let transforms = e.mem.u32(animation + NUM_TRANSFORM_TRACKS);
    let mut index = 1u32;
    if (transforms as i32) > 0 {
        let from = e.mem.u32(c + 0xc);
        let to = transforms
            .wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(from);
        for track in 0..num_transforms {
            let step = track.wrapping_mul(0x30);
            blend_transform(
                e,
                from.wrapping_add(step),
                to.wrapping_add(step),
                delta,
                transforms_out.wrapping_add(step),
            );
        }
        index = 2;
    }
    let floats = e.mem.u32(animation + NUM_FLOAT_TRACKS);
    if (floats as i32) > 0 {
        let record = c.wrapping_add(index * 12);
        let current = u32::from(e.mem.u8(record + 8)).wrapping_add(e.mem.u32(record));
        let next = current.wrapping_add(floats.wrapping_mul(4));
        let rest = crate::native::to_float(1.0 - f64::from(delta));
        for value in 0..num_floats {
            let step = value.wrapping_mul(4);
            let blended = f64::from(e.mem.f32(current.wrapping_add(step))) * f64::from(rest)
                + f64::from(delta) * f64::from(e.mem.f32(next.wrapping_add(step)));
            e.mem.set_f32(
                floats_out.wrapping_add(step),
                crate::native::to_float(blended),
            );
        }
    }
}

// Typed from 00e3ffc0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    _unused_6: u32,
) {
    let a = this.addr();
    profile_record(e, LABEL_SAMPLE);
    if e.mem.f32(a + DURATION) <= time {
        for track in 0..num_transforms {
            let source = e
                .mem
                .u32(a + TOTAL_TRANSFORMS)
                .wrapping_sub(e.mem.u32(a + NUM_TRANSFORM_TRACKS))
                .wrapping_add(track)
                .wrapping_mul(3)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(a + TRANSFORMS));
            let target = transforms_out.wrapping_add(track.wrapping_mul(0x30));
            for part in [0u32, 0x10, 0x20] {
                let vector = load_vec(e, source.wrapping_add(part));
                store_vec(e, target.wrapping_add(part), vector);
            }
        }
        for value in 0..num_floats {
            let index = e
                .mem
                .u32(a + TOTAL_FLOATS)
                .wrapping_sub(e.mem.u32(a + NUM_FLOAT_TRACKS))
                .wrapping_add(value);
            let bits = e
                .mem
                .u32(e.mem.u32(a + FLOATS).wrapping_add(index.wrapping_mul(4)));
            e.mem.set_u32(
                floats_out.wrapping_add(value.wrapping_mul(4)),
                x87_quiet_bits(bits),
            );
        }
    } else {
        let (frame, delta) = frame_and_delta(e, a, time);
        let delta = x87_quiet(delta);
        // The exe aligns ESP, then `SUB ESP,0x34` and three pushes: a 0x40-byte frame, the three
        // chunk records at +0x1c (00e40138..00e4015e).
        with_aligned_frame(e, 0x40, |e, stack| {
            let chunks = stack + 0x1c;
            for offset in [8u32, 0x14, 0x20] {
                e.mem.set_u8(chunks + offset, 0);
            }
            e.vcall(a, SLOT_GET_DATA_CHUNKS, &args![frame, delta, chunks, 3u32]);
            typed_call!(FAMILY,0x00e3_fda0, crate::havok::group_ops::hkainterleaveduncompressedanimation::sample_partial_with_data_chunks(e, frame, delta, num_transforms, transforms_out, num_floats, floats_out, Ptr::new(chunks), 3));
        });
    }
    profile_record(e, LABEL_END);
}
