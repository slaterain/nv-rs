//! `Clouds`: up to four cloud layer geometries from `Meshes/Sky/Clouds.nif`, the layers'
//! transition textures and colours, and the small accessors of other classes the compiler
//! placed in the same unit.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Clouds;
use super::{pointer_get, pointer_set, FAMILY};
use crate::{animation, dispatch, draw_f, facegen, game_update, pathing, scene};

/// `Clouds`' vtable (`0104ec08`).
const CLOUDS_VTABLE: u32 = 0x0104_ec08;
/// The compiler's array helpers: `eh vector constructor iterator` (`00ec782f`), `vector
/// constructor iterator` (`00401050`) and `eh vector destructor iterator` (`00ec5fce`).
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
/// The `NiPointer` element constructor and destructor the arrays use (`006694e0`,
/// `0045cec0`).
const NI_POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// The `NiColorA` constructor (`00414430`, `thiscall`, four `float`s).
const COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `BSStream` (constructor `0043cfd0`, destructor `0043d090`, `BSStream::Load` `00c3a8a0`;
/// 0x5d4 bytes) and `Model` (`Model::Model` `0043aaf0`, `::~Model` `0043ab70`, the root
/// object `0043b230`: its `NiPointer` at +0xc; 0x1c bytes).
const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;
const STREAM_DESTRUCT: u32 = 0x0043_d090;
const STREAM_LOAD: u32 = 0x00c3_a8a0;
const STREAM_SIZE: u32 = 0x5d4;
const MODEL_CONSTRUCT: u32 = 0x0043_aaf0;
const MODEL_DESTRUCT: u32 = 0x0043_ab70;
const MODEL_ROOT: u32 = 0x0043_b230;
const MODEL_SIZE: u32 = 0x1c;
/// `"Meshes\\Sky\\Clouds.nif"`.
const CLOUDS_PATH: u32 = 0x0104_ec18;
/// The base update `008d0600` (`thiscall`: the sky, the time; a bare `RET 8`).
const BASE_UPDATE: u32 = 0x008d_0600;
/// `Sky` accessors the update calls: `fCurrentWeatherPct` (`006447d0`, `+0xf4`, in `ST0`)
/// and `fWindSpeed` (`004536e0`, `+0xcc`, in `ST0`).
const SKY_WEATHER_PERCENT: u32 = 0x0064_47d0;
const SKY_WIND_SPEED: u32 = 0x0045_36e0;
/// A geometry's property state address (`0050d100`, `+0x9c`); on it `0043b230` answers the
/// `NiPointer` at +0xc (the shade property).
const GEOMETRY_PROPERTY_STATE: u32 = 0x0050_d100;
/// `NiAVObject::GetProperty` (`00a59d30`, `thiscall`, one word).
const GET_PROPERTY: u32 = 0x00a5_9d30;
/// `SkyShaderProperty::ms_RTTI` (`012005b8`).
const SKY_SHADER_PROPERTY_RTTI: u32 = 0x0120_05b8;
/// `SkyShaderProperty::SetBlendTexture` (`00bae930`, one word) and the blend value setter
/// (`0051b8c0`, `+0x84`, one `float`); its base map (`009c8680`, the `NiPointer` at +0x70).
const SET_BLEND_TEXTURE: u32 = 0x00ba_e930;
const SET_BLEND_VALUE: u32 = 0x0051_b8c0;
const SKY_PROPERTY_BASE_MAP: u32 = 0x009c_8680;
/// The setting object (`011cca6c`) whose `float` value accessor (`00403e20`) gives the cloud
/// speed scale.
const CLOUD_SPEED_SETTING: u32 = 0x011c_ca6c;
/// The four cloud layer offsets `006348b0` adds to (`011ff8b4`, `float`s).
const LAYER_OFFSETS: u32 = 0x011f_f8b4;
/// `1.0 / 255.0` (`double`, `010231e8`).
const ONE_OVER_255: u32 = 0x0102_31e8;
/// `BSStringT<char>`: constructor (`004037b0`), destructor (`004037d0`), set (`00438390`),
/// append (`00404820`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0043_8390;
const STRING_APPEND: u32 = 0x0040_4820;
/// A `TESTexture`'s name test (`0048cee0`) and the path helper `00408da0`.
const TEXTURE_HAS_NAME: u32 = 0x0048_cee0;
const TEXTURE_PATH: u32 = 0x0040_8da0;
/// `BSShaderManager::GetTexture` (`00b55840`, `cdecl`, five words).
const SHADER_MANAGER_GET_TEXTURE: u32 = 0x00b5_5840;
/// The `NiFixedString` constructor from text (`00438170`) and destructor (`004381b0`); its
/// text (`0043b1b0`).
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
/// The empty `NiFixedString` (`011f49e0`).
const EMPTY_FIXED_STRING_OBJECT: u32 = 0x011f_49e0;

/// The address of `spClouds[layer]`.
fn cloud_slot(this: u32, layer: i32) -> u32 {
    this.wrapping_add((layer as u32).wrapping_mul(4))
        .wrapping_add(8)
}

/// The address of `spTransTexture[layer]`.
fn trans_slot(this: u32, layer: i32) -> u32 {
    this.wrapping_add((layer as u32).wrapping_mul(4))
        .wrapping_add(0x18)
}

/// `layer < GetNumLayers()` (the loops' signed test, the count read again each time).
fn below_layers(e: &mut Engine, this: u32, layer: i32) -> bool {
    layer
        < typed_call!(
            FAMILY,
            0x0063_4830,
            clouds_get_num_layers(e, Ptr::new(this))
        ) as i32
}

// Typed from 00633cc0
/// `Clouds::Clouds`: `SkyObject::SkyObject`, the vtable, the two `NiPointer` arrays
/// constructed, the four colours constructed, no layers, `ZeroGeo`, `ClearTransTextures`,
/// `bForceUpdate` clear. Answers `this`.
pub fn clouds_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0063_f830,
        super::skyobject::sky_object_construct(e, this)
    );
    e.mem.set_u32(base, CLOUDS_VTABLE);
    for offset in [8u32, 0x18] {
        e.call(
            EH_VECTOR_CONSTRUCT,
            &args![
                base + offset,
                4u32,
                4u32,
                NI_POINTER_CONSTRUCT,
                NI_POINTER_DESTRUCT
            ],
        );
    }
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(e, base + 0x28, 0xcu32, 4i32, 0x0063_3e00u32)
    );
    e.mem.set_u16(base + 0x58, 0);
    typed_call!(FAMILY, 0x0063_3d90, clouds_zero_geo(e, this));
    typed_call!(FAMILY, 0x0063_4930, clouds_clear_trans_textures(e, this));
    e.mem.set_u8(base + 0x5a, 0);
    this
}

// Typed from 00633d90
/// `Clouds::ZeroGeo`: the four `spClouds` assigned 0.
pub fn clouds_zero_geo(e: &mut Engine, this: Ptr) {
    for layer in 0..4 {
        pointer_set(e, cloud_slot(this.addr(), layer), 0);
    }
}

// Typed from 00633dd0
/// `Clouds`' scalar deleting destructor: the destructor, then `operator delete` when
/// `flags & 1`. Answers `this`.
pub fn clouds_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0063_3e30, clouds_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00633e00
/// The colour array's element constructor on an `NiColor`: `NiColor::NiColor(0, 0, 0)`;
/// answers what it answers.
pub fn color_element_construct(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, this, 0.0f32, 0.0f32, 0.0f32)
    )
}

// Typed from 00633e30
/// `Clouds::~Clouds`: the vtable, `ZeroGeo`, `ClearTransTextures`, the transition textures'
/// and then the geometries' `NiPointer` arrays destroyed, then `SkyObject::~SkyObject`.
pub fn clouds_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, CLOUDS_VTABLE);
    typed_call!(FAMILY, 0x0063_3d90, clouds_zero_geo(e, this));
    typed_call!(FAMILY, 0x0063_4930, clouds_clear_trans_textures(e, this));
    for offset in [0x18u32, 8] {
        e.call(
            EH_VECTOR_DESTRUCT,
            &args![base + offset, 4u32, 4u32, NI_POINTER_DESTRUCT],
        );
    }
    typed_call!(
        FAMILY,
        0x0063_f8d0,
        super::skyobject::sky_object_destructor(e, this)
    );
}

// Typed from 00633ed0
/// `Clouds::Initialize`: `SkyObject::Initialize`, then loads `Meshes/Sky/Clouds.nif` through
/// a local `BSStream`; when it loads: the model's root, the clouds' root attached to the
/// parent again, and every child of the model's root whose vtable slot +0x18 answers non-zero
/// is stored in `spClouds[child index]` and attached to the clouds' root; the number of such
/// children becomes the layer count (at most 4).
pub fn clouds_initialize(e: &mut Engine, this: Ptr, parent: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0063_f940,
        super::skyobject::sky_object_initialize(e, this, parent)
    );
    let stream = e.mem.alloc(STREAM_SIZE);
    e.call(STREAM_CONSTRUCT, &args![stream]);
    let loaded = e.call(STREAM_LOAD, &args![stream, CLOUDS_PATH, 0u32]).u8();
    if loaded != 0 {
        let model = e.mem.alloc(MODEL_SIZE);
        e.call(
            MODEL_CONSTRUCT,
            &args![model, CLOUDS_PATH, stream, 0u32, 0u32],
        );
        let node = e.call(MODEL_ROOT, &args![model]).u32();
        let root = pointer_get(e, base + 4);
        e.vcall(parent, 0xdc, &args![root, 1u32]);
        let mut count = 0u32;
        let children = typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(node))
        ) as i32;
        let mut index = 0i32;
        while index < children {
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(node), index as u32)
            )
            .addr();
            if e.vcall(child, 0x18, &args![]).u32() != 0 {
                let child = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b4a0,
                    dispatch::scene::child(e, Ptr::new(node), index as u32)
                )
                .addr();
                pointer_set(e, cloud_slot(base, index), child);
                let root = pointer_get(e, base + 4);
                let geometry = pointer_get(e, cloud_slot(base, index));
                e.vcall(root, 0xdc, &args![geometry, 1u32]);
                count = count.wrapping_add(1);
            }
            index += 1;
        }
        typed_call!(FAMILY, 0x0063_40e0, set_layer_count(e, this, count as i32));
        e.call(MODEL_DESTRUCT, &args![model]);
        e.mem.free(model);
    }
    e.call(STREAM_DESTRUCT, &args![stream]);
    e.mem.free(stream);
}

// Typed from 006340e0
/// The layer count setter: `usNumLayers` takes the count, at most 4 (a signed test).
pub fn set_layer_count(e: &mut Engine, this: Ptr, count: i32) {
    let count = if count > 4 { 4 } else { count };
    #[allow(clippy::cast_possible_truncation)] // The exe stores the low 16 bits of the count.
    e.set(this.cast::<Clouds>(), Clouds::usNumLayers, count as u16);
}

// Typed from 00634110
/// `Clouds::Update`: the base update `008d0600`; nothing without a current weather or while
/// a layer has no geometry. In sky modes 3 and 2, for each layer: a sky shader property
/// (shade property type 0xd) takes the layer's colour (alpha 1) as its vertex colour; the
/// layer's speed is the current weather's, blended with the last weather's by
/// `fCurrentWeatherPct` when there is one, and `006348b0` adds wind speed * time * speed to
/// the layer's offset. When the sky's flags 1 or 2 are set or `bForceUpdate` (which is
/// cleared): with a last weather each layer's transition texture is loaded (`0063fb70`) from
/// the current weather's cloud texture path, or cleared without one; without a last weather,
/// in modes 3 and 2, each layer's property gets the texture (`BSShaderManager::GetTexture`)
/// as its base map, the path as its file name and blend 0. Then for each layer with a
/// transition texture: the sky shader property blends to it by the weather percentage, and
/// without a last weather it becomes the base map (the blend cleared); the layer is hidden
/// unless it has a sky shader property with a base map.
pub fn clouds_update(e: &mut Engine, this: Ptr, sky: u32, time: f32) {
    let base = this.addr();
    e.call(
        BASE_UPDATE,
        &args![base, sky, x87_quiet_bits(time.to_bits())],
    );
    let current = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, Ptr::new(sky))
    );
    let last = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(sky))
    );
    if current == 0 {
        return;
    }
    let mut layer = 0i32;
    while below_layers(e, base, layer) {
        if pointer_get(e, cloud_slot(base, layer)) == 0 {
            return;
        }
        layer += 1;
    }
    let in_mode = |e: &mut Engine| {
        typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, Ptr::new(sky))
        ) == 3
            || typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, Ptr::new(sky))
            ) == 2
    };
    if in_mode(e) {
        let mut layer = 0i32;
        while below_layers(e, base, layer) {
            update_layer_motion(e, base, sky, time, current, last, layer);
            layer += 1;
        }
    }
    if typed_call!(FAMILY, 0x0063_4870, sky_flags_set(e, sky)) != 0 || e.mem.u8(base + 0x5a) != 0 {
        e.mem.set_u8(base + 0x5a, 0);
        if last != 0 {
            let mut layer = 0i32;
            while below_layers(e, base, layer) {
                let string = e.mem.alloc(8);
                e.call(STRING_CONSTRUCT, &args![string]);
                let geometry = pointer_get(e, cloud_slot(base, layer));
                e.call(GET_PROPERTY, &args![geometry, 3u32]);
                let texture = typed_call!(FAMILY, 0x0063_47a0, cloud_texture(e, current, layer));
                if texture != 0 && e.call(TEXTURE_HAS_NAME, &args![texture]).u32() != 0 {
                    texture_path(e, string, texture);
                    let _ = typed_call!(FAMILY, 0x0063_4890, sky_texture_field(e, sky));
                    let path = pointer_get(e, string);
                    typed_call!(
                        FAMILY,
                        0x0063_fb70,
                        super::run_0063fb70::texture_request(e, trans_slot(base, layer), path)
                    );
                } else {
                    pointer_set(e, trans_slot(base, layer), 0);
                }
                e.call(STRING_DESTRUCT, &args![string]);
                e.mem.free(string);
                layer += 1;
            }
        } else if in_mode(e) {
            let mut layer = 0i32;
            while below_layers(e, base, layer) {
                set_layer_base_map(e, base, current, layer);
                layer += 1;
            }
        }
    }
    let mut layer = 0i32;
    while below_layers(e, base, layer) {
        let geometry = pointer_get(e, cloud_slot(base, layer));
        let property = e.call(GET_PROPERTY, &args![geometry, 3u32]).u32();
        let sky_property = typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, SKY_SHADER_PROPERTY_RTTI, property)
        );
        if pointer_get(e, trans_slot(base, layer)) != 0 {
            if sky_property != 0 {
                let texture = pointer_get(e, trans_slot(base, layer));
                e.call(SET_BLEND_TEXTURE, &args![sky_property, texture]);
                let percent = e.call(SKY_WEATHER_PERCENT, &args![sky]).f64();
                e.call(SET_BLEND_VALUE, &args![sky_property, x87_store32(percent)]);
            }
            if last == 0 {
                let texture = pointer_get(e, trans_slot(base, layer));
                typed_call!(
                    FAMILY,
                    0x0063_48e0,
                    base_map_assign(e, Ptr::new(sky_property), texture)
                );
                pointer_set(e, trans_slot(base, layer), 0);
                e.call(SET_BLEND_TEXTURE, &args![sky_property, 0u32]);
                e.call(SET_BLEND_VALUE, &args![sky_property, 0.0f32.to_bits()]);
            }
        }
        let shown =
            sky_property != 0 && e.call(SKY_PROPERTY_BASE_MAP, &args![sky_property]).u32() != 0;
        let geometry = pointer_get(e, cloud_slot(base, layer));
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(geometry), u8::from(!shown))
        );
        layer += 1;
    }
}

/// The texture path a weather's cloud texture names: its vtable slot +0x18 text set into
/// the local string, `00408da0`'s text appended.
fn texture_path(e: &mut Engine, string: u32, texture: u32) {
    let text = e.vcall(texture, 0x18, &args![]).u32();
    e.call(STRING_SET, &args![string, text]);
    let more = e.call(TEXTURE_PATH, &args![texture]).u32();
    e.call(STRING_APPEND, &args![string, more]);
}

/// One layer of `Update`'s colour and motion loop (modes 3 and 2).
#[allow(clippy::cast_possible_truncation)] // The layer counter is small; the exe passes it as a u16.
fn update_layer_motion(
    e: &mut Engine,
    base: u32,
    sky: u32,
    time: f32,
    current: u32,
    last: u32,
    layer: i32,
) {
    let shade = |e: &mut Engine| {
        let geometry = pointer_get(e, cloud_slot(base, layer));
        let state = e.call(GEOMETRY_PROPERTY_STATE, &args![geometry]).u32();
        typed_call!(
            dispatch::FAMILY,
            0x0043_b230,
            dispatch::scene::first_controller(e, Ptr::new(state))
        )
    };
    let is_sky = if shade(e).addr() == 0 {
        false
    } else {
        let property = shade(e);
        typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(property.addr()))
        ) == 0xd
    };
    let property = if is_sky { shade(e).addr() } else { 0 };
    if property != 0 {
        let color = typed_call!(
            FAMILY,
            0x0063_4850,
            clouds_get_color(e, Ptr::new(base), layer)
        );
        e.with_stack(0x1c, |e, local| {
            let local = local.addr();
            for word in 0..3 {
                let value = e.mem.u32(color + 4 * word);
                e.mem.set_u32(local + 4 * word, value);
            }
            let blue = x87_quiet_bits(e.mem.u32(local + 8));
            let green = x87_quiet_bits(e.mem.u32(local + 4));
            let red = x87_quiet_bits(e.mem.u32(local));
            let made = e
                .call(
                    COLOR_A_CONSTRUCT,
                    &args![local + 0xc, red, green, blue, 1.0f32.to_bits()],
                )
                .u32();
            for word in 0..4 {
                let value = e.mem.u32(made + 4 * word);
                e.mem.set_u32(property + 0x60 + 4 * word, value);
            }
        });
    }
    let scale = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, CLOUD_SPEED_SETTING)
    );
    let scale_bits = x87_quiet_bits(e.mem.u32(scale));
    let mut speed = typed_call!(
        FAMILY,
        0x0063_47c0,
        weather_speed(e, Ptr::new(current), layer, f32::from_bits(scale_bits), 0.0,)
    )
    .to_bits();
    if last != 0 {
        let percent = e.call(SKY_WEATHER_PERCENT, &args![sky]).f64();
        speed = x87_store32(x87_mul(percent, x87_m32(speed)));
        let percent = e.call(SKY_WEATHER_PERCENT, &args![sky]).f64();
        let rest = x87_sub(1.0, percent);
        let scale = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, CLOUD_SPEED_SETTING)
        );
        let scale_bits = x87_quiet_bits(e.mem.u32(scale));
        let last_speed = typed_call!(
            FAMILY,
            0x0063_47c0,
            weather_speed(e, Ptr::new(last), layer, f32::from_bits(scale_bits), 0.0)
        );
        speed = x87_store32(x87_add(
            x87_mul(x87_load32(last_speed.to_bits()), rest),
            x87_m32(speed),
        ));
    }
    let wind = e.call(SKY_WIND_SPEED, &args![sky]).f64();
    let offset = x87_store32(x87_mul(
        x87_mul(wind, x87_m32(time.to_bits())),
        x87_m32(speed),
    ));
    typed_call!(
        FAMILY,
        0x0063_48b0,
        add_layer_offset(e, layer as u16, f32::from_bits(x87_quiet_bits(offset)))
    );
}

/// One layer of `Update`'s base map loop (no last weather, modes 3 and 2).
fn set_layer_base_map(e: &mut Engine, base: u32, current: u32, layer: i32) {
    let string = e.mem.alloc(8);
    e.call(STRING_CONSTRUCT, &args![string]);
    let geometry = pointer_get(e, cloud_slot(base, layer));
    let property = e.call(GET_PROPERTY, &args![geometry, 3u32]).u32();
    let texture = typed_call!(FAMILY, 0x0063_47a0, cloud_texture(e, current, layer));
    if texture != 0 && e.call(TEXTURE_HAS_NAME, &args![texture]).u32() != 0 {
        texture_path(e, string, texture);
        let pointer = e.mem.alloc(4);
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(pointer), Ptr::new(0))
        );
        let path = pointer_get(e, string);
        e.call(
            SHADER_MANAGER_GET_TEXTURE,
            &args![path, 1u32, pointer, 1u32, 0u32],
        );
        let loaded = pointer_get(e, pointer);
        if loaded != 0 {
            typed_call!(
                FAMILY,
                0x0063_48e0,
                base_map_assign(e, Ptr::new(property), loaded)
            );
            let fixed = e.mem.alloc(4);
            let path = pointer_get(e, string);
            let name = e.call(FIXED_STRING_CONSTRUCT, &args![fixed, path]).u32();
            typed_call!(
                FAMILY,
                0x0063_4900,
                file_name_assign(e, Ptr::new(property), name)
            );
            e.call(FIXED_STRING_DESTRUCT, &args![fixed]);
            e.mem.free(fixed);
            e.call(SET_BLEND_VALUE, &args![property, 0.0f32.to_bits()]);
        }
        e.call(NI_POINTER_DESTRUCT, &args![pointer]);
        e.mem.free(pointer);
    }
    e.call(STRING_DESTRUCT, &args![string]);
    e.mem.free(string);
}

// Typed from 006347a0
/// The address of cloud texture `layer` (`+0x34`, 12 bytes each) of a weather.
pub fn cloud_texture(_e: &mut Engine, this: u32, layer: i32) -> u32 {
    this.wrapping_add((layer as u32).wrapping_mul(0xc))
        .wrapping_add(0x34)
}

// Typed from 006347c0
/// The layer's speed byte (`+0x64 + layer`, layer 0 when it is not below the count at
/// `+0x368`; 0x33 when that count is not positive) times `1/255` scales `high - low` above
/// `low`; the result is rounded to a `float`.
pub fn weather_speed(e: &mut Engine, this: Ptr, layer: i32, high: f32, low: f32) -> f32 {
    let weather = this.addr();
    let mut speed = 0x33u8;
    let count = e.mem.i32(weather + 0x368);
    if count > 0 {
        let layer = if layer >= count { 0 } else { layer };
        speed = e
            .mem
            .u8(weather.wrapping_add(layer as u32).wrapping_add(0x64));
    }
    let factor = x87_mul(f64::from(speed), e.global::<f64>(ONE_OVER_255));
    let range = x87_sub(x87_m32(high.to_bits()), x87_m32(low.to_bits()));
    let value = x87_add(x87_mul(factor, range), x87_m32(low.to_bits()));
    f32::from_bits(x87_store32(value))
}

// Typed from 00634830
/// `usNumLayers`.
pub fn clouds_get_num_layers(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast::<Clouds>(), Clouds::usNumLayers) as u32
}

// Typed from 00634850
/// The address of `pColors[layer]`.
pub fn clouds_get_color(_e: &mut Engine, this: Ptr, layer: i32) -> u32 {
    this.addr()
        .wrapping_add((layer as u32).wrapping_mul(0xc))
        .wrapping_add(0x28)
}

// Typed from 00634870
/// 1 when flag 1 or 2 of the sky's `uiFlags` (`+0x118`) is set, else 0.
pub fn sky_flags_set(e: &mut Engine, sky: u32) -> u32 {
    u32::from(e.mem.u32(sky + 0x118) & 3 != 0)
}

// Typed from 00634890
/// The address of the sky's `+0x114`.
pub fn sky_texture_field(_e: &mut Engine, sky: u32) -> u32 {
    sky.wrapping_add(0x114)
}

// Typed from 006348b0
/// For a layer below 4, adds the value to its offset (`011ff8b4 + 4 * layer`).
pub fn add_layer_offset(e: &mut Engine, layer: u16, delta: f32) {
    if (layer as u32) < 4 {
        let address = LAYER_OFFSETS + 4 * layer as u32;
        let sum = x87_add(x87_m32(e.global::<u32>(address)), x87_m32(delta.to_bits()));
        e.set_global(address, x87_store32(sum));
    }
}

// Typed from 006348e0
/// `spBaseMap` (`+0x70`) assigned the texture.
pub fn base_map_assign(e: &mut Engine, this: Ptr, texture: u32) {
    pointer_set(e, this.addr().wrapping_add(0x70), texture);
}

// Typed from 00634900
/// `TextureFilename` (`+0x74`) set from the fixed string's text.
pub fn file_name_assign(e: &mut Engine, this: Ptr, name: u32) {
    let text = e.call(FIXED_STRING_TEXT, &args![name]).u32();
    e.call(STRING_SET, &args![this.addr().wrapping_add(0x74), text]);
}

// Typed from 00634930
/// `Clouds::ClearTransTextures`: for each layer, the transition texture assigned 0 and, with
/// a geometry whose shade property (property 3) is a `SkyShaderProperty`, its blend texture
/// cleared and blend value 0.
pub fn clouds_clear_trans_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut layer = 0i32;
    while below_layers(e, base, layer) {
        pointer_set(e, trans_slot(base, layer), 0);
        if pointer_get(e, cloud_slot(base, layer)) != 0 {
            let geometry = pointer_get(e, cloud_slot(base, layer));
            let property = e.call(GET_PROPERTY, &args![geometry, 3u32]).u32();
            let sky_property = typed_call!(
                dispatch::FAMILY,
                0x0065_3270,
                dispatch::scene::cast_if(e, SKY_SHADER_PROPERTY_RTTI, property)
            );
            if sky_property != 0 {
                e.call(SET_BLEND_TEXTURE, &args![sky_property, 0u32]);
                e.call(SET_BLEND_VALUE, &args![sky_property, 0.0f32.to_bits()]);
            }
        }
        layer += 1;
    }
}

// Typed from 006349e0
/// `Clouds::RemoveTextures`: for each layer with a geometry whose shade property is a
/// `SkyShaderProperty`, its base map assigned 0 and its file name set from the empty fixed
/// string (`011f49e0`).
pub fn clouds_remove_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut layer = 0i32;
    while below_layers(e, base, layer) {
        if pointer_get(e, cloud_slot(base, layer)) != 0 {
            let geometry = pointer_get(e, cloud_slot(base, layer));
            let property = e.call(GET_PROPERTY, &args![geometry, 3u32]).u32();
            let sky_property = typed_call!(
                dispatch::FAMILY,
                0x0065_3270,
                dispatch::scene::cast_if(e, SKY_SHADER_PROPERTY_RTTI, property)
            );
            if sky_property != 0 {
                typed_call!(
                    FAMILY,
                    0x0063_48e0,
                    base_map_assign(e, Ptr::new(sky_property), 0)
                );
                typed_call!(
                    FAMILY,
                    0x0063_4900,
                    file_name_assign(e, Ptr::new(sky_property), EMPTY_FIXED_STRING_OBJECT)
                );
            }
        }
        layer += 1;
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_3cc0, clouds_construct(Ptr) -> Ptr),
        entry!(0x0063_3d90, clouds_zero_geo(Ptr)),
        entry!(0x0063_3dd0, clouds_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0063_3e00, color_element_construct(Ptr) -> u32),
        entry!(0x0063_3e30, clouds_destructor(Ptr)),
        entry!(0x0063_3ed0, clouds_initialize(Ptr, u32)),
        entry!(0x0063_40e0, set_layer_count(Ptr, i32)),
        entry!(0x0063_4110, clouds_update(Ptr, u32, f32)),
        entry!(0x0063_47a0, cloud_texture(u32, i32) -> u32),
        entry!(0x0063_47c0, weather_speed(Ptr, i32, f32, f32) -> f32),
        entry!(0x0063_4830, clouds_get_num_layers(Ptr) -> u32),
        entry!(0x0063_4850, clouds_get_color(Ptr, i32) -> u32),
        entry!(0x0063_4870, sky_flags_set(u32) -> u32),
        entry!(0x0063_4890, sky_texture_field(u32) -> u32),
        entry!(0x0063_48b0, add_layer_offset(u16, f32)),
        entry!(0x0063_48e0, base_map_assign(Ptr, u32)),
        entry!(0x0063_4900, file_name_assign(Ptr, u32)),
        entry!(0x0063_4930, clouds_clear_trans_textures(Ptr)),
        entry!(0x0063_49e0, clouds_remove_textures(Ptr)),
    ]
}
