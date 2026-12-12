//! simdjson's stage 1 (`json_structural_indexer::index<64>`), written over `rerail_simd::u8x64`
//! and `rerail_ukl_lanes::wide_ops::prefix_xor_u64` (portable 64-byte SIMD across NEON, AVX2,
//! AVX-512, and WASM).
//!
//! Every `simdjson_inline` is `#[inline(always)]`, and `index` is one function, as simdjson's
//! `dom_parser_implementation::stage1` (`simdjson_flatten`) is.

use rerail_simd::prelude::*;

use crate::Code;

// ---------------------------------------------------------------------------------------------
// Portable 64-byte vector (`u8x64`) and its bitmasks.

/// `simd8x64<u8>`: a 64-byte block as one generic `u8x64` vector.
#[derive(Clone, Copy)]
pub(crate) struct Simd8x64(pub(crate) u8x64);

impl Simd8x64 {
    /// `simd8x64(const T ptr[64])`.
    #[inline(always)]
    pub(crate) unsafe fn load(ptr: *const u8) -> Self {
        // SAFETY: the caller's block has 64 bytes.
        Self(u8x64::from_slice(unsafe { core::slice::from_raw_parts(ptr, 64) }))
    }

    /// `eq`.
    #[inline(always)]
    pub(crate) fn eq(&self, m: u8) -> u64 {
        self.0.simd_eq(u8x64::splat(m)).to_bitmask()
    }

    /// `lteq`.
    #[inline(always)]
    pub(crate) fn lteq(&self, m: u8) -> u64 {
        self.0.simd_le(u8x64::splat(m)).to_bitmask()
    }
}

// ---------------------------------------------------------------------------------------------
// simdjson/arm64/bitmanipulation.h and bitmask.h.

/// `prefix_xor`: `ROUNDS` uses six shift-XOR rounds; `PMULL` / `PMULL_RAW` delegate to
/// `rerail_ukl_lanes::wide_ops::prefix_xor_u64` (hardware PMULL / PCLMULQDQ).
pub(crate) const ROUNDS: u8 = 0;
pub(crate) const PMULL: u8 = 1;
pub(crate) const PMULL_RAW: u8 = 2;

#[inline(always)]
pub(crate) fn prefix_xor<const PMULL: bool>(mut bitmask: u64) -> u64 {
    if PMULL {
        return rerail_ukl_lanes::wide_ops::prefix_xor_u64(bitmask);
    }
    bitmask ^= bitmask << 1;
    bitmask ^= bitmask << 2;
    bitmask ^= bitmask << 4;
    bitmask ^= bitmask << 8;
    bitmask ^= bitmask << 16;
    bitmask ^= bitmask << 32;
    bitmask
}

/// `reverse_bits`: `rbit`.
#[inline(always)]
fn reverse_bits(input_num: u64) -> u64 {
    input_num.reverse_bits()
}

/// `leading_zeroes`: `clz`.
#[inline(always)]
fn leading_zeroes(input_num: u64) -> u32 {
    input_num.leading_zeros()
}

/// `zero_leading_bit`. Where `leading_zeroes` is 64 the result is never used (simdjson's comment);
/// `wrapping_shr` is the shift arm64's `lsr` makes.
#[inline(always)]
fn zero_leading_bit(rev_bits: u64, leading_zeroes: u32) -> u64 {
    rev_bits ^ 0x8000000000000000u64.wrapping_shr(leading_zeroes)
}

// ---------------------------------------------------------------------------------------------
// `json_character_block::classify` over generic `u8x64`.

/// `json_character_block`: white space and operators (`[]{},:`).
#[derive(Clone, Copy)]
struct JsonCharacterBlock {
    whitespace: u64,
    op: u64,
}

impl JsonCharacterBlock {
    #[inline(always)]
    fn scalar(&self) -> u64 {
        !(self.op | self.whitespace)
    }

    /// `classify`: an operator is a byte equal to its entry in `OP_TABLE`, indexed by
    /// `(byte + 3) >> 4`; white space is a space (`0x20`) or a byte `< 16` whose `WS_TABLE` entry is non-zero.
    #[inline(always)]
    fn classify(input: &Simd8x64) -> Self {
        const OP_TABLE: [u8; 16] = [0xff, 0, b',', b':', 0, b'[', b']', b'{', b'}', 0, 0, 0, 0, 0, 0, 0];
        const WS_TABLE: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0, 0];
        let d = input.0;
        let op_idx = (d + u8x64::splat(3)) >> 4u8;
        let op = op_idx.lookup16(Simd::from_array(OP_TABLE)).simd_eq(d).to_bitmask();
        let ws = (d.simd_eq(u8x64::splat(b' ')) | d.lookup16(Simd::from_array(WS_TABLE)).simd_ne(u8x64::splat(0))).to_bitmask();
        JsonCharacterBlock { whitespace: ws, op }
    }
}

/// `is_ascii`.
#[inline(always)]
fn is_ascii(input: &Simd8x64) -> bool {
    !input.0.simd_ge(u8x64::splat(0x80)).any()
}

/// `must_be_2_3_continuation` over 64 byte lanes.
#[inline(always)]
fn must_be_2_3_continuation(prev2: u8x64, prev3: u8x64) -> u8x64 {
    let is_third_byte = prev2.saturating_sub(u8x64::splat(0xe0 - 0x80));
    let is_fourth_byte = prev3.saturating_sub(u8x64::splat(0xf0 - 0x80));
    is_third_byte | is_fourth_byte
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/utf8_lookup4_algorithm.h over 64-byte `u8x64`.

const TOO_SHORT: u8 = 1 << 0;
const TOO_LONG: u8 = 1 << 1;
const OVERLONG_3: u8 = 1 << 2;
const SURROGATE: u8 = 1 << 4;
const OVERLONG_2: u8 = 1 << 5;
const TWO_CONTS: u8 = 1 << 7;
const TOO_LARGE: u8 = 1 << 3;
const TOO_LARGE_1000: u8 = 1 << 6;
const OVERLONG_4: u8 = 1 << 6;
const CARRY: u8 = TOO_SHORT | TOO_LONG | TWO_CONTS;

const BYTE_1_HIGH: [u8; 16] = [
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TOO_LONG,
    TWO_CONTS,
    TWO_CONTS,
    TWO_CONTS,
    TWO_CONTS,
    TOO_SHORT | OVERLONG_2,
    TOO_SHORT,
    TOO_SHORT | OVERLONG_3 | SURROGATE,
    TOO_SHORT | TOO_LARGE | TOO_LARGE_1000 | OVERLONG_4,
];
const BYTE_1_LOW: [u8; 16] = [
    CARRY | OVERLONG_3 | OVERLONG_2 | OVERLONG_4,
    CARRY | OVERLONG_2,
    CARRY,
    CARRY,
    CARRY | TOO_LARGE,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000 | SURROGATE,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
    CARRY | TOO_LARGE | TOO_LARGE_1000,
];
const BYTE_2_HIGH: [u8; 16] = [
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_LONG | OVERLONG_2 | TWO_CONTS | OVERLONG_3 | TOO_LARGE_1000 | OVERLONG_4,
    TOO_LONG | OVERLONG_2 | TWO_CONTS | OVERLONG_3 | TOO_LARGE,
    TOO_LONG | OVERLONG_2 | TWO_CONTS | SURROGATE | TOO_LARGE,
    TOO_LONG | OVERLONG_2 | TWO_CONTS | SURROGATE | TOO_LARGE,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
    TOO_SHORT,
];

/// `check_special_cases` over 64 byte lanes.
#[inline(always)]
fn check_special_cases(input: u8x64, prev1: u8x64) -> u8x64 {
    let byte_1_high = (prev1 >> 4u8).lookup16(Simd::from_array(BYTE_1_HIGH));
    let byte_1_low = (prev1 & u8x64::splat(0x0f)).lookup16(Simd::from_array(BYTE_1_LOW));
    let byte_2_high = (input >> 4u8).lookup16(Simd::from_array(BYTE_2_HIGH));
    byte_1_high & byte_1_low & byte_2_high
}

/// `utf8_checker` over 64-byte `u8x64` blocks.
pub(crate) struct Utf8Checker {
    error: u8x64,
    prev_tail: [u8; 3],
    prev_incomplete: bool,
    incomplete_error: bool,
}

impl Utf8Checker {
    #[inline(always)]
    pub(crate) fn new() -> Self {
        Utf8Checker {
            error: u8x64::splat(0),
            prev_tail: [0; 3],
            prev_incomplete: false,
            incomplete_error: false,
        }
    }

    #[inline(always)]
    pub(crate) fn check_eof(&mut self) {
        self.incomplete_error |= self.prev_incomplete;
    }

    #[inline(always)]
    pub(crate) fn check_next_input(&mut self, input: &Simd8x64) {
        if is_ascii(input) {
            self.incomplete_error |= self.prev_incomplete;
            self.prev_incomplete = false;
            self.prev_tail = [0; 3];
        } else {
            let arr = input.0.as_array();
            let mut win = [0u8; 67];
            win[..3].copy_from_slice(&self.prev_tail);
            win[3..].copy_from_slice(arr);
            let prev1 = u8x64::from_slice(&win[2..66]);
            let prev2 = u8x64::from_slice(&win[1..65]);
            let prev3 = u8x64::from_slice(&win[0..64]);
            let sc = check_special_cases(input.0, prev1);
            let must23 = must_be_2_3_continuation(prev2, prev3) & u8x64::splat(0x80);
            self.error |= must23 ^ sc;
            self.prev_tail = [arr[61], arr[62], arr[63]];
            self.prev_incomplete = arr[61] >= 0xf0 || arr[62] >= 0xe0 || arr[63] >= 0xc0;
        }
    }

    #[inline(always)]
    pub(crate) fn errors(&self) -> Code {
        if self.incomplete_error || self.error.simd_ne(u8x64::splat(0)).any() { Code::Utf8Error } else { Code::Success }
    }
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/json_escape_scanner.h (arm64: `SIMDJSON_SKIP_BACKSLASH_SHORT_CIRCUIT`, so no
// branch on a block with no backslash).

const ODD_BITS: u64 = 0xAAAAAAAAAAAAAAAA;

/// `json_escape_scanner`.
struct JsonEscapeScanner {
    next_is_escaped: u64,
}

impl JsonEscapeScanner {
    /// `next`: the escaped characters (the escape characters are not used by stage 1).
    #[inline(always)]
    fn next(&mut self, backslash: u64) -> u64 {
        let escape_and_terminal_code = Self::next_escape_and_terminal_code(backslash & !self.next_is_escaped);
        let escaped = escape_and_terminal_code ^ (backslash | self.next_is_escaped);
        let escape = escape_and_terminal_code & backslash;
        self.next_is_escaped = escape >> 63;
        escaped
    }

    #[inline(always)]
    fn next_escape_and_terminal_code(potential_escape: u64) -> u64 {
        let maybe_escaped = potential_escape << 1;
        let maybe_escaped_and_odd_bits = maybe_escaped | ODD_BITS;
        let even_series_codes_and_odd_bits = maybe_escaped_and_odd_bits.wrapping_sub(potential_escape);
        even_series_codes_and_odd_bits ^ ODD_BITS
    }
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/json_string_scanner.h.

/// `json_string_block`.
#[derive(Clone, Copy)]
pub(crate) struct JsonStringBlock {
    quote: u64,
    in_string: u64,
}

impl JsonStringBlock {
    #[inline(always)]
    pub(crate) fn non_quote_inside_string(&self, mask: u64) -> u64 {
        mask & self.in_string
    }
    #[inline(always)]
    fn string_tail(&self) -> u64 {
        self.in_string ^ self.quote
    }
}

/// `json_string_scanner`.
struct JsonStringScanner {
    escape_scanner: JsonEscapeScanner,
    prev_in_string: u64,
}

impl JsonStringScanner {
    #[inline(always)]
    fn next<const FORM: u8>(&mut self, input: &Simd8x64) -> JsonStringBlock {
        let backslash = input.eq(b'\\');
        let escaped = self.escape_scanner.next(backslash);
        let raw = input.eq(b'"');
        let quote = raw & !escaped;
        let toggle = match FORM {
            ROUNDS => prefix_xor::<false>(quote),
            PMULL => prefix_xor::<true>(quote),
            _ => {
                // The multiply of the quotes as they come from the vector registers, escaped or
                // not: prefix XOR is linear, so the escaped ones' part is taken back out, where
                // there are any.
                let mut t = prefix_xor::<true>(raw);
                let wrong = raw & escaped;
                if wrong != 0 {
                    core::hint::cold_path();
                    t ^= prefix_xor::<false>(wrong);
                }
                t
            }
        };
        let in_string = toggle ^ self.prev_in_string;
        self.prev_in_string = ((in_string as i64) >> 63) as u64;
        JsonStringBlock { quote, in_string }
    }

    #[inline(always)]
    fn finish(&self) -> Code {
        if self.prev_in_string != 0 { Code::UnclosedString } else { Code::Success }
    }
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/json_scanner.h.

/// `json_block`.
#[derive(Clone, Copy)]
pub(crate) struct JsonBlock {
    pub(crate) string: JsonStringBlock,
    characters: JsonCharacterBlock,
    follows_potential_nonquote_scalar: u64,
}

impl JsonBlock {
    /// `structural_start`.
    #[inline(always)]
    pub(crate) fn structural_start(&self) -> u64 {
        self.potential_structural_start() & !self.string.string_tail()
    }
    #[inline(always)]
    fn potential_structural_start(&self) -> u64 {
        self.characters.op | self.potential_scalar_start()
    }
    #[inline(always)]
    fn potential_scalar_start(&self) -> u64 {
        self.characters.scalar() & !self.follows_potential_nonquote_scalar
    }
}

/// `json_scanner`.
pub(crate) struct JsonScanner {
    prev_scalar: u64,
    string_scanner: JsonStringScanner,
}

/// `follows`.
#[inline(always)]
fn follows(m: u64, overflow: &mut u64) -> u64 {
    let result = (m << 1) | *overflow;
    *overflow = m >> 63;
    result
}

impl JsonScanner {
    pub(crate) fn new() -> Self {
        JsonScanner { prev_scalar: 0, string_scanner: JsonStringScanner { escape_scanner: JsonEscapeScanner { next_is_escaped: 0 }, prev_in_string: 0 } }
    }

    /// `next`.
    #[inline(always)]
    pub(crate) fn next<const FORM: u8>(&mut self, input: &Simd8x64) -> JsonBlock {
        let strings = self.string_scanner.next::<FORM>(input);
        let characters = JsonCharacterBlock::classify(input);
        let nonquote_scalar = characters.scalar() & !strings.quote;
        let follows_nonquote_scalar = follows(nonquote_scalar, &mut self.prev_scalar);
        JsonBlock { string: strings, characters, follows_potential_nonquote_scalar: follows_nonquote_scalar }
    }

    /// `finish`.
    #[inline(always)]
    pub(crate) fn finish(&self) -> Code {
        self.string_scanner.finish()
    }
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/json_structural_indexer.h's `bit_indexer`, with the arm64 implementation's own
// `write` (`SIMDJSON_GENERIC_JSON_STRUCTURAL_INDEXER_CUSTOM_BIT_INDEXER`): four indexes
// unconditionally, then by twos up to 24, then one at a time. `SIMDJSON_PREFER_REVERSE_BITS`: the
// bits reversed once, each index a `clz`.

/// `bit_indexer`.
pub(crate) struct BitIndexer {
    pub(crate) tail: *mut u32,
}

impl BitIndexer {
    /// `write_index`.
    #[inline(always)]
    fn write_index(&self, idx: u32, rev_bits: &mut u64, i: usize) {
        let lz = leading_zeroes(*rev_bits);
        // SAFETY: the index buffer has room for every block's 64 and the slack after them
        // (`Parser::ready`).
        unsafe { *self.tail.add(i) = idx.wrapping_add(lz) };
        *rev_bits = zero_leading_bit(*rev_bits, lz);
    }

    /// `write`.
    #[inline(always)]
    pub(crate) fn write(&mut self, idx: u32, bits: u64) {
        if bits == 0 {
            return;
        }
        let cnt = bits.count_ones() as usize;
        let mut bits = reverse_bits(bits);
        // `write_indexes<0, 4>`.
        self.write_index(idx, &mut bits, 0);
        self.write_index(idx, &mut bits, 1);
        self.write_index(idx, &mut bits, 2);
        self.write_index(idx, &mut bits, 3);
        if 4 < cnt {
            // `write_indexes_stepped<4, 24, 2>`: two, then two more while the count goes past them,
            // each test nested in the last, as the template expands.
            macro_rules! stepped {
                ($i:expr) => {
                    self.write_index(idx, &mut bits, $i);
                    self.write_index(idx, &mut bits, $i + 1);
                };
                ($i:expr, $($rest:expr),+) => {
                    self.write_index(idx, &mut bits, $i);
                    self.write_index(idx, &mut bits, $i + 1);
                    if $i + 2 < cnt {
                        stepped!($($rest),+);
                    }
                };
            }
            stepped!(4, 6, 8, 10, 12, 14, 16, 18, 20, 22);
        }
        if 24 < cnt {
            for i in 24..cnt {
                self.write_index(idx, &mut bits, i);
            }
        }
        // SAFETY: within the buffer, as each write.
        self.tail = unsafe { self.tail.add(cnt) };
    }
}

// ---------------------------------------------------------------------------------------------
// generic/stage1/json_structural_indexer.h: `index<64>`, `step<64>`, `next` and `finish`, for the
// whole-document mode (`stage1_mode::regular`).

/// The structural index of `buf[..len]` (with simdjson's 64 bytes of padding after it) into
/// `indexes`, which has room for `len` rounded up to 64, and 2 + 7 more; its count, or simdjson's
/// error. As simdjson, the three entries after the count are `len`, `len` and 0.
///
/// # Safety
/// `buf` has `len + 64` bytes; `indexes` has the room above.
#[inline(never)]
pub(crate) unsafe fn index<const FORM: u8>(buf: *const u8, len: usize, indexes: *mut u32) -> Result<u32, Code> {
    if len == 0 {
        return Err(Code::Empty);
    }
    // `buf_block_reader<64>`.
    let lenminusstep = len.saturating_sub(64);
    let mut idx = 0usize;
    // `json_structural_indexer`.
    let mut scanner = JsonScanner::new();
    let mut checker = Utf8Checker::new();
    let mut indexer = BitIndexer { tail: indexes };
    let mut prev_structurals = 0u64;
    let mut unescaped_chars_error = 0u64;
    // `step<64>` and `next`.
    macro_rules! step {
        ($block:expr) => {{
            // SAFETY: a full block, or the remainder's copy: 64 bytes.
            let in_1 = unsafe { Simd8x64::load($block) };
            let block_1 = scanner.next::<FORM>(&in_1);
            let unescaped = in_1.lteq(0x1F);
            checker.check_next_input(&in_1);
            // Output *last* iteration's structurals to the parser.
            indexer.write((idx as u32).wrapping_sub(64), prev_structurals);
            prev_structurals = block_1.structural_start();
            unescaped_chars_error |= block_1.string.non_quote_inside_string(unescaped);
            idx += 64;
        }};
    }
    while idx < lenminusstep {
        // SAFETY: `idx + 64 <= len`.
        let block = unsafe { buf.add(idx) };
        step!(block);
    }
    // `get_remainder`: the last block, padded with spaces.
    let mut block = [0x20u8; 64];
    if len == idx {
        return Err(Code::UnexpectedError);
    }
    // SAFETY: `len - idx` bytes of `buf` from `idx`, at most 64.
    unsafe { core::ptr::copy_nonoverlapping(buf.add(idx), block.as_mut_ptr(), len - idx) };
    step!(block.as_ptr());
    // `finish`.
    indexer.write((idx as u32).wrapping_sub(64), prev_structurals);
    let error = scanner.finish();
    // SAFETY: within the buffer.
    let n = unsafe { indexer.tail.offset_from(indexes) } as u32;
    unsafe {
        *indexes.add(n as usize) = len as u32;
        *indexes.add(n as usize + 1) = len as u32;
        *indexes.add(n as usize + 2) = 0;
    }
    if error != Code::Success {
        return Err(error);
    }
    if unescaped_chars_error != 0 {
        return Err(Code::UnescapedChars);
    }
    if n == 0 {
        return Err(Code::Empty);
    }
    // SAFETY: `n > 0`.
    if unsafe { *indexes.add(n as usize - 1) } as usize > len {
        return Err(Code::UnexpectedError);
    }
    checker.check_eof();
    match checker.errors() {
        Code::Success => Ok(n),
        e => Err(e),
    }
}
