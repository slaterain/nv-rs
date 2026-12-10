//! `fallout shared/havok/focollisionlistener`: `FOCollisionListener`, the contact listener
//! that plays impact sounds and queues collision damage, with the damage record it queues and
//! the `hkpContactListener` bases' destructors.
//!
//! **Threads.** Main (contacts come from the Havok step, the records are handled on main):
//! `Threads::Main`. **Floats.** Main-thread code: plain `f32`, with the x87 chains the
//! translation keeps in the x87 (`x87_load32`, `x87_store32`), since the exe compares extended
//! values at the thread's precision; single operations on two floats are the same at either
//! precision.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The sound level of a sound property object: the unnamed getter at `00577bf0` that
/// `00624050` calls on the member.
const PROPERTY_SOUND_LEVEL: u32 = 0x0057_7bf0;

/// `hkpContactListener`'s vtable (its RTTI name).
const CONTACT_LISTENER_VTABLE: u32 = 0x0104_dd7c;
/// `004b59f0`, `004b5a20`, `0044ddc0`, `0056f930`
/// (`TESObjectREFR::FindReferenceFor3D`, engine map): the steps from a
/// collision body to the reference it belongs to; `004b5a80` gives the
/// body's object.
const BODY_FROM_ENTITY: u32 = 0x004b_59f0;
const BODY_NODE: u32 = 0x004b_5a20;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const BODY_OBJECT: u32 = 0x004b_5a80;
/// Settings: `fMinSoundVel:Audio` (read through `00450410`) and
/// `fPhysicsDamageSpeedMin` (through `00403e20`).
const F_MIN_SOUND_VEL: u32 = 0x011c_c270;
const F_PHYSICS_DAMAGE_SPEED_MIN: u32 = 0x011c_e75c;
/// Constants: `1.0` (`double`), `0.0` (`double`) and the `float`s the
/// listener uses when a value is missing or as a damage amount.
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
const DEFAULT_SOUND_LEVEL: u32 = 0x0101_7870;
const DEFAULT_MASS: u32 = 0x0102_2958;
const PLAYER_DAMAGE: u32 = 0x0102_918c;
/// The player character (`PlayerCharacter *`).
const PLAYER: u32 = 0x011d_ea3c;
/// The free (`00401030`, cdecl, one word).
const FREE: u32 = 0x0040_1030;
/// The destructor bodies of the `hkpContactListener` base (`006234f0`) and
/// of the next base (`006234d0`), not this task's.
const CONTACT_LISTENER_DESTRUCTOR: u32 = 0x0062_34f0;
const LISTENER_BASE_DESTRUCTOR: u32 = 0x0062_34d0;
/// `FOCollisionListener`'s vtable (RTTI `.?AVFOCollisionListener@@`).
const LISTENER_VTABLE: u32 = 0x0104_dd38;
/// The word the destructor clears (`011cc224`).
const LISTENER_WORD: u32 = 0x011c_c224;
/// `0063f7b0` (`ECX` the list): removes the list's first item;
/// `0046ffb0` (`ECX`): the list's destructor.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
/// The damage record's members: the `NiPointer` constructor (`00633c90`)
/// and destructor (`0045cec0`), the `NiPointer` assignment (`0066b0d0`)
/// and the cause pointer at +8 (`0042f730` constructor, `0042f760`
/// destructor, `NiPointer<ActorCause>::operator=` `0042f780`).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const CAUSE_CONSTRUCT: u32 = 0x0042_f730;
const CAUSE_DESTRUCT: u32 = 0x0042_f760;
const CAUSE_ASSIGN: u32 = 0x0042_f780;

// Typed from 00623510
/// `hkpContactListener` scalar deleting destructor (engine map; `RET 4`):
/// the body (`006234f0`), then the free when bit 0 is set. Returns `this`.
pub fn hkp_contact_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(CONTACT_LISTENER_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00623540
/// The listener base's scalar deleting destructor (`RET 4`; the engine map
/// has no name): the body (`006234d0`), then the free when bit 0 is set.
/// Returns `this`.
pub fn listener_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(LISTENER_BASE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00623570
/// The `hkpContactListener` base's constructor: stores its vtable
/// (`0104dd7c`) and returns `this`.
pub fn contact_listener_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), CONTACT_LISTENER_VTABLE);
    this
}

// Typed from 00623590
/// `FOCollisionListener` scalar deleting destructor (engine map; `RET 4`):
/// [`fo_collision_listener_destructor`], then the free when bit 0 is set.
/// Returns `this`.
pub fn fo_collision_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x0062_35c0,
        fo_collision_listener_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 006235c0
/// The `FOCollisionListener` destructor body (`ECX`; the engine map has no
/// name): its vtable (`0104dd38`), the word at `011cc224` cleared, the
/// queued records deleted ([`clear_records`]), the list at +4 destroyed
/// (`0046ffb0`) and the base's body (`006234d0`). The FS:[0] exception frame
/// is not modelled.
pub fn fo_collision_listener_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    e.set_global(LISTENER_WORD, 0u32);
    typed_call!(FAMILY, 0x0062_3c50, clear_records(e, this));
    e.call(LIST_DESTRUCT, &args![this.addr().wrapping_add(4)]);
    e.call(LISTENER_BASE_DESTRUCTOR, &args![this]);
}

// Typed from 00623640
/// Works off the queued collision damage in the `BSSimpleList` at `+4`:
/// takes each record off the list (`0063f7b0`); a record with a body and a
/// positive amount (`+4`) finds its reference (`bhkCharacterProxy`'s
/// operator `004ae750`, `004b5a20`, `0044ddc0`,
/// `TESObjectREFR::FindReferenceFor3D`), tells it about the cause (its
/// vtable +0x164 with the record's `+8` object) and applies the amount:
/// directly (vtable +0x144 with the amount and 0) unless `008c7aa0` says
/// to queue it with the task queue (`0087af50` on the queue from
/// `004537b0`, with the reference, the amount and 0). A reference that is
/// flagged (`00477ba0`) and whose cause is the player gets the player's
/// `00963eb0` (10, the `float` at `0102918c`, 0). Each record is then
/// deleted (`00623820` with flag 1).
pub fn process_damage_queue(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(4);
    // The code tests the (unchanging) list address for null before every
    // round.
    if list == 0 {
        return;
    }
    loop {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let record = e.mem.u32(slot);
        e.call(LIST_REMOVE_HEAD, &args![list]);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, record)) != 0
            && x87_load32(e.mem.u32(record.wrapping_add(4))) > e.global::<f64>(ZERO)
        {
            let proxy = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, record));
            let entity = e.call(0x004a_e750, &args![proxy]).u32();
            let node = if entity != 0 {
                e.call(BODY_NODE, &args![entity]).u32()
            } else {
                0
            };
            let object = if node != 0 {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node))
            } else {
                0
            };
            let reference = if object != 0 {
                e.call(FIND_REFERENCE_FOR_3D, &args![object]).u32()
            } else {
                0
            };
            if reference != 0 {
                let cause = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, record.wrapping_add(8))
                );
                e.vcall(reference, 0x164, &args![cause]);
                let amount = x87_quiet_bits(e.mem.u32(record.wrapping_add(4)));
                if e.call(0x008c_7aa0, &[]).u8() == 0 {
                    e.vcall(reference, 0x144, &args![amount, 0u32]);
                } else {
                    let queue = e.call(0x0045_37b0, &[]).u32();
                    e.call(0x0087_af50, &args![queue, reference, amount, 0u32]);
                }
                if e.call(0x0047_7ba0, &args![reference]).u8() != 0
                    && typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, record.wrapping_add(8))
                    ) != 0
                {
                    let cause = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, record.wrapping_add(8))
                    );
                    let cause_object =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cause));
                    let player: u32 = e.global(PLAYER);
                    if cause_object == player {
                        let damage = x87_quiet_bits(e.mem.u32(PLAYER_DAMAGE));
                        e.call(0x0096_3eb0, &args![player, 0xau32, damage, 0u32]);
                    }
                }
            }
        }
        if record != 0 {
            typed_call!(
                FAMILY,
                0x0062_3820,
                damage_record_scalar_deleting_destructor(e, Ptr::new(record), 1)
            );
        }
    }
}

// Typed from 00623820
/// The damage record's scalar deleting destructor (`RET 4`; the engine map
/// has no name): [`damage_record_destructor`], then the free when bit 0 is
/// set. Returns `this`.
pub fn damage_record_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_3850, damage_record_destructor(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00623850
/// The damage record's destructor body (`ECX`; the engine map has no
/// name): the cause pointer at +8 (`0042f760`), then the `NiPointer` at +0
/// (`0045cec0`). The FS:[0] exception frame is not modelled.
pub fn damage_record_destructor(e: &mut Engine, this: Ptr) {
    e.call(CAUSE_DESTRUCT, &args![this.addr().wrapping_add(8)]);
    e.call(POINTER_DESTRUCT, &args![this]);
}

/// One direction of [`contact_damage`]: queues damage for `target` when it is a
/// live, unflagged reference (`00452370`, `00477ba0`) that isn't excluded
/// (its vtable +0x224, and the other side's) and the impact (from the other
/// body's mass, `004b4ea0`, or the `float` at `01022958` for a zero mass,
/// with the speed, through `0062be90`) is positive: a 0x0C-byte record
/// (`00623bd0`) holding the body's object (`004b5a80`), the amount and the
/// other side's cause (its vtable +0x168), added to the list at `+4`
/// (`005ae3d0`).
fn queue_damage(
    e: &mut Engine,
    this: Ptr,
    speed: u32,
    target: u32,
    other: u32,
    mass_body: u32,
    object_body: u32,
) {
    if target == 0
        || e.call(0x0045_2370, &args![target]).u8() == 0
        || e.call(0x0047_7ba0, &args![target]).u8() != 0
        || e.vcall(target, 0x224, &[]).u8() != 0
    {
        return;
    }
    if other != 0 && e.vcall(other, 0x224, &[]).u8() != 0 {
        return;
    }
    let mut mass = x87_store32(e.call(0x004b_4ea0, &args![mass_body]).st0);
    if x87_load32(mass) == e.global::<f64>(ZERO) {
        mass = x87_quiet_bits(e.mem.u32(DEFAULT_MASS));
    }
    let amount = x87_store32(
        e.call(
            0x0062_be90,
            &args![x87_quiet_bits(mass), x87_quiet_bits(speed)],
        )
        .st0,
    );
    if x87_load32(amount) <= e.global::<f64>(ZERO) || x87_load32(amount).is_nan() {
        return;
    }
    let block = e.call(0x0040_1000, &args![0xcu32]).u32();
    let record = if block != 0 {
        typed_call!(
            FAMILY,
            0x0062_3bd0,
            damage_record_construct(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    let object = e.call(BODY_OBJECT, &args![object_body]).u32();
    e.call(0x0066_b0d0, &args![record, object]);
    e.mem
        .set_u32(record.wrapping_add(4), x87_quiet_bits(amount));
    let cause = if other != 0 {
        e.vcall(other, 0x168, &[]).u32()
    } else {
        0
    };
    e.call(0x0042_f780, &args![record.wrapping_add(8), cause]);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), record);
        e.call(0x005a_e3d0, &args![this.addr().wrapping_add(4), local]);
    });
}

// Typed from 006238b0
/// Queues collision damage for both sides of a contact: the impact speed
/// (`00408820` on `speed`) must reach `fPhysicsDamageSpeedMin` (a NaN
/// passes); then the first reference takes damage weighed by the second
/// body's mass, and the second by the first's (see `queue_damage`). The
/// compiler's exception-unwinding frame (FS:[0]) is not modelled.
pub fn contact_damage(
    e: &mut Engine,
    this: Ptr,
    speed: f32,
    first_body: u32,
    second_body: u32,
    first: u32,
    second: u32,
) {
    let speed = x87_store32(
        e.call(0x0040_8820, &args![x87_quiet_bits(speed.to_bits())])
            .st0,
    );
    let minimum = e
        .call(0x0040_3e20, &args![F_PHYSICS_DAMAGE_SPEED_MIN])
        .u32();
    let minimum = x87_load32(e.mem.u32(minimum));
    if minimum > x87_load32(speed) {
        return;
    }
    queue_damage(e, this, speed, first, second, second_body, first_body);
    queue_damage(e, this, speed, second, first, first_body, second_body);
}

// Typed from 00623bd0
/// The damage record's constructor (`ECX`; the engine map has no name):
/// the `NiPointer` at +0 and the cause pointer at +8 made empty
/// (`00633c90`, `0042f730` with 0), the `NiPointer` assigned 0
/// (`0066b0d0`), the `float` at +4 0.0 and the cause assigned 0
/// (`0042f780`). Returns `this`. The FS:[0] exception frame is not
/// modelled.
pub fn damage_record_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(POINTER_CONSTRUCT, &args![this, 0u32]);
    e.call(CAUSE_CONSTRUCT, &args![base.wrapping_add(8), 0u32]);
    e.call(POINTER_ASSIGN, &args![this, 0u32]);
    e.mem.set_u32(base.wrapping_add(4), 0.0f32.to_bits());
    e.call(CAUSE_ASSIGN, &args![base.wrapping_add(8), 0u32]);
    this
}

// Typed from 00623c50
/// Empties the listener's record list (+4; `ECX`; the engine map has no
/// name): while the list is not empty (`008256d0`), its first item
/// (`006815c0`'s word) is deleted ([`damage_record_scalar_deleting_destructor`]
/// with 1) when there is one, and the head removed (`0063f7b0`).
pub fn clear_records(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(4);
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(node);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x0062_3820,
                damage_record_scalar_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
        e.call(LIST_REMOVE_HEAD, &args![list]);
    }
}

/// The reference a collision entity belongs to: `004b59f0` on it, then
/// `004b5a20`, `0044ddc0` and `TESObjectREFR::FindReferenceFor3D`, each
/// only on a non-null result. Returns the body (`004b59f0`'s result) and
/// the reference.
fn entity_reference(e: &mut Engine, entity: u32) -> (u32, u32) {
    let body = e.call(BODY_FROM_ENTITY, &args![entity]).u32();
    let node = if body != 0 {
        e.call(BODY_NODE, &args![body]).u32()
    } else {
        0
    };
    let object = if node != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node))
    } else {
        0
    };
    let reference = if object != 0 {
        e.call(FIND_REFERENCE_FOR_3D, &args![object]).u32()
    } else {
        0
    };
    (body, reference)
}

// Typed from 00623cb0
/// `FOCollisionListener::contactPointAddedCallback` (Xbox PDB, engine map):
/// skips events with a word at `+0x20`. The approach speed (`+0x1C`
/// through `004587d0` and `00408820`) at least `fMinSoundVel:Audio` and 1
/// plays a collision sound (`ImpactMixer::PlayCollisionSound` on a 0x24-byte
/// record: `0x0C` bytes set up by `006240d0` and `00458620` from the
/// contact point `+0x10`, the speed, the sound level from the property
/// `+0x18` (`fn_00624050`) or the `float` at `01017870`, each body's
/// material (`0062b150`), their product of `material + 1`, and each side's
/// object for single-body entities), unless both entities' roots
/// (`00624020`) are of the same type (`004a3a20` on `008c71b0` of
/// `0043b540`) that `00624070` excludes, or one side is excluded with
/// `006240b0` giving 0x11. In every case it then queues the collision
/// damage (`contact_damage`) and offers the event to both references
/// (`offer_contact`).
pub fn contact_point_added(e: &mut Engine, this: Ptr, event: Ptr) {
    let event = event.addr();
    if e.mem.u32(event.wrapping_add(0x20)) != 0 {
        return;
    }
    e.with_stack(0x24, |e, sound| {
        // The 0x24 bytes at [EBP-0x24]: the sound record.
        let sound = sound.addr();
        e.call(0x0062_40d0, &args![sound]);
        let approach = x87_quiet_bits(e.mem.u32(event.wrapping_add(0x1c)));
        let scaled = x87_store32(e.call(0x0045_87d0, &args![approach]).st0);
        let speed = x87_store32(e.call(0x0040_8820, &args![scaled]).st0);
        e.mem.set_u32(sound.wrapping_add(0xc), speed);
        let first_entity = e.mem.u32(event);
        let first_root = e.call(0x0062_4020, &args![first_entity]).u32();
        let second_entity = e.mem.u32(event.wrapping_add(4));
        let second_root = e.call(0x0062_4020, &args![second_entity]).u32();
        let minimum = e.call(0x0045_0410, &args![F_MIN_SOUND_VEL]).st0;
        let speed = x87_load32(e.mem.u32(sound.wrapping_add(0xc)));
        let loud_enough = speed >= minimum && speed >= e.global::<f64>(ONE);
        let mut play = loud_enough;
        if loud_enough && first_root != 0 && second_root != 0 {
            play = e.with_stack(8, |e, flags| {
                let (first_flags, second_flags) = (flags.addr(), flags.addr().wrapping_add(4));
                let kind = e.call(0x0043_b540, &args![first_root]).u32();
                e.call(0x008c_71b0, &args![first_flags, kind]);
                let kind = e.call(0x0043_b540, &args![second_root]).u32();
                e.call(0x008c_71b0, &args![second_flags, kind]);
                let first_kind = e.call(0x004a_3a20, &args![first_flags]).u32();
                let second_kind = e.call(0x004a_3a20, &args![second_flags]).u32();
                if first_kind == second_kind {
                    e.call(0x0062_4070, &args![first_flags]).u8() == 0
                } else if e.call(0x0062_4070, &args![first_flags]).u8() != 0 {
                    e.call(0x0062_40b0, &args![first_flags]).u32() != 0x11
                } else if e.call(0x0062_4070, &args![second_flags]).u8() != 0 {
                    e.call(0x0062_40b0, &args![second_flags]).u32() != 0x11
                } else {
                    true
                }
            });
            if !play {
                // The exe returns here, skipping the damage and the offers.
                return;
            }
        }
        if play {
            let point = e.mem.u32(event.wrapping_add(0x10));
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            e.call(0x0045_8620, &args![sound, point]);
            let property = e.mem.u32(event.wrapping_add(0x18));
            let level = if property != 0 {
                let level = typed_call!(
                    FAMILY,
                    0x0062_4050,
                    impact_sound_level(e, Ptr::new(property.wrapping_add(8)))
                );
                x87_store32(f64::from(level))
            } else {
                x87_quiet_bits(e.mem.u32(DEFAULT_SOUND_LEVEL))
            };
            e.mem
                .set_u32(sound.wrapping_add(0x10), x87_quiet_bits(level));
            let first_entity = e.mem.u32(event);
            let first_material = e.call(0x0062_b150, &args![first_entity, sound]).u8();
            e.mem.set_u8(sound.wrapping_add(0x14), first_material);
            let second_entity = e.mem.u32(event.wrapping_add(4));
            let second_material = e.call(0x0062_b150, &args![second_entity, sound]).u8();
            e.mem.set_u8(sound.wrapping_add(0x15), second_material);
            e.mem.set_u32(sound.wrapping_add(0x1c), 0);
            e.mem.set_u32(sound.wrapping_add(0x20), 0);
            for (root, offset) in [(first_root, 0x1c), (second_root, 0x20)] {
                if root != 0 && e.call(0x004b_5980, &args![root]).u32() == 1 {
                    let body = e.call(BODY_FROM_ENTITY, &args![root]).u32();
                    if body != 0 {
                        let object = e.call(BODY_OBJECT, &args![body]).u32();
                        e.mem.set_u32(sound.wrapping_add(offset), object);
                    }
                }
            }
            let first = (i32::from(e.mem.u8(sound.wrapping_add(0x14)) as i8)).wrapping_add(1);
            let second = (i32::from(e.mem.u8(sound.wrapping_add(0x15)) as i8)).wrapping_add(1);
            e.mem
                .set_u32(sound.wrapping_add(0x18), first.wrapping_mul(second) as u32);
            e.call(0x0083_7550, &args![sound]);
        }
        let (first_body, first) = entity_reference(e, first_root);
        let (second_body, second) = entity_reference(e, second_root);
        let approach = x87_quiet_bits(e.mem.u32(event.wrapping_add(0x1c)));
        typed_call!(
            FAMILY,
            0x0062_38b0,
            contact_damage(
                e,
                this,
                f32::from_bits(approach),
                first_body,
                second_body,
                first,
                second
            )
        );
        typed_call!(
            FAMILY,
            0x0062_40f0,
            offer_contact(e, this, first, Ptr::new(event))
        );
        typed_call!(
            FAMILY,
            0x0062_40f0,
            offer_contact(e, this, second, Ptr::new(event))
        );
    });
}

// Typed from 00624050
/// Thin wrapper: calls `00577bf0` with `ECX` = `this + 0x4` and passes on its `float` result
/// (`ST0`).
pub fn impact_sound_level(e: &mut Engine, this: Ptr) -> f32 {
    e.call(PROPERTY_SOUND_LEVEL, &args![this.byte_add(4)]).f32()
}

// Typed from 006240f0
/// Offers a contact event to a reference: one that answers its vtable
/// +0x224 and whose +0x304 gives 3 gets `009b4950` with the event.
pub fn offer_contact(e: &mut Engine, _this: Ptr, reference: u32, event: Ptr) {
    if reference != 0
        && e.vcall(reference, 0x224, &[]).u8() != 0
        && e.vcall(reference, 0x304, &[]).u32() == 3
    {
        e.call(0x009b_4950, &args![reference, event]);
    }
}
