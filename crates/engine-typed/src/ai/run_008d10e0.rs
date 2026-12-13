//! `fallout/ai/run_008d10e0` (the Xbox PDB's source unit): the character listener arrow (its constructor, its destructor body and deleting destructor, its thunk to the destructor of the base at -0x410, its contact reset and its contact callback) and the player distance check controller's constructor, with the process list's empty and add steps. Runs on main and on the AI threads like the rest of the family; the contact code moves float vectors but computes no float itself.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The process list the two list functions walk and change (a global `BSSimpleList`-shaped list
/// at `011dfe14`).
const PROCESS_LIST: u32 = 0x011d_fe14;
/// `00905330` (`thiscall`, `RET 4`): takes the address of an item word.
const LIST_ADD: u32 = 0x0090_5330;

/// The listener's three vtables (at +0, +0x3E0 and +0x410) and the word holding its arrow
/// (+0x650).
const LISTENER_VTABLE: u32 = 0x0108_6684;
const LISTENER_VTABLE_2: u32 = 0x0108_6674;
const LISTENER_VTABLE_3: u32 = 0x0108_6658;
const LISTENER_ARROW: u32 = 0x650;
/// The player (`PlayerCharacter*`, read from this word).
const PLAYER: u32 = 0x011d_ea3c;
/// `009c69e0` (cdecl `(body)`): the reference that owns a body.
const BODY_REFERENCE: u32 = 0x009c_69e0;
/// `0089f4e0` (`thiscall` on the player): a reference the code compares the body's owner with.
const PLAYER_REFERENCE: u32 = 0x0089_f4e0;
/// `0043b540` (`thiscall` on a body): its filter word; `008c71b0` (`thiscall(word)`): stores it
/// at `this`; `0043b4d0` / `004a3a20` (`thiscall`): its low 7 bits / upper 16 bits.
const BODY_FILTER_WORD: u32 = 0x0043_b540;
const STORE_WORD: u32 = 0x008c_71b0;
const FILTER_LOW_BITS: u32 = 0x0043_b4d0;
const FILTER_HIGH_HALF: u32 = 0x004a_3a20;
/// `004a3f10` (`thiscall(source)`): copies the 16-byte vector at the source to `this`;
/// `005532a0` (`thiscall`, four floats): fills the vector at `this`, returns `this`.
const VECTOR_COPY: u32 = 0x004a_3f10;
const VECTOR_SET: u32 = 0x0055_32a0;
/// `bhkCharacterProxy::GethkLinearVelocity` (engine map name of `00807080`).
const LINEAR_VELOCITY: u32 = 0x0080_7080;

// Typed from 008d1160
/// A forwarder: it hands `this` to the character controller's destructor body (`00c705c0`).
pub fn destroy_listener(e: &mut Engine, this: Ptr) {
    e.call(0x00c7_05c0, &args![this]);
}

// Typed from 008d1550
/// Thunk: moves `this` back by 0x410 and calls `008d1130` (a scalar deleting destructor) with
/// `flags`; answers its result.
pub fn move_this_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x008d_1130, &args![this.addr().wrapping_sub(0x410), flags])
        .u32()
}

// Typed from 008d15b0
/// When `item` is not null, hands the address of its stack word to `00905330` on the process
/// list at `011dfe14`.
pub fn add_to_process_list(e: &mut Engine, item: u32) {
    if item != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            e.call(LIST_ADD, &args![PROCESS_LIST, slot]);
        });
    }
}

// Typed from 008d10e0
/// The listener arrow's constructor: the base (`00c741e0` with `base_argument`), the three
/// vtables and the arrow. Returns `this`.
pub fn construct_listener(e: &mut Engine, this: Ptr, base_argument: u32, arrow: u32) -> Ptr {
    let at = this.addr();
    e.call(0x00c7_41e0, &args![this, base_argument]);
    e.mem.set_u32(at, LISTENER_VTABLE);
    e.mem.set_u32(at + 0x3e0, LISTENER_VTABLE_2);
    e.mem.set_u32(at + 0x410, LISTENER_VTABLE_3);
    e.mem.set_u32(at + LISTENER_ARROW, arrow);
    this
}

// Typed from 008d1130
/// The listener's scalar deleting destructor: the destructor body (`008d1160`), then
/// `0087e9b0(this)` (cdecl) when bit 0 of `flags` is set. Returns `this`.
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x008d_1160, destroy_listener(e, this));
    if flags & 1 != 0 {
        e.call(0x0087_e9b0, &args![this]);
    }
    this
}

/// The velocity reset of [`reset_contacts`] for one contact entry: the entry's second vector
/// (+0x10) takes the listener's linear velocity, the first the vector `(0, 0, 0, 1)` built in
/// `vector`.
fn reset_contact(e: &mut Engine, this: Ptr, entry: u32, vector: u32) {
    let velocity = e.call(LINEAR_VELOCITY, &args![this]).u32();
    e.call(VECTOR_COPY, &args![entry + 0x10, velocity]);
    let set = e
        .call(VECTOR_SET, &args![vector, 0.0f32, 0.0f32, 0.0f32, 1.0f32])
        .u32();
    e.call(VECTOR_COPY, &args![entry, set]);
}

// Typed from 008d1180
/// Walks the contacts of `list` (count at +0x4C, 0x40-byte entries from +0x48; the bodies
/// through `00807770` on `source`). A body without an owning object (`004b59f0`) whose filter's
/// low bits are not 0x1E has its entry reset; a body owned by the reference `0089f4e0` gives for
/// the player has its entry reset and ends the walk.
pub fn reset_contacts(e: &mut Engine, this: Ptr, source: u32, list: u32) {
    let count = e.mem.i32(list + 0x4c);
    e.with_stack(0x44, |e, frame| {
        // The filter word and the two vectors.
        let filter = frame.addr();
        let vector = frame.addr() + 4;
        let mut index = 0i32;
        while index < count {
            let entry = (index as u32)
                .wrapping_mul(0x40)
                .wrapping_add(e.mem.u32(list + 0x48));
            let contact = e.call(0x0080_7770, &args![source, index]).u32();
            let body = e.mem.u32(contact + 0x48);
            let owner = e.call(0x004b_59f0, &args![body]).u32();
            let body = e.mem.u32(contact + 0x48);
            let word = e.call(BODY_FILTER_WORD, &args![body]).u32();
            e.call(STORE_WORD, &args![filter, word]);
            let low = e.call(FILTER_LOW_BITS, &args![filter]).u32();
            if owner == 0 {
                if low != 0x1e {
                    reset_contact(e, this, entry, vector);
                }
            } else {
                let body = e.mem.u32(contact + 0x48);
                let reference = e.call(BODY_REFERENCE, &args![body]).u32();
                if reference != 0 {
                    let player = e.mem.u32(PLAYER);
                    if reference == e.call(PLAYER_REFERENCE, &args![player]).u32() {
                        reset_contact(e, this, entry, vector);
                        return;
                    }
                }
            }
            index += 1;
        }
    });
}

// Typed from 008d12e0
/// The arrow's contact with `body` at `point` (normal `normal`), cdecl. For a body that
/// `004b5950` marks, the owner must be an `Actor` (`__RTDynamicCast`) whose slot 0x22C (with 0)
/// is false, whose process' slot 0x40C is 0 or 6, and whose slot 0x214 is neither 4 nor 9.
/// Bodies of `008cddb0`'s group and those owned by the player's reference (`0089f4e0`) are
/// ignored. The point and normal are copied (`00458620`, `004a3970`); group 1 makes a ground hit
/// (`008cc740`), an `Actor` that `008ace90` does not exclude an actor hit (`008cba30`), and
/// another owner a reference hit (`008cc730` with the owner and the object `004b5a80` gives for
/// the body's `004b59f0`).
pub fn contact_hit(e: &mut Engine, arrow: u32, body: u32, point: u32, normal: u32) {
    let reference = e.call(BODY_REFERENCE, &args![body]).u32();
    let actor = e
        .call(
            0x00ec_43fb,
            &args![reference, 0u32, 0x0118_41ccu32, 0x0118_46d4u32, 0u32],
        )
        .u32();
    if e.call(0x004b_5950, &args![body]).u32() != 0 {
        if actor == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, 0x40c, &[]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(process, 0x40c, &[]).u32() != 6 {
                    return;
                }
            }
        }
        if e.vcall(actor, 0x214, &[]).u32() == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
            return;
        }
    }
    e.with_stack(0x28, |e, frame| {
        // The filter word, the normal and the point.
        let filter = frame.addr();
        let direction = frame.addr() + 4;
        let place = frame.addr() + 0x1c;
        let word = e.call(BODY_FILTER_WORD, &args![body]).u32();
        e.call(STORE_WORD, &args![filter, word]);
        let group = e.call(FILTER_HIGH_HALF, &args![filter]).u32();
        if group == e.call(0x008c_ddb0, &[]).u32() {
            return;
        }
        if reference != 0 {
            let player = e.mem.u32(PLAYER);
            if reference == e.call(PLAYER_REFERENCE, &args![player]).u32() {
                return;
            }
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, place));
        e.call(0x0045_8620, &args![place, point]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        e.call(0x004a_3970, &args![direction, normal]);
        if e.call(FILTER_HIGH_HALF, &args![filter]).u32() == 1 {
            e.call(0x008c_c740, &args![arrow, place, direction]);
            return;
        }
        if reference == 0 {
            return;
        }
        if actor != 0 && !e.call(0x008a_ce90, &args![actor]).bool() {
            e.call(0x008c_ba30, &args![arrow, place, direction, actor]);
            return;
        }
        if actor == 0 {
            let owner = e.call(0x004b_59f0, &args![body]).u32();
            let object = e.call(0x004b_5a80, &args![owner]).u32();
            e.call(
                0x008c_c730,
                &args![arrow, place, direction, reference, object],
            );
        }
    });
}

// Typed from 008d14e0
/// The listener's contact callback: while its arrow is flying (state 0, `008ce390`) and not
/// tested out (`00440d80`), the contact goes to `008d12e0` with its body (+0x48), point
/// (`006815c0` on it) and normal (`00460140`).
pub fn arrow_contact(e: &mut Engine, this: Ptr, contact: u32) {
    let arrow = e.mem.u32(this.addr() + LISTENER_ARROW);
    if arrow == 0
        || e.call(0x008c_e390, &args![arrow]).u32() != 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, arrow))
    {
        return;
    }
    let normal = e.call(0x0046_0140, &args![contact]).u32();
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, contact));
    let body = e.mem.u32(contact + 0x48);
    typed_call!(
        FAMILY,
        0x008d_12e0,
        contact_hit(e, arrow, body, point, normal)
    );
}

// Typed from 008d15d0
/// The `BSPlayerDistanceCheckController` constructor (RTTI of its vtable `010867fc`): the base
/// constructor `00a6d220`, the vtable, 0.0 at +0x34 and 0 at +0x38. Returns `this`.
pub fn construct_distance_controller(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.call(0x00a6_d220, &args![this]);
    e.mem.set_u32(at, 0x0108_67fc);
    e.mem.set_u32(at + 0x34, 0.0f32.to_bits());
    e.mem.set_u32(at + 0x38, 0);
    this
}
