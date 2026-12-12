//! `Actor::Update` (`00888b50`, the `Actor` source unit's part 2, batch ai-004, its Xbox PDB name):
//! the actor's per-frame update with the frame time, which the process lists' pass makes for every
//! actor to process. It caches the sit/sleep state, and with a 3D object and a loaded parent cell
//! either wakes the process (a frame of at least the limit `010848d0`) or runs the update: the
//! animation speed, the head target and power attack byte of the character controller, the face
//! data and the life state 6 healing, the weapon attack sound, the movement mode, the 3D position,
//! for an actor that is not the player in first person the swim and water section (the depth,
//! breath and drowning, the creature awake sound, the controller's mode and velocity, the splash,
//! the dangerous and radiated water) and the animation block flags, then the timed update and the
//! end of the update.
//!
//! **Native.** The calls keep the exe's order, each where the exe makes it. The AI family's
//! functions and the other families' typed functions are typed calls (the leaves, the extra data's
//! sound handles, the AI queries, the references' getters, the animation groups, the points, the
//! settings and readers, the scene node, the controller's target, `_ftol2`); the two parts of
//! `Actor` that hold an extender's seam (`008a1800`, `008a0960`) are calls by address, as is
//! everything else (the mover's slot 4, `008b39f0`, and the sound handle's position and volume,
//! `00ad8b60` and `00ad89e0`, as a fix can override them). Every slot is called through the slot.
//!
//! **Threads and floats.** The update runs on main (the middle-high level's pass) and on the AI
//! threads, so the family's row says both. Every computed float is the exe's x87 step at the
//! running thread's precision (`engine_core::x87`), stored where the exe stores it: the animation
//! speed's reciprocal, the breath timer less the frame time, the drowning damage, the surfacing
//! test's depth, ratio and product and the sum it is compared with, the creature's float height
//! and its reference, the splash volume, the water's damage and radiation, the hours since the last
//! processing and the product they are compared with, and the process timer. A moved float the exe
//! loads with `FLD` and stores or pushes with `FSTP` has a signalling NaN quieted (the frame time
//! pushed to the timed update, the position's z, the controller's values, the dry height).

use super::{
    actor_ammo, actor_core_values, actor_frame, actor_life_state, actor_magic, actor_p2_frame,
    actor_p2_speed, actor_p3, actor_p6b, actor_p7, actor_packages, actor_steps, actor_update,
    mobile_object, movement, word_as, FAMILY,
};
use crate::{
    ai_queries, animation, crt, dispatch, draw, extra_data, forms, game_update, havok, interface,
    multibound, pathing, process, scene_node, scripts,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player and the globals the update reads: the head targets, the follower bark countdown
/// and its reset, the process lists' object, the TES object, the frame timer and the calendar.
const PLAYER: u32 = 0x011d_ea3c;
const HEAD_TARGET_A: u32 = 0x011e_07d4;
const HEAD_TARGET_B: u32 = 0x011e_07d0;
const FOLLOWER_BARK_COUNTDOWN: u32 = 0x011e_07e8;
const FOLLOWER_BARK_RESET: u32 = 0x0101_3dc0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const TES: u32 = 0x011d_ea10;
const FRAME_TIMER: u32 = 0x011f_6394;
const CALENDAR: u32 = 0x011d_e7b8;
/// The profiling scope object the update's empty calls name, and the animation group key.
const SCOPE: u32 = 0x011d_f69d;
const ANIMATION_GROUP_KEY: u32 = 0x0119_9760;
/// The eye direction the head target is scaled from.
const EYE_DIRECTION: u32 = 0x011a_9484;
/// The settings: the animation speed, the water damage while wading and otherwise, the splash
/// rate and count.
const ANIMATION_SPEED_SETTING: u32 = 0x011d_0fa8;
const WATER_DAMAGE_WADING: u32 = 0x011d_0460;
const WATER_DAMAGE_OTHERWISE: u32 = 0x011d_1464;
const SPLASH_RATE: u32 = 0x011d_1458;
const SPLASH_COUNT: u32 = 0x011d_12c0;
/// The sound names (the splash, the drowning).
const SPLASH_SOUND_NAME: u32 = 0x0108_48a0;
const DROWNING_SOUND_NAME: u32 = 0x0108_48b8;
/// The exe's constants: doubles (the frame limit, the water thresholds, the unset water height and
/// process timer, 0.5 and 1, the drowning time factor, the hours of a day, the wake factor, the
/// controller's factor, offset and splash limits and divisor) and floats (the controller values,
/// the dry height, the pushes, the volume cap).
const UPDATE_TIME_LIMIT: u32 = 0x0108_48d0;
const WATER_THRESHOLD_A: u32 = 0x0101_6408;
const WATER_THRESHOLD_B: u32 = 0x0104_ee98;
const WATER_THRESHOLD_C: u32 = 0x0107_3828;
const WATER_HEIGHT_UNSET: u32 = 0x0102_41b0;
const PROCESS_TIMER_UNSET: u32 = 0x0102_31b0;
const ONE: u32 = 0x0101_2070;
const HALF: u32 = 0x0101_1588;
const DROWN_TIME_FACTOR: u32 = 0x0101_6ff0;
const HOURS_PER_DAY: u32 = 0x0103_5838;
const WAKE_TIME_FACTOR: u32 = 0x0108_4898;
const CONTROLLER_FACTOR: u32 = 0x0101_ffa0;
const CONTROLLER_OFFSET: u32 = 0x0102_0998;
const SPLASH_LIMIT_B: u32 = 0x0101_a6b0;
const SPLASH_LIMIT_C: u32 = 0x0108_48b0;
const SPLASH_DIVISOR: u32 = 0x0101_e2c0;
const CONTROLLER_VALUE_PLAYER: u32 = 0x011a_32d8;
const CONTROLLER_VALUE_OTHER: u32 = 0x0104_f4b0;
const CONTROLLER_VALUE_CREATURE: u32 = 0x0101_e2bc;
const NO_WATER_HEIGHT: u32 = 0x0101_5f5c;
const PUSH_DOWN: u32 = 0x0101_712c;
const PUSH_UP: u32 = 0x0102_caf8;
const VOLUME_CAP: u32 = 0x0101_7718;
/// Actor fields: the process (+0x68), the object whose float +8 holds the water height (+0x64),
/// the actor value owner (+0xa4), the magic target (+0x94), the in-water byte (+0x14c), the mover
/// (+0x190) and the sit/sleep state (+0x1ac).
const PROCESS: u32 = 0x68;
const WATER_HEIGHT_HOLDER: u32 = 0x64;
const VALUE_OWNER: u32 = 0xa4;
const MAGIC_TARGET: u32 = 0x94;
const IN_WATER: u32 = 0x14c;
const MOVER: u32 = 0x190;
const SIT_SLEEP_STATE: u32 = 0x1ac;

/// Callees by address: the parts of `Actor` that hold a seam or can be overridden, and the rest.
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const ACTOR_SET_MOVE_MODE: u32 = 0x008b_39f0;
const ACTOR_BLOCKED_TEST: u32 = 0x0043_7bd0;
const ACTOR_RESTORE_FULL_HEALTH: u32 = 0x008a_0960;
const ACTOR_SET_LIFE_STATE: u32 = 0x008a_1800;
const TRIGGER_FOLLOWER_BARK: u32 = 0x008d_5cb0;
const PLAYER_TEST_0X524D10: u32 = 0x0052_4d10;
const PLAYER_UPDATE_0X952290: u32 = 0x0095_2290;
const CONTROLLER_SET_0X520: u32 = 0x0088_b0a0;
const CONTROLLER_FLAG_0X88B0C0: u32 = 0x0088_b0c0;
const CONTROLLER_STATE: u32 = 0x005c_0880;
const CHARACTER_PROXY_POSITION: u32 = 0x0062_1a40;
const SET_VELOCITY_MODIFIER: u32 = 0x00c6_d4d0;
const GET_RELEVANT_WATER_HEIGHT: u32 = 0x0057_b0a0;
const TES_WATER_HEIGHT_AT: u32 = 0x0045_cbc0;
const CELL_GET_WATER_TYPE: u32 = 0x0054_7770;
const WATER_FORM_GET_DANGEROUS: u32 = 0x0058_0060;
const WATER_TYPE_COUNT: u32 = 0x0077_8950;
const SWIM_BREATH_TIME: u32 = 0x0064_8a10;
const DAMAGE_RATE: u32 = 0x0064_8a50;
const ANIMATION_LOOKUP: u32 = 0x0049_1040;
const ANIMATION_STEP: u32 = 0x0048_f7f0;
const ANIMATION_ENTRY_TEST_0X4937E0: u32 = 0x0049_37e0;
const ANIMATION_FIELD_0X70F490: u32 = 0x0070_f490;
const ANIMATION_BLEND_OUT: u32 = 0x0049_94f0;
const ANIMATION_SPECIAL_IDLE_FREE: u32 = 0x0049_8910;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const ANIMATION_FUNCTION_0X4964D0: u32 = 0x0049_64d0;
const ANIMATION_GROUP_LOADED: u32 = 0x0049_4710;
const CLEAR_INTERPOLATORS: u32 = 0x0057_1560;
const GET_BIP_BLEND_VALUE: u32 = 0x00c8_2580;
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const CALENDAR_GET_TIME_SCALE: u32 = 0x0086_7950;
const WEAPON_OBJECT_TEST: u32 = 0x0051_1840;
const WEAPON_SOUND_NAME: u32 = 0x0051_1840;
const WEAPON_TYPE_0X51F5F0: u32 = 0x0051_f5f0;
const WEAPON_TEST_0X524B40: u32 = 0x0052_4b40;
const WEAPON_SOUND_ITEM: u32 = 0x004e_75d0;
const SOUND_FLAGS_OF: u32 = 0x005e_39b0;
const PICK_CREATURE_SOUND: u32 = 0x005f_92d0;
const AUDIO_GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_IS_PLAYING: u32 = 0x00ad_8930;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_SET_0X4F15A0: u32 = 0x004f_15a0;
const SOUND_HANDLE_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_SET_POSITION_PTR: u32 = 0x0068_a7d0;
const SOUND_HANDLE_SET_VOLUME: u32 = 0x00ad_89e0;
const CLAMP_MIN_4DD150: u32 = 0x004d_d150;
const RANDOM_ANGLE: u32 = 0x004a_4240;
const MATRIX_MAKE_ROTATION: u32 = 0x004a_0c90;
const CREATE_SPLASH_EFFECT: u32 = 0x0068_9210;
const OBJECT_SIZE_0X87CE50: u32 = 0x0087_ce50;
const PLAY_SPLASH_EFFECTS: u32 = 0x0062_eb50;

/// Actor slots: the update hook (0x44c), the 3D object (0x1d0), the animation (0x1e4), the
/// position (0x1f4), the follow object (0x20c), the creature test (0x21c), the state test (0x22c),
/// the package test (0x230), the dead-animated test (0x2e8), the damage (0x338), the flag 0x360,
/// the actor value damage (0x3ac) and 0xd4.
const SLOT_UPDATE: u32 = 0x44c;
const SLOT_3D: u32 = 0x1d0;
const SLOT_ANIMATION: u32 = 0x1e4;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_FOLLOW: u32 = 0x20c;
const SLOT_CREATURE: u32 = 0x21c;
const SLOT_IN_STATE: u32 = 0x22c;
const SLOT_PACKAGE_TEST: u32 = 0x230;
const SLOT_DEAD_ANIMATED: u32 = 0x2e8;
const SLOT_DAMAGE: u32 = 0x338;
const SLOT_FLAG_360: u32 = 0x360;
const SLOT_VALUE_DAMAGE: u32 = 0x3ac;
const SLOT_D4: u32 = 0xd4;
/// Face animation data slots.
const FACE_C8: u32 = 0xc8;
const FACE_D4: u32 = 0xd4;
const FACE_D8: u32 = 0xd8;
/// The mover's mode word slot.
const MOVER_MODE: u32 = 0x1c;

/// The locals of the update that its sections share.
struct Frame {
    this: Ptr,
    /// The frame time, as the call gave it.
    delta: f32,
    player: u32,
    /// The actor's 3D object (slot 0x1d0).
    skeleton: u32,
    /// `Actor::GetFaceAnimationData` (`008adcb0`).
    face: u32,
    /// The actor's animation (slot 0x1e4).
    animation: u32,
    /// `00493bb0` (cleared for the player).
    in_combat: bool,
    /// `Actor::GetCurrentWeapon`.
    weapon: u32,
    /// The process read at the start.
    process: u32,
    /// The sound handle on the stack.
    sound: u32,
    /// The character controller.
    controller: u32,
    /// The player in first person (`004eaf60` false).
    player_flag: bool,
    /// The parent cell.
    cell: u32,
}

/// The actor's process (+0x68), read afresh where the exe reads it.
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The process through `008d8520`.
fn actor_process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The frame time (`0084d030` on the frame timer).
fn frame_step(e: &mut Engine) -> f64 {
    typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(FRAME_TIMER))
    )
}

/// A setting's float (`00403e20` gives its address), as its bits.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(at)
}

/// The float of element `index` of `base` (`00560d30` gives its address), as its bits.
fn indexed_float(e: &mut Engine, base: u32, index: u32) -> u32 {
    let at = typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, Ptr::new(base), index)
    );
    e.mem.u32(at.addr())
}

/// The actor's extra data list (`005d43c0`).
fn extra_list(e: &mut Engine, actor: u32) -> u32 {
    e.call(EXTRA_DATA_LIST, &args![actor]).u32()
}

/// The empty call `00483710` (a profiling scope's or a sound handle's end).
fn nothing(e: &mut Engine, object: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, object)
    );
}

/// `BSSoundHandle`'s constructor (`0041a250`) on a stack handle.
fn sound_handle_init(e: &mut Engine, handle: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    );
}

/// `BSSoundHandle`'s assignment (`00418900`).
fn sound_handle_assign(e: &mut Engine, handle: u32, made: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, handle, made)
    );
}

/// The audio manager (`00453a70`).
fn audio(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
}

/// The reference's position vector (`00436aa0`).
fn position_vector(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(actor))
    )
    .addr()
}

/// The animation's sequence word for `section` (`004301b0`).
fn sequence_word(e: &mut Engine, animation: u32, section: i32) -> u16 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, animation, section)
    )
}

/// The animation group's type (`005f2440`).
fn group_type(e: &mut Engine, group: u16) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, group)
    )
}

/// Whether the actor is in the state its slot 0x22c tests (with 0).
fn in_state(e: &mut Engine, actor: u32) -> bool {
    e.vcall(actor, SLOT_IN_STATE, &args![0u32]).bool()
}

/// `004eaf60` on the player.
fn third_person(e: &mut Engine, player: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x004e_af60,
        game_update::readers::third_person(e, player)
    ) != 0
}

/// The character controller (`009306d0`).
fn char_controller(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0093_06d0,
        mobile_object::char_controller(e, Ptr::new(actor))
    )
}

/// The mover's flags (`008846e0`).
fn mover_flags(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0088_46e0,
        actor_frame::mover_flags(e, Ptr::new(actor))
    )
}

/// `MiddleHighProcess::GetForceNextUpdate` (`00566950`) on the actor.
fn force_next_update(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0056_6950,
        movement::force_next_update(e, Ptr::new(actor))
    ) != 0
}

/// `004997b0` on the actor.
fn is_walking(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, actor)
    )
}

/// The attack test (`00894900`).
fn is_attacking(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0089_4900,
        actor_steps::is_attacking(e, Ptr::new(actor))
    )
}

/// The weapon's object (`008bffa0`).
fn weapon_object(e: &mut Engine, weapon: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x008b_ffa0,
        actor_steps::word_228(e, Ptr::new(weapon))
    )
}

/// The mover's mode word (its slot 0x1c).
fn mover_mode(e: &mut Engine, actor: u32) -> u32 {
    let mover = e.mem.u32(actor.wrapping_add(MOVER));
    e.vcall(mover, MOVER_MODE, &[]).u32()
}

/// The water type of the cell (`00547770`).
fn water_type(e: &mut Engine, cell: u32) -> u32 {
    e.call(CELL_GET_WATER_TYPE, &args![cell]).u32()
}

/// A player animation (`00950a60` with the first-person byte).
fn player_animation(e: &mut Engine, player: u32, first_person: u8) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, first_person)
    )
}

// Typed from 00888b50
/// `Actor::Update` (Xbox PDB; `thiscall(actor, delta)`, `RET 4`): the actor's per-frame update with
/// the frame time `delta`. Inside the profiling scope `011df69d` and with the sound handle on the
/// stack: the floats reset (`008bbdb0`), the process's sit/sleep state (slot 0x4bc) cached, the 3D
/// object, face data, animation, combat byte, weapon and parent cell read; with a 3D object and a
/// loaded cell (`00450ff0`), a frame of at least the limit only wakes the process (slot 0x5f8 with
/// 1), anything else runs the update.
pub fn update(e: &mut Engine, this: Ptr, delta: f32) {
    let actor = this.addr();
    nothing(e, SCOPE);
    typed_call!(FAMILY, 0x008b_bdb0, actor_steps::reset_floats_178(e, this));
    let process = actor_process(e, actor);
    if process != 0 {
        let state = e.vcall(process, 0x4bc, &[]).u32();
        e.mem.set_u32(actor.wrapping_add(SIT_SLEEP_STATE), state);
    }
    let skeleton = e.vcall(actor, SLOT_3D, &[]).u32();
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, Ptr::new(actor))
    );
    let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
    let in_combat = typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) != 0;
    let weapon = typed_call!(FAMILY, 0x008a_1710, actor_update::current_weapon(e, this));
    e.with_stack(0x10, |e, sound| {
        let sound = sound.addr();
        sound_handle_init(e, sound);
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, actor)
        );
        let mut f = Frame {
            this,
            delta,
            player: e.mem.u32(PLAYER),
            skeleton,
            face,
            animation,
            in_combat,
            weapon,
            process,
            sound,
            controller: 0,
            player_flag: false,
            cell,
        };
        if skeleton != 0
            && cell != 0
            && typed_call!(
                game_update::FAMILY,
                0x0045_0ff0,
                game_update::cells::cell_is_loaded(e, cell)
            )
        {
            // `FCOMP` with the limit, `TEST AH, 1`, `JNZ`: a lower frame time (or a NaN) updates.
            if x87_load32(delta.to_bits()) >= double_at(e, UPDATE_TIME_LIMIT) {
                if process != 0 {
                    e.vcall(process, 0x5f8, &args![1u32]);
                }
            } else {
                update_main(e, &mut f);
            }
        }
        nothing(e, SCOPE);
        nothing(e, sound);
    });
}

/// The body of the update once the actor has a 3D object and a loaded cell.
fn update_main(e: &mut Engine, f: &mut Frame) {
    let actor = f.this.addr();
    e.vcall(actor, SLOT_UPDATE, &[]);
    update_animation_speed(e, f);
    f.player_flag = actor == f.player && !third_person(e, f.player);
    f.controller = char_controller(e, actor);
    if f.controller != 0 {
        update_controller_target(e, f);
    }
    update_face_and_life(e, f);
    update_weapon_sound(e, f);
    update_movement_mode(e, f);
    update_position(e, f);
    if !f.player_flag {
        update_water_and_sounds(e, f);
    }
    // `FLD`/`FSTP` of the frame time onto the stack.
    let delta = f32::from_bits(x87_quiet_bits(f.delta.to_bits()));
    typed_call!(
        FAMILY,
        0x008b_3230,
        actor_update::timed_update(e, f.this, delta)
    );
    typed_call!(
        FAMILY,
        0x008c_1470,
        actor_p7::update_combat_links(e, Ptr::new(actor))
    );
}

/// `0088b030` on the actor's animation: `1 / [011d0fa8]` for an actor other than the player whose
/// actor value 0x33 (the owner's slot 8) is above 0, else 1.0.
fn update_animation_speed(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    if actor == f.player {
        return;
    }
    let owner = actor.wrapping_add(VALUE_OWNER);
    let value = e.vcall(owner, 8, &args![0x33u32]).i32();
    if value > 0 && e.vcall(actor, SLOT_ANIMATION, &[]).u32() != 0 {
        let setting = setting_bits(e, ANIMATION_SPEED_SETTING);
        // `FLD` of the setting, `FLD1`, `FDIVRP`, stored.
        let scale = x87_store32(x87_div(1.0, x87_load32(setting)));
        let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
        set_animation_speed(e, animation, f32::from_bits(scale));
        return;
    }
    if e.vcall(actor, SLOT_ANIMATION, &[]).u32() != 0 {
        let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
        set_animation_speed(e, animation, 1.0);
    }
}

/// `0088b030`.
fn set_animation_speed(e: &mut Engine, animation: u32, speed: f32) {
    typed_call!(
        game_update::FAMILY,
        0x0088_b030,
        game_update::readers::set_animation_speed(e, animation, speed)
    );
}

/// The character controller part: the point the head of an actor other than the player looks at
/// (the head target objects' position, else the player's eye point) goes to the controller
/// (`00c6d6b0`), and the controller's byte +0x69 (`0088b070`) says whether the upper body's or the
/// whole body's group is a power attack of a type below 0xa8.
fn update_controller_target(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let player = f.player;
    let controller = f.controller;
    if actor != player {
        e.with_stack(0x24, |e, base| {
            let target = base.addr();
            let scaled = target.wrapping_add(0xc);
            let sum = target.wrapping_add(0x18);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base));
            let source = if third_person(e, player) && e.mem.u32(HEAD_TARGET_A) != 0 {
                let object = e.mem.u32(HEAD_TARGET_A);
                Some(world_translate(e, object))
            } else if e.mem.u32(HEAD_TARGET_B) != 0 {
                let object = e.mem.u32(HEAD_TARGET_B);
                Some(world_translate(e, object))
            } else {
                None
            };
            let source = match source {
                Some(address) => address,
                None => {
                    let eye = typed_call!(
                        FAMILY,
                        0x008b_e940,
                        actor_p6b::eye_level(e, word_as(player))
                    );
                    let scaled_vector = typed_call!(
                        pathing::FAMILY,
                        0x004a_3760,
                        pathing::point::scaled(e, Ptr::new(scaled), eye, Ptr::new(EYE_DIRECTION))
                    );
                    let position = position_vector(e, player);
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9e90,
                        pathing::point::add(e, Ptr::new(position), Ptr::new(sum), scaled_vector)
                    )
                    .addr()
                }
            };
            for offset in [0, 4, 8] {
                let word = e.mem.u32(source.wrapping_add(offset));
                e.mem.set_u32(target.wrapping_add(offset), word);
            }
            typed_call!(
                havok::FAMILY,
                0x00c6_d6b0,
                havok::world::controller_distance(
                    e,
                    Ptr::new(controller),
                    Ptr::new(target),
                    f.skeleton
                )
            );
        });
    }
    let mut power_attack = false;
    if f.animation != 0 {
        let group = sequence_word(e, f.animation, 4);
        if is_power_attack(e, group) && (group_type(e, group) as i32) < 0xa8 {
            power_attack = true;
        } else {
            let group = sequence_word(e, f.animation, 2);
            if is_power_attack(e, group) && (group_type(e, group) as i32) < 0xa8 {
                power_attack = true;
            }
        }
    }
    let now = char_controller(e, actor);
    let target = if now != 0 { now.wrapping_add(0x410) } else { 0 };
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), u8::from(power_attack));
        typed_call!(
            FAMILY,
            0x0088_b070,
            actor_steps::set_byte_69(e, Ptr::new(target), flag)
        );
    });
}

/// The object's world translation (`0045bb80`).
fn world_translate(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, object)
    )
}

/// Whether the group is a power attack (`005f2670`).
fn is_power_attack(e: &mut Engine, group: u16) -> bool {
    typed_call!(
        animation::FAMILY,
        0x005f_2670,
        animation::anim_group::category_6(e, group)
    )
}

/// The process and face part: the process's slot 0x704, the face data's slots 0xd4 and 0xd8 for
/// the sit/sleep state 9 or the blocked test (`00437bd0`) and otherwise, and in life state 6 with
/// a process level 3 or 1 the healing (slot 0xe0, unless the force-next-update actor's player is in
/// combat) and, once the process's slot 0xe4 is at most 0, the life state 0 and full health (and
/// the follower bark 0xb for the force-next-update actor).
fn update_face_and_life(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let face = f.face;
    let process = process_of(e, actor);
    if process == 0 {
        return;
    }
    e.vcall(process, 0x704, &args![actor]);
    if e.mem.u32(actor.wrapping_add(SIT_SLEEP_STATE)) == 9
        || e.call(ACTOR_BLOCKED_TEST, &args![actor]).bool()
    {
        if face != 0 && !e.vcall(face, FACE_D4, &[]).bool() {
            e.vcall(face, FACE_D8, &args![1u32, 0u32]);
        }
    } else if face != 0 && !in_state(e, actor) && e.vcall(face, FACE_D4, &[]).bool() {
        e.vcall(face, FACE_D8, &args![0u32, 0u32]);
    }
    let life_state = typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, f.this)
    );
    if life_state != 6 {
        return;
    }
    let level = e.vcall(process, 0x40c, &[]).u32();
    if !(level == 3 || e.vcall(process, 0x40c, &[]).u32() == 1) {
        return;
    }
    // `FCOMP` with 0.0, `TEST AH, 0x41`, `JP`: at most 0 (no NaN) restores.
    if force_next_update(e, actor) {
        let player = e.mem.u32(PLAYER);
        if player == 0
            || typed_call!(
                FAMILY,
                0x0095_3c50,
                actor_steps::player_in_combat(e, Ptr::new(player), 0)
            ) == 0
        {
            e.vcall(process, 0xe0, &[]);
        }
        let health = e.vcall(process, 0xe4, &[]).f64();
        if health <= 0.0 {
            e.call(ACTOR_SET_LIFE_STATE, &args![actor, 0u32]);
            e.call(ACTOR_RESTORE_FULL_HEALTH, &args![actor]);
            e.call(TRIGGER_FOLLOWER_BARK, &args![actor, 0xbu32]);
        }
    } else {
        e.vcall(process, 0xe0, &[]);
        let health = e.vcall(process, 0xe4, &[]).f64();
        if health <= 0.0 {
            e.call(ACTOR_SET_LIFE_STATE, &args![actor, 0u32]);
            e.call(ACTOR_RESTORE_FULL_HEALTH, &args![actor]);
        }
    }
}

/// The weapon attack sound part: an actor not in the slot 0x22c state, with an animation and a
/// weapon whose object passes `00511840` (and is not a last bound weapon 0x2d of another type than
/// 0x50), keeps its extra data's attack sound in step with the attack: out of an attack or in the
/// package test (slot 0x230) or past the first loop, a playing sound is stopped (and a looping
/// attack of the kind 1 blended out); in the first loop of an attack group of the kind 1, the sound
/// is made or played.
fn update_weapon_sound(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let animation = f.animation;
    let weapon = f.weapon;
    let sound = f.sound;
    if in_state(e, actor) || animation == 0 || weapon == 0 {
        return;
    }
    if weapon_object(e, weapon) == 0 {
        return;
    }
    let object = weapon_object(e, weapon);
    if e.call(WEAPON_OBJECT_TEST, &args![object]).u32() == 0 {
        return;
    }
    if typed_call!(
        FAMILY,
        0x008d_85e0,
        actor_steps::word_15c(e, Ptr::new(weapon))
    ) == 0x2d
        && e.call(WEAPON_TYPE_0X51F5F0, &args![weapon]).u32() != 0x50
    {
        return;
    }
    let in_range = is_attacking(e, actor);
    let stop = if !in_range || e.vcall(actor, SLOT_PACKAGE_TEST, &[]).bool() {
        true
    } else if !is_attacking(e, actor) {
        false
    } else {
        e.call(ANIMATION_FIELD_0X70F490, &args![animation, 4u32])
            .i32()
            > 1
    };
    if stop {
        let lists = extra_list(e, actor);
        typed_call!(
            extra_data::FAMILY,
            0x0041_8a00,
            extra_data::access::weapon_attack_sound(e, lists, sound)
        );
        if e.call(SOUND_HANDLE_IS_PLAYING, &args![sound]).bool() {
            e.call(SOUND_HANDLE_STOP, &args![sound]);
            if e.call(WEAPON_TEST_0X524B40, &args![weapon]).bool()
                && e.call(ANIMATION_LOOKUP, &args![animation, 4u32]).u32() != 0
            {
                let entry = e.call(ANIMATION_LOOKUP, &args![animation, 4u32]).u32();
                let step = e.call(ANIMATION_STEP, &args![entry]).u32();
                if e.call(ANIMATION_ENTRY_TEST_0X4937E0, &args![step]).bool() {
                    let entry = e.call(ANIMATION_LOOKUP, &args![animation, 4u32]).u32();
                    if generic_location(e, entry) == 1 {
                        if actor == f.player {
                            let first = player_animation(e, f.player, 1);
                            e.call(ANIMATION_BLEND_OUT, &args![first, 4u32, 0u32]);
                            let second = player_animation(e, f.player, 0);
                            e.call(ANIMATION_BLEND_OUT, &args![second, 4u32, 0u32]);
                        } else {
                            e.call(ANIMATION_BLEND_OUT, &args![animation, 4u32, 0u32]);
                        }
                    }
                }
            }
        }
        set_weapon_attack_sound(e, actor, sound);
        return;
    }
    if !is_attacking(e, actor) {
        return;
    }
    if e.call(ANIMATION_LOOKUP, &args![animation, 4u32]).u32() == 0 {
        return;
    }
    let group = sequence_word(e, animation, 4);
    if !typed_call!(
        animation::FAMILY,
        0x005f_2540,
        animation::anim_group::is_attack(e, group)
    ) {
        return;
    }
    let entry = e.call(ANIMATION_LOOKUP, &args![animation, 4u32]).u32();
    if generic_location(e, entry) != 1 {
        return;
    }
    if e.call(ANIMATION_FIELD_0X70F490, &args![animation, 4u32])
        .i32()
        >= 1
    {
        return;
    }
    let lists = extra_list(e, actor);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8a00,
        extra_data::access::weapon_attack_sound(e, lists, sound)
    );
    if !e.call(SOUND_HANDLE_IS_VALID, &args![sound]).bool() {
        start_weapon_attack_sound(e, f);
    } else if !e.call(SOUND_HANDLE_IS_PLAYING, &args![sound]).bool() {
        e.call(SOUND_HANDLE_PLAY, &args![sound, 0u32]);
    }
    set_weapon_attack_sound(e, actor, sound);
}

/// The animation entry's kind (`008041a0`).
fn generic_location(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0080_41a0,
        actor_frame::generic_location(e, Ptr::new(entry))
    )
}

/// The extra data's weapon attack sound set from the handle (`0041a540`).
fn set_weapon_attack_sound(e: &mut Engine, actor: u32, sound: u32) {
    let lists = extra_list(e, actor);
    typed_call!(
        extra_data::FAMILY,
        0x0041_a540,
        extra_data::access::set_weapon_attack_sound(e, lists, sound)
    );
}

/// Makes the weapon attack sound's handle: the weapon object's sound file with its flags (the
/// player's own in first person, 0x40000 when `00524d10` says no), 0x10000 and 0x40000000, made on
/// a temporary and assigned; then `004f15a0` with 1, the object to follow (slot 0x20c, else the 3D
/// object) and the actor's position.
fn start_weapon_attack_sound(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let weapon = f.weapon;
    let mut follow = e.vcall(actor, SLOT_FOLLOW, &[]).u32();
    if follow == 0 {
        follow = e.vcall(actor, SLOT_3D, &[]).u32();
    }
    // The item is a 0x24-byte local (`004e75d0` copies nine words into it) and the handle a 0xc-byte
    // one after it.
    e.with_stack(0x30, |e, scratch| {
        let item_scratch = scratch.addr();
        let handle_scratch = item_scratch.wrapping_add(0x24);
        let sound_object = weapon_object(e, weapon);
        let item = e
            .call(WEAPON_SOUND_ITEM, &args![sound_object, item_scratch])
            .u32();
        let word = e.mem.u32(item.wrapping_add(4));
        let sound_flags = e.call(SOUND_FLAGS_OF, &args![word]).u32();
        let mut flags: u32 = if actor != f.player { 2 } else { 0x0800_0001 };
        if actor == f.player && !e.call(PLAYER_TEST_0X524D10, &args![f.player]).bool() {
            flags |= 0x4_0000;
        }
        flags |= 0x1_0000;
        let first = weapon_object(e, weapon);
        let third = weapon_object(e, weapon);
        let name = e.call(WEAPON_SOUND_NAME, &args![third]).u32();
        let audio = audio(e);
        let made = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_FILENAME,
                &args![
                    audio,
                    handle_scratch,
                    name,
                    sound_flags | flags | 0x4000_0000,
                    first
                ],
            )
            .u32();
        sound_handle_assign(e, f.sound, made);
        nothing(e, handle_scratch);
    });
    e.call(SOUND_HANDLE_SET_0X4F15A0, &args![f.sound, 1u32]);
    e.call(SOUND_HANDLE_SET_OBJECT_TO_FOLLOW, &args![f.sound, follow]);
    let position = e.vcall(actor, SLOT_POSITION, &[]).u32();
    e.call(SOUND_HANDLE_SET_POSITION_PTR, &args![f.sound, position]);
}

/// The movement mode part for an actor other than the player (the player's combat byte is cleared
/// instead): out of combat, the block is dropped unless the running package (process slot 0x27c)
/// is of type 8 or 0x10, and the mover's mode bit 0x400 follows the weapon and follow conditions
/// (`005ce8f0`, the package's flag 0x20000, the force-next-update actor walking with the player
/// talking to it): set with the follower bark 0xc once its countdown is spent, or cleared.
fn update_movement_mode(e: &mut Engine, f: &mut Frame) {
    let actor = f.this.addr();
    let player = f.player;
    if actor == player {
        f.in_combat = false;
        return;
    }
    let mut package = 0u32;
    if process_of(e, actor) != 0 {
        let process = actor_process(e, actor);
        package = e.vcall(process, 0x27c, &[]).u32();
    }
    if f.in_combat {
        return;
    }
    let typed = package != 0 && (package_type(e, package) == 8 || package_type(e, package) == 0x10);
    if !typed && typed_call!(FAMILY, 0x0089_4d60, actor_steps::is_blocking(e, f.this)) {
        typed_call!(FAMILY, 0x0089_4cc0, actor_steps::set_block(e, f.this, 0));
    }
    let follow = typed_call!(FAMILY, 0x005c_e8f0, actor_steps::byte_125(e, f.this)) != 0
        || (package != 0
            && typed_call!(
                forms::FAMILY,
                0x0067_a4f0,
                forms::package_flags::pack_flag_20000(e, package)
            ))
        || (force_next_update(e, actor)
            && is_walking(e, player)
            && typed_call!(
                FAMILY,
                0x0095_49a0,
                actor_steps::would_talk_to_player(e, Ptr::new(player), f.this)
            ));
    if follow {
        if !is_walking(e, actor) {
            typed_call!(
                FAMILY,
                0x0088_4f80,
                actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
            );
        }
        let mover = e.mem.u32(actor.wrapping_add(MOVER));
        if mover != 0 && e.vcall(mover, MOVER_MODE, &[]).u32() & 0x400 == 0 {
            // `FCOMP` with 0.0, `TEST AH, 0x41`, `JP`: a spent countdown (no NaN) barks.
            let counter = x87_load32(e.mem.u32(FOLLOWER_BARK_COUNTDOWN));
            if counter <= 0.0 {
                e.call(TRIGGER_FOLLOWER_BARK, &args![actor, 0xcu32]);
                let reset = x87_quiet_bits(e.mem.u32(FOLLOWER_BARK_RESET));
                e.mem.set_u32(FOLLOWER_BARK_COUNTDOWN, reset);
            }
        }
        let mode = mover_mode(e, actor);
        e.call(ACTOR_SET_MOVE_MODE, &args![actor, mode | 0x400]);
        return;
    }
    let mover = e.mem.u32(actor.wrapping_add(MOVER));
    let clear = is_walking(e, actor)
        || (force_next_update(e, actor)
            && mover != 0
            && e.vcall(mover, MOVER_MODE, &[]).u32() & 0x400 != 0);
    if clear {
        typed_call!(
            FAMILY,
            0x0088_4f80,
            actor_p2_speed::clear_cached_speeds(e, Ptr::new(actor))
        );
        let word = mover_flags(e, actor);
        e.call(ACTOR_SET_MOVE_MODE, &args![actor, word & !0x400u32]);
    }
}

/// The package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// The position part: the player in first person's 3D object is put at its position
/// (`00440460`) and `00952290` runs; any other actor goes through `Actor::UpdateActor3DPosition`
/// (`0088b150`) and the process's slot 0x428; then the reference's light (`005725f0`), when it has
/// one, is queued on the shadow scene node, and the global flag `011f3e60` is cleared.
fn update_position(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    if f.player_flag {
        let position = position_vector(e, actor);
        typed_call!(
            animation::FAMILY,
            0x0044_0460,
            animation::bone::set_translate(e, Ptr::new(f.skeleton), Ptr::new(position))
        );
        e.call(PLAYER_UPDATE_0X952290, &args![f.player]);
    } else {
        typed_call!(
            FAMILY,
            0x0088_b150,
            actor_p2_frame::update_3d_position(e, Ptr::new(actor))
        );
        let process = process_of(e, actor);
        e.vcall(process, 0x428, &args![actor]);
    }
    let light = typed_call!(
        game_update::FAMILY,
        0x0057_25f0,
        game_update::cell_frame::reference_light(e, actor)
    );
    if light != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
        let word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
        let node = typed_call!(
            multibound::FAMILY,
            0x0045_0b80,
            multibound::getters::shadow_scene_node(e, 0)
        );
        typed_call!(
            scene_node::FAMILY,
            0x00b5_f080,
            scene_node::lists::queue_update_of(e, Ptr::new(node), word)
        );
    }
    typed_call!(FAMILY, 0x0088_b020, actor_steps::set_global_flag(e, 0));
}

/// The rest for an actor other than the player in first person: the swim and water section (with
/// a character controller, no menu open and out of the slot 0x22c state) and the animation block.
fn update_water_and_sounds(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    if f.controller != 0
        && !typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        )
        && !in_state(e, actor)
    {
        swim_and_water(e, f);
    }
    animation_block_flags(e, f);
}

/// The swim and water section: the depth under the water at the actor's height (`00885560`) against
/// the three thresholds, the breath time from the endurance (`_ftol2`, `00648a10`), the in-water
/// byte, the breath (process slot 0x2fc) or the drowning step, the creature awake sound, the
/// controller's mode and the water's effects.
fn swim_and_water(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let position = position_vector(e, actor);
    // `FLD`/`FSTP` of the position's z onto the stack.
    let z = f32::from_bits(x87_quiet_bits(e.mem.u32(position.wrapping_add(8))));
    let depth = typed_call!(
        FAMILY,
        0x0088_5560,
        actor_steps::water_depth(e, f.this, z, Ptr::new(f.cell))
    );
    // Stored as a float, then loaded for each compare.
    let depth = x87_load32(depth.to_bits());
    // `FCOMP`, `TEST AH, 1`, `JNZ`: at least the threshold (no NaN).
    let in_water = depth >= double_at(e, WATER_THRESHOLD_A);
    let wading = depth >= double_at(e, WATER_THRESHOLD_B);
    let deep = depth >= double_at(e, WATER_THRESHOLD_C);
    let endurance = f64::from(typed_call!(
        FAMILY,
        0x008b_e7a0,
        actor_p6b::endurance(e, Ptr::new(actor))
    ));
    let ticks = crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, endurance)
    ));
    let breath_time = x87_store32(e.call(SWIM_BREATH_TIME, &args![ticks]).f64());
    let was_in_water = e.mem.u8(actor.wrapping_add(IN_WATER)) != 0;
    let just_entered = !was_in_water && in_water;
    e.mem
        .set_u8(actor.wrapping_add(IN_WATER), u8::from(in_water));
    let mut breathing = true;
    // `FCOMP` with 0.0, `TEST AH, 0x41`, `JP`: at most 0 (no NaN) asks the walking test.
    if depth <= 0.0 {
        breathing = typed_call!(FAMILY, 0x0087_f620, actor_steps::walks(e, f.this));
    } else if deep {
        let magic = actor.wrapping_add(MAGIC_TARGET);
        if !e.vcall(magic, 0x10, &[]).bool()
            && !typed_call!(
                FAMILY,
                0x0087_f5c0,
                actor_steps::swims_or_value_35(e, f.this)
            )
        {
            breathing = false;
        }
    }
    if breathing {
        let process = process_of(e, actor);
        e.vcall(process, 0x2fc, &args![f32::from_bits(breath_time)]);
    } else {
        drowning_step(e, f, breath_time);
    }
    let creature = creature_sound_step(e, f);
    controller_mode_step(e, f, creature, in_water, wading, just_entered);
    water_effects(e, f, in_water, wading, creature);
}

/// The breath and drowning step: the process's breath timer (slot 0x300) less the frame time; when
/// it is spent the actor (when slot 0x360 says so) takes the drowning damage (`00648a50` of the
/// actor value 0x10, times the frame time) with the drowning sound kept in its extra data and the
/// pain, and the timer stops at 0; otherwise an actor other than the player keeps it at most the
/// breath time and starts the surface package when the timer is below its depth over the speed
/// (`00885d90`) times the factor, plus 1, and it neither swims only nor already surfaces.
fn drowning_step(e: &mut Engine, f: &Frame, breath_time: u32) {
    let actor = f.this.addr();
    let player = f.player;
    let process = process_of(e, actor);
    let timer = x87_store32(e.vcall(process, 0x300, &[]).f64());
    let step = frame_step(e);
    // `FSUBR dword`, stored.
    let mut remaining = x87_store32(x87_sub(x87_m32(timer), step));
    // `FCOMP` with 0.0, `TEST AH, 5`, `JP`: only below 0 (no NaN) is spent.
    if x87_load32(remaining) < 0.0 {
        if e.vcall(actor, SLOT_FLAG_360, &[]).bool() {
            let owner = actor.wrapping_add(VALUE_OWNER);
            let value = e.vcall(owner, 0, &args![0x10u32]).u32();
            let rate = e.call(DAMAGE_RATE, &args![value]).f64();
            let step = frame_step(e);
            let damage = x87_store32(x87_mul(step, rate));
            e.vcall(
                actor,
                SLOT_DAMAGE,
                &args![f32::from_bits(damage), 0.0f32, 0u32],
            );
            e.with_stack(0x10, |e, handle| {
                let handle = handle.addr();
                sound_handle_init(e, handle);
                let lists = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_8890,
                    extra_data::access::sound(e, lists, handle)
                );
                if !e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
                    e.with_stack(0x10, |e, scratch| {
                        let scratch = scratch.addr();
                        let made = typed_call!(
                            FAMILY,
                            0x0093_3270,
                            mobile_object::play_sound_by_editor_name(
                                e,
                                Ptr::new(actor),
                                Ptr::new(scratch),
                                Ptr::new(DROWNING_SOUND_NAME),
                                0u8,
                                0x102u32,
                                0u32
                            )
                        )
                        .addr();
                        sound_handle_assign(e, handle, made);
                        nothing(e, scratch);
                    });
                    let lists = extra_list(e, actor);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_a800,
                        extra_data::setters::set_sound(e, lists, handle)
                    );
                }
                typed_call!(
                    FAMILY,
                    0x008a_7d50,
                    actor_ammo::trigger_pain(e, Ptr::new(actor), 0u8, 1u8)
                );
                nothing(e, handle);
            });
        }
        remaining = 0.0f32.to_bits();
    } else if actor != player {
        if x87_load32(breath_time) < x87_load32(remaining) {
            remaining = breath_time;
        }
        let speed = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x0088_5d90,
            actor_p2_speed::speed_647f50(e, Ptr::new(actor))
        )));
        let water = e.call(GET_RELEVANT_WATER_HEIGHT, &args![actor]).f64();
        let position = e.vcall(actor, SLOT_POSITION, &[]).u32();
        let height = e.mem.u32(position.wrapping_add(8));
        // `FLD` of the height, `FSUBR double` of the water, stored; `FDIV dword` of the speed,
        // stored; `FMUL double` of the factor, stored; `FADD double` of 1.0 left on the stack for
        // the compare.
        let depth = x87_store32(x87_sub(water, x87_load32(height)));
        let ratio = x87_store32(x87_div(x87_load32(depth), x87_m32(speed)));
        let scaled = x87_store32(x87_mul(x87_load32(ratio), double_at(e, DROWN_TIME_FACTOR)));
        let limit = x87_add(x87_load32(scaled), double_at(e, ONE));
        // `FCOMPP`, `TEST AH, 5`, `JP`: only a timer below the sum (no NaN) goes on.
        if x87_load32(remaining) < limit
            && !typed_call!(FAMILY, 0x0087_f570, actor_steps::swims_only(e, f.this))
            && !typed_call!(FAMILY, 0x008a_7a40, actor_steps::package_is_1d(e, f.this))
        {
            typed_call!(
                FAMILY,
                0x0089_84c0,
                actor_p3::actor_initiate_surface_package(e, Ptr::new(actor))
            );
        }
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x2fc, &args![f32::from_bits(remaining)]);
}

/// The creature sound step: while the actor passes slot 0x21c, its creature awake sound
/// (`005f92d0` with 11 on the base form) is made, kept in the extra data, positioned and played
/// for an actor neither blocked nor in the slot 0x22c state, or stopped and released otherwise.
/// Answers `0087f390` (asked once slot 0x21c holds).
fn creature_sound_step(e: &mut Engine, f: &Frame) -> bool {
    let actor = f.this.addr();
    if !e.vcall(actor, SLOT_CREATURE, &[]).bool() {
        return false;
    }
    let creature = typed_call!(
        FAMILY,
        0x0087_f390,
        actor_core_values::base_flag_20(e, Ptr::new(actor))
    );
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, f.this));
    let sounds = if form != 0 {
        e.call(PICK_CREATURE_SOUND, &args![form, 0xbu32]).u32()
    } else {
        0
    };
    if sounds == 0 || e.vcall(actor, SLOT_3D, &[]).u32() == 0 {
        return creature;
    }
    let awake = !e.call(ACTOR_BLOCKED_TEST, &args![actor]).bool() && !in_state(e, actor);
    e.with_stack(0x10, |e, handle| {
        let handle = handle.addr();
        sound_handle_init(e, handle);
        let lists = extra_list(e, actor);
        typed_call!(
            extra_data::FAMILY,
            0x0041_8940,
            extra_data::access::creature_awake_sound(e, lists, handle)
        );
        if awake && !e.call(SOUND_HANDLE_IS_PLAYING, &args![handle]).bool() {
            if !e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
                // The item is a 0x24-byte local: `004e75d0` copies nine words into it and answers
                // its address, and the word +4 is read through that address while it is there.
                let word = e.with_stack(0x24, |e, scratch| {
                    let item = e
                        .call(WEAPON_SOUND_ITEM, &args![sounds, scratch.addr()])
                        .u32();
                    e.mem.u32(item.wrapping_add(4))
                });
                let flags = e.call(SOUND_FLAGS_OF, &args![word]).u32() | 2;
                let name = e.call(WEAPON_SOUND_NAME, &args![sounds]).u32();
                let audio = audio(e);
                e.with_stack(0x10, |e, scratch| {
                    let scratch = scratch.addr();
                    let made = e
                        .call(
                            AUDIO_GET_SOUND_HANDLE_BY_FILENAME,
                            &args![audio, scratch, name, flags, sounds],
                        )
                        .u32();
                    sound_handle_assign(e, handle, made);
                    nothing(e, scratch);
                });
                let lists = extra_list(e, actor);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_a090,
                    extra_data::access::set_creature_awake_sound(e, lists, handle)
                );
                let follow = e.vcall(actor, SLOT_3D, &[]).u32();
                e.call(SOUND_HANDLE_SET_OBJECT_TO_FOLLOW, &args![handle, follow]);
            }
            if !e.call(SOUND_HANDLE_IS_PLAYING, &args![handle]).bool() {
                let position = e.vcall(actor, SLOT_POSITION, &[]).u32();
                e.call(SOUND_HANDLE_SET_POSITION_PTR, &args![handle, position]);
                e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
            }
        } else if e.call(SOUND_HANDLE_IS_PLAYING, &args![handle]).bool()
            && (!awake || in_state(e, actor))
        {
            e.call(SOUND_HANDLE_STOP, &args![handle]);
            e.call(SOUND_HANDLE_RELEASE, &args![handle]);
        }
        nothing(e, handle);
    });
    creature
}

/// The process's cached values (`00884920`), when it has them, lose the walk and run speed flags
/// (`00884940` with 0x1000, then 0x2000), the process read afresh each time.
fn forward_cached_flags(e: &mut Engine, actor: u32) {
    let process = process_of(e, actor);
    if process != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        for mask in [0x1000u32, 0x2000] {
            let process = process_of(e, actor);
            typed_call!(
                FAMILY,
                0x0088_4940,
                actor_steps::clear_process_cached_flags(e, Ptr::new(process), mask)
            );
        }
    }
}

/// The water height at the actor's position (`0045cbc0` on the TES object), stored as the float +8
/// of the object at +0x64.
fn store_water_height(e: &mut Engine, actor: u32) {
    let position = e.vcall(actor, SLOT_POSITION, &[]).u32();
    let tes = e.mem.u32(TES);
    let height = x87_store32(
        e.call(TES_WATER_HEIGHT_AT, &args![tes, position, 0u32])
            .f64(),
    );
    let holder = e.mem.u32(actor.wrapping_add(WATER_HEIGHT_HOLDER));
    e.mem.set_u32(holder.wrapping_add(8), height);
}

/// The controller's mode part: the controller's float +0x560 (`0088b110`) from the creature's, the
/// player's in first person or the others' value, then the creature's or the others' branch.
fn controller_mode_step(
    e: &mut Engine,
    f: &Frame,
    creature: bool,
    in_water: bool,
    wading: bool,
    just_entered: bool,
) {
    let actor = f.this.addr();
    let player = f.player;
    let controller = f.controller;
    let value_at = if creature {
        CONTROLLER_VALUE_CREATURE
    } else if actor == player && !e.call(PLAYER_TEST_0X524D10, &args![player]).bool() {
        CONTROLLER_VALUE_PLAYER
    } else {
        CONTROLLER_VALUE_OTHER
    };
    let value = f32::from_bits(x87_quiet_bits(e.mem.u32(value_at)));
    typed_call!(
        FAMILY,
        0x0088_b110,
        actor_steps::set_float_560(e, Ptr::new(controller), value)
    );
    if creature {
        creature_mode(e, f, in_water, wading);
    } else {
        other_mode(e, f, wading, just_entered);
    }
}

/// The creature's branch: in the controller state 5 an unset water height is stored; the mover's
/// mode bit 0x800 follows wading; the cached flags are forwarded; the state 5 is left out of the
/// water (the height set to the dry one) or entered in it below a vertical speed of 1 (the water
/// height stored when unset); and in the state 5 in water but not wading the float height pushes
/// the controller down or up (`00c6d4d0`) against the factor.
fn creature_mode(e: &mut Engine, f: &Frame, in_water: bool, wading: bool) {
    let actor = f.this.addr();
    let controller = f.controller;
    if controller_state(e, controller) == 5 {
        let holder = e.mem.u32(actor.wrapping_add(WATER_HEIGHT_HOLDER));
        // `FCOMP`, `TEST AH, 0x44`, `JP`: only equal (no NaN).
        if x87_load32(e.mem.u32(holder.wrapping_add(8))) == double_at(e, WATER_HEIGHT_UNSET) {
            store_water_height(e, actor);
        }
    }
    if wading {
        let mode = mover_mode(e, actor);
        e.call(ACTOR_SET_MOVE_MODE, &args![actor, mode | 0x800]);
    } else {
        mover_slot_8(e, f.this, 0x800);
    }
    forward_cached_flags(e, actor);
    if controller_state(e, controller) == 5 && !in_water {
        e.call(CONTROLLER_SET_0X520, &args![controller, 0u32]);
        let holder = e.mem.u32(actor.wrapping_add(WATER_HEIGHT_HOLDER));
        let height = x87_quiet_bits(e.mem.u32(NO_WATER_HEIGHT));
        e.mem.set_u32(holder.wrapping_add(8), height);
    } else if controller_state(e, controller) != 5 && in_water {
        let value = indexed_float(e, controller.wrapping_add(0x4f0), 2);
        // `FCOMP` with 1.0, `TEST AH, 5`, `JP`: only below (no NaN).
        if x87_load32(value) < double_at(e, ONE) {
            let water = e.call(GET_RELEVANT_WATER_HEIGHT, &args![actor]).f64();
            if water == double_at(e, WATER_HEIGHT_UNSET) {
                store_water_height(e, actor);
            }
            e.call(CONTROLLER_SET_0X520, &args![controller, 5u32]);
        }
    }
    if controller_state(e, controller) != 5 {
        return;
    }
    let current = e.mem.u32(controller.wrapping_add(0x524));
    if !(x87_load32(current) < double_at(e, WATER_THRESHOLD_A) && in_water && !wading) {
        return;
    }
    let base = typed_call!(
        FAMILY,
        0x0088_b130,
        actor_steps::block_570(e, Ptr::new(controller))
    );
    let low = indexed_float(e, base, 2);
    let proxy = e.call(CHARACTER_PROXY_POSITION, &args![controller]).u32();
    let high = indexed_float(e, proxy, 2);
    let factor = double_at(e, CONTROLLER_FACTOR);
    // `FLD` high, `FSUB` low; `FLD` low, `FMUL double` factor, `FMUL dword` +0x55c; `FADDP`, stored.
    let product = x87_mul(
        x87_mul(x87_load32(low), factor),
        x87_m32(e.mem.u32(controller.wrapping_add(0x55c))),
    );
    let blend = x87_store32(x87_add(x87_sub(x87_load32(high), x87_m32(low)), product));
    let reference = x87_store32(x87_sub(
        x87_load32(e.mem.u32(controller.wrapping_add(0x53c))),
        double_at(e, CONTROLLER_OFFSET),
    ));
    let drop = typed_call!(
        dispatch::FAMILY,
        0x004a_3e90,
        dispatch::math::havok_scale(e, f32::from_bits(reference))
    );
    // `FSUBR dword` of the blend, stored.
    let excess = x87_load32(x87_store32(x87_sub(x87_m32(blend), f64::from(drop))));
    if excess < factor {
        velocity_modifier(e, controller, PUSH_DOWN);
    } else if excess > factor {
        velocity_modifier(e, controller, PUSH_UP);
    }
}

/// The controller's state (`005c0880`).
fn controller_state(e: &mut Engine, controller: u32) -> u32 {
    e.call(CONTROLLER_STATE, &args![controller]).u32()
}

/// The mover's slot 8 with `argument` (`008b3a80`).
fn mover_slot_8(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008b_3a80,
        actor_steps::mover_slot_8(e, this, argument)
    );
}

/// `bhkCharacterController::SetVelocityModifier(controller, (0, 0, z), 1.0)` with `z` the float at
/// `z_at`.
fn velocity_modifier(e: &mut Engine, controller: u32, z_at: u32) {
    let z = f32::from_bits(x87_quiet_bits(e.mem.u32(z_at)));
    e.with_stack(0xc, |e, vector| {
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, vector, 0.0f32, 0.0f32, z)
        );
        e.call(SET_VELOCITY_MODIFIER, &args![controller, made, 1.0f32]);
    });
}

/// The other actors' branch: wading sets the mover's mode bit 0x800 and the controller state 5
/// (with `008a6840` and the cached flags); out of it, the swimming byte, the mover's bit 0x800 or the
/// state 5 leave the water once `0088b0c0` says so; else an actor that has just entered the water
/// splashes.
fn other_mode(e: &mut Engine, f: &Frame, wading: bool, just_entered: bool) {
    let actor = f.this.addr();
    let controller = f.controller;
    if wading {
        let mode = mover_mode(e, actor);
        e.call(ACTOR_SET_MOVE_MODE, &args![actor, mode | 0x800]);
        e.call(CONTROLLER_SET_0X520, &args![controller, 5u32]);
        typed_call!(
            FAMILY,
            0x008a_6840,
            actor_packages::set_weapon_out(e, Ptr::new(actor), 0u8)
        );
        forward_cached_flags(e, actor);
        return;
    }
    if typed_call!(
        dispatch::FAMILY,
        0x005a_2030,
        dispatch::refs::byte_14d(e, f.this)
    ) != 0
        || mover_flags(e, actor) & 0x800 != 0
        || controller_state(e, controller) == 5
    {
        if e.call(CONTROLLER_FLAG_0X88B0C0, &args![controller]).bool() {
            mover_slot_8(e, f.this, 0x800);
            e.call(CONTROLLER_SET_0X520, &args![controller, 0u32]);
            forward_cached_flags(e, actor);
        }
        return;
    }
    if just_entered {
        splash_sound_and_effects(e, f);
    }
}

/// The splash: with the controller's speed (`0088b0f0`) above 0.5 and its vertical speed below the
/// limit, the splash sound plays at the actor's position at a volume from that speed (capped by
/// `004dd150`), and over water that is not dangerous the splash effects follow.
fn splash_sound_and_effects(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let controller = f.controller;
    let speed = typed_call!(
        FAMILY,
        0x0088_b0f0,
        actor_steps::float_548(e, Ptr::new(controller))
    );
    let fast_enough = f64::from(speed) > double_at(e, HALF);
    if !fast_enough {
        return;
    }
    let velocity = indexed_float(e, controller.wrapping_add(0x4f0), 2);
    let slow_enough = x87_load32(velocity) < double_at(e, SPLASH_LIMIT_B);
    if !slow_enough {
        return;
    }
    let velocity = indexed_float(e, controller.wrapping_add(0x4f0), 2);
    let mut volume = 1.0f32.to_bits();
    // `FCOMP`, `TEST AH, 0x41`, `JNZ`: only above (no NaN) scales.
    if x87_load32(velocity) > double_at(e, SPLASH_LIMIT_C) {
        let product = x87_mul(x87_load32(velocity), double_at(e, SPLASH_LIMIT_B));
        volume = x87_store32(x87_div(product, double_at(e, SPLASH_DIVISOR)));
    }
    let cap = x87_quiet_bits(e.mem.u32(VOLUME_CAP));
    let volume = x87_store32(e.call(CLAMP_MIN_4DD150, &args![volume, cap]).f64());
    e.with_stack(0x10, |e, handle| {
        let handle = handle.addr();
        sound_handle_init(e, handle);
        if e.vcall(actor, SLOT_3D, &[]).u32() == 0 {
            nothing(e, handle);
            return;
        }
        let audio = audio(e);
        e.with_stack(0x10, |e, scratch| {
            let scratch = scratch.addr();
            let made = e
                .call(
                    AUDIO_GET_SOUND_HANDLE_BY_NAME,
                    &args![audio, scratch, SPLASH_SOUND_NAME, 0x102u32],
                )
                .u32();
            sound_handle_assign(e, handle, made);
            nothing(e, scratch);
        });
        if e.call(SOUND_HANDLE_IS_PLAYING, &args![handle]).bool() {
            nothing(e, handle);
            return;
        }
        let position = e.vcall(actor, SLOT_POSITION, &[]).u32();
        let at = [
            e.mem.u32(position),
            e.mem.u32(position.wrapping_add(4)),
            e.mem.u32(position.wrapping_add(8)),
        ];
        e.call(
            SOUND_HANDLE_SET_POSITION,
            &args![handle, at[0], at[1], at[2]],
        );
        e.call(SOUND_HANDLE_SET_VOLUME, &args![handle, volume]);
        e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
        if f.cell != 0 && water_type(e, f.cell) != 0 {
            let kind = water_type(e, f.cell);
            if !e.call(WATER_FORM_GET_DANGEROUS, &args![kind]).bool() {
                splash_particles(e, f, at);
            }
        }
        nothing(e, handle);
    });
}

/// `TESWaterListener::PlaySplashEffects` for the splash at `at` (the water height in place of its
/// z), turned by a random angle, with the splash settings' rate and count.
fn splash_particles(e: &mut Engine, f: &Frame, at: [u32; 3]) {
    let actor = f.this.addr();
    let water = e.call(GET_RELEVANT_WATER_HEIGHT, &args![actor]).f32();
    let at_water = [at[0], at[1], water.to_bits()];
    let matrix_words = e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = e.call(RANDOM_ANGLE, &[]).f32();
        e.call(MATRIX_MAKE_ROTATION, &args![matrix.addr(), angle]);
        let mut words = [0u32; 9];
        for (word, i) in words.iter_mut().zip(0u32..) {
            *word = e.mem.u32(matrix.addr().wrapping_add(4 * i));
        }
        words
    });
    let rate = setting_bits(e, SPLASH_RATE);
    let count = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, SPLASH_COUNT)
    );
    let mut arguments = args![f.cell, 1.0f32, count];
    arguments.extend_from_slice(&matrix_words);
    arguments.extend_from_slice(&at_water);
    arguments.extend_from_slice(&[rate, 1, 0]);
    e.call(CREATE_SPLASH_EFFECT, &arguments);
    let object = e.vcall(actor, SLOT_3D, &[]).u32();
    let size = e.call(OBJECT_SIZE_0X87CE50, &args![object]).f32();
    e.call(PLAY_SPLASH_EFFECTS, &args![size, at[0], at[1], at[2]]);
}

/// The water's effects: the player's process slot 0x760 cleared; out of the water or for a
/// creature the process lists' byte +0x15d cleared; in a cell's dangerous water the damage (its
/// rate times the frame time, slot 0x338) and the pain; and with the water's radiation layers
/// (`00778950`) for an actor passing slot 0x360 or 0x21c, the radiation (times the wading or other
/// setting and the resistance; the player's process slot 0x760 and `00968730`), its frame share
/// marking the process lists' byte for the player, as the actor value damage 0x36 (slot 0x3ac).
fn water_effects(e: &mut Engine, f: &Frame, in_water: bool, wading: bool, creature: bool) {
    let actor = f.this.addr();
    let player = f.player;
    if actor == player && f.process != 0 {
        e.vcall(f.process, 0x760, &args![0.0f32]);
    }
    if !in_water || creature {
        set_byte_15d(e, 0);
        return;
    }
    if f.cell == 0 {
        return;
    }
    let kind = water_type(e, f.cell);
    if kind != 0 {
        let kind = water_type(e, f.cell);
        if e.call(WATER_FORM_GET_DANGEROUS, &args![kind]).bool() {
            let rate = e.vcall(kind.wrapping_add(0x24), 0x10, &[]).u16();
            let step = frame_step(e);
            // `FILD` of the rate, `FMUL double` of the frame time, stored.
            let damage = x87_store32(x87_mul(step, f64::from(rate)));
            // `FCOMP` with 0.0, `TEST AH, 0x41`, `JNZ`: only above (no NaN).
            if x87_load32(damage) > 0.0 {
                e.vcall(
                    actor,
                    SLOT_DAMAGE,
                    &args![f32::from_bits(damage), 0.0f32, 0u32],
                );
                typed_call!(
                    FAMILY,
                    0x008a_7d50,
                    actor_ammo::trigger_pain(e, Ptr::new(actor), 1u8, 1u8)
                );
            }
        }
    }
    if kind == 0 {
        return;
    }
    let layers = e.call(WATER_TYPE_COUNT, &args![kind]).i32();
    if layers <= 0 {
        return;
    }
    if !e.vcall(actor, SLOT_FLAG_360, &[]).bool() && !e.vcall(actor, SLOT_CREATURE, &[]).bool() {
        return;
    }
    // `FILD` of the layers, stored as a float.
    let amount = x87_store32(f64::from(layers));
    let factor = if wading || mover_flags(e, actor) & 0x800 != 0 {
        setting_bits(e, WATER_DAMAGE_WADING)
    } else {
        setting_bits(e, WATER_DAMAGE_OTHERWISE)
    };
    let factor = x87_quiet_bits(factor);
    let amount = x87_store32(x87_mul(x87_load32(amount), x87_m32(factor)));
    let resistance = x87_store32(f64::from(typed_call!(
        FAMILY,
        0x008c_4330,
        actor_magic::radiation_resistance_mult(e, Ptr::new(actor))
    )));
    let amount = x87_store32(x87_mul(x87_load32(amount), x87_m32(resistance)));
    if actor == player && f.process != 0 {
        e.vcall(f.process, 0x760, &args![f32::from_bits(amount)]);
        typed_call!(
            FAMILY,
            0x0096_8730,
            actor_steps::radiation_step(e, Ptr::new(player))
        );
    }
    let step = frame_step(e);
    let scaled = x87_store32(x87_mul(step, x87_m32(amount)));
    if actor == player {
        // `FCOMP` with 0.0, `TEST AH, 0x41`, `JNZ`: only above (no NaN) marks.
        let marked = x87_load32(scaled) > 0.0;
        set_byte_15d(e, u8::from(marked));
    }
    e.vcall(
        actor,
        SLOT_VALUE_DAMAGE,
        &args![0x36u32, f32::from_bits(scaled), 0u32],
    );
}

/// The process lists' byte +0x15d (`0088b050`).
fn set_byte_15d(e: &mut Engine, value: u8) {
    typed_call!(
        FAMILY,
        0x0088_b050,
        actor_steps::set_byte_15d(e, Ptr::new(PROCESS_LISTS), value)
    );
}

/// The animation block for an actor other than the player in first person: out of the
/// dead-animated state (slot 0x2e8, or no animation) only the slot 0x22c state's process timer
/// (slots 0x4b0 and 0x4b4: set to 0 when unset, then less the frame time) runs; in it, unless the
/// whole body's group is the dying one (0xe0): the wake test (the hours since the process was last
/// processed against the time scale times the factor), the special idle freed and the process's
/// slot 0x294 once the bip blend is at most 0, the face data restarted when its slot 0xd4 says no
/// and the process's voice handle is not valid, and slot 0xd4 (1) with the interpolators cleared
/// unless the 0xe0 group's key animation is loaded or the process's flag 0x20 is set (a waking
/// face's slot 0xc8 ends it first).
fn animation_block_flags(e: &mut Engine, f: &Frame) {
    let actor = f.this.addr();
    let player = f.player;
    let animation = f.animation;
    let face = f.face;
    if !(e.vcall(actor, SLOT_DEAD_ANIMATED, &[]).bool() && animation != 0) {
        if in_state(e, actor) {
            let process = process_of(e, actor);
            let value = e.vcall(process, 0x4b0, &[]).f64();
            if value == double_at(e, PROCESS_TIMER_UNSET) {
                let process = process_of(e, actor);
                e.vcall(process, 0x4b4, &args![0.0f32]);
            }
            let process = process_of(e, actor);
            let value = e.vcall(process, 0x4b0, &[]).f64();
            let step = frame_step(e);
            // `FSTP double` of the timer, `FSUBR double`, stored.
            let remaining = x87_store32(x87_sub(value, step));
            let process = process_of(e, actor);
            e.vcall(process, 0x4b4, &args![f32::from_bits(remaining)]);
        }
        return;
    }
    let mut waking = true;
    let group = sequence_word(e, animation, 1);
    let is_dying = group_type(e, group) == 0xe0;
    if !is_dying {
        let process = actor_process(e, actor);
        let current = typed_call!(
            process::FAMILY,
            0x007d_f1f0,
            process::levels::hour_last_processed(e, Ptr::new(process))
        )
        .to_bits();
        let hour = x87_store32(e.call(CALENDAR_GET_HOUR, &args![CALENDAR]).f64());
        // `FCOMPP` of the last hour with the hour, `TEST AH, 0x41`, `JNZ`: only a later last hour
        // (no NaN) wraps over the day.
        let difference = if x87_load32(current) > x87_load32(hour) {
            let sum = x87_add(x87_load32(current), double_at(e, HOURS_PER_DAY));
            x87_store32(x87_sub(sum, x87_m32(hour)))
        } else {
            x87_store32(x87_sub(x87_load32(hour), x87_m32(current)))
        };
        let scale = e.call(CALENDAR_GET_TIME_SCALE, &args![CALENDAR]).f64();
        let limit = x87_mul(scale, double_at(e, WAKE_TIME_FACTOR));
        // `FCOMPP`, `TEST AH, 5`, `JP`: only below (no NaN) is waking.
        waking = x87_load32(difference) < limit;
    }
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation));
    let object = if owner != 0 {
        e.vcall(owner, 0xc, &[]).u32()
    } else {
        0
    };
    if object != 0 && !is_dying {
        let blend = e.call(GET_BIP_BLEND_VALUE, &args![object]).f64();
        // `FCOMP` with 0.0, `TEST AH, 0x41`, `JP`: at most 0 (no NaN).
        if blend <= 0.0 {
            if actor == player {
                let first = player_animation(e, player, 0);
                free_animation(e, first);
                let second = player_animation(e, player, 1);
                free_animation(e, second);
            } else {
                free_animation(e, animation);
            }
            let process = process_of(e, actor);
            e.vcall(process, 0x294, &args![actor]);
        }
    }
    if face != 0 && !e.vcall(face, FACE_D4, &[]).bool() {
        let process = process_of(e, actor);
        let start = if process != 0 {
            let valid = e.with_stack(0x10, |e, scratch| {
                let scratch = scratch.addr();
                let made = e.vcall(process, 0x48c, &args![scratch, 0u32]).u32();
                let valid = e.call(SOUND_HANDLE_IS_VALID, &args![made]).bool();
                nothing(e, scratch);
                valid
            });
            !valid
        } else {
            true
        };
        if start {
            e.vcall(face, FACE_D8, &args![1u32, 0u32]);
        }
    }
    if is_dying {
        return;
    }
    if waking && face != 0 && e.vcall(face, FACE_C8, &[]).bool() {
        return;
    }
    let mut interpolate = true;
    if e.call(ANIMATION_GROUP_LOADED, &args![animation, 0xe0u32])
        .bool()
    {
        let key = e.mem.u32(ANIMATION_GROUP_KEY);
        if e.call(ANIMATION_LOOKUP, &args![animation, key]).u32() != 0 {
            interpolate = false;
        } else {
            let process = actor_process(e, actor);
            if e.vcall(process, 0x618, &[]).u32() & 0x20 != 0 {
                interpolate = false;
            }
        }
    }
    e.vcall(actor, SLOT_D4, &args![1u32]);
    if interpolate {
        e.call(CLEAR_INTERPOLATORS, &args![actor]);
    }
}

/// `Animation::SpecialIdleFree(1, 0)`, `Animation::ClearGroup(0x14, 0.0)` and `004964d0` on one
/// animation.
fn free_animation(e: &mut Engine, animation: u32) {
    e.call(ANIMATION_SPECIAL_IDLE_FREE, &args![animation, 1u32, 0u32]);
    e.call(ANIMATION_CLEAR_GROUP, &args![animation, 0x14u32, 0.0f32]);
    e.call(ANIMATION_FUNCTION_0X4964D0, &args![animation]);
}
