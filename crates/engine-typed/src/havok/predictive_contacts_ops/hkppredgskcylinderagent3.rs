use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use std::cmp::Ordering;
const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;
const PROCESS_DIRECTION: u32 = 0x54;
const PROCESS_FRAME: u32 = 0x1c4;
const PROCESS_NO_TIME_OF_IMPACT: u32 = 0x00db_4180;
const PROCESS_REQUESTED: u32 = 0x3c;
const PROCESS_SAVED: u32 = 0x44;
const PROCESS_SELECTED: u32 = 0x24;
const PROCESS_SLOTS: u32 = 0x4c;
const PROCESS_THRESHOLD: u32 = 0x0c;
const PROCESS_VECTOR: u32 = 0x74;
const PROFILE_BEGIN: u32 = 0x010c_f220;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SELECT_DISTANCE: u32 = 0x0101_3ea4;
const SELECT_LIMIT: u32 = 0x0103_c7c8;
const TIME_OF_IMPACT: u32 = 0x00db_60c0;
fn change_selection(
    e: &mut Engine,
    f: u32,
    index: u32,
    on: bool,
    (agent, entry, agent_data, output): (u32, u32, u32, u32),
) {
    let flags = e.mem.u8(agent_data + 0xb);
    let bit = 4u8 << index;
    e.mem
        .set_u32(f + PROCESS_SELECTED + 4 * index, u32::from(on));
    e.mem.set_u8(
        agent_data + 0xb,
        if on { flags | bit } else { flags & !bit },
    );
    let owner = e.mem.u32(agent + 0x10);
    let word = e.mem.u32(output + 4);
    typed_call!(
        FAMILY,
        0x00da_d640,
        crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(
            e,
            Ptr::new(agent_data + 0xc),
            Ptr::new(owner),
            word
        )
    );
    let count = e.mem.u8(agent_data + 0xe);
    e.mem.set_u8(entry + 2, count);
}
fn contact_points(
    e: &mut Engine,
    f: u32,
    agent: u32,
    agent_data: u32,
    output: u32,
    separating: u32,
) {
    replace_selected_in_frame(e, f);
    let data = e.mem.u32(agent + 0xc);
    let tolerance = x87_quiet(e.mem.f32(data + 8));
    e.mem.set_f32(f + PROCESS_TOLERANCE, tolerance);
    let body_a = e.mem.u32(agent);
    let body_b = e.mem.u32(agent + 4);
    let shape_a = e.mem.u32(body_a);
    let shape_b = e.mem.u32(body_b);
    let radius_a = x87_quiet(e.mem.f32(shape_a + 0x10));
    e.mem.set_f32(f + PROCESS_RADIUS_A, radius_a);
    let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
    e.mem.set_f32(f + PROCESS_RADIUS_B, radius_b);
    let normal = load_bits(e, separating);
    let count = e.mem.u8(agent_data + 0xe);
    store_bits(e, f + PROCESS_NORMAL_COPY, normal);
    let sum =
        crate::native::to_float((f64::from(tolerance) + f64::from(radius_a)) + f64::from(radius_b));
    e.mem.set_f32(f + PROCESS_THRESHOLD, sum);

    e.mem.set_f32(
        f + PROCESS_SQUARE,
        crate::native::to_float(f64::from(sum) * f64::from(sum)),
    );
    let work = f + PROCESS_WORK;
    let contacts = agent_data + 0xc;

    if count != 0 {
        let after_points = contacts + u32::from(count) * 8 + 4;
        let count_a = e.mem.u8(contacts);
        e.vcall(
            shape_a,
            0x3c,
            &args![after_points, u32::from(count_a), work],
        );
        let matrix_a = e.mem.u32(body_a + 8);
        let rows = copy_rows(e, matrix_a, [f + 0x14, f + 0x24, f + 0x64, f + 0x54]);
        let count_a = e.mem.u8(contacts);
        transform_points(e, work, count_a, &rows);
        let count_b = e.mem.u8(agent_data + 0xd);
        let second_work = work + (u32::from(count_a) << 4);
        e.vcall(
            shape_b,
            0x3c,
            &args![
                after_points + u32::from(count_a) * 2,
                u32::from(count_b),
                second_work
            ],
        );
        let matrix_b = e.mem.u32(body_b + 8);
        let rows = copy_rows(e, matrix_b, [f + 0x54, f + 0x64, f + 0x14, f + 0x24]);
        let count_b = e.mem.u8(agent_data + 0xd);
        transform_points(e, second_work, count_b, &rows);
    }
    let owner = e.mem.u32(agent + 0x10);
    typed_call!(FAMILY,0x00da_e3a0, crate::havok::dispatch_ops::support_98_a_segment_entry_that_passes_writes_its_output_record::a_segment_entry_that_passes_writes_its_output_record(e, contacts, work, 0u32, output, owner));
    let count = e.mem.u8(contacts + 2);
    if count != 0 {
        let stack = e.mem.u32(output + 0x3080);
        if stack != 0 {
            let base = e.mem.u32(output);
            let value = base.wrapping_sub(u32::from(count) * 0x30);
            let cursor = e.mem.u32(stack + 4);
            e.mem.set_u32(cursor, value);
            e.mem.set_u32(stack + 4, cursor + 4);
        }
    }
}
fn replace_selected_in_frame(e: &mut Engine, f: u32) {
    replace_selected_cylinders(
        e,
        f + PROCESS_SELECTED,
        f + PROCESS_SAVED,
        f + PROCESS_SLOTS,
        f + PROCESS_RECORDS,
    );
}
fn root_of(e: &Engine, mut body: u32) -> u32 {
    loop {
        let parent = e.mem.u32(body + 0xc);
        if parent == 0 {
            return body;
        }
        body = parent;
    }
}
fn selection_cache(e: &mut Engine, f: u32, agent_data: u32) -> u32 {
    let selected_a = e.mem.u32(f + PROCESS_SELECTED);
    let selected_b = e.mem.u32(f + PROCESS_SELECTED + 4);
    if selected_a == 0 && selected_b == 0 {
        return agent_data;
    }
    let cache = f + PROCESS_CACHE;
    for word in 0..3 {
        let value = e.mem.u32(agent_data + 4 * word);
        e.mem.set_u32(cache + 4 * word, value);
    }
    if selected_a != 0 {
        let bit = (e.mem.u32(cache) >> 7) & 1;
        e.mem.set_u16(
            cache,
            u16::from_le_bytes(((1 - bit) << 4).to_le_bytes()[..2].try_into().unwrap()),
        );
        let count = e.mem.u8(cache + 8);
        if count > 1 {
            e.mem.set_u16(cache, 0x10);
            e.mem.set_u16(cache + 2, 0);
            if count == 3 {
                let word = e.mem.u16(cache + 6);
                e.mem.set_u8(cache + 8, 2);
                e.mem.set_u16(cache + 4, word);
            }
        }
    }
    if selected_b != 0 {
        let index = u32::from(e.mem.u8(cache + 8));
        let address = cache + index * 2;
        let bit = (e.mem.u16(address) >> 7) & 1;
        e.mem.set_u16(address, (1 - bit) << 4);
        if e.mem.u8(cache + 9) > 1 {
            let index = u32::from(e.mem.u8(cache + 8));
            e.mem.set_u16(cache + index * 2, 0x10);
            let index = u32::from(e.mem.u8(cache + 8));
            e.mem.set_u16(cache + index * 2 + 2, 0);
            if e.mem.u8(cache + 9) == 3 {
                e.mem.set_u8(cache + 9, 2);
            }
        }
    }
    cache
}
const PROCESS_CACHE: u32 = 0x14;
const PROCESS_NORMAL_COPY: u32 = 0x1a4;
const PROCESS_RADIUS_A: u32 = 0x1b4;
const PROCESS_RADIUS_B: u32 = 0x1b8;
const PROCESS_RECORDS: u32 = 0x84;
const PROCESS_SQUARE: u32 = 0x1c0;
const PROCESS_TOLERANCE: u32 = 0x1bc;
const PROCESS_WORK: u32 = 0xa4;
fn copy_rows(e: &mut Engine, matrix: u32, to: [u32; 4]) -> [Vec4; 4] {
    for (row, address) in to.iter().enumerate() {
        let bits = load_bits(
            e,
            matrix + 16 * u32::try_from(row).expect("index fits in a game word"),
        );
        store_bits(e, *address, bits);
    }
    to.map(|address| load_vec(e, address))
}
fn replace_selected_cylinders(e: &mut Engine, flags: u32, saved: u32, slots: u32, records: u32) {
    for index in 0..2u32 {
        if e.mem.u32(flags + 4 * index) == 0 {
            e.mem.set_u32(saved + 4 * index, 0);
        } else {
            let cell = e.mem.u32(slots + 4 * index);
            let body = replace_with_capsule(e, cell, records + 0x10 * index);
            e.mem.set_u32(saved + 4 * index, body);
        }
    }
}
fn transform_points(e: &mut Engine, base: u32, count: u8, rows: &[Vec4; 4]) {
    let mut index = i32::from(count) - 1;
    let mut address = base.wrapping_add((index as u32) << 4);
    loop {
        let v = load_vec(e, address);
        let point: Vec4 = std::array::from_fn(|lane| {
            (v[1] * rows[1][lane] + v[0] * rows[0][lane]) + (v[2] * rows[2][lane] + rows[3][lane])
        });
        store_vec(e, address, point);
        index -= 1;
        address = address.wrapping_sub(0x10);
        if index < 0 {
            break;
        }
    }
}
fn replace_with_capsule(e: &mut Engine, cell: u32, record: u32) -> u32 {
    let shape = e.mem.u32(e.mem.u32(cell));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let radius = x87_quiet(e.mem.f32(shape + 0x10));
    let cylinder_radius = f64::from(typed_call!(
        FAMILY,
        0x00d5_71a0,
        crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(
            e,
            Ptr::new(shape)
        )
    ));
    let margin: f64 = e.global(CAPSULE_MARGIN);
    let capsule_radius = crate::native::to_float((cylinder_radius + f64::from(radius)) + margin);
    let capsule = e
        .call(
            CAPSULE_CONSTRUCT,
            &args![block, shape + 0x20, shape + 0x30, capsule_radius],
        )
        .u32();
    if record != 0 {
        let body = e.mem.u32(cell);
        let word2 = e.mem.u32(body + 8);
        e.mem.set_u32(record + 0xc, body);
        e.mem.set_u32(record + 8, word2);
    }
    e.mem.set_u32(record, capsule);
    e.mem.set_u32(record + 4, 0xffff_ffff);
    let saved = e.mem.u32(cell);
    e.mem.set_u32(cell, record);
    saved
}
const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
const CAPSULE_MARGIN: u32 = 0x010c_f218;
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d40d80
pub fn pred_gsk_cylinder_agent3_process(
    e: &mut Engine,
    input: Ptr,
    entry: Ptr,
    agent_data: Ptr,
    separating_normal: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN);
    let agent = input.addr();
    let entry = entry.addr();
    let agent_data = agent_data.addr();
    let separating = separating_normal.addr();
    let output = output.addr();
    e.with_stack(PROCESS_FRAME, |e, frame| {
        let f = frame.addr();
        let threshold = x87_quiet(e.mem.f32(agent + 0x60));
        e.mem.set_f32(f + PROCESS_THRESHOLD, threshold);
        e.mem.set_u32(f + PROCESS_SLOTS, agent);
        e.mem.set_u32(f + PROCESS_SLOTS + 4, agent + 4);
        let flags = u32::from(e.mem.u8(agent_data + 0xb));
        e.mem.set_u32(f + PROCESS_REQUESTED, flags & 1);
        e.mem.set_u32(f + PROCESS_REQUESTED + 4, flags & 2);
        e.mem.set_u32(f + PROCESS_SELECTED, flags & 4);
        e.mem.set_u32(f + PROCESS_SELECTED + 4, flags & 8);
        typed_call!(FAMILY,0x00d4_1930, crate::havok::conversion_ops::hkppredgskagent3::hkp_pred_gsk_agent3_sep_normal(e, Ptr::new(agent), entry, Ptr::new(agent_data), Ptr::new(f + PROCESS_VECTOR)));
        let context = (agent, entry, agent_data, output);
        for index in 0..2u32 {
            if e.mem.u32(f + PROCESS_REQUESTED + 4 * index) == 0 {
                continue;
            }
            let cell = e.mem.u32(f + PROCESS_SLOTS + 4 * index);
            let body = e.mem.u32(cell);
            let shape = e.mem.u32(body);
            let from = load_vec(e, shape + 0x20);
            let to = load_vec(e, shape + 0x30);
            let axis = zip_with(to, from, |a, b| a - b);
            let inverse = inverse_length(e, sum3(zip_with(axis, axis, |a, b| a * b)));
            let direction = axis.map(|lane| inverse * lane);
            store_vec(e, f + PROCESS_DIRECTION, direction);
            let body = e.mem.u32(e.mem.u32(f + PROCESS_SLOTS + 4 * index));
            let matrix = e.mem.u32(body + 8);
            typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + PROCESS_DIRECTION), Ptr::new(matrix), Ptr::new(f + PROCESS_DIRECTION)));
            let selected = e.mem.u32(f + PROCESS_SELECTED + 4 * index);
            let direction = load_vec(e, f + PROCESS_DIRECTION);
            let vector = load_vec(e, f + PROCESS_VECTOR);
            let alignment = x87_quiet(sum3(zip_with(vector, direction, |a, b| a * b))).abs();
            if selected != 0 {
                let limit: f64 = e.global(CHECK_AGAIN_LIMIT);
                if f64::from(alignment) > limit {
                    let distance = f64::from(typed_call!(FAMILY,0x00d4_0be0, crate::havok::callback_ops::hkppredgskcylinderagent3::separating_distance_using_capsule_representations(e, Ptr::new(agent), Ptr::new(entry), Ptr::new(agent_data))));
                    let zero: f32 = e.global(ZERO_F32);
                    if distance < f64::from(zero) {
                        change_selection(e, f, index, false, context);
                    }
                }
            } else {
                let limit: f64 = e.global(SELECT_LIMIT);
                let near = f64::from(alignment) < limit;
                let select = near || {
                    let distance = f64::from(typed_call!(FAMILY,0x00d4_0be0, crate::havok::callback_ops::hkppredgskcylinderagent3::separating_distance_using_capsule_representations(e, Ptr::new(agent), Ptr::new(entry), Ptr::new(agent_data))));
                    let minimum: f32 = e.global(SELECT_DISTANCE);
                    distance > f64::from(minimum)
                };
                if select {
                    change_selection(e, f, index, true, context);
                }
            }
        }
        let data = e.mem.u32(agent + 0xc);
        let params = e.mem.u32(data + 0x60);
        let threshold_value = f64::from(threshold);
        let mut contact_path = false;
        let mut finished = false;
        if e.mem.u32(params + 0x10) != 0 {
            let first = root_of(e, e.mem.u32(agent));
            let first_scale = x87_quiet(e.mem.f32(first + 0x4c));
            let second = root_of(e, e.mem.u32(agent + 4));
            let second_scale = x87_quiet(e.mem.f32(second + 0x4c));
            let scale = if second_scale > first_scale {
                first_scale
            } else {
                second_scale
            };
            let offset = x87_quiet(e.mem.f32(separating + 0xc));
            let scale64 = f64::from(scale);
            let a = f64::from(x87_quiet(e.mem.f32(params + 0x18)));
            let b = f64::from(x87_quiet(e.mem.f32(params + 0x1c)));
            let low = crate::native::to_float(a * scale64);
            let high = crate::native::to_float((b * scale64) + f64::from(offset));
            let first_limit = if high > low { low } else { high };
            let fits = matches!(
                f64::from(first_limit).partial_cmp(&threshold_value),
                Some(Ordering::Less | Ordering::Equal)
            );
            if !fits {
                let c = f64::from(x87_quiet(e.mem.f32(params + 0x28)));
                let d = f64::from(x87_quiet(e.mem.f32(params + 0x2c)));
                let low = crate::native::to_float(c * scale64);
                let high = crate::native::to_float(f64::from(offset) + (d * scale64));
                let second_limit = if high > low { low } else { high };
                e.call(
                    TIME_OF_IMPACT,
                    &args![
                        agent,
                        scale,
                        first_limit,
                        second_limit,
                        agent_data,
                        separating,
                        output
                    ],
                );
                finished = true;
            }
        }
        if !finished {
            let reach = f64::from(x87_quiet(e.mem.f32(params + 0xc)));
            let distance = f64::from(x87_quiet(e.mem.f32(f + PROCESS_VECTOR + 0xc)));
            let tolerance = f64::from(x87_quiet(e.mem.f32(data + 8)));
            contact_path = reach < threshold_value
                && e.mem.u8(agent_data + 0xb) & 0x10 == 0
                && tolerance > distance;
        }
        if contact_path {
            e.mem.set_f32(separating + 0xc, threshold);
            if e.mem.u8(agent_data + 0xe) != 0 {
                contact_points(e, f, agent, agent_data, output, separating);
            }
        } else {
            let data = e.mem.u32(agent + 0xc);
            let tolerance = f64::from(x87_quiet(e.mem.f32(data + 8)));
            let distance = f64::from(x87_quiet(e.mem.f32(f + PROCESS_VECTOR + 0xc)));
            if tolerance > distance {
                replace_selected_in_frame(e, f);
                let cache = selection_cache(e, f, agent_data);
                e.call(
                    PROCESS_NO_TIME_OF_IMPACT,
                    &args![
                        agent,
                        entry,
                        agent_data,
                        cache,
                        agent_data + 0xc,
                        separating,
                        output
                    ],
                );
            } else if e.mem.u8(agent_data + 0xe) != 0 {
                let owner = e.mem.u32(agent + 0x10);
                let word = e.mem.u32(output + 4);
                typed_call!(FAMILY,0x00da_d640, crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(e, Ptr::new(agent_data + 0xc), Ptr::new(owner), word));
            }
            let vector = load_bits(e, f + PROCESS_VECTOR);
            store_bits(e, separating, vector);
        }
        for index in 0..2u32 {
            let saved = e.mem.u32(f + PROCESS_SAVED + 4 * index);
            if saved != 0 {
                let cell = e.mem.u32(f + PROCESS_SLOTS + 4 * index);
                let capsule = e.mem.u32(e.mem.u32(cell));
                e.call(REMOVE_REFERENCE, &args![capsule]);
                e.mem.set_u32(cell, saved);
            }
        }
        let count = e.mem.u8(agent_data + 0xe);
        e.mem.set_u8(entry + 2, count);
    });
    profile_record(e, PROFILE_END);
    let count_a = u32::from(e.mem.u8(agent_data + 0xc));
    let count_b = u32::from(e.mem.u8(agent_data + 0xd));
    let count_c = u32::from(e.mem.u8(agent_data + 0xe));
    let words = count_b + count_c * 4 + count_a;
    Ptr::new(((words * 2 + 0x1f) & 0xffff_fff0).wrapping_add(agent_data))
}
