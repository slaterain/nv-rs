//! The special idles of an `Animation` (the `spAnimIdle`, `spAnimIdleQueued` and two
//! free-when-inactive `AnimIdle` pointers): queuing a new idle for an idle form (the door and
//! furniture idles the AI and the scripts ask for), replacing the current one when its model has
//! loaded, starting the loaded idle on the actor (its group played in the idle's section, the
//! replay delay queued), the playing and done tests, freeing an idle (blending its section out
//! or forgetting its sequence, then parking it or freeing it), and the three "working" tests the
//! AI threads ask while a special idle is up.

use super::helpers::{
    group_kind, held_at_8, idle_in, idle_state, low_16, object_name, pointer_get, with_scope_guard,
    word_at_14, word_at_2c, AnimIdle, Animation,
};
use super::idle::{anim_idle_constructor, idle_begin, idle_detach};
use super::FAMILY;
use crate::ai;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The virtual slot a process sets the idle form with (+0x390).
const SLOT_PROCESS_SET_IDLE: u32 = 0x390;
/// `NiMemObject::operator new` (`00aa13e0`, the crt family's) and the idle's size.
const IDLE_SIZE: u32 = 0x38;
/// `NiPointer`'s constructor, set, copy and release (`00633c90` this family's, `0066b0d0` the
/// scene family's, `006e5cc0`, `0045cec0` the dispatch family's).
/// The game loader's pointer (`0x011ddf38`), whose object's bit 1 of `+0x244` the
/// replace reads (`0042ce10`).
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
/// `Animation::AddAnimation` (`00490500`), `PlayGroup` (`00494740`), the idle's sequence
/// (`00490e40`), the group byte speed (`00495520`), the sequence to group (`0048f7f0`) — not
/// native.
const ANIMATION_ADD_ANIMATION: u32 = 0x0049_0500;
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
const IDLE_SEQUENCE: u32 = 0x0049_0e40;
/// The anim group's id (`0047d3b0`) and the idle form's byte and word (`005ff770`,
/// `004d8a00`).
const IDLE_FORM_BYTE: u32 = 0x005f_f770;
const IDLE_FORM_WORD: u32 = 0x004d_8a00;
/// The idle form an idle plays (`0055b980`) and the idle's actor set (`008d7dc0`).
const IDLE_SET_ACTOR: u32 = 0x008d_7dc0;
/// The idle's play type (`0084e3a0`, a leaf) and the word the idle's state is set with
/// (`00403550`).
/// The sequence state (`008041a0`) and the controller manager's remove (`00a2ec50`).
/// The node test `00822510` (whether a node takes an object) of the last movement sequence.
/// The replay delay list's append (`00905820`; the save loader uses the head add `005ae3d0`),
/// `operator new` (`00401000`, the crt family's) and the list node's 8 bytes.
const SIMPLE_LIST_PUSH_BACK: u32 = 0x0090_5820;
/// The anim action set (`008a73e0`).
const ACTOR_SET_ANIM_ACTION: u32 = 0x008a_73e0;
/// The log (`005b5e40`) and the two "just started" strings.
const LOG: u32 = 0x005b_5e40;
const LOG_QUEUE_JUST_STARTED: u32 = 0x0101_dd28;
const LOG_IDLE_FREE_JUST_STARTED: u32 = 0x0101_dd78;
/// The map's operations (this family's `0049c390` and `0049c250`'s remove is the pathing
/// family's obstacle cutter) and the animation's blend out, clear, special idle frees (this
/// family's).
/// The VATS object (`011f2250`), read through the leaf `0044ddc0`.
const VATS_OBJECT: u32 = 0x011f_2250;

// Typed from 00497ca0
/// `Animation::SpecialIdleQueue` (Xbox PDB): queues the idle form `idle_form` in `section`.
/// When an idle is already queued (+0x124): section 0x14 maps to slot 1 and 0x15 to slot 4; a
/// sequence in state 2 or 5 that just started is logged and given up on, otherwise the slot
/// blends out; then the queued idle moves into the first free `spAnimIdleFreeWhenInactiveA`
/// entry, or is freed (`AnimIdleFree`) when both are taken. Then builds the new idle (play
/// type 1, no `load_kf` flag) and stores it in `spAnimIdle`. The compiler's exception frame is
/// not translated.
pub fn special_idle_queue(e: &mut Engine, this: Ptr<Animation>, idle_form: Ptr, section: u32) {
    let a = this.addr();
    with_scope_guard(e, 0x125d, |e| {
        let current_field = a + Animation::spAnimIdle.off;
        if pointer_get(e, current_field) != 0 {
            let idle = idle_in(e, this, Animation::spAnimIdle.off);
            let mut slot = word_at_14(e, idle.addr()) as i32;
            if slot == 0x14 {
                slot = 1;
            } else if slot == 0x15 {
                slot = 4;
            }
            let idle = idle_in(e, this, Animation::spAnimIdle.off);
            if e.call(IDLE_SEQUENCE, &args![idle]).u32() != 0 {
                let idle = idle_in(e, this, Animation::spAnimIdle.off);
                let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                if e.mem
                    .u32(super::helpers::current_sequence_at(this, slot as u32))
                    == sequence
                {
                    let idle = idle_in(e, this, Animation::spAnimIdle.off);
                    let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                    let state = typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        ai::actor_frame::generic_location(e, Ptr::new(sequence))
                    );
                    if state == 2 || state == 5 {
                        let idle = idle_in(e, this, Animation::spAnimIdle.off);
                        let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                        let name = object_name(e, sequence);
                        e.call(LOG, &args![LOG_QUEUE_JUST_STARTED, name]);
                        return false;
                    }
                    let idle = idle_in(e, this, Animation::spAnimIdle.off);
                    let section_of_idle = word_at_14(e, idle.addr());
                    typed_call!(
                        FAMILY,
                        0x0049_94f0,
                        super::clear::blend_out(e, this, section_of_idle as i32, 0u8)
                    );
                }
            }
            let first = a + Animation::spAnimIdleFreeWhenInactiveA.off;
            if pointer_get(e, first) == 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_5cc0,
                    crate::ai::movement::ni_pointer_assign(
                        e,
                        Ptr::new(first),
                        Ptr::new(current_field)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(e, Ptr::new(current_field), Ptr::new(0))
                );
            } else if pointer_get(e, first + 4) == 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_5cc0,
                    crate::ai::movement::ni_pointer_assign(
                        e,
                        Ptr::new(first + 4),
                        Ptr::new(current_field)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(e, Ptr::new(current_field), Ptr::new(0))
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x0049_8670,
                    anim_idle_free(e, this, Ptr::new(current_field))
                );
            }
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, IDLE_SIZE)
        );
        let mut idle = Ptr::<AnimIdle>::NULL;
        if block != 0 {
            let actor = e.get(this, Animation::pActorRef);
            idle = typed_call!(
                FAMILY,
                0x0049_65d0,
                anim_idle_constructor(
                    e,
                    Ptr::new(block),
                    idle_form,
                    section,
                    1,
                    actor,
                    0,
                    Ptr::NULL,
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(a + Animation::spAnimIdle.off),
                Ptr::new(idle.addr())
            )
        );
        true
    });
}

// Typed from 00497f20
/// Builds an idle for `idle_form` and `actor` in `section` as the animation's queued idle
/// (+0x128) with the play type `play_type`, forced to 3 for the sections 0, 1 and 0x14. Hands
/// the idle form to the actor's process (virtual slot 0x390) and runs `00498290` on the
/// animation. The compiler's exception frame is not translated.
pub fn idle_queue_for_process(
    e: &mut Engine,
    this: Ptr<Animation>,
    idle_form: Ptr,
    actor: Ptr,
    section: i32,
    play_type: u32,
) {
    with_scope_guard(e, 0x129d, |e| {
        let mut play_type = play_type;
        if section >= 0 && (section <= 1 || section == 0x14) {
            play_type = 3;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, IDLE_SIZE)
        );
        let mut idle = Ptr::<AnimIdle>::NULL;
        if block != 0 {
            idle = typed_call!(
                FAMILY,
                0x0049_65d0,
                anim_idle_constructor(
                    e,
                    Ptr::new(block),
                    idle_form,
                    section as u32,
                    play_type,
                    actor,
                    0,
                    Ptr::new(this.addr()),
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(this.addr() + Animation::spAnimIdleQueued.off),
                Ptr::new(idle.addr()),
            )
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, SLOT_PROCESS_SET_IDLE, &args![idle_form]);
        typed_call!(FAMILY, 0x0049_8290, idle_start(e, this));
    });
}

// Typed from 00498030
/// `Animation::SpecialIdleReplace` (Xbox PDB): builds an idle for `idle_form` and `actor` in
/// `section` (play type 0) and stores it as the queued idle (`spAnimIdleQueued`, +0x128). While
/// the flag object `FLAG_OBJECT_GLOBAL` says so (`0042ce10`) the idle is built without an
/// animation and with the `load_kf` flag set, otherwise it is built for this animation without
/// it. Then runs [`special_idle_replace_ov2`]. The scope guard of source line 0x12bd is kept;
/// the compiler's exception frame is not translated.
pub fn special_idle_replace(
    e: &mut Engine,
    this: Ptr<Animation>,
    idle_form: Ptr,
    actor: Ptr,
    section: u32,
) {
    with_scope_guard(e, 0x12bd, |e| {
        let flag_object: u32 = e.global(GAME_LOADER_POINTER);
        let (load_kf, animation) = if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, flag_object)
        ) {
            (1u8, Ptr::NULL)
        } else {
            (0u8, Ptr::new(this.addr()))
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, IDLE_SIZE)
        );
        let mut idle = Ptr::<AnimIdle>::NULL;
        if block != 0 {
            idle = typed_call!(
                FAMILY,
                0x0049_65d0,
                anim_idle_constructor(
                    e,
                    Ptr::new(block),
                    idle_form,
                    section,
                    0,
                    actor,
                    load_kf,
                    animation,
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(this.addr() + Animation::spAnimIdleQueued.off),
                Ptr::new(idle.addr())
            )
        );
        typed_call!(FAMILY, 0x0049_8170, special_idle_replace_ov2(e, this));
    });
}

// Typed from 00498170
/// `Animation::SpecialIdleReplace_ov2` (Xbox PDB): when the queued idle (+0x128) is loaded
/// (state 1), adds its KF model to the animation (`AddAnimation(model, 0)`); if that worked,
/// drops the queued idle and answers true, otherwise false.
pub fn special_idle_replace_ov2(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let queued = Animation::spAnimIdleQueued.off;
    if idle_in(e, this, queued).addr() != 0 {
        let idle = idle_in(e, this, queued);
        if idle_state(e, idle) == 1 {
            let idle = idle_in(e, this, queued);
            let kf = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, idle.cast())
            );
            if e.call(ANIMATION_ADD_ANIMATION, &args![this, kf, 0u32])
                .bool()
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        Ptr::new(this.addr() + queued),
                        Ptr::new(0)
                    )
                );
                return true;
            }
        }
    }
    false
}

// `KFModel` the idle holds (`006fa820`).

// Typed from 004981f0
/// `Animation::SpecialIdleLoaded` (Xbox PDB): the current idle (+0x124) exists and is loaded
/// (state 1).
pub fn special_idle_loaded(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let current = Animation::spAnimIdle.off;
    if idle_in(e, this, current).addr() == 0 {
        return false;
    }
    let idle = idle_in(e, this, current);
    idle_state(e, idle) == 1
}

// Typed from 00498230
/// Runs [`idle_start`]; when it worked, hands the current idle `actor` (the idle's `pActor`,
/// `008d7dc0`) and tells the actor to play the idle's sequence (`SetAnimAction(0xd,
/// sequence)`). Returns whether it worked. The map has no name for it.
pub fn idle_start_on_actor(e: &mut Engine, this: Ptr<Animation>, actor: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x0049_8290, idle_start(e, this)) {
        return false;
    }
    let current = Animation::spAnimIdle.off;
    let idle = idle_in(e, this, current);
    e.call(IDLE_SET_ACTOR, &args![idle, actor]);
    let idle = idle_in(e, this, current);
    let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
    e.call(ACTOR_SET_ANIM_ACTION, &args![actor, 0xdu32, sequence]);
    true
}

// Typed from 00498290
/// Starts the loaded current idle (the map has no name for it). First clears the queued idle:
/// one that is not loaded (state other than 1) makes this return false, a loaded one is freed
/// with `SpecialIdleFree(0, 1)`. Then the current idle must be loaded. Adds its KF model to the
/// animation; when that fails (or the model has no group), marks the idle done (state 3) and,
/// when its play type is 2 or 3, frees it (`SpecialIdleFree(1, 0)`), returning false. Otherwise
/// plays the model's group (`PlayGroup`: in the idle's section, mode 1, with no loop count for
/// section 0 and a group of type 1, otherwise with the idle form's byte as the loop count); a
/// failed play ends like a failed add. When it started a sequence, queues a replay delay (idle
/// form, `IDLE_FORM_WORD` as seconds) when the idle form's word is not 0, moves the idle to
/// state 2 with the sequence ([`super::idle::idle_begin`]) and returns true.
pub fn idle_start(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let a = this.addr();
    let queued = Animation::spAnimIdleQueued.off;
    let current = Animation::spAnimIdle.off;
    if idle_in(e, this, queued).addr() != 0 {
        let idle = idle_in(e, this, queued);
        if idle_state(e, idle) != 1 {
            return false;
        }
        typed_call!(FAMILY, 0x0049_8910, special_idle_free(e, this, 0, 1));
    }
    if idle_in(e, this, current).addr() == 0 {
        return false;
    }
    let idle = idle_in(e, this, current);
    if idle_state(e, idle) != 1 {
        return false;
    }
    let idle = idle_in(e, this, current);
    let kf = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, idle.cast())
    );
    let mut started = 0u32;
    let mut loaded = false;
    if kf != 0
        && e.call(ANIMATION_ADD_ANIMATION, &args![this, kf, 0u32])
            .bool()
    {
        loaded = held_at_8(e, kf) != 0;
    }
    if loaded {
        let mut played = false;
        let idle = idle_in(e, this, current);
        if word_at_14(e, idle.addr()) == 0 {
            let idle = idle_in(e, this, current);
            let model = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, idle.cast())
            );
            let group = held_at_8(e, model);
            if group_kind(e, group) == 1 {
                let idle = idle_in(e, this, current);
                let section = word_at_14(e, idle.addr()) as i32;
                let group = held_at_8(e, kf);
                let group_type = low_16(group_kind(e, group));
                started = e
                    .call(
                        ANIMATION_PLAY_GROUP,
                        &args![this, group_type, 1u32, 0xffff_ffffu32, section],
                    )
                    .u32();
                played = true;
            }
        }
        if !played {
            let idle = idle_in(e, this, current);
            let section = word_at_14(e, idle.addr()) as i32;
            let idle = idle_in(e, this, current);
            let form = word_at_2c(e, idle.addr());
            let loops = e.call(IDLE_FORM_BYTE, &args![form]).u8();
            let group = held_at_8(e, kf);
            let group_type = low_16(group_kind(e, group));
            started = e
                .call(
                    ANIMATION_PLAY_GROUP,
                    &args![this, group_type, 1u32, loops as u32, section],
                )
                .u32();
        }
    }
    if started != 0 {
        let idle = idle_in(e, this, current);
        let form = word_at_2c(e, idle.addr());
        let delay = e.call(IDLE_FORM_WORD, &args![form]).u16();
        if delay > 0 {
            let item = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 8u32)
            )
            .addr();
            e.with_stack(4, |e, cell| {
                e.mem.set_u32(cell.addr(), item);
                let idle = idle_in(e, this, current);
                let form = word_at_2c(e, idle.addr());
                e.mem.set_u32(item, form);
                let idle = idle_in(e, this, current);
                let form = word_at_2c(e, idle.addr());
                let delay = e.call(IDLE_FORM_WORD, &args![form]).u16();
                e.mem.set_f32(item + 4, delay as f32);
                e.call(
                    SIMPLE_LIST_PUSH_BACK,
                    &args![a + Animation::replayDelayList.off, cell],
                );
            });
        }
        let idle = idle_in(e, this, current);
        typed_call!(FAMILY, 0x0049_6fe0, idle_begin(e, idle, Ptr::new(started)));
        return true;
    }
    // The failed path.
    let idle = idle_in(e, this, current);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, idle.addr(), 3u32)
    );
    let idle = idle_in(e, this, current);
    let play_type = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle));
    if play_type == 2 {
        typed_call!(FAMILY, 0x0049_8910, special_idle_free(e, this, 1, 0));
    } else {
        let idle = idle_in(e, this, current);
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle)) == 3 {
            typed_call!(FAMILY, 0x0049_8910, special_idle_free(e, this, 1, 0));
        }
    }
    false
}

// Typed from 004985b0
/// `Animation::SpecialIdlePlaying` (Xbox PDB): the current idle exists and is playing (state 2).
pub fn special_idle_playing(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let current = Animation::spAnimIdle.off;
    if idle_in(e, this, current).addr() == 0 {
        return false;
    }
    let idle = idle_in(e, this, current);
    idle_state(e, idle) == 2
}

// Typed from 004985f0
/// `Animation::SpecialIdleDonePlaying` (Xbox PDB): no idle is queued, and either there is no
/// current idle or it holds a sequence that is done (state 3).
pub fn special_idle_done_playing(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let current = Animation::spAnimIdle.off;
    if idle_in(e, this, Animation::spAnimIdleQueued.off).addr() != 0 {
        return false;
    }
    if idle_in(e, this, current).addr() == 0 {
        return true;
    }
    let idle = idle_in(e, this, current);
    if e.call(IDLE_SEQUENCE, &args![idle]).u32() == 0 {
        return false;
    }
    let idle = idle_in(e, this, current);
    idle_state(e, idle) == 3
}

// Typed from 00498670
/// `Animation::AnimIdleFree` (Xbox PDB): frees the idle held in the `NiPointer<AnimIdle>` at
/// `idle_ref` (one of the animation's idle fields). Looks up the map entry for the idle's model
/// group; an entry whose current sequence is not the idle's is ignored (as if there were none).
/// With no entry the idle's sequence is kept in a local `NiPointer`. When the idle's sequence is
/// current in the idle's section, clears that section (`ClearGroup(section, 0)`). Unless the
/// animation is shut down, removes the sequence from the controller manager (and forgets it as
/// the last movement sequence). Then releases the idle ([`idle_detach`]), empties `idle_ref`,
/// and removes the map entry (deleting the entry through virtual slot 0), or the map key when
/// there is neither an entry nor a held sequence. The compiler's exception frame is not
/// translated.
pub fn anim_idle_free(e: &mut Engine, this: Ptr<Animation>, idle_ref: Ptr) {
    let a = this.addr();
    let idle = pointer_get(e, idle_ref.addr());
    let kf = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, Ptr::new(idle))
    );
    let mut entry = 0u32;
    let mut key: u16 = 0xff;
    e.with_stack(8, |e, cells| {
        let held = cells.addr();
        let cell = cells.addr() + 4;
        e.mem.set_u32(cell, 0);
        typed_call!(
            FAMILY,
            0x0063_3c90,
            super::queued::pointer_init(e, Ptr::new(held), Ptr::NULL)
        );
        if kf != 0 && held_at_8(e, kf) != 0 {
            let group = held_at_8(e, kf);
            key = typed_call!(
                crate::forms::FAMILY,
                0x0047_d3b0,
                crate::forms::actor_base_data::calc_level_max(e, group)
            );
            let map = e.get(this, Animation::pAnimSequenceMap).addr();
            typed_call!(
                FAMILY,
                0x0049_c390,
                super::sequence_map::get_at(e, Ptr::new(map), key, Ptr::new(cell))
            );
            entry = e.mem.u32(cell);
            let mut mismatch = false;
            if entry != 0 {
                let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                let idle = pointer_get(e, idle_ref.addr());
                if sequence != e.call(IDLE_SEQUENCE, &args![idle]).u32() {
                    entry = 0;
                    mismatch = true;
                }
            }
            if !mismatch {
                let idle = pointer_get(e, idle_ref.addr());
                let slot = word_at_14(e, idle);
                let idle = pointer_get(e, idle_ref.addr());
                let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                if e.mem.u32(super::helpers::current_sequence_at(this, slot)) == sequence {
                    let idle = pointer_get(e, idle_ref.addr());
                    let slot = word_at_14(e, idle) as i32;
                    e.call(0x0049_6080, &args![this, slot, 0.0f32]);
                }
            }
        }
        if entry == 0 {
            let idle = pointer_get(e, idle_ref.addr());
            let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(e, Ptr::new(held), Ptr::new(sequence))
            );
        }
        if !e.get(this, Animation::bShutDown) {
            if entry != 0 {
                let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                if sequence == e.get(this, Animation::pLastMovementSequence).addr() {
                    e.set(this, Animation::pLastMovementSequence, Ptr::NULL);
                }
                let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                let manager = pointer_get(e, a + Animation::spManager.off);
                typed_call!(
                    FAMILY,
                    0x00a2_ec50,
                    super::controller_manager::controller_manager_remove_sequence(
                        e,
                        Ptr::new(manager),
                        Ptr::new(sequence)
                    )
                );
            } else if pointer_get(e, held) != 0 {
                let last = e.get(this, Animation::pLastMovementSequence).addr();
                if typed_call!(
                    crate::scene::FAMILY,
                    0x0082_2510,
                    crate::scene::frame::word_equals(e, Ptr::new(held), last)
                ) != 0
                {
                    e.set(this, Animation::pLastMovementSequence, Ptr::NULL);
                }
                let sequence = pointer_get(e, held);
                let manager = pointer_get(e, a + Animation::spManager.off);
                typed_call!(
                    FAMILY,
                    0x00a2_ec50,
                    super::controller_manager::controller_manager_remove_sequence(
                        e,
                        Ptr::new(manager),
                        Ptr::new(sequence)
                    )
                );
            }
        }
        let idle = pointer_get(e, idle_ref.addr());
        typed_call!(FAMILY, 0x0049_6a50, idle_detach(e, Ptr::new(idle)));
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(idle_ref.addr()), Ptr::new(0))
        );
        if entry != 0 {
            let map = e.get(this, Animation::pAnimSequenceMap).addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0049_c250,
                crate::pathing::obstacle_cutter::obstacle_map_remove_at(e, Ptr::new(map), key)
            );
            // The entry's scalar deleting destructor (slot 0, flags 1).
            e.vcall(entry, 0, &args![1u32]);
            entry = 0;
        }
        if pointer_get(e, held) == 0 && entry == 0 {
            let map = e.get(this, Animation::pAnimSequenceMap).addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0049_c250,
                crate::pathing::obstacle_cutter::obstacle_map_remove_at(e, Ptr::new(map), key)
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, Ptr::new(held))
        );
    });
}

/// The first half of `SpecialIdleFree` for the idle in the field `field` (the
/// `NiPointer<AnimIdle>` at that offset): when the idle's sequence is the current sequence of
/// its slot (section 0x14 is slot 1, 0x15 slot 4), either forgets the sequence (`immediate`) or
/// blends the section out. Returns false when the sequence just started (state 2 or 5, nothing
/// is freed then). The idle that sits in `spAnimIdle` is blended out with the raw section, the
/// queued one with the slot; `raw_section` says which.
fn special_idle_blend_out(
    e: &mut Engine,
    this: Ptr<Animation>,
    field: u32,
    raw_section: bool,
    immediate: u8,
) -> bool {
    let idle = idle_in(e, this, field);
    let mut slot = word_at_14(e, idle.addr()) as i32;
    if slot == 0x14 {
        slot = 1;
    } else if slot == 0x15 {
        slot = 4;
    }
    let idle = idle_in(e, this, field);
    if e.call(IDLE_SEQUENCE, &args![idle]).u32() != 0 {
        let idle = idle_in(e, this, field);
        let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
        if e.mem
            .u32(super::helpers::current_sequence_at(this, slot as u32))
            == sequence
        {
            if immediate != 0 {
                e.mem
                    .set_u32(super::helpers::current_sequence_at(this, slot as u32), 0);
            } else {
                let idle = idle_in(e, this, field);
                let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                let state = typed_call!(
                    crate::ai::FAMILY,
                    0x0080_41a0,
                    ai::actor_frame::generic_location(e, Ptr::new(sequence))
                );
                if state == 2 || state == 5 {
                    let idle = idle_in(e, this, field);
                    let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
                    let name = object_name(e, sequence);
                    e.call(LOG, &args![LOG_IDLE_FREE_JUST_STARTED, name]);
                    return false;
                }
                let target = if raw_section {
                    let idle = idle_in(e, this, field);
                    word_at_14(e, idle.addr()) as i32
                } else {
                    slot
                };
                typed_call!(
                    FAMILY,
                    0x0049_94f0,
                    super::clear::blend_out(e, this, target, 0u8)
                );
            }
        }
    }
    true
}

/// The second half of `SpecialIdleFree` for the idle in the field `field`: unless `immediate`,
/// parks it in the first free "free when inactive" place (+0x12c, then +0x130) to wait for its
/// sequence to stop; otherwise (or when both places are taken) frees it with
/// [`anim_idle_free`].
fn special_idle_park_or_free(e: &mut Engine, this: Ptr<Animation>, field: u32, immediate: u8) {
    let source = this.addr() + field;
    for place in [
        Animation::spAnimIdleFreeWhenInactiveA.off,
        Animation::spAnimIdleFreeWhenInactiveA.off + 4,
    ] {
        if immediate == 0 && idle_in(e, this, place).addr() == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    Ptr::new(this.addr() + place),
                    Ptr::new(source)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(e, Ptr::new(source), Ptr::new(0))
            );
            return;
        }
    }
    typed_call!(
        FAMILY,
        0x0049_8670,
        anim_idle_free(e, this, Ptr::new(source))
    );
}

// Typed from 00498910
/// `Animation::SpecialIdleFree` (Xbox PDB), `(free_queued, immediate)`: ends the current idle
/// (`spAnimIdle`): blends its section out, or with `immediate` just forgets its sequence, then
/// parks it to wait for its sequence to stop or frees it. Stops (frees nothing more) with a log
/// message when the idle's sequence just started. Then, with `free_queued` and an idle queued,
/// the same for the queued idle (blending out with the slot instead of the raw section);
/// otherwise the queued idle (or none) becomes the current idle.
pub fn special_idle_free(e: &mut Engine, this: Ptr<Animation>, free_queued: u8, immediate: u8) {
    let current = Animation::spAnimIdle.off;
    let queued = Animation::spAnimIdleQueued.off;
    if idle_in(e, this, current).addr() != 0 {
        if !special_idle_blend_out(e, this, current, true, immediate) {
            return;
        }
        special_idle_park_or_free(e, this, current, immediate);
    }
    if free_queued != 0 && idle_in(e, this, queued).addr() != 0 {
        if !special_idle_blend_out(e, this, queued, false, immediate) {
            return;
        }
        special_idle_park_or_free(e, this, queued, immediate);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                Ptr::new(this.addr() + current),
                Ptr::new(this.addr() + queued),
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(this.addr() + queued), Ptr::new(0))
        );
    }
}

// Typed from 00498cf0
/// The sequence of the current idle (`spAnimIdle`), or 0 without an idle.
pub fn idle_sequence_of(e: &mut Engine, this: Ptr<Animation>) -> Ptr {
    let current = Animation::spAnimIdle.off;
    if idle_in(e, this, current).addr() == 0 {
        return Ptr::NULL;
    }
    let idle = idle_in(e, this, current);
    e.call(IDLE_SEQUENCE, &args![idle]).ptr::<()>()
}

// Typed from 00498d30
/// Xbox symbol `Animation::SpecialIdleWorking`. Answers whether some idle whose form is
/// `form` is currently in play: either the idle being run or the queued one that still needs
/// loading (any state but 1), either parked slot still holding such an idle, or — for as long
/// as the `VATS_OBJECT` word at +8 reads 4 — any sequence at all.
pub fn special_idle_working(e: &mut Engine, this: Ptr<Animation>, form: Ptr) -> bool {
    for offset in [Animation::spAnimIdle.off, Animation::spAnimIdleQueued.off] {
        if idle_in(e, this, offset).addr() != 0 {
            let idle = idle_in(e, this, offset);
            if word_at_2c(e, idle.addr()) == form.addr() {
                let idle = idle_in(e, this, offset);
                if idle_state(e, idle) != 1 {
                    return true;
                }
            }
        }
    }
    for offset in [
        Animation::spAnimIdleFreeWhenInactiveA.off,
        Animation::spAnimIdleFreeWhenInactiveA.off + 4,
    ] {
        if idle_in(e, this, offset).addr() != 0 {
            let idle = idle_in(e, this, offset);
            if word_at_2c(e, idle.addr()) == form.addr() {
                return true;
            }
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4 {
                let idle = idle_in(e, this, offset);
                if e.call(IDLE_SEQUENCE, &args![idle]).u32() != 0 {
                    return true;
                }
            }
        }
    }
    false
}

// Typed from 00498ea0
/// The `_ov2` variant from the Xbox symbols: reports whether any of the four tracked idles
/// — the one running, the queued one, or either parked slot — still carries a sequence.
pub fn special_idle_working_ov2(e: &mut Engine, this: Ptr<Animation>, sequence: Ptr) -> bool {
    for offset in [
        Animation::spAnimIdle.off,
        Animation::spAnimIdleQueued.off,
        Animation::spAnimIdleFreeWhenInactiveA.off,
        Animation::spAnimIdleFreeWhenInactiveA.off + 4,
    ] {
        if idle_in(e, this, offset).addr() != 0 {
            let idle = idle_in(e, this, offset);
            if e.call(IDLE_SEQUENCE, &args![idle]).ptr::<()>() == sequence {
                return true;
            }
        }
    }
    false
}

// Typed from 00498f80
/// The `_ov3` variant from the Xbox symbols, covering the remaining busy states: the current
/// idle stuck at state 3 with no sequence and playback unfinished, a sequence on the current
/// idle that has only just begun (states 2 and 5), or a queued idle that either lacks a
/// sequence or has barely started playing one.
pub fn special_idle_working_ov3(e: &mut Engine, this: Ptr<Animation>) -> bool {
    let current = Animation::spAnimIdle.off;
    let queued = Animation::spAnimIdleQueued.off;
    if idle_in(e, this, current).addr() != 0 {
        let idle = idle_in(e, this, current);
        if e.call(IDLE_SEQUENCE, &args![idle]).u32() == 0 {
            let idle = idle_in(e, this, current);
            return idle_state(e, idle) != 3;
        }
        let idle = idle_in(e, this, current);
        let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
        let state = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(sequence))
        );
        if state == 2 || state == 5 {
            return true;
        }
    }
    if idle_in(e, this, queued).addr() != 0 {
        let idle = idle_in(e, this, queued);
        if e.call(IDLE_SEQUENCE, &args![idle]).u32() == 0 {
            return true;
        }
        let idle = idle_in(e, this, queued);
        let sequence = e.call(IDLE_SEQUENCE, &args![idle]).u32();
        let state = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(sequence))
        );
        if state == 2 || state == 5 {
            return true;
        }
    }
    false
}
