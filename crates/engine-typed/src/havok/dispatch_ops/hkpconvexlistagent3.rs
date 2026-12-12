use engine_core::prelude::*;
const TABLE_FUNCTIONS: [(u32, u32); 12] = [
    (0x00, 0x00d3_2b70),
    (0x2c, 0x00d3_2cd0),
    (0x28, 0x00d3_2ca0),
    (0x08, 0x00d3_2bd0),
    (0x0c, 0x00d3_2be0),
    (0x10, 0x00d3_2c00),
    (0x14, 0x00d3_2c20),
    (0x18, 0x00d3_2c40),
    (0x1c, 0x00d3_2ae0),
    (0x20, 0x00d3_2b20),
    (0x24, 0x00d3_2b40),
    (0x04, 0x00d3_2ba0),
];
// Typed from 00d33140
pub fn fill_agent_table(e: &mut Engine, table: Ptr) {
    let table = table.addr();
    for (offset, function) in TABLE_FUNCTIONS {
        e.mem.set_u32(table + offset, function);
    }
    e.mem.set_u8(table + 0x30, 1);
}

// Typed from 00d33240
pub fn process_contact(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    let inner = e.mem.u32(this.addr() + 0xc);
    e.vcall(inner, 0x18, &args![word_1, word_2, word_3, word_4])
        .u32()
}

// Typed from 00d33260
pub fn copy_record(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0, 4, 8, 0xc, 0x10] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    let staged: Vec<u32> = (0..16)
        .map(|word| e.mem.u32(from + 0x20 + 4 * word))
        .collect();
    for (word, value) in staged.into_iter().enumerate() {
        e.mem.set_u32(
            to + 0x20 + 4 * u32::try_from(word).expect("index fits in a game word"),
            value,
        );
    }
    this
}
