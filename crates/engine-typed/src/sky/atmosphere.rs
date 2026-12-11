//! `Atmosphere`: the atmosphere mesh, the sky's fog property and the sky quad, and the
//! `BSFogProperty` setters the compiler placed in the same unit.

use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_m32, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Atmosphere;
use super::{pointer_assign, pointer_get, FAMILY};
use crate::{
    ai, ai_queries, animation, culling, dispatch, draw, draw_f, extra_data, game_update,
    multibound, pathing, scene,
};

/// `Atmosphere`'s vtable (`0104eb68`).
const ATMOSPHERE_VTABLE: u32 = 0x0104_eb68;
/// `operator delete` (`00401030`, `cdecl`, the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// A global byte (`011f941e`): while it is clear the atmosphere makes the sky quad and the
/// fog colour is scaled.
const FLAG_011F941E: u32 = 0x011f_941e;
/// `00b899a0` (`cdecl`: the address of the `NiPointer` that receives the sky quad).
const MAKE_SKY_QUAD: u32 = 0x00b8_99a0;
/// The camera holder (`0045c670`, no words), the camera's node (`00558310`) and
/// `0043c490` (`thiscall` on that node: the word the quad's `00440460` takes).
const CAMERA_HOLDER_GET: u32 = 0x0045_c670;
const CAMERA_NODE: u32 = 0x0055_8310;
const NODE_VALUE_0043C490: u32 = 0x0043_c490;
const NODE_SET_00440460: u32 = 0x0044_0460;
/// `BSStream` (constructor `0043cfd0`, destructor `0043d090`, `Load` `00c3a8a0`; 0x5d4 bytes)
/// and `Model` (`0043aaf0`, `::~Model` `0043ab70`, the root object `0043b230`; 0x1c bytes).
const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;
const STREAM_DESTRUCT: u32 = 0x0043_d090;
const STREAM_LOAD: u32 = 0x00c3_a8a0;
const STREAM_SIZE: u32 = 0x5d4;
const MODEL_CONSTRUCT: u32 = 0x0043_aaf0;
const MODEL_DESTRUCT: u32 = 0x0043_ab70;
const MODEL_ROOT: u32 = 0x0043_b230;
const MODEL_SIZE: u32 = 0x1c;
/// `0045bc00` (`thiscall`, one word: 0) and the kind test `0043b300` (`cdecl`: the RTTI
/// `011f4a40`, the object).
const NODE_CHILD_0045BC00: u32 = 0x0045_bc00;
const IS_KIND_OF: u32 = 0x0043_b300;
const RTTI_011F4A40: u32 = 0x011f_4a40;
/// `"Meshes\\Sky\\Atmosphere.nif"`, `"Cannot load the atmosphere model."` and the message
/// function `005b5e40` (`cdecl`, the text).
const ATMOSPHERE_PATH: u32 = 0x0104_eba0;
const CANNOT_LOAD_MESSAGE: u32 = 0x0104_eb7c;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `BSShaderManager::GetFogProperty` (`00b55520`) and `::SetFogProperty` (`00b55540`).
const GET_FOG_PROPERTY: u32 = 0x00b5_5520;
const SET_FOG_PROPERTY: u32 = 0x00b5_5540;
/// The base update `008d0600` (a bare `RET 8`).
const BASE_UPDATE_008D0600: u32 = 0x008d_0600;
/// `Sky` accessors: the mode (`+0xf8`), the colours `[1]` (`+0x48`), `[8]` (`+0x9c`), `[7]`
/// (`+0x90`) and `[0]` (`+0x3c`), the fog distances (`+0xd4`), `fFogPower` (`+0xe8`), the
/// `float` at `+0xe4` and the water fog colour (`+0xb4`).
const SKY_GET_MODE: u32 = 0x0047_6c90;
const SKY_COLOR_1: u32 = 0x0062_4700;
const SKY_COLOR_8: u32 = 0x0050_d100;
const SKY_COLOR_7: u32 = 0x009c_1a50;
const SKY_COLOR_0: u32 = 0x005a_8080;
const SKY_FOG_DISTANCES: u32 = 0x0092_3000;
const SKY_FOG_POWER: u32 = 0x004e_45e0;
const SKY_FLOAT_E4: u32 = 0x009a_5480;
const SKY_WATER_FOG_COLOR: u32 = 0x006a_b360;
/// The player (a pointer global), its parent cell (`+0x40`) and the relevant water height; a
/// node's world position (`0045bb80`).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const PLAYER_PARENT_CELL: u32 = 0x008d_6f30;
const RELEVANT_WATER_HEIGHT: u32 = 0x0057_b0a0;
const NODE_WORLD_POSITION: u32 = 0x0045_bb80;
/// The `NiColorA` constructor (`00414430`).
const COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// The three `NiColorA` globals the update fills.
const FOG_COLOR_A: u32 = 0x011f_f8e0;
const FOG_COLOR_B: u32 = 0x011f_f8f0;
const FOG_COLOR_C: u32 = 0x011f_f900;
/// The fog property calls: the flag-bit-0 setter, the distances and the power.
const FOG_SET_FLAG: u32 = 0x0049_ed90;
const FOG_SET_DISTANCES: u32 = 0x005b_f9a0;
const FOG_SET_POWER: u32 = 0x005b_fbd0;
/// `NiColor * float` (`00633b40`).
const COLOR_SCALE: u32 = 0x0063_3b40;
/// The `float` and `double` the fog colour scale divides.
const COLOR_SCALE_NUMERATOR: u32 = 0x011f_9190;
const COLOR_SCALE_DENOMINATOR: u32 = 0x0104_ebc0;
/// The camera: its `NiPointer` at `+0xac` of the holder, its frustum (`+0xdc`), the `float` setter
/// `00507700` and `NiCamera::SetViewFrustum`.
const CAMERA_GET: u32 = 0x0066_29f0;
const CAMERA_FRUSTUM: u32 = 0x0045_bbe0;
const CAMERA_SET_00507700: u32 = 0x0050_7700;
const CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;

/// A `float` read with `FLD dword` and pushed with `FSTP dword` (the bit pattern, quieted).
fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// Builds an `NiColorA` from the colour at `color_of(e)` (alpha 1.0) in a local and copies it into
/// the global at `to`.
fn store_color(e: &mut Engine, color_of: impl Fn(&mut Engine) -> u32, to: u32) {
    let alpha = 1.0f32.to_bits();
    let color = color_of(e);
    let blue = pushed_float(e, color + 8);
    let color = color_of(e);
    let green = pushed_float(e, color + 4);
    let color = color_of(e);
    let red = pushed_float(e, color);
    e.with_stack(16, |e, local| {
        let local = local.addr();
        let made = typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(
                e,
                local,
                f32::from_bits(red),
                f32::from_bits(green),
                f32::from_bits(blue),
                f32::from_bits(alpha)
            )
        );
        for word in 0..4 {
            let value = e.mem.u32(made + 4 * word);
            e.mem.set_u32(to + 4 * word, value);
        }
    });
}

// Typed from 00633160
/// `Atmosphere`'s scalar deleting destructor: the destructor, then `operator delete` when
/// `flags & 1`. Answers `this`.
pub fn atmosphere_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0063_3190, atmosphere_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00633190
/// `Atmosphere::~Atmosphere`: the vtable, `spFog`, `spAtmosphere`, `spSkyQuad` and
/// `spSkyQuadNode` assigned 0, their `NiPointer` destructors (sky quad, quad node, fog,
/// atmosphere), then `SkyObject::~SkyObject`.
pub fn atmosphere_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ATMOSPHERE_VTABLE);
    for offset in [0xcu32, 0x8, 0x14, 0x10] {
        pointer_assign(e, base + offset, 0);
    }
    for offset in [0x14u32, 0x10, 0xc, 0x8] {
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(base + offset))
        );
    }
    typed_call!(
        FAMILY,
        0x0063_f8d0,
        super::skyobject::sky_object_destructor(e, this)
    );
}

// Typed from 00633260
/// `Atmosphere::Initialize`: `SkyObject::Initialize`; while `011f941e` is clear: the sky quad
/// (`00b899a0` into `spSkyQuad`, flag 1, `00440460` with the camera node's `0043c490` word), a
/// new quad node (`NiNode`, 0xac bytes) as `spSkyQuadNode` with flag 1, the quad attached to it
/// and it to the root (slot +0xdc with 1). Then loads `Meshes\Sky\Atmosphere.nif` through a
/// local `BSStream`; when it loads, the model's root (a node's `0045bc00(0)`, or the root
/// itself when `0043b300` says it is of kind `011f4a40`) becomes `spAtmosphere` with flag 1 and
/// is attached to the root; without such an object it prints "Cannot load the atmosphere
/// model." and returns before the fog. Finally `spFog` takes the fog property and
/// `BSShaderManager::SetFogProperty(0, fog)`.
pub fn atmosphere_initialize(e: &mut Engine, this: Ptr, parent: u32, fog: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0063_f940,
        super::skyobject::sky_object_initialize(e, this, parent)
    );
    if e.global::<u8>(FLAG_011F941E) == 0 {
        e.call(MAKE_SKY_QUAD, &args![base + 0x14]);
        let quad = pointer_get(e, base + 0x14);
        e.call(NODE_SET_FLAG_004902F0, &args![quad, 1u32]);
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
        let word = e.call(NODE_VALUE_0043C490, &args![node]).u32();
        let quad = pointer_get(e, base + 0x14);
        typed_call!(
            animation::FAMILY,
            0x0044_0460,
            animation::bone::set_translate(e, Ptr::new(quad), Ptr::new(word))
        );
        let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xacu32));
        let quad_node = if block != 0 {
            typed_call!(
                scene::FAMILY,
                0x00a5_ecb0,
                scene::node::node_new(e, Ptr::new(block), 0u32)
            )
            .addr()
        } else {
            0
        };
        pointer_assign(e, base + 0x10, quad_node);
        let quad_node = pointer_get(e, base + 0x10);
        e.call(NODE_SET_FLAG_004902F0, &args![quad_node, 1u32]);
        let quad_node = pointer_get(e, base + 0x10);
        let quad = pointer_get(e, base + 0x14);
        e.vcall(quad_node, 0xdc, &args![quad, 1u32]);
        let root = pointer_get(e, base + 4);
        let quad_node = pointer_get(e, base + 0x10);
        e.vcall(root, 0xdc, &args![quad_node, 1u32]);
    }
    let stream = e.mem.alloc(STREAM_SIZE);
    e.call(STREAM_CONSTRUCT, &args![stream]);
    let loaded = e
        .call(STREAM_LOAD, &args![stream, ATMOSPHERE_PATH, 0u32])
        .u8();
    if loaded != 0 {
        let model = e.mem.alloc(MODEL_SIZE);
        e.call(
            MODEL_CONSTRUCT,
            &args![model, ATMOSPHERE_PATH, stream, 0u32, 0u32],
        );
        e.call(MODEL_ROOT, &args![model]);
        let mut found = 0u32;
        let object = e.call(MODEL_ROOT, &args![model]).u32();
        if object != 0 {
            if e.vcall(object, 0xc, &args![]).u32() != 0 {
                found = typed_call!(
                    multibound::FAMILY,
                    0x0045_bc00,
                    multibound::getters::node_child(e, Ptr::new(object), 0u32)
                );
            } else if typed_call!(
                draw_f::FAMILY,
                0x0043_b300,
                draw_f::helpers::is_kind_of(e, RTTI_011F4A40, Ptr::new(object))
            ) {
                found = object;
            }
        }
        if found == 0 {
            e.call(PRINT_MESSAGE, &args![CANNOT_LOAD_MESSAGE]);
            e.call(MODEL_DESTRUCT, &args![model]);
            e.mem.free(model);
            e.call(STREAM_DESTRUCT, &args![stream]);
            e.mem.free(stream);
            return;
        }
        pointer_assign(e, base + 8, found);
        let mesh = pointer_get(e, base + 8);
        e.call(NODE_SET_FLAG_004902F0, &args![mesh, 1u32]);
        let root = pointer_get(e, base + 4);
        let mesh = pointer_get(e, base + 8);
        e.vcall(root, 0xdc, &args![mesh, 1u32]);
        e.call(MODEL_DESTRUCT, &args![model]);
        e.mem.free(model);
    }
    pointer_assign(e, base + 0xc, fog);
    e.call(SET_FOG_PROPERTY, &args![0u32, fog]);
    e.call(STREAM_DESTRUCT, &args![stream]);
    e.mem.free(stream);
}

// Typed from 006335d0
/// `Atmosphere::Update`: nothing without a sky. Makes `spFog` the shader manager's fog property
/// when it is not, runs the base update. In sky modes 3 and 2, with an atmosphere mesh (else it
/// returns): fills the three fog `NiColorA` globals (alpha 1) from `SkyColor[1]` when the player
/// is in a cell and the camera node's height is below the player's relevant water height, else
/// from `SkyColor[8]`, `[7]` and `[0]`. With a fog property: its flag bit 0 says near < far;
/// with `bUpdateFogDistance` the distances and the power go to it; its colour is
/// `SkyColor[1]` scaled by `011f9190 / 0104ebc0` while `011f941e` is clear (`SkyColor[1]`
/// itself when set), its height the sky's `+0xe4`, its water distances the third and fourth
/// fog distances and its water colour the sky's water fog colour. Then, with
/// `bUpdateFogDistance` and a camera whose frustum's far plane (word 5) is not equal to the
/// camera holder's vtable slot +0x100 `float`: the far plane takes it, the camera's `00507700`
/// takes far / frustum word 4, and the frustum is set again.
pub fn atmosphere_update(e: &mut Engine, this: Ptr, sky: u32, time: f32) {
    let base = this.addr();
    if sky == 0 {
        return;
    }
    let current = typed_call!(
        draw::FAMILY,
        0x00b5_5520,
        draw::passes::fog_property(e, 0u32)
    );
    if current != pointer_get(e, base + 0xc) {
        let fog = pointer_get(e, base + 0xc);
        e.call(SET_FOG_PROPERTY, &args![0u32, fog]);
    }
    e.call(
        BASE_UPDATE_008D0600,
        &args![base, sky, x87_quiet_bits(time.to_bits())],
    );
    let mode_applies = typed_call!(
        scene::FAMILY,
        0x0047_6c90,
        scene::frame::word_at_f8(e, Ptr::new(sky))
    ) == 3
        || typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, Ptr::new(sky))
        ) == 2;
    if mode_applies {
        if pointer_get(e, base + 8) == 0 {
            return;
        }
        let mut under_water = false;
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if player != 0
            && typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, player)
            ) != 0
        {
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
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let water = e.call(RELEVANT_WATER_HEIGHT, &args![player]).f64();
            // FCOMPP of the height against the water height; JP leaves unless below.
            under_water = x87_m32(e.mem.u32(position + 8)) < water;
        }
        if under_water {
            for to in [FOG_COLOR_A, FOG_COLOR_B, FOG_COLOR_C] {
                store_color(e, |e| e.call(SKY_COLOR_1, &args![sky]).u32(), to);
            }
        } else {
            store_color(e, |e| e.call(SKY_COLOR_8, &args![sky]).u32(), FOG_COLOR_A);
            store_color(e, |e| e.call(SKY_COLOR_7, &args![sky]).u32(), FOG_COLOR_B);
            store_color(e, |e| e.call(SKY_COLOR_0, &args![sky]).u32(), FOG_COLOR_C);
        }
    }
    if pointer_get(e, base + 0xc) != 0 {
        let distances = typed_call!(
            ai::FAMILY,
            0x0092_3000,
            ai::actor_step::member_at_d4(e, sky)
        );
        let near = x87_m32(e.mem.u32(distances));
        let far = x87_m32(e.mem.u32(distances + 4));
        // FCOMPP of near against far; JP clears the flag unless near is below.
        let enabled = near < far;
        let fog = pointer_get(e, base + 0xc);
        e.call(FOG_SET_FLAG, &args![fog, u32::from(enabled)]);
        if e.mem.u8(base + 0x18) != 0 {
            let near = pushed_float(e, distances);
            let far = pushed_float(e, distances + 4);
            let fog = pointer_get(e, base + 0xc);
            e.call(FOG_SET_DISTANCES, &args![fog, near, far]);
            let power = e.call(SKY_FOG_POWER, &args![sky]).f64();
            let fog = pointer_get(e, base + 0xc);
            e.call(FOG_SET_POWER, &args![fog, x87_store32(power)]);
        }
        if e.global::<u8>(FLAG_011F941E) == 0 {
            let numerator = x87_m32(e.global::<u32>(COLOR_SCALE_NUMERATOR));
            let denominator = e.global::<f64>(COLOR_SCALE_DENOMINATOR);
            let scale = x87_store32(x87_div(numerator, denominator));
            e.with_stack(12, |e, result| {
                let color = e.call(SKY_COLOR_1, &args![sky]).u32();
                let scaled = typed_call!(
                    FAMILY,
                    0x0063_3b40,
                    super::runs::scale_point(
                        e,
                        Ptr::new(color),
                        result,
                        f32::from_bits(x87_quiet_bits(scale))
                    )
                )
                .u32();
                let fog = pointer_get(e, base + 0xc);
                typed_call!(FAMILY, 0x0063_3bf0, fog_set_color(e, Ptr::new(fog), scaled));
            });
        } else {
            let color = e.call(SKY_COLOR_1, &args![sky]).u32();
            let fog = pointer_get(e, base + 0xc);
            typed_call!(FAMILY, 0x0063_3bf0, fog_set_color(e, Ptr::new(fog), color));
        }
        // The first read is stored in a local nobody reads.
        e.call(SKY_FLOAT_E4, &args![sky]);
        let height = x87_store32(e.call(SKY_FLOAT_E4, &args![sky]).f64());
        let fog = pointer_get(e, base + 0xc);
        typed_call!(
            FAMILY,
            0x0063_3c40,
            fog_set_height(e, Ptr::new(fog), f32::from_bits(height))
        );
        let start = pushed_float(e, distances + 8);
        let end = pushed_float(e, distances + 0xc);
        let fog = pointer_get(e, base + 0xc);
        typed_call!(
            FAMILY,
            0x0063_3c20,
            fog_set_water_distances(e, Ptr::new(fog), f32::from_bits(start), f32::from_bits(end))
        );
        let water_color = typed_call!(
            pathing::FAMILY,
            0x006a_b360,
            pathing::point::member_b4(e, Ptr::new(sky))
        )
        .addr();
        let fog = pointer_get(e, base + 0xc);
        typed_call!(
            FAMILY,
            0x0063_3c60,
            fog_set_water_color(e, Ptr::new(fog), water_color)
        );
    }
    if e.mem.u8(base + 0x18) == 0 {
        return;
    }
    let holder = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    let far = x87_store32(e.vcall(holder, 0x100, &args![]).f64());
    let holder = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    let camera = typed_call!(
        multibound::FAMILY,
        0x0066_29f0,
        multibound::getters::multibound_of(e, Ptr::new(holder))
    );
    if camera == 0 {
        return;
    }
    let frustum = typed_call!(
        draw::FAMILY,
        0x0045_bbe0,
        draw::packet::camera_port(e, camera)
    );
    e.with_stack(0x1c, |e, copy| {
        let copy = copy.addr();
        for word in 0..7 {
            let value = e.mem.u32(frustum + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        // FUCOMPP of the frustum's far plane against the new far; JNP leaves when equal.
        let current = x87_m32(e.mem.u32(copy + 0x14));
        let new_far = x87_m32(far);
        if current == new_far {
            return;
        }
        e.mem.set_u32(copy + 0x14, x87_quiet_bits(far));
        let ratio = x87_store32(x87_div(new_far, x87_m32(e.mem.u32(copy + 0x10))));
        e.call(CAMERA_SET_00507700, &args![camera, x87_quiet_bits(ratio)]);
        typed_call!(
            culling::FAMILY,
            0x00a6_faf0,
            culling::camera::set_view_frustum(e, Ptr::new(camera), Ptr::new(copy))
        );
    });
}

// Typed from 00633bf0
/// Copies an `NiColor` into the fog's `m_kColor` (`+0x20`).
pub fn fog_set_color(e: &mut Engine, this: Ptr, color: u32) {
    let fog = this.addr();
    for word in 0..3 {
        let value = e.mem.u32(color + 4 * word);
        e.mem.set_u32(fog + 0x20 + 4 * word, value);
    }
}

// Typed from 00633c20
/// Sets the fog's `fStartWaterDistance` (`+0x34`) and `fEndWaterDistance` (`+0x38`).
pub fn fog_set_water_distances(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let fog = this.addr();
    e.mem.set_f32(fog + 0x34, x87_quiet(start));
    e.mem.set_f32(fog + 0x38, x87_quiet(end));
}

// Typed from 00633c40
/// Sets the fog's `fHeight` (`+0x50`).
pub fn fog_set_height(e: &mut Engine, this: Ptr, height: f32) {
    e.mem.set_f32(this.addr() + 0x50, x87_quiet(height));
}

// Typed from 00633c60
/// Copies an `NiColor` into the fog's `kWaterColor` (`+0x54`).
pub fn fog_set_water_color(e: &mut Engine, this: Ptr, color: u32) {
    let fog = this.addr();
    for word in 0..3 {
        let value = e.mem.u32(color + 4 * word);
        e.mem.set_u32(fog + 0x54 + 4 * word, value);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0063_3160,
            atmosphere_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0063_3190, atmosphere_destructor(Ptr)),
        entry!(0x0063_3260, atmosphere_initialize(Ptr, u32, u32)),
        entry!(0x0063_35d0, atmosphere_update(Ptr, u32, f32)),
        entry!(0x0063_3bf0, fog_set_color(Ptr, u32)),
        entry!(0x0063_3c20, fog_set_water_distances(Ptr, f32, f32)),
        entry!(0x0063_3c40, fog_set_height(Ptr, f32)),
        entry!(0x0063_3c60, fog_set_water_color(Ptr, u32)),
    ]
}
