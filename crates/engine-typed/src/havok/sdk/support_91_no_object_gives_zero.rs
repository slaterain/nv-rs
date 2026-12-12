use engine_core::prelude::*;

// Typed from 00d01b40
pub fn no_object_gives_zero(e: &mut Engine, this: Ptr, out: Ptr) {
    let object = e.mem.u32(this.addr());
    if object == 0 {
        e.mem.set_u8(out.addr(), 0);
        return;
    }
    let mut flag = 1u8;
    for kind in [9u32, 0x17, 7] {
        let object = e.mem.u32(this.addr());
        if e.mem.u32(object + 0xc) == kind {
            let count = e.vcall(object + 0x10, 4, &args![]).i32();
            if count > 100 {
                flag = 0;
            }
        }
    }
    let object = e.mem.u32(this.addr());
    if e.mem.u32(object + 0xc) == 0xf {
        flag = 0;
    }
    e.mem.set_u8(out.addr(), flag);
}
