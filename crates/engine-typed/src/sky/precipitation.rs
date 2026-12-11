//! `Precipitation` and the small functions of its unit: the roots' rotation and flushing, the
//! table and random helpers, the geometry-data constructor and the array accessors.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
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
/// find and after-load calls (`004470d0`, `0045a5e0`), and the `NiPointer` assignment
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
