//! The local wind matrix range and the wind chunk of a SpeedTree file.

use super::{
    file_access::{self, FileAccess},
    FAMILY,
};
use crate::forms::{self, debug_string};
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

const HALF: u32 = 0x0101_6248;
const MALFORMED_MESSAGE: u32 = 0x010a_5924;
const THROW_INFO: u32 = 0x0117_0384;
const CXX_THROW: u32 = 0x00ec_7894;
const END_WIND: i32 = 0x3f4;

// Typed from 00b37570
/// `CWindEngine::SetLocalMatrices`: sets the local matrix offset and count.
pub fn set_local_matrices(e: &mut Engine, this: Ptr, first: u32, count: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x28), first);
    e.mem.set_u32(this.addr().wrapping_add(0x2c), count);
}

// Typed from 00b40850
/// Constructs `SIdvWindInfo` with two half-valued components and zeroes the rest.
pub fn construct_info(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [0, 4] {
        let half = x87_quiet_bits(e.global::<u32>(HALF));
        e.mem.set_u32(base.wrapping_add(offset), half);
    }
    for offset in [8, 0x0c, 0x10, 0x14, 0x18] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00b408b0
/// `SIdvWindInfo::Parse`: processes the first token, then reads tokens up to the end of the wind
/// section. Three of the five vector tokens are read and discarded.
///
/// The exception frame is not translated.
pub fn parse_info(e: &mut Engine, this: Ptr, file: Ptr<FileAccess>) {
    e.with_stack(5 * 12 + 0x1c + 0x28, |e, frame| {
        let mut token = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, file));
        loop {
            match token {
                5000..=5004 => {
                    let local = frame.addr() + 12 * (token as u32 - 5000);
                    let parsed = typed_call!(
                        FAMILY,
                        0x00b3_ef80,
                        file_access::parse_vector(e, file, Ptr::new(local))
                    );
                    if let Some(target) = match token {
                        5002 => Some(this.addr().wrapping_add(0x0c)),
                        5004 => Some(this.addr()),
                        _ => None,
                    } {
                        for offset in [0, 4, 8] {
                            let word = e.mem.u32(parsed.addr().wrapping_add(offset));
                            e.mem.set_u32(target.wrapping_add(offset), word);
                        }
                    }
                }
                5005 => {
                    let value = typed_call!(FAMILY, 0x00b3_ed20, file_access::parse_float(e, file));
                    e.mem
                        .set_u32(this.addr().wrapping_add(0x18), value.to_bits());
                }
                5006 => {
                    typed_call!(
                        FAMILY,
                        0x00b0_6180,
                        super::speedtreert::parse_bool(e, file.cast())
                    );
                }
                _ => {
                    let string = frame.addr() + 5 * 12;
                    let exception = string + 0x1c;
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a4c0,
                        debug_string::construct_from_text(e, string, MALFORMED_MESSAGE)
                    );
                    typed_call!(
                        FAMILY,
                        0x00b0_9480,
                        super::tree_file::construct_parse_error(
                            e,
                            Ptr::new(OneWord::one_word(exception)),
                            Ptr::new(string),
                            0u32
                        )
                    );
                    e.call(CXX_THROW, &args![exception, THROW_INFO]);
                    return;
                }
            }
            token = typed_call!(FAMILY, 0x00b3_ed80, file_access::parse_int(e, file));
            if token == END_WIND {
                return;
            }
        }
    });
}
