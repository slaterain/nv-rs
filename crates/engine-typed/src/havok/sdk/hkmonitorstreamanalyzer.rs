use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_GET: u32 = 0x00cb_1980;
fn byte_swapped(word: u32) -> u32 {
    word.swap_bytes()
}
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00e0c350
pub fn the_stream_walker_turns_keys_into_strings_and_skips_each_commands_words(
    e: &mut Engine,
    begin: u32,
    end: u32,
    map: u32,
    swap: u8,
) {
    let swap = swap != 0;
    let mut at = begin;
    while at < end {
        let word = e.mem.u32(at);
        if !swap {
            if word < 10 {
                at = at.wrapping_add(4);
                continue;
            }
        } else {
            let swapped = byte_swapped(word);
            if swapped < 10 {
                e.mem.set_u32(at, swapped);
                at = at.wrapping_add(4);
                continue;
            }
        }
        let found = e.with_stack(4, |e, out| {
            let status = e.call(MAP_GET, &args![map, word, out]).u32();
            (status, e.mem.u32(out.addr()))
        });
        if found.0 != 0 {
            return;
        }
        e.mem.set_u32(at, found.1);
        let tag = e.mem.u8(found.1) as i8 as i32;
        let index = tag.wrapping_sub(0x45);
        if index as u32 > 0x2b {
            return;
        }
        let class = match tag.to_le_bytes()[0] {
            b'E' | b'S' | b'T' | b'l' => 0,
            b'F' | b'N' | b'P' | b'p' => 1,
            b'L' => 2,
            b'M' => 3,
            b'O' => 4,
            _ => 5,
        };
        match class {
            0 => {
                let base = at;
                at = at.wrapping_add(0xc);
                if swap {
                    let first = e.mem.u32(base + 4);
                    e.mem.set_u32(base + 4, byte_swapped(first));
                    let second = e.mem.u32(base + 8);
                    e.mem.set_u32(base + 8, byte_swapped(second));
                }
            }
            1 => at = at.wrapping_add(4),
            2 | 4 => {
                let base = at;
                at = at.wrapping_add(0x10);
                let key = e.mem.u32(base + 0xc);
                let found = e.with_stack(4, |e, out| {
                    let status = e.call(MAP_GET, &args![map, key, out]).u32();
                    (status, e.mem.u32(out.addr()))
                });
                if found.0 == 0 {
                    e.mem.set_u32(base + 0xc, found.1);
                }
                if swap {
                    let first = e.mem.u32(base + 4);
                    e.mem.set_u32(base + 4, byte_swapped(first));
                    let second = e.mem.u32(base + 8);
                    e.mem.set_u32(base + 8, byte_swapped(second));
                }
            }
            3 => {
                let base = at;
                at = at.wrapping_add(8);
                if swap {
                    let value = x87_quiet_bits(e.mem.u32(base + 4));
                    let swapped = x87_quiet_bits(byte_swapped(value));
                    e.mem.set_u32(base + 4, swapped);
                }
            }
            _ => return,
        }
    }
}

// Typed from 00e0cc90
pub fn the_color_table_finds_a_color_by_name_ignoring_case(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    let this = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0xc) {
        let entries = e.mem.u32(this + 8);
        let string = e.mem.u32(entries.wrapping_add(index.wrapping_mul(8))) & 0xffff_fffe;
        if typed_call!(
            FAMILY,
            0x00cb_0fe0,
            crate::havok::sdk::hkstring::hk_string_str_casecmp(e, string, name)
        ) as u32
            == 0
        {
            let entries = e.mem.u32(this + 8);
            return e.mem.u32(entries.wrapping_add(index.wrapping_mul(8)) + 4);
        }
        index += 1;
    }
    e.mem.u32(this + 0x14)
}

// Typed from 00e0f6e0
pub fn the_array_constructor_makes_an_empty_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 8, NOT_OWNED);
    this
}
