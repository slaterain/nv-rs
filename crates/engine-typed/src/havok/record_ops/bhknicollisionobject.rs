use super::layouts::BhkNiCollisionObject;
use engine_core::prelude::*;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1010;
const BASE_IS_EQUAL: u32 = 0x00a8_1060;
const BASE_CONSTRUCTOR: u32 = 0x00a8_0fa0;
fn finish_construction(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
) -> Ptr<BhkNiCollisionObject> {
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::NULL);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x41);
    this
}
const OBJECT_COUNT: u32 = 0x0126_7b60;
const VTABLE: u32 = 0x010c_4314;
const BASE_SAVE_BINARY: u32 = 0x00a8_1040;
fn stream_flags(
    e: &mut Engine,
    stream_io: u32,
    function_slot: u32,
    this: Ptr<BhkNiCollisionObject>,
) {
    let function = e.mem.u32(stream_io + function_slot);
    let moved = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 2);
        e.call(
            function,
            &args![stream_io, this.addr() + 0xc, 2u32, size, 1u32],
        )
        .u32()
    });
    let total = e.mem.u32(stream_io + 4);
    e.mem.set_u32(stream_io + 4, total.wrapping_add(moved));
}
const BASE_ADD_VIEWER_STRINGS: u32 = 0x00a8_1160;
const CLASS_RTTI: u32 = 0x0126_7b70;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FORMAT_WORLD_OBJECT: u32 = 0x010c_4430;
const NAME_ACTIVE: u32 = 0x010c_4418;
const NAME_FACE_DOWN: u32 = 0x010c_43e4;
const NAME_KEYFRAME: u32 = 0x010c_43f0;
const NAME_NOTIFY: u32 = 0x010c_4408;
const NAME_RESET: u32 = 0x010c_4410;
const NAME_SET_LOCAL: u32 = 0x010c_43fc;
const NAME_WORLD_OBJECT: u32 = 0x010c_4420;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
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
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
// Typed from 00c6b730
pub fn bhk_ni_collision_object_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) -> u8 {
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !body.is_null() {
        e.vcall(body.addr(), 0x54, &args![stream]);
    }
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream]).u8()
}

// Typed from 00c6b760
pub fn bhk_ni_collision_object_is_equal(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    other: Ptr<BhkNiCollisionObject>,
) -> u8 {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return 0;
    }
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if body.is_null() {
        let both_missing = e.get(other, BhkNiCollisionObject::spWorldObject).is_null();
        let same_flags = e.get(other, BhkNiCollisionObject::m_uFlags)
            == e.get(this, BhkNiCollisionObject::m_uFlags);
        u8::from(both_missing && same_flags)
    } else {
        let other_body = e.get(other, BhkNiCollisionObject::spWorldObject);
        let bodies_equal = e.vcall(body.addr(), 0x5c, &args![other_body]).u8();
        let same_flags = e.get(other, BhkNiCollisionObject::m_uFlags)
            == e.get(this, BhkNiCollisionObject::m_uFlags);
        bodies_equal & u8::from(same_flags)
    }
}

// Typed from 00c6b910
pub fn both_constructors_set_vtable_flags_and_count(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
) -> Ptr<BhkNiCollisionObject> {
    e.call(BASE_CONSTRUCTOR, &args![this]);
    finish_construction(e, this)
}

// Typed from 00c6c1d0
pub fn bhk_ni_collision_object_q_keyframe(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) -> bool {
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if body.is_null() {
        return true;
    }
    let havok_object = e.mem.u32(body.addr() + 8);
    let part = if havok_object != 0 {
        havok_object + 0x10
    } else {
        0
    };
    let owner = if e.mem.u8(part + 0x18) == 1 {
        part.wrapping_add(e.mem.i8(part + 0x10) as u32)
    } else {
        0
    };
    if owner == 0 {
        return true;
    }
    let kind = e.mem.u8(owner + 0xe8);
    kind == 4 || kind == 5
}

// Typed from 00c6c380
pub fn bhk_ni_collision_object_save_binary(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let stream_io = e.mem.u32(stream.addr() + 0x250);
    stream_flags(e, stream_io, 0xc, this);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    e.vcall(stream.addr(), 0x30, &args![body]);
}

// Typed from 00c6c430
pub fn bhk_ni_collision_object_add_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    strings: Ptr,
) {
    let (context, previous) = enter_context(e);
    let array = strings.addr();
    e.call(BASE_ADD_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, array, text);
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(
            FORMAT_TEXT,
            &args![buffer, 0x20u32, FORMAT_WORLD_OBJECT, body],
        );
        e.call(NI_GET_VIEWER_STRING_TEXT, &args![NAME_WORLD_OBJECT, buffer])
            .u32()
    });
    push_viewer_string(e, array, text);
    let flags = e.mem.u8(this.addr() + 0xc);
    for (name, bit) in [
        (NAME_ACTIVE, 0),
        (NAME_RESET, 6),
        (NAME_NOTIFY, 2),
        (NAME_SET_LOCAL, 3),
    ] {
        let text = e
            .call(
                NI_GET_VIEWER_STRING_BOOL,
                &args![name, u32::from((flags >> bit) & 1)],
            )
            .u32();
        push_viewer_string(e, array, text);
    }
    let keyframe = e.vcall(this.addr(), 0xb4, &args![]).u8();
    let text = e
        .call(
            NI_GET_VIEWER_STRING_BOOL,
            &args![NAME_KEYFRAME, u32::from(keyframe)],
        )
        .u32();
    push_viewer_string(e, array, text);
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let face_down = scene != 0 && e.mem.f32(scene + 0x80) < 0.0;
    let text = e
        .call(
            NI_GET_VIEWER_STRING_BOOL,
            &args![NAME_FACE_DOWN, u32::from(face_down)],
        )
        .u32();
    push_viewer_string(e, array, text);
    e.mem.set_u32(context, previous);
}
