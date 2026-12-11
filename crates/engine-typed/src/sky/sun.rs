//! `Sun`: the sun's two billboards, their quads, the directional light that follows it, the
//! glare pick and the occlusion accumulator.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::{pointer_get, pointer_make, pointer_set, FAMILY};
use crate::{crt, dispatch, draw_f, extra_data, game_update, scene};

/// `Sun`'s vtable (`0104f298`).
const SUN_VTABLE: u32 = 0x0104_f298;
/// `BSShaderAccumulator::BSShaderAccumulator` (`00b660d0`, three words; 0x280 bytes).
const ACCUMULATOR_CONSTRUCT: u32 = 0x00b6_60d0;
/// `NiPick::~NiPick` (`00e98fa0`).
const PICK_DESTRUCT: u32 = 0x00e9_8fa0;
/// The scope timer's file name.
const SUN_SOURCE_FILE_NAME: u32 = 0x0104_f2ac;
/// The accumulator's `float` (`00508050`, `thiscall`, in `ST0`).
const ACCUMULATOR_FLOAT: u32 = 0x0050_8050;

// Typed from 006404f0
/// `Sun::Sun`: `SkyObject::SkyObject`, the vtable, the six `NiPointer`s constructed from 0,
/// the root and five of them assigned 0, no pick, glare scale 0, no occlusion tests, and a new
/// accumulator (0x280 bytes, `BSShaderAccumulator(0x64, 1, 1)`) as `spSunAccumulator`.
/// Answers `this`.
pub fn sun_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0063_f830,
        super::skyobject::sky_object_construct(e, this)
    );
    e.mem.set_u32(base, SUN_VTABLE);
    for offset in [8u32, 0xc, 0x10, 0x14, 0x1c, 0x28] {
        pointer_make(e, base + offset);
    }
    for offset in [4u32, 8, 0xc, 0x10, 0x14, 0x1c] {
        pointer_set(e, base + offset, 0);
    }
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_f32(base + 0x20, 0.0);
    e.mem.set_u8(base + 0x24, 0);
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, 0x280u32)
    );
    let accumulator = if block != 0 {
        e.call(ACCUMULATOR_CONSTRUCT, &args![block, 0x64u32, 1u32, 1u32])
            .u32()
    } else {
        0
    };
    pointer_set(e, base + 0x28, accumulator);
    this
}

// Typed from 00640670
/// `Sun`'s scalar deleting destructor: the destructor, then `operator delete` when `flags &
/// 1`. Answers `this`.
pub fn sun_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0064_06a0, sun_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 006406a0
/// `Sun`'s destructor: the vtable, the root and five pointers assigned 0, the pick deleted
/// (with 1) when there is one, the accumulator assigned 0, the six `NiPointer` destructors,
/// then `SkyObject::~SkyObject`.
pub fn sun_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SUN_VTABLE);
    for offset in [4u32, 8, 0xc, 0x10, 0x14, 0x1c] {
        pointer_set(e, base + offset, 0);
    }
    let pick = e.mem.u32(base + 0x18);
    if pick != 0 {
        typed_call!(
            FAMILY,
            0x0064_07e0,
            pick_deleting_destructor(e, Ptr::new(pick), 1)
        );
    }
    pointer_set(e, base + 0x28, 0);
    for offset in [0x28u32, 0x1c, 0x14, 0x10, 0xc, 8] {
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

// Typed from 006407e0
/// `NiPick`'s scalar deleting destructor as compiled here: `NiPick::~NiPick`, then
/// `operator delete` when `flags & 1`. Answers `this`.
pub fn pick_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(PICK_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00642680
/// 1 when flag 4 of the sky's `uiFlags` (`+0x118`) is set, else 0.
pub fn sky_flag_4(e: &mut Engine, sky: u32) -> u32 {
    u32::from(e.mem.u32(sky + 0x118) & 4 != 0)
}

// Typed from 006427c0
/// Inside a scope timer: the accumulator's `float` rounded to a `float`, 0 without an
/// accumulator.
pub fn accumulator_float(e: &mut Engine, this: Ptr) -> f32 {
    let timer = e.mem.alloc(8);
    typed_call!(
        scene::FAMILY,
        0x0040_4eb0,
        scene::helpers::scope_enter(
            e,
            Ptr::new(timer),
            0x21u32,
            1u8,
            SUN_SOURCE_FILE_NAME,
            0x235u32
        )
    );
    let accumulator = pointer_get(e, this.addr() + 0x28);
    let value = if accumulator != 0 {
        engine_core::x87::x87_store32(e.call(ACCUMULATOR_FLOAT, &args![accumulator]).f64())
    } else {
        0.0f32.to_bits()
    };
    typed_call!(
        scene::FAMILY,
        0x0040_4ee0,
        scene::helpers::scope_leave(e, Ptr::new(timer))
    );
    e.mem.free(timer);
    f32::from_bits(value)
}

/// The sun's two size settings, read through `00403e20`.
const SUN_BASE_SIZE_SETTING: u32 = 0x011c_ce7c;
const SUN_GLARE_SIZE_SETTING: u32 = 0x011c_ce50;
const SETTING_FLOAT_VALUE: u32 = 0x0040_3e20;
/// `-1.0` (`double`, `0101a6b0`) and the point the normals are copied from (`011f426c`).
const MINUS_ONE: u32 = 0x0101_a6b0;
const QUAD_NORMAL: u32 = 0x011f_426c;
/// The triangle lists' allocation (`00aa1070`).
const NI_ALLOC_BUFFER: u32 = 0x00aa_1070;
/// `NiTriShape::NiTriShape` (`00a74410`), the billboard node's constructor and mode setter
/// (`0051cf00`, `0051d000`) and `NiDirectionalLight`'s constructor (`00a75c20`).
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
const BILLBOARD_CONSTRUCT: u32 = 0x0051_cf00;
const BILLBOARD_SET_MODE: u32 = 0x0051_d000;
const LIGHT_CONSTRUCT: u32 = 0x00a7_5c20;
/// A node's scale and translation setters (`00440490`, `00440460`).
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
/// The light's setters: dimmer (`0050dd20`), the two colours (`004bc280`, `004bc2e0`),
/// the third colour (`0050dd50`) and the rotation (`0043fa80`).
const LIGHT_SET_DIMMER: u32 = 0x0050_dd20;
const LIGHT_SET_COLOR_A: u32 = 0x004b_c280;
const LIGHT_SET_COLOR_B: u32 = 0x004b_c2e0;
const LIGHT_SET_COLOR_C: u32 = 0x0050_dd50;
const LIGHT_SET_ROTATE: u32 = 0x0043_fa80;
/// The `NiColor` the light's colours start as (`011a9b7c`).
const LIGHT_COLOR: u32 = 0x011a_9b7c;
/// `BSShaderData`'s constructor and convert (`00baf3c0`, `00bb0180`); the local is 0xb8
/// bytes.
const SHADER_DATA_CONSTRUCT: u32 = 0x00ba_f3c0;
const SHADER_DATA_CONVERT: u32 = 0x00bb_0180;
/// `NiPick`'s constructor (`00e98f20`) and the four setters `Initialize` calls with 1
/// (`00537e90`, `00403550`, `00632d20`, `00458b30`).
const PICK_CONSTRUCT: u32 = 0x00e9_8f20;
const PICK_SET_A: u32 = 0x0053_7e90;
const PICK_SET_B: u32 = 0x0040_3550;
const PICK_SET_C: u32 = 0x0063_2d20;
const PICK_SET_D: u32 = 0x0045_8b30;
/// The vector constructor and the element constructors it is given (`006815c0` points and
/// texture coordinates, `004a7800` colours), the `NiPoint3`/`NiColor` and `NiPoint2` value
/// constructors and the `NiColorA` one.
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const ELEMENT_CONSTRUCT_POINT: u32 = 0x0068_15c0;
const ELEMENT_CONSTRUCT_COLOR: u32 = 0x004a_7800;
const POINT3_CONSTRUCT: u32 = 0x0041_6870;
const POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const COLOR_A_CONSTRUCT: u32 = 0x0041_4430;

/// One coordinate `Initialize` pushes: 0, a setting's value, or the value times -1.
#[derive(Clone, Copy)]
enum Coordinate {
    Zero,
    Size(u32),
    MinusSize(u32),
}

/// The value of a setting through `00403e20`.
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(value)
}

/// A coordinate's pushed word, its setting read through `00403e20` as the code does.
fn coordinate(e: &mut Engine, which: Coordinate) -> u32 {
    match which {
        Coordinate::Zero => 0.0f32.to_bits(),
        Coordinate::Size(setting) => {
            let value = setting_value(e, setting);
            x87_quiet_bits(value)
        }
        Coordinate::MinusSize(setting) => {
            let value = setting_value(e, setting);
            let minus_one = e.global::<f64>(MINUS_ONE);
            x87_quiet_bits(x87_store32(x87_mul(x87_m32(value), minus_one)))
        }
    }
}

/// An array of four elements of `size` bytes from `operator new` and the vector
/// constructor (0 when the allocation fails).
fn new_array(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, size * 4)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0040_1050,
        dispatch::math::construct_array(e, block, size, 4, constructor)
    );
    block
}

/// Four quad corners of `setting`'s size, each built through `00416870` from its
/// coordinates in push order (z, y, x) and copied into the array.
fn quad_points(e: &mut Engine, setting: u32) -> u32 {
    use Coordinate::{MinusSize, Size, Zero};
    let points = new_array(e, 0xc, ELEMENT_CONSTRUCT_POINT);
    let corners = [
        [Zero, Size(setting), MinusSize(setting)],
        [Zero, MinusSize(setting), MinusSize(setting)],
        [Zero, Size(setting), Size(setting)],
        [Zero, MinusSize(setting), Size(setting)],
    ];
    for (index, corner) in corners.into_iter().enumerate() {
        let z = coordinate(e, corner[0]);
        let y = coordinate(e, corner[1]);
        let x = coordinate(e, corner[2]);
        e.with_stack(12, |e, local| {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local, x, y, z)
            );
            for word in 0..3 {
                let value = e.mem.u32(made + 4 * word);
                e.mem.set_u32(points + 0xc * index as u32 + 4 * word, value);
            }
        });
    }
    points
}

/// Four normals, each the three words at `011f426c`.
fn quad_normals(e: &mut Engine) -> u32 {
    let normals = new_array(e, 0xc, ELEMENT_CONSTRUCT_POINT);
    for index in 0..4u32 {
        for word in 0..3 {
            let value = e.mem.u32(QUAD_NORMAL + 4 * word);
            e.mem.set_u32(normals + 0xc * index + 4 * word, value);
        }
    }
    normals
}

/// Four colours, each the four words of `color`.
fn quad_colors(e: &mut Engine, color: u32) -> u32 {
    let colors = new_array(e, 0x10, ELEMENT_CONSTRUCT_COLOR);
    for index in 0..4u32 {
        for word in 0..4 {
            let value = e.mem.u32(color + 4 * word);
            e.mem.set_u32(colors + 0x10 * index + 4 * word, value);
        }
    }
    colors
}

/// Four texture coordinates (0,0), (0,1), (1,0), (1,1), each through `00452dc0`.
fn quad_texture_coordinates(e: &mut Engine) -> u32 {
    let coordinates = new_array(e, 8, ELEMENT_CONSTRUCT_POINT);
    let (zero, one) = (0.0f32.to_bits(), 1.0f32.to_bits());
    for (index, (u, v)) in [(zero, zero), (zero, one), (one, zero), (one, one)]
        .into_iter()
        .enumerate()
    {
        e.with_stack(8, |e, local| {
            let made = typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, local, f32::from_bits(u), f32::from_bits(v))
            );
            for word in 0..2 {
                let value = e.mem.u32(made.addr() + 4 * word);
                e.mem
                    .set_u32(coordinates + 8 * index as u32 + 4 * word, value);
            }
        });
    }
    coordinates
}

/// The two triangles (0, 1, 2) and (2, 1, 3) in a 12-byte `00aa1070` block.
fn quad_triangles(e: &mut Engine) -> u32 {
    let triangles = e.call(NI_ALLOC_BUFFER, &args![0xcu32]).u32();
    for (index, value) in [0u16, 1, 2, 2, 1, 3].into_iter().enumerate() {
        e.mem.set_u16(triangles + 2 * index as u32, value);
    }
    triangles
}

/// A quad shape (`NiTriShape`, 0xc4 bytes; 0 when the allocation fails).
fn quad_shape(e: &mut Engine, arrays: [u32; 5]) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xc4u32));
    if block == 0 {
        return 0;
    }
    let [points, normals, colors, coordinates, triangles] = arrays;
    e.call(
        TRI_SHAPE_CONSTRUCT,
        &args![
            block,
            4u32,
            points,
            normals,
            colors,
            coordinates,
            1u32,
            0u32,
            2u32,
            triangles
        ],
    )
    .u32()
}

/// A billboard node (0xb4 bytes; 0 when the allocation fails).
fn billboard(e: &mut Engine) -> u32 {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xb4u32));
    if block == 0 {
        return 0;
    }
    e.call(BILLBOARD_CONSTRUCT, &args![block]).u32()
}

// Typed from 00640810
/// `Sun::Initialize`: `SkyObject::Initialize`; two quads (corners `(-s, s, 0)`,
/// `(-s, -s, 0)`, `(s, s, 0)`, `(s, -s, 0)` of the base and glare size settings, normals from
/// `011f426c`, colour `(1, 0, 0, 1)`, texture coordinates (0,0), (0,1), (1,0), (1,1),
/// triangles 0 1 2 / 2 1 3) as `spSunBase` and `spSunGlare`, each with flag 1 and in a
/// billboard node (mode 2, flag 1) as `spSunBaseNode` and `spSunGlareNode`; the glare node
/// takes the glare scale; the base node is attached to the root. A directional light
/// (dimmer 1, colours from `011a9b7c`) as `spLight`, attached to the root. A pick
/// (`NiPick(0, 8)`, 0x34 bytes) as `pSunGlarePick` with its four setters at 1. Then a local
/// `BSShaderData` with lighting kind 6 converts both quads (bit 0: the shader property), sky
/// type 0 for the base and 1 for the glare.
pub fn sun_initialize(e: &mut Engine, this: Ptr, parent: u32) {
    let base = this.addr();
    e.call(0x0063_f940, &args![base, parent]);
    let base_points = quad_points(e, SUN_BASE_SIZE_SETTING);
    let base_normals = quad_normals(e);
    let glare_points = quad_points(e, SUN_GLARE_SIZE_SETTING);
    let glare_normals = quad_normals(e);
    let color = e.mem.alloc(16);
    let (zero, one) = (0.0f32.to_bits(), 1.0f32.to_bits());
    e.call(COLOR_A_CONSTRUCT, &args![color, one, zero, zero, one]);
    let base_colors = quad_colors(e, color);
    let glare_colors = quad_colors(e, color);
    e.mem.free(color);
    let base_coordinates = quad_texture_coordinates(e);
    let glare_coordinates = quad_texture_coordinates(e);
    let base_triangles = quad_triangles(e);
    let glare_triangles = quad_triangles(e);

    let shape = quad_shape(
        e,
        [
            base_points,
            base_normals,
            base_colors,
            base_coordinates,
            base_triangles,
        ],
    );
    pointer_set(e, base + 0x10, shape);
    let shape = pointer_get(e, base + 0x10);
    e.call(0x0049_02f0, &args![shape, 1u32]);
    let node = billboard(e);
    pointer_set(e, base + 8, node);
    let node = pointer_get(e, base + 8);
    e.call(0x0049_02f0, &args![node, 1u32]);
    let node = pointer_get(e, base + 8);
    e.call(BILLBOARD_SET_MODE, &args![node, 2u32]);
    let node = pointer_get(e, base + 8);
    let shape = pointer_get(e, base + 0x10);
    e.vcall(node, 0xdc, &args![shape, 1u32]);

    let shape = quad_shape(
        e,
        [
            glare_points,
            glare_normals,
            glare_colors,
            glare_coordinates,
            glare_triangles,
        ],
    );
    pointer_set(e, base + 0x14, shape);
    let shape = pointer_get(e, base + 0x14);
    e.call(0x0049_02f0, &args![shape, 1u32]);
    let node = billboard(e);
    pointer_set(e, base + 0xc, node);
    let node = pointer_get(e, base + 0xc);
    e.call(0x0049_02f0, &args![node, 1u32]);
    let node = pointer_get(e, base + 0xc);
    e.call(BILLBOARD_SET_MODE, &args![node, 2u32]);
    let scale = x87_quiet_bits(e.mem.u32(base + 0x20));
    let node = pointer_get(e, base + 0xc);
    e.call(NODE_SET_SCALE, &args![node, scale]);
    let node = pointer_get(e, base + 0xc);
    let shape = pointer_get(e, base + 0x14);
    e.vcall(node, 0xdc, &args![shape, 1u32]);

    let root = pointer_get(e, base + 4);
    let node = pointer_get(e, base + 8);
    e.vcall(root, 0xdc, &args![node, 1u32]);

    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xfcu32));
    let light = if block != 0 {
        e.call(LIGHT_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    pointer_set(e, base + 0x1c, light);
    let light = pointer_get(e, base + 0x1c);
    e.call(LIGHT_SET_DIMMER, &args![light, one]);
    let light = pointer_get(e, base + 0x1c);
    e.call(LIGHT_SET_COLOR_A, &args![light, LIGHT_COLOR]);
    let light = pointer_get(e, base + 0x1c);
    e.call(LIGHT_SET_COLOR_B, &args![light, LIGHT_COLOR]);
    let root = pointer_get(e, base + 4);
    let light = pointer_get(e, base + 0x1c);
    e.vcall(root, 0xdc, &args![light, 1u32]);

    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x34u32)
    )
    .addr();
    let pick = if block != 0 {
        e.call(PICK_CONSTRUCT, &args![block, 0u32, 8u32]).u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0x18, pick);
    for setter in [PICK_SET_A, PICK_SET_B, PICK_SET_C, PICK_SET_D] {
        let pick = e.mem.u32(base + 0x18);
        e.call(setter, &args![pick, 1u32]);
    }

    e.with_stack(0xb8, |e, data| {
        let data = data.addr();
        e.call(SHADER_DATA_CONSTRUCT, &args![data]);
        e.mem.set_u32(data, 6);
        e.mem.set_u32(data + 0x90, 0);
        let shape = pointer_get(e, base + 0x10);
        e.call(SHADER_DATA_CONVERT, &args![data, shape, 1u32]);
        e.mem.set_u32(data + 0x90, 1);
        let shape = pointer_get(e, base + 0x14);
        e.call(SHADER_DATA_CONVERT, &args![data, shape, 1u32]);
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_04f0, sun_construct(Ptr) -> Ptr),
        entry!(0x0064_0670, sun_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0064_06a0, sun_destructor(Ptr)),
        entry!(0x0064_07e0, pick_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0064_0810, sun_initialize(Ptr, u32)),
        entry!(0x0064_2680, sky_flag_4(u32) -> u32),
        entry!(0x0064_27c0, accumulator_float(Ptr) -> f32),
    ]
}
