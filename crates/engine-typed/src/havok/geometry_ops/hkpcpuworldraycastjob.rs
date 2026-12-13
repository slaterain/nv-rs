use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_WORLD_RAY_CAST: u32 = 0x010d_bb0c;
fn cast_bundles(e: &mut Engine, job: u32, b: u32) {
    let owner = e.mem.u32(job + 0x1c);
    let world = e.mem.u32(owner + 0xc);
    let rays = e.mem.u32(job + 0x24);
    let count = e.mem.i32(job + 0x28);

    e.mem.set_u32(b + 0x14, world);
    e.mem.set_u32(b + 0x1c, rays);
    e.mem.set_u32(b + 0x20, 0);
    e.mem.set_u32(b + 0x24, 0);
    e.mem.set_u32(b + 0x28, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let bytes = ((count as u32) << 5).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, top.wrapping_add(bytes));
    e.mem.set_u32(b + 0x20, top);
    e.mem.set_u32(b + 0x28, (count as u32) | NOT_OWNED);
    e.mem.set_u32(b + 0x2c, top);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(b + 0x28) & CAPACITY_MASK) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(b + 0x20),
                wanted,
                0x20u32 as i32
            )
        );
    }
    e.mem.set_u32(b + 0x24, count as u32);
    for k in 0..4 {
        let output = b + 0x130 + 0x80 * k;
        for (index, vtable) in OUTPUT_VTABLES.into_iter().enumerate() {
            e.mem.set_u32(
                output + 4 * u32::try_from(index).expect("index fits in a game word"),
                vtable,
            );
        }
        e.mem.set_u32(output + 0x14, ONE);
        e.mem.set_u32(output + 0x50, 0);
        e.mem.set_u32(output + 0x54, 0);
        e.mem.set_u32(output + 0x60, 0);
        e.mem.set_u8(output + 0x18, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let scratch = e.mem.u32(router);
    e.mem.set_u32(router, scratch.wrapping_add(0x80));
    if count > 0 {
        for i in 0..count as u32 {
            let data = e.mem.u32(b + 0x20);
            let ray = rays + 0x40 * i;
            copy_vec(e, ray, data + 0x20 * i);
            let inverse = inverse_direction(e, ray, ray + 0x10);
            store_words(e, data + 0x20 * i + 0x10, inverse);
        }
    }
    let splat = e.mem.u32(FRACTION_LIMIT);
    store_words(e, b + 0x30, [splat; 4]);
    for k in 0..4 {
        let output = b + 0x130 + 0x80 * k;
        store_words(e, output + 0x70, [splat; 4]);
        e.mem.set_u32(output + 0x10, world);
    }
    let data = e.mem.u32(b + 0x20);
    let args = args![
        e.mem.u32(job + 0x38),
        data,
        rays,
        world,
        b + 0x130,
        scratch,
        count
    ];
    e.call(CAST_BUNDLES_FIRST, &args);
    let data = e.mem.u32(b + 0x20);
    let args = args![
        e.mem.u32(job + 0x3c),
        data,
        rays,
        world,
        b + 0x130,
        scratch,
        count
    ];
    e.call(CAST_BUNDLES_SECOND, &args);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, scratch);
    for k in (0..4).rev() {
        let output = b + 0x130 + 0x80 * k;
        for (index, vtable) in OUTPUT_VTABLES_AFTER.into_iter().enumerate() {
            e.mem.set_u32(
                output + 4 * u32::try_from(index).expect("index fits in a game word"),
                vtable,
            );
        }
    }
    let saved_top = e.mem.u32(b + 0x2c);
    if saved_top == e.mem.u32(b + 0x20) {
        e.mem.set_u32(b + 0x24, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved_top);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(b + 0x28);
    e.mem.set_u32(b + 0x24, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(b + 0x20);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 5],
        );
    }

    let first_word = e.mem.u32(job + 0x40);
    e.mem.set_u32(b + 0x58, ONE);
    e.mem.set_u32(b + 0x18, first_word);
    e.mem.set_u32(b + 0x54, COLLECTOR_VTABLE);
    e.mem.set_u32(b + 0x5c, 0);
    e.mem.set_u32(b + 0x60, 0);
    e.mem.set_u32(b + 0x64, 1);
    e.mem.set_u32(b + 0x68, 0);
    e.mem.set_u32(b + 0x6c, 0);
    let rays = e.mem.u32(job + 0x24);
    let count = e.mem.i32(job + 0x28);
    if count > 0 {
        for i in 0..count as u32 {
            let args = args![
                e.mem.u32(b + 0x18),
                rays + 0x40 * i,
                world,
                b + 0x54,
                0u32,
                0u32,
                0u32,
                0u32
            ];
            e.call(CAST_ONE_RAY, &args);
        }
    }
    let blocks = e.mem.u32(job + 0x2c);
    let block_count = e.mem.i32(job + 0x30);
    if block_count > 0 {
        for i in 0..block_count as u32 {
            let block = blocks + 0x100 * i;
            let vector = load_words(e, b + 0x30);
            store_words(e, b + 0x20, vector);
            let word = e.mem.u32(job + 0x38);
            cast_block(e, CAST_BLOCK_FIRST, word, block, world, b + 0x20);
            let word = e.mem.u32(job + 0x3c);
            cast_block(e, CAST_BLOCK_SECOND, word, block, world, b + 0x20);
            let word = e.mem.u32(b + 0x18);
            cast_block(e, CAST_BLOCK_KD_TREE, word, block, world, b + 0x20);
        }
    }
}
fn cast_one_by_one(e: &mut Engine, job: u32, b: u32) {
    let owner = e.mem.u32(job + 0x1c);
    let world = e.mem.u32(owner + 0xc);
    let rays = e.mem.u32(job + 0x24);
    let state = b + 0xb0;
    let collector = b + 0x30;
    for (index, vtable) in OUTPUT_VTABLES.into_iter().enumerate() {
        e.mem.set_u32(
            state + 4 * u32::try_from(index).expect("index fits in a game word"),
            vtable,
        );
    }
    e.mem.set_u32(state + 0x14, ONE);
    e.mem.set_u32(state + 0x50, 0);
    e.mem.set_u32(state + 0x54, 0);
    e.mem.set_u32(state + 0x60, 0);
    e.mem.set_u8(state + 0x18, 0);
    e.mem.set_u32(state + 0x10, world);
    e.mem.set_u32(collector, COLLECTOR_VTABLE);
    e.mem.set_u32(collector + 4, ONE);
    for offset in [8, 0xc, 0x14, 0x18] {
        e.mem.set_u32(collector + offset, 0);
    }
    e.mem.set_u32(collector + 0x10, 1);
    if e.mem.i32(job + 0x28) > 0 {
        let mut index = 0;
        let mut ray = rays;
        loop {
            e.mem.set_u32(state + 0x14, ONE);
            e.mem.set_u8(state + 0x18, 0);
            let owner = e.mem.u32(job + 0x34);
            typed_call!(FAMILY,0x00df_89b0, crate::havok::agent_ops::hkpcpuworldraycastjob::preparing_a_ray_with_a_collector_fills_state_collector_and_cell(e, owner, Ptr::new(ray), Ptr::new(state), Ptr::new(collector)));
            index += 1;
            ray += 0x40;
            if index >= e.mem.i32(job + 0x28) {
                break;
            }
        }
    }
    let blocks = e.mem.u32(job + 0x2c);
    let block_count = e.mem.i32(job + 0x30);
    if block_count <= 0 {
        return;
    }

    let request = b + 0x70;
    for i in 0..block_count as u32 {
        let counter = blocks + 0x100 * i + 0xc0;
        if e.mem.i32(counter) <= 0 {
            continue;
        }
        let mut results = counter + 0x20;
        let mut element = counter - 0xa0;
        let mut j = 0;
        loop {
            copy_vec(e, element - 0x20, request);
            copy_vec(e, element - 0x10, request + 0x10);
            let flag = e.mem.u8(element);
            let word = e.mem.u32(element + 4);
            e.mem.set_u8(b + 0x90, flag);
            e.mem.set_u32(b + 0x94, word);
            let cell = e.mem.u32(results - 0x18);
            e.mem.set_u32(request + 0x30, cell);
            let collect = e.mem.u8(counter + 0x30);
            e.mem.set_u32(request + 0x34, 1);
            e.mem.set_u32(request + 0x38, 0);
            e.mem.set_u8(request + 0x3c, collect);
            e.mem.set_u8(request + 0x3d, 0);
            e.mem.set_u32(state + 0x14, ONE);
            e.mem.set_u8(state + 0x18, 0);
            let owner = e.mem.u32(job + 0x34);
            typed_call!(FAMILY,0x00df_89b0, crate::havok::agent_ops::hkpcpuworldraycastjob::preparing_a_ray_with_a_collector_fills_state_collector_and_cell(e, owner, Ptr::new(request), Ptr::new(state), Ptr::new(collector)));
            let result = e.mem.u32(request + 0x38);
            e.mem.set_u32(results, result);
            results += 4;
            j += 1;
            element += 0x30;
            if j >= e.mem.i32(counter) {
                break;
            }
        }
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CAST_BLOCK_FIRST: u32 = 0x00e2_b070;
const CAST_BLOCK_KD_TREE: u32 = 0x00e2_acf0;
const CAST_BLOCK_SECOND: u32 = 0x00e2_b510;
const CAST_BUNDLES_FIRST: u32 = 0x00e2_c8a0;
const CAST_BUNDLES_SECOND: u32 = 0x00e2_cc30;
const CAST_ONE_RAY: u32 = 0x00e2_abf0;
const COLLECTOR_VTABLE: u32 = 0x010d_bb04;
const FRACTION_LIMIT: u32 = 0x0101_2068;
const NOT_OWNED: u32 = 0x8000_0000;
const ONE: u32 = 0x3f80_0000;
const OUTPUT_VTABLES: [u32; 4] = [0x010d_baf8, 0x010d_bae4, 0x010d_bad8, 0x010d_bacc];
const OUTPUT_VTABLES_AFTER: [u32; 4] = [0x010c_3bb8, 0x010c_cf8c, 0x010c_cfa0, 0x010c_cfac];
fn cast_block(e: &mut Engine, target: u32, word: u32, block: u32, world: u32, vector: u32) {
    let args = args![word, block, world, vector, 0u32, 0u32, 0u32, 0u32, 0u32];
    e.call(target, &args);
}
fn inverse_direction(e: &Engine, from: u32, to: u32) -> [u32; 4] {
    let (from, to) = (load_vec(e, from), load_vec(e, to));
    let zero = load_words(e, ZERO_DIRECTION);
    let replacement = load_words(e, REPLACEMENT_DIRECTION);
    let infinite = load_words(e, ZERO_INVERSE);
    let direction: Vec4 = std::array::from_fn(|lane| to[lane] - from[lane]);
    let equal: [bool; 4] =
        std::array::from_fn(|lane| direction[lane] == f32::from_bits(zero[lane]));
    let divisor: Vec4 = std::array::from_fn(|lane| {
        if lane == 3 || equal[lane] {
            f32::from_bits(replacement[lane])
        } else {
            direction[lane]
        }
    });
    let estimate = divisor.map(rcp_estimate);
    std::array::from_fn(|lane| {
        if equal[lane] {
            infinite[lane]
        } else {
            let product = (estimate[lane] * divisor[lane]) * estimate[lane];
            ((estimate[lane] + estimate[lane]) - product).to_bits()
        }
    })
}
fn load_words(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_words(e: &mut Engine, addr: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
const REPLACEMENT_DIRECTION: u32 = 0x010c_7170;
const ZERO_DIRECTION: u32 = 0x0126_7e30;
const ZERO_INVERSE: u32 = 0x010c_d670;
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

type Vec4 = [f32; 4];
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
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00df8df0
pub fn hk_cpu_world_ray_cast_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_WORLD_RAY_CAST);
    let job = job.addr();
    e.with_stack(0x340, |e, frame| {
        let b = frame.addr();
        if e.mem.u32(job + 0x34) == 0 {
            cast_bundles(e, job, b);
        } else {
            cast_one_by_one(e, job, b);
        }
    });
    profile_record(e, PROFILE_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
