//! The HDR image-space effect's parameter update and three of `SkyShaderProperty`'s vtable slots
//! (`PostLinkObject`, `SetupGeometry`, `GetRenderPasses`), with the property's `IsEqual` jump and
//! its clamp-mode setter.
//!
//! `SkyShaderProperty` is 0x90 bytes on PC; this module reads `spBaseMap` +0x70, the texture
//! file name +0x74, `TextureClampMode` +0x7c and `soType` +0x8c, and the base
//! `BSShaderProperty`'s render pass array +0x3c.
//!
//! Floats: the HDR update's product and clamp do the exe's x87 steps in its order (the product
//! rounds to 24 bits on the main thread, to 53 on the others), and the copies through the x87
//! stack are `x87_quiet_bits`, which quiets a signalling NaN as `FLD`/`FSTP` does.

use crate::image;
use crate::native::{float_precision, round_to_24_bits, to_float};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The byte `012005a1`: when set, the HDR effect hands back the texture at `012005a4`.
const RETURN_TEXTURE_FLAG: u32 = 0x0120_05a1;
/// The byte `012005a2`: chooses 1.0 over 0.0 for pixel constant 0x17 of two parameters.
const CONSTANT_FLAG: u32 = 0x0120_05a2;
/// The HDR `ImageSpaceTexture` at `012005a4`, and its `GetTexture` (`00ba3780`),
/// `ReturnRenderedTexture` (`00ba39a0`) and `ClearTexture` (`00ba38b0`).
const HDR_TEXTURE: u32 = 0x0120_05a4;
const TEXTURE_GET: u32 = 0x00ba_3780;
const TEXTURE_RETURN_RENDERED: u32 = 0x00ba_39a0;
const TEXTURE_CLEAR: u32 = 0x00ba_38b0;
/// The object at `011f91ac`: its word at +8 is an object whose word at +0xc gives the constants
/// block (its vtable slot +0x20).
const OBJECT: u32 = 0x011f_91ac;
/// `ImageSpaceShaderParam::SetPixelConstant` (`00b8a790`) and the pixel-constant copy `00b8a8b0`.
const SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;
const COPY_PIXEL_CONSTANTS: u32 = 0x00b8_a8b0;
/// The `float` the clamped constant is computed from (`011f9410`), the `double` factor
/// (`01015a38`), the bounds it is clamped to (`01012060`, `01012070`) and the `float`
/// `011add08`.
const SCALE: u32 = 0x011f_9410;
const FACTOR: u32 = 0x0101_5a38;
const LOWER: u32 = 0x0101_2060;
const UPPER: u32 = 0x0101_2070;
const LAST_CONSTANT: u32 = 0x011a_dd08;
/// The bits of `1.0f` (`FLD1`).
const ONE_BITS: u32 = 0x3f80_0000;
/// `NiObjectNET::PostLinkObject` (`00a5c6a0`) and `BSShaderManager::GetTexture`
/// (`00b55840`).
const POST_LINK_OBJECT: u32 = 0x00a5_c6a0;
const GET_TEXTURE: u32 = 0x00b5_5840;
/// The byte `011f941e`: when set, sky geometry skips the property update and the extra pass.
const SETTING: u32 = 0x011f_941e;
/// `NiAVObject::UpdateProperties` (`00a5a040`).
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `CheckCreateRenderPassArray` (`00ba95e0`) and `RenderPassArray::Add` (`00ba9ee0`).
const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// The byte `011ff8c4`: chooses pass 0x23e over 0x23d for sky object type 3.
const PASS_FLAG: u32 = 0x011f_f8c4;
/// `00c9a420`, where `IsEqual` jumps (`thiscall`, one word: the other object).
const IS_EQUAL: u32 = 0x00c9_a420;

image! {
    /// `SkyShaderProperty` on PC, 0x90 bytes: the fields this module reads, the rest unnamed.
    pub struct SkyShaderProperty / SkyShaderPropertyImage: 0x90 {
        0x00 vtable: u32,
        0x04 base: [u8; 0x6c],
        /// `spBaseMap` (`NiPointer<NiTexture>`).
        0x70 spBaseMap: u32,
        /// `TextureFilename`'s first word, the text pointer (a `BSStringT<char>`).
        0x74 texture_name: u32,
        0x78 filename_rest: u32,
        /// `TextureClampMode`.
        0x7c clamp_mode: u32,
        0x80 blend_texture: u32,
        0x84 blend_value: u32,
        /// `usCloudLayer` and its padding.
        0x88 cloud_layer: u16,
        0x8a padding_8a: u16,
        /// `soType`: the sky object type.
        0x8c so_type: u32,
    }
}

/// The base `BSShaderProperty`'s render pass array (+0x3c on PC).
const RENDER_PASS_LIST: u32 = 0x3c;

fn so_type(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(SkyShaderProperty::so_type.off))
}

/// `RenderPassArray::Add(geometry, pass, 1, 0, 0, 0, 0, 0)` on `passes`.
fn add_pass(e: &mut Engine, passes: u32, geometry: u32, pass: u32) {
    e.call(
        RENDER_PASS_ARRAY_ADD,
        &args![passes, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
}

// Typed from 00bae710
/// `IsEqual` (`00ba_e710`, slot +0x5c of the property's vtable): a jump to `00c9a420` with
/// `this` and its one word; answers the target's `EAX`.
pub fn is_equal(e: &mut Engine, this: Ptr, other: u32) -> u32 {
    e.call(IS_EQUAL, &args![this, other]).u32()
}

// Typed from 00bae720
/// `SetClampD3D` (slot +0xc8), one word: stores 0 in `TextureClampMode` when the word is 3,
/// otherwise 3.
pub fn set_clamp_mode(e: &mut Engine, this: Ptr, mode: u32) {
    let value = if mode != 3 { 3 } else { 0 };
    e.mem
        .set_u32(this.addr() + SkyShaderProperty::clamp_mode.off, value);
}

/// The product of a float and a double, rounded as the exe's x87 rounds it on the running
/// thread, as the float's bits.
fn scaled(scale: u32, factor: f64) -> u32 {
    let product = f64::from(f32::from_bits(scale)) * factor;
    let product = if float_precision() {
        round_to_24_bits(product)
    } else {
        product
    };
    to_float(product).to_bits()
}

// Typed from 00bae560
/// The HDR effect's `UpdateParams` (slot 7), one unread word. Answers false when the effect has
/// no data at +0x6c. Otherwise, when the byte at `012005a1` is set and the texture at `012005a4`
/// has a texture, returns and clears it. Then sets the effect parameters' constants from the
/// data (+0x6c), the object at `011f91ac` and the floats `011f9410`, `011add08`, and answers
/// true.
pub fn hdr_update_params(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base + 0x6c) == 0 {
        return false;
    }
    if e.mem.u8(RETURN_TEXTURE_FLAG) != 0 && e.call(TEXTURE_GET, &args![HDR_TEXTURE]).u32() != 0 {
        e.call(TEXTURE_RETURN_RENDERED, &args![HDR_TEXTURE]);
        e.call(TEXTURE_CLEAR, &args![HDR_TEXTURE]);
    }
    let object = e.mem.u32(OBJECT);
    let holder = e.mem.u32(object.wrapping_add(8));
    let data = e.mem.u32(base + 0x6c);
    let params = e.mem.u32(base + 0x1c);
    let params_2 = e.mem.u32(params.wrapping_add(8));
    let constants = e.mem.u32(holder.wrapping_add(0xc));
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(data.wrapping_add(0x10)));
    e.call(
        SET_PIXEL_CONSTANT,
        &args![params_2, 1u32, value, 0u32, 0u32, 0u32],
    );
    let block = e.vcall(constants, 0x20, &args![]).u32();
    e.call(
        COPY_PIXEL_CONSTANTS,
        &args![params_2, 0x13u32, block, 0x40u32],
    );

    let scaled = scaled(e.mem.u32(SCALE), e.mem.f64(FACTOR));
    let params = e.mem.u32(base + 0x1c);
    let params_11 = e.mem.u32(params.wrapping_add(0x2c));
    let lower = e.mem.f64(LOWER);
    let low = if f64::from(f32::from_bits(scaled)) < lower {
        0
    } else {
        engine_core::x87::x87_quiet_bits(scaled)
    };
    let upper = e.mem.f64(UPPER);
    let loaded = f32::from_bits(low);
    let clamped = if f64::from(loaded) > upper {
        ONE_BITS
    } else {
        engine_core::x87::x87_quiet_bits(low)
    };
    e.call(
        SET_PIXEL_CONSTANT,
        &args![
            params_11,
            0u32,
            0u32,
            0u32,
            engine_core::x87::x87_quiet_bits(clamped),
            0u32
        ],
    );
    let data = e.mem.u32(base + 0x6c);
    let last = engine_core::x87::x87_quiet_bits(e.mem.u32(data.wrapping_add(0x14)));
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(data));
    e.call(
        SET_PIXEL_CONSTANT,
        &args![params_11, 1u32, 0u32, 0u32, first, last],
    );

    let data = e.mem.u32(base + 0x6c);
    let params = e.mem.u32(base + 0x1c);
    let params_12 = e.mem.u32(params.wrapping_add(0x30));
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(data.wrapping_add(0x14)));
    e.call(
        SET_PIXEL_CONSTANT,
        &args![params_12, 1u32, value, 0u32, 0u32, 0u32],
    );

    let choice = if e.mem.u8(CONSTANT_FLAG) != 0 {
        ONE_BITS
    } else {
        0
    };
    let params = e.mem.u32(base + 0x1c);
    let params_3 = e.mem.u32(params.wrapping_add(0xc));
    e.call(
        SET_PIXEL_CONSTANT,
        &args![params_3, 0x17u32, choice, 0u32, 0u32, 0u32],
    );
    let last = engine_core::x87::x87_quiet_bits(e.mem.u32(LAST_CONSTANT));
    let params = e.mem.u32(base + 0x1c);
    let params_2 = e.mem.u32(params.wrapping_add(8));
    e.call(
        SET_PIXEL_CONSTANT,
        &args![params_2, 0x17u32, choice, 0u32, 0u32, last],
    );
    true
}

// Typed from 00bae740
/// `SkyShaderProperty`'s slot 27 (`PostLinkObject` in the Xbox PDB's order), one stack word:
/// runs `NiObjectNET::PostLinkObject` with the stream; then, when the texture file name (+0x74)
/// is not null and the sky object type is not 3, loads the texture into `spBaseMap` (+0x70)
/// through `GetTexture(name, 1, &spBaseMap, 1, 0)`.
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(POST_LINK_OBJECT, &args![this, stream]);
    let name = e.mem.u32(this.addr() + SkyShaderProperty::texture_name.off);
    if name != 0 && so_type(e, this.addr()) != 3 {
        e.call(
            GET_TEXTURE,
            &args![
                name,
                1u32,
                this.addr() + SkyShaderProperty::spBaseMap.off,
                1u32,
                0u32
            ],
        );
    }
}

// Typed from 00bae780
/// `SkyShaderProperty`'s slot 39 (`SetupGeometry`), one stack word (`this` not read): when the
/// byte at `011f941e` is set and `geometry + 0x9c` is the null address (only for
/// `geometry` = `0xffffff64`), runs `NiAVObject::UpdateProperties` on it. Answers true.
pub fn setup_geometry(e: &mut Engine, _unused_this: Ptr, geometry: u32) -> bool {
    if e.mem.u8(SETTING) != 0 && geometry.wrapping_add(0x9c) == 0 {
        e.call(UPDATE_PROPERTIES, &args![geometry]);
    }
    true
}

// Typed from 00bae7b0
/// `SkyShaderProperty`'s slot 40 (`GetRenderPasses`), six stack words of which only the first,
/// `geometry`, is read: runs `CheckCreateRenderPassArray(2)`; when the array already holds
/// passes, answers it. Otherwise adds one pass for `geometry` chosen by the sky object type
/// (1 gives 0x2d2, 3 gives 0x23e or 0x23d by the byte at `011ff8c4`, 5 gives 0x23b, 7 gives
/// 0x23a, 2 and 4 give 0x239, every other value 0x23c). Then, unless the byte at `011f941e` is
/// set, types 0, 3 and 4 add a second pass: 0x2d3, 0x2d4 and 0x2d5. Answers the array (+0x3c,
/// read again).
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    e.call(CHECK_CREATE_RENDER_PASS_ARRAY, &args![this, 2u32]);
    let passes = e.mem.u32(this.addr() + RENDER_PASS_LIST);
    if e.mem.u32(passes.wrapping_add(0x10)) != 0 {
        return passes;
    }
    let sky_type = so_type(e, this.addr());
    let pass = match sky_type.wrapping_sub(1) {
        0 => 0x2d2,
        2 => {
            if e.mem.u8(PASS_FLAG) != 0 {
                0x23e
            } else {
                0x23d
            }
        }
        4 => 0x23b,
        6 => 0x23a,
        _ => {
            if sky_type == 2 || sky_type == 4 {
                0x239
            } else {
                0x23c
            }
        }
    };
    add_pass(e, passes, geometry, pass);
    if e.mem.u8(SETTING) == 0 {
        let sky_type = so_type(e, this.addr());
        let second = match sky_type {
            0 => Some(0x2d3),
            3 => Some(0x2d4),
            4 => Some(0x2d5),
            _ => None,
        };
        if let Some(second) = second {
            let passes = e.mem.u32(this.addr() + RENDER_PASS_LIST);
            add_pass(e, passes, geometry, second);
        }
    }
    e.mem.u32(this.addr() + RENDER_PASS_LIST)
}
