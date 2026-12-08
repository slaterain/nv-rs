//! The path interpolator's other half (the Xbox PDB's `NiPathInterpolator` source unit): the key
//! getters, the active-time range and the guaranteed one, cloning and streamable registration, the
//! destructor with its clone and factory, binary load and save, the sequence interpolator, equality,
//! the stale lengths' recompute, the viewer strings and `CalcRefFrame` (the frame at a ratio between
//! two path keys, banked and smoothed).
//!
//! Fields as the code reads them (Xbox PDB): `NiInterpolator`'s last time (+8); the flags (+0xc, bit
//! 0 lengths stale, bit 4 constant speed, bit 5 follow); the last path and percentage indices (+0x10,
//! +0x14); the path data (+0x18, an `NiPosData`) and percentage data (+0x1c, an `NiFloatData`: count
//! +8, keys +0xc, key type +0x10, key size byte +0x14); the partial lengths (+0x20); the total
//! length (+0x24); the maximum bank angle (+0x28), smoothing (+0x2c), follow axis (+0x30), maximum
//! curvature (+0x34) and bank direction (+0x38); the kept rotation (+0x3c, four floats) and position
//! (+0x4c, three); and the path's last time (+0x58).
//!
//! The animation family runs on main and the AI threads, so [`calc_ref_frame`]'s float maths is
//! written once over [`Real`] at the running thread's precision. What stays by address: the base
//! class thunks this class's load, link, save, copy and destructor call, the key types' functions,
//! the allocator's table allocation and free, and the `CalcRefFrame` helpers (the exe's own
//! geometry and matrix functions).

use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, Engine};

/// `NiPathInterpolator`'s vtable (written by its constructor and destructor) and its size.
const VTABLE: u32 = 0x0109_720c;
const OBJECT_SIZE: u32 = 0x5c;
/// The class's fields.
const FLAGS: u32 = 0xc;
const LAST_PATH_INDEX: u32 = 0x10;
const LAST_PERCENT_INDEX: u32 = 0x14;
const PATH_DATA: u32 = 0x18;
const PERCENT_DATA: u32 = 0x1c;
const PARTIAL_LENGTHS: u32 = 0x20;
const TOTAL_LENGTH: u32 = 0x24;
const MAX_BANK_ANGLE: u32 = 0x28;
const SMOOTHING: u32 = 0x2c;
const FOLLOW_AXIS: u32 = 0x30;
const MAX_CURVATURE: u32 = 0x34;
const BANK_DIRECTION: u32 = 0x38;
const ROTATION: u32 = 0x3c;
const POSITION: u32 = 0x4c;
const LAST_TIME: u32 = 0x58;
/// The key data's fields (`NiPosData` and `NiFloatData` share them).
const DATA_COUNT: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_SIZE: u32 = 0x14;
/// `NiPathInterpolator::ms_RTTI` (its first word the class name).
const RTTI: u32 = 0x011f_3e48;
/// The constructor's constants: the identity quaternion (`011f4208`, four floats), the invalid
/// point (`011a9424`, three floats), `-1.0f` (`01012054`) and `-FLT_MAX` (`01015f5c`).
const QUATERNION_IDENTITY: u32 = 0x011f_4208;
const INVALID_POINT: u32 = 0x011a_9424;
const MINUS_ONE: u32 = 0x0101_2054;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
/// `FLT_MAX` (`01097170`) and the doubles `FLT_MAX` (`010231b0`) and `-FLT_MAX` (`010241b0`) the
/// active-time range compares with.
const HIGHEST_FLOAT: u32 = 0x0109_7170;
const RANGE_UNSET_BEGIN: u32 = 0x0102_31b0;
const RANGE_UNSET_END: u32 = 0x0102_41b0;
/// The frame's default rotation matrix (`011a9448`, nine floats), the point its unbanked frame
/// crosses (`011a9484`) and the float `4 / pi` (`01097304`), set on first use.
const REF_FRAME_DEFAULT_MATRIX: u32 = 0x011a_9448;
const REF_FRAME_UP: u32 = 0x011a_9484;
const FOUR_OVER_PI: u32 = 0x0109_7304;
const BANK_SCALE: u32 = 0x011f_3e40;
const BANK_SCALE_GUARD: u32 = 0x011f_3e44;
/// The position keys' curvatures, one function per key type (`011f3d38`).
const POS_KEY_CURVATURES: u32 = 0x011f_3d38;
/// `NiPathInterpolator::CalcRefFrame`'s helpers: the frame vectors and curvature between two
/// position keys (`00a277c0`), `NiPoint3::UnitCross` (`0053d1a0`), a point times a float
/// (`004a3760`), the sum of two points (`00439e90`), a point's unitizing (`004a0c10`), the cross
/// product (`004b3800`), the rotation about an axis (`004168a0`), `NiMatrix3::operator*`
/// (`0043f8d0`) and `_CIatan` (`00ec9050`).
const POS_KEY_FRAME: u32 = 0x00a2_77c0;
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT_SCALE: u32 = 0x004a_3760;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const POINT_CROSS: u32 = 0x004b_3800;
const MATRIX_MAKE_ROTATION: u32 = 0x0041_68a0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const CI_ATAN: u32 = 0x00ec_9050;
/// The base classes' constructors, destructors and methods:
/// `NiKeyBasedInterpolator`'s constructor (`00a3ca10`), destructor body (`00a3ca30`), key at an
/// index (`00a3ca80`), register-streamables (`00aa0ad0`), load (`00aa0ac0`), copy members
/// (`00aa0ab0`), save (`00a95ca0`) and viewer strings (`00a3cbf0`); `NiInterpolator`'s sequence
/// interpolator (`00a57050`) and `NiObject`'s process clone (`00a5d430`) and is-equal
/// (`00c85800`); `NiFloatData`'s guarantee and sequence data (`00a3cc40`, `00a3ce20`); the stream's
/// link-ID read (`00a645b0`) and linked-object get (`00a63430`); the allocator's table allocation
/// and free (`00aa1070`, `00aa10f0`), `operator new` (`00aa13e0`), `memcpy` (`00ec44d0`),
/// `NiGetViewerString` (`00a7d330`) and the viewer-string array's grow and store (`0096ad30`,
/// `0096ae90`).
const KEY_BASED_CONSTRUCTOR: u32 = 0x00a3_ca10;
const KEY_BASED_DESTRUCTOR: u32 = 0x00a3_ca30;
const KEY_BASED_GET_KEY_AT: u32 = 0x00a3_ca80;
const KEY_BASED_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const KEY_BASED_LOAD_BINARY: u32 = 0x00aa_0ac0;
const KEY_BASED_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const KEY_BASED_SAVE_BINARY: u32 = 0x00a9_5ca0;
const KEY_BASED_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
const INTERPOLATOR_GET_SEQUENCE: u32 = 0x00a5_7050;
const OBJECT_PROCESS_CLONE: u32 = 0x00a5_d430;
const OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
const FLOAT_DATA_GUARANTEE_KEYS: u32 = 0x00a3_cc40;
const FLOAT_DATA_GET_SEQUENCE_DATA: u32 = 0x00a3_ce20;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMCPY: u32 = 0x00ec_44d0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The path data's key count (0 without path data).
fn path_key_count(e: &Engine, this: u32) -> u32 {
    let data = e.mem.u32(this.wrapping_add(PATH_DATA));
    if data == 0 {
        0
    } else {
        e.mem.u32(data.wrapping_add(DATA_COUNT))
    }
}

/// The low byte of the flags word (the exe tests its bits through a byte read).
fn flags_byte(e: &Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(FLAGS))
}

/// Releases a counted object (count at +4): when the decrement reaches 0, its virtual slot +4
/// (`DeleteThis`) runs.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// The smart-pointer assignment of a counted object to the word at `slot`: nothing when it is
/// already there; otherwise the old one is released, `new` stored and counted.
fn assign_counted(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

/// Reads `size` bytes from the stream's input (`NiStream::m_pkIstr` +0x24C) into `destination`:
/// the input's read function (`NiBinaryStream::m_pfnRead` +0x08) is called as
/// `function(input, destination, size, &count, 1)` with `count` set to `size`, and the byte count
/// it answers is added to the input's position (+0x04).
fn stream_read(e: &mut Engine, stream: Ptr, destination: u32, size: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(0x24c));
    let function = e.mem.u32(input.wrapping_add(8));
    let done = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), size);
        e.call(function, &args![input, destination, size, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(input.wrapping_add(4));
    e.mem
        .set_u32(input.wrapping_add(4), position.wrapping_add(done));
}

/// Writes `size` bytes from `source` to the stream's output (`NiStream::m_pkOstr` +0x250): its
/// write function (`NiBinaryStream::m_pfnWrite` +0x0C) as `function(output, source, size, &count,
/// 1)` with the count word set to `size`, and the byte count it answers added to the output's
/// position (+0x04).
fn stream_write(e: &mut Engine, stream: Ptr, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(0x250));
    let function = e.mem.u32(output.wrapping_add(0xc));
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(4));
    e.mem
        .set_u32(output.wrapping_add(4), position.wrapping_add(done));
}

/// The data a channel names: 0 the path data, 1 the percentage data, any other none.
fn channel_data(e: &Engine, this: u32, channel: u16) -> u32 {
    match channel {
        0 => e.mem.u32(this.wrapping_add(PATH_DATA)),
        1 => e.mem.u32(this.wrapping_add(PERCENT_DATA)),
        _ => 0,
    }
}

// Typed from 00a3da80
/// `NiPathInterpolator::GetKeyContent` (Xbox PDB; `thiscall`, the channel, `RET 4`; `this` is not
/// read): 1 for channel 0, 0 for channel 1, 6 for any other.
pub fn get_key_content(_e: &mut Engine, _this: Ptr, channel: u16) -> u32 {
    if channel == 0 {
        return 1;
    }
    if channel.wrapping_sub(1) != 0 {
        6
    } else {
        0
    }
}

// Typed from 00a3dac0
/// `NiPosData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at `00a48fb0`,
/// then the sized delete (`00aa1460`, `(this, size)`) of 0x18 bytes when bit 0 of `flags` is set.
/// Answers `this`.
pub fn pos_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a4_8fb0, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x18u32)
        );
    }
    this
}

// Typed from 00a3dae0
/// `NiPathInterpolator::GetKeyCount` (Xbox PDB; `thiscall`, the channel): the key count (+0x08)
/// of the channel's data, 0 without it.
pub fn get_key_count(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = channel_data(e, this.addr(), channel);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_COUNT))
}

// Typed from 00a3db10
/// `NiPathInterpolator::GetKeyType` (Xbox PDB; `thiscall`, the channel): the key type (+0x10) of
/// the channel's data, 0 without it.
pub fn get_key_type(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = channel_data(e, this.addr(), channel);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_TYPE))
}

// Typed from 00a3db40
/// `NiPathInterpolator::GetKeyArray` (Xbox PDB; `thiscall`, the channel): the keys (+0x0C) of the
/// channel's data, 0 without it.
pub fn get_key_array(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = channel_data(e, this.addr(), channel);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_KEYS))
}

// Typed from 00a3db70
/// `NiPathInterpolator::GetKeyStride` (Xbox PDB; `thiscall`, the channel; the answer is the low
/// byte): the key size (+0x14) of the channel's data, 0 without it.
pub fn get_key_stride(e: &mut Engine, this: Ptr, channel: u16) -> u8 {
    let data = channel_data(e, this.addr(), channel);
    if data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(DATA_SIZE))
}

// Typed from 00a3dba0
/// `NiPathInterpolator::GetActiveTimeRange` (Xbox PDB; `thiscall`, the addresses of the begin and
/// end times, `RET 8`): the range starts as (`FLT_MAX`, `-FLT_MAX`); when this interpolator's
/// `GetKeyCount(1)` (its slot +0xE0) is not 0 and the first and last percentage keys
/// (`00a3ca80`, channel 1) both exist, the first key's time lowers the begin and the last key's
/// time raises the end. A range still at (`FLT_MAX`, `-FLT_MAX`) (the doubles at `010231b0`,
/// `010241b0`) becomes (0, 0).
pub fn get_active_time_range(e: &mut Engine, this: Ptr, begin: Ptr, end: Ptr) {
    let (at, begin, end) = (this.addr(), begin.addr(), end.addr());
    e.mem
        .set_u32(begin, x87_quiet_bits(e.mem.u32(HIGHEST_FLOAT)));
    e.mem.set_u32(end, x87_quiet_bits(e.mem.u32(LOWEST_FLOAT)));
    if e.vcall(at, 0xe0, &args![1u32]).u32() != 0 {
        let first = e.call(KEY_BASED_GET_KEY_AT, &args![this, 0u32, 1u32]).u32();
        let count = e.vcall(at, 0xe0, &args![1u32]).u32();
        let last = e
            .call(
                KEY_BASED_GET_KEY_AT,
                &args![this, count.wrapping_sub(1), 1u32],
            )
            .u32();
        if first != 0 && last != 0 {
            if f64::from(f32::from_bits(e.mem.u32(begin)))
                > f64::from(f32::from_bits(e.mem.u32(first)))
            {
                e.mem.set_u32(begin, x87_quiet_bits(e.mem.u32(first)));
            }
            if f64::from(f32::from_bits(e.mem.u32(end)))
                < f64::from(f32::from_bits(e.mem.u32(last)))
            {
                e.mem.set_u32(end, x87_quiet_bits(e.mem.u32(last)));
            }
        }
    }
    let unset_begin = f64::from_bits(e.mem.u64(RANGE_UNSET_BEGIN));
    let unset_end = f64::from_bits(e.mem.u64(RANGE_UNSET_END));
    if f64::from(f32::from_bits(e.mem.u32(begin))) == unset_begin
        && f64::from(f32::from_bits(e.mem.u32(end))) == unset_end
    {
        e.mem.set_u32(begin, x87_store32(0.0));
        e.mem.set_u32(end, x87_store32(0.0));
    }
}

// Typed from 00a3dc50
/// `NiPathInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, (start, end), `RET 8`): with
/// percentage data, its `GuaranteeKeysAtStartAndEnd` (`00a3cc40`) on the two times (copied through
/// the x87 stack).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let percentage = e.mem.u32(this.addr().wrapping_add(PERCENT_DATA));
    if percentage != 0 {
        e.call(
            FLOAT_DATA_GUARANTEE_KEYS,
            &args![
                percentage,
                x87_quiet_bits(start.to_bits()),
                x87_quiet_bits(end.to_bits())
            ],
        );
    }
}

// Typed from 00a3dc80
/// `NiPathInterpolator::ProcessClone` (Xbox PDB): `NiObject::ProcessClone`, then the path and
/// percentage data's own `ProcessClone` (vtable +0x68) when present.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(OBJECT_PROCESS_CLONE, &args![this, cloning]);
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(this.addr().wrapping_add(field));
        if object != 0 {
            e.vcall(object, 0x68, &args![cloning]);
        }
    }
}

// Typed from 00a3dcc0
/// `NiPathInterpolator::RegisterStreamables` (Xbox PDB; `thiscall`, the stream): false when
/// `NiKeyBasedInterpolator::RegisterStreamables` (`00aa0ad0`) says so; otherwise the path and
/// percentage data's own (slot +0x54) when present, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(KEY_BASED_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(this.addr().wrapping_add(field));
        if object != 0 {
            e.vcall(object, 0x54, &args![stream]);
        }
    }
    true
}

// Typed from 00a3dd00
/// The path data's keys (no engine-map name; `thiscall`, (&count, &key type, &key size),
/// `RET 0xC`): the key count, type and size (one byte) written out and the keys answered; without
/// path data all three are 0 and so is the answer.
pub fn path_keys_out(e: &mut Engine, this: Ptr, count: Ptr, key_type: Ptr, size: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(PATH_DATA));
    if data == 0 {
        e.mem.set_u32(count.addr(), 0);
        e.mem.set_u32(key_type.addr(), 0);
        e.mem.set_u8(size.addr(), 0);
        return 0;
    }
    e.mem
        .set_u32(count.addr(), e.mem.u32(data.wrapping_add(DATA_COUNT)));
    e.mem
        .set_u32(key_type.addr(), e.mem.u32(data.wrapping_add(DATA_TYPE)));
    e.mem
        .set_u8(size.addr(), e.mem.u8(data.wrapping_add(DATA_SIZE)));
    e.mem.u32(data.wrapping_add(DATA_KEYS))
}

// Typed from 00a3dd40
/// `NiPathInterpolator`'s destructor body (no engine-map name): the class's vtable, then the path
/// and percentage data released and cleared, the partial lengths freed (`00aa10f0`), the two
/// pointers' own destructors run (reading the now cleared words, so they release nothing more),
/// and `NiKeyBasedInterpolator`'s destructor body (`00a3ca30`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(at.wrapping_add(field));
        if object != 0 {
            release(e, object);
            e.mem.set_u32(at.wrapping_add(field), 0);
        }
    }
    let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
    e.call(TABLE_FREE, &args![lengths]);
    for field in [PERCENT_DATA, PATH_DATA] {
        let object = e.mem.u32(at.wrapping_add(field));
        if object != 0 {
            release(e, object);
        }
    }
    e.call(KEY_BASED_DESTRUCTOR, &args![this]);
}

/// A float word as `R` (`FLD dword`).
#[inline(always)]
fn load<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// A float store (`FSTP dword`).
#[inline(always)]
fn store<R: Real>(e: &mut Engine, at: u32, value: R) {
    e.mem.set_u32(at, value.store());
}

/// The end of either smoothing blend of [`build_frame`]: the sum (at `sum`) becomes the second
/// vector, which is unitized (`004a0c10`); the curvature becomes the blend `d0 * c8 + dc * d4`
/// (the other segment's curvature and its weight, this segment's weight and curvature) and the
/// third vector the tangent crossed with the second (`004b3800`).
fn blend_finish<R: Real>(e: &mut Engine, b: u32, sum: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(sum.wrapping_add(4 * word));
        e.mem
            .set_u32(b.wrapping_add(0x40).wrapping_add(4 * word), value);
    }
    e.call(POINT_UNITIZE, &args![b.wrapping_add(0x40)]);
    let other = load::<R>(e, b.wrapping_add(0x28)) * load::<R>(e, b.wrapping_add(0x30));
    let own = load::<R>(e, b.wrapping_add(0x1c)) * load::<R>(e, b.wrapping_add(0x24));
    e.mem.set_u32(b.wrapping_add(0x24), (other + own).store());
    let cross = e
        .call(
            POINT_CROSS,
            &args![
                b.wrapping_add(0x70),
                b.wrapping_add(0x8c),
                b.wrapping_add(0x40)
            ],
        )
        .u32();
    for word in 0..3u32 {
        let value = e.mem.u32(cross.wrapping_add(4 * word));
        e.mem
            .set_u32(b.wrapping_add(0x7c).wrapping_add(4 * word), value);
    }
}

/// [`calc_ref_frame`] for path data of at least two keys: everything but the default matrix and
/// the final copy. `b` is the base of the exe's stack frame.
fn build_frame<R: Real>(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    ratio: f32,
    (keys, size, key_type): (u32, u32, u32),
    b: u32,
) {
    let l = |k: u32| b.wrapping_add(k);
    let quiet = |e: &Engine, k: u32| x87_quiet_bits(e.mem.u32(l(k)));
    let copy = |e: &mut Engine, to: u32, from: u32| {
        let word = x87_quiet_bits(e.mem.u32(l(from)));
        e.mem.set_u32(l(to), word);
    };
    let negate = |e: &mut Engine, to: u32, from: u32| {
        let value = -load::<R>(e, l(from));
        store::<R>(e, l(to), value);
    };
    let flags_now = e.mem.u8(this.wrapping_add(FLAGS));
    let count = e.mem.u32(l(0x1c));
    let r = R::load(x87_quiet_bits(ratio.to_bits()));
    let key = |index: u32| size.wrapping_mul(index).wrapping_add(keys);
    // The matrix columns, by the offsets of their three entries.
    const COLUMN_0: [u32; 3] = [0x4c, 0x58, 0x64];
    const COLUMN_1: [u32; 3] = [0x50, 0x5c, 0x68];
    const COLUMN_2: [u32; 3] = [0x54, 0x60, 0x6c];
    const ROWS: [u32; 3] = [0x10, 0x14, 0x18];
    if (flags_now >> 2) & 1 != 0 {
        let key1 = key(first);
        let key2 = key(second);
        e.mem.set_u32(l(0x88), key2);
        e.mem.set_u32(l(0x20), key1);
        e.call(
            POS_KEY_FRAME,
            &args![
                r.store(),
                key1,
                key2,
                key_type,
                l(0x70),
                l(0x40),
                l(0x7c),
                l(0x24)
            ],
        );
        let s = load::<R>(e, this.wrapping_add(SMOOTHING));
        if R::ZERO != load::<R>(e, this.wrapping_add(SMOOTHING)) {
            let one_minus_s = R::ONE - s;
            if one_minus_s <= r {
                // The ratio is in the end zone: blend with the next segment.
                let wraps = (e.mem.u8(this.wrapping_add(FLAGS)) >> 1) & 1 == 0;
                let index = if wraps && second == count.wrapping_sub(1) {
                    0
                } else {
                    second
                };
                e.mem.set_u32(l(0x2c), index);
                if index < count.wrapping_sub(1) {
                    let one_minus_r = R::ONE - r;
                    let s = load::<R>(e, this.wrapping_add(SMOOTHING));
                    let sum = one_minus_r + s;
                    let s = load::<R>(e, this.wrapping_add(SMOOTHING));
                    let weight = sum / (s + s);
                    let key2 = e.mem.u32(l(0x88));
                    let key1 = e.mem.u32(l(0x20));
                    store::<R>(e, l(0x1c), weight);
                    let other = R::ONE - load::<R>(e, l(0x1c));
                    store::<R>(e, l(0x30), other);
                    let start = R::ONE - load::<R>(e, this.wrapping_add(SMOOTHING));
                    store::<R>(e, l(0x20), start);
                    e.call(
                        POS_KEY_FRAME,
                        &args![
                            quiet(e, 0x20),
                            key1,
                            key2,
                            key_type,
                            l(0x34),
                            l(0x40),
                            l(0x7c),
                            l(0x24)
                        ],
                    );
                    let smoothing = x87_quiet_bits(e.mem.u32(this.wrapping_add(SMOOTHING)));
                    let index = e.mem.u32(l(0x2c));
                    e.call(
                        POS_KEY_FRAME,
                        &args![
                            smoothing,
                            key(index),
                            key(index.wrapping_add(1)),
                            key_type,
                            l(0x34),
                            l(0x10),
                            l(0x7c),
                            l(0x28)
                        ],
                    );
                    let part = e
                        .call(POINT_SCALE, &args![l(0xa4), quiet(e, 0x30), l(0x10)])
                        .u32();
                    let whole = e
                        .call(POINT_SCALE, &args![l(0x8c), quiet(e, 0x1c), l(0x40)])
                        .u32();
                    let sum = e.call(POINT_ADD, &args![whole, l(0x98), part]).u32();
                    blend_finish::<R>(e, b, sum);
                }
            } else if s >= r {
                // The ratio is in the start zone: blend with the previous segment.
                let wraps = (e.mem.u8(this.wrapping_add(FLAGS)) >> 1) & 1 == 0;
                let index = if wraps && first == 0 {
                    count.wrapping_sub(1)
                } else {
                    first
                };
                e.mem.set_u32(l(0x2c), index);
                if index >= 1 {
                    let s = load::<R>(e, this.wrapping_add(SMOOTHING));
                    let difference = s - r;
                    let key2 = e.mem.u32(l(0x88));
                    let s = load::<R>(e, this.wrapping_add(SMOOTHING));
                    let weight = difference / (s + s);
                    let key1 = e.mem.u32(l(0x20));
                    store::<R>(e, l(0x30), weight);
                    let other = R::ONE - load::<R>(e, l(0x30));
                    store::<R>(e, l(0x1c), other);
                    let smoothing = x87_quiet_bits(e.mem.u32(this.wrapping_add(SMOOTHING)));
                    e.call(
                        POS_KEY_FRAME,
                        &args![
                            smoothing,
                            key1,
                            key2,
                            key_type,
                            l(0x34),
                            l(0x40),
                            l(0x7c),
                            l(0x24)
                        ],
                    );
                    let end = R::ONE - load::<R>(e, this.wrapping_add(SMOOTHING));
                    store::<R>(e, l(0x20), end);
                    let index = e.mem.u32(l(0x2c));
                    e.call(
                        POS_KEY_FRAME,
                        &args![
                            quiet(e, 0x20),
                            key(index.wrapping_sub(1)),
                            key(index),
                            key_type,
                            l(0x34),
                            l(0x10),
                            l(0x7c),
                            l(0x28)
                        ],
                    );
                    let part = e
                        .call(POINT_SCALE, &args![l(0x8c), quiet(e, 0x30), l(0x10)])
                        .u32();
                    let whole = e
                        .call(POINT_SCALE, &args![l(0xa4), quiet(e, 0x1c), l(0x40)])
                        .u32();
                    let sum = e.call(POINT_ADD, &args![whole, l(0x98), part]).u32();
                    blend_finish::<R>(e, b, sum);
                }
            }
        }
        // Columns: the tangent, minus the second vector, minus the third.
        for (to, from) in COLUMN_0.into_iter().zip([0x70u32, 0x74, 0x78]) {
            copy(e, to, from);
        }
        for (to, from) in ROWS.into_iter().zip([0x40u32, 0x44, 0x48]) {
            negate(e, to, from);
        }
        for (to, from) in COLUMN_1.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
        for (to, from) in ROWS.into_iter().zip([0x7cu32, 0x80, 0x84]) {
            negate(e, to, from);
        }
        for (to, from) in COLUMN_2.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
    } else {
        e.call(
            POS_KEY_FRAME,
            &args![
                r.store(),
                key(first),
                key(second),
                key_type,
                l(0x70),
                l(0x40),
                l(0x7c),
                l(0x24)
            ],
        );
        for (to, from) in COLUMN_0.into_iter().zip([0x70u32, 0x74, 0x78]) {
            copy(e, to, from);
        }
        e.call(POINT_UNIT_CROSS, &args![REF_FRAME_UP, l(0x34), l(0x70)]);
        for (to, from) in COLUMN_1.into_iter().zip([0x34u32, 0x38, 0x3c]) {
            copy(e, to, from);
        }
        let c = [
            load::<R>(e, l(0x34)),
            load::<R>(e, l(0x38)),
            load::<R>(e, l(0x3c)),
        ];
        let t = [
            load::<R>(e, l(0x70)),
            load::<R>(e, l(0x74)),
            load::<R>(e, l(0x78)),
        ];
        store::<R>(e, l(0x10), c[2] * t[1] - c[1] * t[2]);
        store::<R>(e, l(0x14), t[2] * c[0] - c[2] * t[0]);
        store::<R>(e, l(0x18), c[1] * t[0] - c[0] * t[1]);
        for (to, from) in COLUMN_2.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
    }
    // The tangent as the FPU still holds it (the floats loaded from it).
    let tangent = [quiet(e, 0x70), quiet(e, 0x74), quiet(e, 0x78)];
    let flags = e.mem.u8(this.wrapping_add(FLAGS));
    if (flags >> 6) & 1 != 0 {
        for (to, from) in ROWS.into_iter().zip(tangent) {
            store::<R>(e, l(to), -R::load(from));
        }
        for (to, from) in COLUMN_0.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
        for (to, from) in ROWS.into_iter().zip(COLUMN_1) {
            negate(e, to, from);
        }
        for (to, from) in COLUMN_1.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
    }
    let axis = e.mem.u16(this.wrapping_add(FOLLOW_AXIS)) as i16;
    let swapped = match axis {
        1 => Some(COLUMN_1),
        2 => Some(COLUMN_2),
        _ => None,
    };
    if let Some(column) = swapped {
        for (to, from) in ROWS.into_iter().zip(COLUMN_0) {
            copy(e, to, from);
        }
        for (to, from) in [0x34u32, 0x38, 0x3c].into_iter().zip(column) {
            negate(e, to, from);
        }
        for (to, from) in COLUMN_0.into_iter().zip([0x34u32, 0x38, 0x3c]) {
            copy(e, to, from);
        }
        for (to, from) in column.into_iter().zip(ROWS) {
            copy(e, to, from);
        }
    }
    if (flags >> 3) & 1 == 0 {
        return;
    }
    if e.mem.u8(BANK_SCALE_GUARD) & 1 == 0 {
        let scale = x87_quiet_bits(e.mem.u32(FOUR_OVER_PI));
        let guard = e.mem.u32(BANK_SCALE_GUARD);
        e.mem.set_u32(BANK_SCALE_GUARD, guard | 1);
        e.mem.set_u32(BANK_SCALE, scale);
    }
    let direction = f64::from(e.mem.u32(this.wrapping_add(BANK_DIRECTION)) as i32);
    let angle = R::narrow(direction) * load::<R>(e, this.wrapping_add(MAX_BANK_ANGLE));
    store::<R>(e, l(0x28), angle);
    let curvature = load::<R>(e, l(0x24));
    if load::<R>(e, this.wrapping_add(MAX_CURVATURE)) > curvature {
        let part = curvature / load::<R>(e, this.wrapping_add(MAX_CURVATURE));
        store::<R>(e, l(0x20), part);
        let turned = e.call(CI_ATAN, &args![load::<R>(e, l(0x20)).wide()]).f64();
        e.mem.set_u32(l(0x20), x87_store32(turned));
        let scaled = load::<R>(e, l(0x20)) * load::<R>(e, BANK_SCALE);
        let scaled = scaled * load::<R>(e, l(0x28));
        store::<R>(e, l(0x28), scaled);
    }
    e.call(
        MATRIX_MAKE_ROTATION,
        &args![l(0xb0), quiet(e, 0x28), tangent[0], tangent[1], tangent[2]],
    );
    let product = e
        .call(MATRIX_MULTIPLY, &args![l(0xb0), l(0xd4), l(0x4c)])
        .u32();
    for word in 0..9u32 {
        let value = e.mem.u32(product.wrapping_add(4 * word));
        e.mem.set_u32(l(0x4c).wrapping_add(4 * word), value);
    }
}

/// [`calc_ref_frame`] at precision `R`.
fn calc_ref_frame_in<R: Real>(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    ratio: f32,
    matrix: u32,
) {
    e.with_stack(0xf8, |e, frame| {
        let b = frame.addr();
        let l = |k: u32| b.wrapping_add(k);
        for word in 0..9u32 {
            let value = e.mem.u32(REF_FRAME_DEFAULT_MATRIX.wrapping_add(4 * word));
            e.mem.set_u32(l(0x4c).wrapping_add(4 * word), value);
        }
        let data = e.mem.u32(this.wrapping_add(PATH_DATA));
        if data != 0 {
            let count = e.mem.u32(data.wrapping_add(DATA_COUNT));
            let key_type = e.mem.u32(data.wrapping_add(DATA_TYPE));
            let size = u32::from(e.mem.u8(data.wrapping_add(DATA_SIZE)));
            let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
            e.mem.set_u32(l(0x1c), count);
            if count >= 2 {
                build_frame::<R>(e, this, first, second, ratio, (keys, size, key_type), b);
            }
        }
        for word in 0..9u32 {
            let value = e.mem.u32(l(0x4c).wrapping_add(4 * word));
            e.mem.set_u32(matrix.wrapping_add(4 * word), value);
        }
    });
}

// Typed from 00a3de50
/// `NiPathInterpolator::CalcRefFrame` (Xbox PDB; `thiscall`, (first key, second key, ratio,
/// &matrix), `RET 0x10`): the frame at `ratio` between the two keys, into nine floats. It starts
/// as the matrix at `011a9448`; with path data of at least two keys:
///
/// - without flag bit 2: the position keys' frame function (`00a277c0`) at `ratio` gives the
///   tangent (and the curvature); the columns become it, `UnitCross(011a9484, it)` and it crossed
///   with that (each component stored as a float);
/// - with flag bit 2: that function gives the tangent, a second vector `n`, a third `b` and the
///   curvature; with a non-zero smoothing `s`, a ratio at or past `1 - s` blends with the segment
///   after (when there is one: `second`, or 0 for the last on a closed path, flag bit 1 clear) and
///   a ratio up to `s` with the segment before (`first`, or the last for 0 on a closed path; none
///   for 0): the frame at `1 - s` (or `s`) of this segment and at `s` (or `1 - s`) of the other
///   give `n` as the unitized weighted sum (weights `(1 - ratio + s) / 2s` and its complement, or
///   `(s - ratio) / 2s` and its complement), the curvature the same blend, and `b = t x n`; the
///   columns become `t`, `-n` and `-b`.
///
/// Then flag bit 6 negates the first two columns; follow axis 1 makes the columns (`-col1`, `col0`,
/// `col2`) and axis 2 (`-col2`, `col1`, `col0`); with flag bit 3 the frame is turned
/// (`004168a0`, `NiMatrix3::operator*` on the left) about the tangent by the bank direction times
/// the maximum bank angle, scaled when the curvature is below the maximum by
/// `atan(curvature / max) * 4 / pi`. The frame is copied to `matrix`. The float maths is native at
/// the running thread's precision ([`Real`]).
pub fn calc_ref_frame(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32, matrix: Ptr) {
    let (this, matrix) = (this.addr(), matrix.addr());
    if float_precision() {
        calc_ref_frame_in::<f32>(e, this, first, second, ratio, matrix);
    } else {
        calc_ref_frame_in::<f64>(e, this, first, second, ratio, matrix);
    }
}

// Typed from 00a3e6f0
/// `NiPathInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, (start, end), `RET 8`):
/// `NiInterpolator::GetSequenceInterpolator` (`00a57050`) makes the new interpolator; with
/// percentage data, that data's `GetSequenceData` (`00a3ce20`) for the times goes into a local
/// smart pointer, which is assigned (counted) to the new interpolator's percentage data, its
/// `m_uiLastPctIdx` cleared, and the local released. Answers the new one.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> Ptr {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let sequence = e
        .call(INTERPOLATOR_GET_SEQUENCE, &args![this, start, end])
        .u32();
    let percentage = e.mem.u32(this.addr().wrapping_add(PERCENT_DATA));
    if percentage == 0 {
        return Ptr::new(sequence);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        e.call(
            FLOAT_DATA_GET_SEQUENCE_DATA,
            &args![percentage, start, end, local],
        );
        let data = e.mem.u32(local.addr());
        assign_counted(e, sequence.wrapping_add(PERCENT_DATA), data);
        e.mem.set_u32(sequence.wrapping_add(LAST_PERCENT_INDEX), 0);
        let data = e.mem.u32(local.addr());
        if data != 0 {
            release(e, data);
        }
    });
    Ptr::new(sequence)
}

// Typed from 00a3e7b0
/// `NiPathInterpolator::IsEqual` (Xbox PDB; `thiscall`, the other object): the base `IsEqual`
/// (`00c85800`); the path and the percentage data each present in both or in neither, and equal by
/// their own `IsEqual` (slot +0x5C); the partial lengths present in both or neither, and with both
/// the first count * 4 bytes equal (the count from `00a3dd00`, compared a word at a time and the
/// rest byte by byte); then the total length, flag bits 0 and 1, the bank direction, flag bits 2 to
/// 5, the bank angle, the smoothing, the follow axis and flag bit 6 (floats by `FUCOMPP`: a NaN is
/// never equal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (at, other_at) = (this.addr(), other.addr());
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    for field in [PATH_DATA, PERCENT_DATA] {
        let own = e.mem.u32(at.wrapping_add(field));
        let theirs = e.mem.u32(other_at.wrapping_add(field));
        if (own == 0) != (theirs == 0) {
            return false;
        }
        if own != 0 && !e.vcall(own, 0x5c, &args![theirs]).bool() {
            return false;
        }
    }
    let own = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
    let theirs = e.mem.u32(other_at.wrapping_add(PARTIAL_LENGTHS));
    if (own == 0) != (theirs == 0) {
        return false;
    }
    if own != 0 {
        // Locals: the count, the key type, and the key size's slot.
        let count = e.with_stack(0xc, |e, locals| {
            let base = locals.addr();
            e.call(
                0x00a3_dd00,
                &args![
                    this,
                    Ptr::<()>::new(base),
                    Ptr::<()>::new(base + 4),
                    Ptr::<()>::new(base + 8)
                ],
            );
            e.mem.u32(base)
        });
        let mut left = count.wrapping_mul(4);
        let mut mine = own;
        let mut theirs = theirs;
        while left >= 4 {
            if e.mem.u32(mine) != e.mem.u32(theirs) {
                return false;
            }
            left -= 4;
            theirs = theirs.wrapping_add(4);
            mine = mine.wrapping_add(4);
        }
        for byte in 0..left {
            if e.mem.u8(theirs.wrapping_add(byte)) != e.mem.u8(mine.wrapping_add(byte)) {
                return false;
            }
        }
    }
    let total = f32::from_bits(e.mem.u32(at.wrapping_add(TOTAL_LENGTH)));
    if f32::from_bits(e.mem.u32(other_at.wrapping_add(TOTAL_LENGTH))) != total {
        return false;
    }
    let theirs = flags_byte(e, other_at);
    let mine = flags_byte(e, at);
    let differs = |bit: u32| ((theirs >> bit) ^ (mine >> bit)) & 1 != 0;
    if differs(0) || differs(1) {
        return false;
    }
    if e.mem.u32(at.wrapping_add(BANK_DIRECTION))
        != e.mem.u32(other_at.wrapping_add(BANK_DIRECTION))
    {
        return false;
    }
    if differs(2) || differs(3) || differs(4) || differs(5) {
        return false;
    }
    for field in [MAX_BANK_ANGLE, SMOOTHING] {
        let value = f32::from_bits(e.mem.u32(at.wrapping_add(field)));
        if f32::from_bits(e.mem.u32(other_at.wrapping_add(field))) != value {
            return false;
        }
    }
    if e.mem.u16(at.wrapping_add(FOLLOW_AXIS)) != e.mem.u16(other_at.wrapping_add(FOLLOW_AXIS)) {
        return false;
    }
    !differs(6)
}

// Typed from 00a3e980
/// `NiPathInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a3dd40`, then the sized delete (`00aa1460`, `(this, size)`) of 0x5c bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a3_dd40, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a3ea40
/// No engine-map name (`thiscall`): when the "lengths stale" flag (bit 0) is set, the total length
/// is recomputed (`00a3e9a0`, stored as a float) and the flag cleared.
pub fn refresh_total_length(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if flags_byte(e, at) & 1 == 0 {
        return;
    }
    let total = e.call(0x00a3_e9a0, &args![this]).f32();
    e.mem.set_u32(
        at.wrapping_add(TOTAL_LENGTH),
        x87_quiet_bits(total.to_bits()),
    );
    let flags = e.mem.u16(at.wrapping_add(FLAGS)) & 0xfffe;
    e.mem.set_u16(at.wrapping_add(FLAGS), flags);
}

// Typed from 00a3ed90
/// `NiPathInterpolator::LoadBinary` (Xbox PDB): `NiKeyBasedInterpolator::LoadBinary`, then from
/// the stream the flags (2 bytes), the bank direction (4 bytes, through a local), the maximum
/// bank angle and smoothing (4 bytes each) and the follow axis (2 bytes), and the stream's link
/// IDs of the two data objects (`00a645b0`, twice).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let at = this.addr();
    e.call(KEY_BASED_LOAD_BINARY, &args![this, stream]);
    stream_read(e, stream, at.wrapping_add(FLAGS), 2);
    let bank = e.with_stack(4, |e, local| {
        stream_read(e, stream, local.addr(), 4);
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(at.wrapping_add(BANK_DIRECTION), bank);
    stream_read(e, stream, at.wrapping_add(MAX_BANK_ANGLE), 4);
    stream_read(e, stream, at.wrapping_add(SMOOTHING), 4);
    stream_read(e, stream, at.wrapping_add(FOLLOW_AXIS), 2);
    e.call(STREAM_READ_LINK_ID, &args![stream]);
    e.call(STREAM_READ_LINK_ID, &args![stream]);
}

// Typed from 00a3ee80
/// `NiPathInterpolator::LinkObject` (Xbox PDB): the base `LinkObject` (`00a95ca0`), the path and
/// percentage data from the stream's next linked objects (counted pointer assignment), the
/// "lengths stale" flag (bit 0) set; with constant speed (bit 4) the total length is recomputed
/// (`00a3e9a0`) and bit 0 cleared. With path data holding keys, the key type's function at
/// `011f3d38` (`(keys, count)`) gives `m_fMaxCurvature`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let at = this.addr();
    e.call(KEY_BASED_SAVE_BINARY, &args![this, stream]);
    let path = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_counted(e, at.wrapping_add(PATH_DATA), path);
    let percentage = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_counted(e, at.wrapping_add(PERCENT_DATA), percentage);
    let flags = e.mem.u16(at.wrapping_add(FLAGS)) | 1;
    e.mem.set_u16(at.wrapping_add(FLAGS), flags);
    if (flags >> 4) & 1 != 0 && e.mem.u8(at.wrapping_add(FLAGS)) & 1 != 0 {
        let total = e.call(0x00a3_e9a0, &args![this]).f32();
        e.mem
            .set_u32(at.wrapping_add(TOTAL_LENGTH), total.to_bits());
        let flags = e.mem.u16(at.wrapping_add(FLAGS)) & 0xfffe;
        e.mem.set_u16(at.wrapping_add(FLAGS), flags);
    }
    let data = e.mem.u32(at.wrapping_add(PATH_DATA));
    if data != 0 {
        let count = e.mem.u32(data.wrapping_add(DATA_COUNT));
        let key_type = e.mem.u32(data.wrapping_add(DATA_TYPE));
        let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
        if count != 0 {
            let function = e
                .mem
                .u32(POS_KEY_CURVATURES.wrapping_add(key_type.wrapping_mul(4)));
            let curvature = e.call(function, &args![keys, count]).f64();
            e.mem
                .set_u32(at.wrapping_add(MAX_CURVATURE), x87_store32(curvature));
        }
    }
}

// Typed from 00a3ef70
/// `NiPathInterpolator::SaveBinary` (Xbox PDB; `thiscall`, the stream): the base `SaveBinary`
/// (`00a95ca0`), then the flags (2 bytes), the bank direction, the bank angle and the smoothing
/// (4 bytes each) and the follow axis (2 bytes), the count word being the stream argument's own
/// stack slot; then the stream's `SaveLinkID` (slot +0x30) of the path and the percentage data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let at = this.addr();
    e.call(KEY_BASED_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        let count = count.addr();
        stream_write(e, stream, at.wrapping_add(FLAGS), 2, count);
        stream_write(e, stream, at.wrapping_add(BANK_DIRECTION), 4, count);
        stream_write(e, stream, at.wrapping_add(MAX_BANK_ANGLE), 4, count);
        stream_write(e, stream, at.wrapping_add(SMOOTHING), 4, count);
        stream_write(e, stream, at.wrapping_add(FOLLOW_AXIS), 2, count);
    });
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(at.wrapping_add(field));
        e.vcall(stream.addr(), 0x30, &args![object]);
    }
}

// Typed from 00a3f060
/// `NiPathInterpolator::NiPathInterpolator` (Xbox PDB), `(path data, percentage data)`:
/// `NiKeyBasedInterpolator`'s constructor, the class's vtable, both data pointers stored and
/// counted, the rotation the identity quaternion (`011f4208`), the position the invalid point
/// (`011a9424`), bank angle, smoothing and curvature 0, total length -1 (`01012054`), the
/// interpolator's last time and the path's `-FLT_MAX` (`01015f5c`), indices 0, bank direction 1,
/// follow axis 0, no partial lengths, flags 3. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, path: Ptr, percentage: Ptr) -> Ptr {
    let at = this.addr();
    e.call(KEY_BASED_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(at, VTABLE);
    for (field, object) in [(PATH_DATA, path.addr()), (PERCENT_DATA, percentage.addr())] {
        e.mem.set_u32(at.wrapping_add(field), object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
    for word in 0..4u32 {
        let value = e.mem.u32(QUATERNION_IDENTITY.wrapping_add(4 * word));
        e.mem
            .set_u32(at.wrapping_add(ROTATION).wrapping_add(4 * word), value);
    }
    for word in 0..3u32 {
        let value = e.mem.u32(INVALID_POINT.wrapping_add(4 * word));
        e.mem
            .set_u32(at.wrapping_add(POSITION).wrapping_add(4 * word), value);
    }
    e.mem.set_u32(at.wrapping_add(MAX_BANK_ANGLE), 0);
    e.mem.set_u32(at.wrapping_add(SMOOTHING), 0);
    e.mem.set_u32(at.wrapping_add(MAX_CURVATURE), 0);
    e.mem.set_u32(
        at.wrapping_add(TOTAL_LENGTH),
        x87_quiet_bits(e.mem.u32(MINUS_ONE)),
    );
    let lowest = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
    e.mem.set_u32(at.wrapping_add(LAST_PATH_INDEX), 0);
    e.mem.set_u32(at.wrapping_add(LAST_TIME), lowest);
    e.mem.set_u32(at.wrapping_add(LAST_PERCENT_INDEX), 0);
    e.mem.set_u32(at.wrapping_add(BANK_DIRECTION), 1);
    e.mem.set_u32(at.wrapping_add(FOLLOW_AXIS), 0);
    e.mem.set_u32(at.wrapping_add(PARTIAL_LENGTHS), 0);
    e.mem.set_u16(at.wrapping_add(FLAGS), 3);
    this
}

// Typed from 00a3f2f0
/// `NiPathInterpolator::CopyMembers` (no engine-map name), `(destination, cloning)`:
/// `NiKeyBasedInterpolator::CopyMembers`, the flags word, clones (vtable +0x48) of the path and
/// percentage data assigned as counted pointers, flag bits 2, 3, 4, 5, 6 and 1 copied one by one
/// (with bit 4 set and the destination's bit 0 set the total length is recomputed and bit 0
/// cleared), the bank direction, bank angle, smoothing and follow axis copied, the partial
/// lengths duplicated (`00aa1070` and `memcpy`, one float per path key) when present, and the
/// total length copied.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
    let (at, to) = (this.addr(), destination.addr());
    e.call(KEY_BASED_COPY_MEMBERS, &args![this, destination, cloning]);
    let flags = e.mem.u16(at.wrapping_add(FLAGS));
    e.mem.set_u16(to.wrapping_add(FLAGS), flags);
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(at.wrapping_add(field));
        if object != 0 {
            let clone = e.vcall(object, 0x48, &args![cloning]).u32();
            assign_counted(e, to.wrapping_add(field), clone);
        }
    }
    let copy_bit = |e: &mut Engine, bit: u32| {
        let source = flags_byte(e, at);
        let flags = e.mem.u16(to.wrapping_add(FLAGS));
        let flags = if (source >> bit) & 1 != 0 {
            flags | (1u16 << bit)
        } else {
            flags & !(1u16 << bit)
        };
        e.mem.set_u16(to.wrapping_add(FLAGS), flags);
    };
    copy_bit(e, 2);
    copy_bit(e, 3);
    let bank = e.mem.u32(at.wrapping_add(BANK_DIRECTION));
    e.mem.set_u32(to.wrapping_add(BANK_DIRECTION), bank);
    if (flags_byte(e, at) >> 4) & 1 != 0 {
        let flags = e.mem.u16(to.wrapping_add(FLAGS)) | 0x10;
        e.mem.set_u16(to.wrapping_add(FLAGS), flags);
        if flags_byte(e, to) & 1 != 0 {
            let total = e.call(0x00a3_e9a0, &args![destination]).f32();
            e.mem
                .set_u32(to.wrapping_add(TOTAL_LENGTH), total.to_bits());
            let flags = e.mem.u16(to.wrapping_add(FLAGS)) & 0xfffe;
            e.mem.set_u16(to.wrapping_add(FLAGS), flags);
        }
    } else {
        let flags = e.mem.u16(to.wrapping_add(FLAGS)) & 0xffef;
        e.mem.set_u16(to.wrapping_add(FLAGS), flags);
    }
    copy_bit(e, 5);
    for field in [MAX_BANK_ANGLE, SMOOTHING] {
        let value = x87_quiet_bits(e.mem.u32(at.wrapping_add(field)));
        e.mem.set_u32(to.wrapping_add(field), value);
    }
    let axis = e.mem.u16(at.wrapping_add(FOLLOW_AXIS));
    e.mem.set_u16(to.wrapping_add(FOLLOW_AXIS), axis);
    copy_bit(e, 6);
    copy_bit(e, 1);
    if e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS)) != 0 {
        let bytes = path_key_count(e, at).wrapping_mul(4);
        let copy = e.call(TABLE_ALLOCATE, &args![bytes]).u32();
        e.mem.set_u32(to.wrapping_add(PARTIAL_LENGTHS), copy);
        let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        e.call(MEMCPY, &args![copy, lengths, bytes]);
    }
    let total = x87_quiet_bits(e.mem.u32(at.wrapping_add(TOTAL_LENGTH)));
    e.mem.set_u32(to.wrapping_add(TOTAL_LENGTH), total);
}

// Typed from 00a3f4b0
/// The `NiPathInterpolator` factory (Ghidra made no function here; no engine-map name): a
/// 0x5C-byte block (`operator new`) constructed without data, or null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    Ptr::new(
        e.call(
            0x00a3_f060,
            &args![Ptr::<()>::new(block), Ptr::<()>::NULL, Ptr::<()>::NULL],
        )
        .u32(),
    )
}

// Typed from 00a3f4d0
/// `NiPathInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiKeyBasedInterpolator::GetViewerStrings` (`00a3cbf0`), then the class name (the first word
/// of the `NiRTTI` record at `011f3e48`, through `NiGetViewerString`) appended: the array grown by
/// its step when full, then `SetAt` at the old size with the address of the string's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(KEY_BASED_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a3f520
/// `NiPathInterpolator::CreateClone` (Xbox PDB), `(cloning)`: a 0x5C-byte block (`operator new`),
/// constructed without data (`NiPathInterpolator(0, 0)`), and this interpolator's members copied
/// into it (`00a3f2f0`, also run with a null destination when the allocation fails). Answers the
/// clone (null when the allocation failed).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    let clone = if block != 0 {
        Ptr::new(
            e.call(
                0x00a3_f060,
                &args![Ptr::<()>::new(block), Ptr::<()>::NULL, Ptr::<()>::NULL],
            )
            .u32(),
        )
    } else {
        Ptr::NULL
    };
    e.call(0x00a3_f2f0, &args![this, clone, cloning]);
    clone
}
