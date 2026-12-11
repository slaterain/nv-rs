//! `BSMain/bspsysstripupdatemodifier.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00c31650` (named `NiPSysModifier::LinkObject` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00c3_1650;

// Typed from 00c5ff90
/// Unnamed in the engine map: vtable word 010c3314 of the table whose `CreateClone` is
/// `BSPSysStripUpdateModifier::CreateClone` (010c330c), the slot after `LoadBinary`
/// (010c3310). Forwards `this` and the stream to `00c31650` (`NiPSysModifier::LinkObject`).
/// Returns nothing: Xbox PDB `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is
/// the `NiStream` reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c5ff90(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

/// `00c31670` (named `NiPSysModifier::RegisterStreamables` in the engine map): the base
/// body the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const REGISTER_STREAMABLES_BASE: u32 = 0x00c3_1670;

// Typed from 00c5ffb0
/// Unnamed in the engine map: vtable word 010c3318 of the `BSPSysStripUpdateModifier` table,
/// after the `LinkObject` word 010c3314. Forwards `this` and the stream to `00c31670`
/// (`NiPSysModifier::RegisterStreamables`). Returns the `bool` in `AL`: Xbox PDB
/// `?RegisterStreamables@NiObject@@UAA_NAAVNiStream@@@Z` returns `_N`; `stream` is the
/// `NiStream` reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c5ffb0(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    e.call(REGISTER_STREAMABLES_BASE, &args![this, stream]).u8()
}

// Typed from 00c600f0
/// Answers the constant address 01204388 without reading the receiver. The map names this body `BSPSysStripUpdateModifier::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c600f0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4388
}

/// `BSPSysStripUpdateModifier` (Xbox PDB, 0x1C bytes): vtable `010c32c4`;
/// `fUpdateDeltaTime` (`f32`) at +0x18.
const VTABLE: u32 = 0x010c_32c4;
const MODIFIER_SIZE: u32 = 0x1c;
const UPDATE_DELTA_TIME: u32 = 0x18;
/// `NiPSysModifier`'s constructor (`00c31720`), destructor (`00c31750`), member copy
/// (`00c31780`, `(destination, cloning)`), `LoadBinary` (`00c318b0`), `SaveBinary`
/// (`00c31950`), `IsEqual` (`00c31830`) and `GetViewerStrings` (`00c319e0`), `thiscall`.
const MODIFIER_CONSTRUCT: u32 = 0x00c3_1720;
const MODIFIER_DESTRUCT: u32 = 0x00c3_1750;
const MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
const MODIFIER_LOAD_BINARY: u32 = 0x00c3_18b0;
const MODIFIER_SAVE_BINARY: u32 = 0x00c3_1950;
const MODIFIER_IS_EQUAL: u32 = 0x00c3_1830;
const MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_19e0;
/// `BSStripPSysData::InitializePoint` (`00c25d40`, `thiscall`, `(index)`), the point's
/// time `00c25de0` (`thiscall`, `(index)`, a float in `ST0`) and its update `00c26120`
/// (`thiscall`, `(index, time)`).
const STRIP_DATA_INITIALIZE_POINT: u32 = 0x00c2_5d40;
const STRIP_DATA_POINT_TIME: u32 = 0x00c2_5de0;
const STRIP_DATA_UPDATE_POINT: u32 = 0x00c2_6120;
/// `00aa13e0` (`cdecl`, one word): the Ni allocator; `00aa1460` (`cdecl`, `(block,
/// size)`): the sized delete.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
/// The stream word read (`00a26df0`) and `NiStreamSaveBinary<float>` (`00a3da50`), both
/// `cdecl`, `(stream, &word)`.
const STREAM_READ_WORD: u32 = 0x00a2_6df0;
const STREAM_SAVE_WORD: u32 = 0x00a3_da50;
/// `NiGetViewerString` (`00a7d330`, `(name)`), its `(label, float)` form `00a7d550` and the
/// viewer-string array's add (`0096a610`, `thiscall`, `(&string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The class's `ms_RTTI` (its first word is the class name) and `"fUpdateDeltaTime"`.
const RTTI: u32 = 0x0120_4388;
const UPDATE_DELTA_TIME_LABEL: u32 = 0x010c_3368;

// Typed from 00c5fd30
/// Unnamed in the engine map: the `BSPSysStripUpdateModifier` constructor.
/// `NiPSysModifier`'s constructor (`00c31720`) and the vtable. Returns `this`.
pub fn fn_00c5fd30(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MODIFIER_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00c5fd50
/// `BSPSysStripUpdateModifier::~BSPSysStripUpdateModifier` (Xbox PDB, engine map): the
/// vtable, then `NiPSysModifier`'s destructor.
pub fn bs_psys_strip_update_modifier_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(MODIFIER_DESTRUCT, &args![this]);
}

// Typed from 00c5fd70
/// `BSPSysStripUpdateModifier::Initialize` (Xbox PDB, engine map; `(data, index)`):
/// `BSStripPSysData::InitializePoint(index)` on `data` (the 16-bit index).
pub fn bs_psys_strip_update_modifier_initialize(e: &mut Engine, _this: Ptr, data: u32, index: u16) {
    e.call(STRIP_DATA_INITIALIZE_POINT, &args![data, u32::from(index)]);
}

// Typed from 00c5fda0
/// `BSPSysStripUpdateModifier::Update` (Xbox PDB, engine map; `(time, data)`): for each of
/// the strip data's points (count, 16 bits, at +0x50), `time` minus the point's time
/// (`00c25de0`, x87 `FSUBR`, stored as a `float`) is compared with `fUpdateDeltaTime`; when
/// the delta time is below it (ordered), the point is updated (`00c26120` with the index
/// and `time`). The code also steps a pointer through the points (+0x70, 0x1C each) that
/// nothing reads.
pub fn bs_psys_strip_update_modifier_update(e: &mut Engine, this: Ptr, time: f32, data: u32) {
    let count = e.mem.u16(data.wrapping_add(0x50));
    let mut point = e.mem.u32(data.wrapping_add(0x70));
    let mut index = 0u16;
    while index < count {
        let point_time = e
            .call(STRIP_DATA_POINT_TIME, &args![data, u32::from(index)])
            .f64();
        let passed = store_float(rounded(x87_m32(time.to_bits()) - point_time));
        let passed = x87_load32(passed);
        let delta = x87_load32(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
        if delta < passed {
            e.call(
                STRIP_DATA_UPDATE_POINT,
                &args![data, u32::from(index), x87_quiet_bits(time.to_bits())],
            );
        }
        index = index.wrapping_add(1);
        point = point.wrapping_add(0x1c);
    }
    let _ = point;
}

// Typed from 00c5fe30
// Translation incomplete: 00c5fe30 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2ffc2, state variable) is not translated
/// `BSPSysStripUpdateModifier::CreateClone` (Xbox PDB, engine map): allocates 0x1C bytes,
/// constructs a modifier in it when that succeeds, copies the members into it (`00c5fec0`;
/// into address 0 when the allocation failed) and returns it.
pub fn bs_psys_strip_update_modifier_create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![MODIFIER_SIZE]).u32();
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c5_fd30, fn_00c5fd30(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c5_fec0, fn_00c5fec0(e, this, clone, cloning));
    clone
}

// Typed from 00c5fec0
/// Unnamed in the engine map (`thiscall`, `(destination, cloning)`, the member copy):
/// `NiPSysModifier`'s member copy only (`fUpdateDeltaTime` is not copied).
pub fn fn_00c5fec0(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(MODIFIER_COPY_MEMBERS, &args![this, destination, cloning]);
}

// Typed from 00c5fee0
// Translation incomplete: 00c5fee0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2ffec, state variable) is not translated
/// Unnamed in the engine map (the `BSPSysStripUpdateModifier` loader `BSStream::InitLoaders`
/// registers, no arguments): allocates 0x1C bytes and constructs a modifier in it when that
/// succeeds. Returns it, or 0.
pub fn fn_00c5fee0(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![MODIFIER_SIZE]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c5_fd30, fn_00c5fd30(e, Ptr::new(block)))
}

// Typed from 00c5ff60
/// Unnamed in the engine map (the vtable's `LoadBinary` place): `NiPSysModifier::LoadBinary`,
/// then `fUpdateDeltaTime` (4 bytes through `00a26df0`).
pub fn fn_00c5ff60(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(MODIFIER_LOAD_BINARY, &args![this, stream]);
    e.call(
        STREAM_READ_WORD,
        &args![stream, this.addr().wrapping_add(UPDATE_DELTA_TIME)],
    );
}

// Typed from 00c5ffd0
/// Unnamed in the engine map (the vtable's `SaveBinary` place): `NiPSysModifier::SaveBinary`,
/// then `fUpdateDeltaTime` (`NiStreamSaveBinary<float>`).
pub fn fn_00c5ffd0(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(MODIFIER_SAVE_BINARY, &args![this, stream]);
    e.call(
        STREAM_SAVE_WORD,
        &args![stream, this.addr().wrapping_add(UPDATE_DELTA_TIME)],
    );
}

// Typed from 00c60000
/// `BSPSysStripUpdateModifier::IsEqual` (Xbox PDB, engine map): `NiPSysModifier::IsEqual`,
/// and when that holds, whether the two `fUpdateDeltaTime` compare equal (x87 `FUCOMPP`:
/// unordered is not equal).
pub fn bs_psys_strip_update_modifier_is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if e.call(MODIFIER_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    let theirs = x87_load32(e.mem.u32(other.wrapping_add(UPDATE_DELTA_TIME)));
    let mine = x87_load32(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
    mine == theirs
}

// Typed from 00c60050
/// `BSPSysStripUpdateModifier::GetViewerStrings` (Xbox PDB, engine map):
/// `NiPSysModifier::GetViewerStrings`, the class name, then `"fUpdateDeltaTime"` with its
/// value (the float copied through the x87 stack), each added to the list.
pub fn bs_psys_strip_update_modifier_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(MODIFIER_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(8, |e, slots| {
        let name = e.global::<u32>(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
        let slot = slots.addr().wrapping_add(4);
        e.mem.set_u32(slot, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        let delta = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_FLOAT,
                &args![UPDATE_DELTA_TIME_LABEL, delta],
            )
            .u32();
        e.mem.set_u32(slots.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slots]);
    });
}

// Typed from 00c600c0
/// `BSPSysStripUpdateModifier::scalar deleting destructor` (Xbox PDB, engine map): the
/// destructor (`00c5fd50`) and the sized delete of 0x1C bytes with bit 0 of `flags`.
/// Returns `this`.
pub fn bs_psys_strip_update_modifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c5_fd50,
        bs_psys_strip_update_modifier_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, MODIFIER_SIZE]);
    }
    this
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c5_fd30, fn_00c5fd30(Ptr)-> Ptr),
        entry!(0x00c5_fd50, bs_psys_strip_update_modifier_destructor(Ptr)),
        entry!(
            0x00c5_fd70,
            bs_psys_strip_update_modifier_initialize(Ptr, u32, u16)
        ),
        entry!(
            0x00c5_fda0,
            bs_psys_strip_update_modifier_update(Ptr, f32, u32)
        ),
        entry!(0x00c5_fe30, bs_psys_strip_update_modifier_create_clone(Ptr, u32)-> Ptr),
        entry!(0x00c5_fec0, fn_00c5fec0(Ptr, Ptr, u32)),
        entry!(0x00c5_fee0, fn_00c5fee0()-> Ptr),
        entry!(0x00c5_ff60, fn_00c5ff60(Ptr, Ptr)),
        entry!(0x00c5_ffd0, fn_00c5ffd0(Ptr, Ptr)),
        entry!(0x00c6_0000, bs_psys_strip_update_modifier_is_equal(Ptr, u32)-> bool),
        entry!(
            0x00c6_0050,
            bs_psys_strip_update_modifier_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_00c0, bs_psys_strip_update_modifier_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c6_00f0, fn_00c600f0(Ptr)-> u32),
        entry!(0x00c5_ff90, fn_00c5ff90(Ptr, Ptr)),
        entry!(0x00c5_ffb0, fn_00c5ffb0(Ptr, Ptr)-> u8),
    ]
}
