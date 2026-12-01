//! An actor's postponed scene graph update: `Animation::UpdateQueuedScenegraph` (`00493930`), which
//! the bone pass after the frame is shown (`0096c970`) runs for every high-process actor, and
//! `Animation::UpdateSceneGraphNoController` (`00493bd0`), which the AI threads call while they
//! animate (and which postpones the update while main draws); with the animation's flag setters and
//! `NiPointer`'s constructor from a pointer. The animation root's downward pass is the scene
//! family's, and the setting, the flag object's test, the update data's constructor, the
//! controllers' set and the pointer's release are the other families' (all called directly).

use super::FAMILY;
use crate::{dispatch, extra_data, game_update, multibound, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};

/// `Animation`'s fields: the flag byte (+0), the animation root (`NiPointer`, +0x8), the
/// accumulation root (+0xc), the time (+0xd0).
const ANIM_ROOT: u32 = 0x08;
const ACCUM_ROOT: u32 = 0x0c;
const TIME: u32 = 0xd0;
/// The pending bit of the flag byte (the scene graph update is postponed).
const FLAG_PENDING: u8 = 2;
/// The integer setting (`011c3ea4`, the limit: the thread count), the global byte that forces the
/// update (`011e07a8`) and the flag object (`011ddf38`).
const SETTING_SCENE_GRAPH_LIMIT: u32 = 0x011c_3ea4;
const SCENE_GRAPH_ALWAYS_UPDATE: u32 = 0x011e_07a8;
const FLAG_OBJECT_GLOBAL: u32 = 0x011d_df38;

fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn controllers(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr()
}

/// `NiObjectNET::SetControllers` (`00a5c000`, the scene family's) of `object`, a typed call.
fn set_controllers(e: &mut Engine, object: u32, controllers: u32) {
    typed_call!(
        scene::FAMILY,
        0x00a5_c000,
        scene::node::set_controllers(e, Ptr::new(object), controllers)
    );
}

fn release(e: &mut Engine, pointer: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, pointer)
    );
}

/// Whether the pending bit is set (`00493970`: `00493990` with 2).
fn pending(e: &Engine, this: u32) -> bool {
    e.mem.u8(this) & FLAG_PENDING != 0
}

// Typed from 00493880
/// The animation's flag byte (`thiscall(flags, set, mask)`, no name in the engine map; the bytes of
/// two words): the bits of `mask` set when `set` is not 0, else cleared.
pub fn flag_set(e: &mut Engine, this: Ptr, set: u8, mask: u8) {
    let flags = e.mem.u8(this.addr());
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & !mask
    };
    e.mem.set_u8(this.addr(), flags);
}

// Typed from 004939b0
/// The pending bit set (`value` not 0) or cleared (`thiscall(animation, value)`, no name in the
/// engine map): [`flag_set`] with the mask 2.
pub fn pending_set(e: &mut Engine, this: Ptr, value: u8) {
    typed_call!(FAMILY, 0x0049_3880, flag_set(e, this, value, FLAG_PENDING));
}

// Typed from 00633c90
/// `NiPointer`'s constructor from a pointer (`thiscall(slot, object)`): the object stored in the
/// slot, and a reference added to it when it is not null (`0040f6e0`). Returns the slot.
pub fn pointer_init(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), object.addr());
    if !object.is_null() {
        typed_call!(
            dispatch::FAMILY,
            0x0040_f6e0,
            dispatch::refs::add_reference(e, object.cast())
        );
    }
    this
}

// Typed from 00493930
/// `Animation::UpdateQueuedScenegraph` (`thiscall(animation)`): with the pending bit set, the scene
/// graph update ([`update_scene_graph_no_controller`]) and the bit cleared ([`pending_set`]);
/// whether it ran.
pub fn update_queued_scenegraph(e: &mut Engine, this: Ptr) -> bool {
    if !pending(e, this.addr()) {
        return false;
    }
    // A plain call, as the exe's (the translation's) is.
    update_scene_graph_no_controller(e, this);
    typed_call!(FAMILY, 0x0049_39b0, pending_set(e, this, 0));
    true
}

// Typed from 00493bd0
/// `Animation::UpdateSceneGraphNoController` (`thiscall(animation)`): with an animation root and an
/// accumulation root, either postpones the update (the pending bit set) when the limit setting is
/// above 1, nothing forces it, it is not pending already and the flag object's test fails; or runs
/// the animation root's downward pass with the update data (the animation's time, 1, 0) and the
/// roots' controllers detached for it and put back after.
pub fn update_scene_graph_no_controller(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    if pointer_get(e, a + ANIM_ROOT) == 0 {
        return;
    }
    if e.mem.u32(a + ACCUM_ROOT) == 0 {
        return;
    }
    let limit_address = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(SETTING_SCENE_GRAPH_LIMIT))
    );
    let limit = e.mem.u32(limit_address) as i32;
    let forced = e.mem.u8(SCENE_GRAPH_ALWAYS_UPDATE) as i8;
    let flag_object = e.mem.u32(FLAG_OBJECT_GLOBAL);
    if limit > 1
        && forced == 0
        && !pending(e, a)
        && !typed_call!(
            extra_data::FAMILY,
            0x0042_ce10,
            extra_data::classes::flag_2_of_244(e, flag_object)
        )
    {
        typed_call!(FAMILY, 0x0049_39b0, pending_set(e, this, 1));
        return;
    }
    let time = e.mem.f32(a + TIME);
    e.with_stack(12, |e, data| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data.addr(), time, 1, 0)
        );
        let root = pointer_get(e, a + ANIM_ROOT);
        let root_controllers = controllers(e, root);
        e.with_stack(4, |e, saved_root| {
            typed_call!(
                FAMILY,
                0x0063_3c90,
                pointer_init(e, saved_root, Ptr::new(root_controllers))
            );
            let accum_root = e.mem.u32(a + ACCUM_ROOT);
            let accum_controllers = controllers(e, accum_root);
            e.with_stack(4, |e, saved_accum| {
                typed_call!(
                    FAMILY,
                    0x0063_3c90,
                    pointer_init(e, saved_accum, Ptr::new(accum_controllers))
                );
                let root = pointer_get(e, a + ANIM_ROOT);
                set_controllers(e, root, 0);
                let accum_root = e.mem.u32(a + ACCUM_ROOT);
                set_controllers(e, accum_root, 0);
                let root = pointer_get(e, a + ANIM_ROOT);
                // The root's `UpdateDownwardPass` (+0xa4): the scene family's dispatch, directly.
                scene::walk::downward(e, root, data.addr(), 0);
                let controllers = pointer_get(e, saved_root.addr());
                let root = pointer_get(e, a + ANIM_ROOT);
                set_controllers(e, root, controllers);
                let controllers = pointer_get(e, saved_accum.addr());
                let accum_root = e.mem.u32(a + ACCUM_ROOT);
                set_controllers(e, accum_root, controllers);
                release(e, saved_accum);
            });
            release(e, saved_root);
        });
    });
}
