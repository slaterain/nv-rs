//! `NiLookAtController` (Xbox PDB): the time controller that aims its target at a look-at object.
//! Its small methods (linking, streamables, equality, cloning, construction, destruction, member
//! copy and binary streaming) and its per-frame `Update`, which builds the rotation that turns the
//! target's local frame toward the look-at object's world position.
//!
//! Fields (Xbox PDB names, PC offsets as the code uses them): `NiTimeController`'s flags
//! (`u16` +8) and `m_pkTarget` +0x2c, this class's `m_uFlags` +0x34 (16 bits: bit 0 flip, bits 1-2
//! the axis) and `m_pkLookAt` +0x38. A target's parent is +0x18, its local rotation +0x34, its
//! local translation +0x58; a parent's world rotation +0x68, world translation +0x8c and scale
//! +0x98; the look-at object's world translation +0x8c.
//!
//! Stage 1: the objects stay in guest memory; each function stays registered at its exe address.
//! **Floats.** The animation family runs on main and on the AI threads, so every x87 step is
//! written with engine-core's x87 helpers ([`engine_core::x87`]): they round as the running
//! thread's control word does (24-bit on main, 53-bit on the other threads), which is exactly the
//! exe's arithmetic.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiLookAtController::ms_RTTI` (the class's `NiRTTI` record).
const NI_LOOK_AT_CONTROLLER_RTTI: u32 = 0x011f_3f98;
/// `NiLookAtController`'s vtable (the address its constructors store) and size.
const NI_LOOK_AT_CONTROLLER_VTABLE: u32 = 0x0109_8c14;
const NI_LOOK_AT_CONTROLLER_SIZE: u32 = 0x3c;
/// `NiTimeController`'s flags (+8), target (+0x2c); this class's flags (+0x34) and look-at object
/// (+0x38).
const TIME_FLAGS: u32 = 0x08;
const TARGET: u32 = 0x2c;
const LOOK_AT_FLAGS: u32 = 0x34;
const LOOK_AT: u32 = 0x38;
/// `NiTimeController`'s constructor (`00a6d220`), destructor body (`00a6d290`),
/// `CopyMembers` (`00a6cfe0`), `LinkObject` (`00a6d500`), `RegisterStreamables` (`00a6d0f0`),
/// `IsEqual` (`00a6cc80`), `ProcessClone` (`00a6d0c0`), `LoadBinary` (`00a6d5e0`),
/// `SaveBinary` (`00a6d730`) and `GetViewerStrings` (`00a6d830`), all thiscall.
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
/// `NiStream::GetObjectFromLinkID` (`00a63430`) and `00a645b0` (thiscall on the stream); the
/// stream's `SaveLinkID` (virtual slot `0x30`); the clone map's lookup (`00a53c30`, `(key,
/// &value)`); `00aa13e0` (cdecl, one word): allocates from the Ni allocator.
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
/// Virtual slots on other objects: `RegisterStreamables` (`0x54`) and `IsEqual` (`0x5c`).
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
/// `NiStream::m_uiNifFileVersion` +0xd8, `m_pkIstr` +0x24c and `m_pkOstr` +0x250 (Xbox PDB
/// names, PC offsets), the stream's 16-bit word +0x286 old files take the flags from, and the
/// binary stream's position (+4), read (+8) and write (+0xc).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_OLD_FLAGS: u32 = 0x286;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// `NiGetViewerString` (`00a7d330`, cdecl) and the viewer-string array's resize (`0096ad30`)
/// and `SetAt` (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `Update`'s constants: the smallest squared distance that turns the target (`01017d00`),
/// the bounds of a direction's z near +1 (`01098c00` float, `01098bf8` double), the up
/// vectors for that case (`011a9478`) and the others (`011a9484`), and the identity matrix
/// (`011a9448`).
const MIN_DISTANCE_SQUARED: u32 = 0x0101_7d00;
const POLE_ABOVE: u32 = 0x0109_8c00;
const POLE_BELOW: u32 = 0x0109_8bf8;
const POLE_UP: u32 = 0x011a_9478;
const UP: u32 = 0x011a_9484;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// Math callees of `Update` (thiscall): the matrix times a point (`004b4500`, `(&result,
/// &point)`), `NiPoint3::Unitize` (`004a0c10`) and `NiMatrix3::TransposeTimes` (`00a588a0`,
/// `(&result, &matrix)`); each answers its result's address where it has one.
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const MATRIX_TRANSPOSE_TIMES: u32 = 0x00a5_88a0;

/// One transfer of `size` bytes in one component through the binary stream at
/// `stream + side` with its function at `function`: the word at `slot` is set to `size` and
/// passed as the component size; the position advances by the bytes moved.
fn stream_transfer(
    e: &mut Engine,
    stream: u32,
    side: u32,
    function: u32,
    buffer: u32,
    size: u32,
    slot: u32,
) {
    let binary = e.mem.u32(stream.wrapping_add(side));
    let transfer = e.mem.u32(binary.wrapping_add(function));
    e.mem.set_u32(slot, size);
    let bytes = e
        .call(transfer, &args![binary, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a4c840
/// `NiLookAtController::LinkObject` (Xbox PDB): `NiTimeController::LinkObject`, then the
/// look-at object from the stream's next link (not counted).
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let look_at = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    e.mem.set_u32(this.addr().wrapping_add(LOOK_AT), look_at);
}

// Typed from 00a4c860
/// `NiLookAtController::RegisterStreamables` (Xbox PDB): false when
/// `NiTimeController::RegisterStreamables` is; otherwise the look-at object (when there is
/// one) registers too (its slot `0x54`; its answer unused). True.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let look_at = e.mem.u32(this.addr().wrapping_add(LOOK_AT));
    if look_at != 0 {
        e.vcall(look_at, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a4c890
/// `NiLookAtController::IsEqual` (Xbox PDB): `NiTimeController::IsEqual`, then both or neither
/// look-at object, this one's `IsEqual` the other's (slot `0x5c`).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let look_at = e.mem.u32(this.addr().wrapping_add(LOOK_AT));
    let other_look_at = e.mem.u32(other.addr().wrapping_add(LOOK_AT));
    if (look_at != 0) != (other_look_at != 0) {
        return false;
    }
    if look_at == 0 {
        return true;
    }
    let other_look_at = e.mem.u32(other.addr().wrapping_add(LOOK_AT));
    e.vcall(look_at, SLOT_IS_EQUAL, &args![other_look_at])
        .bool()
}

/// The x87 values `FLD dword` gives for the floats at `address`, `address + 4` and
/// `address + 8`.
fn load3(e: &Engine, address: u32) -> [f64; 3] {
    [0u32, 4, 8].map(|k| x87_load32(e.mem.u32(address.wrapping_add(k))))
}

/// Stores the bits of three floats at `address`.
fn store3(e: &mut Engine, address: u32, bits: [u32; 3]) {
    for (k, word) in bits.iter().enumerate() {
        e.mem
            .set_u32(address.wrapping_add(4 * u32::try_from(k).unwrap()), *word);
    }
}

/// `FCHS` of a loaded float, stored back: its quiet bits with the sign flipped.
fn negated(bits: u32) -> u32 {
    x87_quiet_bits(bits) ^ 0x8000_0000
}

// Typed from 00a4c8e0
/// `NiLookAtController::Update` (Xbox PDB; the time argument is not read). With a look-at
/// object and flag bit 3 of the controller's flags byte (+8) set, the target's local rotation
/// (+0x34) turns toward the look-at object's world translation (+0x8c): the target's local
/// translation (+0x58) through its parent's (+0x18) world rotation (+0x68, `004b4500`),
/// scale (+0x98) and translation (+0x8c) (as it is, with the identity `011a9448`, without a
/// parent) gives the position; a direction whose squared length is below the float at
/// `01017d00` gives the identity rotation; otherwise it is unitized (`004a0c10`), the up
/// vector is `011a9478` when its z is near +1 (the bounds at `01098c00` and `01098bf8`),
/// `011a9484` otherwise, made perpendicular (minus the direction times its y or z) and
/// unitized; the direction is negated unless flag bit 0 (+0x34) is set; with the cross
/// product of up and direction the axis (bits 1-2) chooses the columns (0: direction, up,
/// -cross; 1: cross, direction, -up; 2: cross, up, direction; 3 leaves the rotation stack
/// words as they are, the frame's memory here), and the result is the parent's rotation
/// transposed times it (`00a588a0`).
pub fn update(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let object = this.addr();
    let look_at = e.mem.u32(object.wrapping_add(LOOK_AT));
    if look_at == 0 || (e.mem.u8(object.wrapping_add(TIME_FLAGS)) >> 3) & 1 == 0 {
        return;
    }
    let target = e.mem.u32(object.wrapping_add(TARGET));
    let parent = e.mem.u32(target.wrapping_add(0x18));
    // Frame (offsets from the stack pointer after the saved registers): the look-at
    // position (then the up vector's offset) +0x10, the world position (then the cross
    // product) +0x1c, the direction +0x28, the transformed position (then the up vector)
    // +0x34, the scale and factor float +0x40, the rotation +0x44, the parent's rotation
    // +0x6c and the matrix result +0x90.
    e.with_stack(0xb4, |e, frame| {
        let base = frame.addr();
        let look_at_position = base + 0x10;
        let world = base + 0x1c;
        let direction = base + 0x28;
        let up = base + 0x34;
        let scale_word = base + 0x40;
        let rotation = base + 0x44;
        let parent_rotation = base + 0x6c;
        let product = base + 0x90;
        for k in 0..3 {
            let word = e.mem.u32(look_at.wrapping_add(0x8c + 4 * k));
            e.mem.set_u32(look_at_position + 4 * k, word);
        }
        let position = if parent != 0 {
            for k in 0..9 {
                let word = e.mem.u32(parent.wrapping_add(0x68 + 4 * k));
                e.mem.set_u32(parent_rotation + 4 * k, word);
            }
            let scale = x87_quiet_bits(e.mem.u32(parent.wrapping_add(0x98)));
            e.mem.set_u32(scale_word, scale);
            let local = target.wrapping_add(0x58);
            let turned = e
                .call(MATRIX_TIMES_POINT, &args![parent_rotation, up, local])
                .u32();
            let s = x87_load32(e.mem.u32(scale_word));
            let tx = x87_load32(e.mem.u32(turned));
            e.mem.set_u32(world, x87_store32(x87_mul(tx, s)));
            let ty = x87_load32(e.mem.u32(turned.wrapping_add(4)));
            e.mem.set_u32(world + 4, x87_store32(x87_mul(ty, s)));
            let tz = x87_m32(e.mem.u32(turned.wrapping_add(8)));
            e.mem.set_u32(world + 8, x87_store32(x87_mul(s, tz)));
            let mut sums = [0u32; 3];
            for (k, sum) in sums.iter_mut().enumerate() {
                let k = u32::try_from(k).unwrap();
                let translate = x87_load32(e.mem.u32(parent.wrapping_add(0x8c + 4 * k)));
                let scaled = x87_m32(e.mem.u32(world + 4 * k));
                *sum = x87_store32(x87_add(translate, scaled));
                e.mem.set_u32(up + 4 * k, *sum);
            }
            sums
        } else {
            for k in 0..9 {
                let word = e.mem.u32(IDENTITY_MATRIX + 4 * k);
                e.mem.set_u32(parent_rotation + 4 * k, word);
            }
            [0u32, 4, 8].map(|k| e.mem.u32(target.wrapping_add(0x58 + k)))
        };
        store3(e, world, position);
        for k in 0..3 {
            let to = x87_load32(e.mem.u32(look_at_position + 4 * k));
            let from = x87_m32(e.mem.u32(world + 4 * k));
            e.mem
                .set_u32(direction + 4 * k, x87_store32(x87_sub(to, from)));
        }
        let [dx, dy, dz] = load3(e, direction);
        let sum = x87_add(x87_mul(dx, dx), x87_mul(dy, dy));
        let length = x87_store32(x87_add(sum, x87_mul(dz, dz)));
        e.mem.set_u32(scale_word, length);
        let length = x87_load32(length);
        if length < x87_m32(e.mem.u32(MIN_DISTANCE_SQUARED)) {
            let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            for (k, value) in identity.iter().enumerate() {
                e.mem
                    .set_f32(rotation + 4 * u32::try_from(k).unwrap(), *value);
            }
        } else {
            e.call(POINT_UNITIZE, &args![direction]);
            let z = x87_load32(e.mem.u32(direction + 8));
            let pole =
                z < x87_m32(e.mem.u32(POLE_ABOVE)) && z > f64::from_bits(e.mem.u64(POLE_BELOW));
            let (factor, source) = if pole {
                (e.mem.u32(direction + 4), POLE_UP)
            } else {
                (e.mem.u32(direction + 8), UP)
            };
            e.mem.set_u32(scale_word, x87_quiet_bits(factor));
            for k in 0..3 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(up + 4 * k, word);
            }
            let [dx, dy, dz] = load3(e, direction);
            let factor = x87_load32(e.mem.u32(scale_word));
            let along = [
                x87_store32(x87_mul(dx, factor)),
                x87_store32(x87_mul(dy, factor)),
                x87_store32(x87_mul(dz, factor)),
            ];
            store3(e, look_at_position, along);
            for k in 0..3 {
                let u = x87_load32(e.mem.u32(up + 4 * k));
                let a = x87_m32(e.mem.u32(look_at_position + 4 * k));
                e.mem.set_u32(up + 4 * k, x87_store32(x87_sub(u, a)));
            }
            e.call(POINT_UNITIZE, &args![up]);
            if e.mem.u8(object.wrapping_add(LOOK_AT_FLAGS)) & 1 == 0 {
                for k in 0..3 {
                    let flipped = negated(e.mem.u32(direction + 4 * k));
                    e.mem.set_u32(look_at_position + 4 * k, flipped);
                    e.mem.set_u32(direction + 4 * k, flipped);
                }
            }
            let axis = (u32::from(e.mem.u16(object.wrapping_add(LOOK_AT_FLAGS))) >> 1) & 3;
            let dz = x87_load32(e.mem.u32(direction + 8));
            let dy = x87_load32(e.mem.u32(direction + 4));
            let [ux, uy, uz] = load3(e, up);
            let dx_operand = x87_m32(e.mem.u32(direction));
            let cross = [
                x87_store32(x87_sub(x87_mul(uy, dz), x87_mul(uz, dy))),
                x87_store32(x87_sub(x87_mul(uz, dx_operand), x87_mul(ux, dz))),
                x87_store32(x87_sub(x87_mul(ux, dy), x87_mul(uy, dx_operand))),
            ];
            store3(e, world, cross);
            let quiet = |e: &Engine, address: u32| -> [u32; 3] {
                [0u32, 4, 8].map(|k| x87_quiet_bits(e.mem.u32(address + k)))
            };
            let columns = match axis {
                0 => {
                    let d = quiet(e, direction);
                    let u = quiet(e, up);
                    let minus = quiet(e, world).map(negated);
                    store3(e, look_at_position, minus);
                    Some([d, u, minus])
                }
                1 => {
                    let c = quiet(e, world);
                    let d = quiet(e, direction);
                    let minus = quiet(e, up).map(negated);
                    store3(e, look_at_position, minus);
                    Some([c, d, minus])
                }
                2 => Some([quiet(e, world), quiet(e, up), quiet(e, direction)]),
                _ => None,
            };
            if let Some(columns) = columns {
                for (column, values) in columns.iter().enumerate() {
                    for (row, bits) in values.iter().enumerate() {
                        let at = rotation + 4 * u32::try_from(3 * row + column).unwrap();
                        e.mem.set_u32(at, x87_quiet_bits(*bits));
                    }
                }
            }
            let result = e
                .call(
                    MATRIX_TRANSPOSE_TIMES,
                    &args![parent_rotation, product, rotation],
                )
                .u32();
            for k in 0..9 {
                let word = e.mem.u32(result.wrapping_add(4 * k));
                e.mem.set_u32(rotation + 4 * k, word);
            }
        }
        for k in 0..9 {
            let word = e.mem.u32(rotation + 4 * k);
            e.mem.set_u32(target.wrapping_add(0x34 + 4 * k), word);
        }
    });
}

// Typed from 00a4ccd0
/// `NiLookAtController::ProcessClone` (Xbox PDB): `NiTimeController::ProcessClone`; then the
/// clone of this controller is looked up in the cloning process's map (`00a53c30` on its
/// first word, into the argument's stack word set to 0) and, with a look-at object, the
/// clone's look-at object becomes the look-at object's clone (looked up into a stack word
/// that holds `this` until then) when the map has one, the same object otherwise.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, cloning]);
    let map = e.mem.u32(cloning.addr());
    // Frame: the local word (holding `this`) +0, the argument word +4.
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = local + 4;
        e.mem.set_u32(local, this.addr());
        e.mem.set_u32(argument, 0);
        e.call(CLONE_MAP_GET_AT, &args![map, this, argument]);
        let look_at = e.mem.u32(this.addr().wrapping_add(LOOK_AT));
        if look_at == 0 {
            return;
        }
        let map = e.mem.u32(cloning.addr());
        let found = e.call(CLONE_MAP_GET_AT, &args![map, look_at, local]).bool();
        let clone = e.mem.u32(argument);
        let value = if found {
            e.mem.u32(local)
        } else {
            e.mem.u32(this.addr().wrapping_add(LOOK_AT))
        };
        e.mem.set_u32(clone.wrapping_add(LOOK_AT), value);
    });
}

/// The flags copy `CreateClone` does: the whole word, then bit 0 and bits 1-2 as the
/// source's (the compiled bitfield copies).
fn copy_look_at_flags(e: &mut Engine, source: u32, copy: u32) {
    let at = copy.wrapping_add(LOOK_AT_FLAGS);
    let flags = e.mem.u16(source.wrapping_add(LOOK_AT_FLAGS));
    e.mem.set_u16(at, flags);
    let flags = if e.mem.u8(source.wrapping_add(LOOK_AT_FLAGS)) & 1 != 0 {
        flags | 1
    } else {
        flags & 0xfffe
    };
    e.mem.set_u16(at, flags);
    let change = (flags ^ e.mem.u16(source.wrapping_add(LOOK_AT_FLAGS))) & 6;
    e.mem.set_u16(at, e.mem.u16(at) ^ change);
}

// Typed from 00a4cd40
/// `NiLookAtController::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a6d290`, then the sized delete (`00aa1460`, `(this, size)`) of 0x3c bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_LOOK_AT_CONTROLLER_SIZE)
        );
    }
    this
}

// Typed from 00a4cd60
/// `NiLookAtController::CreateClone` (Xbox PDB): a new controller (0x3C bytes: the
/// `NiTimeController` constructor `00a6d220`, flag bit 6 of the time flags cleared, the
/// vtable, no look-at object, flags 0), `NiTimeController`'s member copy (`00a6cfe0`, also
/// for a null clone, as the exe does), the flags and the look-at object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_LOOK_AT_CONTROLLER_SIZE)
    );
    if object != 0 {
        e.call(TIME_CONTROLLER_CONSTRUCT, &args![object]);
        let flags = e.mem.u16(object.wrapping_add(TIME_FLAGS));
        e.mem
            .set_u16(object.wrapping_add(TIME_FLAGS), flags & 0xffbf);
        e.mem.set_u32(object, NI_LOOK_AT_CONTROLLER_VTABLE);
        e.mem.set_u32(object.wrapping_add(LOOK_AT), 0);
        e.mem.set_u16(object.wrapping_add(LOOK_AT_FLAGS), 0);
    }
    e.call(TIME_CONTROLLER_COPY_MEMBERS, &args![this, object, cloning]);
    copy_look_at_flags(e, this.addr(), object);
    let look_at = e.mem.u32(this.addr().wrapping_add(LOOK_AT));
    e.mem.set_u32(object.wrapping_add(LOOK_AT), look_at);
    object
}

// Typed from 00a4cde0
/// `NiLookAtController::CreateObject` (registered as the `"NiLookAtController"` loader at
/// `00a2bde0`; Ghidra has no function here): allocates 0x3C bytes and, when that succeeds,
/// runs the `NiTimeController` constructor, clears the flags and flag bit 6 of the time
/// flags, stores the vtable and clears the look-at object. Returns it, or 0.
pub fn create_object(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_LOOK_AT_CONTROLLER_SIZE)
    );
    if object == 0 {
        return 0;
    }
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u16(object.wrapping_add(LOOK_AT_FLAGS), 0);
    let flags = e.mem.u16(object.wrapping_add(TIME_FLAGS));
    e.mem
        .set_u16(object.wrapping_add(TIME_FLAGS), flags & 0xffbf);
    e.mem.set_u32(object, NI_LOOK_AT_CONTROLLER_VTABLE);
    e.mem.set_u32(object.wrapping_add(LOOK_AT), 0);
    object
}

// Typed from 00a4ce20
/// `NiLookAtController::LoadBinary` (Xbox PDB): `NiTimeController::LoadBinary`; files before
/// version `0x0a000102` take the flags from bits 5-12 of the stream's word at +0x286, newer
/// ones read them (2 bytes; the argument's own stack word is the component size word); then
/// the look-at object's link ID (`00a645b0`).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x0a00_0102 {
        let old = e.mem.u16(stream.wrapping_add(STREAM_OLD_FLAGS));
        e.mem
            .set_u16(object.wrapping_add(LOOK_AT_FLAGS), (old >> 5) & 0xff);
    } else {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), stream);
            let flags = object.wrapping_add(LOOK_AT_FLAGS);
            let input = (STREAM_INPUT, BINARY_STREAM_READ);
            stream_transfer(e, stream, input.0, input.1, flags, 2, slot.addr());
        });
    }
    e.call(STREAM_READ_LINK_ID, &args![stream]);
}

// Typed from 00a4cea0
/// `NiLookAtController::SaveBinary` (Xbox PDB): `NiTimeController::SaveBinary`, the flags (2
/// bytes; the argument's own stack word is the component size word) and the look-at object's
/// link ID (the stream's slot `0x30`).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream);
        let flags = object.wrapping_add(LOOK_AT_FLAGS);
        let output = (STREAM_OUTPUT, BINARY_STREAM_WRITE);
        stream_transfer(e, stream, output.0, output.1, flags, 2, slot.addr());
    });
    let look_at = e.mem.u32(object.wrapping_add(LOOK_AT));
    e.vcall(stream, SLOT_SAVE_LINK_ID, &args![look_at]);
}

// Typed from 00a4cef0
/// `NiLookAtController::GetViewerStrings` (Xbox PDB): `NiTimeController::GetViewerStrings`,
/// then the class name (the first word of the `NiRTTI` record at `011f3f98`, through
/// `NiGetViewerString`) appended to the array (grown by its step when full), held in the
/// argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    let class_name = e.mem.u32(NI_LOOK_AT_CONTROLLER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
