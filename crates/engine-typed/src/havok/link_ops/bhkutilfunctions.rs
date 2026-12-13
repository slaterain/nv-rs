use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_ELEMENTS: u32 = 0x00c7_f900;
const CAST: u32 = 0x0065_3290;
const TYPE_HOLDER: u32 = 0x0120_43f8;
fn child_at(e: &Engine, children: u32, index: u32) -> u32 {
    let array = e.mem.u32(children + 0xa0);
    e.mem.u32(array + index * 4)
}
fn child_count(e: &Engine, children: u32) -> u32 {
    u32::from(e.mem.u16(children + 0xa6))
}
const VTABLE_ARRAY: u32 = 0x010c_53b4;
// Typed from 00c80b20
pub fn pair_insertion_grows_by_0x400_above_0x400_elements(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    element: Ptr,
) {
    let me = this.addr();
    let source = element.addr();
    let count = e.mem.u32(me + 8);
    if index == count {
        let at = typed_call!(FAMILY,0x00c7_fc60, crate::havok::service_ops::bhkutilfunctions::array_room_grows_an_empty_full_and_nearly_full_array(e, this));
        let data = e.mem.u32(me + 4);
        let low = e.mem.u32(source);
        let high = e.mem.u32(source + 4);
        e.mem.set_u32(data.wrapping_add(at.wrapping_mul(8)), low);
        e.mem
            .set_u32(data.wrapping_add(at.wrapping_mul(8)) + 4, high);
        return;
    }
    let capacity = e.mem.u32(me + 0xc);
    let offset = index.wrapping_mul(8);
    if count == capacity {
        let bigger = if capacity > 0x400 {
            capacity.wrapping_add(0x400)
        } else {
            capacity.wrapping_add(capacity)
        };
        let block = e.vcall(me, 4, &args![bigger]).u32();
        let data = e.mem.u32(me + 4);
        // 00c80b88 / 00c80ba7 / 00c80bdc: `00c7f900` is stdcall (RET 0xc) and does not
        // read ECX.
        e.call(COPY_ELEMENTS, &args![block, data, index]);
        let count = e.mem.u32(me + 8);
        let data = e.mem.u32(me + 4);
        e.call(
            COPY_ELEMENTS,
            &args![
                offset.wrapping_add(block).wrapping_add(8),
                data.wrapping_add(offset),
                count.wrapping_sub(index)
            ],
        );
        let old = e.mem.u32(me + 4);
        e.vcall(me, 8, &args![old]);
        e.mem.set_u32(me + 4, block);
        e.mem.set_u32(me + 0xc, bigger);
    } else {
        let data = e.mem.u32(me + 4).wrapping_add(offset);
        e.call(
            COPY_ELEMENTS,
            &args![data.wrapping_add(8), data, count.wrapping_sub(index)],
        );
    }
    let used = e.mem.u32(me + 8);
    e.mem.set_u32(me + 8, used.wrapping_add(1));
    let data = e.mem.u32(me + 4);
    let low = e.mem.u32(source);
    let high = e.mem.u32(source + 4);
    e.mem.set_u32(data.wrapping_add(offset), low);
    e.mem.set_u32(data.wrapping_add(offset) + 4, high);
}

// Typed from 00c80c00
pub fn holder_search_goes_breadth_first_within_the_depth_limit(
    e: &mut Engine,
    node: Ptr,
    array: Ptr,
    max_depth: u32,
    depth: u32,
) -> u32 {
    visit_holder_search_goes_breadth_first_within_the_depth_limit(e, node, array, max_depth, depth)
}

fn visit_holder_search_goes_breadth_first_within_the_depth_limit(
    e: &mut Engine,
    node: Ptr,
    array: Ptr,
    max_depth: u32,
    depth: u32,
) -> u32 {
    let me = node.addr();
    let tracker = e.mem.u32(me + 0x1c);
    let found = if tracker != 0 {
        e.call(CAST, &args![tracker, TYPE_HOLDER]).u32()
    } else {
        0
    };
    if found == 0 {
        let children = e.vcall(me, 0xc, &args![]).u32();
        if children != 0 && depth < max_depth {
            let mut index = 0;
            while index < child_count(e, children) {
                let child = child_at(e, children, index);
                if child != 0 {
                    e.with_stack(8, |e, pair| {
                        e.mem.set_u32(pair.addr(), child);
                        e.mem.set_u32(pair.addr() + 4, depth + 1);
                        typed_call!(FAMILY,0x00c8_0b20, crate::havok::link_ops::bhkutilfunctions::pair_insertion_grows_by_0x400_above_0x400_elements(e, array, 0, pair));
                    });
                }
                index += 1;
            }
        }
    }
    let count = e.mem.u32(array.addr() + 8);
    if count != 0 && found == 0 {
        let data = e.mem.u32(array.addr() + 4);
        let last = data.wrapping_add(count.wrapping_mul(8));
        let next_node = e.mem.u32(last.wrapping_sub(8));
        let next_depth = e.mem.u32(last.wrapping_sub(4));
        e.mem.set_u32(array.addr() + 8, count - 1);
        return visit_holder_search_goes_breadth_first_within_the_depth_limit(
            e,
            Ptr::new(next_node),
            array,
            max_depth,
            next_depth,
        );
    }
    found
}

// Typed from 00c812d0
pub fn holder_search_with_its_own_array_frees_the_block(
    e: &mut Engine,
    node: Ptr,
    max_depth: u32,
) -> u32 {
    e.with_stack(0x10, |e, array| {
        let me = array.addr();
        e.mem.set_u32(me, VTABLE_ARRAY);
        e.mem.set_u32(me + 4, 0);
        e.mem.set_u32(me + 8, 0);
        e.mem.set_u32(me + 0xc, 0);
        let block = e.vcall(me, 4, &args![0x20u32]).u32();
        e.mem.set_u32(me + 4, block);
        e.mem.set_u32(me + 0xc, 0x20);
        let found = typed_call!(FAMILY,0x00c8_0c00, crate::havok::link_ops::bhkutilfunctions::holder_search_goes_breadth_first_within_the_depth_limit(e, node, array, max_depth, 0));
        e.mem.set_u32(me, VTABLE_ARRAY);
        let data = e.mem.u32(me + 4);
        if data != 0 {
            e.vcall(me, 8, &args![data]);
        }
        found
    })
}
