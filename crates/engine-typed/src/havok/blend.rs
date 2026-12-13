//! The blend collision object: `bhkBlendCollisionObject`'s RTTI, member copy, equality,
//! constructor, deleting destructor, clone and constructor-by-heap, the world-data updates it
//! forces, its binary load and save, link object, motion-type synchronisation, motion
//! notification, counter step, named-object blend lookup, first collision object search,
//! recursive value store, bip blend value, motion type change, register streamables and
//! viewer strings.
//!
//! **Threads.** The collision object is updated on the main thread and simulated on the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** The blend values are moved through
//! `FLD`/`FSTP` pairs ([`x87_quiet_bits`]) and multiplied with the exe's SSE single-precision
//! `MULPS`, in the exe's operand order.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread words: the allocation-scope word (`TLS + 0x2b4`, set to 0x10 around allocating
/// work) and the word at `TLS + 0x2c0`, which the update functions compare with 2 and 3.
const SCOPE_WORD: u32 = 0x2b4;
const TLS_UPDATE_STATE: u32 = 0x2c0;
/// The game heap's allocator (`00aa13e0`, cdecl `(size)`) and the sized delete (`00aa1460`,
/// `(pointer, size)`).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// `bhkNiCollisionObject` constructor (`00c6b910`) and destructor body (`00c6c290`).
const BASE_CONSTRUCT: u32 = 0x00c6_b910;
const BASE_DESTRUCTOR: u32 = 0x00c6_c290;
/// `bhkCollisionObject` functions (Xbox PDB where named): the copy (`00c657f0`, `(this,
/// destination, process)`), `IsEqual` (`00c87fb0`), `LoadBinary`, `LinkObject`, `SaveBinary`
/// (`(this, stream or link source)`) and `NitohkTransform` (`(this)`).
const COLLISION_COPY: u32 = 0x00c6_57f0;
const COLLISION_IS_EQUAL: u32 = 0x00c8_7fb0;
const COLLISION_LOAD_BINARY: u32 = 0x00c6_5800;
const COLLISION_LINK_OBJECT: u32 = 0x00c6_5810;
const COLLISION_SAVE_BINARY: u32 = 0x00c6_5820;
const NI_TO_HK_TRANSFORM: u32 = 0x00c6_5b00;
/// `bhkNiCollisionObject::RegisterStreamables` through its thunk (`00c87fa0`).
const REGISTER_STREAMABLES_THUNK: u32 = 0x00c8_7fa0;
/// Unnamed (`00a68bf0`, `this` only): refreshes a node's world data.
const REFRESH_WORLD_DATA: u32 = 0x00a6_8bf0;
/// RTTI cast (`00653290`, `this` = the object, `(rtti)`): the object or 0.
const RTTI_CAST: u32 = 0x0065_3290;
/// The RTTI structure of this class (next to its object counter) and of the other types the
/// functions cast to.
const RTTI_CLASS: u32 = 0x0126_7e64;
const RTTI_CHILD_OWNER: u32 = 0x011f_4428;
const RTTI_UPDATE_TARGET: u32 = 0x0120_43f8;
const RTTI_MOTION_OBJECT: u32 = 0x0126_81c0;
const RTTI_CONTROLLER: u32 = 0x0126_81f0;
/// `bhkRigidBody::GetPosition` and `GetRotation` (Xbox PDB, `00560bc0` and `00560c20`,
/// `this` = the Havok object, `(out)`), the predicate `008cffa0` (`this` = the Havok object,
/// answers a byte), `NiQuaternion::ToRotation` (Xbox PDB, `004f0180`, `this` = the
/// quaternion, `(matrix out)`), `NiQuaternion::FromRotation` (Xbox PDB, `00a6df40`, `this` =
/// the quaternion out, `(matrix)`) and the vector subtraction `004578c0` (`this -= argument`
/// for three floats).
const RIGID_BODY_GET_POSITION: u32 = 0x0056_0bc0;
const RIGID_BODY_GET_ROTATION: u32 = 0x0056_0c20;
const BODY_PREDICATE: u32 = 0x008c_ffa0;
const QUATERNION_TO_ROTATION: u32 = 0x004f_0180;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
const POINT_SUBTRACT: u32 = 0x0045_78c0;
/// `BSUtilities::GetObjectByName` (Xbox PDB; cdecl `(root, &name, 0)`), the string interner
/// (`00a5b690`, cdecl `(text)`), the word `0109b220` its empty string is compared with and
/// `InterlockedDecrement` (import slot `00fdf1c4`).
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
const INTERN_STRING: u32 = 0x00a5_b690;
const EMPTY_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Rigid-body predicate on a motion mode (`00c8cce0`, cdecl `(&mode)`), the one-byte
/// function `00a29680` (`this` only), `hkpEntity::activate` (Xbox PDB, `00c9c1d0`) and
/// `NiObjectNET::GetController` (Xbox PDB, `00a5c570`, `(this, rtti)`).
const MODE_PREDICATE: u32 = 0x00c8_cce0;
const EMPTY_MARKER: u32 = 0x00a2_9680;
const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const GET_CONTROLLER: u32 = 0x00a5_c570;
/// The table of float pairs indexed by bits 8 to 12 of the Havok object's word at `+0x2c`.
const FLOAT_PAIR_TABLE: u32 = 0x011b_06d8;
/// Class vtable and object counter.
const VTABLE_CLASS: u32 = 0x010c_53dc;
const COUNT_CLASS: u32 = 0x0126_7e60;

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

/// The word at `+0x2c` of the Havok object at `object + 8` (`[[object + 8] + 0x2c]`), 0 when
/// there is no such object.
fn havok_word(e: &Engine, object: u32) -> u32 {
    let body = e.mem.u32(object + 8);
    if body == 0 {
        return 0;
    }
    let member = body.wrapping_add(0x10);
    if member == 0 {
        0
    } else {
        e.mem.u32(member + 0x1c)
    }
}

/// An `FLD dword` / `FSTP dword` copy of a float.
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The state the constructor leaves: base constructor, vtable and counter, the two floats
/// 0.0 and 1.0 at `+0x18` and `+0x1C`, bit 8 of the word at `+0xC` cleared, `+0x20` = 8 and
/// the rest zero.
fn construct_blend(e: &mut Engine, object: u32) {
    e.call(BASE_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE_CLASS);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_add(1));
    e.mem.set_f32(object + 0x18, 0.0);
    e.mem.set_f32(object + 0x1c, 1.0);
    let flags = e.mem.u16(object + 0xc);
    e.mem.set_u16(object + 0xc, flags & 0xfeff);
    e.mem.set_u32(object + 0x20, 8);
    e.mem.set_u32(object + 0x24, 0);
    e.mem.set_u32(object + 0x28, 0);
    e.mem.set_u8(object + 0x14, 0);
}

/// One stream transfer: calls the function at `+function` of the file at `[stream + file_slot]`
/// (`(file, buffer, size, &size, 1)`) and adds the count it answers to the file position at
/// `+4`.
fn transfer(e: &mut Engine, stream: u32, file_slot: u32, function: u32, buffer: u32, size: u32) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}

/// The notification the motion functions end with: when the Havok object (`this + 0x10`)
/// exists and its word's low seven bits are 8 or 0x1D, runs its virtual slot 0x9C on `+0x24`
/// when that is not 0.
fn notify_object(e: &mut Engine, this: u32) {
    let object = e.mem.u32(this + 0x10);
    if object == 0 {
        return;
    }
    let kind = havok_word(e, object) & 0x7f;
    if kind == 8 || kind == 0x1d {
        let argument = e.mem.u32(this + 0x24);
        if argument != 0 {
            e.vcall(object, 0x9c, &args![argument]);
        }
    }
}

/// `[object + 0x1C]` cast to this class's RTTI (`00653290`), 0 when the field is 0.
fn cast_field(e: &mut Engine, object: u32) -> u32 {
    let field = e.mem.u32(object + 0x1c);
    if field == 0 {
        0
    } else {
        e.call(RTTI_CAST, &args![field, RTTI_CLASS]).u32()
    }
}

/// `NiGetViewerString` and its overloads for a float, a bool and a string, `sprintf`-style
/// formatting (`00406d00`, cdecl `(buffer, size, format, value)`), the base
/// `bhkCollisionObject::AddViewerStrings` (`00c66060`, `(this, strings)`) and the array
/// helpers of the viewer-string array.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const COLLISION_ADD_VIEWER_STRINGS: u32 = 0x00c6_6060;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The prefix texts of the five lines (`010c54e0`, `010c54d4`, `010c54c8`, `010c54b8`,
/// `010c54a0`) and the format of the sixth (`010c54b0`).
const PREFIX_FIRST_FLOAT: u32 = 0x010c_54e0;
const PREFIX_SECOND_FLOAT: u32 = 0x010c_54d4;
const PREFIX_FIRST_BOOL: u32 = 0x010c_54c8;
const PREFIX_SECOND_BOOL: u32 = 0x010c_54b8;
const PREFIX_TEXT: u32 = 0x010c_54a0;
const FORMAT_WORD: u32 = 0x010c_54b0;

/// Appends `text` to the viewer-string array: grown by the step at `+0xE` plus the size when
/// the 16-bit size at `+0xA` has reached the capacity at `+0x8`, then stored at the old size.
fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00c81570
/// `bhkBlendCollisionObject::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_7e64.
pub fn bhk_blend_collision_object_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_7e64
}

// Typed from 00c81580
/// Unnamed (the copy step of the class, `(this, destination, process)`): runs the
/// `bhkCollisionObject` copy (`00c657f0`), then copies the floats at `+0x1C` and `+0x18`
/// (`FLD`/`FSTP` copies) and the word at `+0x24` into `destination`.
pub fn fn_00c81580(e: &mut Engine, this: Ptr, destination: Ptr, process: u32) {
    e.call(COLLISION_COPY, &args![this, destination, process]);
    copy_float(e, this.addr() + 0x1c, destination.addr() + 0x1c);
    copy_float(e, this.addr() + 0x18, destination.addr() + 0x18);
    let word = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u32(destination.addr() + 0x24, word);
}

// Typed from 00c815b0
/// `bhkBlendCollisionObject::IsEqual` (Xbox PDB): false when the base test (`00c87fb0`) says
/// so, else whether the floats at `+0x1C` and at `+0x18` of both objects are equal (a NaN is
/// never equal).
pub fn bhk_blend_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(COLLISION_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let same_1c = e.mem.f32(other.addr() + 0x1c) == e.mem.f32(this.addr() + 0x1c);
    let same_18 = e.mem.f32(other.addr() + 0x18) == e.mem.f32(this.addr() + 0x18);
    same_1c && same_18
}

// Typed from 00c81600
/// Unnamed (the constructor, `this` only): the `bhkNiCollisionObject` constructor
/// (`00c6b910`), then the class vtable and counter, `+0x18` = 0.0, `+0x1C` = 1.0, bit 8 of
/// the 16-bit word at `+0xC` cleared, `+0x20` = 8, `+0x24` and `+0x28` = 0 and the byte at
/// `+0x14` = 0. Answers `this`.
pub fn fn_00c81600(e: &mut Engine, this: Ptr) -> Ptr {
    construct_blend(e, this.addr());
    this
}

// Typed from 00c81640
/// `bhkBlendCollisionObject::_scalar_deleting_destructor_` (Xbox PDB): stores the class
/// vtable, decrements the class counter, runs the `bhkNiCollisionObject` destructor body
/// (`00c6c290`) and, when bit 0 of `flags` is set, the sized delete (`00aa1460`,
/// `(this, 0x2c)`). Answers `this`.
pub fn bhk_blend_collision_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    e.call(BASE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x2cu32]);
    }
    this
}

// Typed from 00c81670
/// `bhkBlendCollisionObject::CreateClone` (Xbox PDB): builds a new object (a 0x2c-byte block
/// from the game heap, constructed as `00c81600` does; 0 when the heap answers 0) and runs the
/// copy step (`00c81580`'s work) on `(this, clone, process)`. Answers the clone.
pub fn bhk_blend_collision_object_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let clone = e.call(HEAP_ALLOCATE, &args![0x2cu32]).u32();
    if clone != 0 {
        construct_blend(e, clone);
    }
    typed_call!(
        FAMILY,
        0x00c8_1580,
        fn_00c81580(e, this, Ptr::new(clone), process)
    );
    clone
}

// Typed from 00c81730
/// Unnamed (cdecl, no arguments): `new bhkBlendCollisionObject`, 0 when the heap returns 0.
pub fn fn_00c81730(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x2cu32]).u32();
    if object == 0 {
        return 0;
    }
    construct_blend(e, object);
    object
}

// Typed from 00c81890
/// `bhkBlendCollisionObject::ForceUpdateWorldData` (Xbox PDB, `this` only): does nothing when
/// the word at `TLS + 0x2C0` is 3. With bit 6 of the byte at `+0xC` set it converts the
/// transform (`00c65b00`) and clears that bit in the 16-bit word, or refreshes the world data
/// of the object at `+8` (`00a68bf0`, when there is one) if the TLS word is 2. Without it,
/// bit 0 of the byte runs virtual slot 0xA4, else the world data is refreshed.
pub fn bhk_blend_collision_object_force_update_world_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let slot = e.tls() + TLS_UPDATE_STATE;
    let state = e.mem.u32(slot);
    if state == 3 {
        return;
    }
    let flags = e.mem.u8(me + 0xc);
    if (flags >> 6) & 1 != 0 {
        if state != 2 {
            e.call(NI_TO_HK_TRANSFORM, &args![this]);
            let word = e.mem.u16(me + 0xc);
            e.mem.set_u16(me + 0xc, word & 0xffbf);
            return;
        }
    } else if flags & 1 != 0 {
        e.vcall(me, 0xa4, &args![]);
        return;
    }
    let target = e.mem.u32(me + 8);
    if target != 0 {
        e.call(REFRESH_WORLD_DATA, &args![target]);
    }
}

// Typed from 00c818f0
/// `bhkBlendCollisionObject::LoadBinary` (Xbox PDB): `bhkCollisionObject::LoadBinary`
/// (`00c65800`) on `(this, stream)`, then reads the floats at `+0x18` and `+0x1C` (4 bytes
/// each) through the read function of the stream's file (`[stream + 0x24C]`, function at
/// `+8`, `(file, destination, 4, &4, 1)`, the count added to the file position at `+4`);
/// when the dword at `stream + 4` is below 8 it reads two more words into a scratch area.
pub fn bhk_blend_collision_object_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLISION_LOAD_BINARY, &args![this, stream]);
    transfer(e, stream.addr(), 0x24c, 8, this.addr() + 0x18, 4);
    transfer(e, stream.addr(), 0x24c, 8, this.addr() + 0x1c, 4);
    if e.mem.u32(stream.addr() + 4) < 8 {
        e.with_stack(8, |e, scratch| {
            transfer(e, stream.addr(), 0x24c, 8, scratch.addr(), 4);
            transfer(e, stream.addr(), 0x24c, 8, scratch.addr() + 4, 4);
        });
    }
}

// Typed from 00c819a0
/// `bhkBlendCollisionObject::LinkObject` (Xbox PDB): `bhkCollisionObject::LinkObject`
/// (`00c65810`) on `(this, link source)`, sets bits 3 and 5 of the 16-bit word at `+0xC`, and
/// takes the pair of floats at index `(word >> 8) & 0x1F` of the table at `011b06d8`
/// (8 bytes per index, `FLD`/`FSTP` copies; the word is the Havok object word at `+0x2c` of
/// the object at `+8` of `[this + 0x10]`, 0 when there is none) into `+0x18` and `+0x1C`.
/// The exe does not test `[this + 0x10]`.
pub fn bhk_blend_collision_object_link_object(e: &mut Engine, this: Ptr, source: u32) {
    let me = this.addr();
    e.call(COLLISION_LINK_OBJECT, &args![this, source]);
    let flags = e.mem.u16(me + 0xc);
    e.mem.set_u16(me + 0xc, flags | 0x28);
    let object = e.mem.u32(me + 0x10);
    let index = (havok_word(e, object) >> 8) & 0x1f;
    copy_float(e, FLOAT_PAIR_TABLE + index * 8, me + 0x18);
    copy_float(e, FLOAT_PAIR_TABLE + index * 8 + 4, me + 0x1c);
}

// Typed from 00c819f0
/// `bhkBlendCollisionObject::SaveBinary` (Xbox PDB): `bhkCollisionObject::SaveBinary`
/// (`00c65820`) on `(this, stream)`, then writes the floats at `+0x18` and `+0x1C` (4 bytes
/// each) through the write function of the stream's file (`[stream + 0x250]`, function at
/// `+0xC`, `(file, source, 4, &4, 1)`, the count added to the file position at `+4`).
pub fn bhk_blend_collision_object_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLISION_SAVE_BINARY, &args![this, stream]);
    transfer(e, stream.addr(), 0x250, 0xc, this.addr() + 0x18, 4);
    transfer(e, stream.addr(), 0x250, 0xc, this.addr() + 0x1c, 4);
}

// Typed from 00c81a50
/// `bhkBlendCollisionObject::SynchronizeMotionType` (Xbox PDB, `this` only): with a Havok
/// object at `+0x10` and the mode at `+0x20`, runs the object's virtual slot 0xE4 with the
/// mode when the mode is 4 and the byte at `+0xE8` of the object's `+8` is missing or not
/// 4, or when the mode is 1 and that byte is missing, 4 or 5.
pub fn bhk_blend_collision_object_synchronize_motion_type(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr() + 0x10);
    if object == 0 {
        return;
    }
    let mode = e.mem.u32(this.addr() + 0x20);
    let body = e.mem.u32(object + 8);
    let byte = if body == 0 {
        None
    } else {
        Some(e.mem.u8(body + 0xe8))
    };
    let call = match mode {
        4 => byte != Some(4),
        1 => matches!(byte, None | Some(4) | Some(5)),
        _ => false,
    };
    if call {
        e.vcall(object, 0xe4, &args![mode]);
    }
}

// Typed from 00c81aa0
/// Unnamed (`this` only): the motion notification: with a Havok object at `+0x10` whose word
/// has the low seven bits 8 or 0x1D, runs the object's virtual slot 0x9C with the word at
/// `+0x24` when that is not 0.
pub fn fn_00c81aa0(e: &mut Engine, this: Ptr) {
    notify_object(e, this.addr());
}

// Typed from 00c81ae0
/// Unnamed (`this` only): increments the counter at `+0x28`; when it was 0, forces the world
/// data update ([`bhk_blend_collision_object_force_update_world_data`]) and gives the motion
/// notification ([`fn_00c81aa0`]).
pub fn fn_00c81ae0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let counter = e.mem.u32(me + 0x28);
    e.mem.set_u32(me + 0x28, counter.wrapping_add(1));
    if counter == 0 {
        typed_call!(
            FAMILY,
            0x00c8_1890,
            bhk_blend_collision_object_force_update_world_data(e, this)
        );
        notify_object(e, me);
    }
}

// Typed from 00c81b40
/// No name in the engine map (the class is unconfirmed): `this` in `ECX`, no stack words. Counts
/// the word at `+0x28` down; while it is still positive that is all. Otherwise it is reset to 0
/// and, when the object at `+0x10` exists and its kind is 8 or 0x1d, the virtual function at
/// +0x9c of that object is called with the word at `+0x24` (when it is not null).
pub fn fn_00c81b40(e: &mut Engine, this: u32) {
    let count = (e.mem.u32(this + 0x28) as i32).wrapping_sub(1);
    e.mem.set_u32(this + 0x28, count as u32);
    if count > 0 {
        return;
    }
    let owner = e.mem.u32(this + 0x10);
    e.mem.set_u32(this + 0x28, 0);
    if owner == 0 {
        return;
    }
    let inner = e.mem.u32(owner + 8);
    let kind = if inner != 0 {
        // `ADD EDX, 0x10` followed by `JZ`: a sum that wraps to zero counts as no object.
        let block = inner.wrapping_add(0x10);
        if block != 0 {
            e.mem.u32(block.wrapping_add(0x1c))
        } else {
            0
        }
    } else {
        0
    } & 0x7f;
    if kind == 8 || kind == 0x1d {
        let target = e.mem.u32(this + 0x24);
        if target != 0 {
            e.vcall(owner, 0x9c, &args![target]);
        }
    }
}

// Typed from 00c81b90
/// Unnamed (cdecl `(root, name)`, answers a float): 1.0 when `root` is 0. Otherwise looks the
/// named object up under `root` (the name is interned, `00a5b690`, and passed by address to
/// `BSUtilities::GetObjectByName`, `00c4b470`; the interned string is released with
/// `InterlockedDecrement` of the word 8 bytes before it unless it is the word at
/// `0109b220`); `root` itself is used when there is no name or no such object. When the
/// found object's `+0x1C` casts (`00653290`) to the RTTI at `01267e64`, the answer is the
/// float at `+0x18` of the cast result (an `FLD`/`FSTP` copy), else 1.0.
pub fn fn_00c81b90(e: &mut Engine, root: Ptr, name: u32) -> f32 {
    let mut value = 1.0f32;
    if root.addr() == 0 {
        return value;
    }
    let mut found = root.addr();
    if name != 0 {
        let handle = e.call(INTERN_STRING, &args![name]).u32();
        let (object, released) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            let object = e.call(GET_OBJECT_BY_NAME, &args![root, slot, 0u32]).u32();
            (object, e.mem.u32(slot.addr()))
        });
        if released != e.global::<u32>(EMPTY_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![released.wrapping_sub(8)]);
        }
        if object != 0 {
            found = object;
        }
    }
    let field = e.mem.u32(found + 0x1c);
    if field != 0 {
        let cast = e.call(RTTI_CAST, &args![field, RTTI_CLASS]).u32();
        if cast != 0 {
            value = x87_quiet(e.mem.f32(cast + 0x18));
        }
    }
    value
}

// Typed from 00c81c50
/// `bhkBlendCollisionObject::GetFirstCollisionObject` (Xbox PDB, cdecl `(node)`): searches a
/// node for the first object (its `+0x1C` cast to this class's RTTI, `00653290`) of this
/// class: the node's own, the first child's (the child array is at `+0xA0`, its 16-bit count
/// at `+0xA6`, each child cast to the RTTI at `011f4428`), then, in the node or that child,
/// the child at index 1 (index 0 when the 16-bit word at `+0xA8` is 1) and the children
/// returned by that one's virtual slot 0xC. 0 when nothing is found.
pub fn bhk_blend_collision_object_get_first_collision_object(e: &mut Engine, node: Ptr) -> u32 {
    let node = node.addr();
    if node == 0 {
        return 0;
    }
    let own = cast_field(e, node);
    if own != 0 {
        return own;
    }
    let mut result = 0;
    let mut child = 0;
    if e.mem.u16(node + 0xa6) != 0 {
        let first = e.mem.u32(e.mem.u32(node + 0xa0));
        if first != 0 {
            child = e.call(RTTI_CAST, &args![first, RTTI_CHILD_OWNER]).u32();
            if child != 0 {
                result = cast_field(e, child);
            }
        }
    }
    if result == 0 {
        child = 0;
        if e.mem.u16(node + 0xa6) != 0 {
            let first = e.mem.u32(e.mem.u32(node + 0xa0));
            if first != 0 {
                child = e.call(RTTI_CAST, &args![first, RTTI_CHILD_OWNER]).u32();
                if child != 0 {
                    result = cast_field(e, child);
                }
            }
        }
    }
    let cursor = if child == 0 { node } else { child };
    if result != 0 {
        return result;
    }
    let count = u32::from(e.mem.u16(cursor + 0xa6));
    let index = u32::from(e.mem.u16(cursor + 0xa8) != 1);
    if count <= index {
        return 0;
    }
    let candidate = e.mem.u32(e.mem.u32(cursor + 0xa0) + index * 4);
    if candidate == 0 {
        return 0;
    }
    let found = cast_field(e, candidate);
    if found != 0 {
        return found;
    }
    let list = e.vcall(candidate, 0xc, &args![]).u32();
    if list == 0 || e.mem.u16(list + 0xa6) == 0 {
        return 0;
    }
    let mut position = 0u32;
    loop {
        let element = e.mem.u32(e.mem.u32(list + 0xa0) + position * 4);
        let found = cast_field(e, element);
        if found != 0 {
            return found;
        }
        position += 1;
        if position >= u32::from(e.mem.u16(list + 0xa6)) {
            return 0;
        }
    }
}

// Typed from 00c81db0
/// Unnamed (cdecl `(node, value)`): for `node` and, recursively, all the children its
/// virtual slot 0xC answers (array at `+0xA0`, 16-bit count at `+0xA6`): when the node's
/// `+0x1C` casts (`00653290`) to the RTTI at `012043f8`, runs that object's virtual slot
/// 0x3C and stores `value` at `+0x24` of its answer when it is not 0. Does nothing for a
/// null node.
pub fn fn_00c81db0(e: &mut Engine, node: Ptr, value: u32) {
    let node = node.addr();
    if node == 0 {
        return;
    }
    let field = e.mem.u32(node + 0x1c);
    if field != 0 {
        let cast = e.call(RTTI_CAST, &args![field, RTTI_UPDATE_TARGET]).u32();
        if cast != 0 {
            let target = e.vcall(cast, 0x3c, &args![]).u32();
            if target != 0 {
                e.mem.set_u32(target + 0x24, value);
            }
        }
    }
    let list = e.vcall(node, 0xc, &args![]).u32();
    if list == 0 || e.mem.u16(list + 0xa6) == 0 {
        return;
    }
    let mut position = 0u32;
    loop {
        let child = e.mem.u32(e.mem.u32(list + 0xa0) + position * 4);
        typed_call!(FAMILY, 0x00c8_1db0, fn_00c81db0(e, Ptr::new(child), value));
        position += 1;
        if position >= u32::from(e.mem.u16(list + 0xa6)) {
            return;
        }
    }
}

// Typed from 00c82580
/// `bhkBlendCollisionObject::GetBipBlendValue` (Xbox PDB, cdecl `(node)`, answers a float):
/// the float at `+0x18` of the first collision object under `node`
/// (`00c81c50`; an `FLD`/`FSTP` copy), 1.0 when there is none.
pub fn bhk_blend_collision_object_get_bip_blend_value(e: &mut Engine, node: Ptr) -> f32 {
    let found = typed_call!(
        FAMILY,
        0x00c8_1c50,
        bhk_blend_collision_object_get_first_collision_object(e, node)
    );
    if found == 0 {
        1.0
    } else {
        x87_quiet(e.mem.f32(found + 0x18))
    }
}

// Typed from 00c821b0
/// `bhkBlendCollisionObject::SetBipTransform` (Xbox PDB), cdecl `(node, position, update)`
/// (`update` is a byte). Goes down the node's first children (virtual slot 0xC; each needs a
/// non-zero 16-bit count at `+0xA6` and a first entry of the array at `+0xA0`) to three nodes
/// `a`, `b` and `c`, takes `b`'s first collision object (`00c81c50`) and does nothing more
/// unless `c`'s word at `+0x1C` is non-zero or the float at `+0x18` of that object is 0.0.
/// The rotation (nine words) and position (three words) come from the object's Havok body
/// (`+0x10`) when the predicate `008cffa0` accepts it (`GetPosition`, `GetRotation`,
/// `ToRotation`); else, when the float is 0.0, from `a`'s own matrix at `+0x34` and position
/// at `+0x58` (`FromRotation`, `ToRotation`); else the thirteen words at `c + 0x68`. The
/// third position word is `a`'s own (`+0x60`) unless the float is 0.0 and `update` is 0.
/// Unless the position came from `a`, it is stored at `position` less `a`'s old position
/// (`004578c0`). `a`'s position (`+0x58`) is set and, when the float is 0.0, so is its
/// matrix. With `update`, `a`'s world data is refreshed (`00a68bf0`) and its virtual slot
/// 0xB8 runs with a nine-byte zero record.
pub fn bhk_blend_collision_object_set_bip_transform(
    e: &mut Engine,
    node: Ptr,
    position: Ptr,
    update: u32,
) {
    let update = update & 0xff != 0;
    if node.addr() == 0 {
        return;
    }
    let a = e.vcall(node.addr(), 0xc, &args![]).u32();
    if a == 0 || e.mem.u16(a + 0xa6) == 0 {
        return;
    }
    let list = e.mem.u32(a + 0xa0);
    let child = e.mem.u32(list);
    if child == 0 {
        return;
    }
    let b = e.vcall(child, 0xc, &args![]).u32();
    if b == 0 || e.mem.u16(b + 0xa6) == 0 {
        return;
    }
    let list = e.mem.u32(b + 0xa0);
    let child = e.mem.u32(list);
    if child == 0 {
        return;
    }
    let c = e.vcall(child, 0xc, &args![]).u32();
    if c == 0 {
        return;
    }
    let object = e.call(0x00c8_1c50, &args![b]).u32();
    if object == 0 {
        return;
    }
    let zero_blend = 0.0f32 == e.mem.f32(object + 0x18);
    if e.mem.u32(c + 0x1c) == 0 && !zero_blend {
        return;
    }
    let body = e.mem.u32(object + 0x10);
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let quaternion = f;
        let matrix = f + 0x10;
        let new_position = f + 0x34;
        let copy = f + 0x44;
        let mut rebuilt = false;
        if body != 0 && e.call(BODY_PREDICATE, &args![body]).bool() {
            e.call(RIGID_BODY_GET_POSITION, &args![body, new_position]);
            e.call(RIGID_BODY_GET_ROTATION, &args![body, quaternion]);
            e.call(QUATERNION_TO_ROTATION, &args![quaternion, matrix]);
        } else if zero_blend {
            for lane in 0..3u32 {
                let value = e.mem.u32(a + 0x58 + 4 * lane);
                e.mem.set_u32(new_position + 4 * lane, value);
            }
            rebuilt = true;
            e.call(QUATERNION_FROM_ROTATION, &args![quaternion, a + 0x34]);
            e.call(QUATERNION_TO_ROTATION, &args![quaternion, matrix]);
        } else {
            for lane in 0..13u32 {
                let value = e.mem.u32(c + 0x68 + 4 * lane);
                e.mem.set_u32(matrix + 4 * lane, value);
            }
        }
        for lane in 0..13u32 {
            let value = e.mem.u32(a + 0x34 + 4 * lane);
            e.mem.set_u32(copy + 4 * lane, value);
        }
        if update || !zero_blend {
            let value = x87_quiet_bits(e.mem.u32(copy + 0x2c));
            e.mem.set_u32(new_position + 8, value);
        }
        let x = e.mem.u32(new_position);
        let y = e.mem.u32(new_position + 4);
        let z = e.mem.u32(new_position + 8);
        if !rebuilt {
            e.mem.set_u32(position.addr(), x);
            e.mem.set_u32(position.addr() + 4, y);
            e.mem.set_u32(position.addr() + 8, z);
            e.call(POINT_SUBTRACT, &args![position, a + 0x58]);
        }
        e.mem.set_u32(a + 0x58, x);
        e.mem.set_u32(a + 0x5c, y);
        e.mem.set_u32(a + 0x60, z);
        if zero_blend {
            for lane in 0..9u32 {
                let value = e.mem.u32(matrix + 4 * lane);
                e.mem.set_u32(a + 0x34 + 4 * lane, value);
            }
        }
    });
    if update {
        e.call(REFRESH_WORLD_DATA, &args![a]);
        e.with_stack(0x10, |e, record| {
            e.mem.set_f32(record.addr(), 0.0);
            for offset in 4..9u32 {
                e.mem.set_u8(record.addr() + offset, 0);
            }
            e.vcall(a, 0xb8, &args![record]);
        });
    }
}

// Typed from 00c823b0
/// `bhkBlendCollisionObject::SetMotionType` (Xbox PDB, `(this, mode, object, flag)`, the last
/// a byte). The mode lives in a stack word that is passed by address to the rigid-body
/// predicate (`00c8cce0`), which is true for modes 1 to 3 and 6. `object` is cast
/// (`00653290`) to the RTTI at `012681c0`; without a cast the Havok object at `+0x10` is used
/// (with none, nothing below runs). Both floats start as 0.0 for such a mode and 1.0
/// otherwise. When the target's Havok word has the low seven bits 8 or 0x1D, the pair of
/// floats of the table at `011b06d8` at index `(word >> 8) & 0x1F` (`t`, `u`) sets
/// `+0x18` = `t * start` and `+0x1C` = `u * start`, or both to 1.0 when `t` is above 1.0;
/// bit 9 of the 16-bit word at `+0xC` is cleared and, for such a mode, a set `flag`
/// activates the target's entity (`00c9c1d0`, between two `00a29680` calls) and the
/// controller (`00a5c570`, RTTI `012681f0`) of the object at `+8` has bit 3 of its 16-bit
/// word at `+8` cleared. Otherwise the target's virtual slot 0xE4 runs with the mode; if it
/// answers false and the mode satisfies the predicate both floats become 1.0. The floats are
/// stored (`FLD`/`FSTP` copies); if the mode differs from the word at `+0x20`, bit 6 of the
/// byte at `+0xC` is clear and bit 6 of the dword at `+0x10` of the target is clear, the
/// world data update is forced (`00c81890`). It ends with
/// [`bhk_blend_collision_object_synchronize_motion_type`] and the motion notification.
pub fn bhk_blend_collision_object_set_motion_type(
    e: &mut Engine,
    this: Ptr,
    mode: u32,
    object: u32,
    flag: bool,
) {
    let me = this.addr();
    let mut target = if object == 0 {
        0
    } else {
        e.call(RTTI_CAST, &args![object, RTTI_MOTION_OBJECT]).u32()
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), mode);
        let special = e.call(MODE_PREDICATE, &args![slot]).bool();
        let start = if special { 0.0f32 } else { 1.0 };
        // The floats for `+0x18` (`low`) and `+0x1C` (`high`).
        let mut low = start;
        let mut high = start;
        if target == 0 {
            target = e.mem.u32(me + 0x10);
        }
        if target != 0 {
            let word = havok_word(e, target);
            let kind = word & 0x7f;
            if kind == 8 || kind == 0x1d {
                let index = (word >> 8) & 0x1f;
                let first = x87_quiet(f32::from_bits(
                    e.global::<u32>(FLOAT_PAIR_TABLE + index * 8),
                ));
                if first > 1.0 {
                    low = 1.0;
                    high = 1.0;
                } else {
                    let second = x87_quiet(f32::from_bits(
                        e.global::<u32>(FLOAT_PAIR_TABLE + index * 8 + 4),
                    ));
                    high = second * start;
                    low = first * start;
                }
                let flags = e.mem.u16(me + 0xc);
                e.mem.set_u16(me + 0xc, flags & 0xfdff);
                if e.call(MODE_PREDICATE, &args![slot]).bool() {
                    if flag {
                        let entity = e.mem.u32(target + 8);
                        if entity != 0 {
                            e.call(EMPTY_MARKER, &args![target]);
                            e.call(ENTITY_ACTIVATE, &args![entity]);
                            e.call(EMPTY_MARKER, &args![target]);
                        }
                    }
                    let owner = e.mem.u32(me + 8);
                    if owner != 0 {
                        let controller =
                            e.call(GET_CONTROLLER, &args![owner, RTTI_CONTROLLER]).u32();
                        if controller != 0 {
                            let bits = e.mem.u16(controller + 8);
                            e.mem.set_u16(controller + 8, bits & 0xfff7);
                        }
                    }
                }
            } else {
                let current = e.mem.u32(slot.addr());
                let accepted = e.vcall(target, 0xe4, &args![current]).bool();
                if !accepted && e.call(MODE_PREDICATE, &args![slot]).bool() {
                    low = 1.0;
                    high = 1.0;
                }
            }
        }
        let previous = e.mem.u32(me + 0x20);
        e.mem.set_u32(me + 0x1c, x87_quiet(high).to_bits());
        e.mem.set_u32(me + 0x18, x87_quiet(low).to_bits());
        let current = e.mem.u32(slot.addr());
        if previous != current
            && (e.mem.u8(me + 0xc) >> 6) & 1 == 0
            && (e.mem.u32(target + 0x10) >> 6) & 1 == 0
        {
            typed_call!(
                FAMILY,
                0x00c8_1890,
                bhk_blend_collision_object_force_update_world_data(e, this)
            );
        }
    });
    typed_call!(
        FAMILY,
        0x00c8_1a50,
        bhk_blend_collision_object_synchronize_motion_type(e, this)
    );
    notify_object(e, me);
}

// Typed from 00cb7610
/// `bhkSPCollisionObject::RegisterStreamables` (Xbox PDB): a jump to `00c87fa0` (which jumps
/// on to `00c6b730`); `(this, stream)` and the answer pass through.
pub fn bhk_s_p_collision_object_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> u32 {
    e.call(REGISTER_STREAMABLES_THUNK, &args![this, stream])
        .u32()
}

// Typed from 00c825b0
/// `bhkBlendCollisionObject::AddViewerStrings` (Xbox PDB), with the allocation scope word
/// set to 0x10: runs `bhkCollisionObject::AddViewerStrings` (`00c66060`) on `(this,
/// strings)`, then appends six strings (each growing the array by the step at `+0xE` plus
/// the size when the 16-bit size at `+0xA` has reached the capacity at `+0x8`):
/// `NiGetViewerString` of the word at `01267e64`; the float overload (`00a7d550`, `(prefix,
/// float)`) of the floats at `+0x18` (prefix `010c54e0`) and `+0x1C` (prefix `010c54d4`);
/// the bool overload (`00a7d370`, `(prefix, value)`) of bit 0 of the byte at `+0xD` (prefix
/// `010c54c8`) and of bit 9 of the 16-bit word at `+0xC` (prefix `010c54b8`); and the text
/// overload (`00a7d5e0`, `(prefix 010c54a0, text)`) of the word at `+0x24` formatted
/// (`00406d00`, 64-byte buffer) with `010c54b0`. The bool arguments are the stack dword
/// whose low byte was replaced: its other three bytes are those of the string pointer the
/// preceding append stored there.
pub fn bhk_blend_collision_object_add_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    let list = strings.addr();
    let (word, saved) = enter_scope(e);
    e.call(COLLISION_ADD_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI_CLASS);
    let mut text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, list, text);
    for (offset, prefix) in [(0x18u32, PREFIX_FIRST_FLOAT), (0x1c, PREFIX_SECOND_FLOAT)] {
        let value = x87_quiet_bits(e.mem.u32(me + offset));
        text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![prefix, value])
            .u32();
        append_viewer_string(e, list, text);
    }
    let first_bit = u32::from(e.mem.u8(me + 0xd) & 1);
    let second_bit = u32::from((e.mem.u16(me + 0xc) >> 9) & 1);
    for (bit, prefix) in [
        (first_bit, PREFIX_FIRST_BOOL),
        (second_bit, PREFIX_SECOND_BOOL),
    ] {
        let argument = (text & 0xffff_ff00) | bit;
        text = e
            .call(NI_GET_VIEWER_STRING_BOOL, &args![prefix, argument])
            .u32();
        append_viewer_string(e, list, text);
    }
    let value = e.mem.u32(me + 0x24);
    let text = e.with_stack(0x40, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x40u32, FORMAT_WORD, value]);
        e.call(NI_GET_VIEWER_STRING_TEXT, &args![PREFIX_TEXT, buffer])
            .u32()
    });
    append_viewer_string(e, list, text);
    e.mem.set_u32(word, saved);
}

// ---- havok-002: bhkBlendCollisionObjectAddRotation (00c8ff70-00c90240) ----

/// `bhkBlendCollisionObject::LoadBinary` (`00c818f0`), the jump target of `00c8ff80`.
const ADD_ROTATION_LOAD_BINARY: u32 = 0x00c8_18f0;
/// `bhkBlendCollisionObject` functions the class builds on: the constructor
/// (`00c81600`), the destructor body (`00c81550`), `UpdateWorldData` (`00c817d0`,
/// `(this, word)`), the copy step (`00c81580`), `AddViewerStrings` (`00c825b0`) and the
/// targets of the thunks: `LinkObject`, `SaveBinary`, `IsEqual` and `RegisterStreamables`
/// (`00cb7610`).
const ADD_ROTATION_BASE_CONSTRUCT: u32 = 0x00c8_1600;
const ADD_ROTATION_BASE_DESTRUCTOR: u32 = 0x00c8_1550;
const ADD_ROTATION_UPDATE_WORLD_DATA: u32 = 0x00c8_17d0;
const ADD_ROTATION_COPY: u32 = 0x00c8_1580;
const ADD_ROTATION_ADD_VIEWER_STRINGS: u32 = 0x00c8_25b0;
const ADD_ROTATION_LINK_OBJECT: u32 = 0x00c8_19a0;
const ADD_ROTATION_SAVE_BINARY: u32 = 0x00c8_19f0;
const ADD_ROTATION_IS_EQUAL: u32 = 0x00c8_15b0;
const ADD_ROTATION_REGISTER_STREAMABLES: u32 = 0x00cb_7610;
/// `bhkNiCollisionObject::SetWorldObject` (Xbox PDB, `00c6b980`, `(this, object)`).
const SET_WORLD_OBJECT: u32 = 0x00c6_b980;
/// The matrix product at `0043f8d0` (`this` = the left operand, `(result, right)`; answers
/// the result).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `NiMatrix3::GetViewerString` (Xbox PDB, `00a598f0`, `this` = the matrix, `(prefix)`).
const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
/// `InterlockedIncrement` (import slot; the decrement is `INTERLOCKED_DECREMENT` above).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// Class vtable, the nine floats (a 3x3 matrix) the constructor copies to `+0x2c`, the word
/// the class passes to `NiGetViewerString` and the prefix text of the rotation matrix.
const ADD_ROTATION_VTABLE: u32 = 0x010c_6234;
const ADD_ROTATION_DEFAULT_MATRIX: u32 = 0x011a_9448;
const ADD_ROTATION_CLASS_NAME: u32 = 0x0126_81cc;
const ADD_ROTATION_MATRIX_PREFIX: u32 = 0x010c_62f8;

/// Copies the nine words (`REP MOVSD`) of a matrix.
fn copy_matrix_words(e: &mut Engine, from: u32, to: u32) {
    for index in 0..9u32 {
        let value = e.mem.u32(from + 4 * index);
        e.mem.set_u32(to + 4 * index, value);
    }
}

// Typed from 00c8ff70
/// `bhkBlendCollisionObjectAddRotation::GetRTTI` (Xbox PDB): takes no arguments and
/// returns the constant 0x0126_81cc.
pub fn bhk_blend_collision_object_add_rotation_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_81cc
}

// Typed from 00c8ff80
/// `bhkBlendCollisionObjectAddRotation::LoadBinary` (Xbox PDB): a jump to `00c818f0`,
/// passing on `this` and its one argument.
pub fn bhk_blend_collision_object_add_rotation_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(ADD_ROTATION_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c8ff90
/// `bhkBlendCollisionObjectAddRotation::LinkObject` (Xbox PDB): a jump to `00c819a0`,
/// passing on `this` and its one argument.
pub fn bhk_blend_collision_object_add_rotation_link_object(e: &mut Engine, this: Ptr, source: u32) {
    e.call(ADD_ROTATION_LINK_OBJECT, &args![this, source]);
}

// Typed from 00c8ffa0
/// `bhkBlendCollisionObjectAddRotation::RegisterStreamables` (Xbox PDB): a jump to
/// `00cb7610`; `(this, stream)` and the answer pass through.
pub fn bhk_blend_collision_object_add_rotation_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> u32 {
    e.call(ADD_ROTATION_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00c8ffb0
/// `bhkBlendCollisionObjectAddRotation::SaveBinary` (Xbox PDB): a jump to `00c819f0`,
/// passing on `this` and its one argument.
pub fn bhk_blend_collision_object_add_rotation_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(ADD_ROTATION_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00c8ffc0
/// `bhkBlendCollisionObjectAddRotation::IsEqual` (Xbox PDB): a jump to `00c815b0`;
/// `(this, other)` and the byte answer pass through.
pub fn bhk_blend_collision_object_add_rotation_is_equal(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> u8 {
    e.call(ADD_ROTATION_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c8ffd0
/// Unnamed (the constructor, `this` only): runs the `bhkBlendCollisionObject` constructor
/// (`00c81600`), stores the class vtable and copies the nine words at `011a9448` to
/// `+0x2c`. Answers `this`.
pub fn fn_00c8ffd0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(ADD_ROTATION_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), ADD_ROTATION_VTABLE);
    copy_matrix_words(e, ADD_ROTATION_DEFAULT_MATRIX, this.addr() + 0x2c);
    this
}

// Typed from 00c90000
/// `bhkBlendCollisionObjectAddRotation::_scalar_deleting_destructor_` (Xbox PDB): stores
/// the class vtable, runs the `bhkBlendCollisionObject` destructor body (`00c81550`) and,
/// when bit 0 of `flags` is set, the sized delete (`00aa1460`, `(this, 0x50)`). Answers
/// `this`.
pub fn bhk_blend_collision_object_add_rotation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), ADD_ROTATION_VTABLE);
    e.call(ADD_ROTATION_BASE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x50u32]);
    }
    this
}

// Typed from 00c90030
/// `bhkBlendCollisionObjectAddRotation::UpdateWorldData` (Xbox PDB, one stack word): with
/// a Havok object at `+0x10` it runs `bhkBlendCollisionObject::UpdateWorldData`
/// (`00c817d0`) with that word, else refreshes the world data of the object at `+8`
/// (`00a68bf0`) when there is one. Then, with `node` = `[this + 8]` (not tested) and
/// `parent` = `[node + 0x18]`, it multiplies the matrices at `parent + 0x68` and
/// `node + 0x34` (`0043f8d0`), multiplies the answer by the matrix at `this + 0x2c` and
/// stores the nine words of that product at `node + 0x68`.
pub fn bhk_blend_collision_object_add_rotation_update_world_data(
    e: &mut Engine,
    this: Ptr,
    word: u32,
) {
    let me = this.addr();
    if e.mem.u32(me + 0x10) != 0 {
        e.call(ADD_ROTATION_UPDATE_WORLD_DATA, &args![this, word]);
    } else {
        let target = e.mem.u32(me + 8);
        if target != 0 {
            e.call(REFRESH_WORLD_DATA, &args![target]);
        }
    }
    let node = e.mem.u32(me + 8);
    let parent = e.mem.u32(node + 0x18);
    e.with_stack(0x48, |e, area| {
        let second = area.addr() + 0x24;
        let first = e
            .call(MATRIX_MULTIPLY, &args![parent + 0x68, area, node + 0x34])
            .u32();
        let product = e
            .call(MATRIX_MULTIPLY, &args![first, second, me + 0x2c])
            .u32();
        copy_matrix_words(e, product, node + 0x68);
    });
}

// Typed from 00c90090
/// `bhkBlendCollisionObjectAddRotation::CopyFrom` (Xbox PDB, `(this, other)`): holds a
/// reference on the object at `other + 0x10` (`InterlockedIncrement` of its `+4`),
/// clears that field of `other` and sets it on `this` (`bhkNiCollisionObject::SetWorldObject`,
/// `00c6b980`, with 0 and with the object), copies the floats at `+0x1C` and `+0x18`
/// (`FLD`/`FSTP` copies) and the word at `+0x24`, runs virtual slot 0x8C of `this` with
/// `other`'s `+8`, then drops the reference (`InterlockedDecrement`; when it reaches 0 the
/// function at offset 4 of the object's vtable runs).
pub fn bhk_blend_collision_object_add_rotation_copy_from(e: &mut Engine, this: Ptr, other: Ptr) {
    let me = this.addr();
    let other = other.addr();
    let held = e.mem.u32(other + 0x10);
    if held != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![held + 4]);
    }
    e.call(SET_WORLD_OBJECT, &args![other, 0u32]);
    e.call(SET_WORLD_OBJECT, &args![this, held]);
    copy_float(e, other + 0x1c, me + 0x1c);
    copy_float(e, other + 0x18, me + 0x18);
    let word = e.mem.u32(other + 0x24);
    e.mem.set_u32(me + 0x24, word);
    let world = e.mem.u32(other + 8);
    e.vcall(me, 0x8c, &args![world]);
    if held != 0 && e.call(INTERLOCKED_DECREMENT, &args![held + 4]).u32() == 0 {
        e.vcall(held, 4, &args![]);
    }
}

// Typed from 00c90160
/// `bhkBlendCollisionObjectAddRotation::CreateClone` (Xbox PDB), with the allocation scope
/// word set to 0x10: builds a new object (a 0x50-byte block from the game heap, 0 when the
/// heap answers 0; the `bhkBlendCollisionObject` constructor, the class vtable and the
/// default matrix at `+0x2c` as in `00c8ffd0`), runs the blend copy step (`00c81580`) on
/// `(this, clone, process)` and copies the matrix at `+0x2c` of `this` into the clone.
/// Answers the clone.
pub fn bhk_blend_collision_object_add_rotation_create_clone(
    e: &mut Engine,
    this: Ptr,
    process: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let clone = e.call(HEAP_ALLOCATE, &args![0x50u32]).u32();
    if clone != 0 {
        e.call(ADD_ROTATION_BASE_CONSTRUCT, &args![clone]);
        copy_matrix_words(e, ADD_ROTATION_DEFAULT_MATRIX, clone + 0x2c);
        e.mem.set_u32(clone, ADD_ROTATION_VTABLE);
    }
    e.call(ADD_ROTATION_COPY, &args![this, clone, process]);
    copy_matrix_words(e, this.addr() + 0x2c, clone + 0x2c);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c90240
/// `bhkBlendCollisionObjectAddRotation::AddViewerStrings` (Xbox PDB), with the allocation
/// scope word set to 0x10: runs `bhkBlendCollisionObject::AddViewerStrings` (`00c825b0`)
/// on `(this, strings)`, then appends the string `NiGetViewerString` makes of the word at
/// `012681cc` and the string `NiMatrix3::GetViewerString` (`00a598f0`) makes of the matrix
/// at `this + 0x2c` with the prefix text at `010c62f8` (each growing the array by the step
/// at `+0xE` plus the size when the 16-bit size at `+0xA` has reached the capacity at
/// `+0x8`).
pub fn bhk_blend_collision_object_add_rotation_add_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) {
    let (word, saved) = enter_scope(e);
    e.call(ADD_ROTATION_ADD_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(ADD_ROTATION_CLASS_NAME);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, strings.addr(), text);
    let matrix_text = e
        .call(
            MATRIX_GET_VIEWER_STRING,
            &args![this.addr() + 0x2c, ADD_ROTATION_MATRIX_PREFIX],
        )
        .u32();
    append_viewer_string(e, strings.addr(), matrix_text);
    e.mem.set_u32(word, saved);
}
