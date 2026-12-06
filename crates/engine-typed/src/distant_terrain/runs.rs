use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{
    BGSDistantObjectBlockLoadTask, BGSTerrainChunk, SimpleArray, TREE_TYPE_ARRAY_VTABLE,
};
use super::tree_block;
use super::FAMILY;
use crate::{ai, scene};

// Typed from 006fa160
pub fn drop_tree_type_array(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, TREE_TYPE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006f_9c70,
        tree_block::clear_tree_types(e, this, 1)
    );
}

// Typed from 006faa30
pub fn copy_loaded_mesh(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>, out: Ptr) -> Ptr {
    let source = this.byte_add(BGSDistantObjectBlockLoadTask::mesh.off);
    Ptr::new(typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    ))
}

// Typed from 006faa90
pub fn set_morph_factor(e: &mut Engine, this: Ptr<BGSTerrainChunk>, value: f32) {
    let mesh_slot = this.addr().wrapping_add(BGSTerrainChunk::mesh.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh_slot)) == 0 {
        return;
    }
    let property = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, this.cast())
    );
    if property != 0 {
        e.mem
            .set_u32(property.wrapping_add(0x80), x87_quiet_bits(value.to_bits()));
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_a160, drop_tree_type_array(Ptr<SimpleArray>)),
        entry!(
            0x006f_aa30,
            copy_loaded_mesh(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> Ptr
        ),
        entry!(0x006f_aa90, set_morph_factor(Ptr<BGSTerrainChunk>, f32)),
    ]
}
