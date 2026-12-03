//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native, first group:
//! the vector-times-matrix helper, the embedded texture coordinate constructor and destructor,
//! the instance maker, the file access's boolean read, and the tree's size, lighting, camera,
//! time, rocking and trunk getters and setters.
//!
//! **Threads.** These run where the tree's geometry and public API run: on the loaders' task
//! threads and on main (see [`super`]): [`engine_core::typed::Threads::Both`]. **Floats.** Each x87
//! step through engine-core's helpers, in the exe's order, rounded at the running thread's
//! precision; a float copied through the x87 stack is quieted as the x87 quiets it.

use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, Engine};

/// `MemoryManager::Allocate` (`this` = the manager, a size), the manager singleton, and
/// `std::string::_Tidy(built, new_size)`.
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const STRING_TIDY: u32 = 0x0044_a730;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
/// `CSpeedTreeRT::SetError`, the instance constructor, the size hand-off and the size store.
const SET_ERROR: u32 = 0x00b0_9270;
const MAKE_INSTANCE_CONSTRUCT: u32 = 0x00b0_36d0;
const SIZE_OUTPUTS: u32 = 0x00b2_bcf0;
const SET_SIZE: u32 = 0x00b2_bd20;
/// `00b08ec0`: the camera-dependent state refresh.
const NOTIFY_TREES: u32 = 0x00b0_8ec0;
/// `IdvFormatString` (`cdecl`, variadic: the string to fill, the format, the arguments).
const FORMAT_STRING: u32 = 0x00b1_8860;
/// `memcpy` and `_invalid_parameter_noinfo`.
const MEMCPY: u32 = 0x00ec_44d0;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The statics: the wind time, the static camera's position and direction, and the double zero.
const WIND_TIME: u32 = 0x011f_8d80;
const CAMERA_POSITION: u32 = 0x011f_8e9c;
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `CTreeEngine` +0x21: `m_bTransientDataIntact` (Xbox PDB; the offset agrees on the PC).
const ENGINE_TRANSIENT_DATA_INTACT: u32 = 0x21;

/// The `CSpeedTreeRT` fields these functions read (Xbox PDB names; no `std::vector` member, so the
/// PC offsets are the Xbox ones).
const ENGINE: u32 = 0x00;
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_GEOMETRY: u32 = 0x08;
const LIGHTING_ENGINE: u32 = 0x0c;
const WIND_ENGINE: u32 = 0x10;
const TREE_COMPUTED: u32 = 0x45;
const FROND_GEOMETRY: u32 = 0x60;

/// The function names the try blocks report under (the exe's C strings).
const NAME_MAKE_INSTANCE: u32 = 0x010a_49d8;
const NAME_SET_TREE_SIZE: u32 = 0x010a_4b04;
const NAME_SET_BRANCH_LIGHTING_METHOD: u32 = 0x010a_4ba8;
const NAME_SET_LEAF_LIGHTING_METHOD: u32 = 0x010a_4c18;
const NAME_SET_FROND_LIGHTING_METHOD: u32 = 0x010a_4c88;
const NAME_SET_TIME: u32 = 0x010a_4d98;
const NAME_SET_LEAF_ROCKING_STATE: u32 = 0x010a_4db0;
/// The catch blocks' formats: `"%s - failed [%s]"` and `"%s - threw an unknown system exception"`.
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;

/// `FLD dword`: the float at `at` as the x87 value.
#[inline]
fn ld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A float in memory as the memory operand of an x87 arithmetic instruction.
#[inline]
fn m32(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

/// `MOV` word copies.
#[inline]
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// `CSpeedTreeRT::SetError` by its address.
#[inline]
fn set_error(e: &mut Engine, message: u32) {
    e.call(SET_ERROR, &args![message]);
}

/// What every catch block of the exe's public functions ends with: the words formatted into a
/// local `std::string` (`IdvFormatString`), the text given to `SetError` and the string destroyed.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1c, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = if e.mem.u32(text.addr() + 0x18) >= 0x10 {
            e.mem.u32(text.addr() + 4)
        } else {
            text.addr() + 4
        };
        set_error(e, characters);
        e.call(STRING_TIDY, &args![text.addr(), 1u32, 0u32]);
    });
}

/// The two catch blocks of a public `CSpeedTreeRT` function, whose name is the C string `name`:
/// a `std::exception` reported with its `what()` (virtual `+4`), anything else as an unknown one.
#[cold]
fn report_caught(e: &mut Engine, thrown: Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, &[CAUGHT_FAILED_FORMAT, name, what]);
        }
        None => set_error_formatted(e, &[CAUGHT_UNKNOWN_FORMAT, name]),
    }
}

/// The exe try states of a public function around `body`: a C++ exception under it is reported
/// through `SetError`, and the function goes on to its continuation (ADR-0013).
#[inline]
fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

// Typed from 00b05000
/// The vector `this` times the 4x4 matrix at `matrix` (the translation in the matrix's `+0x30`
/// column): `x = m[12] + (m[8]*z + (m[4]*y + m[0]*x))`, and the same with the y and z rows. The
/// three results are stored to `result`, which is returned.
pub fn vector_times_matrix_4x4(e: &mut Engine, this: Ptr, result: Ptr, matrix: Ptr) -> Ptr {
    let (v, m) = (this.addr(), matrix.addr());
    let mut out = [0u32; 3];
    for (axis, slot) in (0u32..).zip(out.iter_mut()) {
        let offset = 4 * axis;
        let z = x87_mul(
            ld(e, m.wrapping_add(0x20 + offset)),
            m32(e, v.wrapping_add(8)),
        );
        let y = x87_mul(
            ld(e, m.wrapping_add(0x10 + offset)),
            m32(e, v.wrapping_add(4)),
        );
        let x = x87_mul(ld(e, m.wrapping_add(offset)), m32(e, v));
        let sum = x87_add(
            ld(e, m.wrapping_add(0x30 + offset)),
            x87_add(z, x87_add(y, x)),
        );
        *slot = x87_store32(sum);
    }
    for (axis, bits) in (0u32..).zip(out) {
        e.mem
            .set_u32(result.addr().wrapping_add(4 * axis), x87_quiet_bits(bits));
    }
    result
}

// Typed from 00b050d0
/// Destroys the two members of the embedded texture coordinate record in reverse order.
pub fn destroy_embedded_tex_coords(e: &mut Engine, this: Ptr) {
    e.call(TRIVIAL_DESTRUCTOR, &args![this.addr().wrapping_add(0x18)]);
    e.call(TRIVIAL_DESTRUCTOR, &args![this]);
}

// Typed from 00b05130
/// Constructor of a 0x54-byte record (unnamed in the engine map): zeroes the first six words, has
/// the `std::string` tidy (`0044a730`, no buffer, size 0) build the empty member at `+0x18`, then
/// stores the floats `1, 1, 0, 1, 0, 0, 1, 0` from `+0x34` on. Returns `this`.
pub fn construct_embedded_tex_coords(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 4, 8, 0x0c, 0x10, 0x14] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.call(STRING_TIDY, &args![base.wrapping_add(0x18), 0u32, 0u32]);
    for (offset, value) in [
        (0x34u32, 1.0f32),
        (0x38, 1.0),
        (0x3c, 0.0),
        (0x40, 1.0),
        (0x44, 0.0),
        (0x48, 0.0),
        (0x4c, 1.0),
        (0x50, 0.0),
    ] {
        e.mem.set_f32(base.wrapping_add(offset), value);
    }
    this
}

// Typed from 00b05210
/// Makes a new instance of the tree (unnamed in the engine map): allocates 0xA0 bytes and builds
/// the `CSpeedTreeRT` in it from `this` (`00b036d0`); null when the allocation fails.
pub fn make_instance(e: &mut Engine, this: Ptr) -> Ptr {
    let mut made = Ptr::NULL;
    speedtree_try(e, NAME_MAKE_INSTANCE, |e| {
        let block: Ptr = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0xA0u32]).ptr();
        made = if block.is_null() {
            Ptr::NULL
        } else {
            e.call(MAKE_INSTANCE_CONSTRUCT, &args![block, this]).ptr()
        };
    });
    made
}

// Typed from 00b06180
/// `CTreeFileAccess::ParseBool` (unnamed in the engine map): the byte at the file index (a checked
/// read of the byte vector), the index moving on; whether it is not zero.
pub fn parse_bool(e: &mut Engine, this: Ptr) -> bool {
    let index = e.mem.u32(this.addr());
    e.mem.set_u32(this.addr(), index.wrapping_add(1));
    let vector = this.addr().wrapping_add(4);
    let length = e
        .mem
        .u32(vector.wrapping_add(0x10))
        .wrapping_sub(e.mem.u32(vector.wrapping_add(0x0c)));
    if index >= length {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first = e.mem.u32(vector.wrapping_add(0x0c));
    e.mem.u8(first.wrapping_add(index)) != 0
}

// Typed from 00b06260
/// Hands two output addresses to the engine (unnamed in the engine map): `00b2bcf0` stores the
/// engine's `+0x4C` and `+0x50` floats through them.
pub fn set_size_outputs(e: &mut Engine, this: Ptr, size: u32, variance: u32) {
    let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
    e.call(SIZE_OUTPUTS, &args![engine, size, variance]);
}

// Typed from 00b06280
/// `CSpeedTreeRT::SetTreeSize` (Xbox PDB): with the engine's transient data intact and a size
/// above zero (a NaN is rejected), hands both floats (through the x87 stack) to the engine
/// (`00b2bd20`); a size not above zero and intact data missing are reported through `SetError`.
pub fn set_tree_size(e: &mut Engine, this: Ptr, size: f32, variance: f32) {
    speedtree_try(e, NAME_SET_TREE_SIZE, |e| {
        let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
        if e.mem.u8(engine.wrapping_add(ENGINE_TRANSIENT_DATA_INTACT)) != 0 {
            let zero = e.mem.f64(ZERO_DOUBLE);
            if x87_load32(size.to_bits()) > zero {
                e.call(
                    SET_SIZE,
                    &args![
                        engine,
                        x87_quiet_bits(size.to_bits()),
                        x87_quiet_bits(variance.to_bits())
                    ],
                );
            } else {
                set_error(e, 0x010a_4b68);
            }
        } else {
            set_error(e, 0x010a_4b20);
        }
    });
}

// Typed from 00b06440
/// The engine's `+0x48` word (the branch wind level the engine holds), when the engine's transient
/// data is intact; otherwise `SetError` is told and 0 returned (unnamed in the engine map).
pub fn branch_wind_level(e: &mut Engine, this: Ptr) -> u32 {
    let mut result = 0;
    speedtree_try(e, NAME_SET_TREE_SIZE, |e| {
        let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
        if e.mem.u8(engine.wrapping_add(ENGINE_TRANSIENT_DATA_INTACT)) != 0 {
            result = e.mem.u32(engine.wrapping_add(0x48));
        } else {
            set_error(e, 0x010a_4b20);
        }
    });
    result
}

// Typed from 00b06660
/// `CSpeedTreeRT::SetBranchLightingMethod` (Xbox PDB): before `Compute`, sets the branch
/// geometry's manual-lighting flag (`+9`: the method is 1) and the lighting engine's branch
/// method (`+0`); afterwards reports through `SetError`.
pub fn set_branch_lighting_method(e: &mut Engine, this: Ptr, method: u32) {
    speedtree_try(e, NAME_SET_BRANCH_LIGHTING_METHOD, |e| {
        if e.mem.u8(this.addr().wrapping_add(TREE_COMPUTED)) == 0 {
            let geometry = e.mem.u32(this.addr().wrapping_add(BRANCH_GEOMETRY));
            e.mem
                .set_u8(geometry.wrapping_add(9), u8::from(method == 1));
            let lighting = e.mem.u32(this.addr().wrapping_add(LIGHTING_ENGINE));
            e.mem.set_u32(lighting, method);
        } else {
            set_error(e, 0x010a_4bd0);
        }
    });
}

// Typed from 00b06810
/// `CSpeedTreeRT::SetLeafLightingMethod` (Xbox PDB): before `Compute`, sets the lighting
/// engine's leaf method (`+0x38`) and the leaf geometry's manual-lighting flag (`+0`: the method
/// is 1); afterwards reports through `SetError`.
pub fn set_leaf_lighting_method(e: &mut Engine, this: Ptr, method: u32) {
    speedtree_try(e, NAME_SET_LEAF_LIGHTING_METHOD, |e| {
        if e.mem.u8(this.addr().wrapping_add(TREE_COMPUTED)) == 0 {
            let lighting = e.mem.u32(this.addr().wrapping_add(LIGHTING_ENGINE));
            e.mem.set_u32(lighting.wrapping_add(0x38), method);
            let geometry = e.mem.u32(this.addr().wrapping_add(LEAF_GEOMETRY));
            e.mem.set_u8(geometry, u8::from(method == 1));
        } else {
            set_error(e, 0x010a_4c40);
        }
    });
}

// Typed from 00b069c0
/// `CSpeedTreeRT::SetFrondLightingMethod` (Xbox PDB): before `Compute`, sets the frond
/// geometry's manual-lighting flag (`+9`: the method is 1) and the lighting engine's frond
/// method (`+0x78`); afterwards reports through `SetError`.
pub fn set_frond_lighting_method(e: &mut Engine, this: Ptr, method: u32) {
    speedtree_try(e, NAME_SET_FROND_LIGHTING_METHOD, |e| {
        if e.mem.u8(this.addr().wrapping_add(TREE_COMPUTED)) == 0 {
            let geometry = e.mem.u32(this.addr().wrapping_add(FROND_GEOMETRY));
            e.mem
                .set_u8(geometry.wrapping_add(9), u8::from(method == 1));
            let lighting = e.mem.u32(this.addr().wrapping_add(LIGHTING_ENGINE));
            e.mem.set_u32(lighting.wrapping_add(0x78), method);
        } else {
            set_error(e, 0x010a_4cb0);
        }
    });
}

// Typed from 00b06b70
/// `CSpeedTreeRT::GetCamera` (Xbox PDB), a static function (`cdecl`): copies the stored camera
/// position (`011f8e9c`) and direction (`011f8eac`), three floats each, to the two output
/// addresses; either output null reports through `SetError`.
pub fn get_camera(e: &mut Engine, position: u32, direction: u32) {
    if position != 0 && direction != 0 {
        e.with_stack(0x18, |e, locals| {
            let (stored_position, stored_direction) = (locals.addr(), locals.addr() + 0x0c);
            for axis in 0..3u32 {
                e.mem.set_f32(stored_position.wrapping_add(4 * axis), 0.0);
                e.mem.set_f32(stored_direction.wrapping_add(4 * axis), 0.0);
            }
            copy_words(e, stored_position, CAMERA_POSITION, 3);
            copy_words(e, stored_direction, CAMERA_DIRECTION, 3);
            e.call(MEMCPY, &args![position, stored_position, 0x0cu32]);
            e.call(MEMCPY, &args![direction, stored_direction, 0x0cu32]);
        });
    } else {
        set_error(e, 0x010a_4cf8);
    }
}

// Typed from 00b07060
/// `CSpeedTreeRT::SetTime` (unnamed in the engine map): stores the time float (through the x87
/// stack) at `011f8d80` and calls `00b08ec0(0)`.
pub fn set_time(e: &mut Engine, time: f32) {
    speedtree_try(e, NAME_SET_TIME, |e| {
        e.mem.set_u32(WIND_TIME, x87_quiet_bits(time.to_bits()));
        e.call(NOTIFY_TREES, &args![0u32]);
    });
}

// Typed from 00b071c0
/// Stores a flag byte at the wind engine's `+0x14` (`m_bRockingLeaves` in the Xbox PDB).
pub fn set_rocking_leaves(e: &mut Engine, this: Ptr, flag: u8) {
    let wind = e.mem.u32(this.addr().wrapping_add(WIND_ENGINE));
    e.mem.set_u8(wind.wrapping_add(0x14), flag);
}

// Typed from 00b071f0
/// `CSpeedTreeRT::SetNumLeafRockingGroups` (Xbox PDB): before `Compute`, stores the count (a
/// zero becomes one) in the engine's `+0xD4`; afterwards reports through `SetError`.
pub fn set_num_leaf_rocking_groups(e: &mut Engine, this: Ptr, count: u32) {
    speedtree_try(e, NAME_SET_LEAF_ROCKING_STATE, |e| {
        if e.mem.u8(this.addr().wrapping_add(TREE_COMPUTED)) == 0 {
            let count = if count == 0 { 1 } else { count };
            let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
            e.mem.set_u32(engine.wrapping_add(0xd4), count);
        } else {
            set_error(e, 0x010a_4dd8);
        }
    });
}

// Typed from 00b07390
/// Stores a float (through the x87 stack) at the engine's `+0x9C`; nothing happens when the tree
/// has no engine (unnamed in the engine map).
pub fn set_engine_float_9c(e: &mut Engine, this: Ptr, value: f32) {
    let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
    if engine != 0 {
        e.mem
            .set_u32(engine.wrapping_add(0x9c), x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00b073c0
/// Stores a float (through the x87 stack) at the engine's `+0x98`; nothing happens when the tree
/// has no engine (unnamed in the engine map).
pub fn set_engine_float_98(e: &mut Engine, this: Ptr, value: f32) {
    let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
    if engine != 0 {
        e.mem
            .set_u32(engine.wrapping_add(0x98), x87_quiet_bits(value.to_bits()));
    }
}

/// The float at `offset` of the engine's branch geometry (`CTreeEngine` `+0x5C`, a
/// `CIndexedGeometry`) through the x87 stack, or zero when the tree has no engine or the engine no
/// geometry.
fn engine_branch_geometry_float(e: &Engine, this: Ptr, offset: u32) -> f32 {
    let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
    if engine != 0 {
        let geometry = e.mem.u32(engine.wrapping_add(0x5c));
        if geometry != 0 {
            return f32::from_bits(x87_quiet_bits(e.mem.u32(geometry.wrapping_add(offset))));
        }
    }
    0.0
}

// Typed from 00b073f0
/// The trunk width: `m_fTrunkWidth` (Xbox PDB, `+0x18`) of the engine's branch geometry, or zero
/// without an engine or geometry (unnamed in the engine map).
pub fn trunk_width(e: &mut Engine, this: Ptr) -> f32 {
    engine_branch_geometry_float(e, this, 0x18)
}

// Typed from 00b07440
/// The trunk length: `m_fTrunkLength` (Xbox PDB, `+0x1C`) of the engine's branch geometry, or
/// zero without an engine or geometry (unnamed in the engine map).
pub fn trunk_length(e: &mut Engine, this: Ptr) -> f32 {
    engine_branch_geometry_float(e, this, 0x1c)
}
