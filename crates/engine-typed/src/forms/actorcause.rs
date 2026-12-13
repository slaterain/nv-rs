//! The actor cause unit of `fallout shared` (batch forms-002): the `ActorCause` class (0x1c
//! bytes: the actor at +0, the witness list at +4, the origin at +8, the cause id at +0x14 and the
//! reference count at +0x18), its constructor and destructor, the cause list's save and load, and
//! the detection record the witnesses hold, each as the exe does it.
//!
//! **Native.** The field reads and writes are done in place, and calls inside this batch are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the list functions (`008256d0`, `006815c0`, `00726070`, `0063f7b0`, `004702f0`,
//! `005ae3d0`, `00905330`, `00470470`, `0096a2d0`), the allocator (`00401000`, `00401030`), the
//! reference release (`004019a0`), the save/load buffer functions, the detection state's
//! save/load/init (`008d7070`, `008d7140`, `008d7220`), the game state test (`0042ce10`), the
//! float helpers (`004300a0`, `00435de0`), the form lookup and cast (`004839c0`, `00ec43fb`) and
//! `0047d3d0`.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here (the origin and the scale words are only moved), so no x87 maths is
//! needed.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `ActorCause` (Xbox PDB) field offsets, 0x1c bytes on the PC.
const ACTOR: u32 = 0x00;
const WITNESSES: u32 = 0x04;
const ORIGIN: u32 = 0x08;
const CAUSE_ID: u32 = 0x14;
const REF_COUNT: u32 = 0x18;

/// The word saved before the cause list (the Xbox PDB has the static
/// `ActorCause::iActorCauseIDCounter`; not tied to this address).
const CAUSE_ID_COUNTER: u32 = 0x011d_60cc;
/// The list of causes `0066e6d0` saves and `0066df40` (the destructor body) removes from (the Xbox
/// PDB has the static `ActorCause::kCauseList`; not tied to this address).
const CAUSE_LIST: u32 = 0x011d_6124;
/// The global whose `0042ce10` test decides whether a cause without an id stays on the list.
const GAME_STATE: u32 = 0x011d_df38;
/// The zero point (`NiPoint3`, three words).
const ZERO_POINT: u32 = 0x011f_426c;
/// `FLT_MAX` (`float`); the constructor stores its negation.
const FLOAT_MAX: u32 = 0x0106_73a0;
/// `0063f7b0` (`thiscall`): removes a list's head.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `004702f0` (`thiscall`, `RET 4`): the list's deleting destructor.
const LIST_DELETE: u32 = 0x0047_02f0;
/// `0042ce10` (`thiscall`, no stack words): a test on the global at `011ddf38` (`AL`).
const GAME_STATE_TEST: u32 = 0x0042_ce10;
/// `operator delete` (`00401030`, `cdecl`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `004019a0` (`cdecl`, the engine map's name `WaitForSingleObjectEx` is a folded body): run on
/// the reference count; 0 means the last reference went.
const RELEASE_REFERENCE: u32 = 0x0040_19a0;
/// `BGSSaveGameBuffer` raw save (`00865e50`, `thiscall`: data, size, 0).
const SAVE_DATA: u32 = 0x0086_5e50;
/// `BGSSaveGameBuffer::SaveFormID_ov2` (engine map), `thiscall`: form, 0.
const SAVE_FORM_ID: u32 = 0x0086_5df0;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (engine map), `thiscall`.
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (engine map), `thiscall`: count, handle.
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
/// `DetectionState::SaveGame` (engine map), `thiscall`, `RET 4`.
const DETECTION_STATE_SAVE: u32 = 0x008d_7070;
/// `004300a0` (unit `run_00430000`): sets a float to 0.
const FLOAT_ZERO: u32 = 0x0043_00a0;
/// `00435de0` (`thiscall`, `RET 4`): stores the float argument at `this`.
const FLOAT_SET: u32 = 0x0043_5de0;
/// `005ae3d0` (`thiscall`, `RET 4`): adds the item whose word is at the given address to the list.
const LIST_APPEND: u32 = 0x005a_e3d0;
/// `00905330` (`thiscall`, `RET 4`): removes from the list the item whose word is at the given
/// address (the callers free the item right after).
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
/// `operator new` (`00401000`, `cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `BGSLoadGameBuffer` raw load (`00864980`, `thiscall`: destination, size).
const LOAD_DATA: u32 = 0x0086_4980;
/// `BGSLoadGameBuffer::LoadFormID_ov2` (engine map), `thiscall`: the destination word.
const LOAD_FORM_ID: u32 = 0x0086_48e0;
/// `BGSLoadGameBuffer::LoadVariableSizedValue` (engine map), `thiscall`.
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// The bytes of a detection record (`0066e440` allocates them for each witness).
const DETECTION_STATE_SIZE: u32 = 0x24;
/// `DetectionState::LoadGame` (engine map; `thiscall`, `RET 4`: the buffer).
const DETECTION_STATE_LOAD: u32 = 0x008d_7140;
/// `ActorCause::LoadGame` ([`actor_cause_load_game`]), called by address.
const ACTOR_CAUSE_LOAD_GAME: u32 = 0x0066_e440;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

// Typed from 0066df40
/// The `ActorCause` destructor body (no name in the engine map): clears the actor, frees every
/// witness (`00401030` on each item while the list is not empty, removing the head with
/// `0063f7b0`), deletes the list (`004702f0` with 1) and clears it; then, unless `0042ce10`
/// holds for the global at `011ddf38` and the cause has no id (-1), hands the cause to
/// `00905330` on the cause list.
pub fn fn_0066df40(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(at(this.addr(), ACTOR), 0);
    loop {
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        if witnesses == 0
            || typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, witnesses)
            )
        {
            break;
        }
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witnesses));
        let item = e.mem.u32(item_address);
        e.call(OPERATOR_DELETE, &args![item]);
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        e.call(LIST_REMOVE_HEAD, &args![witnesses]);
    }
    let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
    if witnesses != 0 {
        e.call(LIST_DELETE, &args![witnesses, 1u32]);
    }
    e.mem.set_u32(at(this.addr(), WITNESSES), 0);
    let mut remove = true;
    let state = e.global::<u32>(GAME_STATE);
    if e.call(GAME_STATE_TEST, &args![state]).bool() && e.mem.i32(at(this.addr(), CAUSE_ID)) == -1 {
        remove = false;
    }
    if remove {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), this.addr());
            e.call(LIST_REMOVE_ITEM, &args![CAUSE_LIST, slot]);
        });
    }
}

// Typed from 0066e2b0
/// Releases a reference to the cause (no name in the engine map): when `004019a0` on the
/// reference count answers 0 and `this` is not null, the cause deletes itself (`0066e300` with
/// 1).
pub fn fn_0066e2b0(e: &mut Engine, this: Ptr) {
    let count = at(this.addr(), REF_COUNT);
    if e.call(RELEASE_REFERENCE, &args![count]).u32() == 0 && !this.is_null() {
        typed_call!(FAMILY, 0x0066_e300, fn_0066e300(e, this, 1));
    }
}

// Typed from 0066e300
/// The `ActorCause` scalar deleting destructor (no name in the engine map): the destructor body
/// (`0066df40`), then `00401030` when `flags & 1`. Returns `this`.
pub fn fn_0066e300(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_df40, fn_0066df40(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0066e390
/// `ActorCause::SaveGame` (Xbox PDB): the origin (12 bytes), the id and the actor's form id,
/// then a variable-sized value holding each witness's detection state (`008d7070`) and their
/// number.
pub fn actor_cause_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(SAVE_DATA, &args![buffer, base + ORIGIN, 0xcu32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, base + CAUSE_ID, 4u32, 0u32]);
    let actor = e.mem.u32(at(base, ACTOR));
    e.call(SAVE_FORM_ID, &args![buffer, actor, 0u32]);
    let mut count = 0u32;
    let handle = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = e.mem.u32(at(base, WITNESSES));
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            e.call(DETECTION_STATE_SAVE, &args![item, buffer]);
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count, handle]);
}

// Typed from 0066e590
/// A constructor of a 0x24-byte detection record (the engine map's name
/// `BSSimpleList<DetectionState_P>::AddHead` is a folded body; the class is unconfirmed):
/// `006815c0` on the point at +0xc, `004300a0` on the float at +0x18, then the words at +0 and +4
/// cleared, byte +0x1e 0, byte +0x1f 1, -100 at +8, the zero point at +0xc, `-FLT_MAX` (built by
/// `00435de0` in a local) at +0x18, bytes +0x1c and +0x1d 0 and -100 at +0x20. Returns `this`.
pub fn fn_0066e590(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0xc));
    e.call(FLOAT_ZERO, &args![base + 0x18]);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u8(base + 0x1e, 0);
    e.mem.set_u8(base + 0x1f, 1);
    e.mem.set_u32(base + 8, 0xffff_ff9c);
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + 0xc + 4 * i, word);
    }
    let lowest = x87_quiet_bits(e.global::<u32>(FLOAT_MAX)) ^ 0x8000_0000;
    let stored = e.with_stack(4, |e, local| {
        e.call(FLOAT_SET, &args![local, lowest]);
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(base + 0x18, stored);
    e.mem.set_u8(base + 0x1c, 0);
    e.mem.set_u8(base + 0x1d, 0);
    e.mem.set_u32(base + 0x20, 0xffff_ff9c);
    this
}

// Typed from 0066e6d0
/// `ActorCause::SaveActorCausesList` (Xbox PDB; `cdecl`, the buffer): the word at `011d60cc`,
/// then a variable-sized value holding each cause of the list at `011d6124` (`0066e390`) and
/// their number.
pub fn actor_cause_save_actor_causes_list(e: &mut Engine, buffer: u32) {
    e.call(SAVE_DATA, &args![buffer, CAUSE_ID_COUNTER, 4u32, 0u32]);
    let mut count = 0u32;
    let handle = e.call(START_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    let mut node = CAUSE_LIST;
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x0066_e390,
                actor_cause_save_game(e, Ptr::new(item), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count, handle]);
}

// Typed from 0066deb0
/// The `ActorCause` constructor (no name in the engine map): `006815c0` on the origin, no actor
/// or witnesses, the zero point (`011f426c`) as origin, reference count 0, the id from the
/// counter at `011d60cc` (incremented), then the cause is added to the cause list (`005ae3d0`
/// with a stack word holding `this`). Returns `this`.
pub fn fn_0066deb0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + ORIGIN));
    e.mem.set_u32(at(base, ACTOR), 0);
    e.mem.set_u32(at(base, WITNESSES), 0);
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + ORIGIN + 4 * i, word);
    }
    e.mem.set_u32(at(base, REF_COUNT), 0);
    let id = e.global::<u32>(CAUSE_ID_COUNTER);
    e.mem.set_u32(at(base, CAUSE_ID), id);
    let next = e.global::<u32>(CAUSE_ID_COUNTER).wrapping_add(1);
    e.mem.set_u32(CAUSE_ID_COUNTER, next);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        e.call(LIST_APPEND, &args![CAUSE_LIST, slot]);
    });
    this
}

// Typed from 0066e100
/// `ActorCause::ClearActor` (engine map), `cdecl`: for each cause of the cause list (until an
/// empty node) for which `005ca4f0` holds: when its actor (`00559450`) is `actor` it is reset
/// (`0066e200`); then the first of its witnesses (from the list at +4 by `00726070`, until a null
/// item) whose word +0 is `actor` is removed (`00905330`) and freed.
pub fn actor_cause_clear_actor(e: &mut Engine, actor: u32) {
    let mut node = CAUSE_LIST;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if cause == 0 || !e.call(0x005c_a4f0, &args![cause]).bool() {
            continue;
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cause)) == actor {
            typed_call!(FAMILY, 0x0066_e200, fn_0066e200(e, Ptr::new(cause)));
        }
        let mut witness = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cause));
        let mut done = false;
        while !done && witness != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witness));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witness));
            let state = e.mem.u32(item);
            witness = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, witness));
            if e.mem.u32(state) == actor {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), state);
                    let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cause));
                    e.call(LIST_REMOVE_ITEM, &args![list, slot]);
                    let state = e.mem.u32(slot.addr());
                    e.call(OPERATOR_DELETE, &args![state]);
                });
                done = true;
            }
        }
    }
}

// Typed from 0066e200
/// Resets a cause (no name in the engine map): clears the actor, frees every witness (`00401030`
/// on each head item, removed with `0063f7b0`, while the list is not empty), deletes the list
/// (`004702f0` with 1) and clears it, and sets the origin to the zero point.
pub fn fn_0066e200(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(at(this.addr(), ACTOR), 0);
    loop {
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        if witnesses == 0
            || typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, witnesses)
            )
        {
            break;
        }
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witnesses));
        let item = e.mem.u32(item_address);
        e.call(OPERATOR_DELETE, &args![item]);
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        e.call(LIST_REMOVE_HEAD, &args![witnesses]);
    }
    let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
    if witnesses != 0 {
        e.call(LIST_DELETE, &args![witnesses, 1u32]);
    }
    e.mem.set_u32(at(this.addr(), WITNESSES), 0);
    let base = this.addr();
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + ORIGIN + 4 * i, word);
    }
}

// Typed from 0066e330
/// `ActorCause::GetActorCauseByID` (engine map), `cdecl`: null for a negative id; otherwise the
/// first cause of the cause list (every node, null items skipped) with that id, or null.
pub fn actor_cause_get_actor_cause_by_id(e: &mut Engine, id: i32) -> u32 {
    if id < 0 {
        return 0;
    }
    let mut node = CAUSE_LIST;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        if cause != 0 && e.mem.i32(at(cause, CAUSE_ID)) == id {
            return cause;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0066e440
/// `ActorCause::LoadGame` (engine map), `RET 4`: the origin (12 bytes), the id (4) and the
/// actor's form id from `buffer`; then a variable-sized count. With a count, the witness list is
/// cleared (`00470470`) or made (8 bytes, `0096a2d0`; null when the allocation fails), and each
/// witness is a new detection record (0x24 bytes, [`fn_0066e590`]) loaded (`008d7140`) and added
/// to it (`005ae3d0`).
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie word the exe pushes are not
/// translated.
pub fn actor_cause_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    load_game(e, this, buffer);
}

fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(LOAD_DATA, &args![buffer, base + ORIGIN, 0xcu32]);
    e.call(LOAD_DATA, &args![buffer, base + CAUSE_ID, 4u32]);
    e.call(LOAD_FORM_ID, &args![buffer, this]);
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    if count == 0 {
        return;
    }
    let witnesses = e.mem.u32(at(base, WITNESSES));
    if witnesses != 0 {
        e.call(0x0047_0470, &args![witnesses]);
    } else {
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let list = if block == 0 {
            0
        } else {
            e.call(0x0096_a2d0, &args![block]).u32()
        };
        e.mem.set_u32(at(base, WITNESSES), list);
    }
    for _ in 0..count {
        let block = e.call(OPERATOR_NEW, &args![DETECTION_STATE_SIZE]).u32();
        let state = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x0066_e590, fn_0066e590(e, Ptr::new(block))).addr()
        };
        e.call(DETECTION_STATE_LOAD, &args![state, buffer]);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), state);
            let witnesses = e.mem.u32(at(base, WITNESSES));
            e.call(LIST_APPEND, &args![witnesses, slot]);
        });
    }
}

// Typed from 0066e640
/// `ActorCause::InitLoadGame` (engine map), `RET 4` (the word is not read): the actor's form id
/// becomes the form (`004839c0`) cast from `TESForm` to `Actor` (`__RTDynamicCast`), null without
/// one; then each witness (null items skipped) runs `008d7220`.
pub fn actor_cause_init_load_game(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let id = e.mem.u32(at(this.addr(), ACTOR));
    let actor = if id != 0 {
        let form = e.call(0x0048_39c0, &args![id]).u32();
        e.call(
            0x00ec_43fb,
            &args![form, 0u32, 0x0118_3028u32, 0x0118_46d4u32, 0u32],
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(at(this.addr(), ACTOR), actor);
    let mut node = e.mem.u32(at(this.addr(), WITNESSES));
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let state = e.mem.u32(item);
        if state != 0 {
            e.call(0x008d_7220, &args![state]);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0066e750
/// `ActorCause::LoadActorCausesList` (engine map), `cdecl`: the counter at `011d60cc` (4 bytes),
/// then a variable-sized count of new causes (0x1c bytes, [`fn_0066deb0`]; null when the
/// allocation fails), each loaded ([`actor_cause_load_game`]).
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie word the exe pushes are not
/// translated.
pub fn actor_cause_load_actor_causes_list(e: &mut Engine, buffer: u32) {
    e.call(LOAD_DATA, &args![buffer, CAUSE_ID_COUNTER, 4u32]);
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    for _ in 0..count {
        let block = e.call(OPERATOR_NEW, &args![0x1cu32]).u32();
        let cause = if block == 0 {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x0066_deb0, fn_0066deb0(e, Ptr::new(block)))
        };
        e.call(ACTOR_CAUSE_LOAD_GAME, &args![cause, buffer]);
    }
}

// Typed from 0066e810
/// `ActorCause::InitLoadActorCausesList` (engine map), `cdecl`: walks the cause list (until an
/// empty node). A cause whose `0047d3d0` (16 bits) is not 0 runs [`actor_cause_init_load_game`]
/// with the word; any other cause gets id -1 and deletes itself ([`fn_0066e300`] with 1), and it
/// is removed from the list like a null item: after the previous node (`00905330`, continuing at
/// the previous node's next) or as the head (`0063f7b0`).
pub fn actor_cause_init_load_actor_causes_list(e: &mut Engine, word: u32) {
    let mut node = CAUSE_LIST;
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        let mut remove = false;
        if cause != 0 {
            let cause: Ptr = Ptr::new(cause);
            if i32::from(e.call(0x0047_d3d0, &args![cause]).u16()) > 0 {
                typed_call!(
                    FAMILY,
                    0x0066_e640,
                    actor_cause_init_load_game(e, cause, word)
                );
            } else {
                e.mem.set_i32(at(cause.addr(), CAUSE_ID), -1);
                if !cause.is_null() {
                    typed_call!(FAMILY, 0x0066_e300, fn_0066e300(e, cause, 1));
                }
                remove = true;
            }
        } else {
            remove = true;
        }
        if remove {
            if previous != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.call(LIST_REMOVE_ITEM, &args![previous, item]);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                e.call(LIST_REMOVE_HEAD, &args![node]);
            }
        } else {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_df40, fn_0066df40(Ptr)),
        entry!(0x0066_e2b0, fn_0066e2b0(Ptr)),
        entry!(0x0066_e300, fn_0066e300(Ptr, u32) -> Ptr),
        entry!(0x0066_e390, actor_cause_save_game(Ptr, u32)),
        entry!(0x0066_e590, fn_0066e590(Ptr) -> Ptr),
        entry!(0x0066_e6d0, actor_cause_save_actor_causes_list(u32)),
        entry!(0x0066_deb0, fn_0066deb0(Ptr) -> Ptr),
        entry!(0x0066_e100, actor_cause_clear_actor(u32)),
        entry!(0x0066_e200, fn_0066e200(Ptr)),
        entry!(0x0066_e330, actor_cause_get_actor_cause_by_id(i32) -> u32),
        entry!(0x0066_e440, actor_cause_load_game(Ptr, u32)),
        entry!(0x0066_e640, actor_cause_init_load_game(Ptr, u32)),
        entry!(0x0066_e750, actor_cause_load_actor_causes_list(u32)),
        entry!(0x0066_e810, actor_cause_init_load_actor_causes_list(u32)),
    ]
}
