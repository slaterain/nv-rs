use engine_core::prelude::*;
const GET_CONE_MOTOR: u32 = 0x00cd_ea80;
const GET_PLANE_MOTOR: u32 = 0x00cd_eaa0;
const GET_TWIST_MOTOR: u32 = 0x00cd_ea20;
fn report(e: &mut Engine, message: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        e.call(REPORT_BUILDER_CONSTRUCT, &args![builder, buffer, 0x200u32]);
        e.call(REPORT_BUILDER_TEXT, &args![builder, message]);
        let sink = e.global::<u32>(REPORT_SINK);
        e.vcall(sink, 0xc, &args![1u32, id, buffer, REPORT_FILE, line]);
        e.call(REPORT_BUILDER_DESTRUCT, &args![builder]);
    });
}
const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
const REPORT_FILE: u32 = 0x010e_ca10;
const REPORT_SINK: u32 = 0x0126_8360;
// Typed from 00e5ae60
pub fn get_constraint_motors(
    e: &mut Engine,
    data: Ptr,
    out_twist: Ptr,
    out_cone: Ptr,
    out_plane: Ptr,
) -> u32 {
    let kind = e.vcall(data.addr(), 0x20, &args![]).u32();
    if kind == 2 {
        let motor = e.mem.u32(data.addr() + 0xb0);
        e.mem.set_u32(out_twist.addr(), motor);
        e.mem.set_u32(out_cone.addr(), 0);
        e.mem.set_u32(out_plane.addr(), 0);
        return 0;
    }
    if kind != 7 {
        e.mem.set_u32(out_plane.addr(), 0);
        e.mem.set_u32(out_cone.addr(), 0);
        e.mem.set_u32(out_twist.addr(), 0);
        report(e, 0x010e_ca7c, 0xabba_e233, 0x104);
        return 1;
    }
    let twist = e.call(GET_TWIST_MOTOR, &args![data]).u32();
    e.mem.set_u32(out_twist.addr(), twist);
    let cone = e.call(GET_CONE_MOTOR, &args![data]).u32();
    e.mem.set_u32(out_cone.addr(), cone);
    let plane = e.call(GET_PLANE_MOTOR, &args![data]).u32();
    e.mem.set_u32(out_plane.addr(), plane);
    0
}
