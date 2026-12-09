//! `fallout/ai/run_009c6490`: the projectile's contact listener and the object it reports to:
//! the contact listener (`009c6490`), the reference of a collidable (`009c69e0`), a thunk to a
//! deleting destructor (`009c6a20`), a VATS object's constructor (`009c6a30`) and destructor
//! (`009c6b30`).
//!
//! **Native.** The thunk moves `this` and forwards; the constructor and destructor run the
//! game's other constructors and destructors by address; the contact listener calls the ray
//! and collision helpers by address and the leaf getters as the leaf family's typed calls.
//! Virtual slots are called through the slot, as the exe calls them.
//!
//! **Threads and floats.** The contact's point and normal are copied; the ray's direction is
//! built from two x87 angle steps (a rotation matrix and its product), each stored as a float
//! at the running thread's precision. Main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `009c6ba0` (`thiscall`, no stack word; engine map `VATS::ClearData`).
const CLEAR_DATA: u32 = 0x009c_6ba0;
/// `0045cec0` (`thiscall`, no stack word): the member destructor run on +0x34.
const MEMBER_DESTRUCTOR_0045CEC0: u32 = 0x0045_cec0;
/// `0046ffb0` (`thiscall`, no stack word): the base destructor.
const BASE_DESTRUCTOR_0046FFB0: u32 = 0x0046_ffb0;
/// The base constructor `0096a2d0` (`this` only, plain `RET`).
const BASE_CONSTRUCTOR_0096A2D0: u32 = 0x0096_a2d0;
/// `00633c90` and `0066b0d0` (each `this + 0x34` plus one stack word, `RET 4`).
const MEMBER_CONSTRUCTOR_00633C90: u32 = 0x0063_3c90;
const MEMBER_CONSTRUCTOR_0066B0D0: u32 = 0x0066_b0d0;
/// A global word the constructor clears (`.data`).
const CLEARED_GLOBAL_011F21B8: u32 = 0x011f_21b8;

/// `bhkUtilFunctions::GetNiAVObject` (`00c7fa90`) and `TESObjectREFR::FindReferenceFor3D`
/// (`0056f930`), Xbox PDB: `cdecl`, one word each.
const GET_NI_AV_OBJECT: u32 = 0x00c7_fa90;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// `00460140` (unnamed): `thiscall`, returns `this + 0x10`.
const MEMBER_AT_10: u32 = 0x0046_0140;
/// `00458620` (unnamed, `tes`) and `004a3970` (unnamed, `bgsdecalmanager`):
/// `cdecl` (destination, source); copy a point.
const COPY_POINT: u32 = 0x0045_8620;
const COPY_POINT_004A3970: u32 = 0x004a_3970;
/// `004b5950` / `004b5a80` (unnamed, `globalfunc`): `cdecl`, one word each; a collidable's
/// object and its havok body.
const COLLIDABLE_OBJECT: u32 = 0x004b_5950;
const OBJECT_BODY: u32 = 0x004b_5a80;
/// `0043b4f0` (`thiscall`, one word, `RET 4`) then `0043b4d0` (`thiscall`): a body's layer.
const LAYER_SOURCE: u32 = 0x0043_b4f0;
const LAYER: u32 = 0x0043_b4d0;
/// `Script::SetActionFlag` (`005ac750`, Xbox PDB): `cdecl`, three words.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `005d43c0` (unnamed): `thiscall`; the target's extra-data list.
const EXTRA_LIST: u32 = 0x005d_43c0;
/// `00476c90` (unnamed, `bgsdestructibleobjectform`): `thiscall`; a word.
const PROJECTILE_00476C90: u32 = 0x0047_6c90;
/// `0043b300` (unnamed): `cdecl` (an `NiRTTI`, an object); whether the object is of that
/// class. The `NiRTTI` at `0x01268444` (`bhkCollisionBox` by its static initializer's name).
const IS_KIND_OF: u32 = 0x0043_b300;
const RTTI_0X01268444: u32 = 0x0126_8444;
/// `FindFirstCollisionObject` (`004b5260`, Xbox PDB) and `006fa820` (its rigid body).
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const RIGID_BODY: u32 = 0x006f_a820;
/// `009c19e0` (unnamed, `projectile`): `thiscall` on a layer word; a `bool`.
const LAYER_TEST: u32 = 0x009c_19e0;
/// The ray helpers (see `run_009b36f0`).
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
const MATRIX_ROTATION: u32 = 0x004a_0c90;
const GET_LOOKING: u32 = 0x0093_1d70;
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_COLUMN: u32 = 0x0043_9f50;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const POINT_SCALED: u32 = 0x0045_bb20;
const POINT_ADD: u32 = 0x0043_9e90;
const RAY_SET_START: u32 = 0x004a_3da0;
const RAY_SET_END: u32 = 0x007f_68a0;
const RAY_SET_COLLECTOR: u32 = 0x004a_3fb0;
const COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
const RAY_CAST: u32 = 0x009c_5ba0;
const RAY_HITS: u32 = 0x008c_dd90;
const HIT_AT: u32 = 0x004a_46b0;
const HIT_COPY: u32 = 0x0069_6c30;
/// `1000.0` (`float`, `0x01013974`): the ray's length.
const RAY_LENGTH: u32 = 0x0101_3974;

// Typed from 009c6a20
/// Thunk: moves `this` back by 0x3e0 (`SUB ECX,0x3e0`) and jumps to `008d1130`. `008d1130`
/// (`RET 4`) has the shape of a deleting destructor: it tests bit 0 of the flags word and
/// returns the object pointer in `EAX`. The stack word is passed on unchanged.
pub fn thunk_009c6a20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x008d_1130, &args![this.addr().wrapping_sub(0x3e0), flags])
        .u32()
}

// Typed from 009c6a30
/// Unnamed in the engine map: runs `0096a2d0` on `this`, calls `00633c90(this + 0x34, 0)`,
/// clears the words at `+0x08`, `+0x0c`, `+0x10`, the floats `0.0` at `+0x14` and `+0x18`,
/// the words at `+0x1c` to `+0x2c` and the global word `011f21b8`, calls
/// `0066b0d0(this + 0x34, 0)`, stores the byte 1 at `+0x38` and clears the words at `+0x3c`,
/// `+0x40` and `+0x44`. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(BASE_CONSTRUCTOR_0096A2D0, &args![this]);
    e.call(
        MEMBER_CONSTRUCTOR_00633C90,
        &args![base.wrapping_add(0x34), 0u32],
    );
    e.mem.set_u32(base.wrapping_add(0x8), 0);
    e.set_global(CLEARED_GLOBAL_011F21B8, 0u32);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    e.mem.set_f32(base.wrapping_add(0x14), 0.0);
    e.mem.set_f32(base.wrapping_add(0x18), 0.0);
    for offset in [0x1c, 0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.call(
        MEMBER_CONSTRUCTOR_0066B0D0,
        &args![base.wrapping_add(0x34), 0u32],
    );
    e.mem.set_u8(base.wrapping_add(0x38), 1);
    e.mem.set_u32(base.wrapping_add(0x3c), 0);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
    e.mem.set_u32(base.wrapping_add(0x44), 0);
    this
}

// Typed from 009c6b30
/// Unnamed in the engine map (`thiscall`, no stack word): the destructor of the object
/// [`construct`] builds. Runs `009c6ba0` (engine map `VATS::ClearData`) on `this`, the
/// member destructor `0045cec0` on +0x34 and the base destructor `0046ffb0` on `this`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.call(CLEAR_DATA, &args![this]);
    e.call(
        MEMBER_DESTRUCTOR_0045CEC0,
        &args![this.addr().wrapping_add(0x34)],
    );
    e.call(BASE_DESTRUCTOR_0046FFB0, &args![this]);
}

// Typed from 009c69e0
/// Unnamed in the engine map (`cdecl`, one word): the reference of a collidable's object
/// (`bhkUtilFunctions::GetNiAVObject`, `TESObjectREFR::FindReferenceFor3D`), 0 when it has
/// none.
pub fn reference_of_collidable(e: &mut Engine, collidable: u32) -> u32 {
    let object = e.call(GET_NI_AV_OBJECT, &args![collidable]).u32();
    if object != 0 {
        e.call(FIND_REFERENCE_FOR_3D, &args![object]).u32()
    } else {
        0
    }
}

// Typed from 009c6490
/// Unnamed in the engine map (`thiscall`, `RET 8`; the first word is not read; a contact
/// listener of the projectile at `+0x240`): with a projectile, reports the contact `hit`
/// (its point `006815c0`, normal `00460140`, collidables `+0x48` and `+0x4c`) to the
/// projectile's slot `+0x32c` with the target reference ([`reference_of_collidable`]) and
/// 0x24. A target whose body has layer 0x17 or 0x18 only gets the script action flags 0x80
/// (and 0x100 for `00476c90`'s script). A `bhkCollisionBox` body or layer 0x1e reports
/// nothing unless the target's rigid body passes `009c19e0` or has no slot `+0x94` object
/// and a 1000-long ray along the projectile (`009c5ba0`) hits: then the hit's point (the
/// fraction at `+0x10` along the ray), normal and collidable (`+0x50`) are reported (the
/// last valid shape key of the hit's eight at `+0x20` is found and not used).
pub fn contact_listener(e: &mut Engine, this: Ptr, _unused_1: u32, hit: u32) {
    let projectile = e.mem.u32(this.addr().wrapping_add(0x240));
    if projectile == 0 {
        return;
    }
    let collidable_word = e.mem.u32(hit.wrapping_add(0x48));
    let target = reference_of_collidable(e, collidable_word);
    e.with_stack(0x580, |e, frame| {
        let base = frame.addr().wrapping_add(0x580);
        let at = |offset: u32| base.wrapping_sub(offset);
        let point = at(0x2c);
        let normal = at(0x38);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
        e.call(COPY_POINT, &args![point, source]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let source = e.call(MEMBER_AT_10, &args![hit]).u32();
        e.call(COPY_POINT_004A3970, &args![normal, source]);
        let mut first = e.mem.u32(hit.wrapping_add(0x48));
        let second = e.mem.u32(hit.wrapping_add(0x4c));
        let object = e.call(COLLIDABLE_OBJECT, &args![first]).u32();
        let body = if object != 0 {
            e.call(OBJECT_BODY, &args![object]).u32()
        } else {
            0
        };
        if target != 0 && body != 0 {
            let source = e.call(LAYER_SOURCE, &args![body, at(0x50)]).u32();
            let mut flagged = e.call(LAYER, &args![source]).u32() == 0x17;
            if !flagged {
                let source = e.call(LAYER_SOURCE, &args![body, at(0x54)]).u32();
                flagged = e.call(LAYER, &args![source]).u32() == 0x18;
            }
            if flagged {
                let list = e.call(EXTRA_LIST, &args![target]).u32();
                e.call(SET_ACTION_FLAG, &args![projectile, list, 0x80u32]);
                if e.call(PROJECTILE_00476C90, &args![projectile]).u32() != 0 {
                    let list = e.call(EXTRA_LIST, &args![target]).u32();
                    let script = e.call(PROJECTILE_00476C90, &args![projectile]).u32();
                    e.call(SET_ACTION_FLAG, &args![script, list, 0x100u32]);
                }
                return;
            }
        }
        let mut skip = false;
        if body != 0 {
            let mut special = e.call(IS_KIND_OF, &args![RTTI_0X01268444, body]).u8() != 0;
            if !special {
                let source = e.call(LAYER_SOURCE, &args![body, at(0x5c)]).u32();
                special = e.call(LAYER, &args![source]).u32() == 0x1e;
            }
            if special {
                skip = true;
                let target_node = if target != 0 {
                    e.vcall(target, 0x1d0, &[]).u32()
                } else {
                    0
                };
                let collision = e
                    .call(FIND_FIRST_COLLISION_OBJECT, &args![target_node])
                    .u32();
                let rigid = if collision != 0 {
                    e.call(RIGID_BODY, &args![collision]).u32()
                } else {
                    0
                };
                let mut cast = false;
                if rigid != 0 {
                    let source = e.call(LAYER_SOURCE, &args![rigid, at(0x74)]).u32();
                    cast = e.call(LAYER_TEST, &args![source]).u8() != 0
                        || e.vcall(rigid, 0x94, &[]).u32() == 0;
                }
                if cast {
                    let ray = at(0x130);
                    let start = at(0x13c);
                    let end = at(0x148);
                    let direction = at(0x154);
                    let matrix = at(0x178);
                    let looking = at(0x19c);
                    e.call(RAY_CONSTRUCT, &args![ray]);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
                    let position = e.vcall(projectile, 0x1f4, &[]).u32();
                    let words = e.mem.bytes(position, 0xc);
                    e.mem.write(start, &words);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
                    let facing = e.vcall(projectile, 0x2bc, &args![0u32]).f64();
                    e.call(MATRIX_ROTATION, &args![matrix, x87_store32(facing)]);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, looking));
                    let look = e.call(GET_LOOKING, &args![projectile]).f64();
                    e.call(MAKE_X_ROTATION, &args![looking, x87_store32(look)]);
                    let product = e
                        .call(MATRIX_MULTIPLY, &args![matrix, at(0x1c0), looking])
                        .u32();
                    let words = e.mem.bytes(product, 0x24);
                    e.mem.write(matrix, &words);
                    e.call(MATRIX_COLUMN, &args![matrix, 1u32, direction]);
                    e.call(POINT_NORMALIZE, &args![direction]);
                    let length = x87_quiet_bits(e.mem.u32(RAY_LENGTH));
                    let scaled = e
                        .call(POINT_SCALED, &args![direction, at(0x1cc), length])
                        .u32();
                    let words = e.mem.bytes(scaled, 0xc);
                    e.mem.write(end, &words);
                    e.call(RAY_SET_START, &args![ray, start]);
                    e.call(RAY_SET_END, &args![ray, end]);
                    let collector = at(0x4f0);
                    e.call(COLLECTOR_CONSTRUCT, &args![collector]);
                    e.call(RAY_SET_COLLECTOR, &args![ray, collector]);
                    let hit_something =
                        e.call(RAY_CAST, &args![ray, target_node, 0u32, 1u32]).u8() != 0;
                    if hit_something {
                        let holder = e.call(RAY_HITS, &args![ray]).u32();
                        let hits = e.call(MEMBER_AT_10, &args![holder]).u32();
                        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32
                            > 0
                        {
                            skip = false;
                            let holder = e.call(RAY_HITS, &args![ray]).u32();
                            let hits = e.call(MEMBER_AT_10, &args![holder]).u32();
                            let first_hit = e.call(HIT_AT, &args![hits, 0u32]).u32();
                            let copy = at(0x560);
                            e.call(HIT_COPY, &args![copy, first_hit]);
                            let fraction = x87_quiet_bits(e.mem.u32(copy + 0x10));
                            let along =
                                e.call(POINT_SCALED, &args![end, at(0x56c), fraction]).u32();
                            let sum = e.call(POINT_ADD, &args![start, at(0x578), along]).u32();
                            let words = e.mem.bytes(sum, 0xc);
                            e.mem.write(point, &words);
                            e.call(COPY_POINT_004A3970, &args![normal, copy]);
                            first = e.mem.u32(copy.wrapping_add(0x50));
                            let mut _shape_key = 0xffff_ffffu32;
                            let mut index = 0i32;
                            while index < 8 {
                                let key = e.mem.u32(copy.wrapping_add(0x20 + 4 * index as u32));
                                if key == 0xffff_ffff {
                                    break;
                                }
                                _shape_key = key;
                                index += 1;
                            }
                        }
                    }
                    e.call(COLLECTOR_DESTRUCT, &args![collector]);
                }
            }
        }
        if !skip {
            e.vcall(
                projectile,
                0x32c,
                &args![target, point, normal, first, second, 0x24u32],
            );
        }
    });
}
