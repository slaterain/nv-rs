use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_TREE_BUILD: u32 = 0x00d9_d650;
const BOX_TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const BOX_TREE_DESTRUCTOR: u32 = 0x00d9_be30;
const BOX_TREE_MEMBER_DESTRUCTOR: u32 = 0x00d9_c010;
const BOX_TREE_QUERY: u32 = 0x00d1_dbb0;
const BOX_TREE_UPDATE: u32 = 0x00d9_be50;
const BOX_TREE_VTABLE: u32 = 0x010d_40a4;
const CONST_FUNCTION_GUARD: u32 = 0x0126_a428;
const CONST_FUNCTION_STATIC: u32 = 0x0126_a420;
const CONST_FUNCTION_VTABLE: u32 = 0x010d_9ff4;
const LARGEST_DISTANCE: u32 = 0x0104_da48;
const QUERY_VTABLE: u32 = 0x010d_9fd0;
const QUERY_VTABLE_FIRST: u32 = 0x010c_d684;
const REGISTER_AT_EXIT: u32 = 0x00ec_658f;
const SHAPE_CONSTRUCTOR: u32 = 0x00e1_b750;
const SHAPE_DESTRUCTOR: u32 = 0x00e1_8a50;
const SHAPE_FINISH: u32 = 0x00e1_5e50;
const SHAPE_PREPARE: u32 = 0x00e1_1e10;
const SHAPE_SET_UP: u32 = 0x00e1_ce10;
const STATIC_DESTRUCTOR: u32 = 0x00fd_e2c0;

const ZERO_SCALAR: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn release_array(e: &mut Engine, array: u32, element_shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff) << element_shift;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn reserve_one_more(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
type Vec4 = [f32; 4];
// Typed from 00dedf10
pub fn the_relaxation_without_iterations_only_samples_the_shape(
    e: &mut Engine,
    shape_source: u32,
    count: i32,
    points: u32,
    iterations: i32,
    seed: u32,
    function: u32,
) -> bool {
    if e.mem.u8(CONST_FUNCTION_GUARD) & 1 == 0 {
        let guard = e.mem.u32(CONST_FUNCTION_GUARD) | 1;
        e.mem.set_u32(CONST_FUNCTION_GUARD, guard);
        e.mem.set_f32(CONST_FUNCTION_STATIC + 4, 1.0);
        e.mem.set_u32(CONST_FUNCTION_STATIC, CONST_FUNCTION_VTABLE);
        e.call(REGISTER_AT_EXIT, &args![STATIC_DESTRUCTOR]);
    }
    let function = if function == 0 {
        CONST_FUNCTION_STATIC
    } else {
        function
    };
    e.with_stack(0x240, |e, frame| {
        let s = frame.addr();
        let seed_state = s + 0x58;
        let shape = s + 0x130;
        let tree = s + 0xb0;
        let handles = s + 0x44;
        let boxes = s + 0x28;
        let pointers = s + 0x34;
        let samples = s + 0x14;
        let query = s + 0x60;
        e.mem.set_u32(seed_state, seed);
        e.mem.set_u32(seed_state + 4, seed);
        e.call(SHAPE_CONSTRUCTOR, &args![shape]);
        e.call(
            SHAPE_SET_UP,
            &args![shape, shape_source, 0x0126_8370u32, 0xffff_ffffu32],
        );
        e.call(SHAPE_PREPARE, &args![shape]);
        e.call(SHAPE_FINISH, &args![shape]);
        let old_size = e.mem.u32(points + 4);
        if !typed_call!(FAMILY,0x00de_dbb0, crate::havok::dispatch_ops::hkgeometryprocessing::sampling_keeps_points_the_shape_accepts(e, shape, count as u32, points, seed_state))
        {
            e.call(SHAPE_DESTRUCTOR, &args![shape]);
            return false;
        }
        if iterations <= 0 {
            e.call(SHAPE_DESTRUCTOR, &args![shape]);
            return true;
        }
        let first_new = e.mem.u32(points).wrapping_add(old_size << 4);
        e.mem.set_u32(s + 0x54, first_new);
        e.mem.set_u32(handles, 0);
        e.mem.set_u32(handles + 4, 0);
        e.mem.set_u32(handles + 8, 0x8000_0000);
        e.call(BOX_TREE_CONSTRUCTOR, &args![tree]);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(handles + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(handles), wanted, 4u32 as i32));
        }
        e.mem.set_i32(handles + 4, count);
        for array in [boxes, pointers] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        let zero_splat = [e.mem.f32(ZERO_SCALAR); 4];
        if count > 0 {
            let mut point = first_new;
            for _ in 0..count {
                let p = load_vec4(e, point);
                let lower = sub4(p, zero_splat);


                store_vec4(e, query, lower);
                e.mem.set_f32(query + 0xc, 0.0);
                let upper = add4(p, zero_splat);
                store_vec4(e, query + 0x10, upper);
                e.mem.set_f32(query + 0x1c, 0.0);
                reserve_one_more(e, boxes, 0x20);
                let target = e.mem.u32(boxes).wrapping_add(e.mem.u32(boxes + 4) << 5);
                if target != 0 {
                    for word in 0..8u32 {
                        let value = e.mem.u32(query + 4 * word);
                        e.mem.set_u32(target + 4 * word, value);
                    }
                }
                let size = e.mem.u32(boxes + 4);
                e.mem.set_u32(boxes + 4, size.wrapping_add(1));
                reserve_one_more(e, pointers, 4);
                let size = e.mem.u32(pointers + 4);
                let slot = e.mem.u32(pointers).wrapping_add(size << 2);
                e.mem.set_u32(slot, point);
                e.mem.set_u32(pointers + 4, size.wrapping_add(1));
                let weight = x87_quiet(e.vcall(function, 4, &args![point]).f32());
                let scaled = mul4([weight; 4], load_vec4(e, point));
                store_vec4(e, point, scaled);
                e.mem.set_f32(point + 0xc, weight);
                point = point.wrapping_add(0x10);
            }
        }
        let box_data = e.mem.u32(boxes);
        let box_count = e.mem.u32(boxes + 4);
        let pointer_data = e.mem.u32(pointers);
        e.call(
            BOX_TREE_BUILD,
            &args![tree, box_data, pointer_data, box_count, handles],
        );
        let doubled_count = count.wrapping_add(count);
        let want = doubled_count.clamp(0x100, 0x2000);
        e.mem.set_u32(samples, 0);
        e.mem.set_u32(samples + 4, 0);
        e.mem.set_u32(samples + 8, 0x8000_0000);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(samples + 8) & 0x3fff_ffff) as i32;
        if capacity < want {
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(samples), want, 0x10u32 as i32));
        }
        let mut failed = false;
        for _ in 0..iterations {
            e.mem.set_u32(samples + 4, 0);
            if !typed_call!(FAMILY,0x00de_dbb0, crate::havok::dispatch_ops::hkgeometryprocessing::sampling_keeps_points_the_shape_accepts(e, shape, want as u32, samples, seed_state))
            {
                failed = true;
                break;
            }
            let drawn = e.mem.i32(samples + 4);
            let mut offset = 0u32;
            for _ in 0..drawn.max(0) {
                let sample = e.mem.u32(samples).wrapping_add(offset);

                let distance=x87_quiet(e.mem.f32(LARGEST_DISTANCE));
                e.mem.set_u32(query, QUERY_VTABLE_FIRST);
                for word in 0..3u32 {
                    let value = e.mem.u32(sample + 4 * word);
                    e.mem.set_u32(query + 0x10 + 4 * word, value);
                }
                let lane3 = e.mem.u32(sample + 0xc);
                e.mem.set_f32(query + 0x20, distance);
                e.mem.set_u32(query + 0x1c, lane3);
                e.mem.set_u32(query, QUERY_VTABLE);
                e.mem.set_u32(query + 0x30, 0);
                e.call(BOX_TREE_QUERY, &args![tree, sample, query]);
                let found = e.mem.u32(query + 0x30);
                if found != 0 {
                    let target = e.mem.u32(found + 0x20);
                    let weight = x87_quiet(e.vcall(function, 4, &args![sample]).f32());
                    let scaled = mul4([weight; 4], load_vec4(e, sample));
                    store_vec4(e, sample, scaled);
                    e.mem.set_f32(sample + 0xc, weight);
                    let sum = add4(load_vec4(e, sample), load_vec4(e, target));
                    store_vec4(e, target, sum);
                }
                offset = offset.wrapping_add(0x10);
            }
            if count > 0 {
                let mut point = first_new;
                for index in 0..count {
                    let total_weight = e.mem.f32(point + 0xc);

                    let inverse=crate::native::to_float(1.0/f64::from(x87_quiet(total_weight)));
                    let normalised = mul4([inverse; 4], load_vec4(e, point));
                    store_vec4(e, point, normalised);
                    let p = load_vec4(e, point);
                    store_vec4(e, query, sub4(p, zero_splat));
                    e.mem.set_f32(query + 0xc, 0.0);
                    store_vec4(e, query + 0x10, add4(p, zero_splat));
                    e.mem.set_f32(query + 0x1c, 0.0);
                    let handle = e
                        .mem
                        .u32(e.mem.u32(handles).wrapping_add((index as u32) << 2));
                    e.call(BOX_TREE_UPDATE, &args![tree, handle, query]);
                    let weight = x87_quiet(e.vcall(function, 4, &args![point]).f32());
                    let scaled = mul4([weight; 4], load_vec4(e, point));
                    store_vec4(e, point, scaled);
                    e.mem.set_f32(point + 0xc, weight);
                    point = point.wrapping_add(0x10);
                }
            }
        }
        release_array(e, samples, 4);
        release_array(e, pointers, 2);
        release_array(e, boxes, 5);
        e.mem.set_u32(tree, BOX_TREE_VTABLE);
        e.call(BOX_TREE_DESTRUCTOR, &args![tree]);
        e.call(BOX_TREE_MEMBER_DESTRUCTOR, &args![tree + 0x1c]);
        release_array(e, handles, 2);
        e.call(SHAPE_DESTRUCTOR, &args![shape]);
        !failed
    })
}
