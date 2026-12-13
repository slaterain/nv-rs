fn low_half(word: u32) -> u16 {
    u16::from_le_bytes(word.to_le_bytes()[..2].try_into().unwrap())
}
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const SCALE_FACTOR: u32 = 0x0126_7c20;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMCPY: u32 = 0x00cb_1260;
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
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
type Lanes = [f32; 4];
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const ONE_LANES: u32 = 0x010c_7170;
struct PoseConstants {
    half: Lanes,
    ones: Lanes,
    sign: Lanes,
    sign_xyz: Lanes,
    mask_xyz: Lanes,
}
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn reciprocal_scale(scale: Lanes, ones: Lanes, mask: Lanes) -> Lanes {
    let unpacked = unpckhps(scale, ones);
    let divisor = shufps(scale, unpacked, 0xc4);
    let estimate = rcpps(divisor);
    let product = mulps(mulps(estimate, divisor), estimate);
    andps(subps(addps(estimate, estimate), product), mask)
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
fn xorps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane].to_bits()))
}
fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}
fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn rcpps(a: Lanes) -> Lanes {
    a.map(engine_core::estimate::rcp)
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
fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}
const DATA_KIND_SLOT: u32 = 0x20;
const ADD_CANDIDATE_POSE: u32 = 0x00ce_1420;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NAME_HEAD: u32 = 0x0101_f63c;
const NAME_NON_ACCUM: u32 = 0x0106_4f70;
const NAME_R_UPPER_ARM: u32 = 0x0102_03a0;
const NULL_STRING: u32 = 0x0109_b220;
const POSE_FINISH: u32 = 0x00cc_1360;
const POSE_LOADER: u32 = 0x011b_02f0;
const POSE_LOADER_LOAD: u32 = 0x00e9_2760;
const STRING_COPY: u32 = 0x00a5_b690;
const VECTOR_FILL: u32 = 0x0101_1d78;
const VECTOR_THIRD: u32 = 0x0101_2068;
const ARRAY_APPEND: u32 = 0x00b5_c360;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const NODE_ARRAY_APPEND: u32 = 0x0076_1540;
const SKIPPED_TYPE: u32 = 0x0126_817c;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const GET_TIMER: u32 = 0x00aa_4d80;
const MEMSET: u32 = 0x00cb_1280;
const MOTION_TYPE_CHECK: u32 = 0x00c8_cce0;
const MOTION_TYPE_FOLLOWUP: u32 = 0x00ca_8630;
const POSE_TOLERANCE: u32 = 0x0101_7d00;
const SET_MOTION_TYPE: u32 = 0x00ca_8420;
const TICK_FACTOR: u32 = 0x011a_c39c;
const TIMER_RESET: u32 = 0x0044_8e30;
const TIMER_SECONDS: u32 = 0x011b_02e8;
fn within_tolerance_mask(e: &Engine, first: u32, second: u32, tolerance: f32) -> u32 {
    let a = load4(e, first);
    let b = load4(e, second);
    let mut mask = 0;
    for lane in 0..4 {
        let difference = f32::from_bits((a[lane] - b[lane]).to_bits() & 0x7fff_ffff);
        if difference <= tolerance {
            mask |= 1 << lane;
        }
    }
    mask
}
const ARRAY_BASE_VTABLE: u32 = 0x0107_1aec;
const CONTROLLER_BASE_VTABLE: u32 = 0x010c_4b60;
const CONTROLLER_DERIVED_VTABLE: u32 = 0x010c_4ddc;
const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;
const POSE_LOADER_RELEASE: u32 = 0x00e9_1fd0;
const RIGID_BODY_CONTROLLER_DESTRUCT: u32 = 0x00cd_b6f0;
const SECOND_LOADER: u32 = 0x011b_0300;
fn release_havok_array(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    free_havok_array(e, allocator, array, element);
}
fn release_reference(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
fn free_havok_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00c751f0
pub fn bhk_ragdoll_controller_do_grab_ik(e: &mut Engine, this: Ptr, transform: u32) {
    const TRANSFORM_VECTOR: u32 = 0x00c7_f840;
    const SOLVE: u32 = 0x00cd_bae0;
    const RATE: u32 = 0x0126_7dfc;
    const RELEASE_BELOW: u32 = 0x0101_3ea4;
    let base = this.addr();
    let mut factor: f32 = e.global(SCALE_FACTOR);
    for index in 0..2u32 {
        let entry = base + 0x1b0 + 0x30 * index;
        let triple = base + 0x210 + 6 * index;
        if e.mem.u8(entry + 0xc) == 0 {
            continue;
        }
        let held = e.mem.u8(entry + 0xd);
        let goal = if held == 0 {
            let target = e.mem.u32(entry);
            let scale = f64::from(factor);
            let [x, y, z] = [0x8c, 0x90, 0x94].map(|offset| f64::from(e.mem.f32(target + offset)));
            let vector = [
                crate::native::to_float(scale * x),
                crate::native::to_float(y * scale),
                crate::native::to_float(z * scale),
                0.0,
            ];
            let towards = [0.0, 1.0, 0.0, 0.0];
            if 0.0 < e.mem.f32(entry + 8) {
                let blend = e.mem.f32(entry + 4);
                let ones = load4(e, ONES_VECTOR);
                for (offset, new) in [(0x10, vector), (0x20, towards)] {
                    let old = load4(e, entry + offset);
                    let mixed = [0, 1, 2, 3]
                        .map(|lane| (ones[lane] - blend) * old[lane] + new[lane] * blend);
                    store4(e, entry + offset, mixed);
                }
            } else {
                store4(e, entry + 0x10, vector);
                store4(e, entry + 0x20, towards);
            }
            1.0f32
        } else {
            0.0f32
        };
        let weight = e.mem.f32(entry + 8);
        let rate: f32 = e.global(RATE);
        let moved = crate::native::to_float(
            (f64::from(goal) - f64::from(weight)) * f64::from(rate) + f64::from(weight),
        );
        e.mem.set_f32(entry + 8, moved);
        let release_below: f32 = e.global(RELEASE_BELOW);
        if moved < release_below && held != 0 {
            e.mem.set_u8(entry + 0xd, 0);
            e.mem.set_f32(entry + 8, 0.0);
            e.mem.set_u8(entry + 0xc, 0);
            continue;
        }
        e.with_stack(0x10, |e, result| {
            e.call(TRANSFORM_VECTOR, &args![result, transform, entry + 0x10]);
            e.with_stack(0x90, |e, record| {
                let r = record.addr();
                typed_call!(FAMILY,0x00c7_4ed0, crate::havok::dispatch_ops::bhkragdollcontroller::fills_the_record_with_defaults(e, record)).cast::<()>();
                copy_quiet(e, entry + 8, r + 0x28);
                copy_quiet(e, entry + 8, r + 0x2c);
                let bones = [0, 2, 4].map(|offset| e.mem.u16(triple + offset));
                for (offset, bone) in [0, 2, 4].into_iter().zip(bones) {
                    e.mem.set_u16(r + offset, bone);
                }
                store4(e, r + 0x10, [0.0, 0.0, 1.0, 0.0]);
                copy16(e, result.addr(), r + 0x40);
                let skeleton = e.mem.u32(base + 0x88);
                e.with_stack(4, |e, flag| {
                    e.call(SOLVE, &args![flag, record, skeleton]);
                });
            });
        });
        factor = e.global(SCALE_FACTOR);
    }
    if e.mem.u8(base + 0x1bc) == 0 && e.mem.u8(base + 0x1ec) == 0 {
        e.mem.set_u8(base + 0x21e, 0);
    }
}

// Typed from 00c75b40
pub fn converts_each_bone_transform_and_scales_its_point(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let source = e.mem.u32(base + 0x58);
    let divisor = f64::from(e.mem.f32(source + 0x98));
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 0xc);
    let inverse = crate::native::to_float(1.0 / divisor);
    let count = e.mem.i32(skeleton + 0x1c);
    let mut index = 0i32;
    while index < count {
        let transform = e
            .mem
            .u32(base + 0x94)
            .wrapping_add((index as u32).wrapping_mul(0x30));
        let table = e.mem.u32(base + 0xa4);
        let bone = e
            .mem
            .u32(table.wrapping_add((index as u32).wrapping_mul(4)));
        e.with_stack(0x34, |e, block| {
            let b = block.addr();
            typed_call!(FAMILY,0x00c7_4d50, crate::havok::dispatch_ops::bhkragdollcontroller::converts_the_transform_through_a_normalised_quaternion(e, block, Ptr::new(transform))).cast::<()>();
            let scaled = [0x24, 0x28, 0x2c]
                .map(|offset| crate::native::to_float(f64::from(e.mem.f32(b + offset)) * f64::from(inverse)));
            for (offset, value) in [0x24, 0x28, 0x2c].into_iter().zip(scaled) {
                e.mem.set_f32(b + offset, value);
            }
            for (offset, value) in [0x58, 0x5c, 0x60].into_iter().zip(scaled) {
                e.mem.set_u32(bone + offset, value.to_bits());
            }
            for word in 0..9 {
                let value = e.mem.u32(b + 4 * word);
                e.mem.set_u32(bone + 0x34 + 4 * word, value);
            }
        });
        index += 1;
    }
}

// Typed from 00c76180
pub fn allocates_resizes_or_moves_the_elements(e: &mut Engine, this: Ptr, count: u32, used: u32) {
    let array = this.addr();
    let data = e.mem.u32(array + 4);
    if data == 0 {
        let block = e.vcall(array, 4, &args![count]).u32();
        e.mem.set_u32(array + 0xc, count);
        e.mem.set_u32(array + 4, block);
    } else if used == e.mem.u32(array + 0xc) {
        let block = e.vcall(array, 0xc, &args![data, count]).u32();
        e.mem.set_u32(array + 4, block);
    } else {
        let block = e.vcall(array, 4, &args![count]).u32();
        let old = e.mem.u32(array + 4);
        typed_call!(FAMILY,0x00c7_49f0, crate::havok::dispatch_ops::bhkragdollcontroller::moves_elements_front_to_back_or_back_to_front(e, block, old, used));
        let old = e.mem.u32(array + 4);
        e.vcall(array, 8, &args![old]);
        e.mem.set_u32(array + 4, block);
    }
}

// Typed from 00c76240
pub fn bhk_ragdoll_share_data_destruct(e: &mut Engine, this: Ptr) {
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const BASE_DESTRUCT: u32 = 0x00a5_d3d0;
    let object = this.addr();
    e.mem.set_u32(object, 0x010c_4b74);
    for offset in [8, 0xc, 0x10, 0x14] {
        let held = e.mem.u32(object + offset);
        if held == 0 {
            continue;
        }
        if offset == 0xc {
            e.vcall(held, 0, &args![1u32]);
        } else {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
    }
    let block = e.mem.u32(object + 0x1c);
    if block != 0 {
        typed_call!(FAMILY,0x00c7_5100, crate::havok::dispatch_ops::bhkragdollcontroller::calls_slot_zero_with_one_inside_the_scope(e, Ptr::new(block)));
        let distance = u32::from(e.mem.u8(block.wrapping_sub(1)));
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, block.wrapping_sub(distance)],
        );
    }
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 00c79680
pub fn bhk_ragdoll_controller_get_sg_pose_local_space(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(world + 0x98)));
    let source = e.mem.u32(base + 0x2a4);
    let source = e.mem.u32(source + 0xc);
    let count = e.mem.i32(source + 0x1c);
    let constants = load_pose_constants(e);
    if count > 0 {
        for index in 0..count as u32 {
            let bodies = e.mem.u32(base + 0xa4);
            let body = e.mem.u32(bodies.wrapping_add(4 * index));
            let (converted, rest_one, rest_two) = e.with_stack(0x30, |e, record| {
                let record = record.addr();
                typed_call!(
                    FAMILY,
                    0x00c7_4dd0,
                    crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
                        e,
                        Ptr::new(record),
                        Ptr::<()>::new(body + 0x34)
                    )
                )
                .cast::<()>();
                (
                    load4(e, record),
                    load4(e, record + 0x10),
                    load4(e, record + 0x20),
                )
            });
            let pose = e.mem.u32(base + 0x88);
            let skeleton = e.mem.u32(pose);
            let bones = e.mem.i32(skeleton + 0x1c);
            let flags = e.mem.u32(pose + 0x1c);
            let word = e.mem.u32(flags + 4 * index) | 4;
            e.mem.set_u32(flags + 4 * index, word);
            let first = mulps([scale; 4], converted);
            let mut bone = index + 1;
            if (bone as i32) < bones {
                let mut offset = 0x30 * index + 0x30;
                loop {
                    let skeleton = e.mem.u32(pose);
                    let parents = e.mem.u32(skeleton + 0xc);
                    let parent = e.mem.u16(parents + 2 * bone);
                    let flags = e.mem.u32(pose + 0x1c);
                    let parent_index = i32::from(parent as i16) as u32;
                    if parent != 0xffff
                        && e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 4 != 0
                    {
                        if e.mem.u8(flags + 4 * bone) & 1 != 0 {
                            let local = e.mem.u32(pose + 0x10);
                            if parent == 0xffff {
                                let output = e.mem.u32(pose + 4) + offset;
                                copy16(e, local + offset, output);
                                copy16(e, local + offset + 0x10, output + 0x10);
                                copy16(e, local + offset + 0x20, output + 0x20);
                            } else {
                                compose_with_parent(e, pose, parent, &constants, local, offset);
                            }
                            let flags = e.mem.u32(pose + 0x1c);
                            let word = e.mem.u32(flags + 4 * bone) & 0xffff_fffe;
                            e.mem.set_u32(flags + 4 * bone, word);
                        }
                        let flags = e.mem.u32(pose + 0x1c);
                        let word = e.mem.u32(flags + 4 * bone) | 4;
                        e.mem.set_u32(flags + 4 * bone, word);
                        e.mem.set_u8(pose + 0x28, 0);
                    }
                    offset += 0x30;
                    bone += 1;
                    if (bone as i32) >= bones {
                        break;
                    }
                }
            }
            let mut later = index + 1;
            while (later as i32) < bones {
                let flags = e.mem.u32(pose + 0x1c);
                let word = e.mem.u32(flags + 4 * later);
                if word & 4 != 0 {
                    e.mem.set_u32(flags + 4 * later, (word & 0xffff_fffb) | 2);
                }
                later += 1;
            }
            let output = e.mem.u32(pose + 4) + 0x30 * index;
            store4(e, output, first);
            store4(e, output + 0x10, rest_one);
            store4(e, output + 0x20, rest_two);
            let flags = e.mem.u32(pose + 0x1c);
            e.mem.set_u32(flags + 4 * index, 2);
            e.mem.set_u8(pose + 0x28, 0);
        }
    }
    let pose = e.mem.u32(base + 0x88);
    typed_call!(
        FAMILY,
        0x00cd_a340,
        crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, Ptr::new(pose))
    );
    let pose = e.mem.u32(base + 0x88);
    let synced = typed_call!(
        FAMILY,
        0x00cd_b290,
        crate::havok::object_ops::hkapose::hka_pose_get_synced_pose_local_space(e, Ptr::new(pose))
    );
    let transforms = e.mem.u32(synced);
    let destination = e.mem.u32(base + 0x94);
    e.call(
        MEMCPY,
        &args![destination, transforms, (count as u32).wrapping_mul(0x30)],
    );
}

// Typed from 00c79a50
pub fn bhk_ragdoll_controller_set_sg_pose_local_space(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let source = e.mem.u32(base + 0x2a4);
    let source = e.mem.u32(source + 0xc);
    let count = e.mem.i32(source + 0x1c);
    let pose = e.mem.u32(base + 0x88);
    typed_call!(
        FAMILY,
        0x00cd_a690,
        crate::havok::object_ops::hkapose::hka_pose_sync_local_space(e, Ptr::new(pose))
    );
    let world = e.mem.u32(base + 0x58);
    let scale = x87_quiet(e.mem.f32(world + 0x98));
    let inverse_scale = crate::native::to_float(1.0f64 / f64::from(scale));
    if count <= 0 {
        return;
    }
    let constants = load_pose_constants(e);
    for index in 0..count as u32 {
        let offset = 0x30 * index;
        let bodies = e.mem.u32(base + 0xa4);
        let body = e.mem.u32(bodies + 4 * index);
        let pose = e.mem.u32(base + 0x88);
        let flags = e.mem.u32(pose + 0x1c);
        if e.mem.u8(flags + 4 * index) & 1 != 0 {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e.mem.u16(parents + 2 * index);
            let local = e.mem.u32(pose + 0x10);
            if parent == 0xffff {
                let output = e.mem.u32(pose + 4) + offset;
                copy16(e, local + offset, output);
                copy16(e, local + offset + 0x10, output + 0x10);
                copy16(e, local + offset + 0x20, output + 0x20);
            } else {
                compose_with_parent(e, pose, parent, &constants, local, offset);
            }
            let flags = e.mem.u32(pose + 0x1c);
            let word = e.mem.u32(flags + 4 * index) & 0xffff_fffe;
            e.mem.set_u32(flags + 4 * index, word);
        }
        let output = e.mem.u32(pose + 4) + offset;
        e.with_stack(0x34, |e, transform| {
            let transform = transform.addr();
            typed_call!(FAMILY,0x00c7_4d50, crate::havok::dispatch_ops::bhkragdollcontroller::converts_the_transform_through_a_normalised_quaternion(e, Ptr::new(transform), Ptr::new(output))).cast::<()>();
            let x = x87_quiet(e.mem.f32(transform + 0x24));
            let y = x87_quiet(e.mem.f32(transform + 0x28));
            let z = x87_quiet(e.mem.f32(transform + 0x2c));
            let factor = f64::from(inverse_scale);
            e.mem.set_f32(body + 0x58, crate::native::to_float(f64::from(x) * factor));
            e.mem.set_f32(body + 0x5c, crate::native::to_float(f64::from(y) * factor));
            e.mem.set_f32(body + 0x60, crate::native::to_float(factor * f64::from(z)));
            for word in 0..9 {
                let value = e.mem.u32(transform + 4 * word);
                e.mem.set_u32(body + 0x34 + 4 * word, value);
            }
        });
        let object = e.mem.u32(body + 0x1c);
        if object != 0 {
            let record = e.vcall(object, 0x3c, &args![]).u32();
            if record != 0 {
                e.mem.set_u8(record + 0x14, 1);
            }
        }
    }
}

// Typed from 00c7a410
pub fn bhk_ragdoll_powered_constraint_controller_drive_to_pose(
    e: &mut Engine,
    controller: u32,
    pose: u32,
) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    let mut cursor = pose.wrapping_add(0x10);
    for index in 0..count {
        let table = e.mem.u32(controller + 0x20);
        let slot = e
            .mem
            .i32(table.wrapping_add((index as u32).wrapping_mul(4)))
            .wrapping_sub(1);
        let array = e.mem.u32(controller + 0x14);
        let entry = if slot >= 0 {
            e.mem.u32(array.wrapping_add((slot as u32).wrapping_mul(4)))
        } else {
            0
        };
        if entry != 0 {
            let mut data = e.mem.u32(entry + 0xc);
            if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 0xd {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6c0,
                    crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        Ptr::new(data)
                    )
                )
                .addr();
            }
            e.with_stack(0xb0, |e, frame| {
                let f = frame.addr();
                match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
                    2 => {
                        e.call(0x00cb_26e0, &args![f + 0x54, data + 0x20]);
                        e.call(0x00cb_26e0, &args![f + 0x44, data + 0x60]);
                        typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(f + 0x14), Ptr::new(cursor), Ptr::new(f + 0x54)));
                        typed_call!(FAMILY,0x00c7_4b70, crate::havok::dispatch_ops::bhkragdollcontroller::multiplies_two_quaternions_lane_by_lane(e, Ptr::<()>::new(f + 0x34), Ptr::<()>::new(f + 0x44), Ptr::<()>::new(f + 0x14)));
                        store4(e, f + 0x24, [1.0, 0.0, 0.0, 0.0]);
                        e.call(0x00cb_2ca0, &args![f + 0x34, f + 0x24, f + 0x64, f + 0xc]);
                        copy_quiet(e, f + 0xc, data + 0xac);
                    }
                    7 => {
                        typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(f + 0x74), Ptr::new(cursor)));
                        e.call(0x00cd_f230, &args![data, f + 0x74]);
                    }
                    _ => {}
                }
            });
        }
        cursor = cursor.wrapping_add(0x30);
    }
}

// Typed from 00c7b1f0
pub fn bhk_ragdoll_controller_init_pose_matching(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    root: u16,
    head: u16,
    arm: u16,
) {
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let previous = e.mem.u32(base + 0x24c);
    if previous != name {
        let copy = e.call(STRING_COPY, &args![name]).u32();
        e.mem.set_u32(base + 0x24c, copy);
        if previous != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![previous.wrapping_sub(8)]);
        }
    }
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 8);
    let root = if root == 0xffff {
        low_half(typed_call!(
            FAMILY,
            0x00cd_d390,
            crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(
                e,
                Ptr::new(skeleton),
                NAME_NON_ACCUM,
                0u32
            )
        ))
    } else {
        root
    };
    let head = if head == 0xffff {
        low_half(typed_call!(
            FAMILY,
            0x00cd_d390,
            crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(
                e,
                Ptr::new(skeleton),
                NAME_HEAD,
                0u32
            )
        ))
    } else {
        head
    };
    let arm = if arm == 0xffff {
        low_half(typed_call!(
            FAMILY,
            0x00cd_d390,
            crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_find_bone_with_name(
                e,
                Ptr::new(skeleton),
                NAME_R_UPPER_ARM,
                0u32
            )
        ))
    } else {
        arm
    };
    let fill = e.mem.u32(VECTOR_FILL);
    let third = e.mem.u32(VECTOR_THIRD);
    let powered = typed_call!(
        FAMILY,
        0x00c7_5850,
        crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_is_powered_ragdoll(
            e, this
        )
    );
    if !(powered
        || u16::from_le_bytes([root.to_le_bytes()[0], root.to_le_bytes()[1]]) == 0xffff
        || u16::from_le_bytes([head.to_le_bytes()[0], head.to_le_bytes()[1]]) == 0xffff
        || arm == 0xffff)
    {
        return;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let object = e.vcall(allocator, 4, &args![0x30u32]).u32();
    let matching = if object != 0 {
        e.with_stack(0x10, |e, vector_ptr| {
            let vector = vector_ptr.addr();
            for (lane, bits) in [fill, fill, third, fill].into_iter().enumerate() {
                e.mem.set_u32(vector + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
            }
            typed_call!(FAMILY,0x00ce_14b0, crate::havok::sdk::support_90_initialiser_writes_words_array_and_vector::initialiser_writes_words_array_and_vector(e, Ptr::new(object), root, head, arm, Ptr::new(vector))).addr()
        })
    } else {
        0
    };
    e.mem.set_u32(base + 0x248, matching);
    e.call(POSE_LOADER_LOAD, &args![POSE_LOADER, name, base + 0x250]);
    let candidates = e.mem.u32(base + 0x250);
    if candidates == 0 {
        return;
    }
    let mut index = 0u32;
    if e.mem.u32(candidates + 0x10) != 0 {
        loop {
            let candidates = e.mem.u32(base + 0x250);
            let list = e.mem.u32(candidates + 0x14);
            let item = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
            let count = e.mem.i32(skeleton + 0x1c);
            let rounded = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let local = e.mem.u32(router);
            e.mem.set_u32(router, local.wrapping_add(rounded));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let model = e.mem.u32(router);
            e.mem.set_u32(router, model.wrapping_add(rounded));
            for pose in 0..count.max(0) as u32 {
                let source = e.mem.u32(item + 4).wrapping_add(0x30 * pose);
                copy16(e, source, local.wrapping_add(0x30 * pose));
                copy16(e, source + 0x10, local.wrapping_add(0x30 * pose + 0x10));
                copy16(e, source + 0x20, local.wrapping_add(0x30 * pose + 0x20));
            }
            let parents = e.mem.u32(skeleton + 0xc);
            typed_call!(FAMILY,0x00cd_dcf0, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_local_pose_to_model_pose(e, count, parents, local, model));
            let matching = e.mem.u32(base + 0x248);
            e.call(ADD_CANDIDATE_POSE, &args![matching, model, 0u32, 0u32]);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, model);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, local);
            index += 1;
            let candidates = e.mem.u32(base + 0x250);
            if index >= e.mem.u32(candidates + 0x10) {
                break;
            }
        }
    }
    let candidates = e.mem.u32(base + 0x250);
    let finished = e
        .call(POSE_FINISH, &args![candidates, skeleton])
        .u32()
        .to_le_bytes()[0];
    e.mem.set_u8(base + 0x254, finished);
}

// Typed from 00c7b4f0
pub fn records_the_node_and_the_children_that_have_a_collision_object(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    records: u32,
    map: u32,
) {
    visit_records_the_node_and_the_children_that_have_a_collision_object(
        e, this, node, records, map,
    )
}

fn visit_records_the_node_and_the_children_that_have_a_collision_object(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    records: u32,
    map: u32,
) {
    let controller = this.addr();
    let raw = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x60u32])
        .u32();
    let pad = (0x10u32.wrapping_sub(raw & 0xf)).to_le_bytes()[0];
    let block = raw.wrapping_add(u32::from(pad));
    e.mem.set_u8(block.wrapping_sub(1), pad);
    let width = e.mem.u32(node + 8);
    e.mem.set_u32(block, width);
    let vector = block + 0x10;
    typed_call!(
        FAMILY,
        0x00c7_4dd0,
        crate::havok::dispatch_ops::bhkragdollcontroller::ni2hk_ov2(
            e,
            Ptr::new(vector),
            Ptr::<()>::new(node + 0x34)
        )
    )
    .cast::<()>();
    let key = e.mem.u32(node + 0x18);
    let found = e.with_stack(4, |e, out_ptr| {
        let out = out_ptr.addr();
        e.mem.set_u32(out, 0xffff_ffff);
        typed_call!(FAMILY,0x00c7_4990, crate::havok::object_ops::support_21_a_key_in_the_chain_gives_its_16_bit_value_only::a_key_in_the_chain_gives_its_16_bit_value_only(e, Ptr::new(map), key, Ptr::new(out)));
        e.mem.u32(out)
    });
    e.mem.set_u16(
        block + 0x40,
        u16::from_le_bytes([found.to_le_bytes()[0], found.to_le_bytes()[1]]),
    );
    if u16::from_le_bytes([found.to_le_bytes()[0], found.to_le_bytes()[1]]) != 0xffff {
        let owner = e.mem.u32(controller + 0x58);
        let scale = e.mem.f32(owner + 0x98);
        for lane in 0..4 {
            let value = e.mem.f32(vector + 4 * lane);
            e.mem.set_f32(vector + 4 * lane, scale * value);
        }
    }
    let number = u32::from(e.mem.u16(records + 8));
    typed_call!(FAMILY,0x00c7_4910, crate::havok::dispatch_ops::bhkragdollcontroller::inserts_at_the_front_of_the_bucket_or_updates_a_node(e, Ptr::new(map), node, number));
    let slot = e.call(ARRAY_APPEND, &args![records]).u32();
    let data = e.mem.u32(records + 4);
    e.mem
        .set_u32(data.wrapping_add(slot.wrapping_mul(4)), block);
    let nodes = controller + 0xa0;
    let slot = e.call(NODE_ARRAY_APPEND, &args![nodes]).u32();
    let data = e.mem.u32(nodes + 4);
    e.mem.set_u32(data.wrapping_add(slot.wrapping_mul(4)), node);
    let group = e.vcall(node, 0xc, &args![]).u32();
    if group == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(group + 0xa6)) {
        let children = e.mem.u32(group + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        let mut object = 0;
        let mut flagged = 0;
        if child != 0 {
            let collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(child)));
            if collision != 0 {
                object = e.vcall(collision, 0x3c, &args![]).u32();
                if object != 0 {
                    let mut kind = e.vcall(object, 8, &args![]).u32();
                    while kind != 0 {
                        if kind == SKIPPED_TYPE {
                            flagged = object;
                            break;
                        }
                        kind = e.mem.u32(kind + 4);
                    }
                }
            }
        }
        if child != 0 && object != 0 && flagged == 0 {
            visit_records_the_node_and_the_children_that_have_a_collision_object(
                e, this, child, records, map,
            );
        }
        index += 1;
    }
}

// Typed from 00c7b6a0
pub fn bhk_ragdoll_controller_set_ragdoll_feedback_active(e: &mut Engine, this: Ptr, active: u8) {
    let base = this.addr();
    if e.mem.u8(base + 0x28d) == 0 {
        return;
    }
    if active == 0 && e.mem.u8(base + 0x28e) == 0 {
        return;
    }
    if e.mem.u8(base + 0x28e) != 0 && active != 0 {
        let seconds = x87_quiet_bits(e.mem.u32(TIMER_SECONDS));
        e.call(TIMER_RESET, &args![base + 0x2a8, seconds]);
        return;
    }
    typed_call!(FAMILY,0x00c7_a230, crate::havok::dispatch_ops::bhkragdollcontroller::bhk_ragdoll_controller_update_constraints_world(e, this, active));
    let ticks_low = if active != 0 {
        let seconds = f32::from_bits(x87_quiet_bits(e.mem.u32(TIMER_SECONDS)));
        let timer = e.call(GET_TIMER, &args![]);
        e.mem.set_u32(base + 0x2a8, timer.eax);
        e.mem.set_u32(base + 0x2ac, timer.edx);
        let factor = e.global::<f32>(TICK_FACTOR);
        let ticks = e.call(
            FLOAT_TO_INT64,
            &args![f64::from(factor) * f64::from(seconds)],
        );
        e.mem.set_u32(base + 0x2b4, ticks.edx);
        ticks.eax
    } else {
        e.mem.set_u32(base + 0x2b4, 0);
        0
    };
    e.mem.set_u32(base + 0x2b0, ticks_low);
    let list = e.mem.u32(base + 0x48);
    let bodies_object = e.mem.u32(list + 0x2c);
    let count = e.mem.i32(bodies_object + 0x1c);
    let bytes = (count as u32).wrapping_shl(4);
    let rounded = bytes.wrapping_add(0x7f) & 0xffff_ff80;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let stored = e.mem.u32(router);
    e.mem.set_u32(router, stored.wrapping_add(rounded));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let current = e.mem.u32(router);
    e.mem.set_u32(router, current.wrapping_add(rounded));
    // `stored` holds the body vectors, `current` the second vectors.
    e.call(MEMSET, &args![stored, 0u32, bytes]);
    e.call(MEMSET, &args![current, 0u32, bytes]);
    for index in 0..count {
        let list = e.mem.u32(base + 0x48);
        let slots = e.mem.u32(list + 0x20);
        let slot = e
            .mem
            .i32(slots.wrapping_add((index as u32).wrapping_mul(4)));
        if slot < 0 {
            continue;
        }
        let bodies = e.mem.u32(list + 8);
        let body = e
            .mem
            .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
        if body == 0 {
            continue;
        }
        let kind = u32::from(e.mem.u8(body + 0xe8));
        let passes = e.with_stack(4, |e, scratch_ptr| {
            let scratch = scratch_ptr.addr();
            e.mem.set_u32(scratch, kind);
            e.call(MOTION_TYPE_CHECK, &args![scratch]).u32() & 0xff != 0
        });
        if passes {
            let offset = 16 * index as u32;
            copy16(e, body + 0x1b0, stored.wrapping_add(offset));
            copy16(e, body + 0x1c0, current.wrapping_add(offset));
        }
    }
    for index in 0..count {
        let list = e.mem.u32(base + 0x48);
        let slots = e.mem.u32(list + 0x20);
        let slot = e
            .mem
            .i32(slots.wrapping_add((index as u32).wrapping_mul(4)));
        if slot < 0 {
            continue;
        }
        let bodies = e.mem.u32(list + 8);
        let body = e
            .mem
            .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
        if body == 0 {
            continue;
        }
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0x18);
        let table_count = e.mem.u32(skeleton + 0x48);
        let table = e.mem.u32(skeleton + 0x44);
        let mut found = None;
        let mut position = 0u32;
        while position < table_count {
            if table != 0
                && e.mem.u16(table.wrapping_add(position * 2))
                    == u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]])
            {
                found = Some(position);
                break;
            }
            position += 1;
        }
        if let Some(position) = found {
            if position != 0xffff_ffff {
                let kind = e.mem.u8(body + 0xe8);
                let motion = e.mem.u8(body + 0x2a);
                if active != 0 {
                    if kind == 4 || motion != 4 {
                        e.call(SET_MOTION_TYPE, &args![body, 1u32, 1u32, 0u32]);
                        e.mem.set_u8(body + 0x2a, 4);
                        e.call(MOTION_TYPE_FOLLOWUP, &args![body, 0u32]);
                    }
                } else if kind != 4 || motion != 1 {
                    e.call(SET_MOTION_TYPE, &args![body, 4u32, 1u32, 0u32]);
                    e.mem.set_u8(body + 0x2a, 1);
                    e.call(MOTION_TYPE_FOLLOWUP, &args![body, 1u32]);
                }
            }
        }
        let offset = 16 * index as u32;
        let tolerance = e.global::<f32>(POSE_TOLERANCE);
        let first = stored.wrapping_add(offset);
        if within_tolerance_mask(e, first, body + 0x1b0, tolerance) != 0xf {
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(body))
            );
            e.vcall(body + 0xe0, 0x40, &args![first]);
        }
        let second = current.wrapping_add(offset);
        if within_tolerance_mask(e, second, body + 0x1c0, tolerance) != 0xf {
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(body))
            );
            e.vcall(body + 0xe0, 0x44, &args![second]);
        }
    }
    e.mem.set_u8(base + 0x28e, active);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, current);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, stored);
}

// Typed from 00c7d900
pub fn destroys_the_members_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, CONTROLLER_DERIVED_VTABLE);
    let mut remaining = e.mem.i32(base + 0x230);
    if remaining > 0 {
        let mut offset = 0u32;
        while remaining != 0 {
            let table = e.mem.u32(base + 0x22c);
            let element = e.mem.u32(table.wrapping_add(offset));
            e.call(ELEMENT_DESTRUCT, &args![element]);
            offset = offset.wrapping_add(0xd0);
            remaining = remaining.wrapping_sub(1);
        }
    }
    e.mem.set_u32(base + 0x230, 0);
    let rigid_bodies = e.mem.u32(base + 0x4c);
    if rigid_bodies != 0 {
        e.call(RIGID_BODY_CONTROLLER_DESTRUCT, &args![rigid_bodies]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![rigid_bodies, 0x48u32]);
    }
    let list = e.mem.u32(base + 0x48);
    if list != 0 {
        e.call(ELEMENT_DESTRUCT, &args![list]);
    }
    for field in [0x54, 0x88] {
        let object = e.mem.u32(base + field);
        if object != 0 {
            typed_call!(
                FAMILY,
                0x00c7_c030,
                crate::havok::dispatch_ops::bhkragdollcontroller::empties_its_four_arrays_in_order(
                    e,
                    Ptr::new(object)
                )
            );
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![object, 0x38u32]);
        }
    }
    let name = e.mem.u32(base + 0x24c);
    e.call(POSE_LOADER_LOAD, &args![POSE_LOADER, name, base + 0x250]);
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 && e.mem.u32(candidates + 4) == 2 {
        let name = e.mem.u32(base + 0x24c);
        e.call(POSE_LOADER_RELEASE, &args![POSE_LOADER, name]);
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 && e.mem.u32(owner + 4) == 2 {
        let name = e.mem.u32(base + 0x2a0);
        e.call(POSE_LOADER_RELEASE, &args![SECOND_LOADER, name]);
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        release_reference(e, owner);
        e.mem.set_u32(base + 0x2a4, 0);
    }
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 {
        release_reference(e, candidates);
        e.mem.set_u32(base + 0x250, 0);
    }
    let matching = e.mem.u32(base + 0x248);
    if matching != 0 {
        release_havok_array(e, matching, 0x20);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![matching, 0x30u32]);
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        release_reference(e, owner);
    }
    let name = e.mem.u32(base + 0x2a0);
    if name != e.mem.u32(NULL_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 {
        release_reference(e, candidates);
    }
    let name = e.mem.u32(base + 0x24c);
    if name != e.mem.u32(NULL_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    release_havok_array(e, base + 0x22c, 0xd0);
    let member = base + 0xa0;
    let storage = e.mem.u32(member + 4);
    e.mem.set_u32(member, ARRAY_BASE_VTABLE);
    if storage != 0 {
        e.vcall(member, 8, &args![storage]);
        e.mem.set_u32(member + 4, 0);
        e.mem.set_u32(member + 0xc, 0);
        e.mem.set_u32(member + 8, 0);
    }
    release_havok_array(e, base + 0x94, 0x30);
    let reference = e.mem.u32(base + 0x84);
    if reference != 0 {
        release_reference(e, reference);
    }
    e.mem.set_u32(base, CONTROLLER_BASE_VTABLE);
}
