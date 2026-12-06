use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{BGSTerrainChunk, BGSTerrainNode};
use crate::scene;

// Typed from 006fb150
pub fn node_is_persistent(e: &mut Engine, node: Ptr<BGSTerrainNode>) -> u8 {
    e.get(node, BGSTerrainNode::persistent)
}

fn set_geometry_culled(e: &mut Engine, this: Ptr<BGSTerrainChunk>, culled: u8) {
    for field in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::reflected_water,
    ] {
        let slot = this.addr().wrapping_add(field.off);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(geometry), culled)
            );
        }
    }
}

// Typed from 006fb6e0
pub fn hide_geometry(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    set_geometry_culled(e, this, 1);
}

// Typed from 006fb760
pub fn show_geometry(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    set_geometry_culled(e, this, 0);
}

// Typed from 006fb940
/// Stores the lighting property's three blend weights.
pub fn set_blend_weights(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    e.mem
        .set_u32(this.addr().wrapping_add(0xf0), x87_quiet_bits(x.to_bits()));
    e.mem
        .set_u32(this.addr().wrapping_add(0xf4), x87_quiet_bits(y.to_bits()));
    e.mem
        .set_u32(this.addr().wrapping_add(0xf8), x87_quiet_bits(z.to_bits()));
}

// Typed from 006fbfe0
/// BSSegmentedTriShape::GetNumSegments (Xbox PDB).
pub fn num_segments(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(0xcd)) != 0 {
        1
    } else {
        e.mem.u32(this.addr().wrapping_add(0xc8))
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_b150, node_is_persistent(Ptr<BGSTerrainNode>) -> u8),
        entry!(0x006f_b6e0, hide_geometry(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_b760, show_geometry(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_b940, set_blend_weights(Ptr, f32, f32, f32)),
        entry!(0x006f_bfe0, num_segments(Ptr) -> u32),
    ]
}
