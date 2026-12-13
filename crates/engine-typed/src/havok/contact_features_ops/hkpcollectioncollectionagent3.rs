use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::fistp;
const FRAME_SIZE: u32 = 0x434;
const OFFSET_INPUT: u32 = 0xa0;
const SCRATCH: u32 = 0x240;
fn decode_compact_box(e: &mut Engine, src: u32, dst: u32) {
    let shift = u32::from(e.mem.u8(src + 0xf));
    let extra = |e: &Engine, byte_at: u32| u32::from(e.mem.u8(src + byte_at)).wrapping_shl(shift);
    for lane in 0..3u32 {
        let low = e.mem.u32(src + 4 * lane).wrapping_sub(extra(e, 0xc + lane));
        e.mem.set_u32(dst + 4 * lane, low);
        let high = e
            .mem
            .u32(src + 0x10 + 4 * lane)
            .wrapping_add(extra(e, 0x1c + lane));
        e.mem.set_u32(dst + 0x10 + 4 * lane, high);
    }
}
fn init_offset_input(e: &mut Engine, body: u32, offset_input: u32) {
    let mut root = body;
    loop {
        let parent = e.mem.u32(root + 0xc);
        if parent == 0 {
            break;
        }
        root = parent;
    }
    let motion = e.mem.u32(root + 8);
    typed_call!(
        FAMILY,
        0x00cb_ec90,
        crate::havok::link_ops::hkaabbutil::hk_aabb_util_init_offset_aabb_input(
            e,
            Ptr::new(motion),
            Ptr::new(offset_input)
        )
    );
}
fn sort_boxes(e: &mut Engine, out: u32, count: u32) -> u32 {
    if count as i32 > 1 {
        typed_call!(FAMILY,0x00d3_6360, crate::havok::scene_ops::hkpcollectioncollectionagent3::hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(e, Ptr::new(out), 0i32, count as i32 - 1i32, 0));
    }
    count
}
fn widen_box(e: &mut Engine, offset_input: u32, aabb: u32) {
    let motion = e.mem.u32(offset_input);
    let first = load_matrix(e, offset_input + 0x120);
    let inverse = load_matrix(e, offset_input + 0x160);
    let min = load_vec(e, aabb);
    let max = load_vec(e, aabb + 0x10);
    let half = [e.mem.f32(HALF); 4];
    let ones = load_vec(e, ONES);
    let extent = zip_with(zip_with(max, min, |a, b| a - b), half, |a, b| a * b);
    let upper_part = zip_with(zip_with(ones, half, |a, b| a - b), max, |a, b| a * b);
    let lower_part = zip_with(half, min, |a, b| a * b);
    let centre = zip_with(upper_part, lower_part, |a, b| a + b);
    let inverse_centre = transform_point(&inverse, centre);
    let first_centre = transform_point(&first, inverse_centre);
    let mut upper = zip_with(centre, first_centre, maxps);
    let mut lower = zip_with(centre, first_centre, minps);
    let steps = e.mem.u32(offset_input + 0x110) as i32;
    if steps > 0 {
        let origin = load_vec(e, motion + 0x80);
        let delta = zip_with(inverse_centre, origin, |a, b| a - b);
        for step in 0..steps as u32 {
            let rows = load_matrix(e, offset_input + 0x10 + 0x40 * step);
            let scaled = zip_with([rows[3][3]; 4], delta, |a, b| a * b);
            let point = zip_with(scaled, origin, |a, b| a + b);
            let moved = transform_point(&rows, point);
            upper = zip_with(upper, moved, maxps);
            lower = zip_with(lower, moved, minps);
        }
    }
    let squares = zip_with(extent, extent, |a, b| a * b);
    let sum_xy = squares[1] + squares[0];
    let length = (squares[2] + sum_xy).sqrt();
    let angle = e.mem.f32(motion + 0x9c);
    let reach = zip_with([angle * length; 4], extent, |a, b| a + b);
    let radius = zip_with([length; 4], reach, minps);
    store_vec(e, aabb, zip_with(lower, radius, |a, b| a - b));
    store_vec(e, aabb + 0x10, zip_with(upper, radius, |a, b| a + b));
}
fn write_int_box(e: &mut Engine, input: u32, aabb: u32, dst: u32, key: u32) {
    let scale = load_vec(e, input + 0x40);
    let upper = load_vec(e, BOX_UPPER);
    let zeros = load_vec(e, ZEROS);
    let min = load_vec(e, aabb);
    let max = load_vec(e, aabb + 0x10);
    let offset_min = load_vec(e, input + 0x20);
    let offset_max = load_vec(e, input + 0x30);
    let low = int_lanes(zip_with(offset_min, min, |a, b| a + b), scale, upper, zeros);
    let high = int_lanes(zip_with(max, offset_max, |a, b| a + b), scale, upper, zeros);
    for lane in 0..3 {
        e.mem.set_u32(dst + 4 * lane, low[lane as usize]);
    }
    for lane in 0..4 {
        e.mem.set_u32(dst + 0x10 + 4 * lane, high[lane as usize]);
    }
    e.mem.set_u32(dst + 0xc, key);
}
const BOX_UPPER: u32 = 0x011b_6d70;
const HALF: u32 = 0x0101_6248;
const ONES: u32 = 0x010e_c7f0;
const ZEROS: u32 = 0x0126_7e30;
fn int_lanes(sum: Vec4, scale: Vec4, upper: Vec4, zeros: Vec4) -> [u32; 4] {
    let scaled = zip_with(sum, scale, |a, b| a * b);
    let capped = zip_with(scaled, upper, minps);
    zip_with(capped, zeros, maxps)
        .map(|lane| u32::from_ne_bytes(fistp(f64::from(lane)).to_ne_bytes()))
}
fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}
fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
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
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00d351c0
pub fn hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(
    e: &mut Engine,
    body: Ptr,
    flag: u32,
    iter: Ptr,
    input: Ptr,
    out: Ptr,
) -> u32 {
    let body_at = body.addr();
    let sweep_source = e.mem.u32(input.addr() + 0x60);
    let sweeps = e.mem.u32(sweep_source + 0x10) != 0;
    let out_at = out.addr();
    if e.mem.u32(body_at + 0xc) == 0 {
        let cache = e.mem.u32(body_at + 0x44);
        let block = body_at + 0x20;
        if cache != 0 && e.mem.u32(block) <= e.mem.u32(block + 0x10) {
            let boxes = i32::from(e.mem.u16(block + 0x20));
            if boxes == 0 {
                return 0;
            }
            let keys = e.mem.u32(block + 0x28);
            let mut index = 0;
            let mut count = 0;
            while index < boxes {
                let src = cache + 0x20 * index as u32;
                let dst = out_at + 0x20 * index as u32;
                if sweeps {
                    decode_compact_box(e, src, dst);
                } else {
                    typed_call!(FAMILY,0x00cf_8690, crate::havok::group_ops::support_91_compares_the_second_words_when_the_first_words_match::copies_and_float_helpers(e, Ptr::new(dst), Ptr::new(src)));
                }
                let key = e.mem.u32(keys + 4 * index as u32);
                e.mem.set_u32(dst + 0xc, key);
                count += 1;
                index += 1;
            }
            return if sweeps {
                sort_boxes(e, out_at, count)
            } else {
                count
            };
        }
        if e.mem.u32(block) <= e.mem.u32(block + 0x10) && flag != 0 {
            if sweeps {
                decode_compact_box(e, block, out_at);
            } else {
                typed_call!(FAMILY,0x00cf_8690, crate::havok::group_ops::support_91_compares_the_second_words_when_the_first_words_match::copies_and_float_helpers(e, Ptr::new(out_at), Ptr::new(block)));
            }
            e.mem.set_u32(out_at + 0xc, 0);
            return 1;
        }
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let aabb = frame + 0x40;
        if sweeps {
            init_offset_input(e, body_at, frame + OFFSET_INPUT);
        }
        let mut count = 0u32;
        let mut key = e.vcall(iter.addr(), 8, &args![]).u32();
        while key != 0xffff_ffff {
            let shape = e
                .vcall(iter.addr(), 0x14, &args![key, frame + SCRATCH])
                .u32();
            let tolerance = crate::havok::quiet_bits(e.mem.u32(input.addr() + 8));
            let transform = e.mem.u32(body_at + 8);
            e.vcall(shape, 0x1c, &args![transform, tolerance, aabb]);
            if sweeps {
                widen_box(e, frame + OFFSET_INPUT, aabb);
            }
            write_int_box(e, input.addr(), aabb, out_at + 0x20 * count, key);
            count += 1;
            key = e.vcall(iter.addr(), 0xc, &args![key]).u32();
        }
        sort_boxes(e, out_at, count)
    })
}
