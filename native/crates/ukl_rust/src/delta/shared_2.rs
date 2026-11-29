//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i0f499d605d2cc203(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z2;
		let t0 = iota(x4);
		x9 = i24f139d26e4ebc99(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = words2(x7_0);
		let t3 = words2(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i6febb20068fdc779(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x10)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<2>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z2;
				let t19 = words2(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z2;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i6febb20068fdc779(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = id32fa7f0a36c2bff(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = id32fa7f0a36c2bff(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z2;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i07563fa947a53de0(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i07563fa947a53de0(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = words2(x7_0);
	let t34 = words2(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i0f651c2820ca0591(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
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
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut x40: u8 = 0;
	let mut x41: u64 = 0;
	let mut x42: u64 = 0;
	let mut x43: u64 = 0;
	let mut x44: u64 = 0;
	let mut x45: u64 = 0;
	let mut x46: u64 = 0;
	let mut x47: u64 = 0;
	let mut x48: u64 = 0;
	let mut x49: u64 = 0;
	let mut x50: u64 = 0;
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
	let mut x66: u64 = 0;
	let mut x67: u64 = 0;
	let mut x68: u64 = 0;
	let mut x69: u64 = 0;
	let mut x70: u64 = 0;
	let mut x71: u64 = 0;
	let mut x72: u64 = 0;
	let mut x73: u64 = 0;
	let mut x74: u64 = 0;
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
	let mut x93: u64 = 0;
	let mut x94: u64 = 0;
	let mut x95: u64 = 0;
	let mut x96: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x99: u64 = 0;
	let mut x100: u8 = 0;
	let mut x101: u64 = 0;
	let mut x102: u64 = 0;
	let mut x103: u64 = 0;
	let mut x104: u64 = 0;
	let mut x105: u64 = 0;
	let mut x106: u64 = 0;
	let mut x107: u64 = 0;
	let mut x108: u64 = 0;
	let mut x109: u64 = 0;
	let mut x110: u64 = 0;
	let mut x111: u64 = 0;
	let mut x112: u64 = 0;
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
	let mut x123: u64 = 0;
	let mut x124: u64 = 0;
	let mut x125: u64 = 0;
	let mut x126: u64 = 0;
	let mut x127: u64 = 0;
	let mut x128: u64 = 0;
	let mut x129: u64 = 0;
	let mut x130: u64 = 0;
	let mut x131: u64 = 0;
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
	let mut x147: u64 = 0;
	let mut x148: u64 = 0;
	let mut x149: u64 = 0;
	let mut x150: u64 = 0;
	let mut x151: u64 = 0;
	let mut x152: u64 = 0;
	let mut x153: u64 = 0;
	let mut x154: u64 = 0;
	let mut x155: u64 = 0;
	let mut x156: u64 = 0;
	let mut x157: u64 = 0;
	let mut x158: u64 = 0;
	let mut x159: u32 = 0;
	let mut x160: u64 = 0;
	let mut x161: u64 = 0;
	let mut x162: u64 = 0;
	let mut x163: u64 = 0;
	let mut x164: u64 = 0;
	let mut x165: u64 = 0;
	let mut x166: u64 = 0;
	let mut x167: u64 = 0;
	let mut x168: u64 = 0;
	let mut x169: u64 = 0;
	let mut x170: u64 = 0;
	let mut x171: u64 = 0;
	let mut x172: u64 = 0;
	let mut x173: u64 = 0;
	let mut x174: u64 = 0;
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
	let mut x191: u64 = 0;
	let mut x192: u64 = 0;
	let mut x193: u64 = 0;
	let mut x194: u64 = 0;
	let mut x195: u64 = 0;
	let mut x196: u64 = 0;
	let mut x197: u64 = 0;
	let mut x198: u64 = 0;
	let mut x199: u64 = 0;
	let mut x200: u64 = 0;
	let mut x201: u64 = 0;
	let mut x202: u64 = 0;
	let mut x203: u64 = 0;
	let mut x204: u64 = 0;
	let mut x205: u64 = 0;
	let mut x206: u64 = 0;
	let mut x207: u64 = 0;
	let mut x208: u64 = 0;
	let mut x209: u64 = 0;
	let mut x210: u64 = 0;
	let mut x211: u64 = 0;
	let mut x212: u64 = 0;
	let mut x213: u64 = 0;
	let mut x214: u64 = 0;
	let mut x215: u64 = 0;
	let mut x216: u64 = 0;
	let mut x217: u64 = 0;
	let mut x218: u64 = 0;
	let mut x219: u64 = 0;
	let mut x220: u64 = 0;
	let mut x221: u64 = 0;
	let mut x222: u64 = 0;
	let mut x223: u64 = 0;
	let mut x224: u64 = 0;
	let mut x225: u64 = 0;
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
	let mut x240: u64 = 0;
	let mut x241: u64 = 0;
	let mut x242: u64 = 0;
	let mut x243: u64 = 0;
	let mut x244: u64 = 0;
	let mut x245: u64 = 0;
	let mut x246: u64 = 0;
	let mut x247: u64 = 0;
	let mut x248: u64 = 0;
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
	x3 = 0u64;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u32;
	x7 = 0u64;
	x8 = 0u64;
	x9 = 0u64;
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u64;
	x13 = 0u64;
	x14 = 0u64;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u64;
	x18 = 0u64;
	x19 = 0u64;
	x20 = 0u64;
	x21 = 0u64;
	x22 = 0u64;
	x23 = 0u64;
	x24 = 0u64;
	x25 = 0u64;
	x26 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u64;
	x6 = (x0.wrapping_add(x3 as usize) as *const u32).read_unaligned();
	x27 = (x0.wrapping_add(x3.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	x7 = x27 as u64;
	x8 = (x0.wrapping_add(x3.wrapping_add(24u64) as usize) as *const u64).read_unaligned();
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
		x35 = (x0.wrapping_add(x3.wrapping_add(48u64) as usize) as *const u32).read_unaligned();
		x36 = ((x35 as i32) as i64) as u64;
		x37 = x3.wrapping_add(48u64);
		x38 = x37 & 18446744073709551608u64;
		x39 = x36.wrapping_mul(8u64);
		x11 = x38.wrapping_add(x39);
		x40 = (x6 == 1u32) as u8;
		if ((((x40) as i32)) != (0i32)) {
			x41 = x5.wrapping_mul(x7);
			x42 = x41.wrapping_shr(6u64 as u32);
			x43 = x41 & 63u64;
			x44 = x42.wrapping_shl(3u64 as u32);
			x45 = x11.wrapping_add(x44);
			x46 = (x0.wrapping_add(x45 as usize) as *const u64).read_unaligned();
			x47 = (x0.wrapping_add(x45.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
			x48 = x46.wrapping_shr((((x43 as u32) & 63u32) as u64) as u32);
			x49 = x47.wrapping_shl(1u64 as u32);
			x50 = 63u64.wrapping_sub(x43);
			x51 = x49.wrapping_shl((((x50 as u32) & 63u32) as u64) as u32);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8.wrapping_add(x53);
			x55 = x54;
			x12 = x55;
		} else {
			x56 = (x6 == 3u32) as u8;
			if ((((x56) as i32)) != (0i32)) {
				x57 = (x0.wrapping_add(x3.wrapping_add(32u64) as usize) as *const u64).read_unaligned();
				x14 = (x0.wrapping_add(x3.wrapping_add(40u64) as usize) as *const u64).read_unaligned();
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
					x66 = x16.wrapping_shr(6u64 as u32);
					x67 = x16 & 63u64;
					x68 = x66.wrapping_shl(3u64 as u32);
					x69 = x11.wrapping_add(x68);
					x70 = (x0.wrapping_add(x69 as usize) as *const u64).read_unaligned();
					x71 = (x0.wrapping_add(x69.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
					x72 = x70.wrapping_shr((((x67 as u32) & 63u32) as u64) as u32);
					x73 = x71.wrapping_shl(1u64 as u32);
					x74 = 63u64.wrapping_sub(x67);
					x75 = x73.wrapping_shl((((x74 as u32) & 63u32) as u64) as u32);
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
					x84 = (x0.wrapping_add(x3.wrapping_add(12u64) as usize) as *const u32).read_unaligned();
					x19 = x84 as u64;
					x85 = 1u64;
					x86 = x85.wrapping_shl((((x19 as u32) & 63u32) as u64) as u32);
					x87 = x86.wrapping_add(18446744073709551615u64);
					x88 = (x19 >= 64u64) as u8;
					x89 = 18446744073709551615u64;
					let t1: u64;
					if ((((x88) as i32)) != (0i32)) {
						t1 = x89;
					} else {
						t1 = x87;
					}
					x20 = t1;
					x90 = (x0.wrapping_add(x3.wrapping_add(16u64) as usize) as *const u32).read_unaligned();
					x91 = x90 as u64;
					x92 = (x0.wrapping_add(x3.wrapping_add(56u64) as usize) as *const u32).read_unaligned();
					x93 = ((x92 as i32) as i64) as u64;
					x94 = x3.wrapping_add(56u64);
					x95 = x94 & 18446744073709551608u64;
					x96 = x93.wrapping_mul(8u64);
					x21 = x95.wrapping_add(x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = x98;
					x23 = x99;
					't2: loop {
						if !(1i32 != 0) { break; }
						't3: {
							x25 = x23.wrapping_sub(x22);
							x100 = (x25 > 1u64) as u8;
							if ((((x100) as i32)) != (0i32)) {
								x101 = x25.wrapping_shr(1u64 as u32);
								x102 = x22.wrapping_add(x101);
								x103 = x102.wrapping_mul(x19);
								x104 = x103.wrapping_shr(6u64 as u32);
								x105 = x103 & 63u64;
								x106 = x104.wrapping_shl(3u64 as u32);
								x107 = x21.wrapping_add(x106);
								x108 = (x0.wrapping_add(x107 as usize) as *const u64).read_unaligned();
								x109 = (x0.wrapping_add(x107.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
								x110 = x108.wrapping_shr((((x105 as u32) & 63u32) as u64) as u32);
								x111 = x109.wrapping_shl(1u64 as u32);
								x112 = 63u64.wrapping_sub(x105);
								x113 = x111.wrapping_shl((((x112 as u32) & 63u32) as u64) as u32);
								x114 = x110 | x113;
								x115 = x114 & x20;
								x116 = (x115 <= x5) as u8;
								let t4: u64;
								if ((((x116) as i32)) != (0i32)) {
									t4 = x102;
								} else {
									t4 = x22;
								}
								x117 = t4;
								let t5: u64;
								if ((((x116) as i32)) != (0i32)) {
									t5 = x23;
								} else {
									t5 = x102;
								}
								x118 = t5;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't3;
							} else {
								x121 = x22;
								x24 = x121;
								break 't2;
							}
						}
					}
					x122 = x24.wrapping_mul(x7);
					x123 = x122.wrapping_shr(6u64 as u32);
					x124 = x122 & 63u64;
					x125 = x123.wrapping_shl(3u64 as u32);
					x126 = x11.wrapping_add(x125);
					x127 = (x0.wrapping_add(x126 as usize) as *const u64).read_unaligned();
					x128 = (x0.wrapping_add(x126.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
					x129 = x127.wrapping_shr((((x124 as u32) & 63u32) as u64) as u32);
					x130 = x128.wrapping_shl(1u64 as u32);
					x131 = 63u64.wrapping_sub(x124);
					x132 = x130.wrapping_shl((((x131 as u32) & 63u32) as u64) as u32);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8.wrapping_add(x134);
					x136 = x135;
					x18 = x136;
				} else {
					x137 = (x6 == 5u32) as u8;
					if ((((x137) as i32)) != (0i32)) {
						x138 = (x0.wrapping_add(x3.wrapping_add(12u64) as usize) as *const u32).read_unaligned();
						x139 = x138 as u64;
						x140 = 1u64;
						x141 = x140.wrapping_shl((((x139 as u32) & 63u32) as u64) as u32);
						x142 = x141.wrapping_add(18446744073709551615u64);
						x143 = (x139 >= 64u64) as u8;
						x144 = 18446744073709551615u64;
						let t6: u64;
						if ((((x143) as i32)) != (0i32)) {
							t6 = x144;
						} else {
							t6 = x142;
						}
						x145 = t6;
						x146 = x5.wrapping_mul(x139);
						x147 = x146.wrapping_shr(6u64 as u32);
						x148 = x146 & 63u64;
						x149 = x147.wrapping_shl(3u64 as u32);
						x150 = x11.wrapping_add(x149);
						x151 = (x0.wrapping_add(x150 as usize) as *const u64).read_unaligned();
						x152 = (x0.wrapping_add(x150.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
						x153 = x151.wrapping_shr((((x148 as u32) & 63u32) as u64) as u32);
						x154 = x152.wrapping_shl(1u64 as u32);
						x155 = 63u64.wrapping_sub(x148);
						x156 = x154.wrapping_shl((((x155 as u32) & 63u32) as u64) as u32);
						x157 = x153 | x156;
						x158 = x157 & x145;
						x159 = (x0.wrapping_add(x3.wrapping_add(56u64) as usize) as *const u32).read_unaligned();
						x160 = ((x159 as i32) as i64) as u64;
						x161 = x3.wrapping_add(56u64);
						x162 = x161 & 18446744073709551608u64;
						x163 = x160.wrapping_mul(8u64);
						x164 = x162.wrapping_add(x163);
						x165 = x158.wrapping_mul(x7);
						x166 = x165.wrapping_shr(6u64 as u32);
						x167 = x165 & 63u64;
						x168 = x166.wrapping_shl(3u64 as u32);
						x169 = x164.wrapping_add(x168);
						x170 = (x0.wrapping_add(x169 as usize) as *const u64).read_unaligned();
						x171 = (x0.wrapping_add(x169.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
						x172 = x170.wrapping_shr((((x167 as u32) & 63u32) as u64) as u32);
						x173 = x171.wrapping_shl(1u64 as u32);
						x174 = 63u64.wrapping_sub(x167);
						x175 = x173.wrapping_shl((((x174 as u32) & 63u32) as u64) as u32);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8.wrapping_add(x177);
						x179 = x178;
						x26 = x179;
					} else {
						x180 = (x0.wrapping_add(x3.wrapping_add(12u64) as usize) as *const u32).read_unaligned();
						x181 = x180 as u64;
						x182 = 1u64;
						x183 = x182.wrapping_shl((((x181 as u32) & 63u32) as u64) as u32);
						x184 = x183.wrapping_add(18446744073709551615u64);
						x185 = (x181 >= 64u64) as u8;
						x186 = 18446744073709551615u64;
						let t7: u64;
						if ((((x185) as i32)) != (0i32)) {
							t7 = x186;
						} else {
							t7 = x184;
						}
						x187 = t7;
						x188 = (x0.wrapping_add(x3.wrapping_add(16u64) as usize) as *const u32).read_unaligned();
						x189 = x188 as u64;
						x190 = (x0.wrapping_add(x3.wrapping_add(56u64) as usize) as *const u32).read_unaligned();
						x191 = ((x190 as i32) as i64) as u64;
						x192 = x3.wrapping_add(56u64);
						x193 = x192 & 18446744073709551608u64;
						x194 = x191.wrapping_mul(8u64);
						x195 = x193.wrapping_add(x194);
						x196 = x189.wrapping_mul(x7);
						x197 = x196.wrapping_add(63u64);
						x198 = x197.wrapping_shr(6u64 as u32);
						x199 = x198.wrapping_add(1u64);
						x200 = x199.wrapping_shl(6u64 as u32);
						x201 = x5.wrapping_shr(7u64 as u32);
						x202 = x201.wrapping_mul(x7);
						x203 = x202.wrapping_shr(6u64 as u32);
						x204 = x202 & 63u64;
						x205 = x203.wrapping_shl(3u64 as u32);
						x206 = x195.wrapping_add(x205);
						x207 = (x0.wrapping_add(x206 as usize) as *const u64).read_unaligned();
						x208 = (x0.wrapping_add(x206.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
						x209 = x207.wrapping_shr((((x204 as u32) & 63u32) as u64) as u32);
						x210 = x208.wrapping_shl(1u64 as u32);
						x211 = 63u64.wrapping_sub(x204);
						x212 = x210.wrapping_shl((((x211 as u32) & 63u32) as u64) as u32);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201.wrapping_mul(x181);
						x216 = x200.wrapping_add(x215);
						x217 = x216.wrapping_shr(6u64 as u32);
						x218 = x216 & 63u64;
						x219 = x217.wrapping_shl(3u64 as u32);
						x220 = x195.wrapping_add(x219);
						x221 = (x0.wrapping_add(x220 as usize) as *const u64).read_unaligned();
						x222 = (x0.wrapping_add(x220.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
						x223 = x221.wrapping_shr((((x218 as u32) & 63u32) as u64) as u32);
						x224 = x222.wrapping_shl(1u64 as u32);
						x225 = 63u64.wrapping_sub(x218);
						x226 = x224.wrapping_shl((((x225 as u32) & 63u32) as u64) as u32);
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
						let t8: u64;
						if ((((x237) as i32)) != (0i32)) {
							t8 = x238;
						} else {
							t8 = x236;
						}
						x239 = t8;
						x240 = x233.wrapping_shr(6u64 as u32);
						x241 = x233 & 63u64;
						x242 = x240.wrapping_shl(3u64 as u32);
						x243 = x11.wrapping_add(x242);
						x244 = (x0.wrapping_add(x243 as usize) as *const u64).read_unaligned();
						x245 = (x0.wrapping_add(x243.wrapping_add(8u64) as usize) as *const u64).read_unaligned();
						x246 = x244.wrapping_shr((((x241 as u32) & 63u32) as u64) as u32);
						x247 = x245.wrapping_shl(1u64 as u32);
						x248 = 63u64.wrapping_sub(x241);
						x249 = x247.wrapping_shl((((x248 as u32) & 63u32) as u64) as u32);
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

/// `same_cols`.
pub(super) unsafe fn i0f6a8e700794dfa4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = icd93a33c675e0c2e(l, lid0, t0, t2, t3, x2, t4);
		let t6: R<4>;
		let t7 = bits(&t0);
		if t7.count_ones() <= 2 {
			let t8 = words4(x3);
			let t9 = words2(x4);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat64((((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = splat(t9[j]);
				let t14 = splat(x6);
				let t15 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t12, t13, t14);
				t10[j] = vgetq_lane_u32::<0>(t15[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t6 = regs4(t10);
		} else {
			let t16 = splat(x6);
			t6 = i1c5ec8f209decd30(l, lid0, t0, x3, x4, t16);
		}
		let t17 = ne64(t5, t6);
		let t18 = t0 & t17;
		{
			let t19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		let t20 = t0 & live;
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i0f7d46afe00846ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i0fd9ac52df8aaf1f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z2; 5];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9 = t6 - t8;
	let t10 = clt_r(x2, t9);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13 + x2;
		res = bsl_r(t11, t14, res);
		live = live & !t11;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19 = t16 - t18;
		x2 = x2 - t19;
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = t24 & t26;
			t21 = t21 & t27;
			if !any(&t21) { break; }
			let t28 = splat64(arg0 as usize as u64);
			let t29 = i863d58e2cddbc513(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			let t34: R<2>;
			let t35 = bits(&t21);
			if t35.count_ones() <= 2 {
				let t36 = words4(x4_16);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = splat64((((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8) as usize as u64);
					let t40 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t39);
					t37[j] = vgetq_lane_u32::<0>(t40[0]);
				}
				t34 = regs2(t37);
			} else {
				t34 = ied1a1717c6a5b3c8(l, lid0, t21, x4_16);
			}
			x5 = t34;
			let t41: R<2>;
			let t42 = bits(&t21);
			if t42.count_ones() <= 2 {
				let t43 = words4(x4_16);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = splat64((((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8) as usize as u64);
					let t47 = i4a899bcd0288cc4e(l, lid0, splat(u32::MAX), t46);
					t44[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t41 = regs2(t44);
			} else {
				t41 = i4a899bcd0288cc4e(l, lid0, t21, x4_16);
			}
			x6 = t41 - x5;
			let t48 = clt_r(x2, x6);
			let t49 = t21 & t48;
			if any(&t49) {
				let t50 = x5 + x2;
				let t51: R<4>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words4(x4_16);
					let t54 = words2(t50);
					let mut t55 = [0u32; 16];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = splat64((((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8) as usize as u64);
						let t58 = splat(t54[j]);
						let t59 = splat(1u32);
						let t60 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t57, t58, t59);
						t55[j] = vgetq_lane_u32::<0>(t60[0]);
						t55[8 + j] = vgetq_lane_u32::<0>(t60[2]);
					}
					t51 = regs4(t55);
				} else {
					let t61 = splat(1u32);
					t51 = ifae7371b4c1011fc(l, lid0, t49, x4_16, t50, t61);
				}
				x7 = lo(t51);
				let t62 = ix_on(t49, t0);
				let t63 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t62, 24);
				let t64 = clt_r(x7, t63);
				let mut t65 = Z2;
				let t66 = t49 & t64;
				let t67 = t49 & !t64;
				{
					t65 = bsl_r(t66, x7, t65);
				}
				{
					t65 = bsl_r(t67, t25, t65);
				}
				res = bsl_r(t49, t65, res);
				live = live & !t49;
			}
			let t68 = t21 & live;
			if any(&t68) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t69 = t21 & live;
			t21 = t21 & live;
		}
		if any(&live) {
			let t70 = splat(4294967295u32);
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn i1020613856399639(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x10 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t14, t15);
		let t16 = addrs_w(x10, live);
		let t17 = x10 + splat64(328u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(328u64 as u64 as usize));
		let t19 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t17, live, t19);
		let t20 = x10 + splat64(336u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(336u64 as u64 as usize));
		let t22 = splat64(0u64);
		sta_u64(t20, live, t22);
	}
}

/// `ord_of`.
pub(super) unsafe fn i1038529298b061fd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 8] {
	let mut x5 = [[0u8; 128]; 8];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i863d58e2cddbc513(l, lid0, live, t3, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words2(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words2(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = iccdeed128d3f4074(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words2(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words2(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = t28 + t29;
	let t31 = splat(1u32);
	let t32 = t30 - t31;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words2(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64(352u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<2> = lo(t37);
	let t39 = splat(384u32);
	let t40 = t39 + t38;
	let t41 = words2(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = t43 + t44;
	let t46 = words2(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = t51 * t50;
	let t53 = splat(7u32);
	let t54 = t52 + t53;
	let t55 = splat(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words2(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words2(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = t68 + t69;
	let t71 = words2(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `merge_digests_inner`.
pub(super) unsafe fn i10620184ba155154(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i803995b7480c73df(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	i4900482e7aa47a82(l, lid0, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn i10c8d95edc756103(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7b7d65021b8a52f8(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn i120c4a5b5a1961aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t14, t15);
		let t16 = addrs_w(x10, live);
		let t17 = splat64(arg0 as usize as u64);
		let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t17, t18);
		let t19 = addrs_w(x11, live);
		let t20 = x10 + splat64(328u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t22 = splat64(8u64) * x12;
		let t23 = splat64(16u64) + t22;
		let t24 = x11 + splat64(320u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t24, live, t23);
		let t26 = x11 + splat64(328u64);
		let t27: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t26, live, x12);
		let t28 = x10 + splat64(336u64);
		let t29: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(336u64 as u64 as usize));
		let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t32 = cat_w(t30, t31);
		let t33 = t28 + t32;
		x13 = lda_u64(t33, live);
		let t34 = x13 * x13;
		let t35 = x11 + splat64(336u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t19[j].wrapping_add(336u64 as u64 as usize));
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t38: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t39 = cat_w(t37, t38);
		let t40 = t35 + t39;
		sta_u64(t40, live, t34);
	}
}

/// `rr_string`.
pub(super) unsafe fn i12533fcd4474b8a4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i4e59c296b272ea83(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ib6564e4a9565916e(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words2(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words2(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words2(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words2(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words2(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words2(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words2(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 8];
		let t44 = words4(x4_0);
		let t45 = words2(x4_8);
		let t46 = words2(x4_12);
		for j in 0..8 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47: R<2>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let mut t49 = [0u32; 8];
			let mut t50 = t48;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t52 = i338a975a2a01dc52(l, lid0, splat(u32::MAX), t51);
				t49[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t47 = regs2(t49);
		} else {
			t47 = i814e38c02d515a4e(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i1354de21f1216424(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2616548eddfc42a5(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i135b2c48698d8efd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, live);
		let t5 = splat(255u32);
		let t6 = t4 & t5;
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8 = x2 + t7;
		let t9 = Z2;
		let t10 = t8 + t9;
		let t11: R<2> = lo(t10);
		let t12 = x0 + cat_w(t11, Z2);
		sta_u32(t12, live, t6);
		let t13 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t14 = lda_u32(t13, live);
		let t15 = splat(65540u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat((-2147483648i32) as u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(0i32 as u32);
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = splat(x6.wrapping_mul(776u32));
		let t23 = x2 + t22;
		let t24 = splat(4u32);
		let t25 = t23 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x0 + cat_w(t26, Z2);
		sta_u32(t27, live, t17);
		let t28 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t29 = splat(8u32);
	let t30 = x1 + t29;
	let t31: R<2> = lo(t30);
	let t32 = x0 + cat_w(t31, Z2);
	sta_u32(t32, live, x5);
	let t33 = splat(20u32);
	let t34 = x1 + t33;
	let t35: R<2> = lo(t34);
	let t36 = x0 + cat_w(t35, Z2);
	sta_u32(t36, live, x4);
	let t37 = splat(24u32);
	let t38 = x1 + t37;
	i50b1cfffbbf9ec63(l, lid0, live, x0, t38, x2, x4, 8u32);
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i14375ac8b7703f7c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z2; 5];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = t8 & t10;
			t6 = t6 & t11;
			if !any(&t6) { break; }
			let t12 = splat64(arg0 as usize as u64);
			let t13 = i863d58e2cddbc513(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			let t18: R<2>;
			let t19 = bits(&t6);
			if t19.count_ones() <= 2 {
				let t20 = words4(x4_16);
				let mut t21 = [0u32; 8];
				let mut t22 = t19;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = splat64((((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as usize as u64);
					let t24 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t23);
					t21[j] = vgetq_lane_u32::<0>(t24[0]);
				}
				t18 = regs2(t21);
			} else {
				t18 = ied1a1717c6a5b3c8(l, lid0, t6, x4_16);
			}
			x5 = t18;
			let t25: R<2>;
			let t26 = bits(&t6);
			if t26.count_ones() <= 2 {
				let t27 = words4(x4_16);
				let mut t28 = [0u32; 8];
				let mut t29 = t26;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = splat64((((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8) as usize as u64);
					let t31 = i4a899bcd0288cc4e(l, lid0, splat(u32::MAX), t30);
					t28[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t25 = regs2(t28);
			} else {
				t25 = i4a899bcd0288cc4e(l, lid0, t6, x4_16);
			}
			x6 = t25 - x5;
			let t32 = clt_r(x2, x6);
			let t33 = t6 & t32;
			if any(&t33) {
				let t34 = x5 + x2;
				let t35: R<4>;
				let t36 = bits(&t33);
				if t36.count_ones() <= 2 {
					let t37 = words4(x4_16);
					let t38 = words2(t34);
					let mut t39 = [0u32; 16];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = splat64((((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as usize as u64);
						let t42 = splat(t38[j]);
						let t43 = splat(1u32);
						let t44 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t41, t42, t43);
						t39[j] = vgetq_lane_u32::<0>(t44[0]);
						t39[8 + j] = vgetq_lane_u32::<0>(t44[2]);
					}
					t35 = regs4(t39);
				} else {
					let t45 = splat(1u32);
					t35 = ifae7371b4c1011fc(l, lid0, t33, x4_16, t34, t45);
				}
				x7 = lo(t35);
				let t46 = splat(a2);
				let t47 = clt_r(x7, t46);
				let mut t48 = Z2;
				let t49 = t33 & t47;
				let t50 = t33 & !t47;
				{
					t48 = bsl_r(t49, x7, t48);
				}
				{
					t48 = bsl_r(t50, t9, t48);
				}
				res = bsl_r(t33, t48, res);
				live = live & !t33;
			}
			let t51 = t6 & live;
			if any(&t51) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t52 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t53 = splat(4294967295u32);
			res = bsl_r(live, t53, res);
			live = live & !live;
		}
	}
	res
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i14b6ba6f5f7e44b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 128);
		x4 = i26d42efdd441292e(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 128);
		x5 = i26d42efdd441292e(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = t0 & t10;
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t0 & live;
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = live & !live;
	}
	res
}

/// `kill_rank`.
pub(super) unsafe fn i157ecfc68af9a78f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<2>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x6);
				let t16 = words2(x2);
				let mut t17 = [0u32; 8];
				let mut t18 = t14;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = splat(t15[j]);
					let t20 = splat(t16[j]);
					let t21 = i7cd053637021cafb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t19, t20);
					t17[j] = vgetq_lane_u32::<0>(t21[0]);
				}
				t13 = regs2(t17);
			} else {
				t13 = i242d02716d9b09dc(l, lid0, t11, x0b, x0i, x6, x2);
			}
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t22 = Z2;
		let t23 = t8 & t12;
		let t24 = t8 & !t12;
		{
			let t25 = splat(1u32);
			t22 = bsl_r(t23, t25, t22);
		}
		{
			let t26 = Z2;
			t22 = bsl_r(t24, t26, t22);
		}
		let t27 = x5 + t22;
		x5 = bsl_r(t8, t27, x5);
		let t28 = t8 & live;
		let t29 = splat(1u32);
		let t30 = x6 + t29;
		let t31 = x6;
		x6 = t30;
	}
	res = x5;
	return res;
}

/// `state_end`.
pub(super) unsafe fn i161e9e68252a271d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = i4f33b62979af996e(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(7);
		let t8 = words2(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i16370663b8869bff(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = splat(3u32);
	let t4 = t2 & t3;
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r])));
	let t8 = live & t7;
	{
		let t9: R<2> = lo(x2);
		let t10 = x0 + x1;
		sta_u32(t10, t8, t9);
	}
	let t11 = live & !t7;
	{
		let t12 = bits(&t11);
		if t12.count_ones() <= 2 {
			let t13 = words4(x0);
			let t14 = words4(x1);
			let t15 = words4(x2);
			let mut t16 = t12;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = splat64((((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat64((t14[8 + j] as u64) << 32 | t14[j] as u64);
				let t19 = splat64((t15[8 + j] as u64) << 32 | t15[j] as u64);
				i39c58cca52da2930(l, lid0, splat(u32::MAX), t17, t18, t19, 32u32);
			}
		} else {
			i39c58cca52da2930(l, lid0, t11, x0, x1, x2, 32u32);
		}
	}
}

/// `blob_find`.
pub(super) unsafe fn i170fa418fca14c42(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3b: *const u8, x3i: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i936ffd945dca802c(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i244df549aa371225(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i244df549aa371225(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<2> = lo(t28);
			let t30 = iota(x3i);
			let t31 = words2(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(arg0 as usize as u64);
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i244df549aa371225(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words2(t30);
			stj_u64(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(arg0 as usize as u64);
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i244df549aa371225(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words2(t30);
			stj_u64(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = live & !t24;
		}
		let t43 = t8 & live;
		let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t46;
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i936ffd945dca802c(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = t8 & live;
	}
	if any(&live) {
		let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `rr_text`.
pub(super) unsafe fn i17cc26a1d5881cc1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i75d4f05d4d87f9ab(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = idc7bcce12cae5dce(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i18e6e90727f0c81e(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i019acc75ad7e3ec8(l, lid0, x1, x8);
		x1 = i0e61047c43d6bf21(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<2> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = id57c30c4e10b62dc(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `consolidate_passes_more`.
pub(super) unsafe fn i1976ccc21b26a796(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = iec7ee5e1367fbc14(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i1a2b37149a16bf53(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i68321b031149ebd5(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i68321b031149ebd5(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = i8d0de21a9f7d6018(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = lda_u8(t30, t22);
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t33 = splat(255u32);
			let t34 = t32 & t33;
			let t35 = cne_r(t31, t34);
			let t36 = t25 | t35;
			let t37 = t22 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t22 & live;
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = x4 + splat64(1u64);
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t43 = Z2;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i1a3fb4dd00962ab8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ic227eeac31c379bc(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i27659de0b5698625(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i7156d73922a7b8ca(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i030a943bcd05b64a(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rows_get`.
pub(super) unsafe fn i1a4f08b278c05ac4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = if0453ac4a31baddb(l, lid0, live, x0, x4, x6);
	let t3: R<4>;
	let t4 = bits(&live);
	let t5 = words4(x0);
	let t6 = words4(x8);
	let t7 = words2(x7);
	let t8 = words2(x5);
	let mut t9 = [0u32; 16];
	let mut t10 = t4;
	while t10 != 0 {
		let j = t10.trailing_zeros() as usize;
		t10 &= t10 - 1;
		let t11 = id0e2b1efd9872de9(l, lid0, ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, (t6[8 + j] as u64) << 32 | t6[j] as u64, t7[j], t8[j]);
		t9[j] = vgetq_lane_u32::<0>(t11[0]);
		t9[8 + j] = vgetq_lane_u32::<0>(t11[2]);
	}
	t3 = regs4(t9);
	x9 = t3;
	res = x9;
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn i1af9861180c01ffd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x7_12, mut x6_36] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i1b441c23ee03a414(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i759e2a4b582962c6(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i1b554501d0d294f8(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i2fe63b8f6b242721(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `cache_reindex`.
pub(super) unsafe fn i1b6ea54d1eaf3834(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i22096ba073fa4f71(l, lid0, live, x0);
	let t1 = !t0;
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		let t3 = i664deaf38b72b8fe(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = t4 * t3;
		let t5 = x0 + splat64(352u64);
		let t6 = lda_u64(t5, live);
		let t7: R<2> = lo(t6);
		let t8 = splat(384u32);
		x2 = t8 + t7;
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: R<2> = lo(x2);
		let t15 = x0 + cat_w(t14, Z2);
		let t16 = Z2;
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = x2 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			if !(x3 < 4u32) { break; }
			let t22: R<2> = lo(x2);
			let t23 = x0 + cat_w(t22, Z2);
			let t24 = t23 + splat64(8u64);
			let t25 = t24 + splat64(2u32.wrapping_mul(x3) as u64);
			let t26 = splat(0u16 as u32);
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = x2 + t28;
		let t30: R<2> = lo(t29);
		let t31 = x0 + cat_w(t30, Z2);
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = x2 + t32;
		let t34: R<2> = lo(t33);
		let t35 = x0 + cat_w(t34, Z2);
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39 = splat(32u32);
			let t40 = x2 + t39;
			let t41 = splat(4u32.wrapping_mul(x4));
			let t42 = t40 + t41;
			let t43: R<2> = lo(t42);
			let t44 = x0 + cat_w(t43, Z2);
			sta_u32(t44, t36, t16);
			let t45 = t36 & live;
			let t46 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = x2 + t47;
		let t49 = t17 * x1;
		let t50 = t48 + t49;
		let t51 = t50 - t8;
		let t52 = x0 + splat64(352u64);
		let t53 = cat_w(lo(t51), Z2);
		sta_u64(t52, live, t53);
		let t54 = x0 + splat64(360u64);
		let t55 = cat_w(lo(x2), Z2);
		sta_u64(t54, live, t55);
		let t56 = x0 + splat64(368u64);
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			let t59 = clt_r(x5, x2);
			t58 = t58 & t59;
			if !any(&t58) { break; }
			let t60 = x5 + t17;
			let t61: R<2> = lo(t60);
			let t62 = x0 + cat_w(t61, Z2);
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: R<2> = lo(x5);
			let t66 = x0 + cat_w(t65, Z2);
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = t64 & t69;
			let t71 = t58 & t70;
			{
				let t72 = bits(&t71);
				if t72.count_ones() <= 2 {
					let t73 = words4(x0);
					let t74 = words2(x5);
					let mut t75 = t72;
					while t75 != 0 {
						let j = t75.trailing_zeros() as usize;
						t75 &= t75 - 1;
						let t76 = splat64((((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8) as usize as u64);
						let t77 = splat(t74[j]);
						if9361c2061f3f1df(l, lid0, splat(u32::MAX), t76, t77);
					}
				} else {
					if9361c2061f3f1df(l, lid0, t71, x0, x5);
				}
			}
			let t78 = t58 & live;
			let t79: R<2>;
			let t80 = bits(&t78);
			if t80.count_ones() <= 2 {
				let t81 = words4(x0);
				let t82 = words2(x5);
				let mut t83 = [0u32; 8];
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = splat64((((t81[8 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8) as usize as u64);
					let t86 = splat(t82[j]);
					let t87 = id8d1df32c26f2ed5(l, lid0, splat(u32::MAX), t85, t86);
					t83[j] = vgetq_lane_u32::<0>(t87[0]);
				}
				t79 = regs2(t83);
			} else {
				t79 = id8d1df32c26f2ed5(l, lid0, t78, x0, x5);
			}
			x5 = t79;
		}
	}
}

/// `span_at`.
pub(super) unsafe fn i1c43e472eaa43ec5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo(x1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<2> = lo(t1);
	let t8 = cat_w(t7, Z2) + t6;
	res = lo(t8);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i1c5ec8f209decd30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z4;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<2> = lo(t16);
		let t18 = x3 + cat_w(t17, Z2);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<2> = lo(t22);
		let t24 = x3 + cat_w(t23, Z2);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `merge_place_inner`.
pub(super) unsafe fn i1cb4837e665bcf07(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	ie62ee9a1abe67071(l, lid0, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i1d51de17b6d11aa9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i5aec4d7c40684d69(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `semi_key`.
pub(super) unsafe fn i1dd46ff46dce23f7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i66f2fa838256ad58(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i66f2fa838256ad58(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i1e5b5188ef48fa5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `text_it`.
pub(super) unsafe fn i1f71eeb1ac36348e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i1fa9b290d7497044(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t14 = splat(t10[j]);
				let t15 = i3a9a1e2bf6fa96be(l, lid0, splat(u32::MAX), t13, t14);
				t11[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i449de0273c10b30c(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t17 = Z2;
		let t18 = live & x3;
		let t19 = live & !x3;
		{
			let t20 = splat((-1i32) as u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(1i32 as u32);
			t17 = bsl_r(t19, t21, t17);
		}
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `sk_label_slot`.
pub(super) unsafe fn i1faac4a8ce5bb07b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(1u32);
	x2 = t2 - t3;
	let t4 = i7073a4a70e5df7c9(l, lid0, live, x1);
	let t5: R<2> = lo(t4);
	x3 = t5 & x2;
	loop {
		let t6 = x0 + splat64(18768u64);
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t9 = cat_w(t7, t8);
		let t10 = t6 + t9;
		let t11 = t10 + splat64(0u64.wrapping_mul(8u64));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64((-1i64) as u64));
		let t14 = x0 + splat64(18768u64);
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = t18 + splat64(0u64.wrapping_mul(8u64));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = t13 & t21;
		let t23 = t22 & live;
		if !any(&t23) { break; }
		let t24 = x3 + t3;
		x3 = t24 & x2;
	}
	res = x3;
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i1fb5dd69f104877c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			let t5 = Z2;
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = x4 - t7;
			let t9 = splat(8u32);
			let t10 = t9 * t8;
			let t11 = splat(336u32);
			let t12 = t11 + t10;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = t6 & t16;
			t4 = t4 & t17;
			if !any(&t4) { break; }
			let t18 = x4 - t7;
			let t19 = t9 * t18;
			let t20 = t11 + t19;
			let t21: R<2> = lo(t20);
			let t22 = x0 + cat_w(t21, Z2);
			let t23 = lda_u64(t22, t4);
			let t24 = t9 * x4;
			let t25 = t11 + t24;
			let t26: R<2> = lo(t25);
			let t27 = x0 + cat_w(t26, Z2);
			sta_u64(t27, t4, t23);
			let t28 = t4 & live;
			let t29 = x4;
			x4 = x4 + t28;
		}
		let t30 = splat(8u32);
		let t31 = t30 * x4;
		let t32 = splat(336u32);
		let t33 = t32 + t31;
		let t34: R<2> = lo(t33);
		let t35 = x0 + cat_w(t34, Z2);
		sta_u64(t35, t0, x3);
		let t36 = t0 & live;
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t38 = Z2;
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = t39 & t41;
		if !any(&t39) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = x5 - t45;
		let t47 = splat(8u32);
		let t48 = t47 * t46;
		let t49 = splat(336u32);
		let t50 = t49 + t48;
		let t51: R<2> = lo(t50);
		let t52 = x0 + cat_w(t51, Z2);
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = t42 | t54;
		let t56 = t39 & t55;
		{
			let t57 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = x5 - t56;
			let t60 = t47 * t59;
			let t61 = t49 + t60;
			let t62: R<2> = lo(t61);
			let t63 = x0 + cat_w(t62, Z2);
			sta_u64(t63, t56, t58);
		}
		let t64 = t39 & live;
		let t65 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = t66 * x5;
	let t68 = splat(16u32);
	let t69 = t68 + t67;
	let t70 = x0 + splat64(320u64);
	let t71 = cat_w(lo(t69), Z2);
	sta_u64(t70, live, t71);
	let t72 = x0 + splat64(328u64);
	let t73 = cat_w(lo(x5), Z2);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn i20235c84f5d8ac6e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i2ca0e1315c88f938(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i7a7854501f667186(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i7a7854501f667186(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i206ae0a5da4507f8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x16: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z2; 8];
	let [mut x17, mut x18] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x16 = x15_0 as u32;
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x18, splat(u32::MAX));
	x19 = ibac6f3f262721009(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t26 = live;
	loop {
		let t27 = iota(x21);
		let t28 = clt_r(t27, x19);
		t26 = t26 & t28;
		if !any(&t26) { break; }
		let t29 = splat64(0u64);
		let t30 = i5aa129c70db7c8ee(l, lid0, t26, arg0, x16, x17, t27, x15_8, x15_12, t29, t0);
		let t31 = x20 + t30;
		x20 = bsl_r(t26, t31, x20);
		let t32 = t26 & live;
		x21 = x21.wrapping_add(x10);
	}
	let t33 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t33);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t34 = iota(x9);
		let t35 = ceq_r(t34, t0);
		let t36 = live & t35;
		{
			let t37 = ifdd8b38b53c3bef1(l, lid0, t36, x18, x20);
			let t38 = bits(&t36);
			if t38 != 0 {
			    let j = 31 - t38.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t37)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x24);
		let t41 = clt_r(t40, x19);
		t39 = t39 & t41;
		if !any(&t39) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x19);
		let mut t44 = Z2;
		let t45 = t39 & t43;
		let t46 = t39 & !t43;
		if any(&t45) {
			let t47 = splat64(0u64);
			let t48 = i5aa129c70db7c8ee(l, lid0, t45, arg0, x16, x17, t42, x15_8, x15_12, t47, t0);
			t44 = bsl_r(t45, t48, t44);
		}
		{
			t44 = bsl_r(t46, t0, t44);
		}
		x26 = t44;
		let t49 = i0f499d605d2cc203(l, lid0, t39, x26, x9, x10, arg8);
		let t50 = iota(0u32);
		let t51 = ix_on(t39, t50);
		x27_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t51, 8);
		let t52 = ix_on(t39, t50);
		x27_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 8);
		let t53 = cne_r(x26, t0);
		let t54 = splat(if x22 != 4294967295u32 { u32::MAX } else { 0 });
		let t55 = t53 & t54;
		let t56 = t39 & t55;
		if any(&t56) {
			let t57 = splat(x22);
			let t58 = t57 + x23;
			let t59 = t58 + x27_0;
			let t60 = id92025a526702f93(l, lid0, t56, arg0, x16, x17, t42, x15_8, x15_12, x18, t59);
		}
		x23 = x23 + x27_4;
		let t61 = t39 & live;
		x24 = x24.wrapping_add(x10);
	}
}

