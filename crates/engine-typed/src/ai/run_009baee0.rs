//! `fallout/ai/run_009baee0`: a muzzle flash's entry and model refresh: the entry of the object
//! at +0x14 (`009baee0`), its flag test (`009baf30`) and the model load and 3D update
//! (`009baf50`).
//!
//! **Native.** The object's entry test is this family's typed call; the flag test, the model
//! loader, the clone, the node holder, the Havok removal, the position, the animation start and
//! the node updates are other addresses' calls, and the node held at +0xc is read through the
//! leaf family's getter.
//!
//! **Threads and floats.** The update time is the game time less a double step, both x87 steps
//! at the running thread's precision, stored as a float; the game time is copied as `FLD`
//! copies it. Main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// `004fd420` (`thiscall`, `RET 4`): a flag test.
const HAS_FLAG: u32 = 0x004f_d420;
/// `006ab360` (`thiscall`, no stack word).
const GET_ENTRY: u32 = 0x006a_b360;
/// `0048cee0` (`thiscall`, no stack word).
const ENTRY_HAS_MODEL: u32 = 0x0048_cee0;
/// The model loader singleton pointer (`011c3b3c`) and its load (`00447080`, `thiscall`,
/// `RET 0x18`; engine map `ModelLoader::LoadFile`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const LOAD_FILE: u32 = 0x0044_7080;
/// `00a5d680` (`thiscall`, no stack word; engine map `NiObject::Clone_ov2`).
const CLONE: u32 = 0x00a5_d680;
/// `0066b0d0` (`thiscall`, `RET 4`): stores the node in the holder at +0xc.
const SET_NODE: u32 = 0x0066_b0d0;
/// `00559450` (`thiscall`, no stack word): the node held at +0xc.
const GET_NODE: u32 = 0x0055_9450;
/// `0062bc10` (`cdecl`, one word; engine map `TESHavokUtilities::RemoveHavokFromSceneGraph`).
const REMOVE_HAVOK: u32 = 0x0062_bc10;
/// `009bb240` (`thiscall`, `RET 4`; engine map `MuzzleFlash::Position3D`).
const POSITION_3D: u32 = 0x009b_b240;
/// `009bb7f0` (`thiscall`, no stack word; unit `fallout/ai/combat/muzzleflash`).
const AFTER_POSITION: u32 = 0x009b_b7f0;
/// `00a6d2d0` (`cdecl`, one word; engine map `NiTimeController::StartAnimations`).
const START_ANIMATIONS: u32 = 0x00a6_d2d0;
/// `00a5a040` (`thiscall`, no stack word; engine map `NiAVObject::UpdateProperties`).
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `0043d410` (`thiscall`, `RET 0xc`: a float and two words): builds the update local.
const MAKE_UPDATE: u32 = 0x0043_d410;
/// `00a59c60` (`thiscall`, `RET 4`): updates the node with the local.
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// The game time `float` (`011c3c08`) and the `double` subtracted from it (`01090008`).
const GAME_TIME: u32 = 0x011c_3c08;
const TIME_STEP: u32 = 0x0109_0008;

// Typed from 009baee0
/// Unnamed in the engine map (`thiscall`, no stack word): when the object at +0x14 is set and
/// its flag test answers nonzero (low byte), what `006ab360` gives for it; otherwise null.
pub fn object_entry(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr().wrapping_add(0x14));
    if object != 0 && typed_call!(FAMILY, 0x009b_af30, flag_test(e, Ptr::new(object))) as u8 != 0 {
        let object = e.mem.u32(this.addr().wrapping_add(0x14));
        return e.call(GET_ENTRY, &args![object]).u32();
    }
    0
}

// Typed from 009baf30
/// Unnamed in the engine map (`thiscall`, no stack word): `004fd420(8)` on `this`; its `EAX`
/// is passed on (callers test the low byte).
pub fn flag_test(e: &mut Engine, this: Ptr) -> u32 {
    e.call(HAS_FLAG, &args![this, 8u32]).u32()
}

// Typed from 009baf50
/// Unnamed in the engine map (`thiscall`, `RET 4`; next to the `MuzzleFlash` functions):
/// with an entry ([`object_entry`]) that `0048cee0` accepts, loads the model named by the
/// entry's vtable slot +0x14 (`ModelLoader::LoadFile` on `011c3b3c` with that name and
/// 0, 1, 0, 0, 0) and, when it loads, stores a clone of it (`00a5d680`) in the holder at +0xc
/// (`0066b0d0`). Then, when the holder has a node (`00559450`): removes Havok from it
/// (`0062bc10`), positions it (`009bb240` with `placement`), `009bb7f0`, starts its
/// animations (`00a6d2d0`), updates its properties (`00a5a040`), and updates it twice
/// (`00a59c60`) with a local built by `0043d410((float)(time - step), 1, 0)` from the game
/// time `011c3c08` and the `double` at `01090008`, the second time with the local's first
/// float set to the game time.
pub fn refresh_model(e: &mut Engine, this: Ptr, placement: u32) {
    let holder = this.addr().wrapping_add(0xc);
    let entry = object_entry(e, this);
    if entry != 0 && e.call(ENTRY_HAS_MODEL, &args![entry]).u32() != 0 {
        let name = e.vcall(entry, 0x14, &args![]).u32();
        let loader = e.mem.u32(MODEL_LOADER);
        let model = e
            .call(
                LOAD_FILE,
                &args![loader, name, 0u32, 1u32, 0u32, 0u32, 0u32],
            )
            .u32();
        if model != 0 {
            let clone = e.call(CLONE, &args![model]).u32();
            e.call(SET_NODE, &args![holder, clone]);
        }
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) == 0 {
        return;
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    e.call(REMOVE_HAVOK, &args![node]);
    e.call(POSITION_3D, &args![this, placement]);
    e.call(AFTER_POSITION, &args![this]);
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    e.call(START_ANIMATIONS, &args![node]);
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    e.call(UPDATE_PROPERTIES, &args![node]);
    let time = e.global::<u32>(GAME_TIME);
    let step: f64 = e.global(TIME_STEP);
    let start = x87_store32(x87_sub(x87_load32(time), step));
    e.with_stack(0xc, |e, local| {
        e.call(MAKE_UPDATE, &args![local, start, 1u32, 0u32]);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.call(NODE_UPDATE, &args![node, local]);
        let time = x87_quiet_bits(e.global::<u32>(GAME_TIME));
        e.mem.set_u32(local.addr(), time);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.call(NODE_UPDATE, &args![node, local]);
    });
}
