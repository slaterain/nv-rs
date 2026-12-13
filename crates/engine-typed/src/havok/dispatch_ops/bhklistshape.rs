use engine_core::prelude::*;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn child_count(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    e.vcall(container, 4, &args![]).u32()
}
fn child_wrapper(e: &mut Engine, this: u32, offset: u32) -> u32 {
    let entry = child_entry(e, this, offset);
    if entry == 0 {
        return 0;
    }
    e.mem.u32(entry + 8)
}
fn child_entry(e: &mut Engine, this: u32, offset: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let shape = e.mem.u32(this + 8);
    if shape == 0 {
        return 0;
    }
    let children = e.mem.u32(shape + 0x18);
    e.mem.u32(children.wrapping_add(offset))
}
fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this != 0 {
        let shape = e.mem.u32(this + 8);
        if shape != 0 {
            return shape + 0x10;
        }
    }
    0
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00c8b2b0
pub fn adds_a_reference_to_each_wrapper_last_first(e: &mut Engine, this: Ptr) {
    let mut index = child_count(e, this.addr());
    while index != 0 {
        index -= 1;
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![wrapper + 4]);
        }
    }
}

// Typed from 00c8b310
pub fn drops_references_and_deletes_at_zero(e: &mut Engine, this: Ptr) {
    let (word, saved) = enter_scope(e);
    let mut index = child_count(e, this.addr());
    while index != 0 {
        index -= 1;
        let wrapper = child_wrapper(e, this.addr(), index * 0x10);
        if wrapper != 0 && e.call(INTERLOCKED_DECREMENT, &args![wrapper + 4]).u32() == 0 {
            e.vcall(wrapper, 4, &args![]);
        }
    }
    e.mem.set_u32(word, saved);
}
