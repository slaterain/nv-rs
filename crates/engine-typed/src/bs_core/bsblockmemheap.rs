//! `BSCore/bsblockmemheap` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00aa4860
/// `BSMapBase<void *,BlockMemPage *>::SetAt` (Xbox PDB), `RET 8`. The bucket is the map's
/// vtable slot `0x4` (hash) of `key`; a node of the bucket's chain (bucket table at `+8`, each
/// node's next at `+0` and key at `+4`) whose key the slot `0x8` (equality) matches is cleared
/// (slot `0x10`) and set again (slot `0xc` with the node, `key`, `value`). Without one, a new
/// node from slot `0x14` is set (slot `0xc`), linked at the head of the bucket, and the count
/// (`+0xc`) grows.
pub fn bs_map_base_block_mem_page_set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let base = this.addr();
    let bucket = e.vcall(base, 0x4, &args![key]).u32();
    let table = e.mem.u32(base.wrapping_add(8));
    let mut node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node.wrapping_add(4));
        if e.vcall(base, 0x8, &args![key, node_key]).bool() {
            e.vcall(base, 0x10, &args![node]);
            e.vcall(base, 0xc, &args![node, key, value]);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(base, 0x14, &args![]).u32();
    e.vcall(base, 0xc, &args![node, key, value]);
    let table = e.mem.u32(base.wrapping_add(8));
    let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(node, head);
    let table = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(4)), node);
    let count = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(base.wrapping_add(0xc), count.wrapping_add(1));
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00aa_4860,
        bs_map_base_block_mem_page_set_at(Ptr, u32, u32)
    )]
}
