//! A record's token as the device's token pass stores it (`<ukl/token.h>`, the same format): one word, its low 4 bits
//! its tag; a token whose fields pass their bits whole among the file's long tokens.

/// No token, and no refusal.
pub const NONE: u32 = u32::MAX;
/// The kinds a word holds (0 to 12); the tags past them.
pub const KINDS: u32 = 13;
pub const NO_TOKEN: u32 = 13;
pub const REFUSED: u32 = 14;
pub const LONG: u32 = 15;
/// A long token's words in the long tokens' area (`<ukl/token.h>`): its record's start, its token's place, its five
/// words, one unused.
pub const LONG_WORDS: usize = 8;

/// Token `t` (its end, kind, nodes, last node's start, refusal) of a record starting at `s`, `inner` where it is a
/// leaf in its delimiters alone (`leaf_in`'s two nodes: its nodes' field 0): its word, or `None` where it is long
/// (stored whole, `inner` its area's last word).
pub fn pack(s: u32, t: [u32; 5], inner: bool) -> Option<u32> {
    let [end, kind, nodes, last, err] = t;
    if kind == NONE && err == NONE {
        Some(NO_TOKEN)
    } else if err != NONE && err >= s && err - s < 1 << 28 {
        Some(REFUSED | (err - s) << 4)
    } else if err == NONE && end >= s && end - s < 65536 && last >= s && last - s < 256 && kind < KINDS && nodes < 16 {
        Some(kind | (if inner && nodes == 2 { 0 } else { nodes }) << 4 | (last - s) << 8 | (end - s) << 16)
    } else {
        None
    }
}

/// The five words of the token at word `w`, its record starting at `s`, the file's long tokens' area `long`
/// (`LONG_WORDS` each).
pub fn unpack(s: u32, w: u32, long: &[u32]) -> [u32; 5] {
    match w & 15 {
        NO_TOKEN => [0, NONE, 0, 0, NONE],
        REFUSED => [0, NONE, 0, 0, s + (w >> 4)],
        LONG => core::array::from_fn(|k| long[LONG_WORDS * (w >> 4) as usize + 2 + k]),
        kind => [s + (w >> 16), kind, if (w >> 4) & 15 == 0 { 2 } else { (w >> 4) & 15 }, s + ((w >> 8) & 255), NONE],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_packed_token_unpacks() {
        for (s, t, inner) in [(10, [12, 1, 1, 10, super::NONE], false), (0, [0, super::NONE, 0, 0, super::NONE], false), (7, [0, super::NONE, 0, 0, 9], false), (5, [70_000, 0, 3, 60, super::NONE], false), (5, [40, 0, 20, 30, super::NONE], false), (5, [40, 0, 3, 300, super::NONE], false), (5, [12, 0, 2, 6, super::NONE], true), (5, [12, 0, 2, 6, super::NONE], false)] {
            match super::pack(s, t, inner) {
                Some(w) => assert_eq!(super::unpack(s, w, &[]), t),
                None => {
                    let mut area = vec![s, 0];
                    area.extend(t);
                    area.push(0);
                    assert_eq!(super::unpack(s, super::LONG, &area), t);
                }
            }
        }
        assert!(super::pack(5, [70_000, 0, 3, 60, super::NONE], false).is_none());
        assert!(super::pack(5, [40, 0, 20, 30, super::NONE], false).is_none(), "16 nodes: long");
        assert!(super::pack(5, [40, 0, 3, 300, super::NONE], false).is_none(), "its last node 295 past its start: long");
        assert_eq!(super::pack(5, [12, 0, 2, 6, super::NONE], true).map(|w| (w >> 4) & 15), Some(0), "a leaf in: its nodes' field 0");
        assert_eq!(super::pack(5, [12, 0, 2, 6, super::NONE], false).map(|w| (w >> 4) & 15), Some(2));
    }
}
