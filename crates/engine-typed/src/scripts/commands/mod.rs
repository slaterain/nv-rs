//! The script command bodies of `tesscriptfunctions_p4` (`005c8450` to `005cd910`), typed:
//! everything from the condition-function twins and the HDR commands to the quest log, lock,
//! package, flames and `MoveTo` commands. The translations are in engine-fallout-script's
//! `units/fallout_shared/tesscriptfunctions_p4.rs`; each typed function names its exe address.
//!
//! **Threads and floats.** Scripts run on the main thread and on the AI threads, so the family is
//! [`Threads::Both`](engine_core::typed::Threads::Both): a float keeps the exact bit pattern it has
//! in memory (a `float` read, widened exactly, or rounded to 24 bits where the x87 works on the
//! main thread's word), and every comparison is the exe's.
//!
//! **Calls.** Every callee is reached through its address (`e.call`), as the translations do;
//! callees that are already native go through `typed_call!` with their family. The extenders'
//! seams of this range: JIP LN NVSE's LockEquipment at `005cd736` (kept with `e.site` and the
//! caller mark, `c::fn_005cd650`); no other `e.site`, `jip_patches` or `hook_users` check is
//! dropped.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

pub mod a;
pub mod b;
pub mod c;

/// `Script::ParseParameters` (Xbox PDB), `cdecl`, varargs.
pub(crate) const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
/// The console print: format address first, then the arguments (`cdecl`); a `double` argument
/// takes two words.
pub(crate) const CONSOLE_PRINT: u32 = 0x0070_3c00;
/// `__RTDynamicCast` (`object, 0, source type, target type, 0`).
pub(crate) const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor of `TESObjectREFR` (`.?AVTESObjectREFR@@`).
pub(crate) const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor` (`.?AVActor@@`).
pub(crate) const RTTI_ACTOR: u32 = 0x0118_46d4;
/// Byte at `+0x268` of the TLS block: commands echo to the console when set.
pub(crate) const TLS_ECHO: u32 = 0x268;

/// The eight stack words of a script command body (`cdecl`, in the order the caller pushes them:
/// the first is the one at `[ebp+8]`). `this_obj` is the reference the command runs on,
/// `script_obj` the running script, `result` the `double` a function-style command writes to;
/// the rest are passed on to `Script::ParseParameters`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptArgs {
    pub param_info: u32,
    pub script_data: u32,
    pub this_obj: Ptr,
    pub containing_obj: Ptr,
    pub script_obj: Ptr,
    pub event_list: u32,
    pub result: Ptr,
    pub opcode_offset: u32,
}

impl engine_core::abi::Arg for ScriptArgs {
    const WORDS: usize = 8;
    fn take(words: &[u32], i: &mut usize) -> Self {
        ScriptArgs {
            param_info: u32::take(words, i),
            script_data: u32::take(words, i),
            this_obj: Ptr::take(words, i),
            containing_obj: Ptr::take(words, i),
            script_obj: Ptr::take(words, i),
            event_list: u32::take(words, i),
            result: Ptr::take(words, i),
            opcode_offset: u32::take(words, i),
        }
    }
    fn put(self, out: &mut Vec<u32>) {
        self.param_info.put(out);
        self.script_data.put(out);
        self.this_obj.put(out);
        self.containing_obj.put(out);
        self.script_obj.put(out);
        self.event_list.put(out);
        self.result.put(out);
        self.opcode_offset.put(out);
    }
}

/// A small count (a loop step, a parameter number) as the word the exe's index arithmetic uses.
#[allow(clippy::cast_possible_truncation)] // Counts far below 2^32.
#[inline]
pub(crate) fn index(i: usize) -> u32 {
    i as u32
}

/// The low byte of a word, as the exe's byte store keeps it.
#[allow(clippy::cast_possible_truncation)] // A byte store keeps the low byte.
#[inline]
pub(crate) fn low_byte(word: u32) -> u8 {
    word as u8
}

/// `Script::ParseParameters` with `N` word-sized locals (the stack slots the game passes by
/// address) initialised to `init`: `None` when the parameters do not parse, otherwise the values
/// left in the locals.
pub(crate) fn parse_into<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> Option<[u32; N]> {
    let (ok, values) = parse_into_unchecked(e, a, init);
    ok.then_some(values)
}

/// [`parse_into`] for the commands that ignore the parser's answer: whether it parsed, and the
/// values left in the locals either way.
pub(crate) fn parse_into_unchecked<const N: usize>(
    e: &mut Engine,
    a: ScriptArgs,
    init: [u32; N],
) -> (bool, [u32; N]) {
    // The locals are on the stack, as the game's are.
    e.with_stack(4 * index(N), |e, block| {
        let block = block.addr();
        let mut outs = [0u32; N];
        for (i, value) in init.iter().enumerate() {
            outs[i] = block + 4 * index(i);
            e.mem.set_u32(outs[i], *value);
        }
        let mut words = args![
            a.param_info,
            a.script_data,
            a.opcode_offset,
            a.this_obj,
            a.containing_obj,
            a.script_obj,
            a.event_list
        ];
        words.extend_from_slice(&outs);
        let ok = e.call(PARSE_PARAMETERS, &words).bool();
        let mut values = init;
        for (i, value) in values.iter_mut().enumerate() {
            *value = e.mem.u32(outs[i]);
        }
        (ok, values)
    })
}

/// `__RTDynamicCast(object, TESObjectREFR -> Actor)`: the actor, or 0.
pub(crate) fn cast_to_actor(e: &mut Engine, object: Ptr) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![object, 0u32, RTTI_TES_OBJECT_REFR, RTTI_ACTOR, 0u32],
    )
    .u32()
}

pub(crate) fn console_print(e: &mut Engine, words: &[u32]) {
    e.call(CONSOLE_PRINT, words);
}

/// The actor's process (`MiddleHighProcess::GetSavedAcquireObject`).
pub(crate) fn saved_acquire_object(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// The twin of a condition function without arguments: calls
/// `callee(thisObj, 0, 0, result)` and returns its `AL`.
pub(crate) fn plain_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    e.call(callee, &args![a.this_obj, 0u32, 0u32, a.result])
        .bool()
}

/// Parses one argument and returns `callee(thisObj, argument, 0, result)`.
pub(crate) fn one_argument_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    let Some([argument]) = parse_into(e, a, [0]) else {
        return false;
    };
    e.call(callee, &args![a.this_obj, argument, 0u32, a.result])
        .bool()
}

/// The command is the null check of `thisObj` followed by
/// `callee(thisObj, 0, 0, result)`: true without a call when there is no
/// `thisObj`.
pub(crate) fn this_condition(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    plain_condition(e, a, callee)
}

/// Like [`this_condition`], but false (instead of true) when there is no
/// `thisObj`.
pub(crate) fn this_condition_or_false(e: &mut Engine, a: ScriptArgs, callee: u32) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    plain_condition(e, a, callee)
}

/// Whether the commands echo their result to the console: the byte at
/// `+0x268` of the TLS block.
pub(crate) fn echo_enabled(e: &mut Engine) -> bool {
    let tls = e.tls();
    e.mem.u8(tls + TLS_ECHO) != 0
}

/// `__RTDynamicCast(object, 0, source, target, 0)`: the cast object, or 0.
pub(crate) fn cast_form(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, 0u32, source, target, 0u32])
        .u32()
}

/// `Script::ParseParameters` with one text parameter written into `buffer`
/// (the game's stack buffer): whether it parsed.
pub(crate) fn parse_text(e: &mut Engine, a: ScriptArgs, buffer: Ptr) -> bool {
    e.call(
        PARSE_PARAMETERS,
        &args![
            a.param_info,
            a.script_data,
            a.opcode_offset,
            a.this_obj,
            a.containing_obj,
            a.script_obj,
            a.event_list,
            buffer
        ],
    )
    .bool()
}
