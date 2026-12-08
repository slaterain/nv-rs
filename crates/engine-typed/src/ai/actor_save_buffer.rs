//! `Actor` (the Xbox PDB's source unit of that name, in `fallout/ai`), the save and load of the
//! `BGSSaveGameBuffer` / `BGSLoadGameBuffer` format: `Actor::SaveGame` (`008aaf40`: the time since
//! the clock stamp, the format's fields, the three form references, the state byte, the counted
//! list at +0xfc, the two modifier lists and the actor mover's save), the load that reads it back
//! (`008ab3a0`, with the equipment's check against the inventory afterwards), the finish of the
//! initial load (`008abc40`: the references resolved again, the combat state, the default worn
//! items and the animation) with the player's list append it calls (`008abfa0`), the last load step
//! (`008abfe0`: the ragdoll, the face animation, the critical stage) and the revert (`008ac1e0`:
//! the state fields back to their defaults); and two tests: whether the actor's package offers
//! services (`008ac680`) and `Actor::IsInCombatantFaction` (`008ac6f0`).
//!
//! **Native.** The buffer's flag tests are the exe's calls (`00428110` or `0042ce30` into a local,
//! then `004280f0`), typed calls of the extra data family's. The other families' typed callees are
//! typed calls too: the process lists' clock, the save family's form id save, the dispatch
//! family's state word, 3D and empty bodies, the forms family's lookup, health, interrupt package
//! and faction flag, the AI queries' package type, the frame's update data, the scene walk's update
//! and the leaves; the AI family's own (the controller word, the force-next-update byte, the
//! animation, the four floats' reset and `008abfa0`) are typed calls of this family.
//! `__RTDynamicCast` stays a call by address, as in the family's other modules. Every slot is called
//! through the slot, and every other callee by address, as the exe calls it. JIP LN NVSE's seam at
//! `0x8AB6D9` (its two flag calls replaced on load) is kept where the exe has it, behind the same
//! test as the translation's.
//!
//! **Threads and floats.** These run on main and on the AI threads. The one computed float is the
//! clock less the stamp (`FSUB dword`, `FSTP dword`), done as the exe does it at the running
//! thread's precision (`x87_sub`, `x87_store32`); the revert's health test is an integer loaded
//! exactly and compared with the double 0.0 (`FCOMP`, `TEST AH, 0x41`: below, equal or unordered
//! is dead). The other floats are constants passed or stored (0.0).

use super::{
    actor_core_packages, actor_core_values, actor_frame, actor_life_state, actor_limbs,
    actor_locomotion, actor_magic, actor_p2_equip, actor_p2_frame, actor_p2_speed, actor_p3,
    actor_p6, actor_p7, actor_steps, mobile_object, movement, word_as, FAMILY,
};
use crate::{ai_queries, dispatch, extra_data, forms, game_update, process, save, scene};
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_m32, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine, Ret};

/// The player character (`011dea3c` holds the pointer).
const PLAYER: u32 = 0x011d_ea3c;
/// `ProcessLists`, which `GetSystemTimeClock` is asked of.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// 0.0 as a double, which the revert compares the health with.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// Three zero floats (an `NiPoint3`) given to the knock-down of a body with no ragdoll data.
const ZERO_POINT: u32 = 0x011f_426c;
/// The text `"Lily"`, looked for in the actor's name.
const NAME_LILY: u32 = 0x0102_fdc8;
/// The RTTI type descriptors `__RTDynamicCast` is given: from `TESForm` to `Actor`,
/// `TESActorBase` or `MobileObject`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;

/// The actor's fields: its process (+0x68), its form references (+0x70, +0xc0, +0x148), the
/// counted list (+0xfc), the state word (+0x108), the critical stage (+0x10c), the clock stamp
/// (+0x114), the ragdoll and its controller (+0xac, +0xb0) and the mover (+0x190).
const PROCESS: u32 = 0x68;
const MOVER: u32 = 0x190;
const RAGDOLL: u32 = 0xac;
const RAGDOLL_CONTROLLER: u32 = 0xb0;
const LIST: u32 = 0xfc;
const STATE: u32 = 0x108;
const CRITICAL_STAGE: u32 = 0x10c;
const CLOCK_STAMP: u32 = 0x114;
/// The two modifier lists (+0xd0, +0xe0).
const MODIFIERS_A: u32 = 0xd0;
const MODIFIERS_B: u32 = 0xe0;

/// `(offset, size)` of the fields the save writes and the load reads after the clock, in the
/// format's order; then the field of version 8, the fields of version 9 and the field of
/// version 13 (the save writes them all).
const FIELDS: [(u32, u32); 23] = [
    (0x124, 1),
    (0x125, 1),
    (0xbc, 1),
    (0xc4, 1),
    (0xc8, 4),
    (0x7d, 1),
    (0x110, 4),
    (0x118, 1),
    (0x126, 1),
    (0x145, 1),
    (0x146, 1),
    (0x14c, 1),
    (0x14d, 1),
    (0x150, 4),
    (0x154, 4),
    (0x158, 4),
    (0x174, 1),
    (0x175, 1),
    (0x18d, 1),
    (0x1a4, 4),
    (0x1a8, 4),
    (0xf0, 1),
    (0xf1, 1),
];
const FIELD_V8: (u32, u32) = (0x10c, 4);
const FIELDS_V9: [(u32, u32); 5] = [(0x134, 1), (0x138, 4), (0x144, 1), (0x13c, 4), (0x140, 4)];
const FIELD_V13: (u32, u32) = (0x120, 4);

/// The save buffer's write of `(address, size, 0)`, its place for a count and the count's write
/// there.
const BUFFER_WRITE: u32 = 0x0086_5e50;
const BUFFER_COUNT_PLACE: u32 = 0x0086_5f20;
const BUFFER_WRITE_COUNT: u32 = 0x0086_5ff0;
/// The load buffer's read of `(address, size)`, `LoadFormID_ov2` (Xbox PDB) into an address, its
/// next form id and its count.
const BUFFER_READ: u32 = 0x0086_4980;
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48e0;
const BUFFER_NEXT_FORM_ID: u32 = 0x0086_48a0;
const BUFFER_READ_COUNT: u32 = 0x0086_4a60;
/// `MobileObject`'s load and finish of the initial load of the buffer format.
const MOBILE_LOAD: u32 = 0x0093_2a00;
const MOBILE_FINISH_INIT_LOAD: u32 = 0x0093_2b70;
/// The modifier list's save, load and revert of the buffer format.
const MODIFIERS_SAVE: u32 = 0x0093_7b50;
const MODIFIERS_LOAD: u32 = 0x0093_7c60;
const MODIFIERS_REVERT: u32 = 0x0093_7d50;
/// `operator new`, the list's append (`005ae3d0`), `__RTDynamicCast` and the reference's extra
/// data list (`005d43c0`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const LIST_APPEND: u32 = 0x005a_e3d0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const EXTRA_LIST: u32 = 0x005d_43c0;
/// The base form's form type (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;

/// The actor's word at `offset`.
fn word(e: &Engine, this: Ptr, offset: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(offset))
}

/// The actor's field at `offset`, as an address.
fn field(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// The actor's mover's slot `slot` with the buffer.
fn mover_call(e: &mut Engine, this: Ptr, slot: u32, buffer: u32) {
    let mover = word(e, this, MOVER);
    e.vcall(mover, slot, &args![buffer]);
}

/// The process's slot `slot` (the process read afresh from +0x68, as the exe reads it).
fn process_call(e: &mut Engine, this: Ptr, slot: u32, words: &[u32]) -> Ret {
    let process = word(e, this, PROCESS);
    e.vcall(process, slot, words)
}

/// The buffer's save kind (`00428110`, its word at +0x17, into a local) tested against `mask`
/// (`004280f0`).
fn kind_has(e: &mut Engine, buffer: u32, mask: u32) -> bool {
    e.with_stack(4, |e, copy| {
        let copy = typed_call!(
            extra_data::FAMILY,
            0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer, copy.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, copy, mask)
        )
    })
}

/// The buffer's flag word (`0042ce30`, its word at +0x2c, into a local) tested against `mask`
/// (`004280f0`).
fn flags_have(e: &mut Engine, buffer: u32, mask: u32) -> bool {
    e.with_stack(4, |e, copy| {
        let copy = typed_call!(
            extra_data::FAMILY,
            0x0042_ce30,
            extra_data::classes::buffer_flags_to(e, buffer, copy.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, copy, mask)
        )
    })
}

/// `ProcessLists::GetSystemTimeClock` (the process family's).
fn clock(e: &mut Engine) -> f32 {
    typed_call!(
        process::FAMILY,
        0x0096_d490,
        process::update::system_time_clock(e, Ptr::new(PROCESS_LISTS))
    )
}

/// The clock less the float at `stamp` (`FSUB dword`), stored as a float (`FSTP dword`): its bits.
fn since(e: &mut Engine, stamp: u32) -> u32 {
    let clock = clock(e);
    let stamp = e.mem.u32(stamp);
    x87_store32(x87_sub(f64::from(clock), x87_m32(stamp)))
}

/// The buffer's `SaveFormID_ov2` (Xbox PDB) of a form (the save family's).
fn save_form_id(e: &mut Engine, buffer: u32, form: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_5df0,
        save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(form), 0u32)
    );
}

/// The form with the id (`004839c0`, the forms family's) cast from `TESForm` to `target`.
fn cast_form(e: &mut Engine, id: u32, target: u32) -> u32 {
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, id)
    );
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
    )
    .u32()
}

/// [`cast_form`], or 0 for the id 0.
fn cast_id(e: &mut Engine, id: u32, target: u32) -> u32 {
    if id == 0 {
        0
    } else {
        cast_form(e, id, target)
    }
}

/// The actor's state word (`004f8960`, the dispatch family's).
fn state(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, this)
    )
}

/// The actor's base form (`004181e0`, the extra data family's).
fn base_form(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, this.addr())
    )
}

/// The item of a list node (`006815c0` gives the node, its first word the item).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

/// The next node of a list (`00726070`, its word at +4).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The form of an inventory entry (`0044ddc0`, its word at +8), or 0 without one.
fn entry_form(e: &mut Engine, entry: u32) -> u32 {
    if entry == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
    }
}

// Typed from 008aaf40
/// `Actor::SaveGame` (Xbox PDB) into the `BGSSaveGameBuffer` `buffer`: `MobileObject`'s save
/// first (`00932880`), then the time since the clock stamp (the clock less +0x114, a local float),
/// the format's fields and the version 8, 9 and 13 fields (`00865e50(address, size, 0)`), the form
/// references at +0xc0, +0x148 and +0x70 (`00865df0`); with the save kind's bit 0x400 the state
/// byte (`004f8960`, a local); with 0x80000 the list at +0xfc as a counted block (each item's form
/// id at +4 and its first word; the count written at the place `00865f20` gave); with 0x800000
/// and 0x400000 the two modifier lists (`00937b50`); last the mover's slot 0x28.
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0093_2880,
        mobile_object::save_game_ov2(e, this, Ptr::new(buffer))
    );
    let elapsed = since(e, field(this, CLOCK_STAMP));
    e.with_stack(0x10, |e, scratch| {
        e.mem.set_u32(scratch.addr(), elapsed);
        e.call(BUFFER_WRITE, &args![buffer, scratch, 4u32, 0u32]);
    });
    let late = std::iter::once(&FIELD_V8)
        .chain(FIELDS_V9.iter())
        .chain(std::iter::once(&FIELD_V13));
    for &(offset, size) in FIELDS.iter().chain(late) {
        e.call(
            BUFFER_WRITE,
            &args![buffer, field(this, offset), size, 0u32],
        );
    }
    for offset in [0xc0u32, 0x148, 0x70] {
        let form = word(e, this, offset);
        save_form_id(e, buffer, form);
    }
    if kind_has(e, buffer, 0x400) {
        let state = state(e, this);
        e.with_stack(4, |e, scratch| {
            e.mem.set_u8(scratch.addr(), state.to_le_bytes()[0]);
            e.call(BUFFER_WRITE, &args![buffer, scratch, 1u32, 0u32]);
        });
    }
    if kind_has(e, buffer, 0x8_0000) {
        let mut count = 0u32;
        let place = e.call(BUFFER_COUNT_PLACE, &args![buffer]).u32();
        let mut node = field(this, LIST);
        while node != 0 {
            let item = node_item(e, node);
            if item != 0 {
                let form = e.mem.u32(item.wrapping_add(4));
                save_form_id(e, buffer, form);
                e.call(BUFFER_WRITE, &args![buffer, item, 4u32, 0u32]);
                count = count.wrapping_add(1);
            }
            node = next_node(e, node);
        }
        e.call(BUFFER_WRITE_COUNT, &args![buffer, count, place]);
    }
    if kind_has(e, buffer, 0x80_0000) {
        e.call(MODIFIERS_SAVE, &args![field(this, MODIFIERS_A), buffer]);
    }
    if kind_has(e, buffer, 0x40_0000) {
        e.call(MODIFIERS_SAVE, &args![field(this, MODIFIERS_B), buffer]);
    }
    mover_call(e, this, 0x28, buffer);
}

// Typed from 008ab3a0
/// The actor's load of the `BGSLoadGameBuffer` format (what [`save_game`] wrote): the state word
/// (`004f8960`) kept across `MobileObject`'s load (`00932a00`), the cached values reset
/// (`00884f80`), the stamp read and turned into the clock less it, the format's fields read
/// (`00864980(address, size)`), the version 8, 9 and 13 fields by the buffer's version (its slot 0,
/// a byte, asked before each); after the version 9 fields the flag word's two clears (`008c1ac0`,
/// `008c1b50`) unless JIP's seam at `0x8AB6D9` answers. The references: +0xc0 by `LoadFormID_ov2`,
/// +0x148 the next form id cast to `TESActorBase`, +0x70 by `LoadFormID_ov2`. With the save kind's
/// bit 0x400 the state byte, with 0x80000 the counted list (an 8-byte block each, appended to +0xfc
/// through a local), with 0x800000 and 0x400000 the modifier lists (`00937c60`), then the mover's
/// slot 0x2c. With 3D (`0043fcd0`) and a process: the equipment's 19 slots (the actor's slot 0x1e8)
/// against the inventory's worn items: the first slot whose item (none for a form of type 0xc or
/// one its slot 0xf4 accepts) is not the worn one tells the process (its slot 0x468 with 1);
/// without equipment, an actor (slot 0x21c) forced to update whose name holds `"Lily"` tells it
/// when its weapon's form is not the worn slot 5 item's. Last, an actor its slot 0x22c(0) refuses
/// loses its critical stage.
pub fn load_game_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    let saved_state = state(e, this);
    e.call(MOBILE_LOAD, &args![this, buffer]);
    e.mem.set_u32(field(this, STATE), saved_state);
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, this)
    );
    e.call(BUFFER_READ, &args![buffer, field(this, CLOCK_STAMP), 4u32]);
    let elapsed = since(e, field(this, CLOCK_STAMP));
    e.mem.set_u32(field(this, CLOCK_STAMP), elapsed);
    for (offset, size) in FIELDS {
        e.call(BUFFER_READ, &args![buffer, field(this, offset), size]);
    }
    if e.vcall(buffer, 0, &args![]).u8() >= 8 {
        let (offset, size) = FIELD_V8;
        e.call(BUFFER_READ, &args![buffer, field(this, offset), size]);
    }
    if e.vcall(buffer, 0, &args![]).u8() >= 9 {
        for (offset, size) in FIELDS_V9 {
            e.call(BUFFER_READ, &args![buffer, field(this, offset), size]);
        }
        if e.jip_patches() & jip_patches::INSTALLED == 0
            || e.site(0x008a_b6d9, &[this.addr()]).is_none()
        {
            typed_call!(
                FAMILY,
                0x008c_1ac0,
                actor_p7::set_major_crimes_bit_31(e, this, false)
            );
            typed_call!(
                FAMILY,
                0x008c_1b50,
                actor_p7::set_always_show_subtitles(e, this, false)
            );
        }
    }
    if e.vcall(buffer, 0, &args![]).u8() >= 0xd {
        let (offset, size) = FIELD_V13;
        e.call(BUFFER_READ, &args![buffer, field(this, offset), size]);
    }
    e.call(BUFFER_LOAD_FORM_ID, &args![buffer, field(this, 0xc0)]);
    let id = e.call(BUFFER_NEXT_FORM_ID, &args![buffer]).u32();
    let base = cast_form(e, id, TYPE_TES_ACTOR_BASE);
    e.mem.set_u32(field(this, 0x148), base);
    e.call(BUFFER_LOAD_FORM_ID, &args![buffer, field(this, 0x70)]);
    if kind_has(e, buffer, 0x400) {
        let state = e.with_stack(4, |e, scratch| {
            e.mem.set_u8(scratch.addr(), 0);
            e.call(BUFFER_READ, &args![buffer, scratch, 1u32]);
            e.mem.u8(scratch.addr())
        });
        e.mem.set_u32(field(this, STATE), u32::from(state));
    }
    if kind_has(e, buffer, 0x8_0000) {
        let count = e.call(BUFFER_READ_COUNT, &args![buffer]).u32();
        e.with_stack(4, |e, slot| {
            for _ in 0..count {
                let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
                e.mem.set_u32(slot.addr(), block);
                e.call(BUFFER_LOAD_FORM_ID, &args![buffer, block.wrapping_add(4)]);
                e.call(BUFFER_READ, &args![buffer, block, 4u32]);
                e.call(LIST_APPEND, &args![field(this, LIST), slot]);
            }
        });
    }
    if kind_has(e, buffer, 0x80_0000) {
        e.call(MODIFIERS_LOAD, &args![field(this, MODIFIERS_A), buffer]);
    }
    if kind_has(e, buffer, 0x40_0000) {
        e.call(MODIFIERS_LOAD, &args![field(this, MODIFIERS_B), buffer]);
    }
    mover_call(e, this, 0x2c, buffer);
    let has_3d = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    );
    if has_3d.addr() != 0 && word(e, this, PROCESS) != 0 {
        check_equipment(e, this);
    }
    if !e.vcall(this.addr(), 0x22c, &args![0u32]).bool() && word(e, this, CRITICAL_STAGE) != 0 {
        e.mem.set_u32(field(this, CRITICAL_STAGE), 0);
    }
}

/// [`load_game_buffer`]'s check of the equipment against the inventory's worn items.
fn check_equipment(e: &mut Engine, this: Ptr) {
    let equipment = e.vcall(this.addr(), 0x1e8, &args![]).u32();
    let changes = e.call(0x004b_f220, &args![this]).u32();
    if equipment != 0 && changes != 0 {
        for index in 0..0x13u32 {
            let mut item = typed_call!(
                FAMILY,
                0x0088_e0f0,
                actor_p2_equip::biped_slot_entry(e, Ptr::new(equipment), word_as(index))
            );
            let worn = e.call(0x004c_8c10, &args![changes, index, 0u32]).u32();
            let worn_form = entry_form(e, worn);
            if item != 0
                && (e.call(FORM_TYPE, &args![item]).u32() == 0xc
                    || e.vcall(item, 0xf4, &args![]).bool())
            {
                item = 0;
            }
            if item != worn_form {
                process_call(e, this, 0x468, &args![1u32]);
                return;
            }
            if worn != 0 {
                e.call(0x0044_59e0, &args![worn, 1u32]);
            }
        }
    } else if changes != 0
        && e.vcall(this.addr(), 0x21c, &args![]).bool()
        && typed_call!(FAMILY, 0x0056_6950, movement::force_next_update(e, this)) != 0
    {
        let name = e.call(0x0055_d520, &args![this]).u32();
        if e.call(0x00ec_7750, &args![name, NAME_LILY]).u32() != 0 {
            let worn = e.call(0x004c_8c10, &args![changes, 5u32, 0u32]).u32();
            let worn_form = entry_form(e, worn);
            if process_call(e, this, 0x148, &args![]).u32() != 0 {
                let weapon = process_call(e, this, 0x148, &args![]).u32();
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon)) != worn_form {
                    process_call(e, this, 0x468, &args![1u32]);
                }
            }
        }
    }
}

// Typed from 008abc40
/// The actor's finish of the initial load of the `BGSLoadGameBuffer` format: `MobileObject`'s
/// (`00932b70`), then the ids at +0xc0 and +0x70 resolved again (cast to `Actor` and
/// `MobileObject`; 0 stays 0) and, with the save kind's bit 0x80000, each item's id at +4 of the
/// list at +0xfc (cast to `Actor`). A process whose package (its slot 0x22c) is of type 0x12 sets
/// the byte +0x104; otherwise `Actor::ClearInCombat`. The mover's slot 0x30; with the byte +0x18d
/// the player's list append ([`add_to_player_list`]). When the buffer's flag `0042ce90` holds, the
/// save kind lacks 0x8000020 and there is 3D (slot 0x1d0), the default worn items: `005f9e00` for
/// an actor its slot 0x21c accepts, else `006047c0`. With 3D, an actor that is not the player and
/// whose state is neither 2 nor 1 has its animation (`008b70d0`) set up again (`00887d00`) when its
/// group 3 is not loaded (`00494710`), and `008b78c0(0)` runs. A process whose slot 0x478 answers
/// gets its slot 0x464 with the actor; the ragdoll gets `00c7c150(0)` and its controller
/// `00ca0cd0`.
pub fn finish_init_load(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(MOBILE_FINISH_INIT_LOAD, &args![this, buffer]);
    for (offset, target) in [(0xc0u32, TYPE_ACTOR), (0x70, TYPE_MOBILE_OBJECT)] {
        let id = word(e, this, offset);
        let form = cast_id(e, id, target);
        e.mem.set_u32(field(this, offset), form);
    }
    if kind_has(e, buffer, 0x8_0000) {
        let mut node = field(this, LIST);
        while node != 0 {
            let item = node_item(e, node);
            if item != 0 {
                let id = e.mem.u32(item.wrapping_add(4));
                let form = cast_id(e, id, TYPE_ACTOR);
                e.mem.set_u32(item.wrapping_add(4), form);
            }
            node = next_node(e, node);
        }
    }
    let package = if word(e, this, PROCESS) != 0 {
        process_call(e, this, 0x22c, &args![]).u32()
    } else {
        0
    };
    let in_combat = package != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        ) == 0x12;
    if in_combat {
        e.mem.set_u8(field(this, 0x104), 1);
    } else {
        typed_call!(
            FAMILY,
            0x008a_08e0,
            actor_p3::actor_clear_in_combat(e, this.cast(), 0u8)
        );
    }
    mover_call(e, this, 0x30, buffer);
    if e.mem.u8(field(this, 0x18d)) != 0 {
        let player = e.mem.u32(PLAYER);
        typed_call!(
            FAMILY,
            0x008a_bfa0,
            add_to_player_list(e, Ptr::new(player), this.addr())
        );
    }
    let default_items = typed_call!(
        extra_data::FAMILY,
        0x0042_ce90,
        extra_data::classes::flag_8_of_28(e, buffer)
    ) && !kind_has(e, buffer, 0x800_0020)
        && e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0;
    if default_items {
        if e.vcall(this.addr(), 0x21c, &args![]).bool() {
            let base = base_form(e, this);
            e.call(0x005f_9e00, &args![base, this, 1u32, 1u32, 1u32]);
        } else {
            let base = base_form(e, this);
            e.call(0x0060_47c0, &args![base, this, 1u32, 1u32, 0u32, 1u32]);
        }
    }
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        if this.addr() != e.mem.u32(PLAYER) && state(e, this) != 2 && state(e, this) != 1 {
            let animation = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
            if animation != 0 && !e.call(0x0049_4710, &args![animation, 3u32]).bool() {
                typed_call!(
                    FAMILY,
                    0x0088_7d00,
                    actor_p2_frame::reset_loaded_animations(e, this)
                );
            }
        }
        typed_call!(
            FAMILY,
            0x008b_78c0,
            actor_locomotion::refresh_locomotion(e, this, 0u8)
        );
    }
    if word(e, this, PROCESS) != 0 && process_call(e, this, 0x478, &args![]).bool() {
        process_call(e, this, 0x464, &args![this]);
    }
    let ragdoll = word(e, this, RAGDOLL);
    if ragdoll != 0 {
        e.call(0x00c7_c150, &args![ragdoll, 0u32]);
    }
    let controller = word(e, this, RAGDOLL_CONTROLLER);
    if controller != 0 {
        e.call(0x00ca_0cd0, &args![controller]);
    }
}

// Typed from 008abfa0
/// The player's count at +0xd68 raised by one, and the address of the argument (`value` in its
/// stack word) appended to the player's list at +0x5fc (`005ae3d0`).
pub fn add_to_player_list(e: &mut Engine, this: Ptr, value: u32) {
    let at = field(this, 0xd68);
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count.wrapping_add(1));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(LIST_APPEND, &args![field(this, 0x5fc), slot]);
    });
}

// Typed from 008abfe0
/// The actor's last load step of the `BGSLoadGameBuffer` format: `MobileObject`'s (`00932d60`),
/// the mover's slot 0x34, the actor's slot 0x2a0 when its slot 0x22c(1) answers,
/// `Actor::UpdateActor3DPosition` (`0088b150`). With 3D (slot 0x1d0): unless the save kind has bit
/// 4, an actor its slot 0x22c(0) or 0x2e8 accepts gets its ragdoll enabled (`00c7c150(1)`), its
/// ragdoll controller the controller word's value (`00931ed0` into a local, `004a3a20`,
/// `00ca2ad0`) and, with no ragdoll data in its extra list (`0041d6d0`), the knock-down
/// (`00c9b670` with the zero point, 1 and 0.0); then the node is updated (`0043d410` makes a local
/// update data of 0.0, `00a59c60`). Then `008c4640`; an actor in mode 9 (slot 0x214), `00437bd0` or
/// whose slot 0x22c(0) answers has its face animation data's slot 0xd8(1, 1); a critical stage runs
/// `Actor::ApplyCriticalStage` (`008a1a70`); last `008c1470` and `008b65f0`.
pub fn finish_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0093_2d60,
        mobile_object::finish_load_ov2(e, this, Ptr::new(buffer))
    );
    mover_call(e, this, 0x34, buffer);
    if e.vcall(this.addr(), 0x22c, &args![1u32]).bool() {
        e.vcall(this.addr(), 0x2a0, &args![]);
    }
    typed_call!(
        FAMILY,
        0x0088_b150,
        actor_p2_frame::update_3d_position(e, this)
    );
    let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    if node != 0 {
        if !kind_has(e, buffer, 4)
            && (e.vcall(this.addr(), 0x22c, &args![0u32]).bool()
                || e.vcall(this.addr(), 0x2e8, &args![]).bool())
        {
            let ragdoll = word(e, this, RAGDOLL);
            if ragdoll != 0 {
                e.call(0x00c7_c150, &args![ragdoll, 1u32]);
            }
            let controller = word(e, this, RAGDOLL_CONTROLLER);
            if controller != 0 {
                e.with_stack(4, |e, out| {
                    let result = typed_call!(
                        FAMILY,
                        0x0093_1ed0,
                        movement::controller_word(e, this, out.addr())
                    );
                    let value = e.call(0x004a_3a20, &args![result]).u32();
                    e.call(0x00ca_2ad0, &args![controller, node, value]);
                });
            }
            let list = e.call(EXTRA_LIST, &args![this]).u32();
            let data = typed_call!(
                extra_data::FAMILY,
                0x0041_d6d0,
                extra_data::packages::rag_doll_data(e, list)
            );
            if data == 0 {
                e.call(0x00c9_b670, &args![node, ZERO_POINT, 1u32, 0.0f32, 0u32]);
            }
        }
        e.with_stack(0x10, |e, local| {
            typed_call!(
                game_update::FAMILY,
                0x0043_d410,
                game_update::frame::update_data_new(e, local.addr(), 0.0f32, 0u8, 0u8)
            );
            typed_call!(
                scene::FAMILY,
                0x00a5_9c60,
                scene::walk::update(e, Ptr::new(node), local.addr())
            );
        });
    }
    typed_call!(FAMILY, 0x008c_4640, actor_magic::update_alpha(e, this));
    let face_reset = e.vcall(this.addr(), 0x214, &args![]).u32() == 9
        || e.call(0x0043_7bd0, &args![this]).bool()
        || e.vcall(this.addr(), 0x22c, &args![0u32]).bool();
    if face_reset {
        let face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, this)
        );
        if face != 0 {
            e.vcall(face, 0xd8, &args![1u32, 1u32]);
        }
    }
    if word(e, this, CRITICAL_STAGE) != 0 {
        typed_call!(
            FAMILY,
            0x008a_1a70,
            actor_p3::actor_apply_critical_stage(e, this.cast())
        );
    }
    typed_call!(FAMILY, 0x008c_1470, actor_p7::update_combat_links(e, this));
    typed_call!(
        FAMILY,
        0x008b_65f0,
        actor_limbs::update_dismembered_limb_vel(e, this)
    );
}

// Typed from 008ac1e0
/// The actor's revert of the `BGSLoadGameBuffer` format: out of all water (`0057b520(1)`); with
/// 0x8000020 in the save kind or the flag word, `00571b50`, `004534f0(1)` and two `00483710`; with
/// 0x20000 in the flag word but not the save kind, `008b6820`; a ragdoll `0089d690` accepts gets
/// `00c7b6a0(0)`. `MobileObject`'s revert (`00932f60`), the four floats' reset (`008bbdb0`),
/// `008bbe00`, `Actor::ClearInCombat`, the cached values' reset (`00884f80`); the state fields back
/// to their defaults (the byte +0xbc to 1, the word +0x110 to 0xff, the rest to 0 or 0.0); the
/// objects at +0x12c and +0x130 deleted (their slot 0 with 1) and cleared; `008c4400`. By the flag
/// word: 0x80000 `0087fd20`, 0x800000 and 0x400000 the modifier lists' revert (`00937d50`); the
/// mover's slot 0x38; with 0x400, a life state refreshed (`008acc80`) when the state word is set,
/// then the state word 2 when the base form's health (`005f0b00`) is not above 0.0, else 0. The
/// critical stage cleared; with 3D (slot 0x1d0, asked twice) that `0062c3c0` says should be a
/// ragdoll, `00577330(0)`.
pub fn revert(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(0x0057_b520, &args![this, 1u32]);
    if kind_has(e, buffer, 0x800_0020) || flags_have(e, buffer, 0x800_0020) {
        e.call(0x0057_1b50, &args![this]);
        typed_call!(
            dispatch::FAMILY,
            0x0045_34f0,
            dispatch::refs::nothing_2(e, this.addr(), 1u32)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, this.addr())
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, this.addr())
        );
    }
    if flags_have(e, buffer, 0x2_0000) && !kind_has(e, buffer, 0x2_0000) {
        typed_call!(
            FAMILY,
            0x008b_6820,
            actor_limbs::clear_dismembered_limbs(e, this)
        );
    }
    let ragdoll = word(e, this, RAGDOLL);
    if ragdoll != 0
        && (typed_call!(
            FAMILY,
            0x0089_d690,
            actor_p3::fn_0089d690(e, Ptr::new(ragdoll))
        ) != 0)
    {
        e.call(0x00c7_b6a0, &args![ragdoll, 0u32]);
    }
    typed_call!(
        FAMILY,
        0x0093_2f60,
        mobile_object::reset_voice_ov2(e, this, Ptr::new(buffer))
    );
    typed_call!(FAMILY, 0x008b_bdb0, actor_steps::reset_floats_178(e, this));
    typed_call!(FAMILY, 0x008b_be00, actor_p6::reset_float_188(e, this));
    typed_call!(
        FAMILY,
        0x008a_08e0,
        actor_p3::actor_clear_in_combat(e, this.cast(), 0u8)
    );
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, this)
    );
    reset_fields(e, this);
    for offset in [0x12cu32, 0x130] {
        let object = word(e, this, offset);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
        e.mem.set_u32(field(this, offset), 0);
    }
    e.mem.set_u8(field(this, 0x134), 0);
    e.mem.set_u8(field(this, 0x144), 0);
    for offset in [0x138u32, 0x13c, 0x140] {
        e.mem.set_u32(field(this, offset), 0);
    }
    typed_call!(
        FAMILY,
        0x008c_4400,
        actor_magic::reset_radiation_resistance_mult(e, this)
    );
    if flags_have(e, buffer, 0x8_0000) {
        typed_call!(
            FAMILY,
            0x0087_fd20,
            actor_core_values::clear_disposition_modifiers(e, this)
        );
    }
    if flags_have(e, buffer, 0x80_0000) {
        e.call(MODIFIERS_REVERT, &args![field(this, MODIFIERS_A), buffer]);
    }
    if flags_have(e, buffer, 0x40_0000) {
        e.call(MODIFIERS_REVERT, &args![field(this, MODIFIERS_B), buffer]);
    }
    mover_call(e, this, 0x38, buffer);
    if flags_have(e, buffer, 0x400) {
        if word(e, this, STATE) != 0 {
            typed_call!(
                FAMILY,
                0x008a_cc80,
                actor_life_state::refresh_after_life_state(e, this)
            );
        }
        let base = base_form(e, this);
        let health = typed_call!(
            forms::FAMILY,
            0x005f_0b00,
            forms::actor_base::get_health(e, base)
        );
        let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
        let alive = f64::from(i32::from_le_bytes(health.to_le_bytes())) > zero;
        e.mem.set_u32(field(this, STATE), if alive { 0 } else { 2 });
    }
    e.mem.set_u32(field(this, CRITICAL_STAGE), 0);
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
        if e.call(0x0062_c3c0, &args![this, node]).bool() {
            e.call(0x0057_7330, &args![this, 0u32]);
        }
    }
}

/// [`revert`]'s stores of the state fields' defaults, in the exe's order (the floats 0.0 by
/// `FLDZ`/`FSTP`).
fn reset_fields(e: &mut Engine, this: Ptr) {
    let byte = |e: &mut Engine, offset: u32, value: u8| e.mem.set_u8(field(this, offset), value);
    let set_word = |e: &mut Engine, offset: u32, value: u32| {
        e.mem.set_u32(field(this, offset), value);
    };
    e.mem.set_f32(field(this, CLOCK_STAMP), 0.0);
    byte(e, 0x124, 0);
    byte(e, 0x125, 0);
    byte(e, 0xbc, 1);
    byte(e, 0xc4, 0);
    e.mem.set_f32(field(this, 0xc8), 0.0);
    byte(e, 0x7d, 0);
    set_word(e, 0x110, 0xff);
    for offset in [0x118u32, 0x126, 0x145, 0x146, 0x14c, 0x14d] {
        byte(e, offset, 0);
    }
    set_word(e, 0x150, 0);
    e.mem.set_f32(field(this, 0x154), 0.0);
    e.mem.set_f32(field(this, 0x158), 0.0);
    for offset in [0x174u32, 0x175, 0x18d, 0x18c, 0xf0, 0xf1] {
        byte(e, offset, 0);
    }
    set_word(e, 0x1a4, 0);
    set_word(e, 0x1a8, 0);
    byte(e, 0x127, 0);
    set_word(e, 0xc0, 0);
    set_word(e, 0x148, 0);
    set_word(e, 0x70, 0);
    byte(e, 0x18e, 0);
    byte(e, 0x127, 0);
    set_word(e, 0x128, 0);
}

// Typed from 008ac680
/// Whether the actor's package offers services (`Script::GetOffersServiceConditionFunction` asks
/// it): the process's (`008d8520`) package (its slot 0x22c) or, for an interrupt package
/// (`00678610`), the package of the extra list (`0041cb10`), with bit 0 of its flags (`008840d0`).
pub fn package_offers_services(e: &mut Engine, this: Ptr) -> bool {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let mut package = e.vcall(process, 0x22c, &args![]).u32();
    if package != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_8610,
            forms::package::is_interrupt_package(e, package)
        )
    {
        let list = e.call(EXTRA_LIST, &args![this]).u32();
        package = typed_call!(
            extra_data::FAMILY,
            0x0041_cb10,
            extra_data::packages::package(e, list)
        );
    }
    package != 0
        && typed_call!(
            FAMILY,
            0x0088_40d0,
            actor_core_packages::package_flag_1(e, Ptr::new(package))
        )
}

// Typed from 008ac6f0
/// `Actor::IsInCombatantFaction` (Xbox PDB): whether a faction of the base form's list (base form
/// +0x30, its head node from `005d8a70`) and then of the extra data's faction changes (`0042e800`,
/// its list at +0xc, which stops at an empty item) passes `0047d7e0` (flag 4 at +0x34), skipping
/// those the changes have expelled (`00437080`).
pub fn is_in_combatant_faction(e: &mut Engine, this: Ptr) -> bool {
    let mut found = false;
    let base = base_form(e, this);
    let mut node = e.call(0x005d_8a70, &args![base.wrapping_add(0x30)]).u32();
    let list = e.call(EXTRA_LIST, &args![this]).u32();
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0042_e800,
        extra_data::more_setters::faction_changes(e, list)
    );
    let mut changes_node = if changes != 0 {
        e.mem.u32(changes.wrapping_add(0xc))
    } else {
        0
    };
    while node != 0 && !found {
        let entry = node_item(e, node);
        if entry != 0 && combatant(e, changes, entry) {
            found = true;
        }
        node = next_node(e, node);
    }
    while changes_node != 0 && node_item(e, changes_node) != 0 && !found {
        let entry = node_item(e, changes_node);
        if entry != 0 && combatant(e, changes, entry) {
            found = true;
        }
        changes_node = next_node(e, changes_node);
    }
    found
}

/// [`is_in_combatant_faction`]'s test of one faction entry (its faction the first word): not
/// expelled by the changes, and flag 4 set.
fn combatant(e: &mut Engine, changes: u32, entry: u32) -> bool {
    let faction = e.mem.u32(entry);
    (changes == 0 || !e.call(0x0043_7080, &args![changes, faction]).bool())
        && typed_call!(
            forms::FAMILY,
            0x0047_d7e0,
            forms::actor_base_data::faction_flag_4(e, faction)
        )
}
