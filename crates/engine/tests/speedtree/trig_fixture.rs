use engine_core::prelude::*;

/// What the C runtime's `cos` and `sin` read on their x87 path, which then runs as it is on both
/// sides of a comparison that names the crt family (a double over a member would run on one side
/// only): `__use_sse2_mathfcns` clear, the math-error switch set (results come back without
/// `__math_exit`), the control word the x87 bodies load and the extended indefinite NaN an infinite
/// argument gives.
pub fn install_trig(e: &mut Engine) {
    for page in [0x010f_2000, 0x011c_1000, 0x0126_f000, 0x0127_0000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0127_0a64, 0);
    e.mem.set_u32(0x0126_fd90, 1);
    e.mem.set_u16(0x010f_2a98, 0x027f);
    e.mem.set_u64(0x011c_1d00, 0xc000_0000_0000_0000);
    e.mem.set_u16(0x011c_1d08, 0xffff);
}
