use super::layouts::{HkpVehicleDefaultAnalogDriverInput, HkpVehicleDriverInputAnalogStatus};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn pedal(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
) -> f32 {
    let reversing = e.mem.u8(instance.addr() + 0xcc) != 0;
    let auto = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_auto_reverse) != 0;
    let value = x87_quiet(e.get(status, HkpVehicleDriverInputAnalogStatus::m_position_y));
    if reversing && auto {
        -value
    } else {
        value
    }
}
const SLOT_ACCELERATOR: u32 = 0x10;
const SLOT_BRAKE: u32 = 0x14;
const SLOT_STEERING: u32 = 0x1c;
const SLOT_TRYING_TO_REVERSE: u32 = 0x18;
const ANALOG_STATUS_VTABLE: u32 = 0x010e_5d94;
// Typed from 00e43540
pub fn calc_accelerator_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    _unused_1: u32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_4: u32,
) -> f32 {
    let reversing = e.mem.u8(instance.addr() + 0xcc) != 0;
    let value = pedal(e, this, instance, status);
    if e.get(this, HkpVehicleDefaultAnalogDriverInput::m_auto_reverse) == 0 && reversing {
        return 1.0;
    }
    if value > 0.0 {
        return 0.0;
    }
    // `black_box` keeps the multiply (00e4358f `FMUL`): LLVM folds `x * -1.0` into a negation
    // in release builds, which would flip a NaN's sign.
    x87_quiet(crate::native::to_float(
        f64::from(value) * std::hint::black_box(-1.0),
    ))
}

// Typed from 00e435a0
pub fn calc_brake_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    _unused_1: u32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_4: u32,
) -> f32 {
    let value = pedal(e, this, instance, status);
    if value < 0.0 {
        0.0
    } else {
        value
    }
}

// Typed from 00e435f0
pub fn calc_driver_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    delta_time: f32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    output: Ptr,
) {
    let bits = x87_quiet_bits(delta_time.to_bits());
    let out = output.addr();
    for (slot, offset) in [(SLOT_ACCELERATOR, 0), (SLOT_BRAKE, 4)] {
        let value = e
            .vcall(this.addr(), slot, &args![bits, instance, status, output])
            .f32();
        e.mem.set_f32(out + offset, value);
    }
    let steering = e
        .vcall(
            this.addr(),
            SLOT_STEERING,
            &args![bits, instance, status, output],
        )
        .f32();
    e.mem.set_f32(out + 8, steering);
    let handbrake = e.get(
        status,
        HkpVehicleDriverInputAnalogStatus::m_handbrake_enabled,
    );
    e.mem.set_u8(out + 0xc, handbrake);
    let reverse = e.with_stack(4, |e, scratch| {
        let at = e
            .vcall(
                this.addr(),
                SLOT_TRYING_TO_REVERSE,
                &args![scratch, bits, instance, status, output],
            )
            .u32();
        e.mem.u8(at)
    });
    e.mem.set_u8(out + 0xd, reverse);
}

// Typed from 00e436b0
pub fn calc_steering_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    _unused_1: u32,
    _unused_2: u32,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_4: u32,
) -> f32 {
    let x = x87_quiet(e.get(status, HkpVehicleDriverInputAnalogStatus::m_position_x));
    let a = x.abs();
    let dead_zone = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_dead_zone);
    if a < dead_zone {
        return 0.0;
    }
    let sign = if 0.0 < x { 1.0f32 } else { -1.0f32 };
    let point = e.get(
        this,
        HkpVehicleDefaultAnalogDriverInput::m_slope_change_point_x,
    );
    let slope = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_initial_slope);
    let wide = f64::from;
    // Arithmetic in the exe's operand order with the x87 NaN choice (#199): `FSUB`/`FMUL
    // dword ptr` read the field from memory (`x87_m32`); `FLD` values are quiet.
    let dead_zone_m = x87_m32(dead_zone.to_bits());
    if point > a {
        // FSUB dword deadZone; FMUL dword initialSlope; FSTP/FLD; FMUL dword sign.
        let y = crate::native::to_float(rounded(
            rounded(wide(a) - dead_zone_m) * x87_m32(slope.to_bits()),
        ));
        return x87_quiet(crate::native::to_float(rounded(
            wide(y) * x87_m32(sign.to_bits()),
        )));
    }
    // FLD point; FSUB dword deadZone; FLD initialSlope; FMUL ST0,ST1 (D8 C9).
    let span = rounded(wide(x87_quiet(point)) - dead_zone_m);
    let c = crate::native::to_float(rounded(wide(x87_quiet(slope)) * span));
    // FSUBRP ST2 (1 - c); FSUB dword deadZone; FSUBRP ST3; FDIVRP ST2.
    let one_minus_c = rounded(1.0 - wide(c));
    let q = crate::native::to_float(rounded(
        one_minus_c / rounded(rounded(1.0 - dead_zone_m) - span),
    ));
    // FLD point; FSUBP ST3 (a - point); FMULP ST2; FADDP.
    let z = crate::native::to_float(rounded(
        rounded(rounded(wide(a) - wide(x87_quiet(point))) * wide(q)) + wide(c),
    ));
    x87_quiet(crate::native::to_float(rounded(
        wide(z) * x87_m32(sign.to_bits()),
    )))
}

// Typed from 00e43a60
pub fn hkp_vehicle_driver_input_analog_status_clone(
    e: &mut Engine,
    this: Ptr<HkpVehicleDriverInputAnalogStatus>,
) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x14u32]).u32();
    e.mem.set_u32(block, ANALOG_STATUS_VTABLE);
    e.mem.set_u16(block + 4, 0x14);
    e.mem.set_u16(block + 6, 1);
    let size = e.get(this, HkpVehicleDriverInputAnalogStatus::m_mem_size);
    e.mem.set_u16(block + 4, size);
    let count = e.get(this, HkpVehicleDriverInputAnalogStatus::m_reference_count);
    e.mem.set_u16(block + 6, count);
    for offset in [8, 0xc] {
        let bits = x87_quiet_bits(e.mem.u32(this.addr() + offset));
        e.mem.set_u32(block + offset, bits);
    }
    let handbrake = e.get(this, HkpVehicleDriverInputAnalogStatus::m_handbrake_enabled);
    e.mem.set_u8(block + 0x10, handbrake);
    let reverse = e.get(
        this,
        HkpVehicleDriverInputAnalogStatus::m_reverse_button_pressed,
    );
    e.mem.set_u8(block + 0x11, reverse);
    Ptr::new(block)
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
