//! `MobileObject` (its Xbox PDB source unit), its dialogue part: the update with the voice
//! (`009339a0`: the voice and its sound started from a save buffer, the process's and the 3D's
//! steps), the end of a conversation (`00933d20`), `StopCurrentDialogue`, the say-to topic info,
//! the starts of a conversation package (`00934fd0`, `00935480`), the talking activator's form and
//! its controller's step (`00936b20`), the radius test, the topic infos said once a day (their
//! record, the test and the expiry), the sound and voice callbacks (`00935cc0`, `00935d90`,
//! `00935f00`, `SayToCallBack`, `00936ac0`) and the say-to callback's finish (`00935f60`: the face
//! action and the subtitle), `GetActualHeading` and `bhkCharacterController::GetCurrentState`.
//!
//! **Native.** Between these and the unit's other functions the calls are typed calls; the other
//! families' typed functions are typed calls too (the leaves, the AI queries' package type and
//! current package, the forms' lookup by id and the package's setters, the extra data's sound
//! handles and say-to lists, the settings' and the audio's readers, the C runtime's allocation,
//! cast and truncation, the scene's controller lookup and walk, the points' difference and the
//! radius test). Every slot is called through the slot, and every other callee by address, as the
//! exe calls it; the script line's action flag (`005ac750`) stays a call by address, as a script
//! function can override it. The unit's play by sound id (`00933150`) and `IsinDialogue`
//! (`009336c0`) are typed calls into [`super::mobile_object`]. The dialogue sound's start
//! (`009344d0`) stays translated: JIP LN NVSE's voice modulation fix is a seam inside it
//! (`00934ac8`).
//!
//! **Threads and floats.** These run on main and on the AI threads. The radius test's band and
//! margin sums, the said-once expiry's sums and differences, the face action's share, the
//! activator's time in seconds and the heading's adjustment are the exe's x87 steps
//! (`engine_core::x87`, at the running thread's precision), stored as the exe stores them; a moved
//! float is loaded as `FLD` loads it (a signalling NaN quieted) and compared as the exe's `FCOMP`
//! and flag tests compare it.

use super::{
    actor_alert, actor_core, actor_dialogue, actor_p7, mobile_object, movement, process_lists,
    FAMILY,
};
use crate::{
    ai_queries, cell_refs, crt, dispatch, distant_terrain, draw, draw_f, extra_data, forms,
    game_update, magic, multibound, pathing, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player character (the global word).
const PLAYER: u32 = 0x011d_ea3c;
/// The actor whose voice plays (the global word `00935d90` clears).
const SPEAKING_ACTOR: u32 = 0x011e_0548;
/// The save/load game (its word) and the data handler (its word).
const SAVE_LOAD: u32 = 0x011d_e45c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The process lists, and the special idle manager the conversation's actors are released from.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const IDLE_MANAGER: u32 = 0x011f_11e0;
/// The frame timer (its clock, `00825c00`).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The talk sequence the activator's controller plays (the word `00935ef0` reads).
const TALK_SEQUENCE: u32 = 0x011c_6268;
/// The class the activator's controller is looked up by.
const CONTROLLER_RTTI: u32 = 0x011f_36ac;
/// The game time the said-once records hold: the day (+9 bits), the signed month byte, the
/// year (+13 bits) and the hour.
const GAME_DAY: u32 = 0x011a_39c4;
const GAME_MONTH: u32 = 0x011e_0360;
const GAME_YEAR: u32 = 0x011e_035c;
const GAME_HOUR: u32 = 0x011e_0358;
/// The settings: the lip sync's float the voice's end restores (and where it goes), the said-once
/// hours, the subtitles' byte and the face's distance.
const LIP_SETTING: u32 = 0x011d_32c4;
const LIP_VALUE: u32 = 0x011d_951c;
const SAID_ONCE_HOURS: u32 = 0x011d_0af0;
const SUBTITLES: u32 = 0x011d_8928;
const FACE_DISTANCE: u32 = 0x011c_d378;
/// The dialogue's display flag byte (`00935f60`'s other subtitle test).
const SHOW_DIALOGUE: u32 = 0x011f_122d;
/// The exe's constants: the radius test's band (a double) and its height and margin (floats),
/// the hours in a day (a double), the face action's divisor and the milliseconds in a second
/// (doubles), the activator's floor (a double) and its floor value (a float), and the package
/// floats the callbacks store.
const BAND: u32 = 0x0101_db88;
const BAND_HEIGHT: u32 = 0x0101_e704;
const RADIUS_MARGIN: u32 = 0x0101_e340;
const DAY_HOURS: u32 = 0x0103_5838;
const FACE_DIVISOR: u32 = 0x0101_7a40;
const MILLISECONDS: u32 = 0x0101_7b70;
const ACTIVATOR_FLOOR: u32 = 0x0101_6408;
const ACTIVATOR_FLOOR_VALUE: u32 = 0x0101_3ea4;
const DONE_SUCCESS: u32 = 0x0101_7870;
const NOT_DONE_SUCCESS: u32 = 0x0101_7868;
const DONE_FAILED: u32 = 0x0101_7718;
const NOT_DONE_FAILED: u32 = 0x0101_62c0;
/// The conversation's class pair for the cast of the saved package (`DialoguePackage`).
const CAST_SOURCE: u32 = 0x0118_46a0;
const CAST_TARGET: u32 = 0x0119_9c3c;
/// The subtitle's format with a name, and the heading's two animation classes.
const NAMED_SUBTITLE: u32 = 0x0103_0f1c;
const HEADING_ROOT: u32 = 0x0126_7e64;
const HEADING_ENTRY: u32 = 0x0126_83ec;

/// The mobile object's process (+0x68), talking activator (+0x6c), say-to fail timer (+0x78), the
/// conversation's rest (+0x74) and its bytes: speaking done (+0x7c), talking to the player
/// (+0x7d), sound file done (+0x7f), voice file done (+0x80), do not run the say-to callback
/// (+0x83), the sound callback's mode (+0x84) and its success (+0x85).
const PROCESS: u32 = 0x68;
const TALKING_ACTIVATOR: u32 = 0x6c;
const REST: u32 = 0x74;
const FAIL_TIMER: u32 = 0x78;
const SPEAKING_DONE: u32 = 0x7c;
const TALKING_TO_PLAYER: u32 = 0x7d;
const SOUND_FILE_DONE: u32 = 0x7f;
const VOICE_FILE_DONE: u32 = 0x80;
const NO_SAY_TO_CALLBACK: u32 = 0x83;
const CALLBACK_MODE: u32 = 0x84;
const CALLBACK_SUCCESS: u32 = 0x85;
/// A conversation package's type.
const DIALOGUE_PACKAGE: i32 = 0x1c;

/// A float as `FLD dword` loads it (a signalling NaN quieted).
fn quiet(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

/// A float in memory as `FLD dword` loads it, as its bits.
fn quiet_at(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// An x87 result stored as a float and loaded again (`FSTP dword`, `FLD dword`), as its bits.
fn stored(value: f64) -> u32 {
    x87_quiet_bits(x87_store32(value))
}

fn is_set(e: &Engine, object: u32, at: u32) -> bool {
    e.mem.u8(object.wrapping_add(at)) != 0
}

fn set_byte(e: &mut Engine, object: u32, at: u32, value: u8) {
    e.mem.set_u8(object.wrapping_add(at), value);
}

/// The mobile object's process (`008d8520`).
fn process_of(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, object))
}

fn word_at_0(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this))
}

fn next_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

fn word_at_20(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this))
}

fn target_of(e: &mut Engine, package: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
}

fn item_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// `MobileObject::GetCurrentPackage` (`009344a0`, the AI queries' own).
fn current_package(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, object)
    )
}

fn form_by_id(e: &mut Engine, id: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    )
}

/// A handle's or a smart pointer's release (`00483710`, which does nothing).
fn release(e: &mut Engine, object: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, object)
    );
}

fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

fn audio(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
}

fn setting_float(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

fn setting_byte(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    )
}

fn clock(e: &mut Engine) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(FRAME_TIMER))
    )
}

fn sound_handle_init(e: &mut Engine, handle: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    )
}

fn sound_handle_copy(e: &mut Engine, handle: u32, source: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, handle, source)
    )
}

/// `TESObjectREFR::GetExtraDataList`-like `005d43c0`: the reference's extra data list.
fn extras_of(e: &mut Engine, reference: u32) -> u32 {
    e.call(0x005d_43c0, &args![reference]).u32()
}

/// Whether the object is an actor (`00574900`).
fn is_actor(e: &mut Engine, object: u32) -> bool {
    e.call(0x0057_4900, &args![object]).bool()
}

/// The reference whose extra data the said-once records are kept in: an actor's base reference
/// (`005e3fa0`), anything else itself.
fn said_once_holder(e: &mut Engine, object: u32) -> u32 {
    if is_actor(e, object) {
        e.call(0x005e_3fa0, &args![object]).u32()
    } else {
        object
    }
}

/// The said-once record of the object's holder (`0042efe0` of its extra data list).
fn said_once_record(e: &mut Engine, object: u32) -> u32 {
    let holder = said_once_holder(e, object);
    let extras = extras_of(e, holder);
    typed_call!(
        extra_data::FAMILY,
        0x0042_efe0,
        extra_data::more_setters::said_once(e, extras)
    )
}

/// The actor a sound callback's word names (`004839c0`), when it is one (slot 0xfc); else 0.
fn callback_actor(e: &mut Engine, value: u32) -> u32 {
    let actor = form_by_id(e, value);
    if actor != 0 && e.vcall(actor, 0xfc, &[]).bool() {
        actor
    } else {
        0
    }
}

// ---- The update with the voice -------------------------------------------------------------

// Typed from 009339a0
/// The update of a mobile object with its voice: slot 0x1e4, then, with a save buffer, a process
/// and the speaking-done byte, the voice started from the buffer (its sound first when the buffer
/// names one: played on the object's base reference or by sound id through `00933150`, with
/// `00935cc0` as its callback; the voice through slot 0x284, with `00935d90`, its volume to the
/// process's slot 0x318), then slots 0x268 and 0x2f8 with the time (unless `skip_process_update`)
/// around slot 0x140, the conversation's speaker set when a voice started, the parent cell's
/// `0054baf0` and slot 0x178.
pub fn voice_update(
    e: &mut Engine,
    this: Ptr,
    seconds: f32,
    save_buffer: Ptr,
    skip_process_update: u8,
) {
    let this = this.addr();
    let save_buffer = save_buffer.addr();
    e.vcall(this, 0x1e4, &[]);
    let process = process_of(e, this);
    let acquired = e.vcall(process, 0x22c, &[]).u32();
    let acquired = if acquired != 0 && package_type(e, acquired) == DIALOGUE_PACKAGE {
        acquired
    } else {
        0
    };
    let mut voice_started = false;
    if save_buffer != 0 && process_of(e, this) != 0 && is_set(e, this, SPEAKING_DONE) {
        e.with_stack(12, |e, voice_handle| {
            let voice_handle = voice_handle.addr();
            sound_handle_init(e, voice_handle);
            voice_started = true;
            e.mem.set_u32(SPEAKING_ACTOR, this);
            set_byte(e, this, TALKING_TO_PLAYER, 1);
            let mut play_voice = true;
            if word_at_20(e, save_buffer) != 0 {
                let form = word_at_20(e, save_buffer);
                let sound_id = form_id(e, form);
                e.with_stack(12, |e, sound_handle| {
                    let sound_handle = sound_handle.addr();
                    sound_handle_init(e, sound_handle);
                    if e.call(0x005e_3fa0, &args![this]).u32() != 0 {
                        e.call(0x005e_3fa0, &args![this]);
                        e.with_stack(12, |e, instance| {
                            let instance = instance.addr();
                            let audio = audio(e);
                            let created = e
                                .call(0x00ad_73b0, &args![audio, instance, sound_id, 0x105u32])
                                .u32();
                            sound_handle_copy(e, sound_handle, created);
                            release(e, instance);
                        });
                        e.call(0x00ad_8830, &args![sound_handle, 0u32]);
                    } else {
                        e.with_stack(12, |e, created| {
                            let created = created.addr();
                            typed_call!(
                                FAMILY,
                                0x0093_3150,
                                mobile_object::play_sound_id(
                                    e,
                                    Ptr::new(this),
                                    Ptr::new(created),
                                    sound_id,
                                    0u8,
                                    0x4000_0102u32,
                                    1u32
                                )
                            );
                            sound_handle_copy(e, sound_handle, created);
                            release(e, created);
                        });
                    }
                    let manager = e.call(0x00ad_9060, &[]).u32();
                    let actor_id = form_id(e, this);
                    let handle_id = word_at_0(e, sound_handle);
                    e.call(
                        0x00ad_bfd0,
                        &args![manager, handle_id, 0x0093_5cc0u32, actor_id],
                    );
                    play_voice = false;
                    set_byte(e, this, SOUND_FILE_DONE, 0);
                    set_byte(e, this, SPEAKING_DONE, 0);
                    release(e, sound_handle);
                });
            }
            if (u8::from(play_voice) & e.mem.u8(this.wrapping_add(SOUND_FILE_DONE))) != 0 {
                let player = e.mem.u32(PLAYER);
                let worldspace = typed_call!(
                    pathing::FAMILY,
                    0x0044_1110,
                    pathing::location::world_space(e, Ptr::new(save_buffer))
                );
                let reference = typed_call!(
                    FAMILY,
                    0x0096_11e0,
                    super::actor_frame::word_at_18(e, Ptr::new(save_buffer))
                );
                let object = item_of(e, save_buffer);
                let length = e.call(0x0040_48e0, &args![object]).u32();
                let buffer_id = form_id(e, save_buffer);
                let loaded =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, save_buffer));
                let sound_data = typed_call!(
                    dispatch::FAMILY,
                    0x0046_0140,
                    dispatch::refs::at_10(e, Ptr::new(save_buffer))
                )
                .addr();
                let sound_id = word_at_0(e, sound_data);
                let volume = e
                    .vcall(
                        this,
                        0x284,
                        &args![
                            sound_id,
                            voice_handle,
                            loaded,
                            buffer_id,
                            length,
                            reference,
                            worldspace,
                            player,
                            1u32,
                            1u32,
                            0u32,
                            1u32,
                            1u32
                        ],
                    )
                    .f64();
                let volume = stored(volume);
                let manager = e.call(0x00ad_9060, &[]).u32();
                let actor_id = form_id(e, this);
                let handle_id = word_at_0(e, voice_handle);
                e.call(
                    0x00ad_bfd0,
                    &args![manager, handle_id, 0x0093_5d90u32, actor_id],
                );
                set_byte(e, this, VOICE_FILE_DONE, 0);
                let process = process_of(e, this);
                e.vcall(process, 0x318, &args![volume]);
            }
            release(e, voice_handle);
        });
    }
    let seconds = quiet(seconds);
    if skip_process_update == 0 {
        e.vcall(this, 0x268, &args![seconds]);
    }
    e.vcall(this, 0x140, &[]);
    if skip_process_update == 0 {
        e.vcall(this, 0x2f8, &args![seconds]);
    }
    if voice_started && acquired != 0 {
        e.mem.set_u32(acquired.wrapping_add(0x94), this);
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, this)
    );
    if cell != 0 {
        e.call(0x0054_baf0, &args![cell]);
    }
    e.vcall(this, 0x178, &[]);
}

// ---- The conversation ----------------------------------------------------------------------

// Typed from 00933d20
/// The end of a conversation: with a process (and the save/load game not loading, `0047c850`),
/// the process's slot 0x24c with 0; when its saved package (slot 0x22c) is a conversation
/// package, that package's conversation (cast) is ended: its sound stopped (`009ef530`), its two
/// actors released from the idle manager, given each other as their last speakers and a rest of
/// 1.0, their idles and processes reset, their packages re-evaluated, its talking reference's
/// talking actors removed and the reference put on the process lists' change list, and the
/// conversation deleted (or handed to the save/load game). Otherwise the process's slot 0x674
/// with 4 becomes its last speaker, with a rest of 1.0.
pub fn end_conversation(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let process = e.mem.u32(this.wrapping_add(PROCESS));
    if process == 0 {
        return;
    }
    let save_load = e.mem.u32(SAVE_LOAD);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save_load)
    ) {
        return;
    }
    e.vcall(process, 0x24c, &args![0u32]);
    if e.vcall(process, 0x22c, &[]).u32() != 0 {
        let acquired = e.vcall(process, 0x22c, &[]).u32();
        if package_type(e, acquired) == DIALOGUE_PACKAGE {
            let acquired = e.vcall(process, 0x22c, &[]).u32();
            let conversation = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, acquired, 0u32, CAST_SOURCE, CAST_TARGET, 0u32)
            );
            if conversation != 0 {
                end_cast(e, conversation);
            }
            return;
        }
    }
    let process = process_of(e, this);
    let other = e.vcall(process, 0x674, &args![4u32]).u32();
    let process = process_of(e, this);
    e.vcall(process, 0x650, &args![1u32]);
    let process = process_of(e, this);
    e.vcall(process, 0x624, &args![other]);
    e.mem.set_f32(this.wrapping_add(REST), 1.0);
}

/// [`end_conversation`]'s end of a conversation package's conversation.
fn end_cast(e: &mut Engine, conversation: u32) {
    if e.call(0x00ad_8ce0, &args![conversation.wrapping_add(0x80)])
        .bool()
    {
        e.call(0x009e_f530, &args![conversation]);
    }
    let starter = e.call(0x009e_e040, &args![conversation]).u32();
    let target = e.call(0x008d_80e0, &args![conversation]).u32();
    for actor in [starter, target] {
        if actor != 0 {
            if e.vcall(actor, 0x100, &[]).bool() {
                e.call(0x0090_6050, &args![IDLE_MANAGER, actor]);
            }
            let process = process_of(e, actor);
            e.vcall(process, 0x650, &args![1u32]);
            set_byte(e, actor, VOICE_FILE_DONE, 1);
        }
    }
    if starter != 0 && target != 0 {
        let process = process_of(e, starter);
        e.vcall(process, 0x624, &args![target]);
        let process = process_of(e, target);
        e.vcall(process, 0x624, &args![starter]);
        e.mem.set_f32(starter.wrapping_add(REST), 1.0);
        e.mem.set_f32(target.wrapping_add(REST), 1.0);
        let process = process_of(e, starter);
        e.vcall(process, 0x374, &args![0u32]);
        let process = process_of(e, target);
        e.vcall(process, 0x374, &args![0u32]);
    }
    for actor in [starter, target] {
        let idle = e.vcall(actor, 0x1e4, &[]).u32();
        if idle != 0 {
            e.call(0x0049_8910, &args![idle, 1u32, 0u32]);
        }
    }
    for actor in [starter, target] {
        if actor != 0 && process_of(e, actor) != 0 {
            let process = process_of(e, actor);
            e.vcall(process, 0x2ec, &args![0u32]);
        }
    }
    current_package(e, starter);
    current_package(e, target);
    let process = process_of(e, starter);
    e.vcall(process, 0x714, &args![starter]);
    if e.vcall(starter, 0x100, &[]).bool() {
        let process = process_of(e, starter);
        if e.vcall(process, 0x22c, &[]).u32() == 0 && !clearing_data(e) {
            let process = process_of(e, starter);
            e.vcall(process, 0x24, &args![starter, 1u32]);
        }
    }
    if target != 0
        && typed_call!(
            FAMILY,
            0x0093_36c0,
            mobile_object::is_in_dialogue(e, Ptr::new(target))
        )
        && process_of(e, target) != 0
    {
        let process = process_of(e, target);
        e.vcall(process, 0x714, &args![target]);
        if !clearing_data(e) && e.vcall(target, 0x100, &[]).bool() {
            let process = process_of(e, target);
            e.vcall(process, 0x24, &args![target, 1u32]);
        }
    }
    let reference = typed_call!(
        magic::FAMILY,
        0x0040_36b0,
        magic::alchemy_item::cost_override(e, Ptr::new(conversation))
    ) as u32;
    if reference != 0 {
        for _ in 0..2 {
            let object = e.call(0x005e_3fa0, &args![reference]).u32();
            let extras = extras_of(e, object);
            typed_call!(
                extra_data::FAMILY,
                0x0042_e130,
                extra_data::more_setters::remove_talking_actor(e, extras)
            );
        }
        e.call(0x0096_d470, &args![PROCESS_LISTS, reference, 0u32]);
        typed_call!(
            FAMILY,
            0x0096_e870,
            process_lists::add_to_temp_change_list(e, Ptr::new(PROCESS_LISTS), reference)
        );
    }
    let save_load = e.mem.u32(SAVE_LOAD);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save_load)
    ) {
        e.call(0x0085_a2e0, &args![save_load, conversation]);
    } else {
        e.vcall(conversation, 0x10, &args![1u32]);
    }
}

/// Whether the data handler is clearing its data (`004226e0`).
fn clearing_data(e: &mut Engine) -> bool {
    let handler = e.mem.u32(DATA_HANDLER);
    typed_call!(
        extra_data::FAMILY,
        0x0042_26e0,
        extra_data::followers::clearing_data(e, handler)
    ) != 0
}

// Typed from 00934250
/// `MobileObject::StopCurrentDialogue` (Xbox PDB): with a process whose sound handle (slot 0x48c)
/// is playing (`00ad8ce0`), the say-to topic info's topic finished (its script's flag cleared,
/// the say-to extra removed, the topic's result run unless it has none, the script line's action
/// flag 0x40000 set, the say-to callback skipped once and the process's slot 0x88 with 0), the
/// callback's mode cleared, the process's slots 0x494 and 0x310 with 0 and the player's greeting
/// reset; then both file-done bytes set and, for a non-actor with a 3D, `008a5530`.
pub fn stop_current_dialogue(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let process = process_of(e, this);
    let mut valid = false;
    if process != 0 {
        e.with_stack(16, |e, handle| {
            let copied = e.vcall(process, 0x48c, &args![handle, 0u32]).u32();
            valid = e.call(0x00ad_8ce0, &args![copied]).bool();
            release(e, handle.addr());
        });
    }
    if valid {
        let topic = typed_call!(FAMILY, 0x0093_4430, say_to_topic_info(e, Ptr::new(this)));
        let script = e.call(0x0057_bd40, &args![this]).u32();
        e.call(0x0057_ad20, &args![this, 0u32]);
        let extras = extras_of(e, this);
        typed_call!(
            extra_data::FAMILY,
            0x0042_edb0,
            extra_data::more_setters::remove_say_to(e, extras)
        );
        if topic != 0 {
            if !e.call(0x0057_9200, &args![topic]).bool() {
                e.call(0x0061_f170, &args![topic, 1u32, this]);
            }
            let extras = extras_of(e, this);
            e.call(0x005a_c750, &args![script, extras, 0x40000u32]);
            set_byte(e, this, NO_SAY_TO_CALLBACK, 1);
            let process = process_of(e, this);
            e.vcall(process, 0x88, &args![0u32]);
        }
        set_byte(e, this, CALLBACK_MODE, 0xff);
        e.vcall(process, 0x494, &args![0u32]);
        e.vcall(process, 0x310, &args![0u32]);
        let player = e.mem.u32(PLAYER);
        typed_call!(
            game_update::FAMILY,
            0x0095_3ce0,
            game_update::player_steps::reset_greet(e, player)
        );
    }
    set_byte(e, this, VOICE_FILE_DONE, 1);
    set_byte(e, this, SOUND_FILE_DONE, 1);
    if !is_actor(e, this) && e.vcall(this, 0x1d0, &[]).u32() != 0 {
        typed_call!(
            FAMILY,
            0x008a_5530,
            actor_alert::face_fade(e, Ptr::new(this))
        );
    }
}

// Typed from 00934430
/// The say-to topic info of the object's extra data list (`0042ed70`).
pub fn say_to_topic_info(e: &mut Engine, this: Ptr) -> u32 {
    let extras = extras_of(e, this.addr());
    typed_call!(
        extra_data::FAMILY,
        0x0042_ed70,
        extra_data::more_setters::say_to_info(e, extras)
    )
}

// Typed from 00934450
/// The process's slot 0x230 with `requested` and the object, then its slot 0x244 (the two last
/// stack words, which `RET 0xc` takes, are not read).
pub fn process_request(e: &mut Engine, this: Ptr, requested: Ptr, _unused_2: u32, _unused_3: u32) {
    let process = e.mem.u32(this.addr().wrapping_add(PROCESS));
    e.vcall(process, 0x230, &args![requested, this]);
    e.vcall(process, 0x244, &[]);
}

// Typed from 00934f90
/// The object written to `output`, then the form `00516bf0` makes of the talking activator's
/// word at +0x20 when it makes one, else the object (the first stack word is not read).
pub fn talking_activator_form(e: &mut Engine, this: Ptr, _unused_1: u32, output: Ptr) -> u32 {
    let this = this.addr();
    e.mem.set_u32(output.addr(), this);
    let activator = e.mem.u32(this.wrapping_add(TALKING_ACTIVATOR));
    let form = word_at_20(e, activator);
    if e.call(0x0051_6bf0, &args![form]).u32() != 0 {
        e.call(0x0051_6bf0, &args![form]).u32()
    } else {
        this
    }
}

/// The new conversation of two speakers (`0083b850` on 0xc fresh bytes), none with the player.
fn new_conversation(e: &mut Engine, speaker: u32, target: u32, word: u32) -> u32 {
    if target == e.mem.u32(PLAYER) {
        return 0;
    }
    match operator_new(e, 0xc) {
        0 => 0,
        storage => e
            .call(0x0083_b850, &args![storage, speaker, target, word])
            .u32(),
    }
}

/// Each process's slots 0x644 with 1 and 0x634 with the other one.
fn pair_processes(e: &mut Engine, this: u32, target: u32) {
    for (actor, other) in [(this, target), (target, this)] {
        let process = process_of(e, actor);
        e.vcall(process, 0x644, &args![1u32]);
        let process = process_of(e, actor);
        e.vcall(process, 0x634, &args![other]);
    }
}

// Typed from 00934fd0
/// The start of a conversation package between the object and `target`, both of process level 0
/// and the target of movement mode 0, 4 or 9: the speaker (an actor's slot 0x300 with the target
/// and the package state), a conversation (not with the player, which needs `0083b9a0`), the
/// current dialogue stopped, the processes paired, a new conversation package of type 0x1c with
/// `package_word` at +0x8c (the saved package's flags copied, its location and target the target,
/// its duration 200 or 90 by the object's movement mode) started (slot 0x2f4) and, with
/// `notify_mover`, the process's slot 0x288 with 1.
#[allow(clippy::too_many_arguments)]
pub fn start_conversation(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    notify_mover: u8,
    package_word: u32,
    _unused_8: u32,
    _unused_9: u32,
) -> bool {
    let (this, target) = (this.addr(), target.addr());
    if process_type(e, this) != 0 || process_type(e, target) != 0 {
        return false;
    }
    let process = process_of(e, this);
    let acquired = e.vcall(process, 0x22c, &[]).u32();
    if target == 0 {
        return false;
    }
    if e.vcall(target, 0x214, &[]).u32() != 0
        && e.vcall(target, 0x214, &[]).u32() != 4
        && e.vcall(target, 0x214, &[]).u32() != 9
    {
        return false;
    }
    e.with_stack(4, |e, package_state| {
        let package_state = package_state.addr();
        e.mem.set_u32(package_state, 0);
        let speaker = if is_actor(e, this) {
            e.vcall(this, 0x300, &args![target, package_state]).u32()
        } else {
            this
        };
        let conversation = new_conversation(e, speaker, target, package_word);
        typed_call!(
            FAMILY,
            0x0093_4250,
            stop_current_dialogue(e, Ptr::new(this))
        );
        let process = e.mem.u32(this.wrapping_add(PROCESS));
        e.vcall(process, 0x214, &[]);
        if target != e.mem.u32(PLAYER) && !e.call(0x0083_b9a0, &args![conversation]).bool() {
            return false;
        }
        let process = process_of(e, this);
        e.vcall(process, 0x710, &args![this]);
        pair_processes(e, this, target);
        let storage = operator_new(e, 0xd0);
        let package = if storage == 0 {
            0
        } else {
            let state = e.mem.u32(package_state);
            e.call(
                0x009e_dd80,
                &args![storage, conversation, this, target, state, 1u32, 1u32],
            )
            .u32()
        };
        e.mem.set_u32(package.wrapping_add(0x8c), package_word);
        if acquired != 0 {
            copy_flags(e, package, acquired);
        }
        set_pack_type(e, package);
        e.call(0x0082_6b40, &args![package, 1u32]);
        e.call(0x0082_6b90, &args![package, 1u32]);
        let location = match operator_new(e, 0xc) {
            0 => 0,
            storage => e.call(0x0067_f030, &args![storage]).u32(),
        };
        e.call(0x0067_f3c0, &args![location, target]);
        set_location(e, package, location);
        if location != 0 {
            e.call(0x0067_0b30, &args![location, 1u32]);
        }
        let package_target = match operator_new(e, 0x10) {
            0 => 0,
            storage => typed_call!(
                forms::FAMILY,
                0x0067_ff70,
                forms::package_target::construct(e, storage)
            ),
        };
        set_target(e, package, package_target);
        if package_target != 0 {
            e.call(0x007b_3fa0, &args![package_target, 1u32]);
        }
        e.call(0x0098_4f60, &args![package, 10u32]);
        let first = target_of(e, package);
        typed_call!(
            forms::FAMILY,
            0x0068_00b0,
            forms::package_target::set_targ_type(e, first, 0u32)
        );
        let second = target_of(e, package);
        typed_call!(
            forms::FAMILY,
            0x0068_0110,
            forms::package_target::set_targ_reference(e, second, target)
        );
        let duration = if e.vcall(this, 0x214, &[]).u32() == 4 {
            200u32
        } else {
            90
        };
        let third = target_of(e, package);
        typed_call!(
            cell_refs::FAMILY,
            0x0040_3550,
            cell_refs::extra_list::set_next(e, third, duration)
        );
        let process = process_of(e, this);
        e.vcall(process, 0x28, &[]);
        e.vcall(this, 0x2f4, &args![package, 0u32, 1u32]);
        if notify_mover != 0 {
            let process = process_of(e, this);
            e.vcall(process, 0x288, &args![this, 1u32]);
        }
        true
    })
}

fn process_type(e: &mut Engine, object: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x0093_1850,
        mobile_object::current_process_type(e, Ptr::new(object))
    )
}

fn copy_flags(e: &mut Engine, package: u32, source: u32) {
    typed_call!(
        forms::FAMILY,
        0x0067_a1b0,
        forms::package_flags::copy_flags_from(e, package, source)
    );
}

fn set_pack_type(e: &mut Engine, package: u32) {
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, DIALOGUE_PACKAGE)
    );
}

fn set_location(e: &mut Engine, package: u32, location: u32) {
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
}

fn set_target(e: &mut Engine, package: u32, target: u32) {
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, target)
    );
}

// Typed from 00935480
/// The start of a conversation package made from `source` with the process's target (slot
/// 0x128): a conversation (not with the player, which needs `0083b9a0`), the current dialogue
/// stopped, the processes paired unless the source has flag 0x100000, a new conversation
/// package of type 0x1c with the source's flags, its two flags, locations and target, started
/// (slot 0x2f4), the say-to target set (`0057bd60`) and the process's slot 0x12c; then for the
/// player or the object itself the process's slot 0x288 with 3 (unless the target's slot 0x22c
/// holds), else the target started on the object's current package as well.
pub fn start_package_dialogue(e: &mut Engine, this: Ptr, source: Ptr) -> bool {
    let (this, source) = (this.addr(), source.addr());
    let process = process_of(e, this);
    e.vcall(process, 0x22c, &[]);
    let process = e.mem.u32(this.wrapping_add(PROCESS));
    let target = e.vcall(process, 0x128, &[]).u32();
    let conversation = new_conversation(e, this, target, 0);
    typed_call!(
        FAMILY,
        0x0093_4250,
        stop_current_dialogue(e, Ptr::new(this))
    );
    let process = e.mem.u32(this.wrapping_add(PROCESS));
    e.vcall(process, 0x214, &[]);
    if target != e.mem.u32(PLAYER) && !e.call(0x0083_b9a0, &args![conversation]).bool() {
        return false;
    }
    if !typed_call!(
        forms::FAMILY,
        0x0067_a690,
        forms::package_flags::pack_flag_100000(e, source)
    ) {
        pair_processes(e, this, target);
    }
    let storage = operator_new(e, 0xd0);
    let package = if storage == 0 {
        0
    } else {
        let flag = typed_call!(
            FAMILY,
            0x005f_36f0,
            movement::word_at_34(e, Ptr::new(source))
        ) == 0;
        e.call(
            0x009e_dd80,
            &args![
                storage,
                conversation,
                this,
                target,
                0u32,
                0u32,
                u32::from(flag)
            ],
        )
        .u32()
    };
    if source != 0 {
        copy_flags(e, package, source);
    }
    set_pack_type(e, package);
    let first_flag = u8::from(typed_call!(
        FAMILY,
        0x008b_1ff0,
        actor_dialogue::package_flag_2(e, Ptr::new(source))
    ));
    e.call(0x0082_6b40, &args![package, u32::from(first_flag)]);
    let second_flag = typed_call!(
        forms::FAMILY,
        0x0067_efd0,
        forms::package_list::is_missable(e, source)
    );
    e.call(0x0082_6b90, &args![package, u32::from(second_flag)]);
    let location = typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, source)
    );
    set_location(e, package, location);
    let second_location = typed_call!(
        forms::FAMILY,
        0x0067_2dd0,
        forms::package::second_location(e, source)
    );
    typed_call!(
        forms::FAMILY,
        0x0067_1e10,
        forms::package::set_second_location(e, package, second_location)
    );
    let source_target = target_of(e, source);
    set_target(e, package, source_target);
    e.call(0x0098_4f60, &args![package, 10u32]);
    let process = process_of(e, this);
    e.vcall(process, 0x28, &[]);
    e.vcall(this, 0x2f4, &args![package, 0u32, 1u32]);
    e.call(0x0057_bd60, &args![this, target]);
    let process = e.mem.u32(this.wrapping_add(PROCESS));
    e.vcall(process, 0x12c, &args![target]);
    for _ in 0..2 {
        let process = e.mem.u32(this.wrapping_add(PROCESS));
        release(e, process);
    }
    if target == e.mem.u32(PLAYER) || target == this {
        if !e.vcall(target, 0x22c, &args![0u32]).bool() {
            let process = process_of(e, this);
            e.vcall(process, 0x288, &args![this, 3u32]);
        }
    } else {
        let process = process_of(e, target);
        e.vcall(process, 0x710, &args![target]);
        let package = current_package(e, this);
        e.vcall(target, 0x2f4, &args![package, 0u32, 1u32]);
        let process = process_of(e, target);
        e.vcall(process, 0x12c, &args![target]);
        e.call(0x0057_bd60, &args![target, this]);
    }
    true
}

// ---- The radius test and the process's target ----------------------------------------------

// Typed from 00935820
/// Whether `target` is within `radius` (plus the margin, with `add_margin`) of the object's
/// position (slot 0x1f4): the difference's height is left out when the target is above the
/// position less the band and below it plus the band's height and the band (`004b5470`'s answer
/// not above 0). The last stack word is not read.
pub fn within_radius(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    radius: f32,
    add_margin: u8,
    _unused_4: u32,
) -> bool {
    let position = e.vcall(this.addr(), 0x1f4, &[]).u32();
    e.with_stack(12, |e, origin| {
        let origin = origin.addr();
        for i in 0..3 {
            let word = e.mem.u32(position.wrapping_add(4 * i));
            e.mem.set_u32(origin.wrapping_add(4 * i), word);
        }
        e.with_stack(12, |e, difference| {
            let difference = difference.addr();
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(e, Ptr::new(origin), Ptr::new(difference), target.cast())
            );
            let height = x87_quiet_bits(e.mem.u32(BAND_HEIGHT));
            let elevation = x87_load32(e.mem.u32(origin.wrapping_add(8)));
            let band = double_at(e, BAND);
            let below = stored(x87_sub(elevation, band));
            let above = stored(x87_add(x87_add(elevation, x87_m32(height)), band));
            let target_z = x87_load32(e.mem.u32(target.addr().wrapping_add(8)));
            if x87_load32(below) < target_z && x87_load32(above) > target_z {
                e.mem.set_f32(difference.wrapping_add(8), 0.0);
            }
            let radius = if add_margin != 0 {
                let margin = x87_quiet_bits(e.mem.u32(RADIUS_MARGIN));
                stored(x87_add(x87_load32(radius.to_bits()), x87_m32(margin)))
            } else {
                x87_quiet_bits(radius.to_bits())
            };
            typed_call!(
                scene::FAMILY,
                0x004b_5470,
                scene::maths::length_against(e, Ptr::new(difference), f32::from_bits(radius))
            ) <= 0
        })
    })
}

// Typed from 009358f0
/// The process's slot 0x128 (its target).
pub fn process_target(e: &mut Engine, this: Ptr) -> u32 {
    let process = e.mem.u32(this.addr().wrapping_add(PROCESS));
    e.vcall(process, 0x128, &[]).u32()
}

// ---- The topic infos said once a day -------------------------------------------------------

// Typed from 00935920
/// A said-once record of `info` with the game's date (the day shifted by 9, the signed month and
/// the year shifted by 13) and hour added to the holder's extra data list (`0042ef20`), and the
/// holder's slot 0x48 with flag 0x80000000.
pub fn add_said_once(e: &mut Engine, this: Ptr, info: u32) {
    let this = this.addr();
    let date = e.mem.u32(GAME_DAY).wrapping_shl(9)
        | i32::from(e.mem.i8(GAME_MONTH)) as u32
        | e.mem.u32(GAME_YEAR).wrapping_shl(13);
    let storage = operator_new(e, 0xc);
    let record = if storage == 0 {
        0
    } else {
        let hour = f32::from_bits(quiet_at(e, GAME_HOUR));
        typed_call!(
            FAMILY,
            0x0093_5a10,
            said_once_new(e, Ptr::new(storage), info, date, hour)
        )
    };
    let holder = said_once_holder(e, this);
    let extras = extras_of(e, holder);
    typed_call!(
        extra_data::FAMILY,
        0x0042_ef20,
        extra_data::more_setters::add_said_once(e, extras, record)
    );
    e.vcall(holder, 0x48, &args![0x8000_0000u32]);
}

// Typed from 00935a10
/// A said-once record made: the info, the date and the hour (stored through the x87). Answers
/// the record.
pub fn said_once_new(e: &mut Engine, this: Ptr, info: u32, date: u32, hour: f32) -> u32 {
    let this = this.addr();
    e.mem.set_u32(this, info);
    e.mem.set_u32(this.wrapping_add(4), date);
    e.mem
        .set_u32(this.wrapping_add(8), x87_quiet_bits(hour.to_bits()));
    this
}

// Typed from 00935a40
/// Whether the holder's said-once list holds a record of `info`.
pub fn said_once_holds(e: &mut Engine, this: Ptr, info: u32) -> bool {
    let record = said_once_record(e, this.addr());
    if record == 0 {
        return false;
    }
    let mut node = e.mem.u32(record.wrapping_add(0xc));
    while node != 0 {
        let item = item_of(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = item_of(e, node);
        let payload = e.mem.u32(item);
        if e.mem.u32(payload) == info {
            return true;
        }
        node = next_of(e, node);
    }
    false
}

// Typed from 00935ae0
/// The holder's said-once records whose time has passed removed (`00905330`) and freed: a
/// record's hour plus the setting's hours, past 23 a day later, against the game's hour and date.
pub fn expire_said_once(e: &mut Engine, this: Ptr) {
    let record = said_once_record(e, this.addr());
    if record == 0 {
        return;
    }
    let mut node = e.mem.u32(record.wrapping_add(0xc));
    while node != 0 {
        let item = item_of(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = item_of(e, node);
        let payload = e.mem.u32(item);
        let hours = setting_float(e, SAID_ONCE_HOURS);
        let hour = stored(x87_add(
            x87_load32(e.mem.u32(payload.wrapping_add(8))),
            x87_m32(e.mem.u32(hours)),
        ));
        let date = e.mem.u32(payload.wrapping_add(4));
        let record_day = (date & 0x1ff) as i32;
        let record_month = ((date & 0x1e00) >> 9) as i32;
        let record_year = ((date & 0x07ff_e000) >> 13) as i32;
        let day = e.mem.u32(GAME_DAY) as i32;
        let month = i32::from(e.mem.i8(GAME_MONTH));
        let year = e.mem.u32(GAME_YEAR) as i32;
        let now = x87_load32(quiet_at(e, GAME_HOUR));
        let older = month > record_day || day > record_month || year > record_year;
        let day_hours = double_at(e, DAY_HOURS);
        let past_day = x87_load32(hour) > day_hours;
        let expired = if past_day {
            let reduced = stored(x87_sub(x87_load32(hour), day_hours));
            x87_load32(reduced) <= now && older
        } else if older {
            x87_load32(hour) >= now
        } else {
            x87_load32(hour) <= now
        };
        if expired {
            let payload = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), payload);
                e.call(0x0090_5330, &args![node, slot]);
                e.mem.u32(slot.addr())
            });
            typed_call!(
                draw_f::FAMILY,
                0x0040_1030,
                draw_f::memory::operator_delete(e, Ptr::new(payload))
            );
            node = e.mem.u32(record.wrapping_add(0xc));
        } else {
            node = next_of(e, node);
        }
    }
}

// ---- The sound callbacks -------------------------------------------------------------------

// Typed from 00935cc0
/// A voice's sound file done (its callback word the actor's form id): the sound-file-done byte
/// set, the speaking-done byte too when talking to the player, and a conversation package's float
/// at +0x90 set to its done value.
pub fn sound_done_callback(e: &mut Engine, value: u32) {
    let actor = callback_actor(e, value);
    if actor == 0 {
        return;
    }
    set_byte(e, actor, SOUND_FILE_DONE, 1);
    if is_set(e, actor, TALKING_TO_PLAYER) {
        set_byte(e, actor, SPEAKING_DONE, 1);
    }
    let package = current_package(e, actor);
    if package != 0 && package_type(e, package) == DIALOGUE_PACKAGE {
        let value = if is_set(e, actor, SOUND_FILE_DONE) {
            DONE_SUCCESS
        } else {
            NOT_DONE_SUCCESS
        };
        let value = quiet_at(e, value);
        e.mem.set_u32(package.wrapping_add(0x90), value);
    }
}

// Typed from 00935d90
/// A voice done (its callback word the actor's form id): the speaking actor's talking byte
/// cleared and its speaking-done byte set; for an actor, its base reference's talk sequence ended
/// on its controller and the process's slots 0x744 and 0x74c with 0; the lip setting's float
/// restored (unless `suppress_setting`). The speaking actor is cleared either way.
pub fn voice_done_callback(e: &mut Engine, value: u32, suppress_setting: u8) {
    let actor = callback_actor(e, value);
    if actor != 0 {
        let speaking = e.mem.u32(SPEAKING_ACTOR);
        if speaking != 0 {
            set_byte(e, speaking, TALKING_TO_PLAYER, 0);
            let speaking = e.mem.u32(SPEAKING_ACTOR);
            set_byte(e, speaking, SPEAKING_DONE, 1);
            if is_actor(e, actor) {
                let reference = e.call(0x005e_3fa0, &args![actor]).u32();
                let object = e.vcall(reference, 0x1d0, &[]).u32();
                let controller = controller_of(e, object);
                if controller != 0 {
                    end_talk_sequence(e, controller);
                }
                let process = process_of(e, actor);
                e.vcall(process, 0x744, &args![0u32]);
                let process = process_of(e, actor);
                e.vcall(process, 0x74c, &args![0u32]);
            }
        }
        if suppress_setting == 0 {
            let setting = setting_float(e, LIP_SETTING);
            let value = quiet_at(e, setting);
            e.mem.set_u32(LIP_VALUE, value);
        }
    }
    e.mem.set_u32(SPEAKING_ACTOR, 0);
}

/// The 3D's controller of the talk class (`00a5c570`).
fn controller_of(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, Ptr::new(object), Ptr::new(CONTROLLER_RTTI))
    )
    .addr()
}

/// The talk sequence's state on the controller (`0047a520`), or 0.
fn talk_sequence_of(e: &mut Engine, controller: u32) -> u32 {
    let sequence = typed_call!(FAMILY, 0x0093_5ef0, talk_sequence(e));
    e.call(0x0047_a520, &args![controller, sequence]).u32()
}

/// The talk sequence ended on the controller: `0049bf10` with 0.0, then the manager's finish
/// (`0047b220`) with 0.0.
fn end_talk_sequence(e: &mut Engine, controller: u32) {
    let acquired = talk_sequence_of(e, controller);
    if acquired != 0 {
        e.call(0x0049_bf10, &args![0.0f32, controller, acquired]);
        typed_call!(
            game_update::FAMILY,
            0x0047_b220,
            game_update::cell_frame::manager_finish_sequence(e, controller, acquired, 0.0f32)
        );
    }
}

// Typed from 00935ef0
/// The talk sequence (the global word at `011c6268`).
pub fn talk_sequence(e: &mut Engine) -> u32 {
    e.mem.u32(TALK_SEQUENCE)
}

// Typed from 00935f00
/// A say's sound cancelled (its callback word the actor's form id; the second word is not read):
/// `004bc4a0` with mode 3 for an actor.
pub fn say_cancel_callback(e: &mut Engine, value: u32, _unused: u32) {
    let actor = callback_actor(e, value);
    if actor != 0 {
        e.call(0x004b_c4a0, &args![actor, 3u32]);
    }
}

/// The face's dialogue action (`00935f60`'s, for a face and an actor): without the face's
/// animation `005b7470` the face's slot 0xb4; without a node the actor value owner's slot 8 with
/// 4 to the face's slot 0x11c; else the node's emotion (`00653cf0`) and the process's value over
/// the divisor to its slot 0x114.
fn face_action(e: &mut Engine, this: u32, face: u32, node: u32, amount: i32) {
    if face == 0 || !e.vcall(this, 0x100, &[]).bool() {
        return;
    }
    if !e.call(0x005b_7470, &[]).bool() {
        e.vcall(face, 0xb4, &args![0.0f32, 1u32, 0u32, 0u32, 0u32, 0u32]);
    } else if node == 0 {
        let control = e.vcall(this.wrapping_add(0xa4), 0x08, &args![4u32]).u32();
        e.vcall(face, 0x11c, &args![control, 1u32]);
    } else {
        let emotion = e.call(0x0065_3cf0, &args![node]).u32();
        let share = stored(x87_div(f64::from(amount), double_at(e, FACE_DIVISOR)));
        e.vcall(face, 0x114, &args![emotion, share]);
    }
}

/// Where a subtitle's text comes from.
enum Subtitle {
    /// A text already made.
    Given(u32),
    /// A response's text.
    Response(u32),
    /// A dialogue item's current response's response's text.
    Item(u32),
}

/// A subtitle shown (`00705210`) with the process's sound handle (slot 0x48c) and the object's
/// position, for the player.
fn show_subtitle(e: &mut Engine, this: u32, text: Subtitle) {
    let process = process_of(e, this);
    let player = e.mem.u32(PLAYER);
    let position = e.vcall(this, 0x1f4, &[]).u32();
    let at = [
        e.mem.u32(position),
        e.mem.u32(position.wrapping_add(4)),
        e.mem.u32(position.wrapping_add(8)),
    ];
    e.with_stack(12, |e, handle| {
        let handle = handle.addr();
        e.vcall(process, 0x48c, &args![handle, 0u32]);
        let text = match text {
            Subtitle::Given(text) => text,
            Subtitle::Response(response) => response_text(e, response),
            Subtitle::Item(item) => item_text(e, item),
        };
        e.call(
            0x0070_5210,
            &args![
                text,
                e.mem.u32(handle),
                e.mem.u32(handle.wrapping_add(4)),
                e.mem.u32(handle.wrapping_add(8)),
                at[0],
                at[1],
                at[2],
                player,
                0u32
            ],
        );
    });
}

/// A response's text (its holder's string).
fn response_text(e: &mut Engine, response: u32) -> u32 {
    let holder = item_of(e, response);
    word_at_0(e, holder)
}

/// A dialogue item's current response's (`0083c820`) current response's text.
fn item_text(e: &mut Engine, item: u32) -> u32 {
    let first = e.call(0x0083_c820, &args![item]).u32();
    let second = e.call(0x0083_c820, &args![first]).u32();
    response_text(e, second)
}

// Typed from 00935f60
/// The say-to callback's finish, by the callback's mode (+0x84): 0 with a say-to topic info
/// finishes the topic (when the actor's current response is the topic's last one: the script's
/// flag, the say-to extra, the action flag, the process's slot 0x88, the greeting) and both
/// file-done bytes, starting the fail timer on a failure; 1 sets a conversation package's float
/// at +0x90 by the result and finishes its dialogue item. Mode 3 plays the face's action (in the
/// face's distance) and shows the subtitle: of the process's dialogue item (slot 0x248), with the
/// speaker's name when `00703150` asks, or, without one, of the conversation's item for the
/// player. The mode is cleared.
pub fn sound_callback_finish(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mode = e.mem.i8(this.wrapping_add(CALLBACK_MODE));
    if mode == 0 && say_topic(e, this) != 0 {
        finish_topic(e, this);
    } else if e.mem.i8(this.wrapping_add(CALLBACK_MODE)) == 1 {
        let package = current_package(e, this);
        if package != 0 && package_type(e, package) == DIALOGUE_PACKAGE {
            let target = e.mem.u32(package.wrapping_add(0x94));
            if target != 0 {
                set_byte(e, target, VOICE_FILE_DONE, 1);
            }
            let value = match (
                is_set(e, this, CALLBACK_SUCCESS),
                is_set(e, this, SOUND_FILE_DONE),
            ) {
                (true, true) => DONE_SUCCESS,
                (true, false) => NOT_DONE_SUCCESS,
                (false, true) => DONE_FAILED,
                (false, false) => NOT_DONE_FAILED,
            };
            let value = quiet_at(e, value);
            e.mem.set_u32(package.wrapping_add(0x90), value);
            if e.call(0x008c_dd90, &args![package]).u32() != 0 {
                let item = e.call(0x008c_dd90, &args![package]).u32();
                e.call(0x0083_c850, &args![item, 1u32]);
            }
        }
        set_byte(e, this, VOICE_FILE_DONE, 1);
    }
    if e.mem.i8(this.wrapping_add(CALLBACK_MODE)) == 3 {
        show_dialogue(e, this);
    }
    set_byte(e, this, CALLBACK_MODE, 0xff);
}

fn say_topic(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0093_4430, say_to_topic_info(e, Ptr::new(this)))
}

/// [`sound_callback_finish`]'s mode 0.
fn finish_topic(e: &mut Engine, this: u32) {
    let topic = say_topic(e, this);
    let flags = e.call(0x0057_bd40, &args![this]).u32();
    let current = e.call(0x008d_d860, &args![this]).u32();
    let mut last = true;
    if current != 0 && topic != 0 {
        e.with_stack(4, |e, list| {
            e.call(0x0044_dee0, &args![list]);
            e.call(0x0061_e760, &args![topic, list]);
            if current != typed_call!(FAMILY, 0x0093_69a0, list_count(e, list)) {
                last = false;
            }
            e.call(0x0061_f440, &args![list]);
        });
    }
    if last {
        e.call(0x0057_ad20, &args![this, 0u32]);
        let extras = extras_of(e, this);
        typed_call!(
            extra_data::FAMILY,
            0x0042_edb0,
            extra_data::more_setters::remove_say_to(e, extras)
        );
    }
    if topic != 0 && !e.call(0x0057_9200, &args![topic]).bool() {
        e.call(0x0061_f170, &args![topic, 1u32, this]);
    }
    if last {
        let extras = extras_of(e, this);
        e.call(0x005a_c750, &args![flags, extras, 0x40000u32]);
    }
    if !is_set(e, this, CALLBACK_SUCCESS) {
        e.mem.set_f32(this.wrapping_add(FAIL_TIMER), 1.0);
    }
    if last {
        let process = process_of(e, this);
        e.vcall(process, 0x88, &args![0u32]);
    }
    set_byte(e, this, VOICE_FILE_DONE, 1);
    set_byte(e, this, SOUND_FILE_DONE, 1);
    if last {
        let player = e.mem.u32(PLAYER);
        typed_call!(
            game_update::FAMILY,
            0x0095_3ce0,
            game_update::player_steps::reset_greet(e, player)
        );
    }
}

/// Whether the object may show a subtitle without the setting: an actor (slot 0x100) that
/// `008c1bc0` lets speak.
fn speaks(e: &mut Engine, this: u32) -> bool {
    e.vcall(this, 0x100, &[]).bool()
        && typed_call!(
            FAMILY,
            0x008c_1bc0,
            actor_p7::always_show_subtitles(e, Ptr::new(this))
        )
}

fn subtitles_on(e: &mut Engine) -> bool {
    let setting = setting_byte(e, SUBTITLES);
    e.mem.u8(setting) != 0
}

/// [`sound_callback_finish`]'s mode 3.
fn show_dialogue(e: &mut Engine, this: u32) {
    let mut face = 0;
    let node = e.vcall(this, 0x2d0, &[]).u32();
    let amount = e.vcall(this, 0x2d8, &[]).i32();
    let player = e.mem.u32(PLAYER);
    let distance = e.call(0x0057_23b0, &args![this, player, 0u32, 0u32]).f64();
    let limit = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(FACE_DISTANCE))
    );
    if distance < f64::from(e.mem.i32(limit))
        && (this != player || {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                game_update::FAMILY,
                0x004e_af60,
                game_update::readers::third_person(e, player)
            ) != 0
        })
    {
        face = e.vcall(this, 0x1b8, &args![0u32]).u32();
    }
    let process = process_of(e, this);
    if e.vcall(process, 0x30c, &[]).bool() {
        e.call(0x0057_bd40, &args![this]);
        let process = process_of(e, this);
        let item = e.vcall(process, 0x248, &[]).u32();
        face_action(e, this, face, node, amount);
        if item != 0 {
            let response = e.call(0x0083_c820, &args![item]).u32();
            let mut visible = subtitles_on(e) && response_text(e, response) != 0;
            if !visible {
                visible = speaks(e, this);
            }
            if visible {
                if e.call(0x0070_3150, &[]).bool() {
                    let text = response_text(e, response);
                    let name = e.call(0x0055_d520, &args![this]).u32();
                    e.with_stack(264, |e, buffer| {
                        e.call(0x00ec_623a, &args![buffer, NAMED_SUBTITLE, name, text]);
                        show_subtitle(e, this, Subtitle::Given(buffer.addr()));
                    });
                } else {
                    show_subtitle(e, this, Subtitle::Response(response));
                }
            }
            let process = process_of(e, this);
            e.vcall(process, 0x24c, &args![0u32]);
        }
    } else {
        let current = current_package(e, this);
        let process = process_of(e, this);
        let saved = e.vcall(process, 0x22c, &[]).u32();
        let package = if current != 0 && package_type(e, current) == DIALOGUE_PACKAGE {
            current
        } else if saved != 0 && package_type(e, saved) == DIALOGUE_PACKAGE {
            saved
        } else {
            0
        };
        face_action(e, this, face, node, amount);
        if package != 0 {
            show_conversation_item(e, this, package);
        }
    }
}

/// [`show_dialogue`]'s conversation package: the player's say-to of its two speakers
/// (`00967730`), then, for the player's own conversation or with the dialogue shown, the
/// subtitle of its dialogue item's response.
fn show_conversation_item(e: &mut Engine, this: u32, package: u32) {
    let first = e.call(0x008d_80e0, &args![package]).u32();
    let second = e.call(0x009e_e040, &args![package]).u32();
    let player = e.mem.u32(PLAYER);
    e.call(0x0096_7730, &args![player, second, first, package]);
    let player = e.mem.u32(PLAYER);
    if package != e.mem.u32(player.wrapping_add(0x208)) && e.mem.u8(SHOW_DIALOGUE) == 0 {
        return;
    }
    let item = e.call(0x005e_3fc0, &args![package]).u32();
    if item == 0 || e.call(0x0083_c820, &args![item]).u32() == 0 {
        return;
    }
    let response = e.call(0x0083_c820, &args![item]).u32();
    if e.call(0x0083_c820, &args![response]).u32() != 0
        && item_text(e, item) != 0
        && (subtitles_on(e) || speaks(e, this))
    {
        show_subtitle(e, this, Subtitle::Item(item));
    }
}

// Typed from 009369a0
/// The count of a list's nodes: 0 for an empty head, else [`node_count`] from its first.
pub fn list_count(e: &mut Engine, list: Ptr) -> u32 {
    match e.mem.u32(list.addr()) {
        0 => 0,
        first => typed_call!(FAMILY, 0x0093_69d0, node_count(e, Ptr::new(first))),
    }
}

// Typed from 009369d0
/// The count of the nodes from `first` along their next (+0x28), 0 for none.
pub fn node_count(e: &mut Engine, first: Ptr) -> u32 {
    if first.is_null() {
        return 0;
    }
    let mut count = 1u32;
    let mut node = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, first));
    while node != 0 {
        count = count.wrapping_add(1);
        node = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, node));
    }
    count
}

// Typed from 00936a20
/// `MobileObject::SayToCallBack` (Xbox PDB; its word the actor's form id): for an actor, the
/// do-not-run byte cleared when set, else `004bc4a0` with mode 0 and the success stored.
pub fn say_to_call_back(e: &mut Engine, value: u32, success: u8) {
    let actor = callback_actor(e, value);
    if actor == 0 {
        return;
    }
    if is_set(e, actor, NO_SAY_TO_CALLBACK) {
        set_byte(e, actor, NO_SAY_TO_CALLBACK, 0);
    } else {
        e.call(0x004b_c4a0, &args![actor, 0u32]);
        typed_call!(
            FAMILY,
            0x0093_6aa0,
            set_callback_success(e, Ptr::new(actor), success)
        );
    }
}

// Typed from 00936aa0
/// The sound callback's success byte (+0x85) set.
pub fn set_callback_success(e: &mut Engine, this: Ptr, success: u8) {
    set_byte(e, this.addr(), CALLBACK_SUCCESS, success);
}

// Typed from 00936ac0
/// A dialogue's sound done (its word the actor's form id): for an actor, `004bc4a0` with mode 1
/// and the success stored.
pub fn dialogue_done_callback(e: &mut Engine, value: u32, success: u8) {
    let actor = callback_actor(e, value);
    if actor != 0 {
        e.call(0x004b_c4a0, &args![actor, 1u32]);
        typed_call!(
            FAMILY,
            0x0093_6aa0,
            set_callback_success(e, Ptr::new(actor), success)
        );
    }
}

// ---- The talking activator and the heading -------------------------------------------------

// Typed from 00936b20
/// For an actor whose talking activator has a 3D: the talk sequence on the 3D's controller moved
/// to the response's (process slot 0x748) value after the clock's steps of 33 ms since the
/// process's start (slot 0x750), at least the floor, and ended (with the process's slots 0x744
/// and 0x74c cleared) once past the response's length; then the activator's slot 0x1e0 and its
/// 3D's walk (`00a59c60`) with an update record of the clock in seconds. The stack word `RET 4`
/// takes is not read.
pub fn talking_activator_update(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let this = this.addr();
    if !is_actor(e, this) {
        return;
    }
    let activator = e.mem.u32(this.wrapping_add(TALKING_ACTIVATOR));
    if e.vcall(activator, 0x1d0, &[]).u32() == 0 {
        return;
    }
    let object = e.vcall(activator, 0x1d0, &[]).u32();
    let controller = controller_of(e, object);
    if controller != 0 {
        let acquired = talk_sequence_of(e, controller);
        if acquired != 0 {
            step_talk_sequence(e, this, controller, acquired);
        }
    }
    let current = e.mem.u32(this.wrapping_add(TALKING_ACTIVATOR));
    e.vcall(current, 0x1e0, &[]);
    let ticks = clock(e);
    let seconds = stored(x87_div(f64::from(ticks), double_at(e, MILLISECONDS)));
    e.with_stack(12, |e, update| {
        let update = update.addr();
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, update, f32::from_bits(seconds), 1u8, 0u8)
        );
        let object = e.vcall(activator, 0x1d0, &[]).u32();
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(object), update)
        );
    });
}

/// [`talking_activator_update`]'s step of the talk sequence.
fn step_talk_sequence(e: &mut Engine, this: u32, controller: u32, acquired: u32) {
    let process = process_of(e, this);
    let start = e.vcall(process, 0x750, &[]).u32();
    let mut steps = 0u32;
    if clock(e) > start {
        let process = process_of(e, this);
        let start = e.vcall(process, 0x750, &[]).u32();
        steps = clock(e).wrapping_sub(start) / 0x21;
    }
    let process = process_of(e, this);
    if e.vcall(process, 0x748, &[]).u32() == 0 {
        return;
    }
    let process = process_of(e, this);
    let response = e.vcall(process, 0x748, &[]).u32();
    let value = e.call(0x004d_50e0, &args![response, steps]).f64();
    let mut value = x87_store32(value);
    if x87_load32(value) < double_at(e, ACTIVATOR_FLOOR) {
        value = quiet_at(e, ACTIVATOR_FLOOR_VALUE);
    }
    let value = x87_quiet_bits(value);
    e.call(0x0049_bf10, &args![value, controller, acquired]);
    let process = process_of(e, this);
    let response = e.vcall(process, 0x748, &[]).u32();
    if word_at_0(e, response) < steps {
        e.call(0x0049_bf10, &args![0.0f32, controller, acquired]);
        typed_call!(
            game_update::FAMILY,
            0x0047_b220,
            game_update::cell_frame::manager_finish_sequence(e, controller, acquired, 0.0f32)
        );
        let process = process_of(e, this);
        e.vcall(process, 0x744, &args![0u32]);
        let process = process_of(e, this);
        e.vcall(process, 0x74c, &args![0u32]);
    } else {
        e.call(0x0049_bf10, &args![value, controller, acquired]);
    }
}

// Typed from 00936da0
/// `MobileObject::GetActualHeading` (Xbox PDB): the heading (slot 0x2bc with 0), for a character
/// with the turret behaviour and a 3D less the first matching animation entry's angle (+0x58),
/// normalised (`004b1480`): the 3D's slot 0x9c with `0087e9a0`'s name, cast, its list's items'
/// texts each cast to the entry's class until one matches.
pub fn actual_heading(e: &mut Engine, this: Ptr) -> f32 {
    let this = this.addr();
    let mut heading = x87_store32(e.vcall(this, 0x2bc, &args![0u32]).f64());
    if e.vcall(this, 0x100, &[]).bool()
        && typed_call!(
            FAMILY,
            0x0087_eeb0,
            movement::turret_behavior(e, Ptr::new(this))
        ) != 0
    {
        heading = adjusted_heading(e, this, heading);
    }
    f32::from_bits(x87_quiet_bits(heading))
}

/// [`actual_heading`]'s adjustment by the animation entry, as bits.
fn adjusted_heading(e: &mut Engine, this: u32, heading: u32) -> u32 {
    let node = e.vcall(this, 0x1d0, &[]).u32();
    if node == 0 {
        return heading;
    }
    let lookup = typed_call!(FAMILY, 0x0087_e9a0, actor_core::bip01_yaw_name(e));
    let animation = e.vcall(node, 0x9c, &args![lookup]).u32();
    if animation == 0 {
        return heading;
    }
    let name = typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, Ptr::new(animation))
    );
    let root = cast_if(e, HEADING_ROOT, name);
    if root == 0 {
        return heading;
    }
    let list = typed_call!(
        distant_terrain::FAMILY,
        0x006f_a820,
        distant_terrain::runs::held_at_10(e, Ptr::new(root))
    );
    let mut item = typed_call!(
        scene::FAMILY,
        0x007d_6bb0,
        scene::frame::member_at_14(e, Ptr::new(list))
    )
    .addr();
    while item != 0 {
        let holder = item_of(e, item);
        if word_at_0(e, holder) == 0 {
            break;
        }
        let holder = item_of(e, item);
        let text = word_at_0(e, holder);
        let matched = cast_if(e, HEADING_ENTRY, text);
        item = next_of(e, item);
        if matched != 0 {
            let entry = typed_call!(
                dispatch::FAMILY,
                0x0062_0b80,
                dispatch::scene::word_8(e, matched)
            );
            let angle = e.mem.u32(entry.wrapping_add(0x58));
            let adjusted = stored(x87_sub(x87_load32(heading), x87_m32(angle)));
            let normalised = e.call(0x004b_1480, &args![adjusted]).f64();
            return x87_store32(normalised);
        }
    }
    heading
}

fn cast_if(e: &mut Engine, rtti: u32, object: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, rtti, object)
    )
}

// Typed from 00cbc510
/// `bhkCharacterController::GetCurrentState` (Xbox PDB): the state word `index` at +8 (no bounds
/// check).
pub fn controller_current_state(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(8)
            .wrapping_add(index.wrapping_mul(4)),
    )
}
