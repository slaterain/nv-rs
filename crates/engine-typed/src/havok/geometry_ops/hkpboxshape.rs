use super::layouts::HkpBoxShape;
use super::{load_vec, store_vec};
use engine_core::prelude::*;
const PROFILE_BEGIN_BOX: u32 = 0x010c_70fc;
const PROFILE_END: u32 = 0x010c_41f8;
fn cast_ray_against_box(e: &mut Engine, this: Ptr<HkpBoxShape>, input: Ptr, output: Ptr) -> bool {
    let radius = e.get(this, HkpBoxShape::m_radius);
    let half = load_vec(e, this.addr() + HALF_EXTENTS);

    let reach: Vec4 = half.map(|extent| radius + extent);
    let negated: Vec4 = std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(reach[lane].to_bits() ^ mask)
    });
    let from = load_vec(e, input.addr() + RAY_FROM);
    let to = load_vec(e, input.addr() + RAY_TO);

    let from_high = move_mask(reach, from, |a, b| a <= b) & 7;
    let from_low = move_mask(from, negated, |a, b| a <= b) & 7;
    let to_high = move_mask(reach, to, |a, b| a <= b) & 7;
    let to_low = move_mask(to, negated, |a, b| a <= b) & 7;
    if (from_high & to_high) != 0 || (from_low & to_low) != 0 || (from_low | from_high) == 0 {
        return false;
    }

    let mut entry = 0.0f32;
    let mut exit = x87_quiet(e.mem.f32(output.addr() + OUT_HIT_FRACTION));
    let mut normal = [0.0f32; 4];
    let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE));
    let mut sign = 1.0f32;

    let mut faces = to_high | from_high;
    let mut start_beyond = from_high;
    for pass in 0..2 {
        for axis in (0..3usize).rev() {
            let bit = 1u32 << axis;
            if faces & bit == 0 {
                continue;
            }

            let face = x87_quiet(negated[axis]);
            let from_lane = from[axis] as f64;
            let to_lane = to[axis] as f64;

            let start_distance = crate::native::to_float(from_lane * sign as f64 + face as f64);
            let end_distance = crate::native::to_float(face as f64 + to_lane * sign as f64);
            let fraction = crate::native::to_float(
                start_distance as f64 / (start_distance as f64 - end_distance as f64),
            );
            if start_beyond & bit != 0 {
                if fraction >= entry {
                    entry = fraction;
                    normal = [0.0; 4];
                    normal[axis] = sign;
                }
            } else {
                let above_exit = fraction > exit;
                if !above_exit {
                    exit = fraction;
                }
            }
            if exit < entry {
                return false;
            }
        }
        if pass == 0 {
            faces = to_low | from_low;
            start_beyond = from_low;
            sign = minus_one;
        }
    }

    let key_index = e.mem.u32(output.addr() + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(output.addr() + OUT_HIT_FRACTION, entry);
    store_vec(e, output.addr() + OUT_NORMAL, normal);
    e.mem.set_u32(
        output
            .addr()
            .wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}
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
const HALF_EXTENTS: u32 = 0x20;
const MINUS_ONE: u32 = 0x0101_2054;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_NORMAL: u32 = 0x00;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const PROFILE_SLOT: u32 = 0x0126_835c;
const RAY_FROM: u32 = 0x00;
const RAY_TO: u32 = 0x10;
const SIGN_MASK: u32 = 0x010c_44d0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
type Vec4 = [f32; 4];

fn move_mask(a: Vec4, b: Vec4, test: impl Fn(f32, f32) -> bool) -> u32 {
    (0..4).fold(0, |mask, lane| {
        mask | (u32::from(test(a[lane], b[lane])) << lane)
    })
}

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00c9de40
pub fn hkp_box_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_BOX);
    let hit = cast_ray_against_box(e, this, input, output);
    profile_record(e, PROFILE_END);
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
