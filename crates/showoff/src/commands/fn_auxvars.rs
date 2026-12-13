//! `SHOWOFF-NVSE/functions/SO_fn_AuxVars.h` (ShowOff NVSE 1.84), the aux string maps: named maps
//! of string keys to numbers, forms and texts, kept per mod (file header: "Credits: JIPLN for
//! AuxVars and RefMap code, which composes 99% of the code below"), the commands built so far:
//! `AuxStringMapArrayGetFloat`, `AuxStringMapArrayGetString`, `AuxStringMapArraySetFromArray` and
//! `AuxStringMapArraySetFloat`.
//!
//! The maps are JIP LN's ref maps with a string key in place of a reference
//! (`AuxStringMapInfo`, JIP's `AuxVarInfo`; `AuxStringMapAddValue`, JIP's `RefMapAddValue`): a map
//! name beginning `*` is temporary (never saved, kept for the session), any other is saved in the
//! co-save ([`crate::cosave`], `SMSO`); a name whose first character after an optional `*` is
//! `_` is shared by every mod (mod index 0xFF), any other belongs to the calling script's mod.
//! Names and keys are found by their hash without case ([`crate::containers`]). A value is JIP's
//! `AuxVariableValue` (ShowOff's copy: a text is not cut at 0x1FFF bytes). A command that changes
//! a saved map marks the string maps changed for the co-save.
//!
//! JIP LN NVSE's code (GPL-3.0), in ShowOff NVSE 1.84 at 3df48c8.

use super::Handlers;
use crate::containers::{default_map, Name, UnorderedMap};
use crate::cosave::{self, changed};
use crate::ShowOff;
use engine_core::prelude::*;
use jip::commands::jip_fn_aux_variable::{self, name_scope, value_float, value_text};
use nvse::args::Arg;
use nvse::commands::{arg_in_buffer, Read};
use nvse::vars::{self, Container, Data};
use nvse::{handled, CommandArgs};

pub use jip::cosave::Value;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_FLOAT, Some(get_float), None),
    (GET_STRING, Some(get_string), None),
    (SET_FROM_ARRAY, Some(set_from_array), None),
    (SET_FLOAT, Some(set_float), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_FLOAT: u32 = 0x3cb2;
pub(crate) const GET_STRING: u32 = 0x3cb4;
pub(crate) const SET_FROM_ARRAY: u32 = 0x3cba;
pub(crate) const SET_FLOAT: u32 = 0x3cbb;

/// `char varName[0x50]`, `char keyName[0x50]`.
const NAME_BUFFER: usize = 0x50;

/// A map's keys and values (`AuxStringMapIDsMap`), a mod's maps by name (`AuxStringMapVarsMap`),
/// the mods by index (`AuxStringMapModsMap`).
pub type Ids = UnorderedMap<Name, Value>;
pub type Vars = UnorderedMap<Name, Ids>;
pub type Mods = UnorderedMap<u32, Vars>;

/// The string maps: the saved ones (`s_auxStringMapArraysPerm`) and the temporary ones
/// (`s_auxStringMapArraysTemp`). The game's, in [`ShowOff`]'s shared slot (`g_Lock`).
pub struct StringMaps {
    pub saved: Mods,
    pub temp: Mods,
}

impl Default for StringMaps {
    fn default() -> Self {
        StringMaps {
            saved: default_map(),
            temp: default_map(),
        }
    }
}

impl StringMaps {
    /// The saved or the temporary maps (`AuxStringMapInfo::ModsMap`).
    pub fn map(&mut self, temp: bool) -> &mut Mods {
        if temp {
            &mut self.temp
        } else {
            &mut self.saved
        }
    }
}

fn maps(e: &mut Engine, temp: bool) -> &mut Mods {
    e.ext::<ShowOff>().string_maps.map(temp)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.h:
// AuxVariableValue::SetStr.
/// A text of type 4, its length (up to its first 0) kept in the 16-bit `length`.
pub fn text_value(text: &[u8]) -> Value {
    let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
    Value::Text {
        kind: 4,
        bytes: text[..end & 0xffff].to_vec(),
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.h:
// AuxVariableValue::SetElem.
/// An xNVSE array element as a value: JIP's ([`jip_fn_aux_variable::element_value`]), with a
/// string's text not cut ([`text_value`]).
pub fn element_value(e: &Engine, d: &Data) -> Value {
    match d {
        Data::Str(s) => text_value(s),
        _ => jip_fn_aux_variable::element_value(e, d),
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h: ASMFind.
/// The map `name` names (none for an empty name): its keys and values.
fn find<'a>(e: &'a mut Engine, script: u32, name: &[u8]) -> Option<&'a mut Ids> {
    if name.is_empty() {
        return None;
    }
    let (temp, m) = name_scope(e, script, name);
    maps(e, temp).get_mut(&m)?.get_mut(&Name(name.to_vec()))
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h:
// AuxStringMapAddValue.
/// The value of `key` in the map `name`, made (the mod's and the map's maps too) when not there;
/// a saved map marked changed. None for an empty name or key.
fn add_value<'a>(e: &'a mut Engine, script: u32, name: &[u8], key: &[u8]) -> Option<&'a mut Value> {
    if name.is_empty() || key.is_empty() {
        return None;
    }
    let (temp, m) = name_scope(e, script, name);
    if !temp {
        cosave::mark_changed(e, changed::STRING_MAPS);
    }
    let value = maps(e, temp)
        .emplace_with(m, default_map)
        .0
        .emplace_with(Name(name.to_vec()), default_map)
        .0
        .emplace_with(Name(key.to_vec()), || Value::Number(0.0))
        .0;
    Some(value)
}

/// The map's name and the key (`char varName[0x50]`, `char keyName[0x50]`) of a getter.
fn name_and_key(e: &Engine, read: &Read, command: &str) -> (Vec<u8>, Vec<u8>) {
    let name = arg_in_buffer(e, read, 0, NAME_BUFFER, command);
    let key = arg_in_buffer(e, read, 1, NAME_BUFFER, command);
    (name, key)
}

/// The value of the key a getter names, if its read succeeded and the map and key are there.
fn get_value(e: &mut Engine, a: &CommandArgs, command: &str) -> Option<Value> {
    let read = Read::of(e, a);
    let (name, key) = name_and_key(e, &read, command);
    if !read.ok {
        return None;
    }
    find(e, a.script, &name)?.get(&Name(key)).cloned()
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h:
// Cmd_AuxStringMapArrayGetFloat_Execute.
/// The key's number; 0 for none or a value of another type.
fn get_float(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if let Some(v) = get_value(e, &a, "AuxStringMapArrayGetFloat") {
        a.set_result(e, value_float(&v));
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h:
// Cmd_AuxStringMapArrayGetString_Execute.
/// The key's text as the string result; `""` for none or a value of another type.
fn get_string(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let text = get_value(e, &a, "AuxStringMapArrayGetString")
        .as_ref()
        .and_then(value_text)
        .unwrap_or_default();
    nvse::commands::string::assign_to_string_var(e, &a, &text);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h:
// Cmd_AuxStringMapArraySetFloat_Execute.
/// The key's value set to the number (the map made when not there). The result is left alone.
fn set_float(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (name, key) = name_and_key(e, &read, "AuxStringMapArraySetFloat");
    let number = match read.args.get(2) {
        Some(Arg::Double(v)) => *v,
        _ => 0.0,
    };
    if !read.ok {
        return handled(true);
    }
    if let Some(v) = add_value(e, a.script, &name, &key) {
        *v = Value::Number(number);
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_AuxVars.h:
// Cmd_AuxStringMapArraySetFromArray_Execute.
/// The map's keys and values set from a string map array: unless appending (the optional
/// integer), the map goes first (and its mod when left empty); then, when the array is there, a
/// saved map is marked changed, and when it is a string map each of its keys gets its element's
/// value (a key with an empty name is passed over). With no array the map is only cleared (and
/// not marked). 1.84 reads the first key of an empty array (past its storage): the port takes
/// such an array as no keys. The result is 0.
fn set_from_array(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let name = arg_in_buffer(e, &read, 0, NAME_BUFFER, "AuxStringMapArraySetFromArray");
    let id = read.int(1, 0);
    let append = read.int(2, 0);
    if !read.ok {
        return handled(true);
    }
    let (temp, m) = name_scope(e, a.script, &name);
    if append == 0 {
        let mods = maps(e, temp);
        if let Some(vars) = mods.get_mut(&m) {
            if vars.erase(&Name(name.clone())) && vars.is_empty() {
                mods.erase(&m);
            }
        }
    }
    let pairs: Option<Vec<(Vec<u8>, Data)>> = vars::array(e, id).map(|arr| match &arr.elements {
        Container::StrMap(v) => v.iter().map(|(k, el)| (k.clone(), el.data.clone())).collect(),
        _ => Vec::new(),
    });
    let Some(pairs) = pairs else {
        return handled(true);
    };
    for (key, data) in pairs {
        let value = element_value(e, &data);
        if let Some(v) = add_value(e, a.script, &name, &key) {
            *v = value;
        }
    }
    if !temp {
        cosave::mark_changed(e, changed::STRING_MAPS);
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_auxvars_tests.rs"]
mod tests;
