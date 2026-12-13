use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;
const RAGDOLL_LIMITS_CONSTRUCT: u32 = 0x00d4_f2a0;
const RAGDOLL_LIMITS_SET_FLAG: u32 = 0x00d4_f270;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn copy_atom_vectors(e: &mut Engine, data: u32, limits: u32) {
    for (from, to) in [
        (0x20, 0x20),
        (0x30, 0x30),
        (0x40, 0x40),
        (0x60, 0x50),
        (0x70, 0x60),
        (0x80, 0x70),
    ] {
        copy_vector(e, data + from, limits + to);
    }
}
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [u32; 4];
// Typed from 00e5aac0
pub fn convert_to_limits(e: &mut Engine, constraint: Ptr) -> Ptr {
    let at = constraint.addr();
    let data = e.mem.u32(at + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    let limits = match kind {
        7 => {
            let block = allocate_sized(e, 0xc0);
            let limits = e.call(RAGDOLL_LIMITS_CONSTRUCT, &args![block]).u32();
            copy_atom_vectors(e, data, limits);
            copy_words(e, data + 0xfc, limits + 0x80, 5);
            copy_words(e, data + 0x124, limits + 0xa8, 5);
            copy_words(e, data + 0x110, limits + 0x94, 5);
            let flag = u32::from(e.mem.u8(data + 0x116) != 0);
            e.call(RAGDOLL_LIMITS_SET_FLAG, &args![limits, flag]);
            limits
        }
        2 => {
            let block = allocate_sized(e, 0xa0);
            let limits = typed_call!(
                FAMILY,
                0x00d5_2fc0,
                crate::havok::sdk::hkphingelimitsdata::hkp_hinge_limits_data_construct(
                    e,
                    Ptr::new(block)
                )
            )
            .addr();
            copy_atom_vectors(e, data, limits);
            copy_words(e, data + 0xc0, limits + 0x80, 5);
            limits
        }
        0x12 | 0x13 => {
            e.call(ADD_REFERENCE, &args![constraint]);
            return constraint;
        }
        _ => return Ptr::NULL,
    };
    let block = allocate_sized(e, 0x38);
    let entity_a = e.mem.u32(at + 0x14);
    let entity_b = e.mem.u32(at + 0x18);
    let priority = u32::from(e.mem.u8(at + 0x1c));
    let created = e
        .call(
            CONSTRAINT_INSTANCE_CONSTRUCT,
            &args![block, entity_a, entity_b, limits, priority],
        )
        .u32();
    e.call(REMOVE_REFERENCE, &args![limits]);
    Ptr::new(created)
}
