//! Small members of form components in the units after `TESActorBaseData`'s: the constructors and
//! destructors of `TESAttackDamageForm`, `TESAttributes`, `TESDescription` and
//! `TESEnchantableForm` (their RTTI names), the attack damage's setter, the biped model form's icon
//! and message icon choice by sex, a file name's test, the `strstr` wrapper, the container list's
//! copy without repeated items, the map base's destructor body and a scalar deleting destructor.
//!
//! **Native.** The base component's constructor (`00402d30`, whose vtable the class's own replaces
//! at once) and the empty list's (`0096a2d0`) are done in place; the base destructor `00483710` is
//! the dispatch family's typed call; `TESAttributes::InitializeDataComponent` this family's, and
//! the list nodes' item and next node the leaf family's. Everything else is a call by address.
//!
//! No floats.

use super::{actor_base_data, component_parts};
use super::{attributes, FAMILY};
use crate::{crt, draw_f};
use crate::{dispatch, scene};
use engine_core::typed::leaf;
use engine_core::Ptr;
use engine_core::{args, typed_call, Engine};

/// What `BaseFormComponent`'s constructor (`00402d30`) stores.
const BASE_COMPONENT_VTABLE: u32 = 0x0101_1d68;
const ATTACK_DAMAGE_VTABLE: u32 = 0x0101_bf68;
const ATTRIBUTES_VTABLE: u32 = 0x0101_bf84;
const DESCRIPTION_VTABLE: u32 = 0x0101_c18c;
const ENCHANTABLE_VTABLE: u32 = 0x0101_c1b0;
const MAP_BASE_VTABLE: u32 = 0x0101_ca98;
const ATTACK_DAMAGE_INITIALIZE: u32 = 0x0047_fe10;
const DESCRIPTION_INITIALIZE: u32 = 0x0048_2c80;
const ENCHANTABLE_INITIALIZE: u32 = 0x0048_30d0;
/// The attack damage (`u16` at +4).
const ATTACK_DAMAGE: u32 = 4;
/// `TESBipedModelForm`'s icons (two `TESIcon` of 0xc) and message icons (two `BGSMessageIcon` of
/// 0x10), the female one second; a message icon's icon at +4.
const ICONS: u32 = 0x8c;
const ICON_SIZE: u32 = 0xc;
const MESSAGE_ICONS: u32 = 0xa4;
const MESSAGE_ICON_SIZE: u32 = 0x10;
const MESSAGE_ICON_ICON: u32 = 4;
const FEMALE: u32 = 1;
const MALE: u32 = 0;
/// A `TESTexture`'s file name test (`0048cee0`), its text or `""` (`00408da0`), and a message
/// icon's text (`0047a300`).
const TEXT_OR_EMPTY: u32 = 0x0040_8da0;
const MESSAGE_ICON_TEXT: u32 = 0x0047_a300;
const FIND_SUBSTRING: u32 = 0x00ec_7750;
/// The container list (its head node at +4), the new list's size, and an item's key (+4).
const CONTAINER_LIST: u32 = 4;
const LIST_SIZE: u32 = 8;
const ITEM_KEY: u32 = 4;
const LIST_APPEND: u32 = 0x005a_e3d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_BUCKETS: u32 = 8;
const FREE_BUCKETS: u32 = 0x00aa_10f0;
const DELETE_FLAG: u32 = 1;

pub(super) fn construct(e: &mut Engine, this: u32, vtable: u32) {
    e.mem.set_u32(this, BASE_COMPONENT_VTABLE);
    e.mem.set_u32(this, vtable);
}

// Typed from 0047fdc0
/// `TESAttackDamageForm`'s constructor (`thiscall`, plain `RET`). Answers `this`.
pub fn construct_attack_damage(e: &mut Engine, this: u32) -> u32 {
    construct(e, this, ATTACK_DAMAGE_VTABLE);
    e.call(ATTACK_DAMAGE_INITIALIZE, &args![this]);
    this
}

// Typed from 0047fdf0
/// `TESAttackDamageForm`'s destructor (`thiscall`, plain `RET`).
pub fn destruct_attack_damage(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ATTACK_DAMAGE_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this)
    );
}

// Typed from 0047ff50
/// The attack damage set (`thiscall`, `RET 4`).
pub fn set_attack_damage(e: &mut Engine, this: u32, value: u16) {
    e.mem.set_u16(this.wrapping_add(ATTACK_DAMAGE), value);
}

// Typed from 0047ff70
/// `TESAttributes`' constructor (`thiscall`, plain `RET`). Answers `this`.
pub fn construct_attributes(e: &mut Engine, this: u32) -> u32 {
    construct(e, this, ATTRIBUTES_VTABLE);
    typed_call!(
        FAMILY,
        0x0047_ffc0,
        attributes::initialize_data_component(e, this)
    );
    this
}

// Typed from 0047ffa0
/// `TESAttributes`' destructor (`thiscall`, plain `RET`).
pub fn destruct_attributes(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ATTRIBUTES_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this)
    );
}

// Typed from 00481230
/// `TESBipedModelForm`'s icon text for `sex` (`thiscall`, `RET 4`): the female icon falls back to
/// the male one when it has no file name.
pub fn icon_text(e: &mut Engine, this: u32, sex: u32) -> u32 {
    let icon = |sex: u32| {
        this.wrapping_add(sex.wrapping_mul(ICON_SIZE))
            .wrapping_add(ICONS)
    };
    let mut sex = sex;
    if typed_call!(
        FAMILY,
        0x0048_cee0,
        component_parts::string_part_length(e, icon(sex))
    ) == 0
        && sex == FEMALE
    {
        sex = MALE;
    }
    e.call(TEXT_OR_EMPTY, &args![icon(sex)]).u32()
}

// Typed from 00481280
/// `TESBipedModelForm`'s message icon text for `sex` (`thiscall`, `RET 4`): the female one falls
/// back to the male one when its icon has no file name.
pub fn message_icon_text(e: &mut Engine, this: u32, sex: u32) -> u32 {
    let member = |sex: u32| {
        this.wrapping_add(sex.wrapping_mul(MESSAGE_ICON_SIZE))
            .wrapping_add(MESSAGE_ICONS)
    };
    let mut sex = sex;
    let named = typed_call!(FAMILY, 0x0048_12d0, message_icon_has_name(e, member(sex)));
    if named == 0 && sex == FEMALE {
        sex = MALE;
    }
    e.call(MESSAGE_ICON_TEXT, &args![member(sex)]).u32()
}

// Typed from 004812d0
/// Whether a message icon's icon has a file name (`thiscall`, plain `RET`).
pub fn message_icon_has_name(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0048_cee0,
        component_parts::string_part_length(e, this.wrapping_add(MESSAGE_ICON_ICON))
    )
}

// Typed from 004812f0
/// `strstr(text, pattern)` (`cdecl`).
pub fn find_substring(e: &mut Engine, text: u32, pattern: u32) -> u32 {
    e.call(FIND_SUBSTRING, &args![text, pattern]).u32()
}

fn item_slot(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

fn item(e: &mut Engine, node: u32) -> u32 {
    let slot = item_slot(e, node);
    e.mem.u32(slot)
}

// Typed from 00482b00
/// A new list of the container list's items (up to the first null item), each put at the front
/// (`005ae3d0`), so in reverse order; then each later item whose key equals an earlier one's is
/// removed (`00905330`) (`thiscall`, plain `RET`). Answers the list. When the allocation fails the
/// list is null: an empty source answers null, a non-empty one faults in the add, which reads the
/// null list's head. The exception frame the exe sets around the allocation has no native part.
pub fn unique_items(e: &mut Engine, this: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, LIST_SIZE)
    )
    .addr();
    let list = if block != 0 {
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block.wrapping_add(4), 0);
        block
    } else {
        0
    };
    let mut node = this.wrapping_add(CONTAINER_LIST);
    while node != 0 && item(e, node) != 0 {
        let slot = item_slot(e, node);
        e.call(LIST_APPEND, &args![list, slot]);
        node = actor_base_data::node_next(e, node);
    }
    let mut outer = list;
    while outer != 0 && item(e, outer) != 0 {
        let mut inner = actor_base_data::node_next(e, outer);
        while inner != 0 && item(e, inner) != 0 {
            let first = item(e, outer);
            let second = item(e, inner);
            if e.mem.u32(first.wrapping_add(ITEM_KEY)) == e.mem.u32(second.wrapping_add(ITEM_KEY)) {
                let slot = item_slot(e, inner);
                e.call(LIST_REMOVE, &args![outer, slot]);
                inner = actor_base_data::node_next(e, outer);
            } else {
                inner = actor_base_data::node_next(e, inner);
            }
        }
        outer = actor_base_data::node_next(e, outer);
    }
    list
}

// Typed from 00482c50
/// `TESDescription`'s constructor (`thiscall`, plain `RET`). Answers `this`.
pub fn construct_description(e: &mut Engine, this: u32) -> u32 {
    construct(e, this, DESCRIPTION_VTABLE);
    e.call(DESCRIPTION_INITIALIZE, &args![this]);
    this
}

// Typed from 004830a0
/// `TESEnchantableForm`'s constructor (`thiscall`, plain `RET`). Answers `this`.
pub fn construct_enchantable(e: &mut Engine, this: u32) -> u32 {
    construct(e, this, ENCHANTABLE_VTABLE);
    e.call(ENCHANTABLE_INITIALIZE, &args![this]);
    this
}

// Typed from 00486a60
/// `NiTMapBase`'s destructor body (`thiscall`, plain `RET`): emptied, then its bucket array freed.
pub fn destruct_map_base(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, MAP_BASE_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.wrapping_add(MAP_BUCKETS));
    e.call(FREE_BUCKETS, &args![buckets]);
}

// Typed from 00486f10
/// The scalar deleting destructor over `00486c80` (`thiscall`, `RET 4`). Answers `this`.
pub fn string_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0048_6c80,
        scene::string_maps::string_map_destruct_outer(e, Ptr::new(this))
    );
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}
