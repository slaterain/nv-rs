//! A small `navmeshpovsearch` helper: the solution node append (the packed edge-reference
//! unpackers, the word adder, the scrap heap init, the block copy and the first-element getter
//! are in [`super::pov_search`]).

use super::{requests, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees.
const ARRAY_INDEX: u32 = 0x006a_1920;
const ARRAY_AT: u32 = 0x006e_8f80;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const NODE_CTOR: u32 = 0x006e_2280;

// Typed from 0069f920
/// Appends a 0x3C-byte node to the array at `this + 0x20`: reserves an index (`006a1920`), takes
/// its element (`006e8f80`), placement-`new`s it (`006e6da0(0x3C, place)`) and, when that gives a
/// place, constructs it with `first` and `second` (`006e2280`). Returns the index.
pub fn append_node(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let array = this.addr() + 0x20;
    let index = e.call(ARRAY_INDEX, &args![array]).u32();
    let place = e.call(ARRAY_AT, &args![array, index]).u32();
    let node = e.call(PLACEMENT_NEW, &args![0x3cu32, place]).u32();
    if node != 0 {
        typed_call!(
            FAMILY,
            NODE_CTOR,
            requests::construct_2280(e, Ptr::new(node), first, Ptr::new(second))
        );
    }
    index
}
