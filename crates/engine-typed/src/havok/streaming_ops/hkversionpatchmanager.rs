use engine_core::prelude::*;

// Typed from 00db7cb0
pub fn validate_patch_names(e: &mut Engine, patch: Ptr) -> u32 {
    let base = patch.addr();
    let old_name = e.mem.u32(base);
    let new_name = e.mem.u32(base + 4);
    let old_version = e.mem.u32(base + 8);
    let new_version = e.mem.u32(base + 0xc);
    if old_version == 0xffff_ffff {
        u32::from(old_name == 0 && new_version != 0xffff_ffff && new_name != 0)
    } else if new_version == 0xffff_ffff {
        u32::from(old_name != 0 && new_name == 0)
    } else {
        u32::from(old_name != 0)
    }
}
