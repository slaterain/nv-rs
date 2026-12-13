use super::layouts::HkpExtendedMeshShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn split_key(bits: u32, key: u32) -> (u32, u32) {
    (
        (key & 0x7fff_ffff) >> (32u32.wrapping_sub(bits) & 31),
        (0xffff_ffffu32 >> (bits & 31)) & key,
    )
}
fn shape_of(container: Ptr) -> Ptr<HkpExtendedMeshShape> {
    Ptr::new(container.addr().wrapping_sub(0x10))
}
const TRIANGLE_TYPE: u32 = 3;
fn is_degenerate(e: &mut Engine, triangle: u32, result: u32) -> bool {
    let tolerance = x87_quiet_bits(e.mem.u32(DEGENERACY_TOLERANCE));
    let flag = e
        .call(
            IS_DEGENERATE,
            &args![
                result,
                triangle + 0x20,
                triangle + 0x30,
                triangle + 0x40,
                tolerance
            ],
        )
        .u32();
    e.mem.u8(flag) != 0
}
const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
const IS_DEGENERATE: u32 = 0x00ce_b8d0;
// Typed from 00d55530
pub fn get_mesh_material(e: &mut Engine, this: Ptr<HkpExtendedMeshShape>, key: u32) -> u32 {
    let bits = e.get(this, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (index, child) = split_key(bits, key);
    let subpart = if (key as i32) < 0 {
        let array = e.get(this, HkpExtendedMeshShape::m_shapesSubpartsData);
        (index << 6).wrapping_add(array)
    } else {
        let count = e.get(this, HkpExtendedMeshShape::m_trianglesSubpartsSize);
        if count == 1 {
            this.addr() + 0x20
        } else if index >= count {
            return 0;
        } else {
            let array = e.get(this, HkpExtendedMeshShape::m_trianglesSubpartsData);
            index.wrapping_mul(0x60).wrapping_add(array)
        }
    };
    let materials = e.mem.u32(subpart + 4);
    let first = e.mem.u32(subpart + 0xc);
    let stride = i32::from(e.mem.u16(subpart + 2) as i16) as u32;
    if materials == 0 {
        return 0;
    }
    let record = u32::from(e.mem.u16(subpart + 8))
        .wrapping_mul(child)
        .wrapping_add(materials);
    let value = if e.mem.u8(subpart + 1) == 1 {
        u32::from(e.mem.u8(record))
    } else {
        u32::from(e.mem.u16(record))
    };
    value.wrapping_mul(stride).wrapping_add(first)
}

// Typed from 00d555d0
pub fn collision_filter_info_falls_back_to_the_default(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let shape = shape_of(this);
    let material = typed_call!(
        FAMILY,
        0x00d5_5530,
        crate::havok::record_ops::hkpextendedmeshshape::get_mesh_material(e, shape, key)
    );
    if material != 0 {
        e.mem.u32(material)
    } else {
        e.get(shape, HkpExtendedMeshShape::m_defaultCollisionFilterInfo)
    }
}

// Typed from 00d55b40
pub fn first_key_is_the_first_child_unless_it_is_degenerate(e: &mut Engine, this: Ptr) -> u32 {
    let shape = shape_of(this);
    let triangles = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize);
    let shapes = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize);
    if shapes.wrapping_add(triangles) == 0 {
        return 0xffff_ffff;
    }
    let key = if triangles != 0 { 0 } else { 0x8000_0000 };
    e.with_stack(0x210, |e, buffer| {
        let child = e.vcall(this.addr(), 0x14, &args![key, buffer]).u32();
        if e.mem.u32(child + 0xc) == TRIANGLE_TYPE && is_degenerate(e, child, buffer.addr() + 0x200)
        {
            e.vcall(this.addr(), 0xc, &args![key]).u32()
        } else {
            key
        }
    })
}

// Typed from 00d55bd0
pub fn next_key_walks_children_subparts_then_convex_shapes(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> u32 {
    let shape = shape_of(this);
    let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (mut index, mut child) = split_key(bits, key);
    let mut sign = key & 0x8000_0000;
    e.with_stack(0x210, |e, buffer| loop {
        child = child.wrapping_add(1);
        if sign == 0 {
            let array = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsData);
            let count = e
                .mem
                .u32(array.wrapping_add(index.wrapping_mul(0x60)) + 0x14);
            if (child as i32) >= (count as i32) {
                index = index.wrapping_add(1);
                child = 0;
                if index >= e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize) {
                    if e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize) == 0 {
                        return 0xffff_ffff;
                    }
                    index = 0;
                    sign = 0x8000_0000;
                    child = 0xffff_ffff;
                    continue;
                }
            }
        } else {
            let array = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsData);
            let count = e.mem.u32(array.wrapping_add(index << 6) + 0x18);
            if (child as i32) >= (count as i32) {
                index = index.wrapping_add(1);
                if index >= e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize) {
                    return 0xffff_ffff;
                }
                child = 0;
            }
        }
        let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
        let next = (index << (32u32.wrapping_sub(bits) & 31)) | sign | child;
        let found = e.vcall(this.addr(), 0x14, &args![next, buffer]).u32();
        if e.mem.u32(found + 0xc) != TRIANGLE_TYPE
            || !is_degenerate(e, found, buffer.addr() + 0x200)
        {
            return next;
        }
    })
}
