use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const MEM_COPY: u32 = 0x00cb_1260;
fn bone_count(e: &Engine, pose: u32) -> i32 {
    e.mem.u32(e.mem.u32(pose) + 0x1c) as i32
}
fn flag_address(e: &Engine, pose: u32, index: i32) -> u32 {
    e.mem
        .u32(pose + 0x1c)
        .wrapping_add((index as u32).wrapping_mul(4))
}
fn clear_flags(e: &mut Engine, pose: u32, index: i32, mask: u32) {
    let at = flag_address(e, pose, index);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word & mask);
}
fn compose_model(e: &mut Engine, pose: u32, index: i32, parent: i32) {
    let local = element(e.mem.u32(pose + 4), index);
    let model = e.mem.u32(pose + 0x10);
    let parent_block = element(model, parent);
    let moved = rotate_and_move(
        e,
        load_vec(e, parent_block + 0x10),
        load_vec(e, local),
        load_vec(e, parent_block),
    );
    let own = element(model, index);
    store_vec(e, own, moved);
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(own + 0x10),
            Ptr::new(parent_block + 0x10),
            Ptr::new(local + 0x10)
        )
    );
    let scale = mul4(load_vec(e, parent_block + 0x20), load_vec(e, local + 0x20));
    store_vec(e, own + 0x20, scale);
}
fn copy_transform(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 0x10, 0x20] {
        copy_vec(e, from + offset, to + offset);
    }
}
fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(0x30))
}
fn parent_word(e: &Engine, pose: u32, index: i32) -> u16 {
    let parents = e.mem.u32(e.mem.u32(pose) + 0xc);
    e.mem
        .u16(parents.wrapping_add((index as u32).wrapping_mul(2)))
}
fn set_flags(e: &mut Engine, pose: u32, index: i32, bits: u32) {
    let at = flag_address(e, pose, index);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word | bits);
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn update_local(e: &mut Engine, pose: u32, index: i32, parent: u16) {
    let model = e.mem.u32(pose + 0x10);
    if parent == 0xffff {
        let local = element(e.mem.u32(pose + 4), index);
        copy_transform(e, element(model, index), local);
    } else {
        let parent = i32::from(parent as i16);
        let parent_block = if e.mem.u8(flag_address(e, pose, parent)) & 2 == 0 {
            element(model, parent)
        } else {
            typed_call!(
                FAMILY,
                0x00cd_a180,
                crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                    e,
                    Ptr::new(pose),
                    parent
                )
            )
        };
        let parent_translation = load_vec(e, parent_block);
        let raw_rotation = load_vec(e, parent_block + 0x10);

        let w = [raw_rotation[3]; 4];
        let cross = sub4(
            mul4(
                shufps(parent_translation, parent_translation, 0xc9),
                shufps(raw_rotation, raw_rotation, 0xd2),
            ),
            mul4(
                shufps(parent_translation, parent_translation, 0xd2),
                shufps(raw_rotation, raw_rotation, 0xc9),
            ),
        );
        let dot = dot3(parent_translation, raw_rotation);
        let half = add4(
            mul4(cross, w),
            add4(
                mul4(
                    add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)),
                    parent_translation,
                ),
                mul4([dot; 4], raw_rotation),
            ),
        );
        let negated = xor_bits(add4(half, half), load_bits(e, SIGN_BITS));
        let inverse_rotation = xor_bits(raw_rotation, load_bits(e, SIGN_BITS_XYZ));
        let scale = load_vec(e, parent_block + 0x20);
        let ones = load_vec(e, ONE_LANES);
        let lanes = shufps(scale, unpckhps(scale, ones), 0xc4);
        let mask = load_bits(e, MASK_XYZ);
        let inverse_scale: Vec4 = std::array::from_fn(|lane| {
            f32::from_bits(refined_reciprocal(lanes[lane]).to_bits() & mask[lane])
        });
        let own = element(model, index);
        let local = element(e.mem.u32(pose + 4), index);
        let half = rotate_half(e, inverse_rotation, load_vec(e, own));
        e.with_stack(0x10, |e, spill| {
            store_vec(e, spill.addr(), inverse_rotation);
            store_vec(e, local, add4(add4(half, half), negated));
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(local + 0x10),
                    Ptr::new(spill.addr()),
                    Ptr::new(own + 0x10)
                )
            );
        });
        let scaled = mul4(load_vec(e, own + 0x20), inverse_scale);
        store_vec(e, local + 0x20, scaled);
    }
    clear_flags(e, pose, index, 0xffff_fffe);
}
const MASK_XYZ: u32 = 0x010c_4c10;
const ONE_LANES: u32 = 0x010c_7170;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn refined_reciprocal(x: f32) -> f32 {
    let r = rcp_estimate(x);
    (r + r) - (r * x) * r
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn mark_later_bones(e: &mut Engine, pose: u32, bone: i32) {
    let count = bone_count(e, pose);
    set_flags(e, pose, bone, 4);
    let mut index = bone.wrapping_add(1);
    while index < count {
        let parent = parent_word(e, pose, index);
        if parent != 0xffff && e.mem.u8(flag_address(e, pose, i32::from(parent as i16))) & 4 != 0 {
            if e.mem.u8(flag_address(e, pose, index)) & 1 != 0 {
                update_local(e, pose, index, parent);
            }
            set_flags(e, pose, index, 4);
            e.mem.set_u8(pose + 0x28, 0);
        }
        index += 1;
    }
    let mut index = bone.wrapping_add(1);
    while index < count {
        let at = flag_address(e, pose, index);
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        index += 1;
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const COPY_MODEL_TRANSFORMS: u32 = 0x00cd_9f60;
fn grow_array(e: &mut Engine, array: u32, wanted: i32, element: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let reserve = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                reserve,
                element as i32
            )
        );
    }
}
// Typed from 00cd9f10
pub fn copying_transforms_in_marks_the_other_space_stale(e: &mut Engine, this: Ptr, source: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let from = e.mem.u32(source.addr());
    let local = e.mem.u32(pose + 4);
    e.call(
        MEM_COPY,
        &args![local, from, (count as u32).wrapping_mul(0x30)],
    );
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 1);
    e.mem.set_u8(pose + 0x28, 0);
}

// Typed from 00cd9fb0
pub fn the_local_transform_getter_marks_every_model_transform_stale(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 1);
    pose + 4
}

// Typed from 00cda110
pub fn hka_pose_set_to_reference_pose(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    let skeleton = e.mem.u32(pose);
    let count = e.mem.u32(skeleton + 0x1c);
    let reference = e.mem.u32(skeleton + 0x24);
    let local = e.mem.u32(pose + 4);
    e.call(MEM_COPY, &args![local, reference, count.wrapping_mul(0x30)]);
    let mut index = 0;
    while index < bone_count(e, pose) {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 1);
    let slots = e.mem.u32(skeleton + 0x34) as i32;
    if slots > 0 {
        let floats = e.mem.u32(pose + 0x2c);
        let mut index = 0;
        while index < e.mem.u32(skeleton + 0x34) as i32 {
            e.mem.set_f32(floats.wrapping_add(4 * index as u32), 0.0);
            index += 1;
        }
    }
}

// Typed from 00cda180
pub fn hka_pose_calculate_bone_model_space(e: &mut Engine, this: Ptr, bone: i32) -> u32 {
    let pose = this.addr();
    let mut index = bone;
    while e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
        let parent = parent_word(e, pose, index);
        if parent == 0xffff {
            let local = element(e.mem.u32(pose + 4), index);
            let model = element(e.mem.u32(pose + 0x10), index);
            copy_transform(e, local, model);
            clear_flags(e, pose, index, 0xffff_fffd);
            break;
        }
        set_flags(e, pose, index, 8);
        index = i32::from(parent as i16);
    }
    index = index.wrapping_add(1);
    while index <= bone {
        if e.mem.u8(flag_address(e, pose, index)) & 8 != 0 {
            let parent = i32::from(parent_word(e, pose, index) as i16);
            compose_model(e, pose, index, parent);
            clear_flags(e, pose, index, 0xffff_fff5);
        }
        index += 1;
    }
    element(e.mem.u32(pose + 0x10), bone)
}

// Typed from 00cda340
pub fn hka_pose_sync_model_space(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    if e.mem.u8(pose + 0x28) != 0 {
        return;
    }
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        if e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
            let parent = parent_word(e, pose, index);
            if parent == 0xffff {
                let local = element(e.mem.u32(pose + 4), index);
                let model = element(e.mem.u32(pose + 0x10), index);
                copy_transform(e, local, model);
            } else {
                compose_model(e, pose, index, i32::from(parent as i16));
            }
            clear_flags(e, pose, index, 0xffff_fffd);
        }
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 1);
}

// Typed from 00cda4b0
pub fn hka_pose_access_synced_pose_model_space(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00cd_a340,
        crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, this)
    );
    typed_call!(FAMILY,0x00cd_9fe0, crate::havok::sdk::support_90_sets_every_word_to_one_and_flags_the_object::sets_every_word_to_one_and_flags_the_object(e, this))
}

// Typed from 00cda4c0
pub fn reference_translations_follow_the_parents_and_mark_the_bones(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    typed_call!(
        FAMILY,
        0x00cd_a340,
        crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, this)
    );
    let mut index = 0;
    while index < count {
        let skeleton = e.mem.u32(pose);
        let records = e.mem.u32(skeleton + 0x18);
        let marked = e
            .mem
            .u8(records.wrapping_add((index as u32).wrapping_mul(8)) + 4)
            != 0;
        let parent = parent_word(e, pose, index);
        if marked {
            let reference = element(e.mem.u32(skeleton + 0x24), index);
            let model = e.mem.u32(pose + 0x10);
            let own = element(model, index);
            if parent == 0xffff {
                copy_vec(e, reference, own);
            } else {
                let parent_block = element(model, i32::from(parent as i16));
                let half = rotate_half(e, load_vec(e, parent_block + 0x10), load_vec(e, reference));
                store_vec(e, own, add4(half, half));
                let moved = add4(load_vec(e, parent_block), load_vec(e, own));
                store_vec(e, own, moved);
            }
            set_flags(e, pose, index, 1);
            set_flags(e, pose, index, 4);
        } else if parent != 0xffff
            && e.mem.u8(flag_address(e, pose, i32::from(parent as i16))) & 4 != 0
        {
            set_flags(e, pose, index, 1);
        }
        index += 1;
    }
    let flag_count = e.mem.u32(pose + 0x20) as i32;
    let mut index = 0;
    while index < flag_count {
        clear_flags(e, pose, index, 0xffff_ffe3);
        index += 1;
    }
}

// Typed from 00cda610
pub fn the_bounding_box_folds_in_every_model_translation(e: &mut Engine, this: Ptr, out: Ptr) {
    let pose = this.addr();
    let out = out.addr();
    let minimum = e.mem.f32(BOX_MINIMUM_START);
    store_vec(e, out, [minimum; 4]);
    let maximum = e.mem.f32(BOX_MAXIMUM_START);
    store_vec(e, out + 0x10, [maximum; 4]);
    let count = bone_count(e, pose);
    typed_call!(
        FAMILY,
        0x00cd_a340,
        crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, this)
    );
    let mut index = 0;
    while index < count {
        let translation = load_vec(e, element(e.mem.u32(pose + 0x10), index));
        let lowest = load_vec(e, out);
        let folded: Vec4 = std::array::from_fn(|lane| minps(lowest[lane], translation[lane]));
        store_vec(e, out, folded);
        let highest = load_vec(e, out + 0x10);
        let translation = load_vec(e, element(e.mem.u32(pose + 0x10), index));
        let folded: Vec4 = std::array::from_fn(|lane| maxps(highest[lane], translation[lane]));
        store_vec(e, out + 0x10, folded);
        index += 1;
    }
}

// Typed from 00cda690
pub fn hka_pose_sync_local_space(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    if e.mem.u8(pose + 0x29) != 0 {
        return;
    }
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        if e.mem.u8(flag_address(e, pose, index)) & 1 != 0 {
            let parent = parent_word(e, pose, index);
            update_local(e, pose, index, parent);
        }
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 1);
}

// Typed from 00cda8e0
pub fn hka_pose_access_bone_local_space(e: &mut Engine, this: Ptr, bone: i32) -> u32 {
    let pose = this.addr();
    mark_later_bones(e, pose, bone);
    if e.mem.u8(flag_address(e, pose, bone)) & 1 != 0 {
        let parent = parent_word(e, pose, bone);
        update_local(e, pose, bone, parent);
    }
    let at = flag_address(e, pose, bone);
    e.mem.set_u32(at, 2);
    e.mem.set_u8(pose + 0x28, 0);
    element(e.mem.u32(pose + 4), bone)
}

// Typed from 00cdad80
pub fn accessing_a_bone_model_transform_marks_its_children_or_descendants(
    e: &mut Engine,
    this: Ptr,
    bone: i32,
    keep_children: u32,
) -> u32 {
    let pose = this.addr();
    if keep_children == 0 {
        let count = bone_count(e, pose);
        let mut index = bone.wrapping_add(1);
        while index < count {
            if i32::from(parent_word(e, pose, index) as i16) == bone {
                if e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
                    typed_call!(
                        FAMILY,
                        0x00cd_a180,
                        crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                            e, this, index
                        )
                    );
                }
                let at = flag_address(e, pose, index);
                e.mem.set_u32(at, 1);
                e.mem.set_u8(pose + 0x29, 0);
            }
            index += 1;
        }
    } else {
        mark_later_bones(e, pose, bone);
    }
    if e.mem.u8(flag_address(e, pose, bone)) & 2 != 0 {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(e, this, bone)
        );
    }
    let at = flag_address(e, pose, bone);
    e.mem.set_u32(at, 1);
    e.mem.set_u8(pose + 0x29, 0);
    element(e.mem.u32(pose + 0x10), bone)
}

// Typed from 00cdb150
pub fn sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots(
    e: &mut Engine,
    this: Ptr,
    mode: u32,
    _unused_2: u32,
    source: Ptr,
) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count as u32);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count as u32);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count as u32);
    if mode == 1 {
        typed_call!(
            FAMILY,
            0x00cd_9f10,
            crate::havok::object_ops::hkapose::copying_transforms_in_marks_the_other_space_stale(
                e, this, source
            )
        );
    } else {
        e.call(COPY_MODEL_TRANSFORMS, &args![this, source]);
    }
    let slots = pose + 0x2c;
    let rounded = (e.mem.u32(e.mem.u32(pose) + 0x34) as i32).wrapping_add(3) & !3;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if ((e.mem.u32(slots + 8) & CAPACITY_MASK) as i32) < rounded {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(slots),
                rounded,
                4u32 as i32
            )
        );
    }
    let wanted = e.mem.u32(e.mem.u32(pose) + 0x34) as i32;
    grow_array(e, slots, wanted, 4);
    let size = e.mem.u32(slots + 4) as i32;
    let data = e.mem.u32(slots);
    let mut at = data.wrapping_add((size as u32).wrapping_mul(4));
    if wanted.wrapping_sub(size) > 0 {
        for _ in 0..wanted.wrapping_sub(size) {
            e.mem.set_u32(at, 0);
            at = at.wrapping_add(4);
        }
    }
    e.mem.set_u32(slots + 4, wanted as u32);
}

// Typed from 00cdb290
pub fn hka_pose_get_synced_pose_local_space(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00cd_a690,
        crate::havok::object_ops::hkapose::hka_pose_sync_local_space(e, this)
    );
    this.addr() + 4
}
