//! `EnchantmentItem` and its `MagicItemForm` base (the Xbox PDB unit
//! `fallout shared/magic/enchantmentitem`, translated in `enchantmentitem.rs`), native: the
//! constructors and destructors of both classes, the enchantment data's start values, its chunk tag
//! and cost override, the comparison and copy of two enchantments, the cost (the override, or the
//! effects' cost), whether an enchantment suits a form, whether an effect is valid for an
//! enchantment of a form, and the book flag the suitability reads.
//!
//! Each call the exe makes stays a call: by address to the functions no family types (the form
//! type setter `004f15a0` and the extra list's `GetCanNotWear` `00418b10` are `overridable.tsv`
//! rows), and through `typed_call!` to this unit's own, the effect item list's (the `MagicItem`
//! constructor, the removal of every effect, the search for an effect setting's flag and the
//! cost), the `TESForm` constructor and destructor (forms), the word getter at +0x34 (AI) and the biped model
//! form's flag (draw). **Floats.** The only one is the
//! cost: the override loaded whole (`FILD`, exact at any precision) or the effect list's cost passed
//! on in `ST0` as it came.

use crate::ai::movement;
use crate::draw::shapes;
use crate::forms::tesform;
use crate::{ai, draw, forms, image};
use engine_core::prelude::*;
use engine_core::x87::x87_store32;

use super::{effect_item_list, FAMILY};

image! {
    /// `EnchantmentItem` (Xbox PDB; PC offsets), 0x44 bytes: the `MagicItemForm` (the `TESForm`,
    /// then the `MagicItem` at +0x18 with its name at +0x1c and its `EffectItemList` at +0x24), then
    /// the `EnchantmentItemData`.
    pub struct EnchantmentItem / EnchantmentItemImage: 0x44 {
        0x00 form_vtable: u32,
        0x04 form_body: [u8; 0x14],
        0x18 magic_item_vtable: u32,
        0x1c full_name: [u8; 8],
        0x24 effect_list_vtable: u32,
        0x28 effect_list_body: [u8; 0xc],
        /// `eCastingType`.
        0x34 casting_type: u32,
        /// `iChargeOverride`.
        0x38 charge_override: u32,
        /// `iCostOverride`.
        0x3c cost_override: u32,
        /// `iFlags`.
        0x40 flags: u8,
        0x41 padding_41: [u8; 3],
    }
}

/// The `MagicItem` base's and the effect item list's offsets in the form.
pub(super) const MAGIC_ITEM: u32 = 0x18;
const EFFECT_LIST: u32 = 0x24;

/// `MagicItemForm`'s and `EnchantmentItem`'s three vtables (+0, +0x18, +0x24).
const MAGIC_ITEM_FORM_VTABLES: [u32; 3] = [0x0101_3044, 0x0101_2ffc, 0x0101_2fe4];
const ENCHANTMENT_ITEM_VTABLES: [u32; 3] = [0x0101_2ea4, 0x0101_2e5c, 0x0101_2e44];
/// The form type of an enchantment.
const FORM_TYPE_ENCHANTMENT: u32 = 0x13;
/// The chunk tag `"ENIT"`.
const CHUNK_TAG: u32 = 0x5449_4e45;

/// The RTTI type descriptors the casts name: `TESForm`, `TESObject`, `TESBoundObject`,
/// `TESBipedModelForm`, `TESObjectWEAP`, `TESEnchantableForm`, `MagicItem` and `EnchantmentItem`.
pub(super) const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT: u32 = 0x0118_3128;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
const TYPE_TES_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
pub(super) const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_ENCHANTMENT_ITEM: u32 = 0x0118_3594;

/// The effect flag that marks an effect for the body (`EffectSetting` flags, +0x58).
const EFFECT_FLAG_20000: u32 = 0x0002_0000;

/// Callees by address: `__RTDynamicCast` (cdecl: object, offset, source type, target type,
/// is-reference), the form's type byte (`00401170`), the form type setter (`004f15a0`, an
/// `overridable.tsv` row), the `MagicItem` destructor (`0040a140`), an effect setting's flag
/// (`00403e60`, `RET 4`), `ExtraDataList::GetCanNotWear` (`00418b10`, an `overridable.tsv` row),
/// the spell data's flags setter (`0040e230`, `RET 8`) and test (`0040e210`, `RET 4`), the word
/// getters at +0x38 (`009e32d0`) and +0x3c (`00639b40`), the word setters at +0x38 (`0040e500`) and
/// +0x34 (`008d7dc0`), and the free (`00401030`, cdecl).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const MAGIC_ITEM_DESTRUCT: u32 = 0x0040_a140;
const EFFECT_HAS_FLAG: u32 = 0x0040_3e60;
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const SET_FLAGS: u32 = 0x0040_e230;
pub(super) const FLAGS_HAVE: u32 = 0x0040_e210;
const WORD_AT_38: u32 = 0x009e_32d0;
pub(super) const WORD_AT_3C: u32 = 0x0063_9b40;
const SET_WORD_AT_38: u32 = 0x0040_e500;
const SET_WORD_AT_34: u32 = 0x008d_7dc0;
const FREE: u32 = 0x0040_1030;

/// `object` as `target` from `source` through `__RTDynamicCast`, or 0.
pub(super) fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, 0u32, source, target, 0u32])
        .u32()
}

/// The form's type byte (`00401170`).
pub(super) fn form_type(e: &mut Engine, form: u32) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, Ptr::new(form))
    ))
}

/// The casting type (`005f36f0`, the word at +0x34).
pub(super) fn casting_type(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x005f_36f0,
        movement::word_at_34(e, Ptr::new(form))
    )
}

/// Whether one of the effects in the list at `this + 0x24` has a flag of `mask` (`00406140`).
fn list_has_effect_flag(e: &mut Engine, this: u32, mask: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0040_6140,
        effect_item_list::has_effect_with_flag(e, Ptr::new(this.wrapping_add(EFFECT_LIST)), mask)
    )
}

/// The biped model form's flag (`0047c850`).
fn biped_flag(e: &mut Engine, biped: u32) -> bool {
    typed_call!(draw::FAMILY, 0x0047_c850, shapes::answers_false(e, biped))
}

/// Whether `effect` (an effect setting) has a flag of `mask` (`00403e60`).
pub(super) fn effect_has(e: &mut Engine, effect: u32, mask: u32) -> bool {
    e.call(EFFECT_HAS_FLAG, &args![effect, mask]).bool()
}

/// Whether `extra` is given and says the item can not be worn (`00418b10`).
fn can_not_wear(e: &mut Engine, extra: u32) -> bool {
    extra != 0 && e.call(EXTRA_GET_CAN_NOT_WEAR, &args![extra]).bool()
}

/// Stores the three vtables at +0, +0x18 and +0x24.
fn store_vtables(e: &mut Engine, this: Ptr<EnchantmentItem>, vtables: [u32; 3]) {
    e.set(this, EnchantmentItem::form_vtable, vtables[0]);
    e.set(this, EnchantmentItem::magic_item_vtable, vtables[1]);
    e.set(this, EnchantmentItem::effect_list_vtable, vtables[2]);
}

/// `other`, a `MagicItem`, as an `EnchantmentItem` form, or 0.
pub(super) fn as_enchantment(e: &mut Engine, other: u32) -> u32 {
    cast(e, other, TYPE_MAGIC_ITEM, TYPE_ENCHANTMENT_ITEM)
}

// Typed from 00409080
/// `EnchantmentItem::EnchantmentItem` (Xbox PDB; `thiscall`): the `MagicItemForm` base
/// ([`magic_item_form_new`]), the three `EnchantmentItem` vtables, the form type 0x13 (`004f15a0`)
/// and the data's start values ([`init_data`]). Returns `this`.
pub fn new(e: &mut Engine, this: Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem> {
    typed_call!(FAMILY, 0x0040_9190, magic_item_form_new(e, this));
    store_vtables(e, this, ENCHANTMENT_ITEM_VTABLES);
    e.call(SET_FORM_TYPE, &args![this, FORM_TYPE_ENCHANTMENT]);
    typed_call!(FAMILY, 0x0040_9310, init_data(e, this));
    this
}

// Typed from 00409100
/// Sets or clears flag 1 of the data's flags (`thiscall` on the `MagicItem` base at +0x18, `RET 4`):
/// `0040e230` on the form with 1 and whether the byte `flag` is zero.
pub fn set_flag_1_unless(e: &mut Engine, this: u32, flag: u8) {
    e.call(
        SET_FLAGS,
        &args![this.wrapping_sub(MAGIC_ITEM), 1u32, u32::from(flag == 0)],
    );
}

// Typed from 00409130
/// The enchantment's chunk tag, `"ENIT"` (`thiscall`; `this` not read).
pub fn chunk_tag(_e: &mut Engine, _this: u32) -> u32 {
    CHUNK_TAG
}

// Typed from 00409140
/// `this + 0x1c` (`thiscall`; folded code: a magic item form's name, an effect item's conditions).
pub fn plus_1c(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x1c)
}

// Typed from 00409160
/// `EnchantmentItem`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body
/// ([`destroy`]), then the free (`00401030`) when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destructor(
    e: &mut Engine,
    this: Ptr<EnchantmentItem>,
    flags: u32,
) -> Ptr<EnchantmentItem> {
    typed_call!(FAMILY, 0x0040_92a0, destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00409190
/// `MagicItemForm::MagicItemForm` (Xbox PDB; `thiscall`): the `TESForm` base (`00483370`), the
/// `MagicItem` base at +0x18 (`00402c90`), then the three `MagicItemForm` vtables. Returns `this`.
pub fn magic_item_form_new(e: &mut Engine, this: Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem> {
    typed_call!(
        forms::FAMILY,
        0x0048_3370,
        tesform::construct(e, this.addr())
    );
    typed_call!(
        FAMILY,
        0x0040_2c90,
        effect_item_list::magic_item_new(e, Ptr::new(this.addr().wrapping_add(MAGIC_ITEM)))
    );
    store_vtables(e, this, MAGIC_ITEM_FORM_VTABLES);
    this
}

// Typed from 00409210
/// The `MagicItemForm` destructor body (`thiscall`): the `MagicItem` base at +0x18 (`0040a140`),
/// then `TESForm::~TESForm` (`00483630`).
pub fn magic_item_form_destroy(e: &mut Engine, this: Ptr<EnchantmentItem>) {
    e.call(
        MAGIC_ITEM_DESTRUCT,
        &args![this.addr().wrapping_add(MAGIC_ITEM)],
    );
    typed_call!(
        forms::FAMILY,
        0x0048_3630,
        tesform::destructor(e, this.addr())
    );
}

// Typed from 00409270
/// `MagicItemForm`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body
/// ([`magic_item_form_destroy`]), then the free (`00401030`) when bit 0 of `flags` is set. Returns
/// `this`.
pub fn magic_item_form_deleting_destructor(
    e: &mut Engine,
    this: Ptr<EnchantmentItem>,
    flags: u32,
) -> Ptr<EnchantmentItem> {
    typed_call!(FAMILY, 0x0040_9210, magic_item_form_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 004092a0
/// The `EnchantmentItem` destructor body (`thiscall`): the three `EnchantmentItem` vtables, the
/// effects removed ([`remove_effects`]), then the `MagicItemForm` destructor body.
pub fn destroy(e: &mut Engine, this: Ptr<EnchantmentItem>) {
    store_vtables(e, this, ENCHANTMENT_ITEM_VTABLES);
    typed_call!(FAMILY, 0x0040_9340, remove_effects(e, this));
    typed_call!(FAMILY, 0x0040_9210, magic_item_form_destroy(e, this));
}

// Typed from 00409310
/// The `EnchantmentItemData` start values (`thiscall`), in the exe's order: `iCostOverride` and
/// `iChargeOverride` -1, `iFlags` 0, `eCastingType` 2.
pub fn init_data(e: &mut Engine, this: Ptr<EnchantmentItem>) {
    e.set(this, EnchantmentItem::cost_override, u32::MAX);
    e.set(this, EnchantmentItem::charge_override, u32::MAX);
    e.set(this, EnchantmentItem::flags, 0);
    e.set(this, EnchantmentItem::casting_type, 2);
}

// Typed from 00409340
/// Removes every effect of the effect item list at +0x24 (`00406340`; `thiscall`).
pub fn remove_effects(e: &mut Engine, this: Ptr<EnchantmentItem>) {
    typed_call!(
        FAMILY,
        0x0040_6340,
        effect_item_list::clear(e, Ptr::new(this.addr().wrapping_add(EFFECT_LIST)))
    );
}

// Typed from 00409360
/// Whether `other` (a `MagicItem`) differs from this enchantment (`thiscall` on the `MagicItem`
/// base at +0x18, `RET 4`): true when it is not an `EnchantmentItem` (`__RTDynamicCast`), or when
/// its charge override (`009e32d0`), cost override (`00639b40`), casting type (`005f36f0`) or flags
/// byte (+0x40) differs from this form's, each getter asked of `other` first.
pub fn differs(e: &mut Engine, this: u32, other: u32) -> bool {
    let other = as_enchantment(e, other);
    if other == 0 {
        return true;
    }
    let form = this.wrapping_sub(MAGIC_ITEM);
    for getter in [WORD_AT_38, WORD_AT_3C] {
        let theirs = e.call(getter, &args![other]).u32();
        let ours = e.call(getter, &args![form]).u32();
        if theirs != ours {
            return true;
        }
    }
    if casting_type(e, other) != casting_type(e, form) {
        return true;
    }
    let theirs: Ptr<EnchantmentItem> = Ptr::new(other);
    let ours: Ptr<EnchantmentItem> = Ptr::new(form);
    e.get(theirs, EnchantmentItem::flags) != e.get(ours, EnchantmentItem::flags)
}

// Typed from 00409400
/// Copies `other` (a `MagicItem`) into this enchantment when it is an `EnchantmentItem`
/// (`__RTDynamicCast`; `thiscall` on the `MagicItem` base at +0x18, `RET 4`): its charge override
/// (`009e32d0` into `0040e500`), cost override (`00639b40` into [`set_cost_override`]), casting
/// type (`005f36f0` into `008d7dc0`) and flags byte (+0x40). Otherwise nothing.
pub fn copy_from(e: &mut Engine, this: u32, other: u32) {
    let other = as_enchantment(e, other);
    if other == 0 {
        return;
    }
    let form = this.wrapping_sub(MAGIC_ITEM);
    let charge = e.call(WORD_AT_38, &args![other]).u32();
    e.call(SET_WORD_AT_38, &args![form, charge]);
    let cost = e.call(WORD_AT_3C, &args![other]).u32();
    typed_call!(
        FAMILY,
        0x0040_9480,
        set_cost_override(e, Ptr::new(form), cost)
    );
    let casting = casting_type(e, other);
    e.call(SET_WORD_AT_34, &args![form, casting]);
    let flags = e.get(Ptr::<EnchantmentItem>::new(other), EnchantmentItem::flags);
    e.set(
        Ptr::<EnchantmentItem>::new(form),
        EnchantmentItem::flags,
        flags,
    );
}

// Typed from 00409480
/// Sets `iCostOverride` (+0x3c; `thiscall`, `RET 4`; folded code other classes' setters share).
pub fn set_cost_override(e: &mut Engine, this: Ptr<EnchantmentItem>, cost: u32) {
    e.set(this, EnchantmentItem::cost_override, cost);
}

// Typed from 004094a0
/// The enchantment's cost (`thiscall` on the effect item list at +0x24, `RET 4`, `ST0`): with flag 1
/// of the data's flags (`0040e210`) the cost override (`00639b40`) loaded as a signed integer;
/// otherwise the list's cost for no actor (`004063e0` with 0; the argument is not read).
pub fn cost(e: &mut Engine, this: u32, _actor: u32) -> f64 {
    let form = this.wrapping_sub(EFFECT_LIST);
    if e.call(FLAGS_HAVE, &args![form, 1u32]).bool() {
        f64::from(e.call(WORD_AT_3C, &args![form]).i32())
    } else {
        f64::from(typed_call!(
            FAMILY,
            0x0040_63e0,
            effect_item_list::cost(e, Ptr::new(this), 0)
        ))
    }
}

// Typed from 004094f0
/// Whether the enchantment suits `form` (`thiscall`, `RET 4`), by the form's type once it is a
/// `TESObject` (`__RTDynamicCast`), and the casting type (`005f36f0`): 0x18 when no effect has flag
/// 0x20000 (`00406140`) and the casting type is 3; 0x19, a book, when bit 0 of its flags byte
/// ([`book_flag_1`]) is set and the casting type is 0; 0x1a when the form is a `TESBipedModelForm`,
/// unless its flag (`0047c850`) is clear and an effect has flag 0x20000, and the casting type is 3;
/// 0x28 when the object is a `TESObjectWEAP` and the casting type is 2; 0x29 to 0x2b when the
/// casting type is 2; 0x51 always; every other type never.
pub fn suits_form(e: &mut Engine, this: Ptr<EnchantmentItem>, form: u32) -> bool {
    let object = cast(e, form, TYPE_TES_FORM, TYPE_TES_OBJECT);
    if object == 0 {
        return false;
    }
    let this = this.addr();
    match form_type(e, object).wrapping_sub(0x18) {
        0x00 => !list_has_effect_flag(e, this, EFFECT_FLAG_20000) && casting_type(e, this) == 3,
        0x01 => {
            typed_call!(FAMILY, 0x0040_9700, book_flag_1(e, object)) && casting_type(e, this) == 0
        }
        0x02 => {
            let biped = cast(e, form, TYPE_TES_FORM, TYPE_TES_BIPED_MODEL_FORM);
            if biped == 0 {
                return false;
            }
            if !biped_flag(e, biped) && list_has_effect_flag(e, this, EFFECT_FLAG_20000) {
                return false;
            }
            casting_type(e, this) == 3
        }
        0x10 => {
            cast(e, object, TYPE_TES_OBJECT, TYPE_TES_OBJECT_WEAP) != 0
                && casting_type(e, this) == 2
        }
        0x11..=0x13 => casting_type(e, this) == 2,
        0x39 => true,
        _ => false,
    }
}

// Typed from 00409700
/// Whether bit 0 of a book's `DATA` flags byte at +0xc0 is set (`thiscall`, on a `TESObjectBOOK`).
pub fn book_flag_1(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(0xc0)) & 1 != 0
}

// Typed from 00409720
/// `EnchantmentItem::IsValidEffectForEnchantment` (Xbox PDB; cdecl: form, extra list, effect
/// setting): false without a form or an effect; true for form type 0x2b; false unless the form is a
/// `TESBoundObject` that is a `TESEnchantableForm`. Types 0x18 and 0x1a need effect flag 0x10 and
/// none of 0x40000, 0x80 and 0x100 (asked in that order), no "can not wear" extra (`00418b10`,
/// `extra` when given), a `TESBipedModelForm`, and its flag (`0047c850`) set or no flag 0x20000;
/// types 0x28 and 0x29 need flag 0x20 and no "can not wear" extra; every other type is valid.
pub fn is_valid_effect_for_enchantment(e: &mut Engine, form: u32, extra: u32, effect: u32) -> bool {
    if form == 0 || effect == 0 {
        return false;
    }
    if form_type(e, form) == 0x2b {
        return true;
    }
    if cast(e, form, TYPE_TES_BOUND_OBJECT, TYPE_TES_ENCHANTABLE_FORM) == 0 {
        return false;
    }
    match form_type(e, form).wrapping_sub(0x18) {
        0x00 | 0x02 => {
            if !effect_has(e, effect, 0x10) {
                return false;
            }
            for mask in [0x0004_0000, 0x80, 0x100] {
                if effect_has(e, effect, mask) {
                    return false;
                }
            }
            if can_not_wear(e, extra) {
                return false;
            }
            let biped = cast(e, form, TYPE_TES_BOUND_OBJECT, TYPE_TES_BIPED_MODEL_FORM);
            if biped == 0 {
                return false;
            }
            biped_flag(e, biped) || !effect_has(e, effect, EFFECT_FLAG_20000)
        }
        0x10 | 0x11 => effect_has(e, effect, 0x20) && !can_not_wear(e, extra),
        _ => true,
    }
}

/// `SpellItem`'s flag test (`0040e210`, `thiscall(item, mask)`), the two callees of its level
/// (`00639b40`, `thiscall(item)`; `006491d0`, `cdecl(float)`), and the offsets of its `MagicItem`
/// (+0x18) and `EffectItemList` (+0x24) parts.
const SPELL_HAS_FLAG: u32 = 0x0040_e210;
const SPELL_LEVEL_FIXED: u32 = 0x0063_9b40;
const SPELL_LEVEL_OF_COST: u32 = 0x0064_91d0;
const MAGIC_ITEM_PART: u32 = 0x18;
const EFFECT_LIST_PART: u32 = 0x24;
/// The flags the three slots test, and the effect list's slot whose float the level is made from.
const FLAG_LEVEL_FIXED: u32 = 1;
const FLAG_20: u32 = 0x20;
const FLAG_40: u32 = 0x40;
const SLOT_COST: u32 = 8;

// Typed from 0040e600
/// `SpellItem`'s level through its `EffectItemList` part (`thiscall(part)`): `00639b40` on the item
/// when its flag 1 is set, else `006491d0` on the part's slot 8 float (0), stored as a float. Answers
/// the `EAX` of whichever ran.
pub fn spell_level(e: &mut Engine, this: u32) -> u32 {
    let item = this.wrapping_sub(EFFECT_LIST_PART);
    if e.call(SPELL_HAS_FLAG, &args![item, FLAG_LEVEL_FIXED]).u8() != 0 {
        return e.call(SPELL_LEVEL_FIXED, &args![item]).u32();
    }
    let cost = e.vcall(this, SLOT_COST, &args![0u32]).f64();
    e.call(SPELL_LEVEL_OF_COST, &args![x87_store32(cost)]).u32()
}

// Typed from 0040e650
/// `SpellItem`'s flag 0x20 through its `MagicItem` part (`thiscall(part)`), the test's `AL`.
pub fn spell_flag_20(e: &mut Engine, this: u32) -> bool {
    let item = this.wrapping_sub(MAGIC_ITEM_PART);
    e.call(SPELL_HAS_FLAG, &args![item, FLAG_20]).bool()
}

// Typed from 0040e670
/// `SpellItem`'s flag 0x40 through its `MagicItem` part (`thiscall(part)`), the test's `EAX`.
pub fn spell_flag_40(e: &mut Engine, this: u32) -> u32 {
    let item = this.wrapping_sub(MAGIC_ITEM_PART);
    e.call(SPELL_HAS_FLAG, &args![item, FLAG_40]).u32()
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_e600, spell_level(u32) -> u32),
        entry!(0x0040_e650, spell_flag_20(u32) -> bool),
        entry!(0x0040_e670, spell_flag_40(u32) -> u32),
        entry!(
            0x0040_9080,
            new(Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem>
        ),
        entry!(0x0040_9100, set_flag_1_unless(u32, u8)),
        entry!(0x0040_9130, chunk_tag(u32) -> u32),
        entry!(0x0040_9140, plus_1c(u32) -> u32),
        entry!(
            0x0040_9160,
            deleting_destructor(Ptr<EnchantmentItem>, u32) -> Ptr<EnchantmentItem>
        ),
        entry!(
            0x0040_9190,
            magic_item_form_new(Ptr<EnchantmentItem>) -> Ptr<EnchantmentItem>
        ),
        entry!(0x0040_9210, magic_item_form_destroy(Ptr<EnchantmentItem>)),
        entry!(
            0x0040_9270,
            magic_item_form_deleting_destructor(Ptr<EnchantmentItem>, u32) -> Ptr<EnchantmentItem>
        ),
        entry!(0x0040_92a0, destroy(Ptr<EnchantmentItem>)),
        entry!(0x0040_9310, init_data(Ptr<EnchantmentItem>)),
        entry!(0x0040_9340, remove_effects(Ptr<EnchantmentItem>)),
        entry!(0x0040_9360, differs(u32, u32) -> bool),
        entry!(0x0040_9400, copy_from(u32, u32)),
        entry!(0x0040_9480, set_cost_override(Ptr<EnchantmentItem>, u32)),
        entry!(0x0040_94a0, cost(u32, u32) -> f64),
        entry!(0x0040_94f0, suits_form(Ptr<EnchantmentItem>, u32) -> bool),
        entry!(0x0040_9700, book_flag_1(u32) -> bool),
        entry!(
            0x0040_9720,
            is_valid_effect_for_enchantment(u32, u32, u32) -> bool
        ),
    ]
}
