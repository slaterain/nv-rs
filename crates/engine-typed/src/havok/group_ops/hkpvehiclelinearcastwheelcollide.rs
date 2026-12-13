use super::layouts::HkpVehicleLinearCastWheelCollide;
use engine_core::prelude::*;

// Typed from 00e361b0
pub fn collide_wheels(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastWheelCollide>,
    _unused_1: u32,
    instance: Ptr,
    records: u32,
) {
    let data = e.mem.u32(instance.addr() + 0x1c);
    let count = e.mem.u8(data + 0x20);
    if count == 0 {
        return;
    }
    let mut record = records;
    let mut wheel = 0u8;
    e.with_stack(0x70, |e, frame| {
        let flag_slot = frame.addr();
        let cast_record = frame.addr() + 0x10;
        loop {
            let wheel_word = u32::from(wheel);
            let flag = e
                .vcall(
                    this.addr(),
                    0x40,
                    &args![flag_slot, instance, wheel_word, cast_record],
                )
                .u32();
            if e.mem.u8(flag) != 0 {
                e.vcall(
                    this.addr(),
                    0x44,
                    &args![instance, wheel_word, cast_record, record],
                );
            } else {
                e.vcall(this.addr(), 0x48, &args![instance, wheel_word, record]);
            }
            e.vcall(this.addr(), 0x2c, &args![instance, wheel_word, record]);
            wheel = wheel.wrapping_add(1);
            record = record.wrapping_add(0x60);
            if wheel >= count {
                break;
            }
        }
    });
}
