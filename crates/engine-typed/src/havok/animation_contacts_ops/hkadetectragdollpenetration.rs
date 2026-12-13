use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_START_MAXIMUM: u32 = 0x0104_e148;
const BOX_START_MINIMUM: u32 = 0x0104_da48;
fn bone_transform(e: &mut Engine, pose: u32, bone: i32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add((bone as u32).wrapping_mul(4))) & 2 == 0 {
        (bone as u32)
            .wrapping_mul(0x30)
            .wrapping_add(e.mem.u32(pose + 0x10))
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                bone
            )
        )
    }
}
fn copy_16_bytes(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn state_slot(e: &Engine, this: u32, bone: i32) -> u32 {
    e.mem
        .u32(this + 0x18)
        .wrapping_add((bone as u32).wrapping_mul(4))
}
fn store_lanes(e: &mut Engine, at: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value.to_bits(),
        );
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d1fb00
pub fn hka_detect_ragdoll_penetration_detect_penetration(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    pose: Ptr,
    hits: Ptr,
) -> Ptr {
    let me = this.addr();
    let pose = pose.addr();
    let hits = hits.addr();
    e.with_stack(0xb0, |e, frame| {
        let frame = frame.addr();
        // Frame layout (offsets from the exe's stack pointer after its prologue): +0x1b the
        // answer byte of the box check and the ray cast, +0x1c the loop counter, +0x20 the
        // descendants array, +0x3c the parent index, +0x40 the box minimum and then the hit
        // record, +0x50 the box maximum, +0x70/+0x80/+0x90/+0xa0 the ray cast vectors.
        e.mem.set_u32(hits + 4, 0);
        if e.mem.u8(me + 0x24) == 0 {
            let start_minimum = e.mem.f32(BOX_START_MINIMUM);
            let start_maximum = e.mem.f32(BOX_START_MAXIMUM);
            store_lanes(e, frame + 0x40, [start_minimum; 4]);
            store_lanes(e, frame + 0x50, [start_maximum; 4]);
            let bone_count = e.mem.i32(me + 0x14);
            let mut counter = 1u32;
            if bone_count > 1 {
                let mut bone = 1i32;
                loop {
                    let skeleton = e.mem.u32(me + 8);
                    let parents = e.mem.u32(skeleton + 0xc);
                    let parent = i32::from(
                        e.mem
                            .u16(parents.wrapping_add((bone as u32).wrapping_mul(2)))
                            as i16,
                    );
                    let slot = state_slot(e, me, parent);
                    if e.mem.u32(slot) != 0 {
                        let parent_at = bone_transform(e, pose, parent);
                        let parent_position = load_vec(e, parent_at);
                        let bone_at = bone_transform(e, pose, bone);
                        let bone_position = load_vec(e, bone_at);
                        let minimum = load_vec(e, frame + 0x40);
                        let maximum = load_vec(e, frame + 0x50);
                        let minimum = min_ps(min_ps(minimum, parent_position), bone_position);
                        let maximum = max_ps(max_ps(maximum, parent_position), bone_position);
                        store_lanes(e, frame + 0x40, minimum);
                        store_lanes(e, frame + 0x50, maximum);
                    }
                    counter = counter.wrapping_add(1);
                    bone = i32::from(i16::from_le_bytes((counter).to_le_bytes()[..2].try_into().unwrap()));
                    if bone >= bone_count {
                        break;
                    }
                }
            }
            let valid = typed_call!(FAMILY,0x00da_0b30, crate::havok::callback_ops::hkaabb::hk_aabb_is_valid(e, Ptr::new(frame + 0x40), Ptr::new(frame + 0x1b))).addr();
            if e.mem.u8(valid) != 0 {
                let phantom = e.mem.u32(me + 0x10);
                typed_call!(FAMILY,0x00cf_24a0, crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(e, Ptr::new(phantom), Ptr::new(frame + 0x40)));
            }
            counter = 1;
            if bone_count > 1 {
                let mut bone = 1i32;
                loop {
                    let skeleton = e.mem.u32(me + 8);
                    let parents = e.mem.u32(skeleton + 0xc);
                    let parent_word = e
                        .mem
                        .u16(parents.wrapping_add((bone as u32).wrapping_mul(2)));
                    e.mem.set_u32(frame + 0x3c, u32::from(parent_word));
                    let parent = i32::from(parent_word as i16);
                    let slot = state_slot(e, me, parent);
                    if e.mem.u32(slot) != 0 {
                        let parent_at = bone_transform(e, pose, parent);
                        copy_16_bytes(e, parent_at, frame + 0xa0);
                        let bone_at = bone_transform(e, pose, bone);
                        copy_16_bytes(e, bone_at, frame + 0x70);
                        let ray_caster = e.mem.u32(me + 0xc);
                        let phantom = e.mem.u32(me + 0x10);
                        e.vcall(
                            ray_caster,
                            4,
                            &args![
                                frame + 0x1b,
                                phantom,
                                frame + 0xa0,
                                frame + 0x70,
                                frame + 0x90,
                                frame + 0x80
                            ],
                        );
                        if e.mem.u8(frame + 0x1b) != 0 {
                            typed_call!(FAMILY,0x00d1_f9f0, crate::havok::sweep_ops::hkadetectragdollpenetration::the_record_constructor_sets_words_and_clears_two_vectors(e, Ptr::<()>::new(frame + 0x40)))
                                ;
                            copy_16_bytes(e, frame + 0x90, frame + 0x50);
                            let index_word = e.mem.u16(frame + 0x3c);
                            e.mem.set_u16(frame + 0x40, index_word);
                            e.mem.set_u16(frame + 0x42, u16::from_le_bytes([counter.to_le_bytes()[0],counter.to_le_bytes()[1]]));
                            copy_16_bytes(e, frame + 0x80, frame + 0x60);
                            let alloc = allocator(e);
                            let capacity = e.mem.u32(hits + 8) & 0x3fff_ffff;
                            if e.mem.u32(hits + 4) == capacity {
                                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(alloc), Ptr::new(hits), 0x30u32 as i32));
                            }
                            let size = e.mem.u32(hits + 4);
                            let target = size.wrapping_mul(0x30).wrapping_add(e.mem.u32(hits));
                            // A record is not copied to a null slot (the exe's address sum is
                            // zero).
                            if target != 0 {
                                for word in 0..12 {
                                    let value = e.mem.u32(frame + 0x40 + 4 * word);
                                    e.mem.set_u32(target.wrapping_add(4 * word), value);
                                }
                            }
                            let size = e.mem.u32(hits + 4);
                            e.mem.set_u32(hits + 4, size.wrapping_add(1));
                        }
                    }
                    counter = counter.wrapping_add(1);
                    bone = i32::from(i16::from_le_bytes((counter).to_le_bytes()[..2].try_into().unwrap()));
                    if bone >= bone_count {
                        break;
                    }
                }
            }
        }
        let state_count = e.mem.i32(me + 0x1c);
        let mut index = 0i32;
        if state_count > 0 {
            loop {
                let slot = state_slot(e, me, index);
                e.mem.set_u32(slot, 0);
                index += 1;
                if index >= e.mem.i32(me + 0x1c) {
                    break;
                }
            }
        }
        let record_count = e.mem.i32(hits + 4);
        if record_count == 0 {
            e.mem.set_u8(me + 0x24, 1);
            e.mem.set_u8(found.addr(), 0);
            return;
        }
        if record_count > 0 {
            let mut record = 0i32;
            let mut offset = 0u32;
            loop {
                let records = e.mem.u32(hits);
                let bone_word = e.mem.u16(records.wrapping_add(offset));
                let bone = i32::from(bone_word as i16);
                let slot = state_slot(e, me, bone);
                if e.mem.u32(slot) != 2 {
                    e.mem.set_u32(slot, 1);
                }
                e.mem.set_u32(frame + 0x20, 0);
                e.mem.set_u32(frame + 0x24, 0);
                e.mem.set_u32(frame + 0x28, 0x8000_0000);
                let skeleton = e.mem.u32(me + 8);
                typed_call!(FAMILY,0x00cd_e450, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_get_descendants(e, Ptr::new(skeleton), u32::from(bone_word), frame + 0x20, false));
                let descendant_count = e.mem.i32(frame + 0x24);
                if descendant_count > 0 {
                    let mut descendant = 0u32;
                    loop {
                        let data = e.mem.u32(frame + 0x20);
                        let bone = i32::from(e.mem.u16(data.wrapping_add(2 * descendant)) as i16);
                        let slot = state_slot(e, me, bone);
                        if e.mem.u32(slot) != 2 {
                            e.mem.set_u32(slot, 2);
                        }
                        descendant += 1;
                        if descendant as i32 >= e.mem.i32(frame + 0x24) {
                            break;
                        }
                    }
                }
                release_array(e, frame + 0x20, 2);
                record += 1;
                offset = offset.wrapping_add(0x30);
                if record >= e.mem.i32(hits + 4) {
                    break;
                }
            }
        }
        e.mem.set_u8(found.addr(), 1);
    });
    found
}
