//! `fallout/ai/run_009b36f0`: the projectile's per-frame work: the ray test (`009b36f0`), its
//! ignored object (`009b3cb0`), the impact (`009b3cd0`), the particle size (`009b3da0`), the
//! save, load and init-load of the extra words (`009b3eb0` to `009b3f50`), the grenade's
//! constructors and flag set-up (`009b3f80`, `009b3fa0`, `009b4020`, `009b40d0`), its update
//! (`009b41b0`) and impact (`009b4460`), the attached reference (`009b4440`), the vector
//! multiply (`009b4670`), the light and collision steps (`009b46c0`, `009b4700`), the bounce
//! (`009b4740`), the contact callback and report (`009b4950`, `009b4bf0`), the motion setter
//! (`009b4c70`), the load forwarder (`009b4cf0`), the load byte (`009b4d10`) and the predicate
//! (`009b4d40`).
//!
//! **Native.** The calls between these functions are this family's typed calls; the engine's
//! projectile, node, Havok, matrix, audio and save-buffer helpers are other addresses' calls,
//! and the leaf getters are the leaf family's typed calls. Virtual slots are called through
//! the slot, as the exe calls them.
//!
//! **Threads and floats.** The x87 steps (the products, quotients, sums and comparisons of the
//! ray test, the grenade's timers and the bounce) are done with `engine_core::x87` at the
//! running thread's precision, as the translation does; float stores round to a float. Main
//! and the AI threads run it alike.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `009c52f0` (named `Projectile::LoadGame` in the engine map): the base body the wrapper
/// forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LOAD_GAME_TARGET_009C52F0: u32 = 0x009c_52f0;

// Typed from 009b4cf0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (vtable words 0108c420, 0108eac0 and 0108f6d0): forwards `this`
/// and one pointer to `009c52f0` (named `Projectile::LoadGame`; Xbox PDB
/// `?LoadGame@Projectile@@UAAXPAVBGSLoadFormBuffer@@@Z`, void). Returns nothing.
pub fn load_game_forward(e: &mut Engine, this: Ptr, buffer: Ptr) {
    e.call(LOAD_GAME_TARGET_009C52F0, &args![this, buffer]);
}

/// `009bc470` (`ECX` = projectile; in `fallout/ai/combat/projectile` by
/// the engine map).
const PROJECTILE_009BC470: u32 = 0x009b_c470;
/// `Projectile::Projectile` (engine map name of `009bbc70`; `ECX` = object,
/// one byte word; `RET 4`).
const PROJECTILE_CONSTRUCT: u32 = 0x009b_bc70;
/// `004f15a0` (`ECX` = form, the form type; `RET 4`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `GrenadeProjectile`'s two vtables (RTTI names read through their
/// locators): the main one at +0 and the one at +0x18.
const GRENADE_VTABLE: u32 = 0x0108_f674;
const GRENADE_VTABLE_18: u32 = 0x0108_f668;
/// `00978f10` (`ECX` = object): a byte.
const OBJECT_00978F10: u32 = 0x0097_8f10;

// Typed from 009b3f80 (decompiled, FalloutNV.exe 1.4.0.525)
/// Runs `009bc470` on `this`. The engine map gives it no name.
pub fn base_destruct(e: &mut Engine, this: Ptr) {
    e.call(PROJECTILE_009BC470, &args![this]);
}

// Typed from 009b3fa0 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b3fa0 - the exception-unwinding frame (FS:[0]) is not translated.
/// Constructs a `GrenadeProjectile` (the vtables it stores are that class's
/// by RTTI; one byte word, `RET 4`): `Projectile::Projectile` with the
/// byte, the two vtables (+0, +0x18), the byte at +0x150 cleared and the
/// form type 0x3e (`004f15a0`). Returns `this`. The engine map gives it no
/// name.
pub fn grenade_construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    let base = this.addr();
    e.call(PROJECTILE_CONSTRUCT, &args![this, u32::from(flag)]);
    e.mem.set_u32(base, GRENADE_VTABLE);
    e.mem.set_u32(base + 0x18, GRENADE_VTABLE_18);
    e.mem.set_u8(base + 0x150, 0);
    e.call(SET_FORM_TYPE, &args![this, 0x3eu32]);
    this
}

// Typed from 009b4d40 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when the object's virtual slot `0x318` or else `00978f10` reports
/// true (each a byte). The engine map gives it no name.
pub fn predicate(e: &mut Engine, this: Ptr) -> bool {
    if e.vcall(this.addr(), 0x318, &[]).bool() {
        return true;
    }
    e.call(OBJECT_00978F10, &args![this]).bool()
}

/// `00559450` (unnamed): `thiscall`, returns the word at `+0`.
/// `004181e0` (unnamed, `extradatalist` per the engine map): `thiscall`; a word (the
/// projectile's shooter, as `009c2c80` and the other callers here use it).
const SHOOTER: u32 = 0x0041_81e0;
/// `009c2c80` (unnamed, `projectile`): `cdecl`, four words; a `bool`.
const IMPACT_ALLOWED: u32 = 0x009c_2c80;
/// `008256d0` (unnamed): `thiscall`; whether the list node is empty.
/// `006815c0` (unnamed): `thiscall`, returns `this` (a list node's item slot; also the
/// no-op constructor the code runs on point and matrix locals).
const NODE_ITEM: u32 = 0x0068_15c0;
/// `00726070` (unnamed): `thiscall`; the next list node.
/// `Projectile::AddImpact` (`009bf5a0`, Xbox PDB): `thiscall`, six words (`RET 0x18`).
const ADD_IMPACT: u32 = 0x009b_f5a0;
/// `0043b300` (unnamed, `modelloader`): `cdecl` (an `NiRTTI`, an object); whether the
/// object is of that class.
const IS_KIND_OF: u32 = 0x0043_b300;
/// The `NiRTTI` objects of `BSStripParticleSystem` (`0x01202560`) and `NiPSysEmitter`
/// (`0x01202540`), by the names their static initializers give them.
const RTTI_BS_STRIP_PARTICLE_SYSTEM: u32 = 0x0120_2560;
const RTTI_NI_PSYS_EMITTER: u32 = 0x0120_2540;
/// `004d7d50` / `004d7d70` (unnamed): `thiscall`; the particle system's modifier count,
/// and modifier `index` (`RET 4`).
const MODIFIER_COUNT: u32 = 0x004d_7d50;
const MODIFIER_AT: u32 = 0x004d_7d70;
/// `00526ac0` (named `BSMultiBoundCapsule::QMultiBoundRadius` in the engine map; a
/// folded getter): `thiscall`; a float in `ST0`.
const EMITTER_SIZE: u32 = 0x0052_6ac0;
/// `0043b480` / `0043b4a0` (unnamed, `modelloader`): `thiscall`; a node's child count
/// and child `index` (`RET 4`).
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
/// `0.0` and `1.0` (`double`, `0x01012060` and `0x01012070`).
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
/// `Projectile::SaveGame` (`009c4ff0`) and `Projectile::LoadGame` (`009c52f0`), Xbox PDB:
/// `thiscall`, one word (`RET 4`).
const PROJECTILE_SAVE_GAME: u32 = 0x009c_4ff0;
/// `00865e50` / `00864980` (unnamed, `bgssavegamebuffer` / `bgsloadgamebuffer`):
/// `thiscall` on the buffer: save (data, size, 0; `RET 0xc`) and load (data, size;
/// `RET 8`).
const SAVE_DATA: u32 = 0x0086_5e50;
const LOAD_DATA: u32 = 0x0086_4980;
/// `009c58e0` (unnamed, `projectile`): `thiscall`, one word (`RET 4`).
const PROJECTILE_INIT_LOAD: u32 = 0x009c_58e0;
/// `009bbef0` (unnamed, `projectile`): the other `Projectile` constructor
/// (`thiscall`, eight words, `RET 0x20`).
const PROJECTILE_CONSTRUCT_WITH: u32 = 0x009b_bef0;
/// `005de0a0` (unnamed, `tesscriptfunctions` per the engine map): `thiscall`, two
/// words (`RET 8`): a flag mask and whether to set it.
const SET_FLAG: u32 = 0x005d_e0a0;
/// `00444d00` (unnamed, `modelloader`): `thiscall`, one word (`RET 4`); a flag test.
const HAS_FLAG: u32 = 0x0044_4d00;
/// `004fd360`, `00975300`, `005de080` (unnamed): `thiscall` on the shooter; `bool`s.
const SHOOTER_TEST_004FD360: u32 = 0x004f_d360;
const SHOOTER_TEST_00975300: u32 = 0x0097_5300;
const SHOOTER_TEST_005DE080: u32 = 0x005d_e080;
/// `009bda10` (unnamed, `projectile`): `thiscall`, no stack words.
const PROJECTILE_INITIALIZE: u32 = 0x009b_da10;
/// `00440d80` (unnamed, `modelloader`): `thiscall`; a `bool`.
/// `00885bd0` (unnamed, `actor`): `thiscall`; a float in `ST0` (the projectile's age,
/// as the comparisons here use it).
const AGE: u32 = 0x0088_5bd0;
/// `005dbe10` (unnamed): no words; the next key of a counter at `0x011b0808`.
const NEXT_KEY: u32 = 0x005d_be10;
/// `00c6a3d0` (unnamed, `bhkworld.obj`): `cdecl`, four words.
const SET_COLLISION_KEY: u32 = 0x00c6_a3d0;
/// `TES::GetWorldSpace` (`004fd3e0`, engine map; a folded getter): `thiscall`; a word.
const SHOOTER_WORLD: u32 = 0x004f_d3e0;
/// `004e75d0` (unnamed, `teswater`): `thiscall`, one word (`RET 4`); returns a pointer.
const WATER_AT: u32 = 0x004e_75d0;
/// `005e39b0` (unnamed): `cdecl`, one word.
const WATER_TEST: u32 = 0x005e_39b0;
/// `00511840` (unnamed): `thiscall`; a sound name.
const SOUND_NAME: u32 = 0x0051_1840;
/// `BSAudio::QInstance` (`00453a70`), `BSAudio::GetSoundHandleByFilename` (`00ad7480`,
/// `RET 0x10`), `BSSoundHandle::Play` (`00ad8830`, `RET 4`), Xbox PDB.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE: u32 = 0x00ad_7480;
const SOUND_PLAY: u32 = 0x00ad_8830;
/// `0068a7d0` (unnamed): `thiscall`, one word (`RET 4`); sets the handle's position.
const SOUND_SET_POSITION: u32 = 0x0068_a7d0;
/// `00483710` (unnamed, `tesform`): `thiscall`; the sound handle's destructor.
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// `0045cd80` (unnamed): `thiscall`; a float in `ST0`.
const SHOOTER_FLOAT: u32 = 0x0045_cd80;
/// `00403e20` (unnamed, `effectitem`): `thiscall` on a `Setting`; the address of its
/// float.
const SETTING_FLOAT: u32 = 0x0040_3e20;
/// The `Setting`s `grenade_update` reads (`0x011cee0c` and `0x011cf534`).
const SETTING_011CEE0C: u32 = 0x011c_ee0c;
const SETTING_011CF534: u32 = 0x011c_f534;
/// `0084e3a0` (unnamed): `thiscall`; a word.
/// The object (`0x011c3f2c`) whose `00469860` (`thiscall`, `RET 4`) is asked.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_TEST: u32 = 0x0046_9860;
/// `009bc8f0`, `009bf190` (unnamed, `projectile`): `thiscall`, no stack words.
const PROJECTILE_EXPIRE: u32 = 0x009b_c8f0;
const PROJECTILE_DETACH: u32 = 0x009b_f190;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, Xbox PDB): `thiscall`, one word
/// (`RET 4`).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `Projectile::CheckExplosion` (`009c3190`, Xbox PDB): `thiscall`, one float (`RET 4`).
const CHECK_EXPLOSION: u32 = 0x009c_3190;
/// The player character pointer (`0x011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The array (`0x011f2250`) whose count (`0044ddc0`) is compared with 4.
const COUNTED_ARRAY: u32 = 0x011f_2250;
/// `bhkCollisionObject::GetbhkCollisionObject` (`0043b610`, Xbox PDB): `cdecl`, one word.
const GET_COLLISION_OBJECT: u32 = 0x0043_b610;
/// `006fa820`, `00517630`, `00560d80` (unnamed): `thiscall`; the rigid body, a word, and
/// the address of its 16-byte vector.
const RIGID_BODY: u32 = 0x006f_a820;
const BODY_WORD: u32 = 0x0051_7630;
const BODY_VECTOR: u32 = 0x0056_0d80;
/// `00c8cce0` (unnamed, `bhkrigidbody.obj`): `cdecl`, one word (an address); a `bool`.
const BODY_TEST: u32 = 0x00c8_cce0;
/// The float (`0x010177e8`, 0.9) and doubles (`0x01017a40`, 100.0; `0x0101ffa0`, 0.1)
/// `grenade_impact` scales the vector with.
const SCALE_FLOAT: u32 = 0x0101_77e8;
const HUNDRED: u32 = 0x0101_7a40;
const TENTH: u32 = 0x0101_ffa0;
/// `004b4d50` (unnamed): `thiscall`, four floats (`RET 0x10`); sets a 16-byte vector.
const VECTOR_SET: u32 = 0x004b_4d50;
/// `00561690` (unnamed, `tesobjectrefr`): `thiscall`, one word (`RET 4`).
const BODY_SET_VECTOR: u32 = 0x0056_1690;
/// `TESHavokUtilities::AddVelocity` (`0062b8d0`, Xbox PDB): `cdecl`, three words.
const ADD_VELOCITY: u32 = 0x0062_b8d0;
/// The point `0x011f426c` (three words) the code copies as a zero point.
const ZERO_POINT: u32 = 0x011f_426c;
/// `TESObjectREFR::SetLight` (`005726e0`, engine map; `RET 8`).
const SET_LIGHT: u32 = 0x0057_26e0;
/// `009c43e0` (unnamed, `projectile`): `thiscall`, two words (`RET 8`); a `bool`.
const PROJECTILE_009C43E0: u32 = 0x009c_43e0;
/// `0047c850` (unnamed): `thiscall` on the object at `0x011de45c`; a `bool`.
const PAUSE_OWNER: u32 = 0x011d_e45c;
const IS_PAUSED: u32 = 0x0047_c850;
/// `bhkWorld::UpdatePosition` (`00c69f50`, Xbox PDB): `cdecl`, three words.
const UPDATE_POSITION: u32 = 0x00c6_9f50;
/// `0087ce50` (unnamed, `taskqueueinterface`): `thiscall`; a float in `ST0`.
const NODE_FLOAT: u32 = 0x0087_ce50;
/// `0045bb20` (unnamed, `tes`): `thiscall`, two words (`RET 8`): an out point and a
/// float; the point scaled.
const POINT_SCALED: u32 = 0x0045_bb20;
/// `00439e90` / `00439ef0` (unnamed, `multiboundmarkerdata`): `thiscall`, two words
/// (`RET 8`): an out point and another point; the sum and the difference.
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `00440460` (unnamed, `modelloader`): `thiscall`, one word (`RET 4`); sets the
/// node's local translation.
const SET_LOCAL_TRANSLATE: u32 = 0x0044_0460;
/// `0043d410` (unnamed, `modelloader`): `thiscall`, three words (`RET 0xc`);
/// constructs a point.
const POINT_CONSTRUCT: u32 = 0x0043_d410;
/// `00a59c60` (unnamed): `thiscall`, one word (`RET 4`).
const NODE_SET_POINT: u32 = 0x00a5_9c60;
/// `00461130` (unnamed): `thiscall`, returns `this + 0x68` (the node's world rotation).
const WORLD_ROTATE: u32 = 0x0046_1130;
/// `00439f50` (unnamed, `multiboundmarkerdata`): `thiscall`, two words (`RET 8`): a
/// column index and an out point.
const MATRIX_COLUMN: u32 = 0x0043_9f50;
/// `00439180` (unnamed, `multiboundmarkerdata`): `thiscall`, one float (`RET 4`);
/// scales the point.
const SCALE_BY: u32 = 0x0043_9180;
/// `-1.0` (`float`, `0x01012054`) and `2.0` (`float`, `0x010162c0`).
const MINUS_ONE: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
/// `00525340` (unnamed, `tesobjectweap`): `cdecl`, one word; normalizes the point.
const NORMALIZE: u32 = 0x0052_5340;
/// `NiPoint3::Dot` (`004b6190`, Xbox PDB): `thiscall`, one word (`RET 4`); `ST0`.
/// `004a3760` (unnamed, `bgsdecalmanager`): `cdecl` (out point, float, point): the
/// point times the float.
const FLOAT_TIMES_POINT: u32 = 0x004a_3760;
/// `0069ef80`, `006d2c20` (unnamed): `thiscall` on the shooter; floats in `ST0`.
const SHOOTER_VALUE_0069EF80: u32 = 0x0069_ef80;
const SHOOTER_VALUE_006D2C20: u32 = 0x006d_2c20;
/// `00810660` (unnamed, `magicballprojectile`): `thiscall`; a word.
const CONTACT_NODE: u32 = 0x0081_0660;
/// `TESObjectREFR::FindReferenceFor3D` (`0056f930`, Xbox PDB): `cdecl`, one word.
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// `00621a90` (unnamed) then `00460140` (`thiscall`, returns `this + 0x10`).
const CONTACT_SHAPE: u32 = 0x0062_1a90;
const MEMBER_AT_10: u32 = 0x0046_0140;
/// `bhkWorld::SetMotion` (`00c6a350`, Xbox PDB): `cdecl`, five words.
const SET_MOTION: u32 = 0x00c6_a350;
/// `00624020` (unnamed): `thiscall`; a collidable's word.
const COLLIDABLE_WORD: u32 = 0x0062_4020;
/// `004b59f0` / `004b5a20` (unnamed, `globalfunc`): `cdecl`, one word each.
const COLLIDABLE_OBJECT: u32 = 0x004b_59f0;
const OBJECT_OWNER: u32 = 0x004b_5a20;
/// `00458620` (unnamed, `tes`): `cdecl` (destination, source); copies a point.
const COPY_POINT: u32 = 0x0045_8620;

/// `008d6f30` / `004543c0` (unnamed): `thiscall`; an actor's cell and the cell's world
/// (havok) object.
const PARENT_CELL: u32 = 0x008d_6f30;
const CELL_WORLD: u32 = 0x0045_43c0;
/// `004a3c20` (unnamed): constructs the ray-cast input local (`ECX` only).
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
/// `004a0c90` (unnamed, `bgsdecalmanager`): `thiscall`, one float (`RET 4`); makes
/// a rotation matrix.
const MATRIX_ROTATION: u32 = 0x004a_0c90;
/// `MobileObject::GetLooking` (`00931d70`, Xbox PDB): `thiscall`; a float in `ST0`.
const GET_LOOKING: u32 = 0x0093_1d70;
/// `NiMatrix3::MakeXRotation` (`00524ac0`, Xbox PDB): `thiscall`, one float (`RET 4`).
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
/// `NiMatrix3::operator*` (`0043f8d0`, engine map `NiMatrix3::operatorP`): `thiscall`,
/// two words (`RET 8`).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `004a0c10` (unnamed, `bgsdecalmanager`): `thiscall`; normalizes the point.
const POINT_NORMALIZE: u32 = 0x004a_0c10;
/// `008c71b0` (named `BGSChangeFlags::IsForcedChange`; a folded body): `thiscall`, one
/// word (`RET 4`); constructs the filter word.
const FILTER_CONSTRUCT: u32 = 0x008c_71b0;
/// `MobileObject::GetCharController` (`009306d0`, Xbox PDB): `thiscall`; a word.
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `0070c440` (unnamed): `thiscall`, one word (`RET 4`); the controller's filter word
/// (returns its address).
const CONTROLLER_FILTER: u32 = 0x0070_c440;
/// `004a39f0` (unnamed, `bgsdecalmanager`): `thiscall`, one word (`RET 4`).
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
/// `00874480` (unnamed, `main` per the engine map): `thiscall`; the source object.
const SOURCE_OBJECT: u32 = 0x0087_4480;
/// `00931ed0` (unnamed, `mobileobject`): `thiscall`, one word (`RET 4`); then
/// `004a3a20` (`thiscall`) gives the filter group word.
const SOURCE_FILTER: u32 = 0x0093_1ed0;
const FILTER_GROUP: u32 = 0x004a_3a20;
/// `0059ce80` (unnamed, `tesconditionfunctions`): `thiscall`, one word (`RET 4`); sets
/// the filter's group.
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
/// `00500a20` (unnamed, `bgsterminal`): `thiscall`, one word (`RET 4`).
const RAY_SET_IGNORED: u32 = 0x0050_0a20;
/// `eh vector constructor iterator` (`00401050`, `stdcall`: array, size, count,
/// constructor).
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
/// `004a4240`, `009a7c40`, `00645ce0` (unnamed): floats in `ST0` (no stack words; the
/// second on the shooter, the third on `this`).
const RAY_VALUE_004A4240: u32 = 0x004a_4240;
const SHOOTER_VALUE_009A7C40: u32 = 0x009a_7c40;
const OWN_VALUE_00645CE0: u32 = 0x0064_5ce0;
/// `009c3f90` (unnamed, `projectile`): `cdecl`, ten words; fills the four ray ends.
const RAY_ENDS: u32 = 0x009c_3f90;
/// `00979260`, `00508070` (unnamed): `thiscall`; floats in `ST0`.
const LENGTH_00979260: u32 = 0x0097_9260;
const LENGTH_00508070: u32 = 0x0050_8070;
/// `004a3f70`, `004a3da0`, `007f68a0`, `004a3fb0` (unnamed): `thiscall`, one word each
/// (`RET 4`); set the ray's filter, start, end and collector.
const RAY_SET_FILTER: u32 = 0x004a_3f70;
const RAY_SET_START: u32 = 0x004a_3da0;
const RAY_SET_END: u32 = 0x007f_68a0;
const RAY_SET_COLLECTOR: u32 = 0x004a_3fb0;
/// `hkpAllRayHitCollector`'s constructor (`004a3a70`) and destructor (`004a3bc0`), Xbox
/// PDB (`ECX` only).
const COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
/// `009c0d80` (unnamed, `projectile`): `cdecl`, six words; a word.
const RAY_HIT_TEST: u32 = 0x009c_0d80;
/// The float `FLT_MAX` (`0x01016970`).
const FLOAT_MAX: u32 = 0x0101_6970;
/// The `Setting` at `0x011f20ec` whose byte (`00408d60`) turns the debug lines on.
const DEBUG_SETTING: u32 = 0x011f_20ec;
const SETTING_BYTE: u32 = 0x0040_8d60;
/// `00632ce0` (unnamed): `thiscall`; whether the ray hit.
const RAY_HIT: u32 = 0x0063_2ce0;
/// `00414430` (unnamed, `extradatalist`): `thiscall`, four floats (`RET 0x10`);
/// constructs a colour.
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// `004b3890` (unnamed, `globalfunc`): `cdecl`, five words; a debug line object.
const DEBUG_LINE: u32 = 0x004b_3890;
/// The `Setting` at `0x011f210c` (the line's time) and `TES::AddTempDebugObject`
/// (`00458e20`, Xbox PDB, `RET 8`) on the object at `0x011dea10`.
const DEBUG_TIME_SETTING: u32 = 0x011f_210c;
const TES: u32 = 0x011d_ea10;
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;

// Typed from 009b36f0 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b36f0 - the C++ exception-unwinding frame (FS:[0]) and the /GS cookie check (00ec408c) are not translated.
/// Unnamed in the engine map (`ECX` only; a projectile's ray test): false without a cell
/// world (`008d6f30`, `004543c0`). Otherwise casts four rays from the projectile's
/// position (slot `+0x1f4`): the ray input (`004a3c20`) gets a filter (the character
/// controller's, `0070c440`, or layer 6 with the source's group, `00931ed0`/`004a3a20`,
/// or a new key `005dbe10`) and an ignored object (`009b3cb0`'s count, `00500a20`); the
/// four ends come from `009c3f90` (with the position, slot `+0x2bc`'s, `00931d70`'s,
/// `00645ce0`'s, the shooter's `009a7c40` and `004a4240`'s floats). Each ray, from the
/// position to its end, goes to the player's cell world (slot `+0xc8`) with an
/// `hkpAllRayHitCollector`; a hit that `009c0d80` confirms makes the result true. With
/// the debug setting (`0x011f20ec`) each ray is also drawn (`004b3890`, red when it hit,
/// yellow when not, for the time `0x011f210c` says; `TES::AddTempDebugObject`). The
/// rotation the facing and looking angles make (`004a0c90`, `00524ac0`, `0043f8d0`) and
/// its column 1 (`00439f50`, `004a0c10`) give the point the length (`00979260` minus
/// `00508070`) away, which is computed but not used further.
pub fn ray_test(e: &mut Engine, this: Ptr) -> bool {
    let p = this.addr();
    if e.call(PARENT_CELL, &args![this]).u32() == 0 {
        return false;
    }
    let cell = e.call(PARENT_CELL, &args![this]).u32();
    if e.call(CELL_WORLD, &args![cell]).u32() == 0 {
        return false;
    }
    e.with_stack(0x540, |e, frame| {
        let base = frame.addr() + 0x540;
        let at = |offset: u32| base - offset;
        let mut result = false;
        let cell = e.call(PARENT_CELL, &args![this]).u32();
        let _world = e.call(CELL_WORLD, &args![cell]).u32();
        let ray = at(0xd0);
        let position = at(0xdc);
        let direction = at(0xe8);
        let rotation = at(0x10c);
        let looking = at(0x130);
        let filter = at(0x158);
        let ends = at(0x198);
        e.call(RAY_CONSTRUCT, &args![ray]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        let source_position = e.vcall(p, 0x1f4, &[]).u32();
        let words = e.mem.bytes(source_position, 0xc);
        e.mem.write(position, &words);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let facing = e.vcall(p, 0x2bc, &args![0u32]).f64();
        e.call(MATRIX_ROTATION, &args![rotation, x87_store32(facing)]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, looking));
        let look = e.call(GET_LOOKING, &args![this]).f64();
        e.call(MAKE_X_ROTATION, &args![looking, x87_store32(look)]);
        let product = e
            .call(MATRIX_MULTIPLY, &args![rotation, at(0x154), looking])
            .u32();
        let words = e.mem.bytes(product, 0x24);
        e.mem.write(rotation, &words);
        e.call(MATRIX_COLUMN, &args![rotation, 1u32, direction]);
        e.call(POINT_NORMALIZE, &args![direction]);
        e.call(FILTER_CONSTRUCT, &args![filter, 0u32]);
        if e.call(GET_CHAR_CONTROLLER, &args![this]).u32() != 0 {
            let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
            let word = e
                .call(CONTROLLER_FILTER, &args![controller, at(0x15c)])
                .u32();
            let value = e.mem.u32(word);
            e.mem.set_u32(filter, value);
        } else {
            e.call(FILTER_SET_LAYER, &args![filter, 6u32]);
            let source_counts = if e.call(SOURCE_OBJECT, &args![this]).u32() != 0 {
                let source = e.call(SOURCE_OBJECT, &args![this]).u32();
                e.vcall(source, 0x100, &[]).u8() != 0
            } else {
                false
            };
            if source_counts {
                let source = e.call(SOURCE_OBJECT, &args![this]).u32();
                let object = e.call(SOURCE_FILTER, &args![source, at(0x164)]).u32();
                let group = e.call(FILTER_GROUP, &args![object]).u32();
                e.call(FILTER_SET_GROUP, &args![filter, group]);
            } else {
                let key = e.call(NEXT_KEY, &[]).u32();
                e.call(FILTER_SET_GROUP, &args![filter, key]);
            }
        }
        if e.call(0x009b_3cb0, &args![this]).u32() != 0 {
            let ignored = e.call(0x009b_3cb0, &args![this]).u32();
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ignored)) != 0 {
                let ignored = e.call(0x009b_3cb0, &args![this]).u32();
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ignored));
                e.call(RAY_SET_IGNORED, &args![ray, count]);
            }
        }
        e.mem.set_u32(at(0x168), 4);
        e.call(VECTOR_CONSTRUCT, &args![ends, 0xcu32, 4u32, NODE_ITEM]);
        let last = x87_store32(e.call(RAY_VALUE_004A4240, &[]).f64());
        let shooter = e.call(SHOOTER, &args![this]).u32();
        let shooter_float = x87_store32(e.call(SHOOTER_VALUE_009A7C40, &args![shooter]).f64());
        let own_float = x87_store32(e.call(OWN_VALUE_00645CE0, &args![this]).f64());
        let look = x87_store32(e.call(GET_LOOKING, &args![this]).f64());
        let facing = x87_store32(e.vcall(p, 0x2bc, &args![0u32]).f64());
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        e.call(
            RAY_ENDS,
            &args![
                ends,
                3u32,
                x,
                y,
                z,
                facing,
                look,
                own_float,
                shooter_float,
                last
            ],
        );
        let full = e.call(LENGTH_00979260, &args![this]).f64();
        let used = e.call(LENGTH_00508070, &args![this]).f64();
        let length = x87_store32(x87_sub(full, used));
        let scaled = e
            .call(
                POINT_SCALED,
                &args![direction, at(0x1b0), x87_quiet_bits(length)],
            )
            .u32();
        let end = e.call(POINT_ADD, &args![position, at(0x1bc), scaled]).u32();
        let words = e.mem.bytes(end, 0xc);
        e.mem.write(at(0x174), &words);
        let filter_word = e.mem.u32(filter);
        e.call(RAY_SET_FILTER, &args![ray, filter_word]);
        e.call(RAY_SET_START, &args![ray, position]);
        let mut index = 0i32;
        while index < 4 {
            let ray_end = ends + (index as u32) * 0xc;
            let target = e
                .call(POINT_SUBTRACT, &args![ray_end, at(0x1cc), position])
                .u32();
            e.call(RAY_SET_END, &args![ray, target]);
            let collector = at(0x4f0);
            e.call(COLLECTOR_CONSTRUCT, &args![collector]);
            e.call(RAY_SET_COLLECTOR, &args![ray, collector]);
            let player = e.mem.u32(PLAYER);
            let player_cell = e.call(PARENT_CELL, &args![player]).u32();
            let player_world = e.call(CELL_WORLD, &args![player_cell]).u32();
            let mut hit = e.vcall(player_world, 0xc8, &args![ray]).u8() != 0;
            if hit {
                let limit = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
                hit = e
                    .call(RAY_HIT_TEST, &args![ray, this, 0u32, 0u32, 0u32, limit])
                    .u32()
                    != 0;
            }
            if hit {
                result = true;
            }
            let enabled = e.call(SETTING_BYTE, &args![DEBUG_SETTING]).u32();
            if e.mem.u8(enabled) != 0 {
                let one = 1.0f32.to_bits();
                let zero = 0.0f32.to_bits();
                let color = if e.call(RAY_HIT, &args![ray]).u8() != 0 {
                    e.call(COLOR_CONSTRUCT, &args![at(0x508), one, zero, zero, one])
                        .u32()
                } else {
                    e.call(COLOR_CONSTRUCT, &args![at(0x51c), one, one, zero, one])
                        .u32()
                };
                let words = e.mem.bytes(color, 0x10);
                let kept = at(0x530);
                e.mem.write(kept, &words);
                let line = e
                    .call(DEBUG_LINE, &args![position, kept, ray_end, kept, 1u32])
                    .u32();
                let time = e.call(SETTING_FLOAT, &args![DEBUG_TIME_SETTING]).u32();
                let time = x87_quiet_bits(e.mem.u32(time));
                let tes = e.mem.u32(TES);
                e.call(ADD_TEMP_DEBUG_OBJECT, &args![tes, line, time]);
            }
            e.call(COLLECTOR_DESTRUCT, &args![collector]);
            index += 1;
        }
        result
    })
}

// Typed from 009b3cb0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only): the word at `+0x11c` (`00559450`).
pub fn ignored_object(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x11c)
    )
}

// Typed from 009b3cd0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 0x18`): an impact on `target` (with the
/// other five words). False unless `009c2c80` allows it (`target`, `fourth`, `this`, the
/// shooter `004181e0`). When the impact list at `+0x88` (`008256d0`, `006815c0`,
/// `00726070`) already has an entry for `target`, true unless `target` is set and its slot
/// `+0x100` is true; otherwise `Projectile::AddImpact`'s answer.
pub fn impact(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    let shooter = e.call(SHOOTER, &args![this]).u32();
    if e.call(IMPACT_ALLOWED, &args![target, fourth, this, shooter])
        .u8()
        == 0
    {
        return false;
    }
    let mut node = p + 0x88;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if target == e.mem.u32(entry) {
            if target != 0 && e.vcall(target, 0x100, &[]).u8() != 0 {
                return false;
            }
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(
        ADD_IMPACT,
        &args![this, target, second, third, fourth, fifth, sixth],
    )
    .u8()
        != 0
}

// Typed from 009b3da0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`cdecl`, one word): the size of the particles under `node`:
/// for a `BSStripParticleSystem` (`0043b300`), the first non-zero size of its
/// `NiPSysEmitter` modifiers (`00526ac0`); then the largest of that and its children's
/// (slot `+0xc` node, `0043b480`, `0043b4a0`), recursively. 0.0 for no node.
pub fn particle_size(e: &mut Engine, node: u32) -> f32 {
    let mut size = 0.0f32.to_bits();
    if node == 0 {
        return f32::from_bits(x87_quiet_bits(size));
    }
    let zero = f64::from_bits(e.mem.u64(ZERO));
    if e.call(IS_KIND_OF, &args![RTTI_BS_STRIP_PARTICLE_SYSTEM, node])
        .u8()
        != 0
    {
        let mut index = 0u32;
        // `TEST AH,0x44; JP`: the loop goes on only while C3 alone is set (equal to 0.0).
        while x87_load32(size) == zero && index < e.call(MODIFIER_COUNT, &args![node]).u32() {
            let modifier = e.call(MODIFIER_AT, &args![node, index]).u32();
            if modifier != 0
                && e.call(IS_KIND_OF, &args![RTTI_NI_PSYS_EMITTER, modifier])
                    .u8()
                    != 0
            {
                size = x87_store32(e.call(EMITTER_SIZE, &args![modifier]).f64());
            }
            index = index.wrapping_add(1);
        }
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return f32::from_bits(x87_quiet_bits(size));
    }
    let mut index = 0u32;
    while index < e.call(CHILD_COUNT, &args![children]).u32() {
        let child = e.call(CHILD_AT, &args![children, index]).u32();
        let child_size = x87_store32(f64::from(e.call(0x009b_3da0, &args![child]).f32()));
        // `FCOMPP` of the size against the child's, `TEST AH,0x5; JP`: taken when C0
        // alone is set (the size is below).
        if x87_load32(size) < x87_load32(child_size) {
            size = x87_quiet_bits(child_size);
        }
        index = index.wrapping_add(1);
    }
    f32::from_bits(x87_quiet_bits(size))
}

// Typed from 009b3eb0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 4`): `Projectile::SaveGame`, then the floats
/// at `+0x150` and `+0x154` into `buffer` (`00865e50`).
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    e.call(PROJECTILE_SAVE_GAME, &args![this, buffer]);
    e.call(SAVE_DATA, &args![buffer, p + 0x150, 4u32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, p + 0x154, 4u32, 0u32]);
}

// Typed from 009b3f00 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 4`): `Projectile::LoadGame`, then the
/// floats at `+0x150` and `+0x154` from `buffer` (`00864980`).
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    e.call(LOAD_GAME_TARGET_009C52F0, &args![this, buffer]);
    e.call(LOAD_DATA, &args![buffer, p + 0x150, 4u32]);
    e.call(LOAD_DATA, &args![buffer, p + 0x154, 4u32]);
}

// Typed from 009b3f50 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 4`): `009c58e0` with `buffer`, then 0.0 in
/// the floats at `+0x150` and `+0x154`.
pub fn init_load(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    e.call(PROJECTILE_INIT_LOAD, &args![this, buffer]);
    e.mem.set_u32(p + 0x150, 0.0f32.to_bits());
    e.mem.set_u32(p + 0x154, 0.0f32.to_bits());
}

// Typed from 009b4020 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b4020 - the C++ exception-unwinding frame (FS:[0]) is not translated.
/// `GrenadeProjectile`'s other constructor (unnamed in the engine map; `thiscall`,
/// `RET 0x20`): the `Projectile` constructor `009bbef0` with the three words, the point
/// (three words, by value) and the two floats (copied through `FLD`/`FSTP`), the two
/// vtables, the byte at `+0x150` cleared and the form type 0x3e (`004f15a0`). Returns
/// `this`.
pub fn grenade_construct_with(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    float_a: f32,
    float_b: f32,
) -> Ptr {
    let base = this.addr();
    e.call(
        PROJECTILE_CONSTRUCT_WITH,
        &args![
            this,
            first,
            second,
            third,
            point_x,
            point_y,
            point_z,
            x87_quiet_bits(float_a.to_bits()),
            x87_quiet_bits(float_b.to_bits())
        ],
    );
    e.mem.set_u32(base, GRENADE_VTABLE);
    e.mem.set_u32(base + 0x18, GRENADE_VTABLE_18);
    e.mem.set_u8(base + 0x150, 0);
    e.call(SET_FORM_TYPE, &args![this, 0x3eu32]);
    this
}

// Typed from 009b40d0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only; a `GrenadeProjectile` function): sets its flags
/// (`005de0a0`): 4; with flag 0x400 (`00444d00`) 2 set and 0x100 cleared, otherwise 0x100
/// set; 0x2000 set when the shooter (`004181e0`) passes `004fd360` and fails both
/// `00975300` and `005de080`, cleared otherwise; 0x8000 and 0x40000 set; then `009bda10`.
pub fn grenade_set_flags(e: &mut Engine, this: Ptr) {
    e.call(SET_FLAG, &args![this, 4u32, 1u32]);
    if e.call(HAS_FLAG, &args![this, 0x400u32]).u8() != 0 {
        e.call(SET_FLAG, &args![this, 2u32, 1u32]);
        e.call(SET_FLAG, &args![this, 0x100u32, 0u32]);
    } else {
        e.call(SET_FLAG, &args![this, 0x100u32, 1u32]);
    }
    let shooter = e.call(SHOOTER, &args![this]).u32();
    let mut bounce = false;
    if e.call(SHOOTER_TEST_004FD360, &args![shooter]).u8() != 0 {
        let shooter = e.call(SHOOTER, &args![this]).u32();
        if e.call(SHOOTER_TEST_00975300, &args![shooter]).u8() == 0 {
            let shooter = e.call(SHOOTER, &args![this]).u32();
            if e.call(SHOOTER_TEST_005DE080, &args![shooter]).u8() == 0 {
                bounce = true;
            }
        }
    }
    e.call(SET_FLAG, &args![this, 0x2000u32, u32::from(bounce)]);
    e.call(SET_FLAG, &args![this, 0x8000u32, 1u32]);
    e.call(SET_FLAG, &args![this, 0x4_0000u32, 1u32]);
    e.call(PROJECTILE_INITIALIZE, &args![this]);
}

// Typed from 009b41b0 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b41b0 - the C++ exception-unwinding frame (FS:[0]) is not translated.
/// Unnamed in the engine map (`thiscall`, `RET 4`; a `GrenadeProjectile` update with the
/// frame `time`): nothing when `00440d80` says so. Once older than 1.0 (`00885bd0`; the
/// byte at `+0x150` remembers it), its node gets a new collision key (`00c6a3d0` with
/// `005dbe10`'s key, 1, 0), and, when the shooter has a world space (`004fd3e0`) without
/// water there (`004e75d0`, `005e39b0`), the world space's sound (`00511840`, flags 0x102)
/// plays at its position (slot `+0x1f4`; `BSAudio::GetSoundHandleByFilename`, `0068a7d0`,
/// `BSSoundHandle::Play`). A time limit (the float of `Setting` `0x011cee0c` when the
/// shooter passes `00975300` with `0045cd80` above 0.0 or passes `005de080`, of
/// `0x011cf534` otherwise) that is not 0.0 and is below the age expires it (`009bc8f0`)
/// when the data handler (`0x011c3f2c`, `00469860`) accepts its form (`0084e3a0`). With
/// flag 0x400 and an attached reference (`attached_reference`), it detaches (`009bf190`) and
/// moves to that reference's position (`00575830`). Then `Projectile::CheckExplosion`.
pub fn grenade_update(e: &mut Engine, this: Ptr, time: f32) {
    let p = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let one = f64::from_bits(e.mem.u64(ONE));
    let zero = f64::from_bits(e.mem.u64(ZERO));
    if e.mem.u8(p + 0x150) == 0 && e.call(AGE, &args![this]).f64() > one {
        let key = e.call(NEXT_KEY, &[]).u32();
        let node = e.vcall(p, 0x1d0, &[]).u32();
        e.call(SET_COLLISION_KEY, &args![node, key, 1u32, 0u32]);
        e.mem.set_u8(p + 0x150, 1);
        let has_world = if e.call(SHOOTER, &args![this]).u32() != 0 {
            let shooter = e.call(SHOOTER, &args![this]).u32();
            e.call(SHOOTER_WORLD, &args![shooter]).u32() != 0
        } else {
            false
        };
        if has_world {
            let dry = e.with_stack(0x40, |e, local| {
                let shooter = e.call(SHOOTER, &args![this]).u32();
                let world = e.call(SHOOTER_WORLD, &args![shooter]).u32();
                let water = e.call(WATER_AT, &args![world, local]).u32();
                let water_word = e.mem.u32(water + 0x4);
                e.call(WATER_TEST, &args![water_word]).u32() == 0
            });
            if dry {
                e.with_stack(0xc, |e, handle| {
                    let shooter = e.call(SHOOTER, &args![this]).u32();
                    let world = e.call(SHOOTER_WORLD, &args![shooter]).u32();
                    let shooter = e.call(SHOOTER, &args![this]).u32();
                    let world_again = e.call(SHOOTER_WORLD, &args![shooter]).u32();
                    let name = e.call(SOUND_NAME, &args![world_again]).u32();
                    let audio = e.call(AUDIO_INSTANCE, &[]).u32();
                    e.call(
                        GET_SOUND_HANDLE,
                        &args![audio, handle, name, 0x102u32, world],
                    );
                    let position = e.vcall(p, 0x1f4, &[]).u32();
                    e.call(SOUND_SET_POSITION, &args![handle, position]);
                    e.call(SOUND_PLAY, &args![handle, 0u32]);
                    e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
                });
            }
        }
    }

    let shooter = e.call(SHOOTER, &args![this]).u32();
    let mut limit_setting = None;
    if e.call(SHOOTER_TEST_00975300, &args![shooter]).u8() != 0 {
        let shooter = e.call(SHOOTER, &args![this]).u32();
        if e.call(SHOOTER_FLOAT, &args![shooter]).f64() > zero {
            limit_setting = Some(SETTING_011CEE0C);
        }
    }
    let limit_setting = match limit_setting {
        Some(setting) => setting,
        None => {
            let shooter = e.call(SHOOTER, &args![this]).u32();
            if e.call(SHOOTER_TEST_005DE080, &args![shooter]).u8() != 0 {
                SETTING_011CEE0C
            } else {
                SETTING_011CF534
            }
        }
    };
    let limit = e.call(SETTING_FLOAT, &args![limit_setting]).u32();
    let limit = x87_quiet_bits(e.mem.u32(limit));
    // `TEST AH,0x44; JNP`: skipped only when equal to 0.0 (C3 alone).
    if x87_load32(limit) != zero {
        let age = e.call(AGE, &args![this]).f64();
        // `FCOMPP` of the limit against the age, `TEST AH,0x5; JP`: on only when below.
        if x87_load32(limit) < age {
            let form = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let handler = e.mem.u32(DATA_HANDLER);
            if e.call(DATA_HANDLER_TEST, &args![handler, form]).u8() != 0 {
                e.call(PROJECTILE_EXPIRE, &args![this]);
            }
        }
    }
    if e.call(HAS_FLAG, &args![this, 0x400u32]).u8() != 0
        && e.call(0x009b_4440, &args![this]).u32() != 0
    {
        e.call(PROJECTILE_DETACH, &args![this]);
        let attached = e.call(0x009b_4440, &args![this]).u32();
        let position = e.vcall(attached, 0x1f4, &[]).u32();
        e.call(SET_LOCATION_ON_REFERENCE, &args![this, position]);
    }
    e.call(
        CHECK_EXPLOSION,
        &args![this, x87_quiet_bits(time.to_bits())],
    );
}

// Typed from 009b4440 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only): the word at `+0x100`.
pub fn attached_reference(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x100)
}

// Typed from 009b4460 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b4460 - the /GS cookie check (00ec408c) is not translated.
/// Unnamed in the engine map (`thiscall`, `RET 0x18`; an impact of a `GrenadeProjectile`):
/// while the array at `0x011f2250` holds 4 items, the node's rigid body (`0043b610`,
/// `006fa820`) that passes `00c8cce0` gets its vector (`00560d80`) multiplied (`multiply_vector`)
/// by `(f, f, f, 0)`, `f = (100 - the player's value 0x23) / 100.0 * 0.9 + 0.1`, and set
/// back (`00561690`). Then, with an empty impact list (`008256d0` on `+0x88`), when
/// `009c2c80` allows it and `Projectile::AddImpact` takes it: a set `target` whose slot
/// `+0x100` is true pushes the node (`TESHavokUtilities::AddVelocity` with the zero point
/// and 1); otherwise, at age 0.0 (`00885bd0`), `bounce` and the byte at `+0x90` set.
/// True then, false otherwise.
pub fn grenade_impact(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, COUNTED_ARRAY)) == 4 {
        let node = e.vcall(p, 0x1d0, &[]).u32();
        let collision = e.call(GET_COLLISION_OBJECT, &args![node]).u32();
        if collision != 0 {
            let body = e.call(RIGID_BODY, &args![collision]).u32();
            if body != 0 {
                e.with_stack(0x40, |e, frame| {
                    let word_slot = frame.addr();
                    let vector = frame.addr() + 0x10;
                    let word = e.call(BODY_WORD, &args![body]).u32();
                    e.mem.set_u32(word_slot, word);
                    if e.call(BODY_TEST, &args![word_slot]).u8() != 0 {
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                        let mut factor = x87_quiet_bits(e.mem.u32(SCALE_FLOAT));
                        let player = e.mem.u32(PLAYER);
                        let owner = player + 0xa4;
                        let value = e.vcall(owner, 0x8, &args![0x23u32]).i32();
                        let rest = 0x64i32.wrapping_sub(value);
                        let hundred = f64::from_bits(e.mem.u64(HUNDRED));
                        let ratio = x87_div(f64::from(rest), hundred);
                        factor = x87_store32(x87_mul(ratio, x87_m32(factor)));
                        let tenth = f64::from_bits(e.mem.u64(TENTH));
                        factor = x87_store32(x87_add(x87_load32(factor), tenth));
                        let f = x87_quiet_bits(factor);
                        e.call(VECTOR_SET, &args![vector, f, f, f, 0.0f32.to_bits()]);
                        let other = e.call(BODY_VECTOR, &args![body]).u32();
                        e.call(0x009b_4670, &args![vector, other]);
                        e.call(BODY_SET_VECTOR, &args![body, vector]);
                    }
                });
            }
        }
    }
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return false;
    }
    let shooter = e.call(SHOOTER, &args![this]).u32();
    if e.call(IMPACT_ALLOWED, &args![target, fourth, this, shooter])
        .u8()
        == 0
    {
        return false;
    }
    if e.call(
        ADD_IMPACT,
        &args![this, target, second, third, fourth, fifth, sixth],
    )
    .u8()
        == 0
    {
        return false;
    }
    if target != 0 && e.vcall(target, 0x100, &[]).u8() != 0 {
        let node = e.vcall(p, 0x1d0, &[]).u32();
        e.call(ADD_VELOCITY, &args![node, ZERO_POINT, 1u32]);
    } else {
        let zero = f64::from_bits(e.mem.u64(ZERO));
        // `TEST AH,0x44; JP`: on only when C3 alone is set (equal to 0.0).
        if e.call(AGE, &args![this]).f64() == zero {
            e.call(0x009b_4740, &args![this]);
            e.mem.set_u8(p + 0x90, 1);
        }
    }
    true
}

// Typed from 009b4670 (decompiled, FalloutNV.exe 1.4.0.525)
// Translation incomplete: 009b4670 - the /GS cookie check (00ec408c) is not translated.
/// Unnamed in the engine map (`thiscall`, `RET 4`): multiplies the 16-byte vector at
/// `this` by the one at `other`, lane by lane (`MULPS`).
pub fn multiply_vector(e: &mut Engine, this: Ptr, other: u32) {
    let load = |e: &Engine, at: u32| -> engine_core::sse::Xmm {
        [
            f32::from_bits(e.mem.u32(at)),
            f32::from_bits(e.mem.u32(at + 4)),
            f32::from_bits(e.mem.u32(at + 8)),
            f32::from_bits(e.mem.u32(at + 12)),
        ]
    };
    let factor = load(e, other);
    let value = load(e, this.addr());
    let product = engine_core::sse::mulps(value, factor);
    for (lane, v) in product.iter().enumerate() {
        e.mem.set_u32(this.addr() + 4 * lane as u32, v.to_bits());
    }
}

// Typed from 009b46c0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only): `TESObjectREFR::SetLight` (`005726e0`) with the
/// node (slot `+0x1d0`) and whether flag 0x200 (`00444d00`) is clear.
pub fn set_light(e: &mut Engine, this: Ptr) {
    let clear = e.call(HAS_FLAG, &args![this, 0x200u32]).u8() == 0;
    let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
    e.call(SET_LIGHT, &args![this, node, u32::from(clear)]);
}

// Typed from 009b4700 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 8`): `009c43e0` with `first` and the byte
/// `flag`, then slot `+0x30c`; returns `009c43e0`'s byte.
pub fn collision_step(e: &mut Engine, this: Ptr, first: u32, flag: u8) -> u8 {
    let result = e
        .call(PROJECTILE_009C43E0, &args![this, first, u32::from(flag)])
        .u8();
    e.vcall(this.addr(), 0x30c, &[]);
    result
}

// Typed from 009b4740 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only; a `GrenadeProjectile` bounce): with an impact in
/// the list at `+0x88` and the game not paused (`0047c850` on `0x011de45c`): moves the
/// node (`00c69f50`; then its translation to the impact's point `+4` plus its normal
/// `+0x10` scaled by `0087ce50`'s float, `00440460`) and clears its rotation point
/// (`0043d410`, `00a59c60`); the reflected direction (the node's column 1 times -1.0,
/// normalized, `00439f50`/`00439180`/`00525340`, minus the normal times twice its dot
/// with the normal, `004b6190`/`004a3760`/`00439ef0`/`00439e90`) scaled by the shooter's
/// `0069ef80` and, when above 0.0, its `006d2c20`, is added to the node's velocity
/// (`TESHavokUtilities::AddVelocity` with 1). Returns true.
pub fn bounce(e: &mut Engine, this: Ptr) -> bool {
    let p = this.addr();
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return true;
    }
    let node = e.vcall(p, 0x1d0, &[]).u32();
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x88));
    let impact = e.mem.u32(slot);
    let pause_owner = e.mem.u32(PAUSE_OWNER);
    if e.call(IS_PAUSED, &args![pause_owner]).u8() != 0 {
        return true;
    }
    e.call(UPDATE_POSITION, &args![node, 1u32, 0u32]);
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr() + 0x80;
        let at = |offset: u32| base - offset;
        let velocity = at(0x14);
        let rotation_point = at(0x20);
        let reflected = at(0x3c);
        let float = x87_store32(e.call(NODE_FLOAT, &args![node]).f64());
        let scaled = e
            .call(POINT_SCALED, &args![impact + 0x10, at(0x48), float])
            .u32();
        let moved = e
            .call(POINT_ADD, &args![impact + 0x4, at(0x54), scaled])
            .u32();
        e.call(SET_LOCAL_TRANSLATE, &args![node, moved]);
        e.call(
            POINT_CONSTRUCT,
            &args![rotation_point, 0.0f32.to_bits(), 0u32, 0u32],
        );
        e.call(NODE_SET_POINT, &args![node, rotation_point]);
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(velocity + 4 * word, value);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, reflected));
        let rotate = e.call(WORLD_ROTATE, &args![node]).u32();
        e.call(MATRIX_COLUMN, &args![rotate, 1u32, reflected]);
        let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
        e.call(SCALE_BY, &args![reflected, minus_one]);
        e.call(NORMALIZE, &args![reflected]);
        e.call(NORMALIZE, &args![impact + 0x10]);
        let dot = x87_store32(f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, impact + 0x10, reflected)
        )));
        let along = e
            .call(
                FLOAT_TIMES_POINT,
                &args![at(0x60), x87_quiet_bits(dot), impact + 0x10],
            )
            .u32();
        let difference = e
            .call(POINT_SUBTRACT, &args![along, at(0x6c), reflected])
            .u32();
        let two = x87_quiet_bits(e.mem.u32(TWO_FLOAT));
        e.call(FLOAT_TIMES_POINT, &args![at(0x30), two, difference]);
        let sum = e
            .call(POINT_ADD, &args![reflected, at(0x78), at(0x30)])
            .u32();
        let words = e.mem.bytes(sum, 0xc);
        e.mem.write(velocity, &words);
        let shooter = e.call(SHOOTER, &args![this]).u32();
        let speed = x87_store32(e.call(SHOOTER_VALUE_0069EF80, &args![shooter]).f64());
        e.call(SCALE_BY, &args![velocity, speed]);
        let zero = f64::from_bits(e.mem.u64(ZERO));
        let shooter = e.call(SHOOTER, &args![this]).u32();
        if e.call(SHOOTER_VALUE_006D2C20, &args![shooter]).f64() > zero {
            let shooter = e.call(SHOOTER, &args![this]).u32();
            let extra = x87_store32(e.call(SHOOTER_VALUE_006D2C20, &args![shooter]).f64());
            e.call(SCALE_BY, &args![velocity, extra]);
        }
        e.call(ADD_VELOCITY, &args![node, velocity, 1u32]);
    });
    true
}

/// Two points of three words each, kept in a stack block as the code's by-value
/// arguments: their addresses.
fn by_value_points(e: &mut Engine, words: [u32; 6], f: impl FnOnce(&mut Engine, u32, u32)) {
    e.with_stack(0x18, |e, block| {
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(block.addr() + 4 * i as u32, *w);
        }
        f(e, block.addr(), block.addr() + 0xc);
    });
}

// Typed from 009b4950 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 4`; a contact callback): the references of
/// the contact's two collidables (`+0`, `+4`: `00624020`, `004b59f0`, `004b5a20`,
/// `0044ddc0`, `TESObjectREFR::FindReferenceFor3D`). When the first reference's slot
/// `+0x224` is true the hit is the second (points `006815c0` and `00460140` of `+0x10`, the
/// second times -1.0; the second collidable's words), otherwise when the second's is the
/// hit is the first (both points `00460140` of `+0x10`; the first collidable's words). The
/// projectile's slot `+0x32c` gets the hit, both points, the two words and 0x24. A hit
/// whose slot `+0x100` is true with both objects set marks the contact (`+0x20` = 1).
pub fn contact_callback(e: &mut Engine, this: Ptr, contact: u32) {
    let reference_of = |e: &mut Engine, collidable: u32| -> (u32, u32) {
        let word = e.call(COLLIDABLE_WORD, &args![collidable]).u32();
        let object = e.call(COLLIDABLE_OBJECT, &args![word]).u32();
        let owner = if object != 0 {
            e.call(OBJECT_OWNER, &args![object]).u32()
        } else {
            0
        };
        let node = if owner != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner))
        } else {
            0
        };
        let reference = if node != 0 {
            e.call(FIND_REFERENCE_FOR_3D, &args![node]).u32()
        } else {
            0
        };
        (object, reference)
    };
    let first = e.mem.u32(contact);
    let (first_object, first_reference) = reference_of(e, first);
    let second = e.mem.u32(contact + 0x4);
    let (second_object, second_reference) = reference_of(e, second);
    e.with_stack(0x18, |e, points| {
        let one = points.addr();
        let two = points.addr() + 0xc;
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(one + 4 * word, value);
            e.mem.set_u32(two + 4 * word, value);
        }
        let mut hit = 0u32;
        let mut word_a = 0u32;
        let mut word_b = 0xffff_ffffu32;
        if first_reference != 0 && e.vcall(first_reference, 0x224, &[]).u8() != 0 {
            hit = second_reference;
            let shape = e.mem.u32(contact + 0x10);
            let from = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, shape));
            e.call(COPY_POINT, &args![one, from]);
            let shape = e.mem.u32(contact + 0x10);
            let from = e.call(MEMBER_AT_10, &args![shape]).u32();
            e.call(COPY_POINT, &args![two, from]);
            let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
            e.call(SCALE_BY, &args![two, minus_one]);
            let collidable = e.mem.u32(contact + 0x4);
            word_a = e.call(COLLIDABLE_WORD, &args![collidable]).u32();
            let collidable = e.mem.u32(contact + 0x4);
            word_b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collidable));
        } else if second_reference != 0 && e.vcall(second_reference, 0x224, &[]).u8() != 0 {
            hit = first_reference;
            let shape = e.mem.u32(contact + 0x10);
            let from = e.call(MEMBER_AT_10, &args![shape]).u32();
            e.call(COPY_POINT, &args![one, from]);
            let shape = e.mem.u32(contact + 0x10);
            let from = e.call(MEMBER_AT_10, &args![shape]).u32();
            e.call(COPY_POINT, &args![two, from]);
            let collidable = e.mem.u32(contact);
            word_a = e.call(COLLIDABLE_WORD, &args![collidable]).u32();
            let collidable = e.mem.u32(contact);
            word_b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collidable));
        }
        e.vcall(
            this.addr(),
            0x32c,
            &args![hit, one, two, word_a, word_b, 0x24u32],
        );
        if hit != 0 && e.vcall(hit, 0x100, &[]).u8() != 0 && first_object != 0 && second_object != 0
        {
            e.mem.set_u32(contact + 0x20, 1);
        }
    });
}

// Typed from 009b4bf0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 0x1c`): with a contact node (`00810660`) on
/// `object`, the projectile's slot `+0x32c` gets the node's reference
/// (`TESObjectREFR::FindReferenceFor3D`), the addresses of the two points passed by value
/// (`first_*`, `second_*`), the shape word (`00621a90`, `00460140`), -1 and 0x24.
pub fn contact_report(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    first_x: u32,
    first_y: u32,
    first_z: u32,
    second_x: u32,
    second_y: u32,
    second_z: u32,
) {
    if object == 0 || e.call(CONTACT_NODE, &args![object]).u32() == 0 {
        return;
    }
    let node = e.call(CONTACT_NODE, &args![object]).u32();
    let reference = e.call(FIND_REFERENCE_FOR_3D, &args![node]).u32();
    let shape = e.call(CONTACT_SHAPE, &args![object]).u32();
    let word = e.call(MEMBER_AT_10, &args![shape]).u32();
    by_value_points(
        e,
        [first_x, first_y, first_z, second_x, second_y, second_z],
        |e, first, second| {
            e.vcall(
                this.addr(),
                0x32c,
                &args![reference, first, second, word, 0xffff_ffffu32, 0x24u32],
            );
        },
    );
}

// Typed from 009b4c70 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`ECX` only): when the shooter (`004181e0`) passes
/// `005de080`, or passes `00975300` with `0045cd80` above 0.0, sets the node's motion
/// (`bhkWorld::SetMotion` with the node, 5, 1, 0, 1).
pub fn set_motion_when_asked(e: &mut Engine, this: Ptr) {
    let shooter = e.call(SHOOTER, &args![this]).u32();
    let mut set = e.call(SHOOTER_TEST_005DE080, &args![shooter]).u8() != 0;
    if !set {
        let shooter = e.call(SHOOTER, &args![this]).u32();
        if e.call(SHOOTER_TEST_00975300, &args![shooter]).u8() != 0 {
            let zero = f64::from_bits(e.mem.u64(ZERO));
            let shooter = e.call(SHOOTER, &args![this]).u32();
            set = e.call(SHOOTER_FLOAT, &args![shooter]).f64() > zero;
        }
    }
    if set {
        let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
        e.call(SET_MOTION, &args![node, 5u32, 1u32, 0u32, 1u32]);
    }
}

// Typed from 009b4d10 (decompiled, FalloutNV.exe 1.4.0.525)
/// Unnamed in the engine map (`thiscall`, `RET 4`): `009c58e0` with `buffer`, then the
/// byte at `+0x150` cleared.
pub fn init_load_byte(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(PROJECTILE_INIT_LOAD, &args![this, buffer]);
    e.mem.set_u8(this.addr() + 0x150, 0);
}
