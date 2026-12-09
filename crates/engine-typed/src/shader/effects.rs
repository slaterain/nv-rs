//! Image-space effects: the constructors and destructors of an effect and of a shader property, the
//! effect's `Setup` and `UpdateParams`, its pass selection and fog constants, and the passes' walk.
//!
//! Floats: the fog constants and the reciprocal sizes do the exe's operations in its order over
//! [`Real`], so each rounds as the running thread's x87 does; the copies through the x87 stack are
//! `x87_quiet_bits`, which quiets a signalling NaN as `FLD`/`FSTP` does.

use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The image-space effect base constructor (`00ba4080`) and the effect's vtable (`010b895c`).
const EFFECT_CONSTRUCT: u32 = 0x00ba_4080;
const EFFECT_VTABLE: u32 = 0x010b_895c;
/// The shader property's vtable (`010b8488`), `FreeRenderPasses` (`00baa000`) and the base
/// destructor (`00a5c240`).
const PROPERTY_VTABLE: u32 = 0x010b_8488;
const FREE_RENDER_PASSES: u32 = 0x00ba_a000;
const BASE_DESTRUCT: u32 = 0x00a5_c240;
/// The array setter `00ba3aa0`, the effect's destructor (`00ba3d30`) and the memory manager's
/// deallocate (`00aa4060`, the manager at `011f6238`).
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const EFFECT_DESTRUCT: u32 = 0x00ba_3d30;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The memory manager's allocate (`00aa3e40`, `thiscall` on the manager, one word).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// The sized free (`00aa1460`).
const FREE_SIZED: u32 = 0x00aa_1460;
/// `Setup`'s callees: the array sizer (`00ba3f90`), the `NiTArray` set-size (`00a90180`), the
/// parameter's constructor and constant map set-up, and its pixel constant and render state.
const SIZE_ARRAYS: u32 = 0x00ba_3f90;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;
const PARAM_INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;
const PARAM_SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;
const PARAM_SET_RENDER_STATE: u32 = 0x00b8_a8d0;
/// The input and effect setters (`00ba3b10`, `00ba3c70`).
const SET_INPUT: u32 = 0x00ba_3b10;
const SET_EFFECT: u32 = 0x00ba_3c70;
/// The current pass (`0126f74c`).
const CURRENT_PASS: u32 = 0x0126_f74c;
/// The fog byte (`011f91c4`), `GetFogProperty` (`00b55520`), the default float (`0108cb00`), the
/// default colour (`011a9bd0`) and the eight floats set (`011fa280`).
const FOG_KIND: u32 = 0x011f_91c4;
const GET_FOG_PROPERTY: u32 = 0x00b5_5520;
const DEFAULT_FLOAT: u32 = 0x0108_cb00;
const DEFAULT_COLOR: u32 = 0x011a_9bd0;
const FOG_CONSTANTS: u32 = 0x011f_a280;
/// `ImageSpaceTexture::GetTexture` (`00ba3780`) and 2^32 as a `float` (`01099378`).
const GET_TEXTURE: u32 = 0x00ba_3780;
const TWO_TO_32: u32 = 0x0109_9378;

/// Element `index` of the `NiTPrimitiveArray` at `array` set to `value` through `00ba3aa0`
/// (the word in a local).
fn set_at(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        e.call(ARRAY_SET_AT, &args![array, index, local.addr()]);
    });
}

// Typed from 00baa160
/// An image-space effect's constructor: the base constructor, then the vtable. Answers `this`.
pub fn effect_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(EFFECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), EFFECT_VTABLE);
    this
}

// Typed from 00baa0e0
/// A shader property's destructor: stores the vtable, clears +0x20 and +0x24, frees the render
/// passes and runs the base destructor.
pub fn property_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PROPERTY_VTABLE);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.call(FREE_RENDER_PASSES, &args![base]);
    e.call(BASE_DESTRUCT, &args![base]);
}

// Typed from 00baa180
/// The destructor of the effect [`effect_new`] builds: stores the vtable; the first effect
/// parameter (+0x1c) is deleted through its slot +0 with 1 (tested twice) and its element set to
/// null; then the effect's own destructor.
pub fn effect_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, EFFECT_VTABLE);
    let element = e.mem.u32(base + 0x1c);
    if e.mem.u32(element) != 0 {
        let param = e.mem.u32(element);
        if param != 0 {
            e.vcall(param, 0, &args![1u32]);
        }
        set_at(e, base + 0x18, 0, 0);
    }
    e.call(EFFECT_DESTRUCT, &args![base]);
}

// Typed from 00baa220
/// The effect's scalar deleting destructor: [`effect_destroy`], then the memory freed when bit 0
/// of `flags` is set. Answers `this`.
pub fn effect_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ba_a180, effect_destroy(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00baa140
/// The shader property's scalar deleting destructor: [`property_destroy`], then the 0x60-byte
/// free when bit 0 of `flags` is set. Answers `this`.
pub fn property_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ba_a0e0, property_destroy(e, this));
    if flags as u8 & 1 != 0 {
        e.call(FREE_SIZED, &args![this, 0x60u32]);
    }
    this
}

// Typed from 00baa240
/// The effect's `Setup` slot: sizes the arrays to 1 and `pTextures` to 2; one 0x88-byte parameter
/// (constructed on a block) with `InitConstantMap(0, 1)`, pixel constant 0 = (1, 1, 1, 1) and
/// render state 0xa8 = 0x0f, stored as parameter 0; input 0 is texture 1 (filter 0) and effect 0
/// the manager's +0xc0.
pub fn effect_setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    e.call(SIZE_ARRAYS, &args![base, 1u32]);
    e.call(ARRAY_SET_SIZE, &args![base + 0x28, 2u32]);
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    let param = if block != 0 {
        e.call(PARAM_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(PARAM_INIT_CONSTANT_MAP, &args![param, 0u32, 1u32]);
    let one = 0x3f80_0000u32;
    e.call(
        PARAM_SET_PIXEL_CONSTANT,
        &args![param, 0u32, one, one, one, one],
    );
    e.call(PARAM_SET_RENDER_STATE, &args![param, 0xa8u32, 0xfu32]);
    set_at(e, base + 0x18, 0, param);
    e.call(SET_INPUT, &args![base, 0u32, 1u32, 0u32]);
    let effect = e.mem.u32(e.mem.u32(manager + 8) + 0xc0);
    e.call(SET_EFFECT, &args![base, 0u32, effect, param, 0u32]);
}

// Typed from 00baa3f0
/// `thiscall(property, pass)`: for passes 0x16 to 0x3d the word at +4 * pass + 0x14, for passes
/// 0x25c to 0x287 the word at +4 * pass - 0x904 (both a table from +0x6c) becomes the current pass
/// (`0126f74c`); other passes change nothing.
pub fn select_pass(e: &mut Engine, this: Ptr, pass: u32) {
    let slot = this.addr().wrapping_add(pass.wrapping_mul(4));
    if pass.wrapping_sub(0x16) <= 0x27 {
        let value = e.mem.u32(slot.wrapping_add(0x14));
        e.mem.set_u32(CURRENT_PASS, value);
    } else if pass.wrapping_sub(0x25c) <= 0x2b {
        let value = e.mem.u32(slot.wrapping_sub(0x904));
        e.mem.set_u32(CURRENT_PASS, value);
    }
}

fn fog_body<R: Real>(e: &mut Engine) {
    let kind = u32::from(e.mem.u8(FOG_KIND));
    let fog = e.call(GET_FOG_PROPERTY, &args![kind]).u32();
    let words: [u32; 8] = if fog != 0 {
        let start = e.mem.u32(fog + 0x30);
        let range = (R::load(start) - R::load(e.mem.u32(fog + 0x2c))).store();
        let quiet =
            |e: &Engine, offset: u32| engine_core::x87::x87_quiet_bits(e.mem.u32(fog + offset));
        [
            engine_core::x87::x87_quiet_bits(start),
            range,
            quiet(e, 0x60),
            0,
            quiet(e, 0x20),
            quiet(e, 0x24),
            quiet(e, 0x28),
            0,
        ]
    } else {
        let default = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_FLOAT));
        let color = |e: &Engine, index: u32| e.mem.u32(DEFAULT_COLOR + 4 * index);
        [
            default,
            0,
            0,
            0,
            color(e, 0),
            color(e, 1),
            color(e, 2),
            color(e, 3),
        ]
    };
    for (index, word) in words.iter().enumerate() {
        e.mem.set_u32(FOG_CONSTANTS + 4 * index as u32, *word);
    }
}

// Typed from 00baa430
/// `thiscall(property, unread)`: the fog constants at `011fa280`. With a fog property: its +0x30,
/// +0x30 - +0x2c, +0x60, 0, then its colour +0x20, +0x24, +0x28 and 0 (each copied through the
/// x87 stack). Without one: the float at `0108cb00`, three 0 and the default colour's words.
pub fn fog_constants(e: &mut Engine, _this: Ptr, _unused_0: u32) {
    if crate::native::float_precision() {
        fog_body::<f32>(e);
    } else {
        fog_body::<f64>(e);
    }
}

// Typed from 00baa210
/// Slot 6 of the effect's vtable: a tail jump to slot 6 (+0x18) of effect 0 of the array at +0xc;
/// its registers are this function's result.
pub fn forward_to_effect_0(e: &mut Engine, this: Ptr) -> engine_core::abi::Ret {
    let effect = e.mem.u32(e.mem.u32(this.addr() + 0xc));
    e.vcall(effect, 0x18, &args![])
}

/// The uniform-form entry of [`forward_to_effect_0`]: `this`; the tail call's registers pass
/// through.
pub fn forward_to_effect_0_entry(e: &mut Engine, a: &[u32]) -> engine_core::abi::Ret {
    forward_to_effect_0(e, Ptr::new(a[0]))
}

/// `1 / size`, the size read unsigned (`FILD`, plus 2^32 when negative), stored as a `float`:
/// the exe's arithmetic in its order, each step rounded as the running thread's x87 does.
fn reciprocal_size(e: &Engine, size: u32) -> u32 {
    let main = crate::native::float_precision();
    let mut value = f64::from(size as i32);
    if (size as i32) < 0 {
        let two_to_32 = f64::from(f32::from_bits(e.mem.u32(TWO_TO_32)));
        value = if main {
            crate::native::round_to_24_bits(value + two_to_32)
        } else {
            value + two_to_32
        };
    }
    let quotient = 1.0 / value;
    let quotient = if main {
        crate::native::round_to_24_bits(quotient)
    } else {
        quotient
    };
    engine_core::x87::x87_quiet_bits(crate::native::to_float(quotient).to_bits())
}

// Typed from 00baa330
/// Slot 7 of the effect's vtable (`UpdateParams`), one unread word: with T the texture of
/// `pTextures[1]`, parameter 0 takes pixel constant 0 = (1 / T's slot +0x94, 1 / T's slot +0x98,
/// 0, 0), the slots asked +0x98 first and their answers read unsigned. Answers true.
pub fn update_params(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let param = e.mem.u32(e.mem.u32(base + 0x1c));
    let holder = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
    let texture = e.call(GET_TEXTURE, &args![holder]).u32();
    let second = e.vcall(texture, 0x98, &args![]).u32();
    let second = reciprocal_size(e, second);
    let first = e.vcall(texture, 0x94, &args![]).u32();
    let first = reciprocal_size(e, first);
    e.call(
        PARAM_SET_PIXEL_CONSTANT,
        &args![param, 0u32, first, second, 0u32, 0u32],
    );
    true
}

// Typed from 00baa3c0
/// Gives each of the 0x2c passes at +0x6c to +0x118 to the object's vtable slot +0x128.
pub fn pass_each(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..0x2cu32 {
        let pass = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![pass]);
    }
}
