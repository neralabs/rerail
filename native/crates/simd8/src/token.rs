//! A record's token as the device's token pass stores it (`<ukl/token.h>`, the same format): two words, the second's
//! low byte its tag; a token whose fields pass their bits whole among the file's long tokens.

/// No token, and no refusal.
pub const NONE: u32 = u32::MAX;
pub const REFUSED: u32 = 0xfd;
pub const NO_TOKEN: u32 = 0xfe;
pub const LONG: u32 = 0xff;

/// Token `t` (its end, kind, nodes, last node's start, refusal) of a record starting at `s`: its two words, or `None`
/// where it is long (stored whole).
pub fn pack(s: u32, t: [u32; 5]) -> Option<[u32; 2]> {
    let [end, kind, nodes, last, err] = t;
    if kind == NONE && err == NONE {
        Some([0, NO_TOKEN])
    } else if err != NONE && err >= s {
        Some([err - s, REFUSED])
    } else if err == NONE && end >= s && end - s < 65536 && last >= s && last - s < 65536 && kind < REFUSED && nodes < 1 << 24 {
        Some([(end - s) | (last - s) << 16, kind | nodes << 8])
    } else {
        None
    }
}

/// The five words of the token at words `w`, its record starting at `s`, the file's long tokens `long` (five words
/// each).
pub fn unpack(s: u32, w: [u32; 2], long: &[u32]) -> [u32; 5] {
    match w[1] & 0xff {
        NO_TOKEN => [0, NONE, 0, 0, NONE],
        REFUSED => [0, NONE, 0, 0, s + w[0]],
        LONG => core::array::from_fn(|k| long[5 * w[0] as usize + k]),
        kind => [s + (w[0] & 0xffff), kind, w[1] >> 8, s + (w[0] >> 16), NONE],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_packed_token_unpacks() {
        for (s, t) in [(10, [12, 1, 1, 10, super::NONE]), (0, [0, super::NONE, 0, 0, super::NONE]), (7, [0, super::NONE, 0, 0, 9]), (5, [70_000, 0, 3, 60, super::NONE])] {
            match super::pack(s, t) {
                Some(w) => assert_eq!(super::unpack(s, w, &[]), t),
                None => assert_eq!(super::unpack(s, [0, super::LONG], &t), t),
            }
        }
        assert!(super::pack(5, [70_000, 0, 3, 60, super::NONE]).is_none());
    }
}
