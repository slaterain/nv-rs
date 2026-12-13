use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENTS: u32 = 0x0c;
const AGENTS_INLINE: u32 = 0x18;
const AGENT_VTABLE: u32 = 0x010c_f354;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CD_MOTION: u32 = 0x08;
const CD_PARENT: u32 = 0x0c;
const CD_SHAPE_KEY: u32 = 0x04;
const FRAME_SIZE: u32 = 0x100;
const MOTION: u32 = 0x30;
const SLOT_CREATE: u32 = 0x00;
const SPHERE: u32 = 0x10;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const SPHERE_TYPE: u32 = 0x0c;
const TABLE_AGENT: u32 = 0x1a0;
const TABLE_PREDICTIVE: u32 = 0x5a0;
fn agent_function(
    e: &Engine,
    dispatcher: u32,
    table: u32,
    own_type: u32,
    other_type: u32,
    slot: u32,
) -> u32 {
    let kind = e.mem.u8(dispatcher
        .wrapping_add(table)
        .wrapping_add(own_type << 5)
        .wrapping_add(other_type));
    e.mem.u32(
        dispatcher
            .wrapping_add(u32::from(kind) * 0x14)
            .wrapping_add(FUNCTIONS + slot),
    )
}
fn place_sphere(e: &mut Engine, frame: u32, body_a: u32, sphere: u32, outputs: &[u32]) {
    let rotated = rotate(e, frame + MOTION, load_vec(e, sphere));
    let motion = e.mem.u32(body_a + 8);
    for &offset in outputs {
        let base = load_vec(e, motion + offset);
        store_vec(
            e,
            frame + MOTION + offset,
            std::array::from_fn(|lane| base[lane] + rotated[lane]),
        );
    }
    let radius = x87_quiet_bits(e.mem.u32(sphere + 0xc));
    e.mem.set_u32(frame + SPHERE + SPHERE_RADIUS, radius);
    e.mem.set_u32(frame + CD_SHAPE, frame + SPHERE);
}
fn shape_type(e: &Engine, body: u32) -> u32 {
    let shape = e.mem.u32(body);
    e.mem.u32(shape + 0xc)
}
const CD_SHAPE: u32 = 0x00;
const FUNCTIONS: u32 = 0x9a0;
const SPHERE_RADIUS: u32 = 0x10;

fn rotate(e: &Engine, motion: u32, v: Vec4) -> Vec4 {
    let column0 = load_vec(e, motion);
    let column1 = load_vec(e, motion + 0x10);
    let column2 = load_vec(e, motion + 0x20);
    std::array::from_fn(|lane| (v[1] * column1[lane] + v[0] * column0[lane]) + v[2] * column2[lane])
}

type Vec4 = [f32; 4];
// Typed from 00d44b00
pub fn hkp_multi_sphere_agent_construct(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    contact_manager: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, contact_manager);
    e.mem.set_u32(me, AGENT_VTABLE);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + AGENTS, me + AGENTS_INLINE);
    e.mem.set_u32(me + AGENTS + 4, 0);
    e.mem.set_u32(me + AGENTS + 8, 0x8000_0004);
    let shape = e.mem.u32(body_a);
    let count = e.mem.i32(shape + 0x10);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(me + AGENTS + 8) & CAPACITY_MASK) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(me + AGENTS),
                wanted,
                8u32 as i32
            )
        );
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        e.call(SPHERE_CONSTRUCT, &args![frame + SPHERE, 0.0f32]);
        let motion = e.mem.u32(body_a + 8);
        typed_call!(
            FAMILY,
            0x00d4_31b0,
            crate::havok::dispatch_ops::hkptransformagent::hkp_motion_state_copy_constructor(
                e,
                Ptr::new(frame + MOTION),
                Ptr::new(motion)
            )
        );
        e.mem.set_u32(frame + CD_PARENT, body_a);
        e.mem.set_u32(frame + CD_MOTION, frame + MOTION);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < count {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30, 0x40, 0x50]);
            let size = e.mem.u32(me + AGENTS + 4);
            let data = e.mem.u32(me + AGENTS);
            let entry = data.wrapping_add(size.wrapping_mul(8));
            e.mem.set_u32(me + AGENTS + 4, size.wrapping_add(1));
            let dispatcher = e.mem.u32(input);
            let table = if e.mem.u32(input + 0x14) != 0 {
                TABLE_PREDICTIVE
            } else {
                TABLE_AGENT
            };
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(e, dispatcher, table, own_type, other_type, SLOT_CREATE);
            let agent = e
                .call(function, &args![frame, body_b, input, contact_manager])
                .u32();
            e.mem.set_u32(entry, index as u32);
            e.mem.set_u32(entry + 4, agent);
            index += 1;
        }
    });
    this
}
