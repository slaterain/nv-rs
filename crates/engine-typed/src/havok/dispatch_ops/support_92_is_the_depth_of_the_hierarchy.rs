use engine_core::prelude::*;

// Typed from 00d21960
pub fn is_the_depth_of_the_hierarchy(e: &mut Engine, object: Ptr) -> u32 {
    visit_is_the_depth_of_the_hierarchy(e, object)
}

fn visit_is_the_depth_of_the_hierarchy(e: &mut Engine, object: Ptr) -> u32 {
    let iterator = e.vcall(object.addr(), 0x10, &args![]).u32();
    if iterator == 0 {
        return 0;
    }
    // The 0x200-byte buffer is a local of the whole frame (stack offset -0x210): the child slot 0x14
    // answers can be built in it, and the recursion below reads that child, so the buffer lives
    // until the function returns. (Scoped to the slot call alone, it was freed before the
    // recursion, whose own buffer then took and cleared the same block under the child.)
    e.with_stack(0x200, |e, buffer| {
        let mut deepest = 0u8;
        let mut index = e.vcall(iterator, 8, &args![]).u32();
        while index != 0xffff_ffff {
            let child = e.vcall(iterator, 0x14, &args![index, buffer]).u32();
            let depth = visit_is_the_depth_of_the_hierarchy(e, Ptr::new(child)).to_le_bytes()[0];
            if depth > deepest {
                deepest = depth;
            }
            index = e.vcall(iterator, 0xc, &args![index]).u32();
        }
        u32::from(deepest) + 1
    })
}
