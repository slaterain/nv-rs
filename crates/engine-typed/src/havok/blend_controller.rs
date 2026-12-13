//! `bhkBlendController` (the `NiTimeController` that blends a ragdoll's hierarchy and velocity
//! gains over time) and its `NiTLargeArray<BLENDKEY>` key array: the array's remove-all, set-at
//! and set-size, the controller's clear, equality, key lookup, key-time refresh, gain restore,
//! destructor, force-controller removal, constructor, deleting destructor, binary save and load,
//! stream factory, key append, hit, get-up, knock-down, member copy, viewer strings, node get-up
//! entry and clone.
//!
//! **Threads.** The controller is driven by the animation and Havok steps, which run on the
//! main thread and on the Havok threads: [`Threads::Both`] as the family. **Floats.** x87
//! loads and stores go through [`x87_quiet_bits`]; key times are compared as the exe compares
//! them (`FCOM`, NaN included) and the interpolation is computed in `f64` and rounded to `f32`
//! where the exe stores a float ([`crate::native::to_float`]).

use engine_core::ptr::{Inline, Ptr};
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `-1.0f` (the empty key's time).
const MINUS_ONE: u32 = 0x0101_2054;
/// `100.0` (`double`): the divisor of the zero the exe builds as `0.0 / 100.0`.
const ZERO_DIVISOR: u32 = 0x0101_7a40;
/// `FLT_MAX` and `-FLT_MAX` as `double`.
const FLOAT_MAX: u32 = 0x0102_31b0;
const NEGATIVE_FLOAT_MAX: u32 = 0x0102_41b0;
/// `BLENDKEY` comparisons (`this` = first key, one stack argument = second key):
/// `00c9a620` answers "all three floats equal", `00c9a660` its negation.
const KEY_EQUAL: u32 = 0x00c9_a620;
const KEY_NOT_EQUAL: u32 = 0x00c9_a660;
/// `BLENDKEY` constructor (`00c9a6c0`, sets `(-1, 0, 0)`).
const KEY_CONSTRUCTOR: u32 = 0x00c9_a6c0;
/// `` `vector constructor iterator' `` (`00401050`, stdcall).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// `(1 - t) * a + t * b` (`00a42050`, cdecl: `t`, `a`, `b`; result in ST0).
const LERP: u32 = 0x00a4_2050;
/// The game heap: allocate (`00aa1070`), free (`00aa10f0`) and the new operator (`00aa13e0`).
const HEAP_ALLOCATE: u32 = 0x00aa_1070;
const HEAP_FREE: u32 = 0x00aa_10f0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `NiTimeController` (`00a6d220` constructor, `00a6d290` destructor body, `00a6cc80`
/// IsEqual, `00a6cfe0` member copy, `00a6d5e0` LoadBinary, `00a6d730` SaveBinary, `00a6d830`
/// GetViewerStrings).
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
/// `NiObjectNET::GetController` (`00a5c570`) and `RemoveController` (`00a5c480`).
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
/// Cast helper (`00653290`): the object when it is of the given class, else 0.
const IS_KIND_OF: u32 = 0x0065_3290;
/// `bhkBlendController::ms_RTTI` and the `bhkBlendCollisionObject` RTTI.
const BLEND_CONTROLLER_RTTI: u32 = 0x0126_81f0;
const BLEND_COLLISION_OBJECT_RTTI: u32 = 0x0126_7e64;
/// The RTTI of the force controller class, and the RTTI of a physics object.
const FORCE_CONTROLLER_RTTI: u32 = 0x0126_83f4;
const PHYSICS_OBJECT_RTTI: u32 = 0x0120_43f8;
/// `NiNode::ms_RTTI`.
const NODE_RTTI: u32 = 0x011f_4428;
/// `bhkBlendCollisionObject::SynchronizeMotionType` (Xbox PDB).
const SYNCHRONIZE_MOTION_TYPE: u32 = 0x00c8_1a50;
/// Called with the motion type flags of the world object (`00626cb0`).
const SET_MOTION_FLAGS: u32 = 0x0062_6cb0;
/// Reads the flags word of a physics object into the stack argument and answers its address
/// (`0043b4f0`).
const READ_OBJECT_FLAGS: u32 = 0x0043_b4f0;
/// `NiPoint3` scaled by a float (`0045bb20`), a 3-vector widened to 4 lanes (`004a3e00`), a
/// force applied to a vector (`00cb94a0`) and `hkpRigidBody::applyForce` (`00631100`).
const POINT_SCALE: u32 = 0x0045_bb20;
const VECTOR_FROM_POINT: u32 = 0x004a_3e00;
const APPLY_FORCE_VECTOR: u32 = 0x00cb_94a0;
const RIGID_BODY_APPLY_FORCE: u32 = 0x0063_1100;
/// Two methods on a physics object, each with the global at `01267e30` as argument.
const PHYSICS_REFRESH_A: u32 = 0x0056_1690;
const PHYSICS_REFRESH_B: u32 = 0x0056_17c0;
const IDENTITY_TRANSFORM: u32 = 0x0126_7e30;
/// Gain tables indexed by a five-bit class number (each entry two floats unless noted).
const HIT_GAINS: u32 = 0x011b_0f90;
const HIT_GAINS_ALTERNATE: u32 = 0x011b_1090;
const GET_UP_GAINS: u32 = 0x011b_1190;
const GET_UP_TARGETS: u32 = 0x011b_06d8;
const KNOCK_DOWN_GAINS: u32 = 0x011b_1210;
const HIT_KEY_TIME_A: u32 = 0x0103_0ff4;
const HIT_KEY_TIME_B: u32 = 0x0101_6248;
const START_TIME: u32 = 0x0101_5f5c;
const PASS_OUT_FORCE_SCALE: u32 = 0x011b_0f88;
const PASS_OUT_FORCE_UP: u32 = 0x011b_0f8c;
const PASS_OUT_TIME: u32 = 0x011a_fe64;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `"iKeys"`, `"Key%d: %.4f, %.4f, %.4f"`, the printf routine, the string allocator and
/// `_strcpy_s`.
const KEYS_LABEL: u32 = 0x010c_6be0;
const KEY_FORMAT: u32 = 0x010c_6bc8;
const SPRINTF: u32 = 0x0040_6d00;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const STRCPY_S: u32 = 0x00ec_65a6;
/// `NiGetViewerString` and its integer overload; the string array's resize and store.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

layout! {
    /// `bhkBlendController` (Xbox PDB), 0x5c bytes: an `NiTimeController` (0x34 bytes) followed
    /// by the blend keys.
    pub struct BhkBlendController: 0x5c {
        /// `m_fLoKeyTime` (Xbox PDB).
        0x14 m_fLoKeyTime: f32,
        /// `m_fHiKeyTime` (Xbox PDB).
        0x18 m_fHiKeyTime: f32,
        /// `iLastIndex` (Xbox PDB): the key index the last lookup ended on.
        0x34 iLastIndex: u32,
        /// `pBlendKeyA` (Xbox PDB): `NiTLargePrimitiveArray<BLENDKEY>`.
        0x38 pBlendKeyA: Inline<NiTLargeArray>,
        /// `fOriginalGain` (Xbox PDB).
        0x50 fOriginalGain: f32,
        /// `fOriginalVelGain` (Xbox PDB).
        0x54 fOriginalVelGain: f32,
        /// `iPriority` (Xbox PDB).
        0x58 iPriority: u32,
    }

    /// `NiTLargeArray<T>` (Xbox PDB), 0x18 bytes: vtable, element pointer and four counts.
    pub struct NiTLargeArray: 0x18 {
        /// `m_pBase` (Xbox PDB): the elements.
        0x04 m_pBase: u32,
        /// `m_uiMaxSize` (Xbox PDB): capacity.
        0x08 m_uiMaxSize: u32,
        /// `m_uiSize` (Xbox PDB): one past the highest used index.
        0x0C m_uiSize: u32,
        /// `m_uiESize` (Xbox PDB): number of non-empty elements.
        0x10 m_uiESize: u32,
        /// `m_uiGrowBy` (Xbox PDB).
        0x14 m_uiGrowBy: u32,
    }
}

/// `bhkBlendCollisionObject::fHeirGain` / `fVelGain` (Xbox PDB).
const COLLISION_OBJECT_HEIR_GAIN: u32 = 0x18;
const COLLISION_OBJECT_VEL_GAIN: u32 = 0x1c;
/// `BLENDKEY` size.
const KEY_SIZE: u32 = 12;

/// The three words of the empty key: `-1.0` through an x87 load and store, and `0.0 / 100.0`
/// rounded to a float.
fn empty_key_bits(e: &mut Engine) -> [u32; 3] {
    let marker = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    let zero = crate::native::to_float(0.0f64 / e.global::<f64>(ZERO_DIVISOR)).to_bits();
    [marker, zero, zero]
}

fn write_key(e: &mut Engine, slot: u32, key: [u32; 3]) {
    for (lane, word) in key.into_iter().enumerate() {
        e.mem.set_u32(slot + 4 * lane as u32, word);
    }
}

/// `FLD dword` / `FSTP dword` copy of one float.
fn copy_float(e: &mut Engine, destination: u32, source: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}

/// `FLD dword` / `FSTP dword` copy of a whole key.
fn copy_key(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..3 {
        copy_float(e, destination + 4 * lane, source + 4 * lane);
    }
}

/// A float read through an x87 load (a signalling NaN comes back quiet).
fn load_float(e: &Engine, address: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(address)))
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old
/// value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

// Typed from 00c9a6e0
/// `NiTLargeArray<BLENDKEY,NiTMallocInterface<BLENDKEY>>::RemoveAll` (Xbox PDB): sets every
/// key up to the size to the empty key, then clears the size and the used count.
pub fn blend_key_array_remove_all(e: &mut Engine, this: Ptr<NiTLargeArray>) {
    let size = e.get(this, NiTLargeArray::m_uiSize);
    if size != 0 {
        let empty = empty_key_bits(e);
        let mut index = 0u32;
        loop {
            let base = e.get(this, NiTLargeArray::m_pBase);
            write_key(e, base.wrapping_add(index * KEY_SIZE), empty);
            index += 1;
            if index >= e.get(this, NiTLargeArray::m_uiSize) {
                break;
            }
        }
    }
    e.set(this, NiTLargeArray::m_uiESize, 0);
    e.set(this, NiTLargeArray::m_uiSize, 0);
}

// Typed from 00c9a730
/// `NiTLargeArray<BLENDKEY,NiTMallocInterface<BLENDKEY>>::SetAt` (unconfirmed name): stores
/// the key at `value` at `index`. Past the size, the size becomes `index + 1` and the used
/// count goes up when the key is not the empty key; inside it, the used count follows the
/// slot changing between empty and not empty.
pub fn blend_key_array_set_at(e: &mut Engine, this: Ptr<NiTLargeArray>, index: u32, value: Ptr) {
    // The exe's frame (`SUB ESP,0x10`, three pushes): 0x1c bytes, the empty key at +0x10.
    e.with_stack(0x1c, |e, frame| {
        set_at_in_frame(e, this, index, value, frame.addr() + 0x10)
    });
}

/// [`blend_key_array_set_at`] in its frame: `temporary` is the empty key local.
fn set_at_in_frame(
    e: &mut Engine,
    this: Ptr<NiTLargeArray>,
    index: u32,
    value: Ptr,
    temporary: u32,
) {
    let empty = empty_key_bits(e);
    write_key(e, temporary, empty);
    if index >= e.get(this, NiTLargeArray::m_uiSize) {
        e.set(this, NiTLargeArray::m_uiSize, index.wrapping_add(1));
        if e.call(KEY_NOT_EQUAL, &args![value, temporary]).bool() {
            let used = e.get(this, NiTLargeArray::m_uiESize);
            e.set(this, NiTLargeArray::m_uiESize, used.wrapping_add(1));
        }
    } else {
        let set = e.call(KEY_NOT_EQUAL, &args![value, temporary]).bool();
        let base = e.get(this, NiTLargeArray::m_pBase);
        let slot = base.wrapping_add(index.wrapping_mul(KEY_SIZE));
        let used = e.get(this, NiTLargeArray::m_uiESize);
        if !set {
            if e.call(KEY_NOT_EQUAL, &args![slot, temporary]).bool() {
                e.set(this, NiTLargeArray::m_uiESize, used.wrapping_sub(1));
            }
        } else if e.call(KEY_EQUAL, &args![slot, temporary]).bool() {
            e.set(this, NiTLargeArray::m_uiESize, used.wrapping_add(1));
        }
    }
    let base = e.get(this, NiTLargeArray::m_pBase);
    let slot = base.wrapping_add(index.wrapping_mul(KEY_SIZE));
    copy_key(e, slot, value.addr());
}

// Typed from 00c9a820
/// `bhkBlendController::ClearKeys` (Xbox PDB): empties the key array, sets both original
/// gains to `-1.0` and the priority to 0.
pub fn bhk_blend_controller_clear_keys(e: &mut Engine, this: Ptr<BhkBlendController>) {
    typed_call!(
        FAMILY,
        0x00c9_a6e0,
        blend_key_array_remove_all(e, this.at(BhkBlendController::pBlendKeyA))
    );
    let marker = f32::from_bits(x87_quiet_bits(e.mem.u32(MINUS_ONE)));
    e.set(this, BhkBlendController::fOriginalVelGain, marker);
    e.set(this, BhkBlendController::iPriority, 0);
    e.set(this, BhkBlendController::fOriginalGain, marker);
}

// Typed from 00c9a840
/// `bhkBlendController::IsEqual` (Xbox PDB): the base `NiTimeController::IsEqual` and the
/// same number of keys, every float of every key equal (NaN is never equal).
pub fn bhk_blend_controller_is_equal(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    other: Ptr<BhkBlendController>,
) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let count = e.mem.u32(this.addr() + 0x48);
    if count != e.mem.u32(other.addr() + 0x48) {
        return false;
    }
    for index in 0..count {
        let mine = e.mem.u32(this.addr() + 0x3c) + index * KEY_SIZE;
        let theirs = e.mem.u32(other.addr() + 0x3c) + index * KEY_SIZE;
        for lane in 0..3 {
            let a = f32::from_bits(e.mem.u32(mine + 4 * lane));
            let b = f32::from_bits(e.mem.u32(theirs + 4 * lane));
            if a != b {
                return false;
            }
        }
    }
    true
}

// Typed from 00c9a8c0
/// Looks up the two gains at `time` (unconfirmed name): answers false when there are no
/// keys; with one key, that key's two gains; else it moves `iLastIndex` (`+0x34`) to the last
/// key whose time is below `time` (starting over from key 0 when the remembered key is later
/// than `time`), and writes `lerp(t, gains of that key, gains of the next key)` with
/// `t = (time - lower) / (upper - lower)` to `first_gain` and `second_gain`, or the lower
/// key's gains when the two key times are equal. The exe scans four keys per step; the result
/// is the same as scanning one by one.
pub fn fn_00c9a8c0(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    time: f32,
    first_gain: Ptr,
    second_gain: Ptr,
) -> bool {
    let me = this.addr();
    let count = e.mem.u32(me + 0x48);
    if count == 0 {
        return false;
    }
    if count == 1 {
        let keys = e.mem.u32(me + 0x3c);
        copy_float(e, first_gain.addr(), keys + 4);
        let keys = e.mem.u32(me + 0x3c);
        copy_float(e, second_gain.addr(), keys + 8);
        return true;
    }
    let keys = e.mem.u32(me + 0x3c);
    let last = count - 1;
    let mut current = e.mem.u32(me + 0x34);
    let mut lower = load_float(e, keys.wrapping_add(current.wrapping_mul(KEY_SIZE)));
    if lower > time {
        e.mem.set_u32(me + 0x34, 0);
        current = 0;
        lower = load_float(e, keys);
    }
    let mut index = current.wrapping_add(1);
    let mut upper = lower;
    let mut found = false;
    let scan = |e: &mut Engine, index: &mut u32, lower: &mut f32, upper: &mut f32| -> bool {
        let key_time = load_float(e, keys.wrapping_add(index.wrapping_mul(KEY_SIZE)));
        if time <= key_time {
            *upper = key_time;
            return true;
        }
        let passed = e.mem.u32(me + 0x34);
        e.mem.set_u32(me + 0x34, passed.wrapping_add(1));
        *lower = key_time;
        *index = index.wrapping_add(1);
        false
    };
    if (last.wrapping_sub(index).wrapping_add(1) as i32) >= 4 {
        'blocks: loop {
            for _ in 0..4 {
                if scan(e, &mut index, &mut lower, &mut upper) {
                    found = true;
                    break 'blocks;
                }
            }
            if index > last.wrapping_sub(3) {
                break;
            }
        }
    }
    if !found {
        while index <= last {
            if scan(e, &mut index, &mut lower, &mut upper) {
                found = true;
                break;
            }
        }
    }
    if !found {
        upper = lower;
    }
    let keys = e.mem.u32(me + 0x3c);
    let current = e.mem.u32(me + 0x34);
    let lower_key = keys.wrapping_add(current.wrapping_mul(KEY_SIZE));
    let first_lower = load_float(e, lower_key + 4);
    let second_lower = load_float(e, lower_key + 8);
    let difference = f64::from(upper) - f64::from(lower);
    if difference == 0.0 {
        e.mem.set_f32(first_gain.addr(), first_lower);
        e.mem.set_f32(second_gain.addr(), second_lower);
        return true;
    }
    let fraction = crate::native::to_float((f64::from(time) - f64::from(lower)) / difference);
    let upper_key = e
        .mem
        .u32(me + 0x3c)
        .wrapping_add(index.wrapping_mul(KEY_SIZE));
    let first_upper = load_float(e, upper_key + 4);
    let first = e
        .call(LERP, &args![fraction, first_lower, first_upper])
        .f32();
    e.mem.set_f32(first_gain.addr(), first);
    let upper_key = e
        .mem
        .u32(me + 0x3c)
        .wrapping_add(index.wrapping_mul(KEY_SIZE));
    let second_upper = load_float(e, upper_key + 8);
    let second = e
        .call(LERP, &args![fraction, second_lower, second_upper])
        .f32();
    e.mem.set_f32(second_gain.addr(), second);
    true
}

// Typed from 00c9ab10
/// Refreshes the low and high key times (`+0x14`, `+0x18`) from the keys (unconfirmed name):
/// with no keys both become 0.0. Otherwise the low time becomes the first key's time when
/// that is below it or the low time is `FLT_MAX`, and the high time becomes the last key's
/// time when that is below it or the high time is `-FLT_MAX` (comparisons as the exe's `FCOM`
/// flags, NaN included).
pub fn fn_00c9ab10(e: &mut Engine, this: Ptr<BhkBlendController>) {
    let me = this.addr();
    let mut low = 0.0f32;
    let mut high = 0.0f32;
    let count = e.mem.u32(me + 0x48);
    if count != 0 {
        let keys = e.mem.u32(me + 0x3c);
        let first = load_float(e, keys);
        low = load_float(e, me + 0x14);
        high = load_float(e, me + 0x18);
        let float_max: f64 = e.global(FLOAT_MAX);
        if first < low || f64::from(low) == float_max {
            low = first;
        }
        let last = load_float(
            e,
            keys.wrapping_add(count.wrapping_mul(KEY_SIZE))
                .wrapping_sub(KEY_SIZE),
        );
        let negative_float_max: f64 = e.global(NEGATIVE_FLOAT_MAX);
        if last < high || f64::from(high) == negative_float_max {
            high = last;
        }
    }
    e.set(this, BhkBlendController::m_fLoKeyTime, low);
    e.set(this, BhkBlendController::m_fHiKeyTime, high);
}

// Typed from 00c9abc0
/// `bhkBlendController::RestoreOriginalGains` (Xbox PDB): when bit 8 of the flags is set and
/// the saved gain `+0x50` is not below zero (NaN counts as below), puts the two saved gains
/// back into the collision object (`+0x18`, `+0x1c`) and marks them `-1.0`.
pub fn bhk_blend_controller_restore_original_gains(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    collision_object: Ptr,
) {
    let me = this.addr();
    if e.mem.u8(me + 9) & 1 == 0 {
        return;
    }
    let gain = f32::from_bits(e.mem.u32(me + 0x50));
    let at_least_zero = 0.0 <= gain;
    if !at_least_zero {
        return;
    }
    copy_float(
        e,
        collision_object.addr() + COLLISION_OBJECT_HEIR_GAIN,
        me + 0x50,
    );
    copy_float(
        e,
        collision_object.addr() + COLLISION_OBJECT_VEL_GAIN,
        me + 0x54,
    );
    let marker = f32::from_bits(x87_quiet_bits(e.mem.u32(MINUS_ONE)));
    e.mem.set_f32(me + 0x54, marker);
    e.mem.set_f32(me + 0x50, marker);
}

// Typed from 00c9ac00
/// `NiTLargeArray<BLENDKEY,NiTMallocInterface<BLENDKEY>>::SetSize` (unconfirmed name): does
/// nothing when `new_size` is the capacity. Shrinking first resets the keys from `new_size`
/// to the old size that are not the empty key (counting them out of the used count) and cuts
/// the size. Then the capacity becomes `new_size`; a new block (`00aa1070`) takes the
/// surviving keys (through x87 copies) and the rest is filled with the empty key; zero
/// leaves no block. The old block is freed (`00aa10f0`).
pub fn blend_key_array_set_size(e: &mut Engine, this: Ptr<NiTLargeArray>, new_size: u32) {
    if new_size == e.get(this, NiTLargeArray::m_uiMaxSize) {
        return;
    }
    let empty = empty_key_bits(e);
    if new_size < e.get(this, NiTLargeArray::m_uiSize) {
        let marker = f32::from_bits(empty[0]);
        let zero = f32::from_bits(empty[1]);
        let mut index = new_size;
        loop {
            let base = e.get(this, NiTLargeArray::m_pBase);
            let slot = base.wrapping_add(index.wrapping_mul(KEY_SIZE));
            let is_empty = f32::from_bits(e.mem.u32(slot)) == marker
                && f32::from_bits(e.mem.u32(slot + 4)) == zero
                && f32::from_bits(e.mem.u32(slot + 8)) == zero;
            if !is_empty {
                write_key(e, slot, empty);
                let used = e.get(this, NiTLargeArray::m_uiESize);
                e.set(this, NiTLargeArray::m_uiESize, used.wrapping_sub(1));
            }
            index += 1;
            if index >= e.get(this, NiTLargeArray::m_uiSize) {
                break;
            }
        }
        e.set(this, NiTLargeArray::m_uiSize, new_size);
    }
    let old_base = e.get(this, NiTLargeArray::m_pBase);
    e.set(this, NiTLargeArray::m_uiMaxSize, new_size);
    if new_size == 0 {
        e.set(this, NiTLargeArray::m_pBase, 0);
    } else {
        let new_base = e
            .call(HEAP_ALLOCATE, &args![new_size.wrapping_mul(KEY_SIZE)])
            .u32();
        e.set(this, NiTLargeArray::m_pBase, new_base);
        let size = e.get(this, NiTLargeArray::m_uiSize);
        for index in 0..size {
            let offset = index * KEY_SIZE;
            let destination = e.get(this, NiTLargeArray::m_pBase) + offset;
            copy_key(e, destination, old_base + offset);
        }
        let mut index = e.get(this, NiTLargeArray::m_uiSize);
        if index < e.get(this, NiTLargeArray::m_uiMaxSize) {
            loop {
                let base = e.get(this, NiTLargeArray::m_pBase);
                write_key(e, base.wrapping_add(index * KEY_SIZE), empty);
                index += 1;
                if index >= e.get(this, NiTLargeArray::m_uiMaxSize) {
                    break;
                }
            }
        }
    }
    e.call(HEAP_FREE, &args![old_base]);
}

// Typed from 00c9ad60
/// `bhkBlendController` destructor body (RTTI of vtable `010c6b14`): sets the class vtable
/// and the array's vtable (`010c6b04`), frees the key block (`00aa10f0`) and runs the
/// `NiTimeController` destructor body (`00a6d290`).
pub fn fn_00c9ad60(e: &mut Engine, this: Ptr<BhkBlendController>) {
    let me = this.addr();
    e.mem.set_u32(me, 0x010c_6b14);
    let base = e.mem.u32(me + 0x3c);
    e.mem.set_u32(me + 0x38, 0x010c_6b04);
    e.call(HEAP_FREE, &args![base]);
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
}

// Typed from 00c9add0
/// `bhkBlendController::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_81f0.
pub fn bhk_blend_controller_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_81f0
}

// Typed from 00c9ade0
/// `bhkBlendController::ClearForceController` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, when bit 15 of the flags byte at `+8` is set and the target (`+0x2c`) has a
/// controller of the force controller class, removes it (`00a5c480`) and answers true.
pub fn bhk_blend_controller_clear_force_controller(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
) -> bool {
    let scope = enter_scope(e);
    let mut removed = false;
    if (e.mem.u8(this.addr() + 8) >> 7) & 1 != 0 {
        let target = e.mem.u32(this.addr() + 0x2c);
        let controller = e
            .call(GET_CONTROLLER, &args![target, FORCE_CONTROLLER_RTTI])
            .u32();
        if controller != 0 {
            e.call(REMOVE_CONTROLLER, &args![target, controller]);
            removed = true;
        }
    }
    leave_scope(e, scope);
    removed
}

// Typed from 00c9aeb0
/// `bhkBlendController::bhkBlendController` (Xbox PDB): the `NiTimeController` constructor
/// (`00a6d220`), the class vtable `010c6b14`, the key array empty (vtable `010c6b0c`, grow-by
/// 1) and both original gains `-1.0`. Answers `this`.
pub fn bhk_blend_controller_construct(e: &mut Engine, this: Ptr<BhkBlendController>) -> Ptr {
    let me = this.addr();
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![this]);
    let marker = f32::from_bits(x87_quiet_bits(e.mem.u32(MINUS_ONE)));
    e.mem.set_u32(me, 0x010c_6b14);
    e.mem.set_u32(me + 0x40, 0);
    e.mem.set_u32(me + 0x44, 0);
    e.mem.set_u32(me + 0x48, 0);
    e.mem.set_u32(me + 0x3c, 0);
    e.mem.set_u32(me + 0x4c, 1);
    e.mem.set_u32(me + 0x38, 0x010c_6b0c);
    e.mem.set_f32(me + 0x50, marker);
    e.mem.set_u32(me + 0x34, 0);
    e.mem.set_f32(me + 0x54, marker);
    e.mem.set_u32(me + 0x58, 0);
    this.cast()
}

// Typed from 00c9af20
/// `bhkBlendController::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// at `00c9ad60`, then the sized delete (`00aa1460`, `(this, 0x5c)`) when bit 0 of `flags`
/// is set. Answers `this`.
pub fn bhk_blend_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(FAMILY, 0x00c9_ad60, fn_00c9ad60(e, this.cast()));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x5cu32]);
    }
    this
}

// Typed from 00c9af40
/// `bhkBlendController::SaveBinary` (Xbox PDB): the base `NiTimeController::SaveBinary`
/// (`00a6d730`), then through the stream's writer (`stream + 0x250` is the output object,
/// whose function pointer at `+0xc` is called as `(output, buffer, size, &size, 1)` and whose
/// position `+4` advances by the answer) the key count (4 bytes) and each key (12 bytes).
/// When the byte at `stream + 0x1e4` is not 1 the three words of each key are byte-swapped;
/// the count never is.
pub fn bhk_blend_controller_save_binary(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    stream: Ptr,
) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let count = e.mem.u32(this.addr() + 0x48);
    // The exe's frame: 0x28 bytes, `this` at +0x10, the size word at +0xc, one key at +0x14
    // and the count in the `stream` argument's own slot at +0x24.
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let count_slot = frame + 0x24;
        let size_slot = frame + 0xc;
        let key = frame + 0x14;
        e.mem.set_u32(frame + 0x24, stream.addr());
        e.mem.set_u32(frame + 0x10, this.addr());
        e.mem.set_u32(count_slot, count);
        let output = e.mem.u32(stream.addr() + 0x250);
        e.mem.set_u32(size_slot, 4);
        let writer = e.mem.u32(output + 0xc);
        let written = e
            .call(writer, &args![output, count_slot, 4u32, size_slot, 1u32])
            .u32();
        let position = e.mem.u32(output + 4);
        e.mem.set_u32(output + 4, position.wrapping_add(written));
        let mut index = 0u32;
        if count != 0 {
            loop {
                let source = e.mem.u32(this.addr() + 0x3c) + index * KEY_SIZE;
                copy_key(e, key, source);
                if e.mem.u8(stream.addr() + 0x1e4) != 1 {
                    for lane in 0..3 {
                        let word = e.mem.u32(key + 4 * lane);
                        e.mem.set_u32(key + 4 * lane, word.swap_bytes());
                    }
                }
                let output = e.mem.u32(stream.addr() + 0x250);
                let writer = e.mem.u32(output + 0xc);
                e.mem.set_u32(size_slot, 0xc);
                let written = e
                    .call(writer, &args![output, key, 0xcu32, size_slot, 1u32])
                    .u32();
                let position = e.mem.u32(output + 4);
                e.mem.set_u32(output + 4, position.wrapping_add(written));
                index += 1;
                if index >= count {
                    break;
                }
            }
        }
    });
}

// Typed from 00c9b020
/// Stream factory of the class (unconfirmed name): allocates 0x5c bytes (`00aa13e0`) and
/// constructs a `bhkBlendController` in them; answers the object, or 0 when the allocation
/// failed.
pub fn fn_00c9b020(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x5cu32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c9_aeb0,
        bhk_blend_controller_construct(e, Ptr::new(block))
    )
}

// Typed from 00c9b1a0
/// Appends the key at `key` (unconfirmed name): inside the `TLS + 0x2b4 = 0x10` scope, grows
/// the array by its grow-by (`+0x4c`) when the size has reached the capacity, stores the key
/// at the old size (`00c9a730`), resets `iLastIndex` and refreshes the key times
/// (`00c9ab10`).
pub fn fn_00c9b1a0(e: &mut Engine, this: Ptr<BhkBlendController>, key: Ptr) {
    let scope = enter_scope(e);
    let array = this.at(BhkBlendController::pBlendKeyA);
    let size = e.get(array, NiTLargeArray::m_uiSize);
    if size >= e.get(array, NiTLargeArray::m_uiMaxSize) {
        let grow_by = e.get(array, NiTLargeArray::m_uiGrowBy);
        typed_call!(
            FAMILY,
            0x00c9_ac00,
            blend_key_array_set_size(e, array, grow_by.wrapping_add(size))
        );
    }
    typed_call!(
        FAMILY,
        0x00c9_a730,
        blend_key_array_set_at(e, array, size, key)
    );
    e.set(this, BhkBlendController::iLastIndex, 0);
    typed_call!(FAMILY, 0x00c9_ab10, fn_00c9ab10(e, this));
    leave_scope(e, scope);
}

/// The children of a node: virtual `+0xc` (`IsNode`) answers the node, whose child pointers
/// are at `+0xa0` (the count is the 16-bit word at `+0xa6`, read again on each step).
fn for_each_child(e: &mut Engine, object: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    if e.mem.u16(node + 0xa6) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let children = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(children + index * 4);
        visit(e, child);
        index += 1;
        if index >= u32::from(e.mem.u16(node + 0xa6)) {
            break;
        }
    }
}

/// The class number the gain tables are indexed by: the flags word `+0x2c` of the rigid body
/// behind the world object (`object + 0x10`, body at `+8`, flags at `body + 0x10 + 0x1c`), 0
/// when any link is missing.
fn collision_class_flags(e: &mut Engine, blend_object: u32) -> u32 {
    let world_object = e.mem.u32(blend_object + 0x10);
    if world_object == 0 {
        return 0;
    }
    let body = e.mem.u32(world_object + 8);
    if body == 0 {
        return 0;
    }
    let shifted = body.wrapping_add(0x10);
    if shifted == 0 {
        return 0;
    }
    e.mem.u32(shifted + 0x1c)
}

// Typed from 00c9b250
/// `bhkBlendController::DoHit` (Xbox PDB), cdecl `(object, pass_through, quad)`: for an
/// object whose collision object is a `bhkBlendCollisionObject`, takes the gain pair of the
/// object's class number (table `011b0f90`, or `011b1090` when the low byte of `quad` is not
/// 0), each capped at the object's current gain, and, when the object has a blend controller
/// of at most priority 1, replaces its keys by three (times 0, `01030ff4`, `01016248`) and
/// starts it. Then recurses on the children (`IsNode`) with the other two arguments.
pub fn bhk_blend_controller_do_hit(e: &mut Engine, object: Ptr, pass_through: f32, quad: u32) {
    if object.addr() == 0 {
        return;
    }
    let collision_object = e.mem.u32(object.addr() + 0x1c);
    let mut blend_object = 0;
    if collision_object != 0 {
        blend_object = e
            .call(
                IS_KIND_OF,
                &args![collision_object, BLEND_COLLISION_OBJECT_RTTI],
            )
            .u32();
    }
    if blend_object != 0 {
        let class = (collision_class_flags(e, blend_object) >> 8) & 0x1f;
        let (heir_table, vel_table) = if quad as u8 != 0 {
            (HIT_GAINS_ALTERNATE, HIT_GAINS_ALTERNATE + 4)
        } else {
            (HIT_GAINS, HIT_GAINS + 4)
        };
        let table_a = load_float(e, heir_table + class * 8);
        let table_b = load_float(e, vel_table + class * 8);
        let heir_current = load_float(e, blend_object + COLLISION_OBJECT_HEIR_GAIN);
        let heir = if table_a > heir_current {
            heir_current
        } else {
            table_a
        };
        let vel_current = load_float(e, blend_object + COLLISION_OBJECT_VEL_GAIN);
        let vel = if table_b > vel_current {
            vel_current
        } else {
            table_b
        };
        let controller = e
            .call(GET_CONTROLLER, &args![object, BLEND_CONTROLLER_RTTI])
            .u32();
        if controller != 0 && e.mem.u32(controller + 0x58) <= 1 {
            let controller = Ptr::<BhkBlendController>::new(controller);
            typed_call!(
                FAMILY,
                0x00c9_a820,
                bhk_blend_controller_clear_keys(e, controller)
            );
            e.set(controller, BhkBlendController::iPriority, 1);
            if e.mem.u32(controller.addr() + 0x48) == 0 {
                e.with_stack(0x24, |e, keys| {
                    e.call(
                        VECTOR_CONSTRUCTOR_ITERATOR,
                        &args![keys, KEY_SIZE, 3u32, KEY_CONSTRUCTOR],
                    );
                    let key = |index: u32| keys.addr() + index * KEY_SIZE;
                    let zero = 0.0f32;
                    e.mem.set_f32(key(0) + 4, heir);
                    e.mem.set_f32(key(0) + 8, vel);
                    e.mem.set_f32(key(0), zero);
                    e.mem.set_f32(key(1) + 4, table_a);
                    e.mem.set_f32(key(1) + 8, table_b);
                    let time_a = load_float(e, HIT_KEY_TIME_A);
                    e.mem.set_f32(key(1), time_a);
                    e.mem.set_f32(key(2) + 4, 1.0);
                    e.mem.set_f32(key(2) + 8, 1.0);
                    let time_b = load_float(e, HIT_KEY_TIME_B);
                    e.mem.set_f32(key(2), time_b);
                    let array = controller.at(BhkBlendController::pBlendKeyA);
                    typed_call!(FAMILY, 0x00c9_ac00, blend_key_array_set_size(e, array, 3));
                    for index in 0..3 {
                        typed_call!(
                            FAMILY,
                            0x00c9_b1a0,
                            fn_00c9b1a0(e, controller, Ptr::new(key(index)))
                        );
                    }
                });
                let me = controller.addr();
                e.mem.set_f32(me + 0x14, 0.0);
                let flags = e.mem.u16(me + 8);
                e.mem.set_f32(me + 0x18, 1.0);
                e.mem.set_f32(me + 0xc, 1.0);
                e.mem.set_f32(me + 0x10, 0.0);
                e.mem.set_u16(me + 8, (flags & 0xfff5) | 0x1c5);
                let start = load_float(e, START_TIME);
                e.vcall(me, 0x8c, &args![start]);
            }
        }
    }
    let pass = x87_quiet(pass_through);
    for_each_child(e, object.addr(), |e, child| {
        bhk_blend_controller_do_hit(e, Ptr::new(child), pass, quad);
    });
}

// Typed from 00c9b470
/// Get-up blend (unconfirmed name), cdecl `(object, key_time)`: for an object whose
/// collision object is a `bhkBlendCollisionObject` (its world object's motion flags are
/// first passed to `00626cb0` with bits masked by `0xffffff88 | 8`), a blend controller of
/// the object gets keys `(0, 0, 0)` and `(table gain, table entry)` with the table
/// `011b1190` giving the time (only when it is not below zero, NaN counts as below) and
/// priority 2, then starts. Without such an object, a physics object (`012043f8`) whose
/// flags say character-like (class 8 or 0x1d with 0x1f00 bits equal to 0x1400, or neither)
/// gets its virtual `+0xe4` called with 4. Recurses on the children.
pub fn fn_00c9b470(e: &mut Engine, object: Ptr, key_time: f32) {
    if object.addr() == 0 {
        return;
    }
    let collision_object = e.mem.u32(object.addr() + 0x1c);
    let mut blend_object = 0;
    if collision_object != 0 {
        blend_object = e
            .call(
                IS_KIND_OF,
                &args![collision_object, BLEND_COLLISION_OBJECT_RTTI],
            )
            .u32();
    }
    if blend_object != 0 {
        let world_object = e.mem.u32(blend_object + 0x10);
        let mut flags = 0u32;
        if world_object != 0 {
            let body = e.mem.u32(world_object + 8);
            if body != 0 {
                let shifted = body.wrapping_add(0x10);
                if shifted != 0 {
                    flags = e.mem.u32(shifted + 0x1c);
                }
            }
            flags = (flags & 0xffff_ff88) | 8;
            e.call(SET_MOTION_FLAGS, &args![world_object, flags]);
        }
        let class = (flags >> 8) & 0x1f;
        let gain = load_float(e, GET_UP_GAINS + class * 4);
        let controller = e
            .call(GET_CONTROLLER, &args![object, BLEND_CONTROLLER_RTTI])
            .u32();
        if controller != 0 && 0.0 <= gain {
            let first = load_float(e, GET_UP_TARGETS + class * 8);
            let second = load_float(e, GET_UP_TARGETS + class * 8 + 4);
            let controller = Ptr::<BhkBlendController>::new(controller);
            typed_call!(
                FAMILY,
                0x00c9_a820,
                bhk_blend_controller_clear_keys(e, controller)
            );
            e.set(controller, BhkBlendController::iPriority, 2);
            if e.mem.u32(controller.addr() + 0x48) == 0 {
                e.with_stack(0x18, |e, keys| {
                    e.call(
                        VECTOR_CONSTRUCTOR_ITERATOR,
                        &args![keys, KEY_SIZE, 2u32, KEY_CONSTRUCTOR],
                    );
                    let key = |index: u32| keys.addr() + index * KEY_SIZE;
                    e.mem.set_f32(key(0) + 4, 0.0);
                    e.mem.set_f32(key(0) + 8, 0.0);
                    e.mem.set_f32(key(0), 0.0);
                    e.mem.set_f32(key(1) + 4, first);
                    e.mem.set_f32(key(1) + 8, second);
                    e.mem.set_f32(key(1), gain);
                    let array = controller.at(BhkBlendController::pBlendKeyA);
                    typed_call!(FAMILY, 0x00c9_ac00, blend_key_array_set_size(e, array, 2));
                    for index in 0..2 {
                        typed_call!(
                            FAMILY,
                            0x00c9_b1a0,
                            fn_00c9b1a0(e, controller, Ptr::new(key(index)))
                        );
                    }
                });
                let me = controller.addr();
                e.mem.set_f32(me + 0x14, x87_quiet(key_time));
                let flags = e.mem.u16(me + 8);
                e.mem.set_f32(me + 0x18, gain);
                e.mem.set_f32(me + 0x10, 0.0);
                e.mem.set_f32(me + 0xc, 1.0);
                e.mem.set_u16(me + 8, (flags & 0xfef5) | 0xc5);
                let start = load_float(e, START_TIME);
                e.vcall(me, 0x8c, &args![start]);
            }
        }
    } else if collision_object != 0 {
        let physics = e
            .call(IS_KIND_OF, &args![collision_object, PHYSICS_OBJECT_RTTI])
            .u32();
        if physics != 0 {
            let body = e.mem.u32(physics + 0x10);
            if body != 0 {
                let flags = e.with_stack(4, |e, out| {
                    let flags_address = e.call(READ_OBJECT_FLAGS, &args![body, out]).u32();
                    e.mem.u32(flags_address)
                });
                let class = flags & 0x7f;
                let skip = (class == 8 || class == 0x1d) && (flags & 0x1f00) != 0x1400;
                if !skip {
                    e.vcall(body, 0xe4, &args![4u32]);
                }
            }
        }
    }
    let pass = x87_quiet(key_time);
    for_each_child(e, object.addr(), |e, child| {
        fn_00c9b470(e, Ptr::new(child), pass);
    });
}

// Typed from 00c9b670
/// `bhkBlendController::DoKnockDown` (Xbox PDB), cdecl
/// `(object, position, pass_through, key_time, apply_only)`: for an object whose collision
/// object is a `bhkBlendCollisionObject` (synchronized first, `00c81a50`), reads the
/// knock-down gain of its class (table `011b1210`) and, when it is not below zero and the
/// object has a blend controller: with a nonzero low byte of `apply_only`, calls the
/// collision object's virtual `+0xb0` with `(1, 0, 0)`; else replaces the keys by two (times
/// 0 and the gain, the gains 0.0 and the collision object's) and starts the controller, and,
/// when the object has no force-class controller, pushes it by the force
/// `position * 011b0f88` (up component `011b0f8c`, `00cb94a0`). Without a blend collision
/// object, a physics object's virtual `+0xe4` is called with 1 and, unless `apply_only`,
/// `hkpRigidBody::applyForce` with the same force. Recurses on the children.
pub fn bhk_blend_controller_do_knock_down(
    e: &mut Engine,
    object: Ptr,
    position: Ptr,
    pass_through: u32,
    key_time: f32,
    apply_only: u32,
) {
    if object.addr() == 0 {
        return;
    }
    let apply_only_byte = apply_only as u8;
    let collision_object = e.mem.u32(object.addr() + 0x1c);
    let mut blend_object = 0;
    if collision_object != 0 {
        blend_object = e
            .call(
                IS_KIND_OF,
                &args![collision_object, BLEND_COLLISION_OBJECT_RTTI],
            )
            .u32();
    }
    if blend_object != 0 {
        e.call(SYNCHRONIZE_MOTION_TYPE, &args![blend_object]);
        let flags = collision_class_flags(e, blend_object);
        let gain = load_float(e, KNOCK_DOWN_GAINS + ((flags >> 8) & 0x1f) * 4);
        let controller = e
            .call(GET_CONTROLLER, &args![object, BLEND_CONTROLLER_RTTI])
            .u32();
        if controller != 0 && 0.0 <= gain {
            if apply_only_byte != 0 {
                e.vcall(blend_object, 0xb0, &args![1u32, 0u32, 0u32]);
            } else {
                let heir = load_float(e, blend_object + COLLISION_OBJECT_HEIR_GAIN);
                let vel = load_float(e, blend_object + COLLISION_OBJECT_VEL_GAIN);
                let controller = Ptr::<BhkBlendController>::new(controller);
                typed_call!(
                    FAMILY,
                    0x00c9_a820,
                    bhk_blend_controller_clear_keys(e, controller)
                );
                e.set(controller, BhkBlendController::iPriority, 2);
                if e.mem.u32(controller.addr() + 0x48) == 0 {
                    e.with_stack(0x18, |e, keys| {
                        e.call(
                            VECTOR_CONSTRUCTOR_ITERATOR,
                            &args![keys, KEY_SIZE, 2u32, KEY_CONSTRUCTOR],
                        );
                        let key = |index: u32| keys.addr() + index * KEY_SIZE;
                        e.mem.set_f32(key(0) + 4, heir);
                        e.mem.set_f32(key(0) + 8, vel);
                        e.mem.set_f32(key(0), 0.0);
                        e.mem.set_f32(key(1) + 4, 0.0);
                        e.mem.set_f32(key(1) + 8, 0.0);
                        e.mem.set_f32(key(1), gain);
                        let array = controller.at(BhkBlendController::pBlendKeyA);
                        typed_call!(FAMILY, 0x00c9_ac00, blend_key_array_set_size(e, array, 2));
                        for index in 0..2 {
                            typed_call!(
                                FAMILY,
                                0x00c9_b1a0,
                                fn_00c9b1a0(e, controller, Ptr::new(key(index)))
                            );
                        }
                    });
                    let me = controller.addr();
                    e.mem.set_f32(me + 0x14, x87_quiet(key_time));
                    e.mem.set_f32(me + 0x18, gain);
                    e.mem.set_f32(me + 0x10, 0.0);
                    let flags = e.mem.u16(me + 8);
                    e.mem.set_u16(me + 8, (flags & 0xfef5) | 0xc5);
                    e.mem.set_f32(me + 0xc, 1.0);
                    let start = load_float(e, START_TIME);
                    e.vcall(me, 0x8c, &args![start]);
                }
                let force_controller = e
                    .call(GET_CONTROLLER, &args![object, FORCE_CONTROLLER_RTTI])
                    .u32();
                if force_controller == 0 {
                    push_by_position(e, object, position, None);
                }
            }
        }
    } else if collision_object != 0 {
        let physics = e
            .call(IS_KIND_OF, &args![collision_object, PHYSICS_OBJECT_RTTI])
            .u32();
        if physics != 0 {
            let body = e.mem.u32(physics + 0x10);
            if body != 0 {
                let flags = e.with_stack(4, |e, out| {
                    let flags_address = e.call(READ_OBJECT_FLAGS, &args![body, out]).u32();
                    e.mem.u32(flags_address)
                });
                let class = flags & 0x7f;
                let skip = (class == 8 || class == 0x1d) && (flags & 0x1f00) != 0x1400;
                if !skip {
                    e.vcall(body, 0xe4, &args![1u32]);
                    if apply_only_byte == 0 {
                        push_by_position(e, object, position, Some(body));
                    }
                }
            }
        }
    }
    let pass_key_time = x87_quiet(key_time);
    for_each_child(e, object.addr(), |e, child| {
        bhk_blend_controller_do_knock_down(
            e,
            Ptr::new(child),
            position,
            pass_through,
            pass_key_time,
            apply_only,
        );
    });
}

/// The force of `DoKnockDown`: `position` scaled by `011b0f88` (`0045bb20`), widened to a
/// 4-lane vector (`004a3e00`). With `rigid_body` (the physics object's body), the vector goes
/// to `hkpRigidBody::applyForce(body + 8, 011afe64, vector)`; else to
/// `00cb94a0(object, vector, 011b0f8c)`.
fn push_by_position(e: &mut Engine, object: Ptr, position: Ptr, rigid_body: Option<u32>) {
    e.with_stack(0x1c, |e, frame| {
        let scaled = frame;
        let widened = frame.byte_add(0xc);
        let scale = load_float(e, PASS_OUT_FORCE_SCALE);
        e.call(POINT_SCALE, &args![position, scaled, scale]);
        let vector = e.call(VECTOR_FROM_POINT, &args![widened, scaled]).u32();
        match rigid_body {
            None => {
                let up = load_float(e, PASS_OUT_FORCE_UP);
                e.call(APPLY_FORCE_VECTOR, &args![object, vector, up]);
            }
            Some(body) => {
                let time = load_float(e, PASS_OUT_TIME);
                let rigid = e.mem.u32(body + 8);
                e.call(RIGID_BODY_APPLY_FORCE, &args![rigid, time, vector]);
            }
        }
    });
}

// Typed from 00c9b970
/// Copies this controller's members into the clone `destination` (unconfirmed name; clone
/// creation calls it): inside the `TLS + 0x2b4 = 0x10` scope, `NiTimeController`'s copy
/// (`00a6cfe0`, `destination`, `process`), `iLastIndex`, then the destination's key array is
/// sized to the key count (`00c9ac00`) and every key is appended (`00c9b1a0`).
pub fn fn_00c9b970(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    destination: Ptr<BhkBlendController>,
    process: Ptr,
) {
    let scope = enter_scope(e);
    e.call(
        TIME_CONTROLLER_COPY_MEMBERS,
        &args![this, destination, process],
    );
    let last_index = e.get(this, BhkBlendController::iLastIndex);
    e.set(destination, BhkBlendController::iLastIndex, last_index);
    let count = e.mem.u32(this.addr() + 0x48);
    typed_call!(
        FAMILY,
        0x00c9_ac00,
        blend_key_array_set_size(e, destination.at(BhkBlendController::pBlendKeyA), count)
    );
    if count != 0 {
        let mut index = 0u32;
        loop {
            let key = e.mem.u32(this.addr() + 0x3c) + index * KEY_SIZE;
            typed_call!(
                FAMILY,
                0x00c9_b1a0,
                fn_00c9b1a0(e, destination, Ptr::new(key))
            );
            index += 1;
            if index >= e.mem.u32(this.addr() + 0x48) {
                break;
            }
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c9ba40
/// `bhkBlendController::LoadBinary` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10` scope, the
/// base `NiTimeController::LoadBinary` (`00a6d5e0`), then through the stream's reader
/// (`stream + 0x24c`, function pointer at `+8`, called as `(input, buffer, size, &size, 1)`;
/// the position `+4` advances by the answer) the key count; the array is sized to it and
/// each key is read (12 bytes, `(input, buffer, 0xc, 0, 0)`, preset to the empty key),
/// byte-swapped when the byte at `stream + 0x1e5` is not 1, and appended (`00c9b1a0`).
pub fn bhk_blend_controller_load_binary(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    stream: Ptr,
) {
    let scope = enter_scope(e);
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    // The exe's frame: 0x40 bytes, the size word at +0x18, the key at +0x20 and the count in
    // the `stream` argument's own slot at +0x3c.
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x3c, stream.addr());
        let count_slot = frame + 0x3c;
        let size_slot = frame + 0x18;
        let key = frame + 0x20;
        let input = e.mem.u32(stream.addr() + 0x24c);
        e.mem.set_u32(size_slot, 4);
        let reader = e.mem.u32(input + 8);
        let read = e
            .call(reader, &args![input, count_slot, 4u32, size_slot, 1u32])
            .u32();
        let position = e.mem.u32(input + 4);
        e.mem.set_u32(input + 4, position.wrapping_add(read));
        let count = e.mem.u32(count_slot);
        typed_call!(
            FAMILY,
            0x00c9_ac00,
            blend_key_array_set_size(e, this.at(BhkBlendController::pBlendKeyA), count)
        );
        if count != 0 {
            let empty = empty_key_bits(e);
            let mut index = 0u32;
            loop {
                let input = e.mem.u32(stream.addr() + 0x24c);
                write_key(e, key, empty);
                let reader = e.mem.u32(input + 8);
                let read = e.call(reader, &args![input, key, 0xcu32, 0u32, 0u32]).u32();
                let position = e.mem.u32(input + 4);
                e.mem.set_u32(input + 4, position.wrapping_add(read));
                if e.mem.u8(stream.addr() + 0x1e5) != 1 {
                    for lane in 0..3 {
                        let word = e.mem.u32(key + 4 * lane);
                        e.mem.set_u32(key + 4 * lane, word.swap_bytes());
                    }
                }
                typed_call!(FAMILY, 0x00c9_b1a0, fn_00c9b1a0(e, this, Ptr::new(key)));
                index += 1;
                if index >= count {
                    break;
                }
            }
        }
    });
    leave_scope(e, scope);
}

/// The inline `NiTArray<char*>` append of the viewer-string code: stores `text` at the
/// array's size (growing by the grow-by, `0096ad30`, when the size has reached the capacity)
/// and keeps the used count. Field offsets: base `+4`, capacity `+8`, size `+0xa`, used
/// `+0xc`, grow-by `+0xe` (16-bit counts).
fn append_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    let current = u32::from(e.mem.u16(array + 0xa));
    let used = e.mem.u16(array + 0xc);
    let base = e.mem.u32(array + 4);
    if size >= current {
        e.mem.set_u16(array + 0xa, (size + 1) as u16);
        if text != 0 {
            e.mem.set_u16(array + 0xc, used.wrapping_add(1));
        }
    } else if text == 0 {
        if e.mem.u32(base + size * 4) != 0 {
            e.mem.set_u16(array + 0xc, used.wrapping_sub(1));
        }
    } else if e.mem.u32(base + size * 4) == 0 {
        e.mem.set_u16(array + 0xc, used.wrapping_add(1));
    }
    let base = e.mem.u32(array + 4);
    e.mem.set_u32(base + size * 4, text);
}

/// The viewer-string code stores a string through `0096ae90` after growing the array.
fn store_text(e: &mut Engine, array: u32, value_slot: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.call(STRING_ARRAY_SET_AT, &args![array, size, value_slot]);
}

// Typed from 00c9bbb0
/// `bhkBlendController::GetViewerStrings` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, the base strings (`00a6d830`), the class name (`NiGetViewerString` of the first
/// word of the RTTI at `012681f0`) and `"iKeys"` with the key count are stored in the string
/// array (`0096ae90`, after growing it by `0096ad30`), then one string per key,
/// `"Key%d: %.4f, %.4f, %.4f"` printed (`00406d00`) into a 64-byte buffer, copied into a
/// block of the memory manager and appended with the used-count bookkeeping.
pub fn bhk_blend_controller_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    // The exe's frame: 0xc4 bytes below the 64-byte boundary, the string slot at +0x28 and
    // the 64-byte print buffer at +0x3c, which sits on that boundary.
    e.with_stack(0xc4 + 0x40, |e, raw| {
        let frame = ((raw.addr() + 0x3c + 0x3f) & !0x3f) - 0x3c;
        let slot = frame + 0x28;
        let buffer = frame + 0x3c;
        let name = e.mem.u32(BLEND_CONTROLLER_RTTI);
        let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
        e.mem.set_u32(slot, text);
        store_text(e, strings.addr(), slot);
        let count = e.mem.u32(this.addr() + 0x48);
        let text = e
            .call(GET_VIEWER_STRING_INT, &args![KEYS_LABEL, count])
            .u32();
        e.mem.set_u32(slot, text);
        store_text(e, strings.addr(), slot);
        if count != 0 {
            let mut index = 0u32;
            loop {
                let key = e.mem.u32(this.addr() + 0x3c) + index * KEY_SIZE;
                let a = f64::from(load_float(e, key));
                let b = f64::from(load_float(e, key + 4));
                let c = f64::from(load_float(e, key + 8));
                e.call(SPRINTF, &args![buffer, 0x40u32, KEY_FORMAT, index, a, b, c]);
                let mut length = 0u32;
                while e.mem.u8(buffer + length) != 0 {
                    length += 1;
                }
                let size = length + 1;
                let copy = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
                e.call(STRCPY_S, &args![copy, size, buffer]);
                append_text(e, strings.addr(), copy);
                index += 1;
                if index >= e.mem.u32(this.addr() + 0x48) {
                    break;
                }
            }
        }
    });
    leave_scope(e, scope);
}

/// Walks the RTTI chain of `object` (virtual `+8`, base link at `+4`) looking for `NiNode`.
/// A missing RTTI counts as not a node.
fn is_node(e: &mut Engine, object: u32) -> bool {
    let mut rtti = e.vcall(object, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == NODE_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    false
}

// Typed from 00c9bdf0
/// Get-up entry (unconfirmed name), cdecl `(object, key_time)`: when the object is a node
/// (its RTTI chain, virtual `+8` and base links at `+4`, reaches `NiNode`) whose first child
/// is also a node whose first child's collision object (`+0x1c`) is a physics object
/// (`012043f8`) with a body (`+0x10`), calls the body's virtual `+0xe4` with 4 and both
/// refresh methods (`00561690`, `005617c0`) with `01267e30`; in every case then runs
/// `00c9b470(object, key_time)`.
// The nested tests follow the exe's branch order.
#[allow(clippy::collapsible_if)]
pub fn fn_00c9bdf0(e: &mut Engine, object: Ptr, key_time: f32) {
    if object.addr() != 0 && is_node(e, object.addr()) {
        let me = object.addr();
        if e.mem.u16(me + 0xa6) != 0 {
            let first_child = e.mem.u32(e.mem.u32(me + 0xa0));
            if first_child != 0 {
                if is_node(e, first_child) && e.mem.u16(first_child + 0xa6) != 0 {
                    let grandchild = e.mem.u32(e.mem.u32(first_child + 0xa0));
                    if grandchild != 0 {
                        let collision_object = e.mem.u32(grandchild + 0x1c);
                        if collision_object != 0 {
                            let physics = e
                                .call(IS_KIND_OF, &args![collision_object, PHYSICS_OBJECT_RTTI])
                                .u32();
                            if physics != 0 {
                                let body = e.mem.u32(physics + 0x10);
                                if body != 0 {
                                    e.vcall(body, 0xe4, &args![4u32]);
                                    e.call(PHYSICS_REFRESH_A, &args![body, IDENTITY_TRANSFORM]);
                                    e.call(PHYSICS_REFRESH_B, &args![body, IDENTITY_TRANSFORM]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    typed_call!(FAMILY, 0x00c9_b470, fn_00c9b470(e, object, key_time));
}

// Typed from 00c9bef0
/// `bhkBlendController::CreateClone` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10` scope,
/// allocates 0x5c bytes (`00aa13e0`), constructs a controller in them when the allocation
/// worked, and copies this controller's members into it (`00c9b970`, `(clone, process)`,
/// also when the clone is 0). Answers the clone.
pub fn bhk_blend_controller_create_clone(
    e: &mut Engine,
    this: Ptr<BhkBlendController>,
    process: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let block = e.call(OPERATOR_NEW, &args![0x5cu32]).u32();
    let mut clone = Ptr::<BhkBlendController>::NULL;
    if block != 0 {
        clone = typed_call!(
            FAMILY,
            0x00c9_aeb0,
            bhk_blend_controller_construct(e, Ptr::new(block))
        )
        .cast();
    }
    typed_call!(FAMILY, 0x00c9_b970, fn_00c9b970(e, this, clone, process));
    leave_scope(e, scope);
    clone.cast()
}
