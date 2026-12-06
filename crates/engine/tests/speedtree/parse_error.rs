use engine_core::prelude::*;

fn text(e: &Engine, string: u32) -> Vec<u8> {
    let address = if e.mem.u32(string + 0x18) < 16 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    };
    e.mem.cstr(address)
}

fn result(e: &Engine, string: u32, bytes: &[u8]) -> Ret {
    assert!(bytes.len() < 16, "parse-error fixture uses inline strings");
    e.mem.set_cstr(string + 4, bytes);
    e.mem
        .set_u32(string + 0x14, u32::try_from(bytes.len()).unwrap());
    e.mem.set_u32(string + 0x18, 15);
    string.into_ret()
}

pub(super) fn configure(e: &mut Engine) {
    e.map(0x0101_1000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.map(0x0106_3000, 0x1000);
    e.map(0x010a_5000, 0x1000);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_cstr(0x010a_51e8, b" [");
    e.mem.set_cstr(0x0106_3e18, b"]");
    e.register_double(0x00ec_78e0, |e, a| {
        e.mem.write(a[0], &[0; 12]);
        a[0].into_ret()
    });
    e.register_double(0x00ad_4210, |e, a| {
        let mut bytes = text(e, a[1]);
        bytes.extend(e.mem.cstr(a[2]));
        result(e, a[0], &bytes)
    });
    e.register_double(0x00ad_42e0, |e, a| {
        let mut bytes = text(e, a[1]);
        bytes.extend(text(e, a[2]));
        result(e, a[0], &bytes)
    });
}
