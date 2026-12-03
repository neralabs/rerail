//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_sealed`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3743a8111a6dfa94(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u64 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u8 = 0;
	let mut x32: u64 = 0;
	let mut x33: u8 = 0;
	let mut x34: u64 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u8 = 0;
	let mut x41: u64 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u64 = 0;
	let mut x47: u64 = 0;
	let mut x48: u64 = 0;
	let mut x49: u64 = 0;
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x52: u64 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u64 = 0;
	let mut x56: u8 = 0;
	let mut x57: u64 = 0;
	let mut x58: u64 = 0;
	let mut x59: u64 = 0;
	let mut x60: u64 = 0;
	let mut x61: u64 = 0;
	let mut x62: u64 = 0;
	let mut x63: u8 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u64 = 0;
	let mut x71: u64 = 0;
	let mut x72: u64 = 0;
	let mut x73: u64 = 0;
	let mut x74: u32 = 0;
	let mut x75: u64 = 0;
	let mut x76: u64 = 0;
	let mut x77: u64 = 0;
	let mut x78: u64 = 0;
	let mut x79: u64 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u8 = 0;
	let mut x84: u32 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u8 = 0;
	let mut x89: u64 = 0;
	let mut x90: u32 = 0;
	let mut x91: u64 = 0;
	let mut x92: u32 = 0;
	let mut x93: u32 = 0;
	let mut x94: u32 = 0;
	let mut x95: u32 = 0;
	let mut x96: u32 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x99: u64 = 0;
	let mut x100: u8 = 0;
	let mut x101: u64 = 0;
	let mut x102: u64 = 0;
	let mut x103: u64 = 0;
	let mut x104: u32 = 0;
	let mut x105: u32 = 0;
	let mut x106: u32 = 0;
	let mut x107: u32 = 0;
	let mut x108: u64 = 0;
	let mut x109: u64 = 0;
	let mut x110: u64 = 0;
	let mut x111: u64 = 0;
	let mut x112: u32 = 0;
	let mut x113: u64 = 0;
	let mut x114: u64 = 0;
	let mut x115: u64 = 0;
	let mut x116: u8 = 0;
	let mut x117: u64 = 0;
	let mut x118: u64 = 0;
	let mut x119: u64 = 0;
	let mut x120: u64 = 0;
	let mut x121: u64 = 0;
	let mut x122: u64 = 0;
	let mut x123: u32 = 0;
	let mut x124: u32 = 0;
	let mut x125: u32 = 0;
	let mut x126: u32 = 0;
	let mut x127: u64 = 0;
	let mut x128: u64 = 0;
	let mut x129: u64 = 0;
	let mut x130: u64 = 0;
	let mut x131: u32 = 0;
	let mut x132: u64 = 0;
	let mut x133: u64 = 0;
	let mut x134: u64 = 0;
	let mut x135: u64 = 0;
	let mut x136: u64 = 0;
	let mut x137: u8 = 0;
	let mut x138: u32 = 0;
	let mut x139: u64 = 0;
	let mut x140: u64 = 0;
	let mut x141: u64 = 0;
	let mut x142: u64 = 0;
	let mut x143: u8 = 0;
	let mut x144: u64 = 0;
	let mut x145: u64 = 0;
	let mut x146: u64 = 0;
	let mut x147: u32 = 0;
	let mut x148: u32 = 0;
	let mut x149: u32 = 0;
	let mut x150: u32 = 0;
	let mut x151: u64 = 0;
	let mut x152: u64 = 0;
	let mut x153: u64 = 0;
	let mut x154: u64 = 0;
	let mut x155: u32 = 0;
	let mut x156: u64 = 0;
	let mut x157: u64 = 0;
	let mut x158: u64 = 0;
	let mut x159: u32 = 0;
	let mut x160: u32 = 0;
	let mut x161: u32 = 0;
	let mut x162: u32 = 0;
	let mut x163: u32 = 0;
	let mut x164: u32 = 0;
	let mut x165: u64 = 0;
	let mut x166: u32 = 0;
	let mut x167: u32 = 0;
	let mut x168: u32 = 0;
	let mut x169: u32 = 0;
	let mut x170: u64 = 0;
	let mut x171: u64 = 0;
	let mut x172: u64 = 0;
	let mut x173: u64 = 0;
	let mut x174: u32 = 0;
	let mut x175: u64 = 0;
	let mut x176: u64 = 0;
	let mut x177: u64 = 0;
	let mut x178: u64 = 0;
	let mut x179: u64 = 0;
	let mut x180: u32 = 0;
	let mut x181: u64 = 0;
	let mut x182: u64 = 0;
	let mut x183: u64 = 0;
	let mut x184: u64 = 0;
	let mut x185: u8 = 0;
	let mut x186: u64 = 0;
	let mut x187: u64 = 0;
	let mut x188: u32 = 0;
	let mut x189: u64 = 0;
	let mut x190: u32 = 0;
	let mut x191: u32 = 0;
	let mut x192: u32 = 0;
	let mut x193: u32 = 0;
	let mut x194: u32 = 0;
	let mut x195: u32 = 0;
	let mut x196: u64 = 0;
	let mut x197: u64 = 0;
	let mut x198: u64 = 0;
	let mut x199: u64 = 0;
	let mut x200: u64 = 0;
	let mut x201: u64 = 0;
	let mut x202: u64 = 0;
	let mut x203: u32 = 0;
	let mut x204: u32 = 0;
	let mut x205: u32 = 0;
	let mut x206: u32 = 0;
	let mut x207: u64 = 0;
	let mut x208: u64 = 0;
	let mut x209: u64 = 0;
	let mut x210: u64 = 0;
	let mut x211: u32 = 0;
	let mut x212: u64 = 0;
	let mut x213: u64 = 0;
	let mut x214: u64 = 0;
	let mut x215: u64 = 0;
	let mut x216: u64 = 0;
	let mut x217: u32 = 0;
	let mut x218: u32 = 0;
	let mut x219: u32 = 0;
	let mut x220: u32 = 0;
	let mut x221: u64 = 0;
	let mut x222: u64 = 0;
	let mut x223: u64 = 0;
	let mut x224: u64 = 0;
	let mut x225: u32 = 0;
	let mut x226: u64 = 0;
	let mut x227: u64 = 0;
	let mut x228: u64 = 0;
	let mut x229: u64 = 0;
	let mut x230: u64 = 0;
	let mut x231: u64 = 0;
	let mut x232: u64 = 0;
	let mut x233: u64 = 0;
	let mut x234: u64 = 0;
	let mut x235: u64 = 0;
	let mut x236: u64 = 0;
	let mut x237: u8 = 0;
	let mut x238: u64 = 0;
	let mut x239: u64 = 0;
	let mut x240: u32 = 0;
	let mut x241: u32 = 0;
	let mut x242: u32 = 0;
	let mut x243: u32 = 0;
	let mut x244: u64 = 0;
	let mut x245: u64 = 0;
	let mut x246: u64 = 0;
	let mut x247: u64 = 0;
	let mut x248: u32 = 0;
	let mut x249: u64 = 0;
	let mut x250: u64 = 0;
	let mut x251: u64 = 0;
	let mut x252: u64 = 0;
	let mut x253: u64 = 0;
	let mut x254: u64 = 0;
	let mut x255: u64 = 0;
	let mut x256: u64 = 0;
	let mut x257: u64 = 0;
	let mut x258: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u32;
	x7 = 0u64;
	x8 = 0u64;
	x9 = 0u64;
	x10 = 0u64;
	x11 = 0u32;
	x12 = 0u64;
	x13 = 0u64;
	x14 = 0u64;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u64;
	x18 = 0u64;
	x19 = 0u64;
	x20 = 0u64;
	x21 = 0u32;
	x22 = 0u64;
	x23 = 0u64;
	x24 = 0u64;
	x25 = 0u64;
	x26 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u64;
	x6 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	x27 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = x27 as u64;
	x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u64).read_unaligned();
	x28 = 1u64;
	x29 = x28.wrapping_shl((((x7 as u32) & 63u32) as u64) as u32);
	x30 = x29.wrapping_add(18446744073709551615u64);
	x31 = (x7 >= 64u64) as u8;
	x32 = 18446744073709551615u64;
	let t0: u64;
	if ((((x31) as i32)) != (0i32)) {
		t0 = x32;
	} else {
		t0 = x30;
	}
	x9 = t0;
	x33 = (x6 == 0u32) as u8;
	if ((((x33) as i32)) != (0i32)) {
		x34 = x8;
		x10 = x34;
	} else {
		x35 = (x0.wrapping_add((x3.wrapping_add(48u32) as u64) as usize) as *const u32).read_unaligned();
		x36 = (x35 as i32) as u32;
		x37 = x3.wrapping_add(48u32);
		x38 = x37 & (18446744073709551608u64 as u32);
		x39 = x36.wrapping_mul(8u32);
		x11 = x38.wrapping_add(x39);
		x40 = (x6 == 1u32) as u8;
		if ((((x40) as i32)) != (0i32)) {
			x41 = x5.wrapping_mul(x7);
			x42 = x41.wrapping_shr(6u64 as u32) as u32;
			x43 = (x41 as u32) & 63u32;
			let t1: u32;
			if ((3u32) < (32u32)) {
				t1 = x42.wrapping_shl(3u32 as u32);
			} else {
				t1 = 0u32;
			}
			x44 = t1;
			x45 = x11.wrapping_add(x44);
			x46 = (x0.wrapping_add((x45 as u64) as usize) as *const u64).read_unaligned();
			x47 = (x0.wrapping_add((x45.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
			x48 = x46.wrapping_shr(((x43 & 63u32) as u64) as u32);
			x49 = x47.wrapping_shl(1u64 as u32);
			x50 = 63u32.wrapping_sub(x43);
			x51 = x49.wrapping_shl(((x50 & 63u32) as u64) as u32);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8.wrapping_add(x53);
			x55 = x54;
			x12 = x55;
		} else {
			x56 = (x6 == 3u32) as u8;
			if ((((x56) as i32)) != (0i32)) {
				x57 = (x0.wrapping_add((x3.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
				x14 = (x0.wrapping_add((x3.wrapping_add(40u32) as u64) as usize) as *const u64).read_unaligned();
				x58 = (x57 as i64).wrapping_shr(16i64 as u32) as u64;
				x59 = x57 & 65535u64;
				x60 = x5.wrapping_mul(x58);
				x61 = x5.wrapping_mul(x59);
				x62 = x61.wrapping_shr(16u64 as u32);
				x15 = x60.wrapping_add(x62);
				x63 = (x7 == 0u64) as u8;
				x16 = x5.wrapping_mul(x7);
				if ((((x63) as i32)) != (0i32)) {
					x64 = 0u64;
					x65 = x64;
					x17 = x65;
				} else {
					x66 = x16.wrapping_shr(6u64 as u32) as u32;
					x67 = (x16 as u32) & 63u32;
					let t2: u32;
					if ((3u32) < (32u32)) {
						t2 = x66.wrapping_shl(3u32 as u32);
					} else {
						t2 = 0u32;
					}
					x68 = t2;
					x69 = x11.wrapping_add(x68);
					x70 = (x0.wrapping_add((x69 as u64) as usize) as *const u64).read_unaligned();
					x71 = (x0.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x72 = x70.wrapping_shr(((x67 & 63u32) as u64) as u32);
					x73 = x71.wrapping_shl(1u64 as u32);
					x74 = 63u32.wrapping_sub(x67);
					x75 = x73.wrapping_shl(((x74 & 63u32) as u64) as u32);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8.wrapping_add(x15);
				x80 = x79.wrapping_add(x14);
				x81 = x80.wrapping_add(x17);
				x82 = x81;
				x13 = x82;
			} else {
				x83 = (x6 == 2u32) as u8;
				if ((((x83) as i32)) != (0i32)) {
					x84 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					x19 = x84 as u64;
					x85 = 1u64;
					x86 = x85.wrapping_shl((((x19 as u32) & 63u32) as u64) as u32);
					x87 = x86.wrapping_add(18446744073709551615u64);
					x88 = (x19 >= 64u64) as u8;
					x89 = 18446744073709551615u64;
					let t3: u64;
					if ((((x88) as i32)) != (0i32)) {
						t3 = x89;
					} else {
						t3 = x87;
					}
					x20 = t3;
					x90 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
					x91 = x90 as u64;
					x92 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
					x93 = (x92 as i32) as u32;
					x94 = x3.wrapping_add(56u32);
					x95 = x94 & (18446744073709551608u64 as u32);
					x96 = x93.wrapping_mul(8u32);
					x21 = x95.wrapping_add(x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = x98;
					x23 = x99;
					't4: loop {
						if !(1i32 != 0) { break; }
						't5: {
							x25 = x23.wrapping_sub(x22);
							x100 = (x25 > 1u64) as u8;
							if ((((x100) as i32)) != (0i32)) {
								x101 = x25.wrapping_shr(1u64 as u32);
								x102 = x22.wrapping_add(x101);
								x103 = x102.wrapping_mul(x19);
								x104 = x103.wrapping_shr(6u64 as u32) as u32;
								x105 = (x103 as u32) & 63u32;
								let t6: u32;
								if ((3u32) < (32u32)) {
									t6 = x104.wrapping_shl(3u32 as u32);
								} else {
									t6 = 0u32;
								}
								x106 = t6;
								x107 = x21.wrapping_add(x106);
								x108 = (x0.wrapping_add((x107 as u64) as usize) as *const u64).read_unaligned();
								x109 = (x0.wrapping_add((x107.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
								x110 = x108.wrapping_shr(((x105 & 63u32) as u64) as u32);
								x111 = x109.wrapping_shl(1u64 as u32);
								x112 = 63u32.wrapping_sub(x105);
								x113 = x111.wrapping_shl(((x112 & 63u32) as u64) as u32);
								x114 = x110 | x113;
								x115 = x114 & x20;
								x116 = (x115 <= x5) as u8;
								let t7: u64;
								if ((((x116) as i32)) != (0i32)) {
									t7 = x102;
								} else {
									t7 = x22;
								}
								x117 = t7;
								let t8: u64;
								if ((((x116) as i32)) != (0i32)) {
									t8 = x23;
								} else {
									t8 = x102;
								}
								x118 = t8;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't5;
							} else {
								x121 = x22;
								x24 = x121;
								break 't4;
							}
						}
					}
					x122 = x24.wrapping_mul(x7);
					x123 = x122.wrapping_shr(6u64 as u32) as u32;
					x124 = (x122 as u32) & 63u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x123.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x125 = t9;
					x126 = x11.wrapping_add(x125);
					x127 = (x0.wrapping_add((x126 as u64) as usize) as *const u64).read_unaligned();
					x128 = (x0.wrapping_add((x126.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x129 = x127.wrapping_shr(((x124 & 63u32) as u64) as u32);
					x130 = x128.wrapping_shl(1u64 as u32);
					x131 = 63u32.wrapping_sub(x124);
					x132 = x130.wrapping_shl(((x131 & 63u32) as u64) as u32);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8.wrapping_add(x134);
					x136 = x135;
					x18 = x136;
				} else {
					x137 = (x6 == 5u32) as u8;
					if ((((x137) as i32)) != (0i32)) {
						x138 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x139 = x138 as u64;
						x140 = 1u64;
						x141 = x140.wrapping_shl((((x139 as u32) & 63u32) as u64) as u32);
						x142 = x141.wrapping_add(18446744073709551615u64);
						x143 = (x139 >= 64u64) as u8;
						x144 = 18446744073709551615u64;
						let t10: u64;
						if ((((x143) as i32)) != (0i32)) {
							t10 = x144;
						} else {
							t10 = x142;
						}
						x145 = t10;
						x146 = x5.wrapping_mul(x139);
						x147 = x146.wrapping_shr(6u64 as u32) as u32;
						x148 = (x146 as u32) & 63u32;
						let t11: u32;
						if ((3u32) < (32u32)) {
							t11 = x147.wrapping_shl(3u32 as u32);
						} else {
							t11 = 0u32;
						}
						x149 = t11;
						x150 = x11.wrapping_add(x149);
						x151 = (x0.wrapping_add((x150 as u64) as usize) as *const u64).read_unaligned();
						x152 = (x0.wrapping_add((x150.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x153 = x151.wrapping_shr(((x148 & 63u32) as u64) as u32);
						x154 = x152.wrapping_shl(1u64 as u32);
						x155 = 63u32.wrapping_sub(x148);
						x156 = x154.wrapping_shl(((x155 & 63u32) as u64) as u32);
						x157 = x153 | x156;
						x158 = x157 & x145;
						x159 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x160 = (x159 as i32) as u32;
						x161 = x3.wrapping_add(56u32);
						x162 = x161 & (18446744073709551608u64 as u32);
						x163 = x160.wrapping_mul(8u32);
						x164 = x162.wrapping_add(x163);
						x165 = x158.wrapping_mul(x7);
						x166 = x165.wrapping_shr(6u64 as u32) as u32;
						x167 = (x165 as u32) & 63u32;
						let t12: u32;
						if ((3u32) < (32u32)) {
							t12 = x166.wrapping_shl(3u32 as u32);
						} else {
							t12 = 0u32;
						}
						x168 = t12;
						x169 = x164.wrapping_add(x168);
						x170 = (x0.wrapping_add((x169 as u64) as usize) as *const u64).read_unaligned();
						x171 = (x0.wrapping_add((x169.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x172 = x170.wrapping_shr(((x167 & 63u32) as u64) as u32);
						x173 = x171.wrapping_shl(1u64 as u32);
						x174 = 63u32.wrapping_sub(x167);
						x175 = x173.wrapping_shl(((x174 & 63u32) as u64) as u32);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8.wrapping_add(x177);
						x179 = x178;
						x26 = x179;
					} else {
						x180 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x181 = x180 as u64;
						x182 = 1u64;
						x183 = x182.wrapping_shl((((x181 as u32) & 63u32) as u64) as u32);
						x184 = x183.wrapping_add(18446744073709551615u64);
						x185 = (x181 >= 64u64) as u8;
						x186 = 18446744073709551615u64;
						let t13: u64;
						if ((((x185) as i32)) != (0i32)) {
							t13 = x186;
						} else {
							t13 = x184;
						}
						x187 = t13;
						x188 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
						x189 = x188 as u64;
						x190 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x191 = (x190 as i32) as u32;
						x192 = x3.wrapping_add(56u32);
						x193 = x192 & (18446744073709551608u64 as u32);
						x194 = x191.wrapping_mul(8u32);
						x195 = x193.wrapping_add(x194);
						x196 = x189.wrapping_mul(x7);
						x197 = x196.wrapping_add(63u64);
						x198 = x197.wrapping_shr(6u64 as u32);
						x199 = x198.wrapping_add(1u64);
						x200 = x199.wrapping_shl(6u64 as u32);
						x201 = x5.wrapping_shr(7u64 as u32);
						x202 = x201.wrapping_mul(x7);
						x203 = x202.wrapping_shr(6u64 as u32) as u32;
						x204 = (x202 as u32) & 63u32;
						let t14: u32;
						if ((3u32) < (32u32)) {
							t14 = x203.wrapping_shl(3u32 as u32);
						} else {
							t14 = 0u32;
						}
						x205 = t14;
						x206 = x195.wrapping_add(x205);
						x207 = (x0.wrapping_add((x206 as u64) as usize) as *const u64).read_unaligned();
						x208 = (x0.wrapping_add((x206.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x209 = x207.wrapping_shr(((x204 & 63u32) as u64) as u32);
						x210 = x208.wrapping_shl(1u64 as u32);
						x211 = 63u32.wrapping_sub(x204);
						x212 = x210.wrapping_shl(((x211 & 63u32) as u64) as u32);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201.wrapping_mul(x181);
						x216 = x200.wrapping_add(x215);
						x217 = x216.wrapping_shr(6u64 as u32) as u32;
						x218 = (x216 as u32) & 63u32;
						let t15: u32;
						if ((3u32) < (32u32)) {
							t15 = x217.wrapping_shl(3u32 as u32);
						} else {
							t15 = 0u32;
						}
						x219 = t15;
						x220 = x195.wrapping_add(x219);
						x221 = (x0.wrapping_add((x220 as u64) as usize) as *const u64).read_unaligned();
						x222 = (x0.wrapping_add((x220.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x223 = x221.wrapping_shr(((x218 & 63u32) as u64) as u32);
						x224 = x222.wrapping_shl(1u64 as u32);
						x225 = 63u32.wrapping_sub(x218);
						x226 = x224.wrapping_shl(((x225 & 63u32) as u64) as u32);
						x227 = x223 | x226;
						x228 = x227 & x187;
						x229 = x228 & 127u64;
						x230 = x228.wrapping_shr(7u64 as u32);
						x231 = x5 & 127u64;
						x232 = x231.wrapping_mul(x229);
						x233 = x230.wrapping_add(x232);
						x234 = 1u64;
						x235 = x234.wrapping_shl((((x229 as u32) & 63u32) as u64) as u32);
						x236 = x235.wrapping_add(18446744073709551615u64);
						x237 = (x229 >= 64u64) as u8;
						x238 = 18446744073709551615u64;
						let t16: u64;
						if ((((x237) as i32)) != (0i32)) {
							t16 = x238;
						} else {
							t16 = x236;
						}
						x239 = t16;
						x240 = x233.wrapping_shr(6u64 as u32) as u32;
						x241 = (x233 as u32) & 63u32;
						let t17: u32;
						if ((3u32) < (32u32)) {
							t17 = x240.wrapping_shl(3u32 as u32);
						} else {
							t17 = 0u32;
						}
						x242 = t17;
						x243 = x11.wrapping_add(x242);
						x244 = (x0.wrapping_add((x243 as u64) as usize) as *const u64).read_unaligned();
						x245 = (x0.wrapping_add((x243.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x246 = x244.wrapping_shr(((x241 & 63u32) as u64) as u32);
						x247 = x245.wrapping_shl(1u64 as u32);
						x248 = 63u32.wrapping_sub(x241);
						x249 = x247.wrapping_shl(((x248 & 63u32) as u64) as u32);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8.wrapping_add(x214);
						x253 = x252.wrapping_add(x251);
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i374fc5cc2022dc77(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		let t2 = i164996cac66c1b65(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(15);
		let t4 = core::mem::transmute::<R<2>, [u32; 32]>(t2);
		t0 = { let j = t3; (((t4[16 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		let t5 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
		let t6 = (bits(&live).trailing_zeros() as usize).min(15);
		let t7 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
		t0 = { let j = t6; (((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64) };
	}
	res = t0;
	return res;
}

/// `i128_sub`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37750850ca7a666a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let [mut x2_0, mut x2_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 16);
	x2_0 = t2 - t5;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 16);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 16);
	let t10 = t7 - t9;
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b as *const u8, t11, 16);
	let t13 = ix_on(live, t3);
	let t14 = ld_u64(x1b as *const u8, t13, 16);
	let t15 = lt64(t12, t14);
	let mut t16 = Z1;
	let t17: R<1> = R([vandq_u32(live[0], t15[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t15[0])]);
	{
		let t19 = splat(1u32);
		t16 = R([vbslq_u32(t17[0], t19[0], t16[0])]);
	}
	{
		let t20 = Z1;
		t16 = R([vbslq_u32(t18[0], t20[0], t16[0])]);
	}
	let t21: R<1> = R([t16[0]]);
	x2_8 = t10 - cat_w(t21, Z1);
	let mut t22 = [[0u8; 16]; 16];
	let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x2_8);
	for j in 0..16 { (t22[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t23[16 + j] as u64) << 32 | t23[j] as u64); (t22[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t24[16 + j] as u64) << 32 | t24[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `src_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i377779d9f3062da6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z1; 4];
	let mut x4_0 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t7 = i1c16358baa90b734(l, lid0, t4, t6, x1);
		}
		res = R([vbslq_u32(t4[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14 = ifa0d24b2f422e795(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = R([vtstq_u32(t20[0], t20[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(live[0], x3[0])]);
		let t23: R<1> = R([vbicq_u32(live[0], x3[0])]);
		{
			let t24 = splat((-1i32) as u32);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		if any(&t23) {
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t23[0], x4_64[0])]);
			let t27: R<1> = R([vbicq_u32(t23[0], x4_64[0])]);
			if any(&t26) {
				let t28: R<1> = R([vsubq_u32(x2[0], x4_44[0])]);
				let t29: R<1>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
					let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
					let mut t33 = [0u32; 16];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
				} else {
					t29 = i1c16358baa90b734(l, lid0, t26, x4_0, t28);
				}
				t25 = R([vbslq_u32(t26[0], t29[0], t25[0])]);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = R([vbslq_u32(t27[0], t36[0], t25[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t25[0], t21[0])]);
		}
		res = R([vbslq_u32(live[0], t21[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37864869d0862691(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = lda_u32(x0, live);
	return res;
}

/// `wv_xbound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i379ed25ba8bd8c8f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t21 = [0u32; 16];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t17 = ie2eafda16d6e3230(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = if8f43676eb316925(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i0c267048319444d5(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t48 = i8e38b58981893d2e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t79 = [0u32; 16];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t79);
			} else {
				t74 = i23753609bf7f5270(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = i633422854b9495ab(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i6620702216fc6e00(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = i4c65979984e95a2f(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<1> = R([vmulq_u32(t124[0], vdupq_n_u32(200))]);
						let t126: R<1> = R([vmulhiq_u32(t124[0], vdupq_n_u32(200))]);
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						id8a37b01425f85c3(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = i6ae515cbe1a83577(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131: R<1> = R([vaddq_u32(t130[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t131[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<1>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t133);
				let t137 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t138 = [0u32; 16];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = core::mem::transmute::<[u32; 16], R<1>>(t138);
			} else {
				t134 = i5fc9e3d704c246fd(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<1>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t142);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t147 = [0u32; 16];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = core::mem::transmute::<[u32; 16], R<1>>(t147);
			} else {
				t143 = i5fc9e3d704c246fd(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<1>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
				let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t156 = [0u32; 16];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t154[16 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
			} else {
				t152 = i1076c85d08a18ff8(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<1>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 32]>(t160);
				let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t165 = [0u32; 16];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t163[16 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = core::mem::transmute::<[u32; 16], R<1>>(t165);
			} else {
				t161 = i9b718872bf565273(l, lid0, live, t160, x1);
			}
			let mut t168 = Z1;
			let t169: R<1> = R([vandq_u32(live[0], t161[0])]);
			let t170: R<1> = R([vbicq_u32(live[0], t161[0])]);
			{
				let t171 = splat((-1i32) as u32);
				t168 = R([vbslq_u32(t169[0], t171[0], t168[0])]);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = R([vbslq_u32(t170[0], t172[0], t168[0])]);
			}
			x14 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 16];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = core::mem::transmute::<[u32; 16], R<1>>(t175);
			} else {
				t173 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<1>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t182 = [0u32; 16];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = core::mem::transmute::<[u32; 16], R<1>>(t182);
			} else {
				t178 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t187: R<1>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 16]>(t186);
				let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t191 = [0u32; 16];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = core::mem::transmute::<[u32; 16], R<1>>(t191);
			} else {
				t187 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t196: R<1> = R([vandq_u32(live[0], t195[0])]);
			if any(&t196) {
				let t197: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t198: R<1> = R([vmvnq_u32(x17[0])]);
				let t199: R<1> = R([vorrq_u32(t197[0], t198[0])]);
				let t200: R<1> = R([vandq_u32(t196[0], t199[0])]);
				{
					let t201 = Z1;
					res = R([vbslq_u32(t200[0], t201[0], res[0])]);
					live = R([vbicq_u32(live[0], t200[0])]);
				}
				let t202: R<1> = R([vandq_u32(t196[0], live[0])]);
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = if0cb4182d19b6116(l, lid0, t202, t204, x11);
					let t206 = i6ae515cbe1a83577(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t202[0], t206[0], res[0])]);
					live = R([vbicq_u32(live[0], t202[0])]);
				}
			}
			if any(&live) {
				let mut t207 = Z1;
				let t208: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t209: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<1>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 32]>(t211);
						let t215 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t216 = [0u32; 16];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t214[16 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = core::mem::transmute::<[u32; 16], R<1>>(t216);
					} else {
						t212 = i1076c85d08a18ff8(l, lid0, t208, t211, x12);
					}
					let t219: R<1> = R([vsubq_u32(t212[0], x13[0])]);
					t207 = R([vbslq_u32(t208[0], t219[0], t207[0])]);
				}
				{
					let t220 = Z1;
					t207 = R([vbslq_u32(t209[0], t220[0], t207[0])]);
				}
				x19 = t207;
				let t221: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t222: R<1> = R([vmvnq_u32(x17[0])]);
				let t223: R<1> = R([vorrq_u32(t221[0], t222[0])]);
				let t224: R<1> = R([vandq_u32(live[0], t223[0])]);
				{
					res = R([vbslq_u32(t224[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t224[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t227: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						t225 = R([vandq_u32(t225[0], t228[0])]);
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = i134db8613b1ab0de(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = R([vbslq_u32(t225[0], t234[0], x20[0])]);
					}
					let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t236: R<1> = R([vandq_u32(live[0], t235[0])]);
					{
						let t237: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t236[0], t237[0], res[0])]);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t238 = R([vandq_u32(t238[0], t239[0])]);
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = i134db8613b1ab0de(l, lid0, t238, t241, x20);
							let t243: R<1>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 16];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t245);
							} else {
								t243 = i042de1e4b481dca5(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249: R<1> = R([vaddq_u32(x19[0], t243[0])]);
							x19 = R([vbslq_u32(t238[0], t249[0], x19[0])]);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252: R<1> = R([vandq_u32(t238[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `bloom_words`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385733f61a2e9b05(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(10u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2 = splat(63u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	x1 = R([vshlq_u32(t3[0], vdupq_n_s32(-6))]);
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t8[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t9 = words1(x2);
				t9[j] = x2_j as u32;
				x2 = regs1(t9);
			}
			break;
		}
		let t10: R<1> = R([vcltq_u32(x2[0], x1[0])]);
		t4 = R([vandq_u32(t4[0], t10[0])]);
		if !any(&t4) { break; }
		let t11 = splat(2u32);
		let t12: R<1> = R([vmulq_u32(x2[0], t11[0])]);
		x2 = R([vbslq_u32(t4[0], t12[0], x2[0])]);
	}
	res = x2;
	return res;
}

/// `wv_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3869d1f6d01309a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = ic53750207a546cbd(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(576u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = i5e202994b1a6b4eb(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(32usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = i7ac1909f15436403(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(32usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = i047ccdaf7eab61d0(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i0b136280c447bdd3(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(576u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = i047ccdaf7eab61d0(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t42 = [0u32; 32];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i099ce4c0cde6c26c(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[16 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 32], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = id0c4f8aefb42bb3a(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = i3f48bb5b4428981e(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 16];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3875a2bc9f07d6cd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t11 = [0u32; 32];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iba4b1aab4d86ce52(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			t7 = i24b587b91393e73c(l, lid0, t6, x3, x1);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t18 = [0u32; 32];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ic9c37b461257cb30(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				let t21: u64 = t20 as usize as u64;
				t18[j] = t21 as u32;
				t18[16 + j] = (t21 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t18);
		} else {
			t15 = i3fc027e268e943d9(l, lid0, live, x0, t4);
		}
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = iba4b1aab4d86ce52(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			t22 = i24b587b91393e73c(l, lid0, live, t15, x1);
		}
		x4 = t22;
		let t30 = x3 + splat64(8u64);
		let t31: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
		let t32: R<2>;
		let t33 = bits(&live);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t30);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t34[16 + j] as u64) << 32 | t34[j] as u64) as u64 as usize as *const u8, t35[j]);
				let t39: u64 = t38 as u64;
				t36[j] = t39 as u32;
				t36[16 + j] = (t39 >> 32) as u32;
			}
			t32 = core::mem::transmute::<[u32; 32], R<2>>(t36);
		} else {
			t32 = icfc42eae69312c46(l, lid0, live, t30, x1);
		}
		x5 = t32;
		let t40 = x3 + splat64(0u64);
		let t41: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
		x6 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t42: R<1> = R([vceqq_u32(x6[0], t4[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			let t44 = x5 + x4;
			res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t44[r], res[r])));
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			let t45 = x3 + splat64(72u64);
			let t46: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
			let t47: R<2>;
			let t48 = bits(&live);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t51 = [0u32; 32];
				let mut t52 = t48;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as u64 as usize as *const u8, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t47 = icfc42eae69312c46(l, lid0, live, t45, x1);
			}
			let t55: R<1> = R([x6[0]]);
			let t56 = shlv64(splat64(1i64 as u64), t55);
			let t57 = t56 - splat64(1i64 as u64);
			let t58 = x4 & t57;
			x7 = t47 + t58;
			let t59: R<1> = R([x6[0]]);
			let t60 = sarv64(x4, t59);
			let t61 = x5 + t60;
			let t62: R<1> = R([x6[0]]);
			let t63 = shlv64(t61, t62);
			let t64 = t63 | x7;
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t64[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38a93e07bc2f0572(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i77562e6054d87e7f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i77562e6054d87e7f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `fx_runs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38b11d8700c3f011(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i24e21c856eda1733(l, lid0, live, x0, t10);
	return res;
}

/// `wv_flips`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38f09b1d6bf7ab22(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: i32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = i9b718872bf565273(l, lid0, live, t2, x1);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = i5fc9e3d704c246fd(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 88);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t18);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i2eef3548616438c0(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = i2eef3548616438c0(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33: R<1> = R([vceqq_u32(t32[0], x3[0])]);
			t31 = R([vbslq_u32(t30[0], t33[0], t31[0])]);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38f59717401ff75a(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t3[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t4 = splat(3u32);
			res = R([vbslq_u32(t3[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
			t3 = R([vandq_u32(t3[0], live[0])]);
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = R([vandq_u32(t3[0], t5[0])]);
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = ie8a881b8ff706423(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t6[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_stats`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39241de8744e7968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned((x0.wrapping_add((x1 as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(48u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(60u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(64u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(72u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(80u32) as u64) as usize) as *const i64).read_unaligned());
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39424e0107048d74(l: &Launch, lid0: u32, k: R<1>, x0: bool, x1: *const u8, x2: *const u8) -> [u8; 16] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x2 as *const u64).read_unaligned();
    let a2: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x2.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	let t0: u64;
	if x0 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x3_0 = t0;
	let t1: i64;
	if x0 {
		t1 = a2;
	} else {
		t1 = a3;
	}
	x3_8 = t1;
	let mut t2 = [0u8; 16];
	(t2.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	res = (t2.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_umulhi64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3944897c5860e7e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let (mut t0l, mut t0h) = ([0u32; 16], [0u32; 16]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[1]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[1]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[1]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[1]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[1]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[1]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[1]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[1]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<4>(x0[1]) as u64) << 32 | vgetq_lane_u32::<4>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<4>(x1[1]) as u64) << 32 | vgetq_lane_u32::<4>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<5>(x0[1]) as u64) << 32 | vgetq_lane_u32::<5>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<5>(x1[1]) as u64) << 32 | vgetq_lane_u32::<5>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<6>(x0[1]) as u64) << 32 | vgetq_lane_u32::<6>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<6>(x1[1]) as u64) << 32 | vgetq_lane_u32::<6>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<7>(x0[1]) as u64) << 32 | vgetq_lane_u32::<7>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<7>(x1[1]) as u64) << 32 | vgetq_lane_u32::<7>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<8>(x0[1]) as u64) << 32 | vgetq_lane_u32::<8>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<8>(x1[1]) as u64) << 32 | vgetq_lane_u32::<8>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[8] = v as u32; t0h[8] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<9>(x0[1]) as u64) << 32 | vgetq_lane_u32::<9>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<9>(x1[1]) as u64) << 32 | vgetq_lane_u32::<9>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[9] = v as u32; t0h[9] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<10>(x0[1]) as u64) << 32 | vgetq_lane_u32::<10>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<10>(x1[1]) as u64) << 32 | vgetq_lane_u32::<10>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[10] = v as u32; t0h[10] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<11>(x0[1]) as u64) << 32 | vgetq_lane_u32::<11>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<11>(x1[1]) as u64) << 32 | vgetq_lane_u32::<11>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[11] = v as u32; t0h[11] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<12>(x0[1]) as u64) << 32 | vgetq_lane_u32::<12>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<12>(x1[1]) as u64) << 32 | vgetq_lane_u32::<12>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[12] = v as u32; t0h[12] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<13>(x0[1]) as u64) << 32 | vgetq_lane_u32::<13>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<13>(x1[1]) as u64) << 32 | vgetq_lane_u32::<13>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[13] = v as u32; t0h[13] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<14>(x0[1]) as u64) << 32 | vgetq_lane_u32::<14>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<14>(x1[1]) as u64) << 32 | vgetq_lane_u32::<14>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[14] = v as u32; t0h[14] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<15>(x0[1]) as u64) << 32 | vgetq_lane_u32::<15>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<15>(x1[1]) as u64) << 32 | vgetq_lane_u32::<15>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[15] = v as u32; t0h[15] = (v >> 32) as u32; }
	let t1: R<1> = R([vld1q_u32(t0l.as_ptr().add(0))]);
	let t2: R<1> = R([vld1q_u32(t0h.as_ptr().add(0))]);
	res = cat_w(t1, t2);
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395bdb0745a0efda(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-10))]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(24u32);
	res = R([vmulq_u32(t3[0], t2[0])]);
	return res;
}

/// `sk_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i399d9dc57ea65b75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie2ce9d5c0b08a4d6(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z1;
	let t3 = words1(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i8fa391c66739d81b(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6: R<1> = R([vmulq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t2[0], t6[0])]);
	let t8 = words1(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39a4a961c3a90a2e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i18bd3816eefd2f18(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `wv_held_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39c81676683d7384(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11 = [[0u8; 200]; 16];
	let mut x14: u32 = 0;
	let [mut x10, mut x12, mut x13] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x9[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat64(arg0 as usize as u64);
		let t5 = if0cb4182d19b6116(l, lid0, live, t4, x9);
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t7 = splat(2u32);
		let t8: R<1> = R([vcltq_u32(x10[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x10[0], t9[0])]);
		}
		{
			t9 = R([vbslq_u32(t11[0], t7[0], t9[0])]);
		}
		let t12 = iota(0u32);
		let t13 = words1(t12);
		stj_u32(live, t9, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t13[j] as usize * 200));
		let t14 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t15 = words1(t12);
		stj_u64(live, t14, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t15[j] as usize * 200));
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x10[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19 = iota(x7);
			let t20 = i5f0d296ba5aaa748(l, lid0, t18, arg0, x1, x2, x3, x4, x5, x6, t19, x8, 0u32);
			let t21 = words1(t12);
			stj_u64(t18, t20, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t21[j] as usize * 200));
		}
		let t22 = splat(1u32);
		let t23: R<1> = R([vcgtq_u32(x10[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = iota(x7);
			let t26 = i5f0d296ba5aaa748(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, t25, x8, 1u32);
			let t27 = words1(t12);
			stj_u64(t24, t26, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t27[j] as usize * 200));
		}
		x12 = i64c9a81845f384ca(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
		let mut t28 = live;
		loop {
			let t29: R<1> = R([vcneq_u32(x12[0], t1[0])]);
			t28 = R([vandq_u32(t28[0], t29[0])]);
			if !any(&t28) { break; }
			x13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x14 = 2u32;
			let mut t30 = t28;
			loop {
				let t31 = splat(x14);
				let t32: R<1> = R([vcltq_u32(t31[0], x10[0])]);
				let t33: R<1> = R([vandq_u32(t32[0], x13[0])]);
				t30 = R([vandq_u32(t30[0], t33[0])]);
				if !any(&t30) { break; }
				let t34 = splat64(arg0 as usize as u64);
				let t35 = splat(x14);
				let t36 = i35c2d45e0abb7129(l, lid0, t30, t34, x9, x12, t35);
				let t37 = iota(x7);
				let t38 = i5f0d296ba5aaa748(l, lid0, t30, arg0, x1, x2, x3, x4, x5, x6, t37, x8, x14);
				let t39 = eq64(t36, t38);
				x13 = R([vbslq_u32(t30[0], t39[0], x13[0])]);
				let t40: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t41 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t28[0], x13[0])]);
			{
				res = R([vbslq_u32(t42[0], x12[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t28[0], live[0])]);
			x12 = i64c9a81845f384ca(l, lid0, t43, x11.as_mut_ptr() as *const u8, 0u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t1[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a009b85300785f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i41ddf852e0570cd4(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ifcc406ae282bdf4e(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i6a907a1fd05b018b(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i3875a2bc9f07d6cd(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a18264d73fcaf14(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1232130a5d5eea34(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = i1232130a5d5eea34(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a2bcfc8cb4ea878(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i96e62f9ad7b0f2c5(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a4e02407586ac3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = ia449974c8b5fa9bd(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `ch_arg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a5066547be8fd43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = id627ebfe48106f44(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x7 = i64c9a81845f384ca(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(a1 as usize as u64);
		let t5 = splat(a0);
		let t6 = splat(2u32);
		let t7 = i35c2d45e0abb7129(l, lid0, t1, t4, t5, x7, t6);
		let t8 = eq64(t7, x3);
		let t9: R<1> = R([vandq_u32(t1[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11 = splat(3u32);
			let t12 = i35c2d45e0abb7129(l, lid0, t9, t4, t5, x7, t11);
			let t13 = eq64(t12, x4);
			t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
		}
		let t14: R<1> = R([vandq_u32(t1[0], t10[0])]);
		let mut t15: R<1> = t10;
		if any(&t14) {
			let t16 = splat(4u32);
			let t17 = i35c2d45e0abb7129(l, lid0, t14, t4, t5, x7, t16);
			let t18: R<1> = R([x5[0]]);
			let t19 = eq64(t17, cat_w(t18, Z1));
			t15 = R([vbslq_u32(t14[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vandq_u32(t1[0], t15[0])]);
		if any(&t20) {
			let t21 = splat(5u32);
			let t22 = i35c2d45e0abb7129(l, lid0, t20, t4, t5, x7, t21);
			let t23: R<1> = R([t22[0]]);
			res = R([vbslq_u32(t20[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t24: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = i64c9a81845f384ca(l, lid0, t24, t0.as_ptr() as *const u8, 0u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a7e3e0f15190c05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i65c44fa4aefaaf28(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = splat(a1.wrapping_mul(8u32));
		let t7: R<1> = R([vaddq_u32(t6[0], x3[0])]);
		let t8: R<1>;
		let t9 = bits(&t4);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j]);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i34384edc517d1117(l, lid0, t4, x0, t7);
		}
		t5 = R([vbslq_u32(t4[0], t8[0], t5[0])]);
	}
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		t15 = R([vbslq_u32(t16[0], x3[0], t15[0])]);
	}
	{
		t15 = R([vbslq_u32(t17[0], t0[0], t15[0])]);
	}
	res = t15;
	return res;
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af3ceb5f3563f73(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ia5efe7b374f5c47b(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0b38f1e742cc88(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ib2cc34d55607678c(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i64c9a81845f384ca(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i35c2d45e0abb7129(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i64c9a81845f384ca(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `doc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b2b80f21a5d3b8d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i2b4047ba06eb7a6b(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `shape_ix_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4fe6801cb6dab9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3baf8410a39a5cfd(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bf13aff7ca7e8c9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic4a258fd651f7426(l, lid0, live, x0, x1, x2);
	let t1 = ie8835a0165756e3e(l, lid0, live, x0, t0);
	res = i81ec57fa4bfb0930(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wave_gate_lowest_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c28790dcf0aa227(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(16 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(16 * r))));
			} else {
				let mut t23 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29: R<1> = R([vsubq_u32(t28[0], t21[0])]);
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = if5155aa0a9a14fc5(l, lid0, t20, t30, t29);
		}
	}
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c2fd6a4e63a2fcc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = ifa0d24b2f422e795(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c8e8855414f1482(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cede4d3b72c3629(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i13aaad50c5777d28(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		ibf1e2447e4fb47e1(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		ie91df85af503c493(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d50bbc1402ec244(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = i134db8613b1ab0de(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8b3596c4c8a22e92(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3da319545b454c17(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i21d2b84271414bae(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i21d2b84271414bae(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

