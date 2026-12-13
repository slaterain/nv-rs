use super::layouts::BhkNiCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: u32 = 0x0101_6248;
const SCALE_VECTOR: u32 = 0x0045_8620;
fn combine(a: [f32; 4], b: [f32; 4], f: impl Fn(f32, f32) -> f32) -> [f32; 4] {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn read_lanes(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn write_lanes(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(index).expect("index fits in a game word"),
            lane,
        );
    }
}
const BOX_FACTOR: u32 = 0x0101_2054;
const BOX_HOOK: u32 = 0x00a2_9680;
const HAVOK_SCALE: u32 = 0x0126_8170;
const LOCK: u32 = 0x0126_7b80;
const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
const REFRESH_LOCAL_TRANSFORM: u32 = 0x00a6_8bf0;
const BASE_CONSTRUCTOR: u32 = 0x00c6_b910;
const BASE_COPY_MEMBERS: u32 = 0x00c6_ba30;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const VTABLE: u32 = 0x0106_6b94;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
const CLASS_RTTI: u32 = 0x0126_8168;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00c88020
pub fn bhk_p_collision_object_hk_to_ni_transform(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let world = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if world == 0 {
        return;
    }
    let havok = e.mem.u32(world + 8);
    if havok == 0 {
        return;
    }
    // The transform (0x34 bytes) sits right below the box, which is aligned to 16.
    e.with_stack(0x70, |e, frame| {
        let aabb = (frame.addr() + 0x34 + 0xf) & !0xf;
        let transform = aabb - 0x34;
        for (offset, value) in [(0u32, 1.0f32), (0x10, 1.0), (0x20, 1.0), (0x30, 1.0)] {
            e.mem.set_f32(transform + offset, value);
        }
        for offset in [4u32, 8, 0xc, 0x14, 0x18, 0x1c, 0x24] {
            e.mem.set_f32(transform + offset, 0.0);
        }
        e.vcall(havok, 0x18, &args![aabb]);
        let min = read_lanes(e, aabb);
        let max = read_lanes(e, aabb + 0x10);
        let half = e.mem.f32(HALF);
        let half_extent = combine(max, min, |high, low| half * (high - low));
        let center = combine(half_extent, min, |h, low| h + low);
        write_lanes(e, aabb + 0x10, half_extent);
        write_lanes(e, aabb, center);
        e.call(SCALE_VECTOR, &args![transform + 0x24, aabb + 0x10]);
        e.vcall(this.addr(), 0xb8, &args![transform]);
    });
}

// Typed from 00c880f0
pub fn bhk_p_collision_object_ni_to_hk_transform(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let world = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    if scene == 0 {
        return;
    }
    e.call(REFRESH_LOCAL_TRANSFORM, &args![scene]);
    if world == 0 {
        return;
    }
    let havok = e.mem.u32(world + 8);
    if havok == 0 {
        return;
    }
    // The copy of the transform (0x34 bytes) is followed by the vector `t` (16-byte aligned) and
    // the box (two vectors), as on the exe's frame.
    e.with_stack(0xa0, |e, frame| {
        let vector = (frame.addr() + 0x34 + 0xf) & !0xf;
        let local = vector - 0x34;
        for word in 0..13 {
            let value = e.mem.u32(scene + 0x68 + 4 * word);
            e.mem.set_u32(local + 4 * word, value);
        }
        let aabb = vector + 0x10;
        e.vcall(havok, 0x18, &args![aabb]);
        let min = read_lanes(e, aabb);
        let max = read_lanes(e, aabb + 0x10);
        let half = e.mem.f32(HALF);
        let half_extent = combine(max, min, |high, low| half * (high - low));
        let scale = e.mem.f32(HAVOK_SCALE);
        let factor = e.mem.f32(BOX_FACTOR);
        let translation = [
            scale * e.mem.f32(local + 0x24),
            scale * e.mem.f32(local + 0x28),
            scale * e.mem.f32(local + 0x2c),
            0.0,
        ];
        let first = combine(half_extent, translation, |h, t| factor * h + t);
        let second = combine(translation, half_extent, |t, h| t + h);
        write_lanes(e, vector, translation);
        write_lanes(e, aabb, first);
        write_lanes(e, aabb + 0x10, second);
        e.call(LOCK_ACQUIRE, &args![LOCK, 0u32]);
        let havok = e.mem.u32(world + 8);
        if havok != 0 {
            e.call(BOX_HOOK, &args![world]);
            typed_call!(
                FAMILY,
                0x00cf_24a0,
                crate::havok::sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(
                    e,
                    Ptr::new(havok),
                    Ptr::new(aabb)
                )
            );
            e.call(BOX_HOOK, &args![world]);
        }
        let count = e.mem.u32(LOCK + 4).wrapping_sub(1);
        e.mem.set_u32(LOCK + 4, count);
        if count == 0 {
            e.mem.set_u32(LOCK, 0);
        }
    });
}

// Typed from 00c88210
pub fn bhk_p_collision_object_create_clone(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    process: Ptr,
) -> Ptr<BhkNiCollisionObject> {
    let (word, saved) = enter_context(e);
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block != 0 {
        e.call(BASE_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block, VTABLE);
    }
    e.call(BASE_COPY_MEMBERS, &args![this, block, process]);
    e.mem.set_u32(word, saved);
    Ptr::new(block)
}

// Typed from 00c882c0
pub fn bhk_p_collision_object_add_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c6_c430,
        crate::havok::record_ops::bhknicollisionobject::bhk_ni_collision_object_add_viewer_strings(
            e, this, strings
        )
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
