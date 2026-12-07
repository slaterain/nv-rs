//! The C++ exception-handling frame code of the translation's `units/crt/cxxframe.rs` (batch
//! core-009; LIBCMT of MSVC 2008): `__ArrayUnwind` with its `__except` filter,
//! `___FrameUnwindFilter`, `___FrameUnwindToState`, the unexpected-exception call with its
//! `catch(...)` block, `CallCatchBlock` with its `__except` handler and `__finally` body,
//! `___BuildCatchObjectHelper`, `___BuildCatchObject`, `CatchIt`, `FindHandlerForForeignException`,
//! `FindHandler`, `___InternalCxxFrameHandler` and `_CallDestructExceptionObject`.
//!
//! The structures are the compiler's: the function information (`+0` magic number, `+4` the
//! highest state, `+8` the unwind map of 8-byte entries `{to state, action}`, `+0xC` the count of
//! try blocks, `+0x10` the try map of 0x14-byte entries `{try low, try high, catch high, catch
//! count, handlers}`, `+0x1C` the exception specification, `+0x20` flags), the handlers (0x10
//! bytes: adjectives, type, catch object's displacement, handler address), the registration node
//! (`+8` the state) and the thread's data (`_getptd`).
//!
//! In play the game's C++ exceptions are handled by behaviour (`cxx_exception.rs`), so this code
//! runs only where something calls it by address. As in the translation, the structured-exception
//! chain at `FS:[0]`, its dispatch and the jumps that reset `ESP` and `EBP` are not modelled; after
//! `terminate` and `_inconsistency` the code after the call follows, and where a call the exe never
//! comes back from would fall into other code the run stops with the translation's message. Every
//! call the exe makes is made: `_getptd`, `memmove`, `__EncodedNull`, `type_info::operator==`,
//! `_IsNonwritableInCurrentImage`, `_CallSettingFrame`, `___FrameUnwindToState`'s `__finally`
//! block, `___TypeMatch`, `___AdjustPointer`, `IsInExceptionSpec`, `_ValidateRead`,
//! `__DestructExceptionObject`, `terminate`, `unexpected`, `_inconsistency`, `std::bad_exception`'s
//! constructor and this file's own functions are this family's (`typed_call!`); the rest go by
//! address.

use super::{crt_a, glue, low_byte, mem, signed, string, threads, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `_CxxThrowException` (`00ec7894`, stdcall: the object, the throw information).
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `__CreateFrameInfo` (`00ec3f87`), `__FindAndUnlinkFrame` (`00ec3fda`),
/// `__IsExceptionObjectToBeDestroyed` (`00ec3fb3`) and `_CallCatchBlock2` (`00ec402c`).
const CREATE_FRAME_INFO: u32 = 0x00ec_3f87;
const FIND_AND_UNLINK_FRAME: u32 = 0x00ec_3fda;
const IS_EXCEPTION_OBJECT_TO_BE_DESTROYED: u32 = 0x00ec_3fb3;
const CALL_CATCH_BLOCK2: u32 = 0x00ec_402c;
/// `_CallMemberFunction1` / `2` (`00ec3cd8`).
const CALL_MEMBER_FUNCTION: u32 = 0x00ec_3cd8;
/// `_UnwindNestedFrames` (`00ec3cdf`), `_JumpToContinuation` (`00ec3ca6`), `_CallSETranslator`
/// (`00ec3d9c`) and `_GetRangeOfTrysToCheck` (`00ec3f12`).
const UNWIND_NESTED_FRAMES: u32 = 0x00ec_3cdf;
const JUMP_TO_CONTINUATION: u32 = 0x00ec_3ca6;
const CALL_SE_TRANSLATOR: u32 = 0x00ec_3d9c;
const GET_RANGE_OF_TRYS_TO_CHECK: u32 = 0x00ec_3f12;
/// Where `CallCatchBlock`'s `__except` block calls `__SEH_epilog4` from: the address its `CALL`
/// pushes.
const AFTER_SEH_EPILOG: u32 = 0x00ec_e75f;
/// The pointer to `__DestructExceptionObject` that `_CallDestructExceptionObject` calls through
/// (`010f20a0`), `typeid(std::bad_exception)` (`011c1c8c`), the text `"bad exception"`
/// (`010f20b0`) and `std::bad_exception`'s throw information (`0118011c`).
const DESTRUCT_POINTER: u32 = 0x010f_20a0;
const BAD_EXCEPTION_TYPE: u32 = 0x011c_1c8c;
const BAD_EXCEPTION_TEXT: u32 = 0x010f_20b0;
const BAD_EXCEPTION_THROW_INFO: u32 = 0x0118_011c;
/// The MSVC C++ exception code, the COM+ one, a breakpoint, `STATUS_UNWIND_CONSOLIDATE` and the
/// throw magic numbers.
const CXX_EXCEPTION: u32 = 0xe06d_7363;
const COMPLUS_EXCEPTION: u32 = 0xe043_4f4d;
const BREAKPOINT: u32 = 0x8000_0003;
const UNWIND_CONSOLIDATE: u32 = 0x8000_0026;
const MAGIC_1: u32 = 0x1993_0520;
const MAGIC_2: u32 = 0x1993_0521;
const MAGIC_3: u32 = 0x1993_0522;
/// Fields of the thread's data (`_getptd`): the translator, the current exception, its context,
/// `_ProcessingThrow`, the current exception specification and the rethrow flag.
const PTD_TRANSLATOR: u32 = 0x80;
const PTD_CUR_EXCEPTION: u32 = 0x88;
const PTD_CUR_CONTEXT: u32 = 0x8c;
const PTD_PROCESSING_THROW: u32 = 0x90;
const PTD_CUR_EXC_SPEC: u32 = 0x94;
const PTD_RETHROW: u32 = 0x20c;

/// The thread's data (`_getptd`).
fn ptd(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_11de, threads::getptd(e))
}

/// A C++ exception record of a throw (code 0xE06D7363, three parameters, a known magic number).
fn is_cxx_throw(e: &Engine, record: u32) -> bool {
    if e.mem.u32(record) != CXX_EXCEPTION || e.mem.u32(record.wrapping_add(0x10)) != 3 {
        return false;
    }
    let magic = e.mem.u32(record.wrapping_add(0x14));
    magic == MAGIC_1 || magic == MAGIC_2 || magic == MAGIC_3
}

/// The registration node's state (`+8`): its low byte sign-extended when the function
/// information's highest state (`+4`) is at most 0x80 (signed), else the whole word.
fn node_state(e: &Engine, node: u32, info: u32) -> i32 {
    if e.mem.i32(info.wrapping_add(4)) > 0x80 {
        e.mem.i32(node.wrapping_add(8))
    } else {
        i32::from(e.mem.u8(node.wrapping_add(8)) as i8)
    }
}

// Typed from 00ec5f70
/// `__ArrayUnwind` (stdcall: the end of the constructed part, the element size, the count, the
/// destructor): while the count, counted down first, is not negative, the address steps back one
/// element and the destructor runs on it (thiscall). The SEH frame around it is not modelled.
pub fn array_unwind(e: &mut Engine, array: u32, size: u32, count: i32, destructor: u32) {
    let mut array = array;
    let mut count = count;
    loop {
        count = count.wrapping_sub(1);
        if count < 0 {
            break;
        }
        array = array.wrapping_sub(size);
        e.call(destructor, &args![array]);
    }
}

// Typed from 00ec5f93
/// The `__except` filter of `__ArrayUnwind` (its frame's `EBP`): the exception pointers
/// (`[EBP-0x14]`) are kept in `[EBP-0x1C]` and their record in `[EBP-0x20]`; a C++ exception calls
/// `terminate`, which does not return (the run stops if it does); any other stores and answers 0
/// (`EXCEPTION_CONTINUE_SEARCH`, `[EBP-0x24]`).
pub fn array_unwind_filter(e: &mut Engine, ebp: u32) -> u32 {
    let pointers = e.mem.u32(ebp.wrapping_sub(0x14));
    e.mem.set_u32(ebp.wrapping_sub(0x1c), pointers);
    let record = e.mem.u32(pointers);
    e.mem.set_u32(ebp.wrapping_sub(0x20), record);
    if e.mem.u32(record) == CXX_EXCEPTION {
        typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
        panic!("00ec5f93: terminate returned");
    }
    e.mem.set_u32(ebp.wrapping_sub(0x24), 0);
    e.mem.u32(ebp.wrapping_sub(0x24))
}

// Typed from 00ece381
/// `___FrameUnwindFilter` (cdecl: the exception pointers). A COM+ exception counts the thread's
/// `_ProcessingThrow` down when it is above 0 (signed) and answers 0; a C++ exception clears it and
/// jumps to `terminate` (its answer passed on); anything else answers 0.
pub fn frame_unwind_filter(e: &mut Engine, pointers: u32) -> u32 {
    let code = e.mem.u32(e.mem.u32(pointers));
    if code == COMPLUS_EXCEPTION {
        let data = ptd(e);
        if e.mem.i32(data.wrapping_add(PTD_PROCESSING_THROW)) > 0 {
            let at = ptd(e).wrapping_add(PTD_PROCESSING_THROW);
            let n = e.mem.u32(at).wrapping_sub(1);
            e.mem.set_u32(at, n);
        }
    } else if code == CXX_EXCEPTION {
        let data = ptd(e);
        e.mem.set_u32(data.wrapping_add(PTD_PROCESSING_THROW), 0);
        typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
        return 0;
    }
    0
}

// Typed from 00ece3ca
/// `___FrameUnwindToState` (cdecl: registration node, dispatcher context, function information,
/// target state). From the node's state ([`node_state`]), with the thread's `_ProcessingThrow`
/// counted up, until the state is the target: a state below 0 or not below the highest state calls
/// `_inconsistency`; the unwind map's entry gives the next state, and an entry with an action makes
/// it the node's state and runs the action (`_CallSettingFrame(action, node, 0x103)`). Then the
/// `__finally` block (`00ece490`), `_inconsistency` when the state is not the target, and the
/// state stored in the node. The `__except` around each action is not modelled.
pub fn frame_unwind_to_state(e: &mut Engine, node: u32, _dispatcher: u32, info: u32, target: i32) {
    let mut state = node_state(e, node, info);
    let at = ptd(e).wrapping_add(PTD_PROCESSING_THROW);
    let n = e.mem.u32(at).wrapping_add(1);
    e.mem.set_u32(at, n);
    while state != target {
        if state <= -1 || state >= e.mem.i32(info.wrapping_add(4)) {
            typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        }
        let offset = unsigned(state) << 3;
        let entry = e.mem.u32(info.wrapping_add(8)).wrapping_add(offset);
        let next = e.mem.i32(entry);
        if e.mem.u32(entry.wrapping_add(4)) != 0 {
            e.mem.set_u32(node.wrapping_add(8), unsigned(next));
            let map = e.mem.u32(info.wrapping_add(8));
            let action = e.mem.u32(map.wrapping_add(offset).wrapping_add(4));
            let _: u32 = typed_call!(
                FAMILY,
                0x00ed_1550,
                super::seh::call_setting_frame(e, action, node, 0x103u32)
            );
        }
        state = next;
    }
    typed_call!(
        FAMILY,
        0x00ec_e490,
        super::misc8::frame_unwind_to_state_finally(e)
    );
    if state != target {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
    }
    e.mem.set_u32(node.wrapping_add(8), unsigned(state));
}

// Typed from 00ece5fc
/// The unexpected-exception call (LIBCMT's `CallUnexpected`; cdecl: the exception specification):
/// `_inconsistency` when the thread already has a current specification, then `unexpected` and
/// `terminate`. Neither returns in the exe; if they do, the run stops. Its C++ exception frame is
/// not modelled, so its `catch(...)` block does not run.
pub fn call_unexpected(e: &mut Engine, _spec: u32) {
    let data = ptd(e);
    if e.mem.u32(data.wrapping_add(PTD_CUR_EXC_SPEC)) != 0 {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
    }
    typed_call!(FAMILY, 0x00ed_14ed, super::misc4::unexpected(e));
    typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
    panic!("00ece5fc: terminate returned");
}

// Typed from 00ece62d
/// The `catch(...)` block of `00ece5fc` (its frame's `EBP`): the specification (`[EBP+8]`) becomes
/// the thread's current one and the exception is thrown again (`_CxxThrowException(0, 0)`), which
/// does not return (the run stops if it does).
pub fn call_unexpected_catch(e: &mut Engine, ebp: u32) {
    let data = ptd(e);
    let spec = e.mem.u32(ebp.wrapping_add(8));
    e.mem.set_u32(data.wrapping_add(PTD_CUR_EXC_SPEC), spec);
    e.call(CXX_THROW_EXCEPTION, &args![0u32, 0u32]);
    panic!("00ece62d: _CxxThrowException returned");
}

// Typed from 00ece645
/// `CallCatchBlock` (the handler address in `ECX`, then cdecl: record, registration node, context,
/// function information, catch depth, non-local-goto code). The word below the node is kept; a
/// frame information for the thrown object is made in the frame (`__CreateFrameInfo`); the
/// thread's current exception and context are kept and replaced by the record and the context;
/// `_CallCatchBlock2(node, function information, handler, catch depth, code)` runs the catch block
/// and answers the continuation. The `__finally` body (`00ece76b`) puts everything back (abnormal
/// termination 0). Answers the continuation. The SEH frame is not modelled.
#[allow(clippy::too_many_arguments)]
pub fn call_catch_block(
    e: &mut Engine,
    handler: u32,
    record: u32,
    node: u32,
    context: u32,
    info: u32,
    depth: u32,
    code: u32,
) -> u32 {
    e.with_stack(8, |e, frame| {
        let saved = e.mem.u32(node.wrapping_sub(4));
        let object = e.mem.u32(record.wrapping_add(0x18));
        let frame_info = e
            .call(CREATE_FRAME_INFO, &args![frame.addr(), object])
            .u32();
        let data = ptd(e);
        let old_exception = e.mem.u32(data.wrapping_add(PTD_CUR_EXCEPTION));
        let data = ptd(e);
        let old_context = e.mem.u32(data.wrapping_add(PTD_CUR_CONTEXT));
        let data = ptd(e);
        e.mem.set_u32(data.wrapping_add(PTD_CUR_EXCEPTION), record);
        let data = ptd(e);
        e.mem.set_u32(data.wrapping_add(PTD_CUR_CONTEXT), context);
        let continuation = e
            .call(CALL_CATCH_BLOCK2, &args![node, info, handler, depth, code])
            .u32();
        typed_call!(
            FAMILY,
            0x00ec_e76b,
            call_catch_block_finally(
                e,
                node,
                record,
                saved,
                frame_info,
                old_exception,
                old_context,
                0u32,
                continuation,
                0u32
            )
        );
        continuation
    })
}

// Typed from 00ece6de
/// The `__except` block of `CallCatchBlock` (its frame's `EBP`), run when the catch block rethrew.
/// The thread's rethrow flag is cleared and the registration node (`[EBP+0xC]`) unwound with the
/// function information (`[EBP+0x14]`) by `___FrameUnwindToState`: to the `to state` of the unwind
/// map's entry after `try high` of the first try block (its index kept in `[EBP-0x20]`) whose
/// catch range holds the node's state (`try high < state <= catch high`, signed), else to the state
/// itself. The continuation (`[EBP-0x1C]`) becomes 0, the try level 0 and then -2, the
/// abnormal-termination flag (`[EBP+0x10]`) 0, and the `__finally` body (`00ece76b`) runs with the
/// node, the record (`[EBP+8]`) and the frame's words. It leaves through `__SEH_epilog4`, returning
/// from `CallCatchBlock`: the `CALL` pushes its return address below the kept stack (`[EBP-0x18]`),
/// and the epilogue's `PUSH ECX` after `POP EBP` writes it again at the frame's `EBP`. Answers the
/// continuation (0).
pub fn call_catch_block_rethrown(e: &mut Engine, ebp: u32) -> u32 {
    let esp = e.mem.u32(ebp.wrapping_sub(0x18));
    let data = ptd(e);
    e.mem.set_u32(data.wrapping_add(PTD_RETHROW), 0);
    let info = e.mem.u32(ebp.wrapping_add(0x14));
    let node = e.mem.u32(ebp.wrapping_add(0xc));
    let mut to = node_state(e, node, info);
    let map = e.mem.u32(info.wrapping_add(0x10));
    let index_slot = ebp.wrapping_sub(0x20);
    e.mem.set_u32(index_slot, 0);
    loop {
        let index = e.mem.u32(index_slot);
        if index >= e.mem.u32(info.wrapping_add(0xc)) {
            break;
        }
        let entry = index.wrapping_mul(0x14).wrapping_add(map);
        let high = e.mem.i32(entry.wrapping_add(4));
        if to > high && to <= e.mem.i32(entry.wrapping_add(8)) {
            let unwind = e.mem.u32(info.wrapping_add(8));
            let next = unwind
                .wrapping_add(unsigned(high).wrapping_mul(8))
                .wrapping_add(8);
            to = e.mem.i32(next);
            break;
        }
        e.mem.set_u32(index_slot, index.wrapping_add(1));
    }
    typed_call!(
        FAMILY,
        0x00ec_e3ca,
        frame_unwind_to_state(e, node, 0u32, info, to)
    );
    e.mem.set_u32(ebp.wrapping_sub(0x1c), 0);
    e.mem.set_u32(ebp.wrapping_sub(4), 0);
    let record = e.mem.u32(ebp.wrapping_add(8));
    e.mem.set_u32(ebp.wrapping_sub(4), 0xffff_fffe);
    e.mem.set_u32(ebp.wrapping_add(0x10), 0);
    let saved = e.mem.u32(ebp.wrapping_sub(0x24));
    let frame_info = e.mem.u32(ebp.wrapping_sub(0x28));
    let old_exception = e.mem.u32(ebp.wrapping_sub(0x2c));
    let old_context = e.mem.u32(ebp.wrapping_sub(0x30));
    let destroyed = e.mem.u32(ebp.wrapping_sub(0x34));
    let continuation = e.mem.u32(ebp.wrapping_sub(0x1c));
    let abnormal = e.mem.u32(ebp.wrapping_add(0x10));
    typed_call!(
        FAMILY,
        0x00ec_e76b,
        call_catch_block_finally(
            e,
            node,
            record,
            saved,
            frame_info,
            old_exception,
            old_context,
            destroyed,
            continuation,
            abnormal
        )
    );
    let answer = e.mem.u32(ebp.wrapping_sub(0x1c));
    e.mem.set_u32(esp.wrapping_sub(4), AFTER_SEH_EPILOG);
    e.mem.set_u32(ebp, AFTER_SEH_EPILOG);
    answer
}

// Typed from 00ece76b
/// The `__finally` body of `CallCatchBlock` (`EDI` the registration node, `ESI` the record, then
/// the frame's words: the kept word, the frame information, the kept exception and context, the
/// destroyed flag, the continuation and the abnormal-termination flag): the word below the node is
/// put back, the frame information unlinked (`__FindAndUnlinkFrame`) and the thread's exception and
/// context restored. For a C++ throw with the flag clear and a continuation, an object no other
/// frame information names (`__IsExceptionObjectToBeDestroyed`) is destroyed
/// (`__DestructExceptionObject(record, abnormal)`).
#[allow(clippy::too_many_arguments)]
pub fn call_catch_block_finally(
    e: &mut Engine,
    node: u32,
    record: u32,
    saved: u32,
    frame_info: u32,
    old_exception: u32,
    old_context: u32,
    destroyed: u32,
    continuation: u32,
    abnormal: u32,
) {
    e.mem.set_u32(node.wrapping_sub(4), saved);
    e.call(FIND_AND_UNLINK_FRAME, &args![frame_info]);
    let data = ptd(e);
    e.mem
        .set_u32(data.wrapping_add(PTD_CUR_EXCEPTION), old_exception);
    let data = ptd(e);
    e.mem
        .set_u32(data.wrapping_add(PTD_CUR_CONTEXT), old_context);
    if !is_cxx_throw(e, record) || destroyed != 0 || continuation == 0 {
        return;
    }
    let object = e.mem.u32(record.wrapping_add(0x18));
    if e.call(IS_EXCEPTION_OBJECT_TO_BE_DESTROYED, &args![object])
        .u32()
        != 0
    {
        typed_call!(
            FAMILY,
            0x00ec_e4f0,
            super::misc6::destruct_exception_object(e, record, abnormal)
        );
    }
}

/// `_ValidateRead(address, 1)` answering.
fn valid(e: &mut Engine, address: u32) -> bool {
    let valid: u32 = typed_call!(
        FAMILY,
        0x00ed_fbe8,
        super::misc7::validate_read(e, address, 1u32)
    );
    valid != 0
}

/// `___AdjustPointer(pointer, catchable + 8)`.
fn adjust(e: &mut Engine, pointer: u32, catchable: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00ec_e545,
        super::misc6::adjust_pointer(e, pointer, catchable.wrapping_add(8))
    )
}

// Typed from 00ece7e1
/// `___BuildCatchObjectHelper` (cdecl: record, registration node, handler, catchable type). Answers
/// 0 unless the handler names a type with a name and either a catch object displacement or the
/// adjective bit 31. The catch object is the node itself for bit 31, else `node + displacement +
/// 0xC`. The thrown object (`record + 0x18`) and the catch object are checked (`_ValidateRead`; a
/// failure calls `_inconsistency` and answers 0). A reference (adjective 8) stores the thrown
/// object adjusted (`___AdjustPointer`). A simple type (catchable property 1) is copied (`memmove`
/// of its size), a 4-byte non-null pointer then adjusted in place. Without a copy constructor the
/// adjusted object is copied. With one (also checked) the answer is 1, or 2 for a virtual base
/// (property 4), for the caller to run it. The SEH frame is not modelled.
pub fn build_catch_object_helper(
    e: &mut Engine,
    record: u32,
    node: u32,
    handler: u32,
    catchable: u32,
) -> u32 {
    let handler_type = e.mem.u32(handler.wrapping_add(4));
    if handler_type == 0 || e.mem.u8(handler_type.wrapping_add(8)) == 0 {
        return 0;
    }
    let displacement = e.mem.u32(handler.wrapping_add(8));
    let adjectives = e.mem.u32(handler);
    if displacement == 0 && adjectives & 0x8000_0000 == 0 {
        return 0;
    }
    let target = if signed(adjectives) < 0 {
        node
    } else {
        displacement.wrapping_add(node).wrapping_add(0xc)
    };
    let thrown = e.mem.u32(record.wrapping_add(0x18));
    if !valid(e, thrown) || !valid(e, target) {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        return 0;
    }
    if adjectives & 8 != 0 {
        let thrown = e.mem.u32(record.wrapping_add(0x18));
        e.mem.set_u32(target, thrown);
        let adjusted = adjust(e, thrown, catchable);
        e.mem.set_u32(target, adjusted);
        return 0;
    }
    if e.mem.u8(catchable) & 1 != 0 {
        let size = e.mem.u32(catchable.wrapping_add(0x14));
        let thrown = e.mem.u32(record.wrapping_add(0x18));
        typed_call!(FAMILY, 0x00ec_7230, mem::memmove(e, target, thrown, size));
        if e.mem.u32(catchable.wrapping_add(0x14)) == 4 {
            let pointer = e.mem.u32(target);
            if pointer != 0 {
                let adjusted = adjust(e, pointer, catchable);
                e.mem.set_u32(target, adjusted);
            }
        }
        return 0;
    }
    if e.mem.u32(catchable.wrapping_add(0x18)) == 0 {
        let size = e.mem.u32(catchable.wrapping_add(0x14));
        let thrown = e.mem.u32(record.wrapping_add(0x18));
        let adjusted = adjust(e, thrown, catchable);
        typed_call!(FAMILY, 0x00ec_7230, mem::memmove(e, target, adjusted, size));
        return 0;
    }
    let copy = e.mem.u32(catchable.wrapping_add(0x18));
    if !valid(e, copy) {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        return 0;
    }
    if e.mem.u8(catchable) & 4 != 0 {
        2
    } else {
        1
    }
}

// Typed from 00ece960
/// `___BuildCatchObject` (cdecl: record, registration node, handler, catchable type): the catch
/// object is the node for the handler's adjective bit 31, else `node + displacement + 0xC`.
/// `___BuildCatchObjectHelper` decides; 1 runs the copy constructor on the catch object with the
/// adjusted thrown object (`_CallMemberFunction1`), 2 with the adjusted object and 1
/// (`_CallMemberFunction2`, a virtual base); otherwise nothing more. The SEH frame is not modelled.
pub fn build_catch_object(e: &mut Engine, record: u32, node: u32, handler: u32, catchable: u32) {
    let target = if e.mem.u32(handler) & 0x8000_0000 != 0 {
        node
    } else {
        e.mem
            .u32(handler.wrapping_add(8))
            .wrapping_add(node)
            .wrapping_add(0xc)
    };
    let kind = typed_call!(
        FAMILY,
        0x00ec_e7e1,
        build_catch_object_helper(e, record, node, handler, catchable)
    );
    if kind != 1 && kind != 2 {
        return;
    }
    let thrown = e.mem.u32(record.wrapping_add(0x18));
    let adjusted = adjust(e, thrown, catchable);
    let copy = e.mem.u32(catchable.wrapping_add(0x18));
    if kind == 1 {
        e.call(CALL_MEMBER_FUNCTION, &args![target, copy, adjusted]);
    } else {
        e.call(CALL_MEMBER_FUNCTION, &args![target, copy, adjusted, 1u32]);
    }
}

// Typed from 00ece9f2
/// `CatchIt` (`ESI` the registration node, `EBX` the handler, `EDI` the try block, then cdecl:
/// record, context, dispatcher context, function information, catchable type, catch depth, marker
/// node). With a catchable type the catch object is built (`___BuildCatchObject`); the frames above
/// are unwound (`_UnwindNestedFrames` to the marker, or the node), then this frame to the try
/// block's low state (`___FrameUnwindToState`); the node's state becomes one past the try block's
/// high state; the catch block runs (`CallCatchBlock` with the handler's address and code 0x100), and a
/// continuation it answers is jumped to (`_JumpToContinuation(continuation, node)`, which does not
/// return in the exe; here the code goes on, as in the translation).
#[allow(clippy::too_many_arguments)]
pub fn catch_it(
    e: &mut Engine,
    node: u32,
    handler: u32,
    try_block: u32,
    record: u32,
    context: u32,
    dispatcher: u32,
    info: u32,
    catchable: u32,
    depth: u32,
    marker: u32,
) {
    if catchable != 0 {
        typed_call!(
            FAMILY,
            0x00ec_e960,
            build_catch_object(e, record, node, handler, catchable)
        );
    }
    let frame = if marker != 0 { marker } else { node };
    e.call(UNWIND_NESTED_FRAMES, &args![frame, record]);
    let low = signed(e.mem.u32(try_block));
    typed_call!(
        FAMILY,
        0x00ec_e3ca,
        frame_unwind_to_state(e, node, dispatcher, info, low)
    );
    let high = e.mem.u32(try_block.wrapping_add(4));
    e.mem.set_u32(node.wrapping_add(8), high.wrapping_add(1));
    let address = e.mem.u32(handler.wrapping_add(0xc));
    let continuation = typed_call!(
        FAMILY,
        0x00ec_e645,
        call_catch_block(e, address, record, node, context, info, depth, 0x100u32)
    );
    if continuation != 0 {
        e.call(JUMP_TO_CONTINUATION, &args![continuation, node]);
    }
}

// Typed from 00ecea60
/// `FindHandlerForForeignException` (cdecl: record, registration node, context, dispatcher
/// context, function information, state, catch depth, marker node). A breakpoint is left alone.
/// With a translator in the thread's data (not `__EncodedNull()`) and a code other than COM+'s,
/// `_CallSETranslator` with the seven words gets the first try; a non-zero answer ends the search.
/// No try blocks calls `_inconsistency`. Over the try blocks `_GetRangeOfTrysToCheck` gives (start
/// and end in the frame), each whose `try low <= state <= try high` (signed) has its last handler
/// checked: one with no type or an empty type name (`catch(...)`) and without adjective 0x40 is
/// taken (`CatchIt` with no catchable type), the search going on after it.
#[allow(clippy::too_many_arguments)]
pub fn find_handler_for_foreign_exception(
    e: &mut Engine,
    record: u32,
    node: u32,
    context: u32,
    dispatcher: u32,
    info: u32,
    state: i32,
    depth: u32,
    marker: u32,
) {
    if e.mem.u32(record) == BREAKPOINT {
        return;
    }
    let data = ptd(e);
    if e.mem.u32(data.wrapping_add(PTD_TRANSLATOR)) != 0 {
        let slot = ptd(e).wrapping_add(PTD_TRANSLATOR);
        let null = typed_call!(FAMILY, 0x00ed_0f89, crt_a::encoded_null(e));
        if e.mem.u32(slot) != null
            && e.mem.u32(record) != COMPLUS_EXCEPTION
            && e.call(
                CALL_SE_TRANSLATOR,
                &args![record, node, context, dispatcher, info, depth, marker],
            )
            .u32()
                != 0
        {
            return;
        }
    }
    if e.mem.u32(info.wrapping_add(0xc)) == 0 {
        typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
    }
    e.with_stack(8, |e, range| {
        let end_at = range.addr();
        let start_at = end_at.wrapping_add(4);
        let mut entry = e
            .call(
                GET_RANGE_OF_TRYS_TO_CHECK,
                &args![info, depth, state, start_at, end_at],
            )
            .u32();
        if e.mem.u32(start_at) >= e.mem.u32(end_at) {
            return;
        }
        loop {
            if state >= e.mem.i32(entry) && state <= e.mem.i32(entry.wrapping_add(4)) {
                let last = (e.mem.u32(entry.wrapping_add(0xc)) << 4)
                    .wrapping_add(e.mem.u32(entry.wrapping_add(0x10)));
                let handler_type = e.mem.u32(last.wrapping_sub(0xc));
                if handler_type == 0 || e.mem.u8(handler_type.wrapping_add(8)) == 0 {
                    let handler = last.wrapping_sub(0x10);
                    if e.mem.u8(handler) & 0x40 == 0 {
                        typed_call!(
                            FAMILY,
                            0x00ec_e9f2,
                            catch_it(
                                e, node, handler, entry, record, context, dispatcher, info, 0u32,
                                depth, marker
                            )
                        );
                    }
                }
            }
            let start = e.mem.u32(start_at).wrapping_add(1);
            e.mem.set_u32(start_at, start);
            entry = entry.wrapping_add(0x14);
            if start >= e.mem.u32(end_at) {
                break;
            }
        }
    });
}

/// Whether the exception specification `spec` names `std::bad_exception`
/// (`type_info::operator==` against `011c1c8c`, each of its types in turn).
fn names_bad_exception(e: &mut Engine, spec: u32) -> bool {
    let mut index = 0i32;
    if e.mem.i32(spec) <= 0 {
        return false;
    }
    loop {
        let types = e.mem.u32(spec.wrapping_add(4));
        let type_info = e
            .mem
            .u32((unsigned(index) << 4).wrapping_add(types).wrapping_add(4));
        let equal = typed_call!(
            FAMILY,
            0x00ec_40cc,
            string::type_info_equal(e, type_info, BAD_EXCEPTION_TYPE)
        );
        if low_byte(equal) != 0 {
            return true;
        }
        index += 1;
        if index >= e.mem.i32(spec) {
            return false;
        }
    }
}

/// Whether `IsInExceptionSpec(spec, record)` answers (its low byte).
fn in_exception_spec(e: &mut Engine, spec: u32, record: u32) -> bool {
    let found: u8 = typed_call!(
        FAMILY,
        0x00ec_e581,
        super::misc6::is_in_exception_spec(e, spec, record)
    );
    found != 0
}

// Typed from 00eceb54
/// `FindHandler` (cdecl: record, registration node, context, dispatcher context, function
/// information, recursive (a byte), catch depth, marker node). The node's state ([`node_state`])
/// below -1 or not below the highest state calls `_inconsistency`.
///
/// A C++ rethrow (no throw information) with no current exception in the thread's data ends the
/// search; otherwise the current exception and context stand for the record and context
/// (`_ValidateRead` of it failing, and it being a rethrow too, call `_inconsistency`). With a
/// current exception specification (then cleared) the exception must be in it
/// (`IsInExceptionSpec`); otherwise, unless the specification names `std::bad_exception` (none
/// calls `terminate`), the exception is destroyed and a `std::bad_exception("bad exception")`
/// thrown in its place.
///
/// For a C++ throw, the try blocks `_GetRangeOfTrysToCheck` gives that hold the state have their
/// handlers matched (`___TypeMatch`) against the thrown object's catchable types; a match is taken
/// (`CatchIt`) and the search goes on with the next try block. Then a recursive search destroys the
/// exception. With nothing found, a function information of magic 0x19930521 or above with an
/// exception specification that does not allow the exception makes the record and context the
/// thread's current ones, unwinds the frames above and this one to -1, and calls the unexpected
/// call `00ece5fc`, which does not return.
///
/// Any other exception, in a function with try blocks, goes to `FindHandlerForForeignException`, or
/// to `terminate` and the `std::bad_exception` throw when the search is recursive. Last, a current
/// exception specification left in the thread's data calls `_inconsistency`.
#[allow(clippy::too_many_arguments)]
pub fn find_handler(
    e: &mut Engine,
    record: u32,
    node: u32,
    context: u32,
    dispatcher: u32,
    info: u32,
    recursive: u32,
    depth: u32,
    marker: u32,
) {
    e.with_stack(0x2c, |e, frame| {
        let exception = frame.addr();
        let end_at = exception.wrapping_add(0x10);
        let start_at = exception.wrapping_add(0x1c);
        let mut record = record;
        let mut context = context;
        let mut found = false;
        let max = e.mem.i32(info.wrapping_add(4));
        let state = node_state(e, node, info);
        if state < -1 || state >= max {
            typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        }
        let recursive = low_byte(recursive) != 0;
        if is_cxx_throw(e, record) && e.mem.u32(record.wrapping_add(0x1c)) == 0 {
            let data = ptd(e);
            if e.mem.u32(data.wrapping_add(PTD_CUR_EXCEPTION)) == 0 {
                return;
            }
            let data = ptd(e);
            record = e.mem.u32(data.wrapping_add(PTD_CUR_EXCEPTION));
            let data = ptd(e);
            context = e.mem.u32(data.wrapping_add(PTD_CUR_CONTEXT));
            if !valid(e, record) {
                typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
            }
            if is_cxx_throw(e, record) && e.mem.u32(record.wrapping_add(0x1c)) == 0 {
                typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
            }
            let data = ptd(e);
            if e.mem.u32(data.wrapping_add(PTD_CUR_EXC_SPEC)) != 0 {
                let data = ptd(e);
                let spec = e.mem.u32(data.wrapping_add(PTD_CUR_EXC_SPEC));
                let data = ptd(e);
                e.mem.set_u32(data.wrapping_add(PTD_CUR_EXC_SPEC), 0);
                if !in_exception_spec(e, spec, record) {
                    if !names_bad_exception(e, spec) {
                        typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
                    }
                    throw_bad_exception(e, record, exception);
                }
            }
        }
        if is_cxx_throw(e, record) {
            if e.mem.u32(info.wrapping_add(0xc)) != 0 {
                let mut entry = e
                    .call(
                        GET_RANGE_OF_TRYS_TO_CHECK,
                        &args![info, depth, state, start_at, end_at],
                    )
                    .u32();
                while e.mem.u32(start_at) < e.mem.u32(end_at) {
                    if e.mem.i32(entry) <= state && state <= e.mem.i32(entry.wrapping_add(4)) {
                        let mut handler = e.mem.u32(entry.wrapping_add(0x10));
                        let mut catches = e.mem.i32(entry.wrapping_add(0xc));
                        'handlers: while catches > 0 {
                            let throw_info = e.mem.u32(record.wrapping_add(0x1c));
                            let array = e.mem.u32(throw_info.wrapping_add(0xc));
                            let mut slot = array.wrapping_add(4);
                            let mut left = e.mem.i32(array);
                            while left > 0 {
                                let catchable = e.mem.u32(slot);
                                let throw_info = e.mem.u32(record.wrapping_add(0x1c));
                                let matched: u32 = typed_call!(
                                    FAMILY,
                                    0x00ec_e322,
                                    super::misc6::type_match(e, handler, catchable, throw_info)
                                );
                                if matched != 0 {
                                    found = true;
                                    typed_call!(
                                        FAMILY,
                                        0x00ec_e9f2,
                                        catch_it(
                                            e, node, handler, entry, record, context, dispatcher,
                                            info, catchable, depth, marker
                                        )
                                    );
                                    break 'handlers;
                                }
                                left -= 1;
                                slot = slot.wrapping_add(4);
                            }
                            catches -= 1;
                            handler = handler.wrapping_add(0x10);
                        }
                    }
                    let start = e.mem.u32(start_at).wrapping_add(1);
                    e.mem.set_u32(start_at, start);
                    entry = entry.wrapping_add(0x14);
                }
            }
            if recursive {
                typed_call!(
                    FAMILY,
                    0x00ec_e4f0,
                    super::misc6::destruct_exception_object(e, record, 1u32)
                );
            }
            if !found && e.mem.u32(info) & 0x1fff_ffff >= MAGIC_2 {
                let spec = e.mem.u32(info.wrapping_add(0x1c));
                if spec != 0 && !in_exception_spec(e, spec, record) {
                    ptd(e);
                    ptd(e);
                    let data = ptd(e);
                    e.mem.set_u32(data.wrapping_add(PTD_CUR_EXCEPTION), record);
                    let data = ptd(e);
                    e.mem.set_u32(data.wrapping_add(PTD_CUR_CONTEXT), context);
                    let frame = if marker != 0 { marker } else { node };
                    e.call(UNWIND_NESTED_FRAMES, &args![frame, record]);
                    typed_call!(
                        FAMILY,
                        0x00ec_e3ca,
                        frame_unwind_to_state(e, node, dispatcher, info, -1i32)
                    );
                    let spec = e.mem.u32(info.wrapping_add(0x1c));
                    typed_call!(FAMILY, 0x00ec_e5fc, call_unexpected(e, spec));
                    panic!("00eceb54: the unexpected call 00ece5fc returned");
                }
            }
        } else if e.mem.u32(info.wrapping_add(0xc)) != 0 {
            if recursive {
                typed_call!(FAMILY, 0x00ed_14b4, super::misc4::terminate(e));
                throw_bad_exception(e, record, exception);
            }
            typed_call!(
                FAMILY,
                0x00ec_ea60,
                find_handler_for_foreign_exception(
                    e, record, node, context, dispatcher, info, state, depth, marker
                )
            );
        }
        let data = ptd(e);
        if e.mem.u32(data.wrapping_add(PTD_CUR_EXC_SPEC)) != 0 {
            typed_call!(FAMILY, 0x00ed_1500, super::misc4::inconsistency(e));
        }
    });
}

/// `FindHandler`'s `00ecec95`: `__DestructExceptionObject(record, 1)`, a `std::bad_exception` from
/// `"bad exception"` in the frame and `_CxxThrowException` of it, which does not return (the run
/// stops if it does).
fn throw_bad_exception(e: &mut Engine, record: u32, exception: u32) {
    typed_call!(
        FAMILY,
        0x00ec_e4f0,
        super::misc6::destruct_exception_object(e, record, 1u32)
    );
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_e2d2,
        super::misc4::bad_exception_from_text(e, exception, BAD_EXCEPTION_TEXT)
    );
    e.call(
        CXX_THROW_EXCEPTION,
        &args![exception, BAD_EXCEPTION_THROW_INFO],
    );
    panic!("00eceb54: _CxxThrowException returned (std::bad_exception)");
}

// Typed from 00eceeb8
/// `___InternalCxxFrameHandler` (cdecl: record, registration node, context, dispatcher context,
/// function information, nesting level, marker node, recursive). Answers 1
/// (`ExceptionContinueSearch`) at once for an exception other than C++ and 0x80000026 when the
/// thread is not rethrowing, the function information's magic (low 29 bits) is 0x19930522 or above
/// and its flags have bit 0 (synchronous exceptions only). While unwinding (the record's flags & 0x66)
/// a function with states at nesting 0 is unwound to -1 (`___FrameUnwindToState`), answering 1.
/// Otherwise a function with no try blocks answers 1 unless its magic is 0x19930521 or above with
/// an exception specification. A C++ exception with at least three parameters and a magic above
/// 0x19930522 whose throw information names a forward-compatibility handler gets that handler's
/// answer (the recursive flag as a zero-extended byte); anything else goes to `FindHandler` and
/// answers 1.
#[allow(clippy::too_many_arguments)]
pub fn internal_cxx_frame_handler(
    e: &mut Engine,
    record: u32,
    node: u32,
    context: u32,
    dispatcher: u32,
    info: u32,
    nesting: u32,
    marker: u32,
    recursive: u32,
) -> u32 {
    let data = ptd(e);
    let rethrow = e.mem.u32(data.wrapping_add(PTD_RETHROW));
    let code = e.mem.u32(record);
    if rethrow == 0
        && code != CXX_EXCEPTION
        && code != UNWIND_CONSOLIDATE
        && e.mem.u32(info) & 0x1fff_ffff >= MAGIC_3
        && e.mem.u8(info.wrapping_add(0x20)) & 1 != 0
    {
        return 1;
    }
    if e.mem.u8(record.wrapping_add(4)) & 0x66 != 0 {
        if e.mem.u32(info.wrapping_add(4)) != 0 && nesting == 0 {
            typed_call!(
                FAMILY,
                0x00ec_e3ca,
                frame_unwind_to_state(e, node, dispatcher, info, -1i32)
            );
        }
        return 1;
    }
    if e.mem.u32(info.wrapping_add(0xc)) == 0
        && (e.mem.u32(info) & 0x1fff_ffff < MAGIC_2 || e.mem.u32(info.wrapping_add(0x1c)) == 0)
    {
        return 1;
    }
    if e.mem.u32(record) == CXX_EXCEPTION
        && e.mem.u32(record.wrapping_add(0x10)) >= 3
        && e.mem.u32(record.wrapping_add(0x14)) > MAGIC_3
    {
        let throw_info = e.mem.u32(record.wrapping_add(0x1c));
        let forward = e.mem.u32(throw_info.wrapping_add(8));
        if forward != 0 {
            let flag = u32::from(low_byte(recursive));
            return e
                .call(
                    forward,
                    &args![record, node, context, dispatcher, info, nesting, marker, flag],
                )
                .u32();
        }
    }
    typed_call!(
        FAMILY,
        0x00ec_eb54,
        find_handler(e, record, node, context, dispatcher, info, recursive, nesting, marker)
    );
    1
}

// Typed from 00edf49f
/// `_CallDestructExceptionObject` (cdecl: record, throw flag): for a C++ exception, when the
/// pointer at `010f20a0` (`__DestructExceptionObject`) is set and lies in a read-only part of the
/// image (`_IsNonwritableInCurrentImage`), it is called with the two words.
pub fn call_destruct_exception_object(e: &mut Engine, record: u32, flag: u32) {
    if e.mem.u32(record) != CXX_EXCEPTION || e.mem.u32(DESTRUCT_POINTER) == 0 {
        return;
    }
    let nonwritable = typed_call!(
        FAMILY,
        0x00ed_dcc0,
        glue::is_nonwritable_in_current_image(e, DESTRUCT_POINTER)
    );
    if nonwritable == 0 {
        return;
    }
    let destruct = e.mem.u32(DESTRUCT_POINTER);
    e.call(destruct, &args![record, flag]);
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_5f70, array_unwind(u32, u32, i32, u32)),
        entry!(0x00ec_5f93, array_unwind_filter(u32) -> u32),
        entry!(0x00ec_e381, frame_unwind_filter(u32) -> u32),
        entry!(0x00ec_e3ca, frame_unwind_to_state(u32, u32, u32, i32)),
        entry!(0x00ec_e5fc, call_unexpected(u32)),
        entry!(0x00ec_e62d, call_unexpected_catch(u32)),
        entry!(
            0x00ec_e645,
            call_catch_block(u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_e6de, call_catch_block_rethrown(u32) -> u32),
        entry!(
            0x00ec_e76b,
            call_catch_block_finally(u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00ec_e7e1, build_catch_object_helper(u32, u32, u32, u32) -> u32),
        entry!(0x00ec_e960, build_catch_object(u32, u32, u32, u32)),
        entry!(
            0x00ec_e9f2,
            catch_it(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ec_ea60,
            find_handler_for_foreign_exception(u32, u32, u32, u32, u32, i32, u32, u32)
        ),
        entry!(
            0x00ec_eb54,
            find_handler(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ec_eeb8,
            internal_cxx_frame_handler(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ed_f49f, call_destruct_exception_object(u32, u32)),
    ]
}
