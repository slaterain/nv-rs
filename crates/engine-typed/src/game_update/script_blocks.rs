//! The scripts' block tests: the handler of each `Begin` block type that
//! `ScriptRunner::EvaluateLine` (`005e1550`) asks, every frame, for every block of every script
//! that runs (the block types' table `g_eventBlockCommandInfos`, `0118e2f0`: 0x26 records of 0x28
//! bytes, the handler at +0x18), with what they ask: the event flags' shared body (`005ca1c0`),
//! the event list's test and its new entry (`005a8ef0`, `005a8d20`), a reference's action flags
//! (`00572d30`, `TESObjectREFR::ClearAction` `00572db0`), the menu mode's condition
//! (`Script::GetMenuModeConditionFunction`, `0059c380`); and the command record lookup the runner
//! asks for every command line (`ScriptCompiler::GetFunctionDef`, `005b1120`).
//!
//! The block types (the exe's names) and their handlers: `GameMode` (0, `005c42a0`), `MenuMode`
//! (1, `005c4240`), `OnActivate` (2, `005ca3f0`); the event flags with one argument, the event:
//! `OnAdd` (3, `005ca200`), `OnEquip` and `OnActorEquip` (4, 28: `005ca2d0`), `OnUnequip` and
//! `OnActorUnequip` (5, 29: `005ca330`), `OnDrop` (6, `005ca390`), `OnHit` (8, `005ca670`),
//! `OnDeath` (10, `005ca800`), `OnMurder` (11, `005ca8d0`), `OnPackageStart` (15, `005ca9b0`),
//! `OnPackageDone` (16, `005caa20`), `OnPackageChange` (20, `005caa90`), `OnMagicEffectHit` (22,
//! `005cab60`), `OnSell` (23, `005ca260`), `OnTrigger` (24, `005cabd0`), `OnStartCombat` (25,
//! `005ca860`), `OnTriggerEnter` (26, `005cac40`), `OnTriggerLeave` (27, `005cacb0`); with none:
//! `OnCombatEnd` (12, `005ca930`), `OnLoad` (21, `005cab00`), `OnReset` (30, `005cab30`), `OnOpen`,
//! `OnClose`, `OnGrab`, `OnRelease` (31 to 34: `005ca540`, `005ca570`, `005ca5a0`, `005ca5d0`),
//! `OnFire` (36, `005ca510`); `OnDestructionStageChange` (35, `005ca600`: one argument, unused),
//! `SayToDone` (7, `005ca950`: the parser's answer ignored), `OnHitWith` (9, `005ca6e0`: the
//! argument may be a list form), `ScriptEffectStart`, `ScriptEffectFinish` (17, 18: `005c42e0`,
//! `005c4320`, the event list's block bytes), `ScriptEffectUpdate` (19, `005c4360`, the running
//! script's) and `OnNPCActivate` (37, `005ca470`, the reference's slot 0x168). Types 13 and 14
//! (`Unused`, `Unused2`) have no handler.
//!
//! **Native.** The runner answers the table's word in place: when it holds one of these handlers
//! (as in the exe) the typed body runs as a typed call ([`block_test`]); any other word (JIP LN
//! NVSE's `MenuMode` routine, its type 0xE routine) is called through its address. Each handler
//! parses its argument into a local on the stack, as the exe does; `Script::ParseParameters`
//! (`005accb0`, `overridable.tsv`) is always called by address. The event flags' body and the
//! event list's test are this family's typed calls; the event list's walk (`005a90b0`) is the
//! scripts family's, the menu mode tests (`00702360`, `00702450`, `00702680`) the interface
//! family's, the action flags' (`0041b3a0`, `0041b470`) the extra data family's. The
//! one-instruction readers are read in place: a reference's extra data list (`005d43c0`, `+0x44`),
//! a form's type (`00401170`, the byte at +4), the object's address +0x18 (`00500940`: the
//! script's header, a list form's list), the byte `011dea2d` (`005c42d0`), a pointer's word test
//! (`005ca4f0`), a word at +0 (`00559450`) and a simple list's item, next and end test
//! (`006815c0`, `00726070`, `008256d0`).
//! A word the exe reads twice with nothing written between is read once; the slot 0x168 of
//! `005ca470` is asked each time the exe asks it (a virtual call may answer otherwise).
//!
//! **Extenders.** None wraps or patches these functions. The runner keeps its seams around the
//! block call (`005e16c3` before it, `005e1716` after it). JIP LN NVSE replaces the `MenuMode`
//! block's word in the table with its own routine (`jip::overrides`), which the runner then calls
//! by address. xNVSE moves the script command table: [`function_definition`] reads its start and
//! end from [`Engine::script_tables`], as the translation does.
//!
//! **Floats.** A result is the `double` 0.0 or 1.0 (`FLDZ`/`FLD1`, `FSTP double`) or, for the menu
//! mode's condition, a byte widened to a `double` (`FILD`): exact. `005ca6e0` goes on through a
//! list form's entries while the result compares equal to 0.0 (a NaN, never written there, would
//! stop it, as `FCOMP`'s unordered answer does).

use super::FAMILY;
use crate::{extra_data, interface, scripts};
use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `Script::ParseParameters` (`overridable.tsv`: YUP, xNVSE): by address.
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
/// The console's print (`cdecl`, a format and its words) and the menu mode's trace format
/// ("MenuMode %d >> %0.2f").
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const MENU_MODE_TRACE: u32 = 0x0103_4da0;
/// The byte at TLS +0x268: the condition functions print their result when it is set.
const TLS_TRACE: u32 = 0x268;
/// The byte `GameMode` tests besides the menu mode (`005c42d0`).
const GAME_MODE_OFF: u32 = 0x011d_ea2d;
/// The menu mode's "top menu only" byte.
const MENU_TOP_ONLY: u32 = 0x011c_ab24;
/// `TESObjectREFR::GetOriginalOpenByDefaultState` (`00561d90`): by address.
const ORIGINAL_OPEN_STATE: u32 = 0x0056_1d90;
/// A form's `AddChange` and `RemoveChange` slots, and the open-state change.
const SLOT_ADD_CHANGE: u32 = 0x48;
const SLOT_REMOVE_CHANGE: u32 = 0x4c;
const CHANGE_OPEN_STATE: u32 = 0x0080_0000;
/// A reference's extra data list (`005d43c0`, `+0x44`).
const REFERENCE_EXTRA: u32 = 0x44;
/// The slot `005ca470` asks (`+0x168`) and the one `005ca6e0` asks of a list form's entry
/// (`+0xe4`).
const SLOT_168: u32 = 0x168;
const SLOT_E4: u32 = 0xe4;
/// A list form's type (`0x55`) and its list (`00500940`: the form +0x18).
const FORM_TYPE_LIST: u8 = 0x55;
const PLUS_18: u32 = 0x18;
/// A script event list's action list (+8) and an action's flags (+4).
const EVENTS_ACTIONS: u32 = 8;
const ACTION_FLAGS: u32 = 4;
/// The memory context's scope guard (`00404eb0` with kind 0x15, 1, the source file `01036d58` and
/// line 300; `00404ee0`), `operator new` (`00401000`), the simple list's constructor (`0096a2d0`)
/// and its add at the head (`005ae3d0`): by address.
const SCOPE_OPEN: u32 = 0x0040_4eb0;
const SCOPE_CLOSE: u32 = 0x0040_4ee0;
const SCOPE_KIND: u32 = 0x15;
const SOURCE_FILE: u32 = 0x0103_6d58;
const SCOPE_LINE: u32 = 300;
const ALLOCATE: u32 = 0x0040_1000;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
/// The console command table (opcodes 0x100 to 0x1cc, 0x28 bytes each).
const CONSOLE_COMMANDS: u32 = 0x0118_e8e0;
const RECORD_SIZE: u32 = 0x28;

/// The eight words every command handler takes (`cdecl`), in their order: the parameter list, the
/// script's data, the reference it runs on, its container, the running script, the event list,
/// the result's `double` and the data's offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub params: u32,
    pub data: u32,
    pub this_obj: u32,
    pub container: u32,
    pub script: u32,
    pub event_list: u32,
    pub result: u32,
    pub offset: u32,
}

impl Arg for Command {
    const WORDS: usize = 8;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut next = || u32::take(words, i);
        Command {
            params: next(),
            data: next(),
            this_obj: next(),
            container: next(),
            script: next(),
            event_list: next(),
            result: next(),
            offset: next(),
        }
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.words());
    }
}

impl Command {
    /// The eight words, in the call's order.
    #[inline]
    pub fn words(self) -> [u32; 8] {
        [
            self.params,
            self.data,
            self.this_obj,
            self.container,
            self.script,
            self.event_list,
            self.result,
            self.offset,
        ]
    }

    /// `Script::ParseParameters` into one word on the stack preset to `init`: its answer and the
    /// word it left.
    #[inline]
    fn parse_one(self, e: &mut Engine, init: u32) -> (bool, u32) {
        e.with_stack(4, |e, local| {
            let local = local.addr();
            e.mem.set_u32(local, init);
            let parsed = e
                .call(
                    PARSE_PARAMETERS,
                    &args![
                        self.params,
                        self.data,
                        self.offset,
                        self.this_obj,
                        self.container,
                        self.script,
                        self.event_list,
                        local
                    ],
                )
                .bool();
            (parsed, e.mem.u32(local))
        })
    }

    /// The result's `double`.
    #[inline]
    fn set(self, e: &mut Engine, value: f64) {
        e.mem.set_f64(self.result, value);
    }

    /// The event flags' body with `mask` and `event` on this command's reference and event list.
    #[inline]
    fn flag(self, e: &mut Engine, mask: u32, event: u32) {
        typed_call!(
            FAMILY,
            0x005c_a1c0,
            event_flag(e, mask, self.this_obj, event, self.event_list, self.result)
        );
    }

    /// An event flag handler with one argument: false when it does not parse (the result as it
    /// was), else the event flags' body with the argument as the event.
    #[inline]
    fn flag_with_argument(self, e: &mut Engine, mask: u32) -> bool {
        let (parsed, event) = self.parse_one(e, 0);
        if !parsed {
            return false;
        }
        self.flag(e, mask, event);
        true
    }

    /// An event flag handler with no argument whose own body clears the result first.
    #[inline]
    fn flag_cleared(self, e: &mut Engine, mask: u32) -> bool {
        self.set(e, 0.0);
        self.flag(e, mask, 0);
        true
    }

    /// An event flag handler with no argument that leaves the clear to the body.
    #[inline]
    fn flag_plain(self, e: &mut Engine, mask: u32) -> bool {
        self.flag(e, mask, 0);
        true
    }
}

// Typed from 005ca200
/// `OnAdd` (block type 3): event flag 1, its argument the event.
pub fn on_add(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x1)
}

// Typed from 005ca260
/// `OnSell` (block type 23): event flag 0x4000, its argument the event.
pub fn on_sell(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x4000)
}

// Typed from 005ca2d0
/// `OnEquip` and `OnActorEquip` (block types 4 and 28): event flag 2, its argument the event.
pub fn on_equip(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x2)
}

// Typed from 005ca330
/// `OnUnequip` and `OnActorUnequip` (block types 5 and 29): event flag 8, its argument the event.
pub fn on_unequip(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x8)
}

// Typed from 005ca390
/// `OnDrop` (block type 6): event flag 4, its argument the event.
pub fn on_drop(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x4)
}

// Typed from 005ca670
/// `OnHit` (block type 8): event flag 0x80, its argument the event.
pub fn on_hit(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x80)
}

// Typed from 005ca800
/// `OnDeath` (block type 10): event flag 0x10, its argument the event.
pub fn on_death(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x10)
}

// Typed from 005ca860
/// `OnStartCombat` (block type 25): event flag 0x8000, its argument the event.
pub fn on_start_combat(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x8000)
}

// Typed from 005ca8d0
/// `OnMurder` (block type 11): event flag 0x20, its argument the event.
pub fn on_murder(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x20)
}

// Typed from 005ca9b0
/// `OnPackageStart` (block type 15): event flag 0x200, its argument the event.
pub fn on_package_start(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x200)
}

// Typed from 005caa20
/// `OnPackageDone` (block type 16): event flag 0x400, its argument the event.
pub fn on_package_done(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x400)
}

// Typed from 005caa90
/// `OnPackageChange` (block type 20): event flag 0x800, its argument the event.
pub fn on_package_change(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x800)
}

// Typed from 005cab60
/// `OnMagicEffectHit` (block type 22): event flag 0x2000, its argument the event.
pub fn on_magic_effect_hit(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x2000)
}

// Typed from 005cabd0
/// `OnTrigger` (block type 24): event flag 0x1000_0000, its argument the event.
pub fn on_trigger(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x1000_0000)
}

// Typed from 005cac40
/// `OnTriggerEnter` (block type 26): event flag 0x2000_0000, its argument the event.
pub fn on_trigger_enter(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x2000_0000)
}

// Typed from 005cacb0
/// `OnTriggerLeave` (block type 27): event flag 0x4000_0000, its argument the event.
pub fn on_trigger_leave(e: &mut Engine, a: Command) -> bool {
    a.flag_with_argument(e, 0x4000_0000)
}

// Typed from 005ca510
/// `OnFire` (block type 36): event flag 0x40_0000 with event 0, the result cleared first.
pub fn on_fire(e: &mut Engine, a: Command) -> bool {
    a.flag_cleared(e, 0x40_0000)
}

// Typed from 005ca540
/// `OnOpen` (block type 31): event flag 0x1_0000 with event 0, the result cleared first.
pub fn on_open(e: &mut Engine, a: Command) -> bool {
    a.flag_cleared(e, 0x1_0000)
}

// Typed from 005ca570
/// `OnClose` (block type 32): event flag 0x2_0000 with event 0, the result cleared first.
pub fn on_close(e: &mut Engine, a: Command) -> bool {
    a.flag_cleared(e, 0x2_0000)
}

// Typed from 005ca5a0
/// `OnGrab` (block type 33): event flag 0x8_0000 with event 0, the result cleared first.
pub fn on_grab(e: &mut Engine, a: Command) -> bool {
    a.flag_cleared(e, 0x8_0000)
}

// Typed from 005ca5d0
/// `OnRelease` (block type 34): event flag 0x10_0000 with event 0, the result cleared first.
pub fn on_release(e: &mut Engine, a: Command) -> bool {
    a.flag_cleared(e, 0x10_0000)
}

// Typed from 005ca930
/// `OnCombatEnd` (block type 12): event flag 0x40 with event 0.
pub fn on_combat_end(e: &mut Engine, a: Command) -> bool {
    a.flag_plain(e, 0x40)
}

// Typed from 005cab00
/// `OnLoad` (block type 21): event flag 0x1000 with event 0.
pub fn on_load(e: &mut Engine, a: Command) -> bool {
    a.flag_plain(e, 0x1000)
}

// Typed from 005cab30
/// `OnReset` (block type 30): event flag 0x8000_0000 with event 0.
pub fn on_reset(e: &mut Engine, a: Command) -> bool {
    a.flag_plain(e, 0x8000_0000)
}

// Typed from 005ca600
/// `OnDestructionStageChange` (block type 35): the result 0.0, one argument parsed (preset to
/// 0x8000_0000, never used; false when it does not parse), then event flag 0x20_0000 with event 0.
pub fn on_destruction_stage_change(e: &mut Engine, a: Command) -> bool {
    a.set(e, 0.0);
    if !a.parse_one(e, 0x8000_0000).0 {
        return false;
    }
    a.flag(e, 0x20_0000, 0);
    true
}

// Typed from 005ca950
/// `SayToDone` (block type 7): the argument parsed with the parser's answer ignored; whatever the
/// local holds then (0 when nothing was written) is the event for flag 0x4_0000. Always true.
pub fn say_to_done(e: &mut Engine, a: Command) -> bool {
    let (_, event) = a.parse_one(e, 0);
    a.flag(e, 0x4_0000, event);
    true
}

// Typed from 005ca6e0
/// `OnHitWith` (block type 9): event flag 0x100. A plain argument (or none) is the event. A list
/// form's entries (form type 0x55, its list at +0x18) are asked in order while the result is 0.0:
/// the entry whose slot 0xe4 answers true is the event, else 0. False, the result as it was, when
/// the argument does not parse.
pub fn on_hit_with(e: &mut Engine, a: Command) -> bool {
    let (parsed, form) = a.parse_one(e, 0);
    if !parsed {
        return false;
    }
    if form == 0 || e.mem.u8(form.wrapping_add(4)) != FORM_TYPE_LIST {
        a.flag(e, 0x100, form);
        return true;
    }
    let mut node = form.wrapping_add(PLUS_18);
    while node != 0 && !super::node_is_end(e, node) {
        let item = super::node_item(e, node);
        node = super::node_next(e, node);
        let entry = if e.vcall(item, SLOT_E4, &args![]).bool() {
            item
        } else {
            0
        };
        a.flag(e, 0x100, entry);
        if e.mem.f64(a.result) != 0.0 {
            break;
        }
    }
    true
}

// Typed from 005ca3f0
/// `Script::OnActivateFunction` (block type 2): the result 0.0, one (unused) argument parsed
/// (false when it does not parse); with a reference, 1.0 when it has action 2 (`00572d30`), and
/// its actions 1 and 2 cleared (`00572db0`).
pub fn on_activate(e: &mut Engine, a: Command) -> bool {
    a.set(e, 0.0);
    if !a.parse_one(e, 0).0 {
        return false;
    }
    let reference = a.this_obj;
    if reference != 0 {
        if typed_call!(FAMILY, 0x0057_2d30, has_action(e, reference, 2)) {
            a.set(e, 1.0);
        }
        typed_call!(FAMILY, 0x0057_2db0, clear_action(e, reference, 1));
        typed_call!(FAMILY, 0x0057_2db0, clear_action(e, reference, 2));
    }
    true
}

// Typed from 005c42a0
/// `GameMode` (block type 0): the result 1.0 unless the interface is in menu mode (`00702360`) or
/// the byte `011dea2d` (`005c42d0`) is set, then 0.0. No argument.
pub fn game_mode(e: &mut Engine, a: Command) -> bool {
    let in_menu = typed_call!(
        interface::FAMILY,
        0x0070_2360,
        interface::interface_cpp::interface_is_in_menu_mode(e)
    );
    let off = in_menu || e.mem.u8(GAME_MODE_OFF) != 0;
    a.set(e, if off { 0.0 } else { 1.0 });
    true
}

// Typed from 005c4240
/// `Script::MenuModeFunction` (block type 1): parses the menu id (0 when absent) and answers the
/// menu mode's condition (`0059c380`) with it; false, the result as it was, when it does not parse.
pub fn menu_mode(e: &mut Engine, a: Command) -> bool {
    let (parsed, menu) = a.parse_one(e, 0);
    if !parsed {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0059_c380,
        menu_mode_condition(e, 0, menu, 0, a.result)
    )
}

// Typed from 005c42e0
/// `ScriptEffectStart` (block type 17): 1.0 when the event list's block (+0x10) has its first
/// byte set, else 0.0.
pub fn script_effect_start(e: &mut Engine, a: Command) -> bool {
    event_block_byte(e, a, 0);
    true
}

// Typed from 005c4320
/// `ScriptEffectFinish` (block type 18): 1.0 when the event list's block (+0x10) has its second
/// byte set, else 0.0.
pub fn script_effect_finish(e: &mut Engine, a: Command) -> bool {
    event_block_byte(e, a, 1);
    true
}

/// The result 0.0, then 1.0 when the event list's block (+0x10, read once) has the byte at `at`.
#[inline]
fn event_block_byte(e: &mut Engine, a: Command, at: u32) {
    a.set(e, 0.0);
    if a.event_list == 0 {
        return;
    }
    let block = e.mem.u32(a.event_list.wrapping_add(0x10));
    if block != 0 && e.mem.u8(block.wrapping_add(at)) != 0 {
        a.set(e, 1.0);
    }
}

// Typed from 005c4360
/// `ScriptEffectUpdate` (block type 19): 1.0 when the running script's header (`00500940`: +0x18,
/// asked twice by the exe, the same both times) has its byte +0x11 set, else 0.0.
pub fn script_effect_update(e: &mut Engine, a: Command) -> bool {
    a.set(e, 0.0);
    if a.script != 0 {
        let header = a.script.wrapping_add(PLUS_18);
        if header != 0 && e.mem.u8(header.wrapping_add(0x11)) != 0 {
            a.set(e, 1.0);
        }
    }
    true
}

// Typed from 005ca470
/// `OnNPCActivate` (block type 37): 1.0 unless the reference's slot 0x168 answers a pointer whose
/// word is set; the slot is asked each time the exe asks it (up to three times). The exe reads the
/// reference's vtable without a null test.
pub fn on_npc_activate(e: &mut Engine, a: Command) -> bool {
    a.set(e, 0.0);
    let reference = a.this_obj;
    let mut value = 0;
    if e.vcall(reference, SLOT_168, &args![]).u32() != 0 {
        let pointer = e.vcall(reference, SLOT_168, &args![]).u32();
        if e.mem.u32(pointer) != 0 {
            let pointer = e.vcall(reference, SLOT_168, &args![]).u32();
            value = e.mem.u32(pointer);
        }
    }
    if reference != 0 && value == 0 {
        a.set(e, 1.0);
    }
    true
}

// Typed from 005ca1c0
/// The event flags' shared body: the result 0.0, then 1.0 when the reference and the event list
/// are given and the list's action of `event` has a bit of `mask` (`005a8ef0`).
pub fn event_flag(
    e: &mut Engine,
    mask: u32,
    this_obj: u32,
    event: u32,
    event_list: u32,
    result: u32,
) {
    e.mem.set_f64(result, 0.0);
    if this_obj != 0
        && event_list != 0
        && typed_call!(FAMILY, 0x005a_8ef0, has_event(e, event_list, event, mask))
    {
        e.mem.set_f64(result, 1.0);
    }
}

// Typed from 005a8ef0
/// Whether the event list's action of `form` has a bit of `mask`; without one the list gets one
/// (`005a8d20`) and the answer is false.
pub fn has_event(e: &mut Engine, this: u32, form: u32, mask: u32) -> bool {
    let action = typed_call!(
        scripts::FAMILY,
        0x005a_90b0,
        scripts::run::find_action(e, Ptr::new(this), form, false)
    )
    .addr();
    if action == 0 {
        typed_call!(FAMILY, 0x005a_8d20, add_event(e, this, form));
        return false;
    }
    e.mem.u32(action.wrapping_add(ACTION_FLAGS)) & mask != 0
}

// Typed from 005a8d20
/// The event list's action of `form` made when it has none (flags 0, added at the head; the list
/// made first when there is none), inside the memory context's scope guard.
pub fn add_event(e: &mut Engine, this: u32, form: u32) {
    e.with_stack(4, |e, guard| {
        let guard = guard.addr();
        e.call(
            SCOPE_OPEN,
            &args![guard, SCOPE_KIND, 1u32, SOURCE_FILE, SCOPE_LINE],
        );
        let actions = this.wrapping_add(EVENTS_ACTIONS);
        if e.mem.u32(actions) == 0 {
            let block = e.call(ALLOCATE, &args![8u32]).u32();
            let list = if block == 0 {
                0
            } else {
                e.call(LIST_CONSTRUCT, &args![block]).u32()
            };
            e.mem.set_u32(actions, list);
        }
        let found = typed_call!(
            scripts::FAMILY,
            0x005a_90b0,
            scripts::run::find_action(e, Ptr::new(this), form, false)
        )
        .addr();
        if found == 0 {
            let block = e.call(ALLOCATE, &args![8u32]).u32();
            e.mem.set_u32(block, form);
            e.mem.set_u32(block.wrapping_add(ACTION_FLAGS), 0);
            let list = e.mem.u32(actions);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), block);
                e.call(LIST_ADD_HEAD, &args![list, slot.addr()]);
            });
        }
        e.call(SCOPE_CLOSE, &args![guard]);
    });
}

// Typed from 00572d30
/// Whether the reference's action flags (its extra data list's, `0041b3a0`) have a bit of `mask`.
pub fn has_action(e: &mut Engine, this: u32, mask: u32) -> bool {
    let extra = this.wrapping_add(REFERENCE_EXTRA);
    typed_call!(
        extra_data::FAMILY,
        0x0041_b3a0,
        extra_data::setters::has_action_flag(e, extra, mask)
    )
}

// Typed from 00572db0
/// `TESObjectREFR::ClearAction`: the bits of `mask` cleared in the reference's action flags
/// (`0041b470`). For the mask 4 the reference's open-state change goes the other way round first:
/// `AddChange` (slot 0x48) when its original open-by-default state (`00561d90`) is set,
/// `RemoveChange` (slot 0x4c) otherwise.
pub fn clear_action(e: &mut Engine, this: u32, mask: u32) {
    if mask == 4 {
        let slot = if e.call(ORIGINAL_OPEN_STATE, &args![this]).u8() != 0 {
            SLOT_ADD_CHANGE
        } else {
            SLOT_REMOVE_CHANGE
        };
        e.vcall(this, slot, &args![CHANGE_OPEN_STATE]);
    }
    let extra = this.wrapping_add(REFERENCE_EXTRA);
    typed_call!(
        extra_data::FAMILY,
        0x0041_b470,
        extra_data::setters::remove_action_flags(e, extra, mask)
    );
}

// Typed from 0059c380
/// `Script::GetMenuModeConditionFunction`: with menu id 0 whether the interface is in menu mode
/// (`00702360`, its byte widened to a `double`); otherwise 1.0 when that menu is the top one
/// (`00702450`, with the byte `011cab24` set) or visible (`00702680` with mask 0), else 0.0. With
/// the thread's trace byte set the result goes to the console.
pub fn menu_mode_condition(
    e: &mut Engine,
    _reference: u32,
    menu: u32,
    _unused: u32,
    result: u32,
) -> bool {
    e.mem.set_f64(result, 0.0);
    if menu == 0 {
        let in_menu = typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        );
        e.mem.set_f64(result, f64::from(u8::from(in_menu)));
    } else if e.mem.u8(MENU_TOP_ONLY) != 0 {
        let top = typed_call!(
            interface::FAMILY,
            0x0070_2450,
            interface::interface_cpp::interface_is_top_menu_id(e, menu as i32)
        );
        if top != 0 {
            e.mem.set_f64(result, 1.0);
        }
    } else {
        let visible = typed_call!(
            interface::FAMILY,
            0x0070_2680,
            interface::interface_cpp::interface_is_menu_id_visible(e, menu as i32, 0)
        );
        if visible != 0 {
            e.mem.set_f64(result, 1.0);
        }
    }
    let tls = e.tls();
    if e.mem.u8(tls.wrapping_add(TLS_TRACE)) != 0 {
        let value = e.mem.f64(result);
        e.call(CONSOLE_PRINT, &args![MENU_MODE_TRACE, menu, value]);
    }
    true
}

// Typed from 005b1120
/// `ScriptCompiler::GetFunctionDef`: the record of a command opcode in the console table
/// (0x100 to 0x1cc) or the script table (0x1000 up to its end; signed comparisons), else 0. The
/// script table's start and end are [`Engine::script_tables`]'s (xNVSE moves them).
pub fn function_definition(e: &mut Engine, opcode: i32) -> u32 {
    if (0x100..0x1cd).contains(&opcode) {
        return CONSOLE_COMMANDS + (opcode - 0x100) as u32 * RECORD_SIZE;
    }
    let tables = e.script_tables();
    if (0x1000..tables.max_opcode as i32).contains(&opcode) {
        tables.record(opcode as u32)
    } else {
        0
    }
}

/// The block type's handler `handler` run with the `Begin` line's eight words: the typed body as a
/// typed call when the table holds one of the exe's handlers, any other word (an extender's
/// routine) through its address.
pub fn block_test(e: &mut Engine, handler: u32, a: Command) -> bool {
    match handler {
        0x005c_42a0 => typed_call!(FAMILY, 0x005c_42a0, game_mode(e, a)),
        0x005c_4240 => typed_call!(FAMILY, 0x005c_4240, menu_mode(e, a)),
        0x005c_a3f0 => typed_call!(FAMILY, 0x005c_a3f0, on_activate(e, a)),
        0x005c_a200 => typed_call!(FAMILY, 0x005c_a200, on_add(e, a)),
        0x005c_a2d0 => typed_call!(FAMILY, 0x005c_a2d0, on_equip(e, a)),
        0x005c_a330 => typed_call!(FAMILY, 0x005c_a330, on_unequip(e, a)),
        0x005c_a390 => typed_call!(FAMILY, 0x005c_a390, on_drop(e, a)),
        0x005c_a950 => typed_call!(FAMILY, 0x005c_a950, say_to_done(e, a)),
        0x005c_a670 => typed_call!(FAMILY, 0x005c_a670, on_hit(e, a)),
        0x005c_a6e0 => typed_call!(FAMILY, 0x005c_a6e0, on_hit_with(e, a)),
        0x005c_a800 => typed_call!(FAMILY, 0x005c_a800, on_death(e, a)),
        0x005c_a8d0 => typed_call!(FAMILY, 0x005c_a8d0, on_murder(e, a)),
        0x005c_a930 => typed_call!(FAMILY, 0x005c_a930, on_combat_end(e, a)),
        0x005c_a9b0 => typed_call!(FAMILY, 0x005c_a9b0, on_package_start(e, a)),
        0x005c_aa20 => typed_call!(FAMILY, 0x005c_aa20, on_package_done(e, a)),
        0x005c_42e0 => typed_call!(FAMILY, 0x005c_42e0, script_effect_start(e, a)),
        0x005c_4320 => typed_call!(FAMILY, 0x005c_4320, script_effect_finish(e, a)),
        0x005c_4360 => typed_call!(FAMILY, 0x005c_4360, script_effect_update(e, a)),
        0x005c_aa90 => typed_call!(FAMILY, 0x005c_aa90, on_package_change(e, a)),
        0x005c_ab00 => typed_call!(FAMILY, 0x005c_ab00, on_load(e, a)),
        0x005c_ab60 => typed_call!(FAMILY, 0x005c_ab60, on_magic_effect_hit(e, a)),
        0x005c_a260 => typed_call!(FAMILY, 0x005c_a260, on_sell(e, a)),
        0x005c_abd0 => typed_call!(FAMILY, 0x005c_abd0, on_trigger(e, a)),
        0x005c_a860 => typed_call!(FAMILY, 0x005c_a860, on_start_combat(e, a)),
        0x005c_ac40 => typed_call!(FAMILY, 0x005c_ac40, on_trigger_enter(e, a)),
        0x005c_acb0 => typed_call!(FAMILY, 0x005c_acb0, on_trigger_leave(e, a)),
        0x005c_ab30 => typed_call!(FAMILY, 0x005c_ab30, on_reset(e, a)),
        0x005c_a540 => typed_call!(FAMILY, 0x005c_a540, on_open(e, a)),
        0x005c_a570 => typed_call!(FAMILY, 0x005c_a570, on_close(e, a)),
        0x005c_a5a0 => typed_call!(FAMILY, 0x005c_a5a0, on_grab(e, a)),
        0x005c_a5d0 => typed_call!(FAMILY, 0x005c_a5d0, on_release(e, a)),
        0x005c_a600 => typed_call!(FAMILY, 0x005c_a600, on_destruction_stage_change(e, a)),
        0x005c_a510 => typed_call!(FAMILY, 0x005c_a510, on_fire(e, a)),
        0x005c_a470 => typed_call!(FAMILY, 0x005c_a470, on_npc_activate(e, a)),
        _ => e.call(handler, &args![a]).bool(),
    }
}
