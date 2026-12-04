//! The `PathBuilder`'s virtual-node run finder (`006c9fc0`) and the request flag accessor
//! `006cd1d0`; the node and request flag accessors `006ca830` and `006caa20` are in
//! [`super::builder_accessors`].

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Callees.
const NODE_LOCATION: u32 = 0x0071_7e50;
const CELL_TEST: u32 = 0x0045_0ff0;
const SOLUTION_VIRTUAL_NODE_COUNT: u32 = 0x005a_4320;

/// The `PathBuilder`'s `pSolution` offset (Xbox PDB).
const P_SOLUTION: u32 = 0x04;

/// The request's `+0xA3` byte offset.
const B_0XA3: u32 = 0xa3;

/// The `PathingSolution` of the builder.
fn solution(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + P_SOLUTION)
}

/// The `VirtualNode` at `index` of the solution.
fn virtual_node(e: &mut Engine, sol: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x006e_78b0,
        super::search::solution_node(e, Ptr::new(sol), index)
    )
}

/// Whether the node at `index` has a cell that passes `00450ff0`.
fn node_cell_passes(e: &mut Engine, sol: u32, index: u32) -> bool {
    let node = virtual_node(e, sol, index);
    let location = e.call(NODE_LOCATION, &args![node]).u32();
    let cell: u32 = typed_call!(
        FAMILY,
        0x006d_d4f0,
        super::location::cell(e, Ptr::new(location))
    );
    cell != 0 && e.call(CELL_TEST, &args![cell]).bool()
}

// Typed from 006c9fc0
/// Finds the run of virtual nodes from `index` whose cells pass `00450ff0`: false when node
/// `index` fails; otherwise `*first = index` and `*last` the last node of the run, which also
/// ends after the first door node (`006ca0c0`).
pub fn find_virtual_node_run(e: &mut Engine, this: Ptr, index: i32, first: u32, last: u32) -> bool {
    let sol = solution(e, this);
    if !node_cell_passes(e, sol, index as u32) {
        return false;
    }
    e.mem.set_i32(first, index);
    e.mem.set_i32(last, e.mem.i32(first).wrapping_add(1));
    loop {
        let count = e.call(SOLUTION_VIRTUAL_NODE_COUNT, &args![sol]).u32() as i32;
        if e.mem.i32(last) >= count {
            break;
        }
        let current = e.mem.u32(last);
        if !node_cell_passes(e, sol, current) {
            break;
        }
        let current = e.mem.u32(last);
        let node = virtual_node(e, sol, current);
        if typed_call!(
            FAMILY,
            0x006c_a0c0,
            super::builder_nodes::virtual_node_is_door(e, node)
        ) {
            e.mem.set_i32(last, e.mem.i32(last).wrapping_add(1));
            break;
        }
        e.mem.set_i32(last, e.mem.i32(last).wrapping_add(1));
    }
    e.mem.set_i32(last, e.mem.i32(last).wrapping_sub(1));
    true
}

// Typed from 006cd1d0
/// The request's byte at +0xA3.
pub fn request_byte_0xa3(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this + B_0XA3) != 0
}
