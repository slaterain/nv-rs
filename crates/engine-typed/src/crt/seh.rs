//! The structured-exception (SEH) machinery of the translation's `units/crt/seh.rs` (batch
//! core-011): the frame helpers `__SEH_prolog4`, `__SEH_epilog4`, `__EH_prolog3`,
//! `__EH_prolog3_catch` and `__EH_epilog3`, the 8-byte aligned `alloca` probe, the non-local-goto
//! hooks and `_CallSettingFrame@12`, `__except_handler4` with its `_EH4_*` helpers and
//! `__local_unwind4`, `__except_handler3` with `__global_unwind2`, `__local_unwind2`,
//! `__ValidateEH3RN` and `_ValidateScopeTableHandlers`, the two unwind handlers and `longjmp`
//! unwinds, and the `__except` blocks of the runtime functions around them (LIBCMT of MSVC 2008).
//!
//! The model is the translation's (its module docs): the engine has no machine stack, segment
//! registers or thread environment block, and dispatches no exceptions.
//!
//! - The frame helpers work on [`Regs`], the eight integer registers and the head of the thread's
//!   exception chain (`FS:[0]`), with the stack they push to and pop from in game memory at `ESP`.
//!   Their registered form takes the nine words of [`Regs::words`] and answers `EAX` and `EDX`.
//! - A funclet (a filter, a `__finally` or `__except` block, a catch block) is called with the frame
//!   it is entered on (`EBP`) as its one word.
//! - The registration nodes the unwinds and `__ValidateEH3RN` link at `FS:[0]` for their own
//!   duration are not built: they only matter to an exception raised inside.
//! - The `__except` blocks take back the stack their frame kept (`[EBP-0x18]`) and leave through
//!   `__SEH_epilog4`, whose `CALL` is done in place on the block's own registers, as the
//!   translation does it: its registered form answers only `EAX` and `EDX`, and the block needs the
//!   stack it leaves.
//!
//! Calls within this file, to `_ValidateImageBase`, `_FindPESection`,
//! `_IsNonwritableInCurrentImage` (`glue.rs`), `__alloca_probe` and `__exit` (`runtime.rs`) and
//! `_CallDestructExceptionObject` (`cxxframe.rs`) are `typed_call!`s; every other call is made by
//! address, as the exe makes it. Where the exe never comes back (a jump into an `__except` block,
//! `terminate`, `_CxxThrowException`), the run stops with the translation's message if the callee
//! returns.
//!
//! **Floats.** None: `___set_fpsr_sse2`'s block loads `MXCSR`, and only the one value the engine
//! models (`crt.rs`) passes.

use super::{glue, runtime, signed, unsigned, FAMILY};
use engine_core::units::crt::seh::Regs;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

/// The security cookie (`011c16bc`).
const SECURITY_COOKIE: u32 = 0x011c_16bc;
/// `__security_check_cookie` (`00ec408c`, fastcall: the value in `ECX`, one word here).
const SECURITY_CHECK_COOKIE: u32 = 0x00ec_408c;
/// `__except_handler4` (`00ecc8e0`), the handler `__SEH_prolog4` registers.
const EXCEPT_HANDLER4: u32 = 0x00ec_c8e0;
/// The `RtlUnwind` thunk (`00ee8210`, stdcall: frame, target address, record, value).
const RTL_UNWIND: u32 = 0x00ee_8210;
/// The addresses `__global_unwind2` (`00edf4f0`) and `_EH4_GlobalUnwind` (`00ed8773`) give
/// `RtlUnwind` to come back to (the instruction after each call).
const GLOBAL_UNWIND2_TARGET: u32 = 0x00ed_f4f0;
const EH4_GLOBAL_UNWIND_TARGET: u32 = 0x00ed_8773;
/// The non-local-goto block (`011c2a88`: `+4` the address, `+8` the code, `+0xc` the frame).
const NLG_DATA: u32 = 0x011c_2a88;
/// The pointer to `__DestructExceptionObject` `__except_handler4` calls through (`010f20a0`).
const DESTRUCT_POINTER: u32 = 0x010f_20a0;
/// The import slots of `VirtualQuery` (`00fdf260`, stdcall: address, buffer, size) and
/// `SetLastError` (`00fdf1dc`, stdcall, one word).
const IMPORT_VIRTUAL_QUERY: u32 = 0x00fd_f260;
const IMPORT_SET_LAST_ERROR: u32 = 0x00fd_f1dc;
/// `__ValidateEH3RN`'s cache of checked scope-table pages: the count (`01270738`, at most 16),
/// the lock word (`0127073c`) and the entries (`01270740`: page, image base).
const EH3_CACHE_COUNT: u32 = 0x0127_0738;
const EH3_CACHE_LOCK: u32 = 0x0127_073c;
const EH3_CACHE: u32 = 0x0127_0740;
/// `terminate` (`00ed14b4`) and `_c_exit` (`00eccf00`), no arguments.
const TERMINATE: u32 = 0x00ed_14b4;
const C_EXIT: u32 = 0x00ec_cf00;
/// `__non_rtti_object::__non_rtti_object(const char *)` (`00ec7a45`, thiscall, one word; `RET
/// 4`), the text `__RTDynamicCast`'s block gives it (`010f1ee4`), `_CxxThrowException`
/// (`00ec7894`, stdcall: object, throw information) and `__non_rtti_object`'s throw information
/// (`0117fc10`).
const NON_RTTI_OBJECT: u32 = 0x00ec_7a45;
const NON_RTTI_TEXT: u32 = 0x010f_1ee4;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const NON_RTTI_THROW_INFO: u32 = 0x0117_fc10;
/// Whether the processor takes `MXCSR`'s denormals-are-zero bit (`011c2538`) and the one
/// `MXCSR` value the engine models.
const DAZ_SUPPORTED: u32 = 0x011c_2538;
const MXCSR: u32 = 0x1f80;
/// `STATUS_ACCESS_VIOLATION`, `STATUS_NO_MEMORY` and `ERROR_NOT_ENOUGH_MEMORY`.
const ACCESS_VIOLATION: u32 = 0xc000_0005;
const NO_MEMORY: u32 = 0xc000_0017;
const NOT_ENOUGH_MEMORY: u32 = 8;
/// The MSVC C++ exception code.
const CXX_EXCEPTION: u32 = 0xe06d_7363;
/// `MEM_IMAGE`, a `VirtualQuery` region's type for a mapped image.
const MEM_IMAGE: u32 = 0x0100_0000;
/// The try levels that end a scope table's chain: -2 for the `/GS` tables of
/// `__except_handler4`, -1 for `__except_handler3`'s.
const TOP_LEVEL4: u32 = 0xffff_fffe;
const TOP_LEVEL3: u32 = 0xffff_ffff;

/// `PUSH value`.
fn push(e: &mut Engine, r: &mut Regs, value: u32) {
    r.esp = r.esp.wrapping_sub(4);
    e.mem.set_u32(r.esp, value);
}

/// `POP`: the word at `ESP`.
fn pop(e: &mut Engine, r: &mut Regs) -> u32 {
    let value = e.mem.u32(r.esp);
    r.esp = r.esp.wrapping_add(4);
    value
}

/// `EAX` and `EDX`: what the frame helpers answer.
fn answer(r: &Regs) -> Ret {
    Ret {
        eax: r.eax,
        edx: r.edx,
        st0: 0.0,
    }
}

// ---- The frame helpers ------------------------------------------------------------------------

// Typed from 00ed1714
/// `__SEH_prolog4` (LIBCMT/sehprolg4.asm; the nine words of [`Regs`], answering `EAX` and `EDX`),
/// called with the scope table and the size of the locals pushed (`[ESP+4]`, `[ESP+8]`). Pushes
/// `__except_handler4` and the chain head; the size's slot takes the caller's `EBP` and becomes
/// the new `EBP`; the locals are made (`ESP -= size`) and `EBX`, `ESI`, `EDI` pushed; the scope
/// table's slot is XORed with the cookie, the cookie XOR `EBP` pushed (the `/GS` word),
/// `[EBP-0x18]` = `ESP`; the return address is pushed again, its old slot (`EBP-8`) takes the
/// encoded scope table and `EBP-4` the try level -2; `FS:[0]` = `EBP-0x10` (also left in `EAX`);
/// `RET` pops the return address.
pub fn seh_prolog4(e: &mut Engine, words: &[u32]) -> Ret {
    let mut r = Regs::from_words(words);
    push(e, &mut r, EXCEPT_HANDLER4);
    let head = r.fs0;
    push(e, &mut r, head);
    let size = e.mem.u32(r.esp.wrapping_add(0x10));
    e.mem.set_u32(r.esp.wrapping_add(0x10), r.ebp);
    r.ebp = r.esp.wrapping_add(0x10);
    r.esp = r.esp.wrapping_sub(size);
    let (ebx, esi, edi) = (r.ebx, r.esi, r.edi);
    push(e, &mut r, ebx);
    push(e, &mut r, esi);
    push(e, &mut r, edi);
    let cookie = e.mem.u32(SECURITY_COOKIE);
    let slot = r.ebp.wrapping_sub(4);
    let encoded = e.mem.u32(slot) ^ cookie;
    e.mem.set_u32(slot, encoded);
    let gs = cookie ^ r.ebp;
    push(e, &mut r, gs);
    e.mem.set_u32(r.ebp.wrapping_sub(0x18), r.esp);
    let return_address = e.mem.u32(r.ebp.wrapping_sub(8));
    push(e, &mut r, return_address);
    let encoded = e.mem.u32(slot);
    e.mem.set_u32(slot, TOP_LEVEL4);
    e.mem.set_u32(r.ebp.wrapping_sub(8), encoded);
    r.eax = r.ebp.wrapping_sub(0x10);
    r.fs0 = r.eax;
    pop(e, &mut r);
    answer(&r)
}

/// The pops `__SEH_epilog4` and `__EH_epilog3` share once `FS:[0]` is back (`POP ECX; POP EDI;
/// POP EDI; POP ESI; POP EBX; MOV ESP, EBP; POP EBP; PUSH ECX; RET`).
fn epilog_pops(e: &mut Engine, r: &mut Regs) {
    r.ecx = pop(e, r);
    pop(e, r);
    r.edi = pop(e, r);
    r.esi = pop(e, r);
    r.ebx = pop(e, r);
    r.esp = r.ebp;
    r.ebp = pop(e, r);
    let return_address = r.ecx;
    push(e, r, return_address);
    pop(e, r);
}

/// `__SEH_epilog4` on `r`: `FS:[0]` = `[EBP-0x10]`, then [`epilog_pops`].
fn epilog4(e: &mut Engine, r: &mut Regs) {
    r.ecx = e.mem.u32(r.ebp.wrapping_sub(0x10));
    r.fs0 = r.ecx;
    epilog_pops(e, r);
}

// Typed from 00ed1759
/// `__SEH_epilog4` (LIBCMT/sehprolg4.asm; the nine words of [`Regs`], answering `EAX` and `EDX`):
/// `FS:[0]` = `[EBP-0x10]`; pops the return address into `ECX`, the `/GS` word and `EDI`, `ESI`,
/// `EBX`; `ESP` = `EBP`, `EBP` popped; the return address pushed and `RET` to it. `EAX` is left as
/// it is: the guarded function's answer.
pub fn seh_epilog4(e: &mut Engine, words: &[u32]) -> Ret {
    let mut r = Regs::from_words(words);
    epilog4(e, &mut r);
    answer(&r)
}

/// The body of `__EH_prolog3` (`00ece255`) and `__EH_prolog3_catch` (`00ece288`, `catch`): `EAX`
/// the C++ unwind handler, the size of the locals pushed (`[ESP+4]`).
fn eh_prolog3_body(e: &mut Engine, words: &[u32], catch: bool) -> Ret {
    let mut r = Regs::from_words(words);
    let (handler, head) = (r.eax, r.fs0);
    push(e, &mut r, handler);
    push(e, &mut r, head);
    let slot = r.esp.wrapping_add(0xc);
    let size = e.mem.u32(slot);
    r.esp = r.esp.wrapping_sub(size);
    let (ebx, esi, edi) = (r.ebx, r.esi, r.edi);
    push(e, &mut r, ebx);
    push(e, &mut r, esi);
    push(e, &mut r, edi);
    e.mem.set_u32(slot, r.ebp);
    r.ebp = slot;
    let gs = e.mem.u32(SECURITY_COOKIE) ^ r.ebp;
    push(e, &mut r, gs);
    if catch {
        e.mem.set_u32(r.ebp.wrapping_sub(0x10), r.esp);
    }
    let return_address = e.mem.u32(r.ebp.wrapping_sub(4));
    push(e, &mut r, return_address);
    e.mem.set_u32(r.ebp.wrapping_sub(4), 0xffff_ffff);
    r.eax = r.ebp.wrapping_sub(0xc);
    r.fs0 = r.eax;
    pop(e, &mut r);
    answer(&r)
}

// Typed from 00ece255
/// `__EH_prolog3` (LIBCMT/ehprolg3.c; the nine words of [`Regs`], answering `EAX` and `EDX`),
/// `EAX` the C++ unwind handler, the size of the locals pushed (`[ESP+4]`). Pushes the handler and
/// the chain head; the size's slot takes the caller's `EBP` and becomes the new `EBP` (the slot is
/// found before the locals are made); the locals are made and `EBX`, `ESI`, `EDI` pushed; the
/// cookie XOR `EBP` pushed; the return address pushed again and its old slot (`EBP-4`) takes the
/// state -1; `FS:[0]` = `EBP-0xc` (also left in `EAX`); `RET`.
pub fn eh_prolog3(e: &mut Engine, words: &[u32]) -> Ret {
    eh_prolog3_body(e, words, false)
}

// Typed from 00ece288
/// `__EH_prolog3_catch` (LIBCMT/ehprolg3.c): [`eh_prolog3`] that also keeps the stack pointer
/// after the `/GS` word in `[EBP-0x10]`, for the catch blocks.
pub fn eh_prolog3_catch(e: &mut Engine, words: &[u32]) -> Ret {
    eh_prolog3_body(e, words, true)
}

// Typed from 00ece2be
/// `__EH_epilog3` (LIBCMT/ehprolg3.c; the nine words of [`Regs`], answering `EAX` and `EDX`):
/// `FS:[0]` = `[EBP-0xc]`, then the pops of `__SEH_epilog4`.
pub fn eh_epilog3(e: &mut Engine, words: &[u32]) -> Ret {
    let mut r = Regs::from_words(words);
    r.ecx = e.mem.u32(r.ebp.wrapping_sub(0xc));
    r.fs0 = r.ecx;
    epilog_pops(e, &mut r);
    answer(&r)
}

// Typed from 00ec5ed6
/// The 8-byte aligned `alloca` probe: `EAX` the size, then `ESP` at entry. The size grows by
/// `(esp + 4 - size) & 7`, all ones when that carries, and goes on to `__alloca_probe` with the
/// same `ESP` (a jump), whose answer (the caller's new `ESP`) it gives.
pub fn alloca_probe_8(e: &mut Engine, size: u32, esp: u32) -> u32 {
    let low = esp.wrapping_add(4).wrapping_sub(size) & 7;
    let size = size.saturating_add(low);
    typed_call!(FAMILY, 0x00ec_8660, runtime::alloca_probe(e, size, esp))
}

// ---- The non-local-goto hooks -----------------------------------------------------------------

/// The block `__NLG_Notify` and `__NLG_Notify1` fill (`011c2a88`): the code, the address, the
/// frame. Answers the address (`EAX` as it came).
fn nlg_fill(e: &mut Engine, eax: u32, code: u32, ebp: u32) -> u32 {
    e.mem.set_u32(NLG_DATA + 8, code);
    e.mem.set_u32(NLG_DATA + 4, eax);
    e.mem.set_u32(NLG_DATA + 0xc, ebp);
    eax
}

// Typed from 00edf5ed
/// `__NLG_Notify` (LIBCMT/nlgsupp.asm; `EAX` the address, `EBP` the frame, then the code; `RET
/// 4`): the debugger's non-local-goto block (`011c2a88`) gets the code (`+8`), the address (`+4`)
/// and the frame (`+0xc`). `EAX` is answered as it came.
pub fn nlg_notify(e: &mut Engine, eax: u32, ebp: u32, code: u32) -> u32 {
    nlg_fill(e, eax, code, ebp)
}

// Typed from 00edf5e4
/// `__NLG_Notify1` (LIBCMT/nlgsupp.asm; `EAX` the address, `ECX` the code, `EBP` the frame, then
/// a word its `RET 4` drops): [`nlg_notify`] with the code from `ECX`.
pub fn nlg_notify1(e: &mut Engine, eax: u32, ecx: u32, ebp: u32, _dropped: u32) -> u32 {
    nlg_fill(e, eax, ecx, ebp)
}

// Typed from 00edf60c
/// `__NLG_Call` (LIBCMT/nlgsupp.asm; `EAX` the funclet, `EBP` the frame): `CALL EAX` on the frame;
/// the funclet's `EAX` is answered.
pub fn nlg_call(e: &mut Engine, funclet: u32, ebp: u32) -> u32 {
    e.call(funclet, &args![ebp]).u32()
}

// Typed from 00ed1550
/// `_CallSettingFrame@12` (LIBCMT/lowhelpr.asm; stdcall: the funclet, the registration node, the
/// non-local-goto code). The funclet's frame is the node + 0xc: `__NLG_Notify1` with the funclet
/// and the code, the funclet called on that frame, `__NLG_Notify1` again with its answer and the
/// code (0x100 becomes 2). Answers the funclet's `EAX` (a catch block's continuation address).
pub fn call_setting_frame(e: &mut Engine, funclet: u32, node: u32, code: u32) -> u32 {
    let frame = node.wrapping_add(0xc);
    typed_call!(
        FAMILY,
        0x00ed_f5e4,
        nlg_notify1(e, funclet, code, frame, code)
    );
    let continuation = e.call(funclet, &args![frame]).u32();
    let code = if code == 0x100 { 2 } else { code };
    typed_call!(
        FAMILY,
        0x00ed_f5e4,
        nlg_notify1(e, continuation, code, frame, code)
    );
    continuation
}

// ---- __except_handler4 ------------------------------------------------------------------------

// Typed from 00ed872e
/// `_EH4_CallFilterFunc` (LIBCMT/exsup4.asm; `ECX` the filter, `EDX` the guarded function's
/// frame): the filter called on the frame; its answer (`EXCEPTION_EXECUTE_HANDLER` 1,
/// `EXCEPTION_CONTINUE_SEARCH` 0, `EXCEPTION_CONTINUE_EXECUTION` -1) given back.
pub fn eh4_call_filter_func(e: &mut Engine, filter: u32, frame: u32) -> u32 {
    e.call(filter, &args![frame]).u32()
}

// Typed from 00ed8745
/// `_EH4_TransferToHandler` (LIBCMT/exsup4.asm; `ECX` the `__except` block, `EDX` the frame):
/// `__NLG_Notify` with the block and code 1, then the jump to the block on the frame (a call
/// here). Answers what the block answers.
pub fn eh4_transfer_to_handler(e: &mut Engine, handler: u32, frame: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_f5ed, nlg_notify(e, handler, frame, 1u32));
    e.call(handler, &args![frame]).u32()
}

// Typed from 00ed875e
/// `_EH4_GlobalUnwind` (LIBCMT/exsup4.asm; `ECX` the registration node): `RtlUnwind(node,
/// 00ed8773, 0, 0)`, the instruction after the call as the target.
pub fn eh4_global_unwind(e: &mut Engine, node: u32) {
    e.call(
        RTL_UNWIND,
        &args![node, EH4_GLOBAL_UNWIND_TARGET, 0u32, 0u32],
    );
}

// Typed from 00ed8778
/// `_EH4_LocalUnwind` (LIBCMT/exsup4.asm; `ECX` the node, `EDX` the stop level, then the guarded
/// function's frame and the cookie's address; `RET 8`): `__local_unwind4` on the frame.
pub fn eh4_local_unwind(e: &mut Engine, node: u32, stop: u32, frame: u32, cookie: u32) {
    typed_call!(
        FAMILY,
        0x00ed_863c,
        local_unwind4(e, frame, cookie, node, stop)
    );
}

// Typed from 00ed863c
/// `__local_unwind4` (LIBCMT/exsup4.asm; `EBP` the guarded function's frame, then the cookie's
/// address, the registration node and the stop level). The scope table is the node's (`+8`) XOR
/// the cookie, read again each round; from the node's try level (`+0xc`) down to the stop level:
/// unless it is -2, or the stop level is not -2 and the level is at or below it (unsigned), the
/// level's entry (`table + 0x10 + level * 12`: enclosing level, filter, handler) gives the node its
/// enclosing level; an entry without a filter is a `__finally` block, run through `__NLG_Notify`
/// (code 0x101) and `__NLG_Call` on the frame.
pub fn local_unwind4(e: &mut Engine, ebp: u32, cookie: u32, node: u32, stop: u32) {
    loop {
        let table = e.mem.u32(node.wrapping_add(8)) ^ e.mem.u32(cookie);
        let level = e.mem.u32(node.wrapping_add(0xc));
        if level == TOP_LEVEL4 || (stop != TOP_LEVEL4 && level <= stop) {
            return;
        }
        let entry = table
            .wrapping_add(level.wrapping_mul(12))
            .wrapping_add(0x10);
        let enclosing = e.mem.u32(entry);
        e.mem.set_u32(node.wrapping_add(0xc), enclosing);
        if e.mem.u32(entry.wrapping_add(4)) == 0 {
            let handler = e.mem.u32(entry.wrapping_add(8));
            typed_call!(FAMILY, 0x00ed_f5ed, nlg_notify(e, handler, ebp, 0x101u32));
            let handler = e.mem.u32(entry.wrapping_add(8));
            typed_call!(FAMILY, 0x00ed_f60c, nlg_call(e, handler, ebp));
        }
    }
}

// Typed from 00ed86cc
/// The handler of `__local_unwind4`'s registration node (cdecl: record, node, context,
/// dispatcher context): outside an unwind (record flags `& 6` clear) 1
/// (`ExceptionContinueSearch`). Otherwise the node's cookie (`+8` XOR the node) is checked, the
/// interrupted unwind goes on (`__local_unwind4` with `EBP` = the node's `+0x18`, its cookie
/// address `+0x14`, node `+0x10` and stop level `+0xc`), the dispatcher context gets the node, and
/// the answer is 3 (`ExceptionCollidedUnwind`).
pub fn local_unwind4_handler(
    e: &mut Engine,
    record: u32,
    node: u32,
    _context: u32,
    dispatcher: u32,
) -> u32 {
    if e.mem.u32(record.wrapping_add(4)) & 6 == 0 {
        return 1;
    }
    let cookie = e.mem.u32(node.wrapping_add(8)) ^ node;
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
    let frame = e.mem.u32(node.wrapping_add(0x18));
    let cookie_at = e.mem.u32(node.wrapping_add(0x14));
    let interrupted = e.mem.u32(node.wrapping_add(0x10));
    let stop = e.mem.u32(node.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00ed_863c,
        local_unwind4(e, frame, cookie_at, interrupted, stop)
    );
    e.mem.set_u32(dispatcher, node);
    3
}

// Typed from 00ed8712
/// The `__local_unwind4` call of `longjmp` (stdcall: the `jmp_buf`): `EBP` = the buffer's `+0`,
/// then the cookie's address `+0x28`, the node `+0x18` and the level `+0x1c`.
pub fn seh_longjmp_unwind4(e: &mut Engine, buffer: u32) {
    let frame = e.mem.u32(buffer);
    let cookie = e.mem.u32(buffer.wrapping_add(0x28));
    let node = e.mem.u32(buffer.wrapping_add(0x18));
    let stop = e.mem.u32(buffer.wrapping_add(0x1c));
    typed_call!(
        FAMILY,
        0x00ed_863c,
        local_unwind4(e, frame, cookie, node, stop)
    );
}

/// The two `/GS` checks `__except_handler4` makes on a scope table (`table`) of the frame
/// `frame`: unless the table's `/GS` cookie offset (`+0`) is -2, `[frame + gs offset]` XOR
/// (`frame` + the `+4` XOR offset); then `[frame + eh offset (+8)]` XOR (`frame` + the `+0xc` XOR
/// offset), each through `__security_check_cookie`.
fn check_scope_cookies(e: &mut Engine, table: u32, frame: u32) {
    let gs = e.mem.u32(table);
    if gs != TOP_LEVEL4 {
        let value = e.mem.u32(table.wrapping_add(4)).wrapping_add(frame)
            ^ e.mem.u32(gs.wrapping_add(frame));
        e.call(SECURITY_CHECK_COOKIE, &args![value]);
    }
    let eh = e.mem.u32(table.wrapping_add(8));
    let value =
        e.mem.u32(table.wrapping_add(0xc)).wrapping_add(frame) ^ e.mem.u32(eh.wrapping_add(frame));
    e.call(SECURITY_CHECK_COOKIE, &args![value]);
}

// Typed from 00ecc8e0
/// `__except_handler4` (LIBCMT/chandler4.c; cdecl: record, registration node, context,
/// dispatcher context). The scope table is the node's `+8` XOR the cookie, the guarded function's
/// frame the node + 0x10; its cookies are checked. During an unwind (record flags `& 0x66`, a
/// byte) the node is unwound to -2 (`_EH4_LocalUnwind`) and the cookies checked again, unless it
/// is there; the answer is 1. Otherwise the node's `-4` gets the address of a local
/// `EXCEPTION_POINTERS` (record, context) and the try levels are walked from the node's (`+0xc`)
/// out through each entry's enclosing level until -2: an entry with a filter runs it
/// (`_EH4_CallFilterFunc`); a negative answer gives 0 (`ExceptionContinueExecution`), a positive
/// one runs the handler ([`run_handler4`]), whose jump never comes back in the exe: if it does,
/// the run stops. When a filter ran, the cookies are checked again on the way out. Answers 1
/// (`ExceptionContinueSearch`) otherwise.
pub fn except_handler4(
    e: &mut Engine,
    record: u32,
    node: u32,
    context: u32,
    _dispatcher: u32,
) -> u32 {
    let table = e.mem.u32(node.wrapping_add(8)) ^ e.mem.u32(SECURITY_COOKIE);
    let frame = node.wrapping_add(0x10);
    check_scope_cookies(e, table, frame);
    if e.mem.u8(record.wrapping_add(4)) & 0x66 != 0 {
        if e.mem.u32(node.wrapping_add(0xc)) != TOP_LEVEL4 {
            typed_call!(
                FAMILY,
                0x00ed_8778,
                eh4_local_unwind(e, node, TOP_LEVEL4, frame, SECURITY_COOKIE)
            );
            check_scope_cookies(e, table, frame);
        }
        return 1;
    }
    e.with_stack(8, |e, pointers| {
        let pointers = pointers.addr();
        e.mem.set_u32(pointers, record);
        e.mem.set_u32(pointers + 4, context);
        e.mem.set_u32(node.wrapping_sub(4), pointers);
        let mut answer = 1u32;
        let mut filtered = false;
        let mut level = e.mem.u32(node.wrapping_add(0xc));
        while level != TOP_LEVEL4 {
            let entry = table
                .wrapping_add(level.wrapping_mul(12))
                .wrapping_add(0x10);
            let filter = e.mem.u32(entry.wrapping_add(4));
            let enclosing = e.mem.u32(entry);
            if filter != 0 {
                let verdict = signed(typed_call!(
                    FAMILY,
                    0x00ed_872e,
                    eh4_call_filter_func(e, filter, frame)
                ));
                filtered = true;
                if verdict < 0 {
                    answer = 0;
                    break;
                }
                if verdict > 0 {
                    run_handler4(e, record, node, table, frame, level, entry, enclosing);
                    panic!("00ecc8e0: _EH4_TransferToHandler returned");
                }
            }
            level = enclosing;
        }
        if filtered {
            check_scope_cookies(e, table, frame);
        }
        answer
    })
}

/// `__except_handler4`'s handler path (`00ecc9bf`): the entry at `level` took the exception. A C++
/// exception first gets `__DestructExceptionObject(record, 1)` when the pointer at `010f20a0` is
/// set and in the image; then `_EH4_GlobalUnwind`, `_EH4_LocalUnwind` to the level unless the node
/// is already at it, the node's level set to the entry's enclosing one, the cookies checked and
/// `_EH4_TransferToHandler` of the entry's handler.
#[allow(clippy::too_many_arguments)]
fn run_handler4(
    e: &mut Engine,
    record: u32,
    node: u32,
    table: u32,
    frame: u32,
    level: u32,
    entry: u32,
    enclosing: u32,
) {
    if e.mem.u32(record) == CXX_EXCEPTION && e.mem.u32(DESTRUCT_POINTER) != 0 {
        let image: u32 = typed_call!(
            FAMILY,
            0x00ed_dcc0,
            glue::is_nonwritable_in_current_image(e, DESTRUCT_POINTER)
        );
        if image != 0 {
            let destruct = e.mem.u32(DESTRUCT_POINTER);
            e.call(destruct, &args![record, 1u32]);
        }
    }
    typed_call!(FAMILY, 0x00ed_875e, eh4_global_unwind(e, node));
    if e.mem.u32(node.wrapping_add(0xc)) != level {
        typed_call!(
            FAMILY,
            0x00ed_8778,
            eh4_local_unwind(e, node, level, frame, SECURITY_COOKIE)
        );
    }
    e.mem.set_u32(node.wrapping_add(0xc), enclosing);
    check_scope_cookies(e, table, frame);
    let handler = e.mem.u32(entry.wrapping_add(8));
    typed_call!(
        FAMILY,
        0x00ed_8745,
        eh4_transfer_to_handler(e, handler, frame)
    );
}

// ---- __except_handler3 ------------------------------------------------------------------------

// Typed from 00edf4d8
/// `__global_unwind2` (LIBCMT/exsup.asm; cdecl: the frame): `RtlUnwind(frame, 00edf4f0, 0, 0)`,
/// the instruction after the call as the target.
pub fn global_unwind2(e: &mut Engine, frame: u32) {
    e.call(RTL_UNWIND, &args![frame, GLOBAL_UNWIND2_TARGET, 0u32, 0u32]);
}

// Typed from 00edf53d
/// `__local_unwind2` (LIBCMT/exsup.asm; `EBP` the guarded function's frame, then the node and the
/// stop level). From the node's try level (`+0xc`) down: unless it is -1, or the stop level is not
/// -1 and the level is at or below it (unsigned), the level's entry in the node's scope table
/// (`+8`, read again each round; 12-byte entries: enclosing level, filter, handler) gives the node
/// its enclosing level; an entry without a filter is a `__finally` block, run through
/// `__NLG_Notify` (code 0x101) and `__NLG_Call` on the frame.
pub fn local_unwind2(e: &mut Engine, ebp: u32, node: u32, stop: u32) {
    loop {
        let table = e.mem.u32(node.wrapping_add(8));
        let level = e.mem.u32(node.wrapping_add(0xc));
        if level == TOP_LEVEL3 || (stop != TOP_LEVEL3 && level <= stop) {
            return;
        }
        let entry = table.wrapping_add(level.wrapping_mul(12));
        let enclosing = e.mem.u32(entry);
        e.mem.set_u32(node.wrapping_add(0xc), enclosing);
        if e.mem.u32(entry.wrapping_add(4)) == 0 {
            let handler = e.mem.u32(entry.wrapping_add(8));
            typed_call!(FAMILY, 0x00ed_f5ed, nlg_notify(e, handler, ebp, 0x101u32));
            let handler = e.mem.u32(entry.wrapping_add(8));
            typed_call!(FAMILY, 0x00ed_f60c, nlg_call(e, handler, ebp));
        }
    }
}

// Typed from 00edf4f8
/// The handler of `__local_unwind2`'s registration node (cdecl: record, node, context, dispatcher
/// context; it also reads the word above them, `[ESP+0x14]`, as the node whose unwind was
/// interrupted). Outside an unwind (record flags `& 6` clear) 1. Otherwise that node's `/GS` word
/// (`-4` XOR the node) is checked, the unwind goes on (`__local_unwind2` with `EBP` = its `+0x10`,
/// node `+0x24` and level `+0x28`), the dispatcher context gets the node argument, and the answer
/// is 3 (`ExceptionCollidedUnwind`).
pub fn local_unwind2_handler(
    e: &mut Engine,
    record: u32,
    node: u32,
    _context: u32,
    dispatcher: u32,
    interrupted: u32,
) -> u32 {
    if e.mem.u32(record.wrapping_add(4)) & 6 == 0 {
        return 1;
    }
    let cookie = e.mem.u32(interrupted.wrapping_sub(4)) ^ interrupted;
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
    let frame = e.mem.u32(interrupted.wrapping_add(0x10));
    let unwound = e.mem.u32(interrupted.wrapping_add(0x24));
    let stop = e.mem.u32(interrupted.wrapping_add(0x28));
    typed_call!(FAMILY, 0x00ed_f53d, local_unwind2(e, frame, unwound, stop));
    e.mem.set_u32(dispatcher, node);
    3
}

// Typed from 00ece202
/// The `__local_unwind2` call of `longjmp` (stdcall: the `jmp_buf`): `EBP` = the buffer's `+0`,
/// then the node `+0x18` and the level `+0x1c`.
pub fn seh_longjmp_unwind(e: &mut Engine, buffer: u32) {
    let frame = e.mem.u32(buffer);
    let node = e.mem.u32(buffer.wrapping_add(0x18));
    let stop = e.mem.u32(buffer.wrapping_add(0x1c));
    typed_call!(FAMILY, 0x00ed_f53d, local_unwind2(e, frame, node, stop));
}

// Typed from 00ece104
/// `__except_handler3` (LIBCMT/exsup3.asm; cdecl: record, registration node, context, dispatcher
/// context). During an unwind (record flags `& 6`) the node is unwound to -1 (`__local_unwind2` on
/// the frame node + 0x10) and the answer is 1. Otherwise the node's `-4` gets the address of a
/// local `EXCEPTION_POINTERS` (record, context), the level (`+0xc`) and table (`+8`) are read and
/// the node is checked (`__ValidateEH3RN`): not valid (0 or less) sets the record's flag 8
/// (`EXCEPTION_STACK_INVALID`) and answers 1. The try levels are walked from there out through
/// each entry's enclosing level (the table read again each round) until -1 (answer 1): a filter
/// (entry `+4`) runs on the frame; 0 goes on, negative answers 0 (`ExceptionContinueExecution`),
/// positive runs `_CallDestructExceptionObject(record, 1)`, `__global_unwind2(node)`,
/// `__local_unwind2` to the level, `__NLG_Notify` (code 1) and the node's level set to the entry's
/// enclosing one, then the entry's handler (`+8`) on the frame, which never comes back in the exe:
/// if it does, the run stops.
pub fn except_handler3(
    e: &mut Engine,
    record: u32,
    node: u32,
    context: u32,
    _dispatcher: u32,
) -> u32 {
    let frame = node.wrapping_add(0x10);
    if e.mem.u32(record.wrapping_add(4)) & 6 != 0 {
        typed_call!(
            FAMILY,
            0x00ed_f53d,
            local_unwind2(e, frame, node, TOP_LEVEL3)
        );
        return 1;
    }
    e.with_stack(8, |e, pointers| {
        let pointers = pointers.addr();
        e.mem.set_u32(pointers, record);
        e.mem.set_u32(pointers + 4, context);
        e.mem.set_u32(node.wrapping_sub(4), pointers);
        let mut level = e.mem.u32(node.wrapping_add(0xc));
        let mut table = e.mem.u32(node.wrapping_add(8));
        let valid: u32 = typed_call!(FAMILY, 0x00ed_f6d0, validate_eh3rn(e, node));
        if signed(valid) <= 0 {
            let flags = e.mem.u32(record.wrapping_add(4));
            e.mem.set_u32(record.wrapping_add(4), flags | 8);
            return 1;
        }
        while level != TOP_LEVEL3 {
            let entry = table.wrapping_add(level.wrapping_mul(12));
            let filter = e.mem.u32(entry.wrapping_add(4));
            if filter != 0 {
                let verdict = signed(e.call(filter, &args![frame]).u32());
                if verdict < 0 {
                    return 0;
                }
                if verdict > 0 {
                    typed_call!(
                        FAMILY,
                        0x00ed_f49f,
                        super::cxxframe::call_destruct_exception_object(e, record, 1u32)
                    );
                    table = e.mem.u32(node.wrapping_add(8));
                    typed_call!(FAMILY, 0x00ed_f4d8, global_unwind2(e, node));
                    typed_call!(FAMILY, 0x00ed_f53d, local_unwind2(e, frame, node, level));
                    let entry = table.wrapping_add(level.wrapping_mul(12));
                    let handler = e.mem.u32(entry.wrapping_add(8));
                    typed_call!(FAMILY, 0x00ed_f5ed, nlg_notify(e, handler, frame, 1u32));
                    let enclosing = e.mem.u32(entry);
                    e.mem.set_u32(node.wrapping_add(0xc), enclosing);
                    let handler = e.mem.u32(entry.wrapping_add(8));
                    e.call(handler, &args![frame]);
                    panic!("00ece104: the __except block returned");
                }
            }
            table = e.mem.u32(node.wrapping_add(8));
            level = e.mem.u32(table.wrapping_add(level.wrapping_mul(12)));
        }
        1
    })
}

// Typed from 00edf6d0
/// `__ValidateEH3RN` (LIBCMT/eh3valid.c; cdecl: the registration node). A scope table (`+8`) not
/// 4-byte aligned answers 0. The rest needs the thread's stack range, which the exe reads from
/// the thread environment block (`FS:[0x18]`, then `+8` the limit and `+4` the base): the engine
/// keeps no such block and its threads no stack in game memory, so the run stops there, as the
/// translation's does; [`validate_eh3rn_with_stack`] takes the range as an input instead.
pub fn validate_eh3rn(e: &mut Engine, node: u32) -> u32 {
    let table = e.mem.u32(node.wrapping_add(8));
    if table & 3 != 0 {
        return 0;
    }
    panic!(
        "00edf6d0: the thread's stack range (the TEB's StackLimit and StackBase, FS:[0x18] +8 \
         and +4) is not modelled"
    );
}

/// [`validate_eh3rn`] with the thread's stack range given (`limit`, `base`: the TEB's
/// `StackLimit` and `StackBase`). Answers 0 for a node that must not be used: a scope table not
/// 4-byte aligned or on the thread's stack, an entry whose enclosing level is not -1 and not below
/// its own index, or (when any entry has a filter) a saved stack pointer (`-8`) outside the stack
/// below the node. A node at level -1 answers 1. A scope table in a page the cache (`01270740`,
/// 16 entries of page and image base, count `01270738`) knows, in a valid image whose handlers lie
/// in executable sections (`_ValidateScopeTableHandlers`) and whose handler (`+4`) is in a
/// section, answers 1 and moves to the front of the cache ([`move_to_front`]); otherwise
/// `VirtualQuery` decides ([`query_region`]).
pub fn validate_eh3rn_with_stack(e: &mut Engine, node: u32, limit: u32, base: u32) -> u32 {
    let table = e.mem.u32(node.wrapping_add(8));
    if table & 3 != 0 || (table >= limit && table < base) {
        return 0;
    }
    let highest = e.mem.u32(node.wrapping_add(0xc));
    if highest == TOP_LEVEL3 {
        return 1;
    }
    let mut any_filter = false;
    let mut index = 0u32;
    let mut entry = table;
    loop {
        let enclosing = e.mem.u32(entry);
        if enclosing != TOP_LEVEL3 && enclosing >= index {
            return 0;
        }
        if e.mem.u32(entry.wrapping_add(4)) != 0 {
            any_filter = true;
        }
        index = index.wrapping_add(1);
        entry = entry.wrapping_add(0xc);
        if index > highest {
            break;
        }
    }
    if any_filter {
        let saved_esp = e.mem.u32(node.wrapping_sub(8));
        if saved_esp < limit || saved_esp >= node {
            return 0;
        }
    }
    let page = table & 0xffff_f000;
    let count = signed(e.mem.u32(EH3_CACHE_COUNT));
    for slot in 0..count.max(0) {
        let at = cache_entry(slot);
        let (cached_page, image) = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
        if cached_page == page {
            if cached_image_is_valid(e, node, table, highest, image) {
                return move_to_front(e, slot, page, image);
            }
            break;
        }
    }
    query_region(e, node, table, highest, page)
}

/// The address of the cache's entry `slot` (`01270740 + slot * 8`).
fn cache_entry(slot: i32) -> u32 {
    EH3_CACHE.wrapping_add(unsigned(slot).wrapping_mul(8))
}

/// `__ValidateEH3RN`'s checks of a cached page (`00edf7b2`..`00edf7f5`, inside its `__try`): the
/// image base is valid, the handlers lie in executable sections, the node's handler is in a
/// section.
fn cached_image_is_valid(e: &mut Engine, node: u32, table: u32, highest: u32, image: u32) -> bool {
    let valid: u32 = typed_call!(FAMILY, 0x00ed_dc30, glue::validate_image_base(e, image));
    if valid == 0 {
        return false;
    }
    let handlers: u32 = typed_call!(
        FAMILY,
        0x00ed_f610,
        validate_scope_table_handlers(e, highest, image, table)
    );
    if handlers == 0 {
        return false;
    }
    let handler = e.mem.u32(node.wrapping_add(4));
    let section: u32 = typed_call!(
        FAMILY,
        0x00ed_dc70,
        glue::find_pe_section(e, image, handler.wrapping_sub(image))
    );
    section != 0
}

/// `XCHG [0127073c], value`: the lock word's old value, swapped atomically as the exe's `XCHG`
/// with memory is.
fn swap_lock(e: &mut Engine, value: u32) -> u32 {
    match e.mem.atomic_u32(EH3_CACHE_LOCK) {
        Some(word) => word.swap(value, std::sync::atomic::Ordering::SeqCst),
        None => {
            let old = e.mem.u32(EH3_CACHE_LOCK);
            e.mem.set_u32(EH3_CACHE_LOCK, value);
            old
        }
    }
}

/// `__ValidateEH3RN` for a page found in the cache at `slot` with its image base (`00edf7fb`):
/// the first entry answers 1 as it is; otherwise under the lock (1 at once when it is taken) the
/// entry moves to the front, found again from the end if another thread moved it, or put at the
/// end (the count grown up to 16) when it is gone. Answers 1.
fn move_to_front(e: &mut Engine, slot: i32, page: u32, image: u32) -> u32 {
    if slot <= 0 || swap_lock(e, 1) != 0 {
        return 1;
    }
    let (mut first, mut second) = (page, image);
    let mut last = slot;
    if e.mem.u32(cache_entry(slot)) != page {
        let mut count = signed(e.mem.u32(EH3_CACHE_COUNT));
        last = count - 1;
        while last >= 0 && e.mem.u32(cache_entry(last)) != page {
            last -= 1;
        }
        if last >= 0 {
            first = e.mem.u32(cache_entry(last));
            second = e.mem.u32(cache_entry(last).wrapping_add(4));
        } else {
            if count < 0x10 {
                count += 1;
                e.mem.set_u32(EH3_CACHE_COUNT, unsigned(count));
            }
            last = count - 1;
        }
    }
    if last > 0 {
        for i in 0..=last {
            let at = cache_entry(i);
            let (old_first, old_second) = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
            e.mem.set_u32(at, first);
            e.mem.set_u32(at.wrapping_add(4), second);
            first = old_first;
            second = old_second;
        }
    }
    swap_lock(e, 0);
    1
}

/// `__ValidateEH3RN` past the cache (`00edf8c1`): `VirtualQuery` of the scope table into a local
/// `MEMORY_BASIC_INFORMATION` (0x1c bytes: `+4` the allocation base, `+0x14` the protection,
/// `+0x18` the type). No region answers 1; not an image, or not a valid image base, -1; a writable
/// region (`Protect & 0xcc`) whose table is outside a section or in a writable one, handlers
/// outside executable sections, or a node handler outside a section, 0. Else, under the lock (1 at
/// once when it is taken), the page's image base is updated where the cache holds the page (looked
/// for from the end), or the page goes in at the front (the count grown up to 16); 1.
fn query_region(e: &mut Engine, node: u32, table: u32, highest: u32, page: u32) -> u32 {
    e.with_stack(0x1c, |e, info| {
        let info = info.addr();
        if e.call(IMPORT_VIRTUAL_QUERY, &args![table, info, 0x1cu32])
            .u32()
            == 0
        {
            return 1;
        }
        if e.mem.u32(info + 0x18) != MEM_IMAGE {
            return 0xffff_ffff;
        }
        let image = e.mem.u32(info + 4);
        let valid: u32 = typed_call!(FAMILY, 0x00ed_dc30, glue::validate_image_base(e, image));
        if valid == 0 {
            return 0xffff_ffff;
        }
        if e.mem.u8(info + 0x14) & 0xcc != 0 {
            let section: u32 = typed_call!(
                FAMILY,
                0x00ed_dc70,
                glue::find_pe_section(e, image, table.wrapping_sub(image))
            );
            if section == 0 || e.mem.u32(section.wrapping_add(0x24)) & 0x8000_0000 != 0 {
                return 0;
            }
        }
        let handlers: u32 = typed_call!(
            FAMILY,
            0x00ed_f610,
            validate_scope_table_handlers(e, highest, image, table)
        );
        if handlers == 0 {
            return 0;
        }
        let handler = e.mem.u32(node.wrapping_add(4));
        let section: u32 = typed_call!(
            FAMILY,
            0x00ed_dc70,
            glue::find_pe_section(e, image, handler.wrapping_sub(image))
        );
        if section == 0 {
            return 0;
        }
        if swap_lock(e, 1) != 0 {
            return 1;
        }
        let count = signed(e.mem.u32(EH3_CACHE_COUNT));
        let mut found = count;
        while found > 0 && e.mem.u32(cache_entry(found - 1)) != page {
            found -= 1;
        }
        if found != 0 {
            e.mem.set_u32(cache_entry(found - 1).wrapping_add(4), image);
        } else {
            let last = count.min(0xf);
            let mut count = count;
            if last >= 0 {
                let (mut first, mut second) = (page, image);
                for i in 0..=last {
                    let at = cache_entry(i);
                    let (old_first, old_second) = (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)));
                    e.mem.set_u32(at, first);
                    e.mem.set_u32(at.wrapping_add(4), second);
                    first = old_first;
                    second = old_second;
                }
                count = signed(e.mem.u32(EH3_CACHE_COUNT));
            }
            if count < 0x10 {
                e.mem.set_u32(EH3_CACHE_COUNT, unsigned(count + 1));
            }
        }
        swap_lock(e, 0);
        1
    })
}

// Typed from 00edf8aa
/// The `__except` filter of `__ValidateEH3RN` (entered with `EBP` = its frame): 1
/// (`EXCEPTION_EXECUTE_HANDLER`) when the exception (`[EBP-0x14]`, the `EXCEPTION_POINTERS`) is an
/// access violation, else 0.
pub fn validate_eh3rn_filter(e: &mut Engine, ebp: u32) -> u32 {
    let pointers = e.mem.u32(ebp.wrapping_sub(0x14));
    let record = e.mem.u32(pointers);
    u32::from(e.mem.u32(record) == ACCESS_VIOLATION)
}

/// Whether `page` lies in `section` (`[+0xc] <= page < [+0xc] + [+8]`).
fn in_section(e: &Engine, section: u32, page: u32) -> bool {
    let start = e.mem.u32(section.wrapping_add(0xc));
    page >= start && page < e.mem.u32(section.wrapping_add(8)).wrapping_add(start)
}

/// `_FindPESection(image, page)` for `_ValidateScopeTableHandlers`: the section, when there is
/// one with `IMAGE_SCN_MEM_EXECUTE` (0x20000000) set.
fn executable_section(e: &mut Engine, image: u32, page: u32) -> Option<u32> {
    let section: u32 = typed_call!(FAMILY, 0x00ed_dc70, glue::find_pe_section(e, image, page));
    (section != 0 && e.mem.u32(section.wrapping_add(0x24)) & 0x2000_0000 != 0).then_some(section)
}

// Typed from 00edf610
/// `_ValidateScopeTableHandlers` (LIBCMT/eh3valid.c; `ECX` the highest try level, `EDI` the image
/// base, then the scope table). From the highest level out through each entry's enclosing level
/// until -1: the page (RVA `& !0xfff`) of the entry's handler (`+8`) and of its filter (`+4`, when
/// set) must lie in a section with `IMAGE_SCN_MEM_EXECUTE` set; a page equal to the last one
/// checked, or inside the last section found, is not looked up again (`__FindPESection`). The
/// filter's test of the last section does not check that one is set, as in the exe: one always is
/// by then, since the first handler's page differs from the starting -1. Answers 1 when all do, 0
/// at the first that does not.
pub fn validate_scope_table_handlers(e: &mut Engine, highest: u32, image: u32, table: u32) -> u32 {
    let mut section = 0u32;
    let mut last_page = 0xffff_ffffu32;
    let mut level = highest;
    while level != TOP_LEVEL3 {
        let entry = table.wrapping_add(level.wrapping_mul(12));
        let page = e.mem.u32(entry.wrapping_add(8)).wrapping_sub(image) & 0xffff_f000;
        if page != last_page {
            if section == 0 || !in_section(e, section, page) {
                match executable_section(e, image, page) {
                    Some(found) => section = found,
                    None => return 0,
                }
            }
            last_page = page;
        }
        let filter = e.mem.u32(entry.wrapping_add(4));
        if filter != 0 {
            let page = filter.wrapping_sub(image) & 0xffff_f000;
            if page != last_page {
                if !in_section(e, section, page) {
                    match executable_section(e, image, page) {
                        Some(found) => section = found,
                        None => return 0,
                    }
                }
                last_page = page;
            }
        }
        level = e.mem.u32(entry);
    }
    1
}

// ---- The __except handler blocks --------------------------------------------------------------

/// The registers a handler block starts with: `ESP` from `[EBP-0x18]`, `EBP` the frame.
fn block_regs(e: &Engine, ebp: u32) -> Regs {
    Regs {
        esp: e.mem.u32(ebp.wrapping_sub(0x18)),
        ebp,
        ..Regs::default()
    }
}

/// `CALL __SEH_epilog4` (pushing `next`, the address after the call) in place, then the block's
/// `RET` (`pop` bytes more for `RET n`). Answers `EAX`.
fn leave_block(e: &mut Engine, r: &mut Regs, next: u32, pop_bytes: u32) -> u32 {
    push(e, r, next);
    epilog4(e, r);
    pop(e, r);
    r.esp = r.esp.wrapping_add(pop_bytes);
    r.eax
}

// Typed from 00ec44b5
/// The `__except` block of `__RTDynamicCast` (`00ec43fb`; entered with `EBP` = its frame): the
/// result (`[EBP-0x1c]`) cleared, a `__non_rtti_object` made in the local at `EBP-0x28` from the
/// text at `010f1ee4` ("Access violation - no RTTI data!"; its word pushed, and popped by the
/// constructor's `RET 4`), then the throw information `0117fc10` and the object pushed and thrown
/// (`_CxxThrowException`), which does not return in the exe; if it does, the run stops.
pub fn rt_dyn_cast_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    e.mem.set_u32(ebp.wrapping_sub(0x1c), 0);
    push(e, &mut r, NON_RTTI_TEXT);
    let object = ebp.wrapping_sub(0x28);
    e.call(NON_RTTI_OBJECT, &args![object, NON_RTTI_TEXT]);
    pop(e, &mut r);
    push(e, &mut r, NON_RTTI_THROW_INFO);
    push(e, &mut r, object);
    e.call(CXX_THROW_EXCEPTION, &args![object, NON_RTTI_THROW_INFO]);
    panic!("00ec44b5: _CxxThrowException returned");
}

// Typed from 00ec5fbc
/// The `__except` block of `__ArrayUnwind` (`00ec5f70`; entered with `EBP` = its frame): out of
/// the try block (level -2) and out through `__SEH_epilog4` and `RET 0x10` (its four words).
pub fn array_unwind_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    leave_block(e, &mut r, 0x00ec_5fcb, 0x10)
}

// Typed from 00ecc49c
/// The `__except` block of `__tmainCRTStartup` (`00ecc35d`; entered with `EBP` = its frame): the
/// exception code (`[EBP-0x24]`, kept by the filter) becomes the answer (`[EBP-0x20]`); an
/// unmanaged image (`[EBP-0x1c]` 0) calls `__exit` with it (its word pushed), then `_c_exit`, and
/// leaves with the answer through `__SEH_epilog4`.
pub fn tmain_crt_startup_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    let code = e.mem.u32(ebp.wrapping_sub(0x24));
    r.eax = code;
    e.mem.set_u32(ebp.wrapping_sub(0x20), code);
    if e.mem.u32(ebp.wrapping_sub(0x1c)) == 0 {
        push(e, &mut r, code);
        typed_call!(FAMILY, 0x00ec_cedb, runtime::exit_quick(e, code));
    }
    e.call(C_EXIT, &args![]);
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    r.eax = e.mem.u32(ebp.wrapping_sub(0x20));
    leave_block(e, &mut r, 0x00ec_c4da, 0)
}

// Typed from 00ecc4c6
/// The second `__except` block of `__tmainCRTStartup` (`00ecc35d`; entered with `EBP` = its
/// frame): leaves with 0xff through `__SEH_epilog4`.
pub fn tmain_crt_startup_except_ff(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    r.eax = 0xff;
    leave_block(e, &mut r, 0x00ec_c4da, 0)
}

// Typed from 00ece53c
/// The `__except` block of `__DestructExceptionObject` (`00ece4f0`; entered with `EBP` = its
/// frame): `terminate`, which does not return in the exe; if it does, the run stops.
pub fn destruct_exception_object_except(e: &mut Engine, _ebp: u32) -> u32 {
    e.call(TERMINATE, &args![]);
    panic!("00ece53c: terminate returned");
}

// Typed from 00ece9e9
/// The `__except` block of `___BuildCatchObject` (`00ece960`; entered with `EBP` = its frame):
/// `terminate`, which does not return in the exe; if it does, the run stops.
pub fn build_catch_object_except(e: &mut Engine, _ebp: u32) -> u32 {
    e.call(TERMINATE, &args![]);
    panic!("00ece9e9: terminate returned");
}

// Typed from 00ed1910
/// The `__except` block of the SSE probe `00ed18d7` (entered with `EBP` = its frame): the result
/// (`[EBP-0x1c]`) cleared and answered through `__SEH_epilog4`.
pub fn os_sse_probe_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    e.mem.set_u32(ebp.wrapping_sub(0x1c), 0);
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    r.eax = e.mem.u32(ebp.wrapping_sub(0x1c));
    leave_block(e, &mut r, 0x00ed_1926, 0)
}

// Typed from 00ed5b85
/// The `__except` block of `___set_fpsr_sse2` (`00ed5b3c`; entered with `EBP` = its frame): the
/// processor does not take the denormals-are-zero bit after all, so `011c2538` is cleared and the
/// value (`[EBP+8]`) loaded without it (`LDMXCSR`; any value but `0x1f80` stops the run, as in the
/// translation); out through `__SEH_epilog4`. `EAX` is as the block found it (0 here).
pub fn set_fpsr_sse2_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    e.mem.set_u32(DAZ_SUPPORTED, 0);
    let value = e.mem.u32(ebp.wrapping_add(8)) & 0xffff_ffbf;
    e.mem.set_u32(ebp.wrapping_add(8), value);
    assert!(
        value == MXCSR,
        "LDMXCSR {value:#x}: MXCSR values other than {MXCSR:#x} are not modelled"
    );
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    leave_block(e, &mut r, 0x00ed_5bad, 0)
}

// Typed from 00ede1d4
/// The `__except` block of `__crtInitCritSecAndSpinCount` (`00ede19c`; entered with `EBP` = its
/// frame): an out-of-memory exception (`[EBP-0x20]`, the code the filter kept, is
/// `STATUS_NO_MEMORY`) sets the last error to `ERROR_NOT_ENOUGH_MEMORY` (its word pushed, and
/// popped by the stdcall); the result (`[EBP-0x1c]`) is cleared and answered through
/// `__SEH_epilog4`.
pub fn init_crit_sec_except(e: &mut Engine, ebp: u32) -> u32 {
    let mut r = block_regs(e, ebp);
    if e.mem.u32(ebp.wrapping_sub(0x20)) == NO_MEMORY {
        push(e, &mut r, NOT_ENOUGH_MEMORY);
        e.call(IMPORT_SET_LAST_ERROR, &args![NOT_ENOUGH_MEMORY]);
        r.esp = r.esp.wrapping_add(4);
    }
    e.mem.set_u32(ebp.wrapping_sub(0x1c), 0);
    e.mem.set_u32(ebp.wrapping_sub(4), TOP_LEVEL4);
    r.eax = e.mem.u32(ebp.wrapping_sub(0x1c));
    leave_block(e, &mut r, 0x00ed_e1fb, 0)
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00ed_1714, seh_prolog4 as AbiFn),
        (0x00ed_1759, seh_epilog4 as AbiFn),
        (0x00ec_e255, eh_prolog3 as AbiFn),
        (0x00ec_e288, eh_prolog3_catch as AbiFn),
        (0x00ec_e2be, eh_epilog3 as AbiFn),
        entry!(0x00ec_5ed6, alloca_probe_8(u32, u32) -> u32),
        entry!(0x00ed_f5ed, nlg_notify(u32, u32, u32) -> u32),
        entry!(0x00ed_f5e4, nlg_notify1(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_f60c, nlg_call(u32, u32) -> u32),
        entry!(0x00ed_1550, call_setting_frame(u32, u32, u32) -> u32),
        entry!(0x00ed_872e, eh4_call_filter_func(u32, u32) -> u32),
        entry!(0x00ed_8745, eh4_transfer_to_handler(u32, u32) -> u32),
        entry!(0x00ed_875e, eh4_global_unwind(u32)),
        entry!(0x00ed_8778, eh4_local_unwind(u32, u32, u32, u32)),
        entry!(0x00ed_863c, local_unwind4(u32, u32, u32, u32)),
        entry!(0x00ed_86cc, local_unwind4_handler(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_8712, seh_longjmp_unwind4(u32)),
        entry!(0x00ec_c8e0, except_handler4(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_f4d8, global_unwind2(u32)),
        entry!(0x00ed_f53d, local_unwind2(u32, u32, u32)),
        entry!(0x00ed_f4f8, local_unwind2_handler(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ec_e202, seh_longjmp_unwind(u32)),
        entry!(0x00ec_e104, except_handler3(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_f6d0, validate_eh3rn(u32) -> u32),
        entry!(0x00ed_f8aa, validate_eh3rn_filter(u32) -> u32),
        entry!(0x00ed_f610, validate_scope_table_handlers(u32, u32, u32) -> u32),
        entry!(0x00ec_44b5, rt_dyn_cast_except(u32) -> u32),
        entry!(0x00ec_5fbc, array_unwind_except(u32) -> u32),
        entry!(0x00ec_c49c, tmain_crt_startup_except(u32) -> u32),
        entry!(0x00ec_c4c6, tmain_crt_startup_except_ff(u32) -> u32),
        entry!(0x00ec_e53c, destruct_exception_object_except(u32) -> u32),
        entry!(0x00ec_e9e9, build_catch_object_except(u32) -> u32),
        entry!(0x00ed_1910, os_sse_probe_except(u32) -> u32),
        entry!(0x00ed_5b85, set_fpsr_sse2_except(u32) -> u32),
        entry!(0x00ed_e1d4, init_crit_sec_except(u32) -> u32),
    ]
}
