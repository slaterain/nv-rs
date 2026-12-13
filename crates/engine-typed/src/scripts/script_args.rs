//! The eight-word argument block of a script command body (the exe's `cdecl` frame words) and
//! the parameter parse the command bodies make.

use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `Script::ParseParameters` (`005accb0`): a built-in extender wraps it.
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;

/// The eight words a script command body gets.
#[derive(Clone, Copy)]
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

impl Arg for ScriptArgs {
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

impl ScriptArgs {
    /// `Script::ParseParameters` with the given output addresses after the seven fixed words:
    /// its `AL`.
    pub fn parse(self, e: &mut Engine, outs: &[u32]) -> bool {
        let mut words = args![
            self.param_info,
            self.script_data,
            self.opcode_offset,
            self.this_obj,
            self.containing_obj,
            self.script_obj,
            self.event_list
        ];
        words.extend_from_slice(outs);
        e.call(PARSE_PARAMETERS, &words).bool()
    }

    /// [`ScriptArgs::parse`] with `N` word-sized locals (the stack slots the game passes by
    /// address) initialised to `init`. `None` when the parameters do not parse, otherwise the
    /// values left in the locals.
    #[allow(clippy::cast_possible_truncation)] // A command has a handful of words, 32-bit addressed.
    pub fn parse_into<const N: usize>(self, e: &mut Engine, init: [u32; N]) -> Option<[u32; N]> {
        let block = e.mem.alloc(4 * N as u32);
        let mut outs = [0u32; N];
        for (i, value) in init.iter().enumerate() {
            outs[i] = block + 4 * i as u32;
            e.mem.set_u32(outs[i], *value);
        }
        let ok = self.parse(e, &outs);
        let mut values = init;
        for (i, value) in values.iter_mut().enumerate() {
            *value = e.mem.u32(outs[i]);
        }
        e.mem.free(block);
        ok.then_some(values)
    }
}
