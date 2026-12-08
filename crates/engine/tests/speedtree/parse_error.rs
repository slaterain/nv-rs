use engine_core::prelude::*;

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
}
