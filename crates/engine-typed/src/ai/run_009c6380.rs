//! `fallout/ai/run_009c6380`: the search of a node and its children for the first `BSBlastNode`,
//! whose point is copied out (`009c6380`).
//!
//! **Native.** The recursive call is this family's typed call; the kind test, the point getter
//! and the child list are other addresses' calls, and the child list is read through its slot
//! (`vcall`), as the exe calls it.
//!
//! **Threads and floats.** No floats are computed (the point is copied); main and the AI threads
//! run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `0043b300` (unnamed, `modelloader`): `cdecl` (an `NiRTTI`, an object); whether the
/// object is of that class.
const IS_KIND_OF: u32 = 0x0043_b300;
/// The `NiRTTI` of `BSBlastNode` (`0x01202e7c`, by the name its static initializer gives it).
const RTTI_BS_BLAST_NODE: u32 = 0x0120_2e7c;
/// `0045bb80` (unnamed, `tes`): `thiscall`; the address of the node's point.
const NODE_POINT: u32 = 0x0045_bb80;
/// `0043b480` / `0043b4a0` (unnamed, `modelloader`): a node's child count and child
/// `index` (`RET 4`).
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;

// Typed from 009c6380
/// Unnamed in the engine map (`thiscall`, `RET 8`; `this` is only passed on): whether `node`
/// or a node below it is a `BSBlastNode` (`0043b300`); the first one found copies its point
/// (`0045bb80`, three words) to `out`. The children (slot `+0xc` node, `0043b480`,
/// `0043b4a0`) are searched until one is found. False for no node.
pub fn find_first_blast_node(e: &mut Engine, this: Ptr, node: u32, out: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut found = false;
    if e.call(IS_KIND_OF, &args![RTTI_BS_BLAST_NODE, node]).u8() != 0 {
        found = true;
        let point = e.call(NODE_POINT, &args![node]).u32();
        let words = e.mem.bytes(point, 0xc);
        e.mem.write(out, &words);
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children != 0 {
        let mut index = 0u32;
        while !found && index < e.call(CHILD_COUNT, &args![children]).u32() {
            let child = e.call(CHILD_AT, &args![children, index]).u32();
            found |= typed_call!(
                FAMILY,
                0x009c_6380,
                find_first_blast_node(e, this, child, out)
            );
            index = index.wrapping_add(1);
        }
    }
    found
}
