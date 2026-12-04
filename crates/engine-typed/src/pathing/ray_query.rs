//! Ray-cast queries on the path manager that owns the implementation pointer.

use super::FAMILY;
use engine_core::{ptr::Ptr, typed_call, Engine};

// Typed from 006ebc20
pub fn get_ray_path(
    e: &mut Engine,
    owner: Ptr,
    key: u32,
    start: Ptr,
    goal: Ptr,
    output: u32,
) -> i32 {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(
        FAMILY,
        0x006e_b2b0,
        super::ray_lookup::ray_path(e, manager, key, start, goal, output)
    )
}

// Typed from 006ebbf0
pub fn get_ray_path_to_navmesh(
    e: &mut Engine,
    owner: Ptr,
    key: u32,
    start: Ptr,
    goal: Ptr,
    output: u32,
    mode: u8,
) -> i32 {
    let manager = Ptr::new(e.mem.u32(owner.addr()));
    typed_call!(
        FAMILY,
        0x006e_b250,
        super::ray_lookup::ray_to_navmesh(e, manager, key, start, goal, output, mode)
    )
}
