//! A `CSpeedTreeRT` the real library reads: its textures, its branch geometry and its leaf levels, and
//! the model and the tree form around it.

use super::*;

pub const ALLOCATE: u32 = 0x00aa_3e40;
pub const NI_ALLOCATE: u32 = 0x00aa_13e0;
/// The list of the library's trees, left empty.
const UNIQUE_TREES: u32 = 0x011f_8bdc;
pub const CAMERA_POSITION: u32 = 0x011f_8e9c;
pub const CAMERA_DIRECTION: u32 = 0x011f_8eac;

pub const MODEL_TREE: u32 = 0x0c;
pub const MODEL_BRANCH_DATA: u32 = 0x14;
pub const MODEL_LEAF_DATA: u32 = 0x18;
pub const MODEL_BILLBOARD: u32 = 0x1c;
pub const MODEL_LEAF_SHADER_DATA: u32 = 0x20;
pub const MODEL_BRANCH_PROPERTIES: u32 = 0x24;
pub const MODEL_LEAF_PROPERTIES: u32 = 0x28;
pub const MODEL_BRANCH_TEXTURES: u32 = 0x2c;
pub const MODEL_FROND_TEXTURE: u32 = 0x30;
pub const MODEL_BILLBOARD_TEXTURES: u32 = 0x34;
pub const MODEL_BODY: u32 = 0x38;
pub const MODEL_CURVE: u32 = 0x3c;

/// The vertices of the branch geometry and, for each level, the strips' vertices: a level's are fewer
/// than the tree's, out of order and named more than once.
pub const VERTICES: u32 = 7;
const STRIPS: [&[u16]; 3] = [&[4, 1, 1, 5, 3, 4], &[6, 2, 0], &[5, 6, 5, 2]];

/// The leaves of each level.
pub const LEAVES: [u32; 3] = [3, 0, 2];

pub fn words(e: &Engine, at: u32, values: &[u32]) {
    for (i, value) in (0u32..).zip(values) {
        e.mem.set_u32(at + 4 * i, *value);
    }
}

/// `count` floats, each its own.
fn floats(count: u32, seed: f32) -> Vec<u32> {
    (0..count)
        .map(|i| (seed + i as f32 * 0.375 + 0.1).to_bits())
        .collect()
}

fn bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// A checked `std::vector` of `data` at `at`. Answers its first element.
pub fn vector(e: &mut Engine, at: u32, data: &[u8]) -> u32 {
    let size = data.len() as u32;
    let first = dirty(e, size + 0x10);
    e.mem.write(first, data);
    let proxy = dirty(e, 8);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    words(e, at + 0xc, &[first, first + size, first + size]);
    first
}

/// The vector at `at` left without elements.
pub fn empty(e: &Engine, at: u32) {
    let first = e.mem.u32(at + 0xc);
    e.mem.set_u32(at + 0x10, first);
}

/// A `std::string` at `at`.
pub fn string(e: &mut Engine, at: u32, text: &[u8]) {
    let length = text.len() as u32;
    let target = if length < 16 {
        at + 4
    } else {
        let block = dirty(e, length + 1);
        e.mem.set_u32(at + 4, block);
        block
    };
    e.mem.write(target, text);
    e.mem.set_u8(target + length, 0);
    words(e, at + 0x14, &[length, length.max(15)]);
}

fn cstring(e: &mut Engine, text: &[u8]) -> u32 {
    let at = dirty(e, text.len() as u32 + 1);
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// What the real `atan2` reads: its descriptor with the handler of each argument class, the `FXAM`
/// classes and the two extended constants.
pub fn atan2_tables(e: &mut Engine) {
    const DESCRIPTOR: u32 = 0x011c_26a0;
    e.mem.write(DESCRIPTOR, b"\x05atan2");
    e.mem.write(DESCRIPTOR + 0xd, &[2, 0x10]);
    words(
        e,
        DESCRIPTOR + 0x10,
        &[
            0x00ed_7cbc,
            0x00ed_7d38,
            0x00ed_268f,
            0x00ed_7d15,
            0x00ed_7d15,
            0x00ed_7d15,
            0x00ed_268f,
            0x00ed_7d15,
            0x00ed_268d,
            0x00ed_268d,
            0x00ed_26b7,
            0x00ed_268d,
            0x00ed_7d38,
            0x00ed_7d38,
            0x00ed_268f,
            0x00ed_26f6,
        ],
    );
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
    e.mem.set_u64(0x011c_1d00, 0xc000_0000_0000_0000);
    e.mem.set_u16(0x011c_1d08, 0xffff);
    e.mem.set_u64(0x011c_1d0a, 0xc90f_daa2_2168_c235);
    e.mem.set_u16(0x011c_1d12, 0x3fff);
}

/// The constants, strings and globals the model and the library read, and the library's callees.
pub fn tree_world(e: &mut Engine) {
    world(e);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0101_e000,
        0x0101_f000,
        0x0102_2000,
        0x0102_3000,
        0x0102_4000,
        0x0102_b000,
        0x0106_6000,
        0x010a_4000,
        0x010a_5000,
        0x010f_2000,
        0x011a_9000,
        0x011a_d000,
        0x011c_1000,
        0x011c_2000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
        0x011f_8000,
    ] {
        e.map(page, 0x1000);
    }
    for (at, value) in [
        (0x0101_1588, 0.5),
        (0x0101_1590, 2.0),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_a6b0, -1.0),
        (0x0101_e568, 255.0),
        (0x0102_40c0, 64.0),
        (0x0106_6808, 90.0),
        (0x010a_4d90, f64::from_bits(0x404c_a5dc_2000_0000)),
    ] {
        e.mem.set_f64(at, value);
    }
    for (at, value) in [
        (0x0101_2054, -1.0),
        (0x0101_6248, 0.5),
        (0x0102_295c, -0.5),
        (0x0102_3cd8, 255.0),
        (0x0106_682c, 0.99),
        (0x010a_4d88, 84.0),
        (0x011a_9484, 0.0),
        (0x011a_9488, 0.0),
        (0x011a_948c, 1.0),
        (0x011a_d11c, 30.0),
        (0x011a_d120, 60.0),
        (0x011a_d124, 33.0),
    ] {
        e.mem.set_f32(at, value);
    }
    for (at, text) in [
        (0x0101_1584, &b""[..]),
        (0x0101_f6b8, b"_n"),
        (0x0102_bf34, b"STBB"),
        (0x0106_6784, b"Textures\\Trees\\Leaves\\"),
        (0x0106_679c, b"Textures\\Trees\\Branches\\"),
        (0x0106_6810, b".NIF"),
        (0x0106_6818, b"Data\\Meshes\\Trees"),
    ] {
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
    }
    words(
        e,
        CAMERA_POSITION,
        &[11.0f32, -12.5, 13.25].map(f32::to_bits),
    );
    words(
        e,
        CAMERA_DIRECTION,
        &[0.5f32, -0.75, 0.25].map(f32::to_bits),
    );
    stand_in(e, 0x00ec_9610, 2, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            st0: x.asin(),
            ..Ret::default()
        }
    });
    atan2_tables(e);
    // The control word `sin` and `cos` run under.
    e.mem.set_u16(0x010f_2a98, 0x027f);
    for lock in [0x00fd_f05c, 0x00fd_f100] {
        stand_in(e, lock, 1, |_, _| Ret::default());
    }
    vector(e, UNIQUE_TREES, &[]);
    stand_in(e, 0x00aa_1070, 1, |e, a| dirty(e, a[0]).into_ret());
    for (free, words) in [(0x00aa_10f0, 1), (0x00aa_4060, 2)] {
        stand_in(e, free, words, |_, _| Ret::default());
    }
    // `NiGeometryData`'s consistency and additional data.
    for setter in [0x00a6_7050, 0x00a6_7260] {
        stand_in(e, setter, 2, |_, _| Ret::default());
    }
}

/// The branch geometry: [`VERTICES`] vertices and a strip for each of `levels` levels.
fn branches(e: &mut Engine, levels: u32) -> u32 {
    let geometry = dirty(e, 0x190);
    e.mem.set_u16(geometry + 0x20, levels as u16);
    for (at, per_vertex, seed) in [
        (0x88, 3, 100.0),
        (0xb8, 3, 200.0),
        (0xd0, 3, 300.0),
        (0xe8, 3, 400.0),
        (0x100, 2, 500.0),
        (0x148, 2, 600.0),
        (0x160, 1, 0.5),
    ] {
        let values = floats(VERTICES * per_vertex, seed);
        vector(e, geometry + at, &bytes(&values));
    }
    let colours: Vec<u32> = (0..VERTICES)
        .map(|i| 0x8040_0020 + 0x2100 * i + i)
        .collect();
    vector(e, geometry + 0x70, &bytes(&colours));
    let matrices: Vec<u8> = (0..VERTICES).map(|i| 3 + 41 * i as u8).collect();
    vector(e, geometry + 0x178, &matrices);
    let rows = vec![DIRTY; levels as usize * 0x18];
    let lengths = vector(e, geometry + 0x40, &rows);
    let strips = vector(e, geometry + 0x58, &rows);
    for level in 0..levels {
        let indices = STRIPS[level as usize];
        // A second strip, which the game leaves out.
        let both = indices.len() as u32 | 2 << 16;
        vector(e, lengths + level * 0x18, &both.to_le_bytes());
        let strip = dirty(e, 0x20);
        for (i, index) in (0u32..).zip(indices) {
            e.mem.set_u16(strip + 2 * i, *index);
        }
        let other = dirty(e, 0x20);
        vector(e, strips + level * 0x18, &bytes(&[strip, other]));
    }
    geometry
}

/// The leaf geometry: the leaves of `levels` levels.
fn leaves(e: &mut Engine, levels: u32) -> u32 {
    let geometry = dirty(e, 0x30);
    let wind = dirty(e, 0x44);
    let offsets = dirty(e, 4);
    let blocks = dirty(e, 0x10);
    let [dimensions, origins] = [[2.0f32, 3.0, 0.5], [0.25, 0.125, -0.5]].map(|point| {
        let at = dirty(e, 12);
        words(e, at, &point.map(f32::to_bits));
        at
    });
    let records = dirty(e, 0x44 * levels.max(1));
    words(e, geometry + 4, &[wind, 1, offsets, blocks]);
    words(
        e,
        geometry + 0x1c,
        &[1, dimensions, origins, levels, records],
    );
    for level in 0..levels {
        let corners = dirty(e, 0x80);
        e.mem.set_u32(blocks + 4 * level, corners);
        let count = LEAVES[level as usize];
        let record = records + 0x44 * level;
        e.mem.set_u16(record + 0xc, count as u16);
        let seed = 10.0 * level as f32;
        for (at, per_leaf, seed) in [
            (0x18, 3, 100.0 + seed),
            (0x28, 3, 200.0 + seed),
            (0x34, 1, 0.25 + seed),
        ] {
            let values = floats(count * per_leaf, seed);
            let array = dirty(e, 4 * count * per_leaf + 4);
            words(e, array, &values);
            e.mem.set_u32(record + at, array);
        }
        let colours = dirty(e, 0x10);
        // The shades of 1.0, the next below and one in the middle.
        words(e, colours, &[0x1122_ff44, 0x5566_fe77, 0x88ff_3499]);
        e.mem.set_u32(record + 0x24, colours);
        for (at, seed) in [(0x14, 5u32), (0x38, 0x31)] {
            let array = dirty(e, 8);
            for leaf in 0..count {
                e.mem
                    .set_u8(array + leaf, (seed + 60 * leaf + 7 * level) as u8);
            }
            e.mem.set_u32(record + at, array);
        }
        let maps = dirty(e, 0x10);
        for leaf in 0..count {
            let values = floats(8, 0.01 + leaf as f32 * 4.0 + 0.5 * level as f32);
            let map = dirty(e, 0x20);
            words(e, map, &values);
            e.mem.set_u32(maps + 4 * leaf, map);
        }
        e.mem.set_u32(record + 0x1c, maps);
        e.mem.set_u8(record + 0x3c, 0);
    }
    geometry
}

/// Where the parts of a SpeedTree are.
pub const TREE_BRANCHES: u32 = 4;
pub const TREE_LEAVES: u32 = 8;
pub const TREE_WIND: u32 = 0x10;

/// A SpeedTree with the levels and the leaf textures given.
pub fn speed_tree(e: &mut Engine, branch_levels: u32, leaf_levels: u32, maps: &[&[u8]]) -> u32 {
    let tree = dirty(e, 0xa0);
    let engine = dirty(e, 0x200);
    e.mem.set_f32(engine + 0x14, 0.5);
    e.mem.set_u32(engine + 0x78, branch_levels);
    e.mem.set_u32(engine + 0xd8, leaf_levels);
    string(e, engine + 0x24, b"Bark01.tga");
    let textures = vector(e, engine + 0xa4, &vec![DIRTY; 0x54 * maps.len()]);
    for (map, name) in (0u32..).zip(maps) {
        string(e, textures + 0x54 * map + 0x14, name);
    }
    let fronds = dirty(e, 0x80);
    let frond_textures = vector(e, fronds + 0x50, &[DIRTY; 0x2c]);
    string(e, frond_textures, b"Frond.tga");
    let branch_geometry = branches(e, branch_levels);
    let leaf_geometry = leaves(e, leaf_levels);
    let wind = dirty(e, 0x44);
    words(e, wind + 0x3c, &[1.75f32, 0.625].map(f32::to_bits));
    for (at, part) in [
        (0, engine),
        (TREE_BRANCHES, branch_geometry),
        (TREE_LEAVES, leaf_geometry),
        (TREE_WIND, wind),
        (0x2c, 0),
        (0x30, 0),
        (0x34, 0),
        (0x4c, 0),
        (0x50, 0),
        (0x5c, fronds),
    ] {
        e.mem.set_u32(tree + at, part);
    }
    e.mem.set_f32(tree + 0x1c, 0.2);
    e.mem.set_f32(tree + 0x20, 1.5);
    e.mem.set_f32(tree + 0x24, 0.3);
    e.mem.set_f32(tree + 0x28, 0.25);
    tree
}

/// A counted object of `size` bytes whose vtable logs every slot the model calls.
pub fn object(e: &mut Engine, size: u32, references: u32) -> u32 {
    let object = counted(e, references);
    let vtable = e.mem.u32(object);
    let larger = dirty(e, 0x200);
    e.mem.set_u32(larger + 4, e.mem.u32(vtable + 4));
    for (slot, words) in [(0x94u32, 3), (0xdc, 2), (0xe4, 2), (0xec, 5), (0x100, 3)] {
        let at = 0x00ff_6000 + slot;
        // The second texture set name is compared as what the stack word points at.
        let logged = if slot == 0x94 { 2 } else { words };
        stand_in(e, at, logged, |_, _| Ret::default());
        e.mem.set_u32(larger + slot, at);
    }
    let additional = 0x00ff_60f4;
    stand_in(e, additional, 2, |e, a| {
        (e.mem.u32(a[0] + 8) + 0x10).into_ret()
    });
    e.mem.set_u32(larger + 0xf4, additional);
    let at = dirty(e, size.max(0x10));
    words(e, at, &[larger, references, at + 0x11]);
    at
}

/// Stands in for the constructor at `at`: logs `words` words and answers an object that is not the
/// block it was handed.
pub fn constructor(e: &mut Engine, at: u32, words: usize, size: u32) {
    stand_in(e, at, words, move |e, _| object(e, size, 0).into_ret());
}

/// Makes the Ni allocator fail for blocks of `size` bytes. What the exe then does to a null object
/// lands in page 0.
pub fn fail_allocation(e: &mut Engine, size: u32) {
    e.map(0, 0x1000);
    e.mem.write(0, &[DIRTY; 0x200]);
    let null = object(e, 0x10, 7);
    e.mem.set_u32(0, e.mem.u32(null));
    stand_in(e, NI_ALLOCATE, 1, move |e, a| {
        if a[0] == size {
            Ret::default()
        } else {
            dirty(e, a[0]).into_ret()
        }
    });
}

/// A base model of the tree, its pointers and arrays null.
pub fn model(e: &mut Engine, tree: u32) -> u32 {
    let model = dirty(e, 0x50);
    words(e, model, &[0x0106_6768, 1, 1, tree]);
    for at in (0x10..=MODEL_BODY).step_by(4) {
        e.mem.set_u32(model + at, 0);
    }
    e.mem.set_f32(model + MODEL_CURVE, 0.4);
    model
}

/// A tree form whose slots answer `values`: the curve scalar, the bud angles, the dimmings and the
/// rock and rustle speeds. Its leaf texture is `leaf` and its model `path`.
pub fn form(e: &mut Engine, values: [f64; 7], leaf: &[u8], path: &[u8]) -> u32 {
    let form = dirty(e, 0x100);
    let vtable = dirty(e, 0x200);
    e.mem.set_u32(form, vtable);
    for (slot, value) in [0x194u32, 0x19c, 0x1a4, 0x1ac, 0x1b4, 0x1c4, 0x1cc]
        .into_iter()
        .zip(values)
    {
        let at = 0x00ff_7000 + slot;
        stand_in(e, at, 1, move |_, _| Ret {
            st0: value,
            ..Ret::default()
        });
        e.mem.set_u32(vtable + slot, at);
    }
    let text = if leaf.is_empty() { 0 } else { cstring(e, leaf) };
    e.mem.set_u32(form + 0x4c, text);
    e.mem.set_u16(form + 0x50, leaf.len() as u16);
    e.mem.set_u16(form + 0x52, leaf.len() as u16 + 1);
    let get_model = 0x00ff_7014;
    let path = cstring(e, path);
    stand_in(e, get_model, 1, move |_, _| path.into_ret());
    let component = dirty(e, 0x20);
    e.mem.set_u32(component + 0x14, get_model);
    e.mem.set_u32(form + 0x30, component);
    form
}

/// Values for [`form`] that a float does not hold exactly.
pub const FORM_VALUES: [f64; 7] = [0.7, 12.1, 48.3, 0.35, 0.6, 1.3, 2.9];
