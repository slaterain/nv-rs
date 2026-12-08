//! `MagicBallProjectile` (the Xbox PDB unit `fallout/magic/magicballprojectile`, translated in
//! `magicballprojectile.rs`), native: the ball projectile's constructor and destructor, its 3D
//! setup and per-frame update, its explosion, the controller setup it shares with the other
//! projectiles, the save and load bodies, and the small setters, getters and helpers they call.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the Havok,
//! audio and node functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The accessor `004ae750` forwards to for a non-null object (`00620b80`, `this` only; it
/// is a thin entry for `0044ddc0`, listed under `cameracaster` in the engine map).
const PROXY_OF_OBJECT: u32 = 0x0062_0b80;
/// `hkpCharacterProxy` linear velocity setter (`00cac960`, `this` = the proxy, one argument:
/// the address of a four-float vector).
const PROXY_SET_LINEAR_VELOCITY: u32 = 0x00ca_c960;

/// `004a3e00` (unnamed in the engine map): `cdecl`, two stack words (destination, source). Reads
/// three floats from the source, scales each by `004a3e90` and writes them to the destination's
/// first three slots (through `00560d30`), then writes `0.0` to the fourth.
const VECTOR_SCALE_COPY: u32 = 0x004a_3e00;
/// `00c6e050` (unnamed in the engine map, `bhkcharactercontroller.obj`): `thiscall`, `RET 8`.
const CHARACTER_CONTROLLER_CALL: u32 = 0x00c6_e050;
/// `00629670` (unnamed in the engine map): `thiscall`, `RET 8`; with a non-zero flag it ORs the
/// mask into the dword at `+4`, otherwise it hands the mask to `006296b0`.
const FLAG_SET_OR_CLEAR: u32 = 0x0062_9670;
/// `bhkWorldObject::GetAVObject` (Xbox PDB, `00c85c80`, `RET 4`).
const WORLD_OBJECT_GET_AV_OBJECT: u32 = 0x00c8_5c80;

/// `MagicBallProjectile`'s two vtables (`0107a554` at +0, `0107a548` at +0x18).
const MAGIC_BALL_PROJECTILE_VTABLE: u32 = 0x0107_a554;
const MAGIC_BALL_PROJECTILE_SECOND_VTABLE: u32 = 0x0107_a548;
/// `MagicProjectile::MagicProjectile` (engine map, `0081dd00`, `thiscall`, `RET 0x28`).
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
/// `MagicProjectile::~MagicProjectile` (engine map, `0081de70`, `thiscall`).
const MAGIC_PROJECTILE_DESTRUCTOR: u32 = 0x0081_de70;
/// `MagicProjectile::CheckShotBehindWall` (engine map, `0081eba0`, `thiscall`).
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
/// `MagicProjectile::SaveGame` (engine map, `0081e8c0`, `RET 4`), the load body `0081e980`
/// (`RET 8`), `MagicProjectile::InitLoadGame` (`0081ea40`, `RET 8`) and the save size body
/// `0081e830` (`RET 4`, a 16-bit size).
const MAGIC_PROJECTILE_SAVE_GAME: u32 = 0x0081_e8c0;
const MAGIC_PROJECTILE_LOAD_GAME: u32 = 0x0081_e980;
const MAGIC_PROJECTILE_INIT_LOAD_GAME: u32 = 0x0081_ea40;
const MAGIC_PROJECTILE_SAVE_SIZE: u32 = 0x0081_e830;
/// `MobileObject::FinishInitLoadGame` (engine map, `00932520`, `RET 8`).
const MOBILE_OBJECT_FINISH_INIT_LOAD_GAME: u32 = 0x0093_2520;
/// `0081e570` (`thiscall`, `RET 4`) and `00570f70` (`thiscall`, `RET 4`): the constructor's
/// two alternatives for its eleventh word (zero or not).
const PROJECTILE_WITHOUT_LOCATION: u32 = 0x0081_e570;
const PROJECTILE_WITH_LOCATION: u32 = 0x0057_0f70;
/// The sound handle at +0xB4 (`BSSoundHandle`): its constructor `0041a250`, `IsValid`
/// (`00ad8ce0`), `Stop` (`00ad88f0`), `Release` (`00ad8d10`), assignment `00418900` (`RET 4`),
/// destructor `00483710`, `SetPosition` (`00ad8b60`, three `float`s) and `Play` (`00ad8830`,
/// one word).
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// `BSAudio::QInstance` (`00453a70`) and `BSAudio::GetSoundHandleByNumericID` (`00ad73b0`,
/// `RET 0xC`: the handle to fill, the form id, flags).
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_ID: u32 = 0x00ad_73b0;
/// `00933150` (`thiscall`, `RET 0x14`): makes a sound handle for the reference (the handle
/// to fill, the form id, 1, flags, 1); answers the handle.
const MAKE_SOUND_HANDLE: u32 = 0x0093_3150;
/// `004fd400` (`thiscall`): the reference's base form; `004fd3c0`, `004fd380` and
/// `008ce390` (`thiscall`): three form pointers of the projectile form (the sound it plays
/// while flying, its light, the sound of its impact; the meanings are not confirmed).
const BASE_FORM: u32 = 0x004f_d400;
const PROJECTILE_FLIGHT_SOUND: u32 = 0x004f_d3c0;
const PROJECTILE_LIGHT: u32 = 0x004f_d380;
const PROJECTILE_IMPACT_SOUND: u32 = 0x008c_e390;
/// `009b0bd0` (`thiscall`, `ECX` = the projectile form): a `float` in `ST0` (its speed).
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
/// `00403e20` (`thiscall`): the address of a `float` setting's value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The `float` setting scaling the speed (`011d16f8`), the one added to and taken from the
/// running total at `011dc778` (`011d1c28`), the distance limit (`011d1d00`) and the area
/// scale settings `fMagicAreaScale`, `fMagicAreaScaleMax`, `fMagicAreaScaleMin` (names as
/// `magiccaster.rs` gives them).
const SPEED_SETTING: u32 = 0x011d_16f8;
const COUNT_SETTING: u32 = 0x011d_1c28;
const DISTANCE_SETTING: u32 = 0x011d_1d00;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;
/// A running `float` total (`011dc778`) that the ball projectiles of casters other than the
/// player add to and take from.
const RUNNING_TOTAL: u32 = 0x011d_c778;
/// `00404010` (`cdecl`, two `float`s): a `float` in `ST0` (taken from the running total).
const TOTAL_PART: u32 = 0x0040_4010;
/// The player (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `009185e0` (`thiscall`): the projectile's magic caster; its slot +0x2C answers the
/// caster's reference.
const PROJECTILE_CASTER: u32 = 0x0091_85e0;
/// `MobileObject::GetCharController` (engine map, `009306d0`).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `008d6f30` (`thiscall`): the reference's cell; `00548230` `TESObjectCELL::AddReference`
/// (`RET 8`); `004543c0` (`thiscall`): the cell's Havok world; `005471e0`
/// `TESObjectCELL::GetWaterHeight` (`ST0`).
const PARENT_CELL: u32 = 0x008d_6f30;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
/// `00484b60` (`thiscall`, `RET 4`) and `TESForm::SetDisabled` (`00484af0`, `RET 4`).
const FORM_SET_FLAG: u32 = 0x0048_4b60;
const FORM_SET_DISABLED: u32 = 0x0048_4af0;
/// `TESForm::SaveGameDataOLD` (`00484ce0`) / `LoadGameDataOLD` (`00484d00`): `RET 8`, the
/// address and the size of a field.
const SAVE_DATA: u32 = 0x0048_4ce0;
const LOAD_DATA: u32 = 0x0048_4d00;
/// The save/load manager (`011de45c`), its version byte (`008df040`), its word save
/// (`008579b0`, `RET 8`) and load (`008579e0`, `RET 8`), and a `bool` (`0047c850`).
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_WORD: u32 = 0x0085_79b0;
const LOAD_WORD: u32 = 0x0085_79e0;
const SAVE_LOAD_FLAG: u32 = 0x0047_c850;
/// `00401460` (`cdecl`, three words: destination, source, size): copies memory.
const COPY_MEMORY: u32 = 0x0040_1460;
/// The node setters `00440490` (scale, a `float`), `00440460` (translation, a point's
/// address) and `0043fa80` (rotation, a matrix's address) (`RET 4` each).
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
/// `00430830` (`thiscall`): the address of the reference's angles (three `float`s).
const ANGLES: u32 = 0x0043_0830;
/// The matrix from Euler angles (`00a59660`, `RET 0xC`).
const MATRIX_FROM_ANGLES: u32 = 0x00a5_9660;
/// `BSUtilities::ProcessSelectiveUpdate` (`00c4b500`, `cdecl`, one word).
const PROCESS_SELECTIVE_UPDATE: u32 = 0x00c4_b500;
/// `0043b230` (`thiscall`): the node's controller source; `00653270` (`cdecl`: the global at
/// `011f36ac`, that source): the node's `NiControllerManager`, or null.
const NODE_CONTROLLER_SOURCE: u32 = 0x0043_b230;
const CONTROLLER_MANAGER_OF: u32 = 0x0065_3270;
const CONTROLLER_MANAGERS: u32 = 0x011f_36ac;
/// `00438170` (`thiscall`, `RET 4`) constructs a fixed string from text, `004381b0` destroys
/// it; `0047a520` (`RET 4`) finds the manager's sequence by that name.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIND_SEQUENCE: u32 = 0x0047_a520;
/// `NiControllerManager::DeactivateAll` (`0048fef0`, a `float`), the sequence activation
/// `0047aab0` (`RET 0x18`), `0047aa40` (`RET 4`), the sequence's `0098adb0` (`RET 4`, a
/// `float`), its two `float`s `00508120` and `00508100` (`ST0`) and `008041a0` (a word).
const DEACTIVATE_ALL: u32 = 0x0048_fef0;
const ACTIVATE_SEQUENCE: u32 = 0x0047_aab0;
const MANAGER_FLAG: u32 = 0x0047_aa40;
const SEQUENCE_SET_FLOAT: u32 = 0x0098_adb0;
const SEQUENCE_FIRST_FLOAT: u32 = 0x0050_8120;
const SEQUENCE_SECOND_FLOAT: u32 = 0x0050_8100;
const SEQUENCE_WORD: u32 = 0x0080_41a0;
/// `"SpecialIdle_Projectile"`, `"SpecialIdle_AreaEffect"` and `"AreaEffect"`.
const TEXT_SPECIAL_IDLE_PROJECTILE: u32 = 0x0107_a874;
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;
const TEXT_AREA_EFFECT: u32 = 0x0107_a88c;
/// `3.4028235e38` (`float`, `0107a510`; negated before use), the frame time `float`
/// (`011c3c08`), `0.1` (`double`, `0101ffa0`), `0.75` (`double`, `0101de30`), `60.0`
/// (`double`, `01012638`), `0.0` (`double`, `01012060`), `8.0` (`double`, `010240b0`) and
/// `-3.4028235e38` (`float`, `01015f5c`).
const FLOAT_MAX: u32 = 0x0107_a510;
const FRAME_TIME: u32 = 0x011c_3c08;
const TENTH: u32 = 0x0101_ffa0;
const THREE_QUARTERS: u32 = 0x0101_de30;
const SIXTY: u32 = 0x0101_2638;
const ZERO: u32 = 0x0101_2060;
const EIGHT: u32 = 0x0102_40b0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
/// `0043d410` (`thiscall`, `RET 0xC`) fills an update record (a `float`, 1, 0) that
/// `00a59c60` (`RET 4`) updates the node with.
const UPDATE_DATA_INIT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `MagicLight` functions: the destructor body `0081c240`, `MagicLight::MagicLight`
/// (`0081bf80`, `RET 8`), the update `0081c320` (`RET 4`), `MagicLight::Fade` (`0081c470`,
/// `RET 8`), `MagicLight::Transfer` (`0081c4a0`, `RET 4`), `00621b00` (`ST0`) and `00621b20`
/// (`RET 4`, a `float`).
const MAGIC_LIGHT_DESTRUCTOR: u32 = 0x0081_c240;
const MAGIC_LIGHT_CONSTRUCTOR: u32 = 0x0081_bf80;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
const MAGIC_LIGHT_FADE: u32 = 0x0081_c470;
const MAGIC_LIGHT_TRANSFER: u32 = 0x0081_c4a0;
const MAGIC_LIGHT_GET_FLOAT: u32 = 0x0062_1b00;
const MAGIC_LIGHT_SET_FLOAT: u32 = 0x0062_1b20;
/// `00401000` / `00401030`: `operator new` / `operator delete` (`cdecl`).
const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
/// The character controller's construction: `00c6da50` (`RET 4`) builds the construction
/// info (0xC8 bytes), `00c6de10` destroys it; its setters `008ac890` (`RET 4`), `00857230`
/// (`RET 4`), `00407860` (`RET 4`, a `float`); the sphere shape (`00aa13e0` 0x14 bytes,
/// `bhkSphereShape::bhkSphereShape` `0056e950`, `RET 8`); the controller (`00553300` 0x660
/// bytes, `00806eb0`, `RET 8`).
const CONTROLLER_INFO_CONSTRUCT: u32 = 0x00c6_da50;
const CONTROLLER_INFO_DESTRUCT: u32 = 0x00c6_de10;
const CONTROLLER_INFO_SET_NODE: u32 = 0x008a_c890;
const CONTROLLER_INFO_SET_WORLD: u32 = 0x0085_7230;
const CONTROLLER_INFO_SET_FLOAT: u32 = 0x0040_7860;
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const SPHERE_SHAPE_CONSTRUCTOR: u32 = 0x0056_e950;
const ALLOCATE_CONTROLLER: u32 = 0x0055_3300;
const CHARACTER_CONTROLLER_CONSTRUCTOR: u32 = 0x0080_6eb0;
/// The collision layer sources: `00931ed0` (`RET 4`) of an actor, `004b5260`
/// (`FindFirstCollisionObject`, `cdecl`) of a node then `006fa820` and `0043b4f0` (`RET 4`),
/// `004a3a20` (the layer word) and `005dbe10` (`cdecl`, the default).
const ACTOR_COLLISION_INFO: u32 = 0x0093_1ed0;
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const COLLISION_OBJECT_WORLD_OBJECT: u32 = 0x006f_a820;
const WORLD_OBJECT_FILTER: u32 = 0x0043_b4f0;
const FILTER_LAYER: u32 = 0x004a_3a20;
const DEFAULT_LAYER: u32 = 0x005d_be10;
/// `00525420` (`cdecl`): a `bool`.
const CONTROLLER_FLAG_SOURCE: u32 = 0x0052_5420;
/// `00633c90` (`RET 4`): an `NiPointer` constructed from a pointer.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// The controller's `0057b1d0` (`RET 4`, a `float`), `00621ad0` (its world),
/// `bhkCharacterController::SetWorld` (`00c70c90`, `RET 4`), `SetNiObject` (`00c6d7a0`,
/// `RET 4`), `SetPosition` (`005620e0`, `RET 4`), `0070c440` (`RET 4`, fills a word).
const CONTROLLER_SET_FLOAT: u32 = 0x0057_b1d0;
const CONTROLLER_WORLD: u32 = 0x0062_1ad0;
const CONTROLLER_SET_WORLD: u32 = 0x00c7_0c90;
const CONTROLLER_SET_NODE: u32 = 0x00c6_d7a0;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
/// `004bae00` (`thiscall`): a `bool` of the world; `BSShaderUtil::
/// RecursiveSetPropertyWireframe` (`00b6b910`, `cdecl`, two words); `bhkWorld::SetMotion`
/// (`00c6a350`, `cdecl`, five words); `bhkWorld::RemoveObjects` (`00c69ee0`, `cdecl`,
/// three); `bhkWorld::UpdatePosition` (`00c69f50`, `cdecl`, three).
const WORLD_FLAG: u32 = 0x004b_ae00;
const SET_WIREFRAME: u32 = 0x00b6_b910;
const WORLD_SET_MOTION: u32 = 0x00c6_a350;
const WORLD_REMOVE_OBJECTS: u32 = 0x00c6_9ee0;
const WORLD_UPDATE_POSITION: u32 = 0x00c6_9f50;
/// `006222c0` (`thiscall`, `RET 0xC`) on the object at +0x84 of the construction info;
/// `0066b0d0` (`RET 4`) assigns an `NiPointer`.
const INFO_FILTER_SET: u32 = 0x0062_22c0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `00626cb0` (`RET 4`): sets the collision filter word on the controller's object.
const OBJECT_SET_FILTER: u32 = 0x0062_6cb0;
/// `004a39f0` (`RET 4`) and `0059ce80` (`RET 4`): set the layer and the group of a filter
/// word.
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
/// `00621270` (`RET 4`): tests a flag mask of the object at +0x410 of the controller.
const CONTROLLER_HAS_FLAG: u32 = 0x0062_1270;
/// `004587d0` (`cdecl`, a `float`): a `float` in `ST0`.
const HEIGHT_OFFSET: u32 = 0x0045_87d0;
/// The point helpers `00439ef0` (`RET 8`: a difference into an out point) and `00457990`
/// (the length, `ST0`).
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
/// `005532a0` (`thiscall`, `RET 0x10`): sets a four-float vector.
const VECTOR4_SET: u32 = 0x0055_32a0;
/// `008ace90` (`thiscall`): a `bool` of the actor that stops the explosion.
const ACTOR_STOPS_EXPLOSION: u32 = 0x008a_ce90;
/// `00586150` (`thiscall`): the projectile's effect item; `EffectItem::GetArea`
/// (`00404420`, an `int`).
const PROJECTILE_EFFECT_ITEM: u32 = 0x0058_6150;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, `RET 4`, a point's address).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `00461130` (the node's transform at +0x68), `004b4500` (`RET 8`: the transform applied
/// to a point into an out point), the point at `011a9478`, and `0081f000` (`thiscall`,
/// `RET 0x1C`: two points by value and a word).
const NODE_TRANSFORM: u32 = 0x0046_1130;
const TRANSFORM_APPLY: u32 = 0x004b_4500;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;
const PROJECTILE_EXPLODE_AT: u32 = 0x0081_f000;
/// `MagicCaster::FindTargets_ov2` (engine map, `00817160`, `RET 0x28`).
const FIND_TARGETS_OV2: u32 = 0x0081_7160;

/// The character proxy of an object: null when it is null, otherwise what `00620b80`
/// answers for it (the body of `004ae750`).
fn proxy_of(e: &mut Engine, this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        e.call(PROXY_OF_OBJECT, &args![this]).u32()
    }
}

/// The projectile caster's reference: null without a caster, otherwise its slot +0x2C.
fn caster_reference(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(PROJECTILE_CASTER, &args![this]).u32() == 0 {
        return 0;
    }
    let caster = e.call(PROJECTILE_CASTER, &args![this]).u32();
    e.vcall(caster, 0x2c, &[]).u32()
}

/// The `float` value of a setting, as its bits (`FLD`, quiet).
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = e.call(SETTING_VALUE, &args![setting]).u32();
    x87_quiet_bits(e.mem.u32(value))
}

fn node(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), 0x1d0, &[]).u32()
}

/// Copies the three words of the point the reference's slot +0x1F4 answers.
fn position_words(e: &mut Engine, this: Ptr) -> [u32; 3] {
    let point = e.vcall(this.addr(), 0x1f4, &[]).u32();
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

/// The node's `NiControllerManager` (`00653270` on `0043b230` of the node, or of null).
fn controller_manager(e: &mut Engine, node: u32) -> u32 {
    let source = if node != 0 {
        e.call(NODE_CONTROLLER_SOURCE, &args![node]).u32()
    } else {
        0
    };
    e.call(CONTROLLER_MANAGER_OF, &args![CONTROLLER_MANAGERS, source])
        .u32()
}

/// The manager's sequence named by the text (through a local fixed string).
fn find_sequence(e: &mut Engine, manager: u32, text: u32) -> u32 {
    e.with_stack(4, |e, name| {
        let name_pointer = e.call(FIXED_STRING_CONSTRUCT, &args![name, text]).u32();
        let sequence = e.call(FIND_SEQUENCE, &args![manager, name_pointer]).u32();
        e.call(FIXED_STRING_DESTRUCT, &args![name]);
        sequence
    })
}

/// Deactivates the manager's sequences and starts the sequence
/// (`0047aab0(sequence, 0, 0, 1.0, 0.0, 0)`, `0047aa40(1)`, the sequence's `0098adb0` with
/// `-3.4028235e38`).
fn start_sequence(e: &mut Engine, manager: u32, sequence: u32) {
    e.call(DEACTIVATE_ALL, &args![manager, 0.0f32]);
    e.call(
        ACTIVATE_SEQUENCE,
        &args![manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
    );
    e.call(MANAGER_FLAG, &args![manager, 1u32]);
    let lowest = x87_store32(-x87_load32(e.mem.u32(FLOAT_MAX)));
    e.call(SEQUENCE_SET_FLOAT, &args![sequence, lowest]);
}

/// The collision layer word of a node: `004b5260`, `006fa820` and `0043b4f0` then
/// `004a3a20`, or `005dbe10` without a world object.
fn node_layer(e: &mut Engine, node: u32) -> u32 {
    let collision = e.call(FIND_FIRST_COLLISION_OBJECT, &args![node]).u32();
    let object = if collision != 0 {
        e.call(COLLISION_OBJECT_WORLD_OBJECT, &args![collision])
            .u32()
    } else {
        0
    };
    if object != 0 {
        e.with_stack(4, |e, out| {
            let filter = e.call(WORLD_OBJECT_FILTER, &args![object, out]).u32();
            e.call(FILTER_LAYER, &args![filter]).u32()
        })
    } else {
        e.call(DEFAULT_LAYER, &[]).u32()
    }
}

/// The collision layer word of an actor (`00931ed0`, `004a3a20`).
fn actor_layer(e: &mut Engine, actor: u32) -> u32 {
    e.with_stack(4, |e, out| {
        let info = e.call(ACTOR_COLLISION_INFO, &args![actor, out]).u32();
        e.call(FILTER_LAYER, &args![info]).u32()
    })
}

/// Makes the flight sound handle again (when the projectile form has a flight sound):
/// releases a valid one, then assigns a new one from `00933150`.
fn restart_flight_sound(e: &mut Engine, this: Ptr) {
    let form = e.call(BASE_FORM, &args![this]).u32();
    if e.call(PROJECTILE_FLIGHT_SOUND, &args![form]).u32() == 0 {
        return;
    }
    let form = e.call(BASE_FORM, &args![this]).u32();
    let sound = e.call(PROJECTILE_FLIGHT_SOUND, &args![form]).u32();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    let handle = this.addr().wrapping_add(0xb4);
    if e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
        e.call(SOUND_HANDLE_RELEASE, &args![handle]);
    }
    e.with_stack(0x0c, |e, temporary| {
        let made = e
            .call(
                MAKE_SOUND_HANDLE,
                &args![this, temporary, id, 1u32, 0x4000_0102u32, 1u32],
            )
            .u32();
        e.call(SOUND_HANDLE_ASSIGN, &args![handle, made]);
        e.call(SOUND_HANDLE_DESTRUCT, &args![temporary]);
    });
}

/// `0081c320` on the light (+0xC0) with the time, when there is one.
fn update_light(e: &mut Engine, this: Ptr, time: f32) {
    let light = e.mem.u32(this.addr().wrapping_add(0xc0));
    if light != 0 {
        e.call(
            MAGIC_LIGHT_UPDATE,
            &args![light, x87_quiet_bits(time.to_bits())],
        );
    }
}

// Typed from 0080f810
/// `MagicBallProjectile::MagicBallProjectile` (Xbox PDB; `thiscall`, `RET 0x30`): the
/// `MagicProjectile` constructor with the first four words and the two points (passed on
/// unchanged), the two vtables, the sound handle (+0xB4), +0x88 = the projectile form's
/// speed times the setting at `011d16f8`, +0xAC = 0, +0xA8 = `0.0`, +0xB0 = `1.0`, +0xC0 =
/// null; then `00570f70(location)` (or `0081e570(0)` without one),
/// [`magic_ball_projectile_init_3d`], [`fn_0080feb0`], the controller's velocity set to
/// `(-3.4028235e38, 0, 0, 0)` ([`fn_0080fb00`]), the cell's `AddReference`, the flight
/// sound, the light handed over (`MagicLight::Transfer`, kept at +0xC0),
/// `CheckShotBehindWall`, [`fn_0080fae0`] with the setting at `011d1c28` for casters other
/// than the player, and `00484b60(0x10000000)`. Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn magic_ball_projectile_constructor(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    first_x: u32,
    first_y: u32,
    first_z: u32,
    second_x: u32,
    second_y: u32,
    second_z: u32,
    location: u32,
    light: u32,
) -> Ptr {
    e.call(
        MAGIC_PROJECTILE_CONSTRUCTOR,
        &args![
            this, word_1, word_2, word_3, word_4, first_x, first_y, first_z, second_x, second_y,
            second_z
        ],
    );
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_BALL_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BALL_PROJECTILE_SECOND_VTABLE);
    e.call(SOUND_HANDLE_CONSTRUCT, &args![base.wrapping_add(0xb4)]);
    let form = e.call(BASE_FORM, &args![this]).u32();
    let speed = e.call(PROJECTILE_SPEED, &args![form]).f64();
    let scale = e.call(SETTING_VALUE, &args![SPEED_SETTING]).u32();
    let value = x87_store32(x87_mul(x87_load32(e.mem.u32(scale)), speed));
    e.mem.set_u32(base.wrapping_add(0x88), value);
    e.mem.set_u32(base.wrapping_add(0xac), 0);
    e.mem.set_u32(base.wrapping_add(0xa8), 0.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xb0), 1.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xc0), 0);
    if location != 0 {
        e.call(PROJECTILE_WITH_LOCATION, &args![this, location]);
    } else {
        e.call(PROJECTILE_WITHOUT_LOCATION, &args![this, 0u32]);
    }
    typed_call!(FAMILY, 0x0080_fcf0, magic_ball_projectile_init_3d(e, this));
    typed_call!(FAMILY, 0x0080_feb0, fn_0080feb0(e, this));
    e.with_stack(0x10, |e, velocity| {
        let lowest = x87_store32(-x87_load32(e.mem.u32(FLOAT_MAX)));
        e.call(
            VECTOR4_SET,
            &args![velocity, lowest, 0.0f32, 0.0f32, 0.0f32],
        );
        let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).ptr();
        typed_call!(FAMILY, 0x0080_fb00, fn_0080fb00(e, controller, velocity));
    });
    let cell = e.call(PARENT_CELL, &args![this]).u32();
    e.call(CELL_ADD_REFERENCE, &args![cell, this, 0u32]);
    restart_flight_sound(e, this);
    if light != 0 {
        e.call(MAGIC_LIGHT_TRANSFER, &args![light, this]);
        e.mem.set_u32(base.wrapping_add(0xc0), light);
    }
    e.call(CHECK_SHOT_BEHIND_WALL, &args![this]);
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fae0, fn_0080fae0(e, f32::from_bits(value)));
    }
    e.call(FORM_SET_FLAG, &args![this, 0x1000_0000u32]);
    this
}

// Typed from 0080fae0
/// Unnamed in the engine map (`cdecl`, one `float`): adds it to the running total at
/// `011dc778` (x87 `FADD`, stored as `float`).
pub fn fn_0080fae0(e: &mut Engine, value: f32) {
    let total = x87_add(
        x87_load32(e.mem.u32(RUNNING_TOTAL)),
        x87_m32(value.to_bits()),
    );
    e.mem.set_u32(RUNNING_TOTAL, x87_store32(total));
}

// Typed from 0080fb30
/// The `MagicBallProjectile` destructor (unnamed in the engine map): puts back the two
/// vtables, takes the setting at `011d1c28` back off the running total ([`fn_0080fc90`]) for
/// casters other than the player, stops and releases a valid sound handle (+0xB4), deletes
/// the light (+0xC0, [`fn_0080fcc0`] with 1) and clears it, destroys the handle and runs
/// `MagicProjectile::~MagicProjectile`.
pub fn fn_0080fb30(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_BALL_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BALL_PROJECTILE_SECOND_VTABLE);
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fc90, fn_0080fc90(e, f32::from_bits(value)));
    }
    let handle = base.wrapping_add(0xb4);
    if e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
        e.call(SOUND_HANDLE_STOP, &args![handle]);
        if e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
            e.call(SOUND_HANDLE_RELEASE, &args![handle]);
        }
    }
    // The exe tests the word, then its copy.
    let light = e.mem.u32(base.wrapping_add(0xc0));
    let object = light;
    if light != 0 && object != 0 {
        typed_call!(FAMILY, 0x0080_fcc0, fn_0080fcc0(e, Ptr::new(object), 1));
    }
    e.mem.set_u32(base.wrapping_add(0xc0), 0);
    e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
    e.call(MAGIC_PROJECTILE_DESTRUCTOR, &args![this]);
}

// Typed from 0080fb00
/// Unnamed in the engine map. Looks up the proxy of `this` (`004ae750`) and, when there is
/// one, runs the proxy's linear velocity setter (`00cac960`) with `vector`.
pub fn fn_0080fb00(e: &mut Engine, this: Ptr, vector: Ptr) {
    let proxy = proxy_of(e, this);
    if proxy != 0 {
        e.call(PROXY_SET_LINEAR_VELOCITY, &args![proxy, vector]);
    }
}

// Typed from 0080fc90
/// Unnamed in the engine map (`cdecl`, one `float`): takes `00404010(0.0, value)` off the
/// running total at `011dc778` (x87 `FSUBR`, stored as `float`).
pub fn fn_0080fc90(e: &mut Engine, value: f32) {
    let part = e
        .call(TOTAL_PART, &args![0.0f32, x87_quiet_bits(value.to_bits())])
        .f64();
    let total = x87_sub(x87_m32(e.mem.u32(RUNNING_TOTAL)), part);
    e.mem.set_u32(RUNNING_TOTAL, x87_store32(total));
}

// Typed from 0080fcc0
/// The `MagicLight` scalar deleting destructor (unnamed in the engine map; `thiscall`,
/// `RET 4`): the destructor body `0081c240`, then `operator delete` when bit 0 of the flags
/// is set. Returns `this`.
pub fn fn_0080fcc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(MAGIC_LIGHT_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 0080fcf0
/// `MagicBallProjectile::Init3D` (Xbox PDB). With a node (slot +0x1D0): its scale is +0xB0,
/// its translation the slot +0x1F4 point, its rotation the matrix of the reference's angles
/// (`00a59660(z, x, y)`), then `ProcessSelectiveUpdate`; when the node has a controller
/// manager with a `"SpecialIdle_Projectile"` sequence, the sequence is started and the node
/// updated with the frame time (`011c3c08`) minus `0.1`.
pub fn magic_ball_projectile_init_3d(e: &mut Engine, this: Ptr) {
    let node = node(e, this);
    if node == 0 {
        return;
    }
    let scale = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0xb0)));
    e.call(NODE_SET_SCALE, &args![node, scale]);
    let position = e.vcall(this.addr(), 0x1f4, &[]).u32();
    e.call(NODE_SET_TRANSLATE, &args![node, position]);
    let angles = e.call(ANGLES, &args![this]).u32();
    let x = e.mem.u32(angles);
    let y = e.mem.u32(angles.wrapping_add(4));
    let z = e.mem.u32(angles.wrapping_add(8));
    e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        e.call(
            MATRIX_FROM_ANGLES,
            &args![
                matrix,
                x87_quiet_bits(z),
                x87_quiet_bits(x),
                x87_quiet_bits(y)
            ],
        );
        e.call(NODE_SET_ROTATE, &args![node, matrix]);
    });
    e.call(PROCESS_SELECTIVE_UPDATE, &args![node]);
    let manager = controller_manager(e, node);
    if manager == 0 {
        return;
    }
    let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_PROJECTILE);
    if sequence == 0 {
        return;
    }
    start_sequence(e, manager, sequence);
    let time = x87_store32(x87_sub(x87_load32(e.mem.u32(FRAME_TIME)), e.mem.f64(TENTH)));
    e.with_stack(0x0c, |e, update| {
        e.call(UPDATE_DATA_INIT, &args![update, time, 1u32, 0u32]);
        e.call(NODE_UPDATE, &args![node, update]);
    });
}

// Typed from 0080feb0
/// Unnamed in the engine map: sets up the projectile's character controller, only while
/// the object at +0x68 exists and its `0045cd60` answers zero. Without a controller
/// (`GetCharController`) it builds one: a construction info (`00c6da50(1)`) given `1.0`
/// ([`fn_00810550`]), the node, the position ([`fn_00810510`]), the cell's world, `0.0`, a
/// sphere shape (`1.0`, 1), the flag 0 ([`fn_00810530`]), the collision layer 7 with the
/// group of the caster actor, of a caster reference's node or of this node (0 when the
/// save/load manager's `0047c850` is true) and 6 ([`fn_00810570`]); the controller (0x660
/// bytes, `00806eb0`) gets `1.0` ([`fn_008106b0`]), `00525420`'s flag ([`fn_00810610`]),
/// 1 ([`fn_008105e0`]), is handed (in an `NiPointer`) to the +0x68 object's slot +0x290 and
/// gets `this` ([`fn_00810640`]). Then, for the controller: `0057b1d0` with the cell's water
/// height (`-3.4028235e38` without cell or world), the world, the node (with wireframe and
/// motion set up when the world's `004bae00` is true), and, in a world, the position (8
/// higher when the world changed, the old world's objects removed) and the world's slot
/// +0xD0 add.
pub fn fn_0080feb0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(0x68));
    if object == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, object)) != 0 {
        return;
    }
    let mut controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
    let cell = e.call(PARENT_CELL, &args![this]).u32();
    let world = if cell != 0 {
        e.call(CELL_HAVOK_WORLD, &args![cell]).u32()
    } else {
        0
    };
    if controller == 0 {
        controller = e.with_stack(0xc8, |e, info| build_controller(e, this, info, world));
    }
    if controller == 0 {
        return;
    }
    if cell != 0 && world != 0 {
        let height = x87_store32(e.call(CELL_WATER_HEIGHT, &args![cell]).f64());
        e.call(CONTROLLER_SET_FLOAT, &args![controller, height]);
    } else {
        let lowest = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
        e.call(CONTROLLER_SET_FLOAT, &args![controller, lowest]);
    }
    let old_world = e.call(CONTROLLER_WORLD, &args![controller]).u32();
    e.call(CONTROLLER_SET_WORLD, &args![controller, world]);
    let node = node(e, this);
    let current = typed_call!(FAMILY, 0x0081_0660, fn_00810660(e, Ptr::new(controller)));
    let mut changed = true;
    if current != node {
        e.call(CONTROLLER_SET_NODE, &args![controller, node]);
        if world != 0 && e.call(WORLD_FLAG, &args![world]).bool() {
            e.vcall(controller, 0xd0, &args![0u32]);
            let object = typed_call!(FAMILY, 0x0081_0660, fn_00810660(e, Ptr::new(controller)));
            e.call(SET_WIREFRAME, &args![object, 1u32]);
        }
        e.call(WORLD_SET_MOTION, &args![node, 4u32, 1u32, 0u32, 1u32]);
        changed = true;
    }
    let [x, y, mut z] = position_words(e, this);
    if old_world != world {
        if old_world != 0 {
            e.call(WORLD_REMOVE_OBJECTS, &args![node, 1u32, 0u32]);
        }
        z = x87_store32(x87_add(x87_load32(z), e.mem.f64(EIGHT)));
        changed = true;
    }
    if world == 0 {
        return;
    }
    e.with_stack(0x0c, |e, position| {
        e.mem.set_u32(position.addr(), x);
        e.mem.set_u32(position.addr().wrapping_add(4), y);
        e.mem.set_u32(position.addr().wrapping_add(8), z);
        e.call(CONTROLLER_SET_POSITION, &args![controller, position]);
    });
    if changed {
        let layer = e.with_stack(4, |e, filter| {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            e.call(FILTER_LAYER, &args![filter]).u32()
        });
        e.vcall(world, 0xd0, &args![node, 1u32, 0u32, layer, 0u32]);
    } else {
        // `changed` starts true and is only ever set true, so this is never reached; it is
        // translated as the exe has it.
        e.call(WORLD_UPDATE_POSITION, &args![node, 1u32, 0u32]);
    }
}

/// [`fn_0080feb0`]'s controller construction on the local construction info.
fn build_controller(e: &mut Engine, this: Ptr, info: Ptr, world: u32) -> u32 {
    let base = this.addr();
    e.call(CONTROLLER_INFO_CONSTRUCT, &args![info, 1u32]);
    typed_call!(FAMILY, 0x0081_0550, fn_00810550(e, info, 1.0));
    let node_object = node(e, this);
    e.call(CONTROLLER_INFO_SET_NODE, &args![info, node_object]);
    let position = e.vcall(base, 0x1f4, &[]).ptr();
    typed_call!(FAMILY, 0x0081_0510, fn_00810510(e, info, position));
    e.call(CONTROLLER_INFO_SET_WORLD, &args![info, world]);
    e.call(CONTROLLER_INFO_SET_FLOAT, &args![info, 0.0f32]);
    let block = e.call(ALLOCATE_OBJECT, &args![0x14u32]).u32();
    let shape = if block != 0 {
        e.call(SPHERE_SHAPE_CONSTRUCTOR, &args![block, 1.0f32, 1u32])
            .u32()
    } else {
        0
    };
    typed_call!(FAMILY, 0x0081_05c0, fn_008105c0(e, info, shape));
    typed_call!(FAMILY, 0x0081_0530, fn_00810530(e, info, 0));
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if e.call(SAVE_LOAD_FLAG, &args![manager]).bool() {
        typed_call!(FAMILY, 0x0081_0590, fn_00810590(e, info, 7, 0));
    } else {
        let reference = caster_reference(e, this);
        let layer = if reference != 0 {
            if e.vcall(reference, 0x100, &[]).bool() {
                actor_layer(e, reference)
            } else {
                let reference_node = e.vcall(reference, 0x1d0, &[]).u32();
                node_layer(e, reference_node)
            }
        } else {
            let own_node = node(e, this);
            node_layer(e, own_node)
        };
        typed_call!(FAMILY, 0x0081_0590, fn_00810590(e, info, 7, layer));
    }
    typed_call!(FAMILY, 0x0081_0570, fn_00810570(e, info, 6));
    let block = e.call(ALLOCATE_CONTROLLER, &args![0x660u32]).u32();
    let made = if block != 0 {
        e.call(CHARACTER_CONTROLLER_CONSTRUCTOR, &args![block, info, this])
            .u32()
    } else {
        0
    };
    typed_call!(FAMILY, 0x0081_06b0, fn_008106b0(e, Ptr::new(made), 1.0));
    let flag = e.call(CONTROLLER_FLAG_SOURCE, &[]).u8();
    typed_call!(FAMILY, 0x0081_0610, fn_00810610(e, Ptr::new(made), flag));
    typed_call!(FAMILY, 0x0081_05e0, fn_008105e0(e, Ptr::new(made), 1));
    // The argument is an `NiPointer` built in its stack slot; the callee owns it.
    let holder = e.with_stack(4, |e, slot| {
        e.call(POINTER_CONSTRUCT, &args![slot, made]);
        e.mem.u32(slot.addr())
    });
    let object = e.mem.u32(base.wrapping_add(0x68));
    e.vcall(object, 0x290, &args![holder]);
    typed_call!(FAMILY, 0x0081_0640, fn_00810640(e, Ptr::new(made), base));
    e.call(CONTROLLER_INFO_DESTRUCT, &args![info]);
    made
}

// Typed from 00810510
/// Unnamed in the engine map. `thiscall`, `RET 4`: hands `this` (as the destination) and the
/// pointer it was given (the source) to `004a3e00`, the scaled vector copy.
pub fn fn_00810510(e: &mut Engine, this: Ptr, source: Ptr) {
    e.call(VECTOR_SCALE_COPY, &args![this, source]);
}

// Typed from 00810530
/// Unnamed in the engine map (`thiscall`, `RET 4`): stores the byte argument at `+0x94` of
/// `this` (the class is unconfirmed; `00408e40` calls the neighbouring `00810570` on an
/// `EffectSetting`).
pub fn fn_00810530(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x94), value);
}

// Typed from 00810550
/// Unnamed in the engine map. `thiscall`, `RET 4`: copies the float argument to `+0x8c` of `this`
/// with `FLD`/`FSTP` (a signalling NaN is stored quiet).
pub fn fn_00810550(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x8c),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00810570
/// Unnamed in the engine map (`thiscall`, `RET 4`): stores the word argument at `+0x9c` of
/// `this` (`EffectSettingCollection` passes its sixth value through it).
pub fn fn_00810570(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x9c), value);
}

// Typed from 00810590
/// Unnamed in the engine map (`thiscall`, `RET 8`): `006222c0` on the object at +0x84 with
/// the two words and 0.
pub fn fn_00810590(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(
        INFO_FILTER_SET,
        &args![this.addr().wrapping_add(0x84), first, second, 0u32],
    );
}

// Typed from 008105c0
/// Unnamed in the engine map (`thiscall`, `RET 4`): assigns the pointer to the `NiPointer`
/// at +0xA0 (`0066b0d0`).
pub fn fn_008105c0(e: &mut Engine, this: Ptr, object: u32) {
    e.call(
        POINTER_ASSIGN,
        &args![this.addr().wrapping_add(0xa0), object],
    );
}

// Typed from 008105e0
/// Unnamed in the engine map (`thiscall`, `RET 4`): `00629670` on the object at +0x410 with
/// the mask `0x80000` and the flag byte (zero-extended).
pub fn fn_008105e0(e: &mut Engine, this: Ptr, flag: u8) {
    e.call(
        FLAG_SET_OR_CLEAR,
        &args![this.addr().wrapping_add(0x410), 0x0008_0000u32, flag],
    );
}

// Typed from 00810610
/// Unnamed in the engine map. `thiscall`, `RET 4`: calls `00629670` on the object at `this + 0x410`
/// with the mask `0x100000` and the flag byte it was given (zero-extended).
pub fn fn_00810610(e: &mut Engine, this: Ptr, flag: u8) {
    e.call(
        FLAG_SET_OR_CLEAR,
        &args![this.addr().wrapping_add(0x410), 0x0010_0000u32, flag],
    );
}

// Typed from 00810640
/// Unnamed in the engine map. `thiscall`, `RET 4`: calls `00c6e050` on `this` with `1000` and the
/// word it was given.
pub fn fn_00810640(e: &mut Engine, this: Ptr, value: u32) {
    e.call(CHARACTER_CONTROLLER_CALL, &args![this, 1000u32, value]);
}

// Typed from 00810660
/// Unnamed in the engine map. A fastcall: the object at `*(this + 0x594)` (read through
/// `00559450`), or null when that is null; otherwise what `bhkWorldObject::GetAVObject`
/// (`00c85c80`) answers for it with a zero argument. The decompiler hangs the zero on the wrong
/// call; the disassembly pushes it for `GetAVObject`.
pub fn fn_00810660(e: &mut Engine, this: Ptr) -> u32 {
    let slot = this.addr().wrapping_add(0x594);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0 {
        return 0;
    }
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    e.call(WORLD_OBJECT_GET_AV_OBJECT, &args![object, 0u32])
        .u32()
}

// Typed from 008106b0
/// Unnamed in the engine map (`thiscall`, `RET 4`): stores the `float` at +0x548 (`FLD` /
/// `FSTP`: a signalling NaN is stored quiet).
pub fn fn_008106b0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x548),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008106d0
/// Unnamed in the engine map (`thiscall`, `RET 4`: the elapsed time): the ball's update.
/// At 60 or more (the `double` at `01012638`) slot +0xC4 runs with 1; below `0.0` (or
/// unordered) nothing more happens. By state (+0xAC; 0 becomes 1):
///
/// - 1 (flying): stops when `00440d80` is true; when the position's z is at or below
///   `004587d0` of the controller's [`fn_00810a80`], slot +0x304 (the position, 0, 0, 1);
///   slot +0x250 moves it by `(0, +0x88 * time, 0)` (time, the point, 0xF); when slot +0x30C
///   answers true, the node follows, the distance moved is added to +0x8C and, beyond the
///   setting at `011d1d00`, slot +0xC4 runs with 1; the light (+0xC0) is updated;
/// - 2 (exploding): when the node's controller manager has no `"SpecialIdle_AreaEffect"`
///   sequence, or it has run out (its `00508100` below its `00508120`, or `008041a0` zero),
///   deactivates the manager, disables the reference and runs slot +0xC4 with 1 (slot first,
///   then the disabling, without a manager); the light is updated.
pub fn fn_008106d0(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let time_value = x87_load32(time.to_bits());
    // FCOMP / TEST AH,1 / JNZ: the slot runs when not below and ordered.
    let sixty = e.mem.f64(SIXTY);
    if time_value >= sixty {
        e.vcall(base, 0xc4, &args![1u32]);
    }
    let zero = e.mem.f64(ZERO);
    if !(time_value >= zero) {
        return;
    }
    let mut state = e.mem.u32(base.wrapping_add(0xac));
    if state == 0 {
        e.mem.set_u32(base.wrapping_add(0xac), 1);
        state = 1;
    }
    match state {
        1 => ball_fly(e, this, time),
        2 => {
            let node = node(e, this);
            let manager = controller_manager(e, node);
            if manager != 0 {
                let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
                let finished = if sequence == 0 {
                    true
                } else {
                    let first = e.call(SEQUENCE_FIRST_FLOAT, &args![sequence]).f64();
                    let second = e.call(SEQUENCE_SECOND_FLOAT, &args![sequence]).f64();
                    // FCOMP / TEST AH,5 / JNP: finished when the second is below.
                    second < first || e.call(SEQUENCE_WORD, &args![sequence]).u32() == 0
                };
                if finished {
                    e.call(DEACTIVATE_ALL, &args![manager, 0.0f32]);
                    e.call(FORM_SET_DISABLED, &args![this, 1u32]);
                    e.vcall(base, 0xc4, &args![1u32]);
                }
            } else {
                e.vcall(base, 0xc4, &args![1u32]);
                e.call(FORM_SET_DISABLED, &args![this, 1u32]);
            }
            update_light(e, this, time);
        }
        _ => {}
    }
}

/// [`fn_008106d0`]'s flying state.
fn ball_fly(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).ptr();
    let height = x87_store32(typed_call!(FAMILY, 0x0081_0a80, fn_00810a80(e, controller)));
    let limit = e.call(HEIGHT_OFFSET, &args![height]).f64();
    let position = e.vcall(base, 0x1f4, &[]).u32();
    let z = x87_load32(e.mem.u32(position.wrapping_add(8)));
    // TEST AH,0x41 / JP: on when below or equal (ordered).
    if z <= limit {
        let [x, y, z] = position_words(e, this);
        e.vcall(base, 0x304, &args![x, y, z, 0u32, 0u32, 1u32]);
    }
    e.with_stack(0x30, |e, locals| {
        let step = locals.addr();
        let before = step.wrapping_add(0x0c);
        let now = step.wrapping_add(0x18);
        let difference = step.wrapping_add(0x24);
        let speed = x87_store32(x87_mul(
            x87_load32(e.mem.u32(base.wrapping_add(0x88))),
            x87_m32(time.to_bits()),
        ));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, step, 0.0f32, speed, 0.0f32)
        );
        let start = position_words(e, this);
        let mut offset = 0u32;
        for word in start {
            e.mem.set_u32(before.wrapping_add(offset), word);
            offset += 4;
        }
        e.vcall(
            base,
            0x250,
            &args![x87_quiet_bits(time.to_bits()), step, 0xfu32],
        );
        if !e.vcall(base, 0x30c, &[]).bool() {
            return;
        }
        let current = position_words(e, this);
        let mut offset = 0u32;
        for word in current {
            e.mem.set_u32(now.wrapping_add(offset), word);
            offset += 4;
        }
        if node(e, this) != 0 {
            let node = node(e, this);
            e.call(NODE_SET_TRANSLATE, &args![node, now]);
        }
        let out = e
            .call(POINT_DIFFERENCE, &args![now, difference, before])
            .u32();
        let length = e.call(POINT_LENGTH, &args![out]).f64();
        let travelled = base.wrapping_add(0x8c);
        let sum = x87_add(length, x87_m32(e.mem.u32(travelled)));
        e.mem.set_u32(travelled, x87_store32(sum));
        let limit = e.call(SETTING_VALUE, &args![DISTANCE_SETTING]).u32();
        let distance = x87_load32(e.mem.u32(travelled));
        let limit = x87_load32(e.mem.u32(limit));
        // FCOMPP (the limit against the distance) / TEST AH,5 / JP: on when the limit is
        // below.
        if limit < distance {
            e.vcall(base, 0xc4, &args![1u32]);
        }
        update_light(e, this, time);
    });
}

// Typed from 00810a80
/// Unnamed in the engine map (`thiscall`): the `float` at +0x53C in `ST0` (`FLD`: a
/// signalling NaN is quieted).
pub fn fn_00810a80(e: &mut Engine, this: Ptr) -> f64 {
    x87_load32(e.mem.u32(this.addr().wrapping_add(0x53c)))
}

// Typed from 00810aa0
/// Unnamed in the engine map (`thiscall`, `RET 0x18`: a point by value, a word passed on to
/// `0081f000`, the reference hit, a flag byte): the ball explodes. Nothing happens when the
/// reference is an actor (slot +0x100) whose `008ace90` is true. +0xB0 = the effect item's
/// area times `fMagicAreaScale`, lowered to `fMagicAreaScaleMax` / raised to
/// `fMagicAreaScaleMin`; the reference moves to the point (`SetLocationOnReference`); with a
/// node, `0081f000` (the point, the offset at `011a9478` through the node's transform, the
/// word), and, without the flag, the node moves there and its `"AreaEffect"` child (slot
/// +0x9C) is scaled to +0xB0; a valid sound is stopped; without the flag the controller
/// runs slot +0x310 when its object has flag `0x8000` and its collision filter gets bit
/// `0x4000` ([`fn_00810f90`], [`bhk_character_controller_set_collision_filter`]); the state
/// (+0xAC) becomes 2; without the flag the caster's `FindTargets_ov2` runs; a
/// `"SpecialIdle_AreaEffect"` sequence is started (the light fading over `0.75` of its
/// `00508100`); without the flag, the impact sound plays at the position.
#[allow(clippy::too_many_arguments)]
pub fn fn_00810aa0(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    passed: u32,
    reference: u32,
    flag: u8,
) {
    let base = this.addr();
    let actor = if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
        reference
    } else {
        0
    };
    if actor != 0 && e.call(ACTOR_STOPS_EXPLOSION, &args![actor]).bool() {
        return;
    }
    let item = e.call(PROJECTILE_EFFECT_ITEM, &args![this]).u32();
    let area = e.call(EFFECT_ITEM_GET_AREA, &args![item]).i32();
    let scale_value = e.call(SETTING_VALUE, &args![AREA_SCALE]).u32();
    let scale = x87_store32(x87_mul(x87_load32(e.mem.u32(scale_value)), f64::from(area)));
    let scale_field = base.wrapping_add(0xb0);
    e.mem.set_u32(scale_field, scale);
    let max = e.call(SETTING_VALUE, &args![AREA_SCALE_MAX]).u32();
    let current = x87_load32(e.mem.u32(scale_field));
    // FCOMPP (the maximum against the scale) / TEST AH,5 / JP: lowered when the maximum is
    // below.
    if x87_load32(e.mem.u32(max)) < current {
        let max = setting_bits(e, AREA_SCALE_MAX);
        e.mem.set_u32(scale_field, max);
    } else {
        let min = e.call(SETTING_VALUE, &args![AREA_SCALE_MIN]).u32();
        let current = x87_load32(e.mem.u32(scale_field));
        // FCOMPP / TEST AH,0x41 / JNZ: raised when the minimum is above.
        if x87_load32(e.mem.u32(min)) > current {
            let min = setting_bits(e, AREA_SCALE_MIN);
            e.mem.set_u32(scale_field, min);
        }
    }
    let flag = flag != 0;
    // The point argument lives in the caller's stack; `SetLocationOnReference` gets its
    // address.
    e.with_stack(0x0c, |e, point| {
        let point = point.addr();
        e.mem.set_u32(point, x);
        e.mem.set_u32(point.wrapping_add(4), y);
        e.mem.set_u32(point.wrapping_add(8), z);
        e.call(SET_LOCATION_ON_REFERENCE, &args![this, point]);
        let node = node(e, this);
        if node != 0 {
            let transform = e.call(NODE_TRANSFORM, &args![node]).u32();
            let offset = e.with_stack(0x0c, |e, out| {
                let moved = e
                    .call(TRANSFORM_APPLY, &args![transform, out, EXPLOSION_OFFSET])
                    .u32();
                [
                    e.mem.u32(moved),
                    e.mem.u32(moved.wrapping_add(4)),
                    e.mem.u32(moved.wrapping_add(8)),
                ]
            });
            let at = [
                e.mem.u32(point),
                e.mem.u32(point.wrapping_add(4)),
                e.mem.u32(point.wrapping_add(8)),
            ];
            e.call(
                PROJECTILE_EXPLODE_AT,
                &args![this, at[0], at[1], at[2], offset[0], offset[1], offset[2], passed],
            );
        }
        if node != 0 && !flag {
            e.call(NODE_SET_TRANSLATE, &args![node, point]);
            let child = e.with_stack(4, |e, name| {
                let name_pointer = e
                    .call(FIXED_STRING_CONSTRUCT, &args![name, TEXT_AREA_EFFECT])
                    .u32();
                let child = e.vcall(node, 0x9c, &args![name_pointer]).u32();
                e.call(FIXED_STRING_DESTRUCT, &args![name]);
                child
            });
            if child != 0 {
                let scale = x87_quiet_bits(e.mem.u32(scale_field));
                e.call(NODE_SET_SCALE, &args![child, scale]);
            }
        }
    });
    let handle = base.wrapping_add(0xb4);
    if e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() {
        e.call(SOUND_HANDLE_STOP, &args![handle]);
    }
    if e.call(GET_CHAR_CONTROLLER, &args![this]).u32() != 0 && !flag {
        let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
        if e.call(
            CONTROLLER_HAS_FLAG,
            &args![controller.wrapping_add(0x410), 0x8000u32],
        )
        .u32()
            != 0
        {
            e.vcall(base, 0x310, &[]);
        }
        e.with_stack(4, |e, filter| {
            let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            typed_call!(FAMILY, 0x0081_0f90, fn_00810f90(e, filter, 1));
            let word = e.mem.u32(filter.addr());
            let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).ptr();
            typed_call!(
                FAMILY,
                0x0081_0ff0,
                bhk_character_controller_set_collision_filter(e, controller, word)
            );
        });
    }
    e.mem.set_u32(base.wrapping_add(0xac), 2);
    if !flag {
        let [px, py, pz] = position_words(e, this);
        let cell = e.call(PARENT_CELL, &args![this]).u32();
        let kind = typed_call!(FAMILY, 0x0081_0fd0, fn_00810fd0(e, this));
        let caster = e.call(PROJECTILE_CASTER, &args![this]).u32();
        e.call(
            FIND_TARGETS_OV2,
            &args![caster, kind, cell, px, py, pz, this, reference, 0u32, 1.0f32, 1.0f32],
        );
    }
    let node = node(e, this);
    let manager = controller_manager(e, node);
    if manager != 0 {
        let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
        if sequence != 0 {
            start_sequence(e, manager, sequence);
            let light = e.mem.u32(base.wrapping_add(0xc0));
            if light != 0 {
                let length = e.call(SEQUENCE_SECOND_FLOAT, &args![sequence]).f64();
                let fade = x87_store32(x87_mul(length, e.mem.f64(THREE_QUARTERS)));
                e.call(MAGIC_LIGHT_FADE, &args![light, 0u32, fade]);
            }
        }
    }
    let form = e.call(BASE_FORM, &args![this]).u32();
    if e.call(PROJECTILE_IMPACT_SOUND, &args![form]).u32() != 0 && !flag {
        let form = e.call(BASE_FORM, &args![this]).u32();
        let sound = e.call(PROJECTILE_IMPACT_SOUND, &args![form]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        e.with_stack(0x0c, |e, handle| {
            let audio = e.call(AUDIO_INSTANCE, &[]).u32();
            e.call(GET_SOUND_HANDLE_BY_ID, &args![audio, handle, id, 0x102u32]);
            let [px, py, pz] = position_words(e, this);
            e.call(
                SOUND_HANDLE_SET_POSITION,
                &args![
                    handle,
                    x87_quiet_bits(px),
                    x87_quiet_bits(py),
                    x87_quiet_bits(pz)
                ],
            );
            e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
            e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
        });
    }
}

// Typed from 00810f90
/// Unnamed in the engine map (`thiscall`, `RET 4`): sets bit `0x4000` of the word at `this`
/// when the flag byte is non-zero, clears it otherwise.
pub fn fn_00810f90(e: &mut Engine, this: Ptr, set: u8) {
    let word = e.mem.u32(this.addr());
    if set != 0 {
        e.mem.set_u32(this.addr(), word | 0x4000);
    } else {
        e.mem.set_u32(this.addr(), word & 0xffff_bfff);
    }
}

// Typed from 00810fd0
/// Unnamed in the engine map (a fastcall): the word at `+0x98` of `this`.
pub fn fn_00810fd0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x98))
}

// Typed from 00810ff0
/// `bhkCharacterController::SetCollisionFilter` (engine map; `thiscall`, `RET 4`): with an
/// object at +0x594 (`00559450`), hands it the filter word (`00626cb0`).
pub fn bhk_character_controller_set_collision_filter(e: &mut Engine, this: Ptr, filter: u32) {
    let slot = this.addr().wrapping_add(0x594);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        e.call(OBJECT_SET_FILTER, &args![object, filter]);
    }
}

// Typed from 00811030
/// Unnamed in the engine map (`thiscall`): true when the state (+0xAC) is not 2 and
/// `00440d80` answers false.
pub fn fn_00811030(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0xac)) != 2
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
}

// Typed from 00811070
/// Unnamed in the engine map (`thiscall`, `RET 4`; the save size): the `MagicProjectile`
/// size (`0081e830`) plus 4 + 4, plus 4 for a save version (`008df040`) below 100, plus
/// 4 + 4, plus 4 in state 2 (16-bit arithmetic).
pub fn fn_00811070(e: &mut Engine, this: Ptr, buffer: u32) -> u16 {
    let mut size = 0u16;
    let base_size = e
        .call(MAGIC_PROJECTILE_SAVE_SIZE, &args![this, buffer])
        .u16();
    size = size.wrapping_add(base_size);
    size = size.wrapping_add(4);
    size = size.wrapping_add(4);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if e.call(SAVE_VERSION, &args![manager]).u8() < 100 {
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(4);
    size = size.wrapping_add(4);
    if e.mem.u32(this.addr().wrapping_add(0xac)) == 2 {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 00811110
/// Unnamed in the engine map (`thiscall`, `RET 4`; the save): `MagicProjectile::SaveGame`,
/// then +0xA8, +0x88, +0x8C (save version below 100 only), the state +0xAC (through the
/// save/load manager), +0xB0, and in state 2 the light's `00621b00` (`0.0` without a light),
/// 4 bytes each.
pub fn fn_00811110(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(MAGIC_PROJECTILE_SAVE_GAME, &args![this, buffer]);
    e.call(SAVE_DATA, &args![this, base.wrapping_add(0xa8), 4u32]);
    e.call(SAVE_DATA, &args![this, base.wrapping_add(0x88), 4u32]);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if e.call(SAVE_VERSION, &args![manager]).u8() < 100 {
        e.call(SAVE_DATA, &args![this, base.wrapping_add(0x8c), 4u32]);
    }
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    e.call(SAVE_WORD, &args![manager, base.wrapping_add(0xac), 4u32]);
    e.call(SAVE_DATA, &args![this, base.wrapping_add(0xb0), 4u32]);
    if e.mem.u32(base.wrapping_add(0xac)) == 2 {
        e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), 0.0f32.to_bits());
            let light = e.mem.u32(base.wrapping_add(0xc0));
            if light != 0 {
                let saved = e.call(MAGIC_LIGHT_GET_FLOAT, &args![light]).f64();
                e.mem.set_u32(value.addr(), x87_store32(saved));
            }
            e.call(SAVE_DATA, &args![this, value, 4u32]);
        });
    }
}

// Typed from 008111e0
/// Unnamed in the engine map (`thiscall`, `RET 8`; the load): slot +0x1C4, the
/// `MagicProjectile` load body `0081e980` with both words, then +0xA8, +0x88, +0x8C (save
/// version below 100 only), the state +0xAC (through the save/load manager), +0xB0, and in
/// state 2 a `float` loaded into a local and copied into +0xC0 (`00401460`), where
/// [`magic_ball_projectile_init_load_game`] takes it back.
pub fn fn_008111e0(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
    let base = this.addr();
    e.vcall(base, 0x1c4, &[]);
    e.call(MAGIC_PROJECTILE_LOAD_GAME, &args![this, buffer, version]);
    e.call(LOAD_DATA, &args![this, base.wrapping_add(0xa8), 4u32]);
    e.call(LOAD_DATA, &args![this, base.wrapping_add(0x88), 4u32]);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if e.call(SAVE_VERSION, &args![manager]).u8() < 100 {
        e.call(LOAD_DATA, &args![this, base.wrapping_add(0x8c), 4u32]);
    }
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    e.call(LOAD_WORD, &args![manager, base.wrapping_add(0xac), 4u32]);
    e.call(LOAD_DATA, &args![this, base.wrapping_add(0xb0), 4u32]);
    if e.mem.u32(base.wrapping_add(0xac)) == 2 {
        e.with_stack(4, |e, value| {
            e.call(LOAD_DATA, &args![this, value, 4u32]);
            e.call(COPY_MEMORY, &args![base.wrapping_add(0xc0), value, 4u32]);
        });
    }
}

// Typed from 008112c0
/// `MagicBallProjectile::InitLoadGame` (Xbox PDB; `thiscall`, `RET 8`):
/// `MagicProjectile::InitLoadGame`, [`magic_ball_projectile_init_3d`], the cell's
/// `AddReference`; outside state 2 the flight sound handle is made again; the node is scaled
/// to +0xB0; the word at +0xC0 (the `float` the load left there) is copied into a local and
/// +0xC0 cleared; with a node and a light form, a new `MagicLight` (0x1C bytes, `0081bf80`
/// with the light form's id and the node) goes to +0xC0, and in state 2 it fades over `0.75`
/// of the `"SpecialIdle_AreaEffect"` sequence's `00508100` and gets the saved `float`
/// (`00621b20`).
pub fn magic_ball_projectile_init_load_game(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
    let base = this.addr();
    e.call(
        MAGIC_PROJECTILE_INIT_LOAD_GAME,
        &args![this, buffer, version],
    );
    typed_call!(FAMILY, 0x0080_fcf0, magic_ball_projectile_init_3d(e, this));
    let cell = e.call(PARENT_CELL, &args![this]).u32();
    e.call(CELL_ADD_REFERENCE, &args![cell, this, 0u32]);
    if e.mem.u32(base.wrapping_add(0xac)) != 2 {
        restart_flight_sound(e, this);
    }
    if node(e, this) != 0 {
        let scale = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xb0)));
        let node = node(e, this);
        e.call(NODE_SET_SCALE, &args![node, scale]);
    }
    e.with_stack(4, |e, saved| {
        e.call(COPY_MEMORY, &args![saved, base.wrapping_add(0xc0), 4u32]);
        e.mem.set_u32(base.wrapping_add(0xc0), 0);
        if node(e, this) == 0 {
            return;
        }
        let form = e.call(BASE_FORM, &args![this]).u32();
        if e.call(PROJECTILE_LIGHT, &args![form]).u32() == 0 {
            return;
        }
        let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
        let light = if block != 0 {
            let node = node(e, this);
            let form = e.call(BASE_FORM, &args![this]).u32();
            let light_form = e.call(PROJECTILE_LIGHT, &args![form]).u32();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, light_form));
            e.call(MAGIC_LIGHT_CONSTRUCTOR, &args![block, id, node])
                .u32()
        } else {
            0
        };
        e.mem.set_u32(base.wrapping_add(0xc0), light);
        if e.mem.u32(base.wrapping_add(0xac)) != 2 || e.mem.u32(base.wrapping_add(0xc0)) == 0 {
            return;
        }
        let node = node(e, this);
        let manager = controller_manager(e, node);
        if manager == 0 {
            return;
        }
        let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
        if sequence == 0 {
            return;
        }
        let length = e.call(SEQUENCE_SECOND_FLOAT, &args![sequence]).f64();
        let fade = x87_store32(x87_mul(length, e.mem.f64(THREE_QUARTERS)));
        let light = e.mem.u32(base.wrapping_add(0xc0));
        e.call(MAGIC_LIGHT_FADE, &args![light, 0u32, fade]);
        let value = x87_quiet_bits(e.mem.u32(saved.addr()));
        let light = e.mem.u32(base.wrapping_add(0xc0));
        e.call(MAGIC_LIGHT_SET_FLOAT, &args![light, value]);
    });
}

// Typed from 008115c0
/// `MagicBallProjectile::FinishInitLoadGame` (Xbox PDB; `thiscall`, `RET 8`):
/// `MobileObject::FinishInitLoadGame`; with a controller, its collision filter word gets
/// layer 7 (`004a39f0`) and the group (`0059ce80`) of the caster actor, of a caster
/// reference's node or of this node, and is set
/// ([`bhk_character_controller_set_collision_filter`]); then, for casters other than the
/// player, [`fn_0080fae0`] adds the setting at `011d1c28` to the running total.
pub fn magic_ball_projectile_finish_init_load_game(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    version: u32,
) {
    e.call(
        MOBILE_OBJECT_FINISH_INIT_LOAD_GAME,
        &args![this, buffer, version],
    );
    let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
    if controller != 0 {
        let has_reference = e.call(PROJECTILE_CASTER, &args![this]).u32() != 0 && {
            let caster = e.call(PROJECTILE_CASTER, &args![this]).u32();
            e.vcall(caster, 0x2c, &[]).u32() != 0
        };
        let group = if has_reference {
            let caster = e.call(PROJECTILE_CASTER, &args![this]).u32();
            let reference = e.vcall(caster, 0x2c, &[]).u32();
            let actor = if e.vcall(reference, 0x100, &[]).bool() {
                reference
            } else {
                0
            };
            if actor != 0 {
                actor_layer(e, actor)
            } else {
                let reference_node = e.vcall(reference, 0x1d0, &[]).u32();
                node_layer(e, reference_node)
            }
        } else {
            let own_node = node(e, this);
            node_layer(e, own_node)
        };
        e.with_stack(4, |e, filter| {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            e.call(FILTER_SET_LAYER, &args![filter, 7u32]);
            e.call(FILTER_SET_GROUP, &args![filter, group]);
            let word = e.mem.u32(filter.addr());
            typed_call!(
                FAMILY,
                0x0081_0ff0,
                bhk_character_controller_set_collision_filter(e, Ptr::new(controller), word)
            );
        });
    }
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fae0, fn_0080fae0(e, f32::from_bits(value)));
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_f810,
            magic_ball_projectile_constructor(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> Ptr
        ),
        entry!(0x0080_fae0, fn_0080fae0(f32)),
        entry!(0x0080_fb00, fn_0080fb00(Ptr, Ptr)),
        entry!(0x0080_fb30, fn_0080fb30(Ptr)),
        entry!(0x0080_fc90, fn_0080fc90(f32)),
        entry!(0x0080_fcc0, fn_0080fcc0(Ptr, u32) -> Ptr),
        entry!(0x0080_fcf0, magic_ball_projectile_init_3d(Ptr)),
        entry!(0x0080_feb0, fn_0080feb0(Ptr)),
        entry!(0x0081_0510, fn_00810510(Ptr, Ptr)),
        entry!(0x0081_0530, fn_00810530(Ptr, u8)),
        entry!(0x0081_0550, fn_00810550(Ptr, f32)),
        entry!(0x0081_0570, fn_00810570(Ptr, u32)),
        entry!(0x0081_0590, fn_00810590(Ptr, u32, u32)),
        entry!(0x0081_05c0, fn_008105c0(Ptr, u32)),
        entry!(0x0081_05e0, fn_008105e0(Ptr, u8)),
        entry!(0x0081_0610, fn_00810610(Ptr, u8)),
        entry!(0x0081_0640, fn_00810640(Ptr, u32)),
        entry!(0x0081_0660, fn_00810660(Ptr) -> u32),
        entry!(0x0081_06b0, fn_008106b0(Ptr, f32)),
        entry!(0x0081_06d0, fn_008106d0(Ptr, f32)),
        entry!(0x0081_0a80, fn_00810a80(Ptr) -> f64),
        entry!(0x0081_0aa0, fn_00810aa0(Ptr, u32, u32, u32, u32, u32, u8)),
        entry!(0x0081_0f90, fn_00810f90(Ptr, u8)),
        entry!(0x0081_0fd0, fn_00810fd0(Ptr) -> u32),
        entry!(
            0x0081_0ff0,
            bhk_character_controller_set_collision_filter(Ptr, u32)
        ),
        entry!(0x0081_1030, fn_00811030(Ptr) -> bool),
        entry!(0x0081_1070, fn_00811070(Ptr, u32) -> u16),
        entry!(0x0081_1110, fn_00811110(Ptr, u32)),
        entry!(0x0081_11e0, fn_008111e0(Ptr, u32, u32)),
        entry!(
            0x0081_12c0,
            magic_ball_projectile_init_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0081_15c0,
            magic_ball_projectile_finish_init_load_game(Ptr, u32, u32)
        ),
    ]
}
