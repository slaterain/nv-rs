//! `Precipitation` and the small functions of its unit: the roots' rotation and flushing, the
//! table and random helpers, the geometry-data constructor and the array accessors.

use engine_core::typed::leaf;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Precipitation;
use super::FAMILY;
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, draw, draw_f, facegen, game_update, pathing,
    scene,
};

/// The `Precipitation` vtable the destructor sets (`0104ed98`).
const PRECIPITATION_VTABLE: u32 = 0x0104_ed98;
/// `the angle tables`'s data: the `float` divisor (`011ccb34`), the `double` numerator (`01028338`)
/// and the two tables of 512 `float`s (`011f52e0`, `011f4ae0`).
const ANGLE_TABLE_DIVISOR: u32 = 0x011c_cb34;
const ANGLE_TABLE_NUMERATOR: u32 = 0x0102_8338;
const ANGLE_TABLE_FIRST: u32 = 0x011f_52e0;
const ANGLE_TABLE_SECOND: u32 = 0x011f_4ae0;
/// The `NiObject` base constructor (`00a5d3a0`) and the `NiAdditionalGeometryData` vtable.
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const ADDITIONAL_GEOMETRY_DATA_VTABLE: u32 = 0x0102_e274;
/// `00540830` (`RET 8`) and `005e03d0` on the member at +0x1c.
const ARRAY_INIT: u32 = 0x0054_0830;
const MEMBER_INIT: u32 = 0x005e_03d0;
/// The random helpers' doubles: divisor (`01029790`), factor (`01011590`) and addend (`0101a6b0`).
const RANDOM_DIVISOR: u32 = 0x0102_9790;
const RANDOM_FACTOR: u32 = 0x0101_1590;
const RANDOM_ADDEND: u32 = 0x0101_a6b0;
/// The `float` accumulator `006377c0` adds to (`011ae5d0`).
const PRECIP_ACCUMULATOR: u32 = 0x011a_e5d0;
/// The model loader (`011c3b3c`), its queue and file loads (`00444040`, `00447080`), its
/// find and after-load calls (`004472a0`, `0045a5e0`), and the `NiPointer` assignment
/// from another pointer (`006e5cc0`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_4040;
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
const MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
const MODEL_LOADER_AFTER_LOAD: u32 = 0x0045_a5e0;
const POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
/// The model test `0048cee0`, the string compare `00404dc0` and the snow model's path
/// (`0104ed9c`).
const MODEL_TEST: u32 = 0x0048_cee0;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const SNOW_MODEL_PATH: u32 = 0x0104_ed9c;
/// The 12-byte local's init (`0043d410`) and the local's destructor (`0040c110`).
const LOCAL_INIT: u32 = 0x0043_d410;
const LOCAL_DESTRUCT: u32 = 0x0040_c110;
/// A model's virtual slot +0x14 (its path), the model's virtual slot +0xa4 (the local),
/// a node's children (`00453470` count, `0043b4a0` child) and `UpdateProperties`.
const SLOT_MODEL_PATH: u32 = 0x14;
const SLOT_MODEL_SET: u32 = 0xa4;
const CHILD_COUNT: u32 = 0x0045_3470;
const CHILD_AT: u32 = 0x0043_b4a0;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// A node's virtual slots: detach a child (+0xe8, one word) and attach one (+0xdc, two
/// words: the child and 1); the child's object (`0045bc00`), the kind-of cast `00653270` to
/// the record at `012024e0`, the parent's `00461130` and the child builder `00637890`.
const SLOT_DETACH_CHILD: u32 = 0xe8;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const CHILD_OBJECT_GET: u32 = 0x0045_bc00;
const KIND_OF_CAST: u32 = 0x0065_3270;
const PRECIPITATION_RTTI: u32 = 0x0120_24e0;
const PARENT_NODE: u32 = 0x0046_1130;
const BUILD_CHILD: u32 = 0x0063_7890;

/// The `NiPointer` at `slot`'s value.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The parent's detach of the `NiPointer` at `this + offset` when it holds a node, then the
/// pointer cleared (the inlined sequence of `00637800` and `00636ed0`).
fn detach_root(e: &mut Engine, this: Ptr<Precipitation>, offset: u32) {
    let slot = this.addr().wrapping_add(offset);
    if pointer_get(e, slot) != 0 {
        let node = pointer_get(e, slot);
        let parent = e.get(this, Precipitation::pParent);
        e.vcall(parent, 0xe8, &args![node]);
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(0))
        );
    }
}

// Typed from 00636af0
/// `Precipitation`'s scalar deleting destructor: the destructor, frees the object when bit 0
/// of the flags is set, and answers `this`.
pub fn precipitation_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0063_6b20, precipitation_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00636b20
/// The `Precipitation` destructor: the vtable, both roots assigned null, `pQueuedModel`
/// cleared, then the roots' `NiPointer`s destroyed (+8, then +4).
pub fn precipitation_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PRECIPITATION_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + 4), Ptr::new(0))
    );
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + 8), Ptr::new(0))
    );
    e.mem.set_u32(base + 0x14, 0);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(base + 8))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(base + 4))
    );
}

// Typed from 00636bb0
/// Sets `pParent` to the value of the `NiPointer` global at `011deda4`.
pub fn set_parent_from_global(e: &mut Engine, this: Ptr) {
    let parent = typed_call!(
        cell_refs::FAMILY,
        0x0054_f4f0,
        cell_refs::local_map::precipitation_node(e)
    );
    e.mem.set_u32(this.addr() + 0xc, parent);
}

// Typed from 006377c0
/// Adds `value` to the float at `011ae5d0`.
pub fn add_to_accumulator(e: &mut Engine, value: f32) {
    let sum = x87_add(
        x87_load32(e.mem.u32(PRECIP_ACCUMULATOR)),
        x87_m32(value.to_bits()),
    );
    e.mem.set_u32(PRECIP_ACCUMULATOR, x87_store32(sum));
}

// Typed from 006377e0
/// Answers `this + 0xc8` (a member's address; by its callers the weather's precipitation
/// model).
pub fn member_at_c8(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0xc8)
}

// Typed from 00637800
/// `Precipitation::FlushAll`: detaches the last and then the current precipitation root from
/// the parent when they hold a node, and clears each detached one.
pub fn precipitation_flush_all(e: &mut Engine, this: Ptr<Precipitation>) {
    detach_root(e, this, 8);
    detach_root(e, this, 4);
}

// Typed from 00639730
/// A table lookup of an angle. The index is `_ftol2(([01028338] / [011ccb34]) * angle) & 0x1ff`;
/// the first out pointer gets the index's entry of the table at `011f52e0`, the second that of
/// the table at `011f4ae0`.
pub fn angle_tables(e: &mut Engine, angle: f32, first: Ptr, second: Ptr) {
    let divisor = x87_load32(e.global::<u32>(ANGLE_TABLE_DIVISOR));
    let numerator: f64 = e.global(ANGLE_TABLE_NUMERATOR);
    let scaled = x87_mul(x87_div(numerator, divisor), x87_m32(angle.to_bits()));
    let index = crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, scaled)
    )) & 0x1ff;
    let a = x87_quiet_bits(e.global::<u32>(ANGLE_TABLE_FIRST + 4 * index));
    e.mem.set_u32(first.addr(), a);
    let b = x87_quiet_bits(e.global::<u32>(ANGLE_TABLE_SECOND + 4 * index));
    e.mem.set_u32(second.addr(), b);
}

// Typed from 00639780
/// The random number divided by the double at `01029790`, stored as a float.
pub fn random_fraction(e: &mut Engine) -> f32 {
    let random = typed_call!(FAMILY, 0x0063_97b0, random(e)) as i32;
    let divisor = f64::from_bits(e.mem.u64(RANDOM_DIVISOR));
    f32::from_bits(x87_store32(x87_div(f64::from(random), divisor)))
}

// Typed from 006397b0
/// `_rand`, its answer passed on.
pub fn random(e: &mut Engine) -> u32 {
    let value = typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e));
    u32::from_ne_bytes(value.to_ne_bytes())
}

// Typed from 006397c0
/// The random number times the double at `01011590`, divided by the one at `01029790`, plus
/// the one at `0101a6b0`, stored as a float.
pub fn random_scaled(e: &mut Engine) -> f32 {
    let random = typed_call!(FAMILY, 0x0063_97b0, random(e)) as i32;
    let factor = f64::from_bits(e.mem.u64(RANDOM_FACTOR));
    let divisor = f64::from_bits(e.mem.u64(RANDOM_DIVISOR));
    let addend = f64::from_bits(e.mem.u64(RANDOM_ADDEND));
    let value = x87_add(x87_div(x87_mul(f64::from(random), factor), divisor), addend);
    f32::from_bits(x87_store32(value))
}

// Typed from 006397f0
/// A point made from the three floats (each copied through `FLD`/`FSTP`), its three words
/// copied to `this`.
pub fn store_point(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    e.with_stack(12, |e, temporary| {
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(
                e,
                temporary,
                x87_quiet_bits(x.to_bits()),
                x87_quiet_bits(y.to_bits()),
                x87_quiet_bits(z.to_bits())
            )
        );
        for word in 0..3 {
            let value = e.mem.u32(point.wrapping_add(word * 4));
            e.mem.set_u32(this.addr().wrapping_add(word * 4), value);
        }
    });
}

// Typed from 00639830
/// A constructor of a class derived from `NiAdditionalGeometryData`: the `NiObject` base
/// constructor, the vtable, `00540830` on `+0x1c` with 0 and 1, `+8` cleared, the low 16 bits
/// of `kind` at `+0xc`, `count` at `+0x10`, a block of `count` 0x1c-byte elements (`00401000`;
/// all ones as the size when `count * 0x1c` overflows) each built by `00639940` at `+0x14`
/// (null when the allocation fails), `005e03d0` on `+0x1c`, and `last` at `+0x18`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the low 16 bits of kind.
pub fn additional_geometry_data_construct(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    count: u32,
    last: u32,
) -> Ptr {
    let base = this.addr();
    e.call(NI_OBJECT_CONSTRUCTOR, &args![base]);
    e.mem.set_u32(base, ADDITIONAL_GEOMETRY_DATA_VTABLE);
    e.call(ARRAY_INIT, &args![base + 0x1c, 0u32, 1u32]);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u16(base + 0xc, kind as u16);
    e.mem.set_u32(base + 0x10, count);
    let size = count.saturating_mul(0x1c);
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr();
    if block != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, block, 0x1cu32, count as i32, 0x0063_9940u32)
        );
    }
    e.mem.set_u32(base + 0x14, block);
    e.call(MEMBER_INIT, &args![base + 0x1c]);
    e.mem.set_u32(base + 0x18, last);
    this
}

// Typed from 00639940
/// Clears the six words at +4 to +0x18 and the byte at +0, sets the mode bits with
/// `fn_006399a0(0)` and answers `this`.
pub fn clear_and_set_mode(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [4u32, 8, 0xc, 0x10, 0x14, 0x18] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base, 0);
    typed_call!(FAMILY, 0x0063_99a0, set_mode_bits(e, this, 0));
    this
}

// Typed from 006399a0
/// The byte at +0 becomes `(byte & 0xf9) | mode_bits(value)`.
pub fn set_mode_bits(e: &mut Engine, this: Ptr, value: u32) {
    let bits = typed_call!(FAMILY, 0x0063_99e0, mode_bits(e, this, value));
    let byte = e.mem.u8(this.addr());
    e.mem.set_u8(this.addr(), (byte & 0xf9) | bits);
}

// Typed from 006399e0
/// 2 for 0, 3 for 0x4000 and 3 for anything else.
pub fn mode_bits(_e: &mut Engine, _this: Ptr, value: u32) -> u8 {
    if value == 0 {
        2
    } else {
        3
    }
}

// Typed from 00639a10
/// The low 3 bits of the 16-bit word at `+0xac`, zero-extended.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the low 16 bits (AX).
pub fn low_three_bits(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(FAMILY, 0x0063_9a30, masked_bits(e, this, 7, 0)) as u16)
}

// Typed from 00639a30
/// The 16-bit word at `+0xac` masked with the low 16 bits of `mask`, shifted right
/// (arithmetic) by the low 16 bits of `shift` (the CPU uses its low 5).
#[allow(clippy::cast_possible_truncation)] // The exe keeps the low 16 bits of mask and shift.
pub fn masked_bits(e: &mut Engine, this: Ptr, mask: u32, shift: u32) -> i32 {
    let bits = u32::from(e.mem.u16(this.addr() + 0xac)) & u32::from(mask as u16);
    (bits as i32) >> (u32::from(shift as u16) & 0x1f)
}

// Typed from 00639a60
/// Below the count of the array at `+0x18`, the pointer in element `index`'s slot;
/// otherwise null.
pub fn element_at_18(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let array = this.addr() + 0x18;
    if index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0065_8930,
            dispatch::scene::array_size(e, Ptr::new(array))
        ))
    {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
    } else {
        0
    }
}

// Typed from 00639aa0
/// The `float` at +0x48 (`FLD`, in `ST0`).
pub fn float_at_48(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x48)))
}

// Typed from 00639ac0
/// Below the 16-bit count of the array at `+0x54`, the pointer in element `index`'s slot;
/// otherwise null.
pub fn element_at_54(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index < u32::from(typed_call!(FAMILY, 0x0063_9b00, count_at_54(e, this))) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x54, index)
        );
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
    } else {
        0
    }
}

// Typed from 00639b00
/// Calls `009938b0` with `ECX` = `this + 0x54` and passes on its 16-bit result.
pub fn count_at_54(e: &mut Engine, this: Ptr) -> u16 {
    typed_call!(
        dispatch::FAMILY,
        0x0099_38b0,
        dispatch::scene::esize(e, this.byte_add(0x54))
    )
}

// Typed from 00639b20
/// The `float` at +0x5c (`FLD`, in `ST0`).
pub fn float_at_5c(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x5c)))
}

// Typed from 00639b40
/// The word at +0x3c.
pub fn word_at_3c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x3c))
}

// Typed from 00636bd0
/// `Precipitation::Load`, the model overload: nothing while the last precipitation root
/// still holds a node. Otherwise, a model that `0048cee0` accepts is queued with the model
/// loader (on its path, six zero words) and becomes `pQueuedModel`; any other model (or
/// none) loads no file (`Load_ov2` with a null path).
pub fn precipitation_load(e: &mut Engine, this: Ptr<Precipitation>, model: Ptr) {
    let last = this.addr().wrapping_add(8);
    if pointer_get(e, last) != 0 {
        return;
    }
    if model.addr() != 0 && e.call(MODEL_TEST, &args![model]).u32() != 0 {
        let path = e.vcall(model.addr(), SLOT_MODEL_PATH, &args![]).u32();
        let loader = e.global::<u32>(MODEL_LOADER);
        e.call(
            MODEL_LOADER_QUEUE_MODEL,
            &args![loader, path, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
        e.set(this, Precipitation::pQueuedModel, model.addr());
    } else {
        typed_call!(
            FAMILY,
            0x0063_6c40,
            precipitation_load_ov2(e, this, Ptr::new(0))
        );
    }
}

// Typed from 00636c40
/// `Precipitation::Load`, the path overload: when the current root holds a node it is
/// detached from the parent (slot +0xe8), becomes the last root (`006e5cc0`), the last root
/// is attached again (slot +0xdc with 1) and the current root is cleared. With a non-empty
/// path whose file the model loader loads: whether the path is the snow model is kept, a
/// 12-byte local is set up (0.0, 0, 0) and passed to the model's virtual slot +0xa4 (with
/// 0), a new `NiNode` becomes the current root and `fBirthRate` 0.0; then for each child of
/// the model whose virtual slot +0xc answers an object, `0045bc00` (with 0) on that object
/// is cast to the record at `012024e0`; a cast child is built by `00637890` (the child, what
/// `00461130` answers for the parent, the snow flag) and a built one attached to the
/// current root (slot +0xdc with 1). Finally the current root is attached to the parent
/// (slot +0xdc with 1) and its properties updated.
pub fn precipitation_load_ov2(e: &mut Engine, this: Ptr<Precipitation>, path: Ptr) {
    let base = this.addr();
    let current = base.wrapping_add(4);
    let last = base.wrapping_add(8);
    if pointer_get(e, current) != 0 {
        let node = pointer_get(e, current);
        let parent = e.get(this, Precipitation::pParent);
        e.vcall(parent, SLOT_DETACH_CHILD, &args![node]);
        e.call(POINTER_ASSIGN_POINTER, &args![last, current]);
        let node = pointer_get(e, last);
        let parent = e.get(this, Precipitation::pParent);
        e.vcall(parent, SLOT_ATTACH_CHILD, &args![node, 1u32]);
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(current), Ptr::new(0))
        );
    }
    let path = path.addr();
    if path == 0 || e.mem.u8(path) == 0 {
        return;
    }
    let loader = e.global::<u32>(MODEL_LOADER);
    let model = e
        .call(
            MODEL_LOADER_LOAD_FILE,
            &args![loader, path, 0u32, 1u32, 0u32, 0u32, 0u32],
        )
        .u32();
    if model == 0 {
        return;
    }
    let snow = e.call(STRING_COMPARE, &args![path, SNOW_MODEL_PATH]).u32() == 0;
    e.with_stack(0xc, |e, local| {
        e.call(LOCAL_INIT, &args![local.addr(), 0.0f32, 0u32, 0u32]);
        e.vcall(model, SLOT_MODEL_SET, &args![local.addr(), 0u32]);
    });
    let memory = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xacu32));
    let node = if memory != 0 {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, Ptr::new(memory), 0u32)
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(current), Ptr::new(node))
    );
    e.set(
        this,
        Precipitation::fBirthRate,
        f32::from_bits(x87_store32(0.0)),
    );
    let mut index = 0u32;
    while index < e.call(CHILD_COUNT, &args![model]).u32() {
        let child = e.call(CHILD_AT, &args![model, index]).u32();
        let object = e.vcall(child, 0xc, &args![]).u32();
        let cast = if object != 0 {
            let inner = e.call(CHILD_OBJECT_GET, &args![object, 0u32]).u32();
            e.call(KIND_OF_CAST, &args![PRECIPITATION_RTTI, inner])
                .u32()
        } else {
            0
        };
        if cast != 0 {
            let parent = e.get(this, Precipitation::pParent);
            let from_parent = e.call(PARENT_NODE, &args![parent]).u32();
            let built = e
                .call(
                    BUILD_CHILD,
                    &args![this, cast, from_parent, u32::from(snow)],
                )
                .u32();
            if built != 0 {
                let root = pointer_get(e, current);
                e.vcall(root, SLOT_ATTACH_CHILD, &args![built, 1u32]);
            }
        }
        index = index.wrapping_add(1);
    }
    let root = pointer_get(e, current);
    let parent = e.get(this, Precipitation::pParent);
    e.vcall(parent, SLOT_ATTACH_CHILD, &args![root, 1u32]);
    let root = pointer_get(e, current);
    e.call(UPDATE_PROPERTIES, &args![root]);
}

/// `fn_00636ed0`'s property lookup: type 3 when its kind (`00441110`) is 0x12, else 0.
fn kind_0x12_property(e: &mut Engine, child: u32) -> u32 {
    if e.call(0x00a5_9d30, &args![child, 3u32]).u32() == 0 {
        return 0;
    }
    let property = e.call(0x00a5_9d30, &args![child, 3u32]).u32();
    if typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(property))
    ) == 0x12
    {
        e.call(0x00a5_9d30, &args![child, 3u32]).u32()
    } else {
        0
    }
}

/// `fn_00636ed0`'s per-child step: scales the child's active count by `factor` (as bits) and
/// adds its share to `fBirthRate`.
#[allow(clippy::cast_possible_truncation)] // The exe's 16-bit truncations.
fn scale_child(e: &mut Engine, this: Ptr<Precipitation>, child: u32, property: u32, factor: u32) {
    let data = e.call(0x0054_95f0, &args![child]).u32();
    let count = i32::from(e.call(0x0045_67e0, &args![data]).u16());
    let divisor = e.call(0x005f_5f80, &args![property]).i32();
    // `CDQ; IDIV`: a zero divisor faults in the exe as here.
    let per_unit = (count / divisor) as u16;
    let word = e.call(0x005f_5f80, &args![property]).i32();
    let [a, b, ..] =
        engine_core::x87::fistp_chop(x87_mul(f64::from(word), x87_m32(factor))).to_le_bytes();
    let scaled = u16::from_le_bytes([a, b]);
    let product = per_unit.wrapping_mul(scaled);
    let current = e.vcall(data, 0xa8, &args![]).u16();
    if product != current {
        let full = u32::from(per_unit) * u32::from(scaled);
        e.vcall(data, 0xa4, &args![full]);
        if scaled != 0 {
            let value = e.call(0x004a_8ae0, &args![data]).u16();
            e.vcall(data, 0x8c, &args![u32::from(value)]);
        } else {
            e.vcall(data, 0x8c, &args![0u32]);
        }
    }
    let word = e.call(0x005f_5f80, &args![property]).i32();
    let rate = e.get(this, Precipitation::fBirthRate).to_bits();
    let sum = x87_add(x87_mul(f64::from(word), x87_m32(factor)), x87_m32(rate));
    e.set(
        this,
        Precipitation::fBirthRate,
        f32::from_bits(x87_store32(sum)),
    );
}

/// `fn_00636ed0`'s loop over the children of the root at `this + offset`.
fn scale_children(e: &mut Engine, this: Ptr<Precipitation>, offset: u32, factor: u32) {
    let slot = this.addr().wrapping_add(offset);
    let mut index = 0u32;
    loop {
        let root = pointer_get(e, slot);
        let child = e.call(0x0043_b4a0, &args![root, index]).u32();
        index = index.wrapping_add(1);
        if child == 0 {
            break;
        }
        let property = kind_0x12_property(e, child);
        if property != 0 {
            scale_child(e, this, child, property, factor);
        }
    }
}

/// The weather's precipitation model loaded: its path through slot +0x14, then `Load_ov2`.
fn load_weather_model(e: &mut Engine, this: Ptr<Precipitation>, weather: u32) {
    let model = typed_call!(FAMILY, 0x0063_77e0, member_at_c8(e, Ptr::new(weather)));
    let path = e.vcall(model.addr(), SLOT_MODEL_PATH, &args![]).u32();
    typed_call!(
        FAMILY,
        0x0063_6c40,
        precipitation_load_ov2(e, this, Ptr::new(path))
    );
}

// Typed from 00636ed0
/// The precipitation's per-frame update: from the sky, an underwater flag, the current and
/// other weathers and a fraction; low and high bounds from them; when the singleton test
/// passes both roots are detached and the weathers' models loaded, else the queued model is
/// matched or replaced; then the last root is detached at a full fraction, `fBirthRate` is
/// reset, and with a root the elapsed time is added, the underwater flag may be set from the
/// camera against the water height, the children are scaled by the fraction's part of each
/// root and `fBirthRate` gathered; finally each root gets the underwater flag.
pub fn precipitation_update(e: &mut Engine, this: Ptr<Precipitation>, elapsed: f32) {
    let current_slot = this.addr().wrapping_add(4);
    let last_slot = this.addr().wrapping_add(8);
    let sky = typed_call!(
        game_update::FAMILY,
        0x0046_dd00,
        game_update::cell_frame::sky_instance(e)
    );
    let mut underwater = typed_call!(
        scene::FAMILY,
        0x0047_6c90,
        scene::frame::word_at_f8(e, Ptr::new(sky))
    ) == 1
        || typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, Ptr::new(sky))
        ) == 0;
    let current = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, Ptr::new(sky))
    );
    let other = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(sky))
    );
    let fraction = x87_store32(e.call(0x0064_47d0, &args![sky]).f64());
    let low = if current != 0 {
        let argument = x87_quiet_bits(e.global::<u32>(0x0102_31e0));
        let value = e
            .call(0x004e_d230, &args![current, 6u32, argument, 0.0f32])
            .f64();
        x87_store32(value)
    } else {
        x87_store32(0.0)
    };
    let low = x87_quiet_bits(low);
    let high = if other != 0 {
        let fallback = x87_quiet_bits(e.global::<u32>(0x0101_7d00));
        let value = e
            .call(0x004e_d230, &args![other, 7u32, 1.0f32, fallback])
            .f64();
        x87_store32(value)
    } else {
        x87_quiet_bits(e.global::<u32>(0x0101_7d00))
    };
    let high = x87_quiet_bits(high);

    let singleton = e.global::<u32>(0x011d_e45c);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, singleton)
    ) {
        detach_root(e, this, 8);
        detach_root(e, this, 4);
        if typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(sky))
        ) != 0
        {
            let weather = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(sky))
            );
            load_weather_model(e, this, weather);
        }
        if typed_call!(
            facegen::FAMILY,
            0x0044_edb0,
            facegen::keyframe::word_at_10(e, Ptr::new(sky))
        ) != 0
        {
            let weather = typed_call!(
                facegen::FAMILY,
                0x0044_edb0,
                facegen::keyframe::word_at_10(e, Ptr::new(sky))
            );
            load_weather_model(e, this, weather);
        }
    } else if e.get(this, Precipitation::pQueuedModel) != 0 {
        let model = typed_call!(FAMILY, 0x0063_77e0, member_at_c8(e, Ptr::new(current))).addr();
        let mut done = false;
        if model != 0 {
            let queued = e.get(this, Precipitation::pQueuedModel);
            let queued_test = e.call(0x0048_cee0, &args![queued]).u32();
            if queued_test == e.call(0x0048_cee0, &args![model]).u32() {
                let model_path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
                let queued = e.get(this, Precipitation::pQueuedModel);
                let queued_path = e.vcall(queued, SLOT_MODEL_PATH, &args![]).u32();
                if e.call(0x0040_4dc0, &args![queued_path, model_path]).u32() == 0 {
                    let model =
                        typed_call!(FAMILY, 0x0063_77e0, member_at_c8(e, Ptr::new(current))).addr();
                    let path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
                    e.with_stack(4, |e, local| {
                        typed_call!(
                            animation::FAMILY,
                            0x0063_3c90,
                            animation::queued::pointer_init(e, local, Ptr::new(0))
                        );
                        let loader = e.global::<u32>(MODEL_LOADER);
                        if e.call(MODEL_LOADER_FIND_MODEL, &args![loader, path, local.addr()])
                            .u8()
                            != 0
                        {
                            e.set(this, Precipitation::pQueuedModel, 0);
                            typed_call!(
                                FAMILY,
                                0x0063_6c40,
                                precipitation_load_ov2(e, this, Ptr::new(path))
                            );
                            let loader = e.global::<u32>(MODEL_LOADER);
                            e.call(MODEL_LOADER_AFTER_LOAD, &args![loader, path]);
                        }
                        e.call(LOCAL_DESTRUCT, &args![local.addr()]);
                    });
                    done = true;
                }
            }
        }
        if !done {
            e.set(this, Precipitation::pQueuedModel, 0);
            typed_call!(
                FAMILY,
                0x0063_6bd0,
                precipitation_load(e, this, Ptr::new(model))
            );
        }
    } else if e.call(0x0063_4870, &args![sky]).u8() != 0 && current != 0 {
        let model = typed_call!(FAMILY, 0x0063_77e0, member_at_c8(e, Ptr::new(current)));
        typed_call!(FAMILY, 0x0063_6bd0, precipitation_load(e, this, model));
    }

    // `FCOMP double 1.0; TEST AH,1`: detached unless below 1.0 or unordered.
    let one: f64 = e.global(0x0101_2070);
    let fraction_value = x87_load32(fraction);
    if fraction_value >= one {
        detach_root(e, this, 8);
    }
    e.set(
        this,
        Precipitation::fBirthRate,
        f32::from_bits(x87_store32(0.0)),
    );
    if pointer_get(e, current_slot) != 0 || pointer_get(e, last_slot) != 0 {
        e.call(0x0063_77c0, &args![x87_quiet(elapsed)]);
        let player = e.global::<u32>(0x011d_ea3c);
        if player != 0
            && typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, player)
            ) != 0
        {
            let cell = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, player)
            );
            if typed_call!(
                scene::FAMILY,
                0x0045_18e0,
                scene::frame::cell_has_water(e, Ptr::new(cell))
            ) {
                let holder = typed_call!(
                    game_update::FAMILY,
                    0x0045_c670,
                    game_update::readers::world_root(e)
                );
                let node = typed_call!(
                    game_update::FAMILY,
                    0x0055_8310,
                    game_update::readers::first_child(e, holder)
                );
                let position = typed_call!(
                    draw::FAMILY,
                    0x0045_bb80,
                    draw::packet::world_translate(e, node)
                );
                let water = e.call(0x0057_b0a0, &args![player]).f64();
                let z = x87_load32(e.mem.u32(position.wrapping_add(8)));
                if z < water {
                    underwater = true;
                }
            }
        }
        if pointer_get(e, current_slot) != 0 {
            let low_value = x87_load32(low);
            let mut factor = x87_store32(0.0);
            if low_value < fraction_value {
                let numerator = x87_sub(fraction_value, x87_m32(low));
                let denominator = x87_sub(1.0, low_value);
                factor = x87_store32(x87_div(numerator, denominator));
            }
            scale_children(e, this, 4, factor);
        }
        if pointer_get(e, last_slot) != 0 {
            let high_value = x87_load32(high);
            let mut factor = x87_store32(0.0);
            if high_value > fraction_value {
                let ratio = x87_div(fraction_value, x87_m32(high));
                factor = x87_store32(x87_sub(1.0, ratio));
            }
            scale_children(e, this, 8, factor);
        }
    }
    for slot in [current_slot, last_slot] {
        if pointer_get(e, slot) != 0 {
            let root = pointer_get(e, slot);
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(root), u8::from(underwater))
            );
        }
    }
}

// ---- 00637890: the precipitation child builder ----

/// The calls `00637890` makes (see the translation's comments for what each one does): the
/// root's first controller and a controller's next, the kind-of test and cast with the RTTI
/// records, the birth-rate interpolator, the transforms, the model's geometry and its
/// accessors, the block allocations and the point helpers, the emitters' objects and getters,
/// the bound, the properties, `PrepareObject` and the additional geometry data's setters.
const CHILD_FIRST_CONTROLLER: u32 = 0x0043_b230;
const CHILD_NEXT_CONTROLLER: u32 = 0x004a_8a90;
const CHILD_KIND_OF: u32 = 0x0043_b300;
const CHILD_RTTI_EMITTER_CONTROLLER: u32 = 0x0120_24e8;
const CHILD_RTTI_EMITTER: u32 = 0x0120_2540;
const CHILD_BIRTH_RATE_INTERPOLATOR: u32 = 0x0063_9b60;
const CHILD_TRANSFORM_CONSTRUCT: u32 = 0x0047_6a80;
const CHILD_FIRST_CHILD: u32 = 0x004d_7d70;
const CHILD_RTTI_CHILD_WITH_MODEL: u32 = 0x0120_2530;
const CHILD_RTTI_CHILD_WITH_EXTENT: u32 = 0x0120_2528;
const CHILD_RTTI_MODEL_NODE: u32 = 0x0120_2538;
const CHILD_RTTI_GEOMETRY: u32 = 0x011f_4acc;
const CHILD_FLOAT_50: u32 = 0x004a_7bd0;
const CHILD_RTTI_TRI_STRIPS: u32 = 0x011f_4a20;
const CHILD_MODEL_GEOMETRY: u32 = 0x0054_95f0;
const CHILD_RTTI_TRI_SHAPE_DATA: u32 = 0x011f_4a88;
const CHILD_VERTEX_COUNT: u32 = 0x004a_8ae0;
const CHILD_TRIANGLE_COUNT: u32 = 0x0080_41a0;
const CHILD_VERTICES: u32 = 0x007a_f430;
const CHILD_TEXTURE_COORDINATES: u32 = 0x0055_b980;
const CHILD_TRIANGLES: u32 = 0x00a7_b850;
const CHILD_MIN: u32 = 0x0048_65f0;
const CHILD_ALLOCATE: u32 = 0x0040_1000;
const CHILD_VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const CHILD_POINT_CONSTRUCTOR: u32 = 0x0068_15c0;
const CHILD_INDEX_ALLOCATE: u32 = 0x00aa_1070;
const CHILD_OBJECT_NEW: u32 = 0x00aa_13e0;
const CHILD_TRI_SHAPE_DYNAMIC_DATA: u32 = 0x00a8_16a0;
const CHILD_TRI_SHAPE: u32 = 0x00a7_4480;
const CHILD_POINT_SCALED: u32 = 0x004a_3760;
const CHILD_TEXTURE_POINT: u32 = 0x0045_2dc0;
const CHILD_POINT_TIMES: u32 = 0x0045_bb20;
const CHILD_POINT_PLUS: u32 = 0x0043_9e90;
const CHILD_TRANSFORM_POINT: u32 = 0x0052_4c40;
const CHILD_TRANSFORM_ROTATE: u32 = 0x004b_4500;
const CHILD_SINE_COSINE: u32 = 0x0041_69a0;
const CHILD_TRANSFORM_INVERT: u32 = 0x004b_4880;
const CHILD_TRANSFORM_PRODUCT: u32 = 0x0062_c250;
const CHILD_EMITTER_OBJECT: u32 = 0x006a_1b60;
const CHILD_EMITTER_OBJECT_2: u32 = 0x0044_edb0;
const CHILD_WORLD_TRANSFORM: u32 = 0x0046_1130;
const CHILD_BOUND: u32 = 0x0053_7b10;
const CHILD_BOUND_RADIUS: u32 = 0x0084_d030;
const CHILD_BOUND_SET_RADIUS: u32 = 0x0063_f790;
const CHILD_SHAPE_SET_BOUND: u32 = 0x004a_5200;
const CHILD_CLAMP_LOW: u32 = 0x0040_ebd0;
const CHILD_CLAMP_HIGH: u32 = 0x0040_4010;
const CHILD_HALF: u32 = 0x0101_1588;
const CHILD_TWO: u32 = 0x0101_1590;
const CHILD_CORNER: u32 = 0x0101_2054;
const CHILD_SET_DATA_BLOCK_COUNT: u32 = 0x00a7_2ca0;
const CHILD_SET_DATA_BLOCK: u32 = 0x00a7_2bb0;
const CHILD_SET_DATA_STREAM: u32 = 0x00a7_26a0;
const CHILD_SHAPE_SET_DATA: u32 = 0x0053_9ef0;
const CHILD_GET_PROPERTY: u32 = 0x00a5_9d30;
const CHILD_ATTACH_PROPERTY: u32 = 0x0043_9410;
const CHILD_REMOVE_PROPERTY: u32 = 0x00a5_b230;
const CHILD_PRECIPITATION_PROPERTY: u32 = 0x00bb_0d40;
const CHILD_PROPERTY_SET: u32 = 0x005a_8060;
const CHILD_PREPARE_OBJECT: u32 = 0x00b5_7e30;
const CHILD_FREE: u32 = 0x0040_1030;
const CHILD_QUAD_SIZE: u32 = 0x0079_2760;
const CHILD_SPEED_RANGE: u32 = 0x0049_5460;
const CHILD_DECLINATION: u32 = 0x007d_f1f0;
const CHILD_DECLINATION_RANGE: u32 = 0x0052_6ac0;
const CHILD_PLANE: u32 = 0x0052_6ae0;
const CHILD_PLANE_RANGE: u32 = 0x0075_9450;
const CHILD_RADIUS: u32 = 0x0050_81b0;
const CHILD_RTTI_BOX_EMITTER: u32 = 0x0120_2518;
const CHILD_RTTI_SPHERE_EMITTER: u32 = 0x0120_2510;
const CHILD_RTTI_CYLINDER_EMITTER: u32 = 0x0120_2508;
const CHILD_RTTI_MESH_EMITTER: u32 = 0x0120_2500;
const CHILD_ROOT_OBJECT: u32 = 0x0096_11e0;
const CHILD_IS_KIND_OF_ROOT: u32 = 0x0045_bad0;
const CHILD_RTTI_BILLBOARD_NODE: u32 = 0x011f_4aa0;
const CHILD_TABLE_DIVISOR: u32 = 0x011c_cb34;

/// The kind-of test (`0043b300`) of `object` against `record`.
fn child_is_kind_of(e: &mut Engine, record: u32, object: u32) -> bool {
    e.call(CHILD_KIND_OF, &args![record, object]).u32() & 0xff != 0
}

/// A block of `count` elements of `size` bytes (`00401000`; all ones as the size when it
/// overflows), each built by `006815c0` (`00401050`); null when the allocation fails.
fn child_new_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    let block = e.call(CHILD_ALLOCATE, &args![bytes]).u32();
    if block == 0 {
        return 0;
    }
    e.call(
        CHILD_VECTOR_CONSTRUCTOR,
        &args![block, size, count, CHILD_POINT_CONSTRUCTOR],
    );
    block
}

/// Copies `words` words from `from` to `to`.
fn child_copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from.wrapping_add(i * 4));
        e.mem.set_u32(to.wrapping_add(i * 4), value);
    }
}

/// A new `NiTriShape` (0xc4 bytes) of a new `NiTriShapeDynamicData` (0x5c bytes; vertices,
/// positions, texture coordinates, triangles, indices); null parts when an allocation fails.
fn child_new_tri_shape(
    e: &mut Engine,
    vertices: u32,
    positions: u32,
    coordinates: u32,
    triangles: u32,
    indices: u32,
) -> u32 {
    let block = e.call(CHILD_OBJECT_NEW, &args![0xc4u32]).u32();
    if block == 0 {
        return 0;
    }
    let data_block = e.call(CHILD_OBJECT_NEW, &args![0x5cu32]).u32();
    let data = if data_block != 0 {
        e.call(
            CHILD_TRI_SHAPE_DYNAMIC_DATA,
            &args![
                data_block,
                vertices,
                positions,
                0u32,
                0u32,
                coordinates,
                1u32,
                0u32,
                triangles,
                indices,
                0u32,
                0u32
            ],
        )
        .u32()
    } else {
        0
    };
    e.call(CHILD_TRI_SHAPE, &args![block, data]).u32()
}

/// `FLD dword` of the float at `addr`.
fn child_fld(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// A `float` memory operand at `addr`.
fn child_fmem(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

/// A `double` memory operand at `addr`.
fn child_dmem(e: &Engine, addr: u32) -> f64 {
    f64::from_bits(e.mem.u64(addr))
}

/// A float pushed through `FLD dword`/`FSTP dword`.
fn child_float_arg(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// The emitter's transform into `transform` (13 words): the product of the inverse of
/// `second`'s world transform and `first`'s, then the velocity's rotation by it into
/// `rotated` (3 words).
#[allow(clippy::too_many_arguments)]
fn child_emitter_transform(
    e: &mut Engine,
    first: u32,
    second: u32,
    slots: [u32; 5],
    transform: u32,
    velocity: u32,
    rotated: u32,
) {
    let [first_copy, second_copy, inverse, product, rotation] = slots;
    let world = e.call(CHILD_WORLD_TRANSFORM, &args![first]).u32();
    child_copy_words(e, world, first_copy, 13);
    let world = e.call(CHILD_WORLD_TRANSFORM, &args![second]).u32();
    child_copy_words(e, world, second_copy, 13);
    e.call(CHILD_TRANSFORM_CONSTRUCT, &args![inverse]);
    e.call(CHILD_TRANSFORM_INVERT, &args![second_copy, inverse]);
    let result = e
        .call(
            CHILD_TRANSFORM_PRODUCT,
            &args![inverse, product, first_copy],
        )
        .u32();
    child_copy_words(e, result, transform, 13);
    let point = e
        .call(
            CHILD_TRANSFORM_ROTATE,
            &args![transform, rotation, velocity],
        )
        .u32();
    child_copy_words(e, point, rotated, 3);
}

/// [`child_emitter_transform`] for the box, sphere and cylinder emitters: their `006a1b60`
/// object (`first`, already fetched) and `0044edb0` object.
fn child_emitter_transform_split(
    e: &mut Engine,
    emitter: u32,
    slots: [u32; 5],
    first: u32,
    transform: u32,
    velocity: u32,
    rotated: u32,
) {
    let [first_copy, second_copy, inverse, product, rotation] = slots;
    let world = e.call(CHILD_WORLD_TRANSFORM, &args![first]).u32();
    child_copy_words(e, world, first_copy, 13);
    let second = e.call(CHILD_EMITTER_OBJECT_2, &args![emitter]).u32();
    let world = e.call(CHILD_WORLD_TRANSFORM, &args![second]).u32();
    child_copy_words(e, world, second_copy, 13);
    e.call(CHILD_TRANSFORM_CONSTRUCT, &args![inverse]);
    e.call(CHILD_TRANSFORM_INVERT, &args![second_copy, inverse]);
    let result = e
        .call(
            CHILD_TRANSFORM_PRODUCT,
            &args![inverse, product, first_copy],
        )
        .u32();
    child_copy_words(e, result, transform, 13);
    let point = e
        .call(
            CHILD_TRANSFORM_ROTATE,
            &args![transform, rotation, velocity],
        )
        .u32();
    child_copy_words(e, point, rotated, 3);
}

/// The height bound `scale * rotated.z + transform.z` (stored) clamped by `clamp` against
/// `transform.z`, as the float it answers.
fn child_height_bound(
    e: &mut Engine,
    clamp: u32,
    scale: u32,
    rotated_z: u32,
    translate_z: u32,
) -> u32 {
    let height = x87_store32(x87_add(
        x87_mul(child_fld(e, scale), child_fmem(e, rotated_z)),
        child_fmem(e, translate_z),
    ));
    let bound = e
        .call(
            clamp,
            &args![child_float_arg(e, translate_z), x87_quiet_bits(height)],
        )
        .f64();
    x87_store32(bound)
}

/// The corner made by `00416870` into `temporary` and copied to `to`.
fn child_corner(e: &mut Engine, temporary: u32, to: u32, x: u32, y: u32, z: u32) {
    let point = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, temporary, x, y, z)
    );
    child_copy_words(e, point, to, 3);
}

/// The sphere's and cylinder's corners: `(-r, -r, low height)` and `(r, r, high height)` with
/// `r` from `005081b0` (asked for each value).
#[allow(clippy::too_many_arguments)]
fn child_radius_corners(
    e: &mut Engine,
    emitter: u32,
    temporaries: [u32; 2],
    scale: u32,
    rotated_z: u32,
    translate_z: u32,
    low: u32,
    high: u32,
) {
    let z = child_height_bound(e, CHILD_CLAMP_LOW, scale, rotated_z, translate_z);
    let y = x87_store32(-e.call(CHILD_RADIUS, &args![emitter]).f64());
    let x = x87_store32(-e.call(CHILD_RADIUS, &args![emitter]).f64());
    child_corner(e, temporaries[0], low, x, y, z);
    let z = child_height_bound(e, CHILD_CLAMP_HIGH, scale, rotated_z, translate_z);
    let y = x87_store32(e.call(CHILD_RADIUS, &args![emitter]).f64());
    let x = x87_store32(e.call(CHILD_RADIUS, &args![emitter]).f64());
    child_corner(e, temporaries[1], high, x, y, z);
}

// Typed from 00637890
/// The precipitation geometry for one cast child: the root's first emitter controller gives
/// the emitter and the particle count (the birth rate interpolator's value times the
/// emitter's float, truncated to 16 bits); a model root repeats its model's triangle data
/// (at most `0xffff / vertices` copies into new position, texture coordinate and index
/// blocks) while another root makes quads of four corners scaled by the emitter's size (at
/// most `0x3fff`), then the particles are placed in the emitter's volume, the geometry data
/// is given to the shape with its bound, and the shape gets the model's properties, a new
/// precipitation property and `PrepareObject`. Answers the new `NiTriShape` or null.
pub fn build_precipitation_child(
    e: &mut Engine,
    _this: Ptr<Precipitation>,
    root: u32,
    _unused_2: u32,
    snow: u32,
) -> u32 {
    e.with_stack(0x850, |e, frame| {
        let f = frame.addr();
        let at = |offset: u32| f + 0x850 - offset;
        build_child_body(e, root, snow, &at)
    })
}

/// The body of [`build_precipitation_child`]; `at(x)` is the frame address `EBP - x`.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the low 16 bits of the counts.
fn build_child_body(e: &mut Engine, root: u32, snow: u32, at: &dyn Fn(u32) -> u32) -> u32 {
    let birth_rate = at(0x10);
    let extent = at(0xe8);
    let transform = at(0xe4);
    let low = at(0x8c);
    let high = at(0x11c);
    e.mem.set_u32(birth_rate, 0.0f32.to_bits());
    let mut emitter = 0u32;
    let mut first_child = 0u32;
    let mut second_child = 0u32;
    let mut model = 0u32;
    let mut shape = 0u32;
    let mut controller = e.call(CHILD_FIRST_CONTROLLER, &args![root]).u32();
    while controller != 0 {
        if child_is_kind_of(e, CHILD_RTTI_EMITTER_CONTROLLER, controller) {
            let word = typed_call!(FAMILY, 0x0063_9b40, word_at_3c(e, Ptr::new(controller)));
            emitter = e.call(KIND_OF_CAST, &args![CHILD_RTTI_EMITTER, word]).u32();
            let interpolator = e
                .call(CHILD_BIRTH_RATE_INTERPOLATOR, &args![controller])
                .u32();
            e.vcall(
                interpolator,
                0x9c,
                &args![0.0f32.to_bits(), 0u32, birth_rate],
            );
            let rate = f64::from(typed_call!(
                FAMILY,
                0x0063_9aa0,
                float_at_48(e, Ptr::new(emitter))
            ));
            let value = x87_mul(rate, child_fmem(e, birth_rate));
            e.mem.set_u32(birth_rate, x87_store32(value));
            break;
        }
        controller = e.call(CHILD_NEXT_CONTROLLER, &args![controller]).u32();
    }
    if emitter == 0 {
        return 0;
    }
    let mut vertices = 0u16;
    let mut count = fistp_chop(child_fld(e, birth_rate)) as u16;
    e.mem.set_u32(extent, 0.0f32.to_bits());
    e.call(CHILD_TRANSFORM_CONSTRUCT, &args![transform]);
    e.call(CHILD_POINT_CONSTRUCTOR, &args![low]);
    e.call(CHILD_POINT_CONSTRUCTOR, &args![high]);
    if child_is_kind_of(e, CHILD_RTTI_MODEL_NODE, root) {
        let mut index = 0u32;
        loop {
            let child = e.call(CHILD_FIRST_CHILD, &args![root, index]).u32();
            index = index.wrapping_add(1);
            if child == 0 {
                break;
            }
            if first_child == 0 && child_is_kind_of(e, CHILD_RTTI_CHILD_WITH_MODEL, child) {
                first_child = child;
            }
            if second_child == 0 && child_is_kind_of(e, CHILD_RTTI_CHILD_WITH_EXTENT, child) {
                second_child = child;
            }
        }
        if first_child != 0 {
            let holder = typed_call!(
                FAMILY,
                0x0063_9a60,
                element_at_18(e, Ptr::new(first_child), 0)
            );
            let object = e.vcall(holder, 0xc, &[]).u32();
            if object != 0 {
                let child = e.call(CHILD_OBJECT_GET, &args![object, 0u32]).u32();
                model = e
                    .call(KIND_OF_CAST, &args![CHILD_RTTI_GEOMETRY, child])
                    .u32();
            }
        }
        if second_child != 0 {
            let value = e.call(CHILD_FLOAT_50, &args![second_child]).f64();
            e.mem.set_u32(extent, x87_store32(value));
        }
        if e.call(KIND_OF_CAST, &args![CHILD_RTTI_TRI_STRIPS, model])
            .u32()
            == 0
        {
            let geometry = e.call(CHILD_MODEL_GEOMETRY, &args![model]).u32();
            let data = e
                .call(KIND_OF_CAST, &args![CHILD_RTTI_TRI_SHAPE_DATA, geometry])
                .u32();
            vertices = e.call(CHILD_VERTEX_COUNT, &args![data]).u32() as u16;
            let triangles = e.call(CHILD_TRIANGLE_COUNT, &args![data]).u32() as u16;
            let source_positions = e.call(CHILD_VERTICES, &args![data]).u32();
            let source_coordinates = e.call(CHILD_TEXTURE_COORDINATES, &args![data]).u32();
            let source_indices = e.call(CHILD_TRIANGLES, &args![data]).u32();
            let most = 0xffff / u32::from(vertices);
            count = e.call(CHILD_MIN, &args![u32::from(count), most]).u32() as u16;
            let total = u32::from(vertices) * u32::from(count);
            let positions = child_new_elements(e, total, 0xc);
            let total = u32::from(vertices) * u32::from(count);
            let coordinates = child_new_elements(e, total, 8);
            let indices = e
                .call(
                    CHILD_INDEX_ALLOCATE,
                    &args![(u32::from(triangles) * u32::from(count)) << 1],
                )
                .u32();
            let mut next = 0u32;
            for copy in 0..u32::from(count) {
                let base = u32::from(vertices) * copy;
                for vertex in 0..u32::from(vertices) {
                    let to = base + vertex;
                    child_copy_words(
                        e,
                        source_positions.wrapping_add(vertex * 0xc),
                        positions.wrapping_add(to.wrapping_mul(0xc)),
                        3,
                    );
                    child_copy_words(
                        e,
                        source_coordinates.wrapping_add(vertex * 8),
                        coordinates.wrapping_add(to.wrapping_mul(8)),
                        2,
                    );
                }
                for triangle in 0..u32::from(triangles) {
                    let index = u32::from(e.mem.u16(source_indices.wrapping_add(triangle * 2)));
                    e.mem.set_u16(
                        indices.wrapping_add(next.wrapping_mul(2)),
                        index.wrapping_add(base) as u16,
                    );
                    next = next.wrapping_add(1);
                }
            }
            shape = child_new_tri_shape(
                e,
                u32::from(vertices) * u32::from(count),
                positions,
                coordinates,
                (u32::from(triangles) / 3).wrapping_mul(u32::from(count)),
                indices,
            );
        }
    } else {
        let mut index = 0u32;
        loop {
            let child = e.call(CHILD_FIRST_CHILD, &args![root, index]).u32();
            index = index.wrapping_add(1);
            if child == 0 {
                break;
            }
            if child_is_kind_of(e, CHILD_RTTI_CHILD_WITH_EXTENT, child) {
                second_child = child;
                break;
            }
        }
        if second_child != 0 {
            let value = e.call(CHILD_FLOAT_50, &args![second_child]).f64();
            e.mem.set_u32(extent, x87_store32(value));
        }
        model = root;
        vertices = 4;
        count = e
            .call(CHILD_MIN, &args![u32::from(count), 0xffff / 4u32])
            .u32() as u16;
        let triangles = u32::from(count) << 1;
        let total = u32::from(count) << 2;
        let positions = child_new_elements(e, total, 0xc);
        let coordinates = child_new_elements(e, total, 8);
        let indices = e
            .call(CHILD_INDEX_ALLOCATE, &args![(triangles * 3) << 1])
            .u32();
        let minus = child_float_arg(e, CHILD_CORNER);
        let (zero, one) = (0.0f32.to_bits(), 1.0f32.to_bits());
        for quad in 0..u32::from(count) {
            let size = x87_store32(e.call(CHILD_QUAD_SIZE, &args![emitter]).f64());
            let base = quad << 2;
            let corners = [
                (at(0x4b4), at(0x4c0), minus, zero, minus),
                (at(0x4cc), at(0x4d8), one, zero, minus),
                (at(0x4e4), at(0x4f0), one, zero, one),
                (at(0x4fc), at(0x508), minus, zero, one),
            ];
            for (k, (temporary, out, x, y, z)) in (0u32..).zip(corners) {
                let point = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, temporary, x, y, z)
                );
                let scaled = e
                    .call(CHILD_POINT_SCALED, &args![out, x87_quiet_bits(size), point])
                    .u32();
                child_copy_words(
                    e,
                    scaled,
                    positions.wrapping_add((base + k).wrapping_mul(0xc)),
                    3,
                );
            }
            let coordinate_values = [
                (at(0x510), zero, one),
                (at(0x518), one, one),
                (at(0x520), one, zero),
                (at(0x528), zero, zero),
            ];
            for (k, (temporary, u, v)) in (0u32..).zip(coordinate_values) {
                let point = e.call(CHILD_TEXTURE_POINT, &args![temporary, u, v]).u32();
                child_copy_words(
                    e,
                    point,
                    coordinates
                        .wrapping_add(base.wrapping_mul(8))
                        .wrapping_add(k * 8),
                    2,
                );
            }
            let first = indices.wrapping_add(quad.wrapping_mul(6).wrapping_mul(2));
            for (k, offset) in (0u32..).zip([0u32, 1, 2, 3, 0, 2]) {
                e.mem
                    .set_u16(first + k * 2, base.wrapping_add(offset) as u16);
            }
        }
        shape = child_new_tri_shape(
            e,
            total & 0xffff,
            positions,
            coordinates,
            triangles & 0xffff,
            indices,
        );
    }
    if shape == 0 {
        return 0;
    }
    build_child_particles(e, root, snow, emitter, model, shape, vertices, count, at)
}

/// The particles, their geometry data and properties of [`build_precipitation_child`] (from
/// `0063858c`).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::cast_possible_truncation)] // The exe keeps the low 16 bits of the counts.
fn build_child_particles(
    e: &mut Engine,
    root: u32,
    snow: u32,
    emitter: u32,
    model: u32,
    shape: u32,
    vertices: u16,
    count: u16,
    at: &dyn Fn(u32) -> u32,
) -> u32 {
    let extent = at(0xe8);
    let transform = at(0xe4);
    let translate_z = transform + 0x2c;
    let low = at(0x8c);
    let high = at(0x11c);
    let direction = at(0x110);
    let velocity = at(0x104);
    let rotated = at(0x60);
    let rotated_z = rotated + 8;
    let scale = at(0xec);
    let base_speed = e.call(CHILD_FLOAT_50, &args![emitter]).f64();
    let speed_range = e.call(CHILD_SPEED_RANGE, &args![emitter]).f64();
    let random = f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e)));
    let speed = x87_store32(x87_add(
        x87_mul(x87_sub(random, child_dmem(e, CHILD_HALF)), speed_range),
        base_speed,
    ));
    let base = e.call(CHILD_DECLINATION, &args![emitter]).f64();
    let range = e.call(CHILD_DECLINATION_RANGE, &args![emitter]).f64();
    let random = f64::from(typed_call!(FAMILY, 0x0063_97c0, random_scaled(e)));
    let declination = x87_store32(x87_add(x87_mul(random, range), base));
    let base = e.call(CHILD_PLANE, &args![emitter]).f64();
    let range = e.call(CHILD_PLANE_RANGE, &args![emitter]).f64();
    let random = f64::from(typed_call!(FAMILY, 0x0063_97c0, random_scaled(e)));
    let plane = x87_store32(x87_add(x87_mul(random, range), base));
    let (plane_sin, plane_cos) = (at(0x34), at(0x80));
    let (sin_declination, cos_declination) = (at(0xf8), at(0x38));
    typed_call!(
        FAMILY,
        0x0063_9730,
        angle_tables(
            e,
            f32::from_bits(x87_quiet_bits(plane)),
            Ptr::new(plane_sin),
            Ptr::new(plane_cos)
        )
    );
    typed_call!(
        FAMILY,
        0x0063_9730,
        angle_tables(
            e,
            f32::from_bits(x87_quiet_bits(declination)),
            Ptr::new(sin_declination),
            Ptr::new(cos_declination)
        )
    );
    let z = child_float_arg(e, cos_declination);
    let y = x87_store32(x87_mul(
        child_fld(e, sin_declination),
        child_fmem(e, plane_sin),
    ));
    let x = x87_store32(x87_mul(
        child_fld(e, sin_declination),
        child_fmem(e, plane_cos),
    ));
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, direction, x87_quiet_bits(x), x87_quiet_bits(y), z)
    );
    e.call(
        CHILD_POINT_SCALED,
        &args![velocity, x87_quiet_bits(speed), direction],
    );
    let emitter_scale = x87_store32(f64::from(typed_call!(
        FAMILY,
        0x0063_9aa0,
        float_at_48(e, Ptr::new(emitter))
    )));
    e.mem.set_u32(scale, emitter_scale);
    e.call(CHILD_POINT_CONSTRUCTOR, &args![rotated]);
    let mut box_emitter = 0u32;
    let mut cylinder = 0u32;
    let mut sphere = 0u32;
    let mut mesh = 0u32;
    let two = |e: &Engine| child_dmem(e, CHILD_TWO);
    if child_is_kind_of(e, CHILD_RTTI_BOX_EMITTER, emitter) {
        box_emitter = e
            .call(KIND_OF_CAST, &args![CHILD_RTTI_BOX_EMITTER, emitter])
            .u32();
        let first = e.call(CHILD_EMITTER_OBJECT, &args![box_emitter]).u32();
        child_emitter_transform_split(
            e,
            box_emitter,
            [at(0x230), at(0x1c8), at(0x1fc), at(0x56c), at(0x578)],
            first,
            transform,
            velocity,
            rotated,
        );
        let z = child_height_bound(e, CHILD_CLAMP_LOW, scale, rotated_z, translate_z);
        let y = -x87_div(
            f64::from(typed_call!(
                FAMILY,
                0x0063_9b20,
                float_at_5c(e, Ptr::new(box_emitter))
            )),
            two(e),
        );
        let y = x87_store32(y);
        let x = -x87_div(e.call(CHILD_RADIUS, &args![box_emitter]).f64(), two(e));
        let x = x87_store32(x);
        child_corner(e, at(0x584), low, x87_quiet_bits(x), x87_quiet_bits(y), z);
        let z = child_height_bound(e, CHILD_CLAMP_HIGH, scale, rotated_z, translate_z);
        let y = x87_store32(x87_div(
            f64::from(typed_call!(
                FAMILY,
                0x0063_9b20,
                float_at_5c(e, Ptr::new(box_emitter))
            )),
            two(e),
        ));
        let x = x87_store32(x87_div(
            e.call(CHILD_RADIUS, &args![box_emitter]).f64(),
            two(e),
        ));
        child_corner(e, at(0x590), high, x87_quiet_bits(x), x87_quiet_bits(y), z);
    } else if child_is_kind_of(e, CHILD_RTTI_SPHERE_EMITTER, emitter) {
        sphere = e
            .call(KIND_OF_CAST, &args![CHILD_RTTI_SPHERE_EMITTER, emitter])
            .u32();
        let first = e.call(CHILD_EMITTER_OBJECT, &args![sphere]).u32();
        child_emitter_transform_split(
            e,
            sphere,
            [at(0x2cc), at(0x264), at(0x298), at(0x5c4), at(0x5d0)],
            first,
            transform,
            velocity,
            rotated,
        );
        child_radius_corners(
            e,
            sphere,
            [at(0x5dc), at(0x5e8)],
            scale,
            rotated_z,
            translate_z,
            low,
            high,
        );
    } else if child_is_kind_of(e, CHILD_RTTI_CYLINDER_EMITTER, emitter) {
        cylinder = e
            .call(KIND_OF_CAST, &args![CHILD_RTTI_CYLINDER_EMITTER, emitter])
            .u32();
        let first = e.call(CHILD_EMITTER_OBJECT, &args![cylinder]).u32();
        child_emitter_transform_split(
            e,
            cylinder,
            [at(0x368), at(0x300), at(0x334), at(0x61c), at(0x628)],
            first,
            transform,
            velocity,
            rotated,
        );
        child_radius_corners(
            e,
            cylinder,
            [at(0x634), at(0x640)],
            scale,
            rotated_z,
            translate_z,
            low,
            high,
        );
    } else if child_is_kind_of(e, CHILD_RTTI_MESH_EMITTER, emitter) {
        mesh = e
            .call(KIND_OF_CAST, &args![CHILD_RTTI_MESH_EMITTER, emitter])
            .u32();
        let first = typed_call!(FAMILY, 0x0063_9ac0, element_at_54(e, Ptr::new(mesh), 0));
        child_emitter_transform(
            e,
            first,
            root,
            [at(0x424), at(0x3ac), at(0x3e0), at(0x674), at(0x680)],
            transform,
            velocity,
            rotated,
        );
        let bound = at(0x378);
        let center = at(0x3f0);
        let radius = at(0x3e4);
        let holder = typed_call!(FAMILY, 0x0063_9ac0, element_at_54(e, Ptr::new(mesh), 0));
        let source = e.call(CHILD_BOUND, &args![holder]).u32();
        child_copy_words(e, source, bound, 4);
        let source = e.call(CHILD_POINT_CONSTRUCTOR, &args![bound]).u32();
        child_copy_words(e, source, center, 3);
        let value = x87_store32(e.call(CHILD_BOUND_RADIUS, &args![bound]).f64());
        e.mem.set_u32(radius, value);
        let z = child_height_bound(e, CHILD_CLAMP_LOW, scale, rotated_z, translate_z);
        let y = x87_store32(x87_sub(child_fld(e, center + 4), child_fmem(e, radius)));
        let x = x87_store32(x87_sub(child_fld(e, center), child_fmem(e, radius)));
        child_corner(e, at(0x68c), low, x87_quiet_bits(x), x87_quiet_bits(y), z);
        let z = child_height_bound(e, CHILD_CLAMP_HIGH, scale, rotated_z, translate_z);
        let y = x87_store32(x87_add(child_fld(e, center + 4), child_fmem(e, radius)));
        let x = x87_store32(x87_add(child_fld(e, center), child_fmem(e, radius)));
        child_corner(e, at(0x698), high, x87_quiet_bits(x), x87_quiet_bits(y), z);
    } else {
        if shape != 0 {
            e.vcall(shape, 0, &args![1u32]);
        }
        return 0;
    }
    let total = u32::from(vertices) * u32::from(count);
    let positions = child_new_elements(e, total, 0xc);
    let mesh_point = at(0x44);
    let scaled = at(0xac);
    e.call(CHILD_POINT_CONSTRUCTOR, &args![mesh_point]);
    e.call(
        CHILD_POINT_SCALED,
        &args![scaled, child_float_arg(e, scale), rotated],
    );
    let point = at(0x434);
    for particle in 0..u32::from(count) {
        e.call(CHILD_POINT_CONSTRUCTOR, &args![point]);
        let temporaries = if box_emitter != 0 {
            let r = f64::from(typed_call!(
                FAMILY,
                0x0063_9b20,
                float_at_5c(e, Ptr::new(box_emitter))
            ));
            let y = x87_store32(x87_mul(
                x87_sub(
                    f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                    child_dmem(e, CHILD_HALF),
                ),
                r,
            ));
            let r = e.call(CHILD_RADIUS, &args![box_emitter]).f64();
            let x = x87_store32(x87_mul(
                x87_sub(
                    f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                    child_dmem(e, CHILD_HALF),
                ),
                r,
            ));
            child_corner(
                e,
                at(0x6b8),
                point,
                x87_quiet_bits(x),
                x87_quiet_bits(y),
                0.0f32.to_bits(),
            );
            let moved = e
                .call(CHILD_TRANSFORM_POINT, &args![transform, at(0x6c4), point])
                .u32();
            child_copy_words(e, moved, point, 3);
            (at(0x6d0), at(0x6dc))
        } else if cylinder != 0 {
            let radius = e.call(CHILD_RADIUS, &args![cylinder]).f64();
            let distance = x87_store32(x87_mul(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                radius,
            ));
            let angle = x87_store32(x87_mul(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                child_fmem(e, CHILD_TABLE_DIVISOR),
            ));
            let (sine, cosine) = (at(0x43c), at(0x444));
            e.call(
                CHILD_SINE_COSINE,
                &args![x87_quiet_bits(angle), sine, cosine],
            );
            let x = x87_store32(x87_mul(x87_load32(distance), child_fmem(e, cosine)));
            e.mem.set_u32(point, x);
            let y = x87_store32(x87_mul(x87_load32(distance), child_fmem(e, sine)));
            e.mem.set_u32(point + 4, y);
            let offset = x87_sub(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                child_dmem(e, CHILD_HALF),
            );
            let height = f64::from(typed_call!(
                FAMILY,
                0x0063_9b20,
                float_at_5c(e, Ptr::new(cylinder))
            ));
            e.mem
                .set_u32(point + 8, x87_store32(x87_mul(height, offset)));
            let moved = e
                .call(CHILD_TRANSFORM_POINT, &args![transform, at(0x6e8), point])
                .u32();
            child_copy_words(e, moved, point, 3);
            (at(0x6f4), at(0x700))
        } else if sphere != 0 {
            let radius = e.call(CHILD_RADIUS, &args![sphere]).f64();
            let distance = x87_store32(x87_mul(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                radius,
            ));
            let first_angle = x87_store32(x87_mul(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                child_fmem(e, CHILD_TABLE_DIVISOR),
            ));
            let second_angle = x87_store32(x87_mul(
                f64::from(typed_call!(FAMILY, 0x0063_9780, random_fraction(e))),
                child_fmem(e, CHILD_TABLE_DIVISOR),
            ));
            let (first_sine, first_cosine) = (at(0x44c), at(0x454));
            e.call(
                CHILD_SINE_COSINE,
                &args![x87_quiet_bits(first_angle), first_sine, first_cosine],
            );
            let (second_sine, second_cosine) = (at(0x458), at(0x45c));
            e.call(
                CHILD_SINE_COSINE,
                &args![x87_quiet_bits(second_angle), second_sine, second_cosine],
            );
            let x = x87_mul(
                x87_mul(x87_load32(distance), child_fmem(e, second_sine)),
                child_fmem(e, first_cosine),
            );
            e.mem.set_u32(point, x87_store32(x));
            let y = x87_mul(
                x87_mul(x87_load32(distance), child_fmem(e, second_sine)),
                child_fmem(e, first_sine),
            );
            e.mem.set_u32(point + 4, x87_store32(y));
            let z = x87_mul(x87_load32(distance), child_fmem(e, second_cosine));
            e.mem.set_u32(point + 8, x87_store32(z));
            let moved = e
                .call(CHILD_TRANSFORM_POINT, &args![transform, at(0x70c), point])
                .u32();
            child_copy_words(e, moved, point, 3);
            (at(0x718), at(0x724))
        } else {
            e.vcall(mesh, 0xa8, &args![point, mesh_point]);
            (at(0x730), at(0x73c))
        };
        let (times_out, plus_out) = temporaries;
        let random = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x0063_9780,
            random_fraction(e)
        )));
        let times = e
            .call(
                CHILD_POINT_TIMES,
                &args![scaled, times_out, x87_quiet_bits(random)],
            )
            .u32();
        let sum = e
            .call(CHILD_POINT_PLUS, &args![times, plus_out, point])
            .u32();
        child_copy_words(e, sum, point, 3);
        for vertex in 0..u32::from(vertices) {
            let to =
                positions.wrapping_add((u32::from(vertices) * particle + vertex).wrapping_mul(0xc));
            child_copy_words(e, point, to, 3);
        }
    }
    let block = e.call(CHILD_OBJECT_NEW, &args![0x2cu32]).u32();
    let additional = if block != 0 {
        typed_call!(
            FAMILY,
            0x0063_9830,
            additional_geometry_data_construct(e, Ptr::new(block), total & 0xffff, 1, 1)
        )
        .addr()
    } else {
        0
    };
    e.call(CHILD_SET_DATA_BLOCK_COUNT, &args![additional, 1u32]);
    e.call(
        CHILD_SET_DATA_BLOCK,
        &args![additional, 0u32, positions, total.wrapping_mul(0xc), 1u32],
    );
    e.call(CHILD_FREE, &args![positions]);
    e.call(
        CHILD_SET_DATA_STREAM,
        &args![
            additional,
            0u32,
            0u32,
            0u32,
            3u32,
            total & 0xffff,
            0xcu32,
            0xcu32
        ],
    );
    e.call(CHILD_SHAPE_SET_DATA, &args![shape, additional]);
    let bound = at(0x9c);
    let source = e.call(CHILD_BOUND, &args![shape]).u32();
    child_copy_words(e, source, bound, 4);
    let width = x87_store32(x87_div(
        x87_sub(child_fld(e, high), child_fmem(e, low)),
        child_dmem(e, CHILD_TWO),
    ));
    e.call(CHILD_BOUND_SET_RADIUS, &args![bound, x87_quiet_bits(width)]);
    typed_call!(
        FAMILY,
        0x0063_97f0,
        store_point(e, Ptr::new(bound), 0.0, 0.0, 0.0)
    );
    e.call(CHILD_SHAPE_SET_BOUND, &args![shape, bound]);
    let mut kind = 1u32;
    let object = e.call(CHILD_ROOT_OBJECT, &args![root]).u32();
    if e.call(
        CHILD_IS_KIND_OF_ROOT,
        &args![CHILD_RTTI_BILLBOARD_NODE, object],
    )
    .u32()
        & 0xff
        != 0
    {
        let object = e.call(CHILD_ROOT_OBJECT, &args![root]).u32();
        kind = typed_call!(FAMILY, 0x0063_9a10, low_three_bits(e, Ptr::new(object)));
    }
    for property in [5u32, 0] {
        if e.call(CHILD_GET_PROPERTY, &args![model, property]).u32() != 0 {
            let found = e.call(CHILD_GET_PROPERTY, &args![model, property]).u32();
            e.call(CHILD_ATTACH_PROPERTY, &args![shape, found]);
        }
    }
    e.call(CHILD_REMOVE_PROPERTY, &args![shape, 3u32]);
    let snow = u32::from(snow & 0xff != 0);
    let block = e.call(CHILD_OBJECT_NEW, &args![0xa0u32]).u32();
    let property = if block != 0 {
        e.call(
            CHILD_PRECIPITATION_PROPERTY,
            &args![
                block,
                u32::from(count),
                child_float_arg(e, extent),
                rotated,
                low,
                high,
                snow,
                kind
            ],
        )
        .u32()
    } else {
        0
    };
    e.call(CHILD_ATTACH_PROPERTY, &args![shape, property]);
    e.call(CHILD_PROPERTY_SET, &args![property, 0x1eu32]);
    e.call(CHILD_PREPARE_OBJECT, &args![shape, 0u32, 0u32]);
    shape
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_6af0, precipitation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0063_6b20, precipitation_destructor(Ptr)),
        entry!(0x0063_6bb0, set_parent_from_global(Ptr)),
        entry!(0x0063_6bd0, precipitation_load(Ptr<Precipitation>, Ptr)),
        entry!(0x0063_6c40, precipitation_load_ov2(Ptr<Precipitation>, Ptr)),
        entry!(0x0063_6ed0, precipitation_update(Ptr<Precipitation>, f32)),
        entry!(0x0063_77c0, add_to_accumulator(f32)),
        entry!(0x0063_77e0, member_at_c8(Ptr) -> Ptr),
        entry!(0x0063_7800, precipitation_flush_all(Ptr<Precipitation>)),
        entry!(
            0x0063_7890,
            build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
        ),
        entry!(0x0063_9730, angle_tables(f32, Ptr, Ptr)),
        entry!(0x0063_9780, random_fraction() -> f32),
        entry!(0x0063_97b0, random() -> u32),
        entry!(0x0063_97c0, random_scaled() -> f32),
        entry!(0x0063_97f0, store_point(Ptr, f32, f32, f32)),
        entry!(0x0063_9830, additional_geometry_data_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0063_9940, clear_and_set_mode(Ptr) -> Ptr),
        entry!(0x0063_99a0, set_mode_bits(Ptr, u32)),
        entry!(0x0063_99e0, mode_bits(Ptr, u32) -> u8),
        entry!(0x0063_9a10, low_three_bits(Ptr) -> u32),
        entry!(0x0063_9a30, masked_bits(Ptr, u32, u32) -> i32),
        entry!(0x0063_9a60, element_at_18(Ptr, u32) -> u32),
        entry!(0x0063_9aa0, float_at_48(Ptr) -> f32),
        entry!(0x0063_9ac0, element_at_54(Ptr, u32) -> u32),
        entry!(0x0063_9b00, count_at_54(Ptr) -> u16),
        entry!(0x0063_9b20, float_at_5c(Ptr) -> f32),
        entry!(0x0063_9b40, word_at_3c(Ptr) -> u32),
    ]
}
