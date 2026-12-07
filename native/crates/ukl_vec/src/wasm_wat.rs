//! Zero-dependency WebAssembly 2.0 + SIMD128 binary-to-WAT disassembler.
//!
//! Decodes a `.wasm` binary emitted by [`crate::wasm`] (or any standard Wasm 2.0 + SIMD128 module)
//! into indented WebAssembly Text Format (WAT), covering core scalar instructions, control flow,
//! bulk-memory (`0xFC`), and the full SIMD128 (`0xFD`) instruction set.

use std::fmt::Write as _;

use crate::Error;

struct Cur<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Cur<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }

    fn left(&self) -> usize {
        self.b.len().saturating_sub(self.i)
    }

    fn u8(&mut self) -> Result<u8, Error> {
        let v = *self.b.get(self.i).ok_or_else(|| Error("wasm: unexpected EOF".into()))?;
        self.i += 1;
        Ok(v)
    }

    fn bytes(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.i.checked_add(n).ok_or_else(|| Error("wasm: slice overflow".into()))?;
        let s = self.b.get(self.i..end).ok_or_else(|| Error("wasm: unexpected EOF".into()))?;
        self.i = end;
        Ok(s)
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let (mut v, mut sh) = (0u32, 0u32);
        loop {
            let byte = self.u8()?;
            v |= u32::from(byte & 0x7F) << sh;
            if byte & 0x80 == 0 {
                return Ok(v);
            }
            sh += 7;
            if sh >= 35 {
                return Err(Error("wasm: leb128 u32 overflow".into()));
            }
        }
    }

    fn i32(&mut self) -> Result<i32, Error> {
        let (mut v, mut sh) = (0i64, 0u32);
        loop {
            let byte = self.u8()?;
            v |= i64::from(byte & 0x7F) << sh;
            sh += 7;
            if byte & 0x80 == 0 {
                if sh < 32 && (byte & 0x40) != 0 {
                    v |= !0i64 << sh;
                }
                return Ok(v as i32);
            }
            if sh >= 35 {
                return Err(Error("wasm: leb128 i32 overflow".into()));
            }
        }
    }

    fn i64(&mut self) -> Result<i64, Error> {
        let (mut v, mut sh) = (0i64, 0u32);
        loop {
            let byte = self.u8()?;
            v |= i64::from(byte & 0x7F) << sh;
            sh += 7;
            if byte & 0x80 == 0 {
                if sh < 64 && (byte & 0x40) != 0 {
                    v |= !0i64 << sh;
                }
                return Ok(v);
            }
            if sh >= 70 {
                return Err(Error("wasm: leb128 i64 overflow".into()));
            }
        }
    }

    fn f32(&mut self) -> Result<f32, Error> {
        let s = self.bytes(4)?;
        Ok(f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn f64(&mut self) -> Result<f64, Error> {
        let s = self.bytes(8)?;
        Ok(f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
    }

    fn str(&mut self) -> Result<String, Error> {
        let len = self.u32()? as usize;
        Ok(String::from_utf8_lossy(self.bytes(len)?).into_owned())
    }
}

fn valtype(b: u8) -> &'static str {
    match b {
        0x7F => "i32",
        0x7E => "i64",
        0x7D => "f32",
        0x7C => "f64",
        0x7B => "v128",
        0x70 => "funcref",
        0x6F => "externref",
        _ => "?",
    }
}

fn blocktype(c: &mut Cur<'_>) -> Result<String, Error> {
    let b = c.u8()?;
    Ok(match b {
        0x40 => String::new(),
        0x7F | 0x7E | 0x7D | 0x7C | 0x7B | 0x70 | 0x6F => format!(" (result {})", valtype(b)),
        _ => {
            c.i -= 1;
            let idx = c.i32()?;
            format!(" (type {idx})")
        }
    })
}

fn memarg(c: &mut Cur<'_>, natural_align: u32) -> Result<String, Error> {
    let align_log2 = c.u32()?;
    let offset = c.u32()?;
    let mut s = String::new();
    if offset != 0 {
        let _ = write!(s, " offset={offset}");
    }
    let align = 1u32.checked_shl(align_log2).unwrap_or(1);
    if align != natural_align {
        let _ = write!(s, " align={align}");
    }
    Ok(s)
}

fn fmt_f32(v: f32) -> String {
    if v.is_nan() {
        format!("nan:0x{:x}", v.to_bits() & 0x7F_FFFF)
    } else if v.is_infinite() {
        if v.is_sign_negative() { "-inf".into() } else { "inf".into() }
    } else {
        format!("{v}")
    }
}

fn fmt_f64(v: f64) -> String {
    if v.is_nan() {
        format!("nan:0x{:x}", v.to_bits() & 0xF_FFFF_FFFF_FFFF)
    } else if v.is_infinite() {
        if v.is_sign_negative() { "-inf".into() } else { "inf".into() }
    } else {
        format!("{v}")
    }
}

fn simd_name(sub: u32) -> Option<(&'static str, SimdImm)> {
    use SimdImm::*;
    Some(match sub {
        0 => ("v128.load", Mem(16)),
        1 => ("v128.load8x8_s", Mem(8)),
        2 => ("v128.load8x8_u", Mem(8)),
        3 => ("v128.load16x4_s", Mem(8)),
        4 => ("v128.load16x4_u", Mem(8)),
        5 => ("v128.load32x2_s", Mem(8)),
        6 => ("v128.load32x2_u", Mem(8)),
        7 => ("v128.load8_splat", Mem(1)),
        8 => ("v128.load16_splat", Mem(2)),
        9 => ("v128.load32_splat", Mem(4)),
        10 => ("v128.load64_splat", Mem(8)),
        11 => ("v128.store", Mem(16)),
        12 => ("v128.const", Const16),
        13 => ("i8x16.shuffle", Shuffle16),
        14 => ("i8x16.swizzle", None),
        15 => ("i8x16.splat", None),
        16 => ("i16x8.splat", None),
        17 => ("i32x4.splat", None),
        18 => ("i64x2.splat", None),
        19 => ("f32x4.splat", None),
        20 => ("f64x2.splat", None),
        21 => ("i8x16.extract_lane_s", Lane),
        22 => ("i8x16.extract_lane_u", Lane),
        23 => ("i8x16.replace_lane", Lane),
        24 => ("i16x8.extract_lane_s", Lane),
        25 => ("i16x8.extract_lane_u", Lane),
        26 => ("i16x8.replace_lane", Lane),
        27 => ("i32x4.extract_lane", Lane),
        28 => ("i32x4.replace_lane", Lane),
        29 => ("i64x2.extract_lane", Lane),
        30 => ("i64x2.replace_lane", Lane),
        31 => ("f32x4.extract_lane", Lane),
        32 => ("f32x4.replace_lane", Lane),
        33 => ("f64x2.extract_lane", Lane),
        34 => ("f64x2.replace_lane", Lane),
        35 => ("i8x16.eq", None),
        36 => ("i8x16.ne", None),
        37 => ("i8x16.lt_s", None),
        38 => ("i8x16.lt_u", None),
        39 => ("i8x16.gt_s", None),
        40 => ("i8x16.gt_u", None),
        41 => ("i8x16.le_s", None),
        42 => ("i8x16.le_u", None),
        43 => ("i8x16.ge_s", None),
        44 => ("i8x16.ge_u", None),
        45 => ("i16x8.eq", None),
        46 => ("i16x8.ne", None),
        47 => ("i16x8.lt_s", None),
        48 => ("i16x8.lt_u", None),
        49 => ("i16x8.gt_s", None),
        50 => ("i16x8.gt_u", None),
        51 => ("i16x8.le_s", None),
        52 => ("i16x8.le_u", None),
        53 => ("i16x8.ge_s", None),
        54 => ("i16x8.ge_u", None),
        55 => ("i32x4.eq", None),
        56 => ("i32x4.ne", None),
        57 => ("i32x4.lt_s", None),
        58 => ("i32x4.lt_u", None),
        59 => ("i32x4.gt_s", None),
        60 => ("i32x4.gt_u", None),
        61 => ("i32x4.le_s", None),
        62 => ("i32x4.le_u", None),
        63 => ("i32x4.ge_s", None),
        64 => ("i32x4.ge_u", None),
        65 => ("f32x4.eq", None),
        66 => ("f32x4.ne", None),
        67 => ("f32x4.lt", None),
        68 => ("f32x4.gt", None),
        69 => ("f32x4.le", None),
        70 => ("f32x4.ge", None),
        71 => ("f64x2.eq", None),
        72 => ("f64x2.ne", None),
        73 => ("f64x2.lt", None),
        74 => ("f64x2.gt", None),
        75 => ("f64x2.le", None),
        76 => ("f64x2.ge", None),
        77 => ("v128.not", None),
        78 => ("v128.and", None),
        79 => ("v128.andnot", None),
        80 => ("v128.or", None),
        81 => ("v128.xor", None),
        82 => ("v128.bitselect", None),
        83 => ("v128.any_true", None),
        84 => ("v128.load8_lane", MemLane(1)),
        85 => ("v128.load16_lane", MemLane(2)),
        86 => ("v128.load32_lane", MemLane(4)),
        87 => ("v128.load64_lane", MemLane(8)),
        88 => ("v128.store8_lane", MemLane(1)),
        89 => ("v128.store16_lane", MemLane(2)),
        90 => ("v128.store32_lane", MemLane(4)),
        91 => ("v128.store64_lane", MemLane(8)),
        92 => ("v128.load32_zero", Mem(4)),
        93 => ("v128.load64_zero", Mem(8)),
        94 => ("f32x4.demote_f64x2_zero", None),
        95 => ("f64x2.promote_low_f32x4", None),
        96 => ("i8x16.abs", None),
        97 => ("i8x16.neg", None),
        98 => ("i8x16.popcnt", None),
        99 => ("i8x16.all_true", None),
        100 => ("i8x16.bitmask", None),
        101 => ("i8x16.narrow_i16x8_s", None),
        102 => ("i8x16.narrow_i16x8_u", None),
        103 => ("f32x4.ceil", None),
        104 => ("f32x4.floor", None),
        105 => ("f32x4.trunc", None),
        106 => ("f32x4.nearest", None),
        107 => ("i8x16.shl", None),
        108 => ("i8x16.shr_s", None),
        109 => ("i8x16.shr_u", None),
        110 => ("i8x16.add", None),
        111 => ("i8x16.add_sat_s", None),
        112 => ("i8x16.add_sat_u", None),
        113 => ("i8x16.sub", None),
        114 => ("i8x16.sub_sat_s", None),
        115 => ("i8x16.sub_sat_u", None),
        116 => ("f64x2.ceil", None),
        117 => ("f64x2.floor", None),
        118 => ("i8x16.min_s", None),
        119 => ("i8x16.min_u", None),
        120 => ("i8x16.max_s", None),
        121 => ("i8x16.max_u", None),
        122 => ("f64x2.trunc", None),
        123 => ("i8x16.avgr_u", None),
        124 => ("i16x8.extadd_pairwise_i8x16_s", None),
        125 => ("i16x8.extadd_pairwise_i8x16_u", None),
        126 => ("i32x4.extadd_pairwise_i16x8_s", None),
        127 => ("i32x4.extadd_pairwise_i16x8_u", None),
        128 => ("i16x8.abs", None),
        129 => ("i16x8.neg", None),
        130 => ("i16x8.q15mulr_sat_s", None),
        131 => ("i16x8.all_true", None),
        132 => ("i16x8.bitmask", None),
        133 => ("i16x8.narrow_i32x4_s", None),
        134 => ("i16x8.narrow_i32x4_u", None),
        135 => ("i16x8.extend_low_i8x16_s", None),
        136 => ("i16x8.extend_high_i8x16_s", None),
        137 => ("i16x8.extend_low_i8x16_u", None),
        138 => ("i16x8.extend_high_i8x16_u", None),
        139 => ("i16x8.shl", None),
        140 => ("i16x8.shr_s", None),
        141 => ("i16x8.shr_u", None),
        142 => ("i16x8.add", None),
        143 => ("i16x8.add_sat_s", None),
        144 => ("i16x8.add_sat_u", None),
        145 => ("i16x8.sub", None),
        146 => ("i16x8.sub_sat_s", None),
        147 => ("i16x8.sub_sat_u", None),
        148 => ("f64x2.nearest", None),
        149 => ("i16x8.mul", None),
        150 => ("i16x8.min_s", None),
        151 => ("i16x8.min_u", None),
        152 => ("i16x8.max_s", None),
        153 => ("i16x8.max_u", None),
        155 => ("i16x8.avgr_u", None),
        156 => ("i16x8.extmul_low_i8x16_s", None),
        157 => ("i16x8.extmul_high_i8x16_s", None),
        158 => ("i16x8.extmul_low_i8x16_u", None),
        159 => ("i16x8.extmul_high_i8x16_u", None),
        160 => ("i32x4.abs", None),
        161 => ("i32x4.neg", None),
        163 => ("i32x4.all_true", None),
        164 => ("i32x4.bitmask", None),
        167 => ("i32x4.extend_low_i16x8_s", None),
        168 => ("i32x4.extend_high_i16x8_s", None),
        169 => ("i32x4.extend_low_i16x8_u", None),
        170 => ("i32x4.extend_high_i16x8_u", None),
        171 => ("i32x4.shl", None),
        172 => ("i32x4.shr_s", None),
        173 => ("i32x4.shr_u", None),
        174 => ("i32x4.add", None),
        177 => ("i32x4.sub", None),
        181 => ("i32x4.mul", None),
        182 => ("i32x4.min_s", None),
        183 => ("i32x4.min_u", None),
        184 => ("i32x4.max_s", None),
        185 => ("i32x4.max_u", None),
        186 => ("i32x4.dot_i16x8_s", None),
        188 => ("i32x4.extmul_low_i16x8_s", None),
        189 => ("i32x4.extmul_high_i16x8_s", None),
        190 => ("i32x4.extmul_low_i16x8_u", None),
        191 => ("i32x4.extmul_high_i16x8_u", None),
        192 => ("i64x2.abs", None),
        193 => ("i64x2.neg", None),
        195 => ("i64x2.all_true", None),
        196 => ("i64x2.bitmask", None),
        199 => ("i64x2.extend_low_i32x4_s", None),
        200 => ("i64x2.extend_high_i32x4_s", None),
        201 => ("i64x2.extend_low_i32x4_u", None),
        202 => ("i64x2.extend_high_i32x4_u", None),
        203 => ("i64x2.shl", None),
        204 => ("i64x2.shr_s", None),
        205 => ("i64x2.shr_u", None),
        206 => ("i64x2.add", None),
        209 => ("i64x2.sub", None),
        213 => ("i64x2.mul", None),
        214 => ("i64x2.eq", None),
        215 => ("i64x2.ne", None),
        216 => ("i64x2.lt_s", None),
        217 => ("i64x2.gt_s", None),
        218 => ("i64x2.le_s", None),
        219 => ("i64x2.ge_s", None),
        220 => ("i64x2.extmul_low_i32x4_s", None),
        221 => ("i64x2.extmul_high_i32x4_s", None),
        222 => ("i64x2.extmul_low_i32x4_u", None),
        223 => ("i64x2.extmul_high_i32x4_u", None),
        224 => ("f32x4.abs", None),
        225 => ("f32x4.neg", None),
        227 => ("f32x4.sqrt", None),
        228 => ("f32x4.add", None),
        229 => ("f32x4.sub", None),
        230 => ("f32x4.mul", None),
        231 => ("f32x4.div", None),
        232 => ("f32x4.min", None),
        233 => ("f32x4.max", None),
        234 => ("f32x4.pmin", None),
        235 => ("f32x4.pmax", None),
        236 => ("f64x2.abs", None),
        237 => ("f64x2.neg", None),
        239 => ("f64x2.sqrt", None),
        240 => ("f64x2.add", None),
        241 => ("f64x2.sub", None),
        242 => ("f64x2.mul", None),
        243 => ("f64x2.div", None),
        244 => ("f64x2.min", None),
        245 => ("f64x2.max", None),
        246 => ("f64x2.pmin", None),
        247 => ("f64x2.pmax", None),
        248 => ("i32x4.trunc_sat_f32x4_s", None),
        249 => ("i32x4.trunc_sat_f32x4_u", None),
        250 => ("f32x4.convert_i32x4_s", None),
        251 => ("f32x4.convert_i32x4_u", None),
        252 => ("i32x4.trunc_sat_f64x2_s_zero", None),
        253 => ("i32x4.trunc_sat_f64x2_u_zero", None),
        254 => ("f64x2.convert_low_i32x4_s", None),
        255 => ("f64x2.convert_low_i32x4_u", None),
        // Relaxed-SIMD (P11 / A7)
        256 => ("i8x16.relaxed_swizzle", None),
        257 => ("i32x4.relaxed_trunc_f32x4_s", None),
        258 => ("i32x4.relaxed_trunc_f32x4_u", None),
        259 => ("i32x4.relaxed_trunc_f64x2_s_zero", None),
        260 => ("i32x4.relaxed_trunc_f64x2_u_zero", None),
        261 => ("f32x4.relaxed_madd", None),
        262 => ("f32x4.relaxed_nmadd", None),
        263 => ("f64x2.relaxed_madd", None),
        264 => ("f64x2.relaxed_nmadd", None),
        265 => ("i8x16.relaxed_laneselect", None),
        266 => ("i16x8.relaxed_laneselect", None),
        267 => ("i32x4.relaxed_laneselect", None),
        268 => ("i64x2.relaxed_laneselect", None),
        269 => ("f32x4.relaxed_min", None),
        270 => ("f32x4.relaxed_max", None),
        271 => ("f64x2.relaxed_min", None),
        272 => ("f64x2.relaxed_max", None),
        273 => ("i16x8.relaxed_q15mulr_s", None),
        274 => ("i16x8.relaxed_dot_i8x16_i7x16_s", None),
        275 => ("i32x4.relaxed_dot_i8x16_i7x16_add_s", None),
        _ => return Option::None,
    })
}

enum SimdImm {
    None,
    Lane,
    Mem(u32),
    MemLane(u32),
    Const16,
    Shuffle16,
}

fn push_indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn decode_expr(c: &mut Cur<'_>, out: &mut String, mut depth: usize, inline_const: bool) -> Result<(), Error> {
    let base_depth = depth;
    loop {
        let op = c.u8()?;
        if op == 0x0B {
            if depth == base_depth {
                return Ok(());
            }
            depth -= 1;
            if !inline_const {
                push_indent(out, depth);
                out.push_str("end\n");
            }
            continue;
        }
        if op == 0x05 {
            if !inline_const {
                push_indent(out, depth.saturating_sub(1));
                out.push_str("else\n");
            }
            continue;
        }
        if !inline_const {
            push_indent(out, depth);
        }
        let line: String = match op {
            0x00 => "unreachable".into(),
            0x01 => "nop".into(),
            0x02 => {
                let bt = blocktype(c)?;
                depth += 1;
                format!("block{bt}")
            }
            0x03 => {
                let bt = blocktype(c)?;
                depth += 1;
                format!("loop{bt}")
            }
            0x04 => {
                let bt = blocktype(c)?;
                depth += 1;
                format!("if{bt}")
            }
            0x0C => format!("br {}", c.u32()?),
            0x0D => format!("br_if {}", c.u32()?),
            0x0E => {
                let n = c.u32()?;
                let mut s = String::from("br_table");
                for _ in 0..=n {
                    let _ = write!(s, " {}", c.u32()?);
                }
                s
            }
            0x0F => "return".into(),
            0x10 => format!("call {}", c.u32()?),
            0x11 => {
                let ty = c.u32()?;
                let tbl = c.u32()?;
                format!("call_indirect (type {ty}) (table {tbl})")
            }
            0x1A => "drop".into(),
            0x1B => "select".into(),
            0x1C => {
                let n = c.u32()?;
                let mut s = String::from("select");
                for _ in 0..n {
                    let _ = write!(s, " (result {})", valtype(c.u8()?));
                }
                s
            }
            0x20 => format!("local.get {}", c.u32()?),
            0x21 => format!("local.set {}", c.u32()?),
            0x22 => format!("local.tee {}", c.u32()?),
            0x23 => format!("global.get {}", c.u32()?),
            0x24 => format!("global.set {}", c.u32()?),
            0x28 => format!("i32.load{}", memarg(c, 4)?),
            0x29 => format!("i64.load{}", memarg(c, 8)?),
            0x2A => format!("f32.load{}", memarg(c, 4)?),
            0x2B => format!("f64.load{}", memarg(c, 8)?),
            0x2C => format!("i32.load8_s{}", memarg(c, 1)?),
            0x2D => format!("i32.load8_u{}", memarg(c, 1)?),
            0x2E => format!("i32.load16_s{}", memarg(c, 2)?),
            0x2F => format!("i32.load16_u{}", memarg(c, 2)?),
            0x30 => format!("i64.load8_s{}", memarg(c, 1)?),
            0x31 => format!("i64.load8_u{}", memarg(c, 1)?),
            0x32 => format!("i64.load16_s{}", memarg(c, 2)?),
            0x33 => format!("i64.load16_u{}", memarg(c, 2)?),
            0x34 => format!("i64.load32_s{}", memarg(c, 4)?),
            0x35 => format!("i64.load32_u{}", memarg(c, 4)?),
            0x36 => format!("i32.store{}", memarg(c, 4)?),
            0x37 => format!("i64.store{}", memarg(c, 8)?),
            0x38 => format!("f32.store{}", memarg(c, 4)?),
            0x39 => format!("f64.store{}", memarg(c, 8)?),
            0x3A => format!("i32.store8{}", memarg(c, 1)?),
            0x3B => format!("i32.store16{}", memarg(c, 2)?),
            0x3C => format!("i64.store8{}", memarg(c, 1)?),
            0x3D => format!("i64.store16{}", memarg(c, 2)?),
            0x3E => format!("i64.store32{}", memarg(c, 4)?),
            0x3F => {
                let _ = c.u8()?;
                "memory.size".into()
            }
            0x40 => {
                let _ = c.u8()?;
                "memory.grow".into()
            }
            0x41 => format!("i32.const {}", c.i32()?),
            0x42 => format!("i64.const {}", c.i64()?),
            0x43 => format!("f32.const {}", fmt_f32(c.f32()?)),
            0x44 => format!("f64.const {}", fmt_f64(c.f64()?)),
            0x45 => "i32.eqz".into(),
            0x46 => "i32.eq".into(),
            0x47 => "i32.ne".into(),
            0x48 => "i32.lt_s".into(),
            0x49 => "i32.lt_u".into(),
            0x4A => "i32.gt_s".into(),
            0x4B => "i32.gt_u".into(),
            0x4C => "i32.le_s".into(),
            0x4D => "i32.le_u".into(),
            0x4E => "i32.ge_s".into(),
            0x4F => "i32.ge_u".into(),
            0x50 => "i64.eqz".into(),
            0x51 => "i64.eq".into(),
            0x52 => "i64.ne".into(),
            0x53 => "i64.lt_s".into(),
            0x54 => "i64.lt_u".into(),
            0x55 => "i64.gt_s".into(),
            0x56 => "i64.gt_u".into(),
            0x57 => "i64.le_s".into(),
            0x58 => "i64.le_u".into(),
            0x59 => "i64.ge_s".into(),
            0x5A => "i64.ge_u".into(),
            0x5B => "f32.eq".into(),
            0x5C => "f32.ne".into(),
            0x5D => "f32.lt".into(),
            0x5E => "f32.gt".into(),
            0x5F => "f32.le".into(),
            0x60 => "f32.ge".into(),
            0x61 => "f64.eq".into(),
            0x62 => "f64.ne".into(),
            0x63 => "f64.lt".into(),
            0x64 => "f64.gt".into(),
            0x65 => "f64.le".into(),
            0x66 => "f64.ge".into(),
            0x67 => "i32.clz".into(),
            0x68 => "i32.ctz".into(),
            0x69 => "i32.popcnt".into(),
            0x6A => "i32.add".into(),
            0x6B => "i32.sub".into(),
            0x6C => "i32.mul".into(),
            0x6D => "i32.div_s".into(),
            0x6E => "i32.div_u".into(),
            0x6F => "i32.rem_s".into(),
            0x70 => "i32.rem_u".into(),
            0x71 => "i32.and".into(),
            0x72 => "i32.or".into(),
            0x73 => "i32.xor".into(),
            0x74 => "i32.shl".into(),
            0x75 => "i32.shr_s".into(),
            0x76 => "i32.shr_u".into(),
            0x77 => "i32.rotl".into(),
            0x78 => "i32.rotr".into(),
            0x79 => "i64.clz".into(),
            0x7A => "i64.ctz".into(),
            0x7B => "i64.popcnt".into(),
            0x7C => "i64.add".into(),
            0x7D => "i64.sub".into(),
            0x7E => "i64.mul".into(),
            0x7F => "i64.div_s".into(),
            0x80 => "i64.div_u".into(),
            0x81 => "i64.rem_s".into(),
            0x82 => "i64.rem_u".into(),
            0x83 => "i64.and".into(),
            0x84 => "i64.or".into(),
            0x85 => "i64.xor".into(),
            0x86 => "i64.shl".into(),
            0x87 => "i64.shr_s".into(),
            0x88 => "i64.shr_u".into(),
            0x89 => "i64.rotl".into(),
            0x8A => "i64.rotr".into(),
            0x8B => "f32.abs".into(),
            0x8C => "f32.neg".into(),
            0x8D => "f32.ceil".into(),
            0x8E => "f32.floor".into(),
            0x8F => "f32.trunc".into(),
            0x90 => "f32.nearest".into(),
            0x91 => "f32.sqrt".into(),
            0x92 => "f32.add".into(),
            0x93 => "f32.sub".into(),
            0x94 => "f32.mul".into(),
            0x95 => "f32.div".into(),
            0x96 => "f32.min".into(),
            0x97 => "f32.max".into(),
            0x98 => "f32.copysign".into(),
            0x99 => "f64.abs".into(),
            0x9A => "f64.neg".into(),
            0x9B => "f64.ceil".into(),
            0x9C => "f64.floor".into(),
            0x9D => "f64.trunc".into(),
            0x9E => "f64.nearest".into(),
            0x9F => "f64.sqrt".into(),
            0xA0 => "f64.add".into(),
            0xA1 => "f64.sub".into(),
            0xA2 => "f64.mul".into(),
            0xA3 => "f64.div".into(),
            0xA4 => "f64.min".into(),
            0xA5 => "f64.max".into(),
            0xA6 => "f64.copysign".into(),
            0xA7 => "i32.wrap_i64".into(),
            0xA8 => "i32.trunc_f32_s".into(),
            0xA9 => "i32.trunc_f32_u".into(),
            0xAA => "i32.trunc_f64_s".into(),
            0xAB => "i32.trunc_f64_u".into(),
            0xAC => "i64.extend_i32_s".into(),
            0xAD => "i64.extend_i32_u".into(),
            0xAE => "i64.trunc_f32_s".into(),
            0xAF => "i64.trunc_f32_u".into(),
            0xB0 => "i64.trunc_f64_s".into(),
            0xB1 => "i64.trunc_f64_u".into(),
            0xB2 => "f32.convert_i32_s".into(),
            0xB3 => "f32.convert_i32_u".into(),
            0xB4 => "f32.convert_i64_s".into(),
            0xB5 => "f32.convert_i64_u".into(),
            0xB6 => "f32.demote_f64".into(),
            0xB7 => "f64.convert_i32_s".into(),
            0xB8 => "f64.convert_i32_u".into(),
            0xB9 => "f64.convert_i64_s".into(),
            0xBA => "f64.convert_i64_u".into(),
            0xBB => "f64.promote_f32".into(),
            0xBC => "i32.reinterpret_f32".into(),
            0xBD => "i64.reinterpret_f64".into(),
            0xBE => "f32.reinterpret_i32".into(),
            0xBF => "f64.reinterpret_i64".into(),
            0xC0 => "i32.extend8_s".into(),
            0xC1 => "i32.extend16_s".into(),
            0xC2 => "i64.extend8_s".into(),
            0xC3 => "i64.extend16_s".into(),
            0xC4 => "i64.extend32_s".into(),
            0xFC => {
                let sub = c.u32()?;
                match sub {
                    0 => "i32.trunc_sat_f32_s".into(),
                    1 => "i32.trunc_sat_f32_u".into(),
                    2 => "i32.trunc_sat_f64_s".into(),
                    3 => "i32.trunc_sat_f64_u".into(),
                    4 => "i64.trunc_sat_f32_s".into(),
                    5 => "i64.trunc_sat_f32_u".into(),
                    6 => "i64.trunc_sat_f64_s".into(),
                    7 => "i64.trunc_sat_f64_u".into(),
                    10 => {
                        let _ = c.u8()?;
                        let _ = c.u8()?;
                        "memory.copy".into()
                    }
                    11 => {
                        let _ = c.u8()?;
                        "memory.fill".into()
                    }
                    other => format!(";; 0xfc {other}"),
                }
            }
            0xFD => {
                let sub = c.u32()?;
                match simd_name(sub) {
                    Some((name, SimdImm::None)) => name.into(),
                    Some((name, SimdImm::Lane)) => format!("{name} {}", c.u8()?),
                    Some((name, SimdImm::Mem(align))) => format!("{name}{}", memarg(c, align)?),
                    Some((name, SimdImm::MemLane(align))) => {
                        let m = memarg(c, align)?;
                        let lane = c.u8()?;
                        format!("{name}{m} {lane}")
                    }
                    Some((name, SimdImm::Const16)) => {
                        let b = c.bytes(16)?;
                        let w0 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                        let w1 = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
                        let w2 = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
                        let w3 = u32::from_le_bytes([b[12], b[13], b[14], b[15]]);
                        format!("{name} i32x4 0x{w0:08x} 0x{w1:08x} 0x{w2:08x} 0x{w3:08x}")
                    }
                    Some((name, SimdImm::Shuffle16)) => {
                        let b = c.bytes(16)?;
                        let mut s = String::from(name);
                        for &lane in b {
                            let _ = write!(s, " {lane}");
                        }
                        s
                    }
                    None => format!(";; 0xfd {sub}"),
                }
            }
            other => return Err(Error(format!("wasm: unknown opcode 0x{other:02x} at byte {}", c.i - 1))),
        };
        out.push_str(&line);
        if !inline_const {
            out.push('\n');
        }
    }
}

/// Disassemble a WebAssembly 2.0 + SIMD128 binary into indented WebAssembly Text Format (WAT).
pub fn disassemble(bytes: &[u8]) -> Result<String, Error> {
    if bytes.len() < 8 || &bytes[0..4] != b"\0asm" {
        return Err(Error("wasm: missing \\0asm magic header".into()));
    }
    let mut c = Cur::new(bytes);
    let _ = c.bytes(8)?;

    let mut types: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut func_types: Vec<u32> = Vec::new();
    let mut memories: Vec<(u32, Option<u32>)> = Vec::new();
    let mut globals: Vec<(u8, bool, String)> = Vec::new();
    let mut exports: Vec<(String, u8, u32)> = Vec::new();
    let mut bodies: Vec<&[u8]> = Vec::new();
    let mut data_segs: Vec<(String, &[u8])> = Vec::new();

    while c.left() > 0 {
        let id = c.u8()?;
        let len = c.u32()? as usize;
        let payload = c.bytes(len)?;
        let mut s = Cur::new(payload);
        match id {
            1 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let tag = s.u8()?;
                    if tag != 0x60 {
                        return Err(Error(format!("wasm: unexpected type tag 0x{tag:02x}")));
                    }
                    let np = s.u32()? as usize;
                    let params = s.bytes(np)?.to_vec();
                    let nr = s.u32()? as usize;
                    let results = s.bytes(nr)?.to_vec();
                    types.push((params, results));
                }
            }
            3 => {
                let n = s.u32()?;
                for _ in 0..n {
                    func_types.push(s.u32()?);
                }
            }
            5 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let flags = s.u8()?;
                    let min = s.u32()?;
                    let max = if (flags & 1) != 0 { Some(s.u32()?) } else { None };
                    memories.push((min, max));
                }
            }
            6 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let vt = s.u8()?;
                    let mutable = s.u8()? != 0;
                    let mut init = String::new();
                    decode_expr(&mut s, &mut init, 0, true)?;
                    globals.push((vt, mutable, init));
                }
            }
            7 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let name = s.str()?;
                    let kind = s.u8()?;
                    let idx = s.u32()?;
                    exports.push((name, kind, idx));
                }
            }
            10 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let sz = s.u32()? as usize;
                    bodies.push(s.bytes(sz)?);
                }
            }
            11 => {
                let n = s.u32()?;
                for _ in 0..n {
                    let flags = s.u32()?;
                    let mut off = String::new();
                    if flags == 0 {
                        decode_expr(&mut s, &mut off, 0, true)?;
                    }
                    let dlen = s.u32()? as usize;
                    let data = s.bytes(dlen)?;
                    data_segs.push((off, data));
                }
            }
            _ => {}
        }
    }

    let mut out = String::new();
    out.push_str("(module\n");

    for (ti, (params, results)) in types.iter().enumerate() {
        let _ = write!(out, "  (type (;{ti};) (func");
        if !params.is_empty() {
            out.push_str(" (param");
            for &p in params {
                let _ = write!(out, " {}", valtype(p));
            }
            out.push(')');
        }
        if !results.is_empty() {
            out.push_str(" (result");
            for &r in results {
                let _ = write!(out, " {}", valtype(r));
            }
            out.push(')');
        }
        out.push_str("))\n");
    }

    for (mi, &(min, max)) in memories.iter().enumerate() {
        match max {
            Some(mx) => {
                let _ = writeln!(out, "  (memory (;{mi};) {min} {mx})");
            }
            None => {
                let _ = writeln!(out, "  (memory (;{mi};) {min})");
            }
        }
    }

    for (gi, (vt, mutable, init)) in globals.iter().enumerate() {
        let ty = if *mutable { format!("(mut {})", valtype(*vt)) } else { valtype(*vt).to_string() };
        let _ = writeln!(out, "  (global (;{gi};) {ty} ({init}))");
    }

    for (name, kind, idx) in &exports {
        let k = match kind {
            0 => "func",
            1 => "table",
            2 => "memory",
            3 => "global",
            _ => "?",
        };
        let _ = writeln!(out, "  (export \"{name}\" ({k} {idx}))");
    }

    for (fi, (&ti, &body)) in func_types.iter().zip(&bodies).enumerate() {
        let exp_name = exports.iter().find(|(_, k, idx)| *k == 0 && *idx == fi as u32).map(|(n, _, _)| n.as_str());
        let _ = write!(out, "\n  (func");
        if let Some(n) = exp_name {
            let _ = write!(out, " ${n}");
        }
        let _ = write!(out, " (;{fi};) (type {ti})");
        if let Some((params, results)) = types.get(ti as usize) {
            if !params.is_empty() {
                out.push_str(" (param");
                for &p in params {
                    let _ = write!(out, " {}", valtype(p));
                }
                out.push(')');
            }
            if !results.is_empty() {
                out.push_str(" (result");
                for &r in results {
                    let _ = write!(out, " {}", valtype(r));
                }
                out.push(')');
            }
        }
        out.push('\n');

        let mut fc = Cur::new(body);
        let ngroups = fc.u32()?;
        let mut local_idx = types.get(ti as usize).map_or(0, |(p, _)| p.len() as u32);
        for _ in 0..ngroups {
            let count = fc.u32()?;
            let vt = fc.u8()?;
            let _ = write!(out, "    (local");
            for _ in 0..count {
                let _ = write!(out, " {}", valtype(vt));
            }
            let _ = writeln!(out, ") ;; {local_idx}..{}", local_idx + count);
            local_idx += count;
        }
        decode_expr(&mut fc, &mut out, 2, false)?;
        out.push_str("  )\n");
    }

    for (di, (off, data)) in data_segs.iter().enumerate() {
        let _ = write!(out, "\n  (data (;{di};) ({off}) \"");
        for &b in *data {
            if (0x20..=0x7E).contains(&b) && b != b'"' && b != b'\\' {
                out.push(b as char);
            } else {
                let _ = write!(out, "\\{b:02x}");
            }
        }
        out.push_str("\")\n");
    }

    out.push_str(")\n");
    Ok(out)
}
