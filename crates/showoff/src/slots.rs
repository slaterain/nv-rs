//! ShowOff NVSE's 215 command slots, as its 1.84 source (tag `1.84`, `3df48c8`) registers them:
//! `SHOWOFF-NVSE/ShowOffNVSE.cpp` (`NVSEPlugin_Load`'s opcode base `0x3C93`, then one `REG_CMD`,
//! `REG_CMD_STR`, `REG_CMD_ARR`, `REG_CMD_FORM` or `REG_CMD_AMB` line per slot with its return
//! type; the `_DEBUG` and test registrations after `0x3D69` are not in a release build), each
//! command's `DEFINE_*` line (`SHOWOFF-NVSE/functions/SO_fn_*.h`, `Events/ShowOffEvents.h`: its
//! alias, whether it needs a reference, its parameter list, whether it has a condition eval, an
//! execute or xNVSE's expression parser) and the parameter lists of its `nvse/ParamInfos.h`,
//! `SHOWOFF-NVSE/NVSEParamInfoList.h` and function headers. Data, not code: generated from the
//! source by a script kept in the lane's notes (`gen-showoff-slots.py`) and left as generated
//! (`#[rustfmt::skip]` on the module). Do not edit by hand. 215 slots, none empty.

use crate::table::Kind::{Command, Condition, ConditionOnly, Expression};
use crate::table::{cmd, Params, Slot, AMB, ARR, FORM, NUM, STR};
use nvse::table::Param;

/// The parameter types the lists use (`ParamType`, `nvse/CommandTable.h`, and `kNVSEParamType`,
/// `nvse/PluginAPI.h` (ShowOff NVSE)).
mod ty {
    pub const STRING: u32 = 0x00;
    pub const INTEGER: u32 = 0x01;
    pub const FLOAT: u32 = 0x02;
    pub const OBJECT_ID: u32 = 0x03;
    pub const ACTOR_VALUE: u32 = 0x05;
    pub const ACTOR: u32 = 0x06;
    pub const CELL: u32 = 0x09;
    pub const MAGIC_ITEM: u32 = 0x0b;
    pub const FACTION: u32 = 0x11;
    pub const TES_OBJECT: u32 = 0x15;
    pub const ACTOR_BASE: u32 = 0x19;
    pub const CONTAINER: u32 = 0x1a;
    pub const FORM_LIST: u32 = 0x25;
    pub const DOUBLE: u32 = 0x2c;
    pub const ANY_FORM: u32 = 0x3d;
    pub const CHALLENGE: u32 = 0x41;
    pub const NVSE_NUMBER: u32 = 0x8001;
    pub const NVSE_BOOLEAN: u32 = 0x8002;
    pub const NVSE_STRING: u32 = 0x8004;
    pub const NVSE_STRING_OR_NUMBER: u32 = 0x8005;
    pub const NVSE_FORM: u32 = 0x8008;
    pub const NVSE_ARRAY: u32 = 0x8040;
    pub const NVSE_BASIC_TYPE: u32 = 0x804d;
}

/// A parameter ShowOff lists as needed: its name (`typeStr`) and type.
const fn req(name: &'static str, kind: u32) -> Param {
    Param { name, kind, optional: false }
}

/// A parameter ShowOff lists as optional.
const fn opt(name: &'static str, kind: u32) -> Param {
    Param { name, kind, optional: true }
}

/// The parameter lists the slots use, by their names in the source; `nullptr` is no list and no
/// count.
pub static ONE_STRING_ONE_FLOAT: Params = Params::new("kParams_OneString_OneFloat", &[req("string", ty::STRING), req("float", ty::FLOAT)]);
pub static ONE_INT: Params = Params::new("kParams_OneInt", &[req("int", ty::INTEGER)]);
pub static NO_PARAMS: Params = Params::new("nullptr", &[]);
pub static ONE_OPTIONAL_INT: Params = Params::new("kParams_OneOptionalInt", &[opt("int", ty::INTEGER)]);
pub static ONE_FLOAT_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneFloat_OneOptionalInt", &[req("float", ty::FLOAT), opt("int", ty::INTEGER)]);
pub static ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneOptionalFloat_OneOptionalInt", &[opt("float", ty::FLOAT), opt("int", ty::INTEGER)]);
pub static ONE_OPTIONAL_OBJECT_ID: Params = Params::new("kParams_OneOptionalObjectID", &[opt("item", ty::OBJECT_ID)]);
pub static ONE_CHALLENGE: Params = Params::new("kParams_OneChallenge", &[req("challenge", ty::CHALLENGE)]);
pub static JIP_ONE_FLOAT_ONE_INT_ONE_FORMAT_STRING: Params = Params::new("kParams_JIP_OneFloat_OneInt_OneFormatString", &[req("Float", ty::FLOAT), req("Int", ty::INTEGER), req("format string", ty::STRING), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT), opt("variable", ty::FLOAT)]);
pub static ONE_OPTIONAL_ACTOR_BASE: Params = Params::new("kParams_OneOptionalActorBase", &[opt("base actor", ty::ACTOR_BASE)]);
pub static ONE_FLOAT_ONE_OPTIONAL_ACTOR_BASE: Params = Params::new("kParams_OneFloat_OneOptionalActorBase", &[req("float", ty::FLOAT), opt("base actor", ty::ACTOR_BASE)]);
pub static ONE_INT_ONE_OPTIONAL_ACTOR_BASE: Params = Params::new("kParams_OneInt_OneOptionalActorBase", &[req("int", ty::INTEGER), opt("base actor", ty::ACTOR_BASE)]);
pub static ONE_FORM_LIST_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneFormList_OneOptionalString_OneOptionalInt", &[req("form list", ty::FORM_LIST), opt("string", ty::STRING), opt("int", ty::INTEGER)]);
pub static ONE_FORMLIST_ONE_ARRAY_ONE_OPTIONAL_INDEX: Params = Params::new("kParams_OneFormlist_OneArray_OneOptionalIndex", &[req("form list", ty::FORM_LIST), req("array", ty::INTEGER), opt("index", ty::INTEGER)]);
pub static TWO_FORM_LISTS_ONE_OPTIONAL_INDEX: Params = Params::new("kParams_TwoFormLists_OneOptionalIndex", &[req("form list", ty::FORM_LIST), req("form list", ty::FORM_LIST), opt("index", ty::INTEGER)]);
pub static JIP_ONE_INT_ONE_OPTIONAL_INT: Params = Params::new("kParams_JIP_OneInt_OneOptionalInt", &[req("Integer", ty::INTEGER), opt("Integer", ty::INTEGER)]);
pub static ONE_STRING: Params = Params::new("kParams_OneString", &[req("string", ty::STRING)]);
pub static TWO_STRINGS: Params = Params::new("kParams_TwoStrings", &[req("string", ty::STRING), req("string", ty::STRING)]);
pub static ONE_STRING_ONE_ARRAY_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneString_OneArray_OneOptionalInt", &[req("string", ty::STRING), req("array", ty::INTEGER), opt("int", ty::INTEGER)]);
pub static TWO_STRINGS_ONE_DOUBLE: Params = Params::new("kParams_TwoStrings_OneDouble", &[req("string", ty::STRING), req("string", ty::STRING), req("double", ty::DOUBLE)]);
pub static TWO_STRINGS_ONE_FORM: Params = Params::new("kParams_TwoStrings_OneForm", &[req("string", ty::STRING), req("string", ty::STRING), req("form", ty::ANY_FORM)]);
pub static THREE_STRINGS: Params = Params::new("kParams_ThreeStrings", &[req("string", ty::STRING), req("string", ty::STRING), req("string", ty::STRING)]);
pub static ONE_FLOAT: Params = Params::new("kParams_OneFloat", &[req("float", ty::FLOAT)]);
pub static ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneOptionalForm", &[opt("form", ty::ANY_FORM)]);
pub static TWO_OPTIONAL_INTS: Params = Params::new("kParams_TwoOptionalInts", &[opt("int", ty::INTEGER), opt("int", ty::INTEGER)]);
pub static FOUR_OPTIONAL_INTS: Params = Params::new("kParams_FourOptionalInts", &[opt("int", ty::INTEGER), opt("int", ty::INTEGER), opt("int", ty::INTEGER), opt("int", ty::INTEGER)]);
pub static ONE_FORM: Params = Params::new("kParams_OneForm", &[req("form", ty::ANY_FORM)]);
pub static TWO_INTS: Params = Params::new("kParams_TwoInts", &[req("int", ty::INTEGER), req("int", ty::INTEGER)]);
pub static ONE_INT_ONE_OPTIONAL_OBJECT_ID: Params = Params::new("kParams_OneInt_OneOptionalObjectID", &[req("int", ty::INTEGER), opt("object", ty::OBJECT_ID)]);
pub static TWO_OPTIONAL_INTS_ONE_OPTIONAL_CONTAINER_REF_ONE_OPTIONAL_LIST: Params = Params::new("kParams_TwoOptionalInts_OneOptionalContainerRef_OneOptionalList", &[opt("int", ty::INTEGER), opt("int", ty::INTEGER), opt("container reference", ty::CONTAINER), opt("form list", ty::FORM_LIST)]);
pub static JIP_ONE_OPTIONAL_INT_ONE_OPTIONAL_STRING: Params = Params::new("kParams_JIP_OneOptionalInt_OneOptionalString", &[opt("Integer", ty::INTEGER), opt("String", ty::STRING)]);
pub static TWO_OPTIONAL_INTS_ONE_OPTIONAL_STRING: Params = Params::new("kParams_TwoOptionalInts_OneOptionalString", &[opt("Integer", ty::INTEGER), opt("Integer", ty::INTEGER), opt("String", ty::STRING)]);
pub static ONE_ACTOR_REF: Params = Params::new("kParams_OneActorRef", &[req("actor reference", ty::ACTOR)]);
pub static ONE_ACTOR_VALUE: Params = Params::new("kParams_OneActorValue", &[req("actor value", ty::ACTOR_VALUE)]);
pub static ONE_INT_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneInt_OneOptionalInt", &[req("int", ty::INTEGER), opt("int", ty::INTEGER)]);
pub static ONE_FORM_ONE_INT_ONE_OPTIONAL_SCRIPT: Params = Params::new("kParams_OneForm_OneInt_OneOptionalScript", &[req("form", ty::ANY_FORM), req("int", ty::INTEGER), opt("script", ty::ANY_FORM)]);
pub static ONE_FORM_ONE_INT: Params = Params::new("kParams_OneForm_OneInt", &[req("form", ty::ANY_FORM), req("int", ty::INTEGER)]);
pub static EVENT: Params = Params::new("kParams_Event", &[req("setOrRemove", ty::INTEGER), req("Script", ty::ANY_FORM), opt("flags", ty::INTEGER)]);
pub static ONE_FORM_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneForm_OneOptionalForm", &[req("form", ty::ANY_FORM), opt("form", ty::ANY_FORM)]);
pub static SET_FACTION_COMBAT_REACTION: Params = Params::new("kParams_SetFactionCombatReaction", &[req("faction1", ty::FACTION), req("faction2", ty::FACTION), req("setAllyOrEnemy (int)", ty::INTEGER), opt("F1toF2Flag (int)", ty::INTEGER), opt("F2toF1Flag (int)", ty::INTEGER)]);
pub static SET_ALLY_OR_ENEMY_TEMP: Params = Params::new("kParams_SetAllyOrEnemyTemp", &[req("faction1", ty::FACTION), req("faction2", ty::FACTION), opt("F1toF2Flag (int)", ty::INTEGER), opt("F2toF1Flag (int)", ty::INTEGER)]);
pub static ONE_FORM_ONE_ARRAY: Params = Params::new("kParams_OneForm_OneArray", &[req("form", ty::ANY_FORM), req("array", ty::INTEGER)]);
pub static ONE_FORM_ONE_INT_ONE_STRING: Params = Params::new("kParams_OneForm_OneInt_OneString", &[req("form", ty::ANY_FORM), req("int", ty::INTEGER), req("string", ty::STRING)]);
pub static ONE_FORM_LIST_ONE_FORM: Params = Params::new("kParams_OneFormList_OneForm", &[req("form list", ty::FORM_LIST), req("form", ty::ANY_FORM)]);
pub static TWO_FORMS: Params = Params::new("kParams_TwoForms", &[req("form", ty::ANY_FORM), req("form", ty::ANY_FORM)]);
pub static TWO_INTS_ONE_OPTIONAL_OBJECT_ID: Params = Params::new("kParams_TwoInts_OneOptionalObjectID", &[req("int", ty::INTEGER), req("int", ty::INTEGER), opt("object", ty::OBJECT_ID)]);
pub static TWO_OPTIONAL_FORMS: Params = Params::new("kParams_TwoOptionalForms", &[opt("form", ty::ANY_FORM), opt("form", ty::ANY_FORM)]);
pub static ONE_DOUBLE_ONE_STRING_ONE_INT: Params = Params::new("kParams_OneDouble_OneString_OneInt", &[req("double", ty::DOUBLE), req("string", ty::STRING), req("int", ty::INTEGER)]);
pub static ONE_ARRAY_ID: Params = Params::new("kParams_OneArrayID", &[req("array", ty::INTEGER)]);
pub static ONE_ARRAY_ID_ONE_STRING_ONE_DOUBLE: Params = Params::new("kParams_OneArrayID_OneString_OneDouble", &[req("array", ty::INTEGER), req("string", ty::STRING), req("double", ty::DOUBLE)]);
pub static ONE_ARRAY_ID_ONE_STRING_ONE_ARRAY_ID: Params = Params::new("kParams_OneArrayID_OneString_OneArrayID", &[req("array", ty::INTEGER), req("string", ty::STRING), req("array", ty::INTEGER)]);
pub static NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_BOOL: Params = Params::new("kNVSEParams_OneString_OneOptionalString_OneOptionalInt_OneOptionalBool", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("int", ty::NVSE_NUMBER), opt("bool", ty::NVSE_BOOLEAN)]);
pub static NVSE_ONE_ELEM_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT_THREE_OPTIONAL_BOOLS: Params = Params::new("kNVSEParams_OneElem_OneString_OneOptionalString_OneOptionalInt_ThreeOptionalBools", &[req("elem", ty::NVSE_BASIC_TYPE), req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("int", ty::NVSE_NUMBER), opt("bool", ty::NVSE_BOOLEAN), opt("bool", ty::NVSE_BOOLEAN), opt("bool", ty::NVSE_BOOLEAN)]);
pub static NVSE_ONE_FORM_ONE_ARRAY_ONE_OPTIONAL_INDEX: Params = Params::new("kNVSEParams_OneForm_OneArray_OneOptionalIndex", &[req("form", ty::NVSE_FORM), req("array", ty::NVSE_ARRAY), opt("index", ty::NVSE_NUMBER)]);
pub static NVSE_ONE_ARRAY: Params = Params::new("kNVSEParams_OneArray", &[req("array", ty::NVSE_ARRAY)]);
pub static NVSE_ONE_ARRAY_ONE_STRING_ONE_DOUBLE: Params = Params::new("kNVSEParams_OneArray_OneString_OneDouble", &[req("array", ty::NVSE_ARRAY), req("string", ty::NVSE_STRING), req("float", ty::NVSE_NUMBER)]);
pub static NVSE_ONE_ARRAY_ONE_STRING_ONE_ARRAY: Params = Params::new("kNVSEParams_OneArray_OneString_OneArray", &[req("array", ty::NVSE_ARRAY), req("string", ty::NVSE_STRING), req("array", ty::NVSE_ARRAY)]);
pub static NVSE_ONE_FORM_ONE_ARRAY: Params = Params::new("kNVSEParams_OneForm_OneArray", &[req("form", ty::NVSE_FORM), req("array", ty::NVSE_ARRAY)]);
pub static ONE_OPTIONAL_INT_ONE_OPTIONAL_OBJECT: Params = Params::new("kParams_OneOptionalInt_OneOptionalObject", &[opt("int", ty::INTEGER), opt("target item", ty::TES_OBJECT)]);
pub static NVSE_ONE_STRING_ONE_FLOAT_OR_STRING_TWO_OPTIONAL_STRINGS: Params = Params::new("kNVSEParams_OneString_OneFloatOrString_TwoOptionalStrings", &[req("string", ty::NVSE_STRING), req("float or string", ty::NVSE_STRING_OR_NUMBER), opt("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING)]);
pub static NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_STRING: Params = Params::new("kNVSEParams_OneString_OneOptionalString_OneOptionalFloat_OneOptionalString", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("float", ty::NVSE_NUMBER), opt("string", ty::NVSE_STRING)]);
pub static NVSE_ONE_STRING_THREE_OPTIONAL_STRINGS: Params = Params::new("kNVSEParams_OneString_ThreeOptionalStrings", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING)]);
pub static NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_FLOAT: Params = Params::new("kNVSEParams_OneString_OneOptionalString_OneOptionalFloat", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("float", ty::NVSE_NUMBER)]);
pub static NVSE_ONE_STRING_TWO_OPTIONAL_STRINGS: Params = Params::new("kNVSEParams_OneString_TwoOptionalStrings", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING)]);
pub static NVSE_ONE_STRING_ONE_OPTIONAL_STRING: Params = Params::new("kNVSEParams_OneString_OneOptionalString", &[req("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING)]);
pub static NVSE_ONE_STRING_ONE_NUMBER: Params = Params::new("kNVSEParams_OneString_OneNumber", &[req("string", ty::NVSE_STRING), req("num", ty::NVSE_NUMBER)]);
pub static NVSE_ONE_OPTIONAL_STRING: Params = Params::new("kNVSEParams_OneOptionalString", &[opt("string", ty::NVSE_STRING)]);
pub static ONE_INTERIOR_CELL: Params = Params::new("kParams_OneInteriorCell", &[req("cell", ty::CELL)]);
pub static ONE_INT_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneInt_OneOptionalForm", &[req("int", ty::INTEGER), opt("form", ty::ANY_FORM)]);
pub static ONE_FLOAT_ONE_STRING: Params = Params::new("kParams_OneFloat_OneString", &[req("float", ty::FLOAT), req("string", ty::STRING)]);
pub static ONE_ACTOR_VALUE_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneActorValue_OneOptionalInt", &[req("actor value", ty::ACTOR_VALUE), opt("int", ty::INTEGER)]);
pub static NVSE_ONE_STRING_ONE_INT_TWO_OPTIONAL_STRINGS: Params = Params::new("kNVSEParams_OneString_OneInt_TwoOptionalStrings", &[req("string", ty::NVSE_STRING), req("int", ty::NVSE_NUMBER), opt("string", ty::NVSE_STRING), opt("string", ty::NVSE_STRING)]);
pub static ONE_STRING_ONE_OPTIONAL_DOUBLE_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneString_OneOptionalDouble_OneOptionalInt_OneOptionalForm", &[req("string", ty::STRING), opt("double", ty::DOUBLE), opt("int", ty::INTEGER), opt("form", ty::ANY_FORM)]);
pub static ONE_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneString_OneOptionalInt_OneOptionalForm", &[req("string", ty::STRING), opt("int", ty::INTEGER), opt("form", ty::ANY_FORM)]);
pub static ONE_STRING_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneString_OneOptionalForm", &[req("string", ty::STRING), opt("form", ty::ANY_FORM)]);
pub static EVENT_NO_FLAG_ONE_STRING_ONE_OPTIONAL_FORM: Params = Params::new("kParams_EventNoFlag_OneString_OneOptionalForm", &[req("setOrRemove", ty::INTEGER), req("script", ty::ANY_FORM), req("string", ty::STRING), opt("form", ty::ANY_FORM)]);
pub static ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM: Params = Params::new("kParams_OneOptionalInt_OneOptionalForm", &[opt("int", ty::INTEGER), opt("form", ty::ANY_FORM)]);
pub static ONE_OPTIONAL_ACTOR_REF: Params = Params::new("kParams_OneOptionalActorRef", &[opt("actor reference", ty::ACTOR)]);
pub static NVSE_ONE_FORM_ONE_STRING: Params = Params::new("kNVSEParams_OneForm_OneString", &[req("form", ty::NVSE_FORM), req("string", ty::NVSE_STRING)]);
pub static ONE_FORM_ONE_OPTIONAL_INT: Params = Params::new("kParams_OneForm_OneOptionalInt", &[req("form", ty::ANY_FORM), opt("int", ty::INTEGER)]);
pub static FOUR_OPTIONAL_FLOATS: Params = Params::new("kParams_FourOptionalFloats", &[opt("float", ty::FLOAT), opt("float", ty::FLOAT), opt("float", ty::FLOAT), opt("float", ty::FLOAT)]);
pub static ONE_FORM_TWO_OPTIONAL_INTS: Params = Params::new("kParams_OneForm_TwoOptionalInts", &[req("form", ty::ANY_FORM), opt("int", ty::INTEGER), opt("int", ty::INTEGER)]);
pub static ONE_DOUBLE_TWO_INTS: Params = Params::new("kParams_OneDouble_TwoInts", &[req("double", ty::DOUBLE), req("int", ty::INTEGER), req("int", ty::INTEGER)]);
pub static CMD_PLACE_AT_RETICLE_ALT_PARAMS: Params = Params::new("Cmd_PlaceAtReticleAlt_Params", &[req("formToPlace", ty::ANY_FORM), opt("count", ty::INTEGER), opt("minDistance", ty::FLOAT), opt("maxDistance", ty::FLOAT), opt("healthPercent", ty::FLOAT)]);
pub static TWO_ACTOR_BASES: Params = Params::new("kParams_TwoActorBases", &[req("base actor", ty::ACTOR_BASE), req("base actor", ty::ACTOR_BASE)]);
pub static JIP_ONE_MAGIC_ITEM: Params = Params::new("kParams_JIP_OneMagicItem", &[req("Magic Item", ty::MAGIC_ITEM)]);

/// The slots in opcode order from `0x3C93`. Each: opcode, name, alias (empty for none), needs a
/// reference, parameters, return type, kind, and the source file (without its folder and `.h`) of
/// its `DEFINE_*` line.
pub static SLOTS: [Slot; 215] = [
    cmd(0x3c93, "ModNumericGameSetting", "", false, &ONE_STRING_ONE_FLOAT, NUM, Command, "SO_fn_Settings"),
    cmd(0x3c94, "ModNumericINISetting", "", false, &ONE_STRING_ONE_FLOAT, NUM, Command, "SO_fn_Settings"),
    cmd(0x3c95, "SetPlayerCanPickpocketEquippedItems", "SetPCCanStealEqItems", false, &ONE_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3c96, "GetPlayerCanPickpocketEquippedItems", "GetPCCanStealEqItems", false, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3c97, "GetPCHasSleepWaitOverride", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3c98, "SetPCHasSleepWaitOverride", "", false, &ONE_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3c99, "ShowingOffDisable", "DisableIFYouDidntNotice", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3c9a, "ShowingOffEnable", "EnableIFYouDidntNotice", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3c9b, "GetNumActorsInRangeFromRef", "", true, &ONE_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3c9c, "GetNumCombatActorsFromActor", "", true, &ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3c9d, "IsWeaponMelee", "", false, &ONE_OPTIONAL_OBJECT_ID, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3c9e, "IsEquippedWeaponMelee", "", true, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3c9f, "IsWeaponRanged", "", false, &ONE_OPTIONAL_OBJECT_ID, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ca0, "IsEquippedWeaponRanged", "", true, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ca1, "GetChallengeProgress", "", false, &ONE_CHALLENGE, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ca2, "ConditionPrint", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Debug"),
    cmd(0x3ca3, "MessageExAltShowoff", "", false, &JIP_ONE_FLOAT_ONE_INT_ONE_FORMAT_STRING, NUM, Command, "SO_fn_Misc"),
    cmd(0x3ca4, "GetNumQueuedCornerMessages", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3ca5, "GetCreatureTurningSpeed", "", false, &ONE_OPTIONAL_ACTOR_BASE, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3ca6, "SetCreatureTurningSpeed", "", false, &ONE_FLOAT_ONE_OPTIONAL_ACTOR_BASE, NUM, Command, "SO_fn_Actors"),
    cmd(0x3ca7, "GetCreatureFootWeight", "", false, &ONE_OPTIONAL_ACTOR_BASE, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3ca8, "SetCreatureFootWeight", "", false, &ONE_FLOAT_ONE_OPTIONAL_ACTOR_BASE, NUM, Command, "SO_fn_Actors"),
    cmd(0x3ca9, "SetCreatureReach", "", false, &ONE_INT_ONE_OPTIONAL_ACTOR_BASE, NUM, Command, "SO_fn_Actors"),
    cmd(0x3caa, "SetCreatureBaseScale", "", false, &ONE_FLOAT_ONE_OPTIONAL_ACTOR_BASE, NUM, Command, "SO_fn_Actors"),
    cmd(0x3cab, "DumpFormList", "FListDump", false, &ONE_FORM_LIST_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Debug"),
    cmd(0x3cac, "ListAddArray_OLD", "AddArrayToFormList_OLD", false, &ONE_FORMLIST_ONE_ARRAY_ONE_OPTIONAL_INDEX, NUM, Command, "SO_fn_Array"),
    cmd(0x3cad, "ListAddList", "AddFormListToFormList", false, &TWO_FORM_LISTS_ONE_OPTIONAL_INDEX, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cae, "IsAnimPlayingExCond", "", true, &JIP_ONE_INT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3caf, "GetNumCompassHostiles", "", false, &ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3cb0, "AuxStringMapArrayGetSize", "AuxStringMapSize", false, &ONE_STRING, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cb1, "AuxStringMapArrayGetValueType", "AuxStringMapGetValueType", false, &TWO_STRINGS, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cb2, "AuxStringMapArrayGetFloat", "AuxStringMapGetFlt", false, &TWO_STRINGS, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cb3, "AuxStringMapArrayGetRef", "AuxStringMapGetRef", false, &TWO_STRINGS, FORM, Command, "SO_fn_AuxVars"),
    cmd(0x3cb4, "AuxStringMapArrayGetString", "AuxStringMapGetStr", false, &TWO_STRINGS, STR, Command, "SO_fn_AuxVars"),
    cmd(0x3cb5, "AuxStringMapArrayGetFirst", "AuxStringMapFirst", false, &ONE_STRING, ARR, Command, "SO_fn_AuxVars"),
    cmd(0x3cb6, "AuxStringMapArrayGetNext", "AuxStringMapNext", false, &ONE_STRING, ARR, Command, "SO_fn_AuxVars"),
    cmd(0x3cb7, "AuxStringMapArrayGetKeys", "AuxStringMapKeys", false, &ONE_STRING, ARR, Command, "SO_fn_AuxVars"),
    cmd(0x3cb8, "AuxStringMapArrayGetAll", "AuxStringMapGetAll", false, &ONE_INT, ARR, Command, "SO_fn_AuxVars"),
    cmd(0x3cb9, "AuxStringMapArrayGetAsArray", "AuxStringMapGetAsArr", false, &ONE_STRING, ARR, Command, "SO_fn_AuxVars"),
    cmd(0x3cba, "AuxStringMapArraySetFromArray", "AuxStringMapSetFromArr", false, &ONE_STRING_ONE_ARRAY_ONE_OPTIONAL_INT, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cbb, "AuxStringMapArraySetFloat", "AuxStringMapSetFlt", false, &TWO_STRINGS_ONE_DOUBLE, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cbc, "AuxStringMapArraySetRef", "AuxStringMapSetRef", false, &TWO_STRINGS_ONE_FORM, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cbd, "AuxStringMapArraySetString", "AuxStringMapSetStr", false, &THREE_STRINGS, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cbe, "AuxStringMapArrayEraseKey", "AuxStringMapEraseKey", false, &TWO_STRINGS, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cbf, "AuxStringMapArrayValidateValues", "AuxStringMapValidateVals", false, &ONE_STRING, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cc0, "AuxStringMapArrayDestroy", "AuxStringMapDestroy", false, &ONE_STRING, NUM, Command, "SO_fn_AuxVars"),
    cmd(0x3cc1, "GetRadiationExtraData", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cc2, "SetRadiationExtraData", "", true, &ONE_FLOAT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cc3, "PlayerHasNightVisionActive", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cc4, "PlayerIsDrinkingPlacedWater", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cc5, "SetIsPCAMurderer", "YoureAMurderer", false, &ONE_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cc6, "IsNight", "BloodyTears", false, &ONE_OPTIONAL_FORM, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cc7, "IsLimbCrippled", "", true, &TWO_OPTIONAL_INTS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cc8, "GetNumCrippledLimbs", "", true, &ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cc9, "GetCrippledLimbsAsBitMask", "", true, &ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cca, "GetNumBrokenEquippedItems", "GetNumBrokenEq", true, &ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Items"),
    cmd(0x3ccb, "GetEquippedItemsAsBitMask", "GetOccupiedEquipSlots", true, &NO_PARAMS, NUM, Condition, "SO_fn_Items"),
    cmd(0x3ccc, "GetEquippedWeaponType", "", true, &NO_PARAMS, NUM, Condition, "SO_fn_Items"),
    cmd(0x3ccd, "GetBaseEquippedWeight", "", true, &ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Items"),
    cmd(0x3cce, "GetCalculatedEquippedWeight", "", true, &ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Items"),
    cmd(0x3ccf, "GetCalculatedMaxCarryWeight", "GetMaxCarryWeightPerkModified", true, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cd0, "GetShowOffDebugMode", "", false, &NO_PARAMS, NUM, Command, "SO_fn_Debug"),
    cmd(0x3cd1, "SetShowOffDebugMode", "", false, &ONE_INT, NUM, Command, "SO_fn_Debug"),
    cmd(0x3cd2, "UnequipItems", "", true, &FOUR_OPTIONAL_INTS, NUM, Command, "SO_fn_Items"),
    cmd(0x3cd3, "GetEquippedItems", "", true, &ONE_OPTIONAL_INT, ARR, Command, "SO_fn_Items"),
    cmd(0x3cd4, "IsBaseForm", "IsBasedForm", false, &ONE_FORM, NUM, Command, "SO_fn_Debug"),
    cmd(0x3cd5, "SetRandomizerSeed", "SetSeed", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cd6, "SetSeedUsingForm", "SetFormSeed", false, &ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cd7, "GetRandomizerSeed", "GetSeed", false, &NO_PARAMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cd8, "RandSeeded", "GenerateSeededRandomNumber", false, &TWO_INTS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cd9, "GetRandomPercentSeeded", "", false, &NO_PARAMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cda, "IsReferenceCloned", "IsRefrCloned", true, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cdb, "AdvanceSeed", "", false, &ONE_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3cdc, "IsTemporaryReference", "IsTempRefr", false, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3cdd, "GetPCHasScriptedFastTravelOverride", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3cde, "GetPCCanFastTravel", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3cdf, "GetWeaponHasFlag", "WeaponHasFlag", false, &ONE_INT_ONE_OPTIONAL_OBJECT_ID, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ce0, "GetActorHasBaseFlag", "ActorHasBaseFlag", false, &ONE_INT_ONE_OPTIONAL_ACTOR_BASE, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ce1, "RemoveAllItemsShowOff", "", true, &TWO_OPTIONAL_INTS_ONE_OPTIONAL_CONTAINER_REF_ONE_OPTIONAL_LIST, NUM, Command, "SO_fn_Items"),
    cmd(0x3ce2, "ForceWeaponJamAnim", "ForceJamAnim", true, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3ce3, "DisableAlt", "SnigOff", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3ce4, "EnableAlt", "SnigOn", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3ce5, "GetCalculatedSkillPoints", "GetCalculatedSkillPointsEarnedPerLevel", false, &ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ce6, "GetLevelUpMenuPoints", "", false, &TWO_OPTIONAL_INTS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3ce7, "ToggleQuestMessages", "", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3ce8, "GetCalculatedPerkPoints", "GetCalculatedPerkPointsEarnedPerLevel", false, &ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3ce9, "GetLevelUpMenuCurrentPage", "GetLevelUpMenuPage", false, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cea, "SetLevelUpMenuCurrentPage", "SetLevelUpMenuPage", false, &ONE_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3ceb, "ShowPerkMenu", "IfIDecideToGoWithYourFunctionWhatAreThePerks", false, &JIP_ONE_OPTIONAL_INT_ONE_OPTIONAL_STRING, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cec, "ShowSkillMenu", "ShowSkillsMenu", false, &TWO_OPTIONAL_INTS_ONE_OPTIONAL_STRING, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3ced, "GetLevelUpMenuUnspentPoints", "", false, &ONE_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cee, "SetLevelUpMenuCanExitEarly", "", false, &ONE_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cef, "SetLevelUpMenuPoints", "", false, &TWO_INTS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf0, "CreateFolder", "CreateDirectory", false, &ONE_STRING, NUM, Command, "SO_fn_Files"),
    cmd(0x3cf1, "GetExplosionRefSource", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf2, "GetExplosionRefRadius", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf3, "SetExplosionRefRadius", "", true, &ONE_FLOAT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf4, "SetExplosionRefSource", "", true, &ONE_ACTOR_REF, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf5, "GetActorValueDamage", "GetAVDamage", true, &ONE_ACTOR_VALUE, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3cf6, "GetPipboyRadioVoiceEntryData", "", false, &ONE_INT_ONE_OPTIONAL_INT, ARR, Command, "SO_fn_Misc"),
    cmd(0x3cf7, "GetEquippedItemRefs", "", true, &ONE_OPTIONAL_INT, ARR, Command, "SO_fn_Items"),
    cmd(0x3cf8, "SetNoEquipShowOff", "SetNoEquipSO", false, &ONE_FORM_ONE_INT_ONE_OPTIONAL_SCRIPT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3cf9, "GetNoEquipShowOff", "GetNoEquipSO", false, &ONE_FORM_ONE_INT, AMB, Command, "SO_fn_Gameplay"),
    cmd(0x3cfa, "SetShowOffOnCornerMessageEventHandler", "SetOnCornerMessageEventHandler", false, &EVENT, NUM, Command, "ShowOffEvents"),
    cmd(0x3cfb, "GetIngestibleConsumeSound", "", false, &ONE_OPTIONAL_FORM, FORM, Command, "SO_fn_Items"),
    cmd(0x3cfc, "SetIngestibleConsumeSound", "", false, &ONE_FORM_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_Items"),
    cmd(0x3cfd, "SetFactionCombatReactionTemp", "", false, &SET_FACTION_COMBAT_REACTION, NUM, Command, "SO_fn_Factions"),
    cmd(0x3cfe, "GetEquippedItemRefForItem", "", true, &ONE_FORM, FORM, Command, "SO_fn_Items"),
    cmd(0x3cff, "SetAllyTemp", "SetAllyShowOff", false, &SET_ALLY_OR_ENEMY_TEMP, NUM, Command, "SO_fn_Factions"),
    cmd(0x3d00, "SetEnemyTemp", "SetEnemyShowOff", false, &SET_ALLY_OR_ENEMY_TEMP, NUM, Command, "SO_fn_Factions"),
    cmd(0x3d01, "TopicInfoGetResponseStrings", "", false, &ONE_FORM, ARR, Command, "SO_fn_Topics"),
    cmd(0x3d02, "TopicInfoSetResponseStrings_OLD", "", false, &ONE_FORM_ONE_ARRAY, NUM, Command, "SO_fn_Topics"),
    cmd(0x3d03, "TopicInfoSetNthResponseString", "", false, &ONE_FORM_ONE_INT_ONE_STRING, NUM, Command, "SO_fn_Topics"),
    cmd(0x3d04, "GetItemCanHaveHealth", "", false, &ONE_OPTIONAL_FORM, NUM, Condition, "SO_fn_Items"),
    cmd(0x3d05, "SayTo_GetSpeakingActor", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Actors"),
    cmd(0x3d06, "SayTo_GetTopic", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Actors"),
    cmd(0x3d07, "SayTo_GetTopicInfo", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Actors"),
    cmd(0x3d08, "SayTo_GetQuest", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Actors"),
    cmd(0x3d09, "FormListRemoveForm", "RemoveFormFromFormList", false, &ONE_FORM_LIST_ONE_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d0a, "GetZoneRespawns", "", false, &ONE_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d0b, "ClearCinematicTextQueue", "ClearQuestMessageQueue", false, &NO_PARAMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d0c, "GetCellEncounterZone", "GetCellZone", false, &ONE_FORM, FORM, Command, "SO_fn_Misc"),
    cmd(0x3d0d, "ShowPauseMenu", "", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d0e, "RemoveFormFromLeveledList", "SorryYoureNotOnTheListAnymore", false, &TWO_FORMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d0f, "SetWeaponFlag", "SetWeaponHasFlag", false, &TWO_INTS_ONE_OPTIONAL_OBJECT_ID, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d10, "SetOwnershipTemp", "ImGoingToBorrowThis", false, &TWO_OPTIONAL_FORMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d11, "IsActorAlt", "", false, &ONE_OPTIONAL_ACTOR_BASE, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d12, "ApplyEasing", "Ease", false, &ONE_DOUBLE_ONE_STRING_ONE_INT, NUM, Command, "SO_fn_Math"),
    cmd(0x3d13, "Matrix_IsMatrix_OLD", "Mat_IsMat_OLD", false, &ONE_ARRAY_ID, NUM, Command, "SO_fn_Math"),
    cmd(0x3d14, "Matrix3x3_GetQuaternion_OLD", "Mat_GetQuat_OLD", false, &ONE_ARRAY_ID, ARR, Command, "SO_fn_Math"),
    cmd(0x3d15, "Quaternion_GetMatrix_OLD", "Quat_GetMat_OLD", false, &ONE_ARRAY_ID, ARR, Command, "SO_fn_Math"),
    cmd(0x3d16, "Matrix_Transpose_OLD", "Mat_T_OLD", false, &ONE_ARRAY_ID, ARR, Command, "SO_fn_Math"),
    cmd(0x3d17, "Matrix_Dump_OLD", "Mat_Dump_OLD", false, &ONE_ARRAY_ID, NUM, Command, "SO_fn_Math"),
    cmd(0x3d18, "Matrix_ApplyOperationWithScalar_OLD", "Mat_ApplyOpWithScal_OLD", false, &ONE_ARRAY_ID_ONE_STRING_ONE_DOUBLE, ARR, Command, "SO_fn_Math"),
    cmd(0x3d19, "Matrix_ApplyOperationWithMatrix_OLD", "Mat_ApplyOpWithMat_OLD", false, &ONE_ARRAY_ID_ONE_STRING_ONE_ARRAY_ID, ARR, Command, "SO_fn_Math"),
    cmd(0x3d1a, "ReadFromJSONFile", "ReadFromJSON", false, &NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_BOOL, AMB, Expression, "SO_fn_Files"),
    cmd(0x3d1b, "WriteToJSONFile", "WriteToJSON", false, &NVSE_ONE_ELEM_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_INT_THREE_OPTIONAL_BOOLS, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d1c, "ListAddArray", "AddArrayToFormList", false, &NVSE_ONE_FORM_ONE_ARRAY_ONE_OPTIONAL_INDEX, NUM, Expression, "SO_fn_Array"),
    cmd(0x3d1d, "Matrix_IsMatrix", "Mat_IsMat", false, &NVSE_ONE_ARRAY, NUM, Expression, "SO_fn_Math"),
    cmd(0x3d1e, "Matrix3x3_GetQuaternion", "Mat_GetQuat", false, &NVSE_ONE_ARRAY, ARR, Expression, "SO_fn_Math"),
    cmd(0x3d1f, "Quaternion_GetMatrix", "Quat_GetMat", false, &NVSE_ONE_ARRAY, ARR, Expression, "SO_fn_Math"),
    cmd(0x3d20, "Matrix_Transpose", "Mat_T", false, &NVSE_ONE_ARRAY, ARR, Expression, "SO_fn_Math"),
    cmd(0x3d21, "Matrix_Dump", "Mat_Dump", false, &NVSE_ONE_ARRAY, NUM, Expression, "SO_fn_Math"),
    cmd(0x3d22, "Matrix_ApplyOperationWithScalar", "Mat_ApplyOpWithScal", false, &NVSE_ONE_ARRAY_ONE_STRING_ONE_DOUBLE, ARR, Expression, "SO_fn_Math"),
    cmd(0x3d23, "Matrix_ApplyOperationWithMatrix", "Mat_ApplyOpWithMat", false, &NVSE_ONE_ARRAY_ONE_STRING_ONE_ARRAY, ARR, Expression, "SO_fn_Math"),
    cmd(0x3d24, "TopicInfoSetResponseStrings", "", false, &NVSE_ONE_FORM_ONE_ARRAY, NUM, Expression, "SO_fn_Topics"),
    cmd(0x3d25, "GetCalculatedItemValue", "", false, &ONE_OPTIONAL_INT_ONE_OPTIONAL_OBJECT, NUM, Condition, "SO_fn_Items"),
    cmd(0x3d26, "SetINIValue_Cached", "SetINIValC", false, &NVSE_ONE_STRING_ONE_FLOAT_OR_STRING_TWO_OPTIONAL_STRINGS, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d27, "GetINIFloatOrCreate_Cached", "GetINIFltOrCreateC", false, &NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_FLOAT_ONE_OPTIONAL_STRING, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d28, "GetINIStringOrCreate_Cached", "GetINIStrOrCreateC", false, &NVSE_ONE_STRING_THREE_OPTIONAL_STRINGS, STR, Expression, "SO_fn_Files"),
    cmd(0x3d29, "GetINIFloatOrDefault_Cached", "GetINIFloat_Cached", false, &NVSE_ONE_STRING_ONE_OPTIONAL_STRING_ONE_OPTIONAL_FLOAT, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d2a, "GetINIStringOrDefault_Cached", "GetINIString_Cached", false, &NVSE_ONE_STRING_TWO_OPTIONAL_STRINGS, STR, Expression, "SO_fn_Files"),
    cmd(0x3d2b, "HasINISetting_Cached", "HasINISettingC", false, &NVSE_ONE_STRING_ONE_OPTIONAL_STRING, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d2c, "ClearFileCacheShowOff", "CloseFileSO", false, &NVSE_ONE_STRING_ONE_NUMBER, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d2d, "SaveCachedIniFile", "SaveCachedIni", false, &NVSE_ONE_OPTIONAL_STRING, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d2e, "ReloadIniCache", "", false, &NVSE_ONE_OPTIONAL_STRING, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d2f, "ResetInteriorAlt", "IWantThisRoomCleanRightNow", false, &ONE_INTERIOR_CELL, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d30, "SetEnableParent", "SetParentRef", true, &ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d31, "GetEquippedWeapon", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Items"),
    cmd(0x3d32, "GetEquippedWeaponRef", "", true, &NO_PARAMS, FORM, Command, "SO_fn_Items"),
    cmd(0x3d33, "GetCalculatedAPCost", "GetCalculatedWeaponAttackAPCost", false, &ONE_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d34, "GetPosArray", "", true, &NO_PARAMS, ARR, Command, "SO_fn_Refs"),
    cmd(0x3d35, "GetCompassTargets", "", false, &ONE_OPTIONAL_INT, ARR, Command, "SO_fn_Refs"),
    cmd(0x3d36, "SetLiveEffectMagnitudeModifier", "", false, &ONE_FLOAT_ONE_STRING, NUM, Command, "ShowOffEvents"),
    cmd(0x3d37, "IsOutsideMainThread", "", false, &NO_PARAMS, NUM, Command, "SO_fn_Debug"),
    cmd(0x3d38, "GetLiveEffectBaseTrait", "", false, &ONE_INT, NUM, Command, "ShowOffEvents"),
    cmd(0x3d39, "GetActorValueName", "GetAVName", false, &ONE_ACTOR_VALUE_ONE_OPTIONAL_INT, STR, Command, "SO_fn_Misc"),
    cmd(0x3d3a, "SetINIInteger_Cached", "SetINIIntC", false, &NVSE_ONE_STRING_ONE_INT_TWO_OPTIONAL_STRINGS, NUM, Expression, "SO_fn_Files"),
    cmd(0x3d3b, "GetAddedItemRefShowOff", "GetAddedItemRefSO", false, &NO_PARAMS, FORM, Command, "ShowOffEvents"),
    cmd(0x3d3c, "GetIsPlayerOverencumbered", "IsPCOverencumbered", false, &ONE_OPTIONAL_INT, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3d3d, "RefillPlayerAmmo", "", false, &ONE_INT, NUM, Command, "SO_fn_Debug"),
    cmd(0x3d3e, "AuxTimerStart", "", false, &ONE_STRING_ONE_OPTIONAL_DOUBLE_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d3f, "AuxTimerStop", "AuxTimerErase", false, &ONE_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d40, "AuxTimerPaused", "", false, &ONE_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d41, "AuxTimerTimeElapsed", "", false, &ONE_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d42, "AuxTimerTimeToCountdown", "", false, &ONE_STRING_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d43, "AuxTimerTimeLeft", "", false, &ONE_STRING_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_AuxTimer"),
    cmd(0x3d44, "SetOnAuxTimerStartHandler", "SetOnTimerStartHandler", false, &EVENT_NO_FLAG_ONE_STRING_ONE_OPTIONAL_FORM, NUM, Command, "ShowOffEvents"),
    cmd(0x3d45, "SetOnAuxTimerStopHandler", "SetOnTimerStopHandler", false, &EVENT_NO_FLAG_ONE_STRING_ONE_OPTIONAL_FORM, NUM, Command, "ShowOffEvents"),
    cmd(0x3d46, "ClearShowoffSavedData", "", false, &TWO_INTS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d47, "SetAmmoName", "", false, &ONE_STRING_ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d48, "GetAmmoName", "", false, &ONE_OPTIONAL_INT_ONE_OPTIONAL_FORM, STR, Command, "SO_fn_Misc"),
    cmd(0x3d49, "KillAllHostiles", "", false, &ONE_OPTIONAL_ACTOR_REF, NUM, Command, "SO_fn_Debug"),
    cmd(0x3d4a, "IsAiming", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d4b, "IsBlockingOrAiming", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d4c, "SetOnAuxTimerUpdateHandler", "SetOnTimerUpdateHandler", false, &EVENT_NO_FLAG_ONE_STRING_ONE_OPTIONAL_FORM, NUM, Command, "ShowOffEvents"),
    cmd(0x3d4d, "SetItemHotkeyIconPath", "", false, &NVSE_ONE_FORM_ONE_STRING, NUM, Expression, "SO_fn_Items"),
    cmd(0x3d4e, "GetItemHotkeyIconPath", "", false, &ONE_FORM_ONE_OPTIONAL_INT, STR, Command, "SO_fn_Items"),
    cmd(0x3d4f, "GetExplosionHitDamage", "", false, &NO_PARAMS, NUM, Command, "ShowOffEvents"),
    cmd(0x3d50, "SetExplosionHitDamage", "", false, &ONE_FLOAT, NUM, Command, "ShowOffEvents"),
    cmd(0x3d51, "IsJumping_BROKEN", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d52, "FreezeAmmoRegen", "", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d53, "GetCalculatedActorSpread", "", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d54, "GetIsActivationPromptShown", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Refs"),
    cmd(0x3d55, "GetHitLocationLingering", "", true, &NO_PARAMS, NUM, ConditionOnly, "SO_fn_Gameplay"),
    cmd(0x3d56, "HighlightAdditionalReferenceAlt", "", true, &FOUR_OPTIONAL_FLOATS, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d57, "GetVATSMaxEngageDistance", "", false, &NO_PARAMS, NUM, Command, "SO_fn_Gameplay"),
    cmd(0x3d58, "SetForceDrawHitscanProjectiles", "", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d59, "SetProjectileTracerChanceOverride", "", false, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d5a, "SpawnTracingProjectile", "", true, &ONE_FORM_TWO_OPTIONAL_INTS, FORM, Command, "SO_fn_Misc"),
    cmd(0x3d5b, "GetVATSTargetable", "", true, &NO_PARAMS, NUM, Condition, "SO_fn_Gameplay"),
    cmd(0x3d5c, "GetProjectileRefIsStuck", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Refs"),
    cmd(0x3d5d, "ForceRecoilAnim", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d5e, "ForceHitStaggerReaction", "ForceHitReaction", true, &ONE_OPTIONAL_INT, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d5f, "IsPlayerLookingAround", "", false, &NO_PARAMS, NUM, Condition, "SO_fn_Misc"),
    cmd(0x3d60, "GetActorFadeState", "", true, &NO_PARAMS, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d61, "IsActorInvisibleToPlayer", "", true, &NO_PARAMS, NUM, Condition, "SO_fn_Actors"),
    cmd(0x3d62, "IsFormLoading", "", false, &ONE_FORM, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d63, "ApplyEasingAlt", "EaseAlt", false, &ONE_DOUBLE_TWO_INTS, NUM, Command, "SO_fn_Math"),
    cmd(0x3d64, "PatchFreezeTime", "", false, &NO_PARAMS, NUM, Command, "SO_fn_Misc"),
    cmd(0x3d65, "PlaceAtReticleAlt", "", true, &CMD_PLACE_AT_RETICLE_ALT_PARAMS, FORM, Command, "SO_fn_Refs"),
    cmd(0x3d66, "ToANSIChar", "", false, &ONE_INT_ONE_OPTIONAL_INT, STR, Command, "SO_fn_Misc"),
    cmd(0x3d67, "GetWorldOffsetPosArray", "", true, &NO_PARAMS, ARR, Command, "SO_fn_Refs"),
    cmd(0x3d68, "BaseCopyFaceGenFrom", "", false, &TWO_ACTOR_BASES, NUM, Command, "SO_fn_Actors"),
    cmd(0x3d69, "GetSpellUsageNumEx", "", true, &JIP_ONE_MAGIC_ITEM, NUM, Condition, "SO_fn_Items"),
];
