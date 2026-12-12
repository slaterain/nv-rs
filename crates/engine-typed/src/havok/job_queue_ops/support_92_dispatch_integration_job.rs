use engine_core::prelude::*;
const JOB_HANDLERS: [u32; 16] = [
    0x00d9_5cf0, // 00d01e67
    0x00d9_4df0, // 00d01e7a
    0,           // 00d01f71
    0x00d9_4c40, // 00d01e8d
    0x00d9_4a80, // 00d01ea0
    0x00d9_4340, // 00d01f25
    0x00d9_47e0, // 00d01eb3
    0x00d9_44d0, // 00d01ec6
    0x00d9_4570, // 00d01ed9
    0x00d9_4670, // 00d01eec
    0x00d9_4730, // 00d01eff
    0x00d9_43d0, // 00d01f12
    0x00d9_3ba0, // 00d01f38
    0x00d9_3380, // 00d01f4b
    0x00d9_31a0, // 00d01f5e
    0x00d9_3380, // 00d01f4b
];
// Typed from 00d01e50
pub fn dispatch_integration_job(e: &mut Engine, context: u32, job: Ptr) -> u32 {
    let kind = e.mem.u8(job.addr());
    if kind > 0xf {
        return 1;
    }
    let function = JOB_HANDLERS[usize::from(kind)];
    if function == 0 {
        return 1;
    }
    let word = e.mem.u32(job.addr().wrapping_add(0x1c));
    e.call(function, &args![word, context, job]).u32()
}
