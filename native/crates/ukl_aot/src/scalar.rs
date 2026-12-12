//! The kernels one thread at a time: the reference the others are compared with.

use crate::FINAL;

/// `nearest_jump` (`nearest.uglykl`): each cell's state followed to its answer, its thread's after the one before it.
/// Returns the most steps a thread took.
pub fn nearest_jump(state: &mut [u32], nodes: u32, cells: u32) -> u32 {
    let mut most = 0;
    for cell in 0..cells {
        let mut v = state[cell as usize];
        let base = (cell / nodes) * nodes;
        let mut steps = 0u32;
        while v & FINAL == 0 && steps < nodes {
            v = state[(base + v) as usize];
            steps += 1;
            state[cell as usize] = v;
        }
        most = most.max(steps);
    }
    most
}

/// `mix_lanes` (`kernels/mix.uglykl`) of one value, `rounds` its uniform loop's.
pub fn mix(x: u32, rounds: u32) -> u32 {
    let mut y = if x & 1 != 0 { x.wrapping_mul(3).wrapping_add(1) } else { x >> 1 };
    if x < 0xF000_0000 {
        y = y.wrapping_add(x);
    }
    y = if x == 0 { 0xDEAD } else { y ^ 7 };
    let mut s = 0u32;
    for k in 0..x & 15 {
        s = s.wrapping_add(k.wrapping_mul(y));
    }
    for r in 0..rounds {
        s = s.wrapping_mul(31).wrapping_add(r);
    }
    y.wrapping_add(s)
}

/// `wide_step` (`wide.uglykl`): a value, or a flag at bit 32 and a value, by early returns.
fn wide_step(a: u64, c: u32) -> u64 {
    if a & 1 == 0 {
        return u64::from(c);
    }
    let s = (a >> 2) as u32;
    if s.wrapping_sub(1) >= c {
        return 0xFFFF_FFFF;
    }
    if a & 2 != 0 {
        return u64::from(c.wrapping_sub(s));
    }
    1u64 << 32 | u64::from(c.wrapping_sub(s))
}

/// The 8 bytes of `a` from byte `at` up, as `ukl_ld_window` reads them (bytes past `a`'s end 0: none is wanted).
fn window(a: &[u64], at: usize) -> u64 {
    let (w, s) = (at / 8, (at % 8) * 8);
    if s == 0 { a[w] } else { a[w] >> s | a.get(w + 1).copied().unwrap_or(0) << (64 - s) }
}

/// `wide_lanes` (`wide.uglykl`): thread `i`'s rows of answers, `a`, `b` and `c` every thread's, `k` the uniform value.
pub fn wide(a: &[u64], b: &[u64], c: &[u32], k: u64, i: usize) -> [u64; crate::WIDE_ROWS] {
    let (x, y, z) = (a[i], b[i], c[i]);
    let sh = z & 63;
    let r = if x & 1 != 0 { x ^ y } else { x.wrapping_add(u64::from(z)) };
    let mut acc = x;
    for _ in 0..z & 7 {
        acc = acc.wrapping_mul(3).wrapping_add(y);
    }
    let (sx, sy) = (x as i64, y as i64);
    [
        x.wrapping_add(y),
        x.wrapping_sub(y),
        x << sh,
        x >> sh,
        (sx >> sh) as u64,
        x << 13 | y >> 51,
        x << 40,
        x >> 35,
        (sx >> 40) as u64,
        x.wrapping_mul(y),
        x.checked_div(y).unwrap_or(7),
        u64::from(x < y) | u64::from(x <= y) << 1 | u64::from(x == y) << 2 | u64::from(x != y) << 3 | u64::from(sx < sy) << 4 | u64::from(sx >= sy) << 5 | u64::from(x > y) << 6,
        u64::from(z).wrapping_add(x),
        z as i32 as i64 as u64,
        u64::from((x >> 3) as u32),
        r,
        u64::from(x.count_ones()) + (u64::from(y.leading_zeros()) << 8),
        a[(z as usize) % a.len()],
        wide_step(x, z),
        acc,
        x.wrapping_add(k).wrapping_add(k << 3),
        if x & 0xFFFF_FFFF == y & 0xFFFF_FFFF { 1 } else { 2 },
        if x != 0 { 5 } else { 6 },
        ((u128::from(x) * u128::from(y)) >> 64) as u64,
        window(a, i * if k & 1 != 0 { 8 } else { 4 }),
        { let j = i as u32 + 3; u64::from(j >> 8) * 1000 + u64::from(j & 255) },
        if x & 3 == 0 { (0..z & 15).step_by(2).fold(y, |h, q| h.wrapping_mul(31).wrapping_add(u64::from(q))) } else { x },
        { let v = (k & 7) as usize + 1; window(a, i * v) & if v == 8 { u64::MAX } else { (1u64 << (8 * v)) - 1 } },
    ]
}

/// `exits_lanes` (`kernels/exits.uglykl`) one thread at a time, in groups of `block`: what it leaves.
pub fn exits(input: &[u32], table: &[u32], pairs: &[u32], block: u32) -> crate::Exits {
    let (n, m) = (input.len(), table.len());
    let mut r = crate::Exits { out: vec![0u32; 4 * n], bytes: vec![0u8; 16 * n], pairs: pairs.to_vec() };
    let varint = |b: &mut [u8], mut v: u64| {
        let mut at = 0;
        while v >= 0x80 {
            b[at] = (v as u8) | 0x80;
            v >>= 7;
            at += 1;
        }
        b[at] = v as u8;
        at as u32 + 1
    };
    for (i, &x) in input.iter().enumerate() {
        r.out[4 * i] = table.iter().position(|&t| t == x).map_or(u32::MAX, |k| k as u32);
        let len = varint(&mut r.bytes[16 * i..16 * i + 10], u64::from(x) * 977);
        r.out[4 * i + 1] = len * 100 + len;
        let (want, at, end) = if x.is_multiple_of(3) { (0, 0, 0) } else { (1, x, x.wrapping_add(5)) };
        r.out[4 * i + 2] = want + 2u32.wrapping_mul(end.wrapping_sub(at)) + 64u32.wrapping_mul(x);
        let lead = i % block as usize == 0;
        let mut taken = -2i32;
        if lead {
            r.bytes[16 * i + 10] = 7;
            r.bytes[16 * i + 11] = x as u8;
            let g = i / block as usize;
            let key = ((5 * g + 3) % m) as u32;
            let p = &mut r.pairs[2 * m * g..2 * m * (g + 1)];
            taken = -1;
            if let Some(k) = (0..m).find(|&k| p[2 * k] == key)
                && p[2 * k + 1] != 0
            {
                p[2 * k + 1] -= 1;
                taken = p[2 * k + 1] as i32;
            }
        }
        r.out[4 * i + 3] = (taken as u32).wrapping_add(4);
    }
    r
}

/// A slots kernel (`kernels/slots.uglykl`) as its items leave `mem`, whatever its form: each index word of the slots
/// whose bits are set (slot 0's block at word `a`, slot 1's at `b`: its index's first word, then its words) zero.
pub fn slots(mem: &[u32], bits: u32, a: u32, b: u32) -> Vec<u32> {
    let mut out = mem.to_vec();
    for (k, blk) in [a, b].into_iter().enumerate() {
        if bits >> k & 1 != 0 {
            let (at, n) = (mem[blk as usize] as usize, mem[blk as usize + 1] as usize);
            out[at..at + n].fill(0);
        }
    }
    out
}
