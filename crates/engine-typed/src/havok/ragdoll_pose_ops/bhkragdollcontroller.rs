use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABS_MASK: u32 = 0x0101_7d10;
const HEIGHT_LIMIT: u32 = 0x0101_8a90;
const HEIGHT_SHIFT: u32 = 0x0101_1590;
type Lanes = [f32; 4];
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const NO_HIT_FRACTION: u32 = 0x0101_2054;
const ONE_VECTOR: u32 = 0x010e_c7f0;
const RAY_OUTPUT_VECTOR: u32 = 0x0126_7e30;
const RAY_TOLERANCE: u32 = 0x0101_3ea4;
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
const VECTOR_FILL: u32 = 0x0101_1d78;
const VECTOR_THIRD: u32 = 0x0101_2068;
const WORLD_CAST_RAY: u32 = 0x00cc_26c0;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn advance_ray_cache(e: &mut Engine, base: u32, hit: u32, found: bool) {
    let index = e.mem.u16(base + 0x238);
    e.mem.set_u16(base + 0x238, index.wrapping_add(1));
    e.mem.set_u8(hit, u8::from(found));
}
fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn ray_cache_record(e: &Engine, base: u32) -> u32 {
    let element = u32::from(e.mem.u16(base + 0x23a)).wrapping_mul(0xd0);
    let record = u32::from(e.mem.u16(base + 0x238)) << 6;
    e.mem
        .u32(base + 0x22c)
        .wrapping_add(record.wrapping_add(element))
}
fn ray_world(e: &Engine, base: u32) -> u32 {
    let list = e.mem.u32(base + 0x48);
    if list == 0 {
        return 0;
    }
    let entries = e.mem.u32(list + 8);
    let first = e.mem.u32(entries);
    if first == 0 {
        return 0;
    }
    let inner = e.mem.u32(first + 8);
    if inner == 0 {
        return 0;
    }
    e.mem.u32(inner + 0x350)
}
fn refined_normal(e: &Engine, vector: Lanes) -> Lanes {
    let sum = dot_xyz(mulps(vector, vector));
    let fill = e.mem.f32(VECTOR_FILL);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    mulps([scale; 4], vector)
}
fn root_bone_transform(e: &mut Engine, pose: u32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags) & 2 == 0 {
        e.mem.u32(pose + 0x10)
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                0u32 as i32
            )
        )
    }
}
fn rotate_lanes(vector: Lanes, quaternion: Lanes, half: Lanes, negated_cross: bool) -> Lanes {
    let dot = dot_xyz(mulps(vector, quaternion));
    let forward = mulps(
        shufps(vector, vector, 0xc9),
        shufps(quaternion, quaternion, 0xd2),
    );
    let backward = mulps(
        shufps(vector, vector, 0xd2),
        shufps(quaternion, quaternion, 0xc9),
    );
    let cross = if negated_cross {
        subps(backward, forward)
    } else {
        subps(forward, backward)
    };
    let w = shufps(quaternion, quaternion, 0xff);
    let by_w = mulps(cross, w);
    let scaled = mulps(addps(mulps(w, w), half), vector);
    let along = mulps([dot; 4], quaternion);
    let sum = addps(scaled, along);
    let total = addps(by_w, sum);
    addps(total, total)
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn shufps(destination: Lanes, source: Lanes, selector: u8) -> Lanes {
    let pick = |lanes: Lanes, shift: u8| lanes[usize::from((selector >> shift) & 3)];
    [
        pick(destination, 0),
        pick(destination, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}
const CAST_TYPED: u32 = 0x0065_3270;
const CRT_COSINE: u32 = 0x00ec_9f70;
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
const SETTING_FOOT_A: u32 = 0x0126_7d98;
const SETTING_FOOT_B: u32 = 0x0126_7de0;
const TYPE_THIRD: u32 = 0x0126_864c;
fn find_object_by_name(e: &mut Engine, world: u32, name: u32) -> u32 {
    let copy = if name == 0 {
        e.mem.u32(NULL_STRING)
    } else {
        e.call(STRING_COPY, &args![name]).u32()
    };
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, copy);
        let found = e.call(GET_OBJECT_BY_NAME, &args![world, local, 1u32]).u32();
        let held = e.mem.u32(local);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_sub(8)]);
        }
        found
    })
}
fn first_child(e: &mut Engine, node: u32) -> u32 {
    let group = e.vcall(node, 0xc, &args![]).u32();
    if group != 0 && e.mem.u16(node + 0xa6) != 0 {
        let children = e.mem.u32(node + 0xa0);
        e.mem.u32(children)
    } else {
        0
    }
}
fn foot_shape(e: &mut Engine, address: u32) -> u32 {
    let object = e.mem.u32(address);
    let cast = e.call(CAST_TYPED, &args![TYPE_FIRST, object]).u32();
    if cast != 0 {
        let holder = e.call(CAPSULE_HOLDER, &args![cast]).u32();
        return e.mem.u32(holder + 4);
    }
    let object = e.mem.u32(address);
    let cast = e.call(CAST_TYPED, &args![TYPE_SECOND, object]).u32();
    if cast != 0 {
        let holder = e.call(CAPSULE_HOLDER, &args![cast]).u32();
        let inner = e.mem.u32(holder + 4);
        let shape = if inner != 0 {
            e.mem.u32(inner + 0xc)
        } else {
            0
        };
        if shape != 0 && e.vcall(shape, 0x20, &args![]).u32() == 2 {
            return shape;
        }
    }
    0
}
fn foot_shape_address(e: &mut Engine, node: u32) -> u32 {
    let object = e.mem.u32(node + 0x1c);
    if object == 0 {
        return 0;
    }
    let cast = e.call(CAST_OBJECT, &args![object, 0x0120_43f8u32]).u32();
    if cast == 0 {
        return 0;
    }
    let inner = e.mem.u32(cast + 0x10);
    if inner == 0 {
        return 0;
    }
    inner + 0x14
}
const CAPSULE_HOLDER: u32 = 0x005e_4ab0;
const CAST_OBJECT: u32 = 0x0065_3290;
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NULL_STRING: u32 = 0x0109_b220;
const STRING_COPY: u32 = 0x00a5_b690;
const TYPE_FIRST: u32 = 0x0126_831c;
const TYPE_SECOND: u32 = 0x0126_8310;
const AXIS_MINUS_ONE: u32 = 0x0101_2054;
const AXIS_ONE: u32 = 0x0101_2068;
const AXIS_ZERO: u32 = 0x0101_1d78;
fn compose_with_parent(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    let flags = e.mem.u32(pose + 0x1c);
    let parent_index = i32::from(parent as i16) as u32;
    let transform = if e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 2 == 0 {
        local.wrapping_add(parent_index.wrapping_mul(0x30))
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                parent_index as i32
            )
        )
    };
    let translation = load4(e, transform);
    let rotation = load4(e, transform + 0x10);
    let parent_scale = load4(e, transform + 0x20);
    let doubled = rotate_lanes(translation, rotation, constants.half, false);
    let negated = xorps(doubled, constants.sign);
    let rotation = load4(e, transform + 0x10);
    let conjugate = xorps(rotation, constants.sign_xyz);
    let output = e.mem.u32(pose + 4) + offset;
    let inverse = reciprocal_scale(parent_scale, constants.ones, constants.mask_xyz);
    let local_translation = load4(e, local + offset);
    let result = rotate_lanes(local_translation, conjugate, constants.half, true);
    store4(e, output, addps(result, negated));
    e.with_stack(0x10, |e, quaternion| {
        let quaternion = quaternion.addr();
        store4(e, quaternion, conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(output + 0x10),
                Ptr::new(quaternion),
                Ptr::new(local + offset + 0x10)
            )
        );
    });
    let local_scale = load4(e, local + offset + 0x20);
    store4(e, output + 0x20, mulps(local_scale, inverse));
}
fn load_pose_constants(e: &Engine) -> PoseConstants {
    PoseConstants {
        half: load4(e, NEG_HALF_LANES),
        ones: load4(e, ONE_LANES),
        sign: load4(e, SIGN_LANES),
        sign_xyz: load4(e, SIGN_XYZ_LANES),
        mask_xyz: load4(e, MASK_XYZ_LANES),
    }
}
fn quarter_turn_minus_arc_cosine(e: &mut Engine, dot: f32) -> u32 {
    let loaded = x87_load32(dot.to_bits());
    let angle = store_float(e.call(CRT_ARC_COSINE, &args![loaded]).f64());
    store_float(rounded(e.mem.f64(QUARTER_TURN) - x87_load32(angle)))
}
fn target_bone_transform(e: &mut Engine, base: u32) -> u32 {
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(transforms)
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                bone as i32
            )
        )
    }
}
const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const ONE_LANES: u32 = 0x010c_7170;
struct PoseConstants {
    half: Lanes,
    ones: Lanes,
    sign: Lanes,
    sign_xyz: Lanes,
    mask_xyz: Lanes,
}
const QUARTER_TURN: u32 = 0x0103_0f38;
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
fn reciprocal_scale(scale: Lanes, ones: Lanes, mask: Lanes) -> Lanes {
    let unpacked = unpckhps(scale, ones);
    let divisor = shufps(scale, unpacked, 0xc4);
    let estimate = rcpps(divisor);
    let product = mulps(mulps(estimate, divisor), estimate);
    andps(subps(addps(estimate, estimate), product), mask)
}
fn xorps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane].to_bits()))
}
fn rcpps(a: Lanes) -> Lanes {
    a.map(engine_core::estimate::rcp)
}
fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
// Typed from 00c77460
pub fn bhk_ragdoll_controller_cast_ray(
    e: &mut Engine,
    this: Ptr,
    hit: u32,
    from: u32,
    to: u32,
    fraction: u32,
    normal: u32,
) -> u32 {
    let base = this.addr();
    let no_hit = x87_quiet(e.mem.f32(NO_HIT_FRACTION));
    let record = ray_cache_record(e, base);
    let cached = e.mem.f32(record + 0x40);
    let mut found = false;
    let mut reuse = false;
    if f64::from(no_hit) != f64::from(cached) {
        let tolerance = e.mem.f32(RAY_TOLERANCE);
        let mask = load4(e, ABS_MASK);
        let within = |a: Lanes, b: Lanes| {
            andps(subps(a, b), mask)[..3]
                .iter()
                .all(|&lane| lane <= tolerance)
        };
        let cached_from = load4(e, record + 0x10);
        let start = load4(e, from);
        if within(cached_from, start) {
            let cached_to = load4(e, record + 0x20);
            let end = load4(e, to);
            if within(cached_to, end) {
                reuse = true;
            }
        }
    }
    if reuse {
        copy16(e, record + 0x30, normal);
        let fraction_cached = e.mem.f32(record + 0x40);
        let cached_from = load4(e, record + 0x10);
        let cached_to = load4(e, record + 0x20);
        let ones = load4(e, ONE_VECTOR);
        let along = [fraction_cached; 4];
        let point = addps(
            mulps(subps(ones, along), cached_from),
            mulps(cached_to, along),
        );
        let start_height = x87_quiet(e.mem.f32(from + 8));
        let numerator = f64::from(start_height) - f64::from(point[2]);
        let start_height = x87_quiet(e.mem.f32(from + 8));
        let denominator = f64::from(start_height) - f64::from(e.mem.f32(to + 8));
        e.mem
            .set_f32(fraction, crate::native::to_float(numerator / denominator));
        found = true;
    } else {
        e.call(
            SET_MULTI_LAYER_COLLISION,
            &args![0x27u32, 0x2002_200eu32, 0u32],
        );
        let filter = (e.mem.u32(base + 0x5c) << 16) | 0x27;
        let start = load4(e, from);
        let end = load4(e, to);
        let cast = e.with_stack(0x1a4, |e, frame| {
            let frame = frame.addr();
            if e.mem.u8(base + 0x224) == 0 {
                e.mem.set_f32(frame + 0xd0, 1.0);
                copy16(e, RAY_OUTPUT_VECTOR, frame + 0x120);
                e.mem.set_u8(frame + 0xb0, 0);
                e.mem.set_u32(frame + 0xd4, 0xffff_ffff);
                e.mem.set_u32(frame + 0x100, 0);
                e.mem.set_u32(frame + 0xe0, 0xffff_ffff);
                e.mem.set_u32(frame + 0x110, 0);
                for offset in [0x130, 0x134, 0x138] {
                    e.mem.set_u32(frame + offset, 0);
                }
                e.mem.set_u8(frame + 0x13c, 0);
                e.mem.set_u32(frame + 0xb4, filter);
                store4(e, frame + 0x90, start);
                store4(e, frame + 0xa0, end);
                let world = ray_world(e, base);
                let answer = e.vcall(world, 0xc8, &args![frame + 0x90]).u32();
                (answer.to_le_bytes()[0] != 0)
                    .then(|| (load4(e, frame + 0xc0), e.mem.f32(frame + 0xd0)))
            } else {
                let caster = e.mem.u32(base + 0x90);
                if caster == 0 {
                    return None;
                }
                e.mem.set_u32(frame + 0x84, filter);
                e.mem.set_f32(frame + 0x150, 1.0);
                e.mem.set_u32(frame + 0x154, 0xffff_ffff);
                e.mem.set_u32(frame + 0x160, 0xffff_ffff);
                e.mem.set_u8(frame + 0x80, 0);
                e.mem.set_u32(frame + 0x180, 0);
                e.mem.set_u32(frame + 0x190, 0);
                store4(e, frame + 0x60, start);
                store4(e, frame + 0x70, end);
                e.call(WORLD_CAST_RAY, &args![caster, frame + 0x60, frame + 0x140]);
                (e.mem.u32(frame + 0x190) != 0)
                    .then(|| (load4(e, frame + 0x140), e.mem.f32(frame + 0x150)))
            }
        });
        if let Some((vector, hit_fraction)) = cast {
            e.mem.set_f32(fraction, x87_quiet(hit_fraction));
            let unit = refined_normal(e, vector);
            store4(e, normal, unit);
            found = true;
        }
    }
    if !found {
        let record = ray_cache_record(e, base);
        let next = record + 0x40;
        e.mem
            .set_u32(next, x87_quiet_bits(e.mem.u32(NO_HIT_FRACTION)));
        advance_ray_cache(e, base, hit, found);
        return hit;
    }
    let along = [x87_quiet(e.mem.f32(fraction)); 4];
    let ones = load4(e, ONE_VECTOR);
    let start = load4(e, from);
    let end = load4(e, to);
    let point = addps(mulps(subps(ones, along), start), mulps(end, along));
    let pose = e.mem.u32(base + 0x88);
    let root = root_bone_transform(e, pose);
    let transformed = e.with_stack(0x10, |e, result| {
        let result = result.addr();
        typed_call!(FAMILY,0x00c7_f7a0, crate::havok::conversion_ops::hkvector4::with_the_identity_rotation_scales_and_translates(e, Ptr::new(result), Ptr::new(base + 0x10), Ptr::new(root)));
        e.mem.u32(result + 8)
    });
    let vector_bits = [
        e.mem.u32(VECTOR_FILL),
        e.mem.u32(VECTOR_FILL),
        e.mem.u32(VECTOR_THIRD),
        e.mem.u32(VECTOR_FILL),
    ];
    let vector = vector_bits.map(f32::from_bits);
    let pose = e.mem.u32(base + 0x88);
    let root = root_bone_transform(e, pose);
    let rotation = load4(e, root + 0x10);
    let half = load4(e, NEG_HALF_LANES);
    let rotated = rotate_lanes(vector, rotation, half, true);
    if e.mem.u32(base + 0x230) == 2 {
        let height = x87_quiet(rotated[2]).abs();
        let limit = e.mem.f64(HEIGHT_LIMIT);
        if f64::from(height) > limit {
            let point_height = x87_quiet(point[2]);
            let reference = x87_quiet(f32::from_bits(transformed));
            let shift = e.mem.f64(HEIGHT_SHIFT);
            let lowered = f64::from(reference) - shift;
            if lowered < f64::from(point_height) {
                let start_height = f64::from(x87_quiet(e.mem.f32(from + 8)));
                let numerator = (start_height - f64::from(point_height)) + shift;
                let start_height = f64::from(x87_quiet(e.mem.f32(from + 8)));
                let denominator = start_height - f64::from(e.mem.f32(to + 8));
                e.mem
                    .set_f32(fraction, crate::native::to_float(numerator / denominator));
            }
        }
    }
    if e.mem.u8(base + 0x240) == 0 {
        for (lane, bits) in vector_bits.into_iter().enumerate() {
            e.mem.set_u32(
                normal + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
    let record = ray_cache_record(e, base);
    copy16(e, from, record + 0x10);
    let record = ray_cache_record(e, base);
    copy16(e, to, record + 0x20);
    let record = ray_cache_record(e, base);
    copy16(e, normal, record + 0x30);
    let next = ray_cache_record(e, base) + 0x40;
    e.mem.set_u32(next, x87_quiet_bits(e.mem.u32(fraction)));
    advance_ray_cache(e, base, hit, found);
    hit
}

// Typed from 00c77ac0
pub fn resolve_leg_bones(e: &mut Engine, this: Ptr, record: u32, setup: u32) -> bool {
    let base = this.addr();
    let names = e.mem.u32(setup + 4);
    let name = e.mem.u32(names);
    let world = e.mem.u32(base + 0x58);
    let top = find_object_by_name(e, world, name);
    let mut second = 0;
    if top != 0 {
        second = first_child(e, top);
    }
    let mut third = 0;
    if second != 0 {
        third = first_child(e, second);
    }
    if top == 0 || second == 0 || third == 0 {
        return false;
    }
    let info_top = typed_call!(FAMILY,0x00c7_5180, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_capsule_bone_shape_info(e, top));
    let info_second = typed_call!(FAMILY,0x00c7_5180, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_capsule_bone_shape_info(e, second));
    let info_third = typed_call!(FAMILY,0x00c7_5180, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_capsule_bone_shape_info(e, third));
    let first_address = foot_shape_address(e, second);
    let second_address = foot_shape_address(e, third);
    if info_top == 0
        || info_second == 0
        || info_third == 0
        || first_address == 0
        || second_address == 0
    {
        return false;
    }
    let shape = foot_shape(e, first_address);
    if shape == 0 {
        return false;
    }
    let to_degrees = e.mem.f64(0x0102_f248);
    let ninety = e.mem.f64(0x0106_6808);
    let ten = e.mem.f64(0x0102_0758);
    let to_radians = e.mem.f64(0x0102_3128);
    let twenty = e.mem.f64(0x0102_fc70);
    let upper = x87_quiet(e.mem.f32(shape + 0xc8));
    let angle = crate::native::to_float((ninety - f64::from(upper) * to_degrees) - ten);
    let angle = crate::native::to_float(f64::from(angle) * to_radians);
    let first_cosine = e.call(CRT_COSINE, &args![f64::from(angle)]).f32();
    let lower = x87_quiet(e.mem.f32(shape + 0xc4));
    let angle = crate::native::to_float((f64::from(lower) * to_degrees + ninety) - twenty);
    let angle = crate::native::to_float(f64::from(angle) * to_radians);
    let second_cosine = e.call(CRT_COSINE, &args![f64::from(angle)]).f32();
    let first_vector = load4(e, shape + 0x20);
    let other = foot_shape(e, second_address);
    let second_vector = if other != 0 {
        load4(e, other + 0x50)
    } else {
        let object = e.mem.u32(second_address);
        let cast = e.call(CAST_TYPED, &args![TYPE_THIRD, object]).u32();
        let holder = if cast != 0 {
            let answer = typed_call!(FAMILY,0x00c7_47b0, crate::havok::dispatch_ops::bhkragdollcontroller::answers_the_slot_result_minus_four_or_zero(e, Ptr::new(cast)));
            e.mem.u32(answer + 4)
        } else {
            0
        };
        if holder == 0 {
            return false;
        }
        load4(e, holder + 0x20)
    };
    let from = load4(e, info_third + 0x10);
    let to = load4(e, info_third + 0x20);
    let difference = subps(from, to);
    let setting = e.call(SETTING_FLOAT_POINTER, &args![SETTING_FOOT_A]).u32();
    let setting_value = x87_quiet(e.mem.f32(setting));
    let offset =
        crate::native::to_float(f64::from(setting_value) + f64::from(x87_quiet(second_vector[0])));
    store4(e, record + 0x10, first_vector);
    let vector = load4(e, record + 0x10);
    let unit = refined_normal(e, vector);
    store4(e, record + 0x10, unit);
    let squares = mulps(difference, difference);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let limit = x87_quiet(e.mem.f32(0x0101_6248));
    let kept = if f64::from(limit) > f64::from(length) {
        [0.0f32; 4]
    } else {
        difference
    };
    store4(e, record + 0x20, kept);
    let setting = e.call(SETTING_FLOAT_POINTER, &args![SETTING_FOOT_B]).u32();
    let value = x87_quiet(e.mem.f32(setting));
    e.mem.set_f32(record + 0x60, -value);
    let spread = f64::from(x87_quiet(e.mem.f32(info_second + 0x10)))
        - f64::from(x87_quiet(e.mem.f32(info_second + 0x20)));
    let position = f64::from(x87_quiet(e.mem.f32(info_third + 0x10)));
    let doubled = e.mem.f64(0x0101_1590);
    let total = (position * doubled + spread) + f64::from(offset);
    let stored = crate::native::to_float(total);
    e.mem.set_f32(record + 0x5c, stored);
    let position_bits = x87_quiet_bits(e.mem.u32(info_third + 0x10));
    e.mem.set_u32(record + 0x54, position_bits);
    let product = doubled * f64::from(offset);
    e.mem.set_f32(
        record + 0x58,
        crate::native::to_float(f64::from(stored) - product),
    );
    e.mem.set_f32(record + 0x64, -first_cosine);
    e.mem.set_f32(record + 0x68, second_cosine);
    true
}

// Typed from 00c7aa60
pub fn bhk_ragdoll_controller_do_look_at_ik(e: &mut Engine, this: Ptr, transform: u32) {
    let base = this.addr();
    typed_call!(FAMILY,0x00c7_8160, crate::havok::conversion_ops::bhkragdollcontroller::bhk_ragdoll_controller_adjust_current_target(e, Ptr::new(base)));
    if e.mem.u8(base + 0x181) != 0 || e.mem.u8(base + 0x190) == 0 {
        e.mem.set_u32(base + 0x194, 1);
        typed_call!(FAMILY,0x00c7_8610, crate::havok::conversion_ops::bhkragdollcontroller::the_solver_gets_the_axis_the_target_and_the_bone_info(e, Ptr::new(base), 1u32, transform));
    }
    let pose = e.mem.u32(base + 0x88);
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let kept = typed_call!(FAMILY,0x00cd_ad80, crate::havok::object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(e, Ptr::new(pose), bone as i32, 1u32));
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(kept + 0x10),
            Ptr::new(kept + 0x10),
            Ptr::new(base + 0xc0)
        )
    );
    let root = i32::from(e.mem.u16(base + 0x144) as i16);
    let pose = e.mem.u32(base + 0x88);
    let skeleton = e.mem.u32(pose);
    let count = e.mem.i32(skeleton + 0x1c);
    let flag_of = |e: &Engine, bone: i32| {
        e.mem
            .u32(pose + 0x1c)
            .wrapping_add((bone as u32).wrapping_mul(4))
    };
    let root_flag = flag_of(e, root);
    e.mem.set_u32(root_flag, e.mem.u32(root_flag) | 4);
    let constants = load_pose_constants(e);
    let mut bone = root.wrapping_add(1);
    if bone < count {
        let mut offset = (bone as u32).wrapping_mul(0x30);
        loop {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e
                .mem
                .u16(parents.wrapping_add((bone as u32).wrapping_mul(2)));
            if parent != 0xffff && e.mem.u8(flag_of(e, i32::from(parent as i16))) & 4 != 0 {
                if e.mem.u8(flag_of(e, bone)) & 1 != 0 {
                    let local = e.mem.u32(pose + 0x10);
                    if parent == 0xffff {
                        // Unreachable (the test above already skipped a parent of -1), but in
                        // the exe: the local entry is copied as it is.
                        let output = e.mem.u32(pose + 4).wrapping_add(offset);
                        for part in [0, 0x10, 0x20] {
                            copy16(e, local.wrapping_add(offset) + part, output + part);
                        }
                    } else {
                        compose_with_parent(e, pose, parent, &constants, local, offset);
                    }
                    let flag = flag_of(e, bone);
                    e.mem.set_u32(flag, e.mem.u32(flag) & 0xffff_fffe);
                }
                let flag = flag_of(e, bone);
                e.mem.set_u32(flag, e.mem.u32(flag) | 4);
                e.mem.set_u8(pose + 0x28, 0);
            }
            offset = offset.wrapping_add(0x30);
            bone = bone.wrapping_add(1);
            if bone >= count {
                break;
            }
        }
    }
    let mut later = root.wrapping_add(1);
    while later < count {
        let flag = flag_of(e, later);
        let word = e.mem.u32(flag);
        if word & 4 != 0 {
            e.mem.set_u32(flag, (word & 0xffff_fffb) | 2);
        }
        later = later.wrapping_add(1);
    }
    let entry = (root as u32)
        .wrapping_mul(0x30)
        .wrapping_add(e.mem.u32(pose + 0x10));
    for part in [0, 0x10, 0x20] {
        copy16(e, kept + part, entry + part);
    }
    let flag = flag_of(e, root);
    e.mem.set_u32(flag, 1);
    e.mem.set_u8(pose + 0x29, 0);
    if e.mem.u8(base + 0x190) == 0 {
        return;
    }
    let model = target_bone_transform(e, base);
    let moved = e.with_stack(0x30, |e, composed| {
        let composed = composed.addr();
        let rotated = rotate_lanes(
            load4(e, model),
            load4(e, transform + 0x10),
            constants.half,
            true,
        );
        store4(e, composed, addps(rotated, load4(e, transform)));
        typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(composed + 0x10), Ptr::new(transform + 0x10), Ptr::new(model + 0x10)));
        let scale = mulps(load4(e, transform + 0x20), load4(e, model + 0x20));
        store4(e, composed + 0x20, scale);
        typed_call!(FAMILY,0x00c7_8610, crate::havok::conversion_ops::bhkragdollcontroller::the_solver_gets_the_axis_the_target_and_the_bone_info(e, Ptr::new(base), 0u32, composed)) as u8 != 0
    });
    let looking = moved || e.mem.u32(base + 0x194) != 0;
    let (zero, one, minus_one) = (
        f32::from_bits(e.mem.u32(AXIS_ZERO)),
        f32::from_bits(e.mem.u32(AXIS_ONE)),
        f32::from_bits(e.mem.u32(AXIS_MINUS_ONE)),
    );
    e.mem.set_u8(base + 0x181, u8::from(looking));
    let forward = [one, zero, zero, zero];
    let up = [zero, one, zero, zero];
    let down = [zero, zero, minus_one, zero];
    let other_pose = e.mem.u32(base + 0x54);
    let other_flags = e.mem.u32(other_pose + 0x1c);
    let bone_one = if e.mem.u8(other_flags + 4) & 2 == 0 {
        e.mem.u32(other_pose + 0x10) + 0x30
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(other_pose),
                1u32 as i32
            )
        )
    };
    let axis = rotate_lanes(up, load4(e, bone_one + 0x10), constants.half, true);
    let first = quarter_turn_minus_arc_cosine(e, dot_xyz(mulps(axis, down)));
    e.mem.set_u32(base + 0x19c, store_float(x87_load32(first)));
    let second = quarter_turn_minus_arc_cosine(e, dot_xyz(mulps(axis, forward)));
    e.mem.set_u32(base + 0x1a0, store_float(x87_load32(second)));
    // `FABS`, `FSTP`, `FLD` and `FCOMPP` against the limit: only an ordered "limit below the
    // angle" sets the byte.
    let second_size = store_float(x87_load32(second).abs());
    if x87_load32(e.mem.u32(base + 0x138)) < x87_load32(second_size) {
        e.mem.set_u8(base + 0x181, 1);
    }
    let first_size = store_float(x87_load32(first).abs());
    if x87_load32(e.mem.u32(base + 0x134)) < x87_load32(first_size) {
        e.mem.set_u8(base + 0x181, 1);
    }
    let other_pose = e.mem.u32(base + 0x54);
    typed_call!(
        FAMILY,
        0x00cd_a110,
        crate::havok::object_ops::hkapose::hka_pose_set_to_reference_pose(e, Ptr::new(other_pose))
    );
}

// Typed from 00c7d810
pub fn bhk_ragdoll_controller_sync_ragdoll_to_3d(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    e.with_stack(0x34, |e, record_ptr| {
        let record = record_ptr.addr();
        for index in 0..13 {
            let value = e.mem.u32(world + 0x68 + 4 * index);
            e.mem.set_u32(record + 4 * index, value);
        }
        e.with_stack(0x24, |e, result| {
            let product = e
                .call(MATRIX_MULTIPLY, &args![base + 0x60, result, record])
                .u32();
            for index in 0..9 {
                let value = e.mem.u32(product + 4 * index);
                e.mem.set_u32(record + 4 * index, value);
            }
        });
        e.mem.set_f32(record + 0x30, 1.0);
        typed_call!(
            FAMILY,
            0x00c7_4dd0,
            crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                e,
                Ptr::<()>::new(base + 0x10),
                Ptr::new(record)
            )
        );
    });
    typed_call!(FAMILY,0x00c7_9680, crate::havok::service_ops::bhkragdollcontroller::bhk_ragdoll_controller_get_sg_pose_local_space(e, this));
    let saved = e.mem.u32(base + 0xc);
    e.mem.set_u32(base + 0xc, 1);
    typed_call!(FAMILY,0x00c7_d030, crate::havok::link_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_ragdoll_rigid_bodies(e, this, 0));
    e.mem.set_u32(base + 0xc, saved);
    let controller = e.mem.u32(base + 0x4c);
    if controller != 0 {
        typed_call!(FAMILY,0x00cd_b3e0, crate::havok::object_ops::hkaragdollrigidbodycontroller::hka_ragdoll_rigid_body_controller_reinitialize(e, Ptr::new(controller)));
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
