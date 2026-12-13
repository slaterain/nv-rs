use engine_core::prelude::*;
const ADD_SECTION: u32 = 0x00db_def0;
const CLASS_NAMES_TAG_POINTER: u32 = 0x011b_7a7c;
const CLASS_OBJECTS: [u32; 4] = [0x0126_cae8, 0x0126_ca58, 0x0126_cab8, 0x0126_ca88];
const PACKFILE_WRITER_CONSTRUCT: u32 = 0x00db_e4d0;
const SET_SECTION_FOR_CLASS: u32 = 0x00db_df30;
const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
const WRITER_VTABLE: u32 = 0x010d_65bc;
fn store_empty_relocation_info(e: &mut Engine, at: u32) {
    for array in [0u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, NOT_OWNED);
    }
    e.mem.set_u32(at + 0x30, 0);
}
const NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00dbc670
pub fn hk_binary_packfile_writer_hk_binary_packfile_writer(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PACKFILE_WRITER_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), WRITER_VTABLE);
    let tag = e.mem.u32(CLASS_NAMES_TAG_POINTER);
    e.call(ADD_SECTION, &args![this, tag]);
    for class in CLASS_OBJECTS {
        let tag = e.mem.u32(TYPES_TAG_POINTER);
        e.call(SET_SECTION_FOR_CLASS, &args![this, class, tag]);
    }
    this
}

// Typed from 00dbd730
pub fn sub_stream_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let inner = e.mem.u32(this.addr() + 8);
    e.vcall(inner, 0xc, &args![out]);
    out
}

// Typed from 00dbd750
pub fn sub_stream_write(e: &mut Engine, this: Ptr, data: u32, size: u32) -> u32 {
    let inner = e.mem.u32(this.addr() + 8);
    e.vcall(inner, 0x10, &args![data, size]).u32()
}

// Typed from 00dbd760
pub fn sub_stream_flush(e: &mut Engine, this: Ptr) -> u32 {
    let inner = e.mem.u32(this.addr() + 8);
    e.vcall(inner, 0x14, &args![]).u32()
}

// Typed from 00dbd770
pub fn sub_stream_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let inner = e.mem.u32(this.addr() + 8);
    e.vcall(inner, 0x18, &args![out]);
    out
}

// Typed from 00dbd790
pub fn sub_stream_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    let t = this.addr();
    let inner = e.mem.u32(t + 8);
    if mode == 0 {
        let target = e.mem.u32(t + 0xc).wrapping_add(offset);
        e.vcall(inner, 0x1c, &args![target, mode]).u32()
    } else {
        e.vcall(inner, 0x1c, &args![offset, mode]).u32()
    }
}

// Typed from 00dbd7d0
pub fn sub_stream_tell(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let inner = e.mem.u32(t + 8);
    let position = e.vcall(inner, 0x20, &args![]).u32();
    position.wrapping_sub(e.mem.u32(t + 0xc))
}

// Typed from 00dbd870
pub fn relocation_info_construct(e: &mut Engine, this: Ptr) -> Ptr {
    store_empty_relocation_info(e, this.addr());
    this
}
