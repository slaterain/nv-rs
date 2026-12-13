use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};
/// `00845b30(this, word)`: the base constructor `00845550` runs.
const BASE_CONSTRUCTOR: u32 = 0x0084_5b30;
/// The vtable `00845550` stores.
const CHANGES_MAP_VTABLE: u32 = 0x0107_ed68;
/// The bucket count `00845550` passes (`push 0x13AF`): JIP LN NVSE's G45 patch makes it `0x7D63`
/// when its fixes are on and the seam answers; else the exe's `0x13AF`.
#[inline]
fn bucket_count(e: &mut Engine) -> u32 {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(count) = e.site(0x0084_5558, &[]) {
            return count;
        }
    }
    0x13af
}

// Typed from 00845550
/// Unnamed in the engine map: runs `00845b30(this, 0x13af)` and stores the vtable `0107ed68`
/// over the one it set. Returns `this`.
pub fn fn_00845550(e: &mut Engine, this: Ptr) -> Ptr {
    let buckets = bucket_count(e);
    e.call(BASE_CONSTRUCTOR, &args![this, buckets]);
    e.mem.set_u32(this.addr(), CHANGES_MAP_VTABLE);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0084_5550,fn_00845550(Ptr)->Ptr)]
}
