use super::layouts::HkStdioStreamWriter;
use engine_core::prelude::*;
const CRT_FOPEN: u32 = 0x00ec_9a47;
const CRT_FCLOSE: u32 = 0x00ec_9907;
// Typed from 00d2be30
pub fn stores_the_file_fopen_returns(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
    name: Ptr,
    mode: Ptr,
) -> Ptr {
    let file = e.call(CRT_FOPEN, &args![name, mode]).ptr::<()>();
    e.set(this, HkStdioStreamWriter::file, file);
    file
}

// Typed from 00d2be50
pub fn closes_only_an_owned_open_file_and_always_clears_it(
    e: &mut Engine,
    this: Ptr<HkStdioStreamWriter>,
) {
    let file = e.get(this, HkStdioStreamWriter::file);
    if !file.is_null() && e.get(this, HkStdioStreamWriter::closes_file) {
        e.call(CRT_FCLOSE, &args![file]);
    }
    e.set(this, HkStdioStreamWriter::file, Ptr::NULL);
}
