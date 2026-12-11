//! `Moon`: the two quads (the moon and its shadow), their phase textures and the angles
//! they fade between.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Moon;
use super::{pointer_get, pointer_set, FAMILY};
use crate::{ai, animation, dispatch, draw, draw_f, game_update, multibound, pathing, scene};

/// `Moon`'s vtable (`0104ed28`).
const MOON_VTABLE: u32 = 0x0104_ed28;
/// `operator new` (`00401000`) and `vector constructor iterator` (`00401050`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
/// `BSStringT<char>`: constructor (`004037b0`), destructor (`004037d0`) and the formatted
/// write (`00406f60`, `cdecl`); the `eh vector` iterators (`00ec782f`, `00ec5fce`).
const BS_STRING_CONSTRUCTOR: u32 = 0x0040_37b0;
const BS_STRING_DESTRUCTOR: u32 = 0x0040_37d0;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
/// The allocation scope `00404eb0`/`00404ee0`.
const SCOPE_OPEN: u32 = 0x0040_4eb0;
const SCOPE_CLOSE: u32 = 0x0040_4ee0;
/// The source file name the allocation scope opens with (`0104ece4`).
const SOURCE_FILE: u32 = 0x0104_ece4;
/// The format of the phase texture names (`0104eccc`).
const TEXTURE_FORMAT: u32 = 0x0104_eccc;
/// The texture slot (offset in `Moon`) and the phase name the constructor writes into it,
/// in the code's order; the slot at +0x38 is not written.
const PHASE_NAMES: [(u32, u32); 7] = [
    (0x30, 0x0104_ecc4),
    (0x40, 0x0104_ecbc),
    (0x28, 0x0104_ecb0),
    (0x48, 0x0104_eca4),
    (0x20, 0x0104_ec98),
    (0x50, 0x0104_ec8c),
    (0x18, 0x0104_ec84),
];
/// `FLT_MAX` (`01016970`, a `float`): no position update yet.
const NO_UPDATE: u32 = 0x0101_6970;
/// The element constructors: `NiPoint3`/`NiPoint2` (`006815c0`) and `NiColorA`
/// (`004a7800`); the value constructors: `NiPoint3` (`00416870`), `NiPoint2`
/// (`00452dc0`) and `NiColorA` (`00414430`).
const POINT_ELEMENT_CONSTRUCTOR: u32 = 0x0068_15c0;
const COLOR_ELEMENT_CONSTRUCTOR: u32 = 0x004a_7800;
const POINT3_CONSTRUCTOR: u32 = 0x0041_6870;
const POINT2_CONSTRUCTOR: u32 = 0x0045_2dc0;
const COLOR_A_CONSTRUCTOR: u32 = 0x0041_4430;
/// `-1.0` (`double`, `0101a6b0`).
const MINUS_ONE: u32 = 0x0101_a6b0;
/// Gamebryo's allocations (`00aa13e0` objects, `00aa1070` buffers).
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
/// `NiTriShape::NiTriShape` (`00a74410`, nine words) and the `NiNode` constructor
/// (`00a5ecb0`).
const NI_TRI_SHAPE_CONSTRUCTOR: u32 = 0x00a7_4410;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
/// The node call the meshes and nodes are given 1 with (`004902f0`).
const NODE_SET_FLAG: u32 = 0x0049_02f0;
/// The alpha property: its constructor (`004391c0`, 0x1C bytes) and setters
/// (`0049ed90` with 1, `00439340` with 6, `00439390` with 0).
const ALPHA_PROPERTY_CONSTRUCTOR: u32 = 0x0043_91c0;
const ALPHA_SET_ONE: u32 = 0x0049_ed90;
const ALPHA_SET_BLEND: u32 = 0x0043_9340;
const ALPHA_SET_TEST: u32 = 0x0043_9390;
/// `NiAVObject::AttachProperty` (`00439410`) and `GetProperty` (`00a59d30`).
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const GET_PROPERTY: u32 = 0x00a5_9d30;
/// `BSShaderData::BSShaderData` (`00baf3c0`) and `BSShaderData::Convert`
/// (`00bb0180`, two words); the block is 0xB8 bytes.
const SHADER_DATA_CONSTRUCTOR: u32 = 0x00ba_f3c0;
const SHADER_DATA_CONVERT: u32 = 0x00bb_0180;
/// `BSShaderManager::GetTexture` (`00b55840`) and the texture's hand-over to the property
/// (`006348e0`).
const GET_TEXTURE: u32 = 0x00b5_5840;
/// The shadow moon texture's name (`0104ed3c`).
const MOON_SHADOW_TEXTURE: u32 = 0x0104_ed3c;
/// `NiMatrix3::MakeXRotation` (`00524ac0`), the second rotation (`004a0c90`), the
/// translation (`004bc1f0`, three floats), the rotation set (`0043fa80`) and the matrix
/// product (`0043f8d0`).
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MAKE_SECOND_ROTATION: u32 = 0x004a_0c90;
const SET_TRANSLATE: u32 = 0x004b_c1f0;
const SET_ROTATE: u32 = 0x0043_fa80;
/// `BSShaderManager::PrepareObject` (`00b57e30`, cdecl).
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
/// The initial rotation (`01016b78`, `-pi/2`) and height (`010231a0`, 512) of the meshes.
const INITIAL_ROTATION: u32 = 0x0101_6b78;
const MESH_HEIGHT: u32 = 0x0102_31a0;
/// The child attach slot of a node (`+0xDC`), its detach slot (`+0xE8`) and a node's
/// parent (`009611e0`).
const ATTACH_CHILD_SLOT: u32 = 0xdc;
const DETACH_CHILD_SLOT: u32 = 0xe8;
/// `180.0`, `FLT_MAX`, `90.0`, `24.0`, `60.0`, `360.0`, `pi/180` and `0.0` (memory
/// constants the code reads).
const HALF_TURN: u32 = 0x0104_ed58;
const NO_UPDATE_DOUBLE: u32 = 0x0102_31b0;
const START_POSITION: u32 = 0x0102_49d8;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const SPEED_SCALE: u32 = 0x0101_2638;
const FULL_TURN: u32 = 0x0103_c348;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const ZERO: u32 = 0x0101_2060;
/// The calls of `Update`: whether the days passed changed (`0047c850` on the word
/// `011de45c`), the days passed (`00867de0` on the calendar `011de7b8`), the sky's hour
/// (`00966a20`), the sky's object (`0059bb30`) and its value (`0084d030`), the
/// combination of the shadow fade with it (`0040ebd0`, cdecl), the visibility test
/// (`006366b0`), the hide flag (`00450f90`), the property's type (`00441110`) and the
/// sky's colour (`005a8080`); the moon phase index (`011cca80`).
const DAYS_CHANGED_OWNER: u32 = 0x011d_e45c;
const CALENDAR: u32 = 0x011d_e7b8;
const DAYS_PASSED: u32 = 0x0086_7de0;
const SKY_HOUR: u32 = 0x0096_6a20;
const SKY_OBJECT: u32 = 0x0059_bb30;
const SKY_OBJECT_VALUE: u32 = 0x0084_d030;
const PHASE_INDEX: u32 = 0x011c_ca80;

// Typed from 00634a70
/// `Moon::Moon`: the `SkyObject` constructor, the vtable, the node and mesh pointers and
/// the eight texture names constructed, seven of them written as
/// the format names them (inside the allocation scope); the angles,
/// speed, height offset and size taken from the arguments, the position 0 and the last
/// update `FLT_MAX`, the pointers emptied and the texture update off. Returns `this`.
#[allow(clippy::too_many_arguments)] // The exe's constructor signature: eight words on the stack.
pub fn moon_constructor(
    e: &mut Engine,
    this: Ptr,
    prefix: Ptr,
    fade_start: f32,
    fade_end: f32,
    shadow_early_fade: f32,
    speed: f32,
    z_offset: f32,
    size: u32,
) -> Ptr {
    let t = this.addr();
    e.call(0x0063_f830, &args![this]);
    e.mem.set_u32(t, MOON_VTABLE);
    for offset in [0x08u32, 0x0c, 0x10, 0x14] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(t + offset), Ptr::new(0))
        );
    }
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            t + 0x18,
            8u32,
            8u32,
            BS_STRING_CONSTRUCTOR,
            BS_STRING_DESTRUCTOR
        ],
    );
    e.with_stack(0x10, |e, scope| {
        e.call(
            SCOPE_OPEN,
            &args![scope, 0x21u32, 1u32, SOURCE_FILE, 0x32u32],
        );
        // Seam (JIP LN NVSE's SetMoonTexture): an answer means JIP set the eight texture
        // names itself, in place of the seven formatted ones.
        let jip_named = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0063_4b30, &[t]).is_some();
        if !jip_named {
            for (offset, phase) in PHASE_NAMES {
                e.call(
                    BS_STRING_FORMAT,
                    &args![t + offset, TEXTURE_FORMAT, prefix, phase],
                );
            }
        }
        let this_typed = this.cast::<Moon>();
        e.set(
            this_typed,
            Moon::fAngleFadeStart,
            x87_quiet_bits(fade_start.to_bits()),
        );
        e.set(
            this_typed,
            Moon::fAngleFadeEnd,
            x87_quiet_bits(fade_end.to_bits()),
        );
        e.set(
            this_typed,
            Moon::fAngleShadowEarlyFade,
            x87_quiet_bits(shadow_early_fade.to_bits()),
        );
        e.set(this_typed, Moon::fSpeed, x87_quiet_bits(speed.to_bits()));
        e.set(
            this_typed,
            Moon::fZOffset,
            x87_quiet_bits(z_offset.to_bits()),
        );
        e.set(this_typed, Moon::iSize, size);
        e.set(this_typed, Moon::fPos, 0.0f32.to_bits());
        let no_update = x87_quiet_bits(e.global::<u32>(NO_UPDATE));
        e.set(this_typed, Moon::fLastPosUpdate, no_update);
        for offset in [0x08u32, 0x0c, 0x10, 0x14] {
            pointer_set(e, t + offset, 0);
        }
        e.set(this_typed, Moon::eUpdateMoonTexture, 0);
        e.call(SCOPE_CLOSE, &args![scope]);
    });
    this
}

// Typed from 00634cb0
/// `Moon`'s scalar deleting destructor: the destructor and `operator delete` when
/// `flags & 1`. Returns `this`.
pub fn moon_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0063_4ce0, moon_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00634ce0
/// `Moon::~Moon`: drops the meshes and nodes, detaches the root from its parent (the
/// parent's slot `+0xE8`) when it has one, drops the root, destroys the texture names and
/// the pointers and runs the `SkyObject` destructor.
pub fn moon_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, MOON_VTABLE);
    for offset in [0x14u32, 0x10, 0x0c, 0x08] {
        pointer_set(e, t + offset, 0);
    }
    let root = pointer_get(e, t + 4);
    if typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, Ptr::new(root))
    ) != 0
    {
        let root = pointer_get(e, t + 4);
        let parent = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(root))
        );
        let root = pointer_get(e, t + 4);
        e.vcall(parent, DETACH_CHILD_SLOT, &args![root]);
    }
    pointer_set(e, t + 4, 0);
    e.call(
        VECTOR_DESTRUCTOR_ITERATOR,
        &args![t + 0x18, 8u32, 8u32, BS_STRING_DESTRUCTOR],
    );
    for offset in [0x14u32, 0x10, 0x0c, 0x08] {
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(t + offset))
        );
    }
    typed_call!(
        FAMILY,
        0x0063_f8d0,
        super::skyobject::sky_object_destructor(e, this)
    );
}

/// `new T[count]` of `size`-byte elements constructed by `constructor` (null when the
/// allocation fails).
fn new_array(e: &mut Engine, size: u32, count: u32, constructor: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![size * count]).u32();
    if block == 0 {
        return 0;
    }
    e.call(VECTOR_CONSTRUCTOR, &args![block, size, count, constructor]);
    block
}

/// A value built by `constructor` (`count` words) in a stack temporary and copied out of
/// the pointer the constructor answers.
#[allow(clippy::cast_possible_truncation)] // The exe indexes with 32-bit words; the value is a few words.
fn build_value(e: &mut Engine, constructor: u32, words: &[u32]) -> Vec<u32> {
    e.with_stack(0x10, |e, value| {
        let mut call = vec![value.addr()];
        call.extend_from_slice(words);
        let at = e.call(constructor, &call).u32();
        (0..words.len() as u32)
            .map(|i| e.mem.u32(at + 4 * i))
            .collect()
    })
}

/// Writes the words to `address`.
#[allow(clippy::cast_possible_truncation)] // The exe indexes with 32-bit words; the value is a few words.
fn put_words(e: &mut Engine, address: u32, words: &[u32]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(address.wrapping_add(4 * i as u32), *word);
    }
}

/// The quad's corners `(-s, s), (-s, -s), (s, s), (s, -s)` (the moon's size `s`) as
/// `NiPoint3` temporaries copied into `vertices`.
#[allow(clippy::cast_possible_truncation)] // The exe indexes with 32-bit words; four corners.
fn put_quad(e: &mut Engine, this: Ptr, vertices: u32) {
    let corners = [(-1i32, 1i32), (-1, -1), (1, 1), (1, -1)];
    for (i, (x_sign, y_sign)) in corners.iter().enumerate() {
        let coordinate = |e: &mut Engine, sign: i32| {
            let size = f64::from(e.get(this.cast::<Moon>(), Moon::iSize));
            if sign < 0 {
                let negated = x87_store32(x87_mul(size, e.global::<f64>(MINUS_ONE)));
                x87_quiet_bits(negated)
            } else {
                x87_store32(size)
            }
        };
        let y = coordinate(e, *y_sign);
        let x = coordinate(e, *x_sign);
        let point = build_value(e, POINT3_CONSTRUCTOR, &[x, y, 0.0f32.to_bits()]);
        put_words(e, vertices.wrapping_add(12 * i as u32), &point);
    }
}

/// The texture coordinates `(0,0) (0,1) (1,0) (1,1)` copied into `uvs`.
#[allow(clippy::cast_possible_truncation)] // The exe indexes with 32-bit words; four coordinates.
fn put_uvs(e: &mut Engine, uvs: u32) {
    let corners = [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
    for (i, (u, v)) in corners.iter().enumerate() {
        let point = build_value(e, POINT2_CONSTRUCTOR, &[u.to_bits(), v.to_bits()]);
        put_words(e, uvs.wrapping_add(8 * i as u32), &point);
    }
}

/// A new `NiTriShape` (0xC4 bytes, null when the allocation fails) of the quad.
fn new_quad_shape(
    e: &mut Engine,
    vertices: u32,
    normals: u32,
    colors: u32,
    uvs: u32,
    triangles: u32,
) -> u32 {
    let block = e.call(NI_NEW, &args![0xc4u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(
        NI_TRI_SHAPE_CONSTRUCTOR,
        &args![block, 4u32, vertices, normals, colors, uvs, 1u32, 0u32, 2u32, triangles],
    )
    .u32()
}

/// A new `NiNode` (0xAC bytes, null when the allocation fails).
fn new_node(e: &mut Engine) -> u32 {
    let block = e.call(NI_NEW, &args![0xacu32]).u32();
    if block == 0 {
        0
    } else {
        e.call(NI_NODE_CONSTRUCTOR, &args![block, 0u32]).u32()
    }
}

/// The texture `load_texture` loads: a fixed name, or the string held in a `BSStringT`
/// slot (read when the name is needed).
enum TextureName {
    Fixed(u32),
    Slot(u32),
}

/// Gives the mesh at `mesh_slot` the texture `name` (through its texturing property,
/// type 3), sets its flag `0x20` when there is one, and stores `status` as the texture
/// update state.
fn load_texture(e: &mut Engine, this: Ptr, mesh_slot: u32, name: TextureName, status: u32) {
    let mesh = pointer_get(e, this.addr() + mesh_slot);
    let property = e.call(GET_PROPERTY, &args![mesh, 3u32]).u32();
    e.with_stack(4, |e, texture| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, texture, Ptr::new(0))
        );
        let name = match name {
            TextureName::Fixed(name) => name,
            TextureName::Slot(slot) => pointer_get(e, slot),
        };
        e.call(GET_TEXTURE, &args![name, 1u32, texture.addr(), 1u32, 0u32]);
        let loaded = pointer_get(e, texture.addr());
        if loaded != 0 {
            typed_call!(
                FAMILY,
                0x0063_48e0,
                super::clouds::base_map_assign(e, Ptr::new(property), loaded)
            );
        }
        let mesh = pointer_get(e, this.addr() + mesh_slot);
        typed_call!(
            FAMILY,
            0x0063_5fe0,
            moon_set_object_flag(e, Ptr::new(mesh), u8::from(loaded != 0))
        );
        e.set(this.cast::<Moon>(), Moon::eUpdateMoonTexture, status);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, texture)
        );
    });
}

// Typed from 00634e20
/// `Moon::Initialize`: `SkyObject::Initialize` with `root`, then (inside the allocation
/// scope) builds the moon and shadow quads: vertex corners `(+-size, +-size, 0)`,
/// uninitialized normals, colours `(1, 0, 0, 1)`, texture coordinates
/// `(0,0) (0,1) (1,0) (1,1)` and triangles `0 1 2 2 1 3`, each an `NiTriShape` given
/// `004902f0(1)`; the moon mesh gets a new alpha property (`0049ed90(1)`, `00439340(6)`,
/// `00439390(0)`, `00636000(1)`), both meshes are converted with shader data 6 and 7;
/// when the sky's mode is 3 or 2 the shadow takes the moon shadow texture and the
/// texture update state becomes 2. Then two new nodes hold the meshes and hang under the
/// root, the meshes are rotated by the angle at `01016b78` about the first axis and raised
/// to the height at `010231a0`, and the root is prepared for the shaders. The second word
/// is not read.
pub fn moon_initialize(e: &mut Engine, this: Ptr, root: Ptr, _unused_2: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, scope| {
        e.call(
            SCOPE_OPEN,
            &args![scope, 0x21u32, 1u32, SOURCE_FILE, 0x66u32],
        );
        typed_call!(
            FAMILY,
            0x0063_f940,
            super::skyobject::sky_object_initialize(e, this, root.addr())
        );
        let normals = new_array(e, 0x0c, 4, POINT_ELEMENT_CONSTRUCTOR);
        let vertices = new_array(e, 0x0c, 4, POINT_ELEMENT_CONSTRUCTOR);
        let shadow_normals = new_array(e, 0x0c, 4, POINT_ELEMENT_CONSTRUCTOR);
        let shadow_vertices = new_array(e, 0x0c, 4, POINT_ELEMENT_CONSTRUCTOR);
        put_quad(e, this, vertices);
        put_quad(e, this, shadow_vertices);
        let uvs = new_array(e, 8, 4, POINT_ELEMENT_CONSTRUCTOR);
        let shadow_uvs = new_array(e, 8, 4, POINT_ELEMENT_CONSTRUCTOR);
        put_uvs(e, uvs);
        put_uvs(e, shadow_uvs);
        let colors = new_array(e, 0x10, 4, COLOR_ELEMENT_CONSTRUCTOR);
        let shadow_colors = new_array(e, 0x10, 4, COLOR_ELEMENT_CONSTRUCTOR);
        let one = 1.0f32.to_bits();
        let red = e.with_stack(0x10, |e, color| {
            e.call(
                COLOR_A_CONSTRUCTOR,
                &args![color.addr(), one, 0u32, 0u32, one],
            );
            (0..4)
                .map(|i| e.mem.u32(color.addr() + 4 * i))
                .collect::<Vec<_>>()
        });
        for array in [colors, shadow_colors] {
            for i in 0..4u32 {
                put_words(e, array.wrapping_add(0x10 * i), &red);
            }
        }
        let triangles = e.call(NI_ALLOC, &args![0x0cu32]).u32();
        let shadow_triangles = e.call(NI_ALLOC, &args![0x0cu32]).u32();
        let indices = [0u16, 1, 2, 2, 1, 3];
        for list in [triangles, shadow_triangles] {
            for i in 0..6u32 {
                e.mem.set_u16(list.wrapping_add(2 * i), indices[i as usize]);
            }
        }
        let shape = new_quad_shape(e, vertices, normals, colors, uvs, triangles);
        pointer_set(e, t + 0x10, shape);
        let mesh = pointer_get(e, t + 0x10);
        e.call(NODE_SET_FLAG, &args![mesh, 1u32]);
        let shape = new_quad_shape(
            e,
            shadow_vertices,
            shadow_normals,
            shadow_colors,
            shadow_uvs,
            shadow_triangles,
        );
        pointer_set(e, t + 0x14, shape);
        let mesh = pointer_get(e, t + 0x14);
        e.call(NODE_SET_FLAG, &args![mesh, 1u32]);

        // The moon mesh's alpha property, held in a local `NiPointer`.
        let block = e.call(NI_NEW, &args![0x1cu32]).u32();
        let alpha = if block == 0 {
            0
        } else {
            e.call(ALPHA_PROPERTY_CONSTRUCTOR, &args![block]).u32()
        };
        e.with_stack(4, |e, held| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, held, Ptr::new(alpha))
            );
            let property = pointer_get(e, held.addr());
            e.call(ALPHA_SET_ONE, &args![property, 1u32]);
            let property = pointer_get(e, held.addr());
            e.call(ALPHA_SET_BLEND, &args![property, 6u32]);
            let property = pointer_get(e, held.addr());
            e.call(ALPHA_SET_TEST, &args![property, 0u32]);
            let property = pointer_get(e, held.addr());
            typed_call!(
                FAMILY,
                0x0063_6000,
                moon_set_property_flag(e, Ptr::new(property), 1)
            );
            let property = pointer_get(e, held.addr());
            let mesh = pointer_get(e, t + 0x10);
            e.call(ATTACH_PROPERTY, &args![mesh, property]);
            pointer_set(e, held.addr(), 0);
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, held)
            );
        });

        e.with_stack(0xb8, |e, data| {
            e.call(SHADER_DATA_CONSTRUCTOR, &args![data.addr()]);
            e.mem.set_u32(data.addr(), 6);
            e.mem.set_u32(data.addr() + 0x90, 6);
            let mesh = pointer_get(e, t + 0x10);
            e.call(SHADER_DATA_CONVERT, &args![data.addr(), mesh, 1u32]);
            e.mem.set_u32(data.addr() + 0x90, 7);
            let mesh = pointer_get(e, t + 0x14);
            e.call(SHADER_DATA_CONVERT, &args![data.addr(), mesh, 1u32]);
        });

        let sky = typed_call!(
            game_update::FAMILY,
            0x0046_dd00,
            game_update::cell_frame::sky_instance(e)
        );
        let mut shadowed = typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, Ptr::new(sky))
        ) == 3;
        if !shadowed {
            let sky = typed_call!(
                game_update::FAMILY,
                0x0046_dd00,
                game_update::cell_frame::sky_instance(e)
            );
            shadowed = typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, Ptr::new(sky))
            ) == 2;
        }
        if shadowed {
            load_texture(e, this, 0x14, TextureName::Fixed(MOON_SHADOW_TEXTURE), 2);
        }

        let node = new_node(e);
        pointer_set(e, t + 8, node);
        let node = new_node(e);
        pointer_set(e, t + 0x0c, node);
        for slot in [8u32, 0x0c] {
            let node = pointer_get(e, t + slot);
            e.call(NODE_SET_FLAG, &args![node, 1u32]);
        }
        for (parent, child) in [(8u32, 0x10u32), (0x0c, 0x14), (4, 0x0c), (4, 8)] {
            let parent = pointer_get(e, t + parent);
            let child = pointer_get(e, t + child);
            e.vcall(parent, ATTACH_CHILD_SLOT, &args![child, 1u32]);
        }
        e.with_stack(0x24, |e, rotation| {
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, rotation.addr())
            );
            let angle = x87_quiet_bits(e.global::<u32>(INITIAL_ROTATION));
            e.call(MAKE_X_ROTATION, &args![rotation.addr(), angle]);
            for slot in [0x10u32, 0x14] {
                let height = x87_quiet_bits(e.global::<u32>(MESH_HEIGHT));
                let mesh = pointer_get(e, t + slot);
                e.call(SET_TRANSLATE, &args![mesh, 0.0f32, height, 0.0f32]);
                let mesh = pointer_get(e, t + slot);
                e.call(SET_ROTATE, &args![mesh, rotation.addr()]);
            }
        });
        let root = pointer_get(e, t + 4);
        e.call(PREPARE_OBJECT, &args![root, 0u32, 0u32]);
        e.call(SCOPE_CLOSE, &args![scope]);
    });
}

// Typed from 00635fe0
/// Sets or clears flag `0x20` of the object `this` (its flags word +0x30).
pub fn moon_set_object_flag(e: &mut Engine, this: Ptr, set: u8) {
    typed_call!(
        scene::FAMILY,
        0x0043_b370,
        scene::trees::set_flag(e, this, set, 0x20u32)
    );
}

// Typed from 00636000
/// Sets or clears bit `0x2000` of the 16-bit flags at `this + 0x18`.
pub fn moon_set_property_flag(e: &mut Engine, this: Ptr, set: u8) {
    typed_call!(
        FAMILY,
        0x0063_3ba0,
        super::runs::set_flag_bits(e, this, set != 0, 0x2000u16)
    );
}

/// Sets the hide flag of the node at `slot` (`00450f90`).
fn hide(e: &mut Engine, this: Ptr, slot: u32, hidden: bool) {
    let node = pointer_get(e, this.addr() + slot);
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), u8::from(hidden))
    );
}

/// The material property (type 3, of type `0xD`) of the mesh at `slot`, or null.
fn material(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    let mesh = pointer_get(e, this.addr() + slot);
    let has = if e.call(GET_PROPERTY, &args![mesh, 3u32]).u32() == 0 {
        false
    } else {
        let mesh = pointer_get(e, this.addr() + slot);
        let property = e.call(GET_PROPERTY, &args![mesh, 3u32]).u32();
        typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(property))
        ) == 0xd
    };
    if has {
        let mesh = pointer_get(e, this.addr() + slot);
        e.call(GET_PROPERTY, &args![mesh, 3u32]).u32()
    } else {
        0
    }
}

// Typed from 00636020
/// `Moon::Update`, inside the allocation scope: `SkyObject`'s update; starts the position
/// at 90 degrees on the first update and when the days passed changed (the last update
/// then `-(days - 1) * 24` hours); advances the position by `speed * 60` degrees per hour
/// since the last update (wrapped into `0 .. 360`) and keeps the hour; computes the moon's
/// and the shadow's fades (the shadow's combined with the sky's value through
/// `0040ebd0`); loads the phase texture (the phase index at `011cca80`) when asked
/// (state 2, or state 1 with both fades `<= 0`). In sky modes 3 and 2, a shown root is
/// rotated by the position and the height offset; with both fades `<= 0` it is hidden,
/// else shown, and the moon and shadow nodes are shown with their material alphas (the
/// shadow's colour from the sky) when their fade is positive and their mesh is shown,
/// hidden otherwise. A root that is not shown is hidden.
pub fn moon_update(e: &mut Engine, this: Ptr, sky: Ptr, time: f32) {
    let t = this.addr();
    e.with_stack(0x24 + 0x24 + 0x24 + 0x10, |e, frame| {
        let scope = frame.addr();
        let rotation = scope + 0x10;
        let second = rotation + 0x24;
        let product = second + 0x24;
        e.call(
            SCOPE_OPEN,
            &args![scope, 0x21u32, 1u32, SOURCE_FILE, 0x124u32],
        );
        e.call(
            0x008d_0600,
            &args![t, sky.addr(), x87_quiet_bits(time.to_bits())],
        );
        let this_typed = this.cast::<Moon>();
        if x87_load32(e.get(this_typed, Moon::fLastPosUpdate)) == e.global::<f64>(NO_UPDATE_DOUBLE)
        {
            e.set(this_typed, Moon::fLastPosUpdate, 0.0f32.to_bits());
            let position = x87_quiet_bits(e.global::<u32>(START_POSITION));
            e.set(this_typed, Moon::fPos, position);
        }
        let owner = e.global::<u32>(DAYS_CHANGED_OWNER);
        if typed_call!(
            draw::FAMILY,
            0x0047_c850,
            draw::shapes::answers_false(e, owner)
        ) {
            let days = e.call(DAYS_PASSED, &args![CALENDAR]).u32();
            // `FILD qword` of the 32-bit `days - 1` with a zero high word.
            let elapsed = f64::from(days.wrapping_sub(1));
            let hours = x87_mul(elapsed, e.global::<f64>(HOURS_PER_DAY));
            e.set(this_typed, Moon::fLastPosUpdate, x87_store32(-hours));
            let position = x87_quiet_bits(e.global::<u32>(START_POSITION));
            e.set(this_typed, Moon::fPos, position);
        }
        let hour = e.call(SKY_HOUR, &args![sky.addr()]).f64();
        let last = e.get(this_typed, Moon::fLastPosUpdate);
        let mut passed = x87_store32(x87_sub(hour, x87_m32(last)));
        if x87_load32(passed) < e.global::<f64>(ZERO) {
            passed = x87_store32(x87_add(x87_load32(passed), e.global::<f64>(HOURS_PER_DAY)));
        }
        let speed = e.get(this_typed, Moon::fSpeed);
        let step = x87_mul(
            x87_mul(x87_load32(speed), e.global::<f64>(SPEED_SCALE)),
            x87_m32(passed),
        );
        let position = e.get(this_typed, Moon::fPos);
        e.set(
            this_typed,
            Moon::fPos,
            x87_store32(x87_add(step, x87_m32(position))),
        );
        while x87_load32(e.get(this_typed, Moon::fPos)) < e.global::<f64>(ZERO) {
            let position = x87_load32(e.get(this_typed, Moon::fPos));
            let turned = x87_add(position, e.global::<f64>(FULL_TURN));
            e.set(this_typed, Moon::fPos, x87_store32(turned));
        }
        // `TEST AH,1`: the loop ends on `pos < 360` and on NaN.
        while x87_load32(e.get(this_typed, Moon::fPos)) >= e.global::<f64>(FULL_TURN) {
            let position = x87_load32(e.get(this_typed, Moon::fPos));
            let turned = x87_sub(position, e.global::<f64>(FULL_TURN));
            e.set(this_typed, Moon::fPos, x87_store32(turned));
        }
        let hour = e.call(SKY_HOUR, &args![sky.addr()]).f64();
        e.set(this_typed, Moon::fLastPosUpdate, x87_store32(hour));
        let moon_fade = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x0063_66d0,
            moon_fade(e, Ptr::new(t))
        )));
        let shadow_fade = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x0063_67e0,
            shadow_fade(e, Ptr::new(t))
        )));
        let object = e.call(SKY_OBJECT, &args![sky.addr()]).u32();
        let value = x87_store32(e.call(SKY_OBJECT_VALUE, &args![object]).f64());
        let shadow = f32::from_bits(x87_quiet_bits(shadow_fade));
        let sky_value = f32::from_bits(x87_quiet_bits(value));
        let shadow_fade = x87_store32(f64::from(typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, shadow, sky_value)
        )));
        let zero = e.global::<f64>(ZERO);
        let faded = |fade: u32| x87_load32(fade) <= zero;
        let status = e.get(this_typed, Moon::eUpdateMoonTexture);
        if status == 2 || (status == 1 && faded(moon_fade) && faded(shadow_fade)) {
            let phase = e.global::<u32>(PHASE_INDEX);
            let slot = t.wrapping_add(phase.wrapping_mul(8)).wrapping_add(0x18);
            load_texture(e, this, 0x10, TextureName::Slot(slot), 0);
        }
        let mut drawn = typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, Ptr::new(sky.addr()))
        ) == 3;
        if !drawn {
            drawn = typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, Ptr::new(sky.addr()))
            ) == 2;
        }
        if drawn {
            let root = pointer_get(e, t + 4);
            if typed_call!(
                FAMILY,
                0x0063_66b0,
                super::runs::test_flag_0x20(e, Ptr::new(root))
            ) == 0
            {
                hide(e, this, 4, true);
                e.call(SCOPE_CLOSE, &args![scope]);
                return;
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
            let position = e.get(this_typed, Moon::fPos);
            let angle = x87_store32(x87_mul(
                -x87_load32(position),
                e.global::<f64>(DEGREES_TO_RADIANS),
            ));
            e.call(MAKE_X_ROTATION, &args![rotation, x87_quiet_bits(angle)]);
            let offset = e.get(this_typed, Moon::fZOffset);
            let angle = x87_store32(x87_mul(
                x87_load32(offset),
                e.global::<f64>(DEGREES_TO_RADIANS),
            ));
            e.call(MAKE_SECOND_ROTATION, &args![second, x87_quiet_bits(angle)]);
            let combined = typed_call!(
                dispatch::FAMILY,
                0x0043_f8d0,
                dispatch::math::multiply(
                    e,
                    Ptr::new(rotation),
                    Ptr::new(product),
                    Ptr::new(second)
                )
            );
            let root = pointer_get(e, t + 4);
            e.call(SET_ROTATE, &args![root, combined.addr()]);
            if faded(moon_fade) && faded(shadow_fade) {
                hide(e, this, 4, true);
            } else {
                hide(e, this, 4, false);
                let mesh = pointer_get(e, t + 0x10);
                if faded(moon_fade)
                    || typed_call!(
                        FAMILY,
                        0x0063_66b0,
                        super::runs::test_flag_0x20(e, Ptr::new(mesh))
                    ) == 0
                {
                    hide(e, this, 8, true);
                } else {
                    hide(e, this, 8, false);
                    let property = material(e, this, 0x10);
                    if property != 0 {
                        e.mem.set_u32(property + 0x6c, x87_quiet_bits(moon_fade));
                    }
                }
                let mesh = pointer_get(e, t + 0x14);
                if faded(shadow_fade)
                    || typed_call!(
                        FAMILY,
                        0x0063_66b0,
                        super::runs::test_flag_0x20(e, Ptr::new(mesh))
                    ) == 0
                {
                    hide(e, this, 0x0c, true);
                } else {
                    hide(e, this, 0x0c, false);
                    let property = material(e, this, 0x14);
                    if property != 0 {
                        let mut color = [0u32; 3];
                        for (i, word) in [8u32, 4, 0].iter().enumerate() {
                            let sky_color = typed_call!(
                                multibound::FAMILY,
                                0x005a_8080,
                                multibound::getters::address_3c(e, Ptr::new(sky.addr()))
                            );
                            color[i] = x87_quiet_bits(e.mem.u32(sky_color + word));
                        }
                        let [blue, green, red] = color;
                        let alpha = x87_quiet_bits(shadow_fade);
                        let value = build_value(e, COLOR_A_CONSTRUCTOR, &[red, green, blue, alpha]);
                        put_words(e, property + 0x60, &value);
                    }
                }
            }
        }
        e.call(SCOPE_CLOSE, &args![scope]);
    });
}

/// The fade of a moon part between angles: 0 above 180 degrees; while rising
/// (`end <= pos <= start`) `(pos - end) / (start - end)`; while setting
/// (`180 - start <= pos <= 180 - end`) `(180 - end - pos) / ((180 - end) - (180 - start))`;
/// 1 between `start` and `180 - start`; else 0. The comparisons and the arithmetic are
/// the code's, NaN included.
pub(crate) fn fade(position: u32, start: u32, end: u32, half_turn: f64) -> f32 {
    let rise_end = x87_store32(x87_sub(half_turn, x87_load32(start)));
    let set_end = x87_store32(x87_sub(half_turn, x87_load32(end)));
    let pos = x87_load32(position);
    if pos > half_turn {
        return 0.0;
    }
    let (s, n) = (x87_load32(start), x87_load32(end));
    if !(s < pos || s.is_nan() || pos.is_nan()) && n <= pos {
        let ratio = x87_div(x87_sub(pos, x87_m32(end)), x87_sub(s, x87_m32(end)));
        return f32::from_bits(x87_quiet_bits(x87_store32(ratio)));
    }
    let (a, b) = (x87_load32(rise_end), x87_load32(set_end));
    if a <= pos && !(b < pos || b.is_nan() || pos.is_nan()) {
        let ratio = x87_div(x87_sub(b, x87_m32(position)), x87_sub(b, x87_m32(rise_end)));
        return f32::from_bits(x87_quiet_bits(x87_store32(ratio)));
    }
    if s < pos && a > pos {
        return 1.0;
    }
    0.0
}

// Typed from 006366d0
/// The moon's fade at its position: between `fAngleFadeStart` and `fAngleFadeEnd`.
pub fn moon_fade(e: &mut Engine, this: Ptr) -> f32 {
    let half_turn = e.global::<f64>(HALF_TURN);
    let this_typed = this.cast::<Moon>();
    let position = e.get(this_typed, Moon::fPos);
    let start = e.get(this_typed, Moon::fAngleFadeStart);
    let end = e.get(this_typed, Moon::fAngleFadeEnd);
    fade(position, start, end, half_turn)
}

// Typed from 006367e0
/// The shadow's fade at the moon's position: between `fAngleFadeEnd` and
/// `fAngleFadeEnd - fAngleShadowEarlyFade`.
pub fn shadow_fade(e: &mut Engine, this: Ptr) -> f32 {
    let half_turn = e.global::<f64>(HALF_TURN);
    let this_typed = this.cast::<Moon>();
    let position = e.get(this_typed, Moon::fPos);
    let start = x87_quiet_bits(e.get(this_typed, Moon::fAngleFadeEnd));
    let early = e.get(this_typed, Moon::fAngleShadowEarlyFade);
    let end = x87_store32(x87_sub(
        x87_load32(e.get(this_typed, Moon::fAngleFadeEnd)),
        x87_m32(early),
    ));
    fade(position, start, end, half_turn)
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0063_4a70,
            moon_constructor(Ptr, Ptr, f32, f32, f32, f32, f32, u32) -> Ptr
        ),
        entry!(0x0063_4cb0, moon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0063_4ce0, moon_destructor(Ptr)),
        entry!(0x0063_4e20, moon_initialize(Ptr, Ptr, u32)),
        entry!(0x0063_5fe0, moon_set_object_flag(Ptr, u8)),
        entry!(0x0063_6000, moon_set_property_flag(Ptr, u8)),
        entry!(0x0063_6020, moon_update(Ptr, Ptr, f32)),
        entry!(0x0063_66d0, moon_fade(Ptr) -> f32),
        entry!(0x0063_67e0, shadow_fade(Ptr) -> f32),
    ]
}
