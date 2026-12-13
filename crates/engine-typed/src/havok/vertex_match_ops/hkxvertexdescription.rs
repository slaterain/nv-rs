use engine_core::prelude::*;

// Typed from 00e3dee0
pub fn hkx_vertex_description_operator_eq(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (this, other) = (this.addr(), other.addr());
    let size = e.mem.i32(this + 4);
    if size != e.mem.i32(other + 4) {
        return false;
    }
    let mut index = 0;
    if size > 0 {
        let mut mine = e.mem.u32(this);
        let mut theirs = e.mem.u32(other);
        loop {
            if e.mem.u16(mine + 4) != e.mem.u16(theirs + 4)
                || e.mem.u16(mine + 6) != e.mem.u16(theirs + 6)
                || e.mem.u32(mine) != e.mem.u32(theirs)
                || e.mem.u32(mine + 8) != e.mem.u32(theirs + 8)
            {
                return false;
            }
            index += 1;
            theirs = theirs.wrapping_add(0xc);
            mine = mine.wrapping_add(0xc);
            if index >= size {
                break;
            }
        }
    }
    true
}
