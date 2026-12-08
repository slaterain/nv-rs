//! `BSFaceGenNiNode` (fgJ): the head node every face hangs under. Its constructor, destructor, clone
//! and member copy, the small getters and setters of its flags and base rotation, its viewer strings,
//! the skin fix that points a head's bones at the skeleton, and the per-frame hooks
//! (`UpdateDownwardPass`, `UpdateTransformAndBounds` and `OnVisible`) with `UpdateMorphing`, which
//! updates the animation data and runs the morph pass ([`super::apply`]) for a head in view.
//!
//! Fields as the code reads them (Xbox PDB names, 0xf0 bytes on PC): `spAnimationData` (+0xac, an
//! `NiPointer`), `BaseRotation` (+0xb0, nine words), `bForceBaseMorph` (+0xd4), the fixed normals
//! byte (+0xd5), `bAnimationUpdate` (+0xd6), the rotation-set byte (+0xd7),
//! `bApplyRotationToParent` (+0xd8), `fLastTime` (+0xdc), two more flags (+0xe0, +0xe1),
//! `bIAmInDialogue` (+0xe2), `bForceMorphUpdates` (+0xe4), `pActor` (+0xe8) and
//! `bCycleFaceGenCoord` (+0xec).
//!
//! Three of these bodies are shared by identical code with other classes (`00439920`, `0097ce70`,
//! `009a0240`): they read and write their offset whatever the object is.
//!
//! Floats: the frame time's scale and the distance limits are done with the exe's x87 arithmetic at
//! the running thread's precision ([`engine_core::x87`]), as both threads run the node's update; the
//! copies of `fLastTime` and the -1.0 are `FLD`/`FSTP` pairs (a signalling NaN quieted).

use super::{apply, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The fields.
const ANIMATION_DATA: u32 = 0xac;
const BASE_ROTATION: u32 = 0xb0;
const FORCE_BASE_MORPH: u32 = 0xd4;
const FIXED_NORMALS: u32 = 0xd5;
const ANIMATION_UPDATE: u32 = 0xd6;
const ROTATION_SET: u32 = 0xd7;
const APPLY_ROTATION_TO_PARENT: u32 = 0xd8;
const LAST_TIME: u32 = 0xdc;
const IN_DIALOGUE: u32 = 0xe2;
const FORCE_MORPH_UPDATES: u32 = 0xe4;
const ACTOR: u32 = 0xe8;
const CYCLE_FACEGEN_COORD: u32 = 0xec;
/// The class's vtable, RTTI record and size.
const VTABLE: u32 = 0x0106_60dc;
const RTTI: u32 = 0x011d_5bf8;
const OBJECT_SIZE: u32 = 0xf0;
/// The node's slots: `GetAnimationData` (+0x100, the class's own `006629f0`), the one
/// `SetBaseRotation` gives a stack buffer (+0x108) and the one `CreateClone` gives the cloning
/// process (+0x68).
const SLOT_GET_ANIMATION_DATA: u32 = 0x100;
const OWN_GET_ANIMATION_DATA: u32 = 0x0066_29f0;
const SLOT_0108: u32 = 0x108;
const SLOT_0068: u32 = 0x68;
/// The animation data's slots `UpdateMorphing` calls: the test (+0xd4), the "updating" test
/// (+0xcc), the plain update (+0xc8), the update's start (+0xd0) and the timed update (+0x128).
const SLOT_DATA_D4: u32 = 0xd4;
const SLOT_DATA_CC: u32 = 0xcc;
const SLOT_DATA_C8: u32 = 0xc8;
const SLOT_DATA_D0: u32 = 0xd0;
const SLOT_DATA_128: u32 = 0x128;
/// The animation data's updated byte (`006639f0`, `00663a10`).
const DATA_UPDATED: u32 = 0x189;
/// The process's slots: speaking (+0x678), the high-process test (+0x78) and the dialogue target
/// (+0xa8).
const SLOT_PROCESS_678: u32 = 0x678;
const SLOT_PROCESS_78: u32 = 0x78;
const SLOT_PROCESS_A8: u32 = 0xa8;
/// `NiPointer`'s assign (`0066b0d0`) and destroy (`0045cec0`), `NiNode`'s constructor and
/// destructor bodies (`00a5ecb0`, `00a5e930`), the animation-data pointer's constructor
/// (`00633c90`), the Gamebryo allocator and sized delete (`00aa13e0`, `00aa1460`).
const POINTER_SET: u32 = 0x0066_b0d0;
const POINTER_DESTROY: u32 = 0x0045_cec0;
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_NODE_DESTROY: u32 = 0x00a5_e930;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
/// The float -1.0 (`01012054`) and the nine default rotation words (`011a9448`).
const MINUS_ONE: u32 = 0x0101_2054;
const DEFAULT_ROTATION: u32 = 0x011a_9448;
/// The setting's float (`00450410`), the two distance settings (`011d5b28`, `011d5b34`), the
/// camera holder (`011d59ec`) with its position getter (`0045bb80`) and the fallback position
/// (`011f426c`).
const SETTING_REAL: u32 = 0x0045_0410;
const SETTING_FAR: u32 = 0x011d_5b28;
const SETTING_NEAR: u32 = 0x011d_5b34;
const CAMERA_HOLDER: u32 = 0x011d_59ec;
const WORLD_TRANSLATE: u32 = 0x0045_bb80;
const DEFAULT_POSITION: u32 = 0x011f_426c;
/// The morph context's cursor constructor (`00534550`).
const CURSOR_CONSTRUCT: u32 = 0x0053_4550;
/// A bool setting's address (`00408d60`), a float setting's (`00403e20`); the settings read here.
const SETTING_BYTE: u32 = 0x0040_8d60;
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_DISTANCE_SWITCH: u32 = 0x011d_5a5c;
const SETTING_NO_HEAD_TRACKING: u32 = 0x011d_f6d0;
const SETTING_TIME_SCALE: u32 = 0x011c_5724;
/// The timer (`011f6394`): its paused byte (+0x1d) and frame time (`0084d030`).
const TIMER: u32 = 0x011f_6394;
const TIMER_PAUSED: u32 = 0x1d;
const FRAME_TIME: u32 = 0x0084_d030;
/// The points' difference (`00439ef0`) and length (`00457990`), the byte at +0xe0 of a node
/// (`008d8660`, folded) and the distance switch (`00653e50`).
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const BYTE_AT_E0: u32 = 0x008d_8660;
const DISTANCE_SWITCH: u32 = 0x0065_3e50;
/// The 10.0 the limits are widened by (float, `01017b78`) and the 0.0 the frame time is compared
/// with (double, `01012060`).
const TEN: u32 = 0x0101_7b78;
const ZERO: u32 = 0x0101_2060;
/// `NiAVObject`'s culled test (`00456610`), the node's tests (`009d7c60`, `004f0140`), its parent
/// (`009611e0`), the eye tracking (`0064be40`), the process lists' test (`0096e7d0` on
/// `011e0e80`), the player (`011dea3c`), the actor's process type (`00931850`), the facegen
/// coordinate cycle (`00652510`), `Interface::IsInMenuMode` (`00702360`).
const IS_APP_CULLED: u32 = 0x0045_6610;
const NODE_TEST_9D7C60: u32 = 0x009d_7c60;
const NODE_TEST_4F0140: u32 = 0x004f_0140;
const PARENT: u32 = 0x0096_11e0;
const EYE_TRACKING: u32 = 0x0064_be40;
const PROCESS_LISTS_TEST: u32 = 0x0096_e7d0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PLAYER: u32 = 0x011d_ea3c;
const CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
const CYCLE_COORDINATE: u32 = 0x0065_2510;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// `NiNode::UpdateDownwardPass`, `UpdateTransformAndBounds` and `OnVisible`, and the accumulator's
/// `StartGroupingAlphas` and `StopGroupingAlphas`.
const NI_NODE_UPDATE_DOWNWARD_PASS: u32 = 0x00a5_dd70;
const NI_NODE_UPDATE_TRANSFORM_AND_BOUNDS: u32 = 0x00a5_e0b0;
const NI_NODE_ON_VISIBLE: u32 = 0x00a5_dbe0;
const START_GROUPING_ALPHAS: u32 = 0x00b6_3500;
const STOP_GROUPING_ALPHAS: u32 = 0x00b6_3090;
/// The skin fix's callees: the node's children (`0043b480`, `0043b4a0`), a child's geometry (slot
/// +0x1c), its skin instance (`0043fad0`), the skin data (`005585e0`), its bone count
/// (`008041a0`), the bones (`00825c00`), a bone's name (`00413f40`) and its text (`0043b1b0`), the
/// root's lookup by name (slot +0x9c), the bone's set (`004adda0`), the skin's root (`00437730`)
/// and the debug message (`005b5e40`) with `"MODELS: Could not find bone \"%s\" for the head
/// node."`.
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
const SLOT_GEOMETRY: u32 = 0x1c;
const SKIN_INSTANCE: u32 = 0x0043_fad0;
const SKIN_DATA: u32 = 0x0055_85e0;
const BONE_COUNT: u32 = 0x0080_41a0;
const BONES: u32 = 0x0082_5c00;
const BONE_NAME: u32 = 0x0041_3f40;
const NAME_TEXT: u32 = 0x0043_b1b0;
const SLOT_FIND_BY_NAME: u32 = 0x9c;
const SET_BONE: u32 = 0x004a_dda0;
const SET_ROOT: u32 = 0x0043_7730;
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const NO_BONE_MESSAGE: u32 = 0x0106_631c;
/// The rotation's apply (`0043fa80`), the members' copies (`00a5dc80` for `NiNode`, `006e5cc0`
/// for the pointer).
const APPLY_ROTATION: u32 = 0x0043_fa80;
const NI_NODE_COPY_MEMBERS: u32 = 0x00a5_dc80;
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// The viewer strings' callees: `NiNode::GetViewerStrings` (`00a5ea70`), `NiGetViewerString`
/// (`00a7d330`) and its float form (`00a7d550`), the array's add (`0096a610`), `operator new`
/// (`00401000`) and the formatted print (`00406d00`).
const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const STRINGS_ADD: u32 = 0x0096_a610;
const OPERATOR_NEW: u32 = 0x0040_1000;
const PRINT: u32 = 0x0040_6d00;
/// `"true"`, `"false"`, the flags' formats with their offsets, and the other lines' formats
/// (`"fLastTime = %0.3f"`, `"pActor = %08X"`, `"pActor->iFormID = %08X"`,
/// `"spAnimationData = %08X"`).
const TRUE_TEXT: u32 = 0x0102_fd2c;
const FALSE_TEXT: u32 = 0x0102_fd24;
const VIEWER_FLAGS: [(u32, u32); 8] = [
    (0xd4, 0x0106_6304),
    (0xd5, 0x0106_62f0),
    (0xd6, 0x0106_62d8),
    (0xd7, 0x0106_62c0),
    (0xd8, 0x0106_62a4),
    (0xe0, 0x0106_628c),
    (0xe1, 0x0106_6270),
    (0xe2, 0x0106_625c),
];
const LAST_TIME_FORMAT: u32 = 0x0106_6248;
const ACTOR_FORMAT: u32 = 0x0106_6238;
const ACTOR_FORM_ID_FORMAT: u32 = 0x0106_6220;
const ANIMATION_DATA_FORMAT: u32 = 0x0106_6208;
/// `FLT_MAX` as a double (`010231b0`): an unset animation value. The animation data's value slots
/// (+0x94 expressions, +0xa4 phonemes) and the names (`005dd830`, `005dd840`, `005dd850`).
const UNSET: u32 = 0x0102_31b0;
const SLOT_EXPRESSION_VALUE: u32 = 0x94;
const SLOT_PHONEME_VALUE: u32 = 0xa4;
const EXPRESSION_NAME: u32 = 0x005d_d830;
const MODIFIER_NAME: u32 = 0x005d_d840;
const PHONEME_NAME: u32 = 0x005d_d850;

/// The address of field `offset` of `this`.
#[inline(always)]
fn at(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// The node's animation data (slot +0x100), the class's own getter direct.
#[inline(always)]
fn animation_data(e: &mut Engine, node: u32) -> u32 {
    if crate::slot_target(e, node, SLOT_GET_ANIMATION_DATA) == OWN_GET_ANIMATION_DATA {
        typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, Ptr::new(node))
        )
    } else {
        e.vcall(node, SLOT_GET_ANIMATION_DATA, &[]).u32()
    }
}

/// The value of a bool setting (`00408d60` gives its address).
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let address = e.call(SETTING_BYTE, &args![setting]).u32();
    e.mem.u8(address)
}

// Typed from 006628c0
/// `BSFaceGenNiNode`'s constructor (`thiscall`, no words): the `NiNode` part (`00a5ecb0` with 0),
/// the vtable, `spAnimationData` constructed (`00633c90` with 0), the rotation's point constructor
/// on +0xb0 (`006815c0`, its answer unused), the flags +0xd4..+0xd8 as 0, 0, 1, 1, 0, -1.0 in
/// `fLastTime`, +0xe0 and +0xe1 cleared, `spAnimationData` assigned null (`0066b0d0`), the nine
/// default rotation words (`011a9448`) at +0xb0, and +0xe2, `pActor` and +0xec cleared. Answers
/// `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_NODE_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(POINTER_CONSTRUCT, &args![at(this, ANIMATION_DATA), 0u32]);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at(this, BASE_ROTATION))
    );
    e.mem.set_u8(at(this, FIXED_NORMALS), 0);
    e.mem.set_u8(at(this, FORCE_BASE_MORPH), 0);
    e.mem.set_u8(at(this, ANIMATION_UPDATE), 1);
    e.mem.set_u8(at(this, ROTATION_SET), 1);
    e.mem.set_u8(at(this, APPLY_ROTATION_TO_PARENT), 0);
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(at(this, LAST_TIME), minus_one);
    e.mem.set_u8(at(this, 0xe0), 0);
    e.mem.set_u8(at(this, 0xe1), 0);
    e.call(POINTER_SET, &args![at(this, ANIMATION_DATA), 0u32]);
    for k in 0..9u32 {
        let word = e.mem.u32(DEFAULT_ROTATION.wrapping_add(4 * k));
        e.mem.set_u32(at(this, BASE_ROTATION + 4 * k), word);
    }
    e.mem.set_u8(at(this, IN_DIALOGUE), 0);
    e.mem.set_u32(at(this, ACTOR), 0);
    e.mem.set_u8(at(this, CYCLE_FACEGEN_COORD), 0);
    this
}

// Typed from 00662ac0
/// `BSFaceGenNiNode::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: flags): the
/// destructor body (`00662b00`), then the sized delete of 0xf0 bytes when bit 0 of `flags` is set.
/// Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_2b00, destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, OBJECT_SIZE]);
    }
    this
}

// Typed from 00662b00
/// `BSFaceGenNiNode`'s destructor body (`thiscall`): the vtable, `pActor` cleared,
/// `spAnimationData` destroyed (`0045cec0`), then the `NiNode` destructor body (`00a5e930`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(at(this, ACTOR), 0);
    e.call(POINTER_DESTROY, &args![at(this, ANIMATION_DATA)]);
    e.call(NI_NODE_DESTROY, &args![this]);
}

// Typed from 006629e0
/// `BSFaceGenNiNode::GetRTTI` (`thiscall`, no words): the class's RTTI record, `011d5bf8`.
pub fn rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 00439920
/// `BSFaceGenNiNode::SetAnimationData` (Xbox PDB; `thiscall`, one word; a folded body that other
/// classes share): assigns the `NiPointer` at +0xac (`0066b0d0`).
pub fn set_animation_data(e: &mut Engine, this: Ptr, data: u32) {
    e.call(POINTER_SET, &args![at(this, ANIMATION_DATA), data]);
}

// Typed from 00662a10
/// `BSFaceGenNiNode::GetBaseRotation` (Xbox PDB; `thiscall`, one word: the result): the nine words
/// of the base rotation (+0xb0) copied to `result`. Answers `result`.
pub fn get_base_rotation(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    for k in 0..9u32 {
        let word = e.mem.u32(at(this, BASE_ROTATION + 4 * k));
        e.mem.set_u32(result.wrapping_add(4 * k), word);
    }
    result
}

// Typed from 00662b70
/// `BSFaceGenNiNode::SetBaseRotation` (Xbox PDB; `thiscall`, one word: the rotation): its nine
/// words copied to +0xb0, the rotation-set byte (+0xd7) set, then what the node's slot +0x108
/// answers for a 0x24-byte stack buffer passed to `0043fa80`.
pub fn set_base_rotation(e: &mut Engine, this: Ptr, rotation: u32) {
    for k in 0..9u32 {
        let word = e.mem.u32(rotation.wrapping_add(4 * k));
        e.mem.set_u32(at(this, BASE_ROTATION + 4 * k), word);
    }
    e.mem.set_u8(at(this, ROTATION_SET), 1);
    e.with_stack(0x24, |e, buffer| {
        let value = e.vcall(this.addr(), SLOT_0108, &args![buffer]).u32();
        e.call(APPLY_ROTATION, &args![this, value]);
    });
}

// Typed from 00662a40
/// `BSFaceGenNiNode::GetAnimationUpdate` (Xbox PDB): `bAnimationUpdate` (+0xd6).
pub fn get_animation_update(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(at(this, ANIMATION_UPDATE))
}

// Typed from 00662a60
/// `BSFaceGenNiNode::SetAnimationUpdate` (Xbox PDB; one word): `bAnimationUpdate` (+0xd6).
pub fn set_animation_update(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(at(this, ANIMATION_UPDATE), value);
}

// Typed from 00662a80
/// `BSFaceGenNiNode::GetApplyRotToParent` (Xbox PDB): `bApplyRotationToParent` (+0xd8).
pub fn get_apply_rot_to_parent(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(at(this, APPLY_ROTATION_TO_PARENT))
}

// Typed from 0097ce70
/// `BSFaceGenNiNode::SetApplyRotToParent` (Xbox PDB; one word; a folded body that other classes
/// share): the byte at +0xd8.
pub fn set_apply_rot_to_parent(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(at(this, APPLY_ROTATION_TO_PARENT), value);
}

// Typed from 00662aa0
/// `BSFaceGenNiNode::SetFixedNormals` (Xbox PDB; one word): the byte at +0xd5.
pub fn set_fixed_normals(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(at(this, FIXED_NORMALS), value);
}

// Typed from 009a0240
/// `BSFaceGenNiNode::GetFixedNormals` (Xbox PDB; a folded body that other classes share): the byte
/// at +0xd5.
pub fn get_fixed_normals(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(at(this, FIXED_NORMALS))
}

// Typed from 006633d0
/// The far distance setting's float (`011d5b28`, through `00450410`), left in `ST0`.
pub fn far_distance(e: &mut Engine) -> f64 {
    e.call(SETTING_REAL, &args![SETTING_FAR]).f64()
}

// Typed from 006633e0
/// The near distance setting's float (`011d5b34`, through `00450410`), left in `ST0`.
pub fn near_distance(e: &mut Engine) -> f64 {
    e.call(SETTING_REAL, &args![SETTING_NEAR]).f64()
}

// Typed from 006633f0
/// The camera's position: `0045bb80` of the holder at `011d59ec`, or `011f426c` without one.
pub fn camera_position(e: &mut Engine) -> u32 {
    let holder = e.mem.u32(CAMERA_HOLDER);
    if holder == 0 {
        DEFAULT_POSITION
    } else {
        e.call(WORLD_TRANSLATE, &args![holder]).u32()
    }
}

// Typed from 00663430
/// The morph context's constructor (`thiscall`): its cursor at +4 (`00534550`). Answers `this`.
pub fn construct_context(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(CURSOR_CONSTRUCT, &args![at(this, 4)]);
    this
}

// Typed from 00663450
/// The distance switch (`thiscall`, one word: the mode): the distance from the camera's position
/// (`006633f0`) to the node's (`0045bb80`, `00439ef0`, `00457990`), stored as a float, against the
/// far setting (`006633d0`) widened and narrowed by 10. Beyond the wide limit without the node's
/// byte at +0xe0 (`008d8660`), or for mode 0, `00653e50(this, 0)`; otherwise within the narrow
/// limit with that byte, or for mode 1, `00653e50(this, 1)`.
pub fn distance_switch(e: &mut Engine, this: Ptr, mode: u32) {
    let source = typed_call!(FAMILY, 0x0066_33f0, camera_position(e));
    let ten = x87_quiet_bits(e.mem.u32(TEN));
    e.with_stack(0x18, |e, locals| {
        let position = locals.addr();
        let difference = position.wrapping_add(0xc);
        for k in 0..3u32 {
            let word = e.mem.u32(source.wrapping_add(4 * k));
            e.mem.set_u32(position.wrapping_add(4 * k), word);
        }
        let own = e.call(WORLD_TRANSLATE, &args![this]).u32();
        let vector = e
            .call(POINT_DIFFERENCE, &args![position, difference, own])
            .u32();
        let distance = x87_load32(x87_store32(e.call(POINT_LENGTH, &args![vector]).f64()));
        let far = typed_call!(FAMILY, 0x0066_33d0, far_distance(e));
        let wide = x87_add(far, x87_m32(ten));
        if (distance > wide && e.call(BYTE_AT_E0, &args![this]).u8() == 0) || mode == 0 {
            e.call(DISTANCE_SWITCH, &args![this, 0u32]);
            return;
        }
        let far = typed_call!(FAMILY, 0x0066_33d0, far_distance(e));
        let narrow = x87_sub(far, x87_m32(ten));
        if (distance < narrow && e.call(BYTE_AT_E0, &args![this]).u8() != 0) || mode == 1 {
            e.call(DISTANCE_SWITCH, &args![this, 1u32]);
        }
    });
}

// Typed from 006639f0
/// The animation data's updated byte (+0x189).
pub fn data_updated(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(at(this, DATA_UPDATED))
}

// Typed from 00663a10
/// Sets the animation data's updated byte (+0x189; one word).
pub fn set_data_updated(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(at(this, DATA_UPDATED), value);
}

// Typed from 00663a30
/// The distance switch setting (`011d5a5c`, a bool through `00408d60`).
pub fn distance_switch_setting(e: &mut Engine) -> u8 {
    setting_byte(e, SETTING_DISTANCE_SWITCH)
}

// Typed from 00663a50
/// The timer's paused byte (+0x1d).
pub fn timer_paused(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(at(this, TIMER_PAUSED))
}

// Typed from 00663b40
/// The object of the `NiPointer` at +0xc4 (`00559450`): a culler's accumulator.
pub fn accumulator(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(this, 0xc4))
    )
}

// Typed from 00663b60
/// The word at +0x19c: an accumulator's grouping.
pub fn grouping(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(at(this, 0x19c))
}

/// The actor's process (`008d8520`, the word at +0x68).
#[inline(always)]
fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// `UpdateMorphing`'s eye tracking for a speaking actor in view (`0064be40` with the frame time,
/// or 0 while the timer is paused, and the node's parent).
fn eye_tracking(e: &mut Engine, this: Ptr) -> u8 {
    let timer = Ptr::new(TIMER);
    if typed_call!(FAMILY, 0x0066_3a50, timer_paused(e, timer)) != 0 {
        let parent = e.call(PARENT, &args![this]).u32();
        let data = animation_data(e, this.addr());
        e.call(EYE_TRACKING, &args![data, 0u32, parent]).u8()
    } else {
        let parent = e.call(PARENT, &args![this]).u32();
        let frame = x87_store32(e.call(FRAME_TIME, &args![TIMER]).f64());
        let data = animation_data(e, this.addr());
        e.call(EYE_TRACKING, &args![data, frame, parent]).u8()
    }
}

/// Whether `UpdateMorphing` runs the morph pass now: for a node `004f0140` passes, its animation
/// data's slot +0xd4, an actor in the process lists' view (`0096e7d0` with 10), the player, menu
/// mode, or a high-process actor (type 0) talking to the player.
fn in_view(e: &mut Engine, this: Ptr) -> bool {
    if !e.call(NODE_TEST_4F0140, &args![this]).bool() {
        return false;
    }
    let mut seen = false;
    let data = animation_data(e, this.addr());
    if e.vcall(data, SLOT_DATA_D4, &[]).bool()
        || e.call(
            PROCESS_LISTS_TEST,
            &args![PROCESS_LISTS, e.mem.u32(at(this, ACTOR)), 10u32],
        )
        .bool()
        || e.mem.u32(at(this, ACTOR)) == e.mem.u32(PLAYER)
        || e.call(IS_IN_MENU_MODE, &[]).bool()
    {
        seen = true;
    }
    let actor = e.mem.u32(at(this, ACTOR));
    if actor != 0 && e.call(CURRENT_PROCESS_TYPE, &args![actor]).u32() == 0 {
        let process = process_of(e, actor);
        if e.vcall(process, SLOT_PROCESS_78, &[]).bool() {
            let process = process_of(e, e.mem.u32(at(this, ACTOR)));
            if e.vcall(process, SLOT_PROCESS_A8, &[]).u32() != 0 {
                let process = process_of(e, e.mem.u32(at(this, ACTOR)));
                if e.vcall(process, SLOT_PROCESS_A8, &[]).u32() == e.mem.u32(PLAYER) {
                    seen = true;
                }
            }
        }
    }
    seen
}

// Typed from 00663510
/// `BSFaceGenNiNode::UpdateMorphing` (Xbox PDB; `thiscall`, one word: the update, a frame time
/// `float` then a byte). For a shown node: the distance switch (`00663450` with -1) when its setting
/// is on, `009d7c60` fails and the time is above zero; then, with animation data that is updating
/// (the byte, or the data's slot +0xcc), the time in `fLastTime` and the data's update (slot +0xc8,
/// or with `bAnimationUpdate` slot +0xd0 and the timed slot +0x128 with the frame time scaled by
/// its setting, or 0 while the timer is paused; for a speaking actor in view with
/// `bApplyRotationToParent` and head tracking on, the eye tracking too). When that changed
/// something or updates are forced, the morph pass (`00663050`) runs for a head in view, else is
/// deferred (`bForceBaseMorph`, `bForceMorphUpdates`). The data is marked updated and, when asked,
/// the actor's facegen coordinate cycled (`00652510`).
pub fn update_morphing(e: &mut Engine, this: Ptr, update: u32) {
    let node = this.addr();
    if e.call(IS_APP_CULLED, &args![this]).bool() {
        return;
    }
    let data = animation_data(e, node);
    e.vcall(data, SLOT_DATA_D4, &[]);
    if typed_call!(FAMILY, 0x0066_3a30, distance_switch_setting(e)) != 0
        && !e.call(NODE_TEST_9D7C60, &args![this]).bool()
        && x87_load32(e.mem.u32(update)) > e.mem.f64(ZERO)
    {
        typed_call!(FAMILY, 0x0066_3450, distance_switch(e, this, 0xffff_ffff));
    }
    if animation_data(e, node) == 0 {
        return;
    }
    if e.mem.u8(update.wrapping_add(4)) == 0 {
        let data = animation_data(e, node);
        if !e.vcall(data, SLOT_DATA_CC, &[]).bool() {
            return;
        }
    }
    let time = x87_quiet_bits(e.mem.u32(update));
    e.mem.set_u32(at(this, LAST_TIME), time);
    let mut changed = if e.mem.u8(at(this, ANIMATION_UPDATE)) != 0 {
        let data = animation_data(e, node);
        e.vcall(data, SLOT_DATA_D0, &args![0u32]);
        let timer = Ptr::new(TIMER);
        if typed_call!(FAMILY, 0x0066_3a50, timer_paused(e, timer)) != 0 {
            let data = animation_data(e, node);
            e.vcall(data, SLOT_DATA_128, &args![0u32]).u8()
        } else {
            let data = animation_data(e, node);
            let address = e.call(SETTING_FLOAT, &args![SETTING_TIME_SCALE]).u32();
            let scale = x87_load32(e.mem.u32(address));
            let frame = e.call(FRAME_TIME, &args![TIMER]).f64();
            let scaled = x87_store32(x87_mul(frame, scale));
            e.vcall(data, SLOT_DATA_128, &args![scaled]).u8()
        }
    } else {
        let data = animation_data(e, node);
        e.vcall(data, SLOT_DATA_C8, &[]).u8()
    };
    let actor = e.mem.u32(at(this, ACTOR));
    if e.mem.u8(at(this, ANIMATION_UPDATE)) != 0 && actor != 0 && process_of(e, actor) != 0 {
        let process = process_of(e, e.mem.u32(at(this, ACTOR)));
        if e.vcall(process, SLOT_PROCESS_678, &[]).u32() != 0 {
            let data = animation_data(e, node);
            if typed_call!(FAMILY, 0x0066_39f0, data_updated(e, Ptr::new(data))) != 0
                && e.mem.u8(at(this, APPLY_ROTATION_TO_PARENT)) != 0
                && setting_byte(e, SETTING_NO_HEAD_TRACKING) == 0
                && e.call(NODE_TEST_4F0140, &args![this]).bool()
            {
                let speaking = eye_tracking(e, this);
                changed = u8::from(changed != 0 || speaking != 0);
            }
        }
    }
    if changed != 0 || e.mem.u8(at(this, FORCE_MORPH_UPDATES)) != 0 {
        if in_view(e, this) || e.mem.u8(at(this, FORCE_MORPH_UPDATES)) != 0 {
            typed_call!(FAMILY, 0x0066_3050, apply::morph_pass(e, this, changed));
        } else {
            e.mem.set_u8(at(this, FORCE_BASE_MORPH), 1);
            e.mem.set_u8(at(this, FORCE_MORPH_UPDATES), 1);
        }
    }
    let data = animation_data(e, node);
    typed_call!(FAMILY, 0x0066_3a10, set_data_updated(e, Ptr::new(data), 1));
    let actor = e.mem.u32(at(this, ACTOR));
    if e.mem.u8(at(this, CYCLE_FACEGEN_COORD)) != 0 && actor != 0 {
        e.call(CYCLE_COORDINATE, &args![actor]);
    }
}

// Typed from 00663a70
/// `BSFaceGenNiNode::UpdateDownwardPass` (Xbox PDB; two words: the update and the flags):
/// `UpdateMorphing` for a shown node, then `NiNode::UpdateDownwardPass` with both words.
pub fn update_downward_pass(e: &mut Engine, this: Ptr, update: u32, flags: u32) {
    if !e.call(IS_APP_CULLED, &args![this]).bool() {
        typed_call!(FAMILY, 0x0066_3510, update_morphing(e, this, update));
    }
    e.call(NI_NODE_UPDATE_DOWNWARD_PASS, &args![this, update, flags]);
}

// Typed from 00663ab0
/// `BSFaceGenNiNode::UpdateTransformAndBounds` (Xbox PDB; one word: the update): `UpdateMorphing`,
/// then `NiNode::UpdateTransformAndBounds`, both with it.
pub fn update_transform_and_bounds(e: &mut Engine, this: Ptr, update: u32) {
    typed_call!(FAMILY, 0x0066_3510, update_morphing(e, this, update));
    e.call(NI_NODE_UPDATE_TRANSFORM_AND_BOUNDS, &args![this, update]);
}

// Typed from 00663ae0
/// `BSFaceGenNiNode::OnVisible` (Xbox PDB; one word: the culler): when the culler's accumulator
/// (`00663b40`) is not grouping already (`00663b60`), its alphas grouped around the `NiNode` visit
/// (`StartGroupingAlphas` with the node's world bound and 0, `StopGroupingAlphas` after).
pub fn on_visible(e: &mut Engine, this: Ptr, culler: u32) {
    let culler = Ptr::new(culler);
    let target = typed_call!(FAMILY, 0x0066_3b40, accumulator(e, culler));
    let current = typed_call!(FAMILY, 0x0066_3b40, accumulator(e, culler));
    let grouping = typed_call!(FAMILY, 0x0066_3b60, grouping(e, Ptr::new(current)));
    if grouping == 0 {
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, this));
        e.call(START_GROUPING_ALPHAS, &args![target, bound, 0u32]);
    }
    e.call(NI_NODE_ON_VISIBLE, &args![this, culler]);
    if grouping == 0 {
        e.call(STOP_GROUPING_ALPHAS, &args![target]);
    }
}

// Typed from 006642e0
/// `BSFaceGenNiNode::FixSkinInstances` (Xbox PDB; two words: the root and the report flag): with a
/// root, every bone of each child geometry's skin instance pointed at the root's node of the same
/// name (slot +0x9c), a missing one reported when asked, and the skin instance's root set to this
/// node.
pub fn fix_skin_instances(e: &mut Engine, this: Ptr, root: u32, report: u8) {
    if root == 0 {
        return;
    }
    let count = e.call(CHILD_COUNT, &args![this]).u32();
    for i in 0..count {
        let child = e.call(CHILD_AT, &args![this, i]).u32();
        if child == 0 {
            continue;
        }
        let geometry = e.vcall(child, SLOT_GEOMETRY, &[]).u32();
        if geometry == 0 {
            continue;
        }
        let skin = e.call(SKIN_INSTANCE, &args![geometry]).u32();
        if skin == 0 || e.call(SKIN_DATA, &args![skin]).u32() == 0 {
            continue;
        }
        let data = e.call(SKIN_DATA, &args![skin]).u32();
        let bone_count = e.call(BONE_COUNT, &args![data]).u32();
        let bones = e.call(BONES, &args![skin]).u32();
        if bones == 0 || bone_count == 0 {
            continue;
        }
        for b in 0..bone_count {
            let bone = e.mem.u32(bones.wrapping_add(b.wrapping_mul(4)));
            let name = e.call(BONE_NAME, &args![bone]).u32();
            let found = e.vcall(root, SLOT_FIND_BY_NAME, &args![name]).u32();
            if found != 0 {
                e.call(SET_BONE, &args![skin, b, found]);
            } else if report != 0 {
                let bone = e.mem.u32(bones.wrapping_add(b.wrapping_mul(4)));
                let name = e.call(BONE_NAME, &args![bone]).u32();
                let text = e.call(NAME_TEXT, &args![name]).u32();
                e.call(DEBUG_MESSAGE, &args![NO_BONE_MESSAGE, text]);
            }
        }
        e.call(SET_ROOT, &args![skin, this]);
    }
}

// Typed from 00663b80
/// `BSFaceGenNiNode::CreateClone` (Xbox PDB; one word: the cloning process): a new node (0xf0 bytes
/// from the Gamebryo allocator, constructed; null when the allocation fails), this node's members
/// copied into it (`CopyMembers`), then the node's slot +0x68 with the cloning process. Answers the
/// clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![OBJECT_SIZE]).u32();
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x0066_28c0, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(FAMILY, 0x0066_3c30, copy_members(e, this, clone, cloning));
    e.vcall(this.addr(), SLOT_0068, &args![cloning]);
    clone
}

// Typed from 00663c30
/// `BSFaceGenNiNode::CopyMembers` (Xbox PDB; two words: the clone and the cloning process): for a
/// clone, the `NiNode` members (`00a5dc80`), `spAnimationData` (`006e5cc0`), the base rotation, the
/// bytes +0xd4..+0xd7, `fLastTime` (an `FLD`/`FSTP` copy) and the bytes +0xe0 and +0xe1.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, cloning: u32) {
    if clone == 0 {
        return;
    }
    e.call(NI_NODE_COPY_MEMBERS, &args![this, clone, cloning]);
    e.call(
        POINTER_ASSIGN,
        &args![clone.wrapping_add(ANIMATION_DATA), at(this, ANIMATION_DATA)],
    );
    for k in 0..9u32 {
        let word = e.mem.u32(at(this, BASE_ROTATION + 4 * k));
        e.mem
            .set_u32(clone.wrapping_add(BASE_ROTATION + 4 * k), word);
    }
    for offset in [0xd4u32, 0xd5, 0xd6, 0xd7] {
        let byte = e.mem.u8(at(this, offset));
        e.mem.set_u8(clone.wrapping_add(offset), byte);
    }
    let time = x87_quiet_bits(e.mem.u32(at(this, LAST_TIME)));
    e.mem.set_u32(clone.wrapping_add(LAST_TIME), time);
    for offset in [0xe0u32, 0xe1] {
        let byte = e.mem.u8(at(this, offset));
        e.mem.set_u8(clone.wrapping_add(offset), byte);
    }
}

/// Adds the string `text` to `strings` (`0096a610`, given a stack word holding it).
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_ADD, &args![strings, slot]);
    });
}

/// One of the animation data's values for the viewer strings, as `ST0` holds it.
#[derive(Clone, Copy)]
enum Value {
    Expression,
    Modifier,
    Phoneme,
}

impl Value {
    fn get(self, e: &mut Engine, data: u32, index: i32) -> f64 {
        match self {
            Value::Expression => e.vcall(data, SLOT_EXPRESSION_VALUE, &args![index]).f64(),
            Value::Modifier => f64::from(typed_call!(
                FAMILY,
                0x005d_d4a0,
                apply::modifier_value(e, Ptr::new(data), index)
            )),
            Value::Phoneme => e.vcall(data, SLOT_PHONEME_VALUE, &args![index]).f64(),
        }
    }

    fn name(self) -> u32 {
        match self {
            Value::Expression => EXPRESSION_NAME,
            Value::Modifier => MODIFIER_NAME,
            Value::Phoneme => PHONEME_NAME,
        }
    }
}

/// One animation value's line: unless the value is `FLT_MAX` (`FCOMP; TEST AH,0x44; JNP`: a NaN
/// is added), it is asked again and `NiGetViewerString_ov9(name, value)` added.
fn add_animation_value(e: &mut Engine, this: Ptr, strings: u32, value: Value, index: i32) {
    let unset = e.mem.f64(UNSET);
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(this, ANIMATION_DATA))
    );
    if value.get(e, data, index) == unset {
        return;
    }
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(this, ANIMATION_DATA))
    );
    let current = x87_store32(value.get(e, data, index));
    let text = e.call(value.name(), &args![index]).u32();
    let line = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![text, current])
        .u32();
    add_viewer_string(e, strings, line);
}

// Typed from 00663d10
/// `BSFaceGenNiNode::GetViewerStrings` (Xbox PDB; one word: the strings array): the `NiNode`
/// strings, the class name, then printed lines (0x20-byte buffers) for the flags +0xd4..+0xd8 and
/// +0xe0..+0xe2 (`"true"`/`"false"`), `fLastTime` (as a double), `pActor` and, with an actor, its
/// form id (`0084e3a0`), and `spAnimationData`; with animation data, a line for each expression
/// (15), modifier (17) and phoneme (16) value that is not `FLT_MAX`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(NI_NODE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, RTTI));
    let line = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, line);
    for (offset, format) in VIEWER_FLAGS {
        let buffer = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
        let text = if e.mem.u8(at(this, offset)) != 0 {
            TRUE_TEXT
        } else {
            FALSE_TEXT
        };
        e.call(PRINT, &args![buffer, 0x20u32, format, text]);
        add_viewer_string(e, strings, buffer);
    }
    let time = x87_load32(e.mem.u32(at(this, LAST_TIME)));
    let buffer = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    e.call(PRINT, &args![buffer, 0x20u32, LAST_TIME_FORMAT, time]);
    add_viewer_string(e, strings, buffer);
    let buffer = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    let actor = e.mem.u32(at(this, ACTOR));
    e.call(PRINT, &args![buffer, 0x20u32, ACTOR_FORMAT, actor]);
    add_viewer_string(e, strings, buffer);
    if e.mem.u32(at(this, ACTOR)) != 0 {
        let buffer = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
        let actor = e.mem.u32(at(this, ACTOR));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        e.call(PRINT, &args![buffer, 0x20u32, ACTOR_FORM_ID_FORMAT, id]);
        add_viewer_string(e, strings, buffer);
    }
    let buffer = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(this, ANIMATION_DATA))
    );
    e.call(PRINT, &args![buffer, 0x20u32, ANIMATION_DATA_FORMAT, data]);
    add_viewer_string(e, strings, buffer);
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at(this, ANIMATION_DATA))
    ) == 0
    {
        return;
    }
    for index in 0..15 {
        add_animation_value(e, this, strings, Value::Expression, index);
    }
    for index in 0..17 {
        add_animation_value(e, this, strings, Value::Modifier, index);
    }
    for index in 0..16 {
        add_animation_value(e, this, strings, Value::Phoneme, index);
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_28c0, construct(Ptr) -> Ptr),
        entry!(0x0066_2ac0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_2b00, destruct(Ptr)),
        entry!(0x0066_29e0, rtti(Ptr) -> u32),
        entry!(0x0043_9920, set_animation_data(Ptr, u32)),
        entry!(0x0066_2a10, get_base_rotation(Ptr, u32) -> u32),
        entry!(0x0066_2b70, set_base_rotation(Ptr, u32)),
        entry!(0x0066_2a40, get_animation_update(Ptr) -> u8),
        entry!(0x0066_2a60, set_animation_update(Ptr, u8)),
        entry!(0x0066_2a80, get_apply_rot_to_parent(Ptr) -> u8),
        entry!(0x0097_ce70, set_apply_rot_to_parent(Ptr, u8)),
        entry!(0x0066_2aa0, set_fixed_normals(Ptr, u8)),
        entry!(0x009a_0240, get_fixed_normals(Ptr) -> u8),
        entry!(0x0066_33d0, far_distance() -> f64),
        entry!(0x0066_33e0, near_distance() -> f64),
        entry!(0x0066_33f0, camera_position() -> u32),
        entry!(0x0066_3430, construct_context(Ptr) -> Ptr),
        entry!(0x0066_3450, distance_switch(Ptr, u32)),
        entry!(0x0066_39f0, data_updated(Ptr) -> u8),
        entry!(0x0066_3a10, set_data_updated(Ptr, u8)),
        entry!(0x0066_3a30, distance_switch_setting() -> u8),
        entry!(0x0066_3a50, timer_paused(Ptr) -> u8),
        entry!(0x0066_3b40, accumulator(Ptr) -> u32),
        entry!(0x0066_3b60, grouping(Ptr) -> u32),
        entry!(0x0066_3510, update_morphing(Ptr, u32)),
        entry!(0x0066_3a70, update_downward_pass(Ptr, u32, u32)),
        entry!(0x0066_3ab0, update_transform_and_bounds(Ptr, u32)),
        entry!(0x0066_3ae0, on_visible(Ptr, u32)),
        entry!(0x0066_42e0, fix_skin_instances(Ptr, u32, u8)),
        entry!(0x0066_3b80, create_clone(Ptr, u32) -> u32),
        entry!(0x0066_3c30, copy_members(Ptr, u32, u32)),
        entry!(0x0066_3d10, get_viewer_strings(Ptr, u32)),
    ]
}
