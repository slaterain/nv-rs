//! The reference's small members (`fallout shared/tesobjectrefr.cpp`, `0056a860` to `0056c8b0`): its
//! enable state parent and children (`CheckEnableParentLoop`, `UpdateEnableStateChildrenFlags`),
//! the merchant container, the dropped item link, the package start location, the respawn test of
//! the base form, the leveled creature's original base, the radio data's words, the large object
//! test, form flag `0x8000000`, the loaded data's flags, a fade node's reference, a multi-bound
//! room's joined list, and the record at +0x80 with its default (`011ca8b4`). Most read or set an
//! extra data of the reference's `ExtraDataList`.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Done in place: the reference's
//! extra data list (`005d43c0`, the reference plus 0x44) and a form's type (`00401170`, the byte at
//! +4). Called with `typed_call!`: the extra data list's getters and setters (the extra data
//! family's), the base form and the form's flag `0x800` and id (the leaves), `TESForm::SetDisabled`
//! and `ForceChange`, the form lookup by id, the bound size and the actor template test (the forms
//! family's), the created-id test (the save family's), a node's children (the dispatch family's),
//! the exact type test (the multi-bound family's) and the `NiPointer`'s constructor and destructor,
//! and the module's own functions where one calls another. Called by address: the functions with
//! no native body yet (`GetRefPersists` `005653d0`, `004013e0`, the visited set's members, the
//! cast, `00461580`, `00564e60`, `00444ed0`, the joined list's add), the enable state parent's
//! flag set (`0041db50`, handed the byte as the exe hands it, where its native body takes a
//! `bool`), and the recursion of `UpdateEnableStateChildrenFlags`, as the exe makes it. Virtual calls stay virtual, but for the
//! actor test (slot 0x100), which is the family's [`super::is_actor`].
//!
//! **Which thread.** Main for the cell's and the scripts' work, the loaders' threads for what a
//! reference's load asks. Integers, but for three: the package start location's z rotation goes on
//! through the x87's load and store (a signalling NaN comes out quiet), the radio data's floats are
//! returned as loaded, and the large object test compares the bound size with `700.0` (`010300a8`)
//! as the exe's `fcomp` does, NaN not greater. No arithmetic, so no rounding rule applies.

use super::{base_form, is_actor, FAMILY, REFERENCE_EXTRA_LIST};
use crate::{animation, dispatch, extra_data, forms, multibound, save};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_a860, has_word_80(u32) -> bool),
        entry!(0x0056_a880, word_80_or_default(u32) -> u32),
        entry!(0x0056_a8c0, default_record() -> u32),
        entry!(0x0056_a8d0, drop_decal_nodes(u32)),
        entry!(0x0056_a990, merchant_container(u32) -> u32),
        entry!(0x0056_a9b0, set_merchant_container(u32, u32)),
        entry!(0x0056_a9f0, enable_state_parent(u32) -> u32),
        entry!(0x0056_aa10, set_enable_state_parent(u32, u32)),
        entry!(0x0056_aa70, parent_flag_0(u32) -> bool),
        entry!(0x0056_aa90, set_parent_flag_0(u32, u8)),
        entry!(0x0056_aac0, check_enable_parent_loop(u32) -> bool),
        entry!(0x0056_ac00, update_enable_state_children_flags(u32)),
        entry!(0x0056_ac90, enable_children(u32) -> u32),
        entry!(0x0056_acb0, add_dropped_item(u32, u32)),
        entry!(0x0056_ad30, package_start_location_world(u32) -> u32),
        entry!(0x0056_ad80, package_start_location_interior_cell(u32) -> u32),
        entry!(0x0056_add0, package_start_location_coord(u32) -> u32),
        entry!(0x0056_ae10, set_package_start_location(u32, u32, u32, u32, f32)),
        entry!(0x0056_ae60, base_respawns(u32) -> bool),
        entry!(0x0056_af00, actor_base_respawns(u32) -> bool),
        entry!(0x0056_af20, container_respawns(u32) -> bool),
        entry!(0x0056_af40, leveled_or_templated(u32) -> bool),
        entry!(0x0056_afc0, has_leveled_creature(u32) -> u8),
        entry!(0x0056_b020, set_leveled_creature(u32, u32, u32)),
        entry!(0x0056_b0b0, restore_leveled_creature_original_base(u32)),
        entry!(0x0056_b140, radio_data_c(u32) -> u32),
        entry!(0x0056_b190, radio_data_0(u32) -> f32),
        entry!(0x0056_b1d0, radio_data_8(u32) -> f32),
        entry!(0x0056_b210, radio_data_4(u32) -> u32),
        entry!(0x0056_b250, is_large_object(u32) -> bool),
        entry!(0x0056_c760, form_flag_8000000(u32) -> bool),
        entry!(0x0056_c780, set_form_flag_8000000(u32, u8)),
        entry!(0x0056_c7d0, set_fade_node_reference(u32, u32)),
        entry!(0x0056_c810, add_joined_multi_bound(u32, u32)),
        entry!(0x0056_c880, set_loaded_flags(u32, u32, u8)),
        entry!(0x0056_c8b0, loaded_data_set_flags(u32, u32, u8)),
    ]
}

/// The record at +0x80 and the default one in `.data` that stands for none.
const RECORD_80: u32 = 0x80;
const DEFAULT_RECORD: u32 = 0x011c_a8b4;
/// The reference's slots: its 3D (0x1d0), its position (0x1f4), the changed-flags setters (0x48,
/// and 0x4c the base form test's caller uses), and 0x160, which keeps an item from being dropped.
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_SET_CHANGED: u32 = 0x48;
const SLOT_FORCE_CHANGED: u32 = 0x4c;
const SLOT_NOT_DROPPABLE: u32 = 0x160;
/// The scene graph object as a node (+0xc), a node's slot 0xf8 that clears a child's place
/// (`(index, 0)`), and the type of the children dropped (the decal node's `NiRTTI`).
const SLOT_AS_NODE: u32 = 0xc;
const SLOT_SET_CHILD: u32 = 0xf8;
const DECAL_NODE_RTTI: u32 = 0x011c_7d34;
/// The enable state parent's flag set (`ExtraDataList`, `thiscall(list, byte)`).
const SET_PARENT_FLAG_0: u32 = 0x0041_db50;
/// `TESObjectREFR::GetRefPersists` (Xbox PDB).
const GET_REF_PERSISTS: u32 = 0x0056_53d0;
/// The global whose reference never holds dropped items (the player).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The dropped item's changed flag.
const CHANGED_DROPPED: u32 = 0x8000_0000;
/// The package start location's changed flag, and the two form types its getters accept
/// (`TESWorldSpace` and `TESObjectCELL`). Its position follows its form (+4).
const CHANGED_PACKAGE_START: u32 = 0x800;
const FORM_TYPE_WORLD: u8 = 0x41;
const FORM_TYPE_CELL: u8 = 0x39;
const START_LOCATION_POSITION: u32 = 4;
/// The visited set of `CheckEnableParentLoop` (16 bytes, built with `0x25`), its add of a link with
/// 1, its test of a link (a flag byte it writes) and its destructor.
const VISITED_SIZE: u32 = 0x10;
const VISITED_BUILD: u32 = 0x0057_c470;
const VISITED_ARGUMENT: u32 = 0x25;
const VISITED_ADD: u32 = 0x0084_d310;
const VISITED_TEST: u32 = 0x0057_c850;
const VISITED_DROP: u32 = 0x0057_c8d0;
const SEEN_SIZE: u32 = 4;
/// The test that decides whether a link is followed as a reference (`004013e0`, form flag 8).
const LINK_IS_LOADED: u32 = 0x0040_13e0;
/// `__RTDynamicCast(object, 0, TESForm, TESObjectREFR, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The form types of the respawn test: `TESObjectCONT` (its flags byte at +0x98, respawn bit 2),
/// `TESNPC` and `TESCreature` (their `TESActorBaseData` at +0x30, whose flag 8 `00461580` tests).
const FORM_TYPE_CONTAINER: u8 = 0x1b;
const FORM_TYPE_NPC: u8 = 0x2a;
const FORM_TYPE_CREATURE: u8 = 0x2b;
const CONTAINER_FLAGS: u32 = 0x98;
const CONTAINER_RESPAWNS: u8 = 2;
const ACTOR_BASE_DATA: u32 = 0x30;
const ACTOR_BASE_FLAG_TEST: u32 = 0x0046_1580;
const ACTOR_BASE_RESPAWNS: u32 = 8;
/// The base form's slot 0xf8 (whether it is an actor base).
const SLOT_BASE_TEST: u32 = 0xf8;
/// The leveled creature's changed flag.
const CHANGED_LEVELED: u32 = 0x40000;
/// The reference's base form (`pObjectReference`, +0x20), the data handler (a global) whose
/// created-id test decides the restore, and the old base form's slot 0x10 (with 1).
const BASE_FORM: u32 = 0x20;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const SLOT_BASE_10: u32 = 0x10;
/// The radio data record's words: a float (+0), the word that must be 0 (+4), a float (+8), a word
/// (+0xc).
const RADIO_FLOAT_0: u32 = 0;
const RADIO_WORD_4: u32 = 4;
const RADIO_FLOAT_8: u32 = 8;
const RADIO_WORD_C: u32 = 0xc;
/// The large object test's other tests and the size it compares with (`700.0`, a double).
const LARGE_FIRST_TEST: u32 = 0x0056_4e60;
const LARGE_SECOND_TEST: u32 = 0x0044_4ed0;
const LARGE_SIZE: u32 = 0x0103_00a8;
/// `TESForm::iFormFlags` (Xbox PDB, +8) and its flag `0x8000000`.
const FORM_FLAGS: u32 = 8;
const FORM_FLAG_8000000: u32 = 0x0800_0000;
/// A fade node's reference (+0xcc).
const FADE_NODE_REFERENCE: u32 = 0xcc;
/// `BSMultiBoundRoom`'s joined multi-bound list (+0xd0) and its add at the tail.
const JOINED_MULTI_BOUNDS: u32 = 0xd0;
const LIST_ADD_TAIL: u32 = 0x0057_c590;
const POINTER_SIZE: u32 = 4;
/// The reference's `pLoadedData` (+0x64) and `LOADED_REF_DATA::iFlags` (+0x10).
const LOADED_DATA: u32 = 0x64;
const LOADED_FLAGS: u32 = 0x10;

/// The reference's extra data list (`005d43c0`).
#[inline]
fn extra_list(reference: u32) -> u32 {
    reference.wrapping_add(REFERENCE_EXTRA_LIST)
}

/// A form's type byte (`00401170`).
#[inline]
fn form_type(e: &Engine, form: u32) -> u8 {
    e.mem.u8(form.wrapping_add(4))
}

/// `GetRefPersists` of a non-null `other`: whether a setter may hand it on (always for null).
#[inline]
fn may_link(e: &mut Engine, other: u32) -> bool {
    other == 0 || e.call(GET_REF_PERSISTS, &args![other]).bool()
}

// Typed from 0056a860
/// `thiscall(this)`: whether the record at +0x80 is set (a decal's impact data holder).
pub fn has_word_80(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(RECORD_80)) != 0
}

// Typed from 0056a880
/// `thiscall(this)`: the record at +0x80, or [`default_record`] when it is null.
pub fn word_80_or_default(e: &mut Engine, this: u32) -> u32 {
    match e.mem.u32(this.wrapping_add(RECORD_80)) {
        0 => typed_call!(FAMILY, 0x0056_a8c0, default_record(e)),
        record => record,
    }
}

// Typed from 0056a8c0
/// The default record (`011ca8b4`, in `.data`); no arguments.
pub fn default_record(_e: &mut Engine) -> u32 {
    DEFAULT_RECORD
}

// Typed from 0056a8d0
/// `thiscall(reference)`: every child of the reference's 3D (slot 0x1d0, as a node by its slot 0xc)
/// whose type is exactly the decal node's (`0045bad0`) has its parent list cleared (`0050f5a0`)
/// and its place in the node cleared (the node's slot 0xf8). The child count (`0043b480`) is asked
/// before each step.
pub fn drop_decal_nodes(e: &mut Engine, this: u32) {
    let root = e.vcall(this, SLOT_GET_3D, &args![]).u32();
    let node = if root == 0 {
        0
    } else {
        e.vcall(root, SLOT_AS_NODE, &args![]).u32()
    };
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0043_b480,
            dispatch::scene::child_count(e, Ptr::new(node))
        ))
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, Ptr::new(node), index)
        );
        if !child.is_null()
            && typed_call!(
                multibound::FAMILY,
                0x0045_bad0,
                multibound::getters::is_exactly(e, DECAL_NODE_RTTI, child)
            )
        {
            typed_call!(
                forms::FAMILY,
                0x0050_f5a0,
                forms::object::clear_parent_list(e, child.addr())
            );
            e.vcall(node, SLOT_SET_CHILD, &args![index, 0u32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0056a990
/// `thiscall(reference)`: the merchant container of its extra data list (`00421400`).
pub fn merchant_container(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0042_1400,
        extra_data::followers::merchant_container(e, extra_list(this))
    )
}

// Typed from 0056a9b0
/// `thiscall(reference, other)`, `ret 4`: `other` set as the merchant container (`00421430`) unless
/// it is a reference that does not persist (`GetRefPersists`).
pub fn set_merchant_container(e: &mut Engine, this: u32, other: u32) {
    if !may_link(e, other) {
        return;
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_1430,
        extra_data::followers::set_merchant_container(e, extra_list(this), other)
    );
}

// Typed from 0056a9f0
/// `thiscall(reference)`: the enable state parent of its extra data list (`0041da10`), or 0.
pub fn enable_state_parent(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_da10,
        extra_data::packages::enable_state_parent(e, extra_list(this))
    )
}

// Typed from 0056aa10
/// `thiscall(reference, other)`, `ret 4`: the reference taken out of its enable state parent's
/// children (`0041dda0`), then `other` set as its parent (`0041da40`) unless it is a reference that
/// does not persist.
pub fn set_enable_state_parent(e: &mut Engine, this: u32, other: u32) {
    let parent = typed_call!(FAMILY, 0x0056_a9f0, enable_state_parent(e, this));
    if parent != 0 {
        typed_call!(
            extra_data::FAMILY,
            0x0041_dda0,
            extra_data::links::remove_enable_child(e, extra_list(parent), this)
        );
    }
    if !may_link(e, other) {
        return;
    }
    typed_call!(
        extra_data::FAMILY,
        0x0041_da40,
        extra_data::packages::set_enable_state_parent(e, extra_list(this), other)
    );
}

// Typed from 0056aa70
/// `thiscall(reference)`: bit 0 of its enable state parent's flags (`0041db00`, the parent's state
/// taken inverted).
pub fn parent_flag_0(e: &mut Engine, this: u32) -> bool {
    typed_call!(
        extra_data::FAMILY,
        0x0041_db00,
        extra_data::links::parent_flag_0(e, extra_list(this))
    )
}

// Typed from 0056aa90
/// `thiscall(reference, flag)`, `ret 4`: bit 0 of its enable state parent's flags set to `flag`
/// (`0041db50`).
pub fn set_parent_flag_0(e: &mut Engine, this: u32, flag: u8) {
    // By address: the exe hands on the byte as it is (`movzx`, `0056aa97`), which the extra data
    // family's native body would take as a `bool`.
    e.call(SET_PARENT_FLAG_0, &args![extra_list(this), u32::from(flag)]);
}

// Typed from 0056aac0
/// `TESObjectREFR::CheckEnableParentLoop` (Xbox PDB), `thiscall(reference)`: false when the chain
/// of enable state parents leads back to the reference. Each link is added to a visited set; a link
/// that `004013e0` accepts goes on to its own parent, any other to its parent's form by id cast to
/// a reference. The walk ends at a null link, or when the set says the link was seen.
pub fn check_enable_parent_loop(e: &mut Engine, this: u32) -> bool {
    e.with_stack(VISITED_SIZE, |e, visited| {
        e.with_stack(SEEN_SIZE, |e, seen| {
            let visited = visited.addr();
            let seen = seen.addr();
            let mut acyclic = true;
            e.call(VISITED_BUILD, &args![visited, VISITED_ARGUMENT]);
            let mut link = typed_call!(FAMILY, 0x0056_a9f0, enable_state_parent(e, this));
            while link != 0 && acyclic {
                if link == this {
                    acyclic = false;
                    continue;
                }
                e.call(VISITED_ADD, &args![visited, link, 1u32]);
                if e.call(LINK_IS_LOADED, &args![link]).bool() {
                    link = typed_call!(FAMILY, 0x0056_a9f0, enable_state_parent(e, link));
                } else {
                    let parent = typed_call!(FAMILY, 0x0056_a9f0, enable_state_parent(e, link));
                    link = if parent == 0 {
                        0
                    } else {
                        let form = typed_call!(
                            forms::FAMILY,
                            0x0048_39c0,
                            forms::tesform::form_by_id(e, parent)
                        );
                        e.call(
                            RT_DYNAMIC_CAST,
                            &args![form, 0u32, RTTI_TES_FORM, RTTI_TES_OBJECT_REFR, 0u32],
                        )
                        .u32()
                    };
                }
                e.mem.set_u8(seen, 0);
                if link != 0
                    && e.call(VISITED_TEST, &args![visited, link, seen]).bool()
                    && e.mem.u8(seen) != 0
                {
                    link = 0;
                }
            }
            e.call(VISITED_DROP, &args![visited]);
            acyclic
        })
    })
}

// Typed from 0056ac00
/// `TESObjectREFR::UpdateEnableStateChildrenFlags` (Xbox PDB), `thiscall(reference)`: each child of
/// the enable state children's list whose disabled flag (form flag `0x800`) differs from the
/// reference's (inverted when the child's [`parent_flag_0`] is set) gets it (`SetDisabled`) and
/// its own children after it, by address as the exe recurses.
pub fn update_enable_state_children_flags(e: &mut Engine, this: u32) {
    let mut node = typed_call!(FAMILY, 0x0056_ac90, enable_children(e, this));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let child = e.mem.u32(slot);
        if child != 0 {
            let mut disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this));
            if typed_call!(FAMILY, 0x0056_aa70, parent_flag_0(e, child)) {
                disabled = !disabled;
            }
            if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, child)) != disabled {
                typed_call!(
                    forms::FAMILY,
                    0x0048_4af0,
                    forms::tesform::set_disabled(e, child, disabled)
                );
                e.call(0x0056_ac00, &args![child]);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0056ac90
/// `thiscall(reference)`: the head of its enable state children's list (`0041dca0`), or null.
pub fn enable_children(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_dca0,
        extra_data::links::enable_children(e, extra_list(this))
    )
}

// Typed from 0056acb0
/// `cdecl(holder, item)`: an `item` that does not persist and whose slot 0x160 is false is added to
/// the dropped items of `holder` (`0041e000`), which becomes its dropper (`0041de40`), and is marked
/// changed (slot 0x48, `0x80000000`); nothing for a null one, a null holder or the player.
pub fn add_dropped_item(e: &mut Engine, holder: u32, item: u32) {
    if item == 0 || holder == 0 || holder == e.global::<u32>(PLAYER_POINTER) {
        return;
    }
    if e.call(GET_REF_PERSISTS, &args![item]).bool() {
        return;
    }
    if e.vcall(item, SLOT_NOT_DROPPABLE, &args![]).bool() {
        return;
    }
    typed_call!(
        extra_data::FAMILY,
        0x0041_e000,
        extra_data::links::add_to_dropped_items(e, extra_list(holder), item)
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_de40,
        extra_data::links::add_dropped_item(e, extra_list(item), holder)
    );
    e.vcall(item, SLOT_SET_CHANGED, &args![CHANGED_DROPPED]);
}

/// The package start location's form (`00418b70`, its first word) when it has the type `kind`.
fn start_location_of_type(e: &mut Engine, this: u32, kind: u8) -> u32 {
    let record = typed_call!(
        extra_data::FAMILY,
        0x0041_8b70,
        extra_data::access::package_start_location(e, extra_list(this))
    );
    if record == 0 {
        return 0;
    }
    let form = e.mem.u32(record);
    if form != 0 && form_type(e, form) == kind {
        form
    } else {
        0
    }
}

// Typed from 0056ad30
/// `TESObjectREFR::GetPackageStartLocationWorld` (Xbox PDB), `thiscall(reference)`: the package
/// start location's form when it is a world space (type 0x41), else 0.
pub fn package_start_location_world(e: &mut Engine, this: u32) -> u32 {
    start_location_of_type(e, this, FORM_TYPE_WORLD)
}

// Typed from 0056ad80
/// `TESObjectREFR::GetPackageStartLocationInteriorCell` (Xbox PDB), `thiscall(reference)`: the
/// package start location's form when it is a cell (type 0x39), else 0.
pub fn package_start_location_interior_cell(e: &mut Engine, this: u32) -> u32 {
    start_location_of_type(e, this, FORM_TYPE_CELL)
}

// Typed from 0056add0
/// `TESObjectREFR::GetPackageStartLocationCoord` (Xbox PDB), `thiscall(reference)`: the package
/// start location's position (+4), or without one the reference's (slot 0x1f4).
pub fn package_start_location_coord(e: &mut Engine, this: u32) -> u32 {
    let record = typed_call!(
        extra_data::FAMILY,
        0x0041_8b70,
        extra_data::access::package_start_location(e, extra_list(this))
    );
    if record != 0 {
        record.wrapping_add(START_LOCATION_POSITION)
    } else {
        e.vcall(this, SLOT_POSITION, &args![]).u32()
    }
}

// Typed from 0056ae10
/// `TESObjectREFR::SetPackageStartLocation` (Xbox PDB), `thiscall(reference, form, cell, position,
/// z_rot)`, `ret 0x10`: the extra data list's (`0041ad00`), `z_rot` handed on through an x87 load
/// and store, then the reference marked changed (slot 0x48, `0x800`).
pub fn set_package_start_location(
    e: &mut Engine,
    this: u32,
    form: u32,
    cell: u32,
    position: u32,
    z_rot: f32,
) {
    let z_rot = x87_quiet(z_rot);
    typed_call!(
        extra_data::FAMILY,
        0x0041_ad00,
        extra_data::setters::set_package_start_location(
            e,
            extra_list(this),
            form,
            cell,
            position,
            z_rot
        )
    );
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_PACKAGE_START]);
}

// Typed from 0056ae60
/// `thiscall(reference)`: whether the reference's base form respawns: false for a leveled or
/// templated one ([`leveled_or_templated`]) or none; a container's flag ([`container_respawns`]),
/// an NPC's or creature's ([`actor_base_respawns`] of its `TESActorBaseData`), false for any other
/// type. The base form is read again (`007af430`) before each step, as the exe reads it.
pub fn base_respawns(e: &mut Engine, this: u32) -> bool {
    if typed_call!(FAMILY, 0x0056_af40, leveled_or_templated(e, this)) || base_form(e, this) == 0 {
        return false;
    }
    let base = base_form(e, this);
    match form_type(e, base) {
        FORM_TYPE_CONTAINER => match base_form(e, this) {
            0 => false,
            base => typed_call!(FAMILY, 0x0056_af20, container_respawns(e, base)),
        },
        FORM_TYPE_NPC | FORM_TYPE_CREATURE => match base_form(e, this) {
            0 => false,
            base => typed_call!(
                FAMILY,
                0x0056_af00,
                actor_base_respawns(e, base.wrapping_add(ACTOR_BASE_DATA))
            ),
        },
        _ => false,
    }
}

// Typed from 0056af00
/// `thiscall(actor base data)`: its flag 8 (`00461580`).
pub fn actor_base_respawns(e: &mut Engine, this: u32) -> bool {
    e.call(ACTOR_BASE_FLAG_TEST, &args![this, ACTOR_BASE_RESPAWNS])
        .bool()
}

// Typed from 0056af20
/// `thiscall(container)`: bit 2 of its flags byte (+0x98).
pub fn container_respawns(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(CONTAINER_FLAGS)) & CONTAINER_RESPAWNS != 0
}

// Typed from 0056af40
/// `thiscall(reference)`: for a base form whose slot 0xf8 holds, whether the extra data list has a
/// leveled creature (`004216d0`) or the base form's `TESActorBaseData` (+0x30) a template
/// (`0047cdb0`).
pub fn leveled_or_templated(e: &mut Engine, this: u32) -> bool {
    if base_form(e, this) == 0 {
        return false;
    }
    let base = base_form(e, this);
    if !e.vcall(base, SLOT_BASE_TEST, &args![]).bool() {
        return false;
    }
    if typed_call!(
        extra_data::FAMILY,
        0x0042_16d0,
        extra_data::followers::has_leveled_creature(e, extra_list(this))
    ) {
        return true;
    }
    let base = base_form(e, this);
    typed_call!(
        forms::FAMILY,
        0x0047_cdb0,
        forms::actor_base_data::has_actor_template_again(e, base.wrapping_add(ACTOR_BASE_DATA))
    )
}

// Typed from 0056afc0
/// `thiscall(reference)`: for a base form whose slot 0xf8 holds, whether the extra data list has a
/// leveled creature (`004216d0`).
pub fn has_leveled_creature(e: &mut Engine, this: u32) -> u8 {
    if base_form(e, this) == 0 {
        return 0;
    }
    let base = base_form(e, this);
    if !e.vcall(base, SLOT_BASE_TEST, &args![]).bool() {
        return 0;
    }
    u8::from(typed_call!(
        extra_data::FAMILY,
        0x0042_16d0,
        extra_data::followers::has_leveled_creature(e, extra_list(this))
    ))
}

// Typed from 0056b020
/// `thiscall(reference, original base, modifier)`, `ret 8`: for a base form whose slot 0xf8 holds,
/// the reference marked changed with `0x40000` (`TESForm::ForceChange` when both words are set,
/// else slot 0x4c) and both words given to the extra data list's leveled creature (`00421750`).
pub fn set_leveled_creature(e: &mut Engine, this: u32, first: u32, second: u32) {
    if base_form(e, this) == 0 {
        return;
    }
    let base = base_form(e, this);
    if !e.vcall(base, SLOT_BASE_TEST, &args![]).bool() {
        return;
    }
    if first != 0 && second != 0 {
        typed_call!(
            forms::FAMILY,
            0x0048_4b90,
            forms::tesform::force_change(e, this, CHANGED_LEVELED)
        );
    } else {
        e.vcall(this, SLOT_FORCE_CHANGED, &args![CHANGED_LEVELED]);
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_1750,
        extra_data::followers::set_leveled_creature(e, extra_list(this), first, second)
    );
}

// Typed from 0056b0b0
/// `TESObjectREFR::RestoreLeveledCreatureOriginalBase` (Xbox PDB), `thiscall(reference)`: for a
/// base form (+0x20) with a created id (the data handler's test, `00469860`) and a leveled or
/// templated one ([`leveled_or_templated`]), the old base form's slot 0x10 with 1 (its answer
/// unused), then the base form replaced by the extra data list's original base (`004216f0`).
pub fn restore_leveled_creature_original_base(e: &mut Engine, this: u32) {
    let base = e.mem.u32(this.wrapping_add(BASE_FORM));
    if base == 0 {
        return;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    if !typed_call!(
        save::FAMILY,
        0x0046_9860,
        save::refs::is_created_id(e, Ptr::new(handler), id)
    ) {
        return;
    }
    if !typed_call!(FAMILY, 0x0056_af40, leveled_or_templated(e, this)) {
        return;
    }
    let old = e.mem.u32(this.wrapping_add(BASE_FORM));
    if old != 0 {
        e.vcall(old, SLOT_BASE_10, &args![1u32]);
    }
    let original = typed_call!(
        extra_data::FAMILY,
        0x0042_16f0,
        extra_data::followers::lev_crea_original_base(e, extra_list(this))
    );
    e.mem.set_u32(this.wrapping_add(BASE_FORM), original);
}

/// The extra data list's radio data record (`004182e0`), or null.
fn radio_data(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_82e0,
        extra_data::access::radio_data(e, extra_list(this))
    )
}

/// The radio data record when its word at +4 is 0, else null.
fn radio_data_with_word_4_clear(e: &mut Engine, this: u32) -> u32 {
    let record = radio_data(e, this);
    if record != 0 && e.mem.u32(record.wrapping_add(RADIO_WORD_4)) == 0 {
        record
    } else {
        0
    }
}

// Typed from 0056b140
/// `thiscall(reference)`: the radio data's word at +0xc when its word at +4 is 0, else 0.
pub fn radio_data_c(e: &mut Engine, this: u32) -> u32 {
    match radio_data_with_word_4_clear(e, this) {
        0 => 0,
        record => e.mem.u32(record.wrapping_add(RADIO_WORD_C)),
    }
}

// Typed from 0056b190
/// `thiscall(reference)`: the radio data's float at +0 when its word at +4 is 0, else 0.0.
pub fn radio_data_0(e: &mut Engine, this: u32) -> f32 {
    match radio_data_with_word_4_clear(e, this) {
        0 => 0.0,
        record => e.mem.f32(record.wrapping_add(RADIO_FLOAT_0)),
    }
}

// Typed from 0056b1d0
/// `thiscall(reference)`: the radio data's float at +8 when its word at +4 is 0, else 0.0.
pub fn radio_data_8(e: &mut Engine, this: u32) -> f32 {
    match radio_data_with_word_4_clear(e, this) {
        0 => 0.0,
        record => e.mem.f32(record.wrapping_add(RADIO_FLOAT_8)),
    }
}

// Typed from 0056b210
/// `thiscall(reference)`: the radio data's word at +4, or 0 without one.
pub fn radio_data_4(e: &mut Engine, this: u32) -> u32 {
    match radio_data(e, this) {
        0 => 0,
        record => e.mem.u32(record.wrapping_add(RADIO_WORD_4)),
    }
}

// Typed from 0056b250
/// `thiscall(reference)`: true when `00564e60` holds; otherwise false for an actor (slot 0x100),
/// when `00444ed0` holds or without a base form, else whether the base form's bound size
/// (`0050ebf0`) is greater than the double at `010300a8` (700.0).
pub fn is_large_object(e: &mut Engine, this: u32) -> bool {
    if e.call(LARGE_FIRST_TEST, &args![this]).bool() {
        return true;
    }
    if is_actor(e, this) || e.call(LARGE_SECOND_TEST, &args![this]).bool() {
        return false;
    }
    if base_form(e, this) == 0 {
        return false;
    }
    let base = base_form(e, this);
    let size = typed_call!(
        forms::FAMILY,
        0x0050_ebf0,
        forms::object::bound_size(e, base)
    );
    f64::from(size) > e.mem.f64(LARGE_SIZE)
}

// Typed from 0056c760
/// `thiscall(form)`: whether its form flag `0x8000000` is set.
pub fn form_flag_8000000(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(FORM_FLAGS)) & FORM_FLAG_8000000 != 0
}

// Typed from 0056c780
/// `thiscall(form, flag)`, `ret 4`: its form flag `0x8000000` set (`flag` non-zero) or cleared.
pub fn set_form_flag_8000000(e: &mut Engine, this: u32, flag: u8) {
    let at = this.wrapping_add(FORM_FLAGS);
    let flags = e.mem.u32(at);
    let flags = if flag != 0 {
        flags | FORM_FLAG_8000000
    } else {
        flags & !FORM_FLAG_8000000
    };
    e.mem.set_u32(at, flags);
}

// Typed from 0056c7d0
/// `thiscall(fade node, reference)`, `ret 4`: the node's reference (+0xcc) set.
pub fn set_fade_node_reference(e: &mut Engine, this: u32, reference: u32) {
    e.mem
        .set_u32(this.wrapping_add(FADE_NODE_REFERENCE), reference);
}

// Typed from 0056c810
/// `BSMultiBoundRoom::AddJoinedMultiBound` (Xbox PDB), `thiscall(room, multi bound)`, `ret 4`: an
/// `NiPointer` to `multi_bound` (a local, `00633c90`) added at the tail of the joined list (+0xd0,
/// `0057c590`), then released (`0045cec0`).
pub fn add_joined_multi_bound(e: &mut Engine, this: u32, multi_bound: u32) {
    e.with_stack(POINTER_SIZE, |e, pointer| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, pointer, Ptr::new(multi_bound))
        );
        e.call(
            LIST_ADD_TAIL,
            &args![this.wrapping_add(JOINED_MULTI_BOUNDS), pointer.addr()],
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, pointer)
        );
    });
}

// Typed from 0056c880
/// `thiscall(reference, mask, set)`, `ret 8`: its loaded data's (+0x64) flags `mask` set or cleared
/// ([`loaded_data_set_flags`]); nothing without loaded data.
pub fn set_loaded_flags(e: &mut Engine, this: u32, mask: u32, set: u8) {
    let loaded = e.mem.u32(this.wrapping_add(LOADED_DATA));
    if loaded != 0 {
        typed_call!(
            FAMILY,
            0x0056_c8b0,
            loaded_data_set_flags(e, loaded, mask, set)
        );
    }
}

// Typed from 0056c8b0
/// `thiscall(loaded data, mask, set)`, `ret 8`: `LOADED_REF_DATA::iFlags` (Xbox PDB, +0x10) `mask`
/// set (`set` non-zero) or cleared.
pub fn loaded_data_set_flags(e: &mut Engine, this: u32, mask: u32, set: u8) {
    let at = this.wrapping_add(LOADED_FLAGS);
    let flags = e.mem.u32(at);
    let flags = if set != 0 {
        flags | mask
    } else {
        !mask & flags
    };
    e.mem.set_u32(at, flags);
}
