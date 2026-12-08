//! `NiPathController` (the Xbox PDB's nipathcontroller source unit): a controller that moves its
//! target along a path of position keys, at a speed set by a second curve of percentage keys. Its
//! path frame, the segment search (by key time, or at constant speed by arc length), the speed and
//! length of a segment, the update that stores the frame and the point, and the class's streaming,
//! cloning, comparison and teardown.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (u16 +8), scaled time
//! (+0x28) and target (+0x2c); the controller's flags (u16 +0x34: 0 the partial lengths are stale,
//! 1 no wrap-around, 2 the frame is built from the key vectors, 3 bank, 4 constant speed, 5 store
//! the frame, 6 negate the first two columns), last path and percentage indices (+0x38, +0x3c),
//! path data (+0x40, an `NiPosData`) and percentage data (+0x44, an `NiFloatData`), partial lengths
//! (+0x48), total length (+0x4c), maximum bank angle (+0x50), smoothing (+0x54), follow axis
//! (u16 +0x58), maximum curvature (+0x5c) and bank direction (+0x60). Key data: count +8, keys
//! +0xc, key type +0x10, key size byte +0x14.
//!
//! The float maths is the exe's, through `engine_core::x87`'s helpers, which round with the running
//! thread's control word (24 bits on main, 53 on the AI threads), so a function here is exact
//! under either.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

use super::{controllers, FAMILY};

/// `NiPathController`'s fields.
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const FLAGS: u32 = 0x34;
const LAST_PATH_INDEX: u32 = 0x38;
const LAST_PERCENT_INDEX: u32 = 0x3c;
const PATH_DATA: u32 = 0x40;
const PERCENT_DATA: u32 = 0x44;
const PARTIAL_LENGTHS: u32 = 0x48;
const TOTAL_LENGTH: u32 = 0x4c;
const MAX_BANK_ANGLE: u32 = 0x50;
const SMOOTHING: u32 = 0x54;
const FOLLOW_AXIS: u32 = 0x58;
const MAX_CURVATURE: u32 = 0x5c;
const BANK_DIRECTION: u32 = 0x60;
/// The controller's PC size.
const SIZE: u32 = 0x64;

/// The key data's fields (an `NiPosData` or `NiFloatData`).
const DATA_COUNT: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_KEY_SIZE: u32 = 0x14;

/// `NiPathController`'s vtable.
const VTABLE: u32 = 0x0109_893c;
/// `NiTimeController`'s constructor (`00a6d220`), destructor body (`00a6d290`), `ProcessClone`
/// (`00a6d0c0`), `RegisterStreamables` (`00a6d0f0`; a bool), `IsEqual` (`00a6cc80`; a bool),
/// `LoadBinary` (`00a6d5e0`), `LinkObject` (`00a6d500`), `SaveBinary` (`00a6d730`), member copy
/// (`00a6cfe0`, (clone, cloning)) and `GetViewerStrings` (`00a6d830`): all `thiscall`.
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
/// `NiStream`'s link-ID read (`00a645b0`) and `GetObjectFromLinkID` (`00a63430`), both
/// `thiscall` on the stream without arguments.
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `NiFloatKey::GenInterp` (`00a26b40`, `cdecl`, (time, keys, key type, count, &last index, key
/// size); the value in ST0).
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
/// `NiPosKey`'s per-key-type tables: the interpolation (`011f3ca8`), the derivative
/// (`011f3c18`) and the curvature (`011f3d38`).
const POS_KEY_INTERPOLATIONS: u32 = 0x011f_3ca8;
const POS_KEY_DERIVATIVES: u32 = 0x011f_3c18;
const POS_KEY_CURVATURES: u32 = 0x011f_3d38;
/// The five Gauss-Legendre abscissas (on [0, 1]) and weights of the arc length.
const GAUSS_ABSCISSAS: u32 = 0x011a_8b40;
const GAUSS_WEIGHTS: u32 = 0x011a_8b2c;
/// The `double` tolerance of the arc-length search (`01032980`) and `-1.0f` (`01012054`).
const ARC_LENGTH_TOLERANCE: u32 = 0x0103_2980;
const MINUS_ONE: u32 = 0x0101_2054;
/// The table allocation (`00aa1070`) and free (`00aa10f0`), `operator new` (`00aa13e0`; all
/// `cdecl`, one word), `memcpy` (`00ec44d0`), `_CIsqrt` (`00ec6040`) and `_CIfmod`
/// (`00ec913a`).
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMCPY: u32 = 0x00ec_44d0;
const CRT_SQRT: u32 = 0x00ec_6040;
const CI_FMOD: u32 = 0x00ec_913a;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`cdecl`, the text) and the viewer-string array's `SetSize`
/// (`0096ad30`) and `SetAt` (`0096ae90`, (index, address of the string)).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `NiPathController`'s `NiRTTI` record (`011f3f80`).
const RTTI: u32 = 0x011f_3f80;
/// The destructor body (`00a49d60`), called by address.
const DESTRUCTOR_BODY: u32 = 0x00a4_9d60;

/// Releases a counted object (count at +4; `DeleteThis`, slot +4, at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// The smart-pointer assignment of a counted object to the pointer at `slot`.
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

/// One transfer of `size` bytes through the stream's input (`NiStream::m_pkIstr` +0x24C,
/// `m_pfnRead` +0x8) or output (`m_pkOstr` +0x250, `m_pfnWrite` +0xC): the count word at
/// `count` set to `size`, the bytes moved added to the file's position.
fn transfer(
    e: &mut Engine,
    (file_field, function_field): (u32, u32),
    stream: u32,
    buffer: u32,
    (size, count): (u32, u32),
) {
    let file = e.mem.u32(stream.wrapping_add(file_field));
    let function = e.mem.u32(file.wrapping_add(function_field));
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![file, buffer, size, count, 1u32])
        .u32();
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(done));
}

const READ: (u32, u32) = (0x24c, 8);
const WRITE: (u32, u32) = (0x250, 0xc);

/// The path data's key type, key size and keys (all 0 without path data).
fn path_keys(e: &Engine, this: Ptr) -> (u32, u32, u32) {
    let data = e.mem.u32(this.addr().wrapping_add(PATH_DATA));
    if data == 0 {
        (0, 0, 0)
    } else {
        (
            e.mem.u32(data.wrapping_add(DATA_TYPE)),
            u32::from(e.mem.u8(data.wrapping_add(DATA_KEY_SIZE))),
            e.mem.u32(data.wrapping_add(DATA_KEYS)),
        )
    }
}

/// The path data's key count (0 without path data).
fn path_key_count(e: &Engine, this: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(PATH_DATA));
    if data == 0 {
        0
    } else {
        e.mem.u32(data.wrapping_add(DATA_COUNT))
    }
}

/// The low byte of the flags word (the exe tests its bits through a byte read).
fn flags_byte(e: &Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(FLAGS))
}

// Typed from 00a49c80
/// `NiPathController::ProcessClone` (Xbox PDB; `thiscall`, the cloning process):
/// `NiTimeController::ProcessClone`, then the path and percentage data's own (slot +0x68) when
/// present.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, cloning]);
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(this.addr().wrapping_add(field));
        if object != 0 {
            e.vcall(object, 0x68, &args![cloning]);
        }
    }
}

// Typed from 00a49cc0
/// `NiPathController::RegisterStreamables` (Xbox PDB; `thiscall`, the stream): false when
/// `NiTimeController::RegisterStreamables` says so; otherwise the path and percentage data's own
/// (slot +0x54) when present, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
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

// Typed from 00a49d00
/// The path data's keys (unnamed in the map; `thiscall`, (&keys, &count, &key type, &key size),
/// `RET 0x10`): the four written out, all 0 without path data.
pub fn path_key_info(e: &mut Engine, this: Ptr, keys: Ptr, count: Ptr, key_type: Ptr, size: Ptr) {
    let data = e.mem.u32(this.addr().wrapping_add(PATH_DATA));
    if data == 0 {
        e.mem.set_u32(count.addr(), 0);
        e.mem.set_u32(key_type.addr(), 0);
        e.mem.set_u32(keys.addr(), 0);
        e.mem.set_u8(size.addr(), 0);
        return;
    }
    let value = e.mem.u32(data.wrapping_add(DATA_COUNT));
    e.mem.set_u32(count.addr(), value);
    let value = e.mem.u32(data.wrapping_add(DATA_TYPE));
    e.mem.set_u32(key_type.addr(), value);
    let value = e.mem.u8(data.wrapping_add(DATA_KEY_SIZE));
    e.mem.set_u8(size.addr(), value);
    let value = e.mem.u32(data.wrapping_add(DATA_KEYS));
    e.mem.set_u32(keys.addr(), value);
}

// Typed from 00a49d60
/// `NiPathController`'s destructor body (unnamed in the map; `thiscall`): the vtable, the path
/// and percentage data released and cleared, the partial lengths freed (`00aa10f0`), the two
/// pointers' own destructors (reading the cleared words), then the `NiTimeController` destructor
/// body (a tail jump; its `EAX` is answered).
pub fn destruct(e: &mut Engine, this: Ptr) -> u32 {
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
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]).u32()
}

// Typed from 00a49e10
/// `NiPathController::GenPathInterp` (Xbox PDB; `thiscall`, (result, first, second, ratio),
/// `RET 0x10`): the path's point between the keys `first` and `second` at `ratio` (the key type's
/// interpolation, `011f3ca8`) into `result`; without path data the type, size and keys are 0.
/// Answers `result`.
pub fn gen_path_interp(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    first: u32,
    second: u32,
    ratio: f32,
) -> Ptr {
    let (key_type, size, keys) = path_keys(e, this);
    let key = size.wrapping_mul(first).wrapping_add(keys);
    let next_key = size.wrapping_mul(second).wrapping_add(keys);
    let function = e
        .mem
        .u32(POS_KEY_INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    e.call(
        function,
        &args![x87_quiet_bits(ratio.to_bits()), key, next_key, result],
    );
    result
}

// Typed from 00a4a610
/// The path's speed between the keys `first` and `second` at `ratio` (unnamed in the map;
/// `thiscall`, `RET 0xC`): the key type's derivative (`011f3c18`) into a local vector, whose
/// length (`x*x + y*y + z*z` rounded to a float, through `_CIsqrt`) is answered as a float.
pub fn speed(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    let (key_type, size, keys) = path_keys(e, this);
    let key = size.wrapping_mul(first).wrapping_add(keys);
    let next_key = size.wrapping_mul(second).wrapping_add(keys);
    let function = e
        .mem
        .u32(POS_KEY_DERIVATIVES.wrapping_add(key_type.wrapping_mul(4)));
    let [x, y, z] = e.with_stack(12, |e, vector| {
        e.call(
            function,
            &args![x87_quiet_bits(ratio.to_bits()), key, next_key, vector],
        );
        [0u32, 4, 8].map(|off| x87_load32(e.mem.u32(vector.addr() + off)))
    });
    let xx = x87_mul(x, x);
    let yy = x87_mul(y, y);
    let sum = x87_add(yy, xx);
    let zz = x87_mul(z, z);
    let squared = x87_store32(x87_add(sum, zz));
    let root = e.call(CRT_SQRT, &args![x87_load32(squared)]).f64();
    f32::from_bits(x87_quiet_bits(x87_store32(root)))
}

// Typed from 00a4a6a0
/// The path's length from the key `first` towards `second` up to `ratio` (unnamed in the map;
/// `thiscall`, `RET 0xC`): five-point Gauss-Legendre quadrature of the speed ([`speed`]) at the
/// abscissas (`011a8b40`) scaled by `ratio`, weighted (`011a8b2c`) and summed as a float, times
/// `ratio`.
pub fn length(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    let ratio_bits = ratio.to_bits();
    let mut sum = x87_store32(0.0);
    for offset in (0..0x14u32).step_by(4) {
        let abscissa = e.mem.u32(GAUSS_ABSCISSAS + offset);
        let at = x87_store32(x87_mul(x87_load32(abscissa), x87_m32(ratio_bits)));
        let speed = speed(e, this, first, second, f32::from_bits(x87_quiet_bits(at)));
        let weight = e.mem.u32(GAUSS_WEIGHTS + offset);
        let weighted = x87_mul(x87_load32(speed.to_bits()), x87_m32(weight));
        sum = x87_store32(x87_add(weighted, x87_m32(sum)));
    }
    let length = x87_store32(x87_mul(x87_load32(sum), x87_m32(ratio_bits)));
    f32::from_bits(x87_quiet_bits(length))
}

// Typed from 00a4a710
/// `NiPathController::IsEqual` (Xbox PDB; `thiscall`, the other object):
/// `NiTimeController::IsEqual`; the path and the percentage data equal by their own `IsEqual`
/// (slot +0x5C, run on this controller's data without a null check); the partial lengths present
/// in both or neither, and with both the first count * 4 bytes equal (the count from
/// [`path_key_info`], a word at a time and the rest byte by byte); then the total length, flag bits
/// 0 and 1, the bank direction, flag bits 2 to 5, the bank angle, the smoothing, the follow axis
/// and flag bit 6 (floats by `FUCOMPP`: a NaN is never equal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    for field in [PATH_DATA, PERCENT_DATA] {
        let own = e.mem.u32(this.addr().wrapping_add(field));
        let theirs = e.mem.u32(other.addr().wrapping_add(field));
        if !e.vcall(own, 0x5c, &args![theirs]).bool() {
            return false;
        }
    }
    let own = e.mem.u32(this.addr().wrapping_add(PARTIAL_LENGTHS));
    if (own == 0) != (e.mem.u32(other.addr().wrapping_add(PARTIAL_LENGTHS)) == 0) {
        return false;
    }
    if own != 0 {
        let count = e.with_stack(0x10, |e, locals| {
            let base = locals.addr();
            path_key_info(
                e,
                this,
                Ptr::new(base + 8),
                Ptr::new(base),
                Ptr::new(base + 4),
                Ptr::new(base + 0xc),
            );
            e.mem.u32(base)
        });
        let mut left = count.wrapping_mul(4);
        let mut mine = own;
        let mut theirs = e.mem.u32(other.addr().wrapping_add(PARTIAL_LENGTHS));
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
    let total = x87_load32(e.mem.u32(this.addr().wrapping_add(TOTAL_LENGTH)));
    if !(x87_load32(e.mem.u32(other.addr().wrapping_add(TOTAL_LENGTH))) == total) {
        return false;
    }
    let theirs = flags_byte(e, other);
    let mine = flags_byte(e, this);
    let differs = |bit: u32| ((theirs >> bit) ^ (mine >> bit)) & 1 != 0;
    if differs(0) || differs(1) {
        return false;
    }
    if e.mem.u32(this.addr().wrapping_add(BANK_DIRECTION))
        != e.mem.u32(other.addr().wrapping_add(BANK_DIRECTION))
    {
        return false;
    }
    if differs(2) || differs(3) || differs(4) || differs(5) {
        return false;
    }
    for field in [MAX_BANK_ANGLE, SMOOTHING] {
        let value = x87_load32(e.mem.u32(this.addr().wrapping_add(field)));
        if !(x87_load32(e.mem.u32(other.addr().wrapping_add(field))) == value) {
            return false;
        }
    }
    if e.mem.u16(this.addr().wrapping_add(FOLLOW_AXIS))
        != e.mem.u16(other.addr().wrapping_add(FOLLOW_AXIS))
    {
        return false;
    }
    !differs(6)
}

// Typed from 00a4a8c0
/// `NiPathController::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a49d60`, then the sized delete (`00aa1460`, `(this, size)`) of 0x64 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a4a8e0
/// The path's total length (unnamed in the map; `thiscall`): while `m_fTotalLength` is below
/// 0 the partial lengths are rebuilt (the old table freed, one float per key allocated, the
/// first 0, each next one the previous plus the length of that segment from [`length`] with
/// ratio 1) and the last becomes the total. Answers the total. With no keys the loop runs to the
/// count's wrap-around and the total is read from the word before the table, as the exe does.
pub fn total_length(e: &mut Engine, this: Ptr) -> f32 {
    let at = this.addr();
    let total = e.mem.u32(at.wrapping_add(TOTAL_LENGTH));
    if 0.0 > x87_load32(total) {
        let count = path_key_count(e, this);
        let old = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        e.call(TABLE_FREE, &args![old]);
        let bytes = count.wrapping_mul(4);
        let lengths = e.call(TABLE_ALLOCATE, &args![bytes]).u32();
        e.mem.set_u32(at.wrapping_add(PARTIAL_LENGTHS), lengths);
        e.mem.set_u32(lengths, x87_store32(0.0));
        let last = count.wrapping_sub(1);
        if last != 0 {
            let mut index = 0u32;
            loop {
                let next = index.wrapping_add(1);
                let segment = length(e, this, index, next, 1.0);
                let segment = x87_store32(x87_load32(segment.to_bits()));
                let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
                let slot = lengths.wrapping_add(index.wrapping_mul(4));
                let sum = x87_add(x87_load32(e.mem.u32(slot)), x87_m32(segment));
                e.mem.set_u32(slot.wrapping_add(4), x87_store32(sum));
                index = next;
                if index >= last {
                    break;
                }
            }
        }
        let lengths = e.mem.u32(at.wrapping_add(PARTIAL_LENGTHS));
        let last_length = e.mem.u32(lengths.wrapping_add(bytes).wrapping_sub(4));
        e.mem
            .set_u32(at.wrapping_add(TOTAL_LENGTH), x87_quiet_bits(last_length));
    }
    f32::from_bits(x87_quiet_bits(e.mem.u32(at.wrapping_add(TOTAL_LENGTH))))
}

// Typed from 00a4a980
/// The constant-speed segment search (unnamed in the map; `thiscall`, (time, &first, &second,
/// &ratio), `RET 0x10`): the keys and the ratio between them at which the path has covered the
/// fraction `time` of its total length. Time 0 answers (0, 1, 0); a negative time is folded with
/// `_CIfmod(time, 1) + 1`; time 1 answers (count - 2, count - 1, 1); a time above 1 is folded with
/// `_CIfmod(time, 1)`. The partial lengths give the segment holding `time * total` and a linear
/// first guess (0 and the segment past the end when none holds it), refined by up to 32 Newton
/// steps (segment length [`length`] against the distance into the segment, over the speed
/// [`speed`]) until the error is within 0.0001 (`01032980`).
pub fn constant_speed_segment(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    first_out: Ptr,
    second_out: Ptr,
    ratio_out: Ptr,
) {
    let count = path_key_count(e, this);
    let mut current = x87_load32(time.to_bits());
    if current == 0.0 {
        e.mem.set_u32(first_out.addr(), 0);
        e.mem.set_u32(second_out.addr(), 1);
        e.mem.set_u32(ratio_out.addr(), x87_store32(0.0));
        return;
    }
    if current < 0.0 {
        let folded = e.call(CI_FMOD, &args![current, 1.0f64]).f64();
        let folded = x87_load32(x87_store32(folded));
        current = x87_load32(x87_store32(x87_add(folded, 1.0)));
    }
    if current == 1.0 {
        e.mem.set_u32(first_out.addr(), count.wrapping_sub(2));
        e.mem.set_u32(second_out.addr(), count.wrapping_sub(1));
        e.mem.set_u32(ratio_out.addr(), x87_store32(1.0));
        return;
    }
    if 1.0 < current {
        let folded = e.call(CI_FMOD, &args![current, 1.0f64]).f64();
        current = x87_load32(x87_store32(folded));
    }
    let total = e.mem.u32(this.addr().wrapping_add(TOTAL_LENGTH));
    let distance = x87_store32(x87_mul(current, x87_m32(total)));
    let mut into_segment = x87_store32(0.0);
    let mut ratio = into_segment;
    let mut first = 0u32;
    let mut second = 1u32;
    let last = count.wrapping_sub(1);
    if last != 0 {
        let lengths = e.mem.u32(this.addr().wrapping_add(PARTIAL_LENGTHS));
        loop {
            let next = e
                .mem
                .u32(lengths.wrapping_add(first.wrapping_mul(4)).wrapping_add(4));
            if x87_load32(next) >= x87_load32(distance) {
                let lengths = e.mem.u32(this.addr().wrapping_add(PARTIAL_LENGTHS));
                let start = e.mem.u32(lengths.wrapping_add(first.wrapping_mul(4)));
                let end = e.mem.u32(lengths.wrapping_add(second.wrapping_mul(4)));
                into_segment = x87_store32(x87_sub(x87_load32(distance), x87_m32(start)));
                let span = x87_sub(x87_load32(end), x87_m32(start));
                ratio = x87_store32(x87_div(x87_load32(into_segment), span));
                break;
            }
            first = first.wrapping_add(1);
            second = second.wrapping_add(1);
            if first >= last {
                break;
            }
        }
    }
    let tolerance = e.mem.f64(ARC_LENGTH_TOLERANCE);
    let mut steps = 0u32;
    loop {
        let guess = f32::from_bits(x87_quiet_bits(ratio));
        let length = length(e, this, first, second, guess);
        let error = x87_store32(x87_sub(x87_load32(length.to_bits()), x87_m32(into_segment)));
        let error = x87_load32(error);
        let magnitude = x87_store32(error.abs());
        if x87_load32(magnitude) <= tolerance {
            break;
        }
        let speed = speed(e, this, first, second, guess);
        let step = x87_div(error, x87_load32(speed.to_bits()));
        ratio = x87_store32(x87_sub(x87_load32(ratio), step));
        steps += 1;
        if steps >= 0x20 {
            break;
        }
    }
    e.mem.set_u32(first_out.addr(), first);
    e.mem.set_u32(second_out.addr(), second);
    e.mem.set_u32(ratio_out.addr(), x87_quiet_bits(ratio));
}

// Typed from 00a4ab50
/// The path segment for `time` (unnamed in the map; `thiscall`, (time, &first, &second, &ratio),
/// `RET 0x10`): with constant speed (flag bit 4) the arc-length search
/// [`constant_speed_segment`], its first key kept as `m_uiLastPathIdx`. Otherwise, by the key
/// times (each key's first float): at or before the first key (0, 1, 0); at or after the last
/// (count - 2, count - 1, 1); else from `m_uiLastPathIdx` on (wrapping to 0 once) the first key
/// equal to `time` or followed by a later key, kept as `m_uiLastPathIdx`, and the ratio
/// `(time - t[first]) / (t[second] - t[first])` (with `second` 0 when no key matched). Without
/// path data the keys are read at address 0, as the exe does.
pub fn segment(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    first_out: Ptr,
    second_out: Ptr,
    ratio_out: Ptr,
) {
    if (flags_byte(e, this) >> 4) & 1 != 0 {
        constant_speed_segment(e, this, time, first_out, second_out, ratio_out);
        let first = e.mem.u32(first_out.addr());
        e.mem
            .set_u32(this.addr().wrapping_add(LAST_PATH_INDEX), first);
        return;
    }
    let count = path_key_count(e, this);
    let (_, size, keys) = path_keys(e, this);
    let time = x87_load32(time.to_bits());
    let key_time = |e: &Engine, index: u32| e.mem.u32(size.wrapping_mul(index).wrapping_add(keys));
    if x87_load32(e.mem.u32(keys)) >= time {
        e.mem.set_u32(first_out.addr(), 0);
        e.mem.set_u32(second_out.addr(), 1);
        e.mem.set_u32(ratio_out.addr(), x87_store32(0.0));
        return;
    }
    if x87_load32(key_time(e, count.wrapping_sub(1))) <= time {
        e.mem.set_u32(first_out.addr(), count.wrapping_sub(2));
        e.mem.set_u32(second_out.addr(), count.wrapping_sub(1));
        e.mem.set_u32(ratio_out.addr(), x87_store32(1.0));
        return;
    }
    let mut first = e.mem.u32(this.addr().wrapping_add(LAST_PATH_INDEX));
    let mut second = 0u32;
    let mut first_pass = true;
    let last = count.wrapping_sub(1);
    if first < last {
        loop {
            let at = x87_load32(key_time(e, first));
            let found = if at == time {
                true
            } else if at < time {
                x87_load32(key_time(e, first.wrapping_add(1))) > time
            } else {
                false
            };
            if found {
                second = first.wrapping_add(1);
                e.mem
                    .set_u32(this.addr().wrapping_add(LAST_PATH_INDEX), first);
                break;
            }
            if first == count.wrapping_sub(2) && first_pass {
                first = 0;
                first_pass = false;
            } else {
                first = first.wrapping_add(1);
            }
            if first >= last {
                break;
            }
        }
    }
    let start = key_time(e, first);
    let end = key_time(e, second);
    let elapsed = x87_sub(time, x87_m32(start));
    let span = x87_sub(x87_load32(end), x87_m32(start));
    e.mem
        .set_u32(ratio_out.addr(), x87_store32(x87_div(elapsed, span)));
    e.mem.set_u32(first_out.addr(), first);
    e.mem.set_u32(second_out.addr(), second);
}

// Typed from 00a4acb0
/// `NiPathController::LoadBinary` (Xbox PDB; `thiscall`, the stream):
/// `NiTimeController::LoadBinary`; files older than version `0x0A000102` (`NiStream` +0xD8)
/// take the flags from the stream's `m_usNiTimeControllerFlags` (+0x286) shifted right by 5,
/// newer ones read them (2 bytes); then the bank direction (4 bytes, through a local), the bank
/// angle and smoothing (4 bytes each), the follow axis (2 bytes), and the link IDs of the two data
/// objects (`00a645b0`, twice). The count word is the stream argument's own stack slot.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    e.with_stack(8, |e, slots| {
        let local = slots.addr();
        let count = local + 4;
        if e.mem.u32(stream + 0xd8) < 0x0a00_0102 {
            let flags = e.mem.u16(stream + 0x286) >> 5;
            e.mem.set_u16(t + FLAGS, flags);
        } else {
            transfer(e, READ, stream, t + FLAGS, (2, count));
        }
        transfer(e, READ, stream, local, (4, count));
        let bank = e.mem.u32(local);
        e.mem.set_u32(t + BANK_DIRECTION, bank);
        transfer(e, READ, stream, t + MAX_BANK_ANGLE, (4, count));
        transfer(e, READ, stream, t + SMOOTHING, (4, count));
        transfer(e, READ, stream, t + FOLLOW_AXIS, (2, count));
    });
    e.call(STREAM_READ_LINK_ID, &args![stream]);
    e.call(STREAM_READ_LINK_ID, &args![stream]);
}

// Typed from 00a4adc0
/// `NiPathController::LinkObject` (Xbox PDB; `thiscall`, the stream):
/// `NiTimeController::LinkObject`, the path and percentage data from the stream's next linked
/// objects (counted assignment), the "lengths stale" flag (bit 0) set; with constant speed
/// (bit 4) the total length is recomputed ([`total_length`]) and bit 0 cleared. With path data
/// holding keys, the key type's function at `011f3d38` (`(keys, count)`) gives
/// `m_fMaxCurvature`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let path = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_counted(e, t + PATH_DATA, path);
    let percentage = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_counted(e, t + PERCENT_DATA, percentage);
    let flags = e.mem.u16(t + FLAGS) | 1;
    e.mem.set_u16(t + FLAGS, flags);
    if (flags.to_le_bytes()[0] >> 4) & 1 != 0 && flags_byte(e, this) & 1 != 0 {
        let total = total_length(e, this);
        e.mem
            .set_u32(t + TOTAL_LENGTH, x87_store32(x87_load32(total.to_bits())));
        let flags = e.mem.u16(t + FLAGS) & 0xfffe;
        e.mem.set_u16(t + FLAGS, flags);
    }
    let data = e.mem.u32(t + PATH_DATA);
    if data != 0 {
        let count = e.mem.u32(data.wrapping_add(DATA_COUNT));
        let key_type = e.mem.u32(data.wrapping_add(DATA_TYPE));
        let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
        if count != 0 {
            let function = e
                .mem
                .u32(POS_KEY_CURVATURES.wrapping_add(key_type.wrapping_mul(4)));
            let curvature = e.call(function, &args![keys, count]).f64();
            e.mem.set_u32(t + MAX_CURVATURE, x87_store32(curvature));
        }
    }
}

// Typed from 00a4aeb0
/// `NiPathController::SaveBinary` (Xbox PDB; `thiscall`, the stream):
/// `NiTimeController::SaveBinary`, then the flags (2 bytes), the bank direction, the bank angle
/// and the smoothing (4 bytes each) and the follow axis (2 bytes), the count word being the
/// stream argument's own stack slot; then the stream's `SaveLinkID` (slot +0x30) of the path and
/// the percentage data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        let count = count.addr();
        transfer(e, WRITE, stream, t + FLAGS, (2, count));
        transfer(e, WRITE, stream, t + BANK_DIRECTION, (4, count));
        transfer(e, WRITE, stream, t + MAX_BANK_ANGLE, (4, count));
        transfer(e, WRITE, stream, t + SMOOTHING, (4, count));
        transfer(e, WRITE, stream, t + FOLLOW_AXIS, (2, count));
    });
    for field in [PATH_DATA, PERCENT_DATA] {
        let object = e.mem.u32(t.wrapping_add(field));
        e.vcall(stream, 0x30, &args![object]);
    }
}

// Typed from 00a4afa0
/// `NiPathController::Update` (Xbox PDB; `thiscall`, the update data, whose first float is the
/// time): with percentage data holding keys and path data holding keys, and
/// [`controllers::dont_do_update`] saying to go on, the percentage at the scaled time
/// (`NiFloatKey::GenInterp` on the percentage keys, the last index at +0x3C, but the key size
/// passed is the path data's), its path segment ([`segment`], the ratio in the update argument's
/// own stack slot), with flag bit 5 the frame ([`calc_ref_frame`]) stored as the target's
/// rotation (+0x34, nine floats), and the point ([`gen_path_interp`]) as the target's translation
/// (+0x58).
pub fn update(e: &mut Engine, this: Ptr, update: u32) {
    let t = this.addr();
    let percentage = e.mem.u32(t + PERCENT_DATA);
    if percentage == 0 {
        return;
    }
    let key_type = e.mem.u32(percentage.wrapping_add(DATA_TYPE));
    let keys = e.mem.u32(percentage.wrapping_add(DATA_KEYS));
    let count = e.mem.u32(percentage.wrapping_add(DATA_COUNT));
    if keys == 0 {
        return;
    }
    let path = e.mem.u32(t + PATH_DATA);
    if path == 0 {
        return;
    }
    let path_size = u32::from(e.mem.u8(path.wrapping_add(DATA_KEY_SIZE)));
    if e.mem.u32(path.wrapping_add(DATA_KEYS)) == 0 {
        return;
    }
    let time = x87_quiet_bits(e.mem.u32(update));
    if typed_call!(
        FAMILY,
        0x00a3_6250,
        controllers::dont_do_update(e, this, f32::from_bits(time))
    ) {
        return;
    }
    // Locals: the first key, the second key, the point, the matrix; then the update
    // argument's slot, which receives the ratio.
    e.with_stack(0x40, |e, locals| {
        let base = locals.addr();
        let first_slot = base;
        let second_slot = base + 4;
        let point = base + 8;
        let matrix = base + 0x14;
        let ratio_slot = base + 0x38;
        let scaled = x87_quiet_bits(e.mem.u32(t + SCALED_TIME));
        let value = e
            .call(
                FLOAT_KEY_GEN_INTERP,
                &args![
                    scaled,
                    keys,
                    key_type,
                    count,
                    t + LAST_PERCENT_INDEX,
                    path_size
                ],
            )
            .f64();
        e.mem.set_u32(ratio_slot, x87_store32(value));
        let percent = f32::from_bits(x87_quiet_bits(e.mem.u32(ratio_slot)));
        segment(
            e,
            this,
            percent,
            Ptr::new(first_slot),
            Ptr::new(second_slot),
            Ptr::new(ratio_slot),
        );
        let second = e.mem.u32(second_slot);
        if (flags_byte(e, this) >> 5) & 1 != 0 {
            let ratio = f32::from_bits(x87_quiet_bits(e.mem.u32(ratio_slot)));
            let first = e.mem.u32(first_slot);
            calc_ref_frame(e, this, first, second, ratio, Ptr::new(matrix));
            let target = e.mem.u32(t + TARGET);
            for word in 0..9u32 {
                let value = e.mem.u32(matrix + 4 * word);
                e.mem.set_u32(target + 0x34 + 4 * word, value);
            }
        }
        let ratio = f32::from_bits(x87_quiet_bits(e.mem.u32(ratio_slot)));
        let first = e.mem.u32(first_slot);
        gen_path_interp(e, this, Ptr::new(point), first, second, ratio);
        let target = e.mem.u32(t + TARGET);
        for word in 0..3u32 {
            let value = e.mem.u32(point + 4 * word);
            e.mem.set_u32(target + 0x58 + 4 * word, value);
        }
    });
}

// Typed from 00a4b0b0
/// `NiPathController`'s member copy (unnamed in the map; `thiscall`, (destination, cloning),
/// `RET 8`): `NiTimeController`'s copy, the flags word, clones (slot +0x48) of the path and
/// percentage data assigned as counted pointers, flag bits 2 and 3, the bank direction, bit 4
/// (with it set and the destination's bit 0 set the total length is recomputed and bit 0
/// cleared), bit 5, the bank angle and smoothing (through the x87 stack), the follow axis, bits 6
/// and 1, the partial lengths duplicated (`00aa1070` and `memcpy`, one float per path key) when
/// present, and the total length.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    let from = this.addr();
    let to = destination.addr();
    e.call(
        TIME_CONTROLLER_COPY_MEMBERS,
        &args![this, destination, cloning],
    );
    let flags = e.mem.u16(from + FLAGS);
    e.mem.set_u16(to + FLAGS, flags);
    for (offset, field) in [(PATH_DATA, PATH_DATA), (PERCENT_DATA, PERCENT_DATA)] {
        let object = e.mem.u32(from.wrapping_add(field));
        if object != 0 {
            let clone = e.vcall(object, 0x48, &args![cloning]).u32();
            assign_counted(e, to + offset, clone);
        }
    }
    let copy_bit = |e: &mut Engine, bit: u32| {
        let source = flags_byte(e, this);
        let flags = e.mem.u16(to + FLAGS);
        let flags = if (source >> bit) & 1 != 0 {
            flags | (1u16 << bit)
        } else {
            flags & !(1u16 << bit)
        };
        e.mem.set_u16(to + FLAGS, flags);
    };
    copy_bit(e, 2);
    copy_bit(e, 3);
    let bank = e.mem.u32(from + BANK_DIRECTION);
    e.mem.set_u32(to + BANK_DIRECTION, bank);
    if (flags_byte(e, this) >> 4) & 1 != 0 {
        let flags = e.mem.u16(to + FLAGS) | 0x10;
        e.mem.set_u16(to + FLAGS, flags);
        if flags_byte(e, destination) & 1 != 0 {
            let total = total_length(e, destination);
            e.mem
                .set_u32(to + TOTAL_LENGTH, x87_store32(x87_load32(total.to_bits())));
            let flags = e.mem.u16(to + FLAGS) & 0xfffe;
            e.mem.set_u16(to + FLAGS, flags);
        }
    } else {
        let flags = e.mem.u16(to + FLAGS) & 0xffef;
        e.mem.set_u16(to + FLAGS, flags);
    }
    copy_bit(e, 5);
    for field in [MAX_BANK_ANGLE, SMOOTHING] {
        let value = x87_quiet_bits(e.mem.u32(from + field));
        e.mem.set_u32(to + field, value);
    }
    let axis = e.mem.u16(from + FOLLOW_AXIS);
    e.mem.set_u16(to + FOLLOW_AXIS, axis);
    copy_bit(e, 6);
    copy_bit(e, 1);
    if e.mem.u32(from + PARTIAL_LENGTHS) != 0 {
        let bytes = path_key_count(e, this).wrapping_mul(4);
        let copy = e.call(TABLE_ALLOCATE, &args![bytes]).u32();
        e.mem.set_u32(to + PARTIAL_LENGTHS, copy);
        let lengths = e.mem.u32(from + PARTIAL_LENGTHS);
        e.call(MEMCPY, &args![copy, lengths, bytes]);
    }
    let total = x87_quiet_bits(e.mem.u32(from + TOTAL_LENGTH));
    e.mem.set_u32(to + TOTAL_LENGTH, total);
}

/// The members a new controller gets after the `NiTimeController` constructor (as
/// `create_clone` and the creation function store them): the vtable, no data, bank angle,
/// smoothing and curvature 0, flags 3, total length -1 (`01012054`), indices 0, bank direction
/// 1, follow axis 0, no partial lengths.
fn init_path_controller(e: &mut Engine, object: u32) {
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + PATH_DATA, 0);
    e.mem.set_u32(object + PERCENT_DATA, 0);
    let zero = x87_store32(0.0);
    e.mem.set_u32(object + MAX_BANK_ANGLE, zero);
    e.mem.set_u32(object + SMOOTHING, zero);
    e.mem.set_u32(object + MAX_CURVATURE, zero);
    e.mem.set_u16(object + FLAGS, 3);
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    e.mem.set_u32(object + TOTAL_LENGTH, minus_one);
    e.mem.set_u32(object + LAST_PATH_INDEX, 0);
    e.mem.set_u32(object + LAST_PERCENT_INDEX, 0);
    e.mem.set_u32(object + BANK_DIRECTION, 1);
    e.mem.set_u16(object + FOLLOW_AXIS, 0);
    e.mem.set_u32(object + PARTIAL_LENGTHS, 0);
}

// Typed from 00a4b270
/// Unnamed in the engine map (a function Ghidra did not create; by its body the creation
/// function of `NiPathController`): a 0x64-byte controller built as `create_clone` builds one,
/// or null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    init_path_controller(e, object);
    Ptr::new(object)
}

// Typed from 00a4b2e0
/// `NiPathController::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiTimeController::GetViewerStrings`, then the class name (the first word of the `NiRTTI`
/// record at `011f3f80`) appended: the array grown by its step when full, then `SetAt` at the old
/// size with the address of the string's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_SET_SIZE, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a4b330
/// `NiPathController::CreateClone` (Xbox PDB; `thiscall`, the cloning process): a new
/// 0x64-byte controller (`operator new`, the `NiTimeController` constructor and the members a
/// new one gets) given this one's members ([`copy_members`], also run with a null clone when the
/// allocation fails). Answers the clone or null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object != 0 {
        init_path_controller(e, object);
    }
    copy_members(e, this, Ptr::new(object), cloning);
    Ptr::new(object)
}

/// The rotation matrix a frame starts from (`011a9448`, nine floats), the point
/// `NiPoint3::UnitCross` runs on for the unbanked frame (`011a9484`) and the float `4 / pi`
/// (`01097304`).
const REF_FRAME_DEFAULT_MATRIX: u32 = 0x011a_9448;
const REF_FRAME_UP: u32 = 0x011a_9484;
const FOUR_OVER_PI: u32 = 0x0109_7304;
/// `00a277c0` (unnamed in the map; `cdecl`, (ratio, key, next key, key type, &tangent, &second
/// vector, &third vector, &curvature)): the path's frame vectors and curvature between two
/// position keys.
const POS_KEY_FRAME: u32 = 0x00a2_77c0;
/// `NiPoint3::UnitCross` (`0053d1a0`, `thiscall` on a point, (result, other)).
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
/// Unnamed in the map, by their bodies: a point times a float (`004a3760`, `cdecl`, (result,
/// factor, &point)), the sum of two points (`00439e90`, `thiscall`, (result, &other)), the cross
/// product (`004b3800`, `thiscall`, (result, &other)), all answering the result; `004a0c10`
/// (`thiscall` on a point): its unitizing; `004168a0` (`thiscall` on a matrix, (angle, axis x,
/// y, z)): the rotation about an axis.
const POINT_SCALE: u32 = 0x004a_3760;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const POINT_CROSS: u32 = 0x004b_3800;
const MATRIX_MAKE_ROTATION: u32 = 0x0041_68a0;
/// `NiMatrix3::operator*` (`0043f8d0`, `thiscall` on the left matrix, (result, &right); answers
/// the result) and `_CIatan` (`00ec9050`, ST0).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const CI_ATAN: u32 = 0x00ec_9050;
/// The controller's bank scale `static` and its initialization guard (the interpolator's own are
/// `011f3e40` and `011f3e44`).
const BANK_SCALE: u32 = 0x011f_3f78;
const BANK_SCALE_GUARD: u32 = 0x011f_3f7c;

// Typed from 00a49e70
/// `NiPathController::CalcRefFrame` (Xbox PDB; `thiscall`, (first key, second key, ratio,
/// &matrix), `RET 0x10`): the path's frame at `ratio` between the two keys. The exe's body is
/// `NiPathInterpolator::CalcRefFrame`'s (`00a3de50`) instruction by instruction with this class's
/// offsets (path data +0x40, flags +0x34, bank angle +0x50, smoothing +0x54, follow axis +0x58,
/// maximum curvature +0x5c, bank direction +0x60; the bank scale `static` at `011f3f78`, guard
/// `011f3f7c`), which [`build_frame`] describes.
pub fn calc_ref_frame(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32, matrix: Ptr) {
    let at = this.addr();
    // The function's stack frame: the 0xF8 bytes below the arguments, the offsets the exe's own
    // (relative to its stack pointer after the prologue).
    e.with_stack(0xf8, |e, frame| {
        let b = frame.addr();
        let l = |k: u32| b + k;
        let m = l(0x4c);
        for word in 0..9 {
            let value = e.mem.u32(REF_FRAME_DEFAULT_MATRIX + 4 * word);
            e.mem.set_u32(m + 4 * word, value);
        }
        let data = e.mem.u32(at + PATH_DATA);
        if data != 0 {
            let count = e.mem.u32(data + DATA_COUNT);
            let key_type = e.mem.u32(data + DATA_TYPE);
            let size = u32::from(e.mem.u8(data + DATA_KEY_SIZE));
            let keys = e.mem.u32(data + DATA_KEYS);
            e.mem.set_u32(l(0x1c), count);
            if count >= 2 {
                build_frame(e, at, (first, second, ratio), (keys, size, key_type), b);
            }
        }
        for word in 0..9 {
            let value = e.mem.u32(m + 4 * word);
            e.mem.set_u32(matrix.addr() + 4 * word, value);
        }
    });
}

/// [`calc_ref_frame`] for path data of at least two keys: everything but the default matrix and
/// the final copy. `b` is the base of the exe's stack frame.
fn build_frame(
    e: &mut Engine,
    this: u32,
    (first, second, ratio): (u32, u32, f32),
    (keys, size, key_type): (u32, u32, u32),
    b: u32,
) {
    let l = |k: u32| b + k;
    let float = |e: &Engine, k: u32| x87_load32(e.mem.u32(b + k));
    let set_float = |e: &mut Engine, k: u32, value: f64| e.mem.set_u32(b + k, x87_store32(value));
    let quiet = |e: &Engine, k: u32| x87_quiet_bits(e.mem.u32(b + k));
    let copy = |e: &mut Engine, to: u32, from: u32| {
        let word = x87_quiet_bits(e.mem.u32(b + from));
        e.mem.set_u32(b + to, word);
    };
    let negate = |e: &mut Engine, to: u32, from: u32| {
        let value = -x87_load32(e.mem.u32(b + from));
        e.mem.set_u32(b + to, x87_store32(value));
    };
    let flags_now = e.mem.u8(this + FLAGS);
    let count = e.mem.u32(l(0x1c));
    let r = x87_load32(x87_quiet_bits(ratio.to_bits()));
    let key = |index: u32| size.wrapping_mul(index).wrapping_add(keys);
    // The matrix columns, by the offsets of their three entries.
    const COLUMN_0: [u32; 3] = [0x4c, 0x58, 0x64];
    const COLUMN_1: [u32; 3] = [0x50, 0x5c, 0x68];
    const COLUMN_2: [u32; 3] = [0x54, 0x60, 0x6c];
    if (flags_now >> 2) & 1 != 0 {
        let key1 = key(first);
        let key2 = key(second);
        e.mem.set_u32(l(0x88), key2);
        e.mem.set_u32(l(0x20), key1);
        e.call(
            POS_KEY_FRAME,
            &args![
                x87_store32(r),
                key1,
                key2,
                key_type,
                l(0x70),
                l(0x40),
                l(0x7c),
                l(0x24)
            ],
        );
        let s = x87_load32(e.mem.u32(this + SMOOTHING));
        if !(0.0 == x87_m32(e.mem.u32(this + SMOOTHING))) {
            let one_minus_s = x87_sub(1.0, s);
            if one_minus_s <= r {
                // The ratio is in the end zone: blend with the next segment.
                let wraps = (e.mem.u8(this + FLAGS) >> 1) & 1 == 0;
                let index = if wraps && second == count.wrapping_sub(1) {
                    0
                } else {
                    second
                };
                e.mem.set_u32(l(0x2c), index);
                if index < count.wrapping_sub(1) {
                    let one_minus_r = x87_sub(1.0, r);
                    let s = x87_load32(e.mem.u32(this + SMOOTHING));
                    let sum = x87_add(one_minus_r, s);
                    let s = x87_load32(e.mem.u32(this + SMOOTHING));
                    let weight = x87_div(sum, x87_add(s, s));
                    let key2 = e.mem.u32(l(0x88));
                    let key1 = e.mem.u32(l(0x20));
                    set_float(e, 0x1c, weight);
                    let other = x87_sub(1.0, float(e, 0x1c));
                    set_float(e, 0x30, other);
                    let start = x87_sub(1.0, x87_m32(e.mem.u32(this + SMOOTHING)));
                    set_float(e, 0x20, start);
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
                    let smoothing = x87_quiet_bits(e.mem.u32(this + SMOOTHING));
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
                    blend_finish(e, b, sum);
                }
            } else if s >= r {
                // The ratio is in the start zone: blend with the previous segment.
                let wraps = (e.mem.u8(this + FLAGS) >> 1) & 1 == 0;
                let index = if wraps && first == 0 {
                    count.wrapping_sub(1)
                } else {
                    first
                };
                e.mem.set_u32(l(0x2c), index);
                if index >= 1 {
                    let s = x87_load32(e.mem.u32(this + SMOOTHING));
                    let difference = x87_sub(s, r);
                    let key2 = e.mem.u32(l(0x88));
                    let s = x87_load32(e.mem.u32(this + SMOOTHING));
                    let weight = x87_div(difference, x87_add(s, s));
                    let key1 = e.mem.u32(l(0x20));
                    set_float(e, 0x30, weight);
                    let other = x87_sub(1.0, x87_m32(e.mem.u32(l(0x30))));
                    set_float(e, 0x1c, other);
                    let smoothing = x87_quiet_bits(e.mem.u32(this + SMOOTHING));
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
                    let end = x87_sub(1.0, x87_load32(e.mem.u32(this + SMOOTHING)));
                    set_float(e, 0x20, end);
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
                    blend_finish(e, b, sum);
                }
            }
        }
        // Columns: the tangent, minus the second vector, minus the third.
        for (row, from) in (0u32..3).zip([0x70u32, 0x74, 0x78]) {
            copy(e, COLUMN_0[row as usize], from);
        }
        for (row, from) in (0u32..3).zip([0x40u32, 0x44, 0x48]) {
            negate(e, 0x10 + 4 * row, from);
        }
        for (row, column) in (0u32..3).zip(COLUMN_1) {
            copy(e, column, 0x10 + 4 * row);
        }
        for (row, from) in (0u32..3).zip([0x7cu32, 0x80, 0x84]) {
            negate(e, 0x10 + 4 * row, from);
        }
        for (row, column) in (0u32..3).zip(COLUMN_2) {
            copy(e, column, 0x10 + 4 * row);
        }
    } else {
        e.call(
            POS_KEY_FRAME,
            &args![
                x87_store32(r),
                key(first),
                key(second),
                key_type,
                l(0x70),
                l(0x40),
                l(0x7c),
                l(0x24)
            ],
        );
        for (row, from) in (0u32..3).zip([0x70u32, 0x74, 0x78]) {
            copy(e, COLUMN_0[row as usize], from);
        }
        e.call(POINT_UNIT_CROSS, &args![REF_FRAME_UP, l(0x34), l(0x70)]);
        for (row, from) in (0u32..3).zip([0x34u32, 0x38, 0x3c]) {
            copy(e, COLUMN_1[row as usize], from);
        }
        let (cx, cy, cz) = (float(e, 0x34), float(e, 0x38), float(e, 0x3c));
        let (tx, ty, tz) = (float(e, 0x70), float(e, 0x74), float(e, 0x78));
        let x = x87_sub(x87_mul(cz, ty), x87_mul(cy, tz));
        set_float(e, 0x10, x);
        let y = x87_sub(x87_mul(tz, cx), x87_mul(cz, tx));
        set_float(e, 0x14, y);
        let z = x87_sub(x87_mul(cy, tx), x87_mul(cx, ty));
        set_float(e, 0x18, z);
        for (row, column) in (0u32..3).zip(COLUMN_2) {
            copy(e, column, 0x10 + 4 * row);
        }
    }
    // The tangent as the FPU still holds it (the floats loaded from it).
    let tangent = [quiet(e, 0x70), quiet(e, 0x74), quiet(e, 0x78)];
    let flags = e.mem.u8(this + FLAGS);
    if (flags >> 6) & 1 != 0 {
        for (row, value) in (0u32..3).zip(tangent) {
            let value = -x87_load32(value);
            e.mem.set_u32(l(0x10 + 4 * row), x87_store32(value));
        }
        for (row, column) in (0u32..3).zip(COLUMN_0) {
            copy(e, column, 0x10 + 4 * row);
        }
        for (row, column) in (0u32..3).zip(COLUMN_1) {
            negate(e, 0x10 + 4 * row, column);
        }
        for (row, column) in (0u32..3).zip(COLUMN_1) {
            copy(e, column, 0x10 + 4 * row);
        }
    }
    let axis = e.mem.u16(this + FOLLOW_AXIS) as i16;
    let swapped = match axis {
        1 => Some(COLUMN_1),
        2 => Some(COLUMN_2),
        _ => None,
    };
    if let Some(column) = swapped {
        for (row, column) in (0u32..3).zip(COLUMN_0) {
            copy(e, 0x10 + 4 * row, column);
        }
        for (row, from) in (0u32..3).zip(column) {
            negate(e, 0x34 + 4 * row, from);
        }
        for (row, column) in (0u32..3).zip(COLUMN_0) {
            copy(e, column, 0x34 + 4 * row);
        }
        for (row, from) in (0u32..3).zip(column) {
            copy(e, from, 0x10 + 4 * row);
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
    let direction = f64::from(e.mem.u32(this + BANK_DIRECTION) as i32);
    let angle = x87_mul(direction, x87_m32(e.mem.u32(this + MAX_BANK_ANGLE)));
    set_float(e, 0x28, angle);
    let curvature = float(e, 0x24);
    if x87_load32(e.mem.u32(this + MAX_CURVATURE)) > curvature {
        let part = x87_div(curvature, x87_m32(e.mem.u32(this + MAX_CURVATURE)));
        set_float(e, 0x20, part);
        let turned = e.call(CI_ATAN, &args![float(e, 0x20)]).f64();
        set_float(e, 0x20, turned);
        let scaled = x87_mul(float(e, 0x20), x87_m32(e.mem.u32(BANK_SCALE)));
        let scaled = x87_mul(scaled, x87_m32(e.mem.u32(l(0x28))));
        set_float(e, 0x28, scaled);
    }
    e.call(
        MATRIX_MAKE_ROTATION,
        &args![l(0xb0), quiet(e, 0x28), tangent[0], tangent[1], tangent[2]],
    );
    let product = e
        .call(MATRIX_MULTIPLY, &args![l(0xb0), l(0xd4), l(0x4c)])
        .u32();
    for word in 0..9 {
        let value = e.mem.u32(product + 4 * word);
        e.mem.set_u32(l(0x4c) + 4 * word, value);
    }
}

/// The end of either smoothing blend: the sum (at `sum`) becomes the second vector, which is
/// unitized (`004a0c10`); the curvature becomes the blend `d0 * c8 + dc * d4` (the other
/// segment's curvature and its weight, this segment's weight and curvature) and the third vector
/// the tangent crossed with the second (`004b3800`).
fn blend_finish(e: &mut Engine, b: u32, sum: u32) {
    for word in 0..3 {
        let value = e.mem.u32(sum + 4 * word);
        e.mem.set_u32(b + 0x40 + 4 * word, value);
    }
    e.call(POINT_UNITIZE, &args![b + 0x40]);
    let other = x87_mul(
        x87_load32(e.mem.u32(b + 0x28)),
        x87_m32(e.mem.u32(b + 0x30)),
    );
    let own = x87_mul(
        x87_load32(e.mem.u32(b + 0x1c)),
        x87_m32(e.mem.u32(b + 0x24)),
    );
    e.mem.set_u32(b + 0x24, x87_store32(x87_add(other, own)));
    let cross = e
        .call(POINT_CROSS, &args![b + 0x70, b + 0x8c, b + 0x40])
        .u32();
    for word in 0..3 {
        let value = e.mem.u32(cross + 4 * word);
        e.mem.set_u32(b + 0x7c + 4 * word, value);
    }
}
