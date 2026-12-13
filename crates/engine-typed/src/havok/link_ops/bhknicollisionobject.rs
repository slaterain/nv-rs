use super::layouts::BhkNiCollisionObject;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
fn hide_debug_display(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let mut node = if scene != 0 {
        e.vcall(scene, 0xc, &args![]).u32()
    } else {
        0
    };
    let body = e.get(this, BhkNiCollisionObject::spWorldObject);
    if !body.is_null() {
        e.vcall(body.addr(), 0xd0, &args![]);
    }
    if node == 0 {
        node = e.mem.u32(scene + 0x18);
    }
    if node != 0 {
        let count = child_count(e, node);
        for index in 0..count {
            let child = child_at(e, node, index);
            let mut found = 0;
            if child != 0 {
                let handle = e
                    .call(FIXED_STRING_CREATE, &args![DEBUG_DISPLAY_NAME])
                    .u32();
                found = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), handle);
                    e.call(NI_AV_OBJECT_GET_OBJECT_BY_NAME, &args![child, slot])
                        .u32()
                });
                release_fixed_string(e, handle);
            }
            if found != 0 {
                let detached = e.with_stack(4, |e, out| {
                    e.vcall(node, 0xe4, &args![found, out]);
                    e.mem.u32(out.addr())
                });
                release_reference(e, detached);
            }
        }
    }
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(this, BhkNiCollisionObject::m_uFlags, flags & 0xffef);
}
fn show_debug_display(e: &mut Engine, this: Ptr<BhkNiCollisionObject>) {
    let body = e.get(this, BhkNiCollisionObject::spWorldObject).addr();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body + 8);
    let filter_word = if havok_object != 0 {
        e.mem.u32(havok_object + 0x2c)
    } else {
        0
    };
    if filter_word & 0x7f == 0x11 {
        return;
    }
    let scene = e.get(this, BhkNiCollisionObject::m_pkSceneObject).addr();
    let mut node = if scene != 0 {
        e.vcall(scene, 0xc, &args![]).u32()
    } else {
        0
    };
    if node == 0 {
        node = e.mem.u32(scene + 0x18);
    }
    let memory = e.call(OPERATOR_NEW, &args![0xacu32]).u32();
    let display = if memory != 0 {
        e.call(NI_NODE_CONSTRUCTOR, &args![memory, 0u32]).u32()
    } else {
        0
    };
    e.with_stack(4, |e, name| {
        e.call(FIXED_STRING_CONSTRUCTOR, &args![name, DEBUG_DISPLAY_NAME]);
        e.call(SET_NAME, &args![display, name]);
        let handle = e.mem.u32(name.addr());
        release_fixed_string(e, handle);
    });
    if node != 0 {
        let scale = e.mem.f32(node + 0x98);
        let inverse = if scale.is_nan() {
            x87_quiet(scale)
        } else {
            crate::native::to_float(1.0f64 / f64::from(scale))
        };
        e.mem.set_f32(display + 0x64, inverse.abs());
        e.vcall(node, 0xdc, &args![display, 1u32]);
        with_zero_update_data(e, |e, data| {
            e.call(NI_AV_OBJECT_UPDATE, &args![display, data]);
        });
    }
    let geometry = e.vcall(body, 0xcc, &args![display]).u32();
    let held = e.mem.alloc(4);
    e.mem.set_u32(held, geometry);
    if geometry != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![geometry + 4]);
        if node != 0 {
            e.call(NI_AV_OBJECT_UPDATE_PROPERTIES, &args![geometry]);
            with_zero_update_data(e, |e, data| {
                e.call(NI_AV_OBJECT_UPDATE, &args![geometry, data]);
            });
        }
    } else if node != 0 && display != 0 {
        e.with_stack(4, |e, out| {
            e.vcall(node, 0xe4, &args![display, out]);
            e.call(NI_POINTER_RELEASE, &args![out]);
        });
    }
    let flags = e.get(this, BhkNiCollisionObject::m_uFlags);
    e.set(this, BhkNiCollisionObject::m_uFlags, flags | 0x10);
    e.call(NI_POINTER_RELEASE, &args![held]);
    e.mem.free(held);
}
const DEBUG_DISPLAY_NAME: u32 = 0x010c_43d8;
const FIXED_STRING_CONSTRUCTOR: u32 = 0x0043_8170;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const NI_AV_OBJECT_GET_OBJECT_BY_NAME: u32 = 0x00a5_9e20;
const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SET_NAME: u32 = 0x00a5_b950;
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let array = e.mem.u32(node + 0xa0);
    e.mem.u32(array + 4 * index)
}
fn child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.mem.u16(node + 0xa6))
}
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}
fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
fn with_zero_update_data<R>(e: &mut Engine, f: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(0xc, f)
}
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_AV_OBJECT_PREPARE_UPDATE: u32 = 0x00a6_8bf0;
const THREAD_SYNCHRONIZE_ARGUMENT: u32 = 0x2c0;
const SIZED_DELETE: u32 = 0x00aa_1460;
// Typed from 00c6bd60
pub fn bhk_ni_collision_object_set_debug_display(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    enable: bool,
) {
    let (context, previous) = enter_context(e);
    let shown = (e.mem.u8(this.addr() + 0xc) >> 4) & 1 != 0;
    if !enable {
        if shown {
            hide_debug_display(e, this);
        }
    } else if !shown {
        show_debug_display(e, this);
    }
    e.mem.set_u32(context, previous);
}

// Typed from 00c6c110
pub fn bhk_ni_collision_object_synchronize_rec(e: &mut Engine, node: Ptr, flag: u32) {
    visit_bhk_ni_collision_object_synchronize_rec(e, node, flag)
}

fn visit_bhk_ni_collision_object_synchronize_rec(e: &mut Engine, node: Ptr, flag: u32) {
    if node.is_null() {
        return;
    }
    let mut flag = flag;
    let collision = e.mem.u32(node.addr() + 0x1c);
    let collision_object = collision != 0 && e.vcall(collision, 0x38, &args![]).u32() != 0;
    if collision_object || flag.to_le_bytes()[0] != 0 {
        e.call(NI_AV_OBJECT_PREPARE_UPDATE, &args![node]);
        with_zero_update_data(e, |e, data| {
            e.vcall(node.addr(), 0xb8, &args![data]);
        });
        flag = (flag & !0xff) | 1;
    }
    let as_node = e.vcall(node.addr(), 0xc, &args![]).u32();
    if as_node != 0 && child_count(e, as_node) != 0 {
        let mut index = 0;
        loop {
            let child = child_at(e, as_node, index);
            visit_bhk_ni_collision_object_synchronize_rec(e, Ptr::new(child), flag);
            let count = child_count(e, as_node);
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    e.vcall(node.addr(), 0xbc, &args![]);
}

// Typed from 00c6c3d0
pub fn bhk_ni_collision_object_synchronize(e: &mut Engine, node: Ptr, argument: u32) {
    let word = e.tls() + THREAD_SYNCHRONIZE_ARGUMENT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, argument);
    typed_call!(
        FAMILY,
        0x00c6_c110,
        crate::havok::link_ops::bhknicollisionobject::bhk_ni_collision_object_synchronize_rec(
            e, node, 0
        )
    );
    e.mem.set_u32(word, previous);
}

// Typed from 00c6c410
pub fn bhk_ni_collision_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    flags: u32,
) -> Ptr<BhkNiCollisionObject> {
    typed_call!(FAMILY,0x00c6_c290, crate::havok::service_ops::bhknicollisionobject::destructor_body_clears_the_world_object_and_the_count(e, this.cast()));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}
