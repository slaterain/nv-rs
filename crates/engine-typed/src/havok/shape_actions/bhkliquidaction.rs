use engine_core::prelude::*;
const OBJECT_POOL: u32 = 0x011f_6238;
const POOL_FREE: u32 = 0x00aa_4060;
// Typed from 00cbd500
pub fn ni_t_map_delete_item(e: &mut Engine, _this: Ptr, item: u32) {
    e.mem.set_u32(item + 8, 0);
    e.call(POOL_FREE, &args![OBJECT_POOL, item]);
}
