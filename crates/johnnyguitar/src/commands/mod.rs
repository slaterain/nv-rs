//! JohnnyGuitar NVSE's commands built so far, by source file (`JG/functions/fn_*.cpp`). Each module
//! lists its built commands with their handlers; [`install`] gives them to the table
//! ([`crate::table::set_handlers`]), which writes nothing while JohnnyGuitar answers "not
//! installed".

use engine_core::prelude::*;

pub mod fn_av;
pub mod fn_book;
pub mod fn_dial;
pub mod fn_event;
pub mod fn_file;
pub mod fn_form;
pub mod fn_gamebryo;
pub mod fn_gameplay;
pub mod fn_math;
pub mod fn_mediaset;
pub mod fn_region;
pub mod fn_terminal;
pub mod fn_ui;
pub mod fn_utility;

/// A module's built commands: opcode, execute, and the condition eval of a command a condition can
/// use.
pub type Handlers = &'static [(u32, AbiFn, Option<AbiFn>)];

/// Every module's list.
pub fn all() -> impl Iterator<Item = &'static (u32, AbiFn, Option<AbiFn>)> {
    fn_math::COMMANDS
        .iter()
        .chain(fn_math::nodes::COMMANDS)
        .chain(fn_utility::COMMANDS)
        .chain(fn_utility::menus::COMMANDS)
        .chain(fn_utility::animation::COMMANDS)
        .chain(fn_utility::arrays::COMMANDS)
        .chain(fn_utility::visuals::COMMANDS)
        .chain(fn_utility::internals::COMMANDS)
        .chain(fn_utility::patches::COMMANDS)
        .chain(fn_form::COMMANDS)
        .chain(fn_form::weapon_traits::COMMANDS)
        .chain(fn_form::visual_traits::COMMANDS)
        .chain(fn_form::idle_camera::COMMANDS)
        .chain(fn_form::effects_recipes::COMMANDS)
        .chain(fn_form::factions_quests::COMMANDS)
        .chain(fn_form::notes::COMMANDS)
        .chain(fn_form::race_facegen::COMMANDS)
        .chain(fn_form::sounds_music::COMMANDS)
        .chain(fn_form::references::COMMANDS)
        .chain(fn_form::cells::COMMANDS)
        .chain(fn_form::call_per_ref::COMMANDS)
        .chain(fn_form::barter::COMMANDS)
        .chain(fn_gameplay::COMMANDS)
        .chain(fn_gameplay::actors::COMMANDS)
        .chain(fn_gameplay::compass::COMMANDS)
        .chain(fn_gameplay::effects::COMMANDS)
        .chain(fn_gameplay::navmesh::COMMANDS)
        .chain(fn_gameplay::sounds::COMMANDS)
        .chain(fn_gameplay::weapons::COMMANDS)
        .chain(fn_gameplay::casino::COMMANDS)
        .chain(fn_gameplay::holotape::COMMANDS)
        .chain(fn_gameplay::menus_hud::COMMANDS)
        .chain(fn_gameplay::world::COMMANDS)
        .chain(fn_gamebryo::nodes::COMMANDS)
        .chain(fn_gamebryo::particles::COMMANDS)
        .chain(fn_gamebryo::properties::COMMANDS)
        .chain(fn_ui::COMMANDS)
        .chain(fn_ui::map::COMMANDS)
        .chain(fn_ui::menus::COMMANDS)
        .chain(fn_ui::scope::COMMANDS)
        .chain(fn_ui::text::COMMANDS)
        .chain(fn_dial::COMMANDS)
        .chain(fn_dial::topic_info::COMMANDS)
        .chain(fn_av::alt::COMMANDS)
        .chain(fn_region::weathers::COMMANDS)
        .chain(fn_event::COMMANDS)
        .chain(fn_terminal::menu_items::COMMANDS)
        .chain(fn_book::flags_skill::COMMANDS)
        .chain(fn_mediaset::traits::COMMANDS)
        .chain(fn_mediaset::audio_markers::COMMANDS)
        .chain(fn_mediaset::acoustic_space::COMMANDS)
        .chain(fn_file::hash::COMMANDS)
        .chain(fn_file::bitmap::COMMANDS)
        .chain(fn_file::textures::COMMANDS)
        .chain(fn_file::archives::COMMANDS)
        .chain(fn_file::sounds::COMMANDS)
        .chain(fn_event::quests::COMMANDS)
        .chain(fn_event::world::COMMANDS)
        .chain(fn_event::actors::COMMANDS)
        .chain(fn_event::dialogue::COMMANDS)
}

/// How many commands are built.
pub fn built() -> usize {
    all().count()
}

/// Every built command's handlers into the table.
pub fn install(e: &mut Engine) {
    for &(opcode, execute, eval) in all() {
        crate::table::set_handlers(e, opcode, execute, eval);
    }
    fn_event::install(e);
}

/// `Script::GetConsoleOuput` (`005E23F0`, `cdecl`: the running line's console flag, the thread's
/// TLS byte +0x268).
const CONSOLE_OUTPUT: u32 = 0x005e_23f0;

/// The 5.28 release's `if (IsConsoleMode()) Console_Print(format, ...)` (its copy of xNVSE's
/// `GameAPI.cpp`), which every command built here echoes with: `IsConsoleMode` is the running
/// line's console flag alone (`TLSData::bConsoleOutput`, the TLS byte +0x268 that `005E23F0`
/// reads), and `Console_Print` prints through the console
/// (`ConsoleManager::GetSingleton(true)->Print`, [`nvse::commands::console_print`]) without the
/// checks of the game's `Interface::PrintLine` (`00703C00`, which the later development commit
/// c87905e uses); the words of the arguments as the format takes them (a double is two).
pub fn console_echo(e: &mut Engine, format: &str, words: &[u32]) {
    if e.call(CONSOLE_OUTPUT, &args![]).u32() & 0xff == 0 {
        return;
    }
    nvse::commands::console_print(e, format, words);
}

/// An element JohnnyGuitar appends to an array (`NVSEArrayVarInterface::Element`): a number, a
/// form (its address, 0 for none) or an array's id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Element {
    Number(f64),
    Form(u32),
    Array(u32),
}

// Translated from xNVSE 6.4.9 (xNVSE/NVSE at 0ccd23a), ArrayVar.cpp: ArrayAPI::CreateArray.
/// `g_arrInterface->CreateArray(nullptr, 0, scriptObj)`: an empty packed array of numbers owned by
/// the calling script's mod (temporary until a variable refers to it); its id.
pub fn create_array(e: &mut Engine, script: u32) -> u32 {
    let modi = nvse::vars::script_mod_index(e, script);
    nvse::vars::create_array(e, nvse::vars::KEY_NUMBER, true, modi)
}

// Translated from xNVSE 6.4.9 (xNVSE/NVSE at 0ccd23a), ArrayVar.cpp: ArrayAPI::CreateMap.
/// `g_arrInterface->CreateMap(nullptr, nullptr, 0, scriptObj)`: an empty map keyed by number
/// (the array is not packed), owned by the calling script's mod; its id. Elements are put in with
/// [`nvse::vars::set_element`].
pub fn create_map(e: &mut Engine, script: u32) -> u32 {
    let modi = nvse::vars::script_mod_index(e, script);
    nvse::vars::create_array(e, nvse::vars::KEY_NUMBER, false, modi)
}

// Translated from xNVSE 6.4.9 (xNVSE/NVSE at 0ccd23a), ArrayVar.cpp: ArrayAPI::AppendElement and
// ArrayVar::SetElementFromAPI.
/// `AppendElement(arr, value)`: at the end of the packed array `id`, a form stored as its id (0 for
/// none); nothing for a missing array or a map.
pub fn append_element(e: &mut Engine, id: u32, element: Element) {
    let Some(len) = nvse::vars::array(e, id)
        .filter(|a| a.key_type == nvse::vars::KEY_NUMBER && a.packed)
        .map(|a| a.len())
    else {
        return;
    };
    let value = match element {
        Element::Number(v) => nvse::vars::Value::Number(v),
        Element::Form(0) => nvse::vars::Value::Form(0),
        Element::Form(form) => nvse::vars::Value::Form(e.mem.u32(form + 0xc)),
        Element::Array(array) => nvse::vars::Value::Array(array),
    };
    nvse::vars::set_element(e, id, &nvse::vars::Key::Number(len as f64), value);
}

// Translated from xNVSE 6.4.9 (xNVSE/NVSE at 0ccd23a), ArrayVar.cpp:
// ArrayAPI::AssignArrayCommandResult.
/// `AssignCommandResult(arr, result)`: the array's id into the command's result; false, the result
/// left alone, for no such array.
pub fn assign_array_result(e: &mut Engine, a: &nvse::CommandArgs, id: u32) -> bool {
    if !nvse::vars::array_exists(e, id) {
        return false;
    }
    a.set_result(e, f64::from(id));
    true
}
