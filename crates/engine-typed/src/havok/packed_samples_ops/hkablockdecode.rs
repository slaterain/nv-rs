use engine_core::prelude::*;
struct FlagBits {
    byte: u32,
    mask: u8,
}
fn read_word(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at)) | (u32::from(e.mem.u8(at.wrapping_add(1))) << 8)
}
// Typed from 00e51a60
pub fn hk_block_decode(
    e: &mut Engine,
    source: u32,
    header: Ptr,
    dest: Ptr,
    total_bytes: u32,
) -> u32 {
    let head = header.addr();
    let width = e.mem.u32(head);
    let raw_words = e.mem.u32(head + 8);
    let bytes_after_raw = total_bytes.wrapping_sub(raw_words.wrapping_mul(4));
    assert!(
        width != 0,
        "hkBlockDecode (00e51a60): divide error, the bit width in the header is 0"
    );
    let count = bytes_after_raw.wrapping_mul(8) / width;
    for index in 0..raw_words {
        let word = read_word(e, source.wrapping_add(4 * index))
            | (read_word(e, source.wrapping_add(4 * index).wrapping_add(2)) << 16);
        e.mem
            .set_u32(dest.addr().wrapping_add(4 * index), super::quiet(word));
    }
    let mut flags = FlagBits {
        byte: source.wrapping_add(raw_words.wrapping_mul(4)),
        mask: 1,
    };
    let mut stream = flags.byte.wrapping_add(count.wrapping_add(7) >> 3);
    let mut buffer = read_word(e, stream);
    stream = stream.wrapping_add(2);
    let mut out = dest.addr().wrapping_add(raw_words.wrapping_mul(4));
    // The bits left in `buffer`, and the count of items taken from the stream.
    let mut available = 0x10u8;
    let mut taken = 0u32;
    let mask = 1u32.wrapping_shl(width).wrapping_sub(1) & 0xffff;
    if width == 8 {
        for _ in 0..count {
            if flags.is_set(e) {
                let constant = e.mem.u8(head + 4);
                e.mem.set_u8(out, constant);
            } else {
                if available < 8 {
                    buffer |= read_word(e, stream).wrapping_shl(u32::from(available));
                    stream = stream.wrapping_add(2);
                    available = available.wrapping_add(0x10);
                }
                e.mem.set_u8(out, (buffer & mask).to_le_bytes()[0]);
                buffer >>= 8;
                available = available.wrapping_sub(8);
                taken += 1;
            }
            out = out.wrapping_add(1);
            flags.advance();
        }
    } else if width == 0x10 {
        for _ in 0..count {
            if flags.is_set(e) {
                let (low, high) = (e.mem.u8(head + 4), e.mem.u8(head + 5));
                e.mem.set_u8(out, low);
                e.mem.set_u8(out.wrapping_add(1), high);
            } else {
                if available < 0x10 {
                    buffer |= read_word(e, stream).wrapping_shl(u32::from(available));
                    stream = stream.wrapping_add(2);
                    available = available.wrapping_add(0x10);
                }
                e.mem.set_u8(out, buffer.to_le_bytes()[0]);
                e.mem
                    .set_u8(out.wrapping_add(1), (buffer >> 8).to_le_bytes()[0]);
                buffer >>= 16;
                available = available.wrapping_sub(0x10);
                taken += 1;
            }
            out = out.wrapping_add(2);
            flags.advance();
        }
    } else if count > 0 {
        // The output bits collected so far, and how many of them there are.
        let mut collected = 0u32;
        let mut collected_bits = 0u8;
        for _ in 0..count {
            let flagged = flags.is_set(e);
            let item = if flagged {
                e.mem.u32(head + 4)
            } else {
                if u32::from(available) < width {
                    buffer |= read_word(e, stream).wrapping_shl(u32::from(available));
                    stream = stream.wrapping_add(2);
                    available = available.wrapping_add(0x10);
                }
                (buffer & 0xffff) & mask
            };
            collected |= item.wrapping_shl(u32::from(collected_bits));
            collected_bits = collected_bits.wrapping_add(width.to_le_bytes()[0]);
            if collected_bits > 0xf {
                e.mem.set_u8(out, collected.to_le_bytes()[0]);
                e.mem
                    .set_u8(out.wrapping_add(1), (collected >> 8).to_le_bytes()[0]);
                out = out.wrapping_add(2);
                collected >>= 16;
                collected_bits = collected_bits.wrapping_add(0xf0);
            }
            if !flagged {
                buffer = buffer.wrapping_shr(width);
                available = available.wrapping_sub(width.to_le_bytes()[0]);
                taken += 1;
            }
            flags.advance();
        }
        if collected_bits != 0 {
            e.mem.set_u8(out, collected.to_le_bytes()[0]);
            if collected_bits > 7 {
                e.mem
                    .set_u8(out.wrapping_add(1), (collected >> 8).to_le_bytes()[0]);
            }
        }
    }
    raw_words
        .wrapping_shl(5)
        .wrapping_add(width.wrapping_mul(taken).wrapping_add(count))
        .wrapping_add(7)
        >> 3
}
impl FlagBits {
    fn is_set(&self, e: &Engine) -> bool {
        e.mem.u8(self.byte) & self.mask != 0
    }

    /// Moves to the next bit; after the eighth the next flag byte starts.
    fn advance(&mut self) {
        self.mask <<= 1;
        if self.mask == 0 {
            self.byte = self.byte.wrapping_add(1);
            self.mask = 1;
        }
    }
}
