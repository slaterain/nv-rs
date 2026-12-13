//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_94_replace_text_in_buffer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::text_replace_ops;
    fn buffer_with(e: &mut Engine, text: &[u8], capacity: u32, flags: u32) -> u32 {
        let buffer = e.mem.alloc(0x10);
        let data = e.mem.alloc(capacity.max(1));
        e.mem.write(data, text);
        e.mem.set_u8(data + text.len() as u32, 0);
        e.mem.set_u32(buffer, data);
        e.mem.set_u32(buffer + 4, text.len() as u32 + 1);
        e.mem.set_u32(buffer + 8, flags | capacity);
        buffer
    }
    #[test]
    fn replace_text_in_buffer() {
        Diff::new(entry!(0x00d6_2190, text_replace_ops::support_94_replace_text_in_buffer::replace_text_in_buffer(u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0xc, 0xa110c);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x00c9_08c0, move |e, a| {
                    let old = e.mem.u32(a[1]);
                    let size = e.mem.u32(a[1] + 4);
                    let block = e.mem.alloc(a[2]);
                    let bytes = e.mem.bytes(old, size);
                    e.mem.write(block, &bytes);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                e.register_double(0x00cb_10d0, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register_double(0x00d2_caa0, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                e.register_double(0x00d6_1480, |e, a| {
                    let text = e.mem.cstr(e.mem.u32(a[0]));
                    let needle = e.mem.cstr(a[1]);
                    let start = a[2] as usize;
                    let hit = text.get(start..).and_then(|tail| {
                        tail.windows(needle.len())
                            .position(|w| w == needle.as_slice())
                    });
                    Ret {
                        eax: hit.map_or(u32::MAX, |p| (p + start) as u32),
                        ..Ret::default()
                    }
                });
                e.register_double(0x00d6_1b80, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    let bytes = e.mem.bytes(e.mem.u32(a[1]), size);
                    e.mem.write(a[0] + 0xc, &bytes);
                    e.mem.set_u32(a[0], a[0] + 0xc);
                    e.mem.set_u32(a[0] + 4, size);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                e.register_double(0x00d6_1cc0, |e, a| {
                    let data = e.mem.u32(a[0]);
                    e.mem.set_u8(data, 0);
                    e.mem.set_u32(a[0] + 4, 1);
                    Ret::default()
                });
                let buffer = buffer_with(e, b"a--b--c", 16, 0x8000_0000);
                let words = e.mem.alloc(0x40);
                e.mem.set_cstr(words, b"--");
                e.mem.set_cstr(words + 0x20, b"+");

                args![buffer, words, words + 0x20, 1u32].to_vec()
            })
            .goes_by_address(&[0x00cb_10d0,0x00d6_1480,0x00c8_5750]).run()
            .assert_same();
    }
}
mod formatting {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::text_replace_ops::formatting::{
        append_six_strings, format_into_array, format_string_buffer,
    };

    fn buffer(e: &mut Engine, capacity: u32) -> u32 {
        let router = e.mem.alloc(32);
        e.mem.set_u32(router + 12, 0xdead);
        e.register_double(0x00c8_5750, move |_, _| router.into_ret());
        e.register_double(0x00c9_08c0, |e, a| {
            let old = e.mem.u32(a[1]);
            let n = e.mem.u32(a[1] + 4);
            let bytes = e.mem.bytes(old, n);
            let data = e.mem.alloc(a[2]);
            e.mem.write(data, &bytes);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let b = e.mem.alloc(12);
        let data = e.mem.alloc(capacity);
        e.mem.set_cstr(data, b"x");
        e.mem.set_u32(b, data);
        e.mem.set_u32(b + 4, 2);
        e.mem.set_u32(b + 8, 0x8000_0000 | capacity);
        b
    }
    fn formatter(e: &mut Engine) -> u32 {
        let fmt = e.mem.alloc(12);
        e.mem.set_cstr(fmt, b"%u:%u");
        e.register_double(0x00cb_0f50, |e, a| {
            let output = format!("{}:{}", e.mem.u32(a[3]), e.mem.u32(a[3] + 4));
            let n = u32::try_from(output.len()).unwrap();
            if n < a[1] {
                e.mem.set_cstr(a[0], output.as_bytes());
            }
            n.into_ret()
        });
        fmt
    }
    #[test]
    fn format_array_words() {
        Diff::new((0x00cb_0f60, format_into_array as AbiFn))
            .setup(|e, _| {
                let fmt = formatter(e);
                vec![e.mem.alloc(32), 32, fmt, 11, 22]
            })
            .goes_by_address(&[0x00cb_0f50])
            .run()
            .assert_same();
    }
    #[test]
    fn grow_and_retry_formatting() {
        Diff::new((0x00d6_1d00, format_string_buffer as AbiFn))
            .setup(|e, _| {
                let fmt = formatter(e);
                vec![buffer(e, 3), fmt, 11, 22]
            })
            .goes_by_address(&[0x00cb_0f50, 0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
    #[test]
    fn stop_at_first_null() {
        Diff::new((0x00d6_1e30, append_six_strings as AbiFn))
            .setup(|e, _| {
                let b = buffer(e, 4);
                let s = e.mem.alloc(12);
                e.mem.set_cstr(s, b"ab");
                e.mem.set_cstr(s + 4, b"cde");
                vec![b, s, s + 4, 0, s, 0, 0]
            })
            .goes_by_address(&[0x00cb_10d0, 0x00cb_1260, 0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
}
