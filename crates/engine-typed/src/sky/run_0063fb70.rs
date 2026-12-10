//! The sky's texture load request and the `Stars` constructor.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::FAMILY;
use crate::{animation, archives, crt, scene};

/// The request's constructor `0063fa10` (`thiscall`: the `NiPointer` to fill, the path; 0x38
/// bytes).
const REQUEST_CONSTRUCT: u32 = 0x0063_fa10;
/// The pointer global (`01202d98`) whose object queues the request through its vtable slot
/// +0x48.
const QUEUE_01202D98: u32 = 0x0120_2d98;
/// `Stars`' vtable (`0104f1d8`).
const STARS_VTABLE: u32 = 0x0104_f1d8;

// Typed from 0063fb70
/// With a path, `00af4200` writes it into a local 0x104-byte buffer (which nothing reads
/// afterwards). Makes a 0x38-byte request (0 when the allocation fails) and hands it to the
/// object at `01202d98` through its vtable slot +0x48.
pub fn texture_request(e: &mut Engine, slot: u32, path: u32) {
    e.with_stack(0x104, |e, buffer| {
        if path != 0 {
            typed_call!(
                archives::FAMILY,
                0x00af_4200,
                archives::paths::data_relative_path(e, Ptr::new(path), buffer, 0x104u32)
            );
        }
    });
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x38u32)
    )
    .addr();
    let request = if block != 0 {
        e.call(REQUEST_CONSTRUCT, &args![block, slot, path]).u32()
    } else {
        0
    };
    let queue = e.global::<u32>(QUEUE_01202D98);
    e.vcall(queue, 0x48, &args![request]);
}

// Typed from 0063fc70
/// `Stars::Stars`: `SkyObject::SkyObject`, the vtable, `spStars` constructed from 0 and
/// assigned 0, alpha 0. Answers `this`.
pub fn stars_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0063_f830,
        super::skyobject::sky_object_construct(e, this)
    );
    e.mem.set_u32(base, STARS_VTABLE);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(base + 8), Ptr::new(0))
    );
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + 8), Ptr::new(0))
    );
    e.mem.set_f32(base + 0xc, 0.0);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_fb70, texture_request(u32, u32)),
        entry!(0x0063_fc70, stars_construct(Ptr) -> Ptr),
    ]
}
