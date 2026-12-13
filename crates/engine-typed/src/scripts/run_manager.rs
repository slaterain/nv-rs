//! The script run manager's small members: the profiler timer's add, the thread's console-echo
//! byte, the runner's error report and its error code, the manager's clear, and a script
//! variable's byte swap and load. `ScriptRunManager::Run` itself is in [`super::run`].

use super::run::plus_18;
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `SLSD` chunk tag, as the little-endian word the file reader returns.
const CHUNK_SLSD: u32 = 0x4453_4c53;
/// `sizeof(SCRIPT_LOCAL)` (Xbox PDB), the bytes `Load` reads.
const SCRIPT_LOCAL_SIZE: u32 = 0x18;
/// The file reader: chunk type (`004726b0`), chunk data (`00472890`: buffer, size) and its
/// byte-swap flag (`00401680`).
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_SWAP_FLAG: u32 = 0x0040_1680;
/// In-place byte swaps, cdecl with an address and a flag byte: four bytes (`00401080`) and
/// eight bytes (`004717f0`).
const SWAP_4_BYTES: u32 = 0x0040_1080;
const SWAP_8_BYTES: u32 = 0x0047_17f0;
/// The thread's console-echo byte.
const TLS_CONSOLE_ECHO: u32 = 0x268;
/// The error report: `vsprintf` (`00407000`), the runner's message text (`00464f30`), the
/// console print (`00703c00`) and the script log (`005b5e40`).
const VSPRINTF: u32 = 0x0040_7000;
const IDENTITY: u32 = 0x0046_4f30;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SCRIPT_LOG: u32 = 0x005b_5e40;
/// The runner's error byte and the size word of a script header.
const RUNNER_ERROR_BYTE: u32 = 0xa0;
const HEADER_DATA_SIZE: u32 = 8;
/// `operator delete` (`00401030`, cdecl).
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// Every word after the declared arguments (a `cdecl` function's variable arguments): the entry
/// reads them all, as the translation's uniform form does.
pub struct VarArgs(pub Vec<u32>);

impl Arg for VarArgs {
    const WORDS: usize = 0;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let rest = words[*i..].to_vec();
        *i = words.len();
        VarArgs(rest)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

// Typed from 005e1140
/// `Script::fProfilerTimer` (+0x34) plus `seconds`, one x87 step (`FLD dword`, `FADD`, `FSTP
/// dword`) at the running thread's precision.
pub fn profiler_add_seconds(e: &mut Engine, this: Ptr, seconds: f32) {
    fn at<R: Real>(timer: u32, seconds: u32) -> u32 {
        (R::load(timer) + R::load(seconds)).store()
    }
    let timer = e.mem.u32(this.addr() + 0x34);
    let sum = if float_precision() {
        at::<f32>(timer, seconds.to_bits())
    } else {
        at::<f64>(timer, seconds.to_bits())
    };
    e.mem.set_u32(this.addr() + 0x34, sum);
}

// Typed from 005e23f0
/// The thread's console-echo byte (TLS +0x268): set while a console command runs.
pub fn console_echo(e: &mut Engine) -> u8 {
    let tls = e.tls();
    e.mem.u8(tls + TLS_CONSOLE_ECHO)
}

// Typed from 005e2410
/// The runner's error report (`cdecl`, variable arguments after the format): formats into a
/// 0x108-byte buffer (`vsprintf`), prints it on the console while a console command runs
/// ([`console_echo`]) or logs it otherwise, clears the script's data size and sets the runner's
/// error byte.
#[allow(clippy::cast_possible_truncation)] // The exe's varargs list is 32-bit addressed.
pub fn report_error(e: &mut Engine, this: Ptr, script: Ptr, format: u32, rest: VarArgs) {
    let list = e.mem.alloc(4 * rest.0.len().max(1) as u32);
    for (i, word) in rest.0.iter().enumerate() {
        e.mem.set_u32(list + 4 * i as u32, *word);
    }
    e.with_stack(0x108, |e, buffer| {
        e.call(VSPRINTF, &args![buffer, format, list]);
        if console_echo(e) != 0 {
            let text = e.call(IDENTITY, &args![buffer, 0u32]).u32();
            e.call(CONSOLE_PRINT, &args![text]);
        } else {
            let text = e.call(IDENTITY, &args![buffer, 0u32]).u32();
            e.call(SCRIPT_LOG, &args![text]);
        }
    });
    e.mem.free(list);
    let header = typed_call!(FAMILY, 0x0050_0940, plus_18(e, script));
    e.mem.set_u32(header + HEADER_DATA_SIZE, 0);
    e.mem.set_u8(this.addr() + RUNNER_ERROR_BYTE, 1);
}

// Typed from 005e24b0
/// Stores an error code in the runner (+0x18); the second word (the script the caller passes) is
/// not read.
pub fn set_error_code(e: &mut Engine, this: Ptr, _unused_script: u32, code: u32) {
    e.mem.set_u32(this.addr() + 0x18, code);
}

// Typed from 005e2550
/// Frees the manager's cached runner (plain free: no destructor runs) and clears both runner
/// pointers.
pub fn manager_clear(e: &mut Engine, this: Ptr) {
    let runner = e.mem.u32(this.addr());
    if runner != 0 {
        e.call(OPERATOR_DELETE, &args![runner]);
        e.mem.set_u32(this.addr(), 0);
    }
    e.mem.set_u32(this.addr() + 4, 0);
}

// Typed from 005e2870
/// Byte-swaps a script variable's data in place: `uiID` (+0, four bytes) and `fValue` (+8, eight
/// bytes) of `SCRIPT_LOCAL` (Xbox PDB), each with a zero flag byte.
pub fn swap_script_variable(e: &mut Engine, this: Ptr) {
    e.call(SWAP_4_BYTES, &args![this, 0u32]);
    e.call(SWAP_8_BYTES, &args![this.addr() + 8, 0u32]);
}

// Typed from 005e2a20
/// `ScriptVariable::Load` (Xbox PDB): with a file whose current chunk is `SLSD`, reads the
/// chunk's 0x18 bytes into the variable's data (`this`) and byte-swaps them
/// ([`swap_script_variable`]) when the reader swaps. Nothing without a file or for another
/// chunk.
pub fn script_variable_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() {
        return;
    }
    if e.call(FILE_CHUNK_TYPE, &args![file]).u32() != CHUNK_SLSD {
        return;
    }
    e.call(FILE_GET_CHUNK_DATA, &args![file, this, SCRIPT_LOCAL_SIZE]);
    if e.call(FILE_SWAP_FLAG, &args![file]).bool() {
        typed_call!(FAMILY, 0x005e_2870, swap_script_variable(e, this));
    }
}
