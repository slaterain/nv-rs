use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
fn rescale_and_construct(
    e: &mut Engine,
    this: u32,
    offset: u32,
    kind: ConstraintKind,
    scale: f32,
    process: u32,
) -> u32 {
    const CLONE: u32 = 0x00cf_4a30;
    const SET_DATA: u32 = 0x00c8_9ac0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    let element_at = |e: &Engine| e.mem.u32(e.mem.u32(this + 0x10).wrapping_add(offset));
    let element = element_at(e);
    let data = e.mem.u32(element + 4);
    let scale_bits = x87_quiet_bits(scale.to_bits());
    e.call(kind.apply_scale(), &args![scale_bits, data]);
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let constraint = if block == 0 {
        0
    } else {
        let element = element_at(e);
        kind.construct(e, block, element)
    };
    if scale != 0.0 {
        let element = element_at(e);
        let data = e.mem.u32(element + 4);
        let clone = e.call(CLONE, &args![data, process]).u32();
        if clone != 0 {
            let element = element_at(e);
            e.call(SET_DATA, &args![element, clone]);
            e.call(REMOVE_REFERENCE, &args![clone]);
        }
    }
    let inverse = crate::native::to_float(1.0f64 / f64::from(x87_quiet(scale)));
    let element = element_at(e);
    let data = e.mem.u32(element + 4);
    e.call(
        kind.apply_scale(),
        &args![x87_quiet_bits(inverse.to_bits()), data],
    );
    constraint
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
fn transfer(e: &mut Engine, stream: u32, file_slot: u32, function: u32, buffer: u32, size: u32) {
    let file = e.mem.u32(stream + file_slot);
    let routine = e.mem.u32(file + function);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), size);
        e.call(routine, &args![file, buffer, size, slot, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(count));
}
// Typed from 00cba6f0
pub fn rebuilds_the_body_and_the_constraints_from_the_template(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    scale: f32,
) {
    const BODY_CAST_TYPE: u32 = 0x0120_43f8;
    const CAST: u32 = 0x0065_3290;

    const SET_MASS: u32 = 0x00ca_88c0;
    const NOTHING: u32 = 0x00a2_9680;
    const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d0c0;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    let me = this.addr();
    let owner = e.mem.u32(source.addr() + 0x1c);
    if owner == 0 {
        return;
    }
    let cast = e.call(CAST, &args![owner, BODY_CAST_TYPE]).u32();
    if cast == 0 {
        return;
    }
    let holder = e.mem.u32(cast + 0x10);
    if holder == 0 {
        return;
    }
    let body = e.mem.u32(holder + 8);
    if body == 0 {
        return;
    }
    let mass = x87_quiet_bits(e.mem.u32(me + 0x2c));
    let target = typed_call!(
        FAMILY,
        0x00ca_86c0,
        crate::havok::bodies::keyframed_word(e, Ptr::new(body))
    );
    if target != 0 {
        e.vcall(target, 0xc, &args![mass]);
    } else {
        let again = e.mem.u32(holder + 8);
        if again != 0 {
            e.call(SET_MASS, &args![again, mass]);
        }
    }
    let friction = x87_quiet_bits(e.mem.u32(me + 0x34));
    let body_now = e.mem.u32(holder + 8);
    e.mem.set_u32(body_now + 0x90, friction);
    let restitution = x87_quiet_bits(e.mem.u32(me + 0x30));
    e.mem.set_u32(body_now + 0x94, restitution);
    let mut shape_owner = 0;
    if body_now != 0 {
        e.call(NOTHING, &args![holder]);
        e.call(NOTHING, &args![holder]);
        let node = e.mem.u32(body_now + 0x10);
        if node != 0 {
            shape_owner = e.mem.u32(node + 8);
        }
    }
    let material = e.mem.u32(me + 0x3c);
    e.mem.set_u32(shape_owner + 0x10, material);
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    let mut capsule = 0;
    if block != 0 {
        let shape = e.mem.u32(shape_owner + 8);
        let (vertex_a, vertex_b) = if shape == 0 {
            (ZERO_VECTOR, ZERO_VECTOR)
        } else {
            (shape + 0x20, shape + 0x30)
        };
        let radius = x87_quiet(f32::from_bits(e.mem.u32(me + 0x38)));
        let radius = crate::native::to_float(f64::from(radius) * f64::from(x87_quiet(scale)));
        capsule = typed_call!(FAMILY,0x00cb_9a90, crate::havok::dispatch_ops::bhkragdolltemplate::builds_a_capsule_shape_from_two_points_and_a_radius(e, Ptr::new(block), Ptr::new(vertex_a), Ptr::new(vertex_b), radius))
            .cast::<()>()
            .addr();
    }
    e.call(INTERLOCKED_INCREMENT, &args![capsule + 4]);
    let material = e.mem.u32(me + 0x3c);
    e.mem.set_u32(capsule + 0x10, material);
    let shape = e.mem.u32(capsule + 8);
    e.vcall(body, 0xc, &args![shape]);
    release(e, shape_owner);
    let world = e.vcall(holder, 0x94, &args![]).u32();
    let world_word = if world == 0 {
        0
    } else {
        e.mem.u32(world + 0x350)
    };
    if e.mem.u32(me + 0x14) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let constraint = e.mem.u32(holder + 0x14);
        if constraint != 0 {
            let offset = index.wrapping_mul(4);
            let cinfo = e
                .with_stack(4, |e, created| e.vcall(constraint, 0xb4, &args![created]))
                .u32();
            let block = if cinfo == 0 { 0 } else { cinfo.wrapping_sub(4) };
            let element = e.mem.u32(e.mem.u32(me + 0x10).wrapping_add(offset));
            let word = e.mem.u32(block + 0xc);
            e.mem.set_u32(element + 0xc, word);
            let element = e.mem.u32(e.mem.u32(me + 0x10).wrapping_add(offset));
            let word = e.mem.u32(block + 0x10);
            e.mem.set_u32(element + 0x10, word);
            e.with_stack(0x1c, |e, process| {
                e.call(CLONING_PROCESS_CONSTRUCT, &args![process, 0x101u32]);
                let one = 1.0f32.to_bits();
                e.mem.set_u32(process.addr() + 0x18, one);
                e.mem.set_u32(process.addr() + 0x14, one);
                e.mem.set_u32(process.addr() + 0x10, one);
                let kind = e.mem.u32(e.mem.u32(me + 0x20).wrapping_add(offset));
                let kind = match kind {
                    0 => Some(ConstraintKind::BallAndSocket),
                    1 => Some(ConstraintKind::Hinge),
                    2 => Some(ConstraintKind::LimitedHinge),
                    7 => Some(ConstraintKind::Ragdoll),
                    13 => Some(ConstraintKind::Malleable),
                    _ => None,
                };
                let new = match kind {
                    Some(kind) => rescale_and_construct(e, me, offset, kind, scale, process.addr()),
                    None => 0,
                };
                if new != 0 {
                    e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
                    let old = e.mem.u32(holder + 0x14);
                    if old != new {
                        if old != 0 {
                            release(e, old);
                        }
                        e.mem.set_u32(holder + 0x14, new);
                        e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
                    }
                    release(e, new);
                }
                // The exe calls through the object also when nothing was built (the vtable
                // read then faults on address 0).
                e.vcall(new, 0x9c, &args![world_word]);
                for slot in [0u32, 4] {
                    let map = e.mem.u32(process.addr() + slot);
                    if map != 0 {
                        e.vcall(map, 0, &args![1u32]);
                    }
                }
            });
        }
        index += 1;
        if index >= e.mem.u32(me + 0x14) {
            break;
        }
    }
}

// Typed from 00cbb050
pub fn bhk_ragdoll_template_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(EXTRA_DATA_LOAD_BINARY, &args![this, stream]);
    let count = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        transfer(e, stream.addr(), 0x24c, 8, local.addr(), 4);
        e.mem.u32(local.addr())
    });
    typed_call!(FAMILY,0x00cb_adf0, crate::havok::service_ops::bhkragdolltemplate::with_a_count_of_zero_releases_the_items_and_maybe_frees_the_buffer(e, Ptr::<()>::new(this.addr() + 0xc), count, 1));
    let mut index = 0;
    while index < count {
        e.call(STREAM_READ_LINK_ID, &args![stream]);
        index += 1;
    }
}

#[derive(Clone, Copy)]
enum ConstraintKind {
    BallAndSocket,
    Hinge,
    LimitedHinge,
    Ragdoll,
    Malleable,
}
const APPLY_SCALE_BALL_AND_SOCKET: u32 = 0x00cc_96b0;
const APPLY_SCALE_HINGE: u32 = 0x00cb_d9e0;
const APPLY_SCALE_MALLEABLE: u32 = 0x00ca_9940;
const HINGE_CONSTRUCT: u32 = 0x009b_a410;
const LIMITED_HINGE_CONSTRUCT: u32 = 0x00c8_8380;
impl ConstraintKind {
    fn apply_scale(self) -> u32 {
        match self {
            ConstraintKind::BallAndSocket => APPLY_SCALE_BALL_AND_SOCKET,
            ConstraintKind::Hinge | ConstraintKind::LimitedHinge | ConstraintKind::Ragdoll => {
                APPLY_SCALE_HINGE
            }
            ConstraintKind::Malleable => APPLY_SCALE_MALLEABLE,
        }
    }

    /// Runs the constructor of the class on the new block with the cinfo holder.
    fn construct(self, e: &mut Engine, block: u32, holder: u32) -> u32 {
        match self {
            ConstraintKind::BallAndSocket => e
                .call(0x00cb_9b30, &args![block, holder])
                .ptr::<()>()
                .addr(),
            ConstraintKind::Hinge => e.call(HINGE_CONSTRUCT, &args![block, holder]).u32(),
            ConstraintKind::LimitedHinge => {
                e.call(LIMITED_HINGE_CONSTRUCT, &args![block, holder]).u32()
            }
            ConstraintKind::Ragdoll => e
                .call(0x00cb_9b80, &args![block, holder])
                .ptr::<()>()
                .addr(),
            ConstraintKind::Malleable => e
                .call(0x00cb_9a10, &args![block, holder])
                .ptr::<()>()
                .addr(),
        }
    }
}
