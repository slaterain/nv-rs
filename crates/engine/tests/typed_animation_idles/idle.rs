//! The `AnimIdle` objects (`engine_typed::animation::idle`): the constructor's build of an idle
//! (its members, the idle form's two animation objects, the model path and the KF load), its
//! destructor and the two scalar deleting destructors, the loader callback that attaches the
//! add-ons and starts or replaces the idle, the detach of everything the idle holds, the state
//! moves between loaded, playing and done, and the sequence's store.
//!
//! The objects are real: the idle's `NiRefObject` base and its `NiPointer`s (the KF model's
//! three helpers and the counted assign) run as themselves on both sides, over counts that stay
//! above the release's destructor, and the idle's vtable is the executable's (`0101dcd8`), so
//! the self-delete of an idle without an animation runs the family's own deleting destructor.
//! What stands in: the model loader, the add-on attach, the palette and task queue, the actor's
//! anim action, the two-byte strings and the log, each logged with its words.

use super::{
    block, dirty, idle_world, log_call, ret, runtime_stand_ins, Runtime, ADD_ANIMATION_ANSWER,
    ADD_ON_ANSWER, ANIM_ACTION, ANIM_OBJECT, GATE_OBJECT, HELD_ANSWER, IDLE_FORM_BYTE_ANSWER,
    IDLE_FORM_WORD_ANSWER, IDLE_SEQUENCE_ANSWER, LOAD_IDLE_KF_ANSWER, LOAD_KF_ANSWER,
    START_GROUP_ANSWER, VTABLE_ANIM_IDLE, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::idle;

/// The actor's vtable slot the tests answer: the animation (+0x1e4).
const SLOT_ACTOR_ANIMATION: u32 = 0x1e4;
/// The process's slot the anim action getter vcalls (+0x3e4) and the held object's (+0x3e8).
const SLOT_PROCESS_ACTION: u32 = 0x3e4;
const SLOT_PROCESS_HELD_OBJECT: u32 = 0x3e8;
/// The name slot of an `NiObjectNET` (+0x14) and a parent's detach child (+0xe8).
const SLOT_MODEL_NAME: u32 = 0x14;
const SLOT_DETACH_CHILD: u32 = 0xe8;
/// The add-on's kind-of slots (`ShadowSceneNode::RemoveObject` asks).
const SLOT_IS_NODE: u32 = 0xc;
const SLOT_IS_TRISHAPE: u32 = 0x1c;

/// A stand-in vtable of `slots` bytes at a fresh block, every slot its `VT_FN` answer.
fn vtable(e: &mut Engine, slots: u32) -> u32 {
    let vt = e.mem.alloc(slots.max(4));
    for slot in (0..slots).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// The vtable slots' answers: the actor's animation (the word after its slot at +0x1e8), the
/// process's anim action, a name (the word at +4), a detach, the kind-of tests of an add-on
/// (the node and the tri-shape, both no), and the process's held object, each logged.
fn vtable_answers(e: &mut Engine) {
    e.register(VT_FN + SLOT_ACTOR_ANIMATION, |e, a| {
        log_call(e, VT_FN + SLOT_ACTOR_ANIMATION, a);
        ret(e.mem.u32(a[0] + 0x1e8))
    });
    e.register(VT_FN + SLOT_PROCESS_ACTION, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_ACTION, a);
        ret(e.mem.u32(ANIM_ACTION))
    });
    e.register(VT_FN + SLOT_MODEL_NAME, |e, a| {
        log_call(e, VT_FN + SLOT_MODEL_NAME, a);
        ret(e.mem.u32(a[0] + 4))
    });
    e.register(VT_FN + SLOT_DETACH_CHILD, |e, a| {
        log_call(e, VT_FN + SLOT_DETACH_CHILD, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_IS_NODE, |e, a| {
        log_call(e, VT_FN + SLOT_IS_NODE, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_IS_TRISHAPE, |e, a| {
        log_call(e, VT_FN + SLOT_IS_TRISHAPE, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_PROCESS_HELD_OBJECT, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_HELD_OBJECT, a);
        ret(e.mem.u32(HELD_ANSWER))
    });
}

/// An actor whose vtable answers the animation slot with `animation`, its process at +0x68
/// whose vtable answers the anim action slot.
fn actor_at(e: &mut Engine, animation: u32) -> u32 {
    let vt = vtable(e, 0x240);
    let process_vt = vtable(e, 0x400);
    let actor = e.mem.alloc(0x240);
    e.mem.set_u32(actor, vt);
    e.mem.set_u32(actor + 0x1e8, animation);
    let process = e.mem.alloc(0x400);
    e.mem.set_u32(process, process_vt);
    e.mem.set_u32(actor + 0x68, process);
    actor
}

/// The idle form: an embedded name object at +0x18 (its vtable pointer sits at +0x18 itself,
/// the exe's `mov eax,[form+0x18]; mov edx,[eax+0x14]; call edx` with `this = form+0x18`),
/// whose name slot answers with the word at +4.
fn idle_form_at(e: &mut Engine, name: u32) -> u32 {
    let vt = vtable(e, 0x20);
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form + 0x18, vt);
    e.mem.set_u32(form + 0x1c, name);
    form
}

/// An `Animation` whose manager at +0xd8 holds the palette at +0x78, for the add-ons' palette
/// adds.
fn animation_at(e: &mut Engine) -> u32 {
    let animation = e.mem.alloc(0x13c);
    let manager = e.mem.alloc(0x80);
    let palette = e.mem.alloc(0x10);
    e.mem.set_u32(animation + 0xd8, manager);
    e.mem.set_u32(manager + 0x78, palette);
    animation
}

/// The world the idle tests share: the pages, the stand-ins and the vtable answers, and the
/// constructor's answers left clear (no KF, no animation objects, no add-ons).
fn world_for(e: &mut Engine) {
    idle_world(e);
    runtime_stand_ins(e);
    vtable_answers(e);
}

/// The idle form's and the loader's answers: two animation objects, an add-on and a KF model,
/// each with the counts its releases decrement (above the destructor's slot).
fn loaded_world(e: &mut Engine, kf: u32) -> (u32, u32, u32, u32, u32, u32) {
    let vt = vtable(e, 0x20);
    let object_a = e.mem.alloc(0x40);
    let object_b = e.mem.alloc(0x40);
    let add_on = e.mem.alloc(0x20);
    let kf_model = e.mem.alloc(0x20);
    let name = e.mem.alloc(0x10);
    e.mem.set_u32(object_a, vt);
    e.mem.set_u32(object_b, vt);
    e.mem.set_u32(add_on + 4, 2);
    e.mem.set_u32(kf_model + 0xc, 2);
    e.mem.set_u32(kf_model + 0x10, 2);
    e.mem.set_u32(ANIM_OBJECT, object_a);
    e.mem.set_u32(ANIM_OBJECT + 4, object_b);
    e.mem.set_u32(ADD_ON_ANSWER, add_on);
    e.mem.set_u32(LOAD_KF_ANSWER, kf);
    e.mem.set_u32(LOAD_IDLE_KF_ANSWER, kf);
    (object_a, object_b, add_on, kf_model, name, kf)
}

// ---- The constructor ----

/// Builds an idle for a form whose KF load fails: the members set, the pointers nil, the state
/// 0 and the strings built and destroyed.
#[test]
fn constructor_without_a_model() {
    Diff::new(entry!(
        0x0049_65d0,
        idle::anim_idle_constructor(Ptr<_>, Ptr, u32, u32, Ptr, u8, Ptr) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 7]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        world_for(e);
        let name = e.mem.alloc(0x10);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        let idle = dirty(e, 0x38);
        vec![
            idle,
            form,
            case.word(0),
            1,
            actor,
            case.word(1) as u8 as u32,
            animation,
        ]
    })
    .run()
    .assert_same();
}

/// Builds an idle whose KF loads: the model stored and add-refed through the loader's path the
/// `load_kf` byte picks, the two add-ons attached, palette-added and flagged, the state 1.
#[test]
fn constructor_with_a_model() {
    Diff::new(entry!(
        0x0049_65d0,
        idle::anim_idle_constructor(Ptr<_>, Ptr, u32, u32, Ptr, u8, Ptr) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 7])])
    .setup(|e, case| {
        world_for(e);
        let (object_a, object_b, add_on, kf_model, name, _kf) = loaded_world(e, 0);
        let _ = (object_a, object_b, add_on, kf_model);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let actor = actor_at(e, animation);
        let idle = dirty(e, 0x38);
        vec![
            idle,
            form,
            case.word(1),
            1,
            actor,
            case.word(0) as u8 as u32,
            animation,
        ]
    })
    .run()
    .assert_same();
}

/// Builds an idle for a null actor: the add-on loop skipped, the model still loaded.
#[test]
fn constructor_without_an_actor() {
    Diff::new(entry!(
        0x0049_65d0,
        idle::anim_idle_constructor(Ptr<_>, Ptr, u32, u32, Ptr, u8, Ptr) -> Ptr
    ))
    .runtime()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world_for(e);
        let (.., name, _kf) = loaded_world(e, 0);
        let form = idle_form_at(e, name);
        let animation = animation_at(e);
        let idle = dirty(e, 0x38);
        vec![idle, form, 4, 1, 0, case.word(0) as u8 as u32, animation]
    })
    .run()
    .assert_same();
}

// ---- The destructor, the deleting destructors and the state moves ----

/// An idle whose members are known: the state `flags`, the play type `play`, the actor
/// `actor`, the sequence `sequence`, everything else nil (the unread members stay dirty).
fn idle_at(e: &mut Engine, flags: u32, play: u32, sequence: u32, actor: u32) -> u32 {
    let idle = dirty(e, 0x38);
    for at in (0x8..0x38).step_by(4) {
        e.mem.set_u32(idle + at, 0);
    }
    e.mem.set_u32(idle + 0x8, flags);
    e.mem.set_u32(idle + 0xc, play);
    e.mem.set_u32(idle + 0x18, sequence);
    e.mem.set_u32(idle + 0x34, actor);
    idle
}

/// Destroys an idle whose members are all nil: the detach's loop skips both add-on slots,
/// the state is 1 so the loader does not drop the idle, and the actor is nil so the anim
/// action's tail is skipped.
#[test]
fn destructor_of_an_idle_with_nil_members() {
    Diff::new(entry!(0x0049_69b0, idle::anim_idle_destruct(Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            vec![idle_at(e, 1, 0, 0, 0)]
        })
        .run()
        .assert_same();
}

/// The deleting destructor with the delete bit clear: the destructor body runs, the object
/// stays.
#[test]
fn scalar_deleting_destructor_without_the_delete() {
    Diff::new(entry!(
        0x0049_6980,
        idle::anim_idle_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .runtime()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        e.mem.set_u32(ANIM_ACTION, 0);
        vec![idle_at(e, 1, 0, 0, 0), 0]
    })
    .run()
    .assert_same();
}

/// The deleting destructor with the delete bit set: the destructor body runs, then the
/// executable's sized free takes the idle's 0x38 bytes back.
#[test]
fn scalar_deleting_destructor_frees_the_object() {
    Diff::new(entry!(
        0x0049_6980,
        idle::anim_idle_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .runtime()
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _case| {
        world_for(e);
        e.mem.set_u32(ANIM_ACTION, 0);
        vec![idle_at(e, 1, 0, 0, 0), 1]
    })
    .run()
    .assert_same();
}

/// The `NiRefObject` deleting destructor: the base's teardown, then the sized free of the
/// 8-byte object when the delete bit is set.
#[test]
fn ref_object_deleting_destructor() {
    Diff::new(entry!(
        0x0049_68e0,
        idle::ref_object_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .runtime()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world_for(e);
        let object = dirty(e, 8);
        vec![object, case.word(0)]
    })
    .run()
    .assert_same();
}

/// Begins a loaded idle: the sequence goes into `pSeq`, the state becomes 2 and, for play
/// type 3, the actor is told to play the sequence. Another state answers 0 and stores
/// nothing.
#[test]
fn idle_begin_moves_a_loaded_idle_to_playing() {
    Diff::new(entry!(0x0049_6fe0, idle::idle_begin(Ptr<_>, Ptr<_>) -> u8))
        .runtime()
        .inputs(&[Input::Of(&[1, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            let sequence = block(e, 0x48, &[]);
            let idle = idle_at(e, case.word(0), case.word(1), 0, 0x1234);
            vec![idle, sequence]
        })
        .run()
        .assert_same();
}

/// Finishes a playing idle: a sequence that still has a state leaves the idle alone; a
/// sequence without one moves the idle to 3, clears the actor's anim action 0xd and, for
/// play type 2 with an animation, frees the animation's special idle. Another state does
/// nothing.
#[test]
fn idle_done_moves_a_playing_idle_to_done() {
    Diff::new(entry!(0x0049_7040, idle::idle_done(Ptr<_>, Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[2, 0]), Input::Of(&[1, 3])])
        .setup(|e, case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0xd);
            let sequence = block(e, 0x48, &[]);
            e.mem.set_u32(sequence + 0x44, case.word(1) & 1);
            let idle = idle_at(e, case.word(0), 0, sequence, 0x1234);
            vec![idle, 0]
        })
        .run()
        .assert_same();
}

/// Stores a sequence in an idle whose `pSeq` is nil.
#[test]
fn idle_set_sequence_stores_the_sequence() {
    Diff::new(entry!(0x0049_70e0, idle::idle_set_sequence(Ptr<_>, Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            let sequence = block(e, 0x48, &[]);
            let idle = idle_at(e, 2, 0, 0, 0);
            vec![idle, sequence]
        })
        .run()
        .assert_same();
}

// ---- The detach ----

/// An animation object whose embedded name object (+0x18) answers the name slot with `name`.
fn animation_object_at(e: &mut Engine, name: u32) -> u32 {
    let vt = vtable(e, 0x20);
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object + 0x18, vt);
    e.mem.set_u32(object + 0x1c, name);
    object
}

/// An add-on object whose count (+4) has one to spare, whose kind-of tests answer no and
/// whose parent (+0x18) is `parent`.
fn add_on_at(e: &mut Engine, parent: u32) -> u32 {
    let vt = vtable(e, 0x20);
    let add_on = e.mem.alloc(0x20);
    e.mem.set_u32(add_on, vt);
    e.mem.set_u32(add_on + 4, 2);
    e.mem.set_u32(add_on + 0x18, parent);
    add_on
}

/// The detach's world: the actor's animation with its manager and palette, two animation
/// objects with names, a parent, two add-on objects and a sequence, and the thread gate's
/// value (set: the task queue takes the add-ons; clear: the shadow scene does).
fn detach_world(e: &mut Engine, special: bool) -> (u32, u32, u32, u32, u32, u32, u32) {
    let animation = animation_at(e);
    e.mem.set_u32(animation + 8, 0);
    let actor = actor_at(e, animation);
    let parent_vt = vtable(e, 0xf0);
    let parent = block(e, 4, &[parent_vt]);
    let name = e.mem.alloc(0x10);
    let object_a = animation_object_at(e, name);
    let object_b = animation_object_at(e, name);
    let add_on_a = add_on_at(e, parent);
    let add_on_b = add_on_at(e, parent);
    let sequence = block(e, 0x48, &[]);
    e.mem.set_u32(GATE_OBJECT + 4, u32::from(special));
    (
        actor, sequence, name, object_a, object_b, add_on_a, add_on_b,
    )
}

/// Detaches an idle without add-ons: the loop skips both slots, the state 1 keeps the loader
/// from dropping the idle, and the actor's anim action is not the idle's so it stays.
#[test]
fn detach_of_an_idle_without_add_ons() {
    Diff::new(entry!(0x0049_6a50, idle::idle_detach(Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            let (actor, ..) = detach_world(e, false);
            vec![idle_at(e, 1, 0, 0, actor)]
        })
        .run()
        .assert_same();
}

/// Detaches an idle whose add-ons are attached, on the special thread: both go to the task
/// queue, out of the palette, to the animation, and the loader drops the state-0 idle.
#[test]
fn detach_hands_the_add_ons_to_the_task_queue() {
    Diff::new(entry!(0x0049_6a50, idle::idle_detach(Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            let (actor, sequence, name, object_a, object_b, add_on_a, add_on_b) =
                detach_world(e, true);
            let _ = name;
            let idle = idle_at(e, 0, 0, sequence, actor);
            e.mem.set_u32(idle + 0x1c, object_a);
            e.mem.set_u32(idle + 0x20, object_b);
            e.mem.set_u32(idle + 0x24, add_on_a);
            e.mem.set_u32(idle + 0x28, add_on_b);
            vec![idle]
        })
        .run()
        .assert_same();
}

/// The same detach on the game thread: the add-ons go to the shadow scene's node and their
/// parent's detach child instead.
#[test]
fn detach_sends_the_add_ons_through_the_shadow_scene() {
    Diff::new(entry!(0x0049_6a50, idle::idle_detach(Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            let (actor, sequence, name, object_a, object_b, add_on_a, add_on_b) =
                detach_world(e, false);
            let _ = name;
            let idle = idle_at(e, 0, 0, sequence, actor);
            e.mem.set_u32(idle + 0x1c, object_a);
            e.mem.set_u32(idle + 0x20, object_b);
            e.mem.set_u32(idle + 0x24, add_on_a);
            e.mem.set_u32(idle + 0x28, add_on_b);
            vec![idle]
        })
        .run()
        .assert_same();
}

/// A detach whose actor's anim action is the idle's sequence and whose process holds it: the
/// actor's anim action is cleared.
#[test]
fn detach_clears_the_anim_action_holding_the_sequence() {
    Diff::new(entry!(0x0049_6a50, idle::idle_detach(Ptr<_>)))
        .runtime()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _case| {
            world_for(e);
            let (actor, sequence, name, object_a, object_b, add_on_a, add_on_b) =
                detach_world(e, false);
            e.mem.set_u32(ANIM_ACTION, 0xd);
            e.mem.set_u32(HELD_ANSWER, sequence);
            let idle = idle_at(e, 1, 0, sequence, actor);
            e.mem.set_u32(idle + 0x1c, object_a);
            e.mem.set_u32(idle + 0x20, object_b);
            e.mem.set_u32(idle + 0x24, add_on_a);
            e.mem.set_u32(idle + 0x28, add_on_b);
            let _ = name;
            vec![idle]
        })
        .run()
        .assert_same();
}

// ---- The loaded move ----

/// The model a started idle holds: the group at +8 and the two counts the add and the release
/// move.
fn kf_model_at(e: &mut Engine, group: u32) -> u32 {
    let kf = block(e, 0x20, &[]);
    e.mem.set_u32(kf + 8, group);
    e.mem.set_u32(kf + 0xc, 2);
    e.mem.set_u32(kf + 0x10, 2);
    kf
}

/// The loader move for a nil model: the KF slot set nil and the state reset to 0.
#[test]
fn loaded_without_a_model_resets_the_state() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Flag])
        .setup(|e, _case| {
            world_for(e);
            let idle = idle_at(e, 2, 3, 0, 0);
            vec![idle, 0]
        })
        .run()
        .assert_same();
}

/// The loader move with a model and no actor: the model stored and add-refed, the state 1,
/// no start (the actor is nil).
#[test]
fn loaded_with_a_model_and_no_actor_loads_it() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Flag])
        .setup(|e, _case| {
            world_for(e);
            let kf = kf_model_at(e, 0);
            let idle = idle_at(e, 2, 3, 0, 0);
            vec![idle, kf]
        })
        .run()
        .assert_same();
}

/// The loader move with an actor but no animation anywhere: the idle runs its own deleting
/// destructor through its vtable (the model's group is nil so the start is never reached, and
/// the held sequence matches the nil one, so the detach also clears the anim action).
#[test]
fn loaded_without_an_animation_deletes_itself() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Flag])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0xd);
            e.mem.set_u32(HELD_ANSWER, 0);
            let kf = kf_model_at(e, 0);
            let actor = actor_at(e, 0);
            let idle = idle_at(e, 1, 3, 0, actor);
            e.mem.set_u32(idle, VTABLE_ANIM_IDLE);
            vec![idle, kf]
        })
        .run()
        .assert_same();
}

/// The loader move that starts the current idle: the animation's `IdleStart` plays the model's
/// group and moves the idle to playing (anim action 0xd), and the type 3 tail tells the actor
/// the sequence once more.
#[test]
fn loaded_type_3_starts_the_current_idle() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Flag])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            e.mem.set_u32(ADD_ANIMATION_ANSWER, 1);
            let sequence = block(e, 8, &[]);
            e.mem.set_u32(START_GROUP_ANSWER, sequence);
            e.mem.set_u32(IDLE_FORM_BYTE_ANSWER, 0);
            e.mem.set_u32(IDLE_FORM_WORD_ANSWER, 0);
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
            let animation = animation_at(e);
            let actor = actor_at(e, animation);
            let group = block(e, 0x40, &[]);
            let kf = kf_model_at(e, group);
            let form = block(e, 0x10, &[]);
            let idle = idle_at(e, 1, 3, 0, actor);
            e.mem.set_u32(idle + 0x10, kf);
            e.mem.set_u32(idle + 0x14, 3);
            e.mem.set_u32(idle + 0x2c, form);
            e.mem.set_u32(idle + 0x30, animation);
            e.mem.set_u32(animation + 0x124, idle);
            vec![idle, kf]
        })
        .run()
        .assert_same();
}

/// The loader move when `AddAnimation` refuses the model: `IdleStart` marks the idle done and
/// frees it, and the loader frees the animation's special idle, which parks it in the first
/// free-when-inactive place (its sequence stands nil so no blend out runs).
#[test]
fn loaded_frees_the_special_idle_when_the_model_cannot_be_added() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Flag])
        .setup(|e, _case| {
            world_for(e);
            e.mem.set_u32(ANIM_ACTION, 0);
            e.mem.set_u32(ADD_ANIMATION_ANSWER, 0);
            e.mem.set_u32(IDLE_SEQUENCE_ANSWER, 0);
            let animation = animation_at(e);
            let actor = actor_at(e, animation);
            let group = block(e, 0x40, &[]);
            let kf = kf_model_at(e, group);
            let form = block(e, 0x10, &[]);
            let idle = idle_at(e, 1, 3, 0, actor);
            e.mem.set_u32(idle + 0x10, kf);
            e.mem.set_u32(idle + 0x14, 3);
            e.mem.set_u32(idle + 0x2c, form);
            e.mem.set_u32(idle + 0x30, animation);
            e.mem.set_u32(animation + 0x124, idle);
            vec![idle, kf]
        })
        .run()
        .assert_same();
}

/// The loader move of play type 0: the animation replaces its queued idle — when
/// `AddAnimation` takes the queued idle's model, the queued pointer clears; refused, it stays.
#[test]
fn loaded_type_0_replaces_the_queued_idle() {
    Diff::new(entry!(0x0049_6cd0, idle::anim_idle_loaded(Ptr<_>, Ptr)))
        .runtime()
        .inputs(&[Input::Of(&[1]), Input::Of(&[0])])
        .setup(|e, case| {
            world_for(e);
            e.mem.set_u32(ADD_ANIMATION_ANSWER, case.word(0));
            let animation = animation_at(e);
            let actor = actor_at(e, animation);
            let queued = idle_at(e, 1, 0, 0, 0);
            let queued_kf = kf_model_at(e, 0);
            e.mem.set_u32(queued + 0x10, queued_kf);
            e.mem.set_u32(animation + 0x128, queued);
            let idle = idle_at(e, 1, 0, 0, actor);
            e.mem.set_u32(idle + 0x30, animation);
            let kf = kf_model_at(e, 0);
            vec![idle, kf]
        })
        .run()
        .assert_same();
}
