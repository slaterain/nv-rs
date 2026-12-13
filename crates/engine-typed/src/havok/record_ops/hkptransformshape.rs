use super::layouts::HkpTransformShape;
use super::load_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILD_SHAPE_NAME: u32 = 0x010c_c40c;
const CLASS_RECORD: u32 = 0x0126_8910;
const TRANSFORM: u32 = 0x30;
type Vec4 = [f32; 4];

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn through_columns(e: &Engine, this: Ptr<HkpTransformShape>, v: Vec4) -> Vec4 {
    let c0 = load_vec(e, this.addr() + TRANSFORM);
    let c1 = load_vec(e, this.addr() + TRANSFORM + 0x10);
    let c2 = load_vec(e, this.addr() + TRANSFORM + 0x20);
    let cx = [c0[0], c1[0], c2[0], c2[1]];
    let cy = [c0[1], c1[1], c2[1], c2[3]];
    let cz = [c0[2], c1[2], c2[2], c2[3]];
    std::array::from_fn(|i| (v[1] * cy[i] + v[0] * cx[i]) + v[2] * cz[i])
}
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_TRANSFORM: u32 = 0x010c_c448;
fn point_into_child_space(e: &Engine, this: Ptr<HkpTransformShape>, address: u32) -> Vec4 {
    let point = load_vec(e, address);
    let translation = load_vec(e, this.addr() + TRANSFORM + 0x30);
    let offset: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    through_columns(e, this, offset)
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cf58c0
pub fn calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    collector: Ptr,
    _unused_1: u32,
) {
    let child = e.get(this, HkpTransformShape::m_childShape);
    e.vcall(
        collector.addr(),
        0xc,
        &args![CHILD_SHAPE_NAME, child.addr(), 0u32],
    );
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this.cast(),
            collector,
            Ptr::new(CLASS_RECORD)
        )
    );
}

// Typed from 00cf58f0
pub fn get_container(_e: &mut Engine, this: Ptr<HkpTransformShape>) -> u32 {
    this.addr() + 0x10
}

// Typed from 00cf59e0
pub fn get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    e.with_stack(0x50, |e, local| {
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(e, local, transform, Ptr::new(this.addr() + TRANSFORM))
        );
        let child = e.get(this, HkpTransformShape::m_childShape);
        e.vcall(
            child.addr(),
            0x1c,
            &args![local, x87_quiet(tolerance).to_bits(), out],
        );
    });
}

// Typed from 00cf5a20
pub fn get_maximum_projection(e: &mut Engine, this: Ptr<HkpTransformShape>, direction: Ptr) -> f32 {
    let v = load_vec(e, direction.addr());
    let local = through_columns(e, this, v);
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x18`, two pushes): 0x20 bytes from a
    // 16-byte boundary, the child-space direction at +0x10 (00cf5a90).
    let projection = e.with_stack(0x20 + 0x10, |e, raw| {
        let buffer = ((raw.addr() + 0xf) & !0xf) + 0x10;
        store_vec(e, buffer, local);
        let child = e.get(this, HkpTransformShape::m_childShape);
        x87_quiet(e.vcall(child.addr(), 0xc, &args![buffer]).f32())
    });
    let scaled: Vec4 = std::array::from_fn(|lane| projection * local[lane]);
    let c0 = load_vec(e, this.addr() + TRANSFORM);
    let c1 = load_vec(e, this.addr() + TRANSFORM + 0x10);
    let c2 = load_vec(e, this.addr() + TRANSFORM + 0x20);
    let c3 = load_vec(e, this.addr() + TRANSFORM + 0x30);
    let direction_vec = load_vec(e, direction.addr());
    let product: Vec4 = std::array::from_fn(|i| {
        let back = (scaled[1] * c1[i] + scaled[0] * c0[i]) + (scaled[2] * c2[i] + c3[i]);
        back * direction_vec[i]
    });
    x87_quiet(product[2] + (product[1] + product[0]))
}

// Typed from 00cf5b20
pub fn cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, LABEL_TRANSFORM);
    let from = point_into_child_space(e, this, input.addr());
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x44`, three pushes): 0x50 bytes from a
    // 16-byte boundary, the normal's copy at +0x10 (00cf5c5d) and the child-space input at
    // +0x20 (00cf5b8c).
    e.with_stack(0x50 + 0x10, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        let local = frame + 0x20;
        let bytes = e.mem.bytes(input.addr(), 0x30);
        e.mem.write(local, &bytes);
        let to = point_into_child_space(e, this, input.addr() + 0x10);
        store_vec(e, local, from);
        store_vec(e, local + 0x10, to);
        let depth = e.mem.u32(output.addr() + 0x40);
        e.mem.set_u32(output.addr() + 0x40, depth.wrapping_add(1));
        let child = e.get(this, HkpTransformShape::m_childShape);
        e.vcall(child.addr(), 0x20, &args![result, local, output]);
        let depth = e.mem.u32(output.addr() + 0x40).wrapping_sub(1);
        e.mem.set_u32(output.addr() + 0x40, depth);
        if e.mem.u8(result.addr()) != 0 {
            let normal = e.mem.bytes(output.addr(), 16);
            let copy = frame + 0x10;
            e.mem.write(copy, &normal);
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    output,
                    Ptr::new(this.addr() + TRANSFORM),
                    Ptr::new(copy)
                )
            );
            let depth = e.mem.u32(output.addr() + 0x40);
            e.mem
                .set_u32(output.addr() + 0x20 + depth.wrapping_mul(4), 0);
        }
    });
    profile_record(e, LABEL_END);
    result
}

// Typed from 00cf5cc0
pub fn cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpTransformShape>,
    input: Ptr,
    body: Ptr,
    collector: u32,
) {
    profile_record(e, LABEL_TRANSFORM);
    let from = point_into_child_space(e, this, input.addr());
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x84`, three pushes): 0x90 bytes from a
    // 16-byte boundary, the collector record at +0x10 (00cf5deb), the child-space input at
    // +0x20 (00cf5d7a) and the composed transform at +0x50 (00cf5dce).
    e.with_stack(0x90 + 0x10, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        let local = frame + 0x20;
        let to = point_into_child_space(e, this, input.addr() + 0x10);
        let bytes = e.mem.bytes(input.addr(), 0x30);
        e.mem.write(local, &bytes);
        store_vec(e, local, from);
        store_vec(e, local + 0x10, to);
        let composed = frame + 0x50;
        let body_transform = e.mem.u32(body.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(composed),
                Ptr::new(body_transform),
                Ptr::new(this.addr() + TRANSFORM)
            )
        );
        let child = e.get(this, HkpTransformShape::m_childShape);
        let record = frame + 0x10;
        e.mem.set_u32(record, child.addr());
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, composed);
        e.mem.set_u32(record + 12, body.addr());
        e.vcall(child.addr(), 0x24, &args![local, record, collector]);
    });
    profile_record(e, LABEL_END);
}
