use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn length_of(v: Vec4) -> f32 {
    sum3(mul(v, v)).sqrt()
}
fn store_identity_transform(e: &mut Engine, at: u32) {
    store_bits(e, at, [0; 4]);
    let rotation = load_bits(e, IDENTITY_QUATERNION);
    store_bits(e, at + 0x10, rotation);
    let one = e.mem.u32(FLOAT_ONE);
    store_bits(e, at + 0x20, [one; 4]);
}
const FLOAT_ONE: u32 = 0x0101_2068;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const CREATE_FRAME_SIZE: u32 = 0x490;
fn create_mapping_in_frame(e: &mut Engine, frame: u32, source: u32, out_a: u32, out_b: u32) {
    let sink = e.global::<u32>(REPORT_SINK);
    e.vcall(sink, 0x1c, &args![SCOPE_ID, SCOPE_NAME]);
    let local = frame + 0xa8;
    typed_call!(
        FAMILY,
        0x00ce_9580,
        crate::havok::dispatch_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_params_params(
            e,
            Ptr::new(local),
            Ptr::new(source)
        )
    )
    .cast::<()>();
    let swap = e.mem.u32(local + 0x3c) == 0 && {
        let (skeleton_a, skeleton_b) = (e.mem.u32(source), e.mem.u32(source + 4));
        e.mem.i32(skeleton_a + 0x1c) > e.mem.i32(skeleton_b + 0x1c)
    };
    let (first, second) = if swap {
        let (skeleton_a, skeleton_b) = (e.mem.u32(source), e.mem.u32(source + 4));
        e.mem.set_u32(local, skeleton_b);
        e.mem.set_u32(local + 4, skeleton_a);
        copy_pair_array(e, local + 0x20, source + 0x2c);
        copy_pair_array(e, local + 0x2c, source + 0x20);
        (out_b, out_a)
    } else {
        (out_a, out_b)
    };
    let skeleton_a = e.mem.u32(local);
    let skeleton_b = e.mem.u32(local + 4);
    let count_a = e.mem.u32(skeleton_a + 0x1c);
    let count_b = e.mem.u32(skeleton_b + 0x1c);
    let model_a = router_stack_take(e, count_a.wrapping_mul(0x30));
    let capacity_a = count_a | NOT_OWNED;
    let (parents, pose) = (e.mem.u32(skeleton_a + 0xc), e.mem.u32(skeleton_a + 0x24));
    typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count_a as i32, parents, pose, model_a));
    let model_b = router_stack_take(e, count_b.wrapping_mul(0x30));
    let capacity_b = count_b | NOT_OWNED;
    let (parents, pose) = (e.mem.u32(skeleton_b + 0xc), e.mem.u32(skeleton_b + 0x24));
    typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count_b as i32, parents, pose, model_b));
    let mode = e.mem.u32(local + 0x3c);
    let (pose_a, pose_b) = if mode == 0 {
        (model_a, model_b)
    } else {
        (e.mem.u32(skeleton_a + 0x24), e.mem.u32(skeleton_b + 0x24))
    };
    let top_a = stack_bone_map(e, frame + 0x80, count_a, capacity_a);
    let top_b = stack_bone_map(e, frame + 0x90, count_b, capacity_b);
    e.mem.set_u32(first + 0x64, mode);
    e.mem.set_u32(second + 0x64, mode);
    set_skeleton(e, first, skeleton_a);
    set_skeleton(e, first + 4, skeleton_b);
    set_skeleton(e, second, skeleton_b);
    set_skeleton(e, second + 4, skeleton_a);
    let c = MappingContext {
        frame,
        local,
        mode,
        skeleton_a,
        skeleton_b,
        first,
        second,
        model_a,
        model_b,
        pose_a,
        pose_b,
        count_a,
        count_b,
    };
    named_simple_mappings(e, &c);
    if mode == 0 {
        named_chains(e, &c);
    } else {
        quad_chains(e, &c);
    }
    if e.mem.u8(local + 0x38) != 0 {
        automatic_mappings(e, &c);
    }
    if e.mem.u8(local + 0x39) != 0 {
        hierarchy_chains(e, &c);
    }
    let mut bone = 0i32;
    while bone < count_b as i32 {
        if bone_at(e, c.b_map(), bone) == 0xffff {
            push_bone(e, first + 0x20, bone as u32);
        }
        bone += 1;
    }
    let mut bone = 0i32;
    while bone < count_a as i32 {
        if bone_at(e, c.a_map(), bone) == 0xffff {
            push_bone(e, second + 0x20, bone as u32);
        }
        bone += 1;
    }
    e.mem.set_u8(first + 0x60, 1);
    e.mem.set_u8(second + 0x60, 1);
    store_identity_transform(e, out_a + 0x30);
    store_identity_transform(e, out_b + 0x30);
    if mode == 1 {
        typed_call!(
            FAMILY,
            0x00ce_55d0,
            crate::havok::skeleton_map_ops::hkaskeletonmapperutils::scale_mapping_by_bone_length(
                e,
                Ptr::<()>::new(local + 0x40),
                1,
                Ptr::new(model_a),
                count_a,
                Ptr::new(model_b),
                count_b,
                Ptr::<()>::new(out_a + 0x30),
                Ptr::<()>::new(out_b + 0x30)
            )
        );
    }
    let sink = e.global::<u32>(REPORT_SINK);
    e.vcall(sink, 0x20, &args![]);
    release_bone_map(e, frame + 0x90, top_b);
    release_bone_map(e, frame + 0x80, top_a);
    release_transforms(e, model_b, capacity_b);
    release_transforms(e, model_a, capacity_a);
    typed_call!(FAMILY,0x00c7_c2b0, crate::havok::dispatch_ops::bhkragdollcontroller::empties_its_three_arrays_of_eight_byte_elements(e, Ptr::new(local)));
}
struct MappingContext {
    frame: u32,
    local: u32,
    mode: u32,
    skeleton_a: u32,
    skeleton_b: u32,
    first: u32,
    second: u32,
    model_a: u32,
    model_b: u32,
    pose_a: u32,
    pose_b: u32,
    count_a: u32,
    count_b: u32,
}
const NOT_OWNED: u32 = 0x8000_0000;
const REPORT_SINK: u32 = 0x0126_8360;
const SCOPE_ID: u32 = 0x54e4_323e;
const SCOPE_NAME: u32 = 0x010c_bd0c;
fn automatic_mappings(e: &mut Engine, c: &MappingContext) {
    let frame = c.frame;
    let given = c.compare(e);
    let tolerance = f64::from(x87_quiet(e.mem.f32(c.local + 0xc)));
    let pairs = frame + 0xc;
    clear_chain(e, pairs);
    let compare = if given != 0 {
        given
    } else if c.mode != 0 {
        STRING_CASE_COMPARE
    } else if 0.0 < tolerance {
        0
    } else {
        STRING_CASE_COMPARE
    };
    let squared = crate::native::to_float(tolerance * tolerance);
    store_vec(e, frame + 0x180, [squared, 0.0, 0.0, 0.0]);
    let mut bone = 0i32;
    while bone < c.count_a as i32 {
        let own = c.model_a.wrapping_add((bone as u32).wrapping_mul(0x30));
        if compare != 0 {
            let mut other = 0i32;
            while other < c.count_b as i32 {
                let names_a = e.mem.u32(c.skeleton_a + 0x18);
                let name_a = e
                    .mem
                    .u32(names_a.wrapping_add((bone as u32).wrapping_mul(8)));
                let names_b = e.mem.u32(c.skeleton_b + 0x18);
                let name_b = e
                    .mem
                    .u32(names_b.wrapping_add((other as u32).wrapping_mul(8)));
                let differs = e.call(compare, &args![name_a & !1, name_b & !1]).u32();
                if differs == 0 {
                    push_pair(e, pairs, bone as u32, other as u32);
                }
                other += 1;
            }
        } else {
            let mut nearest = x87_quiet(e.mem.f32(NEAREST_START));
            let mut found = u32::MAX;
            let mine = load_vec(e, own);
            let mut other = 0i32;
            while other < c.count_b as i32 {
                let theirs = c.model_b.wrapping_add((other as u32).wrapping_mul(0x30));
                let apart = sub(mine, load_vec(e, theirs));
                let distance = x87_quiet(sum3(mul(apart, apart)));
                if f64::from(nearest) > f64::from(distance) {
                    nearest = distance;
                    found = other as u32;
                }
                other += 1;
            }
            let limit = x87_quiet(load_vec(e, frame + 0x180)[0]);
            if f64::from(limit) > f64::from(x87_quiet(nearest)) {
                push_pair(e, pairs, bone as u32, found);
            }
        }
        bone += 1;
    }
    let count = e.mem.i32(pairs + 4);
    let mut index = 0;
    while index < count {
        let at = e
            .mem
            .u32(pairs)
            .wrapping_add((index as u32).wrapping_mul(8));
        let bone_a = e.mem.u16(at);
        let bone_b = e.mem.u16(at + 4);
        if bone_at(e, c.a_map(), signed(bone_a)) == 0xffff
            && bone_at(e, c.b_map(), signed(bone_b)) == 0xffff
        {
            let tolerance = x87_quiet(e.mem.f32(c.local + 0xc));
            store_bits(e, frame + 0x260, [0; 4]);
            let ones = one_lanes(e);
            store_bits(e, frame + 0x190, ones);
            simple_mapping(
                e,
                frame,
                c.mode,
                (c.pose_a, bone_a),
                (c.pose_b, bone_b),
                (tolerance, 1.0),
                ([0; 4], ones),
            );
            push_simple_mapping(e, c.first + 8, frame);
            let tolerance = x87_quiet(e.mem.f32(c.local + 0xc));
            let start = (load_bits(e, frame + 0x260), load_bits(e, frame + 0x190));
            simple_mapping(
                e,
                frame,
                c.mode,
                (c.pose_b, bone_b),
                (c.pose_a, bone_a),
                (tolerance, 1.0),
                start,
            );
            push_simple_mapping(e, c.second + 8, frame);
            set_bone_at(e, c.a_map(), signed(bone_a), bone_b);
            set_bone_at(e, c.b_map(), signed(bone_b), bone_a);
            let pieces = [
                ReportPiece::Text(TEXT_MATCHING),
                ReportPiece::Bone(bone_record(e, c.skeleton_a, bone_a)),
            ];
            mapping_report(e, frame, frame + 0x180, &pieces, 0, u32::MAX, 0x231);
        }
        index += 1;
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(pairs + 8);
    e.mem.set_u32(pairs + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(pairs);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_BITS).wrapping_mul(8)],
        );
    }
}
fn bone_at(e: &Engine, holder: u32, index: i32) -> u16 {
    let data = e.mem.u32(holder);
    e.mem.u16(data.wrapping_add((index as u32).wrapping_mul(2)))
}
fn copy_pair_array(e: &mut Engine, array: u32, source: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let source_size = e.mem.i32(source + 4);
    let size = e.mem.i32(array + 4);
    let common = if source_size > size {
        size
    } else {
        source_size
    };
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < source_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if source_size < doubled {
            doubled
        } else {
            source_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                8u32 as i32
            )
        );
    }
    let source_data = e.mem.u32(source);
    let data = e.mem.u32(array);
    if common > 0 {
        for index in 0..common as u32 {
            let word = e.mem.u32(source_data.wrapping_add(8 * index));
            e.mem.set_u32(data.wrapping_add(8 * index), word);
            let word = e.mem.u32(source_data.wrapping_add(8 * index + 4));
            e.mem.set_u32(data.wrapping_add(8 * index + 4), word);
        }
    }
    let mut from = source_data.wrapping_add((common as u32).wrapping_mul(8));
    let mut to = data.wrapping_add((common as u32).wrapping_mul(8));
    let mut remaining = source_size.wrapping_sub(common);
    while remaining > 0 {
        if to != 0 {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            let word = e.mem.u32(from + 4);
            e.mem.set_u32(to + 4, word);
        }
        from = from.wrapping_add(8);
        to = to.wrapping_add(8);
        remaining -= 1;
    }
    e.mem.set_i32(array + 4, source_size);
}
fn hierarchy_chains(e: &mut Engine, c: &MappingContext) {
    let mut bone = 0i32;
    while bone < c.count_a as i32 {
        hierarchy_chain(e, c, bone);
        bone += 1;
    }
}
fn named_chains(e: &mut Engine, c: &MappingContext) {
    let count = e.mem.i32(c.local + 0x18);
    let mut index = 0;
    while index < count {
        let pair = e.mem.u32(c.local + 0x14).wrapping_add((index as u32) * 8);
        named_chain(e, c, pair);
        index += 1;
    }
}
fn named_simple_mappings(e: &mut Engine, c: &MappingContext) {
    let frame = c.frame;
    let count = e.mem.i32(c.local + 0x24);
    let mut index = 0;
    while index < count {
        let pair = e.mem.u32(c.local + 0x20).wrapping_add((index as u32) * 8);
        let name = e.mem.u32(pair);
        let bone_a = c.find(e, c.skeleton_a, name);
        let name = e.mem.u32(pair + 4);
        let bone_b = c.find(e, c.skeleton_b, name);
        if bone_a == 0xffff || bone_b == 0xffff {
            let names = [e.mem.u32(pair), e.mem.u32(pair + 4)];
            pair_report(
                e,
                frame,
                frame + 0xc,
                [TEXT_NO_BONES, names[0], names[1], TEXT_CLOSE],
                0xabba_1c64,
                0x7f,
            );
        } else {
            let scale = x87_quiet(e.mem.f32(c.local + 0x10));
            let tolerance = x87_quiet(e.mem.f32(c.local + 0xc));
            let start = ([0; 4], one_lanes(e));
            simple_mapping(
                e,
                frame,
                c.mode,
                (c.pose_a, bone_a),
                (c.pose_b, bone_b),
                (tolerance, scale),
                start,
            );
            push_simple_mapping(e, c.first + 8, frame);
            set_bone_at(e, c.b_map(), signed(bone_b), bone_a);
        }
        index += 1;
    }
    let count = e.mem.i32(c.local + 0x30);
    let mut index = 0;
    while index < count {
        let pair = e.mem.u32(c.local + 0x2c).wrapping_add((index as u32) * 8);
        let name = e.mem.u32(pair);
        let bone_b = c.find(e, c.skeleton_b, name);
        let name = e.mem.u32(pair + 4);
        let bone_a = c.find(e, c.skeleton_a, name);
        if bone_b == 0xffff || bone_a == 0xffff {
            let names = [e.mem.u32(pair), e.mem.u32(pair + 4)];
            pair_report(
                e,
                frame,
                frame + 0xc,
                [TEXT_NO_BONES, names[0], names[1], TEXT_CLOSE],
                0xabba_1c64,
                0x9e,
            );
        } else {
            let tolerance = x87_quiet(e.mem.f32(CHAIN_TOLERANCE));
            let start = ([0; 4], one_lanes(e));
            simple_mapping(
                e,
                frame,
                c.mode,
                (c.pose_b, bone_b),
                (c.pose_a, bone_a),
                (tolerance, 1.0),
                start,
            );
            push_simple_mapping(e, c.second + 8, frame);
            set_bone_at(e, c.a_map(), signed(bone_a), bone_b);
        }
        index += 1;
    }
}
fn push_bone(e: &mut Engine, array: u32, bone: u32) {
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_BITS {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 2u32 as i32)
        );
    }
    let slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(2));
    e.mem.set_u16(
        slot,
        u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]),
    );
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn quad_chains(e: &mut Engine, c: &MappingContext) {
    let count = e.mem.i32(c.local + 0x18) / 2;
    if count <= 0 {
        return;
    }
    let mut offset = 0u32;
    let mut remaining = count;
    loop {
        let quad = e.mem.u32(c.local + 0x14).wrapping_add(offset);
        quad_chain(e, c, quad);
        offset = offset.wrapping_add(0x10);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}
fn release_bone_map(e: &mut Engine, array: u32, top: u32) {
    if top == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_BITS).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn release_transforms(e: &mut Engine, block: u32, capacity: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, block);
    let allocator = router_allocator(e);
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![block, (capacity & CAPACITY_BITS).wrapping_mul(0x30)],
        );
    }
}
fn router_stack_take(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        (size.wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top),
    );
    top
}
fn set_skeleton(e: &mut Engine, slot: u32, object: u32) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    let old = e.mem.u32(slot);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(slot, object);
}
fn stack_bone_map(e: &mut Engine, array: u32, count: u32, capacity: u32) -> u32 {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let top = router_stack_take(e, count.wrapping_mul(2));
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 8, capacity);
    let allocator = router_allocator(e);
    let room = (e.mem.u32(array + 8) & CAPACITY_BITS) as i32;
    if room < count as i32 {
        let doubled = room.wrapping_add(room);
        let wanted = if (count as i32) < doubled {
            doubled
        } else {
            count as i32
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let missing = count.wrapping_sub(size) as i32;
    if missing > 0 {
        let start = e.mem.u32(array).wrapping_add(size.wrapping_mul(2));
        for index in 0..missing as u32 {
            e.mem.set_u16(start.wrapping_add(2 * index), 0xffff);
        }
    }
    e.mem.set_u32(array + 4, count);
    top
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CAPACITY_BITS: u32 = 0x3fff_ffff;
const CHAIN_TOLERANCE: u32 = 0x0107_18c0;
const NEAREST_START: u32 = 0x0101_7130;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_CASE_COMPARE: u32 = 0x00cb_0fe0;
const TEXT_CLOSE: u32 = 0x0103_d078;
const TEXT_MATCHING: u32 = 0x010c_bbf4;
const TEXT_NO_BONES: u32 = 0x010c_bce8;
fn bone_record(e: &Engine, skeleton: u32, bone: u16) -> u32 {
    e.mem
        .u32(skeleton + 0x18)
        .wrapping_add((signed(bone) as u32).wrapping_mul(8))
}
fn clear_chain(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn hierarchy_chain(e: &mut Engine, c: &MappingContext, bone: i32) {
    let frame = c.frame;
    let a_map = e.mem.u32(c.a_map());
    let mapped = e.mem.u16(a_map.wrapping_add((bone as u32).wrapping_mul(2)));
    if (mapped as i16) < 0 {
        return;
    }
    let parents = e.mem.u32(c.skeleton_a + 0xc);
    let mut parent = e
        .mem
        .u16(parents.wrapping_add((bone as u32).wrapping_mul(2)));
    if parent == 0xffff {
        return;
    }
    loop {
        let slot = (signed(parent) as u32).wrapping_mul(2);
        if e.mem.u16(a_map.wrapping_add(slot)) != 0xffff {
            break;
        }
        parent = e.mem.u16(parents.wrapping_add(slot));
        if parent == 0xffff {
            return;
        }
    }

    if parent == 0xffff {
        return;
    }
    let mapped_parent = e
        .mem
        .u16(a_map.wrapping_add((signed(parent) as u32).wrapping_mul(2)));
    if mapped_parent == 0xfffe {
        return;
    }
    let (chain_a, chain_b) = (frame + 0x1c, frame + 0xc);
    clear_chain(e, chain_a);
    clear_chain(e, chain_b);
    let own = u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]);
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2b,
            Ptr::new(c.skeleton_a),
            u32::from(parent),
            u32::from(own),
            chain_a
        )
    );
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2a,
            Ptr::new(c.skeleton_b),
            u32::from(mapped_parent),
            u32::from(mapped),
            chain_b
        )
    );
    if e.mem.u8(frame + 0x2b) == 0 || e.mem.u8(frame + 0x2a) == 0 {
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }
    let size_a = e.mem.i32(chain_a + 4);
    let size_b = e.mem.i32(chain_b + 4);
    if size_a == 2 && size_b == 2 {
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }
    let inner_b = size_b - 1;
    let b_map = e.mem.u32(c.b_map());
    let mut unmapped = true;
    let mut index = 1;
    while index < inner_b {
        let inner = bone_at(e, chain_b, index);
        let slot = (signed(inner) as u32).wrapping_mul(2);
        if e.mem.u16(b_map.wrapping_add(slot)) != 0xffff {
            unmapped = false;
        }
        index += 1;
    }
    if !unmapped {
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }
    let pieces = [
        ReportPiece::Text(TEXT_CREATING_CHAIN),
        ReportPiece::Bone(bone_record(e, c.skeleton_a, parent)),
        ReportPiece::Text(TEXT_DASH),
        ReportPiece::Bone(bone_record(e, c.skeleton_a, own)),
    ];
    mapping_report(e, frame, frame + 0x180, &pieces, 0, u32::MAX, 0x27d);
    let mapped_model = transform_of(c.model_b, mapped);
    let mapped_parent_model = transform_of(c.model_b, mapped_parent);
    let parent_model = transform_of(c.model_a, parent);
    let own_model = transform_of(c.model_a, own);
    let entry = frame + 0x1f0;
    typed_call!(
        FAMILY,
        0x00ce_5430,
        crate::havok::dispatch_ops::hkaskeletonmapperutils::makes_an_empty_chain_mapping(
            e,
            Ptr::new(entry)
        )
    )
    .cast::<()>();
    e.mem.set_u16(entry, parent);
    e.mem.set_u16(entry + 2, own);
    e.mem.set_u16(entry + 4, mapped_parent);
    e.mem.set_u16(entry + 6, mapped);
    inverse_compose(e, own_model, mapped_model, entry + 0x40);
    inverse_compose(e, parent_model, mapped_parent_model, entry + 0x10);
    push_chain_mapping(e, c.first + 0x14, entry);
    typed_call!(
        FAMILY,
        0x00ce_5430,
        crate::havok::dispatch_ops::hkaskeletonmapperutils::makes_an_empty_chain_mapping(
            e,
            Ptr::new(entry)
        )
    )
    .cast::<()>();
    e.mem.set_u16(entry, mapped_parent);
    e.mem.set_u16(entry + 6, own);
    e.mem.set_u16(entry + 2, mapped);
    e.mem.set_u16(entry + 4, parent);
    inverse_compose(e, mapped_model, own_model, entry + 0x40);
    inverse_compose(e, mapped_parent_model, parent_model, entry + 0x10);
    push_chain_mapping(e, c.second + 0x14, entry);
    let inner_a = size_a - 1;
    let mut index = 1;
    while index < inner_a {
        let inner = bone_at(e, chain_a, index);
        set_bone_at(e, c.a_map(), signed(inner), 0xfffe);
        index += 1;
    }
    let mut index = 1;
    while index < inner_b {
        let inner = bone_at(e, chain_b, index);
        set_bone_at(e, c.b_map(), signed(inner), 0xfffe);
        index += 1;
    }
    free_chain(e, chain_b);
    free_chain(e, chain_a);
}
fn mapping_report(
    e: &mut Engine,
    frame: u32,
    builder: u32,
    pieces: &[ReportPiece],
    level: u32,
    id: u32,
    line: u32,
) {
    let buffer = frame + REPORT_BUFFER;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(builder),
            buffer,
            0x200u32
        )
    );
    let mut current = builder;
    for piece in pieces {
        current = match *piece {
            ReportPiece::Text(text) => typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(current),
                    Ptr::new(text)
                )
            ),
            ReportPiece::Bone(bone) => typed_call!(
                FAMILY,
                0x00cc_05a0,
                crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                    e,
                    Ptr::new(current),
                    Ptr::new(bone)
                )
            ),
        }
        .addr();
    }
    let sink = e.global::<u32>(REPORT_SINK);
    e.vcall(sink, 0xc, &args![level, id, buffer, REPORT_FILE, line]);
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(builder)
        )
    );
}
fn named_chain(e: &mut Engine, c: &MappingContext, pair: u32) {
    let frame = c.frame;
    let name = e.mem.u32(pair);
    let mut start_a = c.find(e, c.skeleton_a, name);
    let name = e.mem.u32(pair + 4);
    let mut end_a = c.find(e, c.skeleton_a, name);
    let name = e.mem.u32(pair);
    let mut start_b = c.find(e, c.skeleton_b, name);
    let name = e.mem.u32(pair + 4);
    let mut end_b = c.find(e, c.skeleton_b, name);
    let names = [e.mem.u32(pair), e.mem.u32(pair + 4)];
    if (start_a as i16) < 0 && (start_b as i16) < 0 {
        let pieces = [TEXT_NO_CHAIN, names[0], names[1], TEXT_NO_START];
        pair_report(e, frame, frame + 0x1cc, pieces, 0x3852_1c64, 0xb9);
        return;
    }
    if (end_a as i16) < 0 && (end_b as i16) < 0 {
        let pieces = [TEXT_NO_CHAIN, names[0], names[1], TEXT_NO_END];
        pair_report(e, frame, frame + 0x1b4, pieces, 0x3852_1c64, 0xbf);
        return;
    }
    if (start_a as i16) < 0 {
        start_a = bone_at(e, c.b_map(), signed(start_b));
    }
    if (end_a as i16) < 0 {
        end_a = bone_at(e, c.b_map(), signed(end_b));
    }
    if (start_b as i16) < 0 {
        start_b = bone_at(e, c.a_map(), signed(start_a));
    }
    if (end_b as i16) < 0 {
        end_b = bone_at(e, c.a_map(), signed(end_a));
    }
    let (chain_a, chain_b) = (frame + 0x1c, frame + 0xc);
    clear_chain(e, chain_a);
    clear_chain(e, chain_b);
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2a,
            Ptr::new(c.skeleton_a),
            u32::from(start_a),
            u32::from(end_a),
            chain_a
        )
    );
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2b,
            Ptr::new(c.skeleton_b),
            u32::from(start_b),
            u32::from(end_b),
            chain_b
        )
    );
    let close = [TEXT_NO_CHAIN, names[0], names[1], TEXT_CLOSE];
    if e.mem.u8(frame + 0x2a) == 0 || e.mem.u8(frame + 0x2b) == 0 {
        pair_report(e, frame, frame + 0x190, close, 0xabba_1c63, 0xd2);
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }
    let size_a = e.mem.i32(chain_a + 4);
    let size_b = e.mem.i32(chain_b + 4);
    if size_a < 2 || size_b < 2 {
        pair_report(e, frame, frame + 0x1c0, close, 0xabba_1c64, 0xdc);
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }

    let inner_a = size_a - 1;
    let mut index = 1;
    while index < inner_a {
        if bone_at(e, c.a_map(), signed(bone_at(e, chain_a, index))) != 0xffff {
            pair_report(e, frame, frame + 0x1d8, close, 0xabba_1c65, 0xe6);
        }
        index += 1;
    }
    let inner_b = size_b - 1;
    let mut index = 1;
    while index < inner_b {
        if bone_at(e, c.b_map(), signed(bone_at(e, chain_b, index))) != 0xffff {
            pair_report(e, frame, frame + 0x1a8, close, 0xabba_1c66, 0xef);
        }
        index += 1;
    }
    let pieces = [
        ReportPiece::Text(TEXT_CREATING_CHAIN),
        ReportPiece::Bone(bone_record(e, c.skeleton_a, start_a)),
        ReportPiece::Text(TEXT_DASH),
        ReportPiece::Bone(bone_record(e, c.skeleton_a, end_a)),
    ];
    mapping_report(e, frame, frame + 0x1e4, &pieces, 0, u32::MAX, 0xf9);

    let entry = frame + 0x1f0;
    let identity = load_bits(e, IDENTITY_QUATERNION);
    e.mem.set_u16(entry, start_a);
    store_bits(e, entry + 0x20, identity);
    store_bits(e, entry + 0x50, identity);
    e.mem.set_u16(entry + 2, end_a);
    e.mem.set_u16(entry + 4, start_b);
    e.mem.set_u16(entry + 6, end_b);
    inverse_compose(
        e,
        transform_of(c.model_a, end_a),
        transform_of(c.model_b, end_b),
        entry + 0x40,
    );
    inverse_compose(
        e,
        transform_of(c.model_a, start_a),
        transform_of(c.model_b, start_b),
        entry + 0x10,
    );
    push_chain_mapping(e, c.first + 0x14, entry);
    let identity = load_bits(e, IDENTITY_QUATERNION);
    e.mem.set_u16(entry, start_b);
    e.mem.set_u16(entry + 6, end_a);
    store_bits(e, entry + 0x20, identity);
    store_bits(e, entry + 0x50, identity);
    e.mem.set_u16(entry + 2, end_b);
    e.mem.set_u16(entry + 4, start_a);
    inverse_compose(
        e,
        transform_of(c.model_b, end_b),
        transform_of(c.model_a, end_a),
        entry + 0x40,
    );
    inverse_compose(
        e,
        transform_of(c.model_b, start_b),
        transform_of(c.model_a, start_a),
        entry + 0x10,
    );
    push_chain_mapping(e, c.second + 0x14, entry);
    let mut index = 1;
    while index < inner_a {
        let bone = bone_at(e, chain_a, index);
        set_bone_at(e, c.a_map(), signed(bone), 0xfffe);
        index += 1;
    }
    let mut index = 1;
    while index < inner_b {
        let bone = bone_at(e, chain_b, index);
        set_bone_at(e, c.b_map(), signed(bone), 0xfffe);
        index += 1;
    }
    free_chain(e, chain_b);
    free_chain(e, chain_a);
}
fn one_lanes(e: &Engine) -> [u32; 4] {
    [e.mem.u32(FLOAT_ONE); 4]
}
fn pair_report(e: &mut Engine, frame: u32, builder: u32, pieces: [u32; 4], id: u32, line: u32) {
    let [opening, start, end, close] = pieces;
    mapping_report(
        e,
        frame,
        builder,
        &[
            ReportPiece::Text(opening),
            ReportPiece::Text(start),
            ReportPiece::Text(TEXT_DASH),
            ReportPiece::Text(end),
            ReportPiece::Text(close),
        ],
        1,
        id,
        line,
    );
}
fn push_pair(e: &mut Engine, array: u32, first: u32, second: u32) {
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_BITS {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(slot, first);
    e.mem.set_u32(slot + 4, second);
}
fn push_simple_mapping(e: &mut Engine, array: u32, frame: u32) {
    make_room(e, array, 0x40);
    let slot = (e.mem.u32(array + 4) << 6).wrapping_add(e.mem.u32(array));
    if slot != 0 {
        let first = e.mem.u16(frame + 0x100);
        e.mem.set_u16(slot, first);
        let second = e.mem.u16(frame + 0x102);
        e.mem.set_u16(slot + 2, second);
        for part in [0x10, 0x20, 0x30] {
            copy_vec(e, frame + 0x100 + part, slot + part);
        }
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn quad_chain(e: &mut Engine, c: &MappingContext, quad: u32) {
    let frame = c.frame;
    let name = e.mem.u32(quad);
    let start_a = c.find(e, c.skeleton_a, name);
    let name = e.mem.u32(quad + 4);
    let end_a = c.find(e, c.skeleton_a, name);
    let name = e.mem.u32(quad + 8);
    let start_b = c.find(e, c.skeleton_b, name);
    let name = e.mem.u32(quad + 0xc);
    let end_b = c.find(e, c.skeleton_b, name);
    let names = [0, 4, 8, 0xc].map(|offset| e.mem.u32(quad + offset));
    if (start_a as i16) < 0 || (end_a as i16) < 0 {
        let pieces = [TEXT_NO_CHAIN, names[0], names[1], TEXT_NO_START_OR_END];
        pair_report(e, frame, frame + 0x180, pieces, 0xabba_a938, 0x145);
        return;
    }
    if (start_b as i16) < 0 || (end_b as i16) < 0 {
        let pieces = [TEXT_NO_CHAIN, names[2], names[3], TEXT_NO_START_OR_END];
        pair_report(e, frame, frame + 0x260, pieces, 0xabba_a938, 0x14b);
        return;
    }
    let (chain_a, chain_b) = (frame + 0xc, frame + 0x1c);
    clear_chain(e, chain_a);
    clear_chain(e, chain_b);
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2b,
            Ptr::new(c.skeleton_a),
            u32::from(start_a),
            u32::from(end_a),
            chain_a
        )
    );
    typed_call!(
        FAMILY,
        0x00cd_e3d0,
        crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_bone_chain(
            e,
            frame + 0x2a,
            Ptr::new(c.skeleton_b),
            u32::from(start_b),
            u32::from(end_b),
            chain_b
        )
    );
    let close_a = [TEXT_NO_CHAIN, names[0], names[1], TEXT_CLOSE];
    let close_b = [TEXT_NO_CHAIN, names[2], names[3], TEXT_CLOSE];
    let failure = if e.mem.u8(frame + 0x2b) == 0 {
        Some((frame + 0x190, close_a, 0xabba_1c63, 0x157))
    } else if e.mem.u8(frame + 0x2a) == 0 {
        Some((frame + 0x1c0, close_b, 0xabba_1c63, 0x15d))
    } else if e.mem.i32(chain_a + 4) < 2 {
        Some((frame + 0x1e4, close_a, 0xabba_1d64, 0x167))
    } else if e.mem.i32(chain_b + 4) < 2 {
        Some((frame + 0x1a8, close_b, 0xabba_1d64, 0x16e))
    } else {
        None
    };
    if let Some((builder, pieces, id, line)) = failure {
        pair_report(e, frame, builder, pieces, id, line);
        free_chain(e, chain_b);
        free_chain(e, chain_a);
        return;
    }
    let size_a = e.mem.i32(chain_a + 4);
    let size_b = e.mem.i32(chain_b + 4);
    let twice_a = [TEXT_NO_CHAIN, names[0], names[1], TEXT_MAPPED_TWICE];
    let mut index = 0;
    while index < size_a {
        if bone_at(e, c.a_map(), signed(bone_at(e, chain_a, index))) != 0xffff {
            pair_report(e, frame, frame + 0x1d8, twice_a, 0xabba_1d65, 0x178);
        }
        index += 1;
    }
    let twice_b = [TEXT_NO_CHAIN, names[2], names[3], TEXT_MAPPED_TWICE];
    let mut index = 0;
    while index < size_b {
        if bone_at(e, c.b_map(), signed(bone_at(e, chain_b, index))) != 0xffff {
            pair_report(e, frame, frame + 0x1b4, twice_b, 0xabba_1d66, 0x181);
        }
        index += 1;
    }
    let pieces = [
        TEXT_CREATING_CHAINS,
        TEXT_OPEN,
        names[0],
        TEXT_COMMA,
        names[1],
        TEXT_BETWEEN,
        names[2],
        TEXT_COMMA,
        names[3],
        TEXT_END,
    ]
    .map(ReportPiece::Text);
    mapping_report(e, frame, frame + 0x1cc, &pieces, 0, u32::MAX, 0x18d);
    typed_call!(
        FAMILY,
        0x00ce_5430,
        crate::havok::dispatch_ops::hkaskeletonmapperutils::makes_an_empty_chain_mapping(
            e,
            Ptr::<()>::new(frame + 0x100)
        )
    );
    typed_call!(
        FAMILY,
        0x00ce_5430,
        crate::havok::dispatch_ops::hkaskeletonmapperutils::makes_an_empty_chain_mapping(
            e,
            Ptr::<()>::new(frame + 0x1f0)
        )
    );
    let (skeleton_a, skeleton_b) = (Ptr::<()>::new(c.skeleton_a), Ptr::<()>::new(c.skeleton_b));
    let (pose_a, pose_b) = (Ptr::<()>::new(c.pose_a), Ptr::<()>::new(c.pose_b));
    let (start_a, end_a) = (u32::from(start_a), u32::from(end_a));
    let (start_b, end_b) = (u32::from(start_b), u32::from(end_b));
    typed_call!(
        FAMILY,
        0x00ce_5fe0,
        crate::havok::link_ops::hkaskeletonmapperutils::fills_a_chain_mapping(
            e,
            c.mode,
            skeleton_a,
            pose_a,
            start_a,
            end_a,
            skeleton_b,
            pose_b,
            start_b,
            end_b,
            Ptr::<()>::new(frame + 0x100)
        )
    );
    typed_call!(
        FAMILY,
        0x00ce_5fe0,
        crate::havok::link_ops::hkaskeletonmapperutils::fills_a_chain_mapping(
            e,
            c.mode,
            skeleton_b,
            pose_b,
            start_b,
            end_b,
            skeleton_a,
            pose_a,
            start_a,
            end_a,
            Ptr::<()>::new(frame + 0x1f0)
        )
    );
    push_chain_mapping(e, c.second + 0x14, frame + 0x1f0);
    push_chain_mapping(e, c.first + 0x14, frame + 0x100);
    let mut index = 0;
    while index < size_a {
        let bone = bone_at(e, chain_a, index);
        set_bone_at(e, c.a_map(), signed(bone), 0xfffe);
        index += 1;
    }
    let mut index = 0;
    while index < size_b {
        let bone = bone_at(e, chain_b, index);
        set_bone_at(e, c.b_map(), signed(bone), 0xfffe);
        index += 1;
    }
    free_chain(e, chain_b);
    free_chain(e, chain_a);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn set_bone_at(e: &mut Engine, holder: u32, index: i32, value: u16) {
    let data = e.mem.u32(holder);
    e.mem
        .set_u16(data.wrapping_add((index as u32).wrapping_mul(2)), value);
}
fn signed(bone: u16) -> i32 {
    i32::from(bone as i16)
}
fn simple_mapping(
    e: &mut Engine,
    frame: u32,
    mode: u32,
    (pose_a, bone_a): (u32, u16),
    (pose_b, bone_b): (u32, u16),
    (tolerance, scale): (f32, f32),
    start: ([u32; 4], [u32; 4]),
) {
    store_bits(e, frame + 0x110, start.0);
    let identity = load_bits(e, IDENTITY_QUATERNION);
    store_bits(e, frame + 0x120, identity);
    store_bits(e, frame + 0x130, start.1);
    e.mem.set_u16(frame + 0x100, bone_a);
    e.mem.set_u16(frame + 0x102, bone_b);
    typed_call!(FAMILY,0x00ce_5f90, crate::havok::service_ops::hkaskeletonmapperutils::hka_skeleton_mapper_utils_compute_chain_mapping(e, mode, Ptr::new(pose_a), bone_a as i16, Ptr::new(pose_b), bone_b as i16, Ptr::<()>::new(frame + 0x110), tolerance, scale));
}
const REPORT_BUFFER: u32 = 0x270;
const REPORT_FILE: u32 = 0x010c_bab0;
const TEXT_BETWEEN: u32 = 0x010c_bc38;
const TEXT_COMMA: u32 = 0x0101_2630;
const TEXT_CREATING_CHAIN: u32 = 0x010c_bc68;
const TEXT_CREATING_CHAINS: u32 = 0x010c_bc20;
const TEXT_DASH: u32 = 0x0108_1aa8;
const TEXT_END: u32 = 0x010c_bc40;
const TEXT_MAPPED_TWICE: u32 = 0x010c_bc44;
const TEXT_NO_CHAIN: u32 = 0x010c_bca4;
const TEXT_NO_END: u32 = 0x010c_bc78;
const TEXT_NO_START: u32 = 0x010c_bcbc;
const TEXT_NO_START_OR_END: u32 = 0x010c_bc00;
const TEXT_OPEN: u32 = 0x010c_bc34;
fn free_chain(e: &mut Engine, array: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_BITS).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn inverse_compose(e: &mut Engine, a: u32, b: u32, out: u32) {
    let bias = load_vec(e, ROTATION_BIAS);
    let translation = load_vec(e, a);
    let rotation = load_vec(e, a + 0x10);
    let scale = load_vec(e, a + 0x20);
    let forward = sub(
        mul(
            shufps(translation, translation, 0xc9),
            shufps(rotation, rotation, 0xd2),
        ),
        mul(
            shufps(translation, translation, 0xd2),
            shufps(rotation, rotation, 0xc9),
        ),
    );
    let moved = rotate_twice(forward, translation, rotation, bias);
    let negated = xor_bits(moved, load_bits(e, SIGN_MASK));
    let conjugate = xor_bits(load_vec(e, a + 0x10), load_bits(e, CONJUGATE_MASK));
    let ones = load_vec(e, ONES);
    let reciprocal_input = shufps(scale, unpckhps(scale, ones), 0xc4);
    let inverse_scale = and_bits(
        reciprocal_input.map(refined_reciprocal),
        load_bits(e, XYZ_MASK),
    );
    let b_translation = load_vec(e, b);
    let backward = rotate_twice(
        cross(conjugate, b_translation),
        b_translation,
        conjugate,
        bias,
    );
    store_vec(e, out, add_lanes(backward, negated));
    e.with_stack(0x10, |e, copy| {
        store_vec(e, copy.addr(), conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(out + 0x10),
                Ptr::new(copy.addr()),
                Ptr::new(b + 0x10)
            )
        );
    });
    let b_scale = load_vec(e, b + 0x20);
    store_vec(e, out + 0x20, mul(b_scale, inverse_scale));
}
fn make_room(e: &mut Engine, array: u32, size: u32) {
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_BITS {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), size as i32)
        );
    }
}
fn push_chain_mapping(e: &mut Engine, array: u32, entry: u32) {
    make_room(e, array, 0x70);
    let slot = e
        .mem
        .u32(array + 4)
        .wrapping_mul(0x70)
        .wrapping_add(e.mem.u32(array));
    if slot != 0 {
        typed_call!(FAMILY,0x00ce_4a50, crate::havok::state_ops::hkaskeletonmapper::a_chain_mapping_is_copied_except_the_dwords_at_eight(e, Ptr::new(slot), Ptr::new(entry)));
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn transform_of(base: u32, bone: u16) -> u32 {
    base.wrapping_add((signed(bone) as u32).wrapping_mul(0x30))
}
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const ROTATION_BIAS: u32 = 0x010c_71e0;
const XYZ_MASK: u32 = 0x010c_4c10;
fn and_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}
fn rotate_twice(cross_term: Vec4, v: Vec4, q: Vec4, bias: Vec4) -> Vec4 {
    let dot = sum3(mul(q, v));
    let w = splat(q, 3);
    let weighted = add_lanes(mul(w, w), bias);
    let r = add_lanes(
        mul(cross_term, w),
        add_lanes(mul(weighted, v), mul([dot; 4], q)),
    );
    add_lanes(r, r)
}
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
const ONES: u32 = 0x010c_7170;
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00ce55d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn scale_mapping_by_bone_length(
    e: &mut Engine,
    parameters: Ptr,
    _unused_1: u32,
    bones_a: Ptr,
    index_a: u32,
    bones_b: Ptr,
    index_b: u32,
    out_a: Ptr,
    out_b: Ptr,
) {
    store_identity_transform(e, out_a.addr());
    store_identity_transform(e, out_b.addr());
    let params = parameters.addr();
    let mode = e.mem.u32(params);
    let lengths = match mode {
        0 => Some(e.with_stack(0x40, |e, block| {
            let at = block.addr();
            typed_call!(FAMILY,0x00ce_5560, crate::havok::vector_ops::support_90_scales_the_named_vectors_of_both_record_arrays::bounds_are_folded_lane_by_lane(e, bones_a, index_a as i32, Ptr::new(at + 0x10), Ptr::new(at)));
            typed_call!(FAMILY,0x00ce_5560, crate::havok::vector_ops::support_90_scales_the_named_vectors_of_both_record_arrays::bounds_are_folded_lane_by_lane(e, bones_b, index_b as i32, Ptr::new(at + 0x30), Ptr::new(at + 0x20)));
            let first = sub(load_vec(e, at), load_vec(e, at + 0x10));
            let second = sub(load_vec(e, at + 0x20), load_vec(e, at + 0x30));
            (length_of(first), length_of(second))
        })),
        1 => {
            let slot_a = e.mem.u32(params + 4).wrapping_mul(0x30);
            let slot_b = e.mem.u32(params + 8).wrapping_mul(0x30);
            let first = load_vec(e, bones_a.addr().wrapping_add(slot_a));
            let second = load_vec(e, bones_b.addr().wrapping_add(slot_b));
            Some((length_of(first), length_of(second)))
        }
        _ => None,
    };
    let c = f64::from(x87_quiet(e.mem.f32(params + 0xc)));
    let d = f64::from(x87_quiet(e.mem.f32(params + 0x10)));
    let (scale_a, scale_b) = match lengths {
        Some((first, second)) => {
            let first = f64::from(x87_quiet(first));
            let second = f64::from(x87_quiet(second));
            (
                crate::native::to_float(second / first * d / c),
                crate::native::to_float(first / second * c / d),
            )
        }
        None => (
            crate::native::to_float(d / c),
            crate::native::to_float(c / d),
        ),
    };
    store_bits(e, out_a.addr() + 0x20, [scale_a.to_bits(); 4]);
    store_bits(e, out_b.addr() + 0x20, [scale_b.to_bits(); 4]);
}

// Typed from 00ce61c0
pub fn hka_skeleton_mapper_utils_create_mapping(
    e: &mut Engine,
    params: Ptr,
    mapping_a: Ptr,
    mapping_b: Ptr,
) {
    let (source, out_a, out_b) = (params.addr(), mapping_a.addr(), mapping_b.addr());
    e.with_stack(CREATE_FRAME_SIZE, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        create_mapping_in_frame(e, frame, source, out_a, out_b);
    });
}
#[derive(Clone, Copy)]
enum ReportPiece {
    Text(u32),
    Bone(u32),
}
impl MappingContext {
    fn a_map(&self) -> u32 {
        self.frame + 0x80
    }

    fn b_map(&self) -> u32 {
        self.frame + 0x90
    }

    fn compare(&self, e: &Engine) -> u32 {
        e.mem.u32(self.local + 8)
    }

    /// `findBoneWithName` in `skeleton` with the compare of the parameters.
    fn find(&self, e: &mut Engine, skeleton: u32, name: u32) -> u16 {
        let compare = self.compare(e);
        typed_call!(
            FAMILY,
            0x00cd_d390,
            crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(
                e,
                Ptr::new(skeleton),
                name,
                compare
            )
        )
        .to_le_bytes()[..2]
            .try_into()
            .map(u16::from_le_bytes)
            .unwrap()
    }
}
