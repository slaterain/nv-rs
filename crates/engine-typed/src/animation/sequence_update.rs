//! The controller sequence's step each frame: `NiControllerSequence::Update` (its state's easing and
//! transitions, the weights and time handed to its blend interpolators, the notes it passes),
//! `SetPhase`, the note listener's announcement and the set the owner keeps its active sequences
//! in (`NiTPrimitiveSet::AddUnique`).
//!
//! Fields as the code reads them (Xbox PDB): `NiControllerSequence`'s item count (+0xc), items
//! (+0x14, 0x10 bytes each: the interpolator controller +4), ID tags (+0x18, 0x14 bytes each: the
//! controller type's handle +8), weight (+0x1c), frequency (+0x28), begin key time (+0x2c), last
//! time (+0x34), last scaled time (+0x3c), owner (+0x40), state (+0x44), offset (+0x48), the
//! ease's start and end times (+0x4c, +0x50), the destination frame (+0x54), the partner (+0x58),
//! the current note index (+0x68, 16 bits), the notes (+0x6c) and their count (+0x70, 16 bits); the
//! owner's (`NiControllerManager`) active set (+0x44) and note listener (+0x64). A float is unset
//! at `-FLT_MAX` (compared with the `double` at `010241b0`).
//!
//! At the running thread's precision ([`Real`]), each float the exe stores rounded to a float. The
//! partner's `Update` and `Deactivate` (slot +0x8c) are called by address and through the vtable
//! (kNVSE replaces `Update`, `overridable.tsv`); `FindCorrespondingMorphFrame` (`00a32010`) and the
//! set's `Realloc` (`00a311e0`) stay translated, by address.

use super::transform::unset_at;
use super::{sequence, FAMILY};
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

const ITEM_COUNT: u32 = 0xc;
const ITEMS: u32 = 0x14;
const ITEM_SIZE: u32 = 0x10;
const ITEM_CONTROLLER: u32 = 0x4;
const ID_TAGS: u32 = 0x18;
const ID_TAG_SIZE: u32 = 0x14;
const ID_TAG_CONTROLLER_TYPE: u32 = 0x8;
const WEIGHT: u32 = 0x1c;
const FREQUENCY: u32 = 0x28;
const BEGIN: u32 = 0x2c;
const LAST_TIME: u32 = 0x34;
const LAST_SCALED_TIME: u32 = 0x3c;
const OWNER: u32 = 0x40;
const STATE: u32 = 0x44;
const OFFSET: u32 = 0x48;
const START: u32 = 0x4c;
const END: u32 = 0x50;
const DESTINATION: u32 = 0x54;
const PARTNER: u32 = 0x58;
const NOTE_INDEX: u32 = 0x68;
const NOTES: u32 = 0x6c;
const NOTE_COUNT: u32 = 0x70;
const NOTE_TIME: u32 = 0xc;
const OWNER_ACTIVE: u32 = 0x44;
const OWNER_LISTENER: u32 = 0x64;
/// A controller's interpolated phase (+0x10 of the item's interpolator controller).
const CONTROLLER_PHASE: u32 = 0x10;
/// The empty fixed string's handle (the word at `0109b220`) and the unset float (`01015f5c`).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const UNSET_FLOAT: u32 = 0x0101_5f5c;
/// `Deactivate` (slot +0x8c, `(ease time, transition)`), `Update` (by address: kNVSE's),
/// `FindCorrespondingMorphFrame` and the set's `Realloc`.
const SLOT_DEACTIVATE: u32 = 0x8c;
const SEQUENCE_UPDATE: u32 = 0x00a3_4ba0;
const MORPH_FRAME: u32 = 0x00a3_2010;
const SET_REALLOC: u32 = 0x00a3_11e0;
/// A listener's handlers (+4) and their count (+0xa, 16 bits); a handler's key (+0) and object
/// (+4), whose slot +4 takes the note; a note's key (+8).
const HANDLERS: u32 = 0x4;
const HANDLER_COUNT: u32 = 0xa;
const NOTE_KEY: u32 = 0x8;

/// A float word as `R`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// `a + b` of two float words at precision `R`, as the float stored.
fn sum_of<R: Real>(a: u32, b: u32) -> u32 {
    (R::load(a) + R::load(b)).store()
}

// Typed from 00a328b0
/// `NiControllerSequence::SetPhase` (Xbox PDB; `thiscall(this, phase, update controllers)`): the
/// offset becomes the begin key time plus `phase` (rounded to a float). With `update controllers`
/// not 0, `phase` also goes into the interpolator controller of each item that has one and whose
/// tag's controller type is neither the empty string nor an `NiTransf...` name (`T` at index 2 and
/// `f` at 7); the item count, items and tags are read again for each.
pub fn set_phase(e: &mut Engine, this: Ptr, phase: f32, update_controllers: u8) {
    let s = this.addr();
    let begin = e.mem.u32(s.wrapping_add(BEGIN));
    let sum = if float_precision() {
        sum_of::<f32>(begin, phase.to_bits())
    } else {
        sum_of::<f64>(begin, phase.to_bits())
    };
    if update_controllers != 0 {
        let phase_word = x87_quiet_bits(phase.to_bits());
        let mut i = 0u32;
        while i < e.mem.u32(s.wrapping_add(ITEM_COUNT)) {
            let items = e.mem.u32(s.wrapping_add(ITEMS));
            let tags = e.mem.u32(s.wrapping_add(ID_TAGS));
            let controller = e.mem.u32(
                items
                    .wrapping_add(i.wrapping_mul(ITEM_SIZE))
                    .wrapping_add(ITEM_CONTROLLER),
            );
            if controller != 0 {
                let handle = e.mem.u32(
                    tags.wrapping_add(i.wrapping_mul(ID_TAG_SIZE))
                        .wrapping_add(ID_TAG_CONTROLLER_TYPE),
                );
                // The empty string's handle first (`00a328e9`): its bytes are not read.
                if handle != e.mem.u32(EMPTY_FIXED_STRING)
                    && !(handle != 0
                        && e.mem.u8(handle.wrapping_add(2)) == b'T'
                        && e.mem.u8(handle.wrapping_add(7)) == b'f')
                {
                    e.mem
                        .set_u32(controller.wrapping_add(CONTROLLER_PHASE), phase_word);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    e.mem.set_u32(s.wrapping_add(OFFSET), x87_quiet_bits(sum));
}

// Typed from 00a41410
/// The note listener's announcement (`thiscall(listener, note)`, no name in the engine map): each
/// handler whose key is the note's (+8) gets the note through its object's slot +4; the count is
/// read again after each.
pub fn notify(e: &mut Engine, this: Ptr, note: Ptr) {
    let l = this.addr();
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(l.wrapping_add(HANDLER_COUNT))) {
        let handlers = e.mem.u32(l.wrapping_add(HANDLERS));
        let handler = e.mem.u32(handlers.wrapping_add(i.wrapping_mul(4)));
        if e.mem.u32(handler) == e.mem.u32(note.addr().wrapping_add(NOTE_KEY)) {
            let object = e.mem.u32(handler.wrapping_add(4));
            e.vcall(object, 4, &args![note]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00e7ec00
/// `NiTPrimitiveSet<NiControllerSequence *>::AddUnique` (`thiscall(set, &element)`; the engine map
/// gives this address `NiControllerSequence::SetState`, its caller): the set (elements +0, capacity
/// +4, used +8) is left as it is when it holds the element; otherwise, when full, it grows to twice
/// its capacity (1 when it has none; `NiTSet::Realloc`, `00a311e0`, by address) and the element is
/// appended.
pub fn add_unique(e: &mut Engine, this: Ptr, element: Ptr) {
    let set = this.addr();
    let used = e.mem.u32(set.wrapping_add(8));
    let key = e.mem.u32(element.addr());
    let base = e.mem.u32(set);
    if (0..used).any(|i| e.mem.u32(base.wrapping_add(i.wrapping_mul(4))) == key) {
        return;
    }
    let capacity = e.mem.u32(set.wrapping_add(4));
    if used == capacity {
        let size = if capacity != 0 {
            capacity.wrapping_add(capacity)
        } else {
            1
        };
        e.call(SET_REALLOC, &args![this, size]);
    }
    let used = e.mem.u32(set.wrapping_add(8));
    let key = e.mem.u32(element.addr());
    let base = e.mem.u32(set);
    e.mem.set_u32(base.wrapping_add(used.wrapping_mul(4)), key);
    e.mem.set_u32(set.wrapping_add(8), used.wrapping_add(1));
}

/// The time held at the ease's start time when that is later (the exe stores it over its own time
/// argument, so what follows sees it).
fn hold_at_start<R: Real>(e: &Engine, s: u32, t: &mut R, time_bits: &mut u32) {
    if ld::<R>(e, s.wrapping_add(START)) > *t {
        *time_bits = x87_quiet_bits(e.mem.u32(s.wrapping_add(START)));
        *t = R::load(*time_bits);
    }
}

/// [`controller_sequence_update`] at precision `R`.
fn update_at<R: Real>(e: &mut Engine, this: Ptr, time: f32, update: u8) {
    let s = this.addr();
    let at = |offset: u32| s.wrapping_add(offset);
    let mut state = e.mem.u32(at(STATE));
    if state == 0 {
        e.mem.set_u16(at(NOTE_INDEX), 0xffff);
        return;
    }
    let mut time_bits = x87_quiet_bits(time.to_bits());
    let mut t = R::load(time_bits);
    if unset_at(e, at(OFFSET)) {
        e.mem.set_u32(at(OFFSET), (-t).store());
    }
    if unset_at(e, at(START)) {
        e.mem.set_u32(at(START), t.store());
        let end = (ld::<R>(e, at(END)) + t).store();
        e.mem.set_u32(at(END), end);
    }
    let one = 1.0f32.to_bits();
    let (mut weight_ratio, mut second_ratio) = (one, one);
    match state {
        1 => {
            let last_scaled = x87_quiet_bits(e.mem.u32(at(LAST_SCALED_TIME)));
            e.mem.set_u32(at(START), last_scaled);
        }
        2 | 5 => {
            if ld::<R>(e, at(END)) > t {
                hold_at_start(e, s, &mut t, &mut time_bits);
                let start = ld::<R>(e, at(START));
                let ratio = ((t - start) / (ld::<R>(e, at(END)) - start)).store();
                if state == 2 {
                    weight_ratio = ratio;
                } else {
                    second_ratio = ratio;
                }
            } else {
                if state == 5 && !unset_at(e, at(DESTINATION)) {
                    let offset = (ld::<R>(e, at(DESTINATION)) - t).store();
                    e.mem.set_u32(at(OFFSET), offset);
                    let unset = x87_quiet_bits(e.mem.u32(UNSET_FLOAT));
                    e.mem.set_u32(at(DESTINATION), unset);
                }
                e.mem.set_u32(at(STATE), 1);
                e.mem.set_u32(at(START), 0);
            }
        }
        3 | 4 | 6 => {
            if state == 6 {
                let partner = e.mem.u32(at(PARTNER));
                let shifted = (t + ld::<R>(e, at(OFFSET))).store();
                let frame = e.call(MORPH_FRAME, &args![partner, s, shifted]).f64();
                let frame = to_float(frame).to_bits();
                let partner = e.mem.u32(at(PARTNER));
                second_ratio =
                    (R::load(frame) / ld::<R>(e, partner.wrapping_add(FREQUENCY))).store();
                let offset = (R::load(second_ratio) - t).store();
                e.mem.set_u32(partner.wrapping_add(OFFSET), offset);
                let was_inactive = e.mem.u32(at(STATE)) == 0;
                e.mem.set_u32(at(STATE), 4);
                if was_inactive {
                    let set = e.mem.u32(at(OWNER)).wrapping_add(OWNER_ACTIVE);
                    e.with_stack(4, |e, local| {
                        e.mem.set_u32(local.addr(), s);
                        typed_call!(FAMILY, 0x00e7_ec00, add_unique(e, Ptr::new(set), local));
                    });
                }
                state = 4;
            }
            if ld::<R>(e, at(END)) > t {
                hold_at_start(e, s, &mut t, &mut time_bits);
                let end = ld::<R>(e, at(END));
                let ratio = ((end - t) / (end - ld::<R>(e, at(START)))).store();
                if state == 3 {
                    weight_ratio = ratio;
                } else {
                    second_ratio = ratio;
                }
            } else {
                e.vcall(s, SLOT_DEACTIVATE, &args![0u32, u32::from(state == 4)]);
                return;
            }
        }
        _ => {}
    }
    let last_scaled_before = x87_quiet_bits(e.mem.u32(at(LAST_SCALED_TIME)));
    if update == 0 {
        return;
    }
    let target = if !unset_at(e, at(DESTINATION)) {
        x87_quiet_bits(e.mem.u32(at(DESTINATION)))
    } else {
        let partner = e.mem.u32(at(PARTNER));
        if partner == 0 {
            (t + ld::<R>(e, at(OFFSET))).store()
        } else {
            let behind = ld::<R>(e, partner.wrapping_add(OFFSET)) + t;
            if ld::<R>(e, partner.wrapping_add(LAST_TIME)) != behind {
                e.call(SEQUENCE_UPDATE, &args![partner, t.store(), 0u32]);
                t = R::load(time_bits);
            }
            let partner = e.mem.u32(at(PARTNER));
            let shifted = (t + ld::<R>(e, partner.wrapping_add(OFFSET))).store();
            let frame = e.call(MORPH_FRAME, &args![s, partner, shifted]).f64();
            let frame = to_float(frame).to_bits();
            (R::load(frame) / ld::<R>(e, at(FREQUENCY))).store()
        }
    };
    let scaled = typed_call!(
        FAMILY,
        0x00a3_0970,
        sequence::compute_scaled_time(e, this, f32::from_bits(target), true)
    );
    let first = (ld::<R>(e, at(WEIGHT)) * R::load(second_ratio)).store();
    typed_call!(
        FAMILY,
        0x00a3_2290,
        sequence::set_interps_weight_and_time(
            e,
            this,
            f32::from_bits(first),
            f32::from_bits(x87_quiet_bits(weight_ratio)),
            scaled
        )
    );
    if e.mem.u32(at(NOTES)) == 0 {
        return;
    }
    if f32::from_bits(e.mem.u32(at(LAST_SCALED_TIME))) < f32::from_bits(last_scaled_before) {
        e.mem.set_u16(at(NOTE_INDEX), 0xffff);
    }
    let mut index = e.mem.u16(at(NOTE_INDEX)).wrapping_add(1);
    loop {
        let i = i32::from(index as i16);
        if i >= i32::from(e.mem.u16(at(NOTE_COUNT))) {
            break;
        }
        let slot = e
            .mem
            .u32(at(NOTES))
            .wrapping_add((i as u32).wrapping_mul(4));
        let note = e.mem.u32(slot);
        let note_time = f32::from_bits(e.mem.u32(note.wrapping_add(NOTE_TIME)));
        // Not past the note (a NaN on either side stops too).
        if f32::from_bits(target).partial_cmp(&note_time) != Some(core::cmp::Ordering::Greater) {
            break;
        }
        let owner = e.mem.u32(at(OWNER));
        e.mem.set_u16(at(NOTE_INDEX), index);
        let note = e.mem.u32(slot);
        let listener = e.mem.u32(owner.wrapping_add(OWNER_LISTENER));
        typed_call!(
            FAMILY,
            0x00a4_1410,
            notify(e, Ptr::new(listener), Ptr::new(note))
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 00a34ba0
/// `NiControllerSequence::Update` (Xbox PDB; `thiscall(this, time, update)`, the flag the byte of
/// its word): inactive (state 0), only the current note index becomes -1. An unset offset becomes
/// `-time`; an unset ease start becomes `time` and the ease end gains it. Two ratios start at 1 (the
/// weight's ease and the transition's). Animating (1) takes the last scaled time as the ease start.
/// Easing in (2) and a transition's destination (5) take `(time - start) / (end - start)` with the
/// time held at the start or later, while the end is after the time; else the state becomes 1 and
/// the start 0 (for 5, a set destination frame becomes the offset, frame minus time, and is unset).
/// Easing out (3) and a transition's source (4) take `(end - time) / (end - start)` likewise, else
/// `Deactivate` (slot +0x8c) with 0 and whether it was a source, and nothing more. A morph's source
/// (6) takes the partner's corresponding frame (`FindCorrespondingMorphFrame` of `time + offset`)
/// over the partner's frequency as the transition's ratio, sets the partner's offset to that minus
/// the time, adds itself to the owner's active set when it was inactive, and goes on as 4. With
/// `update` the time for the frame is the destination frame when set, else `time + offset`, or with
/// a partner (updated first, by address, when its last time is not its offset plus the time) the
/// corresponding frame of `time` plus the partner's offset over the frequency; its scaled time
/// (`ComputeScaledTime`, updating) and the weight times the transition's ratio, the weight's ratio
/// go to the blend interpolators (`SetInterpsWeightAndTime`). Then each note after the current one
/// whose time the frame's time passed is announced to the owner's listener and becomes the current
/// one; a last scaled time that went back starts them again.
pub fn controller_sequence_update(e: &mut Engine, this: Ptr, time: f32, update: u8) {
    if float_precision() {
        update_at::<f32>(e, this, time, update);
    } else {
        update_at::<f64>(e, this, time, update);
    }
}
