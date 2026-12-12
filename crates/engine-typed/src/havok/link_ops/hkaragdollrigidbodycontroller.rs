use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn default_control(e: &Engine) -> [u32; 12] {
    let constant = |address: u32| x87_quiet_bits(e.mem.u32(address));
    let shared = constant(0x0101_e2bc);
    let pair = constant(0x0101_7870);
    [
        constant(0x0104_722c),
        0,
        0x3f80_0000,
        constant(0x0101_8180),
        constant(0x0101_81bc),
        constant(0x0104_f498),
        constant(0x0105_3154),
        shared,
        pair,
        pair,
        constant(0x0102_1c9c),
        shared,
    ]
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const NOT_OWNED: u32 = 0x8000_0000;
fn skeleton_count(e: &Engine, instance: u32) -> i32 {
    e.mem.u32(e.mem.u32(instance + 0x2c) + 0x1c) as i32
}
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
const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00cdb360
pub fn the_default_record_is_built_from_the_exe_constants(e: &mut Engine, this: Ptr) -> Ptr {
    let record = this.addr();
    for (k, word) in default_control(e).into_iter().enumerate() {
        e.mem.set_u32(
            record + 4 * u32::try_from(k).expect("index fits in a game word"),
            word,
        );
    }
    this
}

// Typed from 00cdb400
pub fn hka_ragdoll_rigid_body_controller_constructor(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
) -> Ptr {
    let controller = this.addr();
    let instance = instance.addr();
    let parents = controller + 0x3c;
    for (offset, word) in [
        (0x8, NOT_OWNED),
        (0x0, 0),
        (0x4, 0),
        (0xc, 0),
        (0x10, 0),
        (0x14, NOT_OWNED),
        (0x24, 0),
        (0x28, 0),
        (0x2c, 0),
        (0x30, 0),
        (0x34, NOT_OWNED),
        (0x38, instance),
        (0x3c, 0),
        (0x40, 0),
        (0x44, NOT_OWNED),
    ] {
        e.mem.set_u32(controller + offset, word);
    }
    e.call(ADD_REFERENCE, &args![instance]);
    grow_array(e, controller, 1, 0x30);
    let missing = 1i32.wrapping_sub(e.mem.u32(controller + 4) as i32);
    if missing > 0 {
        let words = default_control(e);
        let mut record = e
            .mem
            .u32(controller)
            .wrapping_add(e.mem.u32(controller + 4).wrapping_mul(0x30));
        for _ in 0..missing {
            if record != 0 {
                for (k, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(
                        record + 4 * u32::try_from(k).expect("index fits in a game word"),
                        word,
                    );
                }
            }
            record = record.wrapping_add(0x30);
        }
    }
    e.mem.set_u32(controller + 4, 1);
    e.with_stack(0x30, |e, record| {
        let defaults = typed_call!(FAMILY,0x00cd_b360, crate::havok::link_ops::hkaragdollrigidbodycontroller::the_default_record_is_built_from_the_exe_constants(e, record)).addr();
        let first = e.mem.u32(controller);
        for k in 0..12 {
            let word = e.mem.u32(defaults + 4 * k);
            e.mem.set_u32(first + 4 * k, word);
        }
    });
    let count = e.mem.u32(instance + 0xc) as i32;
    let same = count == skeleton_count(e, instance);
    grow_array(e, parents, count, 2);
    let size = e.mem.u32(parents + 4) as i32;
    let missing = count.wrapping_sub(size);
    if missing > 0 {
        let mut at = e
            .mem
            .u32(parents)
            .wrapping_add((size as u32).wrapping_mul(2));
        for _ in 0..missing {
            e.mem.set_u16(at, 0xffff);
            at = at.wrapping_add(2);
        }
    }
    e.mem.set_u32(parents + 4, count as u32);
    let mut bone = 0i32;
    if same {
        while bone < skeleton_count(e, instance) {
            let skeleton_parents = e.mem.u32(e.mem.u32(instance + 0x2c) + 0xc);
            let word = e.mem.u16(skeleton_parents.wrapping_add(2 * bone as u32));
            let at = e.mem.u32(parents).wrapping_add(2 * bone as u32);
            e.mem.set_u16(at, word);
            bone += 1;
        }
    } else {
        while bone < skeleton_count(e, instance) {
            let bodies = e.mem.u32(instance + 0x20);
            let own = e.mem.i32(bodies.wrapping_add(4 * bone as u32));
            if own >= 0 {
                let skeleton_parents = e.mem.u32(e.mem.u32(instance + 0x2c) + 0xc);
                let mut found = -1i32;
                let mut walk = bone;
                loop {
                    walk = i32::from(
                        e.mem
                            .i16(skeleton_parents.wrapping_add((walk as u32).wrapping_mul(2))),
                    );
                    if walk < 0 {
                        break;
                    }
                    found = e
                        .mem
                        .i32(bodies.wrapping_add((walk as u32).wrapping_mul(4)));
                    if found >= 0 {
                        break;
                    }
                }
                let at = e
                    .mem
                    .u32(parents)
                    .wrapping_add((own as u32).wrapping_mul(2));
                e.mem.set_u16(
                    at,
                    u16::from_le_bytes([found.to_le_bytes()[0], found.to_le_bytes()[1]]),
                );
            }
            bone += 1;
        }
    }
    e.mem.set_u32(controller + 0x18, count as u32);
    let list_bones = e.mem.u32(instance + 8);
    e.mem.set_u32(controller + 0x1c, list_bones);
    let parent_data = e.mem.u32(parents);
    e.mem.set_u32(controller + 0x20, parent_data);
    let states = controller + 0x2c;
    grow_array(e, states, count, 0x40);
    e.mem.set_u32(states + 4, count as u32);
    let state_data = e.mem.u32(states);
    typed_call!(FAMILY,0x00d6_b4b0, crate::havok::vector_ops::hkakeyframehierarchyutility::hka_key_frame_hierarchy_utility_initialize(e, Ptr::new(controller + 0x18), Ptr::new(state_data)));
    this
}
