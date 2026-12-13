use engine_core::prelude::*;
const CONSTRAINT_SET_CINFO: u32 = 0x00c8_9c80;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const VTABLE_CINFO_BLOCK: u32 = 0x010c_8ce4;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc6ab0
pub fn bhk_ragdoll_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> Ptr {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let holder = if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + 4, 0);
            block + 4
        } else {
            0
        };
        e.mem.set_u32(this.addr() + 0xc, holder);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if holder != 0 { holder - 4 } else { 0 };
            e.call(CONSTRAINT_SET_CINFO, &args![this, argument]);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    Ptr::new(cinfo)
}
