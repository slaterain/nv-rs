use engine_core::prelude::*;
const PRIMITIVE_SIZE: u32 = 0x14;
const VTABLE_MEDIATOR: u32 = 0x010d_7be4;
// Typed from 00dd55f0
pub fn hkp_mopp_cached_shape_mediator_get_primitives(e: &mut Engine, this: Ptr, output: Ptr) {
    let me = this.addr();
    let source = e.mem.u32(me + 0x14);
    let count = e.mem.u32(me + 0x18) as i32;
    let mut key = e.vcall(source, 8, &args![]).u32();
    let mut entry = output.addr();
    for index in 0..count {
        e.mem.set_u32(entry, key);
        e.mem.set_u32(entry + 4, index as u32);
        entry = entry.wrapping_add(PRIMITIVE_SIZE);
        let source = e.mem.u32(me + 0x14);
        key = e.vcall(source, 0xc, &args![key]).u32();
    }
}

// Typed from 00dd5630
pub fn hkp_mopp_cached_shape_mediator_split_primitive(
    e: &mut Engine,
    _this: Ptr,
    primitive: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    output: Ptr,
) {
    for word in 0..5 {
        let value = e.mem.u32(primitive.addr() + 4 * word);
        e.mem.set_u32(output.addr() + 4 * word, value);
    }
}

// Typed from 00dd5cd0
pub fn hkp_mopp_cached_shape_mediator_set_splitting_plane_directions(
    e: &mut Engine,
    this: Ptr,
    directions: Ptr,
    direction_count: u32,
) {
    let me = this.addr();
    e.with_stack(0x200, |e, buffer| {
        let source = e.mem.u32(me + 0x14);
        let mut remaining = e.vcall(source, 4, &args![]).u32() as i32;
        let source = e.mem.u32(me + 0x14);
        let mut key = e.vcall(source, 8, &args![]).u32();
        if remaining > 0 {
            loop {
                let source = e.mem.u32(me + 0x14);
                let shape = e.vcall(source, 0x14, &args![key, buffer]).u32();
                if e.vcall(shape, 0x14, &args![]).bool() {
                    e.call(
                        0x00dd_5b00,
                        &args![this, shape, key, directions, direction_count],
                    );
                }
                let source = e.mem.u32(me + 0x14);
                key = e.vcall(source, 0xc, &args![key]).u32();
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    });
}

// Typed from 00dd5d50
pub fn the_constructor_empties_the_array_and_reads_the_count_from_the_source(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE_MEDIATOR);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0x8000_0000);
    e.mem.set_u32(me + 0x14, source.addr());
    let count = e.vcall(source.addr(), 4, &args![]).u32();
    e.mem.set_u32(me + 0x18, count);
    this
}
