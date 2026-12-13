//! `bhkCharacterListenerSpell` (the Xbox PDB unit `fallout shared/magic/bhkcharacterlistenerspell`,
//! translated in `bhkcharacterlistenerspell.rs`), native: the Havok proxy's linear velocity, two
//! constant getters, and the listener that stores velocity and unit w into character entries.
//!
//! **Native.** Calls into this family go through `typed_call!`; the Havok proxy thunk and the
//! model-loader helpers stay by address.
//!
//! **Floats.** The unit vector's four floats are arguments, not maths.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `00620b80` (`this`): the character proxy of a reference (a wrapper over `0044ddc0`); the
/// map files it under `cameracaster`.
const GET_HAVOK_PROXY: u32 = 0x0062_0b80;
/// `00458b20` (no arguments): answers the address `01267e30` (a static zero vector).
const ZERO_VECTOR: u32 = 0x0045_8b20;
/// A virtual thunk (`00c89720`, `this`): jumps through vtable slot 0x94; the engine map names
/// it `bhkCharacterProxy::UnMarkRead`.
const THUNK_SLOT_94: u32 = 0x00c8_9720;
/// `hkpCharacterProxy::getLinearVelocity` (Xbox PDB, `00cac950`, `this` = the Havok proxy).
const HKP_GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
/// `00807770` (thiscall on the first argument: an index; returns an object whose +0x48
/// the loop below reads).
const ENTRY_OBJECT: u32 = 0x0080_7770;
/// `004b59f0` (cdecl, one word; unnamed, `globalfunc`).
const WORD_TEST: u32 = 0x004b_59f0;
/// `0043b540` (thiscall, returns a word; unnamed, `modelloader`).
const VALUE: u32 = 0x0043_b540;
/// `008c71b0` (thiscall on a stack word, one word; the map's name
/// `BGSChangeFlags::IsForcedChange` may come from folded code).
const STORE_FLAGS: u32 = 0x008c_71b0;
/// `0043b4d0` (thiscall on that stack word, returns a word; unnamed, `modelloader`).
const KIND: u32 = 0x0043_b4d0;
/// `004a3f10` (thiscall, one word; unnamed).
const SET_VALUE: u32 = 0x004a_3f10;
/// `005532a0` (thiscall on a stack block, four `float`s; returns a pointer; unnamed,
/// `tesobjectcell`).
const VECTOR: u32 = 0x0055_32a0;
/// `00807730` (thiscall: one word; unnamed).
const OWNER: u32 = 0x0080_7730;
/// `0089f4e0` (thiscall on the player; unnamed, `actor`).
const PLAYER_VALUE: u32 = 0x0089_f4e0;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;

// Typed from 00807080
/// `bhkCharacterProxy::GethkLinearVelocity` (Xbox PDB): the Havok character proxy of `this`
/// (`00620b80`); with none, the static zero vector (`00458b20`). With one, the call through
/// the thunk at `00c89720` (slot 0x94 of `this`) brackets the read of the proxy's linear
/// velocity (`hkpCharacterProxy::getLinearVelocity`), whose result is returned.
pub fn bhk_character_proxy_get_hk_linear_velocity(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = e.call(GET_HAVOK_PROXY, &args![this]).u32();
    let mut velocity = e.call(ZERO_VECTOR, &args![]).u32();
    if proxy != 0 {
        e.call(THUNK_SLOT_94, &args![this]);
        velocity = e.call(HKP_GET_LINEAR_VELOCITY, &args![proxy]).u32();
        e.call(THUNK_SLOT_94, &args![this]);
    }
    velocity
}

// Typed from 00806f00
/// Answers the constant address 01268344 without reading the receiver. The map names this body
/// `bhkCharacterProxy::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00806f00(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0126_8344
}

// Typed from 00806f10
/// Unnamed (`bhkcharacterlistenerspell`): answers 0xc0 without reading the receiver;
/// takes only `this` (plain `RET`).
pub fn fn_00806f10(_e: &mut Engine, _this: Ptr) -> u32 {
    0xc0
}

/// The two stores `fn_00806f20` makes into an entry: the receiver's Havok linear velocity
/// (`00807080`) through `004a3f10` on `entry + 0x10`, then the vector `005532a0` builds in
/// `block` from (0, 0, 0, 1) on `entry`.
fn store_velocity_and_unit_w(e: &mut Engine, this: Ptr, entry: u32, block: u32) {
    let velocity = typed_call!(
        FAMILY,
        0x0080_7080,
        bhk_character_proxy_get_hk_linear_velocity(e, this)
    );
    e.call(SET_VALUE, &args![entry.wrapping_add(0x10), velocity]);
    let vector = e
        .call(VECTOR, &args![block, 0.0f32, 0.0f32, 0.0f32, 1.0f32])
        .u32();
    e.call(SET_VALUE, &args![entry, vector]);
}

// Typed from 00806f20
/// Unnamed (`bhkcharacterlistenerspell`; thiscall with two words, `RET 8`): walks the
/// `*(table + 0x4c)` entries of 0x40 bytes at `*(table + 0x48)`. For each index the object
/// `00807770(source, index)` gives is looked at through its word +0x48: when `004b59f0`
/// is 0 and the `0043b4d0` kind (of the `0043b540` word stored by `008c71b0`) is not 0x1e,
/// the entry gets this proxy's linear velocity (+0x10) and the vector (0, 0, 0, 1); when
/// `004b59f0` is set and `00807730` of that word is the player's `0089f4e0` word, the
/// entry gets the same and the walk ends.
pub fn fn_00806f20(e: &mut Engine, this: Ptr, source: u32, table: u32) {
    e.with_stack(0x60, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x60 - offset;
        let count = e.mem.i32(table + 0x4c);
        let mut index = 0i32;
        while index < count {
            let entry = ((index as u32) << 6).wrapping_add(e.mem.u32(table + 0x48));
            let object = e.call(ENTRY_OBJECT, &args![source, index]).u32();
            let word = e.mem.u32(object + 0x48);
            let test = e.call(WORD_TEST, &args![word]).u32();
            let word = e.mem.u32(object + 0x48);
            let value = e.call(VALUE, &args![word]).u32();
            e.call(STORE_FLAGS, &args![local(0x20), value]);
            let kind = e.call(KIND, &args![local(0x20)]).u32();
            if test == 0 {
                if kind != 0x1e {
                    store_velocity_and_unit_w(e, this, entry, local(0x40));
                }
            } else {
                let word = e.mem.u32(object + 0x48);
                let owner = e.call(OWNER, &args![this, word]).u32();
                if owner != 0 {
                    let player = e.global::<u32>(PLAYER_POINTER);
                    if owner == e.call(PLAYER_VALUE, &args![player]).u32() {
                        store_velocity_and_unit_w(e, this, entry, local(0x60));
                        break;
                    }
                }
            }
            index += 1;
        }
    });
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_6f00, fn_00806f00(Ptr) -> u32),
        entry!(0x0080_6f10, fn_00806f10(Ptr) -> u32),
        entry!(0x0080_6f20, fn_00806f20(Ptr, u32, u32)),
        entry!(0x0080_7080, bhk_character_proxy_get_hk_linear_velocity(Ptr) -> u32),
    ]
}
