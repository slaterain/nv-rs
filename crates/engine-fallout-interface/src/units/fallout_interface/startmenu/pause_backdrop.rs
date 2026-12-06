//! Widens the pause backdrop's three meshes without changing their height.
//!
//! A fix of the `fixes` preset (`bPauseBackdropCovers`,
//! `crates/host/src/pause_backdrop_covers.rs`): **not 1:1 with FalloutNV.exe**; in the `vanilla`
//! preset nothing here runs.

use crate::prelude::*;

// The 1.4.0.525 PauseScreen01.NIF uses two additive meshes (Glare and Slide01)
// and one multiply mesh (Slide02). Give all three the same horizontal scale
// to keep the CRT artwork and the vignette aligned. Their original transforms,
// UVs and vertex Y/Z coordinates stay untouched.
const MASK_STRIP: &[u16] = &[0, 1, 2, 3, 2, 4, 5];
const CRT_STRIP: &[u16] = &[0, 1, 2, 3, 3, 4, 4, 5, 6, 7];
const HALF_MASK_WIDTH: f32 = 640.0;
const OVERSCAN: f64 = 4.0; // Interface units per side, past pixel and mask edges.
const NBT_METHOD: u32 = 0x1000; // Separate normal, binormal and tangent arrays.

struct Layer {
    name: &'static [u8],
    strip: &'static [u16],
    x: &'static [f32],
    y: &'static [f32],
}

const LAYERS: [Layer; 3] = [
    Layer {
        name: b"Slide02",
        strip: MASK_STRIP,
        x: &[-640.0, -640.0, 0.0, 0.0, 640.0, 640.0],
        y: &[363.0, -363.0, 363.0, -363.0, -363.0, 363.0],
    },
    Layer {
        name: b"Slide01",
        strip: CRT_STRIP,
        x: &[0.0, 0.0, -640.0, -640.0, 640.0, 0.0, 640.0, 0.0],
        y: &[-363.0, 363.0, -363.0, 363.0, 363.0, 363.0, -363.0, -363.0],
    },
    Layer {
        name: b"Glare",
        strip: MASK_STRIP,
        x: &[-640.0, -640.0, 0.0, 0.0, 640.0, 640.0],
        y: &[363.0, -363.0, 363.0, -363.0, -363.0, 363.0],
    },
];

/// The vanilla mesh's outer X coordinate for an ultrawide interface. A 16:9
/// or narrower interface keeps its original geometry.
fn outer_x(width: f32, height: f32) -> Option<f32> {
    if !width.is_finite() || !height.is_finite() || height <= 0.0 {
        return None;
    }
    let nominal_width = f64::from(height) * 16.0 / 9.0;
    // Allow one float unit of relative error in the interface dimensions.
    if f64::from(width) <= nominal_width * (1.0 + f64::from(f32::EPSILON)) {
        return None;
    }
    let x = f64::from(HALF_MASK_WIDTH) * (f64::from(width) + 2.0 * OVERSCAN) / nominal_width;
    let x = x as f32;
    x.is_finite().then_some(x)
}

/// `004aae30` finds the named object below the tile's model.
const FIND_OBJECT: u32 = 0x004a_ae30;
/// RTTI vtables for `NiTriStrips` and `NiTriStripsData`.
const TRI_STRIPS_VTABLE: u32 = 0x0109_cd44;
const STRIPS_DATA_VTABLE: u32 = 0x0109_d8ac;
/// `NiGeometry::m_spModelData` (Xbox PDB).
const MODEL_DATA: u32 = 0xb8;
/// Gamebryo's array allocator, free and object allocator.
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
/// `NiTriStripsData` constructor and `NiGeometry::SetModelData`.
const STRIPS_DATA_CONSTRUCT: u32 = 0x00a7_5dc0;
const SET_MODEL_DATA: u32 = 0x00a8_0680;

pub(super) fn extend_layers(e: &mut Engine, model: Ptr, width: f32, height: f32) {
    let Some(x) = outer_x(width, height) else {
        return;
    };
    let mut originals = [(0, [0; 6]); LAYERS.len()];
    for (layer, original) in LAYERS.iter().zip(&mut originals) {
        let geometry = e.with_stack(8, |e, name| {
            e.mem.set_cstr(name.addr(), layer.name);
            e.call(FIND_OBJECT, &args![model, name]).u32()
        });
        if geometry == 0 || e.mem.u32(geometry) != TRI_STRIPS_VTABLE {
            return;
        }
        // Validate every layer before changing any of them, so replacement
        // geometry from a menu mod does not produce a partly widened backdrop.
        let Some(source) = original_arrays(e, e.mem.u32(geometry + MODEL_DATA), layer) else {
            return;
        };
        *original = (geometry, source);
    }
    for (layer, (geometry, source)) in LAYERS.iter().zip(originals) {
        if !replace_data(e, geometry, source, layer, x) {
            return;
        }
    }
}

fn replace_data(e: &mut Engine, geometry: u32, source: [u32; 6], layer: &Layer, x: f32) -> bool {
    let count = layer.x.len() as u32;
    let indices_count = layer.strip.len() as u32;
    let colors_size = if source[2] == 0 { 0 } else { count * 16 };
    let sizes = [
        count * 12,
        count * 36,
        colors_size,
        count * 8,
        2,
        indices_count * 2,
    ];
    let mut arrays = [0; 6];
    for (i, size) in sizes.into_iter().enumerate() {
        if size == 0 {
            continue;
        }
        let array = e.call(NI_ALLOC, &args![size]).u32();
        if array == 0 {
            free_arrays(e, &arrays);
            return false;
        }
        arrays[i] = array;
        e.mem.write(array, &e.mem.bytes(source[i], size));
    }
    let data = e.call(NI_NEW, &args![0x50u32]).u32();
    if data == 0 {
        free_arrays(e, &arrays);
        return false;
    }
    let [vertices, normals, colors, uv, lengths, indices] = arrays;
    widen_vertices(e, vertices, layer.x, x);

    // The arrays are copied so other clones keep the original data. The strips
    // object itself may be the model cache's, so the widened mesh is kept for the
    // session; the vertex check refuses a second pass. The constructor takes
    // ownership and computes the new bound.
    let data = e
        .call(
            STRIPS_DATA_CONSTRUCT,
            &args![
                data,
                count,
                vertices,
                normals,
                colors,
                uv,
                1u32,
                NBT_METHOD,
                indices_count - 2,
                1u32,
                lengths,
                indices
            ],
        )
        .u32();
    e.call(SET_MODEL_DATA, &args![geometry, data]);
    true
}

/// Check the mask/artwork's class, vanilla strip topology and vertex order.
/// A replacement NIF or an already updated mesh is left alone.
fn original_arrays(e: &Engine, data: u32, layer: &Layer) -> Option<[u32; 6]> {
    // NiGeometryData (Xbox PDB): vertex count, data flags and additional data.
    // NiTriStripsData (Xbox PDB): m_usStrips at +0x44.
    if data == 0
        || e.mem.u32(data) != STRIPS_DATA_VTABLE
        || usize::from(e.mem.u16(data + 0x08)) != layer.x.len()
        || u32::from(e.mem.u16(data + 0x0c)) != (NBT_METHOD | 1)
        || e.mem.u32(data + 0x30) != 0
        || e.mem.u16(data + 0x44) != 1
    {
        return None;
    }
    let lengths = e.mem.u32(data + 0x48);
    let lists = e.mem.u32(data + 0x4c);
    if lengths == 0
        || lists == 0
        || usize::from(e.mem.u16(lengths)) != layer.strip.len()
        || layer
            .strip
            .iter()
            .enumerate()
            .any(|(i, &v)| e.mem.u16(lists + 2 * i as u32) != v)
    {
        return None;
    }
    // NiGeometryData (Xbox PDB): vertices, normals, optional vertex colors, and UVs.
    let [vertices, normals, colors, uv] =
        [0x20, 0x24, 0x28, 0x2c].map(|offset| e.mem.u32(data + offset));
    if vertices == 0 || normals == 0 || uv == 0 {
        return None;
    }
    for (i, (&x, &y)) in layer.x.iter().zip(layer.y).enumerate() {
        let at = vertices + i as u32 * 12;
        if e.mem.f32(at) != x || e.mem.f32(at + 4) != y {
            return None;
        }
    }
    Some([vertices, normals, colors, uv, lengths, lists])
}

fn free_arrays(e: &mut Engine, arrays: &[u32]) {
    for &array in arrays.iter().filter(|&&ptr| ptr != 0) {
        e.call(NI_FREE, &args![array]);
    }
}

fn widen_vertices(e: &Engine, vertices: u32, original_x: &[f32], extent: f32) {
    for (i, x) in original_x.iter().enumerate() {
        e.mem
            .set_f32(vertices + i as u32 * 12, x / HALF_MASK_WIDTH * extent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widening_is_only_needed_on_ultrawide() {
        assert_eq!(outer_x(1706.6667, 960.0), None);
        assert_eq!(outer_x(1280.0, 960.0), None);
        assert_eq!(outer_x(f32::NAN, 960.0), None);
        assert_eq!(outer_x(2079.0, 0.0), None);
        assert_eq!(outer_x(2079.0, 960.0), Some(782.625));
    }

    #[test]
    fn all_three_layers_keep_y_and_z_and_widen_to_the_same_extent() {
        let mut e = Engine::new();
        for layer in &LAYERS {
            let vertices = e.mem.alloc(layer.x.len() as u32 * 12);
            for (i, (&x, &y)) in layer.x.iter().zip(layer.y).enumerate() {
                let ptr = vertices + i as u32 * 12;
                e.mem.set_f32(ptr, x);
                e.mem.set_f32(ptr + 4, y);
                e.mem.set_u32(ptr + 8, i as u32);
            }
            widen_vertices(&e, vertices, layer.x, 782.625);
            for (i, (&x, &y)) in layer.x.iter().zip(layer.y).enumerate() {
                let ptr = vertices + i as u32 * 12;
                let expected_x = if x == 0.0 {
                    0.0
                } else {
                    782.625f32.copysign(x)
                };
                assert_eq!(e.mem.f32(ptr), expected_x);
                assert_eq!(e.mem.f32(ptr + 4), y);
                assert_eq!(e.mem.u32(ptr + 8), i as u32);
            }
        }
    }
}
