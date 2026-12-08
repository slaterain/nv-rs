//! `NiTextureTransformController` and `NiTextureTransform`: the controller's map search, the
//! per-frame update that writes its interpolated value into the transform's member, the
//! transform's three setters, the controller's constructor, clone and object factories,
//! destructor, load and save, control-ID string and viewer strings.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): `NiTimeController`'s flags
//! (+8), scaled time (+0x28) and target (+0x2c); `NiSingleInterpController`'s interpolator
//! (+0x34); the controller's last index (+0x38), map (+0x3c), shader-map flag (+0x40), map index
//! (+0x44), member (+0x48) and control-ID pointer (+0x4c). `NiTexturingProperty`'s maps (+0x20,
//! count `u16` +0x26) and shader maps (+0x2c: entries at +4, count `u16` +0xa); a map's transform
//! (+0xc). `NiTextureTransform`'s translation (+0), rotation (+8), scale (+0xc) and matrix-dirty
//! flag (+0x1c).
//!
//! **Floats.** No arithmetic is done here: floats are compared, and copied through the x87
//! ([`engine_core::x87`] reads the running thread's control word), which stores a signalling NaN
//! quiet as the exe does. A load and a store of an `f32` are exact at either precision, so the
//! same words come out on main and on the AI threads.

use super::{controllers, forwarding, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiTextureTransformController` fields: `NiTimeController`'s flags, scaled time and target;
/// `NiSingleInterpController`'s interpolator; `m_uiLastIdx`, `m_pkMap`, `m_bShaderMap`,
/// `m_uiMapIndex`, `m_eMember` and `m_pcCtlrID`.
const FLAGS: u32 = 0x8;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const LAST_INDEX: u32 = 0x38;
const MAP: u32 = 0x3c;
const SHADER_MAP: u32 = 0x40;
const MAP_INDEX: u32 = 0x44;
const MEMBER: u32 = 0x48;
const CTRL_ID: u32 = 0x4c;
/// `NiTexturingProperty`: its maps (+0x20, count `u16` +0x26) and shader maps (+0x2c, the
/// entries at +4, count `u16` +0xa).
const PROPERTY_MAPS: u32 = 0x20;
const PROPERTY_MAP_COUNT: u32 = 0x26;
const PROPERTY_SHADER_MAPS: u32 = 0x2c;
const SHADER_ARRAY_ENTRIES: u32 = 4;
const SHADER_ARRAY_COUNT: u32 = 0xa;
/// A `NiTexturingProperty::Map`'s transform.
const MAP_TRANSFORM: u32 = 0xc;
/// `NiTextureTransform`: translation, rotation, scale and matrix-dirty flag.
const TRANSLATE: u32 = 0;
const ROTATE: u32 = 8;
const SCALE: u32 = 0xc;
const MATRIX_DIRTY: u32 = 0x1c;

/// The class's vtable, and its size in the allocator's calls.
const VTABLE: u32 = 0x0109_8184;
const OBJECT_SIZE: u32 = 0x50;
/// The `NiNew`-style allocation and the matching frees (`cdecl`), and the `char` allocation the
/// control-ID string uses.
const NI_FREE: u32 = 0x00aa_10f0;
const NI_ALLOCATE_CHARS: u32 = 0x00aa_1070;
/// The memory manager and its allocate (`thiscall`, size).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// The `NiTextureTransform` constructor (`thiscall`, `RET 0x14`: translate pointer, rotation
/// float, scale pointer, centre pointer, method).
const TEXTURE_TRANSFORM_CONSTRUCTOR: u32 = 0x00a8_8eb0;
/// The float a new transform's centre gets in both coordinates.
const TRANSFORM_CENTRE: u32 = 0x0101_6248;
/// The float stored as the scaled time while flag bit 5 is set.
const DISABLED_TIME: u32 = 0x0109_6324;
/// `InterlockedDecrement` (import slot).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The base constructor and member copy, `NiTimeController::SetTarget` and its destructor body.
const BASE_CONSTRUCTOR: u32 = 0x00a5_7640;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const SET_TARGET: u32 = 0x00a6_d450;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
/// `NiSprintf` (`cdecl`: buffer, size, format, ...).
const NI_SPRINTF: u32 = 0x00a3_05b0;
/// The `GetCtlrID` formats, by member: translate U, translate V, rotate, scale U, scale V.
const CTLR_ID_FORMATS: [u32; 5] = [
    0x0109_8168,
    0x0109_8150,
    0x0109_8140,
    0x0109_812c,
    0x0109_8118,
];
/// The stream's input (+0x24c) and output (+0x250) stream, their position (+4) and read/write
/// function (+8, +0xc), and the stream's file version (+0xd8).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_POSITION: u32 = 4;
const STREAM_READ: u32 = 8;
const STREAM_WRITE: u32 = 0xc;
const STREAM_FILE_VERSION: u32 = 0xd8;
/// `00a645b0` (`thiscall` on the stream), run for files older than version `0x0A010068`.
const STREAM_LINK: u32 = 0x00a6_45b0;
/// The class's `NiRTTI` record, whose first word is the class name.
const RTTI: u32 = 0x011f_3f20;

/// One `m_pfnRead` call of the stream's input, as `NiStreamLoadBinary` is inlined: the component
/// size word set to `size`, the read function run, and the input's position advanced by the
/// bytes it answered.
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, size_word: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    e.mem.set_u32(size_word, size);
    let count = e
        .call(read, &args![input, buffer, size, size_word, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(count),
    );
}

/// One `m_pfnWrite` call of the stream's output: the component size word set to `size`, the
/// write function run, and the output's position advanced by the bytes it answered.
fn stream_write(e: &mut Engine, stream: u32, buffer: u32, size: u32, size_word: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(STREAM_WRITE));
    e.mem.set_u32(size_word, size);
    let count = e
        .call(write, &args![output, buffer, size, size_word, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(STREAM_POSITION),
        position.wrapping_add(count),
    );
}

// Typed from 00a461a0
/// `NiTextureTransformController::SetTarget` (`thiscall`, the target): a new target forgets the
/// map (`m_pkMap` cleared); then `NiTimeController::SetTarget` (`00a6d450`, a tail jump; its
/// `EAX` is answered).
pub fn set_target(e: &mut Engine, this: Ptr, target: u32) -> u32 {
    let at = this.addr();
    if e.mem.u32(at.wrapping_add(TARGET)) != target {
        e.mem.set_u32(at.wrapping_add(MAP), 0);
    }
    e.call(SET_TARGET, &args![this, target]).u32()
}

// Typed from 00a461e0
/// `NiTextureTransformController::IsEqual` (`thiscall`, the other object): the base `IsEqual`
/// (`00a57c10`), then `m_uiLastIdx`, `m_bShaderMap`, `m_uiMapIndex` and `m_eMember` equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (at, them) = (this.addr(), other.addr());
    typed_call!(
        FAMILY,
        0x00a5_7c10,
        forwarding::ni_bool_interp_controller_is_equal(e, this, other)
    ) && e.mem.u32(them.wrapping_add(LAST_INDEX)) == e.mem.u32(at.wrapping_add(LAST_INDEX))
        && e.mem.u8(them.wrapping_add(SHADER_MAP)) == e.mem.u8(at.wrapping_add(SHADER_MAP))
        && e.mem.u32(them.wrapping_add(MAP_INDEX)) == e.mem.u32(at.wrapping_add(MAP_INDEX))
        && e.mem.u32(them.wrapping_add(MEMBER)) == e.mem.u32(at.wrapping_add(MEMBER))
}

/// `NiTextureTransform`'s translation (or scale) setter: the dirty flag is set unless it was
/// clear and both coordinates of `point` equal the ones at `base` (`FUCOMPP`: a NaN is never
/// equal); the two words are copied either way.
fn set_point(e: &mut Engine, this: u32, point: u32, base: u32) {
    let unchanged = e.mem.u8(this.wrapping_add(MATRIX_DIRTY)) == 0
        && f32::from_bits(e.mem.u32(point)) == f32::from_bits(e.mem.u32(this.wrapping_add(base)))
        && f32::from_bits(e.mem.u32(point.wrapping_add(4)))
            == f32::from_bits(e.mem.u32(this.wrapping_add(base).wrapping_add(4)));
    e.mem
        .set_u8(this.wrapping_add(MATRIX_DIRTY), u8::from(!unchanged));
    let x = e.mem.u32(point);
    e.mem.set_u32(this.wrapping_add(base), x);
    let y = e.mem.u32(point.wrapping_add(4));
    e.mem.set_u32(this.wrapping_add(base).wrapping_add(4), y);
}

// Typed from 00a46220
/// `NiTextureTransform`'s translation setter (`m_kTranslate` +0, `m_bMatrixDirty` +0x1C).
pub fn set_translate(e: &mut Engine, this: Ptr, point: Ptr) {
    set_point(e, this.addr(), point.addr(), TRANSLATE);
}

// Typed from 00a46270
/// `NiTextureTransform`'s rotation setter (`m_fRotate` +8, `m_bMatrixDirty` +0x1C): the dirty
/// flag is set unless it was clear and `rotation` equals the current value (`FUCOMPP`); the
/// value is stored through the x87 (a signalling NaN comes out quiet).
pub fn set_rotate(e: &mut Engine, this: Ptr, rotation: f32) {
    let at = this.addr();
    let value = x87_load32(rotation.to_bits());
    let unchanged = e.mem.u8(at.wrapping_add(MATRIX_DIRTY)) == 0
        && x87_load32(e.mem.u32(at.wrapping_add(ROTATE))) == value;
    e.mem.set_u32(at.wrapping_add(ROTATE), x87_store32(value));
    e.mem
        .set_u8(at.wrapping_add(MATRIX_DIRTY), u8::from(!unchanged));
}

// Typed from 00a462b0
/// `NiTextureTransform`'s scale setter (`m_kScale` +0xC, `m_bMatrixDirty` +0x1C), the same test
/// as the translation setter on the scale.
pub fn set_scale(e: &mut Engine, this: Ptr, point: Ptr) {
    set_point(e, this.addr(), point.addr(), SCALE);
}

// Typed from 00a46300
/// `NiTextureTransformController::GetCtlrID`: the cached ID string, or a new 0x32-byte one
/// (`00aa1070`) formatted with `NiSprintf` as `"<shader map flag>-<map index>-TT_<member>"`. A
/// member above 4 leaves the new buffer unformatted.
pub fn get_ctlr_id(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    let id = e.mem.u32(at.wrapping_add(CTRL_ID));
    if id != 0 {
        return id;
    }
    let buffer = e.call(NI_ALLOCATE_CHARS, &args![0x32u32]).u32();
    e.mem.set_u32(at.wrapping_add(CTRL_ID), buffer);
    let member = e.mem.u32(at.wrapping_add(MEMBER));
    if let Some(&format) = CTLR_ID_FORMATS.get(member as usize) {
        let index = e.mem.u32(at.wrapping_add(MAP_INDEX));
        let shader = u32::from(e.mem.u8(at.wrapping_add(SHADER_MAP)));
        e.call(NI_SPRINTF, &args![buffer, 0x32u32, format, shader, index]);
    }
    e.mem.u32(at.wrapping_add(CTRL_ID))
}

// Typed from 00a463e0
/// The shader map at `index` of an `NiTexturingProperty` (`thiscall`, an index): the entry of
/// the array at +0x2C (the pointers at +4, the size at +0xA), or 0 without the array or past its
/// size.
pub fn shader_map_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let shader_maps = e.mem.u32(this.addr().wrapping_add(PROPERTY_SHADER_MAPS));
    if shader_maps == 0
        || index >= u32::from(e.mem.u16(shader_maps.wrapping_add(SHADER_ARRAY_COUNT)))
    {
        return 0;
    }
    let array = e.mem.u32(shader_maps.wrapping_add(SHADER_ARRAY_ENTRIES));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a46410
/// The size (`u16` at +0xA) of an `NiTexturingProperty`'s shader map array at +0x2C, or 0
/// without one.
pub fn shader_map_count(e: &mut Engine, this: Ptr) -> u32 {
    let shader_maps = e.mem.u32(this.addr().wrapping_add(PROPERTY_SHADER_MAPS));
    if shader_maps == 0 {
        return 0;
    }
    u32::from(e.mem.u16(shader_maps.wrapping_add(SHADER_ARRAY_COUNT)))
}

// Typed from 00a46420
/// `NiTextureTransformController::SetInternalMap`: true when a map is already set; otherwise,
/// with a target `NiTexturingProperty`, takes the map at `m_uiMapIndex` from its shader maps
/// (+0x2C, null when missing or out of range) or from its maps (the array at +0x20, not
/// range-checked) and answers whether it is non-null. Without a target: false.
pub fn set_internal_map(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    if e.mem.u32(at.wrapping_add(MAP)) != 0 {
        return true;
    }
    let target = e.mem.u32(at.wrapping_add(TARGET));
    if target == 0 {
        return false;
    }
    let index = e.mem.u32(at.wrapping_add(MAP_INDEX));
    let map = if e.mem.u8(at.wrapping_add(SHADER_MAP)) != 0 {
        let shader_maps = e.mem.u32(target.wrapping_add(PROPERTY_SHADER_MAPS));
        if shader_maps != 0
            && index < u32::from(e.mem.u16(shader_maps.wrapping_add(SHADER_ARRAY_COUNT)))
        {
            let array = e.mem.u32(shader_maps.wrapping_add(SHADER_ARRAY_ENTRIES));
            e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
        } else {
            0
        }
    } else {
        let array = e.mem.u32(target.wrapping_add(PROPERTY_MAPS));
        e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
    };
    e.mem.set_u32(at.wrapping_add(MAP), map);
    map != 0
}

// Typed from 00a46490
/// `NiTextureTransformController::Update` (`thiscall`, one word: the update data, whose first
/// float is the time; `RET 4`). With flag bit 5 set the scaled time becomes the float at
/// `01096324`; otherwise, when `DontDoUpdate(time)` answers true, it goes on only with an
/// interpolator whose vtable slot +0xD4 answers true. The interpolator's float update (slot
/// +0x9C: scaled time, target, the address of the argument's own stack slot, which receives the
/// value) must succeed and the map must be found (`SetInternalMap`); a map without a transform
/// (+0xC) gets a new one (0x48 bytes from the memory manager; translate (0, 0), rotation 0,
/// scale (1, 1), centre from `01016248`, method 2), or null when the allocation fails. The value
/// then goes into the member `m_eMember` names, through the transform's setters; a member above
/// 4 sets nothing.
pub fn update(e: &mut Engine, this: Ptr, update_data: u32) {
    let at = this.addr();
    let flags = e.mem.u8(at.wrapping_add(FLAGS));
    if (flags >> 5) & 1 != 0 {
        let time = x87_quiet_bits(e.mem.u32(DISABLED_TIME));
        e.mem.set_u32(at.wrapping_add(SCALED_TIME), time);
    } else {
        let time = x87_quiet_bits(e.mem.u32(update_data));
        if typed_call!(
            FAMILY,
            0x00a3_6250,
            controllers::dont_do_update(e, this, f32::from_bits(time))
        ) {
            let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, 0xd4, &[]).bool() {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    // The argument's stack slot holds the update data pointer until the interpolator writes the
    // value into it.
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, update_data);
        let time = x87_quiet_bits(e.mem.u32(at.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(at.wrapping_add(TARGET));
        if !e
            .vcall(interpolator, 0x9c, &args![time, target, slot])
            .bool()
        {
            return;
        }
        if !typed_call!(FAMILY, 0x00a4_6420, set_internal_map(e, Ptr::new(at))) {
            return;
        }
        let map = e.mem.u32(at.wrapping_add(MAP));
        let mut transform = e.mem.u32(map.wrapping_add(MAP_TRANSFORM));
        if transform == 0 {
            let block = e
                .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x48u32])
                .u32();
            transform = if block == 0 {
                0
            } else {
                e.with_stack(0x18, |e, points| {
                    let points = points.addr();
                    let centre = x87_quiet_bits(e.mem.u32(TRANSFORM_CENTRE));
                    let one = 1.0f32.to_bits();
                    let zero = 0.0f32.to_bits();
                    // translate (0, 0), scale (1, 1), centre (c, c)
                    let mut offset = 0u32;
                    for word in [zero, zero, one, one, centre, centre] {
                        e.mem.set_u32(points.wrapping_add(offset), word);
                        offset = offset.wrapping_add(4);
                    }
                    e.call(
                        TEXTURE_TRANSFORM_CONSTRUCTOR,
                        &args![
                            block,
                            points,
                            zero,
                            points.wrapping_add(8),
                            points.wrapping_add(0x10),
                            2u32
                        ],
                    )
                    .u32()
                })
            };
            let map = e.mem.u32(at.wrapping_add(MAP));
            e.mem.set_u32(map.wrapping_add(MAP_TRANSFORM), transform);
        }
        // FLD/FSTP of the value the interpolator left in the slot.
        let value = x87_quiet_bits(e.mem.u32(slot));
        let member = e.mem.u32(at.wrapping_add(MEMBER));
        match member {
            0 | 1 | 3 | 4 => {
                let base = if member < 2 { TRANSLATE } else { SCALE };
                let x = e.mem.u32(transform.wrapping_add(base));
                let y = e.mem.u32(transform.wrapping_add(base).wrapping_add(4));
                let point = if member % 3 == 0 {
                    [value, y]
                } else {
                    [x, value]
                };
                e.with_stack(8, |e, local| {
                    e.mem.set_u32(local.addr(), point[0]);
                    e.mem.set_u32(local.addr().wrapping_add(4), point[1]);
                    if member < 2 {
                        typed_call!(
                            FAMILY,
                            0x00a4_6220,
                            set_translate(e, Ptr::new(transform), local)
                        );
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00a4_62b0,
                            set_scale(e, Ptr::new(transform), local)
                        );
                    }
                });
            }
            2 => typed_call!(
                FAMILY,
                0x00a4_6270,
                set_rotate(e, Ptr::new(transform), f32::from_bits(value))
            ),
            _ => {}
        }
    });
}

// Typed from 00a46660
/// `NiTextureTransformController::GetTargetFloatValue` (`thiscall`, the address of the float):
/// when the map is found (`SetInternalMap`), its transform (+0xC of the map) gives the member
/// `m_eMember` names (0 translate U +0, 1 translate V +4, 2 rotation +8, 3 scale U +0xC, 4 scale
/// V +0x10, through the x87 stack); a map without a transform gives 0; a member above 4 leaves
/// the float as it is, and so does a missing map.
pub fn get_target_float_value(e: &mut Engine, this: Ptr, value: Ptr) {
    if !typed_call!(FAMILY, 0x00a4_6420, set_internal_map(e, this)) {
        return;
    }
    let map = e.mem.u32(this.addr().wrapping_add(MAP));
    let transform = e.mem.u32(map.wrapping_add(MAP_TRANSFORM));
    if transform == 0 {
        e.mem.set_u32(value.addr(), x87_store32(0.0));
        return;
    }
    // The compiler's jump table: one case per member.
    let offset = match e.mem.u32(this.addr().wrapping_add(MEMBER)) {
        0 => 0,
        1 => 4,
        2 => 8,
        3 => 0xc,
        4 => 0x10,
        _ => return,
    };
    let word = x87_quiet_bits(e.mem.u32(transform.wrapping_add(offset)));
    e.mem.set_u32(value.addr(), word);
}

// Typed from 00a46740
/// `NiTextureTransformController`'s constructor (`thiscall`: target `NiTexturingProperty`, map,
/// member; `RET 0xC`). Runs the base constructor (`00a57640`), sets the vtable, the member, and
/// clears the ID, last index, shader flag and map index; then sets the target
/// (`NiTimeController::SetTarget`, clearing the map first when the target changes) and the map.
/// Without a map the ID is freed. Otherwise, with a target, finds the map in the target's maps
/// (+0x20, `u16` count at +0x26): found, it records index and flag 0, frees the ID and runs
/// `SetInternalMap`. Else it searches the shader maps (count from `00a46410`): found, it records
/// the index and flag 1, frees the ID, and fills a missing map from the target.
pub fn construct(e: &mut Engine, this: Ptr, target: u32, map: u32, member: u32) -> Ptr {
    let at = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(at.wrapping_add(MEMBER), member);
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at.wrapping_add(CTRL_ID), 0);
    e.mem.set_u32(at.wrapping_add(LAST_INDEX), 0);
    e.mem.set_u8(at.wrapping_add(SHADER_MAP), 0);
    e.mem.set_u32(at.wrapping_add(MAP_INDEX), 0);
    if e.mem.u32(at.wrapping_add(TARGET)) != target {
        e.mem.set_u32(at.wrapping_add(MAP), 0);
    }
    e.call(SET_TARGET, &args![this, target]);
    e.mem.set_u32(at.wrapping_add(MAP), map);
    if map == 0 {
        let id = e.mem.u32(at.wrapping_add(CTRL_ID));
        e.call(NI_FREE, &args![id]);
        e.mem.set_u32(at.wrapping_add(CTRL_ID), 0);
        return this;
    }
    let property = e.mem.u32(at.wrapping_add(TARGET));
    if property == 0 {
        return this;
    }
    let count = u32::from(e.mem.u16(property.wrapping_add(PROPERTY_MAP_COUNT)));
    let maps = e.mem.u32(property.wrapping_add(PROPERTY_MAPS));
    let mut index = 0u32;
    while index < count {
        if e.mem.u32(maps.wrapping_add(index.wrapping_mul(4))) == map {
            e.mem.set_u8(at.wrapping_add(SHADER_MAP), 0);
            e.mem.set_u32(at.wrapping_add(MAP_INDEX), index);
            let id = e.mem.u32(at.wrapping_add(CTRL_ID));
            e.call(NI_FREE, &args![id]);
            e.mem.set_u32(at.wrapping_add(CTRL_ID), 0);
            typed_call!(FAMILY, 0x00a4_6420, set_internal_map(e, this));
            return this;
        }
        index = index.wrapping_add(1);
    }
    // The translation calls 00a46410 by address here, and the typed version does too.
    let shader_count = e.call(0x00a4_6410, &args![property]).u32();
    if shader_count == 0 {
        return this;
    }
    let shader_maps = e.mem.u32(property.wrapping_add(PROPERTY_SHADER_MAPS));
    let mut index = 0u32;
    loop {
        let entry = if shader_maps != 0
            && index < u32::from(e.mem.u16(shader_maps.wrapping_add(SHADER_ARRAY_COUNT)))
        {
            let array = e.mem.u32(shader_maps.wrapping_add(SHADER_ARRAY_ENTRIES));
            e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
        } else {
            0
        };
        if entry == map {
            break;
        }
        index = index.wrapping_add(1);
        if index >= shader_count {
            return this;
        }
    }
    e.mem.set_u8(at.wrapping_add(SHADER_MAP), 1);
    e.mem.set_u32(at.wrapping_add(MAP_INDEX), index);
    let id = e.mem.u32(at.wrapping_add(CTRL_ID));
    e.call(NI_FREE, &args![id]);
    e.mem.set_u32(at.wrapping_add(CTRL_ID), 0);
    // The inlined SetInternalMap: the map is non-null here, so its body never runs; translated
    // as the exe has it.
    let target = e.mem.u32(at.wrapping_add(TARGET));
    if e.mem.u32(at.wrapping_add(MAP)) == 0 && target != 0 {
        let index = e.mem.u32(at.wrapping_add(MAP_INDEX));
        let found = if e.mem.u8(at.wrapping_add(SHADER_MAP)) != 0 {
            let shader_maps = e.mem.u32(target.wrapping_add(PROPERTY_SHADER_MAPS));
            if shader_maps != 0
                && index < u32::from(e.mem.u16(shader_maps.wrapping_add(SHADER_ARRAY_COUNT)))
            {
                let array = e.mem.u32(shader_maps.wrapping_add(SHADER_ARRAY_ENTRIES));
                e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
            } else {
                0
            }
        } else {
            let array = e.mem.u32(target.wrapping_add(PROPERTY_MAPS));
            e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
        };
        e.mem.set_u32(at.wrapping_add(MAP), found);
    }
    this
}

// Typed from 00a46890
/// `NiTextureTransformController`'s scalar deleting destructor: sets the vtable, frees the ID
/// (`00aa10f0`) and clears it, releases the interpolator (`InterlockedDecrement` of its count at
/// +4; `DeleteThis`, slot +4, at zero; the pointer is left as it is), runs the `NiTimeController`
/// destructor body (`00a6d290`) and, with bit 0 of `flags`, frees the 0x50 bytes (`00aa1460`).
/// Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    let id = e.mem.u32(at.wrapping_add(CTRL_ID));
    e.call(NI_FREE, &args![id]);
    e.mem.set_u32(at.wrapping_add(CTRL_ID), 0);
    let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
    if interpolator != 0
        && e.call(INTERLOCKED_DECREMENT, &args![interpolator.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(interpolator, 0x4, &[]);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a468f0
/// `NiTextureTransformController::CreateClone`: a new controller (0x50 bytes, `00aa13e0`;
/// constructed with no target, map or member, or null when the allocation fails), the base
/// members copied (`00a57620`) and the last index, shader flag, map index and member copied.
/// With a failed allocation the copies write through the null pointer as in the exe.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let at = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00a4_6740, construct(e, Ptr::new(block), 0, 0, 0))
    };
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let last = e.mem.u32(at.wrapping_add(LAST_INDEX));
    e.mem.set_u32(clone.addr().wrapping_add(LAST_INDEX), last);
    let shader = e.mem.u8(at.wrapping_add(SHADER_MAP));
    e.mem.set_u8(clone.addr().wrapping_add(SHADER_MAP), shader);
    let index = e.mem.u32(at.wrapping_add(MAP_INDEX));
    e.mem.set_u32(clone.addr().wrapping_add(MAP_INDEX), index);
    let member = e.mem.u32(at.wrapping_add(MEMBER));
    e.mem.set_u32(clone.addr().wrapping_add(MEMBER), member);
    clone
}

// Typed from 00a46950
/// `NiTextureTransformController::CreateObject`: a new controller (0x50 bytes, `00aa13e0`)
/// constructed with no target, map or member, or null when the allocation fails.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00a4_6740, construct(e, Ptr::new(block), 0, 0, 0))
}

// Typed from 00a46970
/// `NiTextureTransformController::LoadBinary`: the base class's `LoadBinary` (`00a57c70`), then
/// one byte (read into the argument's own stack slot, which holds the stream pointer before)
/// whose non-zero value is the shader map flag, the map index (4 bytes, straight into +0x44) and
/// the member (4 bytes). Files older than `0x0A010068` then run `00a645b0` on the stream.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00a5_7c70,
        forwarding::ni_float_interp_controller_load_binary(e, this, Ptr::new(stream))
    );
    e.with_stack(0xc, |e, locals| {
        let size_word = locals.addr();
        let member = locals.addr().wrapping_add(4);
        let slot = locals.addr().wrapping_add(8);
        e.mem.set_u32(slot, stream);
        stream_read(e, stream, slot, 1, size_word);
        let shader = e.mem.u8(slot) != 0;
        e.mem
            .set_u8(this.addr().wrapping_add(SHADER_MAP), u8::from(shader));
        stream_read(e, stream, this.addr().wrapping_add(MAP_INDEX), 4, size_word);
        stream_read(e, stream, member, 4, size_word);
        let member = e.mem.u32(member);
        e.mem.set_u32(this.addr().wrapping_add(MEMBER), member);
    });
    if e.mem.u32(stream.wrapping_add(STREAM_FILE_VERSION)) < 0x0a01_0068 {
        e.call(STREAM_LINK, &args![stream]);
    }
}

// Typed from 00a46a30
/// `NiTextureTransformController::SaveBinary` (`thiscall`, the stream): the base `SaveBinary`
/// (`00a57c00`), then `m_bShaderMap` (1 byte, copied into the low byte of the stream argument's
/// own stack slot first), `m_uiMapIndex` and `m_eMember` (4 bytes each), the component size word
/// being the function's one local.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00a5_7c00,
        forwarding::ni_bool_interp_controller_save_binary(e, this, Ptr::new(stream))
    );
    let shader = e.mem.u8(this.addr().wrapping_add(SHADER_MAP));
    e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let size_word = argument.wrapping_add(4);
        e.mem.set_u32(argument, stream);
        e.mem.set_u8(argument, shader);
        stream_write(e, stream, argument, 1, size_word);
        stream_write(e, stream, this.addr().wrapping_add(MAP_INDEX), 4, size_word);
        stream_write(e, stream, this.addr().wrapping_add(MEMBER), 4, size_word);
    });
}

// Typed from 00a46ac0
/// `NiTextureTransformController::GetViewerStrings` (`thiscall`, `RET 4`): runs the parent
/// class's `GetViewerStrings` (`00a576c0`) on `strings`, then appends the class name (the first
/// word of the `NiRTTI` record at `011f3f20`, passed through `NiGetViewerString`) to the
/// viewer-string array: when the 16-bit size (+0xA) has reached the capacity (+0x8) the array is
/// grown by the step (+0xE) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a5_76c0, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(0x00a7_d330, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(0x0096_ad30, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(0x0096_ae90, &args![strings, size, slot]);
    });
}
