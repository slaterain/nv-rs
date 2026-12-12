//! The cell's local map pictures run on a cell from a seed: exterior or interior, its grid, its
//! loaded data and 3D root (none, or one with children 0, 1, 2 and 6 present or not, each with its
//! own culled bit, and a world bound from a table), the two textures the texture manager answers
//! (none or one each, the second's four texture slots filled or not, its render target indexed or
//! not), the water's main pass and node, the trees' setting and manager bytes, the fade byte, the
//! sky's, the precipitation's and the grass node, the land's lowest and highest point from a table
//! (answered in place or elsewhere), the north reference (none, or a z angle from a table that holds
//! +0, -0 and a signalling NaN), the shader manager's accumulator, the counted pointer `out` (empty
//! or holding an object) and the allocations of the camera and the accumulator (refused or not).
//! The heights and bounds tables hold the values whose far plane rounds differently at 24 and 53
//! bits.
//!
//! Every object is counted (`NiRefObject`, the count at +4) with a vtable whose slot 4 logs its
//! destruction, so the counted pointers' increments, releases and the order of destruction show in
//! memory as well as in the call log.
//!
//! What stands in: every callee by address that is not a small getter or setter (the culling process,
//! the render target holder and texture manager, the accumulator, the scene's accumulation and draw,
//! the render targets, the image space effect, the matrices, the land, the north reference,
//! `AdjustCoordForNorthRotation`, the cell's tree walk, the water's pass and node), and, where the
//! pictures' callers run, the culling family's camera constructor and SpeedTree's camera. They count
//! their calls in the control page. The scene family's node constructor, node update and trees'
//! update run as their translations: the `NiNode` vtable's place in `.rdata` holds the world's
//! vtable.

use super::{ret, Draw, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_core::units::crt::set_x87_control_word;
use engine_typed::cell_refs::{local_map, CELL_REFS};
use engine_typed::{
    ai, ai_queries, animation, culling, dispatch, extra_data, game_update, multibound, render,
    scene, scripts, shader,
};

/// The functions under test that the reach and rounding tests call on the translation.
const EXTERIOR_TEXTURE: u32 = 0x0054_e640;
const INTERIOR_TEXTURE: u32 = 0x0054_e750;
const EXTERIOR_PICTURE: u32 = 0x0054_ee80;
const INTERIOR_PICTURE: u32 = 0x0054_f500;

/// The control page: the stand-ins' answers, then their counts.
const MAP: u32 = 0x0310_0000;
const MAIN_PASS_ANSWER: u32 = MAP;
const WATER_ANSWER: u32 = MAP + 4;
const FIRST_ANSWER: u32 = MAP + 8;
const SECOND_ANSWER: u32 = MAP + 0xc;
const EFFECT_ANSWER: u32 = MAP + 0x10;
const LAND_ANSWER: u32 = MAP + 0x14;
const HEIGHTS_ELSEWHERE: u32 = MAP + 0x18;
const LOWEST: u32 = MAP + 0x1c;
const HIGHEST: u32 = MAP + 0x20;
const NORTH_ANSWER: u32 = MAP + 0x24;
const RESTORE_ANSWER: u32 = MAP + 0x28;
const NO_CAMERA: u32 = MAP + 0x2c;
const NO_ACCUMULATOR: u32 = MAP + 0x30;
/// The camera the constructor made last, and the buffer the land answers elsewhere.
const CAMERA_MADE: u32 = MAP + 0x34;
const ELSEWHERE: u32 = MAP + 0x40;
const NO_NODE: u32 = MAP + 0x48;
/// The Euler angles the camera's rotation was made from.
const EULER_ANGLES: u32 = MAP + 0x50;
/// The objects destroyed, in order: their count, then each.
const DESTROYED: u32 = MAP + 0x400;
/// The counts: callee `K` counts at `COUNTS + 4 K` and keeps the word past `this` it was handed
/// last at `LAST + 4 K`.
const COUNTS: u32 = MAP + 0x800;
const LAST: u32 = MAP + 0x880;
const DRAWN: u32 = 0;
const ACCUMULATED: u32 = 1;
const MAIN_TARGET: u32 = 2;
const OTHER_TARGET: u32 = 3;
const EFFECT_RENDERED: u32 = 4;
const RETURNED: u32 = 5;
const TURNED_NORTH: u32 = 6;
const TREE_WALK: u32 = 7;
const TREES_UPDATED: u32 = 8;
const ATTACHED: u32 = 9;
const DETACHED: u32 = 10;
const UPDATED: u32 = 11;
const ADJUSTED: u32 = 12;
const MODE_SET: u32 = 13;
const STEPS: usize = 14;

/// The exe's globals and constants the functions and their typed callees read, and their pages.
const DEFAULT_VECTOR: u32 = 0x011f_426c;
const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;
const IMAGE_SPACE_MANAGER: u32 = 0x011f_91ac;
const SHADER_ACCUMULATOR: u32 = 0x011f_95ec;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const NORTH_FORM: u32 = 0x011c_a254;
const GRASS_NODE: u32 = 0x011c_a438;
const FADE_ENABLED: u32 = 0x011a_d7b4;
const PRECIPITATION_NODE: u32 = 0x011d_eda4;
const TREE_MANAGER: u32 = 0x011d_5c48;
const TREES_SETTING: u32 = 0x011d_5cec;
const SKY_SINGLETON: u32 = 0x011c_cb78;
const FLOATS: [(u32, f32); 7] = [
    (0x0101_6b78, -std::f32::consts::FRAC_PI_2),
    (0x0101_ff38, std::f32::consts::FRAC_PI_2),
    (0x0101_6410, 100.0),
    (0x0102_f05c, 2176.0),
    (0x0102_f060, -2176.0),
    (0x0102_e964, std::f32::consts::PI),
    (0x0101_2054, -1.0),
];
const DOUBLES: [(u32, f64); 8] = [
    (0x0102_f070, 32.0),
    (0x0102_f068, 20000.0),
    (0x0102_0758, 10.0),
    (0x0101_1590, 2.0),
    (0x0102_f080, 40000.0),
    (0x0102_f078, 10000.0),
    (0x0101_2060, 0.0),
    (0x0101_2070, 1.0),
];
const PAGES: [u32; 15] = [
    0x011f_4000,
    0x011f_9000,
    0x011a_9000,
    0x011c_a000,
    0x011a_d000,
    0x011d_e000,
    0x011d_5000,
    0x011c_c000,
    0x0101_6000,
    0x0101_f000,
    0x0102_f000,
    0x0102_e000,
    0x0102_0000,
    0x0101_1000,
    0x0101_2000,
];

/// The callees that stand in.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const CULLING_PROCESS_NEW: u32 = 0x004a_0eb0;
const RENDER_TARGET_HOLDER: u32 = 0x004a_0e90;
const TEXTURE_MANAGER: u32 = 0x004a_0ea0;
const TEXTURE_MANAGER_CREATE: u32 = 0x00b6_e110;
const TEXTURE_MANAGER_CREATE_SHARED: u32 = 0x00b6_d370;
const TEXTURE_MANAGER_RETURN: u32 = 0x00b6_da10;
const WATER_MAIN_PASS: u32 = 0x004e_9510;
const WATER_NODE: u32 = 0x004e_7ff0;
const SET_RENDER_TARGET: u32 = 0x00b6_b8d0;
const SET_RENDER_TARGET_GROUP: u32 = 0x00b6_b7d0;
const END_MAIN_PASS: u32 = 0x00b6_b790;
const END_PASS: u32 = 0x00b6_b840;
const ALLOCATE: u32 = 0x00aa_13e0;
const ACCUMULATOR_NEW: u32 = 0x00b6_60d0;
const ACCUMULATOR_SET_SCENE_NODE: u32 = 0x004a_1020;
const ACCUMULATOR_SET_MODE: u32 = 0x004a_1040;
const CULLING_BEGIN: u32 = 0x00c4_f270;
const CULLING_END: u32 = 0x00c4_f2d0;
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const SCENE_DRAW: u32 = 0x00b6_c0d0;
const IMAGE_SPACE_EFFECT: u32 = 0x004e_bbc0;
const IMAGE_SPACE_RENDER: u32 = 0x00b8_c830;
const MATRIX_FROM_EULER: u32 = 0x00a5_9540;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const MATRIX_FROM_ANGLE: u32 = 0x004a_0c90;
const CELL_LAND: u32 = 0x0054_6fb0;
const LAND_MIN_MAX_HEIGHT: u32 = 0x0053_f440;
const ADJUST_FOR_NORTH: u32 = 0x0055_5b10;
const FIRST_REFERENCE_OF: u32 = 0x0054_cf20;
const CELL_TREE_WALK: u32 = 0x0055_70d0;
const TREES_RESTORE_CAMERA: u32 = 0x0052_4c90;
/// The other families' functions where the pictures run: `NiCamera`'s constructor (the culling
/// family's) stands in, since it gives the camera the exe's vtable in `.rdata` and its world data;
/// `NiNode`'s constructor, the node update and the trees' update (the scene family's) run as their
/// translations. The node constructor stores the exe's `NiNode` vtable (`0109b5ac`), whose page
/// holds the world's shared vtable there, and the word `NiObjectNET`'s constructor copies into the
/// name (`0109b220`, 0 in the exe).
const NODE_NEW: u32 = 0x00a5_ecb0;
const CAMERA_NEW: u32 = 0x00a7_12f0;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const TREES_UPDATE: u32 = 0x0066_52e0;
const NI_NODE_VTABLE: u32 = 0x0109_b5ac;
const NET_EMPTY_NAME: u32 = 0x0109_b220;
const RDATA_VTABLES: u32 = 0x0109_b000;
/// SpeedTree's camera (`cdecl(position, direction)`), which the trees' update hands the picture's
/// camera to, and the page of the shader's copy of `iCanopyShadowScale` the update sets.
const SPEEDTREE_SET_CAMERA: u32 = 0x00b0_6c10;
const SHADER_SETTINGS: u32 = 0x011f_d000;
/// `fCanopyShadowGrassMult:SpeedTree` and `iCanopyShadowScale` (their values at +4), which the trees'
/// update gives the shader: a multiplier inside 0..1, above, below and a NaN, and two scales.
const CANOPY_SHADOW_GRASS: u32 = 0x011d_5d4c;
const CANOPY_SHADOW_SCALE: u32 = 0x011d_5d98;
const GRASS_MULTIPLIERS: [u32; 4] = [0x3f40_0000, 0x4010_0000, 0xbe80_0000, 0x7fc0_0001];

/// The typed calls into the scene and culling families, which go by address where the
/// constructors and the updates run as their translations or stand in: the counted pointers',
/// groups' and trees' direct branches run in `take_local_map_picture` and the small functions'
/// tests, which name the two families, and the constructors' and updates' in their own families'
/// tests.
const SCENE_AND_CULLING: &[u32] = &[
    0x0066_b0d0,
    0x004b_c320,
    0x0045_0f90,
    0x00b6_b260,
    0x004a_0fd0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x004a_0f60,
    0x0054_ee20,
    0x0066_4840,
    NODE_NEW,
    NODE_UPDATE,
    TREES_UPDATE,
    CAMERA_NEW,
    0x00a7_1b70,
    0x00a6_faf0,
];

/// An object's layout: vtable, count, its parent (+0x18, none), its bound (+0x20), its flags
/// (+0x30), its children (+0x9c, a node's), the word its slot 8 answers (+0x100) and the shadow
/// scene node's byte (+0x130).
const OBJECT_SIZE: u32 = 0x140;
const COUNT: u32 = 4;
const BOUND: u32 = 0x20;
const FLAGS: u32 = 0x30;
const CHILDREN: u32 = 0x9c;
const RTTI_ANSWER: u32 = 0x100;
const SCENE_NODE_FLAG: u32 = 0x130;
/// A rendered texture's groups (+8, one per index) and its four texture slots (+0x30); a texture
/// object's index (+0x48) and the kind of target the group lookup asks its slot 8 about.
const GROUPS: u32 = 8;
const TEXTURE_SLOTS: u32 = 0x30;
const TEXTURE_INDEX: u32 = 0x48;
const INDEXED_TARGET: u32 = 0x0127_08e4;
/// The holder's clear colour (four floats).
const HOLDER_COLOR: u32 = 0x40;
/// The vtable slots the functions and the update (`00a59c60`) call: destroy, the type, the update's
/// downward pass, the holder's colour get and set, attach and detach.
const SLOTS: [u32; 7] = [4, 8, 0xa4, 0xb4, 0xac, 0xdc, 0xe8];
const PATTERN: u32 = 0x6b6b_6b6b;
const VTABLE_SIZE: u32 = 0x100;
/// The `NiCamera`'s far plane, as `NiCamera::SetViewFrustum` copies it, and its world rotation and
/// translate (+0x68 to +0x98), which the trees' update hands SpeedTree.
const CAMERA_FAR: u32 = 0xf0;
const CAMERA_WORLD: u32 = 0x68;
const CAMERA_WORLD_END: u32 = 0x98;

/// The grid words the seeds pick from: zero, small of both signs, and ones whose camera position
/// (`x << 12` plus the offset) has more than a float's 24 bits or wraps.
const GRID: [u32; 7] = [
    0,
    1,
    0xffff_fffd,
    0x0007_ffff,
    0x00ab_cdef,
    0x8000_0000,
    0x7fff_ffff,
];
/// The land's lowest and highest point: ordinary, the far plane's rounding case (a span of
/// `2^25 + 2` plus 10: `2^25 + 8` at 24 bits, `2^25 + 12` at 53), lowest above highest, a
/// signalling NaN.
const HEIGHTS: [(u32, u32); 4] = [
    (0xc2c8_0000, 0x447a_2000),
    (0xc000_0000, 0x4bff_d8f0),
    (0x3dcc_cccd, 0xc070_0000),
    (0x7f80_0001, 0x3f80_0001),
];
const HEIGHTS_ROUNDING: usize = 1;
/// The world bound's centre z and radius: ordinary, the far plane's rounding case (a span of
/// `2^28 + 16` plus 10000: `2^28 + 9984` at 24 bits, `2^28 + 10016` at 53), a radius far below the
/// centre, a signalling NaN centre.
const BOUNDS: [(u32, u32); 4] = [
    (0x42c9_0000, 0x41f2_0000),
    (0x4cff_f63b, 0x4cff_f63d),
    (0x3f80_0000, 0x2b80_0000),
    (0x7fa0_0000, 0x4020_0000),
];
const BOUNDS_ROUNDING: usize = 1;
/// The north reference's z angle: none (index 0), +0, -0, a signalling NaN, 0.75, -1.5.
const NORTH_ANGLES: [u32; 5] = [0, 0x8000_0000, 0x7f80_0005, 0x3f40_0000, 0xbfc0_0000];

/// The matrices the rotation stand-ins write: floats of a few bits each, asymmetric.
const EULER_MATRIX: [u32; 9] = [
    0x3f00_0000,
    0x3e80_0000,
    0xbf40_0000,
    0x3fc0_0000,
    0xbf80_0000,
    0x3e00_0000,
    0x3ec0_0000,
    0xc000_0000,
    0x4040_0000,
];
const NORTH_MATRIX: [u32; 9] = [
    0x3e80_0000,
    0xbf00_0000,
    0x3f80_0000,
    0x3fa0_0000,
    0x3f40_0000,
    0xbf00_0000,
    0x4000_0000,
    0x3f00_0000,
    0xbfc0_0000,
];

/// What a seed draws.
#[derive(Clone, Copy)]
struct Picture {
    interior: bool,
    loaded: bool,
    root: bool,
    grid: [u32; 2],
    /// Which of children 0, 1, 2 and 6 exist (bits 0 to 3), and their culled bits.
    children: u32,
    culled: u32,
    textures: [bool; 2],
    counts: [u32; 2],
    /// The second texture's four slots (bits).
    slots: u32,
    indexed: bool,
    main_pass: u32,
    water: bool,
    trees: [u8; 3],
    fade: u8,
    sky_node: bool,
    precipitation: bool,
    grass: bool,
    no_camera: bool,
    no_accumulator: bool,
    /// The temporary node's allocation refused (never drawn: set by the test of that stop).
    no_node: bool,
    elsewhere: bool,
    heights: usize,
    bound: usize,
    /// 0: no north reference; else 1 + the index of its angle.
    north: usize,
    out: bool,
    accumulator: bool,
    scene_node_flag: u8,
    /// The index of the canopy shadow's grass multiplier, and the canopy shadow's scale.
    grass_multiplier: usize,
    canopy_scale: u32,
}

impl Picture {
    fn draw(seed: u32) -> Picture {
        let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x0e83);
        Picture {
            interior: d.next(2) != 0,
            loaded: d.next(6) != 0,
            root: d.next(6) != 0,
            grid: [GRID[d.next(7) as usize], GRID[d.next(7) as usize]],
            children: d.next(16),
            culled: d.next(16),
            textures: [d.next(6) != 0, d.next(6) != 0],
            counts: [d.next(3), d.next(3)],
            slots: d.next(16),
            indexed: d.next(2) != 0,
            main_pass: [0, 1, 0x100, 0xab01][d.next(4) as usize],
            water: d.next(3) != 0,
            trees: [d.next(2) as u8, d.next(3) as u8, d.next(2) as u8],
            fade: [0, 1, 0x80][d.next(3) as usize],
            sky_node: d.next(3) != 0,
            precipitation: d.next(3) != 0,
            grass: d.next(3) != 0,
            no_camera: d.next(6) == 0,
            no_accumulator: d.next(6) == 0,
            no_node: false,
            elsewhere: d.next(2) != 0,
            heights: d.next(HEIGHTS.len() as u32) as usize,
            bound: d.next(BOUNDS.len() as u32) as usize,
            north: d.next(1 + NORTH_ANGLES.len() as u32) as usize,
            out: d.next(2) != 0,
            accumulator: d.next(3) != 0,
            scene_node_flag: [0, 1, 0x40][d.next(3) as usize],
            grass_multiplier: d.next(GRASS_MULTIPLIERS.len() as u32) as usize,
            canopy_scale: [3, 0x0100_0001][d.next(2) as usize],
        }
    }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];

fn junk(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for at in (0..size).step_by(4) {
        e.mem.set_u32(block + at, PATTERN);
    }
    block
}

/// The vtable every object of the world shares: its slots the stand-ins at `VT_FN + slot`.
fn object_vtable(e: &mut Engine) -> u32 {
    let vtable = junk(e, VTABLE_SIZE);
    for slot in SLOTS {
        e.mem.set_u32(vtable + slot, VT_FN + slot);
    }
    vtable
}

/// A counted object of the world with `count` references, no parent and no bound.
fn object(e: &mut Engine, vtable: u32, count: u32) -> u32 {
    let object = junk(e, OBJECT_SIZE);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + COUNT, count);
    e.mem.set_u32(object + 0x18, 0);
    e.mem.set_u32(object + BOUND, 0);
    object
}

/// A constructor's stand-in: the object counted with no references and the shared vtable (kept at
/// the control page's +0x3c), its parent and bound none. Answers `this`.
fn construct(e: &mut Engine, a: &[u32]) -> Ret {
    let vtable = e.mem.u32(MAP + 0x3c);
    e.mem.set_u32(a[0], vtable);
    e.mem.set_u32(a[0] + COUNT, 0);
    e.mem.set_u32(a[0] + 0x18, 0);
    e.mem.set_u32(a[0] + BOUND, 0);
    ret(a[0])
}

fn count<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(COUNTS + 4 * K);
    e.mem.set_u32(COUNTS + 4 * K, n + 1);
    e.mem
        .set_u32(LAST + 4 * K, a.get(1).copied().unwrap_or(a[0]));
    Ret::default()
}

fn answer<const AT: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(AT))
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// Nine words of a matrix at `at`.
fn matrix(e: &mut Engine, at: u32, words: [u32; 9]) {
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
}

/// The stand-ins of every picture test; with `parents`, those of the scene and culling families'
/// functions that only the pictures' callers reach.
fn stand_ins(e: &mut Engine, parents: bool) {
    e.map(MAP, 0x1000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    // The reference counts' interlocked imports.
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    // Destroyed objects are logged in order.
    e.register(VT_FN + 4, |e, a| {
        let n = e.mem.u32(DESTROYED);
        e.mem.set_u32(DESTROYED + 4 + 4 * n, a[0]);
        e.mem.set_u32(DESTROYED, n + 1);
        Ret::default()
    });
    e.register(VT_FN + 8, |e, a| ret(e.mem.u32(a[0] + RTTI_ANSWER)));
    // The holder's clear colour: read into the colour handed over, set from one.
    e.register(VT_FN + 0xb4, |e, a| {
        for i in 0..4 {
            let word = e.mem.u32(a[0] + HOLDER_COLOR + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        Ret::default()
    });
    e.register(VT_FN + 0xac, |e, a| {
        for i in 0..4 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + HOLDER_COLOR + 4 * i, word);
        }
        Ret::default()
    });
    e.register(VT_FN + 0xa4, count::<UPDATED>);
    e.register(VT_FN + 0xdc, count::<ATTACHED>);
    e.register(VT_FN + 0xe8, count::<DETACHED>);
    e.register(CULLING_PROCESS_NEW, |e, a| {
        for at in (0..0xc8).step_by(4) {
            e.mem.set_u32(a[0] + at, 0x5a5a_0000 + at);
        }
        // The accumulator's counted pointer, empty.
        e.mem.set_u32(a[0] + 0xc4, 0);
        ret(a[0])
    });
    e.register(RENDER_TARGET_HOLDER, |e, _| ret(e.mem.u32(MAP + 0x38)));
    e.register(TEXTURE_MANAGER, |_, _| ret(0x0717_0000));
    e.register(TEXTURE_MANAGER_CREATE, answer::<FIRST_ANSWER>);
    e.register(TEXTURE_MANAGER_CREATE_SHARED, answer::<SECOND_ANSWER>);
    e.register(TEXTURE_MANAGER_RETURN, count::<RETURNED>);
    e.register(WATER_MAIN_PASS, answer::<MAIN_PASS_ANSWER>);
    e.register(WATER_NODE, answer::<WATER_ANSWER>);
    e.register(SET_RENDER_TARGET, count::<MAIN_TARGET>);
    e.register(SET_RENDER_TARGET_GROUP, count::<OTHER_TARGET>);
    e.register(END_MAIN_PASS, nothing);
    e.register(END_PASS, nothing);
    e.register(ALLOCATE, |e, a| {
        let refused = match a[0] {
            0x114 => e.mem.u32(NO_CAMERA) != 0,
            0x280 => e.mem.u32(NO_ACCUMULATOR) != 0,
            0xac => e.mem.u32(NO_NODE) != 0,
            _ => false,
        };
        ret(if refused { 0 } else { junk(e, a[0]) })
    });
    e.register(ACCUMULATOR_NEW, |e, a| {
        construct(e, a);
        for (i, w) in a[1..4].iter().enumerate() {
            e.mem.set_u32(a[0] + 0x40 + 4 * i as u32, *w);
        }
        ret(a[0])
    });
    // The accumulator's scene node and mode, kept in it when there is one.
    e.register(ACCUMULATOR_SET_SCENE_NODE, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x50, a[1]);
        }
        Ret::default()
    });
    e.register(ACCUMULATOR_SET_MODE, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x54, a[1]);
        }
        count::<MODE_SET>(e, a)
    });
    e.register(CULLING_BEGIN, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        Ret::default()
    });
    e.register(CULLING_END, |e, a| {
        e.mem.set_u32(a[0] + 0x10, 0xffff_ffff);
        Ret::default()
    });
    e.register(ACCUMULATE_SCENE, count::<ACCUMULATED>);
    e.register(SCENE_DRAW, count::<DRAWN>);
    e.register(IMAGE_SPACE_EFFECT, answer::<EFFECT_ANSWER>);
    e.register(IMAGE_SPACE_RENDER, count::<EFFECT_RENDERED>);
    // The rotation from Euler angles: the angles kept, and a matrix of short floats, so the north
    // rotation's product (the dispatch family's, which sums at 53 bits on either thread) is exact.
    e.register(MATRIX_FROM_EULER, |e, a| {
        for (i, w) in a[1..4].iter().enumerate() {
            e.mem.set_u32(EULER_ANGLES + 4 * i as u32, *w);
        }
        matrix(e, a[0], EULER_MATRIX);
        Ret::default()
    });
    // The camera's rotation kept in the camera (+0x34).
    e.register(NODE_SET_ROTATE, |e, a| {
        if a[0] != 0 {
            for i in 0..9 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 0x34 + 4 * i, word);
            }
        }
        Ret::default()
    });
    e.register(MATRIX_FROM_ANGLE, |e, a| {
        matrix(e, a[0], NORTH_MATRIX);
        count::<TURNED_NORTH>(e, a)
    });
    e.register(CELL_LAND, answer::<LAND_ANSWER>);
    // The land's two points, into the out argument or into a buffer of its own: the address of the
    // two floats answered.
    e.register(LAND_MIN_MAX_HEIGHT, |e, a| {
        let at = if e.mem.u32(HEIGHTS_ELSEWHERE) != 0 {
            ELSEWHERE
        } else {
            a[1]
        };
        let (lowest, highest) = (e.mem.u32(LOWEST), e.mem.u32(HIGHEST));
        e.mem.set_u32(at, lowest);
        e.mem.set_u32(at + 4, highest);
        ret(at)
    });
    // The position turned: x and y swapped, z kept.
    e.register(ADJUST_FOR_NORTH, |e, a| {
        let (x, y) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        e.mem.set_u32(a[2], y);
        e.mem.set_u32(a[2] + 4, x);
        count::<ADJUSTED>(e, a)
    });
    e.register(FIRST_REFERENCE_OF, answer::<NORTH_ANSWER>);
    e.register(CELL_TREE_WALK, count::<TREE_WALK>);
    e.register(TREES_RESTORE_CAMERA, answer::<RESTORE_ANSWER>);
    if parents {
        e.register(CAMERA_NEW, |e, a| {
            e.mem.set_u32(CAMERA_MADE, a[0]);
            construct(e, a)
        });
        e.register(SPEEDTREE_SET_CAMERA, count::<TREES_UPDATED>);
    }
}

/// The exe's constants, at their addresses.
fn constants(e: &mut Engine) {
    for (at, value) in FLOATS {
        e.mem.set_f32(at, value);
    }
    for (at, value) in DOUBLES {
        e.mem.set_u64(at, value.to_bits());
    }
    for (i, w) in [0x3f80_0000u32, 0, 0, 0, 0x3f80_0000, 0, 0, 0, 0x3f80_0000]
        .iter()
        .enumerate()
    {
        e.mem.set_u32(IDENTITY_MATRIX + 4 * i as u32, *w);
    }
    for (i, w) in [0x4111_0001u32, 0xc122_0003, 0x4133_0005]
        .iter()
        .enumerate()
    {
        e.mem.set_u32(DEFAULT_VECTOR + 4 * i as u32, *w);
    }
}

/// A rendered texture with `count` references: its groups, its four texture slots (those of `slots`
/// filled), the first slot's object of the indexed kind when `indexed`.
fn texture(e: &mut Engine, vtable: u32, count: u32, slots: u32, indexed: bool) -> u32 {
    let t = object(e, vtable, count);
    for i in 0..4 {
        e.mem.set_u32(t + GROUPS + 4 * i, 0x0700_1000 + i);
        let slot = if slots & (1 << i) != 0 {
            let o = object(e, vtable, 1 + i % 2);
            e.mem.set_u32(
                o + RTTI_ANSWER,
                if indexed { INDEXED_TARGET } else { 0x0127_0000 },
            );
            e.mem.set_u32(o + TEXTURE_INDEX, (i + 1) % 4);
            o
        } else {
            0
        };
        e.mem.set_u32(t + TEXTURE_SLOTS + 4 * i, slot);
    }
    t
}

/// The world of `p`: the cell, and the counted pointer `out`.
fn picture_world(e: &mut Engine, p: Picture, parents: bool) -> [u32; 2] {
    stand_ins(e, parents);
    constants(e);
    let vtable = object_vtable(e);
    e.mem.set_u32(MAP + 0x3c, vtable);
    e.map(RDATA_VTABLES, 0x1000);
    for at in (0..VTABLE_SIZE).step_by(4) {
        let word = e.mem.u32(vtable + at);
        e.mem.set_u32(NI_NODE_VTABLE + at, word);
    }
    e.mem.set_u32(NET_EMPTY_NAME, 0);
    e.map(SHADER_SETTINGS, 0x1000);
    e.mem.set_u32(
        CANOPY_SHADOW_GRASS + 4,
        GRASS_MULTIPLIERS[p.grass_multiplier],
    );
    e.mem.set_u32(CANOPY_SHADOW_SCALE + 4, p.canopy_scale);
    let holder = object(e, vtable, 1);
    for (i, w) in [0x3f10_0001u32, 0x3e20_0003, 0x3d30_0005, 0x3f40_0007]
        .iter()
        .enumerate()
    {
        e.mem.set_u32(holder + HOLDER_COLOR + 4 * i as u32, *w);
    }
    e.mem.set_u32(MAP + 0x38, holder);

    let scene_root = object(e, vtable, 1);
    e.mem
        .set_u8(scene_root + SCENE_NODE_FLAG, p.scene_node_flag);
    e.mem.set_u32(SHADOW_SCENE_NODES, scene_root);
    e.mem.set_u32(IMAGE_SPACE_MANAGER, 0x0718_0000);
    let accumulator = if p.accumulator {
        object(e, vtable, 1)
    } else {
        // With no accumulator the emotion byte's setter (`008a5cf0`, run as itself) writes to the
        // null page, as the exe does; a refused node stops first, at its vtable read on page 0.
        if !p.no_node {
            e.map(0, 0x1000);
        }
        0
    };
    e.mem.set_u32(SHADER_ACCUMULATOR, accumulator);
    let node = |e: &mut Engine, present: bool, culled: u32| {
        if present {
            let n = object(e, vtable, 1);
            e.mem.set_u32(n + FLAGS, 0x0004_0010 | culled);
            n
        } else {
            0
        }
    };
    let water = node(e, p.water, 1);
    e.mem.set_u32(WATER_ANSWER, water);
    let grass = node(e, p.grass, 0);
    e.mem.set_u32(GRASS_NODE, grass);
    let precipitation = node(e, p.precipitation, 1);
    e.mem.set_u32(PRECIPITATION_NODE, precipitation);
    let sky = junk(e, 0x20);
    let sky_node = node(e, p.sky_node, 0);
    e.mem.set_u32(sky + 4, sky_node);
    e.mem.set_u32(SKY_SINGLETON, sky);
    let manager = junk(e, 0x40);
    e.mem.set_u8(manager + 0x18, p.trees[1]);
    e.mem.set_u8(manager + 0x1b, p.trees[2]);
    e.mem.set_u32(TREE_MANAGER, manager);
    e.mem.set_u8(TREES_SETTING, p.trees[0]);
    e.mem.set_u8(FADE_ENABLED, p.fade);

    let [first, second] = [0, 1].map(|i| {
        if p.textures[i] {
            texture(e, vtable, p.counts[i], [0xf, p.slots][i], p.indexed)
        } else {
            0
        }
    });
    e.mem.set_u32(FIRST_ANSWER, first);
    e.mem.set_u32(SECOND_ANSWER, second);
    e.mem.set_u32(MAIN_PASS_ANSWER, p.main_pass);
    e.mem.set_u32(EFFECT_ANSWER, 0x0719_0000);
    e.mem.set_u32(LAND_ANSWER, 0x071a_0000);
    e.mem.set_u32(HEIGHTS_ELSEWHERE, u32::from(p.elsewhere));
    let (lowest, highest) = HEIGHTS[p.heights];
    e.mem.set_u32(LOWEST, lowest);
    e.mem.set_u32(HIGHEST, highest);
    e.mem.set_u32(NORTH_FORM, 0x071b_0000);
    let north = if p.north == 0 {
        0
    } else {
        let r = junk(e, 0x40);
        e.mem.set_u32(r + 0x24 + 8, NORTH_ANGLES[p.north - 1]);
        r
    };
    e.mem.set_u32(NORTH_ANSWER, north);
    // The camera the trees' update gets back: its world rotation and translate distinct floats.
    let restore = object(e, vtable, 1);
    for (word, at) in (0u16..).zip((CAMERA_WORLD..CAMERA_WORLD_END).step_by(4)) {
        e.mem
            .set_f32(restore + at, f32::from(word).mul_add(1.25, -3.5));
    }
    e.mem.set_u32(RESTORE_ANSWER, restore);
    e.mem.set_u32(NO_CAMERA, u32::from(p.no_camera));
    e.mem.set_u32(NO_ACCUMULATOR, u32::from(p.no_accumulator));
    e.mem.set_u32(NO_NODE, u32::from(p.no_node));
    // Where the exe reads or writes through a null pointer, the page is there for both sides, its
    // first word the shared vtable: the refused camera's members and its update's downward pass, the
    // null precipitation node culled when the sky has a node, and the texture slots of an empty
    // picture (no second texture, or an interior without a 3D) emptied by the getters.
    let empty_picture = !p.textures[1] || (p.interior && !(p.loaded && p.root));
    if p.no_camera || (p.sky_node && !p.precipitation) || empty_picture {
        e.map(0, 0x1000);
        e.mem.set_u32(0, vtable);
    }

    let cell = junk(e, 0xe0);
    e.mem.set_u8(cell + 0x24, 0x6a | u8::from(p.interior));
    let data = junk(e, 0x10);
    e.mem.set_u32(data, p.grid[0]);
    e.mem.set_u32(data + 4, p.grid[1]);
    e.mem.set_u32(cell + 0x48, data);
    let loaded = if p.loaded {
        let loaded = junk(e, 0x20);
        let root = if p.root {
            let root = object(e, vtable, 1);
            let children = junk(e, 0x20);
            for (bit, index) in [0, 1, 2, 6].into_iter().enumerate() {
                let child = node(e, p.children & (1 << bit) != 0, (p.culled >> bit) & 1);
                e.mem.set_u32(children + 4 * index, child);
            }
            e.mem.set_u32(root + CHILDREN + 4, children);
            let bound = junk(e, 0x10);
            let (center_z, radius) = BOUNDS[p.bound];
            for (i, w) in [0x4480_0001, 0xc4a0_0003, center_z, radius]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(bound + 4 * i as u32, *w);
            }
            e.mem.set_u32(root + BOUND, bound);
            root
        } else {
            0
        };
        e.mem.set_u32(loaded, root);
        loaded
    } else {
        0
    };
    e.mem.set_u32(cell + 0xc4, loaded);

    let out = junk(e, 4);
    let held = if p.out { object(e, vtable, 1) } else { 0 };
    e.mem.set_u32(out, held);
    [cell, out]
}

/// What every Diff of a function that reaches the pictures' callers names and leaves to stand-ins.
trait PictureCase {
    fn picture_families(self) -> Diff;
    fn whole_picture_case(self) -> Diff;
}

impl PictureCase for Diff {
    /// The families whose typed calls go direct in every picture test.
    fn picture_families(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            // The game update family's cell grid reads the cell's exterior data in place where its
            // translation asks `005445d0`.
            .ignore_calls(&[0x0054_45d0])
            .family(&dispatch::DISPATCH)
            .family(&animation::ANIMATION)
            .family(&ai::AI)
            .family(&game_update::GAME_UPDATE)
            .family(&multibound::MULTIBOUND)
            .family(&render::RENDER)
            .family(&shader::SHADER)
            .family(&extra_data::EXTRA_DATA)
            .family(&ai_queries::AI_QUERIES)
            .family(&scripts::SCRIPTS)
    }

    /// The pictures and their callers: the scene family's node constructor and updates run as
    /// their translations and the culling family's camera constructor stands in, so the typed calls
    /// into those two families go by address.
    fn whole_picture_case(self) -> Diff {
        self.picture_families()
            .goes_by_address(SCENE_AND_CULLING)
            .max_cases(SEEDS.len())
    }
}

/// `0054e640` against its translation over the seeds' worlds.
#[test]
fn exterior_local_map_texture() {
    Diff::new(entry!(
        0x0054_e640,
        local_map::exterior_local_map_texture(u32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| picture_world(e, Picture::draw(case.word(0)), true).to_vec())
    .run()
    .assert_same();
}

/// `0054e750` against its translation over the seeds' worlds, the grid passed on from the seed.
#[test]
fn interior_local_map_texture() {
    Diff::new(entry!(
        0x0054_e750,
        local_map::interior_local_map_texture(u32, i32, i32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let p = Picture::draw(case.word(0));
        let [cell, out] = picture_world(e, p, true);
        vec![cell, p.grid[1], p.grid[0], out]
    })
    .run()
    .assert_same();
}

/// `0054ee80` against its translation over the seeds' worlds.
#[test]
fn take_exterior_local_map_picture() {
    Diff::new(entry!(
        0x0054_ee80,
        local_map::take_exterior_local_map_picture(u32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| picture_world(e, Picture::draw(case.word(0)), true).to_vec())
    .run()
    .assert_same();
}

/// `0054f500` against its translation over the seeds' worlds and their grids.
#[test]
fn take_interior_local_map_picture() {
    Diff::new(entry!(
        0x0054_f500,
        local_map::take_interior_local_map_picture(u32, i32, i32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let p = Picture::draw(case.word(0));
        let [cell, out] = picture_world(e, p, true);
        vec![cell, p.grid[0], p.grid[1], out]
    })
    .run()
    .assert_same();
}

/// `0054e830` against its translation over the seeds' worlds, with the scene and culling families'
/// typed calls direct.
#[test]
fn take_local_map_picture() {
    Diff::new(entry!(
        0x0054_e830,
        local_map::take_local_map_picture(u32, u32, u32)
    ))
    .picture_families()
    .family(&scene::SCENE)
    .family(&culling::CULLING)
    // The scene family's trees setting reads its value in place where its translation asks the
    // setting's getter.
    .ignore_calls(&[0x0040_8d60])
    .max_cases(SEEDS.len())
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let [cell, out] = picture_world(e, Picture::draw(case.word(0)), false);
        vec![cell, 0x0713_5790 + case.word(0), out]
    })
    .run()
    .assert_same();
}

/// Which branches one seed reaches: the counts of the steps and the objects destroyed, on the
/// translation of `addr`.
fn reached(addr: u32, seed: u32) -> ([u32; STEPS], u32) {
    let mut e = Engine::new_untyped_for_test();
    let p = Picture::draw(seed);
    let [cell, out] = picture_world(&mut e, p, true);
    let words = if addr == INTERIOR_TEXTURE {
        args![cell, p.grid[0], p.grid[1], out]
    } else {
        args![cell, out]
    };
    e.call(addr, &words);
    let counts = std::array::from_fn(|k| e.mem.u32(COUNTS + 4 * k as u32));
    (counts, e.mem.u32(DESTROYED))
}

/// The seeds reach every branch of the two getters and the pictures under them: exterior and
/// interior cells, an interior without loaded data or a 3D, both textures or one missing, the main
/// pass and the other, the cell's child 6 drawn or not, the north reference turning the camera or
/// not (+0, -0 and a NaN among the angles), a refused camera and accumulator, and objects destroyed.
#[test]
fn the_picture_seeds_reach_every_branch() {
    let mut steps = [0u32; STEPS];
    let (mut drawn, mut undrawn, mut child_drawn, mut turned, mut unturned) = (0, 0, 0, 0, 0);
    let (mut main, mut other, mut no_camera, mut no_accumulator, mut destroyed) = (0, 0, 0, 0, 0);
    let (mut no_3d, mut pictures) = (0, [0; 2]);
    for &seed in SEEDS {
        let p = Picture::draw(seed);
        for (i, addr) in [EXTERIOR_TEXTURE, INTERIOR_TEXTURE].into_iter().enumerate() {
            let (counts, gone) = reached(addr, seed);
            for (sum, n) in steps.iter_mut().zip(counts) {
                *sum += n;
            }
            destroyed += gone;
            let taken = counts[DETACHED as usize] != 0;
            assert_eq!(
                taken,
                (i == 1) == p.interior && (i == 0 || (p.loaded && p.root)),
                "seed {seed}: the picture of {addr:08x} taken or not as the cell says"
            );
            if !taken {
                no_3d += u32::from(i == 1 && p.interior);
                continue;
            }
            pictures[i] += 1;
            let both = p.textures[0] && p.textures[1];
            assert_eq!(counts[DRAWN as usize], u32::from(both), "seed {seed}");
            if both {
                drawn += 1;
                child_drawn += u32::from(counts[ACCUMULATED as usize] == 2);
                main += u32::from(counts[MAIN_TARGET as usize] == 2);
                other += u32::from(counts[OTHER_TARGET as usize] == 2);
                no_accumulator += u32::from(p.no_accumulator);
            } else {
                undrawn += 1;
            }
            no_camera += u32::from(p.no_camera);
            if i == 1 {
                turned += u32::from(counts[TURNED_NORTH as usize] != 0);
                unturned += u32::from(p.north != 0 && counts[TURNED_NORTH as usize] == 0);
            }
        }
    }
    for k in [
        DRAWN,
        ACCUMULATED,
        MAIN_TARGET,
        OTHER_TARGET,
        EFFECT_RENDERED,
        RETURNED,
        TURNED_NORTH,
        TREE_WALK,
        TREES_UPDATED,
        ATTACHED,
        DETACHED,
        UPDATED,
        ADJUSTED,
        MODE_SET,
    ] {
        assert!(steps[k as usize] > 0, "no seed reaches step {k}: {steps:?}");
    }
    assert!(pictures.iter().all(|n| *n >= 4), "pictures {pictures:?}");
    assert!(no_3d > 0, "no interior without a 3D");
    assert!(drawn > 0 && undrawn > 0, "drawn {drawn}, undrawn {undrawn}");
    assert!(
        child_drawn > 0 && child_drawn < drawn,
        "child 6 {child_drawn}"
    );
    assert!(main > 0 && other > 0, "main {main}, other {other}");
    assert!(
        turned > 0 && unturned > 0,
        "turned {turned}, unturned {unturned}"
    );
    assert!(
        no_camera > 0 && no_accumulator > 0,
        "refusals {no_camera} {no_accumulator}"
    );
    assert!(destroyed > 0, "no object destroyed");
}

/// The seed's picture with the temporary node's allocation refused and nothing else that maps page
/// 0: the camera and accumulator made, both textures, the sky's precipitation node there and an
/// interior's 3D loaded.
fn refused_node(seed: u32, interior: bool) -> Picture {
    Picture {
        interior,
        loaded: true,
        root: true,
        textures: [true, true],
        sky_node: true,
        precipitation: true,
        no_camera: false,
        no_accumulator: false,
        no_node: true,
        ..Picture::draw(seed)
    }
}

/// Both pictures with the temporary node's allocation refused (`0054f07b` to `0054f0b0` and
/// `0054f793` to `0054f7c8`): the node constructor is skipped and the null node is kept, so both
/// sides stop alike at its vtable read (`0054f0ff` and `0054f817`), with page 0 unmapped.
#[test]
fn a_refused_node_stops_at_the_null_node() {
    Diff::new(entry!(
        0x0054_ee80,
        local_map::take_exterior_local_map_picture(u32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| picture_world(e, refused_node(case.word(0), false), true).to_vec())
    .expect_stops(|_| true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_f500,
        local_map::take_interior_local_map_picture(u32, i32, i32, u32)
    ))
    .whole_picture_case()
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let p = refused_node(case.word(0), true);
        let [cell, out] = picture_world(e, p, true);
        vec![cell, p.grid[0], p.grid[1], out]
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
}

/// The far plane of the camera of one picture on the translation, under `control`.
fn camera_far(addr: u32, p: Picture, control: u16) -> f32 {
    let mut e = Engine::new_untyped_for_test();
    let [cell, out] = picture_world(&mut e, p, true);
    set_x87_control_word(&mut e, control);
    let words = if addr == INTERIOR_PICTURE {
        args![cell, p.grid[0], p.grid[1], out]
    } else {
        args![cell, out]
    };
    e.call(addr, &words);
    e.mem.f32(e.mem.u32(CAMERA_MADE) + CAMERA_FAR)
}

/// The frustum's far plane (`FLD`, `FSUB dword`, `FADD qword`, `FSTP dword`) at the heights and
/// bound whose sum rounds once at 53 bits and twice at 24: the main thread's and the other threads'
/// precision store different floats, and the native side matches each.
#[test]
fn far_plane_rounds_by_thread() {
    let exterior = Picture {
        interior: false,
        heights: HEIGHTS_ROUNDING,
        no_camera: false,
        ..Picture::draw(0)
    };
    let interior = Picture {
        interior: true,
        loaded: true,
        root: true,
        bound: BOUNDS_ROUNDING,
        no_camera: false,
        ..Picture::draw(0)
    };
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x0054_ee80,
            local_map::take_exterior_local_map_picture(u32, u32)
        ))
        .whole_picture_case()
        .control_words(&[control])
        .inputs(&[Input::Of(&[0])])
        .setup(move |e, _| picture_world(e, exterior, true).to_vec())
        .run()
        .assert_same();
        Diff::new(entry!(
            0x0054_f500,
            local_map::take_interior_local_map_picture(u32, i32, i32, u32)
        ))
        .whole_picture_case()
        .control_words(&[control])
        .inputs(&[Input::Of(&[0])])
        .setup(move |e, _| {
            let [cell, out] = picture_world(e, interior, true);
            vec![cell, interior.grid[0], interior.grid[1], out]
        })
        .run()
        .assert_same();
    }
    let span = |exponent: i32, rest: f32| 2f32.powi(exponent) + rest;
    assert_eq!(
        camera_far(EXTERIOR_PICTURE, exterior, MAIN_THREAD),
        span(25, 8.0)
    );
    assert_eq!(
        camera_far(EXTERIOR_PICTURE, exterior, OTHER_THREADS),
        span(25, 12.0)
    );
    assert_eq!(
        camera_far(INTERIOR_PICTURE, interior, MAIN_THREAD),
        span(28, 9984.0)
    );
    assert_eq!(
        camera_far(INTERIOR_PICTURE, interior, OTHER_THREADS),
        span(28, 10016.0)
    );
}

/// The small functions' families: the scene family's counted pointers, render target groups and
/// tree manager direct.
trait SmallCase {
    fn small_case(self) -> Diff;
}

impl SmallCase for Diff {
    fn small_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .family(&dispatch::DISPATCH)
    }
}

/// `0054e710` against its translation: a rendered texture whose four slots each hold an object with
/// one or two references, or none (every combination), so the slots emptied destroy some.
#[test]
fn clear_texture_slots() {
    let masks: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    Diff::new(entry!(0x0054_e710, local_map::clear_texture_slots(u32)))
        .small_case()
        .inputs(&[Input::Of(masks)])
        .setup(|e, case| {
            stand_ins(e, false);
            let vtable = object_vtable(e);
            vec![texture(e, vtable, 1, case.word(0), false)]
        })
        .run()
        .assert_same();
}

/// `0054ede0` against its translation: no texture, a texture whose target is of the indexed kind
/// and one whose target is not, one whose first slot is empty, each with three flags.
#[test]
fn render_into() {
    let kinds: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0054_ede0, local_map::render_into(u32, u32)))
        .small_case()
        .inputs(&[Input::Of(kinds), Input::Of(&[7, 0, 0xffff_ffff])])
        .setup(|e, case| {
            stand_ins(e, false);
            let vtable = object_vtable(e);
            let t = match case.word(0) {
                0 => 0,
                1 => texture(e, vtable, 1, 0xf, true),
                2 => texture(e, vtable, 1, 0xf, false),
                _ => texture(e, vtable, 1, 0xe, true),
            };
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The tree manager the byte setters write, its bytes a pattern.
fn tree_manager(e: &mut Engine) {
    e.map(0x011d_5000, 0x1000);
    let manager = junk(e, 0x40);
    e.mem.set_u32(TREE_MANAGER, manager);
}

/// `0054ee60` against its translation: bytes 0, 1 and words whose low byte is 0 or 0xff.
#[test]
fn set_trees_on() {
    Diff::new(entry!(0x0054_ee60, local_map::set_trees_on(u8)))
        .small_case()
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x1ff])])
        .setup(|e, case| {
            tree_manager(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `0054f4d0` against its translation: bytes 0, 1 and words whose low byte is 0 or 0xff.
#[test]
fn set_trees_for_picture() {
    Diff::new(entry!(0x0054_f4d0, local_map::set_trees_for_picture(u8)))
        .small_case()
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x1ff])])
        .setup(|e, case| {
            tree_manager(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// `0054f4b0` against its translation: the fade byte 0, 1 and 0xff beside other bytes.
#[test]
fn fade_enabled() {
    Diff::new(entry!(0x0054_f4b0, local_map::fade_enabled() -> u8))
        .small_case()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            e.map(0x011a_d000, 0x1000);
            e.mem.set_u32(FADE_ENABLED - 4, PATTERN);
            e.mem.set_u32(FADE_ENABLED, 0x6b6b_6b00 | case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// `0054f4c0` against its translation: the grass node's word 0 and two others.
#[test]
fn grass_node() {
    Diff::new(entry!(0x0054_f4c0, local_map::grass_node() -> u32))
        .small_case()
        .inputs(&[Input::Of(&[0, 0x0712_3450, 0xffff_ffff])])
        .setup(|e, case| {
            e.map(0x011c_a000, 0x1000);
            e.mem.set_u32(GRASS_NODE, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// `0054f4f0` against its translation: the precipitation's counted pointer holding nothing and two
/// objects.
#[test]
fn precipitation_node() {
    Diff::new(entry!(0x0054_f4f0, local_map::precipitation_node() -> u32))
        .small_case()
        .inputs(&[Input::Of(&[0, 0x0712_3450, 0x8000_0004])])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(PRECIPITATION_NODE, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}
