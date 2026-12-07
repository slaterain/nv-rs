//! ShowOff NVSE's commands built so far, by the source file of their `DEFINE_*` lines
//! ([`crate::table::Slot::file`]): the commands of `SHOWOFF-NVSE/functions/SO_fn_<Name>.h` (and
//! the `.cpp` beside it) go in `fn_<name>.rs` here (`SO_fn_AuxVars` in `fn_auxvars.rs`), those of
//! `Events/ShowOffEvents.h` in `fn_events.rs`; each module's tests in `fn_<name>_tests.rs` beside
//! it. Each module lists its built commands with their handlers in a `pub static COMMANDS:
//! Handlers`, and has its line in the `modules!` list below; [`install`] gives them to the table
//! ([`crate::table::set_handlers`]), which writes nothing while ShowOff answers "not installed".

use engine_core::prelude::*;

/// A module's built commands: opcode, execute (`None` only for a condition-only command,
/// [`crate::table::Kind::ConditionOnly`]), and the condition eval of a command a condition can
/// use.
pub type Handlers = &'static [(u32, Option<AbiFn>, Option<AbiFn>)];

/// The built modules: each one's `pub mod` and its `COMMANDS` in `MODULES`.
macro_rules! modules {
    ($($module:ident),* $(,)?) => {
        $(pub mod $module;)*

        /// Every built module's list.
        const MODULES: &[Handlers] = &[$($module::COMMANDS),*];
    };
}

// One line a module, in the order of their names.
modules! {
    fn_actors,
    fn_auxtimer,
    fn_auxvars,
    fn_debug,
    fn_events,
    fn_files_ini,
    fn_files_json,
    fn_gameplay,
    fn_items,
    fn_misc,
    fn_topics,
}

/// Every module's list, in one.
pub fn all() -> impl Iterator<Item = &'static (u32, Option<AbiFn>, Option<AbiFn>)> {
    MODULES.iter().copied().flatten()
}

/// Every built command's handlers into the table.
pub fn install(e: &mut Engine) {
    for &(opcode, execute, eval) in all() {
        crate::table::set_handlers(e, opcode, execute, eval);
    }
}
