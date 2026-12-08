//! `PlayerCharacter` (its Xbox PDB source unit), part 3: the functions from `009627f0` up to
//! `00967730` in `FalloutNV.exe` 1.4.0.525, over the translation in `engine-fallout-ai`'s
//! `playercharacter_p3`.
//!
//! **Threads and floats.** The player character's code runs on main and the AI threads; the
//! family's row is [`Threads::Both`](engine_core::typed::Threads::Both) and the tests compare under
//! both control words. The floats are moved (loads that quiet a signalling NaN where the exe loads
//! with `FLD`), compared, or a single x87 operation on floats, which is the exe's result at either
//! precision; a value that depends on the thread's precision is computed as the translation does.

use super::FAMILY;
use crate::image;
use crate::native::to_float;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

image! {
    /// `PlayerCharacter` (Xbox PDB), 0xE50 bytes on PC, as far as these functions read it: the
    /// fields each function reads at the offsets the PC code uses (the PDB's minus 0x10 after
    /// `TESForm`).
    pub struct PlayerCharacter / PlayerCharacterImage: 0xe50 {
        0x00 padding_00: [u8; 104],
        0x68 pCurrentProcess: Ptr,
        0x6c padding_6c: [u8; 292],
        0x190 pActorMover: Ptr,
        0x194 padding_194: [u8; 116],
        0x208 pClosestConversation: Ptr,
        0x20c padding_20c: [u8; 16],
        0x21c pCameraCaster: Ptr,
        0x220 padding_220: [u8; 8],
        0x228 iNumberofStealWarnings: u32,
        0x22c fStealWarningTimer: f32,
        0x230 iNumberofPickpocketWarnings: u32,
        0x234 fPickPocketWarningTimer: f32,
        0x238 padding_238: [u8; 948],
        0x5ec pIronsightsDOFInstance: Ptr,
        0x5f0 pVatsDOFInstance: Ptr,
        0x5f4 pVatsDRBInstance: Ptr,
        0x5f8 padding_5f8: [u8; 20],
        0x60c pListofActions: Ptr,
        0x610 padding_610: [u8; 58],
        0x64a b3rdPerson: u8,
        0x64b padding_64b: [u8; 69],
        0x690 p1stPersonAnimation: Ptr,
        0x694 padding_694: [u8; 304],
        0x7c4 bBeingChased: u8,
        0x7c5 padding_7c5: [u8; 27],
        0x7e0 fUFOCameraHeading: f32,
        0x7e4 fUFOCameraPitch: f32,
        0x7e8 padding_7e8: [u8; 12],
        0x7f4 iSelectedSpellCastSoundID: u32,
        0x7f8 padding_7f8: [u8; 116],
        0x86c bInsufficientChargeMessageShown: u8,
        0x86d padding_86d: [u8; 1215],
        0xd2c pAutoAimActor: Ptr,
        0xd30 padding_d30: [u8; 20],
        0xd44 pPlayersTargetActor: Ptr,
        0xd48 pListofPercievedActors: Ptr,
        0xd4c fMenuModeButtonTimer: f32,
        0xd50 padding_d50: [u8; 4],
        0xd54 bMenuModeButtonClicked: u8,
        0xd55 padding_d55: [u8; 251],
    }
}

const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;

const TYPE_TES_FORM: u32 = 0x0118_3108;

const SETTING_STRING: u32 = 0x0040_3df0;

const SETTING_FLOAT: u32 = 0x0040_3e20;

const LIST_DELETE: u32 = 0x0047_02f0;

const OPERATOR_NEW: u32 = 0x0040_1000;

const OPERATOR_DELETE: u32 = 0x0040_1030;

const ITEM_CHANGE_HAS_MOD: u32 = 0x004b_da70;

const ANIM_GROUP_GET_TYPE: u32 = 0x005f_2440;

const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;

const ANIMATION_BLEND_OUT: u32 = 0x0049_94f0;

const LIST_APPEND: u32 = 0x005a_e3d0;

const LIST_CONTAINS: u32 = 0x005f_65d0;

const MAGIC_CASTER_OFFSET: u32 = 0x88;

const MAGIC_TARGET_OFFSET: u32 = 0x94;

fn cast_to_form(e: &mut Engine, object: u32, target: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![object, 0u32, TYPE_TES_FORM, target, 0u32],
    )
    .u32()
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = e.call(SETTING_FLOAT, &args![setting]).u32();
    e.mem.f32(value)
}

#[derive(Clone, Copy)]
struct Frame {
    ebp: u32,
}

impl Frame {
    fn at(self, offset: u32) -> u32 {
        self.ebp.wrapping_add(offset)
    }
}

const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;

const ACTOR_GET_ANIMATION: u32 = 0x008b_70d0;

const ACTOR_GET_HEIGHT: u32 = 0x0088_53a0;

const EXTRA_LIST_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;

const CHECK_INSIDE_OF_OBJECT: u32 = 0x00c6_fa20;

const MATRIX_FROM_EULER: u32 = 0x00a5_9540;

const MATRIX_TO_EULER: u32 = 0x00a5_92c0;

const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;

const VECTOR_ADD: u32 = 0x0043_9e90;

const PICK_OBJECTS: u32 = 0x00e9_8e20;

const PICKER_CLEAR: u32 = 0x00e9_8e10;

const PICKER_RESULTS: u32 = 0x0050_0940;

const PICK_RESULT_GET: u32 = 0x0096_8670;

const PICK_RESULT_NORMAL: u32 = 0x0046_10d0;

const NI_OBJECT_CAST: u32 = 0x0065_3270;

const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;

const READ_FLOAT_AT_D0: u32 = 0x0045_3700;

const WEAPON_IS_MELEE_TYPE: u32 = 0x0064_50c0;

const GUN_WOBBLE_GET_MATRIX: u32 = 0x008d_6970;

const PLAYER_IS_IN_COMBAT: u32 = 0x0095_3c50;

const TES_OBJECT_REFR_SET_TARGETED: u32 = 0x0056_4db0;

const SOUND_HANDLE_SIZE: u32 = 0xc;

const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;

const EMPTY_DESTRUCTOR: u32 = 0x0048_3710;

const PICKER_POINTER: u32 = 0x011e_0d64;

const PICKER_OBJECT: u32 = 0x011e_0aa8;

const PICKER_LIST: u32 = 0x011e_0ae8;

const PICK_FILTER: u32 = 0x011f_4aa0;

const PICK_RAY_OFFSET_A: u32 = 0x0104_e0e8;

const PICK_RAY_OFFSET_B: u32 = 0x0108_b3f0;

const EYE_HEIGHT_SCALE: u32 = 0x0102_90b0;

const WOBBLE_INDEX_TABLE: u32 = 0x0118_a838;

const IDENTITY_MATRIX: u32 = 0x011a_9448;

const WOBBLE_RESULT_MATRIX: u32 = 0x011e_09ec;

const WOBBLE_SCALE_GLOBAL: u32 = 0x011a_3b2c;

const WOBBLE_SCALE_SETTING: u32 = 0x011c_ec34;

const WOBBLE_STEP_SETTING: u32 = 0x011c_f588;

const FIRST_PERSON_SCALE_SETTING: u32 = 0x011c_f718;

const AIM_SMOOTHING_SETTING: u32 = 0x011c_e960;

const FRAME_TIME_OBJECT: u32 = 0x011f_6394;

const AIM_GLOBAL_X: u32 = 0x011e_0d6c;

const AIM_GLOBAL_Y: u32 = 0x011e_0d68;

const AIM_OFFSET_LIMIT: u32 = 0x0102_efc4;

const AIM_NODE_NAME: u32 = 0x0102_cb10;

const DEFAULT_WOBBLE_NODE_NAME: u32 = 0x0102_0594;

const TYPE_COLLISION_BASE: u32 = 0x0126_7e64;

const TYPE_BLEND_COLLISION: u32 = 0x0126_81cc;

const CONTAINER_RESET_VALUE: u32 = 0x0101_2054;

const MESSAGE_DURATION: u32 = 0x0101_62c0;

const PERK_ENTRY_COMPARE: u32 = 0x005e_b550;

const EXTRA_DATA_CHANGES: u32 = 0x0042_2700;

const MAP_LOOKUP: u32 = 0x0057_c850;

const MAP_STORE: u32 = 0x0084_d310;

const SHOW_MESSAGE: u32 = 0x0070_52f0;

const PICKER_SET_BYTE_10: u32 = 0x0063_2d20;

const PICKER_SET_BYTE_11: u32 = 0x0045_8b30;

const PICKER_SET_ROOT: u32 = 0x0070_5fc0;

const PICK_HIT_OBJECT: u32 = 0x0045_8b50;

const HIT_OBJECT_KEY: u32 = 0x0096_11e0;

const PICK_FILTER_TEST: u32 = 0x0045_bad0;

const PERK_RANK_CHANGED: u32 = 0x005e_b6a0;

const PERK_REMOVED: u32 = 0x005e_b800;

const STATS_MENU_UPDATE: u32 = 0x007d_d710;

const PLAYER_REFRESH: u32 = 0x008c_17c0;

const PERK_ENTRY_TYPE: u32 = 0x0062_f2f0;

const PERK_ENTRY_LIST_INSERT: u32 = 0x007a_7eb0;

const LIST_INIT: u32 = 0x0096_a2d0;

const PLAYER_ACTION_NEW: u32 = 0x0078_d900;

const ACTOR_MODEL_ROOT: u32 = 0x0043_fcd0;

const WOBBLE_SCALE: u32 = 0x008b_0dd0;

const COMBAT_STATE: u32 = 0x0089_4900;

const NODE_COLLISION_OBJECT: u32 = 0x0068_38b0;

const NODE_SET_COLLISION_OBJECT: u32 = 0x0062_bc90;

const BLEND_COLLISION_NEW: u32 = 0x00c8_ffd0;

const BLEND_COLLISION_COPY: u32 = 0x00c9_0090;

const COLLISION_SET_ROTATION: u32 = 0x004f_0110;

const WEAPON_FORM_PART: u32 = 0x0050_4e60;

const WEAPON_PART_TEST: u32 = 0x0048_cee0;

const WEAPON_FLAG_2000: u32 = 0x004a_d030;

const ADD_CHARACTER_ANGLE: u32 = 0x0093_1e50;

const SET_CHARACTER_ANGLE: u32 = 0x0093_1d30;

const CALCULATE_AIM_OFFSETS: u32 = 0x0096_5620;

// Typed from 009627f0
pub fn fn_009627f0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    e.set(this, PlayerCharacter::bInsufficientChargeMessageShown, 0);
}

// Typed from 00962810
pub fn fn_00962810(e: &mut Engine, this: Ptr<PlayerCharacter>, form: Ptr) -> u8 {
    e.with_stack(4, |e, found| {
        e.mem.set_u8(found.addr(), 0xff);
        if form.addr() != 0 {
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.call(MAP_LOOKUP, &args![this.addr() + 0x854, key, found]);
        }
        e.mem.u8(found.addr())
    })
}

// Typed from 00962850
pub fn fn_00962850(e: &mut Engine, this: Ptr<PlayerCharacter>, form: Ptr, value: u8) {
    if form.addr() != 0 {
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.call(
            MAP_STORE,
            &args![this.addr() + 0x854, key, u32::from(value)],
        );
    }
}

// Typed from 00962880
pub fn fn_00962880(e: &mut Engine, _this: Ptr<PlayerCharacter>) {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let list = e.call(ADD_44_TO_ADDRESS, &args![player]).u32();
    let extra = e.call(EXTRA_DATA_CHANGES, &args![list]).u32();
    if extra == 0 || e.mem.u32(extra + 0xc) == 0 {
        return;
    }
    let mut node = e.mem.u32(extra + 0xc);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item));
            e.vcall(process, 0x24, &args![item, 1u32]);
            node = if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) == next {
                next
            } else {
                e.mem.u32(extra + 0xc)
            };
        } else {
            node = next;
        }
    }
}

fn list_remove_item(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), item);
        e.call(LIST_REMOVE, &args![list, cell]);
    });
}

fn copy_vector(e: &mut Engine, source: u32, destination: u32) {
    for word in 0..3 {
        let value = e.mem.u32(source + word * 4);
        e.mem.set_u32(destination + word * 4, value);
    }
}

fn pick_blocks(e: &mut Engine, picker: u32, origin: u32, direction: u32, scratch: u32) -> bool {
    let sum = scratch;
    let normal = scratch + 0x10;
    let probe = e.call(VECTOR_ADD, &args![origin, sum, direction]).u32();
    if !e
        .call(PICK_OBJECTS, &args![picker, probe, direction, 0u32])
        .bool()
    {
        return false;
    }
    let results = e.call(PICKER_RESULTS, &args![picker]).u32();
    let hit = e.call(PICK_RESULT_GET, &args![results, 0u32]).u32();
    let hit_normal = e.call(PICK_RESULT_NORMAL, &args![hit]).u32();
    copy_vector(e, hit_normal, normal);
    let dot = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, direction, normal)
    )
    .into_ret()
    .f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if dot.partial_cmp(&zero) != Some(std::cmp::Ordering::Greater) {
        return false;
    }
    let object = e.call(PICK_HIT_OBJECT, &args![hit]).u32();
    let key = e.call(HIT_OBJECT_KEY, &args![object]).u32();
    !e.call(PICK_FILTER_TEST, &args![PICK_FILTER, key]).bool()
}

// Typed from 00962950
pub fn fn_00962950(e: &mut Engine, this: Ptr<PlayerCharacter>, target: u32) -> bool {
    if target == 0 {
        return false;
    }
    if e.global::<u32>(PICKER_POINTER) == 0 {
        e.set_global(PICKER_POINTER, PICKER_OBJECT);
        e.call(PICKER_SET_BYTE_10, &args![PICKER_OBJECT, 0u32]);
        typed_call!(
            FAMILY,
            0x00962cb0,
            fn_00962cb0(e, Ptr::new(PICKER_OBJECT), 1)
        );
        e.call(PICKER_SET_BYTE_11, &args![PICKER_OBJECT, 1u32]);
    }
    let picker = e.global::<u32>(PICKER_POINTER);
    let found = e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        let origin = frame;
        let direction = frame + 0x10;
        let vector_temp = frame + 0x20;
        let scratch = frame + 0x30;
        let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        copy_vector(e, position, origin);
        let offset_a: f32 = e.global(PICK_RAY_OFFSET_A);
        let offset_b: f32 = e.global(PICK_RAY_OFFSET_B);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, 0.0f32, offset_a, 0.0f32)
        );
        let player = e.global::<u32>(PLAYER_CHARACTER);
        let height = e.call(ACTOR_GET_HEIGHT, &args![player]).f64();
        let scale: f64 = e.global(EYE_HEIGHT_SCALE);
        let raised = height * scale + f64::from(e.mem.f32(origin + 8));
        e.mem.set_f32(origin + 8, to_float(raised));
        e.call(PICKER_SET_ROOT, &args![picker, target]);
        let mut found = pick_blocks(e, picker, origin, direction, scratch);
        if !found {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, vector_temp, offset_a, offset_b, 0.0f32)
            );
            copy_vector(e, made, direction);
            found = pick_blocks(e, picker, origin, direction, scratch);
        }
        if !found {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, vector_temp, offset_b, offset_b, 0.0f32)
            );
            copy_vector(e, made, direction);
            found = pick_blocks(e, picker, origin, direction, scratch);
        }
        found
    });
    e.call(PICKER_SET_ROOT, &args![picker, 0u32]);
    e.call(PICKER_CLEAR, &args![picker, 0u32]);
    if found {
        return true;
    }
    let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
    e.call(CHECK_INSIDE_OF_OBJECT, &args![controller]).bool()
}

// Typed from 00962cb0
pub fn fn_00962cb0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x31, value);
}

// Typed from 00962cd0
pub fn fn_00962cd0(e: &mut Engine, _this: Ptr, item: u32) {
    if item != 0 {
        list_remove_item(e, PICKER_LIST, item);
    }
}

const WOBBLE_FRAME_SIZE: u32 = 0x100;

const WOBBLE_MATRIX: u32 = 0x00;

const WOBBLE_BASE: u32 = 0x40;

const WOBBLE_PRODUCT: u32 = 0x80;

const WOBBLE_ANGLES: u32 = 0xc0;

const WOBBLE_OFFSET_X: u32 = 0xd0;

const WOBBLE_OFFSET_Y: u32 = 0xd4;

fn copy_matrix(e: &mut Engine, source: u32, destination: u32) {
    for word in 0..9 {
        let value = e.mem.u32(source + word * 4);
        e.mem.set_u32(destination + word * 4, value);
    }
}

fn scaled(value: f32, scale: f32) -> f32 {
    to_float(f64::from(value) * f64::from(scale))
}

fn attach_blend_collision_object(e: &mut Engine, wobble: u32, copy_from: u32) {
    let block = e.call(ALLOCATE, &args![0x50u32]).u32();
    let object = if block != 0 {
        e.call(BLEND_COLLISION_NEW, &args![block]).u32()
    } else {
        0
    };
    if copy_from != 0 {
        e.call(BLEND_COLLISION_COPY, &args![object, copy_from]);
    }
    e.call(NODE_SET_COLLISION_OBJECT, &args![wobble, object]);
}

// Typed from 00962de0
pub fn player_character_add_gun_wobble(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    e.with_stack(WOBBLE_FRAME_SIZE, |e, frame| {
        add_gun_wobble(e, this, frame.addr());
    });
}

fn add_gun_wobble(e: &mut Engine, this: Ptr<PlayerCharacter>, frame: u32) {
    let matrix = frame + WOBBLE_MATRIX;
    let base = frame + WOBBLE_BASE;
    let product = frame + WOBBLE_PRODUCT;
    let angles = frame + WOBBLE_ANGLES;
    let weapon = e.call(ACTOR_GET_CURRENT_WEAPON, &args![this]).u32();
    let mut node_name = 0u32;
    let mut weapon_type = 0u32;
    let mut scale = 0.0f32;
    let process = e.get(this, PlayerCharacter::pCurrentProcess).addr();
    if process != 0 && e.vcall(process, 0x454, &args![]).bool() {
        let animation = e.call(ACTOR_GET_ANIMATION, &args![this]).u32();
        let ranged = weapon != 0 && !e.call(WEAPON_IS_MELEE_TYPE, &args![weapon]).bool();
        if ranged {
            weapon_type = e.call(GET_BYTE_AT_F4, &args![weapon]).i32() as u32;
            let value = e.call(READ_FLOAT_AT_D0, &args![animation]).f32();
            let index = e.mem.u32(WOBBLE_INDEX_TABLE + weapon_type.wrapping_mul(4));
            node_name = e
                .call(GUN_WOBBLE_GET_MATRIX, &args![index, value, matrix])
                .u32();
        } else {
            node_name = DEFAULT_WOBBLE_NODE_NAME;
            e.mem.set_f32(frame + WOBBLE_OFFSET_X, 0.0);
            e.mem.set_f32(frame + WOBBLE_OFFSET_Y, 0.0);
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let root = e.call(PLAYER_GET_ROOT_NODE, &args![player, 0u32]).u32();
            let aim_node = e.call(FIND_NODE_BY_NAME, &args![root, AIM_NODE_NAME]).u32();
            if typed_call!(FAMILY, 0x00963730, fn_00963730(e, Ptr::new(player))).addr() != 0 {
                let limit: f32 = e.global(AIM_OFFSET_LIMIT);
                e.call(
                    CALCULATE_AIM_OFFSETS,
                    &args![
                        player,
                        0u32,
                        aim_node,
                        frame + WOBBLE_OFFSET_X,
                        frame + WOBBLE_OFFSET_Y,
                        0u32,
                        limit,
                        limit
                    ],
                );
            }
            // Both aim globals move towards the offsets by a fraction of the
            // frame time.
            for (global, offset) in [
                (AIM_GLOBAL_X, frame + WOBBLE_OFFSET_X),
                (AIM_GLOBAL_Y, frame + WOBBLE_OFFSET_Y),
            ] {
                let current = e.global::<f32>(global);
                let difference = f64::from(current) - f64::from(e.mem.f32(offset));
                let frame_time = e.call(READ_FLOAT_AT_C, &args![FRAME_TIME_OBJECT]).f64();
                let weighted = frame_time * difference;
                let rate = e.call(SETTING_FLOAT, &args![AIM_SMOOTHING_SETTING]).u32();
                let rate = e.mem.f32(rate);
                e.set_global(
                    global,
                    to_float(f64::from(current) - f64::from(rate) * weighted),
                );
            }
            let x = e.global::<f32>(AIM_GLOBAL_X);
            let z = e.global::<f32>(AIM_GLOBAL_Y);
            e.call(MATRIX_FROM_EULER, &args![matrix, x, 0.0f32, z]);
        }
    }
    if node_name != 0 {
        let cache = this.addr() + 0xd74 + weapon_type.wrapping_mul(4);
        let mut wobble = e.mem.u32(cache);
        if wobble == 0 {
            let model_root = e.call(ACTOR_MODEL_ROOT, &args![this]).u32();
            wobble = e
                .call(FIND_NODE_BY_NAME, &args![model_root, node_name])
                .u32();
            e.mem.set_u32(cache, wobble);
        }
        if wobble != 0 {
            let ranged = weapon != 0 && !e.call(WEAPON_IS_MELEE_TYPE, &args![weapon]).bool();
            scale = if ranged {
                e.call(WOBBLE_SCALE, &args![this, 2u32]).f32()
            } else {
                1.0
            };
            let state_flag = e.call(COMBAT_STATE, &args![this]).bool();
            if !state_flag {
                let factor = e.call(SETTING_FLOAT, &args![WOBBLE_SCALE_SETTING]).u32();
                scale = scaled(scale, e.mem.f32(factor));
            }
            let target: f32 = e.global(WOBBLE_SCALE_GLOBAL);
            let delta = to_float(f64::from(scale) - f64::from(target));
            let rate = e.call(SETTING_FLOAT, &args![WOBBLE_STEP_SETTING]).u32();
            let frame_time = e.call(READ_FLOAT_AT_C, &args![FRAME_TIME_OBJECT]).f64();
            let step = to_float(frame_time * f64::from(e.mem.f32(rate)));
            if delta != 0.0 {
                let magnitude = e.call(ABSOLUTE_FLOAT, &args![delta]).f64();
                let current: f32 = e.global(WOBBLE_SCALE_GLOBAL);
                if f64::from(step).partial_cmp(&magnitude) != Some(std::cmp::Ordering::Less) {
                    e.set_global(WOBBLE_SCALE_GLOBAL, scale);
                } else if delta > 0.0 {
                    if !state_flag {
                        let moved = to_float(f64::from(current) + f64::from(step));
                        e.set_global(WOBBLE_SCALE_GLOBAL, moved);
                        scale = moved;
                    } else {
                        e.set_global(WOBBLE_SCALE_GLOBAL, scale);
                    }
                } else {
                    let moved = to_float(f64::from(current) - f64::from(step));
                    e.set_global(WOBBLE_SCALE_GLOBAL, moved);
                    scale = moved;
                }
            }
            let collision = e.call(NODE_COLLISION_OBJECT, &args![wobble]).u32();
            if collision == 0 {
                attach_blend_collision_object(e, wobble, 0);
            } else {
                let casted = e
                    .call(NI_OBJECT_CAST, &args![TYPE_COLLISION_BASE, collision])
                    .u32();
                if casted != 0
                    && e.call(NI_OBJECT_CAST, &args![TYPE_BLEND_COLLISION, casted])
                        .u32()
                        == 0
                {
                    attach_blend_collision_object(e, wobble, casted);
                }
            }
            let collision = e.call(NODE_COLLISION_OBJECT, &args![wobble]).u32();
            let blend = e
                .call(NI_OBJECT_CAST, &args![TYPE_BLEND_COLLISION, collision])
                .u32();
            if blend != 0 {
                copy_matrix(e, IDENTITY_MATRIX, base);
                e.call(
                    MATRIX_TO_EULER,
                    &args![matrix, angles, angles + 4, angles + 8],
                );
                let x = scaled(e.mem.f32(angles), scale);
                let y = scaled(e.mem.f32(angles + 4), scale);
                let z = scaled(e.mem.f32(angles + 8), scale);
                e.call(MATRIX_FROM_EULER, &args![matrix, x, y, z]);
                let made = e.call(MATRIX_MULTIPLY, &args![base, product, matrix]).u32();
                copy_matrix(e, made, base);
                e.call(COLLISION_SET_ROTATION, &args![blend, base]);
            }
        }
    }
    copy_matrix(e, IDENTITY_MATRIX, WOBBLE_RESULT_MATRIX);
    let process = e.get(this, PlayerCharacter::pCurrentProcess).addr();
    if process == 0 || weapon == 0 || !e.vcall(process, 0x454, &args![]).bool() {
        return;
    }
    let weapon_type = e.call(GET_BYTE_AT_F4, &args![weapon]).i32() as u32;
    let mut index = e.mem.u32(WOBBLE_INDEX_TABLE + weapon_type.wrapping_mul(4));
    if e.call(ACTOR_GET_IRON_SIGHTS, &args![this]).bool() {
        let form_part = e.call(WEAPON_FORM_PART, &args![weapon]).u32();
        if e.call(WEAPON_PART_TEST, &args![form_part]).u32() != 0 {
            let flagged = e.call(WEAPON_FLAG_2000, &args![weapon]).bool();
            let clear = if flagged {
                let item = e.vcall(process, 0x148, &args![]).u32();
                e.with_stack(4, |e, out| {
                    e.call(ITEM_CHANGE_HAS_MOD_EFFECT, &args![item, 0xeu32, out])
                        .bool()
                })
            } else {
                true
            };
            if clear {
                index = 0;
            }
        }
    }
    let first_person = e.get(this, PlayerCharacter::p1stPersonAnimation).addr();
    let value = e.call(READ_FLOAT_AT_D0, &args![first_person]).f32();
    node_name = e
        .call(GUN_WOBBLE_GET_MATRIX, &args![index, value, matrix])
        .u32();
    if node_name == 0 {
        return;
    }
    if index == 0 {
        scale = e.call(WOBBLE_SCALE, &args![this, 0u32]).f32();
        let factor = e
            .call(SETTING_FLOAT, &args![FIRST_PERSON_SCALE_SETTING])
            .u32();
        scale = scaled(scale, e.mem.f32(factor));
        e.call(
            MATRIX_TO_EULER,
            &args![matrix, angles, angles + 4, angles + 8],
        );
        let a = scaled(e.mem.f32(angles), scale);
        e.call(ADD_CHARACTER_ANGLE, &args![this, a]);
        let c = scaled(e.mem.f32(angles + 8), scale);
        e.call(SET_CHARACTER_ANGLE, &args![this, c]);
        let x = scaled(e.mem.f32(angles), scale);
        let y = scaled(e.mem.f32(angles + 4), scale);
        let z = scaled(-e.mem.f32(angles + 8), scale);
        e.call(MATRIX_FROM_EULER, &args![WOBBLE_RESULT_MATRIX, z, y, x]);
    } else {
        let cache = this.addr() + 0xda4 + index.wrapping_mul(4);
        let mut wobble = e.mem.u32(cache);
        if wobble == 0 {
            let root = e.call(PLAYER_GET_ROOT_NODE, &args![this, 1u32]).u32();
            wobble = e.call(FIND_NODE_BY_NAME, &args![root, node_name]).u32();
            e.mem.set_u32(cache, wobble);
        }
        if wobble == 0 {
            return;
        }
        if e.call(NODE_COLLISION_OBJECT, &args![wobble]).u32() == 0 {
            attach_blend_collision_object(e, wobble, 0);
        }
        let collision = e.call(NODE_COLLISION_OBJECT, &args![wobble]).u32();
        let blend = e
            .call(NI_OBJECT_CAST, &args![TYPE_BLEND_COLLISION, collision])
            .u32();
        if blend == 0 {
            return;
        }
        e.call(
            MATRIX_TO_EULER,
            &args![matrix, angles, angles + 4, angles + 8],
        );
        let x = scaled(e.mem.f32(angles), scale);
        let y = scaled(e.mem.f32(angles + 4), scale);
        let z = scaled(e.mem.f32(angles + 8), scale);
        e.call(MATRIX_FROM_EULER, &args![WOBBLE_RESULT_MATRIX, x, y, z]);
        e.call(COLLISION_SET_ROTATION, &args![blend, WOBBLE_RESULT_MATRIX]);
        let x = scaled(e.mem.f32(angles), scale);
        let y = scaled(e.mem.f32(angles + 4), scale);
        let z = scaled(-e.mem.f32(angles + 8), scale);
        e.call(MATRIX_FROM_EULER, &args![WOBBLE_RESULT_MATRIX, z, y, x]);
    }
}

// Typed from 00963730
pub fn fn_00963730(e: &mut Engine, this: Ptr<PlayerCharacter>) -> Ptr {
    let actor = e.get(this, PlayerCharacter::pAutoAimActor);
    if actor.addr() != 0 && e.vcall(actor.addr(), 0x1d0, &args![]).u32() != 0 {
        actor
    } else {
        Ptr::new(0)
    }
}

fn perk_list(this: Ptr<PlayerCharacter>, companion: u8) -> u32 {
    this.addr() + if companion != 0 { 0xad4 } else { 0x87c }
}

fn find_perk_rank_data(e: &mut Engine, list: u32, perk: u32) -> u32 {
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let data = e.mem.u32(slot);
        if data != 0 && e.mem.u32(data) == perk {
            return data;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 00963790
pub fn fn_00963790(e: &mut Engine, this: Ptr<PlayerCharacter>, perk: u32, rank: u8, companion: u8) {
    if perk == 0 {
        return;
    }
    let list = perk_list(this, companion);
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let data = e.mem.u32(slot);
        if data != 0 && e.mem.u32(data) == perk {
            let old_rank = e.mem.u8(data + 4);
            if old_rank != rank {
                e.call(
                    PERK_RANK_CHANGED,
                    &args![
                        perk,
                        this,
                        u32::from(old_rank),
                        u32::from(rank),
                        u32::from(companion)
                    ],
                );
                e.mem.set_u8(data + 4, rank);
                if companion == 0 {
                    e.call(STATS_MENU_UPDATE, &args![]);
                }
            }
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let data = e.call(OPERATOR_NEW, &args![8u32]).u32();
    e.mem.set_u32(data, perk);
    e.mem.set_u8(data + 4, rank);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), data);
        if !e.call(LIST_CONTAINS, &args![list, cell]).bool() {
            e.call(LIST_APPEND, &args![list, cell]);
        }
    });
    e.call(
        PERK_RANK_CHANGED,
        &args![perk, this, 0u32, u32::from(rank), u32::from(companion)],
    );
    if companion == 0 {
        e.call(STATS_MENU_UPDATE, &args![]);
    }
    e.call(PLAYER_REFRESH, &args![this]);
}

// Typed from 00963900
pub fn fn_00963900(e: &mut Engine, this: Ptr<PlayerCharacter>, perk: u32, companion: u8) {
    if perk == 0 {
        return;
    }
    let list = perk_list(this, companion);
    let data = find_perk_rank_data(e, list, perk);
    if data == 0 {
        return;
    }
    e.call(PERK_REMOVED, &args![perk, this, u32::from(companion)]);
    list_remove_item(e, list, data);
    e.call(STATS_MENU_UPDATE, &args![]);
    e.call(PLAYER_REFRESH, &args![this]);
}

// Typed from 009639e0
pub fn fn_009639e0(e: &mut Engine, this: Ptr<PlayerCharacter>, perk: u32, companion: u8) -> u8 {
    let list = perk_list(this, companion);
    let data = find_perk_rank_data(e, list, perk);
    if data != 0 {
        e.mem.u8(data + 4)
    } else {
        0
    }
}

const PERK_ENTRY_LIST_COUNT: u8 = 0x4a;

fn perk_entry_type(e: &mut Engine, form: Ptr) -> Option<u8> {
    if form.addr() == 0 || e.vcall(form.addr(), 0x10, &args![]).u32() != 2 {
        return None;
    }
    let kind = e.call(PERK_ENTRY_TYPE, &args![form]).u8();
    (kind < PERK_ENTRY_LIST_COUNT).then_some(kind)
}

// Typed from 00963a50
pub fn fn_00963a50(e: &mut Engine, this: Ptr<PlayerCharacter>, form: Ptr, companion: u8) {
    let Some(kind) = perk_entry_type(e, form) else {
        return;
    };
    let list = this.addr() + u32::from(kind) * 8 + if companion != 0 { 0xadc } else { 0x884 };
    e.call(
        PERK_ENTRY_LIST_INSERT,
        &args![list, form, PERK_ENTRY_COMPARE],
    );
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let extra = e.call(ADD_44_TO_ADDRESS, &args![player]).u32();
    let container = e
        .call(EXTRA_LIST_GET_CONTAINER_CHANGES, &args![extra])
        .u32();
    typed_call!(FAMILY, 0x00963b00, fn_00963b00(e, Ptr::new(container)));
}

// Typed from 00963b00
pub fn fn_00963b00(e: &mut Engine, this: Ptr) {
    let value: f32 = e.global(CONTAINER_RESET_VALUE);
    e.mem.set_f32(this.addr() + 8, value);
}

// Typed from 00963b20
pub fn fn_00963b20(e: &mut Engine, this: Ptr<PlayerCharacter>, form: Ptr, companion: u8) {
    let Some(kind) = perk_entry_type(e, form) else {
        return;
    };
    let list = this.addr() + u32::from(kind) * 8 + if companion != 0 { 0xadc } else { 0x884 };
    list_remove_item(e, list, form.addr());
}

// Typed from 00963ba0
pub fn fn_00963ba0(_e: &mut Engine, this: Ptr<PlayerCharacter>, kind: u8, companion: u8) -> Ptr {
    if kind >= PERK_ENTRY_LIST_COUNT {
        return Ptr::new(0);
    }
    Ptr::new(this.addr() + u32::from(kind) * 8 + if companion != 0 { 0xadc } else { 0x884 })
}

// Typed from 00963ce0
pub fn fn_00963ce0(e: &mut Engine, this: Ptr<PlayerCharacter>, kind: u32) -> bool {
    let mut found = false;
    let mut node = e.get(this, PlayerCharacter::pListofActions).addr();
    while node != 0 && !found {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let action = e.mem.u32(slot);
        if action == 0 {
            break;
        }
        if e.mem.u32(action) == kind {
            found = true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    found
}

// Typed from 00963d60
pub fn fn_00963d60(e: &mut Engine, this: Ptr<PlayerCharacter>, object: u32) {
    if e.get(this, PlayerCharacter::pListofActions).addr() == 0 || object == 0 {
        return;
    }
    let mut node = e.get(this, PlayerCharacter::pListofActions).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let action = e.mem.u32(slot);
        if action == 0 {
            break;
        }
        if e.mem.u32(action + 8) == object {
            list_remove_item(e, node, action);
            e.call(OPERATOR_DELETE, &args![action]);
            node = e.get(this, PlayerCharacter::pListofActions).addr();
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

// Typed from 00963eb0
pub fn fn_00963eb0(e: &mut Engine, this: Ptr<PlayerCharacter>, kind: u32, timer: f32, object: u32) {
    let combat = e.with_stack(4, |e, out| {
        e.mem.set_u8(out.addr(), 0);
        e.call(PLAYER_IS_IN_COMBAT, &args![this, out]).bool()
    });
    if combat {
        return;
    }
    if e.get(this, PlayerCharacter::pListofActions).addr() == 0 {
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let list = if block != 0 {
            e.call(LIST_INIT, &args![block]).u32()
        } else {
            0
        };
        e.set(this, PlayerCharacter::pListofActions, Ptr::new(list));
    }
    let mut existing = 0u32;
    let mut node = e.get(this, PlayerCharacter::pListofActions).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 || existing != 0 {
            break;
        }
        let action = e.mem.u32(slot);
        if action != 0 && e.mem.u32(action) == kind {
            existing = action;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.get(this, PlayerCharacter::pListofActions).addr();
    if existing == 0 {
        let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
        existing = if block != 0 {
            e.call(PLAYER_ACTION_NEW, &args![block]).u32()
        } else {
            0
        };
    } else {
        list_remove_item(e, list, existing);
    }
    e.mem.set_u32(existing, kind);
    e.mem.set_f32(existing + 4, timer);
    if object != 0 {
        e.call(TES_OBJECT_REFR_SET_TARGETED, &args![object, 1u32]);
    }
    e.mem.set_u32(existing + 8, object);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), existing);
        e.call(LIST_APPEND, &args![list, cell]);
    });
}

const ACTOR_GET_IRON_SIGHTS: u32 = 0x008b_bc10;

const ADD_44_TO_ADDRESS: u32 = 0x005d_43c0;

const ADD_8C_TO_ADDRESS: u32 = 0x0045_bb80;

const CONTROL_QUERY: u32 = 0x00a2_4660;

const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;

const FORM_GET_TYPE: u32 = 0x0040_1170;

const GET_BYTE_AT_F4: u32 = 0x0044_6390;

const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;

const INTERFACE_GET_PIPBOY: u32 = 0x0070_5990;

const ITEM_CHANGE_HAS_MOD_EFFECT: u32 = 0x004b_d8d0;

const LIST_REMOVE: u32 = 0x0090_5330;

const MAGIC_TARGET_IS_SPELL_TARGET: u32 = 0x0082_2b90;

const PLAYER_GET_ROOT_NODE: u32 = 0x0095_0bb0;

const READ_FLOAT_AT_C: u32 = 0x0084_d030;

const SETTING_FLOAT_VALUE: u32 = 0x0045_0410;

const SMART_POINTER_ASSIGN: u32 = 0x0066_b0d0;

const VECTOR_LENGTH: u32 = 0x0045_7990;

const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;

const ZERO_DOUBLE: u32 = 0x0101_2060;

const ALLOCATE: u32 = 0x00aa_13e0;

const ABSOLUTE_FLOAT: u32 = 0x0040_8840;

const NODE_WORLD_TRANSFORM: u32 = 0x0046_1130;

const VECTOR_UNITIZE: u32 = 0x004a_0c10;

const TRANSFORM_POINT: u32 = 0x004b_4500;

const INPUT_STATE: u32 = 0x0087_7720;

const VATS_STATE: u32 = 0x011f_2250;

const MAIN_OBJECT_POINTER: u32 = 0x011d_ea0c;

const VATS_TARGET_POINTER: u32 = 0x011f_21cc;

const NOTES_LIST_OFFSET: u32 = 0x5e4;

const LIST_COUNT: u32 = 0x005a_e380;

const IMAGE_SPACE_INSTANCE_STOP: u32 = 0x0052_93f0;

const IMAGE_SPACE_DOF_TRIGGER: u32 = 0x0052_a150;

const IMAGE_SPACE_DRB_TRIGGER: u32 = 0x0052_a780;

const IMAGE_SPACE_INSTANCE_SET_ACTIVE: u32 = 0x005b_bd60;

const CLAMP_FLOAT_IN_PLACE: u32 = 0x0053_30e0;

const NI_POINT2_NEW: u32 = 0x0045_2dc0;

const IRON_SIGHTS_ACTIVE: u32 = 0x011f_9423;

const ACTOR_MOVER_NEW: u32 = 0x009e_9d00;

const ACTOR_MOVER_SET_FLAGS: u32 = 0x009e_a360;

const ANIMATION_HOLDER_GET_GROUP: u32 = 0x0043_01b0;

const FLAGS_TEST: u32 = 0x004f_d420;

const READ_FIELD_A0: u32 = 0x004f_d400;

const GET_BASE_FORM: u32 = 0x0041_81e0;

const READ_FIELD_68: u32 = 0x0069_ef80;

const BLEND_FLOATS: u32 = 0x009c_3f50;

const LOG_WARNING: u32 = 0x005b_5e40;

const STRING_NEW: u32 = 0x0040_37b0;

const STRING_DELETE: u32 = 0x0040_37d0;

const GET_LOCATION_NAME: u32 = 0x0040_8da0;

const STRING_FORMAT: u32 = 0x0040_6f60;

const SHOW_HUD_MESSAGE: u32 = 0x0070_3c00;

const NOTE_REMOVE_FROM_DISPLAY: u32 = 0x0070_4470;

const NOTE_FORMAT_SETTING: u32 = 0x011d_3ca0;

const NULL_NOTE_WARNING: u32 = 0x0108_b400;

const NOTE_ADDED_SOUND: u32 = 0x0108_4dd4;

const TYPE_BGS_TERMINAL: u32 = 0x0118_9ebc;

const TERMINAL_IS_HACKED: u32 = 0x0050_1870;

const TERMINAL_IS_UNLOCKED: u32 = 0x0050_1ae0;

const TERMINAL_IS_LOCKED_OUT: u32 = 0x0050_1990;

const TERMINAL_GET_RAW_DIFFICULTY: u32 = 0x0050_1a30;

const TERMINAL_IS_HACK_ELIGIBLE: u32 = 0x0050_1760;

const ACTOR_VALUE_GET_CLAMPED: u32 = 0x0066_ef50;

const ACTOR_VALUE_OWNER_OFFSET: u32 = 0xa4;

const FORM_MAP: u32 = 0x011c_54c0;

const MAP_FIRST_ENTRY: u32 = 0x004b_9ba0;

const MAP_NEXT_ENTRY: u32 = 0x006b_7f20;

const REFERENCE_REMOVE_EXTRA_50: u32 = 0x0050_1a10;

const WARNING_TIMER_SETTING: u32 = 0x011c_d5fc;

const NEAR_PLAYER_DATA_NEW: u32 = 0x0047_81b0;

const LIST_NEW: u32 = 0x0096_a2d0;

const LIST_REMOVE_NODE: u32 = 0x0063_f7b0;

const ACTOR_GET_DETECTION_LEVEL: u32 = 0x008a_0d10;

const ACTOR_LINE_OF_SIGHT: u32 = 0x0088_b880;

const ACTOR_GET_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;

const REFERENCE_GET_DISTANCE: u32 = 0x0057_23b0;

const CONVERSATION_GET_STARTER: u32 = 0x009e_e040;

const CONVERSATION_GET_TARGET: u32 = 0x008d_80e0;

const FLOAT_MAX: u32 = 0x0101_6970;

const CONVERSATION_DISTANCE: u32 = 0x0108_b468;

// Typed from 00964100
pub fn player_character_get_player_action(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    kind: u32,
) -> Ptr {
    let list = e.get(this, PlayerCharacter::pListofActions).addr();
    if list == 0 {
        return Ptr::new(0);
    }
    let mut found = 0;
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 || found != 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let action = e.mem.u32(slot);
        if action != 0 && e.mem.u32(action) == kind {
            found = action;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    Ptr::new(found)
}

// Typed from 00964190
pub fn fn_00964190(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let old = e.get(this, PlayerCharacter::pActorMover).addr();
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let block = e.call(OPERATOR_NEW, &args![0xa0u32]).u32();
    let mover = if block != 0 {
        e.call(ACTOR_MOVER_NEW, &args![block, this]).u32()
    } else {
        0
    };
    e.set(this, PlayerCharacter::pActorMover, Ptr::new(mover));
}

// Typed from 00965240
pub fn fn_00965240(e: &mut Engine, value: u8) {
    e.set_global(IRON_SIGHTS_ACTIVE, value);
}

// Typed from 00965250
pub fn fn_00965250(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr() + 0x28, x87_quiet(value));
}

// Typed from 00965580
pub fn fn_00965580(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr() + 0x38, x87_quiet(value));
}

// Typed from 009655a0
pub fn player_character_stop_iron_sights_image_space(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let instance = e.get(this, PlayerCharacter::pIronsightsDOFInstance);
    if !instance.is_null() {
        e.call(IMAGE_SPACE_INSTANCE_STOP, &args![instance]);
        e.set(this, PlayerCharacter::pIronsightsDOFInstance, Ptr::new(0));
    }
}

// Typed from 009655e0
pub fn fn_009655e0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let instance = e.get(this, PlayerCharacter::pVatsDOFInstance);
    if !instance.is_null() {
        e.call(IMAGE_SPACE_INSTANCE_STOP, &args![instance]);
        e.set(this, PlayerCharacter::pVatsDOFInstance, Ptr::new(0));
    }
}

// Typed from 00966980
pub fn fn_00966980(e: &mut Engine, this: Ptr) -> f32 {
    if e.call(FLAGS_TEST, &args![this, 0x20000u32]).bool() {
        1.0
    } else {
        e.mem.f32(this.addr() + 0x64)
    }
}

// Typed from 009669c0
pub fn fn_009669c0(e: &mut Engine, this: Ptr) -> f32 {
    let first = e.mem.f32(this.addr() + 0xcc);
    let second = e.mem.f32(this.addr() + 0xd0);
    let form = e.call(GET_BASE_FORM, &args![this]).u32();
    let strength = e.call(READ_FIELD_68, &args![form]).f32();
    e.call(BLEND_FLOATS, &args![strength, first, second]).f32()
}

// Typed from 00966a00
pub fn fn_00966a00(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr() + 0xd0, x87_quiet(value));
}

// Typed from 00966a20
pub fn fn_00966a20(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + 0xec)
}

// Typed from 00966a40
pub fn fn_00966a40(e: &mut Engine) -> f32 {
    e.global::<f32>(0x011f_1c00)
}

// Typed from 00966a50
pub fn fn_00966a50(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    e.call(LIST_COUNT, &args![this.addr() + NOTES_LIST_OFFSET])
        .u32()
}

// Typed from 00966a70
pub fn player_character_add_note(e: &mut Engine, this: Ptr<PlayerCharacter>, note: u32, show: u8) {
    e.with_stack(8, |e, string| {
        e.call(STRING_NEW, &args![string]);
        if note == 0 {
            e.call(LOG_WARNING, &args![NULL_NOTE_WARNING]);
            e.call(STRING_DELETE, &args![string]);
            return;
        }
        let list = this.addr() + NOTES_LIST_OFFSET;
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), note);
            if !e.call(LIST_CONTAINS, &args![list, cell]).bool() {
                e.call(LIST_APPEND, &args![list, cell]);
                // The seam at `0x00966AF9` (JIP LN NVSE's AddNote), a new note: words the note;
                // the answer is not used.
                if e.hook_users(engine_core::extend::Hook::AddNote) != 0 {
                    e.site(0x0096_6af9, &[note]);
                }
                let name = e.call(GET_LOCATION_NAME, &args![note + 0x48]).u32();
                let format = e.call(SETTING_STRING, &args![NOTE_FORMAT_SETTING]).u32();
                e.call(STRING_FORMAT, &args![string, format, name]);
                if show != 0 {
                    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
                    e.call(SHOW_HUD_MESSAGE, &args![text]);
                }
            }
        });
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        let duration: f32 = e.global(MESSAGE_DURATION);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, 0u32, NOTE_ADDED_SOUND, duration, 0u32],
        );
        e.call(STRING_DELETE, &args![string]);
    });
}

// Typed from 00966b80
pub fn fn_00966b80(e: &mut Engine, this: Ptr<PlayerCharacter>, note: u32) {
    e.call(NOTE_REMOVE_FROM_DISPLAY, &args![note]);
    list_remove_item(e, this.addr() + NOTES_LIST_OFFSET, note);
}

// Typed from 00966bb0
pub fn fn_00966bb0(e: &mut Engine, this: Ptr<PlayerCharacter>, index: u32) -> u32 {
    let mut node = this.addr() + NOTES_LIST_OFFSET;
    let mut position = 0u32;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        if position == index {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            return e.mem.u32(slot);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        position = position.wrapping_add(1);
    }
    0
}

// Typed from 00966c10
pub fn fn_00966c10(e: &mut Engine, this: Ptr<PlayerCharacter>, note: u32) -> bool {
    if note == 0 {
        return false;
    }
    let list = this.addr() + NOTES_LIST_OFFSET;
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), note);
        e.call(LIST_CONTAINS, &args![list, cell]).bool()
    })
}

// Typed from 00966c60
pub fn player_character_get_terminal_access(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    terminal: u32,
) -> u32 {
    let mut form = 0;
    if terminal != 0 && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, terminal)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, terminal));
        form = cast_to_form(e, base, TYPE_BGS_TERMINAL);
    }
    if form == 0 {
        return 4;
    }
    let note = e.call(READ_FIELD_A0, &args![form]).u32();
    if typed_call!(FAMILY, 0x00966c10, fn_00966c10(e, this, note)) {
        return 0;
    }
    if e.call(TERMINAL_IS_HACKED, &args![terminal]).bool()
        || e.call(TERMINAL_IS_UNLOCKED, &args![form, terminal]).bool()
    {
        return 1;
    }
    if e.call(TERMINAL_IS_LOCKED_OUT, &args![terminal]).bool()
        || e.call(TERMINAL_GET_RAW_DIFFICULTY, &args![form, terminal])
            .u32()
            == 5
    {
        return 2;
    }
    let owner = this.addr() + ACTOR_VALUE_OWNER_OFFSET;
    let skill = e
        .call(ACTOR_VALUE_GET_CLAMPED, &args![owner, 0x28u32])
        .f32();
    if e.call(TERMINAL_IS_HACK_ELIGIBLE, &args![form, terminal, skill])
        .bool()
    {
        3
    } else {
        4
    }
}

// Typed from 00966d70
pub fn fn_00966d70(e: &mut Engine, _unused_this: Ptr) {
    let map = e.global::<u32>(FORM_MAP);
    let first = e.call(MAP_FIRST_ENTRY, &args![map]).u32();
    e.with_stack(12, |e, cells| {
        let entry = cells.addr();
        let key = entry + 4;
        let value = entry + 8;
        e.mem.set_u32(entry, first);
        while e.mem.u32(entry) != 0 {
            e.mem.set_u32(value, 0);
            e.mem.set_u32(key, 0);
            e.call(MAP_NEXT_ENTRY, &args![map, entry, key, value]);
            let form = e.mem.u32(value);
            if form != 0 && e.call(FORM_GET_TYPE, &args![form]).u32() == 0x3a {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form));
                if e.call(FORM_GET_TYPE, &args![base]).u32() == 0x17 {
                    e.call(REFERENCE_REMOVE_EXTRA_50, &args![form]);
                }
            }
        }
    });
}

// Typed from 00966e00
pub fn fn_00966e00(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let count = e.get(this, PlayerCharacter::iNumberofStealWarnings);
    e.set(
        this,
        PlayerCharacter::iNumberofStealWarnings,
        count.wrapping_add(1),
    );
    let timer = e.get(this, PlayerCharacter::fStealWarningTimer);
    if f64::from(timer) == e.global::<f64>(DOUBLE_MINUS_ONE) {
        let value = setting_float(e, WARNING_TIMER_SETTING);
        e.set(this, PlayerCharacter::fStealWarningTimer, value);
    }
}

// Typed from 00966e50
pub fn fn_00966e50(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let count = e.get(this, PlayerCharacter::iNumberofPickpocketWarnings);
    e.set(
        this,
        PlayerCharacter::iNumberofPickpocketWarnings,
        count.wrapping_add(1),
    );
    let timer = e.get(this, PlayerCharacter::fPickPocketWarningTimer);
    if f64::from(timer) == e.global::<f64>(DOUBLE_MINUS_ONE) {
        let value = setting_float(e, WARNING_TIMER_SETTING);
        e.set(this, PlayerCharacter::fPickPocketWarningTimer, value);
    }
}

// Typed from 00966ea0
pub fn fn_00966ea0(e: &mut Engine, this: Ptr<PlayerCharacter>, mask: u32, set: u8) {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mover = e.mem.u32(player + 0x190);
    e.call(ACTOR_MOVER_SET_FLAGS, &args![mover, mask, u32::from(set)]);
    if mask & 0x400 != 0 {
        let animation = e.call(PLAYER_GET_ANIMATION, &args![this, 0u32]).u32();
        if animation != 0 {
            let holder = e.vcall(this.addr(), 0x1e4, &args![]).u32();
            let group = e
                .call(ANIMATION_HOLDER_GET_GROUP, &args![holder, 4u32])
                .u16();
            if e.call(ANIM_GROUP_GET_TYPE, &args![u32::from(group)]).u32() == 0x11 {
                let animation = e.call(PLAYER_GET_ANIMATION, &args![this, 0u32]).u32();
                e.call(ANIMATION_BLEND_OUT, &args![animation, 4u32, 0u32]);
            }
        }
    }
}

// Typed from 00966f20
pub fn fn_00966f20(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    hostile: u8,
    line_of_sight_only: u8,
) {
    let base = e.call(GET_BASE_FORM, &args![actor]).u32();
    if e.vcall(base + 0x30, 0x20, &args![]).bool() {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let entry = typed_call!(
        FAMILY,
        0x00967090,
        player_character_is_actor_perceived(e, this, actor)
    )
    .addr();
    if entry != 0 {
        e.mem.set_u8(entry + 5, line_of_sight_only);
        e.mem.set_u8(entry + 4, hostile);
        return;
    }
    if e.get(this, PlayerCharacter::pListofPercievedActors)
        .is_null()
    {
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let list = if block != 0 {
            e.call(LIST_NEW, &args![block]).u32()
        } else {
            0
        };
        e.set(
            this,
            PlayerCharacter::pListofPercievedActors,
            Ptr::new(list),
        );
    }
    let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
    let entry = if block != 0 {
        e.call(NEAR_PLAYER_DATA_NEW, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(entry, actor);
    e.mem.set_u8(entry + 4, hostile);
    e.mem.set_u8(entry + 5, line_of_sight_only);
    let list = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), entry);
        e.call(LIST_APPEND, &args![list, cell]);
    });
}

// Typed from 00967090
pub fn player_character_is_actor_perceived(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
) -> Ptr {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if e.mem.u32(entry) == actor {
            return Ptr::new(entry);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    Ptr::new(0)
}

// Typed from 009670f0
pub fn fn_009670f0(e: &mut Engine, this: Ptr<PlayerCharacter>, actor: u32) -> bool {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if e.mem.u32(entry) == actor {
            return e.mem.u8(entry + 5) == 0;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 00967160
pub fn player_character_is_player_detected_by_non_teammates(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    excluded: u32,
) -> bool {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        let actor = e.mem.u32(entry);
        if actor != 0
            && !e.call(ACTOR_GET_FORCE_NEXT_UPDATE, &args![actor]).bool()
            && actor != excluded
        {
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let line_of_sight = e
                .call(
                    ACTOR_LINE_OF_SIGHT,
                    &args![actor, 0u32, player, 1u32, 0u32, 0u32],
                )
                .u8();
            let level = e.with_stack(4, |e, cell| {
                e.mem.set_u8(cell.addr(), line_of_sight);
                e.call(
                    ACTOR_GET_DETECTION_LEVEL,
                    &args![actor, 0u32, player, cell, 0u32, 0u32, 0u32, 0u32],
                )
                .i32()
            });
            if level > 0 {
                return true;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 00967220
pub fn player_character_change_perceived_actor_hostile_status(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    hostile: u8,
) {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if e.mem.u32(entry) == actor {
            e.mem.set_u8(entry + 4, hostile);
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00967290
pub fn fn_00967290(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.get(this, PlayerCharacter::pListofPercievedActors)
        .is_null()
    {
        return;
    }
    loop {
        let list = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
        if list == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let entry = e.mem.u32(slot);
        e.call(OPERATOR_DELETE, &args![entry]);
        let list = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
        e.call(LIST_REMOVE_NODE, &args![list]);
    }
    let list = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
    e.set(this, PlayerCharacter::pListofPercievedActors, Ptr::new(0));
}

// Typed from 00967350
pub fn player_character_remove_perceived_actor(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
) {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if e.mem.u32(entry) == actor {
            e.call(OPERATOR_DELETE, &args![entry]);
            e.call(LIST_REMOVE_NODE, &args![node]);
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00967700
pub fn fn_00967700(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x160) != 0 || e.mem.u8(this.addr() + 0x161) != 0
}

// Typed from 00967730
pub fn player_character_check_for_closes_conversation(
    e: &mut Engine,
    _this: Ptr<PlayerCharacter>,
    first: u32,
    second: u32,
    conversation: u32,
) {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut distance = e
        .call(REFERENCE_GET_DISTANCE, &args![first, player, 0u32, 0u32])
        .f32();
    let second_distance = e
        .call(REFERENCE_GET_DISTANCE, &args![second, player, 0u32, 0u32])
        .f32();
    if distance > second_distance {
        distance = second_distance;
    }
    let mut closest: f32 = e.global(FLOAT_MAX);
    let current = e.mem.u32(player + 0x208);
    if current != 0 {
        if e.call(CONVERSATION_GET_STARTER, &args![current]).u32() != 0 {
            let starter = e.call(CONVERSATION_GET_STARTER, &args![current]).u32();
            closest = e
                .call(REFERENCE_GET_DISTANCE, &args![starter, player, 0u32, 0u32])
                .f32();
        }
        if e.call(CONVERSATION_GET_TARGET, &args![current]).u32() != 0 {
            let target = e.call(CONVERSATION_GET_TARGET, &args![current]).u32();
            let target_distance = e
                .call(REFERENCE_GET_DISTANCE, &args![target, player, 0u32, 0u32])
                .f32();
            if closest > target_distance {
                closest = target_distance;
            }
        }
    }
    if second == player || first == player {
        e.mem.set_u32(player + 0x208, 0);
    } else {
        let current = e.mem.u32(player + 0x208);
        let limit: f64 = e.global(CONVERSATION_DISTANCE);
        if (current == 0 && f64::from(distance) <= limit) || (current != 0 && distance <= closest) {
            e.mem.set_u32(player + 0x208, conversation);
        }
    }
}

const AUDIO_INSTANCE: u32 = 0x0045_3a70;

const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;

const IRONSIGHTS_DOF_SETTING_A: u32 = 0x011c_fd70;

const IRONSIGHTS_DOF_SETTING_B: u32 = 0x011c_f8c8;

const IRONSIGHTS_DOF_LIMIT_SETTING: u32 = 0x011c_e6b4;

const IRONSIGHTS_DOF_VALUE_SETTING: u32 = 0x011c_e4d4;

const IRONSIGHTS_DOF_RATE_SETTING: u32 = 0x011c_edf4;

const VATS_DOF_STRENGTH_SETTING: u32 = 0x011c_fe20;

const VATS_DRB_SETTING_A: u32 = 0x011c_f38c;

const VATS_DRB_SETTING_B: u32 = 0x011c_ec04;

const VATS_DRB_LIMIT_SETTING: u32 = 0x011c_fcc8;

const VATS_DOF_LIMIT_SETTING: u32 = 0x011c_e924;

const VATS_BLEND_RATE_SETTING: u32 = 0x011c_f4f8;

const VATS_DRB_POINT_SCALE: u32 = 0x0101_6248;

const MENU_BUTTON_HOLD_SETTING: u32 = 0x011c_d098;

const MENU_MODE_BUTTON_FIRED: u32 = 0x011e_0d70;

const PIPBOY_IS_ACTIVE: u32 = 0x0050_7d80;

const PIPBOY_SHOW_LIGHT_EFFECT: u32 = 0x007f_a310;

const MAGIC_TARGET_DISPEL: u32 = 0x0082_4400;

const GET_LIGHT_TARGET_OWNER: u32 = 0x0093_ccd0;

const PLAYER_HAS_CONTROL_BITS: u32 = 0x005a_03f0;

const PIPBOY_LIGHT_ON_SOUND: u32 = 0x0108_b444;

const PIPBOY_LIGHT_OFF_SOUND: u32 = 0x0108_b454;

fn approach_image_space(
    e: &mut Engine,
    current: f32,
    target: f32,
    rate_setting: u32,
    limit: f32,
) -> f32 {
    let rate = setting_float(e, rate_setting);
    let per_second = 1.0 / f64::from(rate);
    let frame = e.call(READ_FLOAT_AT_C, &args![FRAME_TIME_OBJECT]).f32();
    let step = to_float(f64::from(frame) * per_second);
    let moved = if current < target {
        to_float(f64::from(current) + f64::from(step))
    } else {
        to_float(f64::from(current) - f64::from(step))
    };
    e.with_stack(4, |e, cell| {
        e.mem.set_f32(cell.addr(), moved);
        e.call(CLAMP_FLOAT_IN_PLACE, &args![cell, 0.0f32, limit]);
        e.mem.f32(cell.addr())
    })
}

// Typed from 009650a0
pub fn player_character_update_image_space_ironsights(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.get(this, PlayerCharacter::pIronsightsDOFInstance)
        .is_null()
    {
        let first = setting_float(e, IRONSIGHTS_DOF_SETTING_A);
        let second = setting_float(e, IRONSIGHTS_DOF_SETTING_B);
        let instance = e
            .call(
                IMAGE_SPACE_DOF_TRIGGER,
                &args![second, first, 4u32, 0.0f32, 0.0f32, 0.0f32],
            )
            .u32();
        e.set(
            this,
            PlayerCharacter::pIronsightsDOFInstance,
            Ptr::new(instance),
        );
        if instance != 0 {
            e.call(IMAGE_SPACE_INSTANCE_SET_ACTIVE, &args![instance, 1u32]);
        }
    }
    let limit = setting_float(e, IRONSIGHTS_DOF_LIMIT_SETTING);
    let mut target = 0.0f32;
    let instance = e.get(this, PlayerCharacter::pIronsightsDOFInstance);
    let mut current = e.call(READ_FLOAT_AT_C, &args![instance]).f32();
    if e.call(ACTOR_GET_IRON_SIGHTS, &args![this]).bool()
        && e.get(this, PlayerCharacter::b3rdPerson) == 0
    {
        setting_float(e, IRONSIGHTS_DOF_VALUE_SETTING);
        target = setting_float(e, IRONSIGHTS_DOF_LIMIT_SETTING);
        typed_call!(FAMILY, 0x00965240, fn_00965240(e, 1));
    } else {
        typed_call!(FAMILY, 0x00965240, fn_00965240(e, 0));
    }
    if current != target {
        current = approach_image_space(e, current, target, IRONSIGHTS_DOF_RATE_SETTING, limit);
    }
    let instance = e.get(this, PlayerCharacter::pIronsightsDOFInstance);
    e.call(SET_FLOAT_AT_C, &args![instance, current]);
    let value = e
        .call(SETTING_FLOAT_VALUE, &args![IRONSIGHTS_DOF_VALUE_SETTING])
        .f32();
    let instance = e.get(this, PlayerCharacter::pIronsightsDOFInstance);
    typed_call!(FAMILY, 0x00965250, fn_00965250(e, instance, value));
}

// Typed from 00965270
pub fn player_character_update_image_space_vats(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let mut fade = 0.0f32;
    if e.get(this, PlayerCharacter::pVatsDOFInstance).is_null() {
        let strength = setting_float(e, VATS_DOF_STRENGTH_SETTING);
        let instance = e
            .call(
                IMAGE_SPACE_DOF_TRIGGER,
                &args![fade, strength, 0u32, 0.0f32, 0.0f32, 0.0f32],
            )
            .u32();
        e.set(this, PlayerCharacter::pVatsDOFInstance, Ptr::new(instance));
        if instance != 0 {
            e.call(IMAGE_SPACE_INSTANCE_SET_ACTIVE, &args![instance, 1u32]);
        }
    }
    if e.get(this, PlayerCharacter::pVatsDRBInstance).is_null() {
        let scale: f32 = e.global(VATS_DRB_POINT_SCALE);

        let instance = e.with_stack(8, |e, point| {
            e.call(NI_POINT2_NEW, &args![point, scale, scale]);
            let at_cf38c = setting_float(e, VATS_DRB_SETTING_A);
            let at_cec04 = setting_float(e, VATS_DRB_SETTING_B);
            let strength = setting_float(e, VATS_DOF_STRENGTH_SETTING);
            e.call(
                IMAGE_SPACE_DRB_TRIGGER,
                &args![
                    fade, strength, 0u32, 0.0f32, at_cec04, at_cf38c, 0.0f32, 0.0f32, point, 0.0f32
                ],
            )
            .u32()
        });
        e.set(this, PlayerCharacter::pVatsDRBInstance, Ptr::new(instance));
        if instance != 0 {
            e.call(IMAGE_SPACE_INSTANCE_SET_ACTIVE, &args![instance, 1u32]);
        }
    }
    let drb_limit = setting_float(e, VATS_DRB_LIMIT_SETTING);
    let dof_limit = setting_float(e, VATS_DOF_LIMIT_SETTING);
    let mut dof_target = 0.0f32;
    let mut drb_target = 0.0f32;
    let dof_instance = e.get(this, PlayerCharacter::pVatsDOFInstance);
    let mut dof_current = e.call(READ_FLOAT_AT_C, &args![dof_instance]).f32();
    let drb_instance = e.get(this, PlayerCharacter::pVatsDRBInstance);
    let mut drb_current = e.call(READ_FLOAT_AT_C, &args![drb_instance]).f32();
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE));
    let in_mode =
        mode == 2 || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE)) == 3;
    let target_object = e.global::<u32>(VATS_TARGET_POINTER);
    if in_mode && target_object != 0 {
        drb_target = drb_limit;
        dof_target = dof_limit;
        let own = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let other = e.with_stack(12, |e, difference| {
            let position = e.vcall(target_object, 0x1f4, &args![]).u32();
            let result = e
                .call(VECTOR_SUBTRACT, &args![position, difference, own])
                .u32();
            e.call(VECTOR_LENGTH, &args![result]).f32()
        });
        fade = other;
    }
    if dof_current != dof_target {
        dof_current = approach_image_space(
            e,
            dof_current,
            dof_target,
            VATS_BLEND_RATE_SETTING,
            dof_limit,
        );
    }
    if drb_current != drb_target {
        drb_current = approach_image_space(
            e,
            drb_current,
            drb_target,
            VATS_BLEND_RATE_SETTING,
            drb_limit,
        );
    }
    let dof_instance = e.get(this, PlayerCharacter::pVatsDOFInstance);
    e.call(SET_FLOAT_AT_C, &args![dof_instance, dof_current]);
    let dof_instance = e.get(this, PlayerCharacter::pVatsDOFInstance);
    e.call(SET_FLOAT_AT_20, &args![dof_instance, fade]);
    let drb_instance = e.get(this, PlayerCharacter::pVatsDRBInstance);
    e.call(SET_FLOAT_AT_C, &args![drb_instance, drb_current]);
    let drb_instance = e.get(this, PlayerCharacter::pVatsDRBInstance);
    typed_call!(FAMILY, 0x00965580, fn_00965580(e, drb_instance, fade));
}

fn play_ui_sound(e: &mut Engine, name: u32) {
    e.with_stack(SOUND_HANDLE_SIZE, |e, handle| {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let found = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        e.call(SOUND_HANDLE_PLAY, &args![found, 0u32]);
        e.call(EMPTY_DESTRUCTOR, &args![handle]);
    });
}

fn show_pipboy_light_effect(e: &mut Engine, a: u32, b: u32, c: u32) {
    let pipboy = e.call(INTERFACE_GET_PIPBOY, &args![]).u32();
    e.call(PIPBOY_SHOW_LIGHT_EFFECT, &args![pipboy, a, b, c]);
}

fn light_target(e: &mut Engine) -> u32 {
    let owner = e.call(GET_LIGHT_TARGET_OWNER, &args![]).u32();
    if owner != 0 {
        owner + 0x18
    } else {
        0
    }
}

// Typed from 009673d0
pub fn player_character_update_menu_mode_button(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    delta: f32,
) {
    let owner = e.global::<u32>(MAIN_OBJECT_POINTER);
    let controls = e.call(INPUT_STATE, &args![owner]).u32();
    let magic_target = this.addr() + MAGIC_TARGET_OFFSET;
    let mut clicked = false;
    if e.global::<u8>(MENU_MODE_BUTTON_FIRED) == 0
        && e.call(CONTROL_QUERY, &args![controls, 0xeu32, 2u32]).u32() != 0
    {
        let threshold = setting_float(e, MENU_BUTTON_HOLD_SETTING);
        let timer = e.get(this, PlayerCharacter::fMenuModeButtonTimer);
        if threshold > timer {
            e.set(this, PlayerCharacter::bMenuModeButtonClicked, 1);
            clicked = true;
        }
    }
    if !clicked {
        let down = e.call(CONTROL_QUERY, &args![controls, 0xeu32, 1u32]).u32() != 0
            || e.call(CONTROL_QUERY, &args![controls, 0xeu32, 0u32]).u32() != 0;
        if !down {
            e.set(this, PlayerCharacter::bMenuModeButtonClicked, 0);
            e.set(this, PlayerCharacter::fMenuModeButtonTimer, 0.0);
            e.set_global(MENU_MODE_BUTTON_FIRED, 0u8);
        } else {
            let timer = e.get(this, PlayerCharacter::fMenuModeButtonTimer);
            let timer = to_float(f64::from(timer) + f64::from(delta));
            e.set(this, PlayerCharacter::fMenuModeButtonTimer, timer);
            if e.global::<u8>(MENU_MODE_BUTTON_FIRED) == 0 {
                let pipboy = e.call(INTERFACE_GET_PIPBOY, &args![]).u32();
                if e.call(PIPBOY_IS_ACTIVE, &args![pipboy]).u32() != 0 {
                    let threshold = setting_float(e, MENU_BUTTON_HOLD_SETTING);
                    let timer = e.get(this, PlayerCharacter::fMenuModeButtonTimer);
                    if threshold < timer {
                        let target = light_target(e);
                        if e.call(
                            MAGIC_TARGET_IS_SPELL_TARGET,
                            &args![magic_target, target, 1u32],
                        )
                        .bool()
                        {
                            show_pipboy_light_effect(e, 1, 0, 1);
                            show_pipboy_light_effect(e, 0, 0, 1);
                            play_ui_sound(e, PIPBOY_LIGHT_OFF_SOUND);
                            let target = light_target(e);
                            e.call(
                                MAGIC_TARGET_DISPEL,
                                &args![magic_target, target, 0u32, 0u32],
                            );
                        } else if !e
                            .call(
                                PLAYER_HAS_CONTROL_BITS,
                                &args![e.global::<u32>(PLAYER_CHARACTER), 4u32],
                            )
                            .bool()
                        {
                            show_pipboy_light_effect(e, 1, 1, 1);
                            show_pipboy_light_effect(e, 0, 1, 1);
                            play_ui_sound(e, PIPBOY_LIGHT_ON_SOUND);
                            let caster = e.call(GET_LIGHT_TARGET_OWNER, &args![]).u32();
                            e.vcall(this.addr() + MAGIC_CASTER_OFFSET, 0, &args![caster, 0u32]);
                        }
                        e.set_global(MENU_MODE_BUTTON_FIRED, 1u8);
                    }
                }
            }
        }
    }
    let pipboy = e.call(INTERFACE_GET_PIPBOY, &args![]).u32();
    if typed_call!(FAMILY, 0x00967700, fn_00967700(e, Ptr::new(pipboy))) {
        let pipboy = e.call(INTERFACE_GET_PIPBOY, &args![]).u32();
        if e.call(PIPBOY_IS_ACTIVE, &args![pipboy]).u32() == 0 {
            show_pipboy_light_effect(e, 1, 0, 1);
            show_pipboy_light_effect(e, 0, 0, 1);
            let target = light_target(e);
            e.call(
                MAGIC_TARGET_DISPEL,
                &args![magic_target, target, 0u32, 0u32],
            );
        }
    }
}

const SET_FLOAT_AT_C: u32 = 0x0063_f790;

const SET_FLOAT_AT_20: u32 = 0x0069_3d50;

const MOBILE_OBJECT_GET_LOOKING: u32 = 0x0093_1d70;

fn copy_words(e: &mut Engine, source: u32, destination: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(source + word * 4);
        e.mem.set_u32(destination + word * 4, value);
    }
}

const ZERO_VECTOR: u32 = 0x011f_426c;

const VATS_CURRENT_ACTION: u32 = 0x009c_71c0;

const WEAPON_IRONSIGHTS_FLAG: u32 = 0x004a_d010;

const BODY_PART_AT_INDEX: u32 = 0x005e_5130;

const BODY_PART_NODE_NAME: u32 = 0x0043_b230;

const NODE_GET_POSITION: u32 = 0x0062_bfb0;

const ACTOR_VATS_RECORD: u32 = 0x008d_8b80;

const ROTATE_VECTOR: u32 = 0x0052_4c40;

const VECTOR_NOT_EQUAL: u32 = 0x0043_9090;

const RANDOM_FLOAT: u32 = 0x0047_6b70;

const SQUARE_ROOT: u32 = 0x0045_79e0;

const COSINE: u32 = 0x004e_4470;

const SINE: u32 = 0x004e_44b0;

const ACTOR_PITCH: u32 = 0x004e_4600;

const MATRIX_INVERSE: u32 = 0x004b_45b0;

const VECTOR_HEADING: u32 = 0x004b_13c0;

const ARC_TANGENT: u32 = 0x004b_1460;

const ARC_SINE: u32 = 0x004b_5530;

const FLOAT_SQUARE_ROOT: u32 = 0x0040_19b0;

const PROJECTILE_PROJECTED_POINT: u32 = 0x009a_8f00;

const PROJECTILE_LINE_OF_SIGHT: u32 = 0x009a_6e90;

const ACTOR_AIM_PITCH: u32 = 0x009a_7d50;

const MATRIX_READ_COLUMN: u32 = 0x0043_9f50;

const WEAPON_PROJECTILE_COUNT: u32 = 0x0052_5b20;

const AIM_LIMIT_THIRD_PERSON: u32 = 0x0052_4d10;

const VATS_JITTER_UPPER_SETTING: u32 = 0x011c_f438;

const VATS_JITTER_LOWER_SETTING: u32 = 0x011c_f0bc;

const AIM_LIMIT_NO_WEAPON_SETTING: u32 = 0x011c_e90c;

const AIM_LIMIT_VATS_SETTING: u32 = 0x011c_fc20;

const AIM_LIMIT_THIRD_PERSON_SETTING: u32 = 0x011c_e780;

const AIM_LIMIT_DEFAULT_SETTING: u32 = 0x011c_faf8;

const MULTI_PROJECTILE_SPREAD_SETTING: u32 = 0x011c_f9b0;

const VATS_JITTER_LIMIT_SETTING: u32 = 0x011c_fd10;

const FLOAT_MIN_DOUBLE: u32 = 0x0107_7e90;

const NEGATIVE_PI_DOUBLE: u32 = 0x0101_ff58;

const TWO_PI_DOUBLE: u32 = 0x0101_ff48;

const PI_DOUBLE: u32 = 0x0101_ff40;

const PITCH_LIMIT_DOUBLE: u32 = 0x0108_b3f8;

const PITCH_LIMIT_FLOAT: u32 = 0x0108_a7f8;

const NEGATIVE_PITCH_LIMIT_DOUBLE: u32 = 0x0108_a7f0;

const NEGATIVE_PITCH_LIMIT_FLOAT: u32 = 0x0108_a7ec;

const DEGREES_TO_RADIANS: u32 = 0x0102_3128;

const SCALE_ONE_AND_A_QUARTER: u32 = 0x0102_1798;

const STEP_FRACTION: u32 = 0x0107_2758;

const AIM_LIFT: u32 = 0x0102_0758;

const DEFAULT_BOUND_RADIUS: u32 = 0x0101_e57c;

const TWO_PI_FLOAT: u32 = 0x0101_ff50;

const WEAPON_NODE_NAME: u32 = 0x0101_3be8;

fn wrap_angle(e: &mut Engine, angle: f32) -> f32 {
    let low: f64 = e.global(NEGATIVE_PI_DOUBLE);
    let turn: f64 = e.global(TWO_PI_DOUBLE);
    let mut angle = angle;
    while f64::from(angle) < low {
        angle = to_float(f64::from(angle) + turn);
    }
    let high: f64 = e.global(PI_DOUBLE);
    while f64::from(angle) > high {
        angle = to_float(f64::from(angle) - turn);
    }
    angle
}

fn clamp_pitch(e: &mut Engine, pitch: f32) -> f32 {
    let mut pitch = pitch;
    let high: f64 = e.global(PITCH_LIMIT_DOUBLE);
    if f64::from(pitch) > high {
        pitch = e.global(PITCH_LIMIT_FLOAT);
    }
    let low: f64 = e.global(NEGATIVE_PITCH_LIMIT_DOUBLE);
    if f64::from(pitch) < low {
        pitch = e.global(NEGATIVE_PITCH_LIMIT_FLOAT);
    }
    pitch
}

fn clamp_symmetric(value: f32, limit: f32) -> f32 {
    if limit < value {
        limit
    } else if value < -limit {
        -limit
    } else {
        value
    }
}

const AIM_OFFSETS_FRAME: u32 = 0x240;

const AIM_OFFSETS_EBP: u32 = 0x220;

// Typed from 00965620
#[allow(clippy::too_many_arguments)]
pub fn fn_00965620(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    aim_node: u32,
    heading: Ptr,
    pitch: Ptr,
    origin_override: u32,
    default_heading: f32,
    default_pitch: f32,
) {
    e.with_stack(AIM_OFFSETS_FRAME, |e, block| {
        let frame = Frame {
            ebp: block.addr() + AIM_OFFSETS_EBP,
        };
        aim_offsets_in_frame(
            e,
            frame,
            this,
            actor,
            aim_node,
            heading.addr(),
            pitch.addr(),
            origin_override,
            default_heading,
            default_pitch,
        );
    });
}

fn current_weapon(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    e.call(ACTOR_GET_CURRENT_WEAPON, &args![this]).u32()
}

fn current_weapon_is_melee(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let weapon = current_weapon(e, this);
    e.call(WEAPON_IS_MELEE_TYPE, &args![weapon]).bool()
}

#[allow(clippy::too_many_arguments)]
fn aim_offsets_in_frame(
    e: &mut Engine,
    f: Frame,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    aim_node: u32,
    heading_out: u32,
    pitch_out: u32,
    origin_override: u32,
    default_heading: f32,
    default_pitch: f32,
) {
    let vec_v = f.at(0xffff_ffdc);
    let vec_s = f.at(0xffff_ffe8);
    let vec_w = f.at(0xffff_ffc8);
    let vec_z = f.at(0xffff_ffa4);
    let vec_d = f.at(0xffff_ff44);
    let matrix_m = f.at(0xffff_ff64);
    let player = e.global::<u32>(PLAYER_CHARACTER);
    copy_words(e, ZERO_VECTOR, vec_v, 3);
    let vats_action = e.call(VATS_CURRENT_ACTION, &args![VATS_STATE]).u32();
    let mut in_vats_target = false;
    let mut node = 0u32;
    let source = if origin_override != 0 {
        origin_override
    } else if aim_node != 0 {
        e.call(ADD_8C_TO_ADDRESS, &args![aim_node]).u32()
    } else {
        ZERO_VECTOR
    };
    copy_words(e, source, vec_s, 3);
    if e.call(ACTOR_GET_IRON_SIGHTS, &args![this]).bool()
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE)) == 0
        && current_weapon(e, this) != 0
    {
        let weapon = current_weapon(e, this);
        if e.call(WEAPON_FLAG_2000, &args![weapon]).bool() {
            let process = e.get(this, PlayerCharacter::pCurrentProcess).addr();
            if process != 0 && e.vcall(process, 0x148, &args![]).u32() != 0 {
                let item = e.vcall(process, 0x148, &args![]).u32();
                if e.call(ITEM_CHANGE_HAS_MOD, &args![item, 0xeu32]).bool() {
                    return;
                }
            }
        }
        let weapon = current_weapon(e, this);
        if e.call(WEAPON_IRONSIGHTS_FLAG, &args![weapon]).bool() {
            let weapon = current_weapon(e, this);
            if !e.call(WEAPON_FLAG_2000, &args![weapon]).bool() {
                return;
            }
        }
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_STATE)) == 4
        && vats_action != 0
        && e.mem.u32(vats_action + 0xc) != 0
    {
        in_vats_target = true;
        let target = e.mem.u32(vats_action + 0xc);
        node = e.vcall(target, 0x1d0, &args![]).u32();
    }
    let mut jitter_heading = 0.0f32;
    let mut jitter_pitch = 0.0f32;
    let ranged = aim_node != 0 && current_weapon(e, this) != 0 && !current_weapon_is_melee(e, this);
    if !ranged {
        // No node, no weapon or a melee weapon: the offset to the player's
        // targeted actor or to the stored bullet aim point.
        let targeted = typed_call!(FAMILY, 0x00963730, fn_00963730(e, this)).addr();
        if targeted != 0 {
            let targeted = typed_call!(FAMILY, 0x00963730, fn_00963730(e, this)).addr();
            let root = e.call(PLAYER_GET_ROOT_NODE, &args![this, 0u32]).u32();
            let root_bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
            let root_bound = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, root_bound));
            let target_node = e.vcall(targeted, 0x1d0, &args![]).u32();
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, target_node));
            let bound = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
            let difference = e
                .call(
                    VECTOR_SUBTRACT,
                    &args![bound, f.at(0xffff_fee0), root_bound],
                )
                .u32();
            copy_words(e, difference, vec_v, 3);
        } else if e
            .call(VECTOR_NOT_EQUAL, &args![this.addr() + 0xd30, ZERO_VECTOR])
            .bool()
        {
            let root = e.call(PLAYER_GET_ROOT_NODE, &args![this, 0u32]).u32();
            let root_bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
            let root_bound = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, root_bound));
            let difference = e
                .call(
                    VECTOR_SUBTRACT,
                    &args![this.addr() + 0xd30, f.at(0xffff_fed4), root_bound],
                )
                .u32();
            copy_words(e, difference, vec_v, 3);
        }
    } else if in_vats_target {
        let target = e.mem.u32(vats_action + 0xc);
        if e.vcall(target, 0x100, &args![]).bool()
            && (actor == 0 || e.call(FORM_GET_TYPE, &args![actor]).u32() != 0x3e)
        {
            let reference = e.mem.u32(vats_action + 0xc);
            let base = e.call(GET_BASE_FORM, &args![reference]).u32();
            let parts = e.vcall(base, 0x180, &args![]).u32();
            if parts != 0 {
                let index = e.mem.u32(vats_action + 0x10);
                let part = e.call(BODY_PART_AT_INDEX, &args![parts, index]).u32();
                if part != 0 || index == 0xffff_ffff {
                    let name = if index == 0xffff_ffff {
                        WEAPON_NODE_NAME
                    } else {
                        e.call(BODY_PART_NODE_NAME, &args![part]).u32()
                    };
                    let model = e.vcall(reference, 0x1d0, &args![]).u32();
                    let found = e.call(FIND_NODE_BY_NAME, &args![model, name]).u32();
                    if found != 0 {
                        node = found;
                    }
                }
            }
        }
        if node == 0 {
            return;
        }
        let centre = e.call(ADD_8C_TO_ADDRESS, &args![node]).u32();
        copy_words(e, centre, vec_w, 3);
        if e.mem.u8(vats_action + 4) != 0 {
            e.vcall(node, 0xc, &args![]);
            copy_words(e, ZERO_VECTOR, vec_z, 3);
            if actor == 0 || e.call(FORM_GET_TYPE, &args![actor]).u32() != 0x3e {
                let point = e
                    .call(NODE_GET_POSITION, &args![f.at(0xffff_fec8), node])
                    .u32();
                copy_words(e, point, vec_z, 3);
            }
            if actor != 0 && e.call(ACTOR_VATS_RECORD, &args![actor]).u32() != 0 {
                let record = e.call(ACTOR_VATS_RECORD, &args![actor]).u32();
                let target = e.mem.u32(vats_action + 0xc);
                e.mem.set_u32(record, target);
                e.call(SMART_POINTER_ASSIGN, &args![record + 4, node]);
                copy_words(e, vec_z, record + 8, 3);
            }
            let matrix = e.call(NODE_WORLD_TRANSFORM, &args![node]).u32();
            let rotated = e
                .call(ROTATE_VECTOR, &args![matrix, f.at(0xffff_febc), vec_z])
                .u32();
            copy_words(e, rotated, vec_w, 3);
        } else {
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
            let radius = e.call(READ_FLOAT_AT_C, &args![bound]).f64();
            let position = if radius == 0.0 {
                e.call(ADD_8C_TO_ADDRESS, &args![node]).u32()
            } else {
                let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound))
            };
            copy_words(e, position, vec_w, 3);
        }
        let difference = e
            .call(VECTOR_SUBTRACT, &args![vec_w, f.at(0xffff_feac), vec_s])
            .u32();
        copy_words(e, difference, vec_v, 3);
        if e.mem.u8(vats_action + 4) == 0 {
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
            let mut radius = e.call(READ_FLOAT_AT_C, &args![bound]).f32();
            if f64::from(radius) == 0.0 {
                radius = e.global(DEFAULT_BOUND_RADIUS);
            }
            let upper = setting_float(e, VATS_JITTER_UPPER_SETTING);
            let lower = setting_float(e, VATS_JITTER_LOWER_SETTING);
            let random = e.call(RANDOM_FLOAT, &args![lower, upper]).f64();
            let radius = to_float(random * f64::from(radius));
            let length = e.call(VECTOR_LENGTH, &args![vec_v]).f32();
            let squares = to_float(
                f64::from(radius) * f64::from(radius) + f64::from(length) * f64::from(length),
            );
            let hypotenuse = e.call(SQUARE_ROOT, &args![squares]).f32();
            let tau: f32 = e.global(TWO_PI_FLOAT);
            let angle = e.call(RANDOM_FLOAT, &args![0.0f32, tau]).f32();
            let cosine = e.call(COSINE, &args![angle]).f64();
            jitter_heading = to_float(cosine * (f64::from(radius) / f64::from(hypotenuse)));
            let sine = e.call(SINE, &args![angle]).f64();
            jitter_pitch = to_float(sine * (f64::from(radius) / f64::from(hypotenuse)));
        }
    } else {
        let targeted = typed_call!(FAMILY, 0x00963730, fn_00963730(e, this)).addr();
        if targeted != 0 {
            let targeted = typed_call!(FAMILY, 0x00963730, fn_00963730(e, this)).addr();
            let target_node = e.vcall(targeted, 0x1d0, &args![]).u32();
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, target_node));
            let bound = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
            let difference = e
                .call(VECTOR_SUBTRACT, &args![bound, f.at(0xffff_fea0), vec_s])
                .u32();
            copy_words(e, difference, vec_v, 3);
        } else if aim_node != 0
            && e.call(VECTOR_NOT_EQUAL, &args![this.addr() + 0xd30, ZERO_VECTOR])
                .bool()
        {
            let difference = e
                .call(
                    VECTOR_SUBTRACT,
                    &args![this.addr() + 0xd30, f.at(0xffff_fe94), vec_s],
                )
                .u32();
            copy_words(e, difference, vec_v, 3);
        }
    }
    let minimum: f64 = e.global(FLOAT_MIN_DOUBLE);
    let use_angles = actor != 0
        || (f64::from(default_pitch) != minimum && f64::from(default_heading) != minimum);
    if !e.call(VECTOR_NOT_EQUAL, &args![vec_v, ZERO_VECTOR]).bool() {
        return;
    }
    copy_words(e, vec_v, vec_d, 3);
    e.call(VECTOR_UNITIZE, &args![vec_d]);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_m));
    if !use_angles {
        let matrix = if aim_node != 0 {
            e.call(NODE_WORLD_TRANSFORM, &args![aim_node]).u32()
        } else {
            let root = e.call(PLAYER_GET_ROOT_NODE, &args![this, 0u32]).u32();
            e.call(NODE_WORLD_TRANSFORM, &args![root]).u32()
        };
        copy_words(e, matrix, matrix_m, 9);
        let inverse = e
            .call(MATRIX_INVERSE, &args![matrix_m, f.at(0xffff_fe70)])
            .u32();
        let local = e
            .call(TRANSFORM_POINT, &args![inverse, f.at(0xffff_fe64), vec_d])
            .u32();
        copy_words(e, local, vec_d, 3);
        if !in_vats_target {
            let global = e
                .call(
                    TRANSFORM_POINT,
                    &args![WOBBLE_RESULT_MATRIX, f.at(0xffff_fe58), vec_d],
                )
                .u32();
            copy_words(e, global, vec_d, 3);
        }
    }
    let direction_y = e.mem.f32(vec_d + 4);
    let mut heading_raw: f32;
    let mut pitch_raw: f32;
    if f64::from(direction_y) == 0.0 {
        heading_raw = 0.0;
        pitch_raw = 0.0;
    } else {
        let mut special = false;
        if in_vats_target && actor != 0 {
            let base = e.call(GET_BASE_FORM, &args![actor]).u32();
            special = typed_call!(FAMILY, 0x00966980, fn_00966980(e, Ptr::new(base))) > 0.0;
        }
        if special {
            if e.call(FORM_GET_TYPE, &args![actor]).u32() == 0x3e {
                find_clear_shot(e, f, actor, vats_action);
            }
            if use_angles {
                heading_raw = e.call(VECTOR_HEADING, &args![vec_d]).f32();
                let reference = aim_pitch(e, actor, vec_v);
                pitch_raw = to_float(-reference);
            } else {
                let ratio = to_float(f64::from(e.mem.f32(vec_d)) / f64::from(direction_y));
                heading_raw = e.call(ARC_TANGENT, &args![ratio]).f32();
                let reference = aim_pitch(e, actor, vec_v);
                let current = e.mem.f32(pitch_out);
                pitch_raw = to_float(-reference - f64::from(current));
            }
        } else {
            if use_angles {
                heading_raw = e.call(VECTOR_HEADING, &args![vec_d]).f32();
            } else {
                let ratio = to_float(f64::from(e.mem.f32(vec_d)) / f64::from(direction_y));
                heading_raw = e.call(ARC_TANGENT, &args![ratio]).f32();
            }
            let z = e.mem.f32(vec_d + 8);
            pitch_raw = -e.call(ARC_SINE, &args![z]).f32();
        }
    }
    let mut heading_delta: f32;
    let mut pitch_delta: f32;
    if use_angles {
        heading_raw = wrap_angle(e, heading_raw);
        pitch_raw = clamp_pitch(e, pitch_raw);
        let reference_heading = if actor != 0 {
            e.vcall(actor, 0x2bc, &args![0u32]).f32()
        } else {
            default_heading
        };
        let reference_pitch = if actor != 0 {
            e.call(MOBILE_OBJECT_GET_LOOKING, &args![actor]).f32()
        } else {
            default_pitch
        };
        let reference_heading = wrap_angle(e, reference_heading);
        let reference_pitch = clamp_pitch(e, reference_pitch);
        heading_delta = to_float(f64::from(heading_raw) - f64::from(reference_heading));
        pitch_delta = to_float(f64::from(pitch_raw) - f64::from(reference_pitch));
    } else {
        heading_delta = heading_raw;
        pitch_delta = pitch_raw;
    }
    heading_delta = wrap_angle(e, heading_delta);
    if current_weapon(e, this) == 0 || current_weapon_is_melee(e, this) {
        if f64::from(heading_delta) < 0.0 {
            heading_delta = 0.0;
        }
        pitch_delta = 0.0;
    }
    let weapon_missing_or_melee = current_weapon(e, this) == 0 || current_weapon_is_melee(e, this);
    let mut limit = if weapon_missing_or_melee {
        setting_float(e, AIM_LIMIT_NO_WEAPON_SETTING)
    } else if in_vats_target {
        setting_float(e, AIM_LIMIT_VATS_SETTING)
    } else if e.call(AIM_LIMIT_THIRD_PERSON, &args![this]).bool() {
        setting_float(e, AIM_LIMIT_THIRD_PERSON_SETTING)
    } else {
        setting_float(e, AIM_LIMIT_DEFAULT_SETTING)
    };
    let degrees: f64 = e.global(DEGREES_TO_RADIANS);
    limit = to_float(f64::from(limit) * degrees);
    heading_delta = clamp_symmetric(heading_delta, limit);
    pitch_delta = clamp_symmetric(pitch_delta, limit);
    let weapon = current_weapon(e, this);
    if use_angles {
        let mut has_mod = 0u8;
        let process = e.get(this, PlayerCharacter::pCurrentProcess).addr();
        if e.vcall(process, 0x148, &args![]).u32() != 0 {
            let item = e.vcall(process, 0x148, &args![]).u32();
            has_mod = e.call(ITEM_CHANGE_HAS_MOD, &args![item, 0xcu32]).u8();
        }
        if !in_vats_target {
            let column = f.at(0xffff_fef8);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, column));
            e.call(
                MATRIX_READ_COLUMN,
                &args![WOBBLE_RESULT_MATRIX, 1u32, column],
            );
            let angle = e.call(VECTOR_HEADING, &args![column]).f64();
            heading_delta = to_float(angle + f64::from(heading_delta));
            let z = e.mem.f32(f.at(0xffff_ff00));
            let arc = e.call(ARC_SINE, &args![z]).f64();
            pitch_delta = to_float(-arc + f64::from(pitch_delta));
            let heading_extra = if actor != 0 {
                typed_call!(FAMILY, 0x00966a20, fn_00966a20(e, Ptr::new(actor)))
            } else {
                0.0
            };
            heading_delta = to_float(f64::from(heading_delta) + f64::from(heading_extra));
            let pitch_extra = if actor != 0 {
                e.call(ACTOR_PITCH, &args![actor]).f32()
            } else {
                0.0
            };
            pitch_delta = to_float(f64::from(pitch_delta) + f64::from(pitch_extra));
        } else if weapon != 0 {
            let projectiles = e
                .call(
                    WEAPON_PROJECTILE_COUNT,
                    &args![weapon, u32::from(has_mod), 0u32, player],
                )
                .u8();
            if projectiles > 1 {
                let heading_extra = if actor != 0 {
                    typed_call!(FAMILY, 0x00966a20, fn_00966a20(e, Ptr::new(actor)))
                } else {
                    0.0
                };
                let spread = setting_float(e, MULTI_PROJECTILE_SPREAD_SETTING);
                heading_delta = to_float(
                    f64::from(spread) * f64::from(heading_extra) + f64::from(heading_delta),
                );
                let pitch_extra = if actor != 0 {
                    e.call(ACTOR_PITCH, &args![actor]).f32()
                } else {
                    0.0
                };
                let spread = setting_float(e, MULTI_PROJECTILE_SPREAD_SETTING);
                pitch_delta =
                    to_float(f64::from(spread) * f64::from(pitch_extra) + f64::from(pitch_delta));
            }
        }
    }
    if in_vats_target && e.mem.u8(vats_action + 4) == 0 {
        let degrees: f64 = e.global(DEGREES_TO_RADIANS);
        let jitter_limit =
            to_float(f64::from(setting_float(e, VATS_JITTER_LIMIT_SETTING)) * degrees);
        jitter_heading = clamp_symmetric(jitter_heading, jitter_limit);
        jitter_pitch = clamp_symmetric(jitter_pitch, jitter_limit);
        heading_delta = to_float(f64::from(heading_delta) + f64::from(jitter_heading));
        pitch_delta = to_float(f64::from(pitch_delta) + f64::from(jitter_pitch));
    }
    let sum = to_float(f64::from(e.mem.f32(heading_out)) + f64::from(heading_delta));
    let sum = wrap_angle(e, sum);
    e.mem.set_f32(heading_out, sum);
    let sum = to_float(f64::from(e.mem.f32(pitch_out)) + f64::from(pitch_delta));
    let sum = clamp_pitch(e, sum);
    e.mem.set_f32(pitch_out, sum);
}

fn aim_pitch(e: &mut Engine, actor: u32, vector: u32) -> f64 {
    let x = e.mem.u32(vector);
    let y = e.mem.u32(vector + 4);
    let z = e.mem.u32(vector + 8);
    e.call(ACTOR_AIM_PITCH, &args![actor, x, y, z, 0.0f32, 0u32])
        .f64()
}

fn find_clear_shot(e: &mut Engine, f: Frame, actor: u32, vats_action: u32) {
    let vec_v = f.at(0xffff_ffdc);
    let vec_s = f.at(0xffff_ffe8);
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let length = e.call(VECTOR_LENGTH, &args![vec_v]).f64();
    let scale = typed_call!(FAMILY, 0x00966a40, fn_00966a40(e));
    let scaled = to_float(f64::from(scale) * length);
    let start = e.call(FLOAT_SQUARE_ROOT, &args![scaled]).f32();
    let reach = typed_call!(FAMILY, 0x009669c0, fn_009669c0(e, Ptr::new(actor)));
    let end = to_float(f64::from(reach) * e.global::<f64>(SCALE_ONE_AND_A_QUARTER));
    let mut found = 0.0f32;
    let mut pass = 1i32;
    while f64::from(found) == 0.0 && pass < 2 {
        let mut step = start;
        while f64::from(found) == 0.0 && end >= step {
            let lift: f64 = e.global(AIM_LIFT);
            let z = e.mem.f32(vec_v + 8);
            e.mem.set_f32(vec_v + 8, to_float(f64::from(z) + lift));
            let multiplier = typed_call!(FAMILY, 0x00966a40, fn_00966a40(e));
            let zero = [
                e.mem.u32(ZERO_VECTOR),
                e.mem.u32(ZERO_VECTOR + 4),
                e.mem.u32(ZERO_VECTOR + 8),
            ];
            let sum = e
                .call(VECTOR_ADD, &args![vec_v, f.at(0xffff_fe4c), vec_s])
                .u32();
            let sum_words = [e.mem.u32(sum), e.mem.u32(sum + 4), e.mem.u32(sum + 8)];
            let origin = [e.mem.u32(vec_s), e.mem.u32(vec_s + 4), e.mem.u32(vec_s + 8)];
            let projected = f.at(0xffff_ff18);
            e.call(
                PROJECTILE_PROJECTED_POINT,
                &args![
                    projected,
                    origin[0],
                    origin[1],
                    origin[2],
                    sum_words[0],
                    sum_words[1],
                    sum_words[2],
                    zero[0],
                    zero[1],
                    zero[2],
                    step,
                    multiplier,
                    0u32
                ],
            );
            let hit = f.at(0xffff_ff14);
            e.mem.set_u32(hit, 0);
            let point = [
                e.mem.u32(projected),
                e.mem.u32(projected + 4),
                e.mem.u32(projected + 8),
            ];
            let origin = [e.mem.u32(vec_s), e.mem.u32(vec_s + 4), e.mem.u32(vec_s + 8)];
            let base = e.call(GET_BASE_FORM, &args![actor]).u32();
            let clear = e
                .call(
                    PROJECTILE_LINE_OF_SIGHT,
                    &args![
                        player, base, step, origin[0], origin[1], origin[2], point[0], point[1],
                        point[2], 0u32, hit, 0u32
                    ],
                )
                .bool();
            let target = e.mem.u32(vats_action + 0xc);
            if !clear || e.mem.u32(hit) == target {
                let reach = typed_call!(FAMILY, 0x009669c0, fn_009669c0(e, Ptr::new(actor)));
                found = to_float(f64::from(step) / f64::from(reach));
            }
            let fraction: f64 = e.global(STEP_FRACTION);
            step = to_float((f64::from(end) - f64::from(start)) * fraction + f64::from(step));
        }
        pass += 1;
    }
    if f64::from(found) != 0.0 {
        let distance = e.call(READ_FLOAT_AT_D0, &args![actor]).f64();
        let value = to_float(distance * f64::from(found));
        typed_call!(FAMILY, 0x00966a00, fn_00966a00(e, Ptr::new(actor), value));
    }
}
