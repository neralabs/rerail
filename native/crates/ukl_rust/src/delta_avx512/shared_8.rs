//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_col_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e2977ae89456c5b(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i5923df5ac12442c6(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<2>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 32];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[16 + j] = (t8 >> 32) as u32;
		}
		t3 = core::mem::transmute::<[u32; 32], R<2>>(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = i5c06cd8fdc5c23b4(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e5766a3a7982b13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = i4cc31d54e4656c4e(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e73afdccc076b23(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = ief49af31383296f1(l, lid0, live, x0, t1, t2);
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e79adbd32c800ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f158967ec48fa3f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7c59c0dbdd9200f0(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `same_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f360ce469673ba0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: R<1>, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x1);
		let t3 = splat(x6);
		let t4 = iddf65cd1658678f6(l, lid0, t0, arg0, t2, x2, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 32];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, x4.wrapping_add(j as u32), x6);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t11 = iota(x4);
			let t12 = splat(x6);
			t5 = i50324dceb910903e(l, lid0, t0, x3, t11, t12);
		}
		let t13 = ne64(t4, t5);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fa391d42788715d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fc9e7a31181365f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = i141517282d78dac9(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i1949ce74b563d1ed(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t5 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13: R<1> = R([vceqq_u32(t5[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t16: R<1>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
				let mut t21 = [0u32; 16];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i232915115eac4db6(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t16 = id5fca817e27ac488(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
			let t26: R<2>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t16);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
				let mut t32 = [0u32; 32];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[16 + j] = (t35 >> 32) as u32;
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				t26 = id91c8f241d35c9b0(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37: R<1> = R([vsubq_u32(t36[0], x6[0])]);
			let t38: R<1> = R([vmulq_u32(t37[0], t0[0])]);
			let t39: R<1> = R([t38[0]]);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47: R<1> = R([vandq_u32(t14[0], t46[0])]);
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t51[r], x7[r])));
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t55[r], x7[r])));
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vandq_u32(x7[0], t56[0])]);
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z1) + t58;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t59[r], x7[r])));
				let t60 = x4 + x7;
				let t61: R<1> = R([t60[0]]);
				res = R([vbslq_u32(t47[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t12[0])]);
			let mut t62 = live;
			loop {
				let t63: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t62 = R([vandq_u32(t62[0], t63[0])]);
				if !any(&t62) { break; }
				let t64: R<2>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
					let mut t69 = [0u32; 32];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i05d971dbe78ad06f(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[16 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 32], R<2>>(t69);
				} else {
					t64 = i89862a7674892ff4(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t72[r], x11[r])));
				let t73: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t74: R<1> = R([vaddq_u32(x12[0], t12[0])]);
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ix_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i709a5a72207a261c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 16];
	let mut t1y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t1x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t1y.as_mut_ptr().add(16 * r), t0[r]); }
	for j in 0..16 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t1x.as_ptr().add(0))]);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), x2[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t0[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t3: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x1[0])]);
		let t8 = splat(a2);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(a1 as *const u8, t10, 1);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat(a3);
		x5 = R([vandq_u32(t12[0], t13[0])]);
		let t14: R<1> = R([vmulq_u32(t6[0], x2[0])]);
		let t15: R<1> = R([vaddq_u32(t8[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u64(a1 as *const u8, t16, 1);
		let t18: R<1> = R([t17[0]]);
		x6 = R([vandq_u32(t18[0], t13[0])]);
		let t19: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70e621cbe3292da0(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i3fb7dcb080539139(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = i503ec0dac976738b(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = ia865afa09079f3bc(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = bits(&live);
						if t43.count_ones() <= 2 {
							let t44 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
							let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
							let mut t47 = t43;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[j] as usize).wrapping_mul(1) as u64) as i64, ((t46[16 + j] as u64) << 32 | t46[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t48 = cat_w(lo(x2), Z1);
							let t49 = splat64(0i64 as u64);
							i0f063624a8c4b0a8(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t48, x8, 0i64, t49, t49);
						}
						x10 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t50: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
						if any(&t51) {
							let mut t52 = t51;
							loop {
								let t53 = splat((-1i32) as u32);
								x11 = ib662e59e804397fd(l, lid0, t52, &mut (*x0), x1b, x1i, x2, t53, x10, &mut (*x3));
								let t54: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t55: R<1> = R([vandq_u32(t52[0], t54[0])]);
								{
									res = R([vbslq_u32(t55[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t55[0])]);
								}
								t52 = R([vandq_u32(t52[0], live[0])]);
								if any(&t52) {
									let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t52 = R([vandq_u32(t52[0], t56[0])]);
								}
								if !any(&t52) { break; }
							}
						}
						if any(&live) {
							x12 = id092bc5219ac56b3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t57: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
							{
								res = R([vbslq_u32(t58[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t58[0])]);
							}
							if any(&live) {
								let t59 = i48ac1d62708cd6e7(l, lid0, live, &mut (*x0), x12);
								let t60 = splat(23u32);
								let t61: R<1> = R([vcneq_u32(t59[0], t60[0])]);
								let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
								if any(&t62) {
									let mut t63 = t62;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t64 = splat(8u32);
										res = R([vbslq_u32(t63[0], t64[0], res[0])]);
										live = R([vbicq_u32(live[0], t63[0])]);
										t63 = R([vandq_u32(t63[0], live[0])]);
										if any(&t63) {
											let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t63 = R([vandq_u32(t63[0], t65[0])]);
										}
										if !any(&t63) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = ie19e89d2597f780d(l, lid0, live, &mut (*x0), x12);
									let mut t66 = live;
									loop {
										let t67: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t66 = R([vandq_u32(t66[0], t67[0])]);
										if !any(&t66) { break; }
										let mut t68 = Z1;
										let t69 = i724363eeb1150a66(l, lid0, t66, &mut (*x0), x14);
										let t70: R<1> = R([vmvnq_u32(t69[0])]);
										let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
										if any(&t71) {
											t68 = R([vorrq_u32(t68[0], t71[0])]);
										}
										let t72: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t68[0])]);
										if any(&t72) {
											x15 = i48ac1d62708cd6e7(l, lid0, t72, &mut (*x0), x14);
											let t73 = splat(25u32);
											let t74: R<1> = R([vceqq_u32(x15[0], t73[0])]);
											let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
											if any(&t75) {
												let mut t76 = t75;
												loop {
													let t77 = (*x0)[22];
													x16 = ia2d9a8683fdde82b(l, lid0, t76, &mut (*x0), x1b, x1i, x2, x13, t77, x14, &mut (*x3));
													let t78: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
													{
														res = R([vbslq_u32(t79[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t79[0])]);
													}
													t76 = R([vandq_u32(t76[0], live[0])]);
													if any(&t76) {
														let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t76 = R([vandq_u32(t76[0], t80[0])]);
													}
													if !any(&t76) { break; }
												}
											}
											let t81: R<1> = R([vbicq_u32(t72[0], t74[0])]);
											if any(&t81) {
												let t82 = splat(26u32);
												let t83: R<1> = R([vceqq_u32(x15[0], t82[0])]);
												let t84: R<1> = R([vandq_u32(t81[0], t83[0])]);
												if any(&t84) {
													x17 = id092bc5219ac56b3(l, lid0, t84, &mut (*x0), x14, 33u32);
													let t85: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
													if any(&t86) {
														let mut t87 = t86;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t87[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t88 = splat(9u32);
															res = R([vbslq_u32(t87[0], t88[0], res[0])]);
															live = R([vbicq_u32(live[0], t87[0])]);
															t87 = R([vandq_u32(t87[0], live[0])]);
															if any(&t87) {
																let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t87 = R([vandq_u32(t87[0], t89[0])]);
															}
															if !any(&t87) { break; }
														}
													}
													let t90: R<1> = R([vbicq_u32(vandq_u32(t84[0], live[0]), t68[0])]);
													if any(&t90) {
														let t91 = i48ac1d62708cd6e7(l, lid0, t90, &mut (*x0), x17);
														let t92: R<1> = R([vcneq_u32(t91[0], t73[0])]);
														let t93: R<1> = R([vandq_u32(t90[0], t92[0])]);
														if any(&t93) {
															let mut t94 = t93;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t94[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t95 = splat(10u32);
																res = R([vbslq_u32(t94[0], t95[0], res[0])]);
																live = R([vbicq_u32(live[0], t94[0])]);
																t94 = R([vandq_u32(t94[0], live[0])]);
																if any(&t94) {
																	let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t94 = R([vandq_u32(t94[0], t96[0])]);
																}
																if !any(&t94) { break; }
															}
														}
														let t97: R<1> = R([vbicq_u32(vandq_u32(t90[0], live[0]), t68[0])]);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																let t99 = (*x0)[23];
																x18 = ia2d9a8683fdde82b(l, lid0, t98, &mut (*x0), x1b, x1i, x2, x13, t99, x17, &mut (*x3));
																let t100: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
																{
																	res = R([vbslq_u32(t101[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t101[0])]);
																}
																t98 = R([vandq_u32(t98[0], live[0])]);
																if any(&t98) {
																	let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = R([vandq_u32(t98[0], t102[0])]);
																}
																if !any(&t98) { break; }
															}
														}
													}
												}
												let t103: R<1> = R([vbicq_u32(t81[0], t83[0])]);
												if any(&t103) {
													let t104 = splat(27u32);
													let t105: R<1> = R([vceqq_u32(x15[0], t104[0])]);
													let t106: R<1> = R([vandq_u32(t103[0], t105[0])]);
													if any(&t106) {
														x19 = id092bc5219ac56b3(l, lid0, t106, &mut (*x0), x14, 35u32);
														let t107: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t109[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t110 = splat(11u32);
																res = R([vbslq_u32(t109[0], t110[0], res[0])]);
																live = R([vbicq_u32(live[0], t109[0])]);
																t109 = R([vandq_u32(t109[0], live[0])]);
																if any(&t109) {
																	let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t109 = R([vandq_u32(t109[0], t111[0])]);
																}
																if !any(&t109) { break; }
															}
														}
														let t112: R<1> = R([vbicq_u32(vandq_u32(t106[0], live[0]), t68[0])]);
														if any(&t112) {
															let t113 = sx64(x13);
															let t114 = idda4d72611322189(l, lid0, t112, &mut (*x0), x19);
															let t115 = bits(&t112);
															if t115.count_ones() <= 2 {
																let t116 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
																let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
																let t118 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
																let t119 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[24]);
																let t120 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
																let mut t121 = t115;
																while t121 != 0 {
																	let j = t121.trailing_zeros() as usize;
																	t121 &= t121 - 1;
																	id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t116[16 + j] as u64) << 32 | t116[j] as u64) as i64, ((t117[j] as usize).wrapping_mul(1) as u64) as i64, ((t118[16 + j] as u64) << 32 | t118[j] as u64) as i64, (-1i32) as i64, ((t119[16 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
																}
															} else {
																let t122 = cat_w(lo(x2), Z1);
																i0f063624a8c4b0a8(l, lid0, t112, x1b, x1i, 1u32, (*x0)[21], t122, t113, (-1i32) as i64, (*x0)[24], t114);
															}
															x20 = 0u32;
															let mut t123 = t112;
															loop {
																let t124 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t123 = R([vandq_u32(t123[0], t124[0])]);
																if !any(&t123) { break; }
																let t125: u32;
																if ((x20) == (0u32)) {
																	t125 = 34u32;
																} else {
																	t125 = 36u32;
																}
																x21 = id092bc5219ac56b3(l, lid0, t123, &mut (*x0), x14, t125);
																let t126: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t127: R<1> = R([vandq_u32(t123[0], t126[0])]);
																if any(&t127) {
																	let mut t128 = t127;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t129 = splat(12u32);
																		res = R([vbslq_u32(t128[0], t129[0], res[0])]);
																		live = R([vbicq_u32(live[0], t128[0])]);
																		t128 = R([vandq_u32(t128[0], live[0])]);
																		if any(&t128) {
																			let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t128 = R([vandq_u32(t128[0], t130[0])]);
																		}
																		if !any(&t128) { break; }
																	}
																}
																let t131: R<1> = R([vandq_u32(t123[0], live[0])]);
																if any(&t131) {
																	let t132 = sx64(x13);
																	let t133 = bits(&t131);
																	if t133.count_ones() <= 2 {
																		let t134 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
																		let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
																		let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t132);
																		let t137 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
																		let mut t138 = t133;
																		while t138 != 0 {
																			let j = t138.trailing_zeros() as usize;
																			t138 &= t138 - 1;
																			id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t134[16 + j] as u64) << 32 | t134[j] as u64) as i64, ((t135[j] as usize).wrapping_mul(1) as u64) as i64, ((t136[16 + j] as u64) << 32 | t136[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t137[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t139 = cat_w(lo(x2), Z1);
																		let t140 = splat64((x20 as i64) as u64);
																		let t141 = cat_w(lo(x21), Z1);
																		i0f063624a8c4b0a8(l, lid0, t131, x1b, x1i, 2u32, (*x0)[21], t139, t132, (-1i32) as i64, t140, t141);
																	}
																	let mut t142 = t131;
																	loop {
																		x22 = ideaff6cb6c5d4053(l, lid0, t142, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t143: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t144: R<1> = R([vandq_u32(t142[0], t143[0])]);
																		{
																			res = R([vbslq_u32(t144[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t144[0])]);
																		}
																		t142 = R([vandq_u32(t142[0], live[0])]);
																		if any(&t142) {
																			let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t142 = R([vandq_u32(t142[0], t145[0])]);
																		}
																		if !any(&t142) { break; }
																	}
																}
																let t146: R<1> = R([vandq_u32(t123[0], live[0])]);
																let t147 = x20;
																x20 = x20.wrapping_add(1u32);
																t123 = R([vandq_u32(t123[0], live[0])]);
															}
														}
													}
													let t148: R<1> = R([vbicq_u32(t103[0], t105[0])]);
													if any(&t148) {
														let mut t149 = t148;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t149[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t150 = splat(13u32);
															res = R([vbslq_u32(t149[0], t150[0], res[0])]);
															live = R([vbicq_u32(live[0], t149[0])]);
															t149 = R([vandq_u32(t149[0], live[0])]);
															if any(&t149) {
																let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t149 = R([vandq_u32(t149[0], t151[0])]);
															}
															if !any(&t149) { break; }
														}
													}
												}
											}
											let t152: R<1> = R([vbicq_u32(vandq_u32(t72[0], live[0]), t68[0])]);
											if any(&t152) {
												let t153 = x13;
												x13 = R([vsubq_u32(x13[0], t152[0])]);
											}
										}
										let t154: R<1> = R([vandq_u32(t66[0], live[0])]);
										let t155 = i503ec0dac976738b(l, lid0, t154, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t154[0], t155[0], x14[0])]);
										t66 = R([vandq_u32(t66[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i721b5745c84d37b6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5c23d1198a47a3cf(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i9aba771f305f991e(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722025c990e54c67(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722995c195125eb2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i724363eeb1150a66(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i410d9ceae7187312(l, lid0, live, &mut (*x0), x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i48ac1d62708cd6e7(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		t3 = R([vbslq_u32(t2[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i725ecab5b6fcc449(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i05c981a15f51404a(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72b9daacfd9152c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i735c7c14e3f39b99(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ic22b2a6fa0a52627(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i60a35cd14e3fd63d(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i60a35cd14e3fd63d(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75bee556b6c7ad0b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 16];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 16];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i85c291d689c0386b(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i85c291d689c0386b(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7694fe4540799f4f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if !(t14) {
			i1acbae37792d6ecf(l, lid0, live, t11.as_ptr(), x13);
		}
		i871fb3d55e6cc4d8(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t13.as_ptr());
		if t15 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76edd25a652fc16c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77302a5b50d27a18(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i9358ee3d391b3bc3(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i9200ec78b43360e8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 16];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			let t28 = if9cb0dc09e4ef856(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = R([vbslq_u32(t21[0], t23[0], t22[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i7c59c0dbdd9200f0(l, lid0, live, t15.as_ptr());
		let t31 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t32 = if0f919d1e21f7900(l, lid0, live, t29, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t30.as_ptr() as *const u32).read_unaligned().wrapping_mul(t31));
		i379a2f7e1211c1be(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t32.as_ptr(), 3u32, arg5);
		let t33 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t33) {
			let t34 = if5998b2119306dbb(l, lid0, live, t15.as_ptr(), x17);
			if5b7bda22fff92c3(l, lid0, live, x17, t34.as_ptr(), arg5);
		}
	}
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777848ea7a34f962(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d3567123ae05ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = id4b06221d51aeabb(l, lid0, live, t4, x1);
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i790b600dfc47173c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x3 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[16 + j] = vgetq_lane_u32::<0>(t9[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t4 = iaabaea796936f5c8(l, lid0, t0, x0, x1, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `phase_pstarts`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7986318807aae99c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i3d94125f735497be(l, lid0, t3, x0, x1, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = i3d94125f735497be(l, lid0, t3, x0, x1, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t14 = words1(t13);
	stj_u32(live, t9, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t14[j] as usize * 1));
}

/// `sk_ranks_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799eab891560be4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `ix_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a1a64c0291f49c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t5[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(16 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t18 = splat(x6);
	let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		t20 = R([vbslq_u32(t21[0], x3[0], t20[0])]);
	}
	{
		let t23 = splat(x6);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t25 = R([vandq_u32(t25[0], t26[0])]);
		if !any(&t25) { break; }
		let mut t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t25[0], t28[0])]);
		if any(&t29) {
			t27 = R([vorrq_u32(t27[0], t29[0])]);
		}
		let t30: R<1> = R([vbicq_u32(vandq_u32(t25[0], live[0]), t27[0])]);
		if any(&t30) {
			x13 = x12;
			let t31: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t32 = splat(x4);
			let t33: R<1> = R([vcltq_u32(t31[0], t32[0])]);
			let mut t34 = Z1;
			let t35: R<1> = R([vandq_u32(t30[0], t33[0])]);
			let t36: R<1> = R([vbicq_u32(t30[0], t33[0])]);
			{
				t34 = R([vbslq_u32(t35[0], x11[0], t34[0])]);
			}
			{
				let t37 = splat(x4);
				let t38: R<1> = R([vaddq_u32(x12[0], t37[0])]);
				t34 = R([vbslq_u32(t36[0], t38[0], t34[0])]);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
				let t42 = splat(4u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x15[0])]);
				let t44 = splat(x2);
				let t45: R<1> = R([vaddq_u32(t44[0], t43[0])]);
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<1>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t52 = [0u32; 16];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = if t54 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t52);
				} else {
					t48 = i709a5a72207a261c(l, lid0, t39, x0, t47, x9);
				}
				let t55: R<1> = R([vandq_u32(t39[0], t48[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x15[0], t56[0])]);
					x13 = R([vbslq_u32(t55[0], t57[0], x13[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				{
					x14 = R([vbslq_u32(t58[0], x15[0], x14[0])]);
				}
			}
			let t59: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t60: R<1> = R([vaddq_u32(x10[0], t59[0])]);
			x10 = R([vbslq_u32(t30[0], t60[0], x10[0])]);
		}
		let t61: R<1> = R([vandq_u32(t25[0], live[0])]);
		let t62 = splat(x4);
		let t63: R<1> = R([vaddq_u32(x12[0], t62[0])]);
		x12 = R([vbslq_u32(t61[0], t63[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a65648a5ac5d0ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b12905454b3e604(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i36b8855dba040fee(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(32) as *const u8, t6, 64);
		let t7 = ix_on(t0, t5);
		x4_36 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(36) as *const u8, t7, 64);
		let t8 = ix_on(t0, t5);
		x4_40 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(40) as *const u8, t8, 64);
		let t9: R<1> = R([vcgeq_u32(x2[0], x4_32[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			let t11: R<1> = R([vcltq_u32(x2[0], x4_36[0])]);
			let mut t12 = Z1;
			let t13: R<1> = R([vandq_u32(t10[0], t11[0])]);
			let t14: R<1> = R([vbicq_u32(t10[0], t11[0])]);
			{
				t12 = R([vbslq_u32(t13[0], x3[0], t12[0])]);
			}
			{
				t12 = R([vbslq_u32(t14[0], t1[0], t12[0])]);
			}
			res = R([vbslq_u32(t10[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t15) {
			x3 = x4_40;
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b338fba2b1669bf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: u32, x5: bool) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(x6[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], x6[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10: R<1> = R([vmulq_u32(t9[0], x7[0])]);
	let t11 = splat(8u32);
	x9 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t10, t11);
	x10 = i13aaad50c5777d28(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t14: R<1> = R([vceqq_u32(x10[0], t12[0])]);
	let t15: R<1> = R([vorrq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t16[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20: R<1> = R([vcltq_u32(t19[0], x6[0])]);
			t18 = R([vandq_u32(t18[0], t20[0])]);
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22: R<1> = R([vaddq_u32(x9[0], t21[0])]);
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words1(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26: R<1> = R([vaddq_u32(x9[0], t25[0])]);
			let t27: R<1> = R([vaddq_u32(t26[0], t11[0])]);
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words1(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33: R<1> = R([vaddq_u32(x10[0], t32[0])]);
			let t34 = splat64(0u64);
			let t35 = words1(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			ie9bd61efa50485c8(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44: R<1> = R([vaddq_u32(x3[0], t43[0])]);
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			ie9bd61efa50485c8(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50: R<1> = R([vmulq_u32(t11[0], x7[0])]);
			x13 = i59c3730dd6eb9d73(l, lid0, live, arg5, x2, t50, t11);
			let t51: R<1> = R([vceqq_u32(x13[0], t12[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56: R<1> = R([vcltq_u32(t55[0], x7[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58: R<1> = R([vaddq_u32(x13[0], t57[0])]);
					let t59 = splat64(0u64);
					let t60 = words1(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64: R<1> = R([vaddq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vmulq_u32(t11[0], x6[0])]);
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					ie9bd61efa50485c8(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd7088dd0d5d4bf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8) -> [[u8; 168]; 16] {
	let mut x6 = [[0u8; 168]; 16];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x5 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t8 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t9 = lda_u32(t8, live);
		let t10 = words1(t1);
		stj_u32(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c1922c852387221(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_36);
	return res;
}

/// `own_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2a3d9c23a13c17(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			let mut t10 = [0u32; 32];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[16 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			t5 = if35fd75954237fb2(l, lid0, t0, x0, x1, x2, t4);
		}
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let mut t17 = [0u32; 32];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = idca0ce2b1f0451bc(l, lid0, splat(u32::MAX), x0, 0u32, (t15[16 + j] as u64) << 32 | t15[j] as u64, (t16[16 + j] as u64) << 32 | t16[j] as u64);
				let t20: u64 = t19;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t13 = i39655ea548907860(l, lid0, t0, t21, 0u32, x5, t5);
		}
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t13[r], x5[r])));
		let t22: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t23 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c59c0dbdd9200f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 184] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 184];
	let mut x2: u32 = 0;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
		x5 = i3b4fe6801cb6dab9(l, lid0, live, a0, x4, t0);
		x6 = x5 == x2;
		x7 = 0u32;
		loop {
			let mut t1: bool = x7 < x5;
			if t1 {
				t1 = x6;
			}
			if !t1 { break; }
			x6 = ((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x7;
			let t2 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let mut t3: bool = x3;
		if !t3 {
			t3 = x6;
		}
		x3 = t3;
		let t4 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x5);
		let t5 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t6: bool = x2 <= 8u32;
	if t6 {
		t6 = !x3;
	}
	if t6 {
		x8 = 0u32;
		loop {
			if !(x8 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x8);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(4usize).wrapping_add((t8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c76c7b0229cf34c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vcltq_u32(x2[0], t4[0])]);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<1> = R([x2[0]]);
	let t9 = t7 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	if any(&t14) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
		x3 = R([vbslq_u32(t14[0], t16[0], x3[0])]);
		x4 = R([vbslq_u32(t14[0], x3[0], x4[0])]);
		let mut t17 = t14;
		loop {
			let t18 = bits(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t20[j];
					loop {
						let mut t21: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t21 {
							t21 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t21 { break; }
						let t22 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t23 = words1(x4);
					t23[j] = x4_j as u32;
					x4 = regs1(t23);
				}
				break;
			}
			let t24 = ix_on(t17, t2);
			let t25 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t24, 40);
			let t26: R<1> = R([vcltq_u32(x4[0], t25[0])]);
			let t27 = ix_on(t17, t2);
			let t28 = ld_u64(x0b as *const u8, t27, 40);
			let t29: R<1> = R([x4[0]]);
			let t30 = t28 + cat_w(t29, Z1);
			let t31 = lda_u8(t30, t17);
			let t32 = splat(125i32 as u32);
			let t33: R<1> = R([vcneq_u32(t31[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t26[0], t33[0])]);
			t17 = R([vandq_u32(t17[0], t34[0])]);
			if !any(&t17) { break; }
			let t35: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t14[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t14[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t15[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t14[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t13[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i44b6451f94dd9343(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words1(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72: R<1> = R([vceqq_u32(x6[0], t71[0])]);
		let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
		{
			res = R([vbslq_u32(t73[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t73[0])]);
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75: R<1> = R([vcgeq_u32(x6[0], t74[0])]);
			let t76 = splat(56320u32);
			let t77: R<1> = R([vcltq_u32(x6[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(t75[0], t77[0])]);
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83: R<1> = R([vcltq_u32(t80[0], t82[0])]);
			let t84: R<1> = R([vandq_u32(t78[0], t83[0])]);
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<1> = R([x5[0]]);
			let t88 = t86 + cat_w(t87, Z1);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(t84[0], t91[0])]);
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t96: R<1> = R([t95[0]]);
			let t97 = t94 + cat_w(t96, Z1);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100: R<1> = R([vceqq_u32(t98[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t92[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<1>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t104);
					let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
					let mut t114 = [0u32; 16];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = core::mem::transmute::<[u32; 16], R<1>>(t114);
				} else {
					t109 = i10dfb54ebaf6a1b2(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117: R<1> = R([vceqq_u32(x7[0], t71[0])]);
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(t102[0], t117[0])]);
				let t120: R<1> = R([vbicq_u32(t102[0], t117[0])]);
				{
					t118 = R([vbslq_u32(t119[0], t71[0], t118[0])]);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t129 = [0u32; 16];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t124 = i44b6451f94dd9343(l, lid0, t120, t122, t123, x7);
					}
					t118 = R([vbslq_u32(t120[0], t124[0], t118[0])]);
				}
				x8 = t118;
				let t132: R<1> = R([vcgeq_u32(x8[0], t76[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t102[0], t135[0])]);
				if any(&t136) {
					let t137 = words1(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138: R<1> = R([vsubq_u32(x6[0], t74[0])]);
					let t139: R<1> = R([vshlq_u32(t138[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t140 = splat(65536u32);
					let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
					let t142: R<1> = R([vsubq_u32(x8[0], t76[0])]);
					let t143: R<1> = R([vaddq_u32(t141[0], t142[0])]);
					res = R([vbslq_u32(t136[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t144: R<1>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t147 = [0u32; 16];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
				} else {
					t144 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t150 = Z1;
				let t151: R<1> = R([vandq_u32(live[0], t144[0])]);
				let t152: R<1> = R([vbicq_u32(live[0], t144[0])]);
				{
					t150 = R([vbslq_u32(t151[0], x6[0], t150[0])]);
				}
				{
					t150 = R([vbslq_u32(t152[0], t71[0], t150[0])]);
				}
				res = R([vbslq_u32(live[0], t150[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_rank_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d180aa8a3427080(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	let t2 = if322c36acae7367f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z1;
	let t6 = words1(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8: R<1> = R([vaddq_u32(t5[0], t7[0])]);
	let t9 = words1(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `layer_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d5b1a8c2bf64b42(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	let t0 = splat64(a1 as usize as u64);
	res = ifcc406ae282bdf4e(l, lid0, live, t0, x1, x2);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbd28fc899b0f43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	x9 = i5c06cd8fdc5c23b4(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dd8094e76f362e4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i11147e2cfb25aaf0(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = i54b9f244462bc013(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t9 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x4[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x5[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de927e637aaac8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
	let mut t3 = [0u32; 16];
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `own_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4b655707ba4814(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 32];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t4[j] = vgetq_lane_u32::<0>(t6[0]);
				t4[16 + j] = vgetq_lane_u32::<0>(t6[1]);
			}
			t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
		} else {
			t2 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 32];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t7 = i7e5ffe48d8d65498(l, lid0, t0, x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		}
		let t12 = ne64(t2, t7);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ffe48d8d65498(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5dc4dbab765c1694(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec9a70329e72b10(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8a825e8e26862416(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i36b8855dba040fee(l, lid0, live, t1, t0);
	res = if7c5b6ccb6735adb(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ed83c152c484a34(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i05c981a15f51404a(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

