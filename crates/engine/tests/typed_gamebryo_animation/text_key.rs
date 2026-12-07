//! Differential coverage for `NiTextKey::LoadBinary`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::text_key::{self, NiBinaryStream, NiTextKey};

/// `NiStream`'s NIF file version (+0xd8) and input binary stream (+0x24c).
const STREAM_NIF_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
/// The text's two loaders.
const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const STREAM_LOAD_C_STRING_AS_FIXED_STRING: u32 = 0x00a6_4ea0;

#[test]
fn load_binary_reads_the_time_and_the_text_by_version() {
    // The time's bits and whether the file version is the fixed-string one or the one before.
    Diff::new(entry!(
        0x00a5_78d0,
        text_key::ni_text_key_load_binary(Ptr<NiTextKey>, Ptr)
    ))
    .inputs(&[Input::F32, Input::Flag])
    .setup(|e, case| {
        let stream = e.mem.alloc(0x250);
        let input = e.new_object::<NiBinaryStream>();
        e.mem
            .set_u32(stream.wrapping_add(STREAM_INPUT), input.addr());
        e.mem.set_u32(
            stream.wrapping_add(STREAM_NIF_VERSION),
            if case.word(1) == 1 {
                0x1401_0001
            } else {
                0x1401_0000
            },
        );
        e.set(input, NiBinaryStream::m_pfnRead, 0x0300_0000);
        e.set(input, NiBinaryStream::m_uiAbsoluteCurrentPos, 0x20);
        let time = case.f32(0).to_bits();
        e.register_double(0x0300_0000, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            e.mem.set_u32(a[1], time);
            4u32.into_ret()
        });
        e.register(STREAM_LOAD_FIXED_STRING, |_, _| Ret::default());
        e.register(STREAM_LOAD_C_STRING_AS_FIXED_STRING, |_, _| Ret::default());
        let key = e.new_object::<NiTextKey>();
        vec![key.addr(), stream]
    })
    .run()
    .assert_same();
}
