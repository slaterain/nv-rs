use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMMOVE: u32 = 0x00ec_7230;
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
const POINT_COPY: u32 = 0x0045_8620;
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}
const SCALE_FACTOR: u32 = 0x0126_7c20;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const CONSTANT_VECTOR_A: u32 = 0x0126_7e30;
const CONSTANT_VECTOR_B: u32 = 0x0126_83b0;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const DECAY_STEPS: u32 = 0x0126_7dcc;
const FOOT_HEIGHT_LIMIT: u32 = 0x0126_7dd8;
const FOOT_HEIGHT_SCALE: u32 = 0x0126_7dc0;
const FOOT_INPUT_CONSTRUCT: u32 = 0x00cd_8a10;
const FOOT_INPUT_FIRST: u32 = 0x0126_7d48;
const FOOT_INPUT_FLOATS: [(u32, u32); 4] = [
    (0x0126_7d54, 0x6c),
    (0x0126_7d60, 0x70),
    (0x0126_7d6c, 0x78),
    (0x0126_7d78, 0x74),
];
const OFFSET_DECAY: u32 = 0x0102_17d8;
const OFFSET_HIGH: u32 = 0x0101_712c;
const OFFSET_LOW: u32 = 0x0102_caf8;
const SELECTOR_DEFAULT: u32 = 0x0126_7da8;
const SMOOTHING_SCALE: u32 = 0x0126_7db4;
const VECTOR_FILL: u32 = 0x0101_1d78;
fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn do_foot_ik_foot(
    e: &mut Engine,
    base: u32,
    input: u32,
    record: u32,
    counter: u32,
    constants: &PoseConstants,
) {
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let kept = load4(e, object + 0x30);
    let weight = x87_quiet_bits(e.mem.u32(base + 0x244));
    e.mem.set_u32(object + 0x80, weight);
    if e.mem.u8(base + 0x241) == 0 {
        let records = e.mem.u32(base + 0x22c);
        let object = e.mem.u32(records.wrapping_add(record));
        store4(e, object + 0x30, [0.0; 4]);
    }
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let bone = i32::from(e.mem.i16(object + 0x18)) as u32;
    let pose = e.mem.u32(base + 0x88);
    let output = synced_bone_output(e, pose, bone, constants);
    let mut current = load_transform(e, output);
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let again = i32::from(e.mem.i16(object + 0x18)) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    let source = if e.mem.u8(flags.wrapping_add(again.wrapping_mul(4))) & 2 == 0 {
        again
            .wrapping_mul(0x30)
            .wrapping_add(e.mem.u32(pose + 0x10))
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                again as i32
            )
        )
    };
    for lane_offset in [0, 0x10, 0x20] {
        copy16(e, source + lane_offset, input + lane_offset);
    }
    e.mem.set_u16(
        base + 0x23a,
        u16::from_le_bytes([counter.to_le_bytes()[0], counter.to_le_bytes()[1]]),
    );
    e.mem.set_u16(base + 0x238, 0);
    let started = e.call(FOOT_TIMER, &args![]).f32();
    let result = e.with_stack(8, |e, output| {
        let output = output.addr();
        let pose = e.mem.u32(base + 0x88);
        let records = e.mem.u32(base + 0x22c);
        let solver = e.mem.u32(records.wrapping_add(record));
        e.call(FOOT_SOLVE, &args![solver, input, output, pose]);
        e.mem.u32(output)
    });
    let finished = e.call(FOOT_TIMER, &args![]).f32();
    let records = e.mem.u32(base + 0x22c);
    e.mem.set_u32(
        records.wrapping_add(record).wrapping_add(4),
        x87_quiet_bits(result),
    );
    let total = e.mem.f32(FOOT_TIME_TOTAL);
    let scale = e.mem.f64(FOOT_TIME_SCALE);
    let elapsed = (f64::from(finished) - f64::from(started)) * scale;
    e.mem.set_f32(
        FOOT_TIME_TOTAL,
        crate::native::to_float(elapsed + f64::from(total)),
    );
    let pose = e.mem.u32(base + 0x88);
    let output = synced_bone_output(e, pose, bone, constants);
    let mut solved = load_transform(e, output);
    if e.mem.u8(base + 0x240) != 0 {
        let records = e.mem.u32(base + 0x22c);
        let stored = records.wrapping_add(record).wrapping_add(0x90);
        if e.mem.u8(base + 0x242) != 0 {
            store_transform(e, stored, &solved);
        }
        let constraint = e.mem.u16(stored + 0x30);
        if constraint != 0xffff {
            let owner = e.mem.u32(base + 0x48);
            let table = e.mem.u32(owner + 0x20);
            let slot = e
                .mem
                .u32(table.wrapping_add((i32::from(constraint as i16) as u32).wrapping_mul(4)))
                .wrapping_sub(1);
            let entry = if (slot as i32) < 0 {
                0
            } else {
                let array = e.mem.u32(owner + 0x14);
                e.mem.u32(array.wrapping_add(slot.wrapping_mul(4)))
            };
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
            if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 2 {
                let axis = load4(e, data + ((u32::from(e.mem.u8(data + 0xc3)) + 2) << 4));
                let limited = e.with_stack(0x50, |e, frame| {
                    let frame = frame.addr();
                    store4(e, frame, solved[1]);
                    store4(e, frame + 0x10, axis);
                    e.call(
                        DECOMPOSE_REST_AXIS,
                        &args![frame, frame + 0x10, frame + 0x20, frame + 0x40],
                    );
                    let angle = x87_quiet_bits(e.mem.u32(frame + 0x40));
                    typed_call!(
                        FAMILY,
                        0x00cb_2450,
                        crate::havok::world::set_axis_angle(
                            e,
                            Ptr::new(frame),
                            Ptr::new(frame + 0x10),
                            f32::from_bits(angle)
                        )
                    );
                    load4(e, frame)
                });
                solved[1] = limited;
            }
        }
        let records = e.mem.u32(base + 0x22c);
        let stored = records.wrapping_add(record).wrapping_add(0x90);
        let blend = e.mem.f32(BLEND_FACTOR);
        let ones = load4(e, ONE_VECTOR);
        let splat = [blend; 4];
        let remaining = subps(ones, splat);
        let old = load_transform(e, stored);
        let third = addps(mulps(remaining, solved[2]), mulps(old[2], splat));
        let first = addps(mulps(remaining, solved[0]), mulps(splat, old[0]));
        let products = mulps(solved[1], old[1]);
        let pairs = addps(shufps(products, products, 0x4e), products);
        let dot = addps(shufps(pairs, pairs, 0xb1), pairs)[0];
        let complement = crate::native::to_float(1.0 - f64::from(x87_quiet(blend)));
        let chosen = if dot < 0.0 {
            let base_vector = load4(e, NEGATIVE_BLEND_BASE);
            x87_quiet(base_vector[0] - blend)
        } else {
            x87_quiet(blend)
        };
        let mixed = addps(
            mulps([complement; 4], solved[1]),
            mulps([chosen; 4], old[1]),
        );
        let rotation = e.with_stack(0x10, |e, vector| {
            let vector = vector.addr();
            store4(e, vector, mixed);
            typed_call!(
                FAMILY,
                0x0056_11c0,
                crate::havok::maths::normalize(e, Ptr::new(vector))
            );
            load4(e, vector)
        });
        current = [first, rotation, third];
        let records = e.mem.u32(base + 0x22c);
        store_transform(e, records.wrapping_add(record).wrapping_add(0x90), &current);
    }
    let pose = e.mem.u32(base + 0x88);
    flag_descendants(e, pose, bone, constants);
    let output = e.mem.u32(pose + 4).wrapping_add(bone.wrapping_mul(0x30));
    store_transform(e, output, &current);
    let flags = e.mem.u32(pose + 0x1c);
    e.mem.set_u32(flags.wrapping_add(bone.wrapping_mul(4)), 2);
    e.mem.set_u8(pose + 0x28, 0);
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    store4(e, object + 0x30, kept);
}
fn flag_descendants(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) {
    let skeleton = e.mem.u32(pose);
    let count = e.mem.i32(skeleton + 0x1c);
    let flags = e.mem.u32(pose + 0x1c);
    let at = flags.wrapping_add(bone.wrapping_mul(4));
    let word = e.mem.u32(at) | 4;
    e.mem.set_u32(at, word);
    let first = bone.wrapping_add(1);
    if (first as i32) < count {
        let mut current = first;
        let mut offset = first.wrapping_mul(0x30);
        loop {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e.mem.u16(parents.wrapping_add(current.wrapping_mul(2)));
            let flags = e.mem.u32(pose + 0x1c);
            let parent_index = i32::from(parent as i16) as u32;
            if parent != 0xffff
                && e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 4 != 0
            {
                if e.mem.u8(flags.wrapping_add(current.wrapping_mul(4))) & 1 != 0 {
                    let local = e.mem.u32(pose + 0x10);
                    compose_or_copy(e, pose, parent, constants, local, offset);
                    let flags = e.mem.u32(pose + 0x1c);
                    let at = flags.wrapping_add(current.wrapping_mul(4));
                    let word = e.mem.u32(at) & 0xffff_fffe;
                    e.mem.set_u32(at, word);
                }
                let flags = e.mem.u32(pose + 0x1c);
                let at = flags.wrapping_add(current.wrapping_mul(4));
                let word = e.mem.u32(at) | 4;
                e.mem.set_u32(at, word);
                e.mem.set_u8(pose + 0x28, 0);
            }
            offset = offset.wrapping_add(0x30);
            current = current.wrapping_add(1);
            if (current as i32) >= count {
                break;
            }
        }
    }
    let mut later = first;
    while (later as i32) < count {
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(later.wrapping_mul(4));
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        later = later.wrapping_add(1);
    }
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
fn load_transform(e: &Engine, address: u32) -> [Lanes; 3] {
    [
        load4(e, address),
        load4(e, address + 0x10),
        load4(e, address + 0x20),
    ]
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
fn store_transform(e: &mut Engine, address: u32, transform: &[Lanes; 3]) {
    for (index, lanes) in transform.iter().enumerate() {
        store4(
            e,
            address + 0x10 * u32::try_from(index).expect("index fits in a game word"),
            *lanes,
        );
    }
}
const BLEND_FACTOR: u32 = 0x0101_6248;
const DATA_KIND_SLOT: u32 = 0x20;
const DECOMPOSE_REST_AXIS: u32 = 0x00cb_2ca0;
const FOOT_SOLVE: u32 = 0x00cd_8d90;
const FOOT_TIMER: u32 = 0x00aa_12f0;
const FOOT_TIME_SCALE: u32 = 0x0101_7b70;
const FOOT_TIME_TOTAL: u32 = 0x0126_7c1c;
type Lanes = [f32; 4];
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const NEGATIVE_BLEND_BASE: u32 = 0x010c_7160;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const ONE_LANES: u32 = 0x010c_7170;
const ONE_VECTOR: u32 = 0x010e_c7f0;
struct PoseConstants {
    half: Lanes,
    ones: Lanes,
    sign: Lanes,
    sign_xyz: Lanes,
    mask_xyz: Lanes,
}
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
fn compose_or_copy(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    if parent == 0xffff {
        let output = e.mem.u32(pose + 4).wrapping_add(offset);
        for lane_offset in [0, 0x10, 0x20] {
            copy16(
                e,
                local.wrapping_add(offset).wrapping_add(lane_offset),
                output.wrapping_add(lane_offset),
            );
        }
    } else {
        compose_with_parent(e, pose, parent, constants, local, offset);
    }
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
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
fn synced_bone_output(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) -> u32 {
    let offset = bone.wrapping_mul(0x30);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 1 != 0 {
        let skeleton = e.mem.u32(pose);
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.u16(parents.wrapping_add(bone.wrapping_mul(2)));
        let local = e.mem.u32(pose + 0x10);
        compose_or_copy(e, pose, parent, constants, local, offset);
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(bone.wrapping_mul(4));
        let word = e.mem.u32(at) & 0xffff_fffe;
        e.mem.set_u32(at, word);
    }
    e.mem.u32(pose + 4).wrapping_add(offset)
}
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
fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}
const CAST_OBJECT: u32 = 0x0065_3290;
const MAPPED_TYPE: u32 = 0x0126_83c8;
fn warn_if_misaligned(
    e: &mut Engine,
    record: u32,
    first: u32,
    second: u32,
    found: u32,
    line: u32,
) -> bool {
    if e.mem.u8(second + 4) == 0 || found != 0 {
        return false;
    }
    let lanes = load4(e, record + 0x10);
    let squares = mulps(lanes, lanes);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let threshold = x87_quiet(e.mem.f32(ALIGNMENT_THRESHOLD));
    let above = f64::from(threshold) < f64::from(length);
    if !above {
        return false;
    }
    e.with_stack(0x20c, |e, builder| {
        let builder = builder.addr();
        let buffer = builder + 0xc;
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
        let step = e.call(BUILDER_TEXT, &args![builder, TEXT_BONES_A]).u32();
        let step = typed_call!(
            FAMILY,
            0x00cc_05a0,
            crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                e,
                Ptr::new(step),
                Ptr::new(first)
            )
        )
        .addr();
        let step = e.call(BUILDER_TEXT, &args![step, TEXT_AND_B]).u32();
        let step = typed_call!(
            FAMILY,
            0x00cc_05a0,
            crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                e,
                Ptr::new(step),
                Ptr::new(second)
            )
        )
        .addr();
        let step = e.call(BUILDER_TEXT, &args![step, TEXT_NOT_ALIGNED]).u32();
        let bits = x87_quiet_bits(length.to_bits());
        let step = e.call(BUILDER_FLOAT, &args![step, bits]).u32();
        e.call(BUILDER_TEXT, &args![step, TEXT_CLOSE]);
        let logger = e.mem.u32(LOGGER);
        e.vcall(
            logger,
            0xc,
            &args![1u32, 0xbadb_adbau32, buffer, WARNING_FILE, line],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
    true
}
const ALIGNMENT_THRESHOLD: u32 = 0x0101_3ea4;
const BUILDER_FLOAT: u32 = 0x00cc_0320;
const BUILDER_TEXT: u32 = 0x00cc_01c0;
const LOGGER: u32 = 0x0126_8360;
const TEXT_AND_B: u32 = 0x010c_4d88;
const TEXT_BONES_A: u32 = 0x010c_4d7c;
const TEXT_CLOSE: u32 = 0x010c_4db0;
const TEXT_NOT_ALIGNED: u32 = 0x010c_4d90;
const WARNING_FILE: u32 = 0x010c_4d38;
fn motor_constraint(e: &mut Engine, controller: u32, index: u32) -> (u32, u32) {
    let table = e.mem.u32(controller + 0x20);
    let slot = e
        .mem
        .i32(table.wrapping_add(index.wrapping_mul(4)))
        .wrapping_sub(1);
    if slot < 0 {
        return (0, 0);
    }
    let array = e.mem.u32(controller + 0x14);
    let entry = e.mem.u32(array.wrapping_add((slot as u32).wrapping_mul(4)));
    if entry == 0 {
        return (0, 0);
    }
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
    (entry, data)
}
const APPLY_CANDIDATE: u32 = 0x00cc_1420;
const FIND_BEST_CANDIDATE: u32 = 0x00ce_11f0;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const GET_TIMER: u32 = 0x00aa_4d80;
const SCORE_LIMIT: u32 = 0x011b_02e4;
const TICK_FACTOR: u32 = 0x011a_c39c;
const X87_SQRT: u32 = 0x00ec_6040;
fn release_havok_array(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    free_havok_array(e, allocator, array, element);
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
const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;
const SKELETON_VTABLE: u32 = 0x0102_e388;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00c747b0
pub fn answers_the_slot_result_minus_four_or_zero(e: &mut Engine, this: Ptr) -> u32 {
    let result = e.with_stack(4, |e, scratch| {
        e.vcall(this.addr(), 0xb4, &args![scratch]).u32()
    });
    if result != 0 {
        result.wrapping_sub(4)
    } else {
        0
    }
}

// Typed from 00c74910
pub fn inserts_at_the_front_of_the_bucket_or_updates_a_node(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    value: u32,
) {
    let map = this.addr();
    let index = e.vcall(map, 4, &args![key]).u32();
    let table = e.mem.u32(map + 8);
    let mut node = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node + 4);
        if e.vcall(map, 8, &args![key, node_key]).bool() {
            e.mem.set_u16(
                node + 8,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return;
        }
        node = e.mem.u32(node);
    }
    let fresh = e.vcall(map, 0x14, &args![]).u32();
    e.vcall(map, 0xc, &args![fresh, key, value]);
    let table = e.mem.u32(map + 8);
    let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    e.mem.set_u32(fresh, head);
    let table = e.mem.u32(map + 8);
    e.mem
        .set_u32(table.wrapping_add(index.wrapping_mul(4)), fresh);
    let count = e.mem.u32(map + 0xc);
    e.mem.set_u32(map + 0xc, count.wrapping_add(1));
}

// Typed from 00c749f0
pub fn moves_elements_front_to_back_or_back_to_front(
    e: &mut Engine,
    destination: u32,
    source: u32,
    count: u32,
) {
    if count == 0 {
        return;
    }
    if destination < source {
        for index in 0..count {
            let step = index.wrapping_mul(0x38);
            e.call(
                MEMMOVE,
                &args![
                    destination.wrapping_add(step),
                    source.wrapping_add(step),
                    0x38u32
                ],
            );
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let step = (index as u32).wrapping_mul(0x38);
            e.call(
                MEMMOVE,
                &args![
                    destination.wrapping_add(step),
                    source.wrapping_add(step),
                    0x38u32
                ],
            );
            index -= 1;
        }
    }
}

// Typed from 00c74b70
pub fn multiplies_two_quaternions_lane_by_lane(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr) {
    let a = load4(e, a.addr());
    let b = load4(e, b.addr());
    let minuend = [b[1] * a[2], b[2] * a[0], b[0] * a[1]];
    let subtrahend = [b[2] * a[1], b[0] * a[2], b[1] * a[0]];
    let products = [b[0] * a[0], b[1] * a[1], b[2] * a[2], b[3] * a[3]];
    let dot = (products[3] + products[1]) + (products[2] + products[0]);
    let mut result = [0.0f32; 4];
    for lane in 0..3 {
        let cross = minuend[lane] - subtrahend[lane];
        result[lane] = (a[3] * b[lane] + cross) - b[3] * a[lane];
    }
    result[3] = dot;
    store4(e, out.addr(), result);
}

// Typed from 00c74d50
pub fn converts_the_transform_through_a_normalised_quaternion(
    e: &mut Engine,
    destination: Ptr,
    source: Ptr,
) -> Ptr {
    const CONVERT: u32 = 0x004f_0180;
    let from = source.addr();
    let to = destination.addr();
    e.with_stack(0x10, |e, quaternion| {
        let q = quaternion.addr();
        copy_quiet(e, from + 0x1c, q);
        copy_quiet(e, from + 0x10, q + 4);
        copy_quiet(e, from + 0x14, q + 8);
        copy_quiet(e, from + 0x18, q + 0xc);
        e.call(0x00a3_8560, &args![quaternion]);
        e.call(CONVERT, &args![quaternion, destination]);
    });
    e.call(POINT_COPY, &args![to + 0x24, source]);
    copy_quiet(e, from + 0x20, to + 0x30);
    destination
}

// Typed from 00c74dd0
pub fn ni2hk_ov2(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    const TO_QUATERNION: u32 = 0x00a6_df40;
    let from = source.addr();
    let to = destination.addr();
    e.with_stack(0x10, |e, quaternion| {
        let q = quaternion.addr();
        e.call(TO_QUATERNION, &args![quaternion, source]);
        copy_quiet(e, q + 4, to + 0x10);
        copy_quiet(e, q + 8, to + 0x14);
        copy_quiet(e, q + 0xc, to + 0x18);
        copy_quiet(e, q, to + 0x1c);
    });
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(to + 0x10))
    );
    let factor: f32 = e.global(SCALE_FACTOR);
    let scaled = [0x24, 0x28, 0x2c].map(|offset| {
        crate::native::to_float(f64::from(e.mem.f32(from + offset)) * f64::from(factor))
    });
    store4(e, to, [scaled[0], scaled[1], scaled[2], 0.0]);
    let fill = e.mem.u32(from + 0x30);
    for offset in [0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(to + offset, fill);
    }
    destination
}

// Typed from 00c74ea0
pub fn aligns_up_and_stores_the_distance_below(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, size.wrapping_add(0x10)],
        )
        .u32();
    let shift = 0x10 - (raw.to_le_bytes()[0] & 0xf);
    let aligned = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(aligned.wrapping_sub(1), shift);
    aligned
}

// Typed from 00c74ed0
pub fn fills_the_record_with_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    let record = this.addr();
    for offset in [0, 2, 4, 6, 8] {
        e.mem.set_u16(record + offset, 0xffff);
    }
    copy16(e, CONSTANT_VECTOR_A, record + 0x10);
    copy_quiet(e, 0x0101_2054, record + 0x20);
    for offset in [0x24, 0x28, 0x2c, 0x30] {
        e.mem.set_f32(record + offset, 1.0);
    }
    copy16(e, CONSTANT_VECTOR_A, record + 0x40);
    copy16(e, CONSTANT_VECTOR_B, record + 0x50);
    copy16(e, CONSTANT_VECTOR_A, record + 0x60);
    copy16(e, CONSTANT_VECTOR_B, record + 0x70);
    e.mem.set_u8(record + 0x80, 1);
    e.mem.set_u8(record + 0x81, 0);
    this
}

// Typed from 00c75100
pub fn calls_slot_zero_with_one_inside_the_scope(e: &mut Engine, this: Ptr) {
    let (word, saved) = enter_scope(e);
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c75180
pub fn bhk_ragdoll_controller_get_capsule_bone_shape_info(e: &mut Engine, handle: u32) -> u32 {
    let holder = 'chain: {
        if handle == 0 {
            break 'chain 0;
        }
        let found = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(handle)));
        if found == 0 {
            break 'chain 0;
        }
        let shape = e.mem.u32(found + 0x10);
        if shape == 0 {
            break 'chain 0;
        }
        let object = e.mem.u32(shape + 8);
        if object == 0 {
            break 'chain 0;
        }
        e.call(EMPTY_LOCK, &args![shape]);
        let slot = object.wrapping_add(0x10);
        e.call(EMPTY_LOCK, &args![shape]);
        if slot == 0 {
            break 'chain 0;
        }
        let inner = e.mem.u32(slot);
        if inner == 0 {
            break 'chain 0;
        }
        e.mem.u32(inner + 8)
    };
    if holder == 0 {
        return 0;
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), handle);
        e.vcall(holder, 0xb4, &args![argument]).u32()
    })
}

// Typed from 00c75850
pub fn bhk_ragdoll_controller_is_powered_ragdoll(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let list = e.mem.u32(base + 0x48);
    if list == 0 {
        return false;
    }
    let count = e.mem.i32(list + 0x18);
    let mut ok = true;
    let mut index = 0;
    while index < count {
        if !ok {
            return false;
        }
        let array = e.mem.u32(list + 0x14);
        let entry = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        let data = e.mem.u32(entry + 0xc);
        if e.vcall(data, 0x20, &args![]).u32() == 0xd || e.vcall(data, 0x20, &args![]).u32() == 0xc
        {
            ok = false;
        } else {
            match e.vcall(data, 0x20, &args![]).u32() {
                2 => {
                    if e.mem.u32(data + 0xb0) == 0 {
                        ok = false;
                    }
                }
                7 => {
                    for getter in [0x00cd_ea20, 0x00cd_ea80, 0x00cd_eaa0] {
                        if e.call(getter, &args![data]).u32() == 0 {
                            ok = false;
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    ok && e.mem.u32(base + 0x48) != 0
}

// Typed from 00c760f0
pub fn constructs_each_element(e: &mut Engine, base: u32, count: u32) {
    for index in 0..count {
        let element = base.wrapping_add(index.wrapping_mul(0x38));
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.call(0x00a8_6bf0, &args![element + 4]);
        }
    }
}

// Typed from 00c76220
pub fn and_index_through_the_table_or_answer_zero(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let table = e.mem.u32(this.addr() + 0x20);
    let slot = e.mem.i32(table.wrapping_add(index.wrapping_mul(4)));
    if slot < 0 {
        return 0;
    }
    let entries = e.mem.u32(this.addr() + 8);
    e.mem
        .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)))
}

// Typed from 00c76350
pub fn bhk_ragdoll_controller_do_foot_ik(e: &mut Engine, this: Ptr, transform: u32) {
    let base = this.addr();
    let constants = load_pose_constants(e);
    e.with_stack(0x90, |e, input| {
        let input = input.addr();
        e.call(FOOT_INPUT_CONSTRUCT, &args![input]);
        for lane_offset in [0, 0x10, 0x20] {
            copy16(e, transform + lane_offset, input + 0x30 + lane_offset);
        }
        let flag = e.mem.u8(base + 0x223);
        let first = if flag == 0 {
            x87_quiet_bits(e.mem.u32(FOOT_INPUT_FIRST))
        } else {
            1.0f32.to_bits()
        };
        e.mem.set_u32(input + 0x68, first);
        for (source, field) in FOOT_INPUT_FLOATS {
            let bits = x87_quiet_bits(e.mem.u32(source));
            e.mem.set_u32(input + field, bits);
        }
        let idle = if flag == 0 {
            u8::from(e.mem.u8(base + 0x221) == 0)
        } else {
            0
        };
        e.mem.set_u8(input + 0x60, idle);
        e.mem.set_u32(input + 0x64, base);
        let pose = e.mem.u32(base + 0x88);
        let root = root_bone_transform(e, pose);
        let mut saved = load_transform(e, root);
        let height = x87_quiet(saved[0][2]);
        let offset = e.mem.f32(base + 0x23c);
        let shifted = crate::native::to_float(f64::from(height) + f64::from(offset));
        let scale = e.mem.f32(FOOT_HEIGHT_SCALE);
        let mut lifted =
            crate::native::to_float(f64::from(scale) * f64::from(offset) + f64::from(height));
        let delta = crate::native::to_float(f64::from(lifted) - f64::from(shifted));
        let limit = x87_quiet(e.mem.f32(FOOT_HEIGHT_LIMIT));
        if limit < delta {
            lifted = crate::native::to_float(f64::from(limit) + f64::from(shifted));
        }
        if -limit > delta {
            lifted = crate::native::to_float(f64::from(shifted) - f64::from(limit));
        }
        let rise = crate::native::to_float(f64::from(lifted) - f64::from(height));
        saved[0][2] = f32::from_bits(x87_quiet_bits(lifted.to_bits()));
        let fill = e.mem.f32(VECTOR_FILL);
        let target = addps([fill, fill, rise, fill], load4(e, input + 0x30));
        store4(e, input + 0x30, target);
        flag_descendants(e, pose, 0, &constants);
        let local = e.mem.u32(pose + 0x10);
        store_transform(e, local, &saved);
        let flags = e.mem.u32(pose + 0x1c);
        e.mem.set_u32(flags, 1);
        e.mem.set_u8(pose + 0x29, 0);
        let mut counter = 0u32;
        if e.mem.i32(base + 0x230) > 0 {
            let mut record = 0u32;
            loop {
                do_foot_ik_foot(e, base, input, record, counter, &constants);
                counter += 1;
                record += 0xd0;
                if counter as i32 >= e.mem.i32(base + 0x230) {
                    break;
                }
            }
        }
    });
    if e.mem.u8(base + 0x242) != 0 {
        e.mem.set_u8(base + 0x242, 0);
    }
    let selector = if e.mem.u8(base + 0x243) != 0 {
        1.0
    } else {
        x87_quiet(e.mem.f32(SELECTOR_DEFAULT))
    };
    let records = e.mem.u32(base + 0x22c);
    let first = x87_quiet(e.mem.f32(records + 4));
    let second = x87_quiet(e.mem.f32(records + 0xd4));
    let low = if first < second { first } else { second };
    let high = if second < first { first } else { second };
    let tracking = e.mem.u8(base + 0x221);
    if tracking == 0 {
        let mixed = crate::native::to_float(
            (1.0 - f64::from(selector)) * f64::from(high) + f64::from(low) * f64::from(selector),
        );
        let smoothing = e.mem.f32(SMOOTHING_SCALE);
        let scaled = crate::native::to_float(f64::from(mixed) * f64::from(smoothing));
        let current = e.mem.f32(base + 0x23c);
        e.mem.set_f32(
            base + 0x23c,
            crate::native::to_float(f64::from(scaled) + f64::from(current)),
        );
    }
    let value = x87_quiet(e.mem.f32(base + 0x23c));
    let lower = e.mem.f32(OFFSET_LOW);
    let limited = if value > lower { value } else { lower };
    let upper = e.mem.f32(OFFSET_HIGH);
    let limited = if limited < upper { limited } else { upper };
    e.mem.set_f32(base + 0x23c, limited);
    if tracking == 0 {
        e.mem.set_u8(base + 0x223, 0);
        return;
    }
    let decayed = crate::native::to_float(f64::from(limited) * e.mem.f64(OFFSET_DECAY));
    let steps = e.mem.u32(base + 0x228).wrapping_add(1);
    e.mem.set_u32(base + 0x228, steps);
    e.mem.set_f32(base + 0x23c, decayed);
    e.mem.set_u8(base + 0x223, 0);
    if e.mem.u32(DECAY_STEPS) == steps {
        e.mem.set_u32(base + 0x228, 0);
        e.mem.set_u8(base + 0x221, 0);
        e.mem.set_u8(base + 0x222, 0);
        e.mem.set_u8(base + 0x242, 1);
    }
}

// Typed from 00c79e20
pub fn bhk_ragdoll_controller_check_mappers_for_warnings(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mappers = e.mem.u32(base + 0x2a4);
    if mappers == 0 || e.mem.u32(mappers + 0x10) == 0 || e.mem.u32(mappers + 0x14) == 0 {
        return true;
    }
    let mut warned = false;
    let first = e.mem.u32(mappers + 0x10);
    let count = e.mem.i32(first + 0x1c);
    if count > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            let record = e.mem.u32(mapper + 0x18).wrapping_add(offset);
            let from = e.mem.u32(mapper + 0x10);
            let first_bones = e.mem.u32(from + 0x18);
            let word_a = i32::from(e.mem.i16(record));
            let word_b = i32::from(e.mem.i16(record + 2));
            let first_bone = first_bones.wrapping_add((word_a as u32).wrapping_mul(8));
            let to = e.mem.u32(mapper + 0x14);
            let second_bones = e.mem.u32(to + 0x18);
            let second_bone = second_bones.wrapping_add((word_b as u32).wrapping_mul(8));
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e
                .mem
                .i32(table.wrapping_add((word_b as u32).wrapping_mul(4)));
            let mut found = 0;
            if slot >= 0 {
                let entries = e.mem.u32(list + 8);
                let entry = e
                    .mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)));
                if entry != 0 {
                    let object = e.mem.u32(entry + 0xc);
                    if object != 0 {
                        found = e.call(CAST_OBJECT, &args![object, MAPPED_TYPE]).u32();
                    }
                }
            }
            if warn_if_misaligned(e, record, first_bone, second_bone, found, 0xc1f) {
                warned = true;
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            offset += 0x40;
            index += 1;
            if index >= e.mem.i32(mapper + 0x1c) {
                break;
            }
        }
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let second = e.mem.u32(mappers + 0x14);
    if e.mem.i32(second + 0x1c) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x14);
            let record = e.mem.u32(mapper + 0x18).wrapping_add(offset);
            let from = e.mem.u32(mapper + 0x10);
            let first_bones = e.mem.u32(from + 0x18);
            let to = e.mem.u32(mapper + 0x14);
            let second_bones = e.mem.u32(to + 0x18);
            let word_a = i32::from(e.mem.i16(record));
            let word_b = i32::from(e.mem.i16(record + 2));
            let first_bone = first_bones.wrapping_add((word_a as u32).wrapping_mul(8));
            let second_bone = second_bones.wrapping_add((word_b as u32).wrapping_mul(8));
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e
                .mem
                .i32(table.wrapping_add((word_a as u32).wrapping_mul(4)));
            let mut found = 0;
            if slot >= 0 {
                let entries = e.mem.u32(list + 8);
                let entry = e
                    .mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)));
                if entry != 0 {
                    let object = e.mem.u32(entry + 0xc);
                    if object != 0 {
                        let mut chain = e.vcall(object, 8, &args![]).u32();
                        while chain != 0 {
                            if chain == MAPPED_TYPE {
                                found = object;
                                break;
                            }
                            chain = e.mem.u32(chain + 4);
                        }
                    }
                }
            }
            if warn_if_misaligned(e, record, first_bone, second_bone, found, 0xc39) {
                warned = true;
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x14);
            offset += 0x40;
            index += 1;
            if index >= e.mem.i32(mapper + 0x1c) {
                break;
            }
        }
    }
    warned
}

// Typed from 00c7a230
pub fn bhk_ragdoll_controller_update_constraints_world(e: &mut Engine, this: Ptr, add_lanes: u8) {
    let list = e.mem.u32(this.addr() + 0x48);
    let array = e.mem.u32(list + 0x14);
    let first = e.mem.u32(array);
    let holder = if first != 0 { e.mem.u32(first + 8) } else { 0 };
    let worlds = e.mem.u32(list + 8);
    let world = e.mem.u32(worlds);
    if world == 0 {
        return;
    }
    let world_object = e.mem.u32(world + 8);
    if world_object == 0 {
        return;
    }
    if add_lanes != 0 {
        if holder != 0 {
            return;
        }
    } else if holder == 0 {
        return;
    }
    let target = e.mem.u32(world_object + 0x350);
    let count = e.mem.i32(list + 0x18);
    for index in 0..count {
        let array = e.mem.u32(list + 0x14);
        let entry = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        let held = e.mem.u32(entry + 8) != 0;
        if add_lanes != 0 && !held {
            e.call(0x00c6_b320, &args![target, entry]);
        } else if add_lanes == 0 && held {
            e.call(0x00c6_8d50, &args![target, entry]);
        }
    }
}

// Typed from 00c7a2d0
pub fn bhk_ragdoll_powered_constraint_controller_start_motors(e: &mut Engine, controller: u32) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    for index in 0..count {
        let (entry, data) = motor_constraint(e, controller, index as u32);
        if entry == 0 || data == 0 {
            continue;
        }
        match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
            2 => {
                e.call(0x00cb_8fe0, &args![data, entry, 1u32]);
                e.mem.set_f32(data + 0xac, 0.0);
            }
            7 => {
                e.call(0x00cd_f290, &args![data, entry, 1u32]);
                e.call(0x00cd_f230, &args![data, 0x0126_8370u32]);
            }
            _ => {}
        }
    }
}

// Typed from 00c7a380
pub fn bhk_ragdoll_powered_constraint_controller_stop_motors(e: &mut Engine, controller: u32) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    for index in 0..count {
        let (entry, data) = motor_constraint(e, controller, index as u32);
        if entry == 0 || data == 0 {
            continue;
        }
        match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
            2 => {
                e.call(0x00cb_8fe0, &args![data, entry, 0u32]);
            }
            7 => {
                e.call(0x00cd_f290, &args![data, entry, 0u32]);
            }
            _ => {}
        }
    }
}

// Typed from 00c7ba50
pub fn bhk_ragdoll_controller_do_pose_matching(
    e: &mut Engine,
    this: Ptr,
    pose: u32,
    target: u32,
    flag: u32,
) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let dx = crate::native::to_float(
        f64::from(e.mem.f32(base + 0x270)) - f64::from(e.mem.f32(world + 0x8c)),
    );
    let dy = crate::native::to_float(
        f64::from(e.mem.f32(base + 0x274)) - f64::from(e.mem.f32(world + 0x90)),
    );
    let dz = crate::native::to_float(
        f64::from(e.mem.f32(base + 0x278)) - f64::from(e.mem.f32(world + 0x94)),
    );
    let (dx, dy, dz) = (f64::from(dx), f64::from(dy), f64::from(dz));
    let sum = crate::native::to_float((dy * dy + dx * dx) + dz * dz);
    let distance = x87_quiet(e.call(X87_SQRT, &args![f64::from(sum)]).f32());
    let now = e.call(GET_TIMER, &args![]);
    let elapsed = (u64::from(now.edx) << 32 | u64::from(now.eax))
        .wrapping_sub(u64::from(e.mem.u32(base + 0x264)) << 32 | u64::from(e.mem.u32(base + 0x260)))
        as i64;
    let limit =
        (u64::from(e.mem.u32(base + 0x26c)) << 32 | u64::from(e.mem.u32(base + 0x268))) as i64;
    let run = elapsed > limit
        || (e.mem.u8(base + 0x284) != 0 && e.mem.f32(base + 0x27c) < distance)
        || e.mem.i32(base + 0x288) != -1;
    if !run {
        return;
    }
    let stored = e.mem.i32(base + 0x288);
    let objects = e.mem.u32(base + 0x48);
    let object = e.mem.u32(objects + 0x2c);
    if stored != -1 {
        let applier = e.mem.u32(base + 0x250);
        e.call(
            APPLY_CANDIDATE,
            &args![applier, target, object, stored as u32],
        );
        e.mem.set_u32(base + 0xc, 3);
        e.mem.set_u8(flag, 1);
        let chosen = e.mem.u32(base + 0x288);
        e.mem.set_u32(base + 0x258, chosen);
        e.mem.set_u32(base + 0x288, 0xffff_ffff);
    } else {
        for offset in [0, 4, 8] {
            let value = e.mem.u32(world + 0x8c + offset);
            e.mem.set_u32(base + 0x270 + offset, value);
        }
        let count = e.mem.i32(object + 0x1c);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let block = e.mem.u32(router);
        let size = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, block.wrapping_add(size));
        typed_call!(
            FAMILY,
            0x00ce_18f0,
            crate::havok::state_ops::hkaragdollinstance::hka_ragdoll_instance_get_pose_model_space(
                e,
                Ptr::new(objects),
                Ptr::new(block),
                Ptr::new(pose)
            )
        );
        let matching = e.mem.u32(base + 0x248);
        let index = e
            .call(FIND_BEST_CANDIDATE, &args![matching, block, base + 8])
            .u32();
        let score = e.mem.f32(base + 8);
        let limit = e.mem.f32(SCORE_LIMIT);
        let mut applies = false;
        if limit > score && index != e.mem.u32(base + 0x258) {
            e.mem.set_u32(base + 0x258, index);
            applies = index != 0xffff_ffff;
        }
        if applies {
            let applier = e.mem.u32(base + 0x250);
            e.call(APPLY_CANDIDATE, &args![applier, target, object, index]);
            e.mem.set_u32(base + 0xc, 3);
            e.mem.set_u8(flag, 1);
        } else if e.mem.u8(flag) == 0 {
            e.mem.set_u32(base + 0xc, 0);
            e.mem.set_u8(flag, 0);
            e.mem.set_u8(base + 4, 1);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, block);
    }
    let interval = x87_quiet(e.mem.f32(base + 0x280));
    let now = e.call(GET_TIMER, &args![]);
    e.mem.set_u32(base + 0x260, now.eax);
    e.mem.set_u32(base + 0x264, now.edx);
    let factor = e.global::<f32>(TICK_FACTOR);
    let ticks = e.call(
        FLOAT_TO_INT64,
        &args![f64::from(factor) * f64::from(interval)],
    );
    e.mem.set_u32(base + 0x268, ticks.eax);
    e.mem.set_u32(base + 0x26c, ticks.edx);
}

// Typed from 00c7bfd0
pub fn initialises_the_record_with_a_quiet_copy_of_the_float(e: &mut Engine, this: Ptr) -> Ptr {
    let record = this.addr();
    e.mem.set_f32(record + 0xc, 0.0);
    for offset in [0, 4, 8] {
        e.mem.set_u32(record + offset, 0);
    }
    copy_quiet(e, 0x0107_8a5c, record + 0x10);
    for offset in [0x14, 0x18] {
        e.mem.set_u32(record + offset, 0);
    }
    for offset in [0x1c, 0x28, 0x34] {
        e.mem.set_u32(record + offset, 0x8000_0000);
    }
    for offset in [0x20, 0x24, 0x2c, 0x30] {
        e.mem.set_u32(record + offset, 0);
    }
    e.mem.set_u8(record + 0x38, 1);
    e.mem.set_u8(record + 0x39, 1);
    e.mem.set_u32(record + 0x3c, 0);
    e.mem.set_f32(record + 0x4c, 1.0);
    e.mem.set_f32(record + 0x50, 1.0);
    for offset in [0x40, 0x44, 0x48] {
        e.mem.set_u32(record + offset, 0);
    }
    this
}

// Typed from 00c7c030
pub fn empties_its_four_arrays_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_havok_array(e, base + 0x2c, 4);
    release_havok_array(e, base + 0x1c, 4);
    release_havok_array(e, base + 0x10, 0x30);
    release_havok_array(e, base + 4, 0x30);
}

// Typed from 00c7c2b0
pub fn empties_its_three_arrays_of_eight_byte_elements(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_havok_array(e, base + 0x2c, 8);
    release_havok_array(e, base + 0x20, 8);
    release_havok_array(e, base + 0x14, 8);
}

// Typed from 00c7dc40
pub fn hka_skeleton_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(base + 0x40);
    let data = e.mem.u32(base + 0x3c);
    for index in 0..count.max(0) as u32 {
        let slot = data.wrapping_add(index.wrapping_mul(8));
        let element = e.mem.u32(slot);
        if element != 0 {
            e.call(ELEMENT_DESTRUCT, &args![element]);
        }
        e.mem.set_u32(slot, 0);
    }
    free_havok_array(e, allocator, base + 0x3c, 8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(base + 0x34);
    let data = e.mem.u32(base + 0x30);
    for index in 0..count.max(0) as u32 {
        e.call(
            STRING_PTR_DESTRUCT,
            &args![data.wrapping_add(index.wrapping_mul(4))],
        );
    }
    free_havok_array(e, allocator, base + 0x30, 4);
    release_havok_array(e, base + 0x24, 0x30);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(base + 0x1c);
    let data = e.mem.u32(base + 0x18);
    for index in 0..count.max(0) as u32 {
        e.call(
            STRING_PTR_DESTRUCT,
            &args![data.wrapping_add(index.wrapping_mul(8))],
        );
    }
    free_havok_array(e, allocator, base + 0x18, 8);
    release_havok_array(e, base + 0xc, 2);
    e.call(STRING_PTR_DESTRUCT, &args![base + 8]);
    e.mem.set_u32(base, SKELETON_VTABLE);
}
