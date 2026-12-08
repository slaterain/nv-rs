//! The game's objects as ShowOff NVSE 1.84 (3df48c8) reads them for its commands: its macros and
//! methods over the exe's classes (`SHOWOFF-NVSE/internal/jip_nvse.h` and `jip_nvse.cpp`, which
//! ShowOff took from JIP LN NVSE; `internal/utility.cpp`; `nvse/GameForms.cpp`), with the offsets
//! its headers give.

use engine_core::prelude::*;
use nvse::commands::{dynamic_cast, rtti};

/// `kAddr_ReturnTrue` (`internal/jip_nvse.h`): the exe's `return true`, the word `IS_REFERENCE`
/// and `IS_ACTOR` compare a vtable slot with.
pub const RETURN_TRUE: u32 = 0x008d_0360;
/// `TESForm::GetIsReference` (vtable +0xF0, `(*(UInt32**)form)[0x3C]`) and `TESForm::IsActor`
/// (+0x100, `[0x40]`).
pub const GET_IS_REFERENCE: u32 = 0xf0;
pub const IS_ACTOR: u32 = nvse::vtable::IS_ACTOR;
/// `TESForm::typeID` (+4) and `refID` (+0xC); `TESObjectREFR::baseForm` (+0x20).
pub const FORM_TYPE: u32 = 4;
pub const FORM_ID: u32 = 0xc;
pub const BASE_FORM: u32 = 0x20;
/// `Actor::baseProcess` (+0x68), `BaseProcess::GetWeaponInfo` (vtable +0x148) and the entry's
/// item (`ContChangesEntry::type`, +8).
pub const BASE_PROCESS: u32 = 0x68;
pub const GET_WEAPON_INFO: u32 = 0x148;
pub const ENTRY_TYPE: u32 = 8;
/// `g_thePlayer` (`PlayerCharacter**`).
pub const PLAYER: u32 = 0x011d_ea3c;

/// `IS_REFERENCE(form)`: the form's `GetIsReference` slot holds `kAddr_ReturnTrue`.
pub fn is_reference(e: &Engine, form: u32) -> bool {
    e.mem.u32(e.mem.u32(form) + GET_IS_REFERENCE) == RETURN_TRUE
}

/// `IS_ACTOR(form)`: the form's `IsActor` slot holds `kAddr_ReturnTrue` (for references).
pub fn is_actor(e: &Engine, form: u32) -> bool {
    e.mem.u32(e.mem.u32(form) + IS_ACTOR) == RETURN_TRUE
}

/// The form's id (`refID`).
pub fn form_id(e: &Engine, form: u32) -> u32 {
    e.mem.u32(form + FORM_ID)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), nvse/GameForms.cpp: TESForm::TryGetREFRParent.
/// A reference's base form (its virtual `GetIsReference` true, the base set), else the form.
pub fn try_get_refr_parent(e: &mut Engine, form: u32) -> u32 {
    if e.vcall(form, GET_IS_REFERENCE, &args![]).bool() {
        let base = e.mem.u32(form + BASE_FORM);
        if base != 0 {
            return base;
        }
    }
    form
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp:
// TryExtractBaseForm.
/// The form given (a reference's base form, [`try_get_refr_parent`]), or without one the calling
/// reference's base form; 0 with neither.
pub fn try_extract_base_form(e: &mut Engine, form: u32, this_obj: u32) -> u32 {
    let form = if form != 0 {
        try_get_refr_parent(e, form)
    } else {
        0
    };
    if form == 0 && this_obj != 0 {
        return e.mem.u32(this_obj + BASE_FORM);
    }
    form
}

/// `AlchemyItem`'s type descriptor (`RTTI_AlchemyItem`, `.?AVAlchemyItem@@` in the exe).
pub const RTTI_ALCHEMY_ITEM: u32 = 0x0118_30cc;
/// `TESObjectCELL`'s type descriptor (`RTTI_TESObjectCELL`, `.?AVTESObjectCELL@@` in the exe).
pub const RTTI_TES_OBJECT_CELL: u32 = 0x0118_3fb4;

/// `DYNAMIC_CAST(form, TESForm, TESObjectWEAP)`.
pub fn as_weapon(e: &mut Engine, form: u32) -> u32 {
    dynamic_cast(e, form, rtti::TES_FORM, rtti::TES_OBJECT_WEAP)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.cpp:
// Actor::GetEquippedWeapon.
/// The actor's equipped weapon: its process's weapon entry's item; 0 without a process or entry.
pub fn equipped_weapon(e: &mut Engine, actor: u32) -> u32 {
    let process = e.mem.u32(actor + BASE_PROCESS);
    if process == 0 {
        return 0;
    }
    let entry = e.vcall(process, GET_WEAPON_INFO, &args![]).u32();
    if entry == 0 {
        return 0;
    }
    e.mem.u32(entry + ENTRY_TYPE)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.cpp:
// TESForm::IsItem.
/// Its type is an inventory item's (`kInventoryType`, the table xNVSE has too).
pub fn is_item(e: &Engine, form: u32) -> bool {
    nvse::args::is_inventory_type(e.mem.u8(form + FORM_TYPE))
}

/// Form types (`TESForm +4`, ShowOff's `kFormType_*`): a faction, an NPC, a creature, a cell, a
/// dialogue response.
pub const TYPE_FACTION: u8 = 0x08;
pub const TYPE_NPC: u8 = 0x2a;
pub const TYPE_CREATURE: u8 = 0x2b;
pub const TYPE_TOPIC_INFO: u8 = 0x46;

/// `TESObjectREFR::extraDataList` (+0x44) and `TESObjectCELL::extraDataList` (+0x28).
pub const REFR_EXTRA_LIST: u32 = 0x44;
pub const CELL_EXTRA_LIST: u32 = 0x28;

/// `Actor::avOwner` (+0xA4) and its `ActorValueOwner::GetActorValue` (vtable +0xC, a `float`).
pub const AV_OWNER: u32 = 0xa4;
pub const GET_ACTOR_VALUE: u32 = 0xc;
/// `Actor::GetMaxCarryWeightPerkModified` (`0x8A0C20`, `thiscall`, a double).
pub const MAX_CARRY_WEIGHT: u32 = 0x008a_0c20;

/// The game's `MemoryManager` (`0x11F6238`) and its allocate and free (`00AA3E40`, `00AA4060`,
/// `thiscall`): ShowOff's `GameHeapAlloc` and `GameHeapFree`.
pub const MEMORY_MANAGER: u32 = engine_core::units::platform::MEMORY_MANAGER;
pub const HEAP_ALLOCATE: u32 = 0x00aa_3e40;
pub const HEAP_FREE: u32 = 0x00aa_4060;

// Translated from ShowOff NVSE 1.84 (3df48c8), nvse/GameForms.h: TESForm::IsActorAlt.
/// An NPC or a creature, or a reference to one ([`try_get_refr_parent`]).
pub fn is_actor_alt(e: &mut Engine, form: u32) -> bool {
    let base = try_get_refr_parent(e, form);
    matches!(e.mem.u8(base + FORM_TYPE), TYPE_NPC | TYPE_CREATURE)
}

/// The tests' game: forms built in the test's memory (a vtable of their own whose `IsActor`,
/// `GetIsReference` and `IsBoundObject` slots hold `kAddr_ReturnTrue` or a `return false`), the
/// exe's cast answered by the form's type, and an actor's process.
#[cfg(test)]
pub mod fixtures {
    use super::*;

    /// A `return false` of the exe (`TESObjectWEAP`'s `IsActor`, `0047C850`).
    pub const RETURN_FALSE: u32 = 0x0047_c850;
    /// `TESForm::IsBoundObject` (vtable +0xE8).
    const IS_BOUND_OBJECT: u32 = nvse::vtable::IS_BOUND_OBJECT;
    /// `__RTDynamicCast`.
    const DYNAMIC_CAST: u32 = 0x00ec_43fb;
    /// Stand-ins of `HighProcess`'s `GetWeaponInfo` (`008d81e0`: the entry at +0x114),
    /// `IsAiming` (`008d8840`: the byte at +0x228) and `GetCurrentAnimAction` (`008da230`: the
    /// 16-bit word at +0x2EC).
    const WEAPON_INFO: u32 = 0x0fff_0148;
    const IS_AIMING: u32 = 0x0fff_0404;
    const CURRENT_ANIM_ACTION: u32 = 0x0fff_03e4;
    pub const PROCESS_WEAPON_ENTRY: u32 = 0x114;
    pub const PROCESS_AIMING: u32 = 0x228;
    pub const PROCESS_ANIM_ACTION: u32 = 0x2ec;

    /// Form types (`TESForm +4`).
    pub const SOUN: u8 = 0x0d;
    pub const CELL: u8 = 0x39;
    pub const ARMO: u8 = 0x18;
    pub const WEAP: u8 = 0x28;
    pub const ALCH: u8 = 0x2f;
    pub const REFR: u8 = 0x3a;
    pub const ACHR: u8 = 0x3b;

    fn ret(v: u32) -> Ret {
        Ret {
            eax: v,
            ..Ret::default()
        }
    }

    /// The cast by the form's type: a weapon to `TESObjectWEAP`, a weapon or an armour to
    /// `TESHealthForm`, an NPC or a creature to `TESActorBase`, an ingestible to `AlchemyItem`,
    /// a cell to `TESObjectCELL`, anything to `TESForm`. The classes the tests cast to start at
    /// the form, so the cast answers the form's own address.
    fn cast(e: &mut Engine, a: &[u32]) -> Ret {
        let (object, to) = (a[0], a[3]);
        let kind = e.mem.u8(object + FORM_TYPE);
        let is = to == rtti::TES_FORM
            || (to == rtti::TES_OBJECT_WEAP && kind == WEAP)
            || (to == rtti::TES_HEALTH_FORM && (kind == WEAP || kind == ARMO))
            || (to == rtti::TES_ACTOR_BASE && (kind == TYPE_NPC || kind == TYPE_CREATURE))
            || (to == RTTI_ALCHEMY_ITEM && kind == ALCH)
            || (to == RTTI_TES_OBJECT_CELL && kind == CELL);
        ret(if is { object } else { 0 })
    }

    /// The stand-ins, and the pages of the globals the commands read.
    pub fn install(e: &mut Engine) {
        e.register(RETURN_TRUE, |_, _| ret(1));
        e.register(RETURN_FALSE, |_, _| ret(0));
        e.register(DYNAMIC_CAST, cast);
        e.register(WEAPON_INFO, |e, a| {
            ret(e.mem.u32(a[0] + PROCESS_WEAPON_ENTRY))
        });
        e.register(IS_AIMING, |e, a| {
            ret(u32::from(e.mem.u8(a[0] + PROCESS_AIMING)))
        });
        e.register(CURRENT_ANIM_ACTION, |e, a| {
            ret(e.mem.u16(a[0] + PROCESS_ANIM_ACTION) as i16 as u32)
        });
        for page in [0x011c_a000, 0x011d_9000, 0x011d_e000] {
            e.map(page, 0x1000);
        }
    }

    /// A form of `kind` with its id: a reference (and an actor) by its type, bound when it is an
    /// item.
    pub fn form(e: &mut Engine, kind: u8, id: u32) -> u32 {
        let vtable = e.mem.alloc(0x410);
        for slot in (0..0x410).step_by(4) {
            e.mem.set_u32(vtable + slot, RETURN_FALSE);
        }
        let truth = |on: bool| if on { RETURN_TRUE } else { RETURN_FALSE };
        e.mem.set_u32(
            vtable + GET_IS_REFERENCE,
            truth(kind == REFR || kind == ACHR),
        );
        e.mem.set_u32(vtable + IS_ACTOR, truth(kind == ACHR));
        let bound = nvse::args::is_inventory_type(kind);
        e.mem.set_u32(vtable + IS_BOUND_OBJECT, truth(bound));
        let f = e.mem.alloc(0x400);
        e.mem.set_u32(f, vtable);
        e.mem.set_u8(f + FORM_TYPE, kind);
        e.mem.set_u32(f + FORM_ID, id);
        f
    }

    /// A reference (`REFR`, or `ACHR` for an actor) to `base`.
    pub fn reference(e: &mut Engine, base: u32, actor: bool, id: u32) -> u32 {
        let r = form(e, if actor { ACHR } else { REFR }, id);
        e.mem.set_u32(r + BASE_FORM, base);
        r
    }

    /// An actor's process with `weapon` equipped (0: no weapon entry) and its aiming byte.
    pub fn process(e: &mut Engine, actor: u32, weapon: u32, aiming: bool) -> u32 {
        let vtable = e.mem.alloc(0x410);
        e.mem.set_u32(vtable + GET_WEAPON_INFO, WEAPON_INFO);
        e.mem.set_u32(vtable + 0x404, IS_AIMING);
        e.mem.set_u32(vtable + 0x3e4, CURRENT_ANIM_ACTION);
        let p = e.mem.alloc(0x300);
        e.mem.set_u32(p, vtable);
        if weapon != 0 {
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(entry + ENTRY_TYPE, weapon);
            e.mem.set_u32(p + PROCESS_WEAPON_ENTRY, entry);
        }
        e.mem.set_u8(p + PROCESS_AIMING, u8::from(aiming));
        e.mem.set_u32(actor + BASE_PROCESS, p);
        p
    }
}
