//! The hash every index and every kernel uses for a key (moved from `rerail_blocks`): one value at a time, the same
//! arithmetic in UKL.

/// The hash's seed.
pub const SEED: u64 = 0x243F_6A88_85A3_08D3;

/// The arithmetic is the CLIF's `rel_key_mix` (decision 0325 step 5), which the kernels and the JIT call, and
/// `rerail_ukl_rust::lanes::key_mix`, a lane a key.
///
/// In 32-bit multiplies only, the multiply every vector unit and GPU has: the hash and the value are two 32-bit
/// halves each, `x` the low halves' xor and `y` the high's. Each half is multiplied with the other half turned by 16
/// bits folded in, `a` and `b`, independent (two multiplies side by side, no chain); each is shifted down into its
/// low bits; and each folds the other's top half into its own. A key differing from another in one half only
/// differs in `a` (`x ^ rotl(y, 16)` is a bijection of either half), so the bucket bits (the low half, `h & mask`)
/// see every input bit: node ids whose document's bits are high (`doc << 32 | i`) spread as random keys do, where
/// one 64-bit multiply's low bits saw only the input's low 41.
#[inline(always)]
pub fn mix(h: u64, v: i64) -> u64 {
    let v = v as u64;
    let x = h as u32 ^ v as u32;
    let y = (h >> 32) as u32 ^ (v >> 32) as u32;
    let a = (x ^ y.rotate_left(16)).wrapping_mul(0x9E37_79B1);
    let b = (y ^ x.rotate_left(16)).wrapping_mul(0x85EB_CA77);
    let (a, b) = (a ^ (a >> 15), b ^ (b >> 13));
    u64::from(b ^ (a >> 16)) << 32 | u64::from(a ^ (b >> 16))
}

/// A key's hash.
#[inline]
pub fn key_hash(vals: &[i64]) -> u64 {
    vals.iter().fold(SEED, |h, &v| mix(h, v))
}

/// One row's hash in a set's digest (`View::digest`, `Packed::digest`).
pub fn row_digest(vals: impl Iterator<Item = i64>) -> u64 {
    let h = vals.fold(SEED, mix);
    mix(h, 0x5eed)
}
