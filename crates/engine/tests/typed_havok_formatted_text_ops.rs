use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::AbiFn;
use engine_typed::havok::formatted_text_ops::hkstringptr::format_string;

#[test]
fn format_two_words_and_assign_twice() {
    Diff::new((0x00cb_0c70, format_string as AbiFn))
        .goes_by_address(&[0x00cb_0f50, 0x00cb_0c10, 0x00c8_5750])
        .setup(|e, _| {
            let receiver = e.mem.alloc(4);
            let format = e.mem.alloc(8);
            let router = e.mem.alloc(32);
            e.mem.set_u32(format, 0x6425_6425);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00cb_0f50, |e, a| {
                let first = e.mem.u8(a[3]);
                let second = e.mem.u8(a[3] + 4);
                e.mem.set_u8(a[0], b'0' + first);
                e.mem.set_u8(a[0] + 1, b'0' + second);
                e.mem.set_u8(a[0] + 2, 0);
                2i32.into_ret()
            });
            e.register_double(0x00cb_0c10, |e, a| {
                let previous = e.mem.u32(a[0]);
                let pair = e.mem.u16(a[1]);
                e.mem.set_u32(a[0], previous << 16 | u32::from(pair));
                a[0].into_ret()
            });
            vec![receiver, format, 3, 7]
        })
        .run()
        .assert_same();
}
