use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PARSE_ERROR_ID: u32 = 0x2ab6_036f;
fn report_error(
    e: &mut Engine,
    builder: u32,
    buffer: u32,
    text: u32,
    level: u32,
    id: u32,
    line: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(builder),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(builder),
            Ptr::new(text)
        )
    );
    let sink = e.mem.u32(ERROR_SINK);
    e.vcall(sink, 0xc, &args![level, id, buffer, SOURCE_FILE, line])
        .u32()
}
const ERROR_SINK: u32 = 0x0126_8360;
const SOURCE_FILE: u32 = 0x010d_6cf8;
// Typed from 00dc6e50
pub fn read_object_tree(e: &mut Engine, this: u32, out: u32) -> u32 {
    e.with_stack(0x214, |e, frame| {
        let f = frame.addr();
        typed_call!(FAMILY,0x00dd_8fe0, crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(e, Ptr::new(this), f + 0x10, 4u32, 1u32 as i32));
        typed_call!(FAMILY,0x00dd_8fe0, crate::havok::record_ops::hkiarchive::hk_i_archive_read_array_generic(e, Ptr::new(this), f, 4u32, 1u32 as i32));
        if e.mem.u32(f + 0x10) == 0xcab0_0d1e && e.mem.u32(f) == 0xd011_face {
            let mut tag = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::query_ops::hkbinarytagfilereader::read_int_32(e, this)) as i32;
            loop {
                if tag == -1 {
                    break;
                }
                let case = (tag as u32).wrapping_sub(1);
                if case > 5 {
                    break;
                }
                match case {
                    0 => {
                        let version = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::query_ops::hkbinarytagfilereader::read_int_32(e, this));
                        if version != 0 {
                            report_error(e, f + 4, f + 0x14, 0x010d_6d7c, 1, PARSE_ERROR_ID, 0x1d9);
                            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(f + 4)));
                            break;
                        }
                    }
                    1 => {
                        if typed_call!(FAMILY,0x00dc_6c90, crate::havok::link_ops::hkbinarytagfilereader::read_class(e, this)) == 1 {
                            break;
                        }
                    }
                    2 | 3 | 5 => {
                        typed_call!(FAMILY,0x00dc_6970, crate::havok::link_ops::hkbinarytagfilereader::read_object(e, this, out, tag));
                        return out;
                    }
                    _ => break,
                }
                tag = typed_call!(FAMILY,0x00dc_5bd0, crate::havok::query_ops::hkbinarytagfilereader::read_int_32(e, this)) as i32;
            }
        } else {
            report_error(e, f + 4, f + 0x14, 0x010d_6d38, 1, PARSE_ERROR_ID, 0x1c5);
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(f + 4)));
        }
        typed_call!(FAMILY,0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, Ptr::new(out), 0u32));
        out
    })
}
