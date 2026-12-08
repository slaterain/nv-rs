//! The reference's script, scale, ownership and encounter zone members (`005673c0` to `00567f40`):
//! `GetScriptPointer`, `GetScriptVariables`, `GetScale` and the scale setter, `GetOwner`,
//! `IsPartofEvilFaction`, `GetOwnershipGlobal` and `GetOwnershipRank` with the owner, global and rank
//! setters and the ownership's clear, `GetEncounterZone` and `SetEncounterZone`, `GetCalcLevel`,
//! the actor cause extra and the small field getters between (the base form's scale, the character
//! controller's two floats, the zone's rank and level). Most read or set an extra data of the
//! reference's `ExtraDataList`, the linked reference's after it.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Done in place: the reference's
//! extra data list (`005d43c0`, the reference plus 0x44). Called by address: a form's type
//! (`00401170`), as the reference's other members call it. Called with `typed_call!`: the extra data list's getters and setters (the extra data
//! family's), the leaves (the words at +0, +0x20 and +0x68), the parent cell (`008d6f30`), the zone's
//! owner (`009611e0`), the character controller and the player's 3D (the AI family's), the faction
//! tests (the forms family's), a setting's value, the bone's scale, the update record and the node's
//! update, the memory manager, `atof`, the `NiPointer`'s constructor, the first controller, and the
//! module's own functions where one calls another. Called by address: the functions with no native
//! body yet (the link `00568e50`, the furniture test `00568680`, the default zone `00546a90`, the
//! cell's and the world space's getters, the player's level, the zone's level fallback, the scale
//! setter's gate, the scrap heap and the text formatting, the player refresh). Virtual calls stay
//! virtual, but for the actor test (slot 0x100), which is the family's [`super::is_actor`].
//!
//! **Which thread.** Main for the scripts', the AI's and the menus' asks; the loaders' threads for
//! the scale a model load asks. Integers, but for the scale: `GetScale` multiplies the reference's
//! scale by the base form's through the x87 ([`x87_mul`], rounded by the control word, stored as a
//! float), and the scale setter rounds through text (`"%.2f"`, `atof`) and compares with the
//! exe's `double` limits as its `fcomp`s do (NaN kept). The floats loaded and stored go through the
//! x87's load (a signalling NaN comes out quiet).

use super::{base_form, is_actor, FAMILY, REFERENCE_EXTRA_LIST};
use crate::{ai, ai_queries, animation, crt, dispatch, draw_f, extra_data, forms, game_update};
use crate::{multibound, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_73c0, script_pointer(u32) -> u32),
        entry!(0x0056_73e0, script_variables(u32) -> u32),
        entry!(0x0056_7400, scale(u32) -> f32),
        entry!(0x0056_7470, base_scale(u32) -> f32),
        entry!(0x0056_7490, set_scale(u32, f32)),
        entry!(0x0056_7730, controller_float_550(u32) -> f32),
        entry!(0x0056_7750, controller_float_554(u32) -> f32),
        entry!(0x0056_7770, own_owner(u32) -> u32),
        entry!(0x0056_7790, owner(u32) -> u32),
        entry!(0x0056_78a0, is_part_of_evil_faction(u32) -> bool),
        entry!(0x0056_7960, ownership_global(u32) -> u32),
        entry!(0x0056_79f0, ownership_rank(u32) -> i32),
        entry!(0x0056_7ab0, zone_rank(u32) -> i32),
        entry!(0x0056_7ad0, set_owner(u32, u32)),
        entry!(0x0056_7b50, set_global(u32, u32)),
        entry!(0x0056_7bd0, set_rank(u32, i32)),
        entry!(0x0056_7c50, clear_ownership(u32)),
        entry!(0x0056_7d20, encounter_zone(u32) -> u32),
        entry!(0x0056_7d90, cell_encounter_zone(u32) -> u32),
        entry!(0x0056_7dd0, set_encounter_zone(u32, u32)),
        entry!(0x0056_7e10, calc_level(u32, u8) -> u32),
        entry!(0x0056_7ec0, zone_level(u32) -> u16),
        entry!(0x0056_7f00, actor_cause_controller(u32) -> u32),
        entry!(0x0056_7f40, set_actor_cause(u32, u32)),
    ]
}

/// `TESForm::GetType` (`00401170`).
const FORM_TYPE: u32 = 0x0040_1170;
/// `TESObjectREFR::fRefScale` (+0x3c).
const REF_SCALE: u32 = 0x3c;
/// The base form types with a scale of their own: `TESNPC` (`00944300`) and `TESCreature` (its
/// float at +0x13c, [`base_scale`]).
const FORM_TYPE_NPC: u8 = 0x2a;
const FORM_TYPE_CREATURE: u8 = 0x2b;
const NPC_SCALE: u32 = 0x0094_4300;
const CREATURE_SCALE: u32 = 0x13c;
/// The character controller's two floats the scale setter keeps.
const CONTROLLER_FLOAT_550: u32 = 0x550;
const CONTROLLER_FLOAT_554: u32 = 0x554;
/// The reference's slots: the changed-flags setter (0x48), its 3D (0x1d0), the actor's
/// controller rebuild pair (0x2a0, 0x1c4), its actor base (0x1a4), and the saved acquire object's
/// slot 0x290.
const SLOT_SET_CHANGED: u32 = 0x48;
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_CONTROLLER_DROP: u32 = 0x2a0;
const SLOT_CONTROLLER_BUILD: u32 = 0x1c4;
const SLOT_ACTOR_BASE: u32 = 0x1a4;
const SLOT_ACQUIRE_SET: u32 = 0x290;
/// The changed flags: scale (0x10), ownership (0x40), encounter zone, actor cause.
const CHANGED_SCALE: u32 = 0x10;
const CHANGED_OWNERSHIP: u32 = 0x40;
const CHANGED_ZONE: u32 = 0x2000_0000;
const CHANGED_ACTOR_CAUSE: u32 = 0x8000_0000;
/// The scale setter: its gate (`00444ed0`) and the base form type it lets on (4), the thread's
/// scrap heap (`00aa42e0`), its allocation (`(heap, size, alignment)`, alignment at `010a2720`) and
/// release, `sprintf` with a size (`00406d00`, `"%.2f"` at `01030018`), the limits (0.01 as a
/// `double` and a `float`, 10.0 likewise) and the player refresh (`00962450`).
const SCALE_GATE: u32 = 0x0044_4ed0;
const FORM_TYPE_GATE_PASSES: u8 = 4;
const SCRAP_HEAP_OF_THREAD: u32 = 0x00aa_42e0;
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_RELEASE: u32 = 0x00aa_5610;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const TEXT_SIZE: u32 = 0x20;
const FORMAT_TO_BUFFER: u32 = 0x0040_6d00;
const FORMAT_SIZE: u32 = 0x200;
const FORMAT_TWO_DECIMALS: u32 = 0x0103_0018;
const SCALE_MIN_DOUBLE: u32 = 0x0101_6408;
const SCALE_MIN_FLOAT: u32 = 0x0101_3ea4;
const SCALE_MAX_DOUBLE: u32 = 0x0102_0758;
const SCALE_MAX_FLOAT: u32 = 0x0101_7b78;
const REFRESH_PLAYER: u32 = 0x0096_2450;
/// JIP LN's G78 seam (`0x5674D5`).
const JIP_SCALE_SEAM: u32 = 0x0056_74d5;
/// The update record (`NiUpdateData`, 0xc bytes) the node gets after its scale.
const UPDATE_DATA_SIZE: u32 = 0xc;
/// The player (a global).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The link to another reference (`00568e50`) and the furniture test (`00568680`).
const LINK: u32 = 0x0056_8e50;
const IS_FURNITURE: u32 = 0x0056_8680;
/// The base form types that never take a zone's or a cell's owner.
const FORM_TYPE_1C: u8 = 0x1c;
const FORM_TYPE_15: u8 = 0x15;
/// The owner form types the evil test knows: `TESFaction` (8) and `TESNPC` (its
/// `TESActorBaseData` at +0x30).
const FORM_TYPE_FACTION: u8 = 8;
const ACTOR_BASE_DATA: u32 = 0x30;
/// The default zone (`00546a90`), the cell's owner, global, rank and zone, the reference's world
/// space and the world space's zone.
const DEFAULT_ZONE: u32 = 0x0054_6a90;
const CELL_OWNER: u32 = 0x0054_6a40;
const CELL_GLOBAL: u32 = 0x0054_6aa0;
const CELL_RANK: u32 = 0x0054_6ac0;
const CELL_ZONE: u32 = 0x0054_6c20;
const WORLD_SPACE: u32 = 0x0057_5d70;
const WORLD_SPACE_ZONE: u32 = 0x0045_8400;
/// `TESObjectREFR::pParentCell` (+0x40).
const PARENT_CELL: u32 = 0x40;
/// No rank.
const NO_RANK: i32 = -1;
/// An encounter zone's rank (+0x1c, signed) and level (+0x2c, a word), the level fallback.
const ZONE_RANK: u32 = 0x1c;
const ZONE_LEVEL: u32 = 0x2c;
const ZONE_LEVEL_FALLBACK: u32 = 0x0052_6190;
/// `GetCalcLevel`: the player's level, the counter and its two settings.
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
const CALC_LEVEL_COUNTER: u32 = 0x011c_a420;
const SETTING_COUNTER_LIMIT: u32 = 0x011c_a2b0;
const SETTING_COUNTER_RESTART: u32 = 0x011c_a31c;

/// The reference's extra data list (`005d43c0`).
#[inline]
fn extra_list(reference: u32) -> u32 {
    reference.wrapping_add(REFERENCE_EXTRA_LIST)
}

/// A form's type byte (`00401170`), by address as the reference's callers see it.
#[inline]
fn form_type(e: &mut Engine, form: u32) -> u8 {
    e.call(FORM_TYPE, &args![form]).u8()
}

/// The first word of the link (`00559450`).
#[inline]
fn link_target(e: &mut Engine, link: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link))
}

/// The reference's parent cell (`008d6f30`).
#[inline]
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// The zone unless it is none or the default zone.
#[inline]
fn own_zone(e: &mut Engine, zone: u32) -> bool {
    zone != 0 && zone != e.call(DEFAULT_ZONE, &args![]).u32()
}

// Typed from 005673c0
/// `TESObjectREFR::GetScriptPointer` (Xbox PDB), `thiscall(reference)`: the script of its extra
/// data list (`00418800`).
pub fn script_pointer(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8800,
        extra_data::access::script(e, extra_list(this))
    )
}

// Typed from 005673e0
/// `TESObjectREFR::GetScriptVariables` (Xbox PDB), `thiscall(reference)`: the script locals of its
/// extra data list (`00418830`).
pub fn script_variables(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8830,
        extra_data::access::script_locals(e, extra_list(this))
    )
}

// Typed from 00567400
/// `TESObjectREFR::GetScale` (Xbox PDB), `thiscall(reference)`: `fRefScale` (+0x3c), times the base
/// form's own scale for an NPC or a creature.
pub fn scale(e: &mut Engine, this: u32) -> f32 {
    let mut scale = x87_quiet_bits(e.mem.u32(this.wrapping_add(REF_SCALE)));
    let base = base_form(e, this);
    if base != 0 {
        let own = match form_type(e, base) {
            FORM_TYPE_NPC => Some(e.call(NPC_SCALE, &args![base]).f64()),
            FORM_TYPE_CREATURE => Some(x87_load32(
                typed_call!(FAMILY, 0x0056_7470, base_scale(e, base)).to_bits(),
            )),
            _ => None,
        };
        if let Some(own) = own {
            scale = x87_store32(x87_mul(own, x87_m32(scale)));
        }
    }
    f32::from_bits(x87_quiet_bits(scale))
}

// Typed from 00567470
/// `thiscall(form)`: the creature's scale (the float at +0x13c).
pub fn base_scale(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.wrapping_add(CREATURE_SCALE))))
}

/// The node's scale set (`00440490`) and a zero update record (`0043d410`) handed to its update
/// (`00a59c60`).
fn scale_node(e: &mut Engine, node: u32, scale: f32) {
    typed_call!(
        animation::FAMILY,
        0x0044_0490,
        animation::bone::set_scale(e, Ptr::new(node), scale)
    );
    e.with_stack(UPDATE_DATA_SIZE, |e, record| {
        let record = record.addr();
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, record, 0.0, 0, 0)
        );
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(node), record)
        );
    });
}

/// The thread's scrap heap (`00401020`, then `00aa42e0`).
fn scrap_heap(e: &mut Engine) -> u32 {
    let manager = typed_call!(
        draw_f::FAMILY,
        0x0040_1020,
        draw_f::memory::memory_manager(e)
    );
    e.call(SCRAP_HEAP_OF_THREAD, &args![manager]).u32()
}

// Typed from 00567490
/// `thiscall(reference, scale)`, `ret 4`: `fRefScale` set from `scale` rounded to two decimals
/// through text in a scrap-heap block and clamped to 0.01 .. 10.0, the reference marked changed
/// (0x10), and [`scale`] given to its 3D (both of the player's). An actor's character controller
/// keeps its floats at +0x550 and +0x554 across the rebuild (slots 0x2a0 and 0x1c4), and its saved
/// acquire object (`008d8520`) is handed a null `NiPointer` (slot 0x290). Nothing when the gate
/// (`00444ed0`) holds for a base form of a type other than 4.
pub fn set_scale(e: &mut Engine, this: u32, value: f32) {
    if e.call(SCALE_GATE, &args![this]).bool() && base_form(e, this) != 0 {
        let base = base_form(e, this);
        if form_type(e, base) != FORM_TYPE_GATE_PASSES {
            return;
        }
    }
    // JIP LN's G78 (a fix row): the handler answers the clamped scale's bits; the block, its
    // rounding, the clamps and the block's release are passed over.
    let jip_scale = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(JIP_SCALE_SEAM, &[value.to_bits()])
    } else {
        None
    };
    let (text, bits) = match jip_scale {
        Some(bits) => (None, bits),
        None => {
            let alignment = e.mem.u32(SCRAP_ALIGNMENT);
            let heap = scrap_heap(e);
            let text = e
                .call(SCRAP_HEAP_ALLOCATE, &args![heap, TEXT_SIZE, alignment])
                .u32();
            let wide = x87_load32(value.to_bits());
            e.call(
                FORMAT_TO_BUFFER,
                &args![text, FORMAT_SIZE, FORMAT_TWO_DECIMALS, wide],
            );
            let read = typed_call!(crt::FAMILY, 0x00ec_a573, crt::str2::atof(e, Ptr::new(text)));
            let mut bits = x87_store32(read);
            let low = f64::from_bits(e.mem.u64(SCALE_MIN_DOUBLE));
            if x87_load32(bits) < low {
                bits = x87_quiet_bits(e.mem.u32(SCALE_MIN_FLOAT));
            }
            let high = f64::from_bits(e.mem.u64(SCALE_MAX_DOUBLE));
            if x87_load32(bits) > high {
                bits = x87_quiet_bits(e.mem.u32(SCALE_MAX_FLOAT));
            }
            (Some(text), bits)
        }
    };
    e.mem.set_u32(this.wrapping_add(REF_SCALE), bits);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_SCALE]);
    let scale = typed_call!(FAMILY, 0x0056_7400, scale(e, this));
    let node = if this == e.mem.u32(PLAYER_POINTER) {
        let player = e.mem.u32(PLAYER_POINTER);
        let first_person = typed_call!(
            ai::FAMILY,
            0x0095_0bb0,
            ai::actor_update::player_3d(e, Ptr::new(player), 1)
        );
        if first_person != 0 {
            scale_node(e, first_person, scale);
        }
        let player = e.mem.u32(PLAYER_POINTER);
        typed_call!(
            ai::FAMILY,
            0x0095_0bb0,
            ai::actor_update::player_3d(e, Ptr::new(player), 0)
        )
    } else {
        e.vcall(this, SLOT_GET_3D, &args![]).u32()
    };
    if node != 0 {
        scale_node(e, node, scale);
        if is_actor(e, this) {
            keep_controller_floats(e, this);
        }
    }
    if let Some(text) = text {
        let heap = scrap_heap(e);
        e.call(SCRAP_HEAP_RELEASE, &args![heap, text]);
    }
}

/// The actor's part of [`set_scale`] (`0x56763C` .. `0x567709`).
fn keep_controller_floats(e: &mut Engine, actor: u32) {
    let controller = char_controller(e, actor);
    let (mut first, mut second) = (0u32, 0u32);
    if controller != 0 {
        first = typed_call!(FAMILY, 0x0056_7730, controller_float_550(e, controller)).to_bits();
        second = typed_call!(FAMILY, 0x0056_7750, controller_float_554(e, controller)).to_bits();
    }
    e.vcall(actor, SLOT_CONTROLLER_DROP, &args![]);
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let word = e.with_stack(4, |e, handle| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, handle, Ptr::new(0))
            );
            e.mem.u32(handle.addr())
        });
        e.vcall(acquire, SLOT_ACQUIRE_SET, &args![word]);
    }
    e.vcall(actor, SLOT_CONTROLLER_BUILD, &args![]);
    let controller = char_controller(e, actor);
    if controller != 0 {
        e.mem
            .set_u32(controller.wrapping_add(CONTROLLER_FLOAT_550), first);
        e.mem
            .set_u32(controller.wrapping_add(CONTROLLER_FLOAT_554), second);
    }
    if actor == e.mem.u32(PLAYER_POINTER) {
        let player = e.mem.u32(PLAYER_POINTER);
        e.call(REFRESH_PLAYER, &args![player]);
    }
}

/// `MobileObject::GetCharController` (`009306d0`).
#[inline]
fn char_controller(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0093_06d0,
        ai::mobile_object::char_controller(e, Ptr::new(actor))
    )
}

// Typed from 00567730
/// `thiscall(controller)`: the character controller's float at +0x550.
pub fn controller_float_550(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.wrapping_add(CONTROLLER_FLOAT_550)),
    ))
}

// Typed from 00567750
/// `thiscall(controller)`: the character controller's float at +0x554.
pub fn controller_float_554(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.wrapping_add(CONTROLLER_FLOAT_554)),
    ))
}

// Typed from 00567770
/// `thiscall(reference)`: the owner of its extra data list (`00418660`), 0 for none.
pub fn own_owner(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8660,
        extra_data::access::ownership(e, extra_list(this))
    )
}

// Typed from 00567790
/// `TESObjectREFR::GetOwner` (Xbox PDB), `thiscall(reference)`: its own owner; an actor's ends
/// there. Else that of the linked reference, then, for a reference that is not furniture with a
/// base form of a type other than 0x1c and 0x15, its encounter zone's (not the default zone) and
/// its parent cell's.
pub fn owner(e: &mut Engine, this: u32) -> u32 {
    let mut owner = typed_call!(FAMILY, 0x0056_7770, own_owner(e, this));
    if is_actor(e, this) {
        return owner;
    }
    if owner == 0 {
        let link = e.call(LINK, &args![this]).u32();
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            owner = typed_call!(FAMILY, 0x0056_7770, own_owner(e, target));
        }
    }
    if owner != 0 || e.call(IS_FURNITURE, &args![this]).bool() || base_form(e, this) == 0 {
        return owner;
    }
    let base = base_form(e, this);
    if form_type(e, base) == FORM_TYPE_1C {
        return owner;
    }
    let base = base_form(e, this);
    if form_type(e, base) == FORM_TYPE_15 {
        return owner;
    }
    let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
    if own_zone(e, zone) {
        owner = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(zone))
        );
    }
    if owner == 0 && parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        owner = e.call(CELL_OWNER, &args![cell]).u32();
    }
    owner
}

/// `TESActorBaseData::IsInEvilFactionsOnly` (`0047d740`) of an NPC.
#[inline]
fn npc_evil(e: &mut Engine, npc: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0047_d740,
        forms::actor_base_data::in_evil_factions_only(e, npc.wrapping_add(ACTOR_BASE_DATA))
    )
}

// Typed from 005678a0
/// `TESObjectREFR::IsPartofEvilFaction` (Xbox PDB), `thiscall(reference)`: an owner faction's flag
/// (`0047d7c0`) or an owner NPC's factions; without an owner, the factions of its actor base (slot
/// 0x1a4, else the base form) when that is an NPC.
pub fn is_part_of_evil_faction(e: &mut Engine, this: u32) -> bool {
    let owner = typed_call!(FAMILY, 0x0056_7790, owner(e, this));
    if owner != 0 {
        if form_type(e, owner) == FORM_TYPE_FACTION {
            return typed_call!(
                forms::FAMILY,
                0x0047_d7c0,
                forms::actor_base_data::faction_flag_2(e, owner)
            );
        }
        if form_type(e, owner) == FORM_TYPE_NPC {
            return npc_evil(e, owner);
        }
        return false;
    }
    let mut form = e.vcall(this, SLOT_ACTOR_BASE, &args![]).u32();
    if form == 0 {
        form = base_form(e, this);
    }
    form != 0 && form_type(e, form) == FORM_TYPE_NPC && npc_evil(e, form)
}

// Typed from 00567960
/// `TESObjectREFR::GetOwnershipGlobal` (Xbox PDB), `thiscall(reference)`: its global, else the
/// linked reference's, else its parent cell's.
pub fn ownership_global(e: &mut Engine, this: u32) -> u32 {
    let mut global = typed_call!(
        extra_data::FAMILY,
        0x0041_8690,
        extra_data::access::global(e, extra_list(this))
    );
    if global == 0 {
        let link = e.call(LINK, &args![this]).u32();
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            global = typed_call!(
                extra_data::FAMILY,
                0x0041_8690,
                extra_data::access::global(e, extra_list(target))
            );
        }
    }
    if global == 0 && parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        global = e.call(CELL_GLOBAL, &args![cell]).u32();
    }
    global
}

// Typed from 005679f0
/// `TESObjectREFR::GetOwnershipRank` (Xbox PDB), `thiscall(reference)`: its rank, else the linked
/// reference's, else its encounter zone's (not the default zone), else its parent cell's; 0 for
/// none (-1).
pub fn ownership_rank(e: &mut Engine, this: u32) -> i32 {
    let mut rank = typed_call!(
        extra_data::FAMILY,
        0x0041_86c0,
        extra_data::access::rank(e, extra_list(this))
    );
    if rank == NO_RANK {
        let link = e.call(LINK, &args![this]).u32();
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            rank = typed_call!(
                extra_data::FAMILY,
                0x0041_86c0,
                extra_data::access::rank(e, extra_list(target))
            );
        }
    }
    if rank == NO_RANK {
        let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
        if own_zone(e, zone) {
            rank = typed_call!(FAMILY, 0x0056_7ab0, zone_rank(e, zone));
        }
        if rank == NO_RANK && parent_cell(e, this) != 0 {
            let cell = parent_cell(e, this);
            rank = e.call(CELL_RANK, &args![cell]).i32();
        }
    }
    if rank == NO_RANK {
        rank = 0;
    }
    rank
}

// Typed from 00567ab0
/// `thiscall(zone)`: the encounter zone's rank (the signed byte at +0x1c).
pub fn zone_rank(e: &mut Engine, this: u32) -> i32 {
    i32::from(e.mem.u8(this.wrapping_add(ZONE_RANK)) as i8)
}

/// The linked reference of the ownership setters: `apply` on its extra data list, then it is marked
/// changed (0x40). The link's word is asked once per use, as the exe does.
fn on_linked(e: &mut Engine, this: u32, apply: impl FnOnce(&mut Engine, u32)) {
    let link = e.call(LINK, &args![this]).u32();
    if link != 0 && link_target(e, link) != 0 {
        apply(e, link);
        let target = link_target(e, link);
        e.vcall(target, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    }
}

/// The extra data list of the link's reference.
#[inline]
fn linked_list(e: &mut Engine, link: u32) -> u32 {
    extra_list(link_target(e, link))
}

fn put_owner(e: &mut Engine, list: u32, owner: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_9700,
        extra_data::access::set_ownership(e, list, owner)
    );
}

fn put_global(e: &mut Engine, list: u32, global: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_97d0,
        extra_data::access::set_global(e, list, global)
    );
}

fn put_rank(e: &mut Engine, list: u32, rank: i32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_98a0,
        extra_data::access::set_rank(e, list, rank)
    );
}

// Typed from 00567ad0
/// `thiscall(reference, owner)`, `ret 4`: the owner set (`00419700`), the reference marked changed
/// (0x40); the linked reference's owner cleared.
pub fn set_owner(e: &mut Engine, this: u32, owner: u32) {
    put_owner(e, extra_list(this), owner);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_owner(e, list, 0);
    });
}

// Typed from 00567b50
/// `TESObjectREFR::SetGlobal` (Xbox PDB), `thiscall(reference, global)`, `ret 4`: as [`set_owner`]
/// for the global (`004197d0`).
pub fn set_global(e: &mut Engine, this: u32, global: u32) {
    put_global(e, extra_list(this), global);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_global(e, list, 0);
    });
}

// Typed from 00567bd0
/// `thiscall(reference, rank)`, `ret 4`: as [`set_owner`] for the rank (`004198a0`), the linked
/// reference's set to none (-1).
pub fn set_rank(e: &mut Engine, this: u32, rank: i32) {
    put_rank(e, extra_list(this), rank);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_rank(e, list, NO_RANK);
    });
}

// Typed from 00567c50
/// `thiscall(reference)`: owner, global and rank cleared on the reference, which is marked changed
/// (0x40), then on the linked reference.
pub fn clear_ownership(e: &mut Engine, this: u32) {
    put_owner(e, extra_list(this), 0);
    put_global(e, extra_list(this), 0);
    put_rank(e, extra_list(this), NO_RANK);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_owner(e, list, 0);
        let list = linked_list(e, link);
        put_global(e, list, 0);
        let list = linked_list(e, link);
        put_rank(e, list, NO_RANK);
    });
}

// Typed from 00567d20
/// `TESObjectREFR::GetEncounterZone` (Xbox PDB), `thiscall(reference)`: its extra data list's zone
/// (`00421c30`), else its parent cell's (`00546c20`), else its world space's (`00458400`).
pub fn encounter_zone(e: &mut Engine, this: u32) -> u32 {
    let mut zone = typed_call!(
        extra_data::FAMILY,
        0x0042_1c30,
        extra_data::followers::encounter_zone(e, extra_list(this))
    );
    if zone != 0 {
        return zone;
    }
    if parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        zone = e.call(CELL_ZONE, &args![cell]).u32();
    }
    if zone == 0 && e.call(WORLD_SPACE, &args![this]).u32() != 0 {
        let world = e.call(WORLD_SPACE, &args![this]).u32();
        zone = e.call(WORLD_SPACE_ZONE, &args![world]).u32();
    }
    zone
}

// Typed from 00567d90
/// `thiscall(reference)`: its parent cell's zone (`pParentCell`, +0x40), else, with no cell, its
/// world space's, else 0.
pub fn cell_encounter_zone(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(this.wrapping_add(PARENT_CELL)) != 0 {
        let cell = e.mem.u32(this.wrapping_add(PARENT_CELL));
        return e.call(CELL_ZONE, &args![cell]).u32();
    }
    match e.call(WORLD_SPACE, &args![this]).u32() {
        0 => 0,
        world => e.call(WORLD_SPACE_ZONE, &args![world]).u32(),
    }
}

// Typed from 00567dd0
/// `TESObjectREFR::SetEncounterZone` (Xbox PDB), `thiscall(reference, zone)`, `ret 4`: the zone set
/// (`00421c60`), the reference marked changed (0x20000000).
pub fn set_encounter_zone(e: &mut Engine, this: u32, zone: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_1c60,
        extra_data::followers::set_encounter_zone(e, extra_list(this), zone)
    );
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_ZONE]);
}

/// A setting's integer (`0043d4d0` answers its address).
#[inline]
fn setting(e: &mut Engine, setting: u32) -> i32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.i32(at)
}

// Typed from 00567e10
/// `TESObjectREFR::GetCalcLevel` (Xbox PDB), `thiscall(reference, vary)`, `ret 4`: its encounter
/// zone's level (not the default zone's), else the player's (`0087f9f0`, a word); with `vary` the
/// counter at `011ca420` is stepped (past its limit setting, it restarts at minus the restart
/// setting) and added. At least 1.
pub fn calc_level(e: &mut Engine, this: u32, vary: u8) -> u32 {
    let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
    let mut level = if own_zone(e, zone) {
        u32::from(typed_call!(FAMILY, 0x0056_7ec0, zone_level(e, zone)))
    } else {
        let player = e.mem.u32(PLAYER_POINTER);
        e.call(PLAYER_LEVEL, &args![player]).u32() & 0xffff
    };
    if vary != 0 {
        let counter = e.mem.i32(CALC_LEVEL_COUNTER).wrapping_add(1);
        e.mem.set_i32(CALC_LEVEL_COUNTER, counter);
        let limit = setting(e, SETTING_COUNTER_LIMIT);
        if e.mem.i32(CALC_LEVEL_COUNTER) > limit {
            let restart = setting(e, SETTING_COUNTER_RESTART);
            e.mem.set_i32(CALC_LEVEL_COUNTER, restart.wrapping_mul(-1));
        }
        level = level.wrapping_add(e.mem.u32(CALC_LEVEL_COUNTER));
    }
    level.max(1)
}

// Typed from 00567ec0
/// `thiscall(zone)`: the encounter zone's level (the word at +0x2c), else its fallback
/// (`00526190`, a word).
pub fn zone_level(e: &mut Engine, this: u32) -> u16 {
    match e.mem.u16(this.wrapping_add(ZONE_LEVEL)) {
        0 => e.call(ZONE_LEVEL_FALLBACK, &args![this]).u16(),
        level => level,
    }
}

// Typed from 00567f00
/// `thiscall(reference)`: the first controller (`0043b230`) of its actor cause extra
/// (`0042e910`), 0 without one.
pub fn actor_cause_controller(e: &mut Engine, this: u32) -> u32 {
    let extra = typed_call!(
        extra_data::FAMILY,
        0x0042_e910,
        extra_data::more_setters::actor_cause(e, extra_list(this))
    );
    if extra == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(extra))
    )
    .addr()
}

// Typed from 00567f40
/// `thiscall(reference, cause)`, `ret 4`: the actor cause extra set (`0042e930`), the reference
/// marked changed (0x80000000).
pub fn set_actor_cause(e: &mut Engine, this: u32, cause: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_e930,
        extra_data::more_setters::set_actor_cause(e, extra_list(this), cause)
    );
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_ACTOR_CAUSE]);
}
