//! `BSMain/bsbound.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `00a7b3b0` (named `NiExtraData::LinkObject` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00a7_b3b0;

// Typed from 00c54e70
/// Unnamed in the engine map: the `BSBound` vtable word 010c2bb4, right after
/// `BSBound::LoadBinary` (010c2bb0). Forwards `this` and the stream to `00a7b3b0`
/// (`NiExtraData::LinkObject`). Returns nothing: Xbox PDB
/// `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream` reference
/// as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c54e70(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

// Typed from 00c55320
/// Answers the constant address 012031e8 without reading the receiver. The map names this body `BSBound::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c55320(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_31e8
}

/// `NiExtraData::LoadBinary` (`00a7b4a0`, engine map; thiscall, `RET 4`: the stream).
const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;
/// `00a59be0` (named `NiColor::LoadBinary` in the engine map; thiscall on three floats,
/// `RET 4`: the stream).
const THREE_FLOATS_LOAD_BINARY: u32 = 0x00a5_9be0;
/// `NiNew` allocation (`00aa13e0`, cdecl: size).
const NI_NEW: u32 = 0x00aa_13e0;
/// The `NiExtraData` constructor taking a name (`00a7b440`, thiscall, `RET 4`).
const EXTRA_DATA_CONSTRUCTOR: u32 = 0x00a7_b440;
/// The name setter `00a5b950` (unit `NiMain/niobjectnet`; thiscall, `RET 4`).
const SET_NAME: u32 = 0x00a5_b950;
/// The word whose address `BSBound::CreateObject` passes to `00a5b950`.
const CREATED_NAME: u32 = 0x011f_49e0;
/// `NiExtraData` destructor body (`00a7b300`, thiscall).
const EXTRA_DATA_DESTRUCTOR: u32 = 0x00a7_b300;
/// `NiDelete` of a sized block (`00aa1460`, cdecl: the block, its size).
const NI_DELETE: u32 = 0x00aa_1460;
/// `NiObjectNET::GetExtraData` (`00a5bdd0`, engine map; thiscall, `RET 4`: the name).
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// `BSBound` vtable (RTTI).
const VTABLE_BS_BOUND: u32 = 0x010c_2b64;
/// `BSBound::ms_RTTI` (the address `00c55320` returns).
const BS_BOUND_RTTI: u32 = 0x0120_31e8;
/// The global holding `BSBound`'s extra-data name (an allocated `NiFixedString`).
const BS_BOUND_NAME: u32 = 0x0120_31e4;
/// `"BBX"`.
const BS_BOUND_NAME_TEXT: u32 = 0x010c_2c00;
/// The three words every new bound's center and extents start from.
const ZERO_POINT: u32 = 0x011f_426c;
/// The `MemoryManager` singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager` allocation (`00aa3e40`, thiscall on the singleton: size).
const ALLOCATE: u32 = 0x00aa_3e40;
/// `MemoryManager` deallocation (`00aa4060`, thiscall on the singleton: the block).
const DEALLOCATE: u32 = 0x00aa_4060;
/// The `NiFixedString` maker (`00a5b690`, cdecl: the text; returns the handle).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
/// The empty `NiFixedString` handle.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
/// `InterlockedDecrement` import slot (`kernel32`, stdcall: address of the count).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00c54e30
/// `BSBound::LoadBinary` (engine map): the `NiExtraData` part (`00a7b4a0`), then the center
/// (+0xc) and the extents (+0x18), three floats each (`00a59be0`).
pub fn bs_bound_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(EXTRA_DATA_LOAD_BINARY, &args![base, stream]);
    e.call(THREE_FLOATS_LOAD_BINARY, &args![base + 0xc, stream]);
    e.call(THREE_FLOATS_LOAD_BINARY, &args![base + 0x18, stream]);
}

// Typed from 00c55010
// Translation incomplete: 00c55010 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5ff, state variable) is not translated
/// The `BSBound` factory (no arguments): a 0x24-byte `NiNew` block constructed as an
/// `NiExtraData` named by the `BSBound` name global (`00a7b440`), the `BSBound` vtable, and
/// the center (+0xc) and extents (+0x18) copied as words from `011f426c`; null when the
/// allocation fails. Then `00a5b950` runs on the result (also when it is null) with
/// `011f49e0`. Returns the result.
pub fn fn_00c55010(e: &mut Engine) -> u32 {
    let block = e.call(NI_NEW, &args![0x24u32]).u32();
    let object = if block == 0 {
        0
    } else {
        let name = e.global::<u32>(BS_BOUND_NAME);
        e.call(EXTRA_DATA_CONSTRUCTOR, &args![block, name]);
        e.mem.set_u32(block, VTABLE_BS_BOUND);
        for start in [0x0cu32, 0x18] {
            for i in 0..3u32 {
                let word = e.mem.u32(ZERO_POINT + 4 * i);
                e.mem.set_u32(block + start + 4 * i, word);
            }
        }
        block
    };
    e.call(SET_NAME, &args![object, CREATED_NAME]);
    object
}

// Typed from 00c55170
/// The object's `BSBound` extra data: null for a null object; otherwise the extra data named
/// by the `BSBound` name global (`NiObjectNET::GetExtraData`), kept only when its RTTI chain
/// (the virtual at +8, then each record's parent at +4) reaches `BSBound`'s (`012031e8`).
pub fn fn_00c55170(e: &mut Engine, object: Ptr) -> u32 {
    if object.addr() == 0 {
        return 0;
    }
    let name = e.global::<u32>(BS_BOUND_NAME);
    let data = e.call(GET_EXTRA_DATA, &args![object, name]).u32();
    if data == 0 {
        return 0;
    }
    let mut rtti = e.vcall(data, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == BS_BOUND_RTTI {
            return data;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    0
}

// Typed from 00c55200
// Translation incomplete: 00c55200 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f625, state variable) is not translated
/// The start-up initializer of the `BSBound` name: a 4-byte `NiFixedString` from the memory
/// manager set to `"BBX"` (`00a5b690`); the compiler kept a test of the constant text's
/// address (`MOV EAX,imm; TEST; JNZ`), so the branch that stores the empty string
/// (`0109b220`) never runs (translated anyway). The string (or null when the allocation
/// failed) goes to `012031e4`.
pub fn fn_00c55200(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    let stored = if block == 0 {
        0
    } else {
        let text = std::hint::black_box(BS_BOUND_NAME_TEXT);
        let handle = if text != 0 {
            e.call(FIXED_STRING_CREATE, &args![BS_BOUND_NAME_TEXT])
                .u32()
        } else {
            e.global::<u32>(FIXED_STRING_EMPTY)
        };
        e.mem.set_u32(block, handle);
        block
    };
    e.set_global::<u32>(BS_BOUND_NAME, stored);
}

// Typed from 00c552a0
/// Its `atexit` destructor: when the name exists, releases its handle (unless it is the
/// empty string `0109b220`: `InterlockedDecrement` of the count 8 bytes before the text),
/// frees the 4 bytes through the memory manager (behind a folded `1 & 1` test, always true),
/// and clears the global.
pub fn fn_00c552a0(e: &mut Engine) {
    let string = e.global::<u32>(BS_BOUND_NAME);
    if string != 0 {
        let handle = e.mem.u32(string);
        if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
        if std::hint::black_box(1u32) & 1 != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, string]);
        }
    }
    e.set_global::<u32>(BS_BOUND_NAME, 0);
}

// Typed from 00c55330
/// `BSBound`'s scalar deleting destructor (engine map; the decompiler's library match is a
/// folded body): the `NiExtraData` destructor (`00a7b300`), then, for bit 0 of `flags`,
/// `00aa1460(this, 0x24)`. Returns `this`.
pub fn bs_bound_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(EXTRA_DATA_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(NI_DELETE, &args![this, 0x24u32]);
    }
    this
}

/// `NiExtraData::RegisterStreamables` (`00a7b290`), `SaveBinary`
/// (`00a7b2c0`), `IsEqual` (`00a7b3d0`) and `GetViewerStrings` (`00a7b580`):
/// `thiscall`, one word each.
const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
const EXTRA_DATA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
/// `NiColor::SaveBinary` (`00a69780`, `thiscall` on three floats, the
/// stream) and `NiPoint3::GetViewerString` (`00a59af0`, `thiscall` on the
/// point, the name).
const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
/// `NiGetViewerString` (`00a7d330`, `cdecl`, the class name) and the
/// viewer-string array's `Add` (`0096a610`, `thiscall` on the array, the
/// string's address).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_ADD: u32 = 0x0096_a610;
/// `Center` (+0xC) and `Extents` (+0x18), `NiPoint3`s (Xbox PDB), and the
/// names "Center" (`010c1040`) and "Extents" (`010c2bf8`).
const CENTER: u32 = 0x0c;
const EXTENTS: u32 = 0x18;
const CENTER_NAME: u32 = 0x010c_1040;
const EXTENTS_NAME: u32 = 0x010c_2bf8;

// Typed from 00c54e90
/// `BSBound::RegisterStreamables` (Xbox PDB): `NiExtraData`'s
/// (`00a7b290`); the answer in EAX is 0 when that answered nonzero in AL
/// and 1 otherwise (`NEG`, `SBB`, `ADD 1`, as the exe computes it).
pub fn bs_bound_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let registered = e
        .call(EXTRA_DATA_REGISTER_STREAMABLES, &args![this, stream])
        .u8();
    u32::from(registered == 0)
}

// Typed from 00c54ec0
/// `BSBound::SaveBinary` (Xbox PDB): `NiExtraData`'s (`00a7b2c0`), then the
/// centre and the extents (`NiColor::SaveBinary` on each).
pub fn bs_bound_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(EXTRA_DATA_SAVE_BINARY, &args![this, stream]);
    e.call(
        THREE_FLOATS_SAVE_BINARY,
        &args![this.addr() + CENTER, stream],
    );
    e.call(
        THREE_FLOATS_SAVE_BINARY,
        &args![this.addr() + EXTENTS, stream],
    );
}

// Typed from 00c54f00
/// `BSBound::IsEqual` (Xbox PDB): `NiExtraData`'s (`00a7b3d0`, AL); when
/// that holds, the centres and the extents compared component by component
/// (`FUCOMPP`: a NaN is unequal), both pairs evaluated, their results
/// combined with `AND`.
pub fn bs_bound_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    let base = e.call(EXTRA_DATA_IS_EQUAL, &args![this, other]).u8();
    if base == 0 {
        return base;
    }
    let same = |e: &Engine, off: u32| {
        (0..3).all(|i| {
            let mine = e.mem.f32(this.addr() + off + 4 * i);
            let theirs = e.mem.f32(other.addr() + off + 4 * i);
            mine == theirs
        })
    };
    let centers = u8::from(same(e, CENTER));
    let extents = u8::from(same(e, EXTENTS));
    centers & extents
}

// Typed from 00c550f0
/// `BSBound::GetViewerStrings` (Xbox PDB): `NiExtraData`'s (`00a7b580`),
/// then the class name, "Center" with the centre and "Extents" with the
/// extents (`NiPoint3::GetViewerString`), each added through `0096a610`
/// with the address of its own local.
pub fn bs_bound_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(EXTRA_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    let add = |e: &mut Engine, text: u32| {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), text);
            e.call(STRINGS_ADD, &args![strings, slot]);
        });
    };
    let class_name = e.global::<u32>(BS_BOUND_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add(e, text);
    let text = e
        .call(
            POINT_GET_VIEWER_STRING,
            &args![this.addr() + CENTER, CENTER_NAME],
        )
        .u32();
    add(e, text);
    let text = e
        .call(
            POINT_GET_VIEWER_STRING,
            &args![this.addr() + EXTENTS, EXTENTS_NAME],
        )
        .u32();
    add(e, text);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c5_4e90, bs_bound_register_streamables(Ptr, Ptr)-> u32),
        entry!(0x00c5_4ec0, bs_bound_save_binary(Ptr, Ptr)),
        entry!(0x00c5_4f00, bs_bound_is_equal(Ptr, Ptr)-> u8),
        entry!(0x00c5_50f0, bs_bound_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c5_5320, fn_00c55320(Ptr)-> u32),
        entry!(0x00c5_4e70, fn_00c54e70(Ptr, Ptr)),
        entry!(0x00c5_4e30, bs_bound_load_binary(Ptr, Ptr)),
        entry!(0x00c5_5010, fn_00c55010()-> u32),
        entry!(0x00c5_5170, fn_00c55170(Ptr)-> u32),
        entry!(0x00c5_5200, fn_00c55200()),
        entry!(0x00c5_52a0, fn_00c552a0()),
        entry!(0x00c5_5330, bs_bound_scalar_deleting_destructor(Ptr, u32)-> Ptr),
    ]
}
