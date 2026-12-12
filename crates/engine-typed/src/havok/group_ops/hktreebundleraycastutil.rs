use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn lane_sum(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem.u32(
                addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            ),
        )
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
type Lanes = [f32; 4];
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * lane));
        e.mem.set_u32(to.wrapping_add(4 * lane), word);
    }
}
fn word_at(base: u32, index: u32) -> u32 {
    base.wrapping_add(index.wrapping_mul(4))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn power_of_length(e: &mut Engine, length_bits: u32) -> f32 {
    let exponent: f64 = e.global(POW_EXPONENT);
    let result = e.call(POW, &args![x87_load32(length_bits), exponent]).f64();
    f32::from_bits(store_float(x87_load32(store_float(result))))
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = router(e);
    e.mem.u32(router + 0x10)
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_u32(
            addr.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            value.to_bits(),
        );
    }
}
const POW: u32 = 0x00ec_9b00;
const POW_EXPONENT: u32 = 0x0101_1590;
fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
const INDEXED_FRAME_BELOW: u32 = 0xd0;
const INDEXED_SCRATCH: ScratchLayout = [0x60, 0x70, 0xa0, 0x50, 0x80, 0x90];
fn absolute_cosine(e: &mut Engine, argument: f32) -> f32 {
    let cosine = e.call(CI_COS, &args![x87_load32(argument.to_bits())]).f64();
    let kept = x87_load32(store_float(cosine));
    f32::from_bits(store_float(kept.abs()))
}
fn finish_bundles(
    e: &mut Engine,
    build: &BundleBuild,
    count: i32,
    starts: Ptr,
    ends: Ptr,
    outputs: [u32; 5],
) {
    let capacity_word = (count as u32) | DONT_DEALLOCATE;
    e.with_stack(0x10, |e, array| {
        e.mem.set_u32(array.addr(), build.buffer);
        e.mem.set_u32(array.addr() + 4, build.made as u32);
        e.mem.set_u32(array.addr() + 8, capacity_word);
        e.mem.set_u32(array.addr() + 0xc, build.buffer);
        typed_call!(FAMILY,0x00e2_9a10, crate::havok::group_ops::hktreebundleraycastutil::the_bundle_writer_makes_single_and_group_records(e, array, starts, ends, Ptr::<()>::new(outputs[0]), Ptr::<()>::new(outputs[1]), Ptr::<()>::new(outputs[2]), Ptr::<()>::new(outputs[3]), Ptr::<()>::new(outputs[4])));
    });
    let router_now = router(e);
    e.mem.set_u32(router_now, build.buffer);
    let allocator = router_allocator(e);
    if (capacity_word as i32) >= 0 {
        let size = (capacity_word & CAPACITY_MASK).wrapping_mul(BUNDLE_SIZE);
        buf_free(e, allocator, build.buffer, size);
    }
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn place_ray(
    e: &mut Engine,
    frame: u32,
    layout: &ScratchLayout,
    build: &mut BundleBuild,
    starts: u32,
    ends: u32,
    ray: (Lanes, Lanes),
    ray_index: u32,
    abs_cos: f32,
    threshold: f32,
) {
    let (start_a, end_a) = ray;
    let (direction_a, _, length) = ray_direction(start_a, end_a);
    let [start_at_a, end_at_a, direction_at_a, start_at_b, end_at_b, direction_at_b] =
        layout.map(|offset| frame + offset);
    store(e, start_at_a, start_a);
    store(e, end_at_a, end_a);
    store(e, direction_at_a, direction_a);
    let power = power_of_length(e, length.to_bits());
    let mut bundle = build.buffer;
    let mut index = 0;
    while index < build.made {
        if e.mem.i32(bundle + 0x10) < 4 {
            let limit = power * threshold;
            let mut position = 0u32;
            while position < 1 {
                let other = e.mem.u32(word_at(bundle, position));
                let offset = other << 4;
                let start_b = load(e, starts.wrapping_add(offset));
                let end_b = load(e, ends.wrapping_add(offset));
                let (direction_b, _, _) = ray_direction(start_b, end_b);
                store(e, start_at_b, start_b);
                store(e, end_at_b, end_b);
                store(e, direction_at_b, direction_b);
                let alike = typed_call!(FAMILY,0x00e2_9920, crate::havok::group_ops::hktreebundleraycastutil::the_ray_likeness_test_checks_the_dot_and_both_distances(e, Ptr::new(start_at_a), Ptr::new(end_at_a), Ptr::new(direction_at_a), Ptr::new(start_at_b), Ptr::new(end_at_b), Ptr::new(direction_at_b), x87_quiet(abs_cos), x87_quiet(limit)));
                if alike {
                    let held = e.mem.u32(bundle + 0x10);
                    e.mem.set_u32(word_at(bundle, held), ray_index);
                    e.mem.set_u32(bundle + 0x10, held.wrapping_add(1));
                    return;
                }
                position += 1;
            }
        }
        index += 1;
        bundle = bundle.wrapping_add(BUNDLE_SIZE);
    }

    let fresh = build
        .buffer
        .wrapping_add((build.made as u32).wrapping_mul(BUNDLE_SIZE));
    if fresh != 0 {
        e.mem.set_u32(fresh, ray_index);
        e.mem.set_u32(fresh + 4, 0);
        e.mem.set_u32(fresh + 8, 0);
        e.mem.set_u32(fresh + 0xc, 0);
        e.mem.set_u32(fresh + 0x10, 1);
    }
    build.made += 1;
}
fn take_bundle_buffer(e: &mut Engine, count: i32) -> BundleBuild {
    let router = router(e);
    let buffer = e.mem.u32(router);
    let size = (count as u32).wrapping_mul(BUNDLE_SIZE).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(buffer));
    BundleBuild { buffer, made: 0 }
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const BUNDLE_SIZE: u32 = 0x14;
struct BundleBuild {
    buffer: u32,

    made: i32,
}
const CI_COS: u32 = 0x00ec_9f70;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
type ScratchLayout = [u32; 6];
fn buf_free(e: &mut Engine, allocator: u32, block: u32, size: u32) {
    e.vcall(allocator, 0x10, &args![block, size]);
}
fn ray_direction(start: Lanes, end: Lanes) -> (Lanes, f32, f32) {
    let gap = sub(end, start);
    let sum = lane_sum(mul(gap, gap));
    let factor = rsqrt_estimate(sum);
    (mul(gap, [factor; 4]), factor, sum * factor)
}
const OCTANT_FRAME_BELOW: u32 = 0xe0;
const OCTANT_SCRATCH: ScratchLayout = [0x80, 0x50, 0xa0, 0x70, 0x60, 0xb0];
const AUTO_BUNDLE_FRAME_BELOW: u32 = 0xf0;
const COUNTS_AT: u32 = 0xd0;
const JOB_AT: u32 = 0x60;
struct JobWords {
    first: u32,
    second: u32,
    count: u32,
    near: f32,
    far: f32,
    ninth: u32,
    first_output: u32,
    second_output: u32,
}
const LABEL_ADD_JOBS: u32 = 0x010e_b16c;
const LABEL_AUTO_BUNDLE_JOBS: u32 = 0x010e_b13c;
const LABEL_AUTO_JOB: u32 = 0x010e_b178;
const LABEL_BEFORE_WAIT: u32 = 0x0107_6f38;
const LABEL_CPU_SPLIT: u32 = 0x010e_b150;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_WAIT_THREADS: u32 = 0x010e_b15c;
fn add_job(e: &mut Engine, queue: u32, job: u32) {
    typed_call!(
        FAMILY,
        0x00d0_4b90,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(
            e,
            Ptr::new(queue),
            Ptr::new(job),
            1u32
        )
    );
}
fn buf_alloc(e: &mut Engine, allocator: u32, size: &mut u32) -> u32 {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), *size);
        let block = e.vcall(allocator, 0xc, &args![cell]).u32();
        *size = e.mem.u32(cell.addr());
        block
    })
}
fn capacity_of(size: u32, divisor: i32) -> u32 {
    let capacity = (size as i32) / divisor;
    if capacity == 0 {
        DONT_DEALLOCATE
    } else {
        capacity as u32
    }
}
fn fill_job(e: &mut Engine, job: u32, words: &JobWords, params: u32) {
    e.mem.set_u8(job, 7);
    e.mem.set_u8(job + 1, 3);
    e.mem.set_u8(job + 2, 1);
    e.mem.set_u16(job + 4, 0x70);
    e.mem.set_u16(job + 6, 0xffff);
    for offset in [0x10, 0x14, 0x18] {
        e.mem.set_u32(job + offset, 0);
    }
    e.mem.set_u32(job + 0x2c, words.first);
    e.mem.set_u32(job + 0x30, words.second);
    e.mem.set_u32(job + 0x34, words.count);

    e.mem.set_f32(job + 0x38, x87_quiet(words.near));
    e.mem.set_f32(job + 0x3c, x87_quiet(words.far));
    e.mem.set_u32(job + 0x40, words.ninth);
    e.mem.set_u32(job + 0x44, words.first_output);
    e.mem.set_u32(job + 0x4c, words.second_output);
    for (offset, field) in [
        (0x54u32, 0x1cu32),
        (0x58, 0x14),
        (0x5c, 0x10),
        (0x60, 0x34),
        (0x64, 0x38),
        (0x68, 0x3c),
        (0x6c, 0x40),
    ] {
        let value = e.mem.u32(params + field);
        e.mem.set_u32(job + offset, value);
    }
}
fn profile_record(e: &mut Engine, label: u32, size: u32, second_label: Option<u32>) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        if let Some(second) = second_label {
            e.mem.set_u32(cursor + 0xc, second);
        }
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + size);
    }
}
fn release_buffer(e: &mut Engine, allocator: u32, block: u32, capacity: u32, entry_size: u32) {
    if (capacity as i32) >= 0 {
        buf_free(
            e,
            allocator,
            block,
            (capacity & CAPACITY_MASK).wrapping_mul(entry_size),
        );
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00e29920
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_ray_likeness_test_checks_the_dot_and_both_distances(
    e: &mut Engine,
    start_a: Ptr,
    end_a: Ptr,
    direction_a: Ptr,
    start_b: Ptr,
    end_b: Ptr,
    direction_b: Ptr,
    cos_limit: f32,
    max_distance: f32,
) -> bool {
    let product = mul(load(e, direction_a.addr()), load(e, direction_b.addr()));
    let dot = lane_sum(product);
    if cos_limit > dot {
        return false;
    }
    let start_gap = sub(load(e, start_b.addr()), load(e, start_a.addr()));
    let start_distance = lane_sum(mul(start_gap, start_gap));
    if max_distance < start_distance {
        return false;
    }
    let end_gap = sub(load(e, end_b.addr()), load(e, end_a.addr()));
    let end_distance = lane_sum(mul(end_gap, end_gap));
    // `TEST AH,5` / `JNP`: an unordered compare (a NaN) does not fail the test either.
    if max_distance < end_distance {
        return false;
    }
    true
}

// Typed from 00e29a10
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_bundle_writer_makes_single_and_group_records(
    e: &mut Engine,
    bundles: Ptr,
    starts: Ptr,
    ends: Ptr,
    records: Ptr,
    singles: Ptr,
    single_count: Ptr,
    groups: Ptr,
    group_count: Ptr,
) {
    let data = e.mem.u32(bundles.addr());
    let total = e.mem.i32(bundles.addr() + 4);
    if total <= 0 {
        e.mem.set_u32(single_count.addr(), 0);
        e.mem.set_u32(group_count.addr(), 0);
        return;
    }
    let mut singles_written = 0u32;
    let mut groups_written = 0u32;
    let mut single_slot = singles.addr().wrapping_add(0x24);
    let mut group_slot = groups.addr().wrapping_add(0x24);
    let mut bundle = data;
    for _ in 0..total {
        let ray_count = e.mem.i32(bundle + 0x10);
        if ray_count == 1 {
            let ray = e.mem.u32(bundle);
            let offset = ray << 4;
            copy_vec(
                e,
                starts.addr().wrapping_add(offset),
                single_slot.wrapping_sub(0x24),
            );
            copy_vec(
                e,
                ends.addr().wrapping_add(offset),
                single_slot.wrapping_sub(0x14),
            );
            let record = ray
                .wrapping_mul(3)
                .wrapping_shl(5)
                .wrapping_add(records.addr());
            e.mem.set_u32(single_slot, 0);
            e.mem.set_u8(single_slot.wrapping_sub(4), 0);
            e.mem.set_u32(single_slot.wrapping_add(0xc), record);
            e.mem.set_u32(single_slot.wrapping_add(0x10), 1);
            e.mem.set_u32(single_slot.wrapping_add(0x14), 0);
            e.mem.set_u8(single_slot.wrapping_add(0x19), 0);
            single_slot = single_slot.wrapping_add(0x40);
            singles_written += 1;
        } else {
            for position in 0..ray_count {
                let ray = e.mem.u32(word_at(bundle, position as u32));
                let offset = ray << 4;
                let slot = group_slot.wrapping_add(0x30u32.wrapping_mul(position as u32));
                copy_vec(
                    e,
                    starts.addr().wrapping_add(offset),
                    slot.wrapping_sub(0x24),
                );
                copy_vec(e, ends.addr().wrapping_add(offset), slot.wrapping_sub(0x14));
                let record = ray
                    .wrapping_mul(3)
                    .wrapping_shl(5)
                    .wrapping_add(records.addr());
                e.mem.set_u32(slot, 0);
                e.mem.set_u8(slot.wrapping_sub(4), 0);
                let pointers = group_slot.wrapping_add(0xa4);
                e.mem.set_u32(word_at(pointers, position as u32), record);
                e.mem
                    .set_u32(word_at(group_slot.wrapping_add(0xbc), position as u32), 0);
            }
            e.mem
                .set_u32(group_slot.wrapping_add(0x9c), ray_count as u32);
            e.mem.set_u8(group_slot.wrapping_add(0xa0), 0);
            group_slot = group_slot.wrapping_add(0x100);
            groups_written += 1;
        }
        bundle = bundle.wrapping_add(0x14);
    }
    e.mem.set_u32(single_count.addr(), singles_written);
    e.mem.set_u32(group_count.addr(), groups_written);
}

// Typed from 00e29b80
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_tree_bundle_ray_cast_util_split_to_octant(
    e: &mut Engine,
    starts: Ptr,
    ends: Ptr,
    count: i32,
    directions: Ptr,
    lengths: Ptr,
    octants: Ptr,
    counts: Ptr,
) {
    if count > 0 {
        for ray in 0..count as u32 {
            let offset = ray.wrapping_mul(16);
            let start = load(e, starts.addr().wrapping_add(offset));
            let end = load(e, ends.addr().wrapping_add(offset));
            let gap = sub(end, start);
            let squares = mul(gap, gap);
            let sum = lane_sum(squares);
            let factor = rsqrt_estimate(sum);
            let length = sum * factor;
            let direction = mul(gap, [factor; 4]);
            store(e, directions.addr().wrapping_add(offset), direction);
            let first = [length, squares[2], squares[2], squares[2]];
            let length_slot = lengths.addr().wrapping_add(offset);
            store(e, length_slot, first);
            let power = power_of_length(e, length.to_bits());
            store(e, length_slot, [power, 0.0, 0.0, 0.0]);
        }
    }
    for octant in 0..8u32 {
        e.mem.set_u32(word_at(counts.addr(), octant), 0);
        let allocator = router_allocator(e);
        let array = octants.addr().wrapping_add(12 * octant);
        let capacity = i32::from_ne_bytes((e.mem.u32(array + 8) & CAPACITY_MASK).to_ne_bytes());
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    4u32 as i32
                )
            );
        }
    }
    for ray in 0..count.max(0) as u32 {
        let direction = load(e, directions.addr().wrapping_add(ray.wrapping_mul(16)));
        let octant = u32::from(direction[0] < 0.0)
            + (u32::from(direction[1] < 0.0) << 1)
            + (u32::from(direction[2] < 0.0) << 2);
        let counter = word_at(counts.addr(), octant);
        let counted = e.mem.u32(counter);
        e.mem.set_u32(counter, counted.wrapping_add(1));
        let array = octants.addr().wrapping_add(12 * octant);
        let entries = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        e.mem.set_u32(word_at(entries, size), ray);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
}

// Typed from 00e29cd0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_indexed_builder_bundles_alike_rays(
    e: &mut Engine,
    indices: Ptr,
    count: i32,
    starts: Ptr,
    ends: Ptr,
    _unused_5: u32,
    cos_argument: f32,
    threshold: f32,
    record_base: u32,
    single_out: u32,
    single_count: u32,
    group_out: u32,
    group_count: u32,
) {
    let abs_cos = absolute_cosine(e, cos_argument);
    let mut build = take_bundle_buffer(e, count);
    with_aligned_frame(e, INDEXED_FRAME_BELOW, |e, frame| {
        for position in 0..count.max(0) as u32 {
            let ray = e.mem.u32(word_at(indices.addr(), position));
            let offset = ray << 4;
            let start = load(e, starts.addr().wrapping_add(offset));
            let end = load(e, ends.addr().wrapping_add(offset));
            place_ray(
                e,
                frame,
                &INDEXED_SCRATCH,
                &mut build,
                starts.addr(),
                ends.addr(),
                (start, end),
                ray,
                abs_cos,
                threshold,
            );
        }
    });
    finish_bundles(
        e,
        &build,
        count,
        starts,
        ends,
        [
            record_base,
            single_out,
            single_count,
            group_out,
            group_count,
        ],
    );
}

// Typed from 00e2a010
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_octant_builder_takes_only_the_rays_of_its_octant(
    e: &mut Engine,
    octant: i32,
    starts: Ptr,
    ends: Ptr,
    count: i32,
    cos_argument: f32,
    threshold: f32,
    record_base: u32,
    single_out: u32,
    single_count: u32,
    group_out: u32,
    group_count: u32,
) {
    let abs_cos = absolute_cosine(e, cos_argument);
    let mut build = take_bundle_buffer(e, count);
    with_aligned_frame(e, OCTANT_FRAME_BELOW, |e, frame| {
        for ray in 0..count.max(0) as u32 {
            let offset = ray << 4;
            let start = load(e, starts.addr().wrapping_add(offset));
            let end = load(e, ends.addr().wrapping_add(offset));
            let gap = sub(end, start);
            let sign_bits = u32::from(gap[0] < 0.0)
                + (u32::from(gap[1] < 0.0) << 1)
                + (u32::from(gap[2] < 0.0) << 2);
            if i32::from_ne_bytes(sign_bits.to_ne_bytes()) != octant {
                continue;
            }
            place_ray(
                e,
                frame,
                &OCTANT_SCRATCH,
                &mut build,
                starts.addr(),
                ends.addr(),
                (start, end),
                ray,
                abs_cos,
                threshold,
            );
        }
    });
    finish_bundles(
        e,
        &build,
        count,
        starts,
        ends,
        [
            record_base,
            single_out,
            single_count,
            group_out,
            group_count,
        ],
    );
}

// Typed from 00e2a390
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs(
    e: &mut Engine,
    first: u32,
    second: u32,
    count: u32,
    near: f32,
    far: f32,
    params: Ptr,
    queue: u32,
    runner: Ptr,
    ninth: u32,
    auto_jobs: bool,
) {
    let params = params.addr();
    with_aligned_frame(e, AUTO_BUNDLE_FRAME_BELOW, |e, frame| {
        let job = frame + JOB_AT;
        if auto_jobs {
            profile_record(e, LABEL_AUTO_JOB, 0x10, Some(LABEL_ADD_JOBS));
            let mut first_output = e.mem.u32(params + 0x24);
            let mut second_output = e.mem.u32(params + 0x2c);
            for index in 0..8u32 {
                let words = JobWords {
                    first,
                    second,
                    count,
                    near,
                    far,
                    ninth,
                    first_output,
                    second_output,
                };
                fill_job(e, job, &words, params);
                e.mem.set_u32(job + 0x20, 0);
                e.mem.set_u32(job + 0x24, index);
                e.mem.set_u32(job + 0x28, 0);
                add_job(e, queue, job);
                first_output = first_output.wrapping_add(count << 6);
                second_output = second_output.wrapping_add(count << 8);
            }
            e.vcall(runner.addr(), 0xc, &args![queue, 0xbu32]);
            profile_record(e, LABEL_WAIT_THREADS, 0xc, None);
            e.vcall(runner.addr(), 0x10, &args![]);
            profile_record(e, LABEL_BEFORE_WAIT, 0xc, None);
            let semaphore = e.mem.u32(params + 0x10);
            typed_call!(
                FAMILY,
                0x00d0_4380,
                crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(
                    e,
                    Ptr::new(semaphore)
                )
            );
            return;
        }
        profile_record(e, LABEL_CPU_SPLIT, 0xc, None);

        // The directions buffer.
        let allocator = router_allocator(e);
        let mut directions = 0u32;
        let mut directions_capacity = DONT_DEALLOCATE;
        if count != 0 {
            let mut size = count << 4;
            directions = buf_alloc(e, allocator, &mut size);
            directions_capacity = capacity_of(size, 16);
        }
        // The lengths buffer.
        let allocator = router_allocator(e);
        let mut lengths = 0u32;
        let mut lengths_capacity = DONT_DEALLOCATE;
        if count != 0 {
            let mut size = count << 4;
            lengths = buf_alloc(e, allocator, &mut size);
            lengths_capacity = capacity_of(size, 16);
        }
        // The array of eight hkArray<int>.
        let allocator = router_allocator(e);
        let mut size = 0x60u32;
        let octants = buf_alloc(e, allocator, &mut size);
        let octant_arrays = (size as i32) / 12;
        let octants_capacity = capacity_of(size, 12);
        let mut array = octants;
        for _ in 0..octant_arrays.max(0) {
            if array != 0 {
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array + 4, 0);
                e.mem.set_u32(array + 8, DONT_DEALLOCATE);
            }
            array = array.wrapping_add(12);
        }
        let counts = frame + COUNTS_AT;
        typed_call!(FAMILY,0x00e2_9b80, crate::havok::group_ops::hktreebundleraycastutil::hk_tree_bundle_ray_cast_util_split_to_octant(e, Ptr::new(first), Ptr::new(second), count as i32, Ptr::new(directions), Ptr::new(lengths), Ptr::new(octants), Ptr::new(counts)));
        // Two scratch buffers of eight words the exe never reads.
        let allocator = router_allocator(e);
        let mut size = 0x20u32;
        let scratch_a = buf_alloc(e, allocator, &mut size);
        let scratch_a_capacity = capacity_of(size, 4);
        let allocator = router_allocator(e);
        let mut size = 0x20u32;
        let scratch_b = buf_alloc(e, allocator, &mut size);
        let scratch_b_capacity = capacity_of(size, 4);

        let mut first_output = e.mem.u32(params + 0x24);
        let mut second_output = e.mem.u32(params + 0x2c);
        let mut array = octants.wrapping_add(4);
        for _ in 0..8 {
            let entries = e.mem.u32(array);
            if entries != 0 {
                let data = e.mem.u32(array.wrapping_sub(4));
                let words = JobWords {
                    first,
                    second,
                    count,
                    near,
                    far,
                    ninth,
                    first_output,
                    second_output,
                };
                fill_job(e, job, &words, params);
                e.mem.set_u32(job + 0x20, data);
                e.mem.set_u32(job + 0x28, entries);
                add_job(e, queue, job);
                first_output = first_output.wrapping_add(count << 6);
                second_output = second_output.wrapping_add(count << 8);
            }
            array = array.wrapping_add(12);
        }
        profile_record(e, LABEL_END, 0xc, None);
        profile_record(e, LABEL_AUTO_BUNDLE_JOBS, 0xc, None);
        e.vcall(runner.addr(), 0xc, &args![queue, 0xbu32]);
        e.vcall(runner.addr(), 0x10, &args![]);
        let semaphore = e.mem.u32(params + 0x10);
        typed_call!(
            FAMILY,
            0x00d0_4380,
            crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_acquire(
                e,
                Ptr::new(semaphore)
            )
        );
        profile_record(e, LABEL_END, 0xc, None);

        let allocator = router_allocator(e);
        release_buffer(e, allocator, scratch_b, scratch_b_capacity, 4);
        let allocator = router_allocator(e);
        release_buffer(e, allocator, scratch_a, scratch_a_capacity, 4);
        let allocator = router_allocator(e);
        let mut array = octants.wrapping_add(8);
        for _ in 0..octant_arrays.max(0) {
            let allocator_now = router_allocator(e);
            let capacity = e.mem.u32(array);
            e.mem.set_u32(array.wrapping_sub(4), 0);
            let data = e.mem.u32(array.wrapping_sub(8));
            release_buffer(e, allocator_now, data, capacity, 4);
            e.mem.set_u32(array.wrapping_sub(8), 0);
            e.mem.set_u32(array, DONT_DEALLOCATE);
            array = array.wrapping_add(12);
        }
        release_buffer(e, allocator, octants, octants_capacity, 12);
        let allocator = router_allocator(e);
        release_buffer(e, allocator, lengths, lengths_capacity, 16);
        let allocator = router_allocator(e);
        release_buffer(e, allocator, directions, directions_capacity, 16);
    });
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
