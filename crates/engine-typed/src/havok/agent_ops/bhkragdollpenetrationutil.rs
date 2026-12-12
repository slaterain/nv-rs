use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const SKELETON_VTABLE: u32 = 0x010c_4dec;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_ASSIGN_COPY: u32 = 0x00cb_0c30;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
fn add_extra_bones(e: &mut Engine, skeleton: u32, body_count: u32, extras: u32, map_data: u32) {
    let two = e.global::<f64>(TWO_DOUBLE);
    let mut record = 0u32;
    while record < e.mem.u32(extras + 8) {
        let entry = e.mem.u32(e.mem.u32(extras + 4) + 4 * record);
        let body = e.mem.u32(entry + 8);
        let parent = e.mem.u32(map_data + 4 * record);
        let shape = e.mem.u32(body + 0x10);
        if shape != 0 {
            let kind = e.mem.u32(shape + 0xc);
            let mut position = splat(0.0);
            if kind == 5 {
                let end_a = load_vec(e, shape + 0x20);
                let end_b = load_vec(e, shape + 0x30);
                let length_a = pair_length(end_a);
                let length_b = pair_length(end_b);
                let chosen = if length_b < length_a { end_a } else { end_b };
                let radius = x87_quiet(e.mem.f32(shape + 0x10));
                let half = e.global::<f32>(HALF);
                let three = e.global::<f32>(THREE);
                let difference = subps(end_a, end_b);
                let squares = mulps(difference, difference);
                let sum = squares[2] + (squares[1] + squares[0]);
                let inverse = refined_rsqrt(sum, half, three);
                let offset = mulps(mulps(splat(inverse), difference), splat(radius));
                position = addps(chosen, offset);
            }
            if kind == 4 || kind == 6 || kind == 1 {
                let radius = x87_quiet(e.mem.f32(shape + 0x10));
                position[0] = crate::native::to_float(f64::from(radius) * two);
            }
            let name = e.mem.u32(body + 0x74);
            e.with_stack(0x30, |e, buffer| {
                if name & !1 != 0 {
                    e.call(STRNCPY_S, &args![buffer, 0x29u32, name & !1, 0x28u32]);
                    e.mem.set_u8(buffer.addr() + 0x28, 0);
                } else {
                    e.call(STRCPY_S, &args![buffer, 0x28u32, NO_NAME_TEXT]);
                }
                e.call(STRCAT_S, &args![buffer, 0x2du32, NUB_SUFFIX]);
                let bones_data = e.mem.u32(skeleton + 0x18);
                let target = bones_data + 8 * (body_count + record);
                let duplicate = typed_call!(
                    FAMILY,
                    0x00cb_1410,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, buffer.addr())
                );
                e.call(STRING_PTR_ASSIGN, &args![target, duplicate]);
            });
            let bones_data = e.mem.u32(skeleton + 0x18);
            e.mem.set_u8(bones_data + 8 * (body_count + record) + 4, 1);
            let parent_indices = e.mem.u32(skeleton + 0xc);
            e.mem.set_u16(
                parent_indices + 2 * (body_count + record),
                u16::from_le_bytes([parent.to_le_bytes()[0], parent.to_le_bytes()[1]]),
            );
            let pose = e.mem.u32(skeleton + 0x24) + 0x30 * (body_count + record);
            store_vec(e, pose, splat(0.0));
            let identity = load_vec(e, IDENTITY_QUATERNION);
            store_vec(e, pose + 0x10, identity);
            let one = e.global::<f32>(ONE);
            store_vec(e, pose + 0x20, splat(one));
            let pose = e.mem.u32(skeleton + 0x24) + 0x30 * (body_count + record);
            store_vec(e, pose, position);
        }
        record += 1;
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn relative_transform(e: &mut Engine, destination: u32, rigid_body: u32, parent_body: u32) {
    e.with_stack(0x70, |e, block| {
        let child = block.addr();
        let parent = block.addr() + 0x30;
        let conjugate = block.addr() + 0x60;
        typed_call!(
            FAMILY,
            0x00ce_5070,
            crate::havok::world::qs_from_transform(e, Ptr::new(child), Ptr::new(rigid_body + 0xf0))
        );
        typed_call!(
            FAMILY,
            0x00ce_5070,
            crate::havok::world::qs_from_transform(
                e,
                Ptr::new(parent),
                Ptr::new(parent_body + 0xf0)
            )
        );
        let minus_half = load_vec(e, MINUS_HALF_VECTOR);
        let q_parent = load_vec(e, parent + 0x10);
        let t_parent = load_vec(e, parent);
        let w = splat(q_parent[3]);
        let h = addps(mulps(w, w), minus_half);
        let dot = sum_xyz(mulps(q_parent, t_parent));
        let along = mulps(q_parent, splat(dot));
        let a = mulps(
            shufps(t_parent, t_parent, 0xc9),
            shufps(q_parent, q_parent, 0xd2),
        );
        let b = mulps(
            shufps(t_parent, t_parent, 0xd2),
            shufps(q_parent, q_parent, 0xc9),
        );
        let mut sum = addps(mulps(t_parent, h), along);
        sum = addps(sum, mulps(subps(a, b), w));
        let doubled = addps(sum, sum);
        let sign_all = load_mask(e, SIGN_MASK_ALL);
        let base = bitwise(doubled, sign_all, |x, m| x ^ m);
        let sign_xyz = load_mask(e, SIGN_MASK_XYZ);
        let conj = bitwise(q_parent, sign_xyz, |x, m| x ^ m);

        let s_parent = load_vec(e, parent + 0x20);
        let unit = load_vec(e, UNIT_SCALE_VECTOR);
        let unpacked = [s_parent[2], unit[2], s_parent[3], unit[3]];
        let scale = shufps(s_parent, unpacked, 0xc4);
        let reciprocal = [
            rcp_estimate(scale[0]),
            rcp_estimate(scale[1]),
            rcp_estimate(scale[2]),
            rcp_estimate(scale[3]),
        ];
        let refined = subps(
            addps(reciprocal, reciprocal),
            mulps(mulps(reciprocal, scale), reciprocal),
        );
        let lane_mask = load_mask(e, LANE_MASK_XYZ);
        let inverse_scale = bitwise(refined, lane_mask, |x, m| x & m);
        let w2 = splat(conj[3]);
        let h2 = addps(mulps(w2, w2), minus_half);
        store_vec(e, conjugate, conj);
        let t_child = load_vec(e, child);
        let along2 = mulps(conj, splat(sum_xyz(mulps(conj, t_child))));
        let a2 = mulps(shufps(conj, conj, 0xc9), shufps(t_child, t_child, 0xd2));
        let b2 = mulps(shufps(conj, conj, 0xd2), shufps(t_child, t_child, 0xc9));
        let mut result = addps(mulps(t_child, h2), along2);
        result = addps(result, mulps(subps(a2, b2), w2));
        let result = addps(addps(result, result), base);
        store_vec(e, destination, result);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(destination + 0x10),
                Ptr::new(conjugate),
                Ptr::new(child + 0x10)
            )
        );
        let s_child = load_vec(e, child + 0x20);
        store_vec(e, destination + 0x20, mulps(s_child, inverse_scale));
    });
}
fn report_missing_name(e: &mut Engine) {
    e.with_stack(0x200, |e, buffer| {
        e.with_stack(0x10, |e, stream| {
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, stream, buffer.addr(), 0x200u32));
            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, stream, Ptr::new(NAME_MISSING_TEXT)));
            let reporter = e.global::<u32>(ERROR_OBJECT);
            e.vcall(
                reporter,
                0xc,
                &args![
                    1u32,
                    NAME_MISSING_ID,
                    buffer,
                    SOURCE_FILE_TEXT,
                    NAME_MISSING_LINE
                ],
            );
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, stream.cast()));
        });
    });
}
fn reserve(e: &mut Engine, array: u32, needed: i32, element: u32, double: bool) {
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < needed {
        let new_capacity = if double && 2 * capacity > needed {
            2 * capacity
        } else {
            needed
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                element as i32
            )
        );
    }
}
const ERROR_OBJECT: u32 = 0x0126_8360;
const HALF: u32 = 0x0101_6248;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const LANE_MASK_XYZ: u32 = 0x010c_4c10;
const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;
const NAME_MISSING_ID: u32 = 0xabba_cc14;
const NAME_MISSING_LINE: u32 = 0x2d1;
const NAME_MISSING_TEXT: u32 = 0x010c_7384;
const NO_NAME_TEXT: u32 = 0x010c_30bc;
const NUB_SUFFIX: u32 = 0x010c_732c;
const ONE: u32 = 0x0101_2068;
const SIGN_MASK_ALL: u32 = 0x010c_44d0;
const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
const SOURCE_FILE_TEXT: u32 = 0x010c_7338;
const STRCAT_S: u32 = 0x00ec_6bd2;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRNCPY_S: u32 = 0x00ec_8d5f;
const THREE: u32 = 0x0101_7718;
const TWO_DOUBLE: u32 = 0x0101_1590;
const UNIT_SCALE_VECTOR: u32 = 0x010c_7170;
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn bitwise(a: Vec4, mask: [u32; 4], combine: fn(u32, u32) -> u32) -> Vec4 {
    [
        f32::from_bits(combine(a[0].to_bits(), mask[0])),
        f32::from_bits(combine(a[1].to_bits(), mask[1])),
        f32::from_bits(combine(a[2].to_bits(), mask[2])),
        f32::from_bits(combine(a[3].to_bits(), mask[3])),
    ]
}
fn load_mask(e: &Engine, address: u32) -> [u32; 4] {
    [
        e.mem.u32(address),
        e.mem.u32(address + 4),
        e.mem.u32(address + 8),
        e.mem.u32(address + 12),
    ]
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn pair_length(v: Vec4) -> f32 {
    let s = mulps(v, v);
    ((s[3] + s[1]) + (s[2] + s[0])).sqrt()
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn refined_rsqrt(sum: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == 0.0 {
        0.0
    } else {
        value
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let select = |lane: u8| usize::from((imm >> (2 * lane)) & 3);
    [
        dst[select(0)],
        dst[select(1)],
        src[select(2)],
        src[select(3)],
    ]
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn sum_xyz(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
type Vec4 = [f32; 4];
// Typed from 00ca21c0
pub fn bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll(
    e: &mut Engine,
    _this: Ptr,
    bodies: Ptr,
    parents: Ptr,
    extras: Ptr,
) -> Ptr {
    let bodies = bodies.addr();
    let parents = parents.addr();
    let extras = extras.addr();
    let heap = allocator(e);
    let skeleton = e.vcall(heap, 4, &args![0x48u32]).u32();
    e.mem.set_u16(skeleton + 4, 0x48);
    e.mem.set_u16(skeleton + 6, 1);
    e.mem.set_u32(skeleton, SKELETON_VTABLE);
    e.call(STRING_PTR_CONSTRUCT, &args![skeleton + 8]);
    for (data, size, capacity) in [
        (0xc, 0x10, 0x14),
        (0x18, 0x1c, 0x20),
        (0x24, 0x28, 0x2c),
        (0x30, 0x34, 0x38),
        (0x3c, 0x40, 0x44),
    ] {
        e.mem.set_u32(skeleton + data, 0);
        e.mem.set_u32(skeleton + size, 0);
        e.mem.set_u32(skeleton + capacity, 0x8000_0000);
    }
    let body_count = e.mem.i32(bodies + 4);
    let extra_count = e.mem.u32(extras + 8) as i32;
    let total = body_count.wrapping_add(extra_count);
    reserve(e, skeleton + 0xc, total, 2, true);
    e.mem.set_u32(skeleton + 0x10, total as u32);
    reserve(e, skeleton + 0x24, total, 0x30, true);
    e.mem.set_u32(skeleton + 0x28, total as u32);
    reserve(e, skeleton + 0x18, total, 8, true);
    let bones_size = e.mem.i32(skeleton + 0x1c);
    let bones_data = e.mem.u32(skeleton + 0x18);
    if bones_size - total > 0 {
        for bone in 0..(bones_size - total) {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(
                    e,
                    Ptr::new(bones_data + 8 * (total + bone) as u32)
                )
            );
        }
    }
    let first_new = e.mem.i32(skeleton + 0x1c);
    let bones_data = e.mem.u32(skeleton + 0x18);
    if total - first_new > 0 {
        for bone in 0..(total - first_new) {
            let element = bones_data + 8 * (first_new + bone) as u32;
            e.call(STRING_PTR_CONSTRUCT, &args![element]);
            e.mem.set_u8(element + 4, 0);
        }
    }
    e.mem.set_u32(skeleton + 0x1c, total as u32);
    // The map from extra record to the body index it belongs to: an hkArray<int> of
    // `extra_count` items from the allocator's sized-allocation slot 0xC.
    let extra_total = e.mem.u32(extras + 8);
    let heap = allocator(e);
    let map_data;
    let mut map_capacity;
    if extra_total == 0 {
        map_data = 0;
        map_capacity = 0x8000_0000u32;
    } else {
        let granted = e.with_stack(4, |e, request| {
            e.mem.set_u32(request.addr(), extra_total * 4);
            let block = e.vcall(heap, 0xc, &args![request]).u32();
            (block, e.mem.i32(request.addr()))
        });
        map_data = granted.0;
        let items = (granted.1 + ((granted.1 >> 31) & 3)) >> 2;
        map_capacity = items as u32;
        if items == 0 {
            map_capacity = 0x8000_0000;
        }
    }
    for body in 0..body_count.max(0) as u32 {
        let mut parent: i32 = -1;
        if body != 0 {
            let previous = e.mem.u32(e.mem.u32(parents) + 4 * (body - 1));
            let wanted = e.mem.u32(previous + 0x18);
            let mut search = 0u32;
            while search < body {
                if e.mem.u32(e.mem.u32(bodies) + 4 * search) == wanted {
                    parent = search as i32;
                    break;
                }
                search += 1;
            }
        }
        let parent_indices = e.mem.u32(skeleton + 0xc);
        e.mem.set_u16(
            parent_indices + 2 * body,
            u16::from_le_bytes([parent.to_le_bytes()[0], parent.to_le_bytes()[1]]),
        );
        let rigid_body = e.mem.u32(e.mem.u32(bodies) + 4 * body);
        let mut record = 0u32;
        while record < e.mem.u32(extras + 8) {
            let entry = e.mem.u32(e.mem.u32(extras + 4) + 4 * record);
            if rigid_body == e.mem.u32(entry + 8) {
                e.mem.set_u32(map_data + 4 * record, body);
            }
            record += 1;
        }
        let pose = e.mem.u32(skeleton + 0x24) + 0x30 * body;
        if parent >= 0 {
            let parent_body = e.mem.u32(e.mem.u32(bodies) + 4 * parent as u32);
            relative_transform(e, pose, rigid_body, parent_body);
        } else {
            typed_call!(
                FAMILY,
                0x00ce_5070,
                crate::havok::world::qs_from_transform(
                    e,
                    Ptr::new(pose),
                    Ptr::new(rigid_body + 0xf0)
                )
            );
        }
        let name_pointer = e.mem.u32(rigid_body + 0x74) & !1;
        let bones_data = e.mem.u32(skeleton + 0x18);
        let target = bones_data + 8 * body;
        let text = if name_pointer != 0 {
            typed_call!(
                FAMILY,
                0x00cb_1410,
                crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, name_pointer)
            )
        } else {
            report_missing_name(e);
            0
        };
        e.call(STRING_PTR_ASSIGN, &args![target, text]);
        let bones_data = e.mem.u32(skeleton + 0x18);
        e.mem.set_u8(bones_data + 8 * body + 4, u8::from(body != 0));
    }
    add_extra_bones(e, skeleton, body_count as u32, extras, map_data);
    if e.mem.u32(skeleton + 0x1c) == 0 {
        e.call(STRING_PTR_ASSIGN, &args![skeleton + 8, 0u32]);
    } else {
        let first_bone = e.mem.u32(skeleton + 0x18);
        e.call(STRING_PTR_ASSIGN_COPY, &args![skeleton + 8, first_bone]);
    }
    let heap = allocator(e);
    if map_capacity & 0x8000_0000 == 0 {
        e.vcall(
            heap,
            0x10,
            &args![map_data, (map_capacity & 0x3fff_ffff) * 4],
        );
    }
    Ptr::new(skeleton)
}
