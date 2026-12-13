use engine_core::prelude::*;
const HALF_VECTOR: u32 = 0x010c_71d0;
const SIGN_MASK_VECTOR: u32 = 0x010c_44d0;
// Typed from 00c9e560
pub fn hkp_shape_get_maximum_projection(e: &mut Engine, this: Ptr, direction: Ptr) -> f32 {
    // The 64-byte identity `hkTransform` (rotation columns, then a zero translation) and the
    // 32-byte box the call fills in.
    e.with_stack(0x60, |e, frame| {
        let transform = frame.addr();
        let aabb = frame.addr() + 0x40;
        for (offset, value) in [(0x00, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
            e.mem.set_f32(transform + offset, value);
        }
        e.vcall(this.addr(), 0x1c, &args![transform, 0.0f32.to_bits(), aabb]);
        let mut terms = [0.0f32; 3];
        for (lane, term) in terms.iter_mut().enumerate() {
            let lane = u32::try_from(lane).expect("index fits in a game word");
            let low = e.mem.f32(aabb + 4 * lane);
            let high = e.mem.f32(aabb + 0x10 + 4 * lane);
            let half = e.mem.f32(HALF_VECTOR + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK_VECTOR + 4 * lane);
            let component = e.mem.f32(direction.addr() + 4 * lane);
            let signed_half_size =
                f32::from_bits(((high - low) * half).to_bits() ^ (component.to_bits() & mask));
            *term = (signed_half_size + (low + high) * half) * component;
        }
        terms[2] + (terms[1] + terms[0])
    })
}
