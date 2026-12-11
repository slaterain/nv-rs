//! `Precipitation` and the small functions of its unit: the roots' rotation and flushing, the
//! table and random helpers, the geometry-data constructor and the array accessors.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Precipitation;
use super::FAMILY;
use crate::{cell_refs, crt, dispatch, draw_f, scene};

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
    let size = count.checked_mul(0x1c).unwrap_or(u32::MAX);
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
pub fn low_three_bits(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(FAMILY, 0x0063_9a30, masked_bits(e, this, 7, 0)) as u16)
}

// Typed from 00639a30
/// The 16-bit word at `+0xac` masked with the low 16 bits of `mask`, shifted right
/// (arithmetic) by the low 16 bits of `shift` (the CPU uses its low 5).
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

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_6af0, precipitation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0063_6b20, precipitation_destructor(Ptr)),
        entry!(0x0063_6bb0, set_parent_from_global(Ptr)),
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
