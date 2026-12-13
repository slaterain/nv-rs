//! Havok SDK operations grouped by their original source units.
pub mod hkablockdecode;
pub mod hkadelta;
pub mod hkaexpandreal;

fn quiet(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

// A loaded NaN is already quiet. A signaling memory operand loses to it.
// For two quiet NaNs compare payloads, preferring positive on a tie.
fn combine(left: f64, memory: u32, op: impl FnOnce(f64, f64) -> f64) -> f64 {
    let right = f64::from(f32::from_bits(quiet(memory)));
    if left.is_nan() {
        if right.is_nan()
            && memory & 0x0040_0000 != 0
            && (right.to_bits() << 1, right.is_sign_positive())
                > (left.to_bits() << 1, left.is_sign_positive())
        {
            return right;
        }
        return left;
    }
    if right.is_nan() {
        return right;
    }
    op(left, right)
}
