use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ASSERT_FILE: u32 = 0x010d_7f50;
const ASSERT_ID: u32 = 0x3f50_8c6a;
const ASSERT_LINE: u32 = 0x10f;
const ASSERT_MESSAGE: u32 = 0x010d_7f80;
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
const ERROR_HANDLER: u32 = 0x0126_8360;
const FRAME_A: u32 = 0x040;
const FRAME_B: u32 = 0x050;
const FRAME_BOX: u32 = 0x0e0;
const FRAME_C: u32 = 0x060;
const FRAME_DIRECTION: u32 = 0x080;
const FRAME_INNER_SHAPE: u32 = 0x600;
const FRAME_KEYS: u32 = 0x150;
const FRAME_KEY_STORAGE: u32 = 0x160;
const FRAME_NORMAL: u32 = 0x000;
const FRAME_OTHER_NORMAL: u32 = 0x090;
const FRAME_OUTER_SHAPE: u32 = 0x400;
const FRAME_OUT_A: u32 = 0x0b0;
const FRAME_OUT_B: u32 = 0x0b4;
const FRAME_PLANES: u32 = 0x100;
const FRAME_RECORDS: u32 = 0x370;
const FRAME_RESULT: u32 = 0x0c0;
const FRAME_ROTATED_NORMAL: u32 = 0x070;
const FRAME_SIDE: u32 = 0x0a0;
const FRAME_SIZE: u32 = 0x880;
const FRAME_TRANSFORM: u32 = 0x800;
type Lanes = [f32; 4];
const PI: u32 = 0x0102_b3c8;
const PRISM_MARGIN: u32 = 0x0101_81bc;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}
fn cross(a: Lanes, b: Lanes) -> Lanes {
    sub(
        mul(rotate_down(a), rotate_up(b)),
        mul(rotate_up(a), rotate_down(b)),
    )
}
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn maximum(dst: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn minimum(dst: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn normalizing_scale(e: &Engine, squared: f32) -> f32 {
    let r = rsqrt_estimate(squared);
    let zero = e.global::<f32>(ZERO);
    let three = e.global::<f32>(THREE);
    let half = e.global::<f32>(HALF);
    let value = (half * r) * (three - (squared * r) * r);
    if squared == zero {
        0.0
    } else {
        value
    }
}
fn splat(value: f32) -> Lanes {
    [value; 4]
}
fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}
fn sum3(v: Lanes) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn rotate_down(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn rotate_up(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
const SPAN_LIMIT: u32 = 0x0102_90b8;
// Typed from 00dddcd0
pub fn hkp_mesh_welding_utility_compute_welding_info_multi_shape(
    e: &mut Engine,
    transform: Ptr,
    collection: Ptr,
    mode: u32,
    instances: Ptr,
    flag: u32,
) {
    let s = collection.addr();
    if !matches!(e.mem.u8(s + 0x15), 1 | 2 | 4 | 5 | 6) {
        e.with_stack(0x240, |e, scratch| {
            let object = scratch.addr();
            let buffer = scratch.addr() + 0x40;
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(object), buffer, 0x200u32));
            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(object), Ptr::new(ASSERT_MESSAGE)));
            let handler = e.global::<u32>(ERROR_HANDLER);
            e.vcall(
                handler,
                0xc,
                &args![1u32, ASSERT_ID, buffer, ASSERT_FILE, ASSERT_LINE],
            );
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(object)));
        });
        return;
    }
    e.vcall(s, 0x2c, &args![mode]);
    if mode as i32 == 6 {
        return;
    }
    let container = s + 0x10;
    e.mem.set_u8(s + 0x14, 1);
    let mut key = e.vcall(container, 8, &args![]).u32();
    if key == 0xffff_ffff {
        return;
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        let f = frame.addr();
        loop {
            let triangle = e
                .vcall(container, 0x14, &args![key, f + FRAME_OUTER_SHAPE])
                .u32();
            if e.mem.u32(triangle + 0xc) == 3 {
                let mut welding = 0u32;
                typed_call!(FAMILY,0x00dd_d620, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(e, triangle + 0x20, triangle + 0x30, triangle + 0x40, f + FRAME_NORMAL));
                let normal = load(e, f + FRAME_NORMAL);
                for edge in 0..3u32 {
                    let records_default = if flag.to_le_bytes()[0] == 0 {
                        crate::havok::quiet(e.global::<f32>(PI))
                    } else {
                        0.0
                    };
                    e.mem.set_u32(f + FRAME_RECORDS + 4, 0);
                    e.mem.set_u32(f + FRAME_RECORDS + 8, 0);
                    e.mem.set_u32(f + FRAME_RECORDS + 0xc, 0x8000_0000);
                    e.mem.set_f32(f + FRAME_RECORDS, records_default);
                    let vertex = |e: &Engine, index: u32| load(e, triangle + 0x20 + 0x10 * index);
                    let a = vertex(e, edge);
                    let b = vertex(e, (edge + 1) % 3);
                    let c = vertex(e, (edge + 2) % 3);
                    let mut instance_count = e.mem.u32(instances.addr() + 4) as i32;
                    let mut instance = 0u32;
                    while (instance as i32) < instance_count {
                        let entry = e.mem.u32(instances.addr()) + 0x50 * instance;
                        let shape = e.mem.u32(entry + 0x40);
                        typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(f + FRAME_TRANSFORM), Ptr::new(entry), transform));
                        let columns =
                            [0x00, 0x10, 0x20, 0x30].map(|at| load(e, f + FRAME_TRANSFORM + at));
                        let [column0, column1, column2, translation] = columns;
                        let rotated = |p: Lanes| {
                            add_lanes(
                                add_lanes(mul(column0, splat(p[0])), mul(column1, splat(p[1]))),
                                mul(column2, splat(p[2])),
                            )
                        };
                        let moved = |p: Lanes| {
                            add_lanes(
                                add_lanes(mul(column0, splat(p[0])), mul(column1, splat(p[1]))),
                                add_lanes(mul(column2, splat(p[2])), translation),
                            )
                        };
                        let rotated_normal = rotated(normal);
                        let moved_a = moved(a);
                        let moved_b = moved(b);
                        let moved_c = moved(c);
                        let along = sub(moved_b, moved_a);
                        let scale = normalizing_scale(e, sum3(mul(along, along)));
                        let direction = mul(splat(scale), along);
                        store(e, f + FRAME_ROTATED_NORMAL, rotated_normal);
                        store(e, f + FRAME_A, moved_a);
                        store(e, f + FRAME_B, moved_b);
                        store(e, f + FRAME_C, moved_c);
                        store(e, f + FRAME_DIRECTION, direction);
                        e.mem.set_u32(f + FRAME_KEYS, f + FRAME_KEY_STORAGE);
                        e.mem.set_u32(f + FRAME_KEYS + 4, 0);
                        e.mem.set_u32(f + FRAME_KEYS + 8, 0x8000_0080);
                        let minimum_start = splat(e.global::<f32>(BOX_MINIMUM_START));
                        let maximum_start = splat(e.global::<f32>(BOX_MAXIMUM_START));
                        let box_minimum = minimum(minimum(minimum_start, moved_a), moved_b);
                        let box_maximum = maximum(maximum(maximum_start, moved_a), moved_b);
                        store(e, f + FRAME_BOX, box_minimum);
                        store(e, f + FRAME_BOX + 0x10, box_maximum);
                        e.vcall(shape, 0x30, &args![f + FRAME_BOX, f + FRAME_KEYS]);
                        let mut index = 0u32;
                        while (index as i32) < e.mem.u32(f + FRAME_KEYS + 4) as i32 {
                            let other_key = e.mem.u32(e.mem.u32(f + FRAME_KEYS) + 4 * index);
                            let other_container = e.vcall(shape, 0x10, &args![]).u32();
                            let other = e
                                .vcall(
                                    other_container,
                                    0x14,
                                    &args![other_key, f + FRAME_INNER_SHAPE],
                                )
                                .u32();
                            index += 1;
                            if e.mem.u32(other + 0xc) != 3 {
                                continue;
                            }
                            let test = f + FRAME_RESULT;
                            typed_call!(FAMILY,0x00dd_ced0, crate::havok::dispatch_ops::hkpmeshweldingutility::same_triangle_compares_the_three_vertices_within_a_tolerance(e, Ptr::new(test), Ptr::new(triangle), Ptr::new(other)))
                                ;
                            if e.mem.u8(test) != 0 {
                                continue;
                            }
                            typed_call!(FAMILY,0x00dd_cf60, crate::havok::link_ops::hkpmeshweldingutility::both_points_on_a_vertex_needs_each_to_match_one(e, Ptr::new(test), Ptr::<()>::new(f + FRAME_B), Ptr::<()>::new(f + FRAME_C), Ptr::new(other)))
                            ;
                            if e.mem.u8(test) != 0 {
                                continue;
                            }
                            typed_call!(FAMILY,0x00dd_cf60, crate::havok::link_ops::hkpmeshweldingutility::both_points_on_a_vertex_needs_each_to_match_one(e, Ptr::new(test), Ptr::<()>::new(f + FRAME_C), Ptr::<()>::new(f + FRAME_A), Ptr::new(other)))
                            ;
                            if e.mem.u8(test) != 0 {
                                continue;
                            }
                            typed_call!(FAMILY,0x00dd_d620, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(e, other + 0x20, other + 0x30, other + 0x40, f + FRAME_OTHER_NORMAL));
                            typed_call!(FAMILY,0x00dd_d040, crate::havok::dispatch_ops::hkpmeshweldingutility::nearly_perpendicular_is_an_absolute_dot_below_the_limit(e, Ptr::new(test), Ptr::<()>::new(f + FRAME_DIRECTION), Ptr::<()>::new(f + FRAME_OTHER_NORMAL)))
                            ;
                            if e.mem.u8(test) == 0 {
                                continue;
                            }
                            let perpendicular = cross(direction, rotated_normal);
                            let scale =
                                normalizing_scale(e, sum3(mul(perpendicular, perpendicular)));
                            store(e, f + FRAME_SIDE, mul(splat(scale), perpendicular));
                            let angle = typed_call!(FAMILY,0x00dd_d5a0, crate::havok::dispatch_ops::hkpmeshweldingutility::the_angle_helper_passes_the_two_dot_products_to_the_atan2_approximation(e, Ptr::<()>::new(f + FRAME_ROTATED_NORMAL), Ptr::<()>::new(f + FRAME_SIDE), Ptr::<()>::new(f + FRAME_OTHER_NORMAL)));
                            let margin = crate::havok::quiet(e.global::<f32>(PRISM_MARGIN));
                            typed_call!(FAMILY,0x00dd_d940, crate::havok::link_ops::hkpmeshweldingutility::the_prism_has_the_triangle_planes_and_three_side_planes(e, Ptr::<()>::new(f + FRAME_PLANES), Ptr::new(other), margin))
                            ;
                            typed_call!(FAMILY,0x00dd_d0b0, crate::havok::geometry_ops::hkpmeshweldingutility::run_clip(e, Ptr::new(test), Ptr::<()>::new(f + FRAME_A), Ptr::<()>::new(f + FRAME_B), 5i32, Ptr::<()>::new(f + FRAME_PLANES), Ptr::<()>::new(f + FRAME_OUT_A), Ptr::<()>::new(f + FRAME_OUT_B)))
                            ;
                            if e.mem.u8(test) != 0 {
                                let from = e.mem.f32(f + FRAME_OUT_A);
                                let to = e.mem.f32(f + FRAME_OUT_B);
                                typed_call!(FAMILY,0x00dd_ecf0, crate::havok::dispatch_ops::hkpmeshweldingutility::insertion_index_is_one_past_the_first_smaller_first_float(e, Ptr::<()>::new(f + FRAME_RECORDS), from, to, angle));
                            }
                        }
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let allocator = e.mem.u32(router + 0x10);
                        let capacity = e.mem.u32(f + FRAME_KEYS + 8);
                        e.mem.set_u32(f + FRAME_KEYS + 4, 0);
                        if (capacity as i32) >= 0 {
                            let data = e.mem.u32(f + FRAME_KEYS);
                            e.vcall(
                                allocator,
                                0x10,
                                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
                            );
                        }
                        instance += 1;
                        instance_count = e.mem.u32(instances.addr() + 4) as i32;
                    }
                    let angle = typed_call!(FAMILY,0x00dd_ed60, crate::havok::convex_pairs_ops::hkpmeshweldingutility::default_welding_angle(e, Ptr::<()>::new(f + FRAME_RECORDS)));
                    let bucket = typed_call!(FAMILY,0x00dd_ce10, crate::havok::dispatch_ops::hkpmeshweldingutility::the_angle_quantizer_finds_the_first_index_not_below_the_value(e, angle));
                    welding = typed_call!(FAMILY,0x00dd_cdd0, crate::havok::scalar::set_packed_field(e, welding, edge, bucket)) & 0xffff;
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let allocator = e.mem.u32(router + 0x10);
                    let capacity = e.mem.u32(f + FRAME_RECORDS + 0xc);
                    e.mem.set_u32(f + FRAME_RECORDS + 8, 0);
                    if (capacity as i32) >= 0 {
                        let data = e.mem.u32(f + FRAME_RECORDS + 4);
                        e.vcall(
                            allocator,
                            0x10,
                            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
                        );
                    }
                }
                e.vcall(s, 0x30, &args![key, welding]);
            }
            key = e.vcall(container, 0xc, &args![key]).u32();
            if key == 0xffff_ffff {
                break;
            }
        }
    });
}

// Typed from 00dded60
pub fn default_welding_angle(e: &mut Engine, this: Ptr) -> f32 {
    let me = this.addr();
    if e.mem.u32(me + 8) == 0 {
        return crate::havok::quiet(e.mem.f32(me));
    }
    e.with_stack(0x10, |e, block| {
        let array = block.addr();
        let flag = block.addr() + 0xc;
        let count = e.mem.u32(me + 8) as i32;
        if count > 1 {
            let data = e.mem.u32(me + 4);
            typed_call!(FAMILY,0x00dd_eb70, crate::havok::link_ops::support_101_a_degenerate_triangle_clears_the_word_and_answers_true::the_quicksort_orders_records_by_their_third_float(e, data, 0i32, count - 1, 0u32));
        }
        let count = e.mem.u32(me + 8) as i32;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut start: i32 = 0;
        let mut start_offset: u32 = 0;
        let mut index: i32 = 1;
        if count >= 1 {
            let mut offset: u32 = 0xc;
            loop {
                let group_ends = if index < count {
                    let data = e.mem.u32(me + 4);
                    let differs = typed_call!(FAMILY,0x00dd_ce80, crate::havok::vector_ops::support_99_a_difference_exactly_at_the_limit_counts_as_different::a_difference_exactly_at_the_limit_counts_as_different(e, flag, data.wrapping_add(start_offset), data.wrapping_add(offset)));
                    e.mem.u8(differs) != 0
                } else {
                    true
                };
                if group_ends {
                    let data = e.mem.u32(me + 4);
                    let mut sum = 0.0f32;
                    for member in 0..(index - start) {
                        let record = data
                            .wrapping_add(start_offset)
                            .wrapping_add(12 * member as u32);
                        let low = crate::havok::quiet(e.mem.f32(record)) as f64;
                        let high = crate::havok::quiet(e.mem.f32(record + 4)) as f64;
                        sum = crate::native::to_float((high - low) + (sum as f64));
                    }
                    let key = crate::havok::quiet(e.mem.f32(data.wrapping_add(start_offset) + 8));
                    #[allow(clippy::manual_clamp)] // the exe's compare order, NaN passes through
                    let clamped = if sum < 0.0 {
                        0.0
                    } else if sum > 1.0 {
                        1.0
                    } else {
                        sum
                    };
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let mut size = e.mem.u32(array + 4);
                    if size == e.mem.u32(array + 8) & 0x3fff_ffff {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 0xcu32 as i32));
                        size = e.mem.u32(array + 4);
                    }
                    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(12));
                    if slot != 0 {
                        e.mem.set_f32(slot, 0.0);
                        e.mem.set_f32(slot + 4, clamped);
                        e.mem.set_f32(slot + 8, key);
                    }
                    let size = e.mem.u32(array + 4);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                    start = index;
                    start_offset = offset;
                }
                let count = e.mem.u32(me + 8) as i32;
                offset = offset.wrapping_add(0xc);
                index += 1;
                if index > count {
                    break;
                }
            }
        }
        let mut smallest = crate::havok::quiet(e.global::<f32>(PI));
        let mut found = false;
        let size = e.mem.u32(array + 4) as i32;
        if size > 0 {
            let limit = e.global::<f64>(SPAN_LIMIT);
            let data = e.mem.u32(array);
            for record in 0..size {
                let at = data.wrapping_add(12 * record as u32);
                let span =
                    (crate::havok::quiet(e.mem.f32(at + 4)) as f64) - (crate::havok::quiet(e.mem.f32(at)) as f64);
                if !(span).partial_cmp(&(limit)).is_some_and(|order| order.is_lt()) {
                    let key = crate::havok::quiet(e.mem.f32(at + 8));
                    if !(key).partial_cmp(&(smallest)).is_some_and(|order| order.is_gt()) {
                        smallest = key;
                    }
                    found = true;
                }
            }
        }
        let result = if found { smallest } else { 0.0 };
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
            );
        }
        result
    })
}
