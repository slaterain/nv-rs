//! Havok SDK operations grouped by their original source units.
pub mod bhkliquidaction;
pub mod bhklistshape;
pub mod bhkmalleableconstraint;
pub mod bhkmoppbvtreeshape;
pub mod bhkmotoraction;
pub mod bhkmousespringaction;
pub mod bhkmultisphereshape;
pub mod bhkpointtopathconstraint;
pub mod bhkspringaction;
pub mod bhkstiffspringconstraint;
pub mod bhkstream;

use engine_core::prelude::*;
fn increment_count(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}
fn stream_transfer(e: &mut Engine, io: u32, offset: u32, buffer: u32, size: u32, counted: bool) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}
