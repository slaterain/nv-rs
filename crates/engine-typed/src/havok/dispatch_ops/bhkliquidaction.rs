use engine_core::prelude::*;
const FREE: u32 = 0x00aa_10f0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const VTABLE_TI_MAP_BASE: u32 = 0x010c_91a8;
const VTABLE_TI_MAP: u32 = 0x010c_91c8;
const OBJECT_POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00cbc720
pub fn map_destructors_set_their_vtables_remove_everything_and_free_the_buckets(
    e: &mut Engine,
    this: Ptr,
) {
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP_BASE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr() + 8);
    e.call(FREE, &args![buckets]);
}

// Typed from 00cbc740
pub fn map_destructors_set_their_vtables_remove_everything_and_free_the_buckets_ov2(
    e: &mut Engine,
    this: Ptr,
) {
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP_BASE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr() + 8);
    e.call(FREE, &args![buckets]);
}

// Typed from 00cbc7b0
pub fn ignores_a_null_word_and_fills_an_empty_head(e: &mut Engine, this: Ptr, source: Ptr) {
    let mut word = e.mem.u32(source.addr());
    if word == 0 {
        return;
    }
    if e.mem.u32(this.addr()) != 0 {
        let node = e.call(POOL_ALLOCATE, &args![OBJECT_POOL, 8u32]).u32();
        if node != 0 {
            let head = e.mem.u32(this.addr());
            e.mem.set_u32(node, head);
            e.mem.set_u32(node + 4, 0);
            let link = e.mem.u32(this.addr() + 4);
            e.mem.set_u32(node + 4, link);
            e.mem.set_u32(this.addr() + 4, node);
            let new_head = e.mem.u32(source.addr());
            e.mem.set_u32(this.addr(), new_head);
            return;
        }
        let link = e.mem.u32(this.addr() + 4);
        e.mem.set_u32(4, link);
        e.mem.set_u32(this.addr() + 4, 0);
        word = e.mem.u32(source.addr());
    }
    e.mem.set_u32(this.addr(), word);
}

// Typed from 00cbc8f0
pub fn last_index_of_a_byte_walks_down_from_the_end(e: &mut Engine, this: Ptr, value: u32) -> i32 {
    let mut index = (e.mem.u32(this.addr() + 0x10) as i32).wrapping_sub(1);
    if index < 0 {
        return index;
    }
    let data = e.mem.u32(this.addr() + 0xc);
    loop {
        if u32::from(e.mem.u8(data.wrapping_add(index as u32))) == value {
            return index;
        }
        index = index.wrapping_sub(1);
        if index < 0 {
            return index;
        }
    }
}
