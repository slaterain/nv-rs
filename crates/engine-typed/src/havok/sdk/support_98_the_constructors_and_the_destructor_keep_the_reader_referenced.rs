use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ISTREAM_VTABLE: u32 = 0x010d_7540;
const READER_FACTORY: u32 = 0x0126_8364;
// Typed from 00dcc130
pub fn the_constructors_and_the_destructor_keep_the_reader_referenced(
    e: &mut Engine,
    this: u32,
    reader: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    e.mem.set_u32(this + 8, reader);
    e.call(ADD_REFERENCE, &args![reader]);
    this
}

// Typed from 00dcc670
pub fn the_second_constructor_asks_the_global_for_a_reader(
    e: &mut Engine,
    this: u32,
    name: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    let factory: u32 = e.global(READER_FACTORY);
    let reader = e.vcall(factory, 0xc, &args![name]).u32();
    e.mem.set_u32(this + 8, reader);
    this
}
